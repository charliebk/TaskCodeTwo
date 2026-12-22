---
formato: 2
id: "TASK-241"
titulo: "F11-4b App Vue embebida en tc2 panel: build reproducible con xtask web"
tipo: "feature"
sprint: 11
etiquetas: ["panel", "vue"]
complejidad: "media"
carril: "funcionalidad"
estado: "en-revision"
motivo: null
plan_aprobado: true
rama: "feature/task-241-f11-4b-app-vue-embebida-en-tc2-panel"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "opus", skills: [], regla: null, agentes: ["taskcode-plugin:brainstorm-arquitectura", "taskcode-plugin:brainstorm-riesgos", "taskcode-plugin:brainstorm-unificador"], reglas: ["M05", "S02", "S05", "S14"], avisos: ["no-instalado:taskcode-plugin:brainstorm-arquitectura", "no-instalado:taskcode-plugin:brainstorm-riesgos", "no-instalado:taskcode-plugin:brainstorm-unificador"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M05"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "opus", skills: [], regla: null, reglas: ["M05", "S09", "S12", "S14"], avisos: ["no-instalado:taskcodetwo:code-quality-reviewer", "desviacion:.gitattributes", "desviacion:.gitignore", "diluvio:2139/2000"]}
estimacion:
  calculada: "2026-12-21T20:33:55Z"
  nivel: "carril+complejidad"
  n: 5
  por_fase: {implementacion: [70, 74], rondas: [0, 0], cierre: [49, 60]}
  total: [130, 169]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-21"
actualizado: "2026-12-22"
dependencias: ["TASK-240"]
---
## Objetivo

Parte b de la TASK-132 (troceada por la regla de una hora; plan en tareas/TASK-132/planificacion/plan-final.md, seccion Troceo, Parte b): la app Vue con SFC precompilados sustituye la pagina estatica de la TASK-240.

## Criterios de aceptacion

- [ ] La app Vue sustituye la pagina estatica y muestra las pestanas Dashboard y Planificacion con tema claro y oscuro (test)
- [ ] Los ficheros de la web van embebidos en el ejecutable y el build sigue siendo reproducible (F2-1): dist versionado con nombres fijos, generado solo por cargo xtask web
- [ ] Un test Rust falla si web/src o el lockfile cambian sin regenerar el dist (manifiesto de hashes)
- [ ] Funciona sin Node instalado y sin red en tiempo de ejecucion, y la CI de Rust no necesita Node

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Autorrevision

- 4D — ac01f595: helper buscado (sha256 de distribucion, tabla y servicio de panel/web.rs), usos buscados (manifiesto en xtask web y test de tc2; carga_externa en test unitario e integracion), criterios C1-C4 citados, 14 tests mutados
- 4D ronda 2 — c656d85a: helper buscado (carga_externa y RECURSOS existentes), usos buscados (tests de panel::web y panel_servidor), criterios citados (I1, I2, M1 de la ronda 1), 4 tests mutados

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-21T19:26:03Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-21T19:29:29Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-21T20:33:55Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-22T02:12:12Z | review | automatico | agente | 0.1.0-rc.1 |
