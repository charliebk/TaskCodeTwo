# Informe de revision — TASK-066b (ronda 1)

- Commit revisado: ae66db0970e11f892cd8d51ca16d24c20e9a58b5
- Revisor: rust-wasm-reviewer (agente general-purpose afa29d653e172da42, sonnet)
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/tests/equipo.rs:88-121 (fase_altas, asercion de IDs) | plan |
| MEN-1 | MENOR | corregido | crates/tc2/src/estado/transaccion.rs (reintento de `new`) | especificacion |

**IMP-1.** `recorrido_de_tres_personas` falla de forma intermitente en altas (2 de 6 ejecuciones sin mutar): `ids == {TASK-001, TASK-002, TASK-003}` no se cumple. Salida real: ana y beto `new ok id=TASK-002 rama=feature/task-002-mismo-titulo commit=df61408d9dc1 intentos=2`, carla `id=TASK-001 intentos=1`. Causa: ana y beto pierden contra carla, reintentan a la vez (el `sleep 1` del ssh falso los suelta juntos) y, con la misma base, titulo, autor (`AutorGit::bot_github`) y segundo, construyen un commit identico byte a byte; el segundo push sale «up to date», cuenta como `Hecho` y devuelve `new ok` sin crear nada. El supuesto del plan (tres altas simultaneas dan siempre tres IDs) no se cumple. Propuestas del revisor: autores distintos por persona en el arnes, o escalonar 1 s el segundo «Mismo titulo».

**MEN-1.** La misma observacion vista desde el producto: dos altas con mismo titulo, autor y segundo sobre la misma base dan `new ok id=TASK-N` identico; ninguna de las dos personas ve que la otra «creo» la misma tarea. Probabilidad real baja; seguimiento: que `new` compruebe que su commit no era ya la punta.

## Reproduccion
- Clon en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-066b-r1`, `CARGO_TARGET_DIR` propio; borrado al terminar, sin procesos abiertos.
- `cargo test -p tc2 --test equipo --test tablero --test frescura --test toma`: `equipo` rojo (IMP-1); `tablero`, `frescura` y `toma` en verde.
- `--test equipo` 4 repeticiones mas: 1 rojo (mismo fallo), 3 verdes (~30 s).
- `cargo clippy -p tc2 --all-targets --locked -- -D warnings` y `cargo fmt --check -p tc2`: limpios.
- Mutaciones: `tarea_propia` sin `de_otra_persona` (`estado/dueno.rs`) -> rojo en toma; `rechazo_de_toma` sin `asignado` -> rojo en toma; `entorno_ssh()` en vez del registro -> rojo en altas («sin carrera observada (pushes=0, reintentos=2)»).

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: IMP-1 (la guarda de evidencia es real; la asercion de IDs falla de forma intermitente por un caso real)

## Revisado sin hallazgos
- Refactor de `comun` (`sin_hora`, `claves_json`, `guion_ssh`): sin cambio de comportamiento.
- `tablero_igual`: tres vistas, sin `fetch` del arnes, `commit` igual a la punta del bare.
- Fase toma: 1 `ok`, 2 `rechazada motivo=tomada asignado=<ganador>`, `asignado_a` publicado, guarda `pushes >= 2`.
- Relanzado de `agotada` (5) acotado a 10 intentos.

## Lecturas fuera del contexto permitido

- `crates/tc2/src/toma/mod.rs`, `toma/operacion.rs`, `estado/dueno.rs`, `estado/transaccion.rs` (mutantes de produccion).
- `crates/tc2/src/plataforma/entorno_git.rs` (autor y committer del agente iguales para todas las personas).
- `crates/tc2/tests/comun/remoto.rs`.
