---
id: TASK-200a
titulo: "opcion --deshacer, rechazos y extracciones (parte a de TASK-200)"
tipo: feature
sprint: 9
etiquetas: []
complejidad: null
modelo_sugerido: sonnet
estado: en-revision
plan_aprobado: true
rama: feature/task-200-tc2-actualizar-deshacer-revert-por-pr-y
asignado_a: agente-claude
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 1319559
tokens_implementacion: 7877783
tokens_revision: null
creado: 2026-12-15
actualizado: 2026-12-16
dependencias: [TASK-199]
---
## Objetivo

Parte a del troceo de TASK-200 (tc2 actualizar --deshacer: revert por PR y congelacion (parte c de TASK-064c)), partes TASK-200a, TASK-200b en la rama feature/task-200-tc2-actualizar-deshacer-revert-por-pr-y.

`desmontar` sale de `vuelta_atras` y `abrir_clon` de `preparar_aplicacion` (extracciones puras); `leer_opciones` acepta `--deshacer`, excluyente con `--simular` y `--plan`; sin marcador con `completa: true` (`sin-migracion`) o sin el merge en `develop` (`sin-merge`) sale `rechazada` sin tocar nada; con todo valido, `rechazada motivo=sin-implementar` (transitorio, lo quita la parte b).

Objetivo de la tarea entera:

> Tras el merge del PR, tc2 actualizar --deshacer deja el revert del merge en la rama actualizar/deshacer, publicada, con la orden para abrir su PR, y un commit de congelacion publicado en la rama de estado, sin forzar ni borrar (F1-5). rama feature/task-064-f9-2-taskctl-actualizar; plan en tareas/01-en-diseno/TASK-064c/planificacion/plan-final.md (troceo decidido por Carlos el 2026-12-15).

## Criterios de aceptacion

- [x] `leer_opciones` (migrar.rs) acepta `--deshacer`, excluyente con `--simular`, `--plan` y `--config` (test `migrar::tests::deshacer_excluyente`)
- [x] Sin marcador o con `completa: false` sale `rechazada motivo=sin-migracion` y refs, `status` y marcador quedan igual (test `deshacer::tests::sin_marcador_completo_no_toca_nada`)
- [x] Con el verde publicado y un squash en `develop` (sin segundo padre `m.formato2`) sale `rechazada motivo=sin-merge` y `for-each-ref` queda igual en el clon y en el bare (test `actualizar_proyecto::deshacer_sin_merge_no_toca_nada`)
- [x] Quitar el worktree y volver a la rama previa sale de `vuelta_atras` a `desmontar(g, principal, m)` y la apertura del clon a `abrir_clon`, sin cambio de comportamiento (tests de vuelta atras existentes en verde)

## Resultado

Implementado por un subagente en la rama de la tarea (9ccd3b82, 63ea95ea, 9c75fdc5), revisado por quien orquesta. Parte a del troceo de TASK-200 decidido por Carlos.

- **Extracciones**: `desmontar(g, principal, m)` (`migrar/aplicar.rs`) sale de `vuelta_atras`, que la llama; `abrir_clon(g, dir)` (`migrar.rs`) sale de `preparar_aplicacion` (principal, rechazo `worktree-enlazado`, `dir_comun`, cerrojo sin espera). Sin cambio de comportamiento: tests de vuelta atras en verde.
- **`--deshacer`**: `Modo::Deshacer`; `leer_opciones` acepta `--deshacer` solo sin otro modo (con `--plan`, `--simular` o repetido, `uso`) y con `--config` o `--inventario` sale `uso`. `orden` lo despacha a `deshacer::orden` antes de `preparar_aplicacion` y de planificar (para ello el cuerpo de `orden` se parte en `planificar_orden` y `simulado`, sin cambio de logica).
- **`migrar/deshacer.rs`**: `leer` abre con `abrir_clon` y exige `completa && formato2` (si no, `rechazada motivo=sin-migracion`); `localizar_merge` con `git log --first-parent --merges --format=%H %P <punta> ^<m.sha>` sobre `refs/remotes/origin/<rama>` y despues `refs/heads/<rama>`, busca el merge cuyo segundo padre es `m.formato2`; si no, `rechazada motivo=sin-merge rama=<rama>` (pide `git fetch`, propone `git revert` a mano para squash o rebase). Con todo valido, **transitorio** `rechazada motivo=sin-implementar merge=<sha>` (3), que quita TASK-200b. Nada escribe refs ni toca el arbol.
- Textos `SIN_MIGRACION`, `SIN_MERGE`, `DESHACER_SIN_IMPLEMENTAR` (es/en); `USO_ACTUALIZAR` con `--deshacer` («de momento solo comprueba»: lo cambia 200b); `docs/referencia*.md` regenerados.
- Tests: `migrar::tests::deshacer_excluyente`; `deshacer::tests::sin_marcador_completo_no_toca_nada` (sin marcador, a medias sin SHA, `completa: false`; refs, `status`, worktrees y marcador iguales); `actualizar_proyecto::deshacer_sin_merge_no_toca_nada` (verde publicado; otro clon mete un merge ajeno y la migracion por squash en `develop`: `sin-merge` y `for-each-ref` igual en clon y bare; ademas una rama local con el merge `--no-ff` real y otro merge ajeno encima: `sin-implementar merge=<el real>` sin tocar nada).

**Mutaciones** (5, todas en rojo): sin la guarda `o.modo.is_none()`; sin comprobar `completa`; pasar por `preparar_aplicacion`; aceptar el primer merge sin mirar el segundo padre; quitar `desmontar` de `vuelta_atras`.

**Evidencia**: fmt y clippy `-D warnings` rc=0; `cargo xtask verificar --perfil rapida` en verde (lib 760 ok; `actualizar_proyecto` 30 ok).

**Desviaciones**: marcador `completa` sin `formato2` tambien da `sin-migracion`; `sin-implementar` lleva `merge=<sha>` para que el test vea que merge encontro; `RAMA_DESHACER` queda para 200b; extraccion de `planificar_orden` y `simulado`, mayor que lo minimo; `repo_aplicable` deja el bare sin `develop` y el test lo empuja antes.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-16T09:30:26Z | plan | automatico | persona | 0.22.0 |
| 2026-12-16T09:50:24Z | approve | automatico | persona | 0.22.0 |
| 2026-12-16T09:50:25Z | start | automatico | persona | 0.22.0 |
| 2026-12-16T10:54:07Z | review | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-16T09:35:13Z | diseno | agente:abadf7907c676060d | 44 | 87686 | 1211537 | 20292 | 25 | 1319559 | - | - |
| 2026-12-16T10:54:07Z | implementacion | sesion:d579cd00-f56b-4aed-a2cb-784b334c6317 | 14 | 10541 | 1248915 | 4884 | 1 | 1264354 | - | - |
| 2026-12-16T10:54:07Z | implementacion | agente:a19b3cfcfd241876c | 104 | 335343 | 6243680 | 34302 | 19 | 6613429 | - | - |

## Autorrevision

- rust-wasm-reviewer — 9c75fdc5
- code-quality-reviewer — 9c75fdc5
- 4D — 9c75fdc5: helper buscado (`git::{localizar_principal, commit_de, exigir}`, `marcador::{leer, ruta}`, fixtures `repo_016`, `repo_aplicable`, `publicada`, `bare`, `Fixture::otro_clon`), usos buscados (`desmontar` y `abrir_clon` extraidos, no copiados; llamadores de `vuelta_atras` y `preparar_aplicacion`), criterios citados (C1-C4 de la parte a), 5 mutaciones
