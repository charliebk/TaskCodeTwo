# Peticion de revision — TASK-189 (ronda 1)

- Tarea: TASK-189 — Hooks del proyecto en tc2 guardar y en los push de codigo
- Rama revisada: feature/task-189-hooks-del-proyecto-en-tc2-guardar-y-en-l
- Rama base: develop
- Commit revisado (HEAD): a097daa1042717122c6d09909cad0ba302b8a61b
- Fecha: 2026-12-14
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-189 (criterios de aceptacion y plan)
- Alcance: completa (motivo: primera ronda de revision)

## Instrucciones para el agente revisor

Eres un revisor INDEPENDIENTE del agente que implemento. Tu trabajo es
reproducir empiricamente, no leer el diff y opinar: clona el repo a un
directorio temporal, corre la suite tu mismo (salvo que esta
peticion ya traiga la verificacion de la ronda en verde para el commit revisado;
entonces vale ese resultado) y construye el caso que
rompe el codigo antes de reportarlo. Clasifica cada hallazgo como
CRITICO (perdida de datos, corrupcion de estado, el comando hace lo
contrario de lo que dice), IMPORTANTE (comportamiento incorrecto en un
caso real, no de borde) o MENOR (todo lo demas). Un "sin hallazgos"
explicito tambien vale; inventar hallazgos, no. Vuelca tu salida en el
informe de esta ronda (informe-revision-1-rust-wasm-reviewer.md), sin borrar la
peticion.

## Contexto permitido

Lee solo esto: el enunciado y el plan de la tarea, y los ficheros de tu parte del diff.
Si necesitas algo mas, leelo y anotalo con su motivo en `## Lecturas fuera del
contexto permitido` de tu informe.

- tareas/03-en-revision/TASK-189/tarea.md
- tareas/03-en-revision/TASK-189/planificacion/
- crates/tc2/src/git/guardar.rs
- crates/tc2/src/git/puerto.rs
- crates/tc2/src/git/remoto.rs
- crates/tc2/tests/git_push.rs

## Commits a revisar (git log develop..HEAD)

````
a097daa1 chore(TASK-189): autorrevision
1829f0ee feat(TASK-189): hooks del proyecto en guardar y en el push de la rama
816138b8 chore(TASK-189): tarea en curso
````

## Diff de tu dominio (4 fichero(s) de 5; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/git/guardar.rs b/crates/tc2/src/git/guardar.rs
index 6cd3da42..a39f478d 100644
--- a/crates/tc2/src/git/guardar.rs
+++ b/crates/tc2/src/git/guardar.rs
@@ -23,6 +23,7 @@ const OP: &str = "guardar";
 
 /// Guarda `rutas` (relativas a `dir`) con `mensaje`.
 pub fn guardar(git: &Git, dir: &Path, mensaje: &str, rutas: &[&str]) -> Informe {
+    let _hooks = git.hooks_de_la_persona();
     guardar_paso(git, dir, mensaje, rutas).unwrap_or_else(|i| i)
 }
 
