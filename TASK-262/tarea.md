---
formato: 2
id: "TASK-262"
titulo: "Diagnosticar el hueco de tokens de las tareas cerradas desde el 2026-12-19"
tipo: "fix"
sprint: 11
etiquetas: []
complejidad: null
carril: "fix"
estado: "en-revision"
motivo: null
plan_aprobado: true
rama: "fix/task-262-diagnosticar-el-hueco-de-tokens-de-las"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "sonnet", skills: [], regla: null, agentes: ["taskcodetwo:brainstorm-arquitectura", "taskcodetwo:brainstorm-riesgos", "taskcodetwo:brainstorm-unificador"], reglas: ["M02", "S02", "S03", "S05", "S14"], senales: ["puertas-seguridad:palabra:token"], avisos: ["no-instalado:taskcodetwo:brainstorm-arquitectura", "no-instalado:taskcodetwo:brainstorm-riesgos", "no-instalado:taskcodetwo:brainstorm-unificador"], inventario: "0e6141515b5d", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M02"], senales: ["puertas-seguridad:palabra:token"], inventario: "0e6141515b5d", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "sonnet", skills: ["taskcodetwo:code-quality-reviewer"], regla: null, reglas: ["M02", "S09", "S11", "S12", "S14", "S16"], senales: ["puertas-seguridad:palabra:token"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer", "desviacion:crates/tc2/src/i18n/catalogo/terminar.rs", "desviacion:crates/tc2/src/tarea/mod.rs"]}
estimacion:
  calculada: "2026-12-30T22:15:32Z"
  nivel: "carril"
  n: 21
  por_fase: {implementacion: [64, 106], rondas: [0, 0], cierre: [24, 81]}
  total: [128, 178]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-26"
actualizado: "2026-12-30"
dependencias: []
---
## Objetivo

La TASK-213 midio 38 de 276 tareas terminadas de TaskCodeTwo con tokens null desde el 2026-12-19 (y usd_micro null en todas por falta de tarifa o modelo). Averiguar la causa y corregir el registro de coste para que el dashboard no se aplane.

## Criterios de aceptacion

- [ ] Causa documentada con evidencia y corregida, o motivo para no corregir
- [ ] Las tareas cerradas tras el arreglo registran tokens de todas sus fases (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Autorrevision

- 4D — 204963c1: helper buscado (sumar_uso, modelo_de, ruta_de_agente y Filtro::dentro reutilizados; anotar_tokens_de_finish generalizado en anotar_filas; fila_de_coste, anadir_modelos, de_palabra), usos buscados (los dos caminos de finish por paso, metricas::coste, lanzar_como de los tests), criterios citados (causa documentada y corregida, tokens de todas las fases), 18 tests mutados
- 4D ronda 2 — 02959e17: helper buscado (escaner comun ids_citados con limite_antes; ids_del_asunto y nombra_solo lo usan), usos buscados (los dos lectores de TASK-NNN, skill auto en cada punto que lanza subagentes), criterios citados (IMP-1 y MEN-1..5), 7 tests mutados

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-30T21:27:30Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-30T21:39:47Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-30T22:15:32Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-30T23:24:19Z | review | automatico | agente | 0.1.0-rc.1 |
