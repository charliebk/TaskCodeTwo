---
formato: 2
id: "TASK-280"
titulo: "Entrada Unirme con alta de la clave Hello"
tipo: "feature"
sprint: 0
etiquetas: []
complejidad: null
carril: null
estado: "planificada"
motivo: null
plan_aprobado: false
rama: "feature/task-280-entrada-unirme-con-alta-de-la-clave"
asignado_a: null
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion:
  calculada: "2026-12-26T09:37:38Z"
  nivel: "repo"
  n: 275
  por_fase: {implementacion: [45, 74], rondas: [0, 41], cierre: [37, 64]}
  total: [99, 153]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-26"
actualizado: "2026-12-26"
dependencias: ["TASK-276", "TASK-279"]
---
## Objetivo

Ordenes tc2 personas invitaciones y tc2 unirme, con las ops leer-invitaciones y aceptar-invitacion (ADR F11-2, entrada d). Clonado, init solo local y alta guiada de la clave -sk. Despues de la 2.0.0.

## Criterios de aceptacion

- [ ] Unirme solo hace lo local mas aceptar (test)
- [ ] doctor exige clave -sk (test)
- [ ] PR de personas.yml abierto da esperando, no error (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
