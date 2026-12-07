# Informe de revision — TASK-055a (ronda 1)

- Commit revisado: 9ee531e6b60ae42c271a6ee70014d3905a0f4552
- Revisor: rust-wasm-reviewer
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | aceptado | crates/tc2/src/tarea/cuerpo.rs:19 | plan |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Debajo, la reproduccion de cada hallazgo, o "sin hallazgos" explicito.

### MEN-1 — el hueco de `## Resultado` sigue escrito dos veces (criterio 3 a medias)

`PLANTILLA` (cuerpo.rs:19-21) conserva el literal `<obligatoria al cerrar: ...>` y
`RESULTADO_PLANTILLA` (cuerpo.rs:35) lo repite. El criterio 3 dice que el hueco
«sale de una sola constante»; en realidad hay dos copias (mas dos literales
preexistentes en tests: `ciclo/operacion.rs:566` y `tests/tarea.rs:60`). Se
decide MENOR y no IMPORTANTE porque la deriva esta cubierta: cambie una
mayuscula en `RESULTADO_PLANTILLA` y `resultado_relleno_si_hay_texto_que_no_es_el_hueco`
se puso en rojo (`!Cuerpo::plantilla().resultado_relleno()`). Ademas es el mismo
patron que `OBJETIVO_PLANTILLA`/`CRITERIO_PLANTILLA`, que `con_enunciado` parte
con `split_once` sobre `PLANTILLA`, y la divergencia esta declarada en
`## Autorrevision`. Origen `plan`: el plan prometia «una sola fuente» con un
patron que no la logra (haria falta `macro_rules!`/`concat!` para unificarla).
Se acepta o se anota en `## Resultado` como divergencia.

## Alcance

Ficheros del diff que casan con `**/*.rs`: `crates/tc2/src/auto/mod.rs` (solo test),
`ciclo/operacion.rs`, `i18n/catalogo/ciclo.rs`, `tarea/cuerpo.rs`, `terminar/mod.rs`
(solo comentario) y `tests/terminar.rs`. Limite JS-WASM: sin cambios; ninguna
firma `#[wasm_bindgen]` ni tipo que cruce el limite. Tambien se miro
`plugin/skills/auto/SKILL.md` (lo lee el test `include_str!`).

## Reproduccion

- Clon en `%LOCALAPPDATA%\pruebas-claude	askcodetwo	ask-055a-rust`, rama
  `feature/task-055-f7-2-resultado-obligatorio-en-cada-tarea`, `CARGO_TARGET_DIR` propio.
  Verificacion rapida completa no repetida (en verde en 7fbf5157 segun la peticion).
- `cargo test -p tc2 --test terminar`: 7 passed.
- `cargo test -p tc2 --lib -- cuerpo:: ciclo:: auto::`: 40 passed.
- Mutaciones (solo en el clon, restauradas con `git checkout`):
  - M1 `resultado_relleno` siempre `true`: rojo en `terminar_exige_resultado`, el test de cuerpo y `finish_sin_resultado_rechaza_sin_merge_ni_escritura`.
  - M2 sin `!t.contains(RESULTADO_PLANTILLA)`: rojo en los tres.
  - M3 sin `!t.trim().is_empty()`: rojo en `terminar_exige_resultado` (caso «en blanco») y en el test de cuerpo.
  - M4 buscar el hueco en todo el cuerpo (`self.escribir()`): rojo en el test de cuerpo (caso `fuera`).
  - M5 `Terminar::aplicar` sin la comprobacion (`if false && ...`): rojo en `terminar_exige_resultado` y en el de integracion (finish llega a `Nada` y hace `panic`).
  - M6 cambiar una mayuscula de `RESULTADO_PLANTILLA`: rojo en el test de cuerpo (ver MEN-1).
  - M7 quitar «cada cambio» de la vineta de `SKILL.md`: rojo en `skill_auto_pide_la_autorrevision_al_implementador`. (Un primer intento con otra frase no aplico por el salto de linea del Markdown; el test normaliza espacios y la segunda mutacion si la detecto.)
- Caso extra: `## Resultado` al final sin salto de linea tras el titulo da `false` (rechazo correcto); `finish` repetido sobre una tarea ya `terminada` con Resultado vacio converge a `sin-cambios` (el match de estado va antes, como pide el plan).

## Revisado sin hallazgos

- `Terminar::aplicar`: la comprobacion va tras el estado y antes de escribir; el rechazo sale en seco, antes de conectar y de `merge_pr` (`terminar/mod.rs` paso 1).
- `Fallo::de_tarea` con mensaje de catalogo `RESULTADO_SIN_RELLENAR` es/en, con `{id}`; sin `unwrap`/`expect`/`panic` en codigo de produccion.
- `resultado_relleno`: ausente, blanco, hueco, hueco mezclado con texto y hueco en otra seccion, todos cubiertos por test y mutacion.
- Test de integracion: comprueba motivo, estado y rama de estado intactos y worktree conservado; no es disfraz (la plataforma `Nada` lo hace fallar si se llega al merge).
- `en_revision`/`en_revision_con_hueco` en `tests/terminar.rs`: reutilizan el fixture existente sin copiarlo.



## Regla 4D

- Duplicacion: MEN-1 (hueco escrito dos veces, deriva cubierta por test; no IMPORTANTE)
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple (los 7 tests nuevos fallan al mutar lo que prueban)

## Lecturas fuera del contexto permitido

ninguna

Veredicto propuesto: aprobada-con-correcciones (solo MEN-1, MENOR, aceptable tal cual si se anota en `## Resultado`).

## Decision sobre MEN-1

Aceptado: mismo patron que OBJETIVO_PLANTILLA y CRITERIO_PLANTILLA; la deriva la detecta el test de cuerpo. Unificar los huecos de la plantilla queda como mejora aparte.
