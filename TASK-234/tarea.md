---
formato: 2
id: "TASK-234"
titulo: "fricciones parte d: devolver al plan, rama heredada y avisos falsos de review (troceo de TASK-225)"
tipo: "fix"
sprint: 0
etiquetas: ["uso-real"]
complejidad: "media"
carril: "fix"
estado: "en-revision"
motivo: null
plan_aprobado: true
rama: "fix/task-234-fricciones-parte-d-devolver-al-plan-rama"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "opus", skills: [], regla: null, agentes: ["taskcode-plugin:brainstorm-arquitectura", "taskcode-plugin:brainstorm-riesgos", "taskcode-plugin:brainstorm-unificador"], reglas: ["M03", "S02", "S03", "S05", "S14"], senales: ["puertas-seguridad:palabra:identidad"], avisos: ["no-instalado:taskcode-plugin:brainstorm-arquitectura", "no-instalado:taskcode-plugin:brainstorm-riesgos", "no-instalado:taskcode-plugin:brainstorm-unificador"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M03"], senales: ["puertas-seguridad:palabra:identidad"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "opus", skills: [], regla: null, reglas: ["M03", "S09", "S11", "S12", "S14"], senales: ["puertas-seguridad:palabra:identidad"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer", "desviacion:crates/tc2/src/estimacion/real.rs", "desviacion:crates/tc2/src/metricas/fila.rs"]}
estimacion:
  calculada: "2026-12-20T23:33:12Z"
  nivel: "carril+complejidad+tamano"
  n: 5
  por_fase: {implementacion: [106, 107], rondas: [0, 0], cierre: [73, 81]}
  total: [141, 178]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-20"
actualizado: "2026-12-21"
dependencias: []
---
## Objetivo

Troceo de TASK-225 por decision de Carlos (2026-12-19). Plan de referencia: el plan-final de TASK-225, seccion Troceo; lista de fricciones en el cuerpo de TASK-225. Parte d: fricciones 1, 2, 3 (tc2 identidad sin personas.yml, decision de Carlos: entra aqui) y 7; cierra la tabla de la lista entera.

## Criterios de aceptacion

- [ ] Hay una orden idempotente para devolver una tarea al plan que rechaza con cambios sin commit (test)
- [ ] tc2 identidad funciona sin personas.yml (test)
- [ ] Cada friccion de la lista de TASK-225 queda corregida o con su motivo de no hacerlo en el Resultado

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Autorrevision

- 4D — a6341674: helper buscado (cuenta_de_persona extraida de asignable, molde de Liberar para Replanificar, worktree_publicado, rama_de y partes_de_rama, rutas_del_plan para los criterios), usos buscados (resolver, quien_ejecuta, avisos de alcance, tests C8 y rama_mal_formada), criterios citados (1, 2, 3 y fricciones 1, 7, 10), 6 tests mutados
- 4D ronda 2 — 799369fd: helper buscado (transiciones del cuerpo reutilizadas para la fila start, por_estado de Replanificar), usos buscados (Replanificar, heredada en toma, seccion de criterios en avisos_4d), criterios citados (1, friccion 1 y 7), 3 tests mutados

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-20T00:49:22Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-20T01:17:47Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-20T23:33:12Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-21T01:26:01Z | review | automatico | agente | 0.1.0-rc.1 |
