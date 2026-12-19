# Informe de revision — TASK-153 (ronda 1)

- Commit revisado: 96271bfd59c2aff4d4881be29b40f12b3c02cb79
- Revisor: rust-wasm-reviewer
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | abierto | crates/tc2/src/i18n/catalogo/plataforma.rs:152 | implementacion |
| MEN-2 | MENOR | abierto | crates/tc2/src/plataforma/github.rs:669 | implementacion |
| MEN-3 | MENOR | abierto | crates/tc2/src/git/puerto.rs:498 | implementacion |
| MEN-4 | MENOR | abierto | xtask/src/workflows.rs:415 | plan |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Ningun CRITICO ni IMPORTANTE. Las tres correcciones (4D-06, 4D-07, 4D-08) hacen lo que el plan pedia.

### MEN-1 — Mensajes y comentarios siguen diciendo «40 hex»
- Donde: `i18n/catalogo/plataforma.rs:152-157` (`SHA_ESPERADO_COMPLETO`, `SHA_COMPLETO`, es y en) y los comentarios `plataforma/mod.rs:289` y `:309`.
- Reproduccion: `merge-pr` y `firma_commit` ahora aceptan 40 o 64 hex y rechazan mayusculas, pero al rechazar dicen «completo (40 hex)». Un sha en mayusculas de 40 caracteres se rechaza con un texto que dice que tiene que ser de 40 hex.
- Impacto: diagnostico enganoso para la persona (cambio de contrato sin actualizar el texto).
- Sugerencia: «sha completo en minusculas (40 o 64 hex)» en es y en, y los dos comentarios.

### MEN-2 — Comparacion insensible a mayusculas ya muerta, y entrada en mayusculas ahora rechazada
- Donde: `plataforma/github.rs:669` y `plataforma/gitlab.rs:779` (`eq_ignore_ascii_case(sha)`).
- Reproduccion: `entrada_merge` ya solo deja pasar `sha` en minusculas, asi que la comparacion sin distinguir caso no puede dar nada distinto de `==` (residuo de la validacion anterior). Ademas `merge-pr --sha <40 hex en mayusculas>` pasaba antes y ahora sale con uso `sha-invalido` (la plan lo acepto en la respuesta 1, pero no lo anota como cambio de CLI).
- Impacto: codigo que aparenta una tolerancia que ya no existe (Disfraz menor); cambio de comportamiento de una orden sin nota.
- Sugerencia: dejar `==` o, si se quiere mantener la tolerancia en la entrada, normalizar a minusculas antes de `es_sha` como se hizo en `prs_abiertos`; anotarlo en el Resultado.

### MEN-3 — La guarda de `borrar_rama_de_estado` no tiene test
- Donde: `git/puerto.rs:498-499`.
- Reproduccion: mutante `if false && !super::es_sha(viejo)` (guarda anulada): `cargo test -p tc2 -- desinstalar es_sha borrar` y el `--test desinstalar` siguen en verde. El diff cambia lo que la guarda admite (antes `>= 40` hex de cualquier caso, ahora 40/64 en minusculas) y nada lo ejerce; los tests de `es_sha` no prueban el cableado.
- Impacto: la proteccion «no borrar un commit que no se ha visto» podria perderse sin que nada falle.
- Sugerencia: un test de `Git::borrar_rama_de_estado` con 39, 41 y mayusculas que devuelva `ErrorGit::Prohibido`.

### MEN-4 — Quedan dos validaciones de SHA de 40 hex en `xtask`
- Donde: `xtask/src/workflows.rs:415` (`es_sha`, 40 con cualquier caso) y `xtask/src/main.rs:424-425` (40 en minusculas).
- Reproduccion: `git grep -n "is_ascii_hexdigit\|'a'..='f'"`. `xtask` no depende de `tc2` (solo de `distribucion`), por eso el plan no los toco; el Resultado enumera los restos pero no estos dos.
- Impacto: la regla de SHA sigue en dos sitios mas, con 40 fijo y dos criterios de mayusculas distintos; no afecta a `tc2`.
- Sugerencia: anotarlo en el Resultado como resto fuera de alcance (otra tarea: regla de SHA en `distribucion`, que ambos usan).

