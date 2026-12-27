---
formato: 2
id: "TASK-261"
titulo: "Orden de tc2 para reescribir criterios de una tarea con permiso de la persona"
tipo: "feature"
sprint: 11
etiquetas: []
complejidad: null
carril: "funcionalidad"
estado: "en-revision"
motivo: null
plan_aprobado: true
rama: "feature/task-261-orden-de-tc2-para-reescribir-criterios"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "sonnet", skills: [], regla: null, agentes: ["taskcodetwo:brainstorm-arquitectura", "taskcodetwo:brainstorm-riesgos", "taskcodetwo:brainstorm-unificador"], reglas: ["M04", "S02", "S03", "S05", "S14"], senales: ["puertas-seguridad:palabra:firma"], avisos: ["no-instalado:taskcodetwo:brainstorm-arquitectura", "no-instalado:taskcodetwo:brainstorm-riesgos", "no-instalado:taskcodetwo:brainstorm-unificador"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M04"], senales: ["puertas-seguridad:palabra:firma"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "sonnet", skills: ["taskcodetwo:code-quality-reviewer"], regla: null, reglas: ["M04", "S09", "S11", "S12", "S14", "S16"], senales: ["puertas-seguridad:palabra:firma"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer", "desviacion:crates/tc2/src/tarea/mod.rs", "desviacion:docs/guia.en.md", "diluvio:929/900"]}
estimacion:
  calculada: "2026-12-27T21:37:38Z"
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

Friccion de la TASK-213 (hallazgo 44): tc2 no tiene orden para cambiar los criterios de aceptacion de una tarea planificada y tareas/ no se edita a mano; la eleccion de vistas de Carlos solo se puede aplicar al planificar las TASK-133, 134 y 135. Tambien la ronda extra de la TASK-245 se escribio a mano (hallazgo 43).

## Criterios de aceptacion

- [ ] Una orden de tc2 reescribe los criterios de una tarea no empezada, con commit firmado y rol persona o decision anotada (test)
- [ ] Una orden de tc2 anota una ronda extra en ## Rondas extra con quien la autoriza (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Autorrevision

- 4D — 10da01a3: helpers buscados y extraidos (criterios_listos, lista_de_criterios, anadir_linea, CRITERIOS/RONDAS_EXTRA, en_seco_y_publicada, con_persona, version_de_tarea), todos sus usos sustituidos, criterios citados, 8 tests mutados (13 mutaciones, 0 supervivientes)

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-26T09:54:52Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-26T10:06:43Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-27T21:37:38Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-27T23:39:26Z | review | automatico | agente | 0.1.0-rc.1 |
