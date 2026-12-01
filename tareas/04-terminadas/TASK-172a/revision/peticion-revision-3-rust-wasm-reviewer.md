# Peticion de revision — TASK-172a (ronda 3)

- Tarea: TASK-172a — pausa con worktree, push, nota y reanudar (parte a de TASK-172)
- Rama revisada: feature/task-172-f3-14-parar-una-tarea-guardando-todos-su
- Rama base: develop
- Commit revisado (HEAD): e61decf6120a06cd97e5bb411ed8518fc877e170
- Fecha: 2026-12-01
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-172a (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde 49b987ac0a6fd668e7187850ab4f375618306dcd (el commit revisado en la ronda anterior)
- Alcance: verificacion acotada al diff de las correcciones (motivo: la ronda anterior pidio cambios (6 hallazgo(s)))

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

- tareas/03-en-revision/TASK-172a/tarea.md
- tareas/03-en-revision/TASK-172a/planificacion/
- crates/tc2/src/git/guardar.rs
- crates/tc2/src/git/mod.rs

## Hallazgos de la ronda 2 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

Tus 1 hallazgo(s) MENOR de la ronda 2 no estan en la tabla: los comprueba quien coordina. No los revises de nuevo, ni el resto de la rama.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/git/guardar.rs:108 | informe-revision-2-rust-wasm-reviewer.md |
| IMP-2 | IMPORTANTE | corregido | crates/tc2/src/ciclo/mod.rs:392 | informe-revision-2-rust-wasm-reviewer.md |
| IMP-3 | IMPORTANTE | corregido | crates/tc2/tests/ciclo.rs:1003 | informe-revision-2-rust-wasm-reviewer.md |
| IMP-4 | IMPORTANTE | corregido | crates/tc2/src/git/guardar.rs:112 | informe-revision-2-rust-wasm-reviewer.md |

## Commits a revisar (git log 49b987ac0a6fd668e7187850ab4f375618306dcd..HEAD)

````
e61decf6 docs(TASK-172a): ronda 2, estado de los hallazgos y ronda extra 3
32bf36c7 fix(TASK-172a): ronda 2, secrets solo cuenta como carpeta de secretos en la raiz
fb4657c1 chore(TASK-172a): peticion de revision ronda 2
````

## Diff desde la ronda anterior (git diff 49b987ac0a6fd668e7187850ab4f375618306dcd..HEAD)

````diff
diff --git a/crates/tc2/src/git/guardar.rs b/crates/tc2/src/git/guardar.rs
index f0979e7c..6cd3da42 100644
--- a/crates/tc2/src/git/guardar.rs
+++ b/crates/tc2/src/git/guardar.rs
@@ -69,7 +69,12 @@ pub const PATRONES_SECRETO: &[&str] = &[
 /// Carpetas cuyo contenido [`guardar_todo`] no publica nunca: casan con
 /// cualquier componente de directorio de la ruta (no con el nombre del
 /// fichero), sin distinguir mayusculas. Las excepciones no valen dentro.
-pub const DIRECTORIOS_SECRETO: &[&str] = &[".env", ".aws", ".ssh", ".gnupg", "secrets"];
+pub const DIRECTORIOS_SECRETO: &[&str] = &[".env", ".aws", ".ssh", ".gnupg"];
+
+/// Carpetas de secretos que solo cuentan en la raiz del repositorio: un
+/// `secrets/` arriba del todo guarda secretos, pero `src/secrets/mod.rs` es
+/// codigo (IMP-4 de la ronda 2 de TASK-172a).
+pub const DIRECTORIOS_SECRETO_RAIZ: &[&str] = &["secrets"];
 
 /// Nombres sin secretos que casan con [`PATRONES_SECRETO`] y si se guardan:
 /// plantillas de `.env` y claves publicas (`*.pub`). Misma forma que los
@@ -109,7 +114,11 @@ fn es_secreto(ruta: &str) -> bool {
     let ruta = ruta.to_lowercase();
     let mut partes: Vec<&str> = ruta.split('/').collect();
     let nombre = partes.pop().unwrap_or_default();
-    if partes.iter().any(|d| DIRECTORIOS_SECRETO.contains(d)) {
+    if partes.iter().any(|d| DIRECTORIOS_SECRETO.contains(d))
+        || partes
+            .first()
+            .is_some_and(|d| DIRECTORIOS_SECRETO_RAIZ.contains(d))
+    {
         return true;
     }
     !EXCEPCIONES_SECRETO.iter().any(|p| casa(p, nombre))
@@ -406,8 +415,8 @@ fn relativa_a_la_raiz(prefijo: &str, ruta: &str) -> Option<String> {
 #[cfg(test)]
 mod tests {
     use super::{
-        DIRECTORIOS_SECRETO, EXCEPCIONES_SECRETO, PATRONES_SECRETO, casa, entradas_con_origen,
-        es_secreto, relativa_a_la_raiz,
+        DIRECTORIOS_SECRETO, DIRECTORIOS_SECRETO_RAIZ, EXCEPCIONES_SECRETO, PATRONES_SECRETO, casa,
+        entradas_con_origen, es_secreto, relativa_a_la_raiz,
     };
 
     /// Un nombre de ejemplo que casa con `patron`: cada `*` por `x` (y, si
@@ -448,6 +457,12 @@ mod tests {
                 assert!(es_secreto(&dentro), "{d}: {dentro}");
             }
         }
+        for d in DIRECTORIOS_SECRETO_RAIZ {
+            assert!(es_secreto(&format!("{d}/db.txt")), "{d}");
+            assert!(es_secreto(&format!("{}/x", d.to_uppercase())), "{d}");
+            assert!(!es_secreto(&format!("src/{d}/mod.rs")), "{d}");
+            assert!(!es_secreto(&format!("crates/a/{d}/b.rs")), "{d}");
+        }
         for p in EXCEPCIONES_SECRETO {
             for e in ejemplos(p) {
                 assert!(!es_secreto(&e), "{p}: {e}");
diff --git a/crates/tc2/src/git/mod.rs b/crates/tc2/src/git/mod.rs
index 74567a46..5e77df2c 100644
--- a/crates/tc2/src/git/mod.rs
+++ b/crates/tc2/src/git/mod.rs
@@ -24,7 +24,8 @@ mod worktree;
 pub use diff::{diff_tarea, ficheros_de_rama};
 pub use estado::{Cambio, Sello};
 pub use guardar::{
-    DIRECTORIOS_SECRETO, EXCEPCIONES_SECRETO, PATRONES_SECRETO, TAMANO_MAX, guardar, guardar_todo,
+    DIRECTORIOS_SECRETO, DIRECTORIOS_SECRETO_RAIZ, EXCEPCIONES_SECRETO, PATRONES_SECRETO,
+    TAMANO_MAX, guardar, guardar_todo,
 };
 pub use puerto::{ErrorGit, Git, PREFIJO_REFS_PROPIAS, SalidaCruda, SalidaGit, Subcomando};
 pub use rama::{
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff 49b987ac0a6fd668e7187850ab4f375618306dcd..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/03-en-revision/TASK-172a/revision/informe-revision-2-rust-wasm-reviewer.md  | 125 +++++++++++++++++++++
 tareas/03-en-revision/TASK-172a/revision/peticion-revision-2-rust-wasm-reviewer.md | 671 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/03-en-revision/TASK-172a/tarea.md                                           |   9 +-
 3 files changed, 804 insertions(+), 1 deletion(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

