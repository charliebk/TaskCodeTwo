# Informe de revision — TASK-120 (ronda 3)

- Commit revisado: 79dc7f1bc86efd0b933860b2dd46548a676d17f5
- Revisor: rust-wasm-reviewer
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-2 | IMPORTANTE | corregido | crates/tc2/src/importar/mod.rs:185 | implementacion |

Sin hallazgos nuevos. CRITICO e IMPORTANTE abiertos en este alcance: ninguno.

**IMP-2 verificado como corregido.** El commit 79dc7f1 anade a `renombrar_sin_cabecera_no_duplica`
(`crates/tc2/src/importar/mod.rs`, lineas 597-609) el caso `A1 Exportar informes` (tarea existente, lote `lote/A1`)
frente a `### A1 exportar INFORMES!!` (lote distinto, misma clave, sin cabecera). La expectativa es
`(0, vec!["TASK-001"])`, derivada del comportamiento documentado y no de la salida del codigo.

Mutante aplicado: linea 185, `parecido(&e.titulo, &t.titulo) == Some(Parecido::Duplicado)` → `e.titulo == t.titulo`.
Resultado: `renombrar_sin_cabecera_no_duplica` ROJO (`mod.rs:609`, `left: (1, [])`, `right: (0, ["TASK-001"])`).
Los otros 14 tests de `importar` siguen verdes. El caso que motivo IMP-2 queda cubierto.

## Alcance

- Diff de esta ronda: solo `crates/tc2/src/importar/mod.rs` (+12 lineas, un bloque de test). Ningun fichero de produccion.
- Limite JS-WASM: no aplica. `tc2` es un crate nativo, sin `#[wasm_bindgen]`, sin cambios de firma, sin tocar `Cargo.toml` ni `Cargo.lock`.
- Alcance pedido: solo 79dc7f1. IMP-1 (`crates/tc2/src/lib.rs:682` y `importar/mod.rs:402`) no esta en este commit y no se ha vuelto a verificar en esta ronda.

## Reproduccion

- Clon: `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-120-r3\repo`, detached en 79dc7f1, `CARGO_TARGET_DIR` dentro de `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-120-r3\target`. Toolchain 1.100.0 fijada por `rust-toolchain.toml`.
- Linea base: `cargo test -p tc2 --lib --locked -- importar` → 15 passed, 0 failed.
- Mutante sobre linea 185 (ver arriba): `cargo test -p tc2 --lib --locked -- importar` → 1 failed (`renombrar_sin_cabecera_no_duplica`), 14 passed. El mutante produjo un aviso de import sin usar (efecto del propio mutante, no hallazgo).
- Restauracion: linea 185 devuelta a su forma original con una edicion nueva (mtime nueva); `importar` vuelve a 15 passed y `git status` del clon queda limpio.
- No se ejecuto la suite entera (acotado a `importar`, segun la peticion).
- No se compilo para `wasm32` ni se corrieron `cargo fmt --check` ni `clippy`: el diff es un bloque de test en un crate nativo y el alcance pedido era el test y su mutante.

## Revisado sin hallazgos

- El test nuevo es independiente de la implementacion: la expectativa viene del comportamiento que describe la documentacion, no de la salida de `parecido`.
- Ejerce la promesa observable del cambio (titulo plegado igual cuenta como existente) y distingue el comportamiento correcto del defecto plausible (titulo identico).
- Regla 4D sobre el diff: Duplicacion cumple (no hay definiciones nuevas), Desviacion cumple, Diluvio cumple, Disfraz cumple (el test cae con el mutante).

## Nota (no es hallazgo)

- El caso nuevo cubre mayusculas y signos (`INFORMES!!`), pero no tildes. La documentacion de la segunda via menciona tildes. No he comprobado si `plegar` las quita; si la documentacion lo promete, un caso con tilde seria la prueba que lo cubre. Queda a criterio de quien coordina, sin abrir ronda.

## Lecturas fuera del contexto permitido

- `tareas/03-en-revision/TASK-120/revision/informe-revision-2-rust-wasm-reviewer.md` — para leer la descripcion exacta de IMP-2 y su reproduccion.
- `C:\Users\nullcad2025\.claude\plugins\cache\taskcode-marketplace\taskcode-plugin\0.20.0\skills\task-workflow\revision.md` — reglas de la revision (formato, veredicto, Regla 4D).
