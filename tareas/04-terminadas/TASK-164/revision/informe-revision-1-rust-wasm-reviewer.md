# Informe de revision — TASK-164 (ronda 1)

- Commit revisado: 509a08aaf027722f76623ef1f957eb54c41ca606
- Revisor: rust-wasm-reviewer
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/seleccion/orden.rs:126 | implementacion |
| MEN-1 | MENOR | corregido | crates/tc2/src/seleccion/mod.rs:1127 | plan |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Nota: el HEAD de la rama es d097d8a (solo anade la peticion de revision sobre el
commit revisado 509a08a); el clon se hizo de la rama y no hay diferencias de codigo.

### IMP-1 — El cableado de los agentes de la base en `fuentes` no lo ejercita ningun test (4D-71)
- Donde: crates/tc2/src/seleccion/orden.rs:126 (`let mut entradas = base.entradas;`) y :137 (`.filter(|e| e.origen != Origen::Proyecto)`).
- Que pasa: lo que 4D-71 entrega a quien usa `tc2 revisoras` / `seleccion` / `review` es que un agente de `.claude/agents` de la base cuente como instalado. Ese efecto pasa por `fuentes`, y el unico test nuevo (`catalogo::tests::de_base_lee_los_agentes_del_proyecto`) solo prueba `de_base` aislada. Si `fuentes` dejara de pasar los agentes de la base al inventario, la suite seguiria en verde. Lo mismo vale para el filtro `origen != Proyecto` que impide que lo que anade el PR en su worktree cuente como instalado (decision 2): quitarlo no pone nada en rojo. Ningun test de la suite deja un agente del proyecto en `develop` y lo recorre por el comando (`grep` de `agents/` en `src` y `tests`: solo `catalogo.rs`, `inventario.rs`, `tests/recursos.rs` —solo en el worktree— y `tests/comun/mod.rs`).
- Reproduccion:
  1. Test temporal en el clon (`tests/zz_repro.rs`, borrado despues): `develop` con `.taskcode/config.yml` (`recursos: [{id: ag-puertas, tipo: agente, rol: revisor, dominios: [puertas-seguridad]}]`) y `.claude/agents/ag-puertas.md`; `tc2 revisoras --json --rutas - --complejidad simple` con `.github/workflows/ci.yml`. Con el codigo revisado: `revisoras:["ag-puertas"]`, sin aviso `dominio-sin-revisora`.
  2. Mutante A (solo en el clon): `let mut entradas = base.entradas` pasa a descartar las de tipo `Agente`. El mismo escenario da `revisoras:[]` y `avisos:["dominio-sin-revisora:puertas-seguridad", ...]` (el comportamiento de antes de la tarea). Contra `cargo test -p tc2 --lib seleccion` (20), `--test revisoras` (12), `--test seleccion` (9), `--test recursos` (3): todo VERDE, o sea, ningun test lo detecta.
  3. Mutante B (solo en el clon): `.filter(|e| e.origen != Origen::Proyecto || true)` (las entradas del worktree cuentan). Mismas suites: VERDE. Es un hueco anterior a la tarea, pero la tarea reescribe la doc de `fuentes` para decir que las skills y los agentes del proyecto «se sustituyen por los de la base» y no lo prueba.
- Impacto: la regresion del cableado (o de la decision 2 para el inventario) pasaria sin que nada se entere; el criterio 4D-71 («los agentes del proyecto entran») queda demostrado solo hasta `de_base`, no hasta el comportamiento observable. Es «test nuevo que seguiria verde con el comportamiento revertido».
- Sugerencia: un test de integracion en `tests/revisoras.rs` con el escenario del paso 1 (agente declarado en `recursos:` y presente en la base: entra y no hay aviso; el mismo agente solo en el worktree: no cuenta). Con eso A y B se ponen en rojo.

