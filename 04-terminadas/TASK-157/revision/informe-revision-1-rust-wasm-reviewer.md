# Informe de revision — TASK-157 (ronda 1)

- Commit revisado: 12a96e5e3c52c43aa74c15374d5d697d793836ed
- Revisor: rust-wasm-reviewer
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | abierto | crates/tc2/src/plataforma/operaciones.rs:143 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

### MENOR-1 — La rama `None` de `mismo_head` no la defiende ningun test
- Donde: crates/tc2/src/plataforma/operaciones.rs:143 (llamada de GitLab en crates/tc2/src/plataforma/gitlab.rs:762)
- Que pasa: `mismo_head(pr, leido: Option<&str>, sha)` es el helper nuevo que sustituye a `head_cambiado` y a las dos comparaciones en linea. Su regla de cierre es que un MR de GitLab sin `sha` en la lectura (`m.sha == None`) se rechaza con `head-cambiado`. Ningun test la cubre: la vuelve fail-open y la suite sigue en verde. El comportamiento es el mismo que tenia `develop` (`is_some_and`), asi que no es una regresion; la ola movio la comparacion a una funcion nueva y no dejo test de la rama.
- Reproduccion: en el clon, `leido == Some(sha)` cambiado por `leido.map_or(true, |l| l == sha)` en `mismo_head`. `cargo test -p tc2 --test plataforma --test plataforma_gitlab --no-fail-fast`: 8 + 7 ok, 0 fallidos. `cargo test -p tc2 --lib`: 451 ok, 0 fallidos. Mutante vivo.
- Impacto: bajo. Solo afecta a un MR de GitLab que llegue sin `sha`; ademas el `PUT .../merge` lleva `sha` y GitLab rechaza (409, `head-cambiado`) si el head no coincide. Pero el guardian local de «solo se mergea lo evaluado» queda sin red en su caso fail-closed.
- Sugerencia: un caso en `tests/plataforma_gitlab.rs::protecciones_de_gitlab` con la respuesta del MR sin `sha` que espere `merge-pr rechazada pr=N motivo=head-cambiado` sin PUT, o un test unitario de `mismo_head` con `None`, sha igual y sha distinto.

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: MEN-1

## Alcance

Ficheros del diff que casan con los patrones: los 10 `.rs` de la peticion (`doctor/plataforma.rs`, `plataforma/{conexion,github,gitlab,mod,operaciones,puertas}.rs`, `tests/comun/adaptadores.rs`, `tests/plataforma.rs`, `tests/plataforma_gitlab.rs`). Limite JS-WASM: sin cambios; no hay `#[wasm_bindgen]` en el diff, es Rust nativo del CLI. Solo hubo cambios de visibilidad interna (`pub(crate)`), no de la API publica del crate, salvo el borrado de `puertas::mergeado` y `puertas::pr_cerrado` (pub) y `conexion::head_cambiado`. Busque llamadores en `crates/` y `xtask/`: ninguno.

## Reproduccion

- Clon de la rama en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-157-r1\clon` (HEAD ebe1859, que sobre 12a96e5 solo anade la peticion y `tarea.md`; el codigo es el de 12a96e5), target propio.
- `cargo fmt --all --check`: limpio. `cargo clippy -p tc2 --all-targets -- -D warnings`: limpio.
- `cargo test --workspace --no-fail-fast` una vez: 51 binarios, 893 ok, 0 fallidos, 13 ignorados (los E2E con token real, no lanzados). Coincide con lo anotado por el implementador.
- No se compilo para `wasm32`: el crate es nativo y el diff no toca el limite.
- Mutantes (sobre el fichero de test que cubre cada uno):
  1. `entrada_estado` sin la llamada a `exigir_persona` (la persona fuera de la lista pasa): rojo `plataforma::errores_dirigidos_a_la_persona` (y `plataforma_gitlab::protecciones_de_gitlab`). Cubierto.
  2. `mismo_head` con `None` aceptado (`map_or(true, ..)`): verde en `plataforma`, `plataforma_gitlab` y `--lib`. Mutante vivo, MEN-1.
  3. G01 de GitLab sin la parte `!p.allow_force_push &&` (queda solo `solo_nivel`): rojo `plataforma_gitlab::protecciones_de_gitlab`. Cubierto.
  4. `permiso()` de doctor: el brazo `(GitHub, LEER_PERMISOS_CI)` devuelve `PERMISO_LEER_PUERTAS`: verde en `--lib doctor` (20 ok), rojo `tests/doctor.rs::permisos_insuficientes_y_ci_que_aprueba_fallan`. Cubierto.
- Del lado de los tests nuevos: los de revisor (`estado-puertas`, `leer-plan`), de validacion de `abrir-pr` y `leer-puertas`, y la linea exacta, comprueban linea completa y que el mock no recibe peticiones; las mutaciones del implementador (`sin_revisor` vaciado, sin `rama_valida`, sin titulo vacio, etc.) son coherentes con el diseno de los tests y no las repeti salvo el mutante 1.

## Revisado sin hallazgos

- 4D-22/23/24: busque por `Rol::Revisor` y `rol_no_valido` en `crates/`: solo queda en `sin_revisor`; no hay otro bloque equivalente en `github.rs`, `gitlab.rs`, `conexion.rs` ni `mod.rs`. El orden revisor-antes-que-persona de `estado_puertas` se conserva.
- 4D-25: `fixture` y `exigidas` viven solo en `tests/comun/adaptadores.rs`; sin definiciones duplicadas en los otros tests.
- 4D-26: una sola definicion de `LEER_PERMISOS_CI`, `FIRMA_COMMIT`, `IDENTIDAD`, `LEER_PLAN` (en `operaciones.rs`). Quedan literales de operacion en `plataforma/prueba.rs` (excluido por el plan), en tests de `doctor`/`tablero` y en `plan/mod.rs`/`identidad.rs` (fuera del alcance de adaptadores); no es hallazgo.
- 4D-27/28: sin llamadores de `mergeado`/`pr_cerrado`; `solo_nivel` ya existia y el G01 es equivalente (comprobado por el mutante 3).
- MEN-2 de TASK-153: `es_sha` solo admite minusculas (40 o 64 hex), asi que `==` en `mismo_head` es equivalente a `eq_ignore_ascii_case` con entrada valida y falla cerrado si la API devolviera mayusculas; el cambio de salida de `merge-pr --sha` en mayusculas queda documentado y con test.
- Nota, no hallazgo: `errores.rs:169` (409) construye otro `merge-pr rechazada motivo=head-cambiado`, con la cita real de la plataforma, distinto del de `mismo_head` (cita vacia y `pr=`); es previo a la tarea y no se produjo desde el mismo punto ni antes ni ahora.
- Sin `unwrap`/`expect`/`panic!` nuevos en el codigo de produccion del diff; sin `unsafe`; sin `#[allow]` nuevos.

## Lecturas fuera del contexto permitido

- crates/tc2/src/git/mod.rs: `es_sha` (minusculas, 40/64), para razonar la equivalencia de `==` frente a `eq_ignore_ascii_case` en `mismo_head`.
- crates/tc2/src/plataforma/errores.rs: el 409 de `head-cambiado`, para decidir si era duplicacion de `mismo_head`.
- crates/tc2/tests/doctor.rs: confirmar que el mutante 4 de `permiso()` lo mata un test de integracion.
