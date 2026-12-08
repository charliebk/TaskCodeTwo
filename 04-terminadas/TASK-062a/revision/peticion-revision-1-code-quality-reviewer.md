# Peticion de revision — TASK-062a (ronda 1)

- Tarea: TASK-062a — referencia generada y ayuda en el terminal (parte a de TASK-062)
- Rama revisada: feature/task-062-f8-5-guia-de-una-pagina-y-referencia-gen
- Rama base: develop
- Commit revisado (HEAD): f98f83c986daa5161b534129c780e83a1cf6f3d2
- Fecha: 2026-12-08
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-062a (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-062a/tarea.md
- tareas/03-en-revision/TASK-062a/planificacion/
- .gitattributes
- docs/referencia.en.md
- docs/referencia.md

## Commits a revisar (git log develop..HEAD)

````
f98f83c9 chore(TASK-062a): constancia de autorrevision
25020ee7 fix(TASK-062a): --help y -h son alias completos de ayuda
4ca824ca chore(TASK-062a): autorrevision 4D
c161a40b feat(TASK-062a): referencia generada desde el catalogo y orden ayuda
3249c88d chore(TASK-062a): tarea en curso
````

## Diff de tu dominio (3 fichero(s) de 31; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/.gitattributes b/.gitattributes
index c0b51f7d..0fde906b 100644
--- a/.gitattributes
+++ b/.gitattributes
@@ -12,6 +12,9 @@ Cargo.lock text eol=lf
 # Esquema publicado de la configuracion (F2-7): se compara byte a byte con
 # el que genera el codigo.
 crates/tc2/esquemas/*.json text eol=lf
+# Referencia de ordenes (F8-5): se compara byte a byte con la que genera
+# `tc2::referencia`.
+docs/referencia*.md text eol=lf
 # Evidencia de mediciones (TASK-113): se compara por sha256 con el original.
 docs/mediciones/** -text
 # Salidas de referencia del ROADMAP (TASK-031): mezclan CRLF (zona manual)
diff --git a/docs/referencia.en.md b/docs/referencia.en.md
new file mode 100644
index 00000000..b15daea5
--- /dev/null
+++ b/docs/referencia.en.md
@@ -0,0 +1,341 @@
+# tc2 reference
+
+<!-- Generated from the tc2 catalog (tc2::referencia): do not edit it by hand. Regenerate it with TC2_ESCRIBIR_REFERENCIA=1 cargo test -p tc2 --test referencia. -->
+
+All the tc2 commands. In the terminal, tc2 ayuda <command> gives the same.
+
+| Command | What it does |
+|---|---|
+| [`actualizar`](#actualizar) | Updates tc2 itself to the latest or to the given version. |
+| [`actualizar-rama`](#actualizar-rama) | Brings the new changes of its base into the task branch. |
+| [`approve`](#approve) | Approves the plan of a task or asks for changes; also approves a milestone. |
+| [`auto`](#auto) | Takes a task through its whole cycle in automatic mode, stopping at the human gates. |
+| [`ayuda`](#ayuda) | Lists the tc2 commands or explains one; it is the same as docs/referencia.en.md. |
+| [`board`](#board) | Shows the task board by state. |
+| [`compatible`](#compatible) | Says whether this tc2 supports a range of protocol versions. |
+| [`confiar`](#confiar) | Trusts a command from the repo configuration so tc2 can run it. |
+| [`descartar`](#descartar) | Discards a task with its reason, without deleting it. |
+| [`desinstalar`](#desinstalar) | Removes tc2 from the machine or the project; with --simular it only shows the plan. |
+| [`doctor`](#doctor) | Checks that the machine and the project are ready to work. |
+| [`espejo`](#espejo) | Copies the board into a platform issue for people who do not use tc2. |
+| [`estimar`](#estimar) | Estimates the duration of a task or measures the error of its estimate. |
+| [`finish`](#finish) | Merges the task PR if its gates are green and marks the task as finished. |
+| [`guardar`](#guardar) | Commits the given paths with their message. |
+| [`hallazgos`](#hallazgos) | Peer review tools: validates, groups and summarizes findings. |
+| [`identidad`](#identidad) | Says which GitHub or GitLab account you work with. |
+| [`import`](#import) | Creates several tasks from a file. |
+| [`init`](#init) | Prepares the project to work with tc2; with --simular it only shows the plan. |
+| [`liberar`](#liberar) | Releases an assigned task so someone else can take it. |
+| [`lote`](#lote) | Chains several tasks in automatic mode with a token or time budget. |
+| [`metricas`](#metricas) | Measures time per phase, rounds, findings and tokens per task and per version. |
+| [`new`](#new) | Creates a task with its title, goal and criteria. |
+| [`next`](#next) | Says which task is ready to start, by dependencies and priority. |
+| [`pausa`](#pausa) | Pauses a task in progress and saves a note to resume it. |
+| [`plan`](#plan) | Opens the design phase of a task and saves its plan. |
+| [`reanudar`](#reanudar) | Resumes a paused task. |
+| [`reasignar`](#reasignar) | Hands a task over to another person. |
+| [`release`](#release) | Publishes a version: opens and merges the develop to main PR with its notes. |
+| [`review`](#review) | Pushes the task branch and opens its PR for review. |
+| [`revisoras`](#revisoras) | Picks the reviewers that apply to the changed paths. |
+| [`roadmap`](#roadmap) | Shows the order of the tasks by dependencies, for the whole team. |
+| [`seleccion`](#seleccion) | Shows the roles that apply to a task, without writing anything. |
+| [`start`](#start) | Takes a task and opens its branch. |
+| [`status`](#status) | Summarizes the state of the project in a few lines. |
+| [`verificar`](#verificar) | Runs the project verification with the given profile. |
+| [`version`](#version) | Shows the installed tc2 version and the data of its executable. |
+
+## actualizar
+
+Updates tc2 itself to the latest or to the given version.
+
+```text
+tc2 actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json] (updating a project, without --cli, comes with F9-2)
+```
+
+## actualizar-rama
+
+Brings the new changes of its base into the task branch.
+
+```text
+tc2 actualizar-rama [--json]
+```
+
+## approve
+
+Approves the plan of a task or asks for changes; also approves a milestone.
+
+```text
+tc2 approve [--json] TASK-NNN [--pedir-cambios <file>] | approve [--json] --hito <n>
+```
+
+## auto
+
+Takes a task through its whole cycle in automatic mode, stopping at the human gates.
+
+```text
+tc2 auto [--json] TASK-NNN
+```
+
+## ayuda
+
+Lists the tc2 commands or explains one; it is the same as docs/referencia.en.md.
+
+```text
+tc2 ayuda [--json] [<command>]
+```
+
+## board
+
+Shows the task board by state.
+
+```text
+tc2 board [--sin-plataforma] [--json]
+```
+
+## compatible
+
+Says whether this tc2 supports a range of protocol versions.
+
+```text
+tc2 compatible [--json] --protocolo <A-B> (A and B integers, A <= B)
+```
+
+## confiar
+
+Trusts a command from the repo configuration so tc2 can run it.
+
+```text
+tc2 confiar [--json] <key>
+```
+
+## descartar
+
+Discards a task with its reason, without deleting it.
+
+```text
+tc2 descartar [--json] TASK-NNN "<reason>"
+```
+
+## desinstalar
+
+Removes tc2 from the machine or the project; with --simular it only shows the plan.
+
+```text
+tc2 desinstalar (--maquina | --proyecto) [--simular] [--config] [--borrar-tareas <branch>] [--json]; --config and --borrar-tareas only with --proyecto
+```
+
+## doctor
+
+Checks that the machine and the project are ready to work.
+
+```text
+tc2 doctor [--recursos] [--json]
+```
+
+## espejo
+
+Copies the board into a platform issue for people who do not use tc2.
+
+```text
+tc2 espejo [--json]
+```
+
+## estimar
+
+Estimates the duration of a task or measures the error of its estimate.
+
+```text
+tc2 estimar [--json] [TASK-NNN | --error TASK-NNN]
+```
+
+## finish
+
+Merges the task PR if its gates are green and marks the task as finished.
+
+```text
+tc2 finish [--json] TASK-NNN
+```
+
+## guardar
+
+Commits the given paths with their message.
+
+```text
+tc2 guardar "<message>" <paths...> [--json]
+```
+
+## hallazgos
+
+Peer review tools: validates, groups and summarizes findings.
+
+```text
+tc2 hallazgos [--json] validar --respuesta <file> --diff <file> --revisora <id> [--informe <report.json>] [--abiertos <open.json>] [--salida <output.json>] [--resumen <output.md>] [--prosa <output.md>] | hallazgos [--json] veredicto --salida <folder> [--hallazgos <validar-output.json>]... [--extra <lines.txt>] [--ronda <ronda.json>] | hallazgos [--json] anterior --check-runs <json>... [--origen <app-id>] | hallazgos [--json] ronda --check-runs <json>... [--anotaciones <json>]... --rutas <nul-file> [--tarea TASK-NNN] [--origen <app-id>] --salida <folder> | hallazgos [--json] abiertos --ronda <ronda.json> --detalle <detail.json> --salida <folder> | hallazgos [--json] desde --anterior <sha> --head <sha> --base <ref> | hallazgos [--json] prompt --revisora <id> --contexto <file> [--skill <SKILL.md>] [--seccion <section.md>] [--abiertos <open.md>] --diff <file> --bytes <n> --tope <n> --salida <prompt.md> | hallazgos [--json] candidatos --base <ref> | hallazgos [--json] instrucciones
+```
+
+## identidad
+
+Says which GitHub or GitLab account you work with.
+
+```text
+tc2 identidad [--json]
+```
+
+## import
+
+Creates several tasks from a file.
+
+```text
+tc2 import [--json] [--simular] [--sprint <N>] <file>
+```
+
+## init
+
+Prepares the project to work with tc2; with --simular it only shows the plan.
+
+```text
+tc2 init [--simular] [--aplicar-puertas] [--json]
+```
+
+## liberar
+
+Releases an assigned task so someone else can take it.
+
+```text
+tc2 liberar [--json] TASK-NNN
+```
+
+## lote
+
+Chains several tasks in automatic mode with a token or time budget.
+
+```text
+tc2 lote [--json] <TASK-a..TASK-b | TASK-a TASK-b ...> --nombre <name> [--reanudar] [--presupuesto-tokens <N>] [--presupuesto-tiempo <minutes>] [--informe] (integers greater than 0)
+```
+
+## metricas
+
+Measures time per phase, rounds, findings and tokens per task and per version.
+
+```text
+tc2 metricas [--json] [--por-version | --informe X.Y.Z] [--hasta YYYY-MM-DD] [--repo DIR]...
+```
+
+## new
+
+Creates a task with its title, goal and criteria.
+
+```text
+tc2 new [--json] "<title>" [--tipo <type>] [--objetivo "<text>"] [--criterio "<text>"]... [--etiqueta <tag>]... [--complejidad <c>] [--sprint <N>] [--dependencia TASK-NNN]...
+```
+
+## next
+
+Says which task is ready to start, by dependencies and priority.
+
+```text
+tc2 next [--json]
+```
+
+## pausa
+
+Pauses a task in progress and saves a note to resume it.
+
+```text
+tc2 pausa [--json] TASK-NNN [--nota "<text>"] [--sesion <id>]
+```
+
+## plan
+
+Opens the design phase of a task and saves its plan.
+
+```text
+tc2 plan [--json] TASK-NNN [--carril fix|funcionalidad|riesgo-alto] | plan guardar [--json] TASK-NNN <destination> <file>
+```
+
+## reanudar
+
+Resumes a paused task.
+
+```text
+tc2 reanudar [--json] TASK-NNN
+```
+
+## reasignar
+
+Hands a task over to another person.
+
+```text
+tc2 reasignar [--json] TASK-NNN <login>
+```
+
+## release
+
+Publishes a version: opens and merges the develop to main PR with its notes.
+
+```text
+tc2 release [--json] vX.Y.Z
+```
+
+## review
+
+Pushes the task branch and opens its PR for review.
+
+```text
+tc2 review [--json] TASK-NNN
+```
+
+## revisoras
+
+Picks the reviewers that apply to the changed paths.
+
+```text
+tc2 revisoras [--json] --rutas <file|-> [--nul] [--tarea TASK-NNN] [--carril <lane>] [--complejidad <level>] [--plugin <name>=<folder>]... [--informe <file> --seccion <output> [--artefacto <name>]] [--ronda <n>] [--detalle <output.json>]
+```
+
+## roadmap
+
+Shows the order of the tasks by dependencies, for the whole team.
+
+```text
+tc2 roadmap [--comparar | --escribir | --grafo] [--json]
+```
+
+## seleccion
+
+Shows the roles that apply to a task, without writing anything.
+
+```text
+tc2 seleccion [--json] TASK-NNN | --tarea-fichero <tarea.md> [--rutas <file>]; give the task by its ID (state branch) or by file
+```
+
+## start
+
+Takes a task and opens its branch.
+
+```text
+tc2 start [--json] TASK-NNN
+```
+
+## status
+
+Summarizes the state of the project in a few lines.
+
+```text
+tc2 status [--json] | status --seguir
+```
+
+## verificar
+
+Runs the project verification with the given profile.
+
+```text
+tc2 verificar [--json] --perfil <rapida|impacto|completa|pesada> [--hook]
+```
+
+## version
+
+Shows the installed tc2 version and the data of its executable.
+
+```text
+tc2 version [--json]
+```
diff --git a/docs/referencia.md b/docs/referencia.md
new file mode 100644
index 00000000..ebf253a8
--- /dev/null
+++ b/docs/referencia.md
@@ -0,0 +1,341 @@
+# Referencia de tc2
+
+<!-- Generado desde el catalogo de tc2 (tc2::referencia): no lo edites a mano. Regeneralo con TC2_ESCRIBIR_REFERENCIA=1 cargo test -p tc2 --test referencia. -->
+
+Todas las ordenes de tc2. En el terminal, tc2 ayuda <orden> da lo mismo.
+
+| Orden | Que hace |
+|---|---|
+| [`actualizar`](#actualizar) | Actualiza el propio tc2 a la ultima version o a la indicada. |
+| [`actualizar-rama`](#actualizar-rama) | Trae a la rama de la tarea lo nuevo de su base. |
+| [`approve`](#approve) | Aprueba el plan de una tarea o pide cambios; tambien aprueba un hito. |
+| [`auto`](#auto) | Lleva una tarea por su ciclo entero en modo automatico y para en las puertas humanas. |
+| [`ayuda`](#ayuda) | Lista las ordenes de tc2 o explica una; es lo mismo que docs/referencia.md. |
+| [`board`](#board) | Muestra el tablero de tareas por estado. |
+| [`compatible`](#compatible) | Dice si este tc2 admite un rango de versiones del protocolo. |
+| [`confiar`](#confiar) | Confia en una orden de la configuracion del repo para que tc2 pueda ejecutarla. |
+| [`descartar`](#descartar) | Descarta una tarea con su motivo, sin borrarla. |
+| [`desinstalar`](#desinstalar) | Quita tc2 de la maquina o del proyecto; con --simular solo muestra el plan. |
+| [`doctor`](#doctor) | Comprueba que la maquina y el proyecto estan listos para trabajar. |
+| [`espejo`](#espejo) | Copia el tablero en un issue de la plataforma para quien no usa tc2. |
+| [`estimar`](#estimar) | Estima la duracion de una tarea o mide el error de su estimacion. |
+| [`finish`](#finish) | Mergea el PR de la tarea si sus puertas estan en verde y la da por terminada. |
+| [`guardar`](#guardar) | Commitea las rutas indicadas con su mensaje. |
+| [`hallazgos`](#hallazgos) | Herramientas de la revision por pares: valida, agrupa y resume hallazgos. |
+| [`identidad`](#identidad) | Dice con que cuenta de GitHub o GitLab trabajas. |
+| [`import`](#import) | Da de alta varias tareas a partir de un fichero. |
+| [`init`](#init) | Prepara el proyecto para trabajar con tc2; con --simular solo muestra el plan. |
+| [`liberar`](#liberar) | Suelta una tarea asignada para que otra persona pueda tomarla. |
+| [`lote`](#lote) | Encadena varias tareas en modo automatico con un presupuesto de tokens o de tiempo. |
+| [`metricas`](#metricas) | Mide tiempo por fase, rondas, hallazgos y tokens por tarea y por version. |
+| [`new`](#new) | Da de alta una tarea con su titulo, objetivo y criterios. |
+| [`next`](#next) | Dice que tarea esta lista para empezar, por dependencias y prioridad. |
+| [`pausa`](#pausa) | Pausa una tarea en curso y guarda una nota para retomarla. |
+| [`plan`](#plan) | Abre la fase de diseno de una tarea y guarda su plan. |
+| [`reanudar`](#reanudar) | Retoma una tarea pausada. |
+| [`reasignar`](#reasignar) | Pasa una tarea a otra persona. |
+| [`release`](#release) | Publica una version: abre y mergea el PR de develop a main con sus notas. |
+| [`review`](#review) | Empuja la rama de la tarea y abre su PR para la revision. |
+| [`revisoras`](#revisoras) | Elige las revisoras que tocan segun las rutas cambiadas. |
+| [`roadmap`](#roadmap) | Muestra el orden de las tareas por dependencias, para todo el equipo. |
+| [`seleccion`](#seleccion) | Muestra los roles que corresponden a una tarea, sin escribir nada. |
+| [`start`](#start) | Toma una tarea y abre su rama. |
+| [`status`](#status) | Resume el estado del proyecto en pocas lineas. |
+| [`verificar`](#verificar) | Lanza la verificacion del proyecto con el perfil indicado. |
+| [`version`](#version) | Muestra la version instalada de tc2 y los datos de su ejecutable. |
+
+## actualizar
+
+Actualiza el propio tc2 a la ultima version o a la indicada.
+
+```text
+tc2 actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json] (actualizar un proyecto, sin --cli, llega con F9-2)
+```
+
+## actualizar-rama
+
+Trae a la rama de la tarea lo nuevo de su base.
+
+```text
+tc2 actualizar-rama [--json]
+```
+
+## approve
+
+Aprueba el plan de una tarea o pide cambios; tambien aprueba un hito.
+
+```text
+tc2 approve [--json] TASK-NNN [--pedir-cambios <fichero>] | approve [--json] --hito <n>
+```
+
+## auto
+
+Lleva una tarea por su ciclo entero en modo automatico y para en las puertas humanas.
+
+```text
+tc2 auto [--json] TASK-NNN
+```
+
+## ayuda
+
+Lista las ordenes de tc2 o explica una; es lo mismo que docs/referencia.md.
+
+```text
+tc2 ayuda [--json] [<orden>]
+```
+
+## board
+
+Muestra el tablero de tareas por estado.
+
+```text
+tc2 board [--sin-plataforma] [--json]
+```
+
+## compatible
+
+Dice si este tc2 admite un rango de versiones del protocolo.
+
+```text
+tc2 compatible [--json] --protocolo <A-B> (A y B enteros, A <= B)
+```
+
+## confiar
+
+Confia en una orden de la configuracion del repo para que tc2 pueda ejecutarla.
+
+```text
+tc2 confiar [--json] <clave>
+```
+
+## descartar
+
+Descarta una tarea con su motivo, sin borrarla.
+
+```text
+tc2 descartar [--json] TASK-NNN "<motivo>"
+```
+
+## desinstalar
+
+Quita tc2 de la maquina o del proyecto; con --simular solo muestra el plan.
+
+```text
+tc2 desinstalar (--maquina | --proyecto) [--simular] [--config] [--borrar-tareas <rama>] [--json]; --config y --borrar-tareas solo con --proyecto
+```
+
+## doctor
+
+Comprueba que la maquina y el proyecto estan listos para trabajar.
+
+```text
+tc2 doctor [--recursos] [--json]
+```
+
+## espejo
+
+Copia el tablero en un issue de la plataforma para quien no usa tc2.
+
+```text
+tc2 espejo [--json]
+```
+
+## estimar
+
+Estima la duracion de una tarea o mide el error de su estimacion.
+
+```text
+tc2 estimar [--json] [TASK-NNN | --error TASK-NNN]
+```
+
+## finish
+
+Mergea el PR de la tarea si sus puertas estan en verde y la da por terminada.
+
+```text
+tc2 finish [--json] TASK-NNN
+```
+
+## guardar
+
+Commitea las rutas indicadas con su mensaje.
+
+```text
+tc2 guardar "<mensaje>" <rutas...> [--json]
+```
+
+## hallazgos
+
+Herramientas de la revision por pares: valida, agrupa y resume hallazgos.
+
+```text
+tc2 hallazgos [--json] validar --respuesta <fichero> --diff <fichero> --revisora <id> [--informe <informe.json>] [--abiertos <abiertos.json>] [--salida <salida.json>] [--resumen <salida.md>] [--prosa <salida.md>] | hallazgos [--json] veredicto --salida <carpeta> [--hallazgos <salida-de-validar.json>]... [--extra <lineas.txt>] [--ronda <ronda.json>] | hallazgos [--json] anterior --check-runs <json>... [--origen <app-id>] | hallazgos [--json] ronda --check-runs <json>... [--anotaciones <json>]... --rutas <fichero-nul> [--tarea TASK-NNN] [--origen <app-id>] --salida <carpeta> | hallazgos [--json] abiertos --ronda <ronda.json> --detalle <detalle.json> --salida <carpeta> | hallazgos [--json] desde --anterior <sha> --head <sha> --base <ref> | hallazgos [--json] prompt --revisora <id> --contexto <fichero> [--skill <SKILL.md>] [--seccion <seccion.md>] [--abiertos <abiertos.md>] --diff <fichero> --bytes <n> --tope <n> --salida <prompt.md> | hallazgos [--json] candidatos --base <ref> | hallazgos [--json] instrucciones
+```
+
+## identidad
+
+Dice con que cuenta de GitHub o GitLab trabajas.
+
+```text
+tc2 identidad [--json]
+```
+
+## import
+
+Da de alta varias tareas a partir de un fichero.
+
+```text
+tc2 import [--json] [--simular] [--sprint <N>] <fichero>
+```
+
+## init
+
+Prepara el proyecto para trabajar con tc2; con --simular solo muestra el plan.
+
+```text
+tc2 init [--simular] [--aplicar-puertas] [--json]
+```
+
+## liberar
+
+Suelta una tarea asignada para que otra persona pueda tomarla.
+
+```text
+tc2 liberar [--json] TASK-NNN
+```
+
+## lote
+
+Encadena varias tareas en modo automatico con un presupuesto de tokens o de tiempo.
+
+```text
+tc2 lote [--json] <TASK-a..TASK-b | TASK-a TASK-b ...> --nombre <nombre> [--reanudar] [--presupuesto-tokens <N>] [--presupuesto-tiempo <minutos>] [--informe] (enteros mayores que 0)
+```
+
+## metricas
+
+Mide tiempo por fase, rondas, hallazgos y tokens por tarea y por version.
+
+```text
+tc2 metricas [--json] [--por-version | --informe X.Y.Z] [--hasta AAAA-MM-DD] [--repo DIR]...
+```
+
+## new
+
+Da de alta una tarea con su titulo, objetivo y criterios.
+
+```text
+tc2 new [--json] "<titulo>" [--tipo <tipo>] [--objetivo "<texto>"] [--criterio "<texto>"]... [--etiqueta <e>]... [--complejidad <c>] [--sprint <N>] [--dependencia TASK-NNN]...
+```
+
+## next
+
+Dice que tarea esta lista para empezar, por dependencias y prioridad.
+
+```text
+tc2 next [--json]
+```
+
+## pausa
+
+Pausa una tarea en curso y guarda una nota para retomarla.
+
+```text
+tc2 pausa [--json] TASK-NNN [--nota "<texto>"] [--sesion <id>]
+```
+
+## plan
+
+Abre la fase de diseno de una tarea y guarda su plan.
+
+```text
+tc2 plan [--json] TASK-NNN [--carril fix|funcionalidad|riesgo-alto] | plan guardar [--json] TASK-NNN <destino> <fichero>
+```
+
+## reanudar
+
+Retoma una tarea pausada.
+
+```text
+tc2 reanudar [--json] TASK-NNN
+```
+
+## reasignar
+
+Pasa una tarea a otra persona.
+
+```text
+tc2 reasignar [--json] TASK-NNN <login>
+```
+
+## release
+
+Publica una version: abre y mergea el PR de develop a main con sus notas.
+
+```text
+tc2 release [--json] vX.Y.Z
+```
+
+## review
+
+Empuja la rama de la tarea y abre su PR para la revision.
+
+```text
+tc2 review [--json] TASK-NNN
+```
+
+## revisoras
+
+Elige las revisoras que tocan segun las rutas cambiadas.
+
+```text
+tc2 revisoras [--json] --rutas <fichero|-> [--nul] [--tarea TASK-NNN] [--carril <carril>] [--complejidad <nivel>] [--plugin <nombre>=<carpeta>]... [--informe <fichero> --seccion <salida> [--artefacto <nombre>]] [--ronda <n>] [--detalle <salida.json>]
+```
+
+## roadmap
+
+Muestra el orden de las tareas por dependencias, para todo el equipo.
+
+```text
+tc2 roadmap [--comparar | --escribir | --grafo] [--json]
+```
+
+## seleccion
+
+Muestra los roles que corresponden a una tarea, sin escribir nada.
+
+```text
+tc2 seleccion [--json] TASK-NNN | --tarea-fichero <tarea.md> [--rutas <fichero>]; da la tarea por su ID (rama de estado) o por fichero
+```
+
+## start
+
+Toma una tarea y abre su rama.
+
+```text
+tc2 start [--json] TASK-NNN
+```
+
+## status
+
+Resume el estado del proyecto en pocas lineas.
+
+```text
+tc2 status [--json] | status --seguir
+```
+
+## verificar
+
+Lanza la verificacion del proyecto con el perfil indicado.
+
+```text
+tc2 verificar [--json] --perfil <rapida|impacto|completa|pesada> [--hook]
+```
+
+## version
+
+Muestra la version instalada de tc2 y los datos de su ejecutable.
+
+```text
+tc2 version [--json]
+```
````

## Excluido del diff (11 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-062a/planificacion/brainstorm/peticion-brainstorm-arquitectura-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-062a/planificacion/brainstorm/peticion-brainstorm-dominio-1.md      |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-062a/planificacion/brainstorm/peticion-brainstorm-riesgos-1.md      |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-062a/planificacion/brainstorm/peticion-brainstorm-testing-1.md      |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-062a/planificacion/brainstorm/peticion-unificador-1.md              |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-062a/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md   |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-062a/planificacion/brainstorm/salida-brainstorm-dominio-1.md        |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-062a/planificacion/brainstorm/salida-brainstorm-riesgos-1.md        |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-062a/planificacion/brainstorm/salida-brainstorm-testing-1.md        |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-062a/planificacion/plan-final.md                                    |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-062a/tarea.md                                                       | 12 +++++++++++-
 11 files changed, 11 insertions(+), 1 deletion(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `Entrada` (crates/tc2/src/referencia.rs:22) ~ `Entrada` (crates/tc2/src/alta.rs:31), `Entrada` (crates/tc2/src/confianza/mod.rs:142), `Entrada` (crates/tc2/src/estimacion/forma.rs:86) y 8 mas
- `cuerpo` (crates/tc2/src/referencia.rs:38) ~ `cuerpo` (crates/tc2/src/plataforma/operaciones.rs:505), `Cuerpo` (crates/tc2/src/tarea/cuerpo.rs:61), `cuerpo` (crates/tc2/src/transcripcion.rs:263)
- `entradas` (crates/tc2/src/referencia.rs:45) ~ `Entrada` (crates/tc2/src/alta.rs:31), `Entrada` (crates/tc2/src/confianza/mod.rs:142), `Entrada` (crates/tc2/src/estimacion/forma.rs:86) y 8 mas
- `ordenadas` (crates/tc2/src/referencia.rs:59) ~ `ordenados` (crates/tc2/src/doctor/mod.rs:256)
- `markdown` (crates/tc2/src/referencia.rs:66) ~ `markdown` (crates/tc2/src/hallazgos/mod.rs:2001), `markdown` (crates/tc2/src/regla4d/duplicacion.rs:207)
- `lista` (crates/tc2/src/referencia.rs:88) ~ `listo` (crates/tc2/src/alta.rs:74), `lista` (crates/tc2/src/config/claves.rs:195), `Vista` (crates/tc2/src/estado/lectura.rs:38) y 11 mas
- `orden` (crates/tc2/src/referencia.rs:106) ~ `orden` (crates/tc2/src/actualizar_cli.rs:85), `orden` (crates/tc2/src/auto/mod.rs:73), `orden` (crates/tc2/src/confianza/mod.rs:294) y 23 mas

### Posible duplicacion dentro de la tarea

Definiciones nuevas parecidas entre si: la misma tarea puede estar escribiendo dos veces lo mismo.

- `Entrada` (crates/tc2/src/referencia.rs:22) ~ `entradas` (crates/tc2/src/referencia.rs:45)

