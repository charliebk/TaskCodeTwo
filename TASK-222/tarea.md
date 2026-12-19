---
formato: 2
id: "TASK-222"
titulo: "Presentacion y distribucion en taskcode-labs como TaskCode"
tipo: "feature"
sprint: 0
etiquetas: ["distribucion"]
complejidad: null
carril: null
estado: "planificada"
motivo: null
plan_aprobado: false
rama: "feature/task-222-presentacion-y-distribucion-en-taskcode"
asignado_a: null
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion:
  calculada: "2026-12-19T18:25:25Z"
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
dependencias: ["TASK-092"]
---
## Objetivo

Que TaskCodeTwo quede presentado igual que TaskCode en la organizacion taskcode-labs, listo para venderse en Agensi al mismo precio (25 USD) cuando este terminado, replicando la formula del commit 774a452 de la rama chore/agensi-distribucion-privada del repo TaskCode. Ninguna transferencia, cambio de visibilidad ni borrado en GitHub sin confirmacion expresa de Carlos.

## Criterios de aceptacion

- [ ] El repo vive en taskcode-labs como privado y origin apunta alli, hecho solo tras la confirmacion expresa de Carlos
- [ ] LICENSE propietaria en la raiz y en el plugin con la misma estructura que la de TaskCode
- [ ] README, marketplace.json, plugin.json y package.json con el formato de TaskCode y enlaces a taskcode-labs
- [ ] docs/agensi/LISTING.en.md con precio 25 USD y scripts/empaquetar-agensi.mjs (con su entrada en .gitignore) generan el ZIP sin tocar el arbol del plugin
- [ ] Los tests de empaquetado y metadatos siguen en verde

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
