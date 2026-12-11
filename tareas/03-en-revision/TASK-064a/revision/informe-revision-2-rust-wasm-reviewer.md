# Informe de revision — TASK-064a (ronda 2)

- Commit revisado: 7e7d830002d4016018855d1d316f7d3b1e865997
- Revisor: rust-wasm-reviewer (agente general-purpose, haiku, independiente; verificacion acotada)
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/migrar.rs:244 | especificacion |
| IMP-2 | IMPORTANTE | corregido | crates/tc2/src/migrar/formato2.rs:13 | implementacion |
| IMP-3 | IMPORTANTE | corregido | crates/tc2/src/migrar/formato2.rs:304 | implementacion |
| NUEVO-1 | IMPORTANTE | corregido | crates/tc2/src/migrar/formato2.rs:70 | implementacion |

**IMP-1, IMP-2 e IMP-3: corregidos.** Mueren los mutantes M1 a M4: `asignado_a`, `tokens_revision`, el motivo fuera del hash y el hash puesto siempre.

**NUEVO-1: lo abre la correccion de MEN-1.** `valor_016` solo corta el comentario si el valor no va entre comillas. Con comillas y un comentario detras, `sin_comillas` no las quita y el valor sale con las comillas dentro:
- `a: "x" # nota` da `"x"`, con las comillas;
- `a: 'x' # nota` da `'x'`, con las comillas;
- `a: "3" #c` da `"3"`, con las comillas.

El test no cubre el caso. Propuesta: cortar el comentario fuera de las comillas antes de quitarlas.

## Regla 4D

- Duplicacion: cumple (otras copias de `sin_comillas` en `seleccion/tabla.rs` y `xtask` hacen otra cosa o son de otro crate)
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple

## Lecturas fuera del contexto permitido

- El informe de la ronda 1, `tarea/modelo.rs` (`desde_v1`), `yaml.rs`, `tarea.md`, `.taskcode/config.yml`, `seleccion/tabla.rs:151` y `xtask/src/workflows.rs:292`.
- La salida de `tc2 actualizar --simular` sobre el repo real.

## Reproduccion

En un clon propio (7e7d8300), con su propio `CARGO_TARGET_DIR`, ya borrado:
- `--lib formato2`: 7;
- `--lib importar`: 15;
- `--test actualizar_proyecto`: 9;
- `--lib` entera: 717 pasados y 2 ignorados;
- fmt y clippy limpios;
- mutantes: 6 de 6 muertos.

Sobre el repo real, `--simular` da `tareas=200`, 200 con hash, `precondiciones=1` (la propia TASK-064a, en curso) y la config convertida.

## Estado de los hallazgos

- NUEVO-1: corregido en 3dc9993b. `valor_016` toma, entre comillas, lo que hay hasta la comilla de cierre si detras no queda nada o solo un `#`; si queda otro texto, el valor es la linea entera. Probado con `"x" # nota`, `'y' #c`, `"3"#d` (texto) y `"a" b`. Mueren 3 mutantes. `formato2` ya no usa `sin_comillas` (es otra logica), y la de `importar` vuelve a ser privada.
