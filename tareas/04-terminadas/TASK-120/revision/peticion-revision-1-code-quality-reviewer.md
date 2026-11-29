# Peticion de revision — TASK-120 (ronda 1)

- Tarea: TASK-120 — Seguimiento de F3-2: menores aceptados de tc2 import
- Rama revisada: fix/task-120-seguimiento-de-f3-2-menores-aceptados-de
- Rama base: develop
- Commit revisado (HEAD): 0a9fde1b47e49f84ba2ba8a5039bcf0c1ce3bdbb
- Fecha: 2026-11-29
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-120 (criterios de aceptacion y plan)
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
informe de esta ronda (informe-revision-1-code-quality-reviewer.md), sin borrar la
peticion.

## Contexto permitido

Lee solo esto: el enunciado y el plan de la tarea, y los ficheros de tu parte del diff.
Si necesitas algo mas, leelo y anotalo con su motivo en `## Lecturas fuera del
contexto permitido` de tu informe.

- tareas/03-en-revision/TASK-120/tarea.md
- tareas/03-en-revision/TASK-120/planificacion/
- docs/adr/F1-9-formato-de-tarea-plan-y-especificacion.md

## Commits a revisar (git log develop..HEAD)

````
0a9fde1 fix(TASK-120): resultado y autorrevision
56820e2 fix(TASK-120): menores aceptados de tc2 import
a429f62 chore(TASK-120): tarea en curso
````

## Diff de tu dominio (1 fichero(s) de 8; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/docs/adr/F1-9-formato-de-tarea-plan-y-especificacion.md b/docs/adr/F1-9-formato-de-tarea-plan-y-especificacion.md
index 8df6dd0..1690218 100644
--- a/docs/adr/F1-9-formato-de-tarea-plan-y-especificacion.md
+++ b/docs/adr/F1-9-formato-de-tarea-plan-y-especificacion.md
@@ -531,6 +531,10 @@ nueva, decisión D1 de TASK-029 (aceptada por Carlos con la consigna del
   del esquema estricto (punto 5). Ya no cuenta como clave desconocida.
 - **Lo que no hace**: un import no sincroniza. La tarea ya importada no se
   actualiza aunque su entrada cambie en el fichero; sale en `existentes=`.
+- **Sin cabecera** (TASK-120, D2): además del prefijo `<lote>/`, cuenta
+  como ya importada una tarea de cualquier lote con la misma `<clave>` y el
+  título idéntico, así que renombrar el fichero no duplica. Se recomienda
+  poner `lote:` en la cabecera.
 - **Hito**: es `sprint` (D2 de TASK-029); el «hito de decisiones» de F1-18
   sigue fuera y se conserva como clave desconocida.
````

## Excluido del diff (4 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-120/tarea.md                                                     |  46 ------------------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-120/planificacion/brainstorm/peticion-plan-1.md |   0
 tareas/{01-en-diseno => 02-en-curso}/TASK-120/planificacion/plan-final.md                 |   0
 tareas/02-en-curso/TASK-120/tarea.md                                                      | 132 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 4 files changed, 132 insertions(+), 46 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `descartadas` (crates/tc2/src/alta.rs:390) ~ `descartadas` (crates/tc2/src/estimacion/historico.rs:297)
- `numero` (crates/tc2/src/alta.rs:657) ~ `numero` (crates/tc2/src/estado/pendientes.rs:89), `numero` (crates/tc2/src/seleccion/tabla.rs:156), `numero` (crates/tc2/src/tarea/yaml.rs:197)
- `orden` (crates/tc2/src/importar/mod.rs:311) ~ `orden` (crates/tc2/src/actualizar_cli.rs:138), `orden` (crates/tc2/src/confianza/mod.rs:294), `orden` (crates/tc2/src/desinstalar/mod.rs:478) y 16 mas
- `con_rechazo` (crates/tc2/src/importar/mod.rs:409) ~ `con_rechazo` (crates/tc2/src/ciclo/mod.rs:278)
- `entradas` (crates/tc2/src/importar/mod.rs:567) ~ `Entrada` (crates/tc2/src/alta.rs:31), `Entrada` (crates/tc2/src/confianza/mod.rs:142), `Entrada` (crates/tc2/src/estimacion/forma.rs:86) y 7 mas
- `plan_de` (crates/tc2/src/importar/mod.rs:581) ~ `plan_de` (crates/tc2/src/doctor/capacidades.rs:197), `plan_de` (crates/tc2/src/plan/aprobar.rs:815)
- `con_aviso` (crates/tc2/src/lib.rs:249) ~ `con_avisos` (crates/tc2/src/roadmap/mod.rs:70)

