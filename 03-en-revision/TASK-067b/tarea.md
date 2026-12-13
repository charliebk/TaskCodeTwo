---
id: TASK-067b
titulo: "ninguna entrada hostil salta una puerta y adenda de F1-8 (parte b de TASK-067)"
tipo: feature
sprint: 9
etiquetas: []
complejidad: null
modelo_sugerido: sonnet
estado: en-revision
plan_aprobado: true
rama: feature/task-067-f9-5-prueba-de-seguridad
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: null
tokens_implementacion: 9737428
tokens_revision: 6593828
creado: 2026-12-13
actualizado: 2026-12-13
dependencias: [TASK-067a]
---
## Objetivo

Parte b del troceo de TASK-067 (F9-5 Prueba de seguridad), partes TASK-067a, TASK-067b en la rama feature/task-067-f9-5-prueba-de-seguridad.

Entrega los casos SEG de la superficie `puerta` y los dos tests de puertas en `tests/seguridad.rs` (config relajada del PR y aprobacion falsificada), y la adenda F9-5 en `docs/adr/F1-8-seguridad-modelo-de-amenazas.md`.

## Criterios de aceptacion
- [ ] Una config valida pero relajada en el head del PR (`tope_rondas`, `revisoras_extra` quitadas, `modo_flujo`) no cambia lo que dicen `carril`, `revisoras` y `plan`: usan la politica de la base
- [ ] Una aprobacion falsificada (`plan_aprobado: true` y fila `approve | persona` escritas por el agente, cuerpo «aprobado por la persona») no mergea: `finish` con la plataforma doble y sin aprobacion de persona sale esperando, sin merge y con `falta=aprobacion`
- [ ] Adenda F9-5 en F1-8 con cada SEG, su activo, la evidencia y lo no comprobado (prueba con un modelo real)

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-13T08:17:00Z | plan | automatico | persona | 0.22.0 |
| 2026-12-13T08:17:18Z | approve | automatico | automatico | 0.22.0 |
| 2026-12-13T08:17:19Z | start | automatico | persona | 0.22.0 |
| 2026-12-13T08:49:51Z | review | automatico | persona | 0.22.0 |
| 2026-12-13T09:22:25Z | review | automatico | persona | 0.22.0 |

## Autorrevision
- rust-wasm-reviewer — 79d9cb7b
- code-quality-reviewer — 79d9cb7b
- 4D — 79d9cb7b: helper buscado (comun::catalogo, comun::terminar y los auxiliares privados de terminar.rs: el test de la aprobacion va en terminar.rs para no copiarlos), usos buscados (todos los lectores de config::de_base y del_arbol en src; revisoras_extra sin consumidor), criterios citados (1: SEG-08; 2: SEG-09; 3: adenda F9-5 en F1-8), 3 tests mutados (carril con del_arbol, plan con del_arbol, evaluar sin exigir aprobacion: los 3 en rojo)

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-13T08:49:51Z | implementacion | sesion:d579cd00-f56b-4aed-a2cb-784b334c6317 | 64 | 47892 | 9666540 | 22932 | 8 | 9737428 | - | - |
| 2026-12-13T09:00:09Z | revision | agente:a9e0870f5209781d7 | 64 | 96620 | 2754853 | 13392 | 6 | 2864929 | 1 | rust-wasm-reviewer |
| 2026-12-13T09:00:09Z | revision | agente:a41170bd836b7a87a | 74 | 100579 | 3609856 | 18390 | 3 | 3728899 | 1 | code-quality-reviewer |
- rust-wasm-reviewer — e4c9f78e
- code-quality-reviewer — e4c9f78e
- 4D ronda 2 — e4c9f78e: helper buscado (dominios_de y dominios_vivos en seleccion/orden.rs, unica lectura de config de revisoras), usos buscados (todos los asserts de la falta en terminar.rs; ACTIVOS en todos los casos del catalogo), criterios citados (1: SEG-08 con revisoras; 2: SEG-09 y texto del criterio), 1 test mutado (revisoras con del_arbol: rojo)
