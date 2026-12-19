---
formato: 2
id: "TASK-153"
titulo: "Regla 4D: SHA y primera linea de stderr"
tipo: "fix"
sprint: 0
etiquetas: ["regla-4d"]
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "fix/task-153-regla-4d-sha-y-primera-linea-de-stderr"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: null
tokens_implementacion: 14803480
tokens_revision: 6273215
creado: "2026-11-26"
actualizado: "2026-11-26"
dependencias: []
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

una validación única de SHA de commit (40 y 64), un único sha256 hex (distribucion) y denegada usa git::puerto::primera_linea. (docs/auditoria-4d-2026-11-25.md, ola 3)

## Criterios de aceptacion
- [ ] 4D-06 (Duplicacion IMPORTANTE, crates/tc2/src/hallazgos/orden.rs:609) corregido y comprobado contra el informe: Divergente. El SHA de commit se valida de cuatro formas: orden.rs:609-611 (40 o 64 en minúsculas), crates/tc2/src/hallazgos/ronda.rs:209-210 (40 con mayúsculas), verificacion/informe.rs:91-92 (40 en minúsculas) y plataforma/conexion.rs:271 (40 en cualquier...
- [ ] 4D-07 (Duplicacion IMPORTANTE, crates/tc2/src/confianza/cierre.rs:219) corregido y comprobado contra el informe: sha_hex (ring) es un segundo sha256 en hex junto a distribucion::sha256::hex (crates/distribucion/src/sha256.rs:15), que ya usan seleccion/catalogo.rs:108 e inventario.rs:226; verificacion/ejecutar.rs:156 usa el de cierre
- [ ] 4D-08 (Duplicacion IMPORTANTE, crates/tc2/src/estado/transaccion.rs:511) corregido y comprobado contra el informe: Divergente. denegada recalcula la primera línea no vacía del stderr, que ya es git::puerto::primera_linea (crates/tc2/src/git/puerto.rs:157-164). Con stderr vacío una da el literal sin traducir y la otra txt::SIN_MENSAJE traducido

## Resultado

Ola 3 de la auditoria 4D: una sola validacion de SHA de commit, un solo sha256 en hexadecimal y una sola regla de primera linea no vacia de stderr.

| ID | Commit | Que queda |
|---|---|---|
| 4D-06 | 8a2e4aa, 274c9ca, 59b76ce | Nueva `git::es_sha` (40 o 64 hex en minusculas) en `git/mod.rs`. Se borran `hallazgos::orden::es_sha` y `plataforma::conexion::sha_valido` (sus 12 llamadas en `github`, `gitlab` y `operaciones` usan `crate::git::es_sha`); `ronda::anterior`, `verificacion::informe` y la guarda de `Git::borrar_rama_de_estado` usan la misma funcion. `ronda::anterior` acepta ya el SHA de 64 y deja de aceptar mayusculas (su `to_ascii_lowercase` pasa a `clone`). 274c9ca: `if` colapsado que pidio clippy en `informe`. 59b76ce: `prs_abiertos` normaliza a minusculas antes de `es_sha` (ver divergencias) |
| 4D-07 | f805dde | Se borra `confianza::cierre::sha_hex` (ring). `cierre` (sha de cada fichero y `huella`), `confianza::Repo::id` y `verificacion::ejecutar::crear_captura` usan `distribucion::sha256::hex`. `ring` se queda en `tc2`: lo usan `plataforma::app_github` (firma RS256), `verificacion::ejecutar` (azar) y `tests/identidades.rs` |
| 4D-08 | 7ee87bb | Nueva `git::puerto::primera_linea_no_vacia(t) -> Option<&str>` (reexportada `pub(crate)` en `git`); `primera_linea` es `primera_linea_no_vacia(..).unwrap_or("sin mensaje")`, con la misma salida. `estado::transaccion::denegada` usa `crate::git::primera_linea_no_vacia` y conserva `txt::SIN_MENSAJE` traducido |

Tests nuevos: `git::tests::es_sha_admite_40_y_64_en_minusculas`, `hallazgos::ronda::tests::anterior_con_sha_de_64_y_sin_mayusculas`, `confianza::cierre::tests::huella_es_el_sha256_esperado` (valor esperado calculado con `sha256sum`, independiente del codigo) y `estado::transaccion::tests::denegada_toma_la_primera_linea_no_vacia_o_sin_mensaje_traducido` (con `Idioma::Es` y `Idioma::En`). Las tres aserciones de `sha_valido` de `plataforma::conexion::tests::ramas_y_shas` se quitan (las cubre el test de `es_sha`) y el test se llama ahora `ramas`.

Balance de funciones de produccion: −3 (`orden::es_sha`, `conexion::sha_valido`, `cierre::sha_hex`), +2 (`git::es_sha`, `puerto::primera_linea_no_vacia`): −1. Tests: +4.

Comprobacion final con `git grep` (`is_ascii_hexdigit`, `'a'..='f'`, `b'a'..=b'f'`, `len() == 40`, `sha_hex`, `ring::digest`, `find(|l| !l.is_empty())`, `sha_valido`): la regla de SHA de commit solo queda en `git::es_sha` y la primera linea no vacia solo en `puerto::primera_linea_no_vacia`. Quedan, y no son el mismo concepto:
- `distribucion/src/lib.rs:212`: hash sha256 de un fichero publicado (64 hex), en otro crate que no puede depender de `tc2`.
- `actualizar_cli.rs:502`: `ultima_linea`, la ultima linea no vacia recortada a 300 caracteres, no la primera.
- `tests/comun/mod.rs:202` (sha corto de 12) y `tests/recursos.rs:358` (huella hex): tests.

**Divergencias del plan.**
- `prs_abiertos` (`plataforma::operaciones`) tenia un contrato probado en `tests/prs_abiertos.rs` («un sha en mayusculas que sale en minusculas»): validaba en cualquier caso y normalizaba. Con `es_sha` a secas la suite completa fallo (`misma_lista_en_github_y_gitlab_sin_forks_y_paginada`). El plan solo preveia el cambio en `ronda::anterior`; para no romper ese contrato sin crear otra regla, `prs_abiertos` pasa a minusculas y luego valida con `es_sha` (59b76ce). El resto de llamadas de `github`/`gitlab` (que antes aceptaban mayusculas sin normalizar) ya las rechazan, como decidio la persona (respuesta 1 del plan).
- `ronda::anterior` normalizaba a minusculas; ahora rechaza mayusculas (riesgo aceptado en el plan).
- Tres commits para 4D-06 en vez de uno: el ajuste de clippy y el de `prs_abiertos` aparecieron despues del primero y no se reescribio la historia.
- Anotado sin hacer: el literal sin traducir `sin mensaje` de `git::puerto::primera_linea` sigue para la ola de i18n (decision 2 del plan). `estado::montaje::denegada` recibe la primera linea ya calculada por `primera_linea_error`, no la recalcula: no se toca.
- Rendimiento no medido: `confianza::cierre` hashea cada fichero del cierre con la implementacion propia de `distribucion` en vez de `ring`; la suite no cambia de tiempo de forma apreciable, pero no se ha medido con repos grandes.

**Verificacion.** `cargo fmt --all`, `cargo clippy -p tc2 --all-targets -- -D warnings` sin avisos y `cargo test --workspace --no-fail-fast` (target propio en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-153\target`) en verde tras 59b76ce: 51 binarios, 877 ok, 0 fallidos, 13 ignorados, sin relanzamientos por intermitencia. La primera ejecucion completa (antes de 59b76ce) paro en `prs_abiertos` por el fallo real descrito arriba.

## Autorrevision

- 4D — 59b76ce: helper buscado, usos buscados, criterios citados, 4 tests mutados
  - `git::es_sha` solo con 40 (`matches!(t.len(), 40)`) → rojo `git::tests::es_sha_admite_40_y_64_en_minusculas` y `hallazgos::ronda::tests::anterior_con_sha_de_64_y_sin_mayusculas`
  - `git::es_sha` aceptando tambien `A..F` → rojo los mismos dos tests
  - `cierre::huella` hasheando `&s.as_bytes()[1..]` (otro hash) → rojo `confianza::cierre::tests::huella_es_el_sha256_esperado`
  - `primera_linea_no_vacia` con `.next()` (primera linea aunque este vacia) → rojo `estado::transaccion::tests::denegada_toma_la_primera_linea_no_vacia_o_sin_mensaje_traducido`
  - Helper buscado: `git grep "fn es_sha|sha_valido|sha_hex|sha256::hex|primera_linea"` (existian `orden::es_sha`, `conexion::sha_valido`, `cierre::sha_hex`, `distribucion::sha256::hex` y `puerto::primera_linea`). Usos buscados: `is_ascii_hexdigit`, `'a'..='f'`, `b'a'..=b'f'`, `len() == 40`, `ring::digest`, `find(|l| !l.is_empty())`. Criterios citados: 4D-06, 4D-07 y 4D-08 de `docs/auditoria-4d-2026-11-25.md`
- rust-wasm-reviewer — e8036d0
- 4D menores — dfaf779: usos buscados (40 hex, borrar_rama_de_estado), 1 test mutado (guarda anulada: rojo)

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-11-26T04:42:08Z | plan | automatico | persona | 0.19.0 |
| 2026-11-26T04:42:27Z | approve | automatico | persona | 0.19.0 |
| 2026-11-26T04:42:30Z | start | automatico | persona | 0.19.0 |
| 2026-11-26T06:06:16Z | review | automatico | persona | 0.19.0 |
| 2026-11-26T07:43:34Z | finish | automatico | persona | 0.19.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-11-26T06:06:16Z | implementacion | sesion:6d586b4b-ce56-4c3e-946e-1fba162b4dca | 30 | 17159 | 5884536 | 7735 | 1 | 5909460 | - | - |
| 2026-11-26T06:06:16Z | implementacion | agente:aa9572e91c53e9c46 | 144 | 460433 | 8401222 | 32221 | 16 | 8894020 | - | - |
| 2026-11-26T07:06:04Z | revision | agente:a47c89a1e81e4cf79 | 112 | 152842 | 6101209 | 19052 | 11 | 6273215 | 1 | rust-wasm-reviewer |

## Verificacion ligera

- 2026-11-26T07:07:25Z: ronda 1; commit revisado 96271bfd59c2aff4d4881be29b40f12b3c02cb79; commit verificado dfaf779db76a099dcfd210b7b75f069012fa1f3c; ficheros: crates/tc2/src/git/puerto.rs, crates/tc2/src/i18n/catalogo/plataforma.rs; corregidos: MEN-1, MEN-3; pendientes: MEN-2, MEN-4

## Duracion

- Estimada: 45 min
- Real (de la rama abierta al cierre con merge, sin pausas): 181 min
- Paso de la hora: 181 min reales frente a 45 estimados
- Cierre (finish): 2159 s, de 2026-11-26T07:07:35Z a 2026-11-26T07:43:34Z
