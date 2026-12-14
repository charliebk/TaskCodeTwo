# Peticion de revision — TASK-192 (ronda 1)

- Tarea: TASK-192 — Hooks desactivados de verdad en Windows: core.hooksPath sin /dev/null (F9-6 N3)
- Rama revisada: fix/task-192-hooks-desactivados-de-verdad-en-windows
- Rama base: develop
- Commit revisado (HEAD): ff736919805cbcad365f42d9e9772d4f1864222c
- Fecha: 2026-12-13
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-192 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-192/tarea.md
- tareas/03-en-revision/TASK-192/planificacion/
- crates/tc2/src/git/puerto.rs
- crates/tc2/tests/git_binario.rs

## Commits a revisar (git log develop..HEAD)

````
ff736919 chore(TASK-192): autorrevision
67e7a15d fix(TASK-192): core.hooksPath bajo un fichero que existe (N3)
650725eb chore(TASK-192): tarea en curso
````

## Diff de tu dominio (2 fichero(s) de 3; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/git/puerto.rs b/crates/tc2/src/git/puerto.rs
index eadada28..ed505ea5 100644
--- a/crates/tc2/src/git/puerto.rs
+++ b/crates/tc2/src/git/puerto.rs
@@ -7,10 +7,11 @@
 //! rechazan antes de lanzar nada.
 
 use std::cell::RefCell;
-use std::ffi::OsString;
+use std::ffi::{OsStr, OsString};
 use std::io::Write as _;
 use std::path::Path;
 use std::process::{Command, Stdio};
+use std::sync::OnceLock;
 
 use crate::i18n::Mensaje;
 use crate::i18n::catalogo::git as txt;
@@ -285,9 +286,42 @@ const ENTORNO_FIJO: [(&str, &str); 6] = [
 /// Ningun git de `tc2` ejecuta hooks (F9-5, TASK-067a): con `core.hooksPath`
 /// en hooks versionados, un PR que los cambia correria con cada commit,
 /// push, worktree o ref que toca `tc2` (`reference-transaction` salta en
-/// cada actualizacion de ref, tambien en un `fetch`). `/dev/null` no tiene
-/// hooks en ningun sistema, y un `-c` gana a `GIT_CONFIG_*` del entorno.
-const SIN_HOOKS: &str = "core.hooksPath=/dev/null";
+/// cada actualizacion de ref, tambien en un `fetch`). Un `-c` gana a
+/// `GIT_CONFIG_*` del entorno.
+///
+/// El valor es un **fichero** que ya existe: git busca `<valor>/<hook>` y
+/// bajo un fichero no puede haber nada. Fuera de Windows, `/dev/null`. En
+/// Windows `/dev/null` no es un fichero: `rev-parse --git-path` lo resuelve
+/// en la raiz de la unidad (`C:\dev\null\pre-commit`), que puede crear
+/// cualquier usuario (N3 de la auditoria externa, TASK-192). Git 2.56 para
+/// Windows no ejecuto un hook alli, pero no se depende de eso: se usa el
+/// propio ejecutable de `tc2`, que solo cambia quien ya controla `tc2` (y, si
+/// no se sabe, `ntdll.dll` del sistema).
+fn sin_hooks() -> &'static OsStr {
+    static VALOR: OnceLock<OsString> = OnceLock::new();
+    VALOR.get_or_init(|| {
+        let mut v = OsString::from("core.hooksPath=");
+        v.push(ruta_sin_hooks());
+        v
+    })
+}
+
+/// La ruta de [`sin_hooks`].
+fn ruta_sin_hooks() -> OsString {
+    if !cfg!(windows) {
+        return OsString::from("/dev/null");
+    }
+    if let Ok(exe) = std::env::current_exe()
+        && exe.is_file()
+    {
+        return exe.into_os_string();
+    }
+    let raiz = std::env::var_os("SystemRoot").unwrap_or_else(|| OsString::from(r"C:\Windows"));
+    Path::new(&raiz)
+        .join("System32")
+        .join("ntdll.dll")
+        .into_os_string()
+}
 
 /// Puerto `Git`: un binario `git` y un registro de cada llamada.
 #[derive(Debug)]
@@ -561,7 +595,8 @@ impl Git {
         let mut cmd = Command::new(&self.binario);
         cmd.current_dir(dir)
             .args(["-c", "color.ui=never", "-c", "core.quotepath=false"])
-            .args(["-c", SIN_HOOKS])
+            .arg("-c")
+            .arg(sin_hooks())
             .arg(sub.nombre())
             .args(args);
         for v in ENTORNO_QUITADO {
@@ -820,6 +855,34 @@ fn numerar_config(previas: usize, config: &[(OsString, OsString)]) -> Vec<(OsStr
 mod tests {
     use super::*;
 
+    /// TASK-192 (N3 de la auditoria externa): el `core.hooksPath` que pone
+    /// el puerto hace que git busque cada hook bajo un fichero que existe,
+    /// donde no se puede crear nada. Con `/dev/null` en Windows el padre era
+    /// `\dev\null` de la raiz de la unidad, una carpeta que cualquiera crea.
+    #[test]
+    fn los_hooks_se_buscan_bajo_un_fichero() -> crate::git::prueba::R<()> {
+        let raiz = crate::git::prueba::carpeta("puerto-sin-hooks")?;
+        crate::git::prueba::aislar(&raiz)?;
+        crate::git::prueba::sh(&raiz, &raiz, &["init", "-q", "r"])?;
+        let g = Git::nuevo().con_entorno(crate::git::prueba::entorno(&raiz));
+        let s = g
+            .ejecutar(
+                &raiz.join("r"),
+                Subcomando::RevParse,
+                &["--git-path", "hooks/pre-commit"],
+            )
+            .map_err(|e| format!("{e:?}"))?;
+        let hook = Path::new(s.stdout.trim());
+        let padre = hook.parent().ok_or("sin padre")?;
+        assert!(
+            padre.is_file(),
+            "{}: el padre no es un fichero",
+            hook.display()
+        );
+        assert_eq!(padre.as_os_str(), ruta_sin_hooks().as_os_str());
+        Ok(())
+    }
+
     /// Puerto con un binario inexistente: si una llamada llegara a lanzarse,
     /// el error seria `Lanzar`, no `Prohibido`.
     fn git_sin_binario() -> Git {
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-192/planificacion/brainstorm/peticion-plan-1.md | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-192/planificacion/plan-final.md                 | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-192/tarea.md                                    | 8 +++++++-
 3 files changed, 7 insertions(+), 1 deletion(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/git_binario.rs"
````

````
crates/tc2/tests/git_binario.rs | 93 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 1 file changed, 93 insertions(+)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

