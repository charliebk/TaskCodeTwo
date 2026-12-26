---
formato: 2
id: "TASK-273"
titulo: "Reparto en cadenas por persona (modulo reparto)"
tipo: "feature"
sprint: 0
etiquetas: []
complejidad: null
carril: null
estado: "planificada"
motivo: null
plan_aprobado: false
rama: "feature/task-273-reparto-en-cadenas-por-persona-modulo"
asignado_a: null
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion:
  calculada: "2026-12-26T09:36:55Z"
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
dependencias: ["TASK-263"]
---
## Objetivo

zonas en el plan, modulo puro reparto con reparto::proponer, tc2 next --personas N y campo reparto del contrato con esperas[] y solapes[] (ADR F11-2, pieza 6).

## Criterios de aceptacion

- [ ] Esperas cruzadas y solapes por zonas (test)
- [ ] Sin zonas avisa de que choca con todas (test)
- [ ] Misma salida en next --personas N y en el contrato (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
