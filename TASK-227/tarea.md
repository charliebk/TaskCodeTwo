---
formato: 2
id: "TASK-227"
titulo: "F9-3 parte b: aplicar y deshacer la cadena 2.x y prueba 2.0 a 2.1 (troceo de TASK-065)"
tipo: "feature"
sprint: 9
etiquetas: []
complejidad: "media"
carril: null
estado: "planificada"
motivo: null
plan_aprobado: false
rama: "feature/task-227-f9-3-parte-b-aplicar-y-deshacer-la"
asignado_a: null
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion:
  calculada: "2026-12-20T00:45:34Z"
  nivel: "repo"
  n: 239
  por_fase: {implementacion: [45, 66], rondas: [0, 45], cierre: [36, 59]}
  total: [95, 144]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-20"
actualizado: "2026-12-20"
dependencias: ["TASK-226"]
---
## Objetivo

Segunda parte de TASK-065 (F9-3), troceada por decision de Carlos (2026-12-19). Aplicar la cadena con --plan <hash> por la transaccion existente, marcador y deshacer, y paso 2 a 3 de prueba solo bajo cfg(test) con prueba de extremo a extremo. Plan de referencia: el plan-final de TASK-065, seccion Parte b.

## Criterios de aceptacion

- [ ] Un proyecto en formato 2 llega a la 2.1 de prueba con --simular y --plan <hash>, sin otra intervencion, con tareas e IDs intactos (test)
- [ ] Deshacer devuelve config y tareas al estado previo byte a byte y un fallo a mitad de cadena no deja nada a medias (test)
- [ ] Una segunda aplicacion dice nada que hacer y no crea commits (test)
- [ ] El paso de prueba solo existe en tests; la tabla real queda vacia

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
