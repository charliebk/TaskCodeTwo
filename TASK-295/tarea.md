---
formato: 2
id: "TASK-295"
titulo: "ADR: confirmar approve y finish desde el movil cuando se trabaja en remote control"
tipo: "feature"
sprint: 0
etiquetas: ["seguridad"]
complejidad: null
carril: "funcionalidad"
estado: "en-revision"
motivo: null
plan_aprobado: true
rama: "feature/task-295-adr-confirmar-approve-y-finish-desde-el"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "sonnet", skills: [], regla: null, agentes: ["taskcodetwo:brainstorm-arquitectura", "taskcodetwo:brainstorm-riesgos", "taskcodetwo:brainstorm-unificador"], reglas: ["M04", "S02", "S03", "S05", "S14"], senales: ["puertas-seguridad:etiqueta:seguridad", "puertas-seguridad:palabra:amenaza", "puertas-seguridad:palabra:aprobacion", "puertas-seguridad:palabra:firma"], avisos: ["no-instalado:taskcodetwo:brainstorm-arquitectura", "no-instalado:taskcodetwo:brainstorm-riesgos", "no-instalado:taskcodetwo:brainstorm-unificador"], inventario: "0e6141515b5d", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M04"], senales: ["puertas-seguridad:etiqueta:seguridad", "puertas-seguridad:palabra:amenaza", "puertas-seguridad:palabra:aprobacion", "puertas-seguridad:palabra:firma"], inventario: "0e6141515b5d", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "sonnet", skills: ["taskcodetwo:code-quality-reviewer"], regla: null, reglas: ["M04", "S09", "S11", "S12", "S14", "S16"], senales: ["puertas-seguridad:etiqueta:seguridad", "puertas-seguridad:palabra:amenaza", "puertas-seguridad:palabra:aprobacion", "puertas-seguridad:palabra:firma"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer", "desviacion:docs/adr/F1-6-identidades-agente-revisor-persona.md", "desviacion:docs/adr/F11-1-panel-web.md", "desviacion:docs/adr/README.md"]}
estimacion:
  calculada: "2026-12-30T22:39:12Z"
  nivel: "carril+complejidad+tamano"
  n: 11
  por_fase: {implementacion: [69, 83], rondas: [0, 0], cierre: [14, 59]}
  total: [86, 141]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-30"
actualizado: "2026-12-30"
dependencias: []
---
## Objetivo

Peticion de Carlos (2026-12-30): cuando trabaja con Claude Code en remote control desde el movil no esta delante del PC y no puede hacer el gesto de Windows Hello de --confirmar so. Decidir como confirmar approve y finish desde el movil sin rebajar RR-04 (el agente no aprueba ni cierra): comparar al menos la llave de acceso del movil como autenticador FIDO2 por QR/Bluetooth (hybrid de Windows Hello), una confirmacion firmada en el movil (app o pagina con WebAuthn) y una aprobacion por GitHub movil, con su amenaza (quien puede forzar el gesto), coste cero y lo que exige en la maquina.

## Criterios de aceptacion

- [ ] ADR en docs/adr/ con las alternativas, su modelo de amenaza frente a RR-04 y la decision
- [ ] PoC minima de la alternativa elegida medida en esta maquina con el movil de Carlos, o motivo para no hacerla
- [ ] Tareas de implementacion dadas de alta con su orden

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Autorrevision

- 4D — daf30aa0: helper buscado (Desafio, puerta_d6a, aprobadores y fijo_valido citados para reutilizar; ningun formato nuevo), usos buscados (adendas TASK-245 de F11-1 y F1-6, indice README), criterios citados (ADR con alternativas y amenaza, PoC con motivo de no hacer P1, tareas listadas), 0 tests mutados (solo documentacion)
- 4D ronda 2 — df1d7c73: helper buscado (mismas piezas citadas: Desafio, puerta_d6a, firmantes de carril.rs, GhAuthToken), usos buscados (modelo de amenaza, D1, D4, D5, D7, PoC, T-A..T-G y plan B), criterios citados (R295-1..7), 0 tests mutados (solo documentacion)

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-30T22:28:03Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-30T22:37:34Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-30T22:39:12Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-30T22:45:51Z | review | automatico | agente | 0.1.0-rc.1 |
