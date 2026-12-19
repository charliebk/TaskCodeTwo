# Informe de revision — TASK-212a (ronda 1)

- Commit revisado: cb5b7fdf6e664d5bf375b09f8b26ffdf9b8cb93b
- Revisor: rust-wasm-reviewer (agente general-purpose, sonnet, clon propio ya borrado)
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | corregido (0f28d195) | crates/tc2/src/tarea/modelo.rs:1319 | implementacion |
| MEN-2 | MENOR | aceptado | crates/tc2/src/tarea/modelo.rs (`TareaV1::desconocidas()`) | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Sin CRITICOS ni IMPORTANTES.

### MEN-1 — la guarda separador/parser no tiene test que la ejerza

En `fn legado`, `if parser != Some(vistas) { return Err(...) }` es la unica defensa contra una clave que `yaml::desanidar` corta mal (corta en el primer `:`). Reproduccion: mutar a `if false && parser != Some(vistas)`; `cargo test -p tc2 --lib tarea` sigue en verde (59 tests): el mutante sobrevive. Sin la guarda, `legado:\n  x:y: 1\n` se lee con `Ok` (el separador ve `x`, el parser `x:y`). El codigo es correcto con la guarda; falta la red. Propuesta: anadir ese caso al array `malo` de `legado_se_lee_y_se_reescribe_igual`.

### MEN-2 — `TareaV1::desconocidas()` solo lo usa un test

Sin llamadas en produccion; solo `tests/tarea.rs:391-394` (Grep de `\.desconocidas\(\)` en `crates/`). Propuesta: documentarlo o moverlo al test. No bloquea.

### Revisado sin hallazgos

- `legado::destino`: orden de brazos correcto (`Conservar` para `modo_flujo`/`tope_rondas`, `Renombrar`, resto `Legado`); `formato2::config` nunca escribe `Legado`.
- `de_v1` conserva orden y texto crudo de `v1.entradas`.
- `anidar`/`desanidar`: CRLF normalizado en `partir`; lineas en blanco, comentarios en columna 0 y valores `|` con ida y vuelta byte a byte; comillas, vacio, `null`, flujo y sangria distinta de 2 se rechazan en la clave `legado`.
- Sin `unwrap`, `expect` ni indexado nuevos en produccion; los `panic!` solo en `mod tests`.
- Contrato `claves-retiradas` a `claves-legado` y recuentos (2 a 3; 14 a 20) coherentes con la fila 18.
- Limite JS-WASM: no aplica (CLI nativo).

## Regla 4D

- Duplicacion: cumple (los 17 candidatos se reducen al accesor trivial `Tipo::nombre` y nombres genericos de otros dominios; RETIRADAS, RENOMBRADAS y formato2::destino unificados en legado.rs)
- Desviacion: cumple (fila 18 declarada; `legado/` en la rama de estado es de TASK-212b)
- Diluvio: cumple (un enum, una tabla const y tres funciones puras)
- Disfraz: cumple salvo MEN-1 (mutantes 1 y 2 en rojo)

## Lecturas fuera del contexto permitido

- `crates/tc2/src/tarea/yaml.rs:60-149` (`clave_admitida`, `partir`): normalizacion CRLF y claves con comillas.
- Grep de `desde_v1`, `.desconocidas`, `v1.entradas` en `crates/`: otros consumidores.

## Comandos

- `cargo test -p tc2 --locked --lib`: 778 passed, 0 failed, 2 ignored (previos).
- `cargo test -p tc2 --locked --test actualizar_proyecto`: 35 passed. `--test tarea`: 9 passed, 1 ignored.
- Mutantes: quitar la regla de `estado` en `de_v1` (rojo); `anidar` sangrando lineas en blanco (rojo); guarda separador/parser desactivada (sobrevive, MEN-1).
- No ejecutados: `cargo fmt --check` ni `cargo clippy`.
