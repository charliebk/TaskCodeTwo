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
tokens_revision: 17369617
creado: 2026-11-14
actualizado: 2026-12-11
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
| 2026-12-10T23:04:25Z | review | automatico | persona | 0.22.0 |
| 2026-12-11T01:52:29Z | review | automatico | persona | 0.22.0 |
| 2026-12-11T03:05:35Z | review | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-10T21:04:30Z | diseno | agente:a9ee04ff939a7c0e7 | 20 | 104750 | 641703 | 23478 | 38 | 769951 | - | - |
| 2026-12-10T21:50:21Z | implementacion | sesion:942a5ce5-2815-4c33-ad99-605763613359 | 146 | 229181 | 15096366 | 56376 | 2 | 15382069 | - | - |
| 2026-12-10T22:22:59Z | revision | agente:ac5c7c88912ce7a3d | 100 | 150655 | 6200229 | 32725 | 9 | 6383709 | 1 | rust-wasm-reviewer |
| 2026-12-10T22:22:59Z | revision | agente:a28d38842b942d61c | 68 | 216478 | 2783508 | 13232 | 7 | 3013286 | 1 | code-quality-reviewer |
| 2026-12-10T23:14:23Z | revision | agente:a0a78f84257a11ce2 | 46 | 120482 | 2222474 | 26919 | 2 | 2369921 | 2 | rust-wasm-reviewer |
| 2026-12-11T02:39:58Z | revision | agente:a36eb3237ed60b892 | 98 | 139982 | 5423040 | 39581 | 7 | 5602701 | 3 | rust-wasm-reviewer |

## Autorrevision

- rust-wasm-reviewer — 871c04e8
- code-quality-reviewer — 871c04e8
- 4D — 871c04e8: helper buscado (Tarea::escribir, Cuerpo::leer, config::leer, CLAVES_016, sha256::hex, serde_saphyr como en adopcion), usos buscados (CONFIG_RENOMBRADAS y claves_016 sustituidos por formato2::destino y plana_016; INVENTARIO_ILEGIBLE pasa a FICHERO_ILEGIBLE en sus 2 usos), criterios citados (C1-C4 de TASK-064a, ADR F1-12 decision 2, F1-11 decision 1, decision de Carlos sobre --config), 14 tests mutados
- rust-wasm-reviewer — 0fabe9a9
- code-quality-reviewer — 0fabe9a9
- 4D ronda 1 — 0fabe9a9: helper buscado (importar::fichero::sin_comillas reutilizada, crate::yaml::opciones), usos buscados (sin_comillas en importar y formato2; config_invalida e inventario_invalido en orden), criterios citados (IMP-1..3 y MEN-1..3 de rust-wasm, MEN-1..2 de code-quality, decision de Carlos sin-motivo), 9 tests mutados
- rust-wasm-reviewer — 3dc9993b
- 4D ronda 2 — 3dc9993b: helper buscado (sin_comillas ya no encaja: valor_016 corta en la comilla de cierre), usos buscados (sin_comillas de importar vuelve a ser privada, sin otros usos), criterios citados (NUEVO-1 de la ronda 2), 3 tests mutados
- rust-wasm-reviewer — 677b3dd0
- 4D ronda 3 — 677b3dd0: helper buscado (el lector de la 0.16, parseBloqueClaveValor de core/frontmatter.js, portado en vez de reglas propias), usos buscados (valor_016 solo desde plana_016; sin_comillas de importar no se toca), criterios citados (NUEVO-2 de la ronda 3, ADR F1-12 decision 2 sobre comillas simples), 7 tests mutados

## Revisores no relanzados

- ronda 2: code-quality-reviewer - solo tenia hallazgos MENOR pendientes y la correccion no toca sus ficheros

## Rondas extra

- Ronda 3: la decide Carlos (2026-12-10) para que un revisor verifique la correccion de NUEVO-1 (3dc9993b), el unico hallazgo de la ronda 2
- Ronda 4: la decide Carlos (2026-12-10) para verificar NUEVO-2, el lector de la config de la 0.16 portado tal cual (677b3dd0)
