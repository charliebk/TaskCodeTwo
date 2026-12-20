---
formato: 2
id: "TASK-227"
titulo: "F9-3 parte b: aplicar y deshacer la cadena 2.x y prueba 2.0 a 2.1 (troceo de TASK-065)"
tipo: "feature"
sprint: 9
etiquetas: []
complejidad: "media"
carril: "funcionalidad"
estado: "en-revision"
motivo: null
plan_aprobado: true
rama: "feature/task-227-f9-3-parte-b-aplicar-y-deshacer-la"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "opus", skills: [], regla: null, agentes: ["taskcode-plugin:brainstorm-arquitectura", "taskcode-plugin:brainstorm-riesgos", "taskcode-plugin:brainstorm-unificador"], reglas: ["M05", "S02", "S05", "S14"], avisos: ["no-instalado:taskcode-plugin:brainstorm-arquitectura", "no-instalado:taskcode-plugin:brainstorm-riesgos", "no-instalado:taskcode-plugin:brainstorm-unificador"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M05"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "opus", skills: [], regla: null, reglas: ["M05", "S09", "S12", "S14"], avisos: ["no-instalado:taskcodetwo:code-quality-reviewer", "desviacion:crates/tc2/src/huella.rs", "diluvio:1023/750"]}
estimacion:
  calculada: "2026-12-20T03:14:33Z"
  nivel: "repo"
  n: 241
  por_fase: {implementacion: [45, 65], rondas: [0, 45], cierre: [36, 57]}
  total: [95, 144]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-20"
actualizado: "2026-12-20"
dependencias: ["TASK-226"]
---
## Objetivo

Segunda parte de TASK-065 (F9-3), troceada por decision de Carlos (2026-12-19). Aplicar la cadena con --plan <hash> por la transaccion existente, marcador y deshacer, y paso 2 a 3 de prueba solo bajo cfg(test) con prueba de extremo a extremo. Plan de referencia: el plan-final de TASK-065, seccion Parte b.

## Criterios de aceptacion

- [ ] Un proyecto en formato 2 llega a la 2.1 de prueba con --simular y --plan <hash>, sin otra intervencion, con tareas e IDs intactos (test)
- [ ] Deshacer devuelve config y tareas al estado previo byte a byte y un fallo a mitad de cadena no deja nada a medias (test)
- [ ] Una segunda aplicacion dice nada que hacer y no crea commits (test)
- [ ] El paso de prueba solo existe en tests; la tabla real queda vacia

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Autorrevision

- 4D — 484966c3: helper buscado, usos buscados, criterios citados, 19 tests mutados
- 4D ronda 2 — ad0e2e01: helper buscado, usos buscados, criterios citados, 6 tests mutados
- 4D ronda 3 — cd67c8dc: helper buscado, usos buscados, criterios citados, 2 tests mutados

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-20T00:48:22Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-20T01:07:04Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-20T03:14:33Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-20T04:29:02Z | review | automatico | agente | 0.1.0-rc.1 |
