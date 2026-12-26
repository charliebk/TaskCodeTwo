---
formato: 2
id: "TASK-278"
titulo: "Entrada de proyecto nuevo con tc2 proyecto crear"
tipo: "feature"
sprint: 0
etiquetas: []
complejidad: null
carril: null
estado: "planificada"
motivo: null
plan_aprobado: false
rama: "feature/task-278-entrada-de-proyecto-nuevo-con-tc2"
asignado_a: null
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion:
  calculada: "2026-12-26T09:37:27Z"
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
dependencias: ["TASK-277"]
---
## Objetivo

tc2 proyecto crear con la op crear-repo, con adenda en F1-6 y F1-13 (ADR F11-2, entrada a). Repo privado por defecto; publicar es otra accion con su propio gesto.

## Criterios de aceptacion

- [ ] Repo privado (test con plataforma doble)
- [ ] Un push fallido deja reintento y nunca borra el remoto (test)
- [ ] --simular no escribe (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
