# Informe de revision — TASK-123 (ronda 1)

- Commit revisado: bcb55e1b1298665469b12bba203d820b115cc359
- Revisor: rust-wasm-reviewer
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|

Sin hallazgos.

## Regla 4D

- Duplicacion: cumple (los helpers `sin_remoto_montado` y `editar_fuera_de_la_zona` sustituyen codigo repetido)
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple (los tres tests nuevos comprueban resultado y se ponen rojos al mutar)

## Alcance

Ficheros que casan: `crates/tc2/src/i18n/catalogo/roadmap.rs`, `crates/tc2/src/roadmap/zona.rs` (solo tests) y `crates/tc2/tests/roadmap.rs`. Sin cambios de firma `#[wasm_bindgen]` ni de tipos que crucen el limite JS-WASM: no aplica.

## Reproduccion

- Clon en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-123-r1` con `CARGO_TARGET_DIR` propio, rama `fix/task-123-...`.
- `cargo test --locked -p tc2 --test roadmap`: 21 pasan. `cargo test --locked -p tc2 --lib roadmap::zona`: 5 pasan. La suite entera, fmt y clippy no se repitieron: valen los de la autorrevision (1003 pasan).
- Mutantes (restaurando cada fichero con fecha nueva; todos ROJO):
  1. `roadmap/mod.rs`: anular la llamada a `restaurar_indice` -> `restaurar_indice_deja_el_indice_si_la_transaccion_se_rechaza` falla.
  2. `roadmap/zona.rs`: `es_fin` con `starts_with` -> `zona::tests::zona_rota` falla.
  3. `tests/roadmap.rs`: subir a develop la lista de personas sin el correo (el desfase deja de existir) -> `origin_develop_distinto_comparar_lo_explica` falla. Esto prueba que el desfase del test lo causa de verdad el `origin/develop` distinto y no otra cosa (p. ej. rama de estado sin traer).
- Los mutantes de CRLF, `\r` sueltos y `DESFASADO` los pasa la autorrevision; no se repitieron.

## Revisado sin hallazgos

- `DESFASADO` (es/en): fiel a la causa real (los asignados heredados se convierten por correo con la lista de personas de `origin/develop`, `convertir_heredado`) y al remedio (`git fetch origin` y volver a comparar, que es lo que hace el test). Redactado como causa posible, no afirmada. Ambas versiones dicen lo mismo.
- Los tests nuevos cubren su criterio: aserciones sobre porcelain ` M`, bytes de la edicion, `motivo=`, codigo 3 y texto de stderr.
- Caso unitario CRLF con `\r` sueltos y `Err(Rota::SinFin)` correctos frente a `extraer`.

## Lecturas fuera del contexto permitido

- `crates/tc2/src/roadmap/mod.rs` (`comparar`, `restaurar_indice`, `escribir_en`): para elegir y aplicar los mutantes y comprobar que `DESFASADO` se usa solo en `comparar`.
