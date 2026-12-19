---
formato: 2
id: "TASK-155"
titulo: "Regla 4D: Preambulo de ordenes con dueno"
tipo: "fix"
sprint: 0
etiquetas: ["regla-4d"]
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "fix/task-155-regla-4d-preambulo-de-ordenes-con-dueno"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: null
tokens_implementacion: 27663234
tokens_revision: 11325452
creado: "2026-11-26"
actualizado: "2026-11-26"
dependencias: []
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Aprobar y toma usan tarea_propia, dueno() y rechazo() en un sitio, traer común y una función que escribe la fase en tarea.md. (docs/auditoria-4d-2026-11-25.md, ola 5)

## Criterios de aceptacion
- [ ] 4D-15 (Duplicacion IMPORTANTE, crates/tc2/src/plan/aprobar.rs:179) corregido y comprobado contra el informe: Caso A8-07, parcial. Aprobar::aplicar (:179-180, :198-200) y aprobable (:229-237) reparten otra copia del preámbulo de tarea_propia (crates/tc2/src/estado/dueno.rs:22-37); sigue el de toma (toma/operacion.rs:163, :183-191) y los métodos dueno() y rechazo()...
- [ ] 4D-16 (Duplicacion IMPORTANTE, crates/tc2/src/plan/mod.rs:405) corregido y comprobado contra el informe: traer (localizar el principal y hacer fetch si hay remoto, saliendo con su informe) está copiado en línea en crates/tc2/src/ciclo/mod.rs:201-209 y :330-338, revision/mod.rs:200-207 y toma/mod.rs:133-140
- [ ] 4D-17 (Duplicacion IMPORTANTE, crates/tc2/src/revision/operacion.rs:162) corregido y comprobado contra el informe: Escribir la fase en tarea.md (actualizado, anadir_transicion con fecha, fase, modo, decidido_por y VERSION, y el Cambio) está copiado en crates/tc2/src/ciclo/operacion.rs:96-110, plan/aprobar.rs:257-273, plan/operacion.rs:493-507 y toma/operacion.rs:236-246

## Resultado

Ola 5 de la auditoria 4D: preambulo de las ordenes con dueno. Un commit por ID.

| ID | Commit | Que queda |
|---|---|---|
| 4D-15 | 0eb27be | Tipo `estado::Dueno` (`limpiar`, `guardar`, `login`, `Default`) en `estado/dueno.rs`: sustituye a los 8 campos `dueno: RefCell<Option<String>>` (Lanzada de ciclo, Aprobar, PedirCambios, Guardar, Planificar, GuardarRevision, Revisar, Tomar); `tarea_propia` recibe `&Dueno`. Se borran los 10 metodos `fn dueno(&self) -> Option<String>` (Descartar, Pausar, Dejar, Aprobar, PedirCambios, Guardar, Planificar, GuardarRevision, Revisar, Tomar): quien los usaba lee `op.dueno.login()` (campo `pub(crate)`; en ciclo `base` pasa a `pub(super)` y se lee `op.base.dueno.login()`). `Fallo::de_tarea(motivo, m, id)` en `estado/transaccion.rs` sustituye a los 4 `fn rechazo(&self, motivo, m: Mensaje)` (PedirCambios, Guardar, Planificar, Tomar) y al cierre `rechazo` de `aprobable`. `Aprobar::aplicar` y `Tomar::aplicar` pasan por `tarea_propia`; `aprobable` devuelve `Result<Option<Cambio>, Fallo>` y `AprobarHito` mira `de_otra_persona` por tarea antes de llamarla (otra persona sigue siendo lo primero). `Aprobacion` pierde el campo `asignado`, que ya no se usaba |
| 4D-16 | 7887b98 | `git::traer(g, dir, op) -> Result<PathBuf, Informe>` en `git/mod.rs` (antes `plan::traer`, borrada). Lo usan los 4 pasos de `plan` y las copias en linea de `ciclo/mod.rs` (`paso_dejar`, `paso_descartar`), `revision/mod.rs` (`paso`) y `toma/mod.rs` (`paso`), cada uno con su `op` de antes |
| 4D-17 | 4af6cd6 | `estado::cambio_de_fase(id, t, cuerpo, instante, fase, modo, decidido_por) -> Cambio` en `estado/tareas.rs`. Sustituye a las copias de `revision/operacion.rs`, `plan/aprobar.rs` (`aprobable`), `plan/operacion.rs` y `toma/operacion.rs`; `Lanzada::escribir` de ciclo queda como envoltorio de una llamada (pone `ahora`, `MODO` y `decidido_por` de la lanzada para sus cuatro usos) |

