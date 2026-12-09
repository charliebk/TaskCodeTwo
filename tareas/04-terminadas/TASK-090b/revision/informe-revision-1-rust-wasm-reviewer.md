# Informe de revision — TASK-090b (ronda 1)

- Commit revisado: 5c833833e86c8d598b58b7725fc33b5f3b89dc24
- Revisor: rust-wasm-reviewer (general-purpose, sonnet)
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | abierto | crates/tc2/src/metricas/informe.rs:596 | implementacion |
| MEN-2 | MENOR | abierto | crates/tc2/src/metricas/agregado.rs:45 | implementacion |

Sin hallazgos CRITICOS ni IMPORTANTES.

**MEN-1.** Sobreviven tres mutantes porque los tests solo usan relativos con un decimal y no comprueban el p80 del agente:
- `DENTRO` cambiado a 0,6;
- `redondeo(v, 2)` cambiado a `redondeo(v, 1)`;
- el extractor `estimacion_agente_error_p80_relativo` apuntando a `.p90`.

Propuesta: un relativo de dos decimales (0,55) y la asercion del p80 del agente.

**MEN-2.** «Dentro de ±50 %» se evalua sobre el `relativo` que ya guarda redondeado `## Duracion` ({:.2}): un 0,504 cuenta dentro. Es aceptable, pero conviene decirlo en la documentacion.

Reproduccion:
- clon propio con su `CARGO_TARGET_DIR`, borrado al terminar;
- `cargo test -p tc2 --lib`: 670 passed; `--test terminar`: 12 passed;
- clippy `-D warnings` y `fmt --check`, limpios;
- 18 mutantes sobre el codigo nuevo y uno mas en `terminar`: sobreviven los tres de MEN-1 (M4, M7 y M14), y mueren el resto, entre ellos el de `resumen_de`.

## Estado de los hallazgos

- MEN-1, corregido en el commit de las correcciones: el test fija el borde de ±50 % por los dos lados (0,5 dentro, 0,55 fuera), los dos decimales (media 0,57) y el p80 del agente (0,4 frente a un p90 de 0,9). Los mutantes M4, M7 y M14 ahora mueren.
- MEN-2, corregido: la documentacion de `DENTRO` dice que se compara el relativo ya redondeado a dos decimales.

## Regla 4D

- Duplicacion: cumple. `Calibracion` frente a `Verificacion` y los demas candidatos son falsos positivos: structs de campos sin logica compartida. Los literales `Fila` pasan a `fila_vacia` y la lectura de `## Duracion` queda en `fila()`.
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple

## Lecturas fuera del contexto permitido

- `estimacion/estimar.rs` (`cuantil`, `mediana`, `P80`, `error_fase`), `estimacion/duracion.rs` (`leer`, `fila_de`) y `estimacion/mod.rs`. Sin hallazgos.
