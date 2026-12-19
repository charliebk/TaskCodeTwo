---
formato: 2
id: "TASK-154"
titulo: "Regla 4D: Capa de ordenes de git y estado"
tipo: "fix"
sprint: 0
etiquetas: ["regla-4d"]
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "fix/task-154-regla-4d-capa-de-ordenes-de-git-y-estado"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 263817
tokens_implementacion: 25000270
tokens_revision: 12450513
creado: "2026-11-26"
actualizado: "2026-11-26"
dependencias: []
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

aplicar_en usa Fallo::informe, un reparto común de Traida, From Output para SalidaGit, renombrar en vez del cierre map_err y fuera los envoltorios que solo reenvían. (docs/auditoria-4d-2026-11-25.md, ola 4)

## Criterios de aceptacion
- [ ] 4D-09 (Duplicacion IMPORTANTE, crates/tc2/src/estado/transaccion.rs:484) corregido y comprobado contra el informe: aplicar_en repite la conversión Fallo a Informe de Fallo::informe (transaccion.rs:59-69) con operacion= delante. Pendiente anotado en TASK-149
- [ ] 4D-10 (Duplicacion IMPORTANTE, crates/tc2/src/estado/transaccion.rs:333) corregido y comprobado contra el informe: El reparto de Traida (Reescrita, Bloqueada, Fallo sin red, local y denegada) está copiado en crates/tc2/src/estado/montaje.rs:241-251 con las mismas llamadas a rama_reescrita y error_local
- [ ] 4D-11 (Duplicacion IMPORTANTE, crates/tc2/src/git/puerto.rs:567) corregido y comprobado contra el informe: Construir SalidaGit desde un Output (unwrap_or(-1), from_utf8_lossy y map_err a ErrorGit::Lanzar) aparece tres veces: puerto.rs:444-452, :503-511 y :563-571; SalidaCruda (:482-486) repite el stderr
- [ ] 4D-12 (Diluvio MENOR, crates/tc2/src/identidad.rs:299) corregido y comprobado contra el informe: El cierre map_err que hace clone_into(&mut i.comando) se repite en unos 24 sitios (identidad.rs:396, :409, :469, plataforma/conexion.rs:237, gitlab.rs:1126, estado/montaje.rs:63-66, estado/transaccion.rs:212-215) aunque existe git::rama::renombrar...
- [ ] 4D-13 (Diluvio MENOR, crates/tc2/src/git/puerto.rs:293) corregido y comprobado contra el informe: con_entorno solo reenvía a con_entorno_extra. Caso A4-12, sigue abierto
- [ ] 4D-14 (Diluvio MENOR, crates/tc2/src/git/puerto.rs:753) corregido y comprobado contra el informe: git_sin_binario construye Git campo a campo; Git::con_binario (puerto.rs:286-291) ya lo hace

## Resultado

Ola 4 de la auditoria 4D: capa de ordenes de git y estado. Commits en el orden de la adenda del plan (4D-14 y 4D-13, 4D-11, 4D-12, 4D-10, 4D-09).

| ID | Commit | Que queda |
|---|---|---|
| 4D-14 | 608e8c1 | `git_sin_binario` (tests de `git/puerto.rs`) es `Git::con_binario("no-existe-este-git")` |
| 4D-13 | 75c3af0 | Se queda `Git::con_entorno` (con el cuerpo y la documentacion de los dos) y se borra `con_entorno_extra`; sus usos (`derivado`, el test de acumulacion de `puerto.rs`, `tests/identidades.rs` y dos enlaces de doc en `plataforma/entorno_git.rs`) pasan a `con_entorno` |
| 4D-11 | 0ad717f, dc354e2 | Funciones privadas `salida(io::Result<Output>) -> Result<SalidaGit, ErrorGit>` (codigo con `-1`, lossy y `map_err` a `Lanzar`) y `texto_de(&[u8])` en `git/puerto.rs`. Las usan `ejecutar_firmado`, `borrar_rama_de_estado` y `lanzar`; `lanzar_con_entrada` (`SalidaCruda`) usa `texto_de` para el stderr |
| 4D-12 | fbd5d86 | `Informe::renombrado(self, op)` en `contrato.rs` (con `clone_into`). Sustituye a `git::rama::renombrar` (borrada) y sus 8 llamadas `renombrar(i, ..)` (`git/rama`, `git/remoto`, `git/worktree` x2, `desinstalar/proyecto` x2, `init/inventario` x2), a 19 cierres o sentencias `X.clone_into(&mut i.comando)` (`config`, `doctor/entorno`, `identidad` x4, `importar` x3, `lib` x2, `plan`, `plataforma/conexion`, `plataforma/gitlab`, `plataforma/mod`, `seleccion/orden`, `siguiente`, `como_orden`) y al cierre `renombrar` de `tablero.rs`. Se borran los ayudantes locales `renombrado` de `estado/montaje.rs`, `estado/transaccion.rs` y `roadmap/mod.rs` y `de_estimar` de `estimacion/mod.rs`. Absorbe A4-11 |
| 4D-10 | c86d700, dc354e2 | `Traida::repartir(self, op) -> Result<Repartida, Informe>` en `estado/frescura.rs` resuelve `Reescrita` (`rama_reescrita`), `Bloqueada` y `Fallo Local` (`git::remoto::error_local`); el enum reducido `Repartida` deja `Hecha`, `SinRama`, `SinRed{primera}` y `Denegada{fallo, stderr, primera}`. Lo usan `transaccion::intento` y `montaje::paso`, que conservan su informe propio de sin red y de denegada |
| 4D-09 | 7eb0717 | `Fallo::sobre(self, base)` fija el resultado y anade `motivo=` y el diagnostico tras las claves de `base`; `Fallo::informe(c)` es `self.sobre(Informe::nuevo(c, ..))`. En `aplicar_en`, el rechazo es `f.sobre(informe(Rechazada, op))` (conserva `operacion=`) y el error `f.informe(OP)`, sin `operacion=` y sin pasar a `Ok`. Ninguna linea de contrato cambia |