## Regla 4D

- Duplicacion: MEN-4
- Desviacion: cumple
- Diluvio: MEN-2
- Disfraz: MEN-3

## Alcance

Los 13 ficheros `.rs` del diff casan con `**/*.rs`. Sin `#[wasm_bindgen]` ni tipos que crucen el limite JS-WASM: no hay firma exportada cambiada y no aplica la lectura del llamador ni del `.d.ts`.

## Reproduccion

- Clon de `fix/task-153-regla-4d-sha-y-primera-linea-de-stderr` en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-153-r1\clon` (HEAD e389bef, que solo anade la peticion sobre 96271bf), `CARGO_TARGET_DIR` propio.
- `cargo fmt --check`: sin diferencias. `cargo clippy -p tc2 --all-targets --locked -- -D warnings`: sin avisos. No se compilo a `wasm32` (el diff no toca nada de WebAssembly).
- Suite: `cargo test --workspace --no-fail-fast`: 51 binarios, 877 ok, 0 fallidos, 13 ignorados (igual que el recuento del Resultado).
- Mutantes propios (cada uno revertido con `git checkout`):
  1. `prs_abiertos` sin `to_ascii_lowercase` (`sha = p.sha.clone()`): rojo `tests/prs_abiertos.rs::misma_lista_en_github_y_gitlab_sin_forks_y_paginada`.
  2. `Repo::id` con `sha256::hex(b"x")`: rojo `tests/verificar.rs::la_confianza_es_del_repo_comun_y_vive_fuera_del_arbol`; los tests de `--lib confianza` no lo ven (solo lo ve el de integracion).
  3. sha de cada fichero en `cierre::calcular` con `sha256::hex(b"x")`: verde en `--lib confianza`, rojo en `tests/verificar.rs` (5 tests de cierre).
  4. Guarda de `borrar_rama_de_estado` anulada: verde en todo lo ejecutado (MEN-3).
- Usos buscados con `git grep` (`is_ascii_hexdigit`, `'a'..='f'`, `b'a'..=b'f'`, `len() == 40`, `len() < 40`, `sha_hex`, `sha_valido`, `ring::digest`, `find(|l| !l.is_empty())`, `fn es_sha`, `fn primera_linea`, «40 hex», `eq_ignore_ascii_case`): fuera del diff quedan `distribucion/src/lib.rs:212` (hash de fichero publicado, otro crate), `actualizar_cli.rs:502` (ultima linea, otro concepto), tests, `xtask` (MEN-4) y los textos de MEN-1/MEN-2.

## Revisado sin hallazgos

- `git::es_sha` y su test (39, 41, mayusculas, `g`, vacio) y `ronda::anterior` con 64 y mayusculas.
- `primera_linea` queda con la misma salida; `denegada` conserva el `SIN_MENSAJE` traducido (test en es y en).
- `prs_abiertos`: normalizar antes de validar mantiene el contrato probado; sin `unwrap` ni panic nuevos en el diff.
- Cambio de `ring` a `distribucion::sha256::hex`: sha256 de la huella verificado por el test con valor de `sha256sum`; `ring` sigue en uso en `tc2`.
- `verificacion::informe::leer`: `let`-chain correcta, acepta ahora commits de 64.

## Lecturas fuera del contexto permitido

- `crates/tc2/src/i18n/catalogo/plataforma.rs`: texto de los diagnosticos que usan `es_sha` (MEN-1).
- `crates/tc2/src/plataforma/mod.rs`: comentarios «40 hex» (MEN-1).
- `crates/tc2/src/desinstalar/proyecto.rs`: llamador de `borrar_rama_de_estado` (MEN-3).
- `xtask/Cargo.toml`, `xtask/src/workflows.rs`, `xtask/src/main.rs`: restos de validacion de SHA (MEN-4).
- `docs/auditoria-4d-2026-11-25.md`: texto de 4D-06..08.
- `crates/tc2/tests/` (grep): comprobar que tests cubren los mutantes.
