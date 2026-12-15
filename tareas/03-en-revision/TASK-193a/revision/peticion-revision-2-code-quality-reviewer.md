# Peticion de revision — TASK-193a (ronda 2)

- Tarea: TASK-193a — manifiestos, test xtask y ensayo con la forma real (parte a de TASK-193)
- Rama revisada: feature/task-193-plugin-instalable-desde-el-marketplace-n
- Rama base: develop
- Commit revisado (HEAD): dd8bf8cb0f3518e1e8c2e85fcb7cfe2946602798
- Fecha: 2026-12-15
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-193a (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde b420b4c9518fb1cb8e5caa88b4f5d5bbcdfed103 (el commit revisado en la ronda anterior)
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
informe de esta ronda (informe-revision-2-code-quality-reviewer.md), sin borrar la peticion.

## Contexto permitido

Lee solo esto: el enunciado y el plan de la tarea, y los ficheros de tu parte del diff.
Si necesitas algo mas, leelo y anotalo con su motivo en `## Lecturas fuera del
contexto permitido` de tu informe.

- tareas/03-en-revision/TASK-193a/tarea.md
- tareas/03-en-revision/TASK-193a/planificacion/
- crates/tc2/tests/plugin.rs

## Hallazgos de la ronda 1 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

Tus 2 hallazgo(s) MENOR de la ronda 1 no estan en la tabla: los comprueba quien coordina. No los revises de nuevo, ni el resto de la rama.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | tareas/00-planificadas/TASK-193b/tarea.md (criterios) y .claude-plugin/marketplace.json | informe-revision-1-code-quality-reviewer.md |

## Commits a revisar (git log b420b4c9518fb1cb8e5caa88b4f5d5bbcdfed103..HEAD)

````
dd8bf8cb chore(TASK-193a): estado de la ronda 1 y autorrevision
70d13e85 fix(TASK-193a): ronda 1, nombre del marketplace en el test y pasos del tag en la 193b
ded2c25f chore(TASK-193a): peticion de revision ronda 1
````

## Diff desde la ronda anterior (git diff b420b4c9518fb1cb8e5caa88b4f5d5bbcdfed103..HEAD)

````diff
(solo cambian tests: ver "Tests del diff" mas abajo)
````

## Excluido del diff (12 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff b420b4c9518fb1cb8e5caa88b4f5d5bbcdfed103..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/00-planificadas/TASK-193b/tarea.md                                                                       |   4 ++-
 tareas/{02-en-curso => 03-en-revision}/TASK-193a/planificacion/brainstorm/peticion-brainstorm-arquitectura-1.md |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-193a/planificacion/brainstorm/peticion-brainstorm-riesgos-1.md      |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-193a/planificacion/brainstorm/peticion-unificador-1.md              |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-193a/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md   |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-193a/planificacion/brainstorm/salida-brainstorm-riesgos-1.md        |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-193a/planificacion/plan-final.md                                    |   0
 tareas/03-en-revision/TASK-193a/revision/informe-revision-1-code-quality-reviewer.md                            |  61 +++++++++++++++++++++++++++++++
 tareas/03-en-revision/TASK-193a/revision/informe-revision-1-rust-wasm-reviewer.md                               |  48 +++++++++++++++++++++++++
 tareas/03-en-revision/TASK-193a/revision/peticion-revision-1-code-quality-reviewer.md                           | 158 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/03-en-revision/TASK-193a/revision/peticion-revision-1-rust-wasm-reviewer.md                              |  91 ++++++++++++++++++++++++++++++++++++++++++++++
 tareas/{02-en-curso => 03-en-revision}/TASK-193a/tarea.md                                                       |  15 +++++---
 12 files changed, 372 insertions(+), 5 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff b420b4c9518fb1cb8e5caa88b4f5d5bbcdfed103..HEAD -- ":(literal)crates/tc2/tests/plugin.rs"
````

````
crates/tc2/tests/plugin.rs | 5 +++++
 1 file changed, 5 insertions(+)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

