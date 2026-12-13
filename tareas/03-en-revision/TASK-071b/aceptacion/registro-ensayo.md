# Registro de la prueba de la guia (agente en frio)

| Inicio UTC | Fin UTC | Orden | Resultado | Tropiezo con la guia |
|---|---|---|---|---|
| 13:18:04 | 13:18:09 | tc2 doctor | rc=3 (6 fallos, 9 avisos: proteccion de develop/main ausente, checks no obligatorios; arreglo=tc2-init) | La guia dice que el repo ya esta preparado con init hecho, pero doctor falla y propone tc2-init; la guia no explica si hay que ignorarlo o parar. Segui adelante. |
| 13:18:12 | 13:18:12 | tc2 identidad | rc=3 rechazada motivo=identidad rol=persona: "la lanza la persona en un terminal con TC2_TOKEN_PERSONA" | La guia lo presenta como simple comprobacion; no menciona que exige terminal y TC2_TOKEN_PERSONA, ni de donde sale ese token. |
| 13:18:21 | 13:18:26 | tc2 new "Corregir el enlace roto del README" --objetivo ... --criterio ... | ok id=TASK-005 | La guia dice id=TASK-001 de ejemplo; salio TASK-005 (esperado, la guia lo prevee). |
| 13:18:28 | 13:18:30 | tc2 plan TASK-005 | rc=3 rechazada motivo=identidad cache=falta: "no hay ninguna persona guardada: lanza tc2 identidad en un terminal con TC2_TOKEN_PERSONA" | BLOQUEO. La guia no dice que sin identidad de persona guardada (paso 1) plan no funciona, ni como guardarla siendo agente sin terminal. |
| 13:18:33 | 13:18:33 | tc2 ayuda identidad / tc2 ayuda plan | ok | La ayuda no explica el requisito de TC2_TOKEN_PERSONA ni la cache de persona. |

Parada tras 3 intentos sin avanzar (identidad, plan, ayuda). No he buscado ni usado tokens.

## Segunda tanda (tras guardar la persona su identidad)

| Inicio UTC | Fin UTC | Orden | Resultado | Tropiezo con la guia |
|---|---|---|---|---|
| 13:21:58 | 13:22:03 | tc2 plan TASK-005 | ok, carril=funcionalidad, 1 rol, peticion en tareas/TASK-005/planificacion/brainstorm/peticion-plan-1.md | La guia dice "tareas/TASK-005/planificacion/" y las peticiones estan en planificacion/brainstorm/. Ademas plan-final.md ya viene con plantilla a rellenar (incluida seccion "Reutilizacion (Regla 4D)" obligatoria para approve): la guia no lo dice. |
| (mismo) | | lectura de README.md y ls | El repo no tiene LICENSE ni enlace de licencia en el README | El ejemplo de la guia (enlace roto de la licencia) no aplica a este repo; adapte el plan: crear LICENSE y anadir el enlace. |
| 13:22:16 | 13:22:20 | tc2 plan guardar TASK-005 plan-final.md ../plan.md | ok | Sin problema. |
| 13:22:20 | 13:22:20 | tc2 approve TASK-005 | rc=3 rechazada motivo=identidad rol=persona: "approve solo lo lanza una persona desde su terminal, con TC2_TOKEN_PERSONA y su clave de firma: el agente no aprueba (RR-04)" | La guia dice "Si te vale: tc2 approve" y en las puertas la persona decide; no dice que approve (puerta 1) debe lanzarlo la persona misma en su terminal con token y clave de firma. Un agente no puede hacer de persona aqui. |
| 13:24:26 | 13:24:32 | tc2 start TASK-005 | ok, worktree .taskcodetwo/worktrees/TASK-005 | Sin problema (approve lo hizo la persona). |
| 13:24:36 | 13:24:36 | (en el worktree) crear LICENSE y anadir enlace en README.md; tc2 guardar "Corrige el enlace de la licencia" README.md LICENSE | ok commit=376a2146e3e9 | La guia solo pasa README.md; hubo que anadir LICENSE (el ejemplo no encaja con este repo). La ruta a tc2 desde el worktree es ../../../../bin/tc2. |
| 13:24:41 | 13:24:50 | tc2 review TASK-005 (desde el worktree) | ok pr=31 estado=en-revision revision-ia=sin-revisor avisos=plan-sin-rutas | La guia no dice desde donde lanzar review ni como ver la URL del PR (la salida solo da pr=31). |
| 13:28:08 | 13:28:12 | tc2 resultado TASK-005 ../resultado.md (desde la raiz) | ok commit=97b74c942a19 | Sin problema. |
| 13:28:12 | 13:28:13 | tc2 finish TASK-005 | rc=3 motivo=regla-4d-sin-informe: no hay informe de revision IA guardado; arreglo: tc2 review TASK-005 | BLOQUEO. La guia no menciona el informe de la revision IA ni que finish lo exige. |
| 13:28:16 | 13:28:20 | tc2 review TASK-005 (en worktree) | sin-cambios, revision-ia=sin-revisor; gh pr checks: "no checks reported" | El repo no tiene workflow de CI (doctor: workflow sin-plantilla), asi que no hay check revision-ia que leer. La guia da por hecho que la CI lanza la revision. |
| (tras 3 intentos) | | tc2 finish TASK-005 (repetido) | ver abajo | Parada. |