@@ -130,6 +131,7 @@ fn es_secreto(ruta: &str) -> bool {
 /// `rechazada` sin commit (`motivo=estado-roto` con `a-medias=`, `sin-rama`,
 /// `rama-protegida`, `secreto` o `demasiado-grande`, con `ficheros=`).
 pub fn guardar_todo(git: &Git, dir: &Path, mensaje: &str) -> Informe {
+    let _hooks = git.hooks_de_la_persona();
     guardar_todo_paso(git, dir, mensaje).unwrap_or_else(|i| i)
 }
 
diff --git a/crates/tc2/src/git/puerto.rs b/crates/tc2/src/git/puerto.rs
index ca81e20f..09f652b5 100644
--- a/crates/tc2/src/git/puerto.rs
+++ b/crates/tc2/src/git/puerto.rs
@@ -6,7 +6,7 @@
 //! argumentos prohibidos (`--force`, refspec `+`, borrar ramas o tags...) se
 //! rechazan antes de lanzar nada.
 
-use std::cell::RefCell;
+use std::cell::{Cell, RefCell};
 use std::ffi::{OsStr, OsString};
 use std::io::Write as _;
 use std::path::Path;
@@ -334,6 +334,26 @@ pub struct Git {
     /// lanzar, a continuacion de las que ya traiga el proceso.
     config: Vec<(OsString, OsString)>,
     registro: RefCell<Vec<String>>,
+    /// Si `commit` y `push` corren ahora con los hooks del proyecto (solo
+    /// mientras vive un [`HooksDeLaPersona`]).
+    hooks: Cell<bool>,
+    /// Puerto con el entorno del agente ([`Git::derivado`]): nunca ejecuta
+    /// hooks, que verian su token.
+    de_agente: bool,
+}
+
+/// Guardia de [`Git::hooks_de_la_persona`]: al soltarlo, el puerto vuelve a
+/// no ejecutar ningun hook.
+#[must_use]
+pub(crate) struct HooksDeLaPersona<'a> {
+    git: &'a Git,
+    antes: bool,
+}
+
+impl Drop for HooksDeLaPersona<'_> {
+    fn drop(&mut self) {
+        self.git.hooks.set(self.antes);
+    }
 }
 
 impl Default for Git {
@@ -350,6 +370,8 @@ impl Git {
             entorno_extra: Vec::new(),
             config: Vec::new(),
             registro: RefCell::new(Vec::new()),
+            hooks: Cell::new(false),
+            de_agente: false,
         }
     }
 
@@ -392,10 +414,24 @@ impl Git {
             entorno_extra: self.entorno_extra.clone(),
             config: self.config.clone(),
             registro: RefCell::new(Vec::new()),
+            hooks: Cell::new(false),
+            de_agente: true,
         }
         .con_entorno(vars)
     }
 
