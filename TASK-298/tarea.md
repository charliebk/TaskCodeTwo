---
formato: 2
id: "TASK-298"
titulo: "T-D confirmacion remota: puerta del plan en carril con la review D4"
tipo: "feature"
sprint: 0
etiquetas: ["seguridad"]
complejidad: null
carril: null
estado: "planificada"
motivo: null
plan_aprobado: false
rama: "feature/task-298-t-d-confirmacion-remota-puerta-del-plan"
asignado_a: null
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion:
  calculada: "2026-12-30T23:03:12Z"
  nivel: "repo"
  n: 293
  por_fase: {implementacion: [45, 75], rondas: [0, 36], cierre: [36, 63]}
  total: [98, 152]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-30"
actualizado: "2026-12-30"
dependencias: ["TASK-297"]
---
## Objetivo

ADR F11-3 (TASK-295), D5: puerta_del_plan acepta la firma o la review D4 leida por el workflow carril con GITHUB_TOKEN (pulls, reviews, commit S, eventos); el aprobador entra en firmantes de puerta_d6a. Incluye R295-N3: todos los aprobadores de la lista del PR de confirmacion entran en firmantes. branches-ignore de tc2/confirmacion* y tc2/confirmaciones en ci.yml y en los workflows de tc2 init.

## Criterios de aceptacion

- [ ] approve remoto valido da verde; mismos trailers sin review dan falta:confirmacion-no-vale; sin datos pide confirmacion (tests)
- [ ] La misma persona por D4 y por D6a da falta:d6a, tambien con varios aprobadores (tests)
- [ ] Empujar ramas de confirmacion no lanza ci (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
