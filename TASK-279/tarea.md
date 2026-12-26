---
formato: 2
id: "TASK-279"
titulo: "tc2 personas invitar, baja y listar, y Accion > Proyecto"
tipo: "feature"
sprint: 0
etiquetas: []
complejidad: null
carril: null
estado: "planificada"
motivo: null
plan_aprobado: false
rama: "feature/task-279-tc2-personas-invitar-baja-y-listar-y"
asignado_a: null
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion:
  calculada: "2026-12-26T09:37:33Z"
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
dependencias: ["TASK-265", "TASK-274"]
---
## Objetivo

Alta y baja por PR de personas.yml que aprueba un responsable con firma, con las ops invitar-colaborador y quitar-colaborador (ADR F11-2, pieza 8). liberar con causa baja. Despues de la 2.0.0.

## Criterios de aceptacion

- [ ] Solo un responsable invita o da de baja (test)
- [ ] La baja lista las cuatro cosas y dice cuales hace tc2 (test)
- [ ] liberar con causa baja libera sus tareas (test)
- [ ] Ops probadas con plataforma doble (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
