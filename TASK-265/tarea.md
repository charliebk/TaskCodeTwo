---
formato: 2
id: "TASK-265"
titulo: "Confirmar so en todas las ordenes de persona"
tipo: "feature"
sprint: 0
etiquetas: []
complejidad: null
carril: "funcionalidad"
estado: "en-revision"
motivo: null
plan_aprobado: true
rama: "feature/task-265-confirmar-so-en-todas-las-ordenes-de"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "sonnet", skills: [], regla: null, agentes: ["taskcodetwo:brainstorm-arquitectura", "taskcodetwo:brainstorm-riesgos", "taskcodetwo:brainstorm-unificador"], reglas: ["M04", "S02", "S03", "S05", "S14"], senales: ["puertas-seguridad:palabra:firma"], avisos: ["no-instalado:taskcodetwo:brainstorm-arquitectura", "no-instalado:taskcodetwo:brainstorm-riesgos", "no-instalado:taskcodetwo:brainstorm-unificador"], inventario: "0e6141515b5d", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M04"], senales: ["puertas-seguridad:palabra:firma"], inventario: "0e6141515b5d", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "sonnet", skills: ["taskcodetwo:code-quality-reviewer"], regla: null, reglas: ["M04", "S09", "S11", "S12", "S14", "S16"], senales: ["puertas-seguridad:palabra:firma"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer"]}
estimacion:
  calculada: "2026-12-29T20:44:50Z"
  nivel: "carril+complejidad+tamano"
  n: 10
  por_fase: {implementacion: [65, 83], rondas: [0, 0], cierre: [14, 59]}
  total: [90, 141]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-26"
actualizado: "2026-12-29"
dependencias: ["TASK-264", "TASK-258", "TASK-259"]
---
## Objetivo

Desafio con verbo y camino Hello para approve --pedir-cambios, reasignar, liberar, dependencias, confiar, init y actualizar --plan (ADR F11-2). fetch y comparacion de la version remota antes del gesto.

## Criterios de aceptacion

- [ ] Cada orden rechaza sin firma valida (test)
- [ ] Version remota distinta da version-cambiada antes del gesto (test)
- [ ] El desafio nombra el verbo (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Autorrevision

- 4D — 5df7473c: helper buscado (Desafio, tomar_confirmacion, quien_confirmado, version_de_la_rama, git::traer, exigir_version; tres copias del esquema unidas en previo_confirmado), usos buscados (Desafio::nuevo, con_persona, aprobar_lote_confirmado, terminar_confirmado, version_vista retirado), criterios citados (N2 pieza 2.4 de F11-2, D2 de TASK-258), 5 tests mutados

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-29T19:50:07Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-29T20:00:27Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-29T20:44:50Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-29T22:04:03Z | review | automatico | agente | 0.1.0-rc.1 |
