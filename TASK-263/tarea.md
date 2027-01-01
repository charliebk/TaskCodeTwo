---
formato: 2
id: "TASK-263"
titulo: "ADR: el panel como puesto de trabajo unico de la persona"
tipo: "feature"
sprint: 11
etiquetas: ["panel"]
complejidad: null
carril: "funcionalidad"
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-263-adr-el-panel-como-puesto-de-trabajo"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "sonnet", skills: [], regla: null, agentes: ["taskcodetwo:brainstorm-arquitectura", "taskcodetwo:brainstorm-riesgos", "taskcodetwo:brainstorm-unificador"], reglas: ["M04", "S02", "S03", "S05", "S14"], senales: ["puertas-seguridad:palabra:identidad", "puertas-seguridad:palabra:seguridad"], avisos: ["no-instalado:taskcodetwo:brainstorm-arquitectura", "no-instalado:taskcodetwo:brainstorm-riesgos", "no-instalado:taskcodetwo:brainstorm-unificador"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M04"], senales: ["puertas-seguridad:palabra:identidad", "puertas-seguridad:palabra:seguridad"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "sonnet", skills: ["taskcodetwo:code-quality-reviewer"], regla: null, reglas: ["M04", "S09", "S11", "S12", "S14", "S16"], senales: ["puertas-seguridad:palabra:identidad", "puertas-seguridad:palabra:seguridad"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer"]}
estimacion:
  calculada: "2026-12-26T09:30:38Z"
  nivel: "carril"
  n: 18
  por_fase: {implementacion: [72, 135], rondas: [0, 0], cierre: [57, 91]}
  total: [131, 213]
  agente: null
tokens_diseno: 11142326
tokens_implementacion: 1388299
tokens_revision: 9431189
creado: "2026-12-26"
actualizado: "2026-12-28"
dependencias: []
---
## Objetivo

Decision de Carlos 2026-12-26: todo se hace desde el dashboard, nada en el terminal. La persona decide y supervisa; el agente ejecuta los pasos deterministas. Fijar en un ADR: bandeja de decisiones (aprobar o pedir cambios en planes, elecciones, troceo, ronda extra, cerrar) con Windows Hello; editor del plan; consola del agente embebida en el panel (como se lanza el agente, coste sin gasto extra, seguridad del POST de la TASK-246); alta de tareas por intencion; asignacion de personas en la vista de planificacion; y las tres entradas de proyecto desde el panel: proyecto nuevo (git init, remoto, tc2 init, identidad), proyecto existente sin tc2 (tc2 init e importar backlog) y proyecto en TaskCode legacy (tc2 actualizar --simular y --plan). Sale la lista de tareas que lo construyen y como cambian las TASK-133, 134, 136, 223 y la 2.0.0.

## Criterios de aceptacion

- [ ] ADR en docs/adr/ con alternativas, decision y motivo para cada pieza (bandeja, editor de plan, consola embebida, asignacion, tres entradas de proyecto)
- [ ] Recorrido de la persona de punta a punta para cada una de las tres entradas, sin abrir un terminal
- [ ] Lista de tareas nuevas dadas de alta y criterios de las TASK-133, 134, 136 y 223 a reescribir, con el orden respecto a la 2.0.0

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

ADR `docs/adr/F11-2-panel-puesto-de-trabajo.md`: el panel como puesto de trabajo unico de la persona. Recoge las decisiones de Carlos del 2026-12-26 en diez piezas con alternativas, decision y motivo:

- tres familias de pestanas (Informacion, Trabajo y Accion, con Accion solo en `--trabajo`);
- bandeja de decisiones con Windows Hello;
- editor del plan;
- consola del agente, condicionada a la PoC N6 con las contenciones C1-C5;
- alta por intencion;
- reparto en cadenas por persona (el responsable asigna y el agente nunca);
- cuatro entradas de proyecto;
- papeles responsable y miembro, invitacion y baja;
- todo tambien por terminal;
- lo irreversible.

Incluye los recorridos de punta a punta sin terminal de las cuatro entradas. Lleva adendas de un parrafo en F11-1, F1-2, F1-6, F1-9, F1-13 y F1-17 que remiten a F11-2, y la fila en el indice.

Tareas dadas de alta con `tc2 new`:

- N1-N17 como TASK-264..280.
- De la revision, N18-N20:
  - TASK-284: ordenes `tc2 hito`;
  - TASK-285: `finish` exige persona siempre;
  - TASK-286: `reasignar` solo por persona.

Carlos puso las dependencias con `tc2 dependencias` el 2026-12-27:

- la 271 depende de la 285;
- la 275, de la 286;
- la 277, de la 284;
- la 092, de N1-N15 y N18-N20.

Divergencias con el plan: las tareas se dieron de alta durante la tarea, con `tc2 new`, y no tras el `finish` con `tc2 import`. Ademas salieron tres tareas nuevas en la revision.

Revision (4 rondas; la 3 y la 4 son rondas extra autorizadas por Carlos):

- Ronda 1, rojo: 3 IMPORTANTE y 6 MENOR.
  - I1: los recorridos citaban `approve --hito` (F4-3) para el hito de F1-18. Se corrigio a `tc2 hito` y se creo la TASK-284.
  - I2: «finish exige persona siempre» no tenia tarea. Se creo la TASK-285 y la consola depende de ella.
  - I3: el agente del dueno aun puede reasignar. Se creo la TASK-286 y la N11 depende de ella.
  - M1-M6 corregidos.
- Ronda 2, rojo: las dependencias de la tabla no estaban en el grafo, dos IMPORTANTE que eran el mismo problema. Las puso Carlos. Un MENOR: `hito proponer` no firma; corregido.
- Ronda 3, rojo: I4, causado por la correccion de la ronda 2; la TASK-284 conservaba la redaccion vieja y no estaba en la lista de criterios a reescribir. Corregido, junto con M1 y M2, que eran texto desfasado.
- Ronda 4, verde: 0 hallazgos.

Queda pendiente y fuera de esta tarea: reescribir con `tc2 criterios` (TASK-261) los criterios de las TASK-133, 134, 136, 260, 261, 092, 265, 268, 276 y 284 como dice «Como cambian las tareas existentes».

## Autorrevision

- 4D — 7ecbcf4a: ADR sin codigo; citas fichero:linea comprobadas, adendas remiten a F11-2 sin duplicar la decision, criterios citados, 0 tests mutados (solo documentacion)
- 4D ronda 2 — 748b28a6: ADR sin codigo; I1-I3 y M1-M6 corregidos, citas nuevas comprobadas, adendas F1-2 y F1-17 remiten a F11-2, 0 tests mutados (solo documentacion)
- 4D ronda 3 — 4c8f1411: ADR sin codigo; H2 corregido (hito proponer no firma, F1-18 D4a), H1/I2 cerrados por la persona con tc2 dependencias, 0 tests mutados (solo documentacion)
- 4D ronda 4 — b100e47a: ADR sin codigo; I4 (284 en la lista de criterios a reescribir), M1 y M2 corregidos, 0 tests mutados (solo documentacion)

## Rondas extra

- Ronda 3: autorizada por Carlos el 2026-12-27 (RF-33, salida ronda-extra; la ronda 3 comprueba las dependencias puestas por la persona y el MENOR H2)
- Ronda 4: autorizada por Carlos el 2026-12-27 (RF-33, salida ronda-extra; la ronda 4 comprueba I4, M1 y M2 de la ronda 3)

## Duracion

| fase | estimado_min | real_min | error_min | relativo | razon |
|---|---|---|---|---|---|
| implementacion | 72 | 53 | 19 | 0.37 | 1.37 |
| rondas | 0 | 0 | 0 | 0.00 | 0.00 |
| cierre | 57 | 131 | 74 | 0.57 | 0.43 |
| total | 131 | 184 | 53 | 0.29 | 0.71 |

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-26T03:18:43Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-26T03:32:19Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-26T09:30:38Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-27T21:36:50Z | review | automatico | agente | 0.1.0-rc.1 |
| 2026-12-28T00:27:35Z | finish | automatico | persona | 0.1.0-rc.1 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-28T00:27:35Z | diseno | agente:a2727c10370df50ff | 80 | 212689 | 5814084 | 38836 | - | 6065689 | - | - |
| 2026-12-28T00:27:35Z | diseno | agente:ac40050ffa5c0fd33 | 62 | 151723 | 3321894 | 25871 | - | 3499550 | - | - |
| 2026-12-28T00:27:35Z | diseno | agente:a7c6c5b3c886c7fd4 | 30 | 114586 | 1438461 | 24010 | - | 1577087 | - | - |
| 2026-12-28T00:27:35Z | implementacion | agente:a05596f87472e5aed | 26 | 136726 | 1219811 | 31736 | - | 1388299 | - | - |
| 2026-12-28T00:27:35Z | revision | agente:aa7b82077fbdf632b | 56 | 146257 | 3096126 | 27723 | - | 3270162 | - | - |
| 2026-12-28T00:27:35Z | revision | agente:a34a1349306674102 | 42 | 118499 | 2403077 | 23584 | - | 2545202 | - | - |
| 2026-12-28T00:27:35Z | revision | agente:a33fcc4a7482ccbf0 | 36 | 108389 | 1804087 | 14163 | - | 1926675 | - | - |
| 2026-12-28T00:27:35Z | revision | agente:ae1c20b8b6358d25f | 22 | 101288 | 835741 | 9083 | - | 946134 | - | - |
| 2026-12-28T00:27:35Z | revision | agente:a4f1adb3b7732f7e7 | 18 | 94268 | 642543 | 6187 | - | 743016 | - | - |

## Modelos

| fuente | modelo |
|---|---|
| agente:a05596f87472e5aed | claude-opus-5-5 |
| agente:a2727c10370df50ff | claude-opus-5-5 |
| agente:a33fcc4a7482ccbf0 | claude-opus-5-5 |
| agente:a34a1349306674102 | claude-opus-5-5 |
| agente:a4f1adb3b7732f7e7 | claude-opus-5-5 |
| agente:a7c6c5b3c886c7fd4 | claude-opus-5-5 |
| agente:aa7b82077fbdf632b | claude-opus-5-5 |
| agente:ac40050ffa5c0fd33 | claude-opus-5-5 |
| agente:ae1c20b8b6358d25f | claude-opus-5-5 |
