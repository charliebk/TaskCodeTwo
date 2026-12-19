---
formato: 2
id: "TASK-221"
titulo: "confianza_incluye en la config para confiar en cargo xtask verificar"
tipo: "feature"
sprint: 0
etiquetas: []
complejidad: null
carril: "riesgo-alto"
estado: "en-revision"
motivo: null
plan_aprobado: true
rama: "feature/task-221-confianza-incluye-en-la-config-para"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "opus", skills: [], regla: null, agentes: ["taskcode-plugin:brainstorm-arquitectura", "taskcode-plugin:brainstorm-riesgos", "taskcode-plugin:brainstorm-testing", "taskcode-plugin:brainstorm-dominio", "taskcode-plugin:brainstorm-unificador"], reglas: ["M07", "S02", "S05", "S14"], senales: ["puertas-seguridad:palabra:carril"], avisos: ["no-instalado:taskcode-plugin:brainstorm-arquitectura", "no-instalado:taskcode-plugin:brainstorm-riesgos", "no-instalado:taskcode-plugin:brainstorm-testing", "no-instalado:taskcode-plugin:brainstorm-dominio", "no-instalado:taskcode-plugin:brainstorm-unificador"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "opus", skills: [], regla: null, reglas: ["M07"], senales: ["puertas-seguridad:palabra:carril"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "opus", skills: [], regla: null, reglas: ["M07", "S09", "S11", "S12", "S14"], senales: ["puertas-seguridad:palabra:carril", "puertas-seguridad:ruta:.taskcode/**"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer"]}
estimacion:
  calculada: "2026-12-19T18:53:05Z"
  nivel: "repo"
  n: 236
  por_fase: {implementacion: [45, 65], rondas: [0, 45], cierre: [36, 59]}
  total: [95, 144]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-19"
actualizado: "2026-12-19"
dependencias: ["TASK-040b"]
---
## Objetivo

Que tc2 pueda confiar en verificacion.comando (cargo xtask verificar) declarando en .taskcode/config.yml los ficheros que ejecuta; sacado de TASK-040b porque sube el carril a riesgo-alto (planificar con --carril riesgo-alto)

## Criterios de aceptacion

- [ ] confianza_incluye en .taskcode/config.yml con xtask/**, .cargo/** y Cargo.lock, y tc2 confiar verificacion.comando da confiar ok
- [ ] Un cambio en xtask/** invalida la confianza y tc2 verificar la pide de nuevo, comprobado

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Autorrevision

- 4D — 22cdfc68: helper buscado, usos buscados, criterios citados, 2 tests mutados
- 4D ronda 2 — ce45dcbf: helper buscado, usos buscados, criterios citados, 3 tests mutados

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-19T18:25:34Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-19T18:52:36Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-19T18:53:05Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-19T18:54:16Z | review | automatico | agente | 0.1.0-rc.1 |
