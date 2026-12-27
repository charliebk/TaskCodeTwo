---
formato: 2
id: "TASK-263"
titulo: "ADR: el panel como puesto de trabajo unico de la persona"
tipo: "feature"
sprint: 11
etiquetas: ["panel"]
complejidad: null
carril: "funcionalidad"
estado: "en-revision"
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
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-26"
actualizado: "2026-12-27"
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

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Autorrevision

- 4D — 7ecbcf4a: ADR sin codigo; citas fichero:linea comprobadas, adendas remiten a F11-2 sin duplicar la decision, criterios citados, 0 tests mutados (solo documentacion)
- 4D ronda 2 — 748b28a6: ADR sin codigo; I1-I3 y M1-M6 corregidos, citas nuevas comprobadas, adendas F1-2 y F1-17 remiten a F11-2, 0 tests mutados (solo documentacion)
- 4D ronda 3 — 4c8f1411: ADR sin codigo; H2 corregido (hito proponer no firma, F1-18 D4a), H1/I2 cerrados por la persona con tc2 dependencias, 0 tests mutados (solo documentacion)
- 4D ronda 4 — b100e47a: ADR sin codigo; I4 (284 en la lista de criterios a reescribir), M1 y M2 corregidos, 0 tests mutados (solo documentacion)

## Rondas extra

- Ronda 3: autorizada por Carlos el 2026-12-27 (RF-33, salida ronda-extra; la ronda 3 comprueba las dependencias puestas por la persona y el MENOR H2)
- Ronda 4: autorizada por Carlos el 2026-12-27 (RF-33, salida ronda-extra; la ronda 4 comprueba I4, M1 y M2 de la ronda 3)

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-26T03:18:43Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-26T03:32:19Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-26T09:30:38Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-27T21:36:50Z | review | automatico | agente | 0.1.0-rc.1 |
