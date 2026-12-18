---
id: TASK-217a
titulo: "tc2 doctor avisa de la 0.23 activa en un proyecto migrado (parte a de TASK-217)"
tipo: feature
sprint: 9
etiquetas: []
complejidad: null
modelo_sugerido: sonnet
estado: en-curso
plan_aprobado: true
rama: feature/task-217-convivencia-de-tc2-y-taskcode-0-23-en-la
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 6983076
tokens_implementacion: null
tokens_revision: null
creado: 2026-12-18
actualizado: 2026-12-18
dependencias: []
---
## Objetivo

Parte a del troceo de TASK-217 (Convivencia de tc2 y TaskCode 0.23 en la misma maquina), partes TASK-217a, TASK-217b en la rama feature/task-217-convivencia-de-tc2-y-taskcode-0-23-en-la.

Entrega: `tc2 doctor` avisa en un proyecto de formato 2 si el plugin TaskCode 0.23 sigue habilitado o la status line efectiva es la de `taskctl`, con el arreglo (`enabledPlugins false` en `.claude/settings.json`), y el reconocedor de la status line `taskctl` compartido con desinstalar.

Objetivo de la tarea entera:

> Estrategia de Carlos (2026-12-18, patron estrangulador): tc2 y TaskCode legacy 0.23 conviven en la maquina hasta que tc2 demuestre que hace lo mismo o mejor. En un proyecto migrado a tc2 solo actua tc2; en uno sin migrar, solo la 0.23. Va antes de migrar este repo (TASK-040).

## Criterios de aceptacion

- [ ] En un proyecto de formato 2, si `taskcode-plugin` esta habilitado (usuario sin anulacion de proyecto o local), `tc2 doctor` da `legado taskcode-plugin aviso` con la clave y el arreglo `enabledPlugins false` en `.claude/settings.json`; con `false` en el proyecto no da el aviso (test)
- [ ] En un proyecto de formato 2 con `statusLine` efectiva `taskctl ...`, `tc2 doctor` da `legado status-line aviso`; si la de proyecto es la de tc2, no (test)
- [ ] En un proyecto 0.16, `tc2 doctor` no da hallazgos `legado` (test)
- [ ] El reconocedor de la status line `taskctl` es una sola funcion, usada por desinstalar y doctor (tests de `desinstalar` en verde)

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-18T22:34:53Z | plan | automatico | persona | 0.22.0 |
| 2026-12-18T22:44:55Z | approve | automatico | persona | 0.22.0 |
| 2026-12-18T22:44:56Z | start | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-18T22:43:26Z | diseno | agente:a65fd1d73bd7dc14c | 108 | 203254 | 6747548 | 32166 | 67 | 6983076 | - | - |
