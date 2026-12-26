---
formato: 2
id: "TASK-276"
titulo: "Lanzadora Inicio y registro de proyectos"
tipo: "feature"
sprint: 0
etiquetas: []
complejidad: null
carril: null
estado: "planificada"
motivo: null
plan_aprobado: false
rama: "feature/task-276-lanzadora-inicio-y-registro-de-proyectos"
asignado_a: null
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion:
  calculada: "2026-12-26T09:37:14Z"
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
dependencias: ["TASK-264"]
---
## Objetivo

tc2 panel sin proyecto abre Inicio, con proyectos.json de usuario (ADR F11-2, pieza 7). Token de URL de un uso y caducidad corta, y acceso directo del instalador.

## Criterios de aceptacion

- [ ] Arranque sin proyecto sirve Inicio (test)
- [ ] El segundo canje del token falla (test)
- [ ] Detecta Rama20, Carpetas016 y git sin tc2 (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
