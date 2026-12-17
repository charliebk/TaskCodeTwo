# Informe de revision — TASK-209b (ronda 1)

- Commit revisado: fbb120a124667905bd5580a384da30a13a927c45
- Revisor: rust-wasm-reviewer (general-purpose sonnet)
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| H1 | MENOR | aceptado | crates/tc2/src/auto/mod.rs:491 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

- **H1 — candidato 4D de duplicacion confirmado a medias.** `skill_auto_delega_la_revision_local` repite la estructura de `skill_auto_pide_la_autorrevision_al_implementador` (~l.431): extraer la vineta, normalizar, exigir frases y excluir ajenas (88 %). No es logica de producto y cada test ejerce su promesa; un helper `vineta(skill, marca)` lo dejaria limpio. No bloquea.

Sin CRITICO ni IMPORTANTE. Revisado sin hallazgos:
- `informe_del_commit`: exige la ruta del `sha12` y el `sha` entero; el test cubre un sha con el mismo prefijo de 12.
- `tras_review`: `sin-revisor` siempre `Detener`; `("local", None)` delega y nunca da verde; `local` con verde/rojo/tope/incompleta/otro se trata como `ok`/`fallo`.
- `Delegado::Local`: nombre `local`, fase Review, `modelo=`/`revisoras=` de la linea de `review` de la misma llamada.
- `revision/mod.rs`: sin `--informe` lee solo el informe del head de `refs/heads/<rama>`, no escribe, y sin informe del head no hay `hallazgos=`.
- `lote/mod.rs`: rechazo solo sin PR final abierto y antes de crear rama o diario.
- Produccion sin `unwrap`/`expect`/`panic!` nuevos; sin `unsafe`, `f64` ni limite JS-WASM tocado.

Observacion no bloqueante: el lector no filtra por `origen` (va en 209c).

Reproduccion (clon propio en `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-209b-rust`, c822a4f8, target propio, sin `--ignored`):
- `cargo fmt --all --check`: exit 0.
- `cargo clippy --all-targets --locked -- -D warnings`: sin avisos.
- `cargo test --locked -p tc2`: todos los binarios ok, 0 failed (lib 766 passed, 2 ignored).
- Mutaciones con rojo, restauradas: quitar el filtro de sha en `informe_del_commit` → `informe_del_commit_por_sha_exacto`; quitar el brazo `(LOCAL, None)` → `tabla_tras_review`; `if false && self.sin_puertas` → `sin_puertas_el_lote_no_da_paso`; `local.is_none()` por `false` en `revision/mod.rs` → `review_local_guarda_el_informe_validado_y_rechaza_el_que_no_lo_es`.
- Clon borrado tras comprobar que no habia nada que conservar.

## Regla 4D

- Duplicacion: H1 (menor, de test); `de_json`, `Guardado::de`, `ruta()` y `modo_de` unifican en vez de duplicar
- Desviacion: cumple (las desviaciones declaradas no cambian contratos consumidos)
- Diluvio: cumple
- Disfraz: cumple (los tests se ponen rojos al mutar)

## Lecturas fuera del contexto permitido

ninguna
