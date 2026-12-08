# Informe de revision — TASK-060b (ronda 1)

- Commit revisado: 799fd6ae5279fcb38018ea9b5dc5562cfaea3207
- Revisor: rust-wasm-reviewer (agente general-purpose independiente, modelo sonnet)
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido (d3a10e2f) | crates/tc2/src/revision/mod.rs (paso, llamada a operacion::metodo_con_dato) | plan |
| MEN-1 | MENOR | corregido (d3a10e2f) | crates/tc2/src/revision/operacion.rs (aprobada_desde, `.rev()`) | implementacion |
| MEN-2 | MENOR | corregido (d3a10e2f, documentado en la adenda) | crates/tc2/src/revision/mod.rs (paso, config ilegible = suelo) | implementacion |
| MEN-3 | MENOR | aceptado | crates/tc2/src/tarea/cuerpo.rs (linea_con_dato) | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Reproduccion (clon propio en `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-060b-r1-rust`, borrado; sin commits propios): `cargo test -p tc2 --lib` 641 ok, 2 ignorados; `--test config` 11 ok; `cargo clippy -p tc2 --all-targets -- -D warnings` limpio; `cargo fmt --check -p tc2` limpio. Suite completa y wasm32 no repetidos (verde sobre caaeec3c; el diff no toca wasm).

Mutantes propios (restaurados con `git checkout`): quitar la llamada a `metodo_con_dato` en `paso` sobrevive (IMP-1); quitar `.rev()` en `aprobada_desde` sobrevive (MEN-1); `!= Less` -> `== Greater` muere (3 rojos); `&&` -> `||` en `linea_con_dato` muere; `any` -> `all` sobre las rutas muere; quitar `dato_que_lo_motiva()` de la condicion final muere.

**IMP-1 — La regla no tiene test de extremo a extremo.** Sustituir la llamada por `let _ = (id, &cuerpo);` deja verdes `--lib` (641), `--test revision`, `--test seleccion` y `--test revisoras`; ningun test fuera de `config.rs` declara `rutas_metodo`. Si alguien desengancha la regla o le pasa `&[]`, el CLI deja de exigir el dato sin que nada falle. Arreglo: un caso en `tests/revision.rs` con `rutas_metodo` en la config de la base, diff que casa y sin seccion -> `motivo=metodo-sin-dato`.

**MEN-1 — Sin test con varias filas `approve`.** La regla usa la ultima (`.rev().find`); quitar `.rev()` usa la primera y todo sigue verde. Importa al re-aprobar con otra version.

**MEN-2 — Falla abierto con la config ilegible** (`Config::suelo()`, `rutas_metodo` vacia), al reves que `metodo-sin-diff`; solo queda el aviso `config-de-base-no-leida`. Aceptable si se documenta.

**MEN-3 — "Cifra" = cualquier token con un digito.** `- v2.0.0 tc2` y `- v02.0.0: 3` dan true (`version_valida` admite ceros a la izquierda); `- [v2.0.0](https://x.y/z): 2,4` da false (el recorte deja `v2.0.0](https://x.y/z`). Una seccion terminada por `## Transiciones` no se cuela y CRLF funciona. Es solo-forma, como documenta el codigo.

Aviso de la herramienta `aprobada_desde` ~ `exige_autorrevision_4d` (93 %): falso positivo; la segunda ya no existe (grep vacio), es la misma generalizada. `con_dato` ~ `con_datos` (estimacion/forma.rs) tampoco es duplicacion.

Sin hallazgos: prestamos en `seleccion_de` (`Option<&[String]>`, `&Config`, sin clones nuevos); config y diff leidos una vez; `compilar_glob` reutilizado; `TOPE_CLAVES` 14 con test y adenda; `revisor_id` igual que antes con config ilegible; puerta por version con test; sin `unwrap`, `expect` ni indexado nuevos; sin `#[wasm_bindgen]` ni firmas exportadas.

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple (IMP-1 es falta de cobertura del cableado, no un test disfrazado)

## Lecturas fuera del contexto permitido

- `crates/tc2/src/confianza/cierre.rs` (`compilar_glob`): comportamiento y uso compartido de los globs.
- `crates/tc2/src/config/mod.rs` (`de_base_o_suelo_con_aviso`, `Config::suelo`): para MEN-2.
- `crates/tc2/esquemas/config.schema.json` y `docs/adr/F1-11-extensiones-declaradas.md`: que el esquema y la adenda registran la clave.
- `crates/tc2/tests/*` (grep): usos de `rutas_metodo` (IMP-1).
- `crates/tc2/src/estimacion/forma.rs`: descartar la pista `con_dato` ~ `con_datos`.
