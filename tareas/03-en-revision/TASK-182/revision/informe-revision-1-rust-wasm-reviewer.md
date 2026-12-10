# Informe de revision — TASK-182 (ronda 1)

- Commit revisado: e80c7735
- Revisor: rust-wasm-reviewer (agente general-purpose, sonnet)
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | corregido | crates/tc2/src/seleccion/mod.rs:718 | implementacion |
| MEN-2 | MENOR | corregido | crates/tc2/src/estado/tareas.rs:239 | implementacion |
| MEN-3 | MENOR | aceptado | crates/tc2/src/solape.rs:446 | implementacion |
| MEN-4 | MENOR | aceptado | xtask/src/main.rs:557 | plan |

Sin CRITICOS ni IMPORTANTES.

**MEN-1: quedaban conversiones en linea en los tests.** Estan en doctor, plan, plan/operacion, revision/operacion y seleccion: `let x: Vec<String> = v.iter().map(..).collect()`.

**MEN-2: la misma conversion en los fixtures.** Son `t.dependencias = deps.iter()...` y los campos de varios fixtures.

**MEN-3: dos helpers con el mismo cuerpo que devuelven `BTreeSet<String>`.** Son `regla4d/duplicacion.rs` (`borrados`) y `solape.rs` (`conjunto`).

**MEN-4: `tests/` y `xtask` quedan fuera.** La visibilidad lo justifica, pero la tarea no lo documentaba.

Reproduccion del revisor:
- Clon propio. `cargo test -p tc2 --lib` da 700 pasados en la rama y en develop.
- `-- --list` saca los mismos 702 nombres en ambas.
- `fmt` y `clippy` limpios.
- El mutante del helper (`skip(1)`) pone los tests en rojo.

## Regla 4D

- Duplicacion: quedaban las copias de MEN-1 a MEN-3
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple

## Lecturas fuera del contexto permitido

- Ficheros con copias que quedaban y la configuracion del workspace, para comprobar MEN-1 a MEN-4.

## Estado de los hallazgos

- El revisor aprobo; se pasa a cambios-solicitados solo para que la correccion de MEN-1 y MEN-2 (15 ficheros) tenga su verificacion acotada en la ronda 2.

- MEN-1 y MEN-2, corregidos en cdf2d6da: 22 conversiones de test pasan a `crate::prueba::cadenas`. Las que quedan en codigo de produccion (`con_lista`, `MODELOS`, etc.) no son de test y siguen igual.
- MEN-3, aceptado: devuelven otro tipo (`BTreeSet`); no son la conversion del criterio.
- MEN-4, aceptado: `tests/*.rs` y `xtask` son otros crates y no ven un helper `#[cfg(test)]` de la libreria. Queda escrito en el Resultado.
