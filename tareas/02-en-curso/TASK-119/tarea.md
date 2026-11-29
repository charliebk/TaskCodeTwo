---
id: TASK-119
titulo: "Seguimiento de F3-1: menores aceptados de tc2 init"
tipo: fix
sprint: 0
etiquetas: [init, tests]
complejidad: simple
modelo_sugerido: sonnet
estado: en-curso
plan_aprobado: true
rama: fix/task-119-seguimiento-de-f3-1-menores-aceptados-de
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 1126520
tokens_implementacion: null
tokens_revision: null
creado: 2026-11-17
actualizado: 2026-11-29
dependencias: []
---
## Objetivo

Cerrar los MENORES aceptados en TASK-028.

## Criterios de aceptacion
- [ ] comillas() escapa tambien las comillas tipograficas que PowerShell trata como comillas y las ordenes no dependen de cfg!(windows) sino de la shell indicada (test por shell)
- [ ] Un git merge-base que falla por otro motivo que no sea 'sin ancestro' da no-comprobado, no sin-relacion (test)
- [ ] Las ordenes encadenadas funcionan en Windows PowerShell 5.1 o se dan por separado (test)
- [ ] Rutas de salida con un solo separador por sistema (test)

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-11-29T18:18:23Z | plan | automatico | persona | 0.20.0 |
| 2026-11-29T18:31:18Z | approve | automatico | persona | 0.20.0 |
| 2026-11-29T18:31:22Z | start | automatico | persona | 0.20.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-11-29T18:30:58Z | diseno | agente:a65cb356c468e07ba | 36 | 84991 | 1025098 | 16395 | 25 | 1126520 | - | - |
