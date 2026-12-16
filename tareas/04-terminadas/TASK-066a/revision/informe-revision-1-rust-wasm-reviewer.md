# Informe de revision — TASK-066a (ronda 1)

- Commit revisado: 604259b2fd8b88ba0f7740259ed15fbee5152d8d
- Revisor: rust-wasm-reviewer (agente general-purpose ae06f45838dedc963, sonnet)
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | corregido | crates/tc2/tests/comun/remoto.rs (`Fixture::equipo`) | especificacion |
| MEN-2 | MENOR | aceptado | crates/tc2/tests/comun/mod.rs (`a_la_vez`) | plan |

Sin hallazgos CRITICO ni IMPORTANTE.

**MEN-1.** El criterio 2 dice que `Fixture::equipo` «devuelve tres clones identificados (ana, beto, carla)». La implementacion es generica (`equipo<const N>(p, otros: [(u64, &str); N]) -> (bare, a, [PathBuf; N])`) y ninguno de sus dos usos en esta parte la llama con tres personas (`toma.rs` C1 con beto, `solape.rs::escena` con luis). Desviacion declarada y justificada en la autorrevision. Con el texto literal no se cumple; con la lectura razonable (N clones identificados), si. Propuesta: reformular el criterio o anotar que la parte b lo ejerce con tres. Sin cambio de codigo.

**MEN-2.** Quitar `barrera.wait()` de `a_la_vez` no pone rojo ningun test (mutante, `cargo test --test toma c1_` x3, verde). Perdida de red heredada del codigo previo, no regresion; la parte b, al exigir observar un reintento o rechazo de CAS, sera quien detecte la falta de simultaneidad. Aceptable tal cual. Aceptado: la parte b (TASK-066b) exige evidencia de carrera y cubre la falta de simultaneidad.

## Reproduccion
- Clon en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-066a-r1`, `CARGO_TARGET_DIR` dentro del clon; carpeta borrada al terminar.
- `cargo fmt --check -p tc2`: limpio. `cargo clippy -p tc2 --all-targets --locked -- -D warnings`: limpio.
- `cargo test -p tc2 --locked --test alta --test importar --test toma --test solape --test ciclo --test estimacion --test liberar`: 104 en verde (alta 13, ciclo 26, estimacion 13, importar 10, liberar 12, solape 16, toma 14).
- Grep de `Barrier` en `crates/tc2/tests`: solo `comun/mod.rs`; los cuatro sitios migrados.
- Diff de aserciones: solo cambia el andamiaje; ninguna asercion modificada.
- Mutaciones: quitar `identificar` en `clon_de` -> rojo; `a_la_vez` pierde un resultado -> rojo; quitar `barrera.wait()` -> verde x3 (MEN-2).

## Regla 4D
- Duplicacion: cumple (se elimina la barrera repetida en 4 sitios y «clon + identidad» en 10).
- Desviacion: cumple (solo tests; genericidad de `equipo` declarada, MEN-1).
- Diluvio: cumple (dos funciones pequenas).
- Disfraz: cumple (ninguna asercion debilitada; mutaciones 1 y 2 en rojo).

## Revisado sin hallazgos
- `a_la_vez`: barrera de `entradas.len()`, `thread::scope` sin `Arc` ni `'static`, orden de entradas conservado, panico propagado, vector vacio no cuelga.
- `Fixture::equipo`: nombres `b`, `c`...; `u8::try_from(i).unwrap()` como invariante de test.
- Migraciones en `ciclo`, `estimacion`, `liberar` equivalentes; retirado `clon_de_beto` y los `use` huerfanos.
