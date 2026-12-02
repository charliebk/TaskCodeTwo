---
id: TASK-055
titulo: "F7-2 Resultado obligatorio en cada tarea"
tipo: feature
sprint: 7
etiquetas: []
complejidad: null
modelo_sugerido: sonnet
estado: en-diseno
plan_aprobado: false
rama: feature/task-055-f7-2-resultado-obligatorio-en-cada-tarea
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 1836258
tokens_implementacion: null
tokens_revision: null
creado: 2026-11-14
actualizado: 2026-12-02
dependencias: [TASK-054a, TASK-054b]
---
## Objetivo

`## Resultado` obligatorio (qué se hizo, divergencias, hallazgos no corregidos)

Tarea F7-2 del plan (docs/plan/PLAN-TASKCODE-2.md). Dependencias en el plan: F7-1.

Ampliacion (Carlos, 2026-11-22; equivalente a TASK-137 del repo TaskCode): regla 4D. El cierre y la revision aseguran que no se entrega codigo 4D: 1) Duplicacion: dos funciones o tipos que hacen lo mismo con pequenas diferencias; se reutiliza y generaliza (POO, traits o composicion como eje). 2) Desviacion: salir del objetivo de la tarea; si hay que cambiar la expectativa se bifurca una tarea o se propone el cambio sin salir del objetivo. 3) Diluvio: avalanchas de lineas y tipos donde bastan pocas lineas eficientes. 4) Disfraz: premisas de caso resuelto que no hacen nada o no se comprueban (tests que no prueban, stubs que aparentan).

## Criterios de aceptacion
- [ ] `finish` lo exige
- [ ] test
- [ ] Cumple lo que pide la tarea F7-2 del plan y los requisitos que cita
- [ ] Las instrucciones de las revisoras (local y `tc2 hallazgos instrucciones` en CI) describen las 4D con un ejemplo de cada una y clasifican como IMPORTANTE la duplicacion y el disfraz reales
- [ ] El informe de revision lleva una seccion `## Regla 4D` con una linea por D (cumple o ID del hallazgo) y `finish` la exige, con su test
- [ ] La peticion de implementacion exige antes de pedir revision: buscar el helper existente antes de crear uno, citar el criterio que motiva cada cambio y comprobar por mutacion cada test nuevo, anotado en `## Autorrevision`

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-02T02:44:13Z | plan | automatico | persona | 0.20.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-02T02:54:57Z | diseno | agente:a0db4b17267d5a2b8 | 54 | 96696 | 1715136 | 24372 | 40 | 1836258 | - | - |
