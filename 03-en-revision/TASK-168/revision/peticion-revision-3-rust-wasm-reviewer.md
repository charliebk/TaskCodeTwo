# Peticion de revision — TASK-168 (ronda 3)

- Tarea: TASK-168 — Regla 4D: Menores de codigo
- Rama revisada: fix/task-168-regla-4d-menores-de-codigo
- Rama base: develop
- Commit revisado (HEAD): 93de8edea235a17028a29629d7fade82dc95b497
- Fecha: 2026-11-29
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-168 (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde 2e23f2b25f17a97b4577315c907a73c5002ce81f (el commit revisado en la ronda anterior)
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
informe de esta ronda (informe-revision-3-rust-wasm-reviewer.md), sin borrar la peticion.

## Contexto permitido

Lee solo esto: el enunciado y el plan de la tarea, y los ficheros de tu parte del diff.
Si necesitas algo mas, leelo y anotalo con su motivo en `## Lecturas fuera del
contexto permitido` de tu informe.

- tareas/03-en-revision/TASK-168/tarea.md
- tareas/03-en-revision/TASK-168/planificacion/
- crates/tc2/tests/cli.rs

## Hallazgos de la ronda 2 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/tests/cli.rs:67 | informe-revision-2-rust-wasm-reviewer.md |

## Commits a revisar (git log 2e23f2b25f17a97b4577315c907a73c5002ce81f..HEAD)

````
93de8ed chore(TASK-168): veredicto ronda 2 y ronda extra
b65ed26 fix(TASK-168): IMP-1 ronda 2, tests/cli.rs fija el uso de guardar con [--json]
9842fc8 chore(TASK-168): peticion de revision ronda 2
````

## Diff desde la ronda anterior (git diff 2e23f2b25f17a97b4577315c907a73c5002ce81f..HEAD)

````diff
(solo cambian tests: ver "Tests del diff" mas abajo)
````

## Excluido del diff (5 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff 2e23f2b25f17a97b4577315c907a73c5002ce81f..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/03-en-revision/TASK-168/revision/informe-revision-1-code-quality-reviewer.md |  54 +++++++++++++++++++++++++++++++--------
 tareas/03-en-revision/TASK-168/revision/informe-revision-1-rust-wasm-reviewer.md    |  51 ++++++++++++++++++++++++++++--------
 tareas/03-en-revision/TASK-168/revision/informe-revision-2-rust-wasm-reviewer.md    |  53 ++++++++++++++++++++++++++++++++++++++
 tareas/03-en-revision/TASK-168/revision/peticion-revision-2-rust-wasm-reviewer.md   | 152 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/03-en-revision/TASK-168/tarea.md                                             |  16 +++++++++++-
 5 files changed, 305 insertions(+), 21 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff 2e23f2b25f17a97b4577315c907a73c5002ce81f..HEAD -- ":(literal)crates/tc2/tests/cli.rs"
````

````
crates/tc2/tests/cli.rs | 2 +-
 1 file changed, 1 insertion(+), 1 deletion(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

