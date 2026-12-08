# Informe de revision — TASK-062b (ronda 2)

- Commit revisado: ce2d067227ef231134e04b178893e89d346b8b05
- Revisor: rust-wasm-reviewer (agente general-purpose, haiku, independiente)
- Veredicto: aprobada

Valoracion del revisor: aprobada (correcciones de la ronda 1 verificadas; un MENOR nuevo).

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | corregido | crates/tc2/tests/referencia.rs (comprobacion de `/x`) | implementacion |
| MEN-2 | MENOR | corregido | crates/tc2/tests/referencia.rs (`ordenes_de`) | implementacion |
| MEN-3 | MENOR | corregido | crates/tc2/tests/referencia.rs (`lineas_skill`) | implementacion |

### MEN-3
`lineas_skill` toma como skill cualquier linea que empiece por `/`: `/usr/bin/env x` en un bloque pone en rojo el test (falso rojo). Hoy ninguna guia lo tiene.

### Reproduccion
- Clon temporal con `CARGO_TARGET_DIR` propio; toolchain 1.100.0. `cargo test --locked -p tc2 --test referencia`: 6/6. fmt y clippy limpios.

| Mutante | Resultado |
|---|---|
| `/autom TASK-001` como linea de bloque | ROJO (MEN-1 corregido) |
| `  tc2 identidad --zzz` indentada | ROJO (MEN-2 corregido) |
| `/usr/bin/env x` como linea de bloque | ROJO (MEN-3, falso positivo) |
| valla indentada que oculta `  tc2 identidad --zzz` | VERDE (hueco previo, nota) |

Notas: las vallas de bloque indentadas no se reconocen (hueco previo, no de esta correccion); las guias estan justo en el tope de 100 lineas.

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple

## Lecturas fuera del contexto permitido

- `plugin/skills/` en el clon, para comprobar que existe `auto` y no `autom`.

Corregido en 1db08dd4: una `/x` seguida de `/` es una ruta y no se comprueba como skill (mutante `/usr/bin/env x`: verde; `/autom`: rojo). La nota de vallas indentadas se acepta: las guias no las usan y el lint de markdown del repo no las trae.
