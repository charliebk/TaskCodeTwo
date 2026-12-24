---
formato: 2
id: "TASK-238"
titulo: "la CI reconoce las ramas chore de las tareas"
tipo: "fix"
sprint: 0
etiquetas: []
complejidad: "simple"
carril: "riesgo-alto"
estado: "en-revision"
motivo: null
plan_aprobado: true
rama: "fix/task-238-la-ci-reconoce-las-ramas-chore-de-las"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "opus", skills: [], regla: null, agentes: ["taskcodetwo:brainstorm-arquitectura", "taskcodetwo:brainstorm-riesgos", "taskcodetwo:brainstorm-testing", "taskcodetwo:brainstorm-dominio", "taskcodetwo:brainstorm-unificador"], reglas: ["M07", "S02", "S05", "S14"], senales: ["puertas-seguridad:palabra:carril", "puertas-seguridad:palabra:workflow"], avisos: ["no-instalado:taskcodetwo:brainstorm-arquitectura", "no-instalado:taskcodetwo:brainstorm-riesgos", "no-instalado:taskcodetwo:brainstorm-testing", "no-instalado:taskcodetwo:brainstorm-dominio", "no-instalado:taskcodetwo:brainstorm-unificador"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "opus", skills: [], regla: null, reglas: ["M07"], senales: ["puertas-seguridad:palabra:carril", "puertas-seguridad:palabra:workflow"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "opus", skills: ["taskcodetwo:code-quality-reviewer"], regla: null, reglas: ["M07", "S09", "S11", "S12", "S14", "S16"], senales: ["puertas-seguridad:palabra:carril", "puertas-seguridad:palabra:workflow", "puertas-seguridad:ruta:.github/**"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer"]}
estimacion:
  calculada: "2026-12-23T21:37:10Z"
  nivel: "repo"
  n: 267
  por_fase: {implementacion: [45, 70], rondas: [0, 41], cierre: [37, 64]}
  total: [98, 152]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-20"
actualizado: "2026-12-24"
dependencias: ["TASK-233"]
---
## Objetivo

Que carril.yml y revision-ia.yml casen las ramas chore/task-NNN-* del tipo chore que añadio la TASK-233, sacado de ella porque tocar .github sube el carril a riesgo-alto.

## Criterios de aceptacion

- [ ] Los regex de rama de tarea de .github/workflows/carril.yml y revision-ia.yml (dos sitios) y docs/ci/carril.md incluyen chore.
- [ ] Un test de lint en crates/tc2/tests/carril.rs comprueba que esos regex cubren todos los TIPOS salvo release; quitar chore de un regex lo pone en rojo.

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Autorrevision

- 4D — c50f71ad: helper buscado (TIPOS de tc2::tarea, patron CARGO_MANIFEST_DIR de tests/importar.rs, arnes de el_check_carril_falla_cerrado reutilizado), usos buscados (3 regex de rama en workflows y la doc), criterios citados (criterios 1 y 2, D1-D6), 18 tests mutados

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-23T21:26:48Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-23T21:36:45Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-23T21:37:10Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-24T02:25:17Z | review | automatico | agente | 0.1.0-rc.1 |
