---
formato: 2
id: "TASK-056c"
titulo: "hotfix por review y finish y release reproducible (parte c de TASK-056)"
tipo: "feature"
sprint: 7
etiquetas: []
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-056-f7-3-release-y-hotfix-con-tag-y-notas-de"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 1235899
tokens_implementacion: 19272565
tokens_revision: 1642117
creado: "2026-12-02"
actualizado: "2026-12-02"
dependencias: ["TASK-056b"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte c del troceo de TASK-056 (F7-3 release y hotfix con tag y notas desde los PR), partes TASK-056a, TASK-056b, TASK-056c en la rama feature/task-056-f7-3-release-y-hotfix-con-tag-y-notas-de.

Entrega: `review` y `finish` aceptan `hotfix/*` contra `main`; `finish` mergea en `main`, pone el tag de parche, abre y mergea la vuelta a `develop` y solo entonces escribe `terminada`; test de ciclo completo que demuestra la release reproducible.

## Criterios de aceptacion
- [x] T7 en verde: ciclo release -> hotfix -> release en un bare local, con arboles iguales, la correccion presente y notas sin repetidos
- [x] T8 en verde: otra rama contra `main` sigue saliendo `carril-no-soportado`
- [x] `crates/tc2/tests/terminar.rs` y `crates/tc2/tests/revision.rs` siguen en verde, salvo el test que esperaba el rechazo de `hotfix/`, que se adapta
- [x] `cargo xtask verificar --perfil rapida` en verde

## Resultado

- Hecho: `review` y `finish` aceptan `hotfix/*` contra `main` (guarda en `revision::rama_y_base` con `tarea::PREFIJO_HOTFIX`; otra rama contra `main` sigue `carril-no-soportado`). `finish` de un hotfix (`crates/tc2/src/terminar/hotfix.rs`), por etapas decididas por el estado de Git: sin release previa en `main`, `rechazada motivo=sin-release-previa` sin conectar; con las puertas de `main` en verde mergea; pone el tag de parche `siguiente_parche(ultimo_tag(M^1))` sobre el merge M con sus notas; abre la vuelta a `develop` (`esperando vuelta=<n> tag=<t>`) y, con sus puertas en verde, la mergea; solo entonces `terminada`. Repetir converge. Lo comun de `release` y el hotfix vive en `terminar::{merge_en_main, tag_sobre_merge, abrir_esperando}` sin copia; `distribucion::siguiente_parche` nuevo.
- Evidencia: T7 `ciclo_release_hotfix_release_reproducible` (release v0.1.0 -> hotfix v0.1.1 con vuelta -> release v0.2.0 en un bare local: arboles, correccion presente, notas sin repetidos), T7b, T7c, T8, T9; `tests/terminar.rs`, `tests/release.rs`, `tests/revision.rs` y `tests/toma.rs` en verde; `cargo xtask verificar --perfil rapida` en verde sin bloqueos del antivirus; 11 mutantes del implementador y 3 de 4 del revisor en rojo.
- Revision ronda 1: aprobada. Aceptados sin corregir: MEN-1 (ningun test del hotfix mete un commit en `main` entre el merge y el tag; el mutante «tag sobre la punta» sobrevive; el codigo busca el merge por segundo padre como `release`, cuyo test si lo cubre) y MEN-2 (con un parche en el limite sale un error sin motivo).
- Release reproducible probada con bare local y plataforma doble, no contra GitHub ni GitLab reales; el check `carril` sigue sin publicarse (seguimiento aparte).

## Autorrevision

- rust-wasm-reviewer — f58e6469
- 4D — f58e6469: helper buscado (integrar_pr, integrar, git::ultimo_tag/merge_con_segundo_padre/notas_release/tag_anotado/traer/es_ancestro/en_origin, distribucion::partes_version, revision::titulo_pr/cuerpo_pr, Terminar y con_worktree; release::poner_tag y release::abrir movidos a terminar como tag_sobre_merge, merge_en_main y abrir_esperando, sin copia; literal hotfix/ a PREFIJO_HOTFIX en los tres sitios; fixtures en_revision* generalizados con Caso y lanzar() comun a finish y release); usos buscados (dobles Apuntes reutilizados tras mergear: solo con Nada; test que esperaba el rechazo de hotfix/ adaptado); criterios citados (T7, T7b, T7c, T8, T9 y no regresion); 11 tests mutados, los 11 en rojo
- Divergencias: la busqueda del merge (merge_en_main, con merge-no-encontrado) va aparte de tag_sobre_merge porque el hotfix necesita M antes del tag; abrir_esperando recibe la clave (pr o vuelta); MERGE_NO_ENCONTRADO sin el hueco del tag.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-02T13:11:55Z | plan | automatico | persona | 0.20.0 |
| 2026-12-02T13:18:39Z | approve | automatico | persona | 0.20.0 |
| 2026-12-02T13:18:41Z | start | automatico | persona | 0.20.0 |
| 2026-12-02T14:18:26Z | review | automatico | persona | 0.20.0 |
| 2026-12-02T15:05:01Z | finish | automatico | persona | 0.20.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-02T13:18:38Z | diseno | agente:a0b1670d9f79a0bce | 42 | 87324 | 1126345 | 22188 | 29 | 1235899 | - | - |
| 2026-12-02T14:18:26Z | implementacion | sesion:6d482018-73bb-4d45-a5fe-cfaccadcf4be | 24 | 21479 | 7390258 | 6332 | 0 | 7418093 | - | - |
| 2026-12-02T14:18:26Z | implementacion | agente:abb3d7e521911f032 | 128 | 237233 | 11548196 | 68915 | 13 | 11854472 | - | - |
| 2026-12-02T14:30:43Z | revision | agente:abae9b9e9c03aceb6 | 28 | 131506 | 1496622 | 13961 | 3 | 1642117 | 1 | rust-wasm-reviewer |

## Duracion

- Estimada: 135 min
- Real (de la rama abierta al cierre con merge, sin pausas): 106 min
- Paso de la hora: 106 min reales frente a 135 estimados
- Cierre (finish): 2056 s, de 2026-12-02T14:30:45Z a 2026-12-02T15:05:01Z
