---
id: TASK-063b
titulo: "bloques de adopcion (uso, hecho a mano, sin clasificar) (parte b de TASK-063)"
tipo: feature
sprint: 9
etiquetas: []
complejidad: null
modelo_sugerido: sonnet
estado: en-revision
plan_aprobado: true
rama: feature/task-063-f9-1-taskctl-actualizar-simular
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 623419
tokens_implementacion: 10927069
tokens_revision: null
creado: 2026-12-10
actualizado: 2026-12-10
dependencias: [TASK-063a]
---
## Objetivo

Parte b del troceo de TASK-063 (F9-1 taskctl actualizar --simular), partes TASK-063a, TASK-063b en la rama feature/task-063-f9-1-taskctl-actualizar-simular.

Los bloques de uso de campos (F1-9), hecho a mano (F1-11) y lo que nombra TaskCode sin clasificar, medidos en la copia de OpenDockTrading. Completa el informe de F9-1. Unos 35 min.

## Criterios de aceptacion
- [ ] El informe incluye el bloque «uso»: los campos de F1-9 con tareas fuera del valor por defecto, calculado de las tareas leidas
- [ ] El bloque «hecho a mano» lista las practicas con `fichero:lineas` y su `cubierto_por` o su accion segun F1-11, y los ficheros que nombran taskctl o TaskCode sin clasificar
- [ ] Las cifras de la copia de OpenDockTrading son comparables a las del ADR: 96 tareas, 2 a `descartada`, 192 claves retiradas, 91/973 con la 2.0.0 prevista (sin la 2.0: 0/1064)

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-10T18:40:15Z | plan | automatico | persona | 0.22.0 |
| 2026-12-10T18:46:49Z | approve | automatico | automatico | 0.22.0 |
| 2026-12-10T18:46:50Z | start | automatico | persona | 0.22.0 |
| 2026-12-10T19:03:48Z | review | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-10T18:46:38Z | diseno | agente:a0daace3068200da5 | 24 | 72729 | 532236 | 18430 | 34 | 623419 | - | - |
| 2026-12-10T19:03:48Z | implementacion | sesion:942a5ce5-2815-4c33-ad99-605763613359 | 96 | 87591 | 10798922 | 40460 | 6 | 10927069 | - | - |

## Autorrevision

- rust-wasm-reviewer — f82f8908
- code-quality-reviewer — f82f8908
- 4D — f82f8908: helper buscado (Accion/LineaAccion, Vista::leer_varios, yaml::partir, CLAVES_V1, tarea::texto::plegar, crate::yaml::opciones; no habia calculo de uso ni inventario en crates/), usos buscados (planificar y leer_opciones de migrar; slug de la 2.0 no vale para la rama de la 0.16), criterios citados (C1 uso, C2 hecho a mano y sin clasificar, C3 cifras de OpenDockTrading), 13 tests mutados
