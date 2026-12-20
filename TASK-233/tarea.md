---
formato: 2
id: "TASK-233"
titulo: "fricciones parte c: tokens por fase y tipo chore (troceo de TASK-225)"
tipo: "fix"
sprint: 0
etiquetas: ["uso-real"]
complejidad: "media"
carril: "fix"
estado: "en-revision"
motivo: null
plan_aprobado: true
rama: "fix/task-233-fricciones-parte-c-tokens-por-fase-y"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "opus", skills: [], regla: null, agentes: ["taskcode-plugin:brainstorm-arquitectura", "taskcode-plugin:brainstorm-riesgos", "taskcode-plugin:brainstorm-unificador"], reglas: ["M03", "S02", "S03", "S05", "S14"], senales: ["puertas-seguridad:palabra:carril", "puertas-seguridad:palabra:token"], avisos: ["no-instalado:taskcode-plugin:brainstorm-arquitectura", "no-instalado:taskcode-plugin:brainstorm-riesgos", "no-instalado:taskcode-plugin:brainstorm-unificador"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M03"], senales: ["puertas-seguridad:palabra:carril", "puertas-seguridad:palabra:token"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "opus", skills: [], regla: null, reglas: ["M03", "S09", "S11", "S12", "S14"], senales: ["puertas-seguridad:palabra:carril", "puertas-seguridad:palabra:token"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer", "desviacion:crates/tc2/src/i18n/catalogo/metricas.rs"]}
estimacion:
  calculada: "2026-12-20T20:33:47Z"
  nivel: "carril"
  n: 6
  por_fase: {implementacion: [77, 106], rondas: [0, 0], cierre: [68, 81]}
  total: [141, 178]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-20"
actualizado: "2026-12-20"
dependencias: []
---
## Objetivo

Troceo de TASK-225 por decision de Carlos (2026-12-19). Plan de referencia: el plan-final de TASK-225, seccion Troceo; lista de fricciones en el cuerpo de TASK-225. Parte c: fricciones 6 y 16.

## Criterios de aceptacion

- [ ] finish registra los tokens por fase cuando los recibe y el resumen F8-7 los muestra (test)
- [ ] tc2 new acepta --tipo chore con su carril (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Autorrevision

- 4D — cdbbb66e: helper buscado (fila_de_coste extraida de aplicar_a, tokens_de y ENTERO_SEGURO reutilizados, tokens_json), usos buscados (TIPOS, Carril::declarado, terminar_en, tests que comparan la salida de finish), criterios citados (1, 2), 9 tests mutados
- 4D — 236e65de: helper buscado (fila_de_coste extraida de aplicar_a, tokens_de y ENTERO_SEGURO, tokens_json), usos buscados (TIPOS, Carril::declarado, terminar_en, tests de la salida de finish), criterios citados (1, 2 sin la CI que pasa a TASK-238), 8 tests mutados

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-20T00:49:15Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-20T01:17:38Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-20T20:33:47Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-20T23:12:08Z | review | automatico | agente | 0.1.0-rc.1 |
