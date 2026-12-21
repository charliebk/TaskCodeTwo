---
formato: 2
id: "TASK-130"
titulo: "F11-2 Datos del panel: tareas con estado, hito, persona, dependencias, tokens por fase y fechas"
tipo: "feature"
sprint: 11
etiquetas: ["panel", "datos"]
complejidad: "media"
carril: "funcionalidad"
estado: "en-revision"
motivo: null
plan_aprobado: true
rama: "feature/task-130-f11-2-datos-del-panel-tareas-con-estado"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "opus", skills: [], regla: null, agentes: ["taskcode-plugin:brainstorm-arquitectura", "taskcode-plugin:brainstorm-riesgos", "taskcode-plugin:brainstorm-unificador"], reglas: ["M05", "S02", "S05", "S14"], senales: ["puertas-seguridad:palabra:token"], avisos: ["no-instalado:taskcode-plugin:brainstorm-arquitectura", "no-instalado:taskcode-plugin:brainstorm-riesgos", "no-instalado:taskcode-plugin:brainstorm-unificador"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M05"], senales: ["puertas-seguridad:palabra:token"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "opus", skills: [], regla: null, reglas: ["M05", "S09", "S11", "S12", "S14"], senales: ["puertas-seguridad:palabra:token"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer", "desviacion:crates/tc2/src/estado/mod.rs", "desviacion:crates/tc2/src/estado/pendientes.rs", "desviacion:crates/tc2/src/grafo.rs", "desviacion:crates/tc2/src/i18n/catalogo/mod.rs", "desviacion:crates/tc2/src/metricas/fila.rs", "desviacion-mas:5"]}
estimacion:
  calculada: "2026-12-21T12:23:56Z"
  nivel: "carril"
  n: 5
  por_fase: {implementacion: [49, 57], rondas: [0, 0], cierre: [14, 49]}
  total: [71, 95]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-11-18"
actualizado: "2026-12-21"
dependencias: ["TASK-129"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Implementa la capa de datos del contrato de F11-1, con el mismo nucleo situacion/grafo de tc2 roadmap y tc2 next.

Tarea F11-2 del plan (docs/plan/PLAN-TASKCODE-2.md, Fase 11).

## Criterios de aceptacion
- [ ] tc2 panel --json devuelve por tarea id, titulo, hito, estado, asignado_a, persona que la cerro (autor del commit de cierre), dependencias, tokens por fase y fechas de alta, inicio y cierre (test)
- [ ] Sobre una copia de Topoplanet da las mismas tareas, terminadas y pendientes que su panel (herramientas/panel) en la misma fecha (test)
- [ ] Lee tanto las carpetas por estado de la 0.16 como la rama de estado de la 2.0 (test)

## Autorrevision

- 4D — 96973691: helper buscado (estado::anotacion_de reutilizado por anotaciones_de, grafo::faltan, Hitos::numeros, fuente::filas), usos buscados (Fila, Abierto, Situacion), criterios citados C1-C3, 8 tests mutados
- 4D ronda 2 — 2b1fcf3f: helper buscado (commit_016 reutilizado como commit_develop), usos buscados (cierres, generado.develop), criterios citados C1, 4 tests mutados

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-21T12:14:26Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-21T12:23:32Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-21T12:23:56Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-21T14:30:59Z | review | automatico | agente | 0.1.0-rc.1 |
