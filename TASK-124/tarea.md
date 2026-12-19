---
formato: 2
id: "TASK-124"
titulo: "Seguimiento de F3-5: menores aceptados de tc2 board y status"
tipo: "fix"
sprint: 0
etiquetas: ["tablero", "tests"]
complejidad: "simple"
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "fix/task-124-seguimiento-de-f3-5-menores-aceptados-de"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 1048755
tokens_implementacion: 7478540
tokens_revision: null
creado: "2026-11-17"
actualizado: "2026-11-30"
dependencias: []
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Cerrar los MENORES aceptados en TASK-032.

## Criterios de aceptacion
- [x] La linea Ilegibles: pasa por sanear y sanear filtra U+2060..2064, U+00AD y U+061C (test en tablero.rs) — `texto_board` sanea cada entrada con `sanear(x, MAX_QUIEN)`; `tablero::tests::el_texto_ajeno_se_sanea` con `"TASK-0\u{1b}[31m1\u{2060}0"` exige `Ilegibles: TASK-0 [31m10` sin ESC ni U+2060; el filtro de U+2060..2064, U+00AD y U+061C ya lo afirmaba `sanear_quita_controles_y_formato_y_acota` (TASK-084 R1-02)
- [x] Con varios PR en la misma rama se prefiere uno que no es borrador; respuesta invalida de prs_abiertos con texto propio (tests) — `cruzar` con `min_by_key(|p| (p.borrador, p.numero))`, test `tablero::tests::cruzar_prefiere_el_pr_que_no_es_borrador` (#3 borrador y #8 listo -> `(8, false)`; dos listos #11 y #3 -> #3; dos borradores -> #3); `SHA_DE_PR_ABIERTO`/`SHA_DE_MR_ABIERTO` en `i18n/catalogo/plataforma.rs`, usados en `github.rs` y `gitlab.rs`; `tests/prs_abiertos.rs::sha_invalido_falla_y_rama_rara_se_salta` comprueba el diagnostico en es y en en en las dos plataformas
- [x] El test de C3a distingue el orden de listas (estado con al menos dos listas) — `board_next_y_roadmap_dicen_lo_mismo` inserta TASK-013 planificada sin dependencias (con `v2`, ahora `pub(crate)` en el modulo de tests de `roadmap`) y exige `listas.len() >= 2`; con `s.listas.iter().rev()` en `tablero()` sale ROJO
- [x] El texto de board y status sin --json sale en el idioma de la persona sin cambiar el --json (test) — etiquetas en `i18n/catalogo/tablero.rs`; `tablero::tests::texto_en_el_idioma_de_la_persona` (En y Es, informe igual) y en `tests/tablero.rs::dos_clones_dan_lo_mismo` `orden_board(.., false, Idioma::En, ..)` en ingles, `status` en ingles, y el `texto=` del `--json` pedido en ingles sigue en espanol (empieza por `Tablero · commit`) (ademas del JSON igual byte a byte entre idiomas)
- [x] La adenda de F1-4 dice que solo board escribe avisos en stderr — con D1 = a: «solo `board` escribe avisos de plataforma de una línea en stderr con código 0 (corregido en TASK-124); `status` no consulta la plataforma y solo escribe los avisos locales de la adenda de TASK-079 y de F3-10» (`docs/adr/F1-4-operaciones-git-y-contrato-de-salida.md`, adenda de TASK-032)

## Resultado

Un commit de codigo, `a2c12f71`; D1 = a, D2 = a, D3 = a, D4 = a, sin trocear.

- **C1.** `Ilegibles:` sanea cada entrada con `sanear` y `MAX_QUIEN`; la
  lista de caracteres de formato sigue siendo solo `dato::es_de_formato`.
  El `ilegibles=` del JSON no se sanea (fuera de alcance; el plan lo dejo
  como riesgo).
- **C2.** `cruzar` prefiere el PR que no es borrador (MEN-2 de TASK-032);
  el que no es borrador gana tambien a uno mas antiguo en borrador de la
  misma rama. `prs_abiertos` invalida con `SHA_DE_PR_ABIERTO` (GitHub) y
  `SHA_DE_MR_ABIERTO` (GitLab); `RAMA_BASE_O_SHA` y `RAMA_DESTINO_O_SHA`
  quedan para `estado-puertas`.
- **C3.** Segunda lista con `v2` (D4 = a); la referencia de `roadmap` no
  cambia.
- **C4.** 14 textos nuevos en el catalogo de tablero (titulos de grupo,
  cabecera, `sincronizado`, `ninguna`, `sin actividad hace`, recuento,
  `Ilegibles:`, `(borrador)`, `nada en marcha...`, `pendientes`,
  `sin actividad`). `Tablero::grupos()` da `&'static Texto`;
  `linea_status`, `texto_board`, `board_de`, `status_en` y `board_en`
  reciben `idioma`. `orden_board` usa `Idioma::Es` para el texto con
  `--json` (D3 = a). **Desviacion menor:** la palabra `commit` de la linea
  de `status` se queda literal: es el nombre de la clave y seria igual en
  los dos idiomas (`catalogo_completo` exige es != en). Los valores de
  `plataforma` (`ok`, `no-consultada`...) no se traducen.
- **C5.** Redaccion de D1 = a en la adenda de TASK-032 de F1-4.
- **Verificacion.** `cargo fmt --all --check` ok; `cargo clippy --workspace
  --all-targets --locked -- -D warnings` ok; `cargo test --workspace --locked
  --no-fail-fast`: 1005 pasan, 0 fallan, 13 ignorados, 51 resultados (con
  doc-tests).
- **No verificado.** La redaccion inglesa la ha elegido el implementador sin
  revision de una persona; `status --seguir` no se toco.
- **Revision ronda 1:** rust-wasm-reviewer aprobada; code-quality-reviewer aprobada con correcciones: MEN-2 (mayuscula en la adenda de F1-4) corregido en 5b4ce9ac; MEN-1 (sin test en ingles de `pending`/`inactive` de `status`) aceptado por ciclo corto, queda para una tarea de seguimiento de tests.

## Autorrevision

- 4D — a2c12f71: helper buscado, usos buscados, criterios citados, 7 tests mutados
- 4D menores — 5b4ce9ac: usos buscados, 0 tests mutados (solo redaccion del ADR)
- **Detalle 4D:** helper buscado (`sanear`, `MAX_QUIEN`, `Mensaje::nuevo`,
  `Texto::en_idioma`, `invalida_por`, macro `textos!`, `estado_de_referencia`,
  `personas`, `v2`, `pr`, `fila`, `de_prueba`; ningun helper nuevo),
  usos buscados (`texto_board`, `linea_status`, `board_de`, `status_en`,
  `board_en` y `grupos()` solo en `tablero.rs`; `orden_*` desde `lib.rs`,
  `tests/frescura.rs` y `tests/tablero.rs` sin cambio de firma;
  `RAMA_BASE_O_SHA`/`RAMA_DESTINO_O_SHA` siguen en `estado-puertas`),
  criterios citados (C1-C5, D1-D4).
- **Mutantes** (aplicar, test concreto, restaurar reescribiendo el fichero
  con fecha nueva y `git diff` sin restos; 7, todos ROJO): sin `sanear` en
  `ilegibles` -> `el_texto_ajeno_se_sanea`; `min_by_key(|p| p.numero)` y
  `(!p.borrador, p.numero)` -> `cruzar_prefiere_...`; `RAMA_BASE_O_SHA` en
  `github.rs` -> `sha_invalido_falla_y_rama_rara_se_salta`;
  `s.listas.iter().rev()` -> `board_next_y_roadmap_dicen_lo_mismo`;
  `texto_board` con `Idioma::Es` fijo -> `texto_en_el_idioma_de_la_persona`;
  `idioma_texto = idioma` con `--json` -> `dos_clones_dan_lo_mismo`.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-11-29T18:18:44Z | plan | automatico | persona | 0.20.0 |
| 2026-11-30T04:20:48Z | approve | automatico | persona | 0.20.0 |
| 2026-11-30T04:20:50Z | start | automatico | persona | 0.20.0 |
| 2026-11-30T05:22:58Z | review | automatico | persona | 0.20.0 |
| 2026-11-30T05:51:27Z | finish | automatico | persona | 0.20.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-11-29T18:31:05Z | diseno | agente:a22bd339eefc9f053 | 38 | 76464 | 956584 | 15669 | 29 | 1048755 | - | - |
| 2026-11-30T05:22:58Z | implementacion | sesion:a3bd0e5a-84a6-493e-88fc-1ee15fd41bce | 12 | 6009 | 811971 | 1550 | 0 | 819542 | - | - |
| 2026-11-30T05:22:58Z | implementacion | agente:a520e2c7d9e2d5caf | 106 | 491979 | 6130254 | 36659 | 11 | 6658998 | - | - |

## Verificacion ligera

- 2026-11-30T05:29:00Z: ronda 1; commit revisado 1453efdb564640bdbb12f4ffb8c0f0503aeaca2a; commit verificado 5b4ce9ac07e94c0c8109fc5a9c200154c389e1bf; ficheros: docs/adr/F1-4-operaciones-git-y-contrato-de-salida.md; corregidos: MEN-2; pendientes: ninguno

## Duracion

- Estimada: — (no se entiende: 60 min (de la rama abierta al merge; senales: TASK-032, en la misma zona, estimo 240 y tardo 48; cinco arreglos acotados a `tablero.rs` y dos catalogos i18n; lo mas largo es C4, que cambia firmas y unas diez llamadas de tests). Trocear: no.)
- Real (de la rama abierta al cierre con merge, sin pausas): 91 min
- Cierre (finish): 1333 s, de 2026-11-30T05:29:14Z a 2026-11-30T05:51:27Z
