# Informe de revision — TASK-066b (ronda 2)

- Commit revisado: 548bb533413c193de9b5762a0f8fc15497327f15
- Revisor: rust-wasm-reviewer (agente general-purpose, verificacion acotada a las correcciones de la ronda 1)
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/tests/equipo.rs:88-121 (fase_altas, asercion de IDs) | plan |
| MEN-1 | MENOR | corregido | crates/tc2/src/estado/transaccion.rs (reintento de `new`) | especificacion |

Sin hallazgos nuevos: la correccion no abre ningun CRITICO ni IMPORTANTE, y no se ha reproducido ningun caso de regresion (ver la traza de abajo y las notas al final).

**IMP-1 (corregido).** La ronda 1 reprodujo que dos altas con el mismo titulo, autor y segundo, sobre la misma base, producen un commit identico; el segundo `push` sale «up to date», la correccion anterior lo daba por `Hecho` y `new` devolvia `ok` sin crear nada, de modo que `ids` quedaba con dos elementos. En esta ronda el diff de `transaccion.rs` manda ese caso a `Intento::Reintentar`. Verificado: `equipo` pasa en las dos ejecuciones sobre el codigo corregido (una dentro de la suite afectada y una repeticion), con las tres altas dejando tres IDs distintos. Con la correccion revertida, el test nuevo de `estado_bordes` queda en rojo (ver Reproduccion), que es la misma causa. Dos ejecuciones en verde no prueban ausencia de intermitencia: la ronda 1 vio 2 rojos en 6 sin mutar, y esta ronda no ha vuelto a repetir esa frecuencia.

**MEN-1 (corregido).** La observacion era que ninguna de las dos personas ve que la otra «creo» la misma tarea. Con el arreglo, el segundo «Mismo titulo» reintenta sobre la punta del otro, toma un ID nuevo y `new` avisa de la similitud. Verificado: `equipo` exige exactamente un aviso `parecidas=` con `(duplicado)` en el segundo «Mismo titulo» (crates/tc2/tests/equipo.rs:133-140), y pasa en verde.

## Alcance

- Ficheros del diff de la correccion que casan con los patrones del revisor: `crates/tc2/src/estado/transaccion.rs` (un brazo del `match` de `intento`) y `crates/tc2/tests/estado_bordes.rs` (test nuevo `commit_identico_ya_publicado_se_reintenta_en_vez_de_darse_por_hecho`).
- Limite JS-WASM: sin cambios de firma exportada ni de tipos que crucen el limite (el crate `tc2` no usa `#[wasm_bindgen]` en este diff). No hay llamador TypeScript que leer.
- Los commits 548bb533..HEAD (2e4605f1) solo tocan `tareas/`; el codigo de `crates/` es identico al revisado.

## Reproduccion

- Clon en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-066b-r2`, rama `feature/task-066-f9-4-suite-e2e-del-flujo-con-dos-persona`, HEAD 2e4605f1, `CARGO_TARGET_DIR` dentro del clon. Borrado al terminar; sin procesos en marcha.
- Suite afectada, `cargo test --locked -p tc2 --test estado_bordes --test estado_concurrencia --test estado_casos --test alta --test equipo`: 39 pasados, 0 fallidos (`alta` 13, `equipo` 2, `estado_bordes` 11, `estado_casos` 8, `estado_concurrencia` 5), salida 0.
- `equipo` repetido: 2 pasados en la repeticion, con lo que hay dos ejecuciones en verde sobre el codigo corregido (la de la suite y la repeticion).
- Mutacion: `crates/tc2/src/estado/transaccion.rs` restaurado a la version de `ae66db0` (el diff de la correccion es un solo hunk, 1 insercion y 6 borrados). Resultado: `commit_identico_ya_publicado_se_reintenta_en_vez_de_darse_por_hecho` FAILED con `la escritura de b se perdio: estado ok operacion=escribir commit=52c254f3f147 intentos=1`, `left: "x\n"`, `right: "x\nx\n"`. El fichero se restauro con `git checkout` y el clon quedo limpio.
- No ejecutado en esta ronda: `cargo fmt --check`, `cargo clippy`, `cargo test --workspace` (linea base completa) y build `wasm32`. El diff no toca codigo WASM ni cambia lints, y la suite afectada es la que cubre el cambio, pero no se afirma que la suite completa este verde en esta ronda.

### Traza del fallo que abre la correccion

1. `publicar` con refspec `sha:refs/heads/RAMA` devuelve `SinCambios` solo cuando git responde `=` (up to date), es decir, cuando el remoto ya apunta exactamente a ese sha (`crates/tc2/src/git/remoto.rs:279` y `:357`). Eso solo ocurre si otro clon escribio un commit byte a byte igual: misma base, mismo contenido, mismo autor y mismo segundo. Es una carrera legitima, no un caso de uso normal.
2. Reintento: `traer_estado` hace siempre `fetch` (`crates/tc2/src/estado/frescura.rs:133-147`, sin salto por frescura), asi que la base del intento siguiente es la nueva punta S del remoto.
3. Agotamiento: el commit del intento siguiente tiene como padre S, distinto de S, por lo que no puede volver a dar `up to date` con el mismo sha. Como mucho hay un reintento de este tipo por carrera, y `Agotada` no se alcanza por esta via. Esto es razonamiento sobre el codigo, verificado con el test de bordes y la mutacion.
4. Resultado correcto en el caso legitimo: en `estado_bordes` el segundo anexo pasa de perderse (`x`) a conservarse (`x\nx`). Para `new`, el segundo alta obtiene un ID nuevo con aviso de similitud, que es lo que pide RR-12 («dos altas no se quedan en una»).

## Notas (fuera de la tabla)

- Un mismo login con dos clones, en el mismo segundo, sobre la misma base y con una operacion idempotente (por ejemplo `start` de la misma tarea), ahora dara a la segunda llamada un resultado de rechazo o sin cambios en vez de `ok`, porque la punta ya contiene la escritura. Es un cambio en el informe, no en los datos. No he construido el caso, asi que no abre hallazgo; queda como seguimiento para decidir si el informe deberia distinguirlo.

## Revisado sin hallazgos

- Bucle de reintentos (`ejecutar`), espera exponencial y el camino sin remoto (`!remoto`): sin cambios en el diff, sin regresion en la suite afectada.
- Origen de `SinCambios` tras `publicar`: solo `remoto.rs` (`Intento::AlDia`) y la rama de la correccion; `pendientes::resolver` no se ejecuta en el reintento, asi que no se duplican pendientes.
- Test nuevo: verde con la correccion, rojo con la mutacion, y comprueba la escritura de b en el contenido publicado (`x\nx\n`), no solo el resultado.

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple (el test nuevo falla con la correccion revertida; `equipo` exige un unico aviso `parecidas=`)

## Lecturas fuera del contexto permitido

- `crates/tc2/tests/equipo.rs`: para verificar IMP-1 (asercion de IDs y aviso de duplicado, lineas 80-140).
- `crates/tc2/src/git/remoto.rs`: origen de `SinCambios` (`Intento::AlDia`, lineas 225-400).
- `crates/tc2/src/estado/frescura.rs`: confirmar que `traer_estado` siempre hace `fetch` (lineas 133-147).
- `tareas/03-en-revision/TASK-066b/revision/informe-revision-1-rust-wasm-reviewer.md`: hallazgos y reproduccion de la ronda 1 (IMP-1 y MEN-1).
