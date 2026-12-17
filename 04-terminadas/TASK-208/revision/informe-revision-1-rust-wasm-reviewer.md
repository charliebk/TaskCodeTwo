# Informe de revision — TASK-208 (ronda 1)

- Commit revisado: 84bbc8c34f4a07c81037c2905e6eb569ca15fc86
- Revisor: rust-wasm-reviewer (general-purpose, sonnet)
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | aceptado | crates/tc2/src/lote/mod.rs:925-936 | implementacion |
| MEN-2 | MENOR | aceptado | crates/tc2/src/lote/mod.rs:956-959 | implementacion |
| MEN-3 | MENOR | aceptado | crates/tc2/src/lote/diario.rs:205 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Sin CRITICO ni IMPORTANTE.

- MEN-1: falso positivo posible en modo CI (no reproducido): si la revision del head nuevo termina pero no se puede leer, `review` devuelve el informe previo con `sha=S` y `hallazgos=rojo`, `auto` lo copia (`auto/mod.rs:389`) y `correccion_sin_commit` aparta una tarea que si tenia commit. Falla en cerrado (motivo propio, recuperable, sin perdida de datos). Correccion opcional: comparar tambien `punta_de(id)` con el sha de la delegacion previa.
- MEN-2: el filtro de `delegar` en el brazo `Parar` (`lote/mod.rs:956-959`) no lo ejerce ningun test; solo importa con `diario=no-escrito`. Cinturon sin test.
- MEN-3: `correcciones` ~ `integradas` / `apartadas` (100 %): envolturas de una linea sobre `Diario::de_clase`, el helper comun; patron previo al diff.

Reproduccion: clon propio `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-208-rust` en 84bbc8c3, target propio, borrado al terminar y limpio. Sin `--ignored`, sin `claude`, sin push.
- `cargo fmt --check`: 0. `cargo clippy -p tc2 --all-targets --locked -- -D warnings`: 0.
- `cargo test -p tc2 --locked --lib lote::`: 34 passed. `cargo test -p tc2 --locked --test lote`: 20 passed (511 s).
- Mutaciones: `previa == Some(sha)` a `false` ROJO; sin brazo de `efecto` ROJO; sin sha devuelve `false` ROJO; no anotar el evento ROJO en integracion (2 failed); primera correccion en vez de la ultima ROJO (1 failed); quitar `delegar` del filtro de `Parar` no ejecutada (MEN-2).

## Regla 4D

- Duplicacion: cumple (MEN-3 aceptado)
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple

## Lecturas fuera del contexto permitido

- `crates/tc2/src/auto/mod.rs` (8-16, 385-440): confirmar que `auto` copia el `sha` del informe de `review`.
- `crates/tc2/src/revision/mod.rs` (hacia 598): origen del `sha` (base de MEN-1).
