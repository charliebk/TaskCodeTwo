# Peticion de revision — TASK-066b (ronda 2)

- Tarea: TASK-066b — recorrido, fases de altas, toma y tablero (parte b de TASK-066)
- Rama revisada: feature/task-066-f9-4-suite-e2e-del-flujo-con-dos-persona
- Rama base: develop
- Commit revisado (HEAD): 548bb533413c193de9b5762a0f8fc15497327f15
- Fecha: 2026-12-12
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-066b (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde ae66db0970e11f892cd8d51ca16d24c20e9a58b5 (el commit revisado en la ronda anterior)
- Alcance: verificacion acotada al diff de las correcciones (motivo: la ronda anterior pidio cambios (2 hallazgo(s)))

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

- tareas/03-en-revision/TASK-066b/tarea.md
- tareas/03-en-revision/TASK-066b/planificacion/
- crates/tc2/src/estado/transaccion.rs
- crates/tc2/tests/estado_bordes.rs

## Hallazgos de la ronda 1 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

Tus 1 hallazgo(s) MENOR de la ronda 1 no estan en la tabla: los comprueba quien coordina. No los revises de nuevo, ni el resto de la rama.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/tests/equipo.rs:88-121 (fase_altas, asercion de IDs) | informe-revision-1-rust-wasm-reviewer.md |

## Commits a revisar (git log ae66db0970e11f892cd8d51ca16d24c20e9a58b5..HEAD)

````
548bb533 chore(TASK-066b): estados de la ronda 1 y autorrevision de la correccion
f592e77c fix(TASK-066b): un push al dia de un commit identico ajeno se reintenta (IMP-1 y MEN-1 de la ronda 1)
f7c48511 chore(TASK-066b): peticion de revision ronda 1
````

## Diff desde la ronda anterior (git diff ae66db0970e11f892cd8d51ca16d24c20e9a58b5..HEAD)

````diff
diff --git a/crates/tc2/src/estado/transaccion.rs b/crates/tc2/src/estado/transaccion.rs
index 617bfd28..e1c81199 100644
--- a/crates/tc2/src/estado/transaccion.rs
+++ b/crates/tc2/src/estado/transaccion.rs
@@ -438,7 +438,12 @@ fn intento(
 
     let p = publicar(git, principal, OP, &format!("{sha}:refs/heads/{RAMA}"), &[])?;
     match p.resultado {
-        Resultado::Ok | Resultado::SinCambios => {
+        // «up to date»: el remoto ya tenia este commit, construido byte a
+        // byte igual por otro clon (misma base, cambio, autor y segundo).
+        // Lo publicado es su escritura, no la nuestra: se reintenta sobre
+        // ella (TASK-066b, RR-12: dos altas no se quedan en una).
+        Resultado::SinCambios => Ok(Intento::Reintentar),
+        Resultado::Ok => {
             // Publicado: lo de `origin` es lo que se acaba de escribir, asi que
             // el clon esta sincronizado ahora (C5 de TASK-079: tambien el
             // primer `new` de un remoto sin rama de estado, cuyo `fetch` no
````

## Excluido del diff (5 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff ae66db0970e11f892cd8d51ca16d24c20e9a58b5..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{02-en-curso => 03-en-revision}/TASK-066b/planificacion/brainstorm/peticion-plan-1.md |  0
 tareas/{02-en-curso => 03-en-revision}/TASK-066b/planificacion/plan-final.md                 |  0
 tareas/03-en-revision/TASK-066b/revision/informe-revision-1-rust-wasm-reviewer.md            | 42 ++++++++++++++++++++++++++++++++++++++++++
 tareas/03-en-revision/TASK-066b/revision/peticion-revision-1-rust-wasm-reviewer.md           | 96 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/{02-en-curso => 03-en-revision}/TASK-066b/tarea.md                                    | 11 ++++++++---
 5 files changed, 146 insertions(+), 3 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff ae66db0970e11f892cd8d51ca16d24c20e9a58b5..HEAD -- ":(literal)crates/tc2/tests/estado_bordes.rs"
````

````
crates/tc2/tests/estado_bordes.rs | 60 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++-
 1 file changed, 59 insertions(+), 1 deletion(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