Tests nuevos: `estado::dueno::tests::dueno_limpia_guarda_y_devuelve_el_login`, `plan::aprobar::tests::approve_y_hito_de_otra_persona`, `git::tests::traer_solo_hace_fetch_con_remoto` y `estado::tareas::tests::cambio_de_fase_pone_la_fecha_y_la_fila`.

Balance de funciones de produccion: +6 (`Dueno::limpiar`, `Dueno::guardar`, `Dueno::login`, `Fallo::de_tarea`, `git::traer`, `cambio_de_fase`), −15 (10 `dueno()`, 4 `rechazo()`, `plan::traer`): −9, mas el tipo `Dueno`. Tests: +4. Recuento de `fn` en `crates/tc2/src` con `git grep`: 2403 en cb4a632, 2398 en 4af6cd6.

Comprobacion final con `git grep` (`dueno: RefCell`, `fn dueno(&self) -> Option`, `fn rechazo(&self, motivo: &str, m: Mensaje)`, `anadir_transicion(`, `localizar_principal(` seguido de `hay_remoto`): no queda ningun `dueno: RefCell`, ningun `dueno()` de operacion ni ningun `rechazo(&self, motivo, m)`; `anadir_transicion(` fuera de `tarea/` solo en `cambio_de_fase` y en dos fixtures de tests (`plan/aprobar.rs` y `plan/operacion.rs`); `localizar_principal` + `hay_remoto` solo en `git::traer`, en `estado/lectura.rs:147` y en `estado/transaccion.rs:252`, que no hacen `fetch` sino que deciden la frescura y la publicacion (otro concepto). Queda `plataforma/github.rs:380` `fn dueno(&self) -> &str`, el dueno del repositorio (otro concepto).

**Divergencias del plan.**
- 4D-16: `git::traer` devuelve el principal (`Result<PathBuf, Informe>`) y no `Result<(), Informe>`: las cinco copias de ciclo, revision y toma usan despues el `principal`. La unica diferencia entre copias era el `op` de `hay_remoto`, que ya era parametro.
- 4D-17: `cambio_de_fase` recibe ademas el `id` (la ruta sigue siendo `{id}/tarea.md` del ID pedido, no `t.id` del frontmatter, para no cambiar donde se escribe si no coinciden) y un `instante` ya formateado en lugar de `ahora`; `t` y `cuerpo` van por `&mut` porque `start` calcula el progreso con la tarea ya escrita.
- 4D-15: el plan contaba 11 metodos `dueno()`; habia 10. No hizo falta un trait: ninguna llamada pasa por un tipo generico.
- 4D-15: el test del plan pedia `asignado=` tambien en el hito; el hito no lleva `asignado=` en su linea (da `tareas=ID:motivo`), asi que el test comprueba `asignado=beto` en `approve` y `de-otra-persona` y `asignado-heredado` por tarea en el hito.
- 4D-15: con otra persona, `approve` rechaza ahora antes de leer `plan-final.md` y `start` antes de calcular la rama del sondeo; ninguno de los dos valores se usa tras un rechazo.
- Anotado sin hacer (fuera del plan): `tarea_de` y `de_otra_persona` (`estado/tareas.rs`) conservan su cierre local `rechazo = |motivo, m| Fallo::rechazada(motivo, m.con("id", id))`, el mismo concepto que `Fallo::de_tarea`. Candidatos a otra ola.