### MEN-1 — La repeticion de la seleccion con catalogo e inventario permutados no discrimina por si sola (4D-72)
- Donde: crates/tc2/src/seleccion/mod.rs:1127 (bucle `for ... in &primera`) y :1125-1126 (aserciones de huella).
- Que pasa: `Catalogo::nuevo` e `Inventario::nuevo` ordenan y deduplican, y sus campos son privados: una `Seleccion` solo puede depender del orden de entrada a traves de esos dos constructores. El bucle que repite `tres(...)` con `cat2`/`inv2` solo puede ponerse en rojo si la huella ya lo esta. Es lo que declara el implementador (divergencia 2) y lo he reproducido.
- Reproduccion: en el clon, mutante C: quitar `entradas.sort()` de `Catalogo::nuevo`.
  - Con las aserciones de huella puestas: ROJO en `la_muestra_del_adr_se_reproduce` (`left: "3b902450c6de"`, `right: "be74928882ac"`, mod.rs:1125).
  - Sin la asercion de huella del catalogo (solo queda la repeticion): VERDE.
  Por tanto la proteccion real la dan las huellas (mutantes M1 y M1e del implementador en rojo), no la repeticion.
- Juicio sobre Disfraz: no lo clasifico IMPORTANTE porque el test en conjunto sigue poniendose en rojo si el orden importa (lo hacen las huellas) y la limitacion esta declarada en el `## Resultado`. Pero el comentario («la misma huella y la misma seleccion») y el nombre del bucle dan a entender una garantia propia que no tiene, y la nueva asercion es mas debil que la que se quito (`assert_eq!(cat2, cat)` comparaba tambien `ruta` y el orden interno; la huella excluye `ruta`).
- Impacto: ninguno hoy; un lector futuro creera que la seleccion esta protegida por la repeticion y puede borrar las huellas.
- Sugerencia: restituir `assert_eq!(cat2, cat)` y `assert_eq!(inv2, inv)` (igualdad estructural, mas estricta que la huella) y dejar la huella para el «mismo hash» de la PoC, o bien quitar el bucle y decir en el comentario que la garantia es la del constructor. Si se aprueba tal cual, queda como decision documentada.

## Regla 4D

- Duplicacion: cumple (candidato `de_ruta` ~ `de_rutas` de `estado/prueba.rs:80`: falso positivo, es un ayudante de test de otro dominio; la regla `<n>/SKILL.md` / `<n>.md` existe tambien en `inventario::leer_carpetas` sobre disco, sobre otra fuente —arbol git—, ya anotada por el implementador; `ilegible:<motivo>:<id>` se arma ahora en un solo sitio y el otro `ilegible:` de `doctor/capacidades.rs:640` es otro contrato)
- Desviacion: cumple (los cambios de comentario de `heuristica.rs` estan en el plan y son solo comentarios)
- Diluvio: MEN-1 (el bucle de repeticion no anade discriminacion a las huellas)
- Disfraz: IMP-1, MEN-1 (el cableado de agentes en `fuentes` no tiene test que se ponga en rojo; la repeticion de MEN-1 aparenta una garantia que dan las huellas)

## Alcance

Ficheros del diff que casaron con `**/*.rs`: `crates/tc2/src/plan/heuristica.rs`, `crates/tc2/src/seleccion/catalogo.rs`, `crates/tc2/src/seleccion/mod.rs`, `crates/tc2/src/seleccion/orden.rs`, `crates/tc2/src/tarea/modelo.rs`, `crates/tc2/tests/revisoras.rs`, `crates/tc2/tests/seleccion.rs`.

Limite JS-WASM: sin cambios. El proyecto es un CLI nativo (`tc2`); el diff no toca firmas `#[wasm_bindgen]` ni tipos que crucen el limite, y no hay objetivo `wasm32` que construir.

## Reproduccion

