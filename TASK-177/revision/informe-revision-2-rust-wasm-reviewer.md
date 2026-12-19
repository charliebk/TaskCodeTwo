# Informe de revision — TASK-177 (ronda 2)

- Commit revisado: f840ee46 (el codigo es el de aea55fd1)
- Revisor: rust-wasm-reviewer (agente general-purpose, haiku, verificacion acotada)
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | abierto | crates/tc2/src/regla4d/auditoria.rs:49 | implementacion |

Verificacion de la ronda 1:
- IMP-1 de rust (el ID propio contaba como cita): corregido. El mutante que vuelve a meter la celda ID mata `el_id_propio_no_es_una_cita`.
- IMP-1 de calidad (una fila que cita dos IDs solo emparejaba uno): corregido. El mutante que se queda con la primera cita mata `una_fila_que_cita_dos_ids_los_deja_abiertos`.
- MEN-2, MEN-4 y MEN-5 de rust: corregidos, con mutantes muertos.
- MEN-6 de rust y MEN-1 de calidad: corregidos.
- MEN-1 y MEN-3 de rust y MEN-2 de calidad: aceptados.

**MEN-1: `ruta_sin_linea` solo quita un sufijo `:<cifras>` final.** Antes cortaba en el primer `:`, asi que `a.rs:10 (fn x)` frente a `a.rs:10` ya no empareja: da 1 nuevo y 1 cerrado en lugar de 1 abierto. Las auditorias reales no usan ese formato.

Nota preexistente: un ID vacio "cita" cualquier fila nueva.

Reproduccion del revisor:
- Clon propio con `--locked`. `cargo test --workspace` da codigo 0; `fmt --check` y `clippy -D warnings` limpios.
- `--lib regla4d::auditoria` y `--test hallazgos auditorias` en verde.
- 6 mutantes, todos muertos; dos sondas para MEN-1 y para el ID vacio.

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple

## Lecturas fuera del contexto permitido

- Informes de la ronda 1, las dos auditorias (solo la columna de fichero), `orden.rs` 700-790 y los `Cargo.toml`, para compilar y verificar.

## Estado de los hallazgos

- MEN-1, corregido en e1f936b6: `ruta_sin_linea` corta en el primer `:` seguido de una cifra. `a.rs:10 (fn x)` da `a.rs` y `C:\x` se queda. Esta en `bom_y_rutas`, y el mutante que vuelve al corte por sufijo muere.
- La nota del ID vacio se corrige en el mismo commit (MEN-8 de calidad): una fila con ID vacio no entra. Muere el mutante que la deja entrar.
