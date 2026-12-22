---
formato: 2
id: "TASK-198"
titulo: "Mensajes de tc2 para la persona: finish sin workflow, ayuda de identidad y plan, URL del PR"
tipo: "fix"
sprint: 0
etiquetas: ["cli", "mensajes"]
complejidad: "simple"
carril: "fix"
estado: "en-revision"
motivo: null
plan_aprobado: true
rama: "fix/task-198-mensajes-de-tc2-para-la-persona-finish-s"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "sonnet", skills: [], regla: null, agentes: ["taskcode-plugin:brainstorm-arquitectura", "taskcode-plugin:brainstorm-riesgos", "taskcode-plugin:brainstorm-unificador"], reglas: ["M02", "S02", "S03", "S05", "S14"], senales: ["puertas-seguridad:palabra:identidad", "puertas-seguridad:palabra:token", "puertas-seguridad:palabra:workflow"], avisos: ["no-instalado:taskcode-plugin:brainstorm-arquitectura", "no-instalado:taskcode-plugin:brainstorm-riesgos", "no-instalado:taskcode-plugin:brainstorm-unificador"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M02"], senales: ["puertas-seguridad:palabra:identidad", "puertas-seguridad:palabra:token", "puertas-seguridad:palabra:workflow"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "sonnet", skills: [], regla: null, reglas: ["M02", "S09", "S11", "S12", "S14"], senales: ["puertas-seguridad:palabra:identidad", "puertas-seguridad:palabra:token", "puertas-seguridad:palabra:workflow"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer", "desviacion:crates/tc2/src/auto/mod.rs", "desviacion:crates/tc2/src/i18n/catalogo/identidad.rs", "desviacion:crates/tc2/src/i18n/catalogo/plan.rs", "desviacion:crates/tc2/src/plataforma/conexion.rs", "desviacion:crates/tc2/src/plataforma/github.rs", "desviacion-mas:3"]}
estimacion:
  calculada: "2026-12-22T10:56:13Z"
  nivel: "carril"
  n: 10
  por_fase: {implementacion: [77, 106], rondas: [0, 0], cierre: [70, 85]}
  total: [141, 178]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-15"
actualizado: "2026-12-22"
dependencias: []
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Arreglar en el codigo los tropiezos G3 y G6 del ensayo de TASK-071b que TASK-195a dejo fuera: finish sin workflow de revision IA no debe mandar relanzar review, tc2 ayuda identidad y plan deben explicar TC2_TOKEN_PERSONA y el terminal, y review debe dar la URL del PR

Nota (parada del 2026-12-16): el punto de finish sin workflow de revision IA pasa a TASK-209.

## Criterios de aceptacion
- [ ] tc2 ayuda identidad y tc2 ayuda plan citan TC2_TOKEN_PERSONA y el terminal, con test
- [ ] tc2 review da la URL del PR ademas de pr=N, con test

## Autorrevision

- 4D — 2d1ee73a: helper buscado (catalogo QUE_*, Conexion, abrir_pr), usos buscados (impl Plataforma: GitHub, GitLab, Doble/Parcial; consumidores de la linea de review: auto, lote), criterios citados (ayuda y url del PR), 13 tests mutados

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-22T10:08:34Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-22T10:16:09Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-22T10:56:13Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-22T16:07:28Z | review | automatico | agente | 0.1.0-rc.1 |
