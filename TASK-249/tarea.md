---
formato: 2
id: "TASK-249"
titulo: "Aviso del hook y adenda F1-8 de quien confia (parte b de TASK-247)"
tipo: "fix"
sprint: 0
etiquetas: ["seguridad"]
complejidad: "simple"
carril: "fix"
estado: "en-revision"
motivo: null
plan_aprobado: true
rama: "fix/task-249-aviso-del-hook-y-adenda-f1-8-de-quien"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "sonnet", skills: [], regla: null, agentes: ["taskcode-plugin:brainstorm-arquitectura", "taskcode-plugin:brainstorm-riesgos", "taskcode-plugin:brainstorm-unificador"], reglas: ["M02", "S02", "S03", "S05", "S14"], senales: ["puertas-seguridad:etiqueta:seguridad"], avisos: ["no-instalado:taskcode-plugin:brainstorm-arquitectura", "no-instalado:taskcode-plugin:brainstorm-riesgos", "no-instalado:taskcode-plugin:brainstorm-unificador"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M02"], senales: ["puertas-seguridad:etiqueta:seguridad"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "sonnet", skills: [], regla: null, reglas: ["M02", "S09", "S11", "S12", "S14"], senales: ["puertas-seguridad:etiqueta:seguridad"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer", "desviacion:crates/tc2/src/i18n/catalogo/verificacion.rs", "desviacion:crates/tc2/src/verificacion/ejecutar.rs"]}
estimacion:
  calculada: "2026-12-23T00:08:39Z"
  nivel: "carril"
  n: 13
  por_fase: {implementacion: [90, 107], rondas: [0, 0], cierre: [67, 90]}
  total: [141, 180]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-22"
actualizado: "2026-12-23"
dependencias: ["TASK-248"]
---
## Objetivo

Parte b de TASK-247: verificar --hook con confianza=cambiado avisa de pedir la confianza a la persona y el ADR F1-8 recoge quien puede volver a confiar y sus limites

## Criterios de aceptacion

- [ ] tc2 verificar --hook con confianza=cambiado escribe en stderr un aviso propio que pide acudir a la persona en su terminal, sin bloquear (codigo 0)
- [ ] El ADR F1-8 recoge quien puede volver a confiar, con alternativas, motivo y las vias que siguen abiertas (freno al reflejo, no garantia)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Autorrevision

- 4D — 45b0a7bb: helper buscado (aviso_de_hook, Mensaje y textos! reutilizados; ninguno nuevo), usos buscados (CAMBIADA, NUNCA_CONFIADA, como_hook, referencia generada desde el catalogo), criterios citados C2 y C3 de TASK-247, 1 test mutado (2 mutaciones)
- 4D ronda 2 — 35b34365: helper buscado (ninguno nuevo), usos buscados (rol_no_valido en conexion.rs y operaciones.rs; M2 corregido), criterios citados C2 y C3, 1 tests mutados

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-23T00:06:28Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-23T00:07:50Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-23T00:08:39Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-23T01:02:05Z | review | automatico | agente | 0.1.0-rc.1 |