**Verificacion.** `cargo fmt --all`, `cargo clippy -p tc2 --all-targets -- -D warnings` sin avisos y `cargo test --workspace --no-fail-fast` (target propio en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-155\target`) en verde sobre 4af6cd6: 51 binarios, 886 ok, 0 fallidos, 13 ignorados, sin relanzamientos por intermitencia. Antes del commit de 4D-15 pasaron tambien `tests/aprobar`, `ciclo`, `liberar`, `plan`, `revision` y `toma`.

## Autorrevision

- 4D — 4af6cd6: helper buscado, usos buscados, criterios citados, 7 tests mutados
  - `tarea_propia` sin guardar el login (`let _ = login;`) → rojo `estado::dueno::tests::tarea_propia_ajena_heredada_e_inexistente`, `plan::aprobar::tests::aplicar_aprueba_y_rechaza` y `plan::aprobar::tests::approve_y_hito_de_otra_persona`
  - `Dueno::limpiar` vacio → rojo `estado::dueno::tests::dueno_limpia_guarda_y_devuelve_el_login` y `tarea_propia_ajena_heredada_e_inexistente`
  - `AprobarHito` sin el chequeo de otra persona por tarea (llama a `aprobable` igual) → rojo `plan::aprobar::tests::approve_y_hito_de_otra_persona` y `hito_todo_o_nada`
  - `git::traer` con `fetch` siempre (`hay_remoto(..)? || true`) → rojo `git::tests::traer_solo_hace_fetch_con_remoto`
  - `git::traer` tragandose el fallo del `fetch` → rojo el mismo test
  - `cambio_de_fase` sin anadir la transicion → rojo `estado::tareas::tests::cambio_de_fase_pone_la_fecha_y_la_fila`
  - `cambio_de_fase` sin poner `actualizado` → rojo el mismo test
  - Helper buscado: `git grep` de `struct Dueno`, `fn de_tarea`, `fn cambio_de_fase`, `pub fn traer`, `fn limpiar`, `fn login(&self)` (no existian; `de_tarea` de `estimacion` y `seleccion` son otro concepto). Usos buscados: `dueno: RefCell`, `fn dueno(&self)`, `.dueno()`, `fn rechazo(`, `de_otra_persona(`, `tarea_propia(`, `hay_remoto(`, `git::fetch(`, `anadir_transicion(`, `Transicion {`. Criterios citados: 4D-15, 4D-16 y 4D-17 de `docs/auditoria-4d-2026-11-25.md`
- rust-wasm-reviewer — 1ed20c3
- rust-wasm-reviewer — 085de3b
- 4D ronda 1 — 085de3b: usos buscados (`Fallo::rechazada(` con `con("id"` en todo crates/tc2/src: 10 sitios, todos a `Fallo::de_tarea`), 2 tests mutados (de_tarea sin id y ruta por t.id: los dos en rojo)

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-11-26T11:32:45Z | plan | automatico | persona | 0.19.0 |
| 2026-11-26T11:33:38Z | approve | automatico | persona | 0.19.0 |
| 2026-11-26T11:33:39Z | start | automatico | persona | 0.19.0 |
| 2026-11-26T12:51:03Z | review | automatico | persona | 0.19.0 |
| 2026-11-26T13:54:07Z | review | automatico | persona | 0.19.0 |
| 2026-11-26T15:08:28Z | finish | automatico | persona | 0.19.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-11-26T12:51:03Z | implementacion | sesion:6d586b4b-ce56-4c3e-946e-1fba162b4dca | 28 | 20033 | 6192761 | 7466 | 0 | 6220288 | - | - |
| 2026-11-26T12:51:03Z | implementacion | agente:acc1dc5cd41d9a2e0 | 214 | 731468 | 20638950 | 72314 | 14 | 21442946 | - | - |
| 2026-11-26T13:54:06Z | revision | agente:a7daef2eedc08952e | 104 | 196136 | 8573351 | 27182 | 6 | 8796773 | 1 | rust-wasm-reviewer |
| 2026-11-26T14:34:45Z | revision | agente:a6018577a67ed934a | 48 | 374844 | 2133408 | 20379 | 3 | 2528679 | 2 | rust-wasm-reviewer |

## Duracion

- Estimada: 60 min
- Real (de la rama abierta al cierre con merge, sin pausas): 215 min
- Paso de la hora: 215 min reales frente a 60 estimados
- Cierre (finish): 2021 s, de 2026-11-26T14:34:47Z a 2026-11-26T15:08:28Z
