---
formato: 2
id: "TASK-235"
titulo: "check carril parte a: puerta del plan aprobado en tc2 carril (troceo de TASK-180b)"
tipo: "fix"
sprint: 0
etiquetas: ["seguimiento-h7"]
complejidad: "media"
carril: "fix"
estado: "en-revision"
motivo: null
plan_aprobado: true
rama: "fix/task-235-check-carril-parte-a-puerta-del-plan"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "opus", skills: [], regla: null, agentes: ["taskcode-plugin:brainstorm-arquitectura", "taskcode-plugin:brainstorm-riesgos", "taskcode-plugin:brainstorm-unificador"], reglas: ["M03", "S02", "S03", "S05", "S14"], senales: ["puertas-seguridad:palabra:aprobacion", "puertas-seguridad:palabra:carril", "puertas-seguridad:palabra:check", "puertas-seguridad:palabra:firma", "puertas-seguridad:palabra:puerta"], avisos: ["no-instalado:taskcode-plugin:brainstorm-arquitectura", "no-instalado:taskcode-plugin:brainstorm-riesgos", "no-instalado:taskcode-plugin:brainstorm-unificador"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M03"], senales: ["puertas-seguridad:palabra:aprobacion", "puertas-seguridad:palabra:carril", "puertas-seguridad:palabra:check", "puertas-seguridad:palabra:firma", "puertas-seguridad:palabra:puerta"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "opus", skills: [], regla: null, reglas: ["M03", "S09", "S11", "S12", "S14"], senales: ["puertas-seguridad:palabra:aprobacion", "puertas-seguridad:palabra:carril", "puertas-seguridad:palabra:check", "puertas-seguridad:palabra:firma", "puertas-seguridad:palabra:puerta"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer"]}
estimacion:
  calculada: "2026-12-21T02:41:43Z"
  nivel: "carril+complejidad+tamano"
  n: 6
  por_fase: {implementacion: [85, 107], rondas: [0, 0], cierre: [70, 81]}
  total: [135, 178]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-20"
actualizado: "2026-12-21"
dependencias: ["TASK-180a"]
---
## Objetivo

Troceo de TASK-180b por decision de Carlos (2026-12-19). Plan de referencia: el plan-final de TASK-180b, seccion Troceo. Parte a: busqueda del approve en git/estado.rs, --base/--rama/--firma en tc2 carril, puerta con cuenta_como_aprobacion y Plan-Blob; hotfix y riesgo alto salen en rojo con motivo hasta la parte c.

## Criterios de aceptacion

- [ ] el check carril sale en rojo en funcionalidad o riesgo alto sin la aprobacion del plan (test de fixture)
- [ ] con las puertas cumplidas el check carril sale en verde (test de fixture)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Autorrevision

- 4D — 0c5ea963: helper buscado (firma_commit, objeto_de, AnotacionConDueno, ayudantes de aprobar a comun), usos buscados (CommitApi, declarado_de), criterios citados, 10 tests mutados
- 4D ronda 2 — cca0e8b0: helper buscado (planificada_con en comun), usos buscados (aprobacion_vigente, tareas_de), criterios citados, 8 tests mutados
- 4D ronda 3 — f881fb78: helper buscado (git::ficheros_entre reutilizado), usos buscados (aprobacion_vigente), criterios citados, 1 test mutado

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-20T00:49:29Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-20T01:08:43Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-21T02:41:43Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-21T04:28:49Z | review | automatico | agente | 0.1.0-rc.1 |
