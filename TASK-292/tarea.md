---
formato: 2
id: "TASK-292"
titulo: "N2 parte c: --confirmar so en confiar, init y actualizar --plan"
tipo: "feature"
sprint: 0
etiquetas: ["seguridad"]
complejidad: "media"
carril: null
estado: "planificada"
motivo: null
plan_aprobado: false
rama: "feature/task-292-n2-parte-c-confirmar-so-en-confiar-init"
asignado_a: null
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion:
  calculada: "2026-12-29T19:59:47Z"
  nivel: "repo"
  n: 286
  por_fase: {implementacion: [45, 74], rondas: [0, 36], cierre: [37, 64]}
  total: [99, 153]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-29"
actualizado: "2026-12-29"
dependencias: ["TASK-265"]
---
## Objetivo

Troceo de la TASK-265 (parte c del plan): las ordenes de repo confiar, init y actualizar --plan aceptan --confirmar so con desafio objeto=, version (huella, hash del inventario, hash del plan) comprobada antes y despues del gesto. Antes de implementar, Carlos decide D7: si init y actualizar confirmados admiten la cuenta verificada sin personas.yml (por defecto no, fallan cerrado).

## Criterios de aceptacion

- [ ] Cada una de las tres ordenes rechaza sin firma valida sin escribir (test)
- [ ] El desafio de las ordenes de repo nombra el verbo y el objeto (test)
- [ ] Un cambio entre la vista y el gesto da version-cambiada o plan-distinto antes del gesto (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
