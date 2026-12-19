# Informe de revision — TASK-124 (ronda 1)

- Commit revisado: 1453efdb564640bdbb12f4ffb8c0f0503aeaca2a (el HEAD de la rama, 71d2fd12, solo anade la peticion)
- Revisor: code-quality-reviewer
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | aceptado | crates/tc2/src/i18n/catalogo/tablero.rs:PENDIENTES, SIN_ACTIVIDAD (y tests/tablero.rs) | implementacion |
| MEN-2 | MENOR | abierto | docs/adr/F1-4-operaciones-git-y-contrato-de-salida.md:8 | implementacion |

**MEN-1.** Las dos etiquetas de la linea de `status` que no salen en el caso base
(`· pending N`, `· inactive N`) no tienen ningun test en ingles: los unicos
que las comprueban (`tests/frescura.rs:445`, `tests/tablero.rs:616`) van en
espanol, y `texto_en_el_idioma_de_la_persona` solo usa `linea_status`, que no
las anade (las escribe `status_en`). Cambiar su `en:` por cualquier texto, o
usar `Idioma::Es` fijo en esas dos ramas de `status_en`, deja la suite en
verde. Mutacion no ejecutada sobre esas dos lineas (se detecta por lectura y
busqueda: `grep "pending \|inactive "` solo da el catalogo). Arreglo: un
aserto en ingles en `tests/tablero.rs` o `frescura.rs`. Se puede aceptar.

**MEN-2.** La adenda corregida empieza una frase con minuscula tras un punto:
`... de F1-13](F1-13-adaptador-de-plataforma.md). solo \`board\` escribe ...`.
Es solo redaccion; el contenido es exacto (ver abajo). Trivial: corregir a
«Solo».

### Lo comprobado sin hallazgo

- **ADR F1-4 fiel a `orden_status`.** `status_en` nunca llama a `e.conectar`
  (C3c) y solo emite a stderr: `l.frescura.aviso` (adenda de TASK-079),
  `AVISO_TAREAS_DIVERGE`/`AVISO_TAREAS_CON_CAMBIOS` (TASK-079) y
  `avisos_ya_no_tuyas` (F3-10). Los `avisos` de `tablero_en` (`PERSONAS_ILEGIBLES`)
  no los usa `status_en`. Por tanto «`status` no consulta la plataforma y solo
  escribe los avisos locales de la adenda de TASK-079 y de F3-10» es cierto.
  `board` si escribe avisos de plataforma (`texto_de_avisos`).
- **`texto=` del --json en espanol fijo.** Mutacion: `let idioma_texto = idioma;`
  en `orden_board` -> `tests/tablero.rs::dos_clones_dan_lo_mismo` ROJO (linea
  181, el JSON deja de ser igual entre idiomas). Restaurado reescribiendo el
  fichero con fecha nueva; suite del test verde otra vez.
- **Redaccion inglesa de los 14 textos de tablero y los 2 de plataforma.**
  Natural y consistente: In design / In progress / In review / Ready to start,
  `Board · commit … · platform …`, `synced`, `none`, `no activity for N days`,
  `Done: … · Discarded: …`, `Unreadable:`, `(draft)`, `nothing in progress or
  ready to start`, `pending N`, `inactive N`; `head sha of an open pull
  request` y `sha of an open MR` son correctos (asimetria PR/MR menor y
  heredada del vocabulario de cada plataforma, no se reporta). Los placeholders
  (`commit`, `plataforma`, `hora`, `dias`, `terminadas`, `descartadas`, `ids`,
  `numero`, `n`) existen en es y en. Los valores `plataforma=ok|no-consultada`
  y la palabra `commit` quedan literales por contrato (declarado en el
  `## Resultado`).
- **Reproduccion.** En un clon propio con `CARGO_TARGET_DIR` propio:
  `cargo test -p tc2 --locked --test tablero --test prs_abiertos --test frescura`
  -> 6 + 4 + 12 pasan, 0 fallan; `--lib tablero` 11 pasan; `--lib i18n` 7
  pasan (incluye `catalogo_completo`). Suite entera, formato y clippy no
  repetidos: la peticion los trae de la autorrevision (1005 verdes) y no hay
  `Commit verificado` en ella; no se ha corrido la suite completa.
- **Binario `tc2` del clon.** Compila. `board`/`status` en es y en no se
  pudieron ejercitar de punta a punta: el clon no tiene rama de estado montada
  y rechaza con `sin-rama-de-estado` (diagnostico correcto en los dos idiomas
  con `LANG`). La salida en ingles se cubre con `tests/tablero.rs`
  (`dos_clones_dan_lo_mismo`, estado real de dos clones). No verificado a mano.
- Otros: `cruzar` con `(p.borrador, p.numero)` es correcto (false < true);
  `sanear` aplicado a `Ilegibles:` coherente con el resto; el `ilegibles=` del
  JSON sin sanear queda como alcance fuera, declarado en el plan.

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple (el criterio del `texto=` fijo en es se prueba por mutacion; solo la cobertura inglesa de MEN-1 es debil)

## Lecturas fuera del contexto permitido

- crates/tc2/src/tablero.rs (`orden_status`, `status_en`, `board_en`): para verificar que el ADR describe lo que hace `orden_status`.
- crates/tc2/tests/tablero.rs, tests/prs_abiertos.rs y los ficheros de i18n/plataforma: para reproducir y mutar.
- docs/adr/F1-4 linea 12 (adenda de TASK-079): para confirmar que los avisos de frescura y `tareas/` son los de esa adenda.

## Estado de los hallazgos (ronda 1)

- MEN-1: aceptado. Ciclo corto (consigna de Carlos 2026-11-29): hueco de cobertura en ingles de `PENDIENTES`/`SIN_ACTIVIDAD`; los textos existen en el catalogo con los mismos huecos (`catalogo_completo` en verde) y el codigo es correcto. Queda para una tarea de seguimiento de tests.
- MEN-2: corregido. Mayuscula tras el punto en la adenda del ADR F1-4 (linea 8).
