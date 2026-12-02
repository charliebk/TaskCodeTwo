# Peticion de revision — TASK-170c (ronda 3)

- Tarea: TASK-170c — candidatos de duplicacion deterministas en local (parte c de TASK-170)
- Rama revisada: feature/task-170-f7-5-regla-4d-preventiva-en-todo-el-cicl
- Rama base: develop
- Commit revisado (HEAD): d12979338628ccac85557ac7934fd8bb2942de7f
- Fecha: 2026-12-02
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-170c (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde 257eadb9e3c18de3300715be1507f3bfb49a15c1 (el commit revisado en la ronda anterior)
- Alcance: verificacion acotada al diff de las correcciones (motivo: la ronda anterior pidio cambios (4 hallazgo(s)))

## Instrucciones para el agente revisor (verificacion acotada)

Eres un revisor INDEPENDIENTE del agente que implemento. La rama ya paso una
revision completa: esta ronda verifica las correcciones de la ronda anterior,
no vuelve a revisar la rama entera ni los MENORES de la ronda anterior (tu
tabla solo trae CRITICOS e IMPORTANTES). Haz esto, y nada mas:

1. Comprueba, uno por uno, que cada hallazgo pendiente de tu tabla de abajo
   queda resuelto por el diff de esta ronda (los marcados `corregido` tambien:
   verificalo, no lo des por bueno). Para un CRITICO o IMPORTANTE, reproduce el
   fallo original y comprueba que ya no ocurre; puedes leer el repo entero si la
   causa no esta en el diff.
2. Ejecuta la suite (o el comando de verificacion del proyecto) sobre el commit
   revisado y di el resultado: verificar sin ejecutar no vale. Si esta peticion
   ya trae la verificacion de la ronda en verde para ese mismo commit, no la
   repitas: cita ese resultado y corre solo los tests de lo que verificas.
3. Busca en el diff de esta ronda el fallo que la correccion abre: es justo
   donde se cuelan los fallos nuevos. Si encuentras uno, construye el caso que
   lo rompe antes de reportarlo.

Solo abre un hallazgo NUEVO si es CRITICO o si lo introduce la propia correccion
(algo que el diff de esta ronda rompe). Lo demas que veas fuera de eso va como
nota al final del informe, no en la tabla: no abre otra ronda.

Clasifica cada hallazgo como
CRITICO (perdida de datos, corrupcion de estado, el comando hace lo
contrario de lo que dice), IMPORTANTE (comportamiento incorrecto en un
caso real, no de borde) o MENOR (todo lo demas). Un "sin hallazgos"
explicito tambien vale; inventar hallazgos, no. En la tabla, cada hallazgo pendiente que ya este
resuelto va como `corregido`; el que no, `abierto`. Vuelca tu salida en el
informe de esta ronda (informe-revision-3-rust-wasm-reviewer.md), sin borrar la peticion.

## Contexto permitido

Lee solo esto: el enunciado y el plan de la tarea, y los ficheros de tu parte del diff.
Si necesitas algo mas, leelo y anotalo con su motivo en `## Lecturas fuera del
contexto permitido` de tu informe.

- tareas/03-en-revision/TASK-170c/tarea.md
- tareas/03-en-revision/TASK-170c/planificacion/
- crates/tc2/src/git/diff.rs
- crates/tc2/src/git/mod.rs
- crates/tc2/src/hallazgos/mod.rs
- crates/tc2/src/hallazgos/orden.rs

## Hallazgos de la ronda 2 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

Tus 1 hallazgo(s) MENOR de la ronda 2 no estan en la tabla: los comprueba quien coordina. No los revises de nuevo, ni el resto de la rama.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/hallazgos/orden.rs:782 | informe-revision-2-rust-wasm-reviewer.md |
| IMP-2 | IMPORTANTE | corregido | crates/tc2/src/git/diff.rs:58 | informe-revision-2-rust-wasm-reviewer.md |
| IMP-3 | IMPORTANTE | corregido | crates/tc2/src/hallazgos/orden.rs:786 | informe-revision-2-rust-wasm-reviewer.md |

## Commits a revisar (git log 257eadb9e3c18de3300715be1507f3bfb49a15c1..HEAD)

````
d1297933 docs(TASK-170c): ronda extra 3 decidida por Carlos
29b5ebc8 docs(TASK-170c): autorrevision ronda 3
4c7406ce fix(TASK-170c): descarta solo el par renombrado y conserva la ruta vieja en el corpus
65dbfc1e chore(TASK-170c): peticion de revision ronda 2
````

## Diff desde la ronda anterior (git diff 257eadb9e3c18de3300715be1507f3bfb49a15c1..HEAD)

````diff
diff --git a/crates/tc2/src/git/diff.rs b/crates/tc2/src/git/diff.rs
index 0bbcc4c8..690ce875 100644
--- a/crates/tc2/src/git/diff.rs
+++ b/crates/tc2/src/git/diff.rs
@@ -70,6 +70,47 @@ pub(crate) fn texto_de_rama(git: &Git, dir: &Path, op: &str, base: &str) -> Paso
     Ok((desde, diff))
 }
 
