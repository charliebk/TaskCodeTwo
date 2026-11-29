# Peticion de revision — TASK-168 (ronda 2)

- Tarea: TASK-168 — Regla 4D: Menores de codigo
- Rama revisada: fix/task-168-regla-4d-menores-de-codigo
- Rama base: develop
- Commit revisado (HEAD): 2e23f2b25f17a97b4577315c907a73c5002ce81f
- Fecha: 2026-11-29
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-168 (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde 36dfe528739c40e9155f124a46abb3f48b36693a (el commit revisado en la ronda anterior)
- Alcance: verificacion acotada al diff de las correcciones (motivo: la ronda anterior pidio cambios (1 hallazgo(s)))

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

- tareas/03-en-revision/TASK-168/tarea.md
- tareas/03-en-revision/TASK-168/planificacion/
- crates/tc2/src/contrato.rs
- crates/tc2/src/i18n/catalogo/cli.rs
- crates/tc2/tests/git_binario.rs

## Hallazgos de la ronda 1 pendientes de verificar

No tienes hallazgos pendientes propios: recibes esta ronda porque la correccion
toca ficheros de tu dominio. Revisa en el diff de esta ronda lo que la correccion
cambia en tu terreno y si abre un fallo.

## Commits a revisar (git log 36dfe528739c40e9155f124a46abb3f48b36693a..HEAD)

````
2e23f2b fix(TASK-168): MEN-1 USO_GUARDAR muestra [--json] como las demas ordenes
bcb1f3d chore(TASK-168): peticion de revision ronda 1
````

## Diff desde la ronda anterior (git diff 36dfe528739c40e9155f124a46abb3f48b36693a..HEAD)

````diff
diff --git a/crates/tc2/src/contrato.rs b/crates/tc2/src/contrato.rs
index f98471e..34fe65f 100644
--- a/crates/tc2/src/contrato.rs
+++ b/crates/tc2/src/contrato.rs
@@ -487,8 +487,14 @@ mod tests {
             assert_eq!(es.codigo, en.codigo);
             assert_eq!(es.codigo, 2);
             // stderr cambia con el idioma y no con --json.
-            assert_eq!(es.stderr, "uso: guardar \"<mensaje>\" <rutas...>\n");
-            assert_eq!(en.stderr, "usage: guardar \"<message>\" <paths...>\n");
+            assert_eq!(
+                es.stderr,
+                "uso: guardar \"<mensaje>\" <rutas...> [--json]\n"
+            );
+            assert_eq!(
+                en.stderr,
+                "usage: guardar \"<message>\" <paths...> [--json]\n"
+            );
             if json {
                 assert!(es.stdout.contains("\"diagnostico\":\"uso: guardar"));
                 assert!(en.stdout.contains("\"diagnostico\":\"usage: guardar"));
diff --git a/crates/tc2/src/i18n/catalogo/cli.rs b/crates/tc2/src/i18n/catalogo/cli.rs
index 4a28e69..60e3c94 100644
--- a/crates/tc2/src/i18n/catalogo/cli.rs
+++ b/crates/tc2/src/i18n/catalogo/cli.rs
@@ -26,8 +26,8 @@ crate::i18n::textos! {
         en: "cannot read the current folder: {error}",
     }
     USO_GUARDAR {
-        es: "uso: guardar \"<mensaje>\" <rutas...>",
-        en: "usage: guardar \"<message>\" <paths...>",
+        es: "uso: guardar \"<mensaje>\" <rutas...> [--json]",
+        en: "usage: guardar \"<message>\" <paths...> [--json]",
     }
     USO_ACTUALIZAR_RAMA {
         es: "uso: actualizar-rama [--json]",
````

## Excluido del diff (7 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff 36dfe528739c40e9155f124a46abb3f48b36693a..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{02-en-curso => 03-en-revision}/TASK-168/planificacion/brainstorm/peticion-plan-1.md |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-168/planificacion/plan-final.md                 |   0
 tareas/03-en-revision/TASK-168/revision/informe-revision-1-code-quality-reviewer.md         |  28 ++++
 tareas/03-en-revision/TASK-168/revision/informe-revision-1-rust-wasm-reviewer.md            |  28 ++++
 tareas/03-en-revision/TASK-168/revision/peticion-revision-1-code-quality-reviewer.md        | 115 +++++++++++++
 tareas/03-en-revision/TASK-168/revision/peticion-revision-1-rust-wasm-reviewer.md           | 889 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/{02-en-curso => 03-en-revision}/TASK-168/tarea.md                                    |   7 +-
 7 files changed, 1065 insertions(+), 2 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff 36dfe528739c40e9155f124a46abb3f48b36693a..HEAD -- ":(literal)crates/tc2/tests/git_binario.rs"
````

````
crates/tc2/tests/git_binario.rs | 5 ++++-
 1 file changed, 4 insertions(+), 1 deletion(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