Tests nuevos: `git::puerto::tests::salida_convierte_el_output_y_el_fallo_al_lanzar`, `contrato::tests::renombrado_cambia_solo_el_comando`, `estado::frescura::tests::repartir_resuelve_reescrita_bloqueada_y_local_y_deja_el_resto` y `estado::transaccion::tests::fallo_sobre_el_informe_de_la_transaccion`.

Balance de funciones de produccion: +5 (`salida`, `texto_de`, `Informe::renombrado`, `Traida::repartir`, `Fallo::sobre`), −6 (`con_entorno_extra`, `git::rama::renombrar`, los tres `renombrado` locales y `de_estimar`): −1, mas el enum `Repartida`. Tests: +4.

Comprobacion final con `git grep` (`clone_into(&mut i.comando`, `renombrar(`, `con_entorno_extra`, `status.code().unwrap_or(-1)`, `Traida::Reescrita|Bloqueada`): `clone_into` sobre `comando` solo en `Informe::renombrado`; `con_entorno_extra` ya no existe; el reparto de `Traida` solo en `Traida::repartir` (los demas `Traida::` son `clasificar_traida`, `con_reintento` y tests). Quedan, y no son el mismo concepto:
- `renombrar` de `actualizar_cli.rs:743-753` y `escritura.rs:63`: renombran ficheros.
- `git/puerto.rs:472`: el codigo de `SalidaCruda` (otro tipo, stdout en bytes); no se creo un tercer ayudante para una sola linea.
- `o.status.code().unwrap_or(-1)` en siete ayudantes de `tests/` (doctor, frescura, importar, recursos, roadmap, siguiente, tablero): la salida del binario `tc2` en tests, no `SalidaGit`.

**Divergencias del plan.**
- Proceso: `taskctl plan` pidio el rol brainstorm-arquitectura y el plan se aprobo antes de lanzarlo. El rol se lanzo despues de `start` y su salida se incorporo como adenda al plan antes de implementar; la implementacion sigue la adenda donde discrepa del texto original.
- 4D-11: el ayudante del texto se llama `texto_de` y no `stderr_de` (adenda), porque `salida` lo usa tambien para el stdout. `lanzar_con_entrada` conserva sus dos `map_err` a `Lanzar` (devuelve `SalidaCruda`, no pasa por `salida`).
- 4D-11: el mutante del plan `unwrap_or(0)` no se puede ver en rojo en Windows (`ExitStatus::code()` nunca es `None` aqui); la rama `#[cfg(unix)]` del test lo cubre con la senal 9, pero no se ha ejecutado en Unix en esta tarea. Se mutaron otras dos cosas de `salida` (abajo).
- 4D-12: `de_estimar` quitaba ademas `operacion=`. Se borra como pide la adenda: en `estimacion::leer` pasa a `renombrado` (solo `transaccion::informe` pone `operacion=`, comprobado con `git grep`), y en `rellenar` el `retain` de `operacion` queda en linea, en su unico uso.
- 4D-12: la adenda hablaba de 11 `renombrar(i, ..)`; habia 8 (mas la definicion y dos `use`).
- Anotado sin hacer (fuera de la busqueda del plan): `confianza/mod.rs:328` y `verificacion/ejecutar.rs:211` renombran con `i.comando = NOMBRE.to_owned();`, el mismo concepto en otra forma. Candidatos a `Informe::renombrado` en otra ola.
- 4D-09: el test del plan (rechazo dentro de la transaccion con `operacion=` y `motivo=` en orden) se hizo a nivel de `Fallo::sobre`; el mutante «quitar `operacion`» de `aplicar_en` lo pone en rojo el test existente `tests/estado_casos.rs::repo_sin_remoto_el_commit_local_es_la_transaccion`.
- Un commit mas (dc354e2): clippy (`unwrap_used`) rechazo los `unwrap` de los tests nuevos de 4D-10 y 4D-11.