+/// Los renombrados `(vieja, nueva)` desde `desde` hasta el worktree, con la
+/// deteccion de renombrados de git (`-M`), para no tomar un fichero movido
+/// por copia de su ruta vieja (TASK-170c).
+pub(crate) fn renombres(
+    git: &Git,
+    dir: &Path,
+    op: &str,
+    desde: &str,
+) -> Paso<BTreeSet<(String, String)>> {
+    let s = exigir(
+        git,
+        dir,
+        op,
+        Subcomando::Diff,
+        &[
+            "--name-status",
+            "-z",
+            "-M",
+            "--no-color",
+            "--no-ext-diff",
+            desde,
+        ],
+    )?;
+    // Con -z: `<estado>\0<ruta>\0`, y en un renombrado `R<n>\0<vieja>\0<nueva>\0`.
+    let mut v = BTreeSet::new();
+    let mut campos = s.split('\0');
+    while let Some(estado) = campos.next() {
+        if estado.starts_with('R') {
+            if let (Some(a), Some(b)) = (campos.next(), campos.next()) {
+                v.insert((a.to_owned(), b.to_owned()));
+            }
+        } else if estado.starts_with('C') {
+            campos.next();
+            campos.next();
+        } else if !estado.is_empty() {
+            campos.next();
+        }
+    }
+    Ok(v)
+}
+
 fn diff_paso(git: &Git, dir: &Path, base: &str) -> Paso<Informe> {
     const OP: &str = "diff-tarea";
     if rama_actual(git, dir, OP)?.is_none() {
diff --git a/crates/tc2/src/git/mod.rs b/crates/tc2/src/git/mod.rs
index 27af690b..8778e729 100644
--- a/crates/tc2/src/git/mod.rs
+++ b/crates/tc2/src/git/mod.rs
@@ -22,8 +22,8 @@ pub(crate) mod remoto;
 mod tag;
 mod worktree;
 
-pub(crate) use diff::texto_de_rama;
 pub use diff::{diff_tarea, ficheros_de_rama};
+pub(crate) use diff::{renombres, texto_de_rama};
 pub use estado::{Cambio, Sello};
 pub use guardar::{
     DIRECTORIOS_SECRETO, DIRECTORIOS_SECRETO_RAIZ, EXCEPCIONES_SECRETO, PATRONES_SECRETO,
diff --git a/crates/tc2/src/hallazgos/mod.rs b/crates/tc2/src/hallazgos/mod.rs
index 6aa1163b..2e1183cb 100644
--- a/crates/tc2/src/hallazgos/mod.rs
+++ b/crates/tc2/src/hallazgos/mod.rs
@@ -515,8 +515,6 @@ impl Validados {
 #[derive(Debug, Clone, Default, PartialEq, Eq)]
 pub struct Diff {
     lineas: BTreeMap<String, BTreeMap<u32, String>>,
-    /// Los ficheros que el diff borra (`+++ /dev/null`), por su ruta vieja.
-    borrados: BTreeSet<String>,
 }
 
 impl Diff {
@@ -525,7 +523,6 @@ impl Diff {
     pub fn leer(texto: &str) -> Self {
         let mut d = Diff::default();
         let mut fichero: Option<String> = None;
-        let mut viejo: Option<String> = None;
         let mut nuevo: u32 = 0;
         let mut quedan_nuevo: u32 = 0;
         let mut quedan_viejo: u32 = 0;
@@ -569,16 +566,8 @@ impl Diff {
             }
             if l.starts_with("diff --git ") {
                 fichero = None;
-                viejo = None;
-            } else if let Some(r) = l.strip_prefix("--- ") {
-                viejo = ruta_de(r, "a/");
             } else if let Some(r) = l.strip_prefix("+++ ") {
-                fichero = ruta_de(r, "b/");
-                if fichero.is_none()
-                    && let Some(v) = viejo.take()
-                {
-                    d.borrados.insert(v);
-                }
+                fichero = ruta_nueva(r);
             } else if let Some(r) = l.strip_prefix("@@ ")
                 && let Some((viejo, (inicio, largo))) = cabecera_de_trozo(r)
             {
@@ -603,17 +592,12 @@ impl Diff {
     pub fn ficheros(&self) -> impl Iterator<Item = (&str, &BTreeMap<u32, String>)> {
         self.lineas.iter().map(|(f, l)| (f.as_str(), l))
     }
-
-    /// Si el diff borra `fichero` (ruta del lado viejo).
-    pub fn borra(&self, fichero: &str) -> bool {
-        self.borrados.contains(fichero)
-    }
 }
 
-/// La ruta de una linea `+++ ` o `--- `: sin el tabulador final que git
-/// pone a las rutas con espacios, sin comillas (decodificando los escapes de
-/// git) y sin `prefijo` (`b/` o `a/`); `None` si es `/dev/null`.
-fn ruta_de(r: &str, prefijo: &str) -> Option<String> {
+/// La ruta de una linea `+++ `: sin el tabulador final que git pone a las
+/// rutas con espacios, sin comillas (decodificando los escapes de git) y sin
+/// `b/`; `None` si es `/dev/null`.
+fn ruta_nueva(r: &str) -> Option<String> {
     let r = r.trim_end_matches('\t');
     if r == "/dev/null" {
         return None;
@@ -622,7 +606,7 @@ fn ruta_de(r: &str, prefijo: &str) -> Option<String> {
         Some(x) => sin_escapes_de_git(x),
         None => r.to_owned(),
     };
-    Some(r.strip_prefix(prefijo).unwrap_or(&r).to_owned())
+    Some(r.strip_prefix("b/").unwrap_or(&r).to_owned())
 }
 
 /// El interior de una ruta entrecomillada por git (`core.quotePath`): los
diff --git a/crates/tc2/src/hallazgos/orden.rs b/crates/tc2/src/hallazgos/orden.rs
index ac5b8513..fa83c8af 100644
--- a/crates/tc2/src/hallazgos/orden.rs
+++ b/crates/tc2/src/hallazgos/orden.rs
@@ -780,10 +780,7 @@ fn leer_candidatos(
     // base no llega a memoria (IMP-1 de la ronda 1).
     let mut rutas =
         listar_arbol_hasta(g, dir, NOMBRE, &desde, TOPE_BLOB as u64).map_err(|_| "sin-arbol")?;
-    let diff = super::Diff::leer(&texto);
-    // Un fichero que el diff borra no es original de nada: si se movio, su
-    // copia nueva no es una duplicacion (MEN-1 de la ronda 1).
-    rutas.retain(|r| !fuera(r) && !diff.borra(r));
+    rutas.retain(|r| !fuera(r));
     let refs: Vec<&str> = rutas.iter().map(String::as_str).collect();
     let blobs = leer_blobs(g, dir, NOMBRE, &desde, &refs).map_err(|_| "sin-blobs")?;
     let corpus: Vec<(String, String)> = rutas
@@ -791,7 +788,19 @@ fn leer_candidatos(
         .zip(blobs)
         .filter_map(|(r, b)| b.map(|b| (r, b)))
         .collect();
-    Ok(candidatos(diff.ficheros(), &corpus))
+    let lista = candidatos(super::Diff::leer(&texto).ficheros(), &corpus);
+    // Un fichero movido no es copia de su ruta vieja: se descarta solo ese
+    // par (MEN-1 de la ronda 1); la ruta vieja sigue en el corpus para las
+    // copias reales de lo movido (IMP-3 de la ronda 2).
+    let movidos = crate::git::renombres(g, dir, NOMBRE, &desde).map_err(|_| "sin-diff")?;
+    Ok(lista
+        .into_iter()
+        .filter_map(|mut c| {
+            c.originales
+                .retain(|(o, _)| !movidos.contains(&(o.clone(), c.nuevo.0.clone())));
+            (!c.originales.is_empty()).then_some(c)
+        })
+        .collect())
 }
 
 /// Una `ronda.json` del contrato vigente.
@@ -998,22 +1007,26 @@ mod tests {
         Ok(())
     }
 
-    /// IMP-2 y MEN-1 de la ronda 1: con `diff.mnemonicPrefix` (el diff contra
-    /// el worktree usaria `w/`) las rutas salen sin prefijo, y un fichero
-    /// movido sin commitear no sale como copia de su ruta vieja.
+    /// IMP-2 y MEN-1 de la ronda 1, IMP-3 de la ronda 2: con
+    /// `diff.mnemonicPrefix` (el diff contra el worktree usaria `w/`) las
+    /// rutas salen sin prefijo; un fichero movido sin commitear no sale como
+    /// copia de su ruta vieja, pero la copia real de lo movido si.
     #[test]
     fn candidatos_con_prefijos_mnemonicos_y_fichero_movido() -> R<()> {
         let (raiz, r) = repo_con_copias("hallazgos-candidatos-movido")?;
         sh(&raiz, &r, &["config", "diff.mnemonicPrefix", "true"])?;
         std::fs::create_dir_all(r.join("src/nuevo"))?;
-        sh(&raiz, &r, &["mv", "src/a.rs", "src/nuevo/a.rs"])?;
+        sh(&raiz, &r, &["mv", "scripts/b.sh", "src/nuevo/b.sh"])?;
         let g = Git::nuevo().con_entorno(entorno(&raiz));
         let s = super::candidatos_en(&g, &r, "develop", false, Idioma::Es);
         assert_eq!(s.codigo, 0, "{}", s.stderr);
         let vinetas: Vec<&str> = s.stdout.lines().filter(|l| l.starts_with("- ")).collect();
         assert_eq!(
             vinetas,
-            ["- `scripts/d.sh:2` ~ `scripts/b.sh:2`"],
+            [
+                "- `scripts/d.sh:2` ~ `scripts/b.sh:2`",
+                "- `src/c.rs:3` ~ `src/a.rs:3`"
+            ],
             "{}",
             s.stdout
         );
````

## Excluido del diff (4 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff 257eadb9e3c18de3300715be1507f3bfb49a15c1..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/03-en-revision/TASK-170c/revision/informe-revision-1-rust-wasm-reviewer.md  |  62 +++++++++++++++++---
 tareas/03-en-revision/TASK-170c/revision/informe-revision-2-rust-wasm-reviewer.md  |  28 +++++++++
 tareas/03-en-revision/TASK-170c/revision/peticion-revision-2-rust-wasm-reviewer.md | 346 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/03-en-revision/TASK-170c/tarea.md                                           |  10 +++-
 4 files changed, 436 insertions(+), 10 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

