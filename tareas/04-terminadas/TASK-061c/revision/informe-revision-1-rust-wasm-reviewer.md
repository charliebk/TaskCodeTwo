# Informe de revision — TASK-061c (ronda 1)

- Commit revisado: 8ebdcd4ead8eee123fd6034423aa267236046026
- Revisor: rust-wasm-reviewer (agente independiente, general-purpose sonnet)
- Veredicto: cambios-solicitados

Clon en 42913e84 (8ebdcd4e mas la peticion). Sin `#[wasm_bindgen]` ni cambios en el limite JS-WASM. Veredicto propuesto por el revisor: aprobada-con-correcciones.

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/espejo.rs (`escribir`, tras `tablero::tablero_en`) | plan |
| MEN-1 | MENOR | corregido | crates/tc2/tests/tablero.rs y crates/tc2/src/espejo.rs | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

### IMP-1 — Sin red, `tc2 espejo` sobrescribe el issue con un estado viejo y sale con codigo 0

`espejo` lee con `tablero_en` (`estado::leer_fresco`): si el `fetch` de `origin` falla, devuelve lo ultimo traido y solo lo dice en un aviso de stderr. `escribir` no mira `l.frescura` antes de escribir: publica ese tablero viejo y el `--json` no lleva clave de frescura. Caso real (VPN caida, sin conexion): otra persona con red ya ha puesto un tablero mas nuevo y la ejecucion sin red lo degrada con `espejo ok actualizado=si`, sin que un script lo note.

Evidencia (prueba temporal en el clon, descartada): `con_estado`, `publicar_estado` (el remoto va por delante del clon), `git remote set-url origin C:/no/existe/nada.git` e issue 41 con la marca y otro cuerpo. `espejo::orden` dio `codigo=0`, stdout `{"comando":"espejo","resultado":"ok","codigo":0,"claves":{"issue":"41","actualizado":"si","commit":"f9546edb7705"}}`, stderr `aviso: origin no deja leer la rama de estado (remoto-no-existe) ...; lo que se muestra puede no estar al dia` y escrituras `["PATCH /repos/o/r/issues/41"]`.

Origen plan: el plan lo listaba en «Lo que el rol no cubrio» y D3 dejo la frescura como aviso, sin aceptar el riesgo en «Riesgos aceptados». Propuesta: lo coherente con D2 es `rechazada` sin escribir cuando la lectura no es fresca; alternativa minima, clave `fresco=no` y no tocar el issue. Si se acepta como esta, documentarlo y cubrirlo con un test.

### MEN-1 — Ramas de `espejo.rs` sin test; dos mutantes sobreviven

- M9, `Ok((i, None))` en vez de `l.frescura.aviso(l.ahora)`: sobrevive (nadie mira el aviso de stderr).
- M10, `if !args.is_empty()` por `if false`: sobrevive (`uso motivo=argumentos` sin test).
- Sin test: `Consulta::NoConfigurada` (`rechazada motivo=plataforma`), el `_ => sin_persona()` de `SinCredenciales` y el despacho real de `lib.rs::orden_tablero`.

Hueco de tests, no defecto del codigo. Si se corrige IMP-1, su test cubre M9.

## Reproduccion

- Clon en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-061c-r1-rust` con `CARGO_TARGET_DIR` propio; borrado tras comprobar `git status` limpio.
- `cargo test --locked -p tc2 --test tablero --test plataforma --test plataforma_gitlab`: 10/10, 14/14, 13/13. `--lib cuerpo_espejo`: 1 pasado. `cargo clippy --locked -p tc2 --all-targets -- -D warnings`: sin avisos. `cargo fmt --check`: limpio. Sin build wasm32 (no toca el limite).

| Mutante | Resultado |
|---|---|
| M1 no vaciar `sincronizado` | muerto (lib y tablero) |
| M2 no vaciar `inactivas` | muerto por el unitario |
| M3 valla `+1` a `+0` | muerto por el unitario |
| M4 idioma fijo `Es` en el cuerpo | muerto por tablero |
| M5 tragarse el fallo de PR | muerto por tablero (`c2a`) |
| M6 sin comprobar `Rol::Persona` | muerto por tablero |
| M7 sin clave `commit` | muerto por tablero |
| M8 titulo fijo en ingles | muerto por tablero |
| M9 descartar el aviso de frescura | **sobrevive** |
| M10 aceptar argumentos de mas | **sobrevive** |
| M11 `Consulta::Hecha(vec![])` | muerto por tablero |

## Revisado sin hallazgos

`cuerpo_espejo` pura y sin hora; visibilidad `pub(crate)` sin fugas a firmas `pub`; `match` de tres ramas en `lib.rs` correcto; D2 y la negativa al agente verificados por mutante; C2 en verde; helpers movidos sin copia; sin `unwrap`, `expect`, indexado ni `unsafe` nuevos en produccion. Tamano del cuerpo (limite de 65536 de GitHub): haria falta un tablero de cientos de tareas abiertas; no se reporta.

## Lecturas fuera del contexto permitido

- `crates/tc2/src/plataforma/operaciones.rs` y `plataforma/github.rs`: confirmar la idempotencia y el filtro por autor de `espejo_tablero`.
- `crates/tc2/src/estado/frescura.rs`: ver `Frescura::aviso`, para IMP-1.
- `tablero.rs` completo: que entra en el cuerpo.
