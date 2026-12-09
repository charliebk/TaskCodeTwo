---
id: TASK-089b
titulo: "formula pura y `tc2 metricas --acierto` (parte b de TASK-089)"
tipo: feature
sprint: 8
etiquetas: []
complejidad: null
modelo_sugerido: sonnet
estado: en-revision
plan_aprobado: true
rama: feature/task-089-f8-6-medicion-del-acierto-de-skills-agen
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: null
tokens_implementacion: 5576509
tokens_revision: 3467086
creado: 2026-12-08
actualizado: 2026-12-09
dependencias: [TASK-089a]
---
## Objetivo

Parte b del troceo de TASK-089 (F8-6 Medicion del acierto de skills, agentes y modelo), partes TASK-089a, TASK-089b, TASK-089c en la rama feature/task-089-f8-6-medicion-del-acierto-de-skills-agen.

Toca `metricas/acierto.rs` (nuevo), `metricas/mod.rs`, `i18n/catalogo/metricas.rs`; tests 1, 2, 6 y la mitad de `--acierto` del 3. Parte de los datos de la parte a.

## Criterios de aceptacion
- [ ] `tc2 metricas --acierto` da, por cada `(dimension, rol, estrato)`, que skill, agente, modelo o revisora rinde peor para su coste con la formula del plan, o `sin-datos-suficientes` / `sin-contraste` / `sin-diferencia-clara`, en tabla y con `--json`
- [ ] Pesos 5/3/1, `N_MIN = 3` y `UMBRAL_CLARO = 1.5` estan fijados por el test `acierto::formula_fija_pesos_y_umbrales`, y el resultado no depende del orden de las tareas
- [ ] La salida avisa de que el modelo medido es el anotado, no el usado

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-08T23:22:18Z | plan | automatico | persona | 0.22.0 |
| 2026-12-08T23:23:32Z | approve | automatico | persona | 0.22.0 |
| 2026-12-08T23:23:33Z | start | automatico | persona | 0.22.0 |
| 2026-12-09T00:05:54Z | review | automatico | persona | 0.22.0 |
| 2026-12-09T00:47:15Z | review | automatico | persona | 0.22.0 |

## Autorrevision

- rust-wasm-reviewer — d19e046e
- code-quality-reviewer — d19e046e
- 4D — d19e046e: helper buscado (fila_vacia de fila.rs reutilizado en tests, con_datos_y_ci/ci_json/millones/decimal/uso de metricas/mod.rs; ROLES y HallazgoUnico de 089a), usos buscados (opciones de metricas y su motivo de uso; literales de Fila sin tocar), criterios citados (1, 2 y 3 en los doc-comments de los 4 tests), 7 tests mutados (peso, banda 1,5, N_MIN, comparador, ronda 1, indice de diseno, sin-contraste: los 7 en rojo)

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-09T00:05:54Z | implementacion | sesion:942a5ce5-2815-4c33-ad99-605763613359 | 46 | 148191 | 5405584 | 22688 | 0 | 5576509 | - | - |
| 2026-12-09T00:14:15Z | revision | agente:a180f53aa3f8e8cde | 30 | 104308 | 1334768 | 9648 | 4 | 1448754 | 1 | rust-wasm-reviewer |
| 2026-12-09T00:14:15Z | revision | agente:a351a35992b6af7dd | 40 | 115073 | 1891004 | 12215 | 2 | 2018332 | 1 | code-quality-reviewer |
- rust-wasm-reviewer — 8cc91e43
- code-quality-reviewer — 8cc91e43
- 4D ronda 2 — 8cc91e43: helper buscado (agregado::redondeo, fila_vacia, tarea() de los tests), usos buscados (medir y escapados_de: sus dos llamadores en mod.rs), criterios citados (IMP-1, IMP-2, H1 a H4 en los doc-comments), 13 tests mutados (12 en rojo; el desempate por valor es equivalente)