**Verificacion.** `cargo fmt --all`, `cargo clippy -p tc2 --all-targets -- -D warnings` sin avisos y `cargo test --workspace --no-fail-fast` (target propio en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-154\target`) en verde sobre dc354e2: 51 binarios, 882 ok, 0 fallidos, 13 ignorados, sin relanzamientos por intermitencia.

## Autorrevision

- 4D — dc354e2: helper buscado, usos buscados, criterios citados, 5 tests mutados
  - `salida` con el stdout desde `s.stderr` → rojo `git::puerto::tests::salida_convierte_el_output_y_el_fallo_al_lanzar`
  - `salida` con `map_err(|_| ErrorGit::Lanzar(String::new()))` → rojo el mismo test
  - `Informe::renombrado` sin cambiar el comando (`let _ = op;`) → rojo `contrato::tests::renombrado_cambia_solo_el_comando`
  - `Traida::repartir` dando `Bloqueada` como `Repartida::Denegada` → rojo `estado::frescura::tests::repartir_resuelve_reescrita_bloqueada_y_local_y_deja_el_resto`
  - `aplicar_en` con `f.informe(OP)` en el rechazo (sin `operacion=`) → rojo `tests/estado_casos.rs::repo_sin_remoto_el_commit_local_es_la_transaccion`
  - `Fallo::sobre` sin fijar `Resultado::Rechazada` → rojo `estado::transaccion::tests::fallo_sobre_el_informe_de_la_transaccion`
  - Helper buscado: `git grep` de `renombrar`, `fn renombrado`, `de_estimar`, `Fallo::informe`, `rama_reescrita`, `error_local`, `Git::con_binario`, `from_utf8_lossy`. Usos buscados: `clone_into(&mut i.comando`, `.comando = `, `renombrar(i`, `con_entorno_extra`, `con_entorno(`, `status.code().unwrap_or(-1)`, `Traida::`. Criterios citados: 4D-09 a 4D-14 de `docs/auditoria-4d-2026-11-25.md`
- rust-wasm-reviewer — 0cb5f5a
- rust-wasm-reviewer — a9214c3
- 4D ronda 2 — a9214c3: usos buscados (`.comando = `, `clone_into(&mut i.comando`, `con_entorno_extra` en codigo y docs), 0 tests mutados (sustitucion mecanica sin salida nueva; la cubren tests/verificar y confianza)

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-11-26T07:44:31Z | plan | automatico | persona | 0.19.0 |
| 2026-11-26T07:44:35Z | approve | automatico | persona | 0.19.0 |
| 2026-11-26T07:44:38Z | start | automatico | persona | 0.19.0 |
| 2026-11-26T09:03:05Z | review | automatico | persona | 0.19.0 |
| 2026-11-26T09:58:50Z | review | automatico | persona | 0.19.0 |
| 2026-11-26T11:32:20Z | finish | automatico | persona | 0.19.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-11-26T07:54:18Z | diseno | agente:a040a7fed5e710b1a | 16 | 50404 | 202111 | 11286 | 21 | 263817 | - | - |
| 2026-11-26T09:03:05Z | implementacion | sesion:6d586b4b-ce56-4c3e-946e-1fba162b4dca | 32 | 17924 | 6906833 | 8175 | 0 | 6932964 | - | - |
| 2026-11-26T09:03:05Z | implementacion | agente:a7cc85f437e8203c6 | 212 | 731679 | 17274420 | 60995 | 56 | 18067306 | - | - |
| 2026-11-26T09:56:43Z | revision | agente:ab2f998d4c18f6160 | 74 | 183739 | 5762687 | 21862 | 6 | 5968362 | 1 | rust-wasm-reviewer |
| 2026-11-26T10:50:12Z | revision | agente:a81d72c0e578c4298 | 104 | 151690 | 6304474 | 25883 | 14 | 6482151 | 2 | rust-wasm-reviewer |

## Duracion

- Estimada: 60 min
- Real (de la rama abierta al cierre con merge, sin pausas): 228 min
- Paso de la hora: 228 min reales frente a 60 estimados
- Cierre (finish): 2525 s, de 2026-11-26T10:50:15Z a 2026-11-26T11:32:20Z
