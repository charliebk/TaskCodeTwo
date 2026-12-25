---
formato: 2
id: "TASK-256"
titulo: "Fricciones del ciclo halladas en las TASK-236 a 238"
tipo: "fix"
sprint: 0
etiquetas: ["cli"]
complejidad: "media"
carril: "fix"
estado: "en-revision"
motivo: null
plan_aprobado: true
rama: "fix/task-256-fricciones-del-ciclo-halladas-en-las"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "opus", skills: [], regla: null, agentes: ["taskcodetwo:brainstorm-arquitectura", "taskcodetwo:brainstorm-riesgos", "taskcodetwo:brainstorm-unificador"], reglas: ["M03", "S02", "S03", "S05", "S14"], senales: ["puertas-seguridad:palabra:identidad", "puertas-seguridad:palabra:permiso", "puertas-seguridad:palabra:token", "puertas-seguridad:palabra:workflow"], avisos: ["no-instalado:taskcodetwo:brainstorm-arquitectura", "no-instalado:taskcodetwo:brainstorm-riesgos", "no-instalado:taskcodetwo:brainstorm-unificador"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M03"], senales: ["puertas-seguridad:palabra:identidad", "puertas-seguridad:palabra:permiso", "puertas-seguridad:palabra:token", "puertas-seguridad:palabra:workflow"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "opus", skills: ["taskcodetwo:code-quality-reviewer"], regla: null, reglas: ["M03", "S09", "S11", "S12", "S14", "S16"], senales: ["puertas-seguridad:palabra:identidad", "puertas-seguridad:palabra:permiso", "puertas-seguridad:palabra:token", "puertas-seguridad:palabra:workflow"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer", "desviacion:crates/tc2/src/i18n/catalogo/git.rs", "desviacion:crates/tc2/src/i18n/guarda.rs"]}
estimacion:
  calculada: "2026-12-24T21:46:34Z"
  nivel: "carril+complejidad"
  n: 9
  por_fase: {implementacion: [90, 107], rondas: [0, 0], cierre: [73, 90]}
  total: [141, 180]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-24"
actualizado: "2026-12-25"
dependencias: []
---
## Objetivo

Corregir las fricciones 37 a 41 de la lista de hallazgos para la 210, encontradas al cerrar las TASK-236, 237 y 238, antes del piloto final (TASK-092).

## Criterios de aceptacion

- [ ] tc2 start rechaza una tarea sin plan aprobado (en-diseno o replanificada) con un motivo claro y sin cambiarla de estado (test)
- [ ] plan o start avisan cuando la tarea toca .github/workflows de que la rama la sube la persona porque la App del agente no tiene permiso workflows (test)
- [ ] el rechazo con motivo=identidad dice como lanzar tc2 identidad con TC2_TOKEN_PERSONA en el terminal de la persona (test)
- [ ] plan guardar de plan-final.md avisa si falta la seccion Reutilizacion (Regla 4D) rellena, antes de que la persona lance approve (test)
- [ ] en la ronda 2 de una revision local, el diagnostico de review y la guia dan los pasos completos para pasar los abiertos (revisoras --detalle, hallazgos abiertos, validar --abiertos, veredicto --ronda) (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Autorrevision

- 4D — 100c593c: helper buscado (politica_efectiva extraida de auto, reutilizacion_rellena pub(crate), con_aviso, comun::remoto::editar en seguridad.rs), usos buscados (exige_plan de auto, panel y lote; usos de start sobre en-diseno en tests; textos de identidad y ronda-repetida), criterios citados (criterios 1-5 y fases del plan), 18 tests mutados

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-24T20:00:36Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-24T20:28:39Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-24T21:46:34Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-25T00:34:46Z | review | automatico | agente | 0.1.0-rc.1 |