- Clon: `git clone --branch fix/task-164-regla-4d-seleccion` en `C:\Users\nullcad2025\AppData\Local\pruebas-claude\TaskCodeTwo\task-164-r1\clon` (fuera del repo), `CARGO_TARGET_DIR=...\task-164-r1\target`; HEAD d097d8a. Los mutantes se aplicaron solo en el clon y se revirtieron con `git checkout`; el repo original no se toco salvo este informe.
- `cargo fmt --all --check`: limpio (exit 0). `cargo clippy --workspace --all-targets --locked -- -D warnings`: sin avisos (exit 0).
- Suite, una vez: `cargo test --workspace --no-fail-fast` — **929 pasados, 0 fallidos, 13 ignorados, 51 suites** (exit 0). Coincide con lo que anota el implementador.
- Mutantes propios (cada uno contra los tests concretos que cubren la linea):
  - M-A (4D-71): `de_ruta` sin la comprobacion de extension `.md` (`if false && ...`): ROJO en `catalogo::tests::de_base_lee_los_agentes_del_proyecto` (entra el agente `nota`).
  - M-B (4D-71, cableado): `fuentes` descarta los agentes de la base: VERDE en `--lib seleccion`, `--test revisoras`, `--test seleccion`, `--test recursos`; el escenario de IMP-1 cambia de resultado (ver IMP-1).
  - M-C (4D-71, decision 2): quitar el filtro `origen != Proyecto` de `fuentes`: VERDE en las mismas suites (IMP-1).
  - M-D (4D-72): quitar `entradas.sort()` de `Catalogo::nuevo`: ROJO con las huellas, VERDE sin la huella del catalogo (MEN-1).
- Entradas reales del escenario de IMP-1: ver su reproduccion (binario `tc2 revisoras --json` sobre repo git real con remoto bare).

## Revisado sin hallazgos

- `catalogo::de_ruta` / `de_base`: un solo `ls-tree` con dos pathspecs y un solo lote de `leer_blobs`; `core.quotepath=false` ya lo pone el puerto git, asi que un agente con nombre no ASCII no se pierde por el entrecomillado; `.MD` en mayusculas entra, `sub/x.md` y `nota.txt` no, `x.y.md` da `x.y` (igual que `file_stem` en disco); un agente con bloque yaml `rol: revisor` no entra en el catalogo (el test lo cubre y el mutante del implementador lo pone en rojo).
- 4D-70: `avisos_de_ilegibles` es el unico punto que arma `ilegible:<motivo>:<id>`; las dos ramas de `fuentes` lo usan; `inventario::leer` ya ordena y deduplica los ilegibles. El test `sin_plugin_skills_ilegibles_dan_aviso` pasa en la suite. Los ilegibles del worktree del proyecto salen tambien como aviso aunque sus entradas se descarten: es el riesgo aceptado en el plan (C8), no un hallazgo.
- 4D-73: las aserciones nuevas de `diez_tareas_de_taskcodetwo` son propias (no salen de la tabla dorada); `tiene_senal` no es vacua porque `toca-github` ya exige la senal; el `panic!` de estrato sin regla cierra el `_ => {}`; la tabla dorada no cambio.
- 4D-74: solo comentarios, coinciden con el codigo (`n.min(ROLES_HOTFIX)`; `Roles` ya tiene el `roles` ampliado).
- Sin `unwrap`/`expect`/`panic!` nuevos fuera de tests; sin `unsafe`; sin dependencias nuevas.

## Lecturas fuera del contexto permitido

- crates/tc2/src/inventario.rs: reglas de lectura de skills y agentes en disco (`leer_carpetas`, `leer`, `nombre_de`) para comparar con `de_ruta` y confirmar que `ilegibles` se ordena y deduplica.
- crates/tc2/src/git/estado.rs (`leer_blobs`): para comprobar que un blob ausente se omite y el emparejamiento por orden de `rutas`/`tipos`.
- crates/tc2/src/git/puerto.rs:509 (`core.quotepath=false`): para descartar el entrecomillado de rutas no ASCII.
- crates/tc2/src/estado/prueba.rs: candidato 4D `de_rutas`, descartado (falso positivo).
- crates/tc2/src/revision/mod.rs, crates/tc2/src/plan/mod.rs: otros llamadores de `fuentes`, para ver que hacen con los avisos.
- crates/tc2/tests/recursos.rs, crates/tc2/tests/comun/mod.rs y los `grep` de `agents/` en `src` y `tests`: para comprobar que ningun test recorre un agente de la base por el comando (IMP-1).
