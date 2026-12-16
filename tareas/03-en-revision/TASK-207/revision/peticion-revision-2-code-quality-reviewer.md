# Peticion de revision — TASK-207 (ronda 2)

- Tarea: TASK-207 — el lote no integra con la verificacion en rojo
- Rama revisada: fix/task-207-el-lote-no-integra-con-la-verificacion-e
- Rama base: develop
- Commit revisado (HEAD): 26480450b91db04da429f60015b0f0e301cd9c61
- Fecha: 2026-12-16
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-207 (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde 89230d36a11699cd265df1b176dfa4c6dcb0a67a (el commit revisado en la ronda anterior)
- Alcance: verificacion acotada al diff de las correcciones (motivo: la ronda anterior pidio cambios (8 hallazgo(s)))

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
informe de esta ronda (informe-revision-2-code-quality-reviewer.md), sin borrar la peticion.

## Contexto permitido

Lee solo esto: el enunciado y el plan de la tarea, y los ficheros de tu parte del diff.
Si necesitas algo mas, leelo y anotalo con su motivo en `## Lecturas fuera del
contexto permitido` de tu informe.

- tareas/03-en-revision/TASK-207/tarea.md
- tareas/03-en-revision/TASK-207/planificacion/
- crates/tc2/src/lote/mod.rs
- crates/tc2/tests/lote.rs

## Hallazgos de la ronda 1 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| H1 | IMPORTANTE | corregido | crates/tc2/tests/lote.rs | informe-revision-1-code-quality-reviewer.md |

## Commits a revisar (git log 89230d36a11699cd265df1b176dfa4c6dcb0a67a..HEAD)

````
26480450 fix(TASK-207): MEN-1 la espera de verificacion no cuenta como integrada en el progreso
5b8c1749 test(TASK-207): H1 sin origen o sin leer la verificacion el lote para sin integrar
17b0e420 chore(TASK-207): peticion de revision ronda 1
````

## Diff desde la ronda anterior (git diff 89230d36a11699cd265df1b176dfa4c6dcb0a67a..HEAD)

````diff
diff --git a/crates/tc2/src/lote/mod.rs b/crates/tc2/src/lote/mod.rs
index 220bee45..33e0a216 100644
--- a/crates/tc2/src/lote/mod.rs
+++ b/crates/tc2/src/lote/mod.rs
@@ -725,7 +725,11 @@ impl<'a> Lote<'a> {
         });
         let hecho = match que {
             QueProgreso::Escribir => {
-                let recien = (etapa == "integrar").then(|| i.valor("tarea")).flatten();
+                // Solo una integracion hecha: la espera de `verificacion`
+                // tambien es `etapa=integrar` (MEN-1 de TASK-207).
+                let recien = (etapa == "integrar" && i.resultado == Resultado::Ok)
+                    .then(|| i.valor("tarea"))
+                    .flatten();
                 self.escribir_progreso(recien)
             }
             QueProgreso::Borrar => {
````

## Excluido del diff (7 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff 89230d36a11699cd265df1b176dfa4c6dcb0a67a..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{02-en-curso => 03-en-revision}/TASK-207/planificacion/brainstorm/peticion-plan-1.md |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-207/planificacion/plan-final.md                 |   0
 tareas/03-en-revision/TASK-207/revision/informe-revision-1-code-quality-reviewer.md         |  28 +++++++++++
 tareas/03-en-revision/TASK-207/revision/informe-revision-1-rust-wasm-reviewer.md            |  28 +++++++++++
 tareas/03-en-revision/TASK-207/revision/peticion-revision-1-code-quality-reviewer.md        |  90 +++++++++++++++++++++++++++++++++++
 tareas/03-en-revision/TASK-207/revision/peticion-revision-1-rust-wasm-reviewer.md           | 262 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/{02-en-curso => 03-en-revision}/TASK-207/tarea.md                                    |   6 ++-
 7 files changed, 412 insertions(+), 2 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff 89230d36a11699cd265df1b176dfa4c6dcb0a67a..HEAD -- ":(literal)crates/tc2/tests/lote.rs"
````

````
crates/tc2/tests/lote.rs | 50 ++++++++++++++++++++++++++++++++++++++++++++++----
 1 file changed, 46 insertions(+), 4 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

