# Informe de revision — TASK-175 (ronda 1)

- Commit revisado: 1ebdb8f02758ea8e82939478cddfde2414cd2ec4
- Revisor: rust-wasm-reviewer (agente general-purpose, sonnet)
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | abierto | crates/tc2/src/tarea/cuerpo.rs:450 | implementacion |
| MEN-2 | MENOR | abierto | crates/tc2/tests/terminar.rs:962 | implementacion |
| MEN-2b | MENOR | abierto | crates/tc2/src/lib.rs:1487 | implementacion |
| MEN-3 | MENOR | abierto | crates/tc2/src/ciclo/autorrevision.rs:268 | implementacion |

(MEN-2b lo anade quien orquesta al volcar el informe: es la misma correccion de MEN-2, el test del despacho, que se escribio en los tests de `lib.rs`, donde estan los de `ejecutar`.)

Sin CRITICO ni IMPORTANTE.

**MEN-1.** `cuerpo.rs:450-453`: dos lineas de doc seguidas sobre `AUTORREVISION` (la antigua y la nueva); rustdoc las concatena.

**MEN-2.** Ningun test pasa por el brazo `ciclo::autorrevision::NOMBRE` del despacho de `lib.rs`: `autorrevision_publica_la_linea_4d` llama a `ciclo::orden_autorrevision` directamente. Comprobado con grep; mutante no ejecutado. `tc2 resultado` (TASK-184) tiene el mismo hueco. Correccion: un test con `ejecutar` y `autorrevision` (basta `sin-linea`/`sin-id`).

**MEN-3.** `exige_red()` a `false` sobrevive a los 7 tests de `autorrevision`. Correccion: `assert!(op.exige_red())`, como en `liberar.rs`.

### Reproduccion

- Clon (HEAD 62225803, sobre el 1ebdb8f0 revisado) con `CARGO_TARGET_DIR` propio: `--lib autorrevision` 7 pasan; `--lib revision::` 18 pasan; `--test terminar` 14 pasan; `--test referencia` 6 pasan; `fmt --check` y `clippy -D warnings` limpios.
- Mutantes sobre `autorrevision.rs`: 10, todos muertos salvo `exige_red` a `false` (MEN-3).
- Casos probados sin rotura: linea con salto o CRLF (rechazada), la nueva siempre es la ultima 4D que lee `review`, el texto previo no 4D se conserva (las lineas en blanco se colapsaban: inocuo).
- Carpeta borrada; sin escribir en el repo original.

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: MEN-2, MEN-3 (huecos de cobertura)

## Lecturas fuera del contexto permitido

- `crates/tc2/src/ciclo/resultado.rs`: comparar con la orden hermana.
- `crates/tc2/src/tarea/cuerpo.rs` (`seccion`, `poner_seccion`, `autorrevision_4d`): que la linea anotada queda la ultima.
- `crates/tc2/src/lib.rs` (despacho), para MEN-2; greps de `autorrevision`, `QUE_*`, `exige_red()` y `ejecutar`.

## Estado de los hallazgos

- MEN-1, corregido en 752fc13d: borrada la linea de doc antigua.
- MEN-2 y MEN-2b, corregidos en fb98ff9f: `autorrevision_y_resultado_pasan_por_el_despacho` en los tests de `lib.rs` (cubre tambien `resultado`); quitar el brazo del despacho lo pone en rojo.
- MEN-3, corregido en fb98ff9f: test `exige_red`; `exige_red` a `false` lo pone en rojo.
