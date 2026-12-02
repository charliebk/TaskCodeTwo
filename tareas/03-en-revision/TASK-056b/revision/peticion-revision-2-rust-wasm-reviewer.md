# Peticion de revision — TASK-056b (ronda 2)

- Tarea: TASK-056b — orden tc2 release (parte b de TASK-056)
- Rama revisada: feature/task-056-f7-3-release-y-hotfix-con-tag-y-notas-de
- Rama base: develop
- Commit revisado (HEAD): 5ea955cf1b6298e829853678c4fa8bf844715c21
- Fecha: 2026-12-02
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-056b (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde e9884e9b7be8c2c9485eb008ab992cd8af06c5f3 (el commit revisado en la ronda anterior)
- Alcance: verificacion acotada al diff de las correcciones (motivo: la ronda anterior pidio cambios (3 hallazgo(s)))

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
informe de esta ronda (informe-revision-2-rust-wasm-reviewer.md), sin borrar la peticion.

## Contexto permitido

Lee solo esto: el enunciado y el plan de la tarea, y los ficheros de tu parte del diff.
Si necesitas algo mas, leelo y anotalo con su motivo en `## Lecturas fuera del
contexto permitido` de tu informe.

- tareas/03-en-revision/TASK-056b/tarea.md
- tareas/03-en-revision/TASK-056b/planificacion/
- crates/tc2/src/git/mod.rs
- crates/tc2/src/git/notas.rs
- crates/tc2/src/release/mod.rs
- crates/tc2/tests/release.rs

## Hallazgos de la ronda 1 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

Tus 1 hallazgo(s) MENOR de la ronda 1 no estan en la tabla: los comprueba quien coordina. No los revises de nuevo, ni el resto de la rama.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/release/mod.rs:79 | informe-revision-1-rust-wasm-reviewer.md |

## Commits a revisar (git log e9884e9b7be8c2c9485eb008ab992cd8af06c5f3..HEAD)

````
5ea955cf docs(TASK-056b): estados de la ronda 1 y autorrevision de la correccion
86c09e3c test(TASK-056b): tag sobre la punta de develop y develop que avanza tras el merge
b4288471 fix(TASK-056b): atajo de release solo con el tag sobre un merge del primer padre de main
dd818504 chore(TASK-056b): peticion de revision ronda 1
````

## Diff desde la ronda anterior (git diff e9884e9b7be8c2c9485eb008ab992cd8af06c5f3..HEAD)

````diff
diff --git a/crates/tc2/src/git/mod.rs b/crates/tc2/src/git/mod.rs
index 7bb74dce..012e6fa8 100644
--- a/crates/tc2/src/git/mod.rs
+++ b/crates/tc2/src/git/mod.rs
@@ -28,7 +28,7 @@ pub use guardar::{
     DIRECTORIOS_SECRETO, DIRECTORIOS_SECRETO_RAIZ, EXCEPCIONES_SECRETO, PATRONES_SECRETO,
     TAMANO_MAX, guardar, guardar_todo,
 };
-pub use notas::{merge_con_segundo_padre, notas_release};
+pub use notas::{es_merge_del_primer_padre, merge_con_segundo_padre, notas_release};
 pub use puerto::{ErrorGit, Git, PREFIJO_REFS_PROPIAS, SalidaCruda, SalidaGit, Subcomando};
 pub use rama::{
     comprobar_id, comprobar_id_salvo, crear_rama_y_worktree, fechas_de_ramas, ids_con_rama,
diff --git a/crates/tc2/src/git/notas.rs b/crates/tc2/src/git/notas.rs
index fc91de24..15d3995e 100644
--- a/crates/tc2/src/git/notas.rs
+++ b/crates/tc2/src/git/notas.rs
@@ -56,6 +56,25 @@ pub fn merge_con_segundo_padre(
         .map(|m| m.commit))
 }
 
+/// Si `commit` es uno de los merges del primer padre de `en` (p. ej.
+/// `origin/main`): el unico sitio valido del tag de una release. Un commit
+/// que solo es ancestro de `en` (p. ej. la punta de `develop`, que entro por
+/// el segundo padre del merge) no lo es. `false` si `commit` no existe.
+pub fn es_merge_del_primer_padre(
+    git: &Git,
+    dir: &Path,
+    op: &str,
+    en: &str,
+    commit: &str,
+) -> Paso<bool> {
+    let Some(commit) = commit_de(git, dir, op, commit)? else {
+        return Ok(false);
+    };
+    Ok(merges_del_primer_padre(git, dir, op, en)?
+        .iter()
+        .any(|m| m.commit == commit))
+}
+
 /// Un merge del primer padre: su commit, su segundo padre y su mensaje.
 struct Merge {
     commit: String,
diff --git a/crates/tc2/src/release/mod.rs b/crates/tc2/src/release/mod.rs
index de7571e7..12d5b84f 100644
--- a/crates/tc2/src/release/mod.rs
+++ b/crates/tc2/src/release/mod.rs
@@ -5,9 +5,11 @@
 //!
 //! 1. Lo de ahora del remoto ([`git::traer`]). Un argumento que no es
 //!    `vX.Y.Z` ([`git::es_tag_de_release`]) es `uso`, sin red.
-//! 2. El tag ya existe en `origin/main` y `develop` no trae nada nuevo
-//!    desde el: [`git::tag_anotado`] sobre su propio commit (`sin-cambios`,
-//!    o lo publica si faltaba), sin conectar.
+//! 2. El tag ya existe sobre un merge del primer padre de `origin/main`
+//!    ([`git::es_merge_del_primer_padre`]; no basta un ancestro cualquiera,
+//!    como la punta de `develop`) y `develop` no trae nada nuevo desde el:
+//!    [`git::tag_anotado`] sobre su propio commit (`sin-cambios`, o lo
+//!    publica si faltaba), sin conectar.
 //! 3. La version tiene que ser mayor que el ultimo tag de `origin/main`
 //!    ([`distribucion::comparar`]; si no, `rechazada motivo=version-no-mayor`)
 //!    y `develop` tiene que traer merges nuevos desde el
@@ -74,10 +76,11 @@ fn paso(e: &revision::Entorno<'_>, tag: &str) -> Result<Informe, Informe> {
     let principal = git::traer(g, e.base.dir, NOMBRE)?;
     let p = principal.as_path();
     let (main, develop) = (git::en_origin(MAIN), git::en_origin(DEVELOP));
-    // 2. Ya publicada y sin nada nuevo en `develop`: converge sin conectar.
+    // 2. Ya publicada sobre un merge de `main` y sin nada nuevo en `develop`:
+    // converge sin conectar.
     let propio = format!("refs/tags/{tag}");
     if let Some(c) = git::commit_de(g, p, NOMBRE, &propio)?
-        && git::es_ancestro(g, p, NOMBRE, &c, &main)?
+        && git::es_merge_del_primer_padre(g, p, NOMBRE, &main, &c)?
         && git::notas_release(g, p, NOMBRE, Some(tag), &develop)?.is_empty()
     {
         return Ok(git::tag_anotado(g, p, tag, tag, &c, e.esperas));
````

## Excluido del diff (5 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff e9884e9b7be8c2c9485eb008ab992cd8af06c5f3..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{02-en-curso => 03-en-revision}/TASK-056b/planificacion/brainstorm/peticion-plan-1.md |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-056b/planificacion/plan-final.md                 |   0
 tareas/03-en-revision/TASK-056b/revision/informe-revision-1-rust-wasm-reviewer.md            |  71 ++++++++
 tareas/03-en-revision/TASK-056b/revision/peticion-revision-1-rust-wasm-reviewer.md           | 926 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/{02-en-curso => 03-en-revision}/TASK-056b/tarea.md                                    |  13 +-
 5 files changed, 1007 insertions(+), 3 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff e9884e9b7be8c2c9485eb008ab992cd8af06c5f3..HEAD -- ":(literal)crates/tc2/tests/release.rs"
````

````
crates/tc2/tests/release.rs | 32 ++++++++++++++++++++++++++++++++
 1 file changed, 32 insertions(+)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

