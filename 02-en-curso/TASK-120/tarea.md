---
id: TASK-120
titulo: "Seguimiento de F3-2: menores aceptados de tc2 import"
tipo: fix
sprint: 0
etiquetas: [importar, tests]
complejidad: simple
modelo_sugerido: sonnet
estado: en-curso
plan_aprobado: true
rama: fix/task-120-seguimiento-de-f3-2-menores-aceptados-de
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 646317
tokens_implementacion: null
tokens_revision: null
creado: 2026-11-17
actualizado: 2026-11-29
dependencias: []
---
## Objetivo

Cerrar los MENORES aceptados en TASK-029.

## Criterios de aceptacion
- [ ] Una cabecera con --- y espacio final o con linea en blanco previa se reconoce o se avisa (test en importar/fichero.rs)
- [ ] Sin cabecera, el lote no depende solo del slug del nombre del fichero o se avisa de ello; renombrar no duplica (test)
- [ ] Un tarea.md ilegible no hace que un import repetido la vuelva a crear (test)
- [ ] Una dependencia a una tarea descartada avisa; el error de TASK-NNN externa lleva referencia= y linea=; sprint 0 sin cabecera ni --sprint avisa (tests)

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-11-29T18:18:34Z | plan | automatico | persona | 0.20.0 |
| 2026-11-29T20:19:09Z | approve | automatico | persona | 0.20.0 |
| 2026-11-29T20:19:11Z | start | automatico | persona | 0.20.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-11-29T18:30:59Z | diseno | agente:a19be0ff7f8582876 | 28 | 64669 | 565471 | 16149 | 22 | 646317 | - | - |
