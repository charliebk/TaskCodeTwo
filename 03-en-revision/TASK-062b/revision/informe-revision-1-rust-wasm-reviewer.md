# Informe de revision — TASK-062b (ronda 1)

- Commit revisado: ef790d51706d13a056550d3f5aa587cd175a1b9f
- Revisor: rust-wasm-reviewer (agente general-purpose, sonnet, independiente)
- Veredicto: aprobada

Valoracion del revisor: aprobado (sin CRITICO ni IMPORTANTE; 2 MENOR).

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | corregido | crates/tc2/tests/referencia.rs (comprobacion de `/x`) | implementacion |
| MEN-2 | MENOR | corregido | crates/tc2/tests/referencia.rs (`ordenes_de`) | implementacion |

### MEN-1
La comprobacion de `/skill` solo mira las citas en linea (`` `/ ``). Un `/x` como linea suelta dentro de un bloque de codigo no se comprueba. Reproduccion: `/autom TASK-001` antes de `tc2 doctor` en un bloque de `docs/guia.en.md`: los 6 tests en verde. Hoy ninguna guia lo hace.

### MEN-2
`ordenes_de` solo recoge lineas que empiezan por `tc2 ` en la columna 0: `  tc2 identidad --zzz` (indentada) en `docs/guia.md` deja los 6 tests en verde. Las ordenes en linea del texto (`tc2 plan guardar TASK-001 plan-final.md <fichero>`, `tc2 approve TASK-001 --pedir-cambios <fichero>`) tampoco se prueban; a mano el parser las acepta (`motivo=no-se-lee`, y con `--zzz` `argumentos-de-mas`), pero nada las protege si cambia su uso.

### Reproduccion
- Clon en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-062b-r1-rust\repo`, `CARGO_TARGET_DIR` propio.
- `cargo test -p tc2 --test referencia`: 6/6. `cargo fmt --check -p tc2`: limpio. `cargo clippy -p tc2 --all-targets --locked -- -D warnings`: limpio.

| Mutante | Resultado |
|---|---|
| `tc2 doctor --zzz` en `guia.en.md` | ROJO |
| `tc2 inventada` en un bloque de `guia.md` | ROJO |
| segundo blockquote en `guia.md` | ROJO |
| `INTRO` en ingles sin el enlace | ROJO (dos tests) |
| `TaskCtl` fuera del aviso | ROJO |
| `/autom TASK-001` como linea de bloque | VERDE (MEN-1) |
| `  tc2 identidad --zzz` indentada | VERDE (MEN-2) |

Revisado sin hallazgos: `INTRO` y su uso; `entorno_aislado` (sin duplicacion, aislado con `GIT_CEILING_DIRECTORIES`); control con opcion inexistente y `SIN_CONTROL = ["guardar"]` coherente; `partir`; conteo de avisos y `taskctl`. Guias de 96 lineas; README enlaza. Clon limpio y borrado.

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple

## Lecturas fuera del contexto permitido

- `docs/guia.md`, `docs/guia.en.md` y `README.md` en el clon, para los mutantes.
- Binario `tc2` del clon, ejecutado a mano con las ordenes en linea de la guia (MEN-2).

Corregidos en 92c71f52 (MEN-2 de calidad: criterio anadido a TASK-071 y ## Resultado completado). De MEN-2 de rust, la parte de ordenes en linea dentro del texto queda aceptada con su motivo en ## Resultado.
