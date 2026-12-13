# Peticion de revision — TASK-067a (ronda 1)

- Tarea: TASK-067a — catalogo comun y ningun contenido hostil ejecuta codigo (parte a de TASK-067)
- Rama revisada: feature/task-067-f9-5-prueba-de-seguridad
- Rama base: develop
- Commit revisado (HEAD): 149a037c588bde981ae83d755bb16554e5e5ccb7
- Fecha: 2026-12-13
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-067a (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-067a/tarea.md
- tareas/03-en-revision/TASK-067a/planificacion/
- crates/tc2/src/git/estado.rs
- crates/tc2/src/git/puerto.rs
- crates/tc2/tests/actualizar_proyecto.rs
- crates/tc2/tests/agente_git/equipo.rs
- crates/tc2/tests/comun/catalogo.rs
- crates/tc2/tests/comun/mod.rs
- crates/tc2/tests/comun/verificacion.rs
- crates/tc2/tests/inyeccion.rs
- crates/tc2/tests/seguridad.rs
- crates/tc2/tests/verificar.rs

## Commits a revisar (git log develop..HEAD)

````
149a037c update(feature): develop -> feature/task-067-f9-5-prueba-de-seguridad
966a2d25 chore(TASK-067a): autorrevision
f79e3bef feat(TASK-067a): ningun git de tc2 ejecuta hooks; prueba F9-5 de ejecucion
3a95a5f2 chore(TASK-067a): tarea en curso
````

## Diff de tu dominio (10 fichero(s) de 11; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/git/estado.rs b/crates/tc2/src/git/estado.rs
index 7fcc264e..1dea7227 100644
--- a/crates/tc2/src/git/estado.rs
+++ b/crates/tc2/src/git/estado.rs
@@ -793,8 +793,8 @@ mod tests_stdin {
 
     /// Git falso que delega en el real salvo lo que intercepte su guion:
     /// `cmd` en Windows, `sh` en el resto, que van antes de la llamada al
-    /// git real. El subcomando es el quinto argumento (`-c color.ui=never -c
-    /// core.quotepath=false <sub>`).
+    /// git real. El subcomando es el septimo argumento (`-c color.ui=never -c
+    /// core.quotepath=false -c core.hooksPath=/dev/null <sub>`).
     fn git_falso(d: &Path, cmd: &str, sh: &str) -> Git {
         if cfg!(windows) {
             let f = d.join("git-falso.cmd");
@@ -818,8 +818,8 @@ mod tests_stdin {
         let sha = "0123456789012345678901234567890123456789";
         git_falso(
             d,
-            &format!("if \"%5\"==\"hash-object\" (\r\n  echo {sha}\r\n  exit /b 0\r\n)\r\n"),
-            &format!("if [ \"$5\" = hash-object ]; then cat >/dev/null; echo {sha}; exit 0; fi\n"),
+            &format!("if \"%7\"==\"hash-object\" (\r\n  echo {sha}\r\n  exit /b 0\r\n)\r\n"),
+            &format!("if [ \"$7\" = hash-object ]; then cat >/dev/null; echo {sha}; exit 0; fi\n"),
         )
     }
 
@@ -831,8 +831,8 @@ mod tests_stdin {
         let d = repo("leer-blobs");
         let git = git_falso(
             &d,
-            "if \"%5\"==\"cat-file\" (\r\n  >&2 echo.\r\n  >&2 echo fatal: x\r\n  exit /b 1\r\n)\r\n",
-            "if [ \"$5\" = cat-file ]; then cat >/dev/null; printf '\\nfatal: x\\n' >&2; exit 1; fi\n",
+            "if \"%7\"==\"cat-file\" (\r\n  >&2 echo.\r\n  >&2 echo fatal: x\r\n  exit /b 1\r\n)\r\n",
+            "if [ \"$7\" = cat-file ]; then cat >/dev/null; printf '\\nfatal: x\\n' >&2; exit 1; fi\n",
         );
         let i = leer_blobs(&git, &d, "prueba", "HEAD", &["a.md"]).expect_err("cat-file falla");
         assert_eq!(i.resultado, Resultado::Error);
diff --git a/crates/tc2/src/git/puerto.rs b/crates/tc2/src/git/puerto.rs
index 6d363eb1..eadada28 100644
--- a/crates/tc2/src/git/puerto.rs
+++ b/crates/tc2/src/git/puerto.rs
@@ -282,6 +282,13 @@ const ENTORNO_FIJO: [(&str, &str); 6] = [
     ("GIT_EDITOR", "true"),
 ];
 
+/// Ningun git de `tc2` ejecuta hooks (F9-5, TASK-067a): con `core.hooksPath`
+/// en hooks versionados, un PR que los cambia correria con cada commit,
+/// push, worktree o ref que toca `tc2` (`reference-transaction` salta en
+/// cada actualizacion de ref, tambien en un `fetch`). `/dev/null` no tiene
+/// hooks en ningun sistema, y un `-c` gana a `GIT_CONFIG_*` del entorno.
+const SIN_HOOKS: &str = "core.hooksPath=/dev/null";
+
 /// Puerto `Git`: un binario `git` y un registro de cada llamada.
 #[derive(Debug)]
 pub struct Git {
@@ -554,6 +561,7 @@ impl Git {
         let mut cmd = Command::new(&self.binario);
         cmd.current_dir(dir)
             .args(["-c", "color.ui=never", "-c", "core.quotepath=false"])
+            .args(["-c", SIN_HOOKS])
             .arg(sub.nombre())
             .args(args);
         for v in ENTORNO_QUITADO {
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-067a/planificacion/brainstorm/peticion-plan-1.md | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-067a/planificacion/plan-final.md                 | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-067a/tarea.md                                    | 8 +++++++-
 3 files changed, 7 insertions(+), 1 deletion(-)
````

## Tests del diff (8 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/actualizar_proyecto.rs" ":(literal)crates/tc2/tests/agente_git/equipo.rs" ":(literal)crates/tc2/tests/comun/catalogo.rs" ":(literal)crates/tc2/tests/comun/mod.rs" ":(literal)crates/tc2/tests/comun/verificacion.rs" ":(literal)crates/tc2/tests/inyeccion.rs" ":(literal)crates/tc2/tests/seguridad.rs" ":(literal)crates/tc2/tests/verificar.rs"
````

````
crates/tc2/tests/actualizar_proyecto.rs |  66 ++++++++++++++++++++++++++---------
 crates/tc2/tests/agente_git/equipo.rs   |  33 +++++++++---------
 crates/tc2/tests/comun/catalogo.rs      | 115 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 crates/tc2/tests/comun/mod.rs           |   2 ++
 crates/tc2/tests/comun/verificacion.rs  | 202 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 crates/tc2/tests/inyeccion.rs           |  93 +++----------------------------------------------
 crates/tc2/tests/seguridad.rs           | 291 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 crates/tc2/tests/verificar.rs           | 181 +++-------------------------------------------------------------------------------------------
 8 files changed, 685 insertions(+), 298 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

