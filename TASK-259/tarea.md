---
formato: 2
id: "TASK-259"
titulo: "Trailers Origen y Lote en los commits del lote de approve"
tipo: "feature"
sprint: 11
etiquetas: ["panel", "seguridad"]
complejidad: null
carril: "funcionalidad"
estado: "en-revision"
motivo: null
plan_aprobado: true
rama: "feature/task-259-trailers-origen-y-lote-en-los-commits"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "sonnet", skills: [], regla: null, agentes: ["taskcodetwo:brainstorm-arquitectura", "taskcodetwo:brainstorm-riesgos", "taskcodetwo:brainstorm-unificador"], reglas: ["M04", "S02", "S03", "S05", "S14"], senales: ["puertas-seguridad:etiqueta:seguridad", "puertas-seguridad:palabra:aprobacion"], avisos: ["no-instalado:taskcodetwo:brainstorm-arquitectura", "no-instalado:taskcodetwo:brainstorm-riesgos", "no-instalado:taskcodetwo:brainstorm-unificador"], inventario: "0e6141515b5d", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M04"], senales: ["puertas-seguridad:etiqueta:seguridad", "puertas-seguridad:palabra:aprobacion"], inventario: "0e6141515b5d", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "sonnet", skills: ["taskcodetwo:code-quality-reviewer"], regla: null, reglas: ["M04", "S09", "S11", "S12", "S14", "S16"], senales: ["puertas-seguridad:etiqueta:seguridad", "puertas-seguridad:palabra:aprobacion"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer", "desviacion:crates/tc2/src/i18n/catalogo/git.rs"]}
estimacion:
  calculada: "2026-12-29T18:08:52Z"
  nivel: "carril+complejidad+tamano"
  n: 9
  por_fase: {implementacion: [60, 96], rondas: [0, 0], cierre: [13, 60]}
  total: [84, 163]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-25"
actualizado: "2026-12-29"
dependencias: ["TASK-246"]
---
## Objetivo

Seguimiento de la TASK-246: los commits de un lote de approve llevan trailers Origen y Lote para que board y doctor avisen de aprobaciones recientes por lote; comprobar antes que los binarios actuales ignoran trailers desconocidos.

## Criterios de aceptacion

- [ ] Cada commit del lote lleva Origen y Lote (test)
- [ ] tc2 board avisa de aprobaciones por lote recientes (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Autorrevision

- 4D — 6d919f28: helper buscado (Sello::Firmado, construir_commit_sellado, Desafio::nonce, sacar_vistas->sacar_valor, trailer_de movido, aprobacion_vigente, patron ya_no_tuyas y hallazgo worktree), usos buscados (constructores de Sello, lectores de mensajes de la rama de estado, aprobar_lote_confirmado), criterios citados (seguimiento adenda TASK-246 de F11-1), 17 tests mutados

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-29T17:59:38Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-29T18:08:15Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-29T18:08:52Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-29T19:35:14Z | review | automatico | agente | 0.1.0-rc.1 |
