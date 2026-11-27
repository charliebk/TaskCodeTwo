# Peticion de revision — TASK-160 (ronda 2)

- Tarea: TASK-160 — Regla 4D: tests/comun, lanzadores y fotos
- Rama revisada: fix/task-160-regla-4d-tests-comun-lanzadores-y-fotos
- Rama base: develop
- Commit revisado (HEAD): ccafeb2c06a806286035c7ca0f62a8f73580ee56
- Fecha: 2026-11-27
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-160 (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde 9099afd91091c46e71927364ce31d10bd439535a (el commit revisado en la ronda anterior)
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

- tareas/03-en-revision/TASK-160/tarea.md
- tareas/03-en-revision/TASK-160/planificacion/
- crates/tc2/tests/aprobar.rs
- crates/tc2/tests/comun/lanzador.rs
- crates/tc2/tests/comun/mod.rs
- crates/tc2/tests/comun/remoto.rs
- crates/tc2/tests/doctor.rs
- crates/tc2/tests/estimacion.rs
- crates/tc2/tests/frescura.rs
- crates/tc2/tests/importar.rs
- crates/tc2/tests/progreso.rs
- crates/tc2/tests/recursos.rs
- crates/tc2/tests/roadmap.rs
- crates/tc2/tests/siguiente.rs
- crates/tc2/tests/soporte.rs
- crates/tc2/tests/tablero.rs

## Hallazgos de la ronda 1 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/tests/tablero.rs:37 | informe-revision-1-rust-wasm-reviewer.md |

## Commits a revisar (git log 9099afd91091c46e71927364ce31d10bd439535a..HEAD)

````
ccafeb2 fix(TASK-160): IMP-1 comun::correr y entorno con pares
2fd156c chore(TASK-160): peticion de revision ronda 1
````

## Diff desde la ronda anterior (git diff 9099afd91091c46e71927364ce31d10bd439535a..HEAD)

````diff
(solo cambian tests: ver "Tests del diff" mas abajo)
````

## Excluido del diff (5 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff 9099afd91091c46e71927364ce31d10bd439535a..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{02-en-curso => 03-en-revision}/TASK-160/planificacion/brainstorm/peticion-plan-1.md |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-160/planificacion/plan-final.md                 |   0
 tareas/03-en-revision/TASK-160/revision/informe-revision-1-rust-wasm-reviewer.md            |  28 ++++++++++++++++
 tareas/03-en-revision/TASK-160/revision/peticion-revision-1-rust-wasm-reviewer.md           | 183 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/{02-en-curso => 03-en-revision}/TASK-160/tarea.md                                    |   7 ++--
 5 files changed, 216 insertions(+), 2 deletions(-)
````

## Tests del diff (14 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff 9099afd91091c46e71927364ce31d10bd439535a..HEAD -- ":(literal)crates/tc2/tests/aprobar.rs" ":(literal)crates/tc2/tests/comun/lanzador.rs" ":(literal)crates/tc2/tests/comun/mod.rs" ":(literal)crates/tc2/tests/comun/remoto.rs" ":(literal)crates/tc2/tests/doctor.rs" ":(literal)crates/tc2/tests/estimacion.rs" ":(literal)crates/tc2/tests/frescura.rs" ":(literal)crates/tc2/tests/importar.rs" ":(literal)crates/tc2/tests/progreso.rs" ":(literal)crates/tc2/tests/recursos.rs" ":(literal)crates/tc2/tests/roadmap.rs" ":(literal)crates/tc2/tests/siguiente.rs" ":(literal)crates/tc2/tests/soporte.rs" ":(literal)crates/tc2/tests/tablero.rs"
````

````
crates/tc2/tests/aprobar.rs        |  7 +++----
 crates/tc2/tests/comun/lanzador.rs | 20 ++++++++++++++++++++
 crates/tc2/tests/comun/mod.rs      |  3 ++-
 crates/tc2/tests/comun/remoto.rs   |  6 ++----
 crates/tc2/tests/doctor.rs         |  3 +--
 crates/tc2/tests/estimacion.rs     | 43 +++++++++++++++++++------------------------
 crates/tc2/tests/frescura.rs       | 61 ++++++++++++++++++++++++++++---------------------------------
 crates/tc2/tests/importar.rs       |  2 +-
 crates/tc2/tests/progreso.rs       | 52 +++++++++++++++++++++++++++-------------------------
 crates/tc2/tests/recursos.rs       |  2 +-
 crates/tc2/tests/roadmap.rs        | 23 +++++++++--------------
 crates/tc2/tests/siguiente.rs      |  7 +++----
 crates/tc2/tests/soporte.rs        | 29 +++++++++++++++++++++++++++++
 crates/tc2/tests/tablero.rs        |  9 ++++-----
 14 files changed, 149 insertions(+), 118 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