+    /// Mientras viva el guardia, `commit` y `push` ejecutan los hooks del
+    /// proyecto, como el git de la persona (TASK-189, decision de Carlos):
+    /// su pre-commit de lint, el pre-push de Git LFS. Solo lo usan
+    /// `guardar` y el push de la rama de la tarea; el resto de subcomandos
+    /// y de operaciones (estado, aprobaciones, worktrees, fetch, tags)
+    /// siguen sin hooks (F9-5). Un puerto [`Git::derivado`] (entorno del
+    /// agente, con su token) no los ejecuta nunca.
+    pub(crate) fn hooks_de_la_persona(&self) -> HooksDeLaPersona<'_> {
+        let antes = self.hooks.replace(!self.de_agente);
+        HooksDeLaPersona { git: self, antes }
+    }
+
     /// Copia del registro: una linea `git <subcomando> <args>` por llamada
     /// ejecutada.
     pub fn registro(&self) -> Vec<String> {
@@ -595,11 +631,11 @@ impl Git {
     ) -> Command {
         let mut cmd = Command::new(&self.binario);
         cmd.current_dir(dir)
-            .args(["-c", "color.ui=never", "-c", "core.quotepath=false"])
-            .arg("-c")
-            .arg(sin_hooks())
-            .arg(sub.nombre())
-            .args(args);
+            .args(["-c", "color.ui=never", "-c", "core.quotepath=false"]);
+        if !(self.hooks.get() && matches!(sub, Subcomando::Commit | Subcomando::Push)) {
+            cmd.arg("-c").arg(sin_hooks());
+        }
+        cmd.arg(sub.nombre()).args(args);
         for v in ENTORNO_QUITADO {
             cmd.env_remove(v);
         }
@@ -856,6 +892,38 @@ fn numerar_config(previas: usize, config: &[(OsString, OsString)]) -> Vec<(OsStr
 mod tests {
     use super::*;
 
+    /// TASK-189 (decision de Carlos): con el guardia, solo `commit` y `push`
+    /// pierden el `-c core.hooksPath`; el resto de subcomandos, un puerto
+    /// sin guardia (o con el guardia ya soltado) y un puerto derivado con el
+    /// entorno del agente lo llevan siempre.
+    #[test]
+    fn los_hooks_de_la_persona_solo_en_commit_y_push() {
+        let sin_hooks_en = |g: &Git, sub| {
+            g.comando(Path::new("."), sub, &[], None)
+                .get_args()
+                .any(|a| a == sin_hooks())
+        };
+        let g = Git::nuevo();
+        let agente = g.derivado(vec![]);
+        for sub in [Subcomando::Commit, Subcomando::Push, Subcomando::Fetch] {
+            assert!(sin_hooks_en(&g, sub), "{}", sub.nombre());
+        }
+        {
+            let _h = g.hooks_de_la_persona();
+            let _a = agente.hooks_de_la_persona();
+            assert!(!sin_hooks_en(&g, Subcomando::Commit));
+            assert!(!sin_hooks_en(&g, Subcomando::Push));
+            for sub in [Subcomando::Fetch, Subcomando::Add, Subcomando::UpdateRef] {
+                assert!(sin_hooks_en(&g, sub), "{}", sub.nombre());
+            }
+            for sub in [Subcomando::Commit, Subcomando::Push] {
+                assert!(sin_hooks_en(&agente, sub), "agente: {}", sub.nombre());
+            }
+        }
+        assert!(sin_hooks_en(&g, Subcomando::Commit));
+        assert!(sin_hooks_en(&g, Subcomando::Push));
+    }
+
     /// TASK-192 (N3 de la auditoria externa): el `core.hooksPath` que pone
     /// el puerto hace que git busque cada hook bajo algo que existe y no es
     /// una carpeta, donde no se puede crear nada. Con `/dev/null` en Windows
diff --git a/crates/tc2/src/git/remoto.rs b/crates/tc2/src/git/remoto.rs
index e93d0a4f..d5f77db6 100644
--- a/crates/tc2/src/git/remoto.rs
+++ b/crates/tc2/src/git/remoto.rs
@@ -389,6 +389,9 @@ fn push_paso(git: &Git, dir: &Path, op: &str, esperas: &[Duration]) -> Paso<Info
     let rama = rama_de_tarea(git, dir, op)?;
     let head = commit_de(git, dir, op, "HEAD")?.unwrap_or_default();
     let refspec = format!("refs/heads/{rama}:refs/heads/{rama}");
+    // El push de la rama de la tarea corre con los hooks del proyecto
+    // (TASK-189): el pre-push de LFS sube sus objetos.
+    let _hooks = git.hooks_de_la_persona();
     let p = publicar(git, dir, op, &refspec, esperas)?;
     let i = Informe::nuevo(op, p.resultado).con("rama", rama.as_str());
     Ok(match p.resultado {
@@ -520,6 +523,8 @@ fn actualizar(git: &Git, dir: &Path, base: &str, esperas: &[Duration]) -> Paso<I
     let mut publicada = false;
     if hay_remota && !es_ancestro(git, dir, OP, "HEAD", &remota)? {
         let refspec = format!("refs/heads/{rama}:refs/heads/{rama}");
+        // La misma rama de la tarea que `push`: con hooks (TASK-189).
+        let _hooks = git.hooks_de_la_persona();
         let p = publicar(git, dir, OP, &refspec, esperas)?;
         match p.resultado {
             Resultado::Ok | Resultado::SinCambios => publicada = true,
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-189/planificacion/brainstorm/peticion-plan-1.md | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-189/planificacion/plan-final.md                 | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-189/tarea.md                                    | 8 +++++++-
 3 files changed, 7 insertions(+), 1 deletion(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/git_push.rs"
````

````
crates/tc2/tests/git_push.rs | 45 +++++++++++++++++++++++++++++++++++++++++++++
 1 file changed, 45 insertions(+)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `drop` (crates/tc2/src/git/puerto.rs:354) ~ `drop` (crates/tc2/src/actualizar_cli.rs:612), `drop` (crates/tc2/src/descarga.rs:450), `drop` (crates/tc2/src/git/estado.rs:272) y 6 mas

### Posible duplicacion dentro de la tarea

Definiciones nuevas parecidas entre si: la misma tarea puede estar escribiendo dos veces lo mismo.

- `HooksDeLaPersona` (crates/tc2/src/git/puerto.rs:348) ~ `hooks_de_la_persona` (crates/tc2/src/git/puerto.rs:430)

