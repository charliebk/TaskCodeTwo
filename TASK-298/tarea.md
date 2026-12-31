---
formato: 2
id: "TASK-298"
titulo: "T-D confirmacion remota: puerta del plan en carril con la review D4"
tipo: "feature"
sprint: 0
etiquetas: ["seguridad"]
complejidad: null
carril: "funcionalidad"
estado: "en-curso"
motivo: null
plan_aprobado: true
rama: "feature/task-298-t-d-confirmacion-remota-puerta-del-plan"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "sonnet", skills: [], regla: null, agentes: ["taskcodetwo:brainstorm-arquitectura", "taskcodetwo:brainstorm-riesgos", "taskcodetwo:brainstorm-unificador"], reglas: ["M04", "S02", "S03", "S05", "S14"], senales: ["puertas-seguridad:etiqueta:seguridad", "puertas-seguridad:palabra:carril", "puertas-seguridad:palabra:firma", "puertas-seguridad:palabra:puerta", "puertas-seguridad:palabra:token", "puertas-seguridad:palabra:workflow"], avisos: ["no-instalado:taskcodetwo:brainstorm-arquitectura", "no-instalado:taskcodetwo:brainstorm-riesgos", "no-instalado:taskcodetwo:brainstorm-unificador"], inventario: "0e6141515b5d", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M04"], senales: ["puertas-seguridad:etiqueta:seguridad", "puertas-seguridad:palabra:carril", "puertas-seguridad:palabra:firma", "puertas-seguridad:palabra:puerta", "puertas-seguridad:palabra:token", "puertas-seguridad:palabra:workflow"], inventario: "0e6141515b5d", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion:
  calculada: "2026-12-31T17:06:40Z"
  nivel: "carril+complejidad+tamano"
  n: 13
  por_fase: {implementacion: [69, 83], rondas: [0, 0], cierre: [17, 59]}
  total: [86, 141]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-30"
actualizado: "2026-12-31"
dependencias: ["TASK-297"]
---
## Objetivo

ADR F11-3 (TASK-295), D5: puerta_del_plan acepta la firma o la review D4 leida por el workflow carril con GITHUB_TOKEN (pulls, reviews, commit S, eventos); el aprobador entra en firmantes de puerta_d6a. Incluye R295-N3: todos los aprobadores de la lista del PR de confirmacion entran en firmantes. branches-ignore de tc2/confirmacion* y tc2/confirmaciones en ci.yml y en los workflows de tc2 init.

## Criterios de aceptacion

- [ ] approve remoto valido da verde; mismos trailers sin review dan falta:confirmacion-no-vale; sin datos pide confirmacion (tests)
- [ ] La misma persona por D4 y por D6a da falta:d6a, tambien con varios aprobadores (tests)
- [ ] Empujar ramas de confirmacion no lanza ci (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Autorrevision

- 4D — 7883853b: helper buscado (verificar de confirmacion_remota, commit_falso generalizado), usos buscados (ultima_decision, propios), criterios citados (D1-D8), 34 tests mutados (33 muertos, 1 equivalente)

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-31T14:23:08Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-31T14:35:31Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-31T17:06:40Z | start | automatico | agente | 0.1.0-rc.1 |
