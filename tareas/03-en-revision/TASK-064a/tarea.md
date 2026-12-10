---
id: TASK-064a
titulo: "conversion a formato 2 y plan con hash de contenido (parte a de TASK-064)"
tipo: feature
sprint: 9
etiquetas: []
complejidad: null
modelo_sugerido: sonnet
estado: en-revision
plan_aprobado: true
rama: feature/task-064-f9-2-taskctl-actualizar
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 769951
tokens_implementacion: 15382069
tokens_revision: null
creado: 2026-11-14
actualizado: 2026-12-10
dependencias: [TASK-018, TASK-063b]
---
## Objetivo

Parte a del troceo de TASK-064 (F9-2 taskctl actualizar), partes TASK-064a, TASK-064b, TASK-064c en la rama feature/task-064-f9-2-taskctl-actualizar.

Crear `migrar/formato2.rs` con la conversion pura de `tarea.md` (de formato 1 a formato 2) y de la config. `planificar` la usa y añade `hash=` a las acciones de tarea y a `config#formato`. No toca git: sale en `--simular`.

Objetivo de la tarea entera:

> `taskctl actualizar`: lleva `tareas/` a la rama de estado aplanando las carpetas por estado (una carpeta fija por tarea) y conservando historial, migra la config, conserva IDs, dependencias e hitos; vuelta atrás con un comando
>
> Tarea F9-2 del plan (docs/plan/PLAN-TASKCODE-2.md). Dependencias en el plan: F9-1, F2-3.

## Criterios de aceptacion

- [ ] `formato2::tarea(texto)` da texto que `tarea::leer` carga como formato 2. Conserva id, titulo, dependencias, sprint, etiquetas y las claves desconocidas, y el cuerpo byte a byte.
- [ ] Aplica el ADR F1-12 punto 2: - retira `revision_codex` y `ultimo_commit_revisado`; - pasa a `roles` `modelo_sugerido`, `skills_recomendados`, `regla_seleccion_skill` y `agente_revisor`; - deja `carril` y `estimacion` a null; - las archivadas salen con `estado: "descartada"` y su `motivo`, o null.
- [ ] `formato2::config(texto)` empieza por `---`, añade `formato: 2` y renombra las claves de `CONFIG_RENOMBRADAS`. El resultado lo acepta `config::leer`.
- [ ] `planificar` incluye `hash=` en cada accion de tarea y de config. Dos llamadas dan el mismo hash, y con `formato: 2` el plan sigue vacio.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-10T20:50:49Z | plan | automatico | persona | 0.22.0 |
| 2026-12-10T21:04:49Z | approve | automatico | automatico | 0.22.0 |
| 2026-12-10T21:04:51Z | start | automatico | persona | 0.22.0 |
| 2026-12-10T21:50:21Z | review | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-10T21:04:30Z | diseno | agente:a9ee04ff939a7c0e7 | 20 | 104750 | 641703 | 23478 | 38 | 769951 | - | - |
| 2026-12-10T21:50:21Z | implementacion | sesion:942a5ce5-2815-4c33-ad99-605763613359 | 146 | 229181 | 15096366 | 56376 | 2 | 15382069 | - | - |

## Autorrevision

- rust-wasm-reviewer — 871c04e8
- code-quality-reviewer — 871c04e8
- 4D — 871c04e8: helper buscado (Tarea::escribir, Cuerpo::leer, config::leer, CLAVES_016, sha256::hex, serde_saphyr como en adopcion), usos buscados (CONFIG_RENOMBRADAS y claves_016 sustituidos por formato2::destino y plana_016; INVENTARIO_ILEGIBLE pasa a FICHERO_ILEGIBLE en sus 2 usos), criterios citados (C1-C4 de TASK-064a, ADR F1-12 decision 2, F1-11 decision 1, decision de Carlos sobre --config), 14 tests mutados
