---
formato: 2
id: "TASK-241"
titulo: "F11-4b App Vue embebida en tc2 panel: build reproducible con xtask web"
tipo: "feature"
sprint: 11
etiquetas: ["panel", "vue"]
complejidad: "media"
carril: null
estado: "planificada"
motivo: null
plan_aprobado: false
rama: "feature/task-241-f11-4b-app-vue-embebida-en-tc2-panel"
asignado_a: null
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion:
  calculada: "2026-12-21T13:52:08Z"
  nivel: "repo"
  n: 251
  por_fase: {implementacion: [45, 67], rondas: [0, 43], cierre: [37, 63]}
  total: [96, 146]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-21"
actualizado: "2026-12-21"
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

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
