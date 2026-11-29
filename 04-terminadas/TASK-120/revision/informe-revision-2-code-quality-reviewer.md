# Informe de revision — TASK-120 (ronda 2)

- Commit revisado: 6720957298f3cf6bc5499fa6be6ff280e5ffa0d2
- Revisor: code-quality-reviewer
- Alcance: verificacion acotada al diff de las correcciones (cb08b44 y 6720957) frente a los hallazgos de la ronda 1
- Estado del informe: `abierto`
- Veredicto: aprobada

## Hallazgos

Sin hallazgos nuevos. Los dos hallazgos de la ronda 1 quedan verificados como resueltos:

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | corregido | crates/tc2/src/importar/mod.rs:637 (aserción `p.parecidas.is_empty()`) | implementacion |
| MEN-2 | MENOR | corregido | docs/adr/F1-9-formato-de-tarea-plan-y-especificacion.md:532-542 y comentarios de crates/tc2/src/importar/{mod,fichero}.rs | plan |

No queda ningun CRITICO ni IMPORTANTE abierto.

**Que se ejecuto para llegar a esa conclusion** (clon en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-120-r2-calidad`, `CARGO_TARGET_DIR` propio, borrado al terminar):

- `cargo test -p tc2 --lib -- importar`: 15 ok, 0 fallos (incluye `la_segunda_via_exige_titulo_y_solo_sin_cabecera`, `renombrar_sin_cabecera_no_duplica`, `externa_inexistente_lleva_referencia_y_linea`, `tarea_ilegible_rechaza_el_import`, `dependencia_descartada_avisa`, entre otros).
- `cargo test -p tc2 --test importar`: 10 ok, 0 fallos (incluye el nuevo `dependencia_descartada_avisa_en_stderr_en_import_y_new`).
- `cargo fmt -p tc2 -- --check`: limpio.
- Mutaciones (cada una revertida con `git checkout` tras probarla):
  - Quitar `&& !renombradas.contains(&t.id)` del filtro de `fuera`: ROJO en `la_segunda_via_exige_titulo_y_solo_sin_cabecera` (MEN-1 cubierto).
  - Cambiar `l.ends_with(&fin)` por `l.contains(&e.clave)`: ROJO en `la_segunda_via_exige_titulo_y_solo_sin_cabecera` (el caso `A1` frente a `x/A10` lo discrimina).
  - Anular el aviso de dependencias descartadas en `import` (`importar/mod.rs:402`): ROJO en `dependencia_descartada_avisa_en_stderr_en_import_y_new`.
- Redaccion del ADR contrastada con el codigo: «misma clave en el final del lote tras la barra» coincide con `ends_with("/<clave>")`; «titulo plegado igual (sin mayusculas, tildes ni signos)» coincide con `parecido(..) == Some(Duplicado)`, que compara `plegar()` (`crates/tc2/src/tarea/texto.rs:73` y `:167`); «sale en `existentes=` sin crearse y sin señal» coincide con que `renombradas` solo filtra `fuera` y no genera aviso. El riesgo aceptado descrito es el que se reprodujo en la ronda 1 (`otro-sprint.md`). El ADR no tiene ninguna afirmacion incorrecta respecto del codigo.
- El assert nuevo `p.parecidas.is_empty()` no es vacuo: `plan_de` ejecuta `aplicar` y exige `creadas`/`existentes` antes, asi que `plan()` es `Some` cuando se llega a esa linea.

**Lo que la correccion abre** (regla "el fallo que abre la correccion"): se busco en el diff de cb08b44/6720957 y no hay codigo de produccion nuevo. El unico cambio de comportamiento en `crates/` son comentarios y tests; la correccion de MEN-2 es solo de redaccion. Los tests nuevos no prometen nada que no discrimine (ver mutaciones).

## Regla 4D

- Duplicacion: cumple. Los tests nuevos reutilizan `importada`, `entradas` y `plan_de` del modulo de tests.
- Desviacion: cumple.
- Diluvio: cumple.
- Disfraz: cumple. Cada aserción nueva cae con su mutante.

## Notas (no abren ronda)

- Profundidad declarada: revision acotada a las correcciones; no se volvio a revisar la rama entera.
- No ejecutado: la verificacion completa del proyecto (`cargo xtask verificar --perfil rapida`) y `clippy`. La peticion no traia verificacion en verde para este commit y la rapida supera los 600 s en Windows, asi que solo se corrieron los tests de importar y fmt.
- Nota sin reproducir: `parecido` devuelve `Duplicado` para dos titulos que se pliegan a cadena vacia (p. ej. solo signos, `texto.rs:259`). Con la clave igual en otro lote, eso cuenta como existente. Es el mismo criterio de la ronda 1 y no es codigo nuevo; no se ha construido el caso con el parser, asi que queda sin verificar.

## Lecturas fuera del contexto permitido

- `crates/tc2/src/tarea/texto.rs` (`plegar`, `parecido`, tests): para contrastar la redaccion del ADR con el criterio real de «titulo plegado igual».
- `crates/tc2/src/alta.rs` (`descartadas`, `aviso_descartadas`): para entender el aviso que prueba el test E2E nuevo.
- `crates/tc2/src/lib.rs:682`: solo grep, para ver que `new` tambien usa el aviso.
- `~/.claude/plugins/.../skills/task-workflow/revision.md` (lineas 100-240): para la regla de rondas, el estado de hallazgos y la linea de veredicto que acepta `finish`.
