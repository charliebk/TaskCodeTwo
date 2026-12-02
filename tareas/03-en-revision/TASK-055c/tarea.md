---
id: TASK-055c
titulo: "finish exige Regla 4D en el ultimo informe de revision (parte c de TASK-055)"
tipo: feature
sprint: 7
etiquetas: []
complejidad: null
modelo_sugerido: sonnet
estado: en-revision
plan_aprobado: true
rama: feature/task-055-f7-2-resultado-obligatorio-en-cada-tarea
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 1464199
tokens_implementacion: 10627731
tokens_revision: null
creado: 2026-12-02
actualizado: 2026-12-02
dependencias: [TASK-055b]
---
## Objetivo

Parte c del troceo de TASK-055 (F7-2 Resultado obligatorio en cada tarea), partes TASK-055a, TASK-055b, TASK-055c en la rama feature/task-055-f7-2-resultado-obligatorio-en-cada-tarea.

Entrega: `Terminar` (y `tc2 finish`) rechaza una tarea cuyo ultimo informe de revision guardado no trae `## Regla 4D` completa, leyendo los informes de la rama de estado.

## Criterios de aceptacion
- [ ] Sin `TASK-NNN/revision/revision-ia-*.json` en la rama de estado, `tc2 finish` sale `rechazada motivo=regla-4d-sin-informe`, sin merge (test unitario en `crates/tc2/src/ciclo/operacion.rs` y de integracion en `crates/tc2/tests/terminar.rs`)
- [ ] Si el informe de la ronda mas alta no tiene `## Regla 4D` o le falta alguna D, sale `rechazada motivo=regla-4d-sin-seccion`; si una ronda anterior no la tiene pero la ultima si, pasa (test con dos informes cuyos sha12 van en orden contrario a sus rondas)
- [ ] Repetir `tc2 review` republica el `.md` con la seccion (test sobre `GuardarRevision::aplicar` con un `.md` antiguo)
- [ ] `cargo xtask verificar --perfil rapida` en verde

## Autorrevision

- rust-wasm-reviewer — 5f426cd5
- 4D — 5f426cd5: helper buscado (Estado::rutas/leer_varios, InformeTarea::nuevo/markdown, regla_4d_completa, Fallo::de_tarea, catalogo ciclo, con_dueno/con_arreglo, CARPETA, GuardarRevision como escritor real en el test de integracion, EnMemoria y estado::prueba); usos buscados (Terminar::nueva, terminar_en y terminar::orden en todo el repo: los dos unitarios y tests/terminar.rs, ajustados; la ruta del informe queda en una sola fn ruta); criterios citados (C1 a C5 de la parte c); 11 tests mutados, los 11 en rojo
- Divergencias: el `arreglo=tc2 review <id>` se anade en finish solo para los dos motivos (con_arreglo solo conoce formato-1), como revision/mod.rs:256; `ruta_md` sustituida por `ficheros()` compartida por aplicar y los tests; el test de integracion guarda el informe con la transaccion GuardarRevision.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-02T05:47:33Z | plan | automatico | persona | 0.20.0 |
| 2026-12-02T05:53:05Z | approve | automatico | persona | 0.20.0 |
| 2026-12-02T05:53:06Z | start | automatico | persona | 0.20.0 |
| 2026-12-02T06:34:22Z | review | automatico | persona | 0.20.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-02T05:53:04Z | diseno | agente:a0aab223fa0a403b6 | 52 | 81615 | 1365089 | 17443 | 30 | 1464199 | - | - |
| 2026-12-02T06:34:22Z | implementacion | sesion:6d482018-73bb-4d45-a5fe-cfaccadcf4be | 18 | 19616 | 4048883 | 4714 | 0 | 4073231 | - | - |
| 2026-12-02T06:34:22Z | implementacion | agente:a81aea466c34713e2 | 94 | 175265 | 6339529 | 39612 | 5 | 6554500 | - | - |
