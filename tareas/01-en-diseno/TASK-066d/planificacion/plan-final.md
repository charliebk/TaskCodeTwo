# Plan — TASK-066d: variantes reales `#[ignore]` (parte d de TASK-066)

(Es la respuesta del unico rol de brainstorm, arquitectura, volcada aqui por quien orquesta. Con un solo rol no hay unificador ni desacuerdos que resolver; en su lugar, el plan senala lo que ese rol no cubrio.)

## Enfoque propuesto

Duracion estimada: 150 min (de la rama abierta al cierre con merge; senales: 4 ficheros de codigo, todos de `tests/` (`agente_git/mod.rs`, `agente_git/equipo.rs` nuevo, `plataforma_e2e.rs`, `plataforma_gitlab_e2e.rs`); 1 capa (tests, sin produccion); 3 criterios (uno documental); 2 ejecuciones reales con red de 2-4 min, repetidas en revision; riesgo de destapar un fallo real de `es_contencion` con los mensajes de GitHub/GitLab).

Un test `#[ignore]` por plataforma en su binario E2E ya existente, ambos sobre un recorrido comun nuevo `agente_git::equipo`: el binario `tc2` real lanzado desde tres clones del repo de pruebas real, cada uno empujando con la identidad del agente (App 5832411 en GitHub, cuenta de servicio en GitLab).

1. **`agente_git/mod.rs` (se extiende)**: sale `clonar(proveedor, url, prefijo, token, autor, base) -> Clon` del cuerpo de `preparar_rama`, que pasa a usarla; `Clon::entorno()` expone el entorno aislado con token y autor (hoy campo privado `env`); `pub mod equipo;`.
2. **`agente_git/equipo.rs` (nuevo, ~150 lineas)**: `EquipoReal` con tres `Clon`, registro de pushes y sufijo. Hook `.git/hooks/pre-push` en cada clon que apunta una linea y espera 2 s. `identificar(persona)` llama a `tc2::identidad::orden` (camino real de `tc2 identidad`: `GET /user`, `personas.yml` de `origin/develop`, cache). `altas_a_la_vez(titulos)` con `comun::a_la_vez` y `comun::correr`. `publicado(ruta)` con `git fetch` + `git show FETCH_HEAD:<ruta>`. `punta_remota()`.
3. **GitHub (`plataforma_e2e.rs`)**: se extrae `agente_app(&Arnes) -> (Secreto, AutorGit, String)` (hoy copiada en `persona_aprueba_pr_del_agente` y `review_abre_el_pr_del_agente_contra_develop`, que pasan a usarla). Test `equipo_real_contra_github`: limpieza al arrancar (`Arnes::borrar_rama` de `taskcodetwo/tareas`; `personas.yml` en `develop` solo si falta), semilla en serie, tres `new` a la vez con `sufijo()`. Aserta tres IDs distintos (y de la semilla) publicados y la carrera observada (>3 pushes y algun `intentos>1` o `agotada` relanzada). Luego `identificar` y `start <id>` sin terminal: `asignado_a: {id: N, login: "L"}` con N y L de `GET /user` (oraculo del `Arnes`), fila `start` con `decidido_por` `agente` y autor del commit de punta `<slug>[bot]` (`GET /commits/{sha}`).
4. **GitLab (`plataforma_gitlab_e2e.rs`)**: igual con `agente_servicio(&Arnes) -> (Secreto, AutorGit)` (sale de `persona_aprueba_mr_del_agente` y `review_abre_el_mr_del_agente_contra_develop`); autor esperado, el login de la cuenta de servicio. Test `equipo_real_contra_gitlab`.
5. Cabeceras de los dos ficheros con variables y orden de lanzamiento; `## Resultado` con el limite de F2-13.

Carrera real: el hook `pre-push` corre tras leer las referencias del remoto y antes de enviar el pack; los tres procesos, soltados por la barrera, preparan su commit sobre la misma punta y esperan 2 s dentro del hook; el primero gana y el remoto rechaza a los otros por valor viejo. Sin carrera en el registro, el test falla. En `src` no hay `core.hooksPath` ni `--no-verify`.

Identidad: agente por dos vias, `decidido_por: agente` (sin terminal es `Quien::Agente`, `identidad.rs:281-322`) y autoria del commit de estado (`GIT_AUTHOR_*` de `entorno_git`, `entorno_git.rs:77-102`); persona en `asignado_a` (`Quien::asignado`, `identidad.rs:89`).

## Reutilizacion (Regla 4D)

- **Tal cual**: `comun::a_la_vez`, `comun::correr`/`lanzar` (ya quitan `TC2_TOKEN_*`), `comun::valor`, `Fixture::nueva` via `agente_git`, `agente_git::Clon`, `entorno_git`, `AutorGit::bot_github`, `CredencialesApp::desde_fichero(..).obtener(Rol::Agente)`, `tc2::identidad::orden`, `tc2::estado::RAMA`, `arnes_e2e::{Cliente, sufijo, ver}`, `Arnes`/`Limpieza` de cada binario. Variables existentes: `TC2_E2E_REPO`, `TC2_E2E_TOKEN`, `TC2_E2E_APP_ID`, `TC2_E2E_APP_CLAVE`; `TC2_E2E_GITLAB_PROYECTO`, `TC2_E2E_GITLAB_TOKEN`, `TC2_E2E_GITLAB_TOKEN_AGENTE`. Ninguna nueva.
- **Se extiende o unifica**: `preparar_rama` en `clonar` + commit; preparacion del agente (dos copias por binario) en `agente_app`/`agente_servicio`; el bucle de relanzar `agotada` de `equipo.rs::fase_altas` a `comun` (p. ej. `hasta_no_agotada`), sin cambiar aserciones de `equipo.rs`.
- **Nuevo**: `agente_git/equipo.rs` (`Fixture::equipo` es bare local con «ssh» falso; aqui HTTPS real; no va en `comun` porque se compila en todos los binarios, motivo de `arnes_e2e`, TASK-139). El hook con registro es el equivalente real de `entorno_ssh_con_registro`.
- **Duplicacion declarada**: las aserciones de «tres IDs distintos y carrera observada» repiten la idea de `equipo.rs::fase_altas`; alli los IDs son exactos y hay aviso de duplicado, aqui no; parametrizar 066b seria Desviacion.

## Lo que el rol no cubrio

- C1: casos limite del remoto real (rate limit, consistencia tras borrar la rama, mensajes de rechazo distintos): rol de riesgos, no lanzado.
- C2: si «el agente figura como agente» es `decidido_por`, la autoria `[bot]` o ambas (el plan exige ambas). En GitLab el agente es la cuenta de servicio.
- C3: documental, lo verifica la revision.
- Cobertura (rol de testing) y reglas de negocio de `start` con identidad real (rol de dominio): no lanzados.

## Riesgos aceptados y que los contiene

- El remoto no deja ver la carrera: hook de 2 s y asercion de carrera observada (rojo si no la hay).
- `es_contencion` no reconoce el rechazo real: este test lo destapa; fallo real de produccion (`git/remoto.rs:282-286`); decision de persona abajo. No se rebaja la asercion.
- Escrituras irreversibles en repos de pruebas (rama de estado, quiza `personas.yml` en `develop`): aceptado por Carlos en la tarea padre; solo repos de pruebas.
- Borrar `taskcodetwo/tareas` al arrancar: ningun otro E2E escribe en esa rama; se deja el estado al terminar para inspeccionarlo.
- Una sola persona real para los tres clones: F2-13 con tres usuarios reales no queda probado; se declara en `## Resultado` (limite aceptado por Carlos); la logica de tres personas la cubre `equipo.rs`.
- Sin gasto extra: solo cuentas existentes.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):

- **C1** (2 tests, uno por plataforma, ambos **pesados**: red y escritura real; `--ignored --nocapture --test-threads=1`): `plataforma_e2e::equipo_real_contra_github`, `plataforma_gitlab_e2e::equipo_real_contra_gitlab`. Mutaciones: la transaccion no reejecuta tras `NoFastForward`; `es_contencion` siempre `false`; quitar el hook (protege al test).
- **C2** (los mismos dos tests, segunda fase): `asignado_a` con id y login de `GET /user`, `decidido_por` `agente`, autor del commit de estado. Mutaciones: `Quien::asignado` sin id o fijo; `quien_ejecuta` da `Persona` sin terminal; perder `GIT_AUTHOR_*` del agente.
- **C3**: sin test; revision del `## Resultado`.

Local: suite no `#[ignore]` en verde y clippy `--all-targets -D warnings` limpio (cubre las refactorizaciones). Antes de cerrar, con red, los E2E existentes refactorizados (`persona_aprueba_*`, `review_abre_*`) en las dos plataformas.

## Lo que necesita decision de una persona

1. Limpieza al arrancar: borrar `taskcodetwo/tareas` y sembrar en serie (recomendado) o acumular estado.
2. `personas.yml` en `develop`: el test lo asegura por la API solo si falta (recomendado) o se prepara a mano y el test solo lo exige.
3. Si `es_contencion` no reconoce el rechazo real: corregirlo aqui o tarea aparte con el E2E en rojo declarado.
4. «El agente figura como agente»: confirmar que bastan `decidido_por: agente` y autoria `[bot]` del commit de estado.

Suposiciones por confirmar al implementar: permisos de la App 5832411 (`contents: write` fuera de `develop`/`main`) y de la cuenta de servicio GitLab sobre `taskcodetwo/tareas`; que `commit-tree` respeta `GIT_AUTHOR_*` (`git/estado.rs`, `git/puerto.rs`); que `new`/`start` sin terminal no piden `TC2_TOKEN_*` ni API y `start` no empuja la rama de la tarea; que el git de Windows ejecuta `pre-push` con su `sh`.

Decisiones de Carlos (2026-12-13, fase de diseno):
1. Limpieza: **borrar y asegurar**: se borra `taskcodetwo/tareas`, se siembra una tarea en serie y `personas.yml` se escribe en `develop` por la API solo si falta.
2. Si `es_contencion` no reconoce el rechazo real: **se corrige aqui**, con su test (como RR-12 en la 066b).
3. «El agente figura como agente»: **las dos senales** (`decidido_por: agente` y autoria del bot en el commit de estado) en las dos plataformas.
4. Duracion: **trocear en dos** (abajo).

## Troceo

### Parte a: recorrido comun y GitHub real

Refactor de `agente_git` (`clonar`, `Clon::entorno`), `agente_git/equipo.rs` (hook `pre-push` con registro, `identificar`, altas a la vez, `publicado`), bucle de `agotada` a `comun`, `agente_app` en `plataforma_e2e.rs` y el test `equipo_real_contra_github`.

Duracion estimada: 80 min (4 ficheros de tests; 1 capa; 2 criterios; 1 ejecucion real con red)

- [ ] `cargo test -p tc2 --test plataforma_e2e -- --ignored equipo_real_contra_github`: tres `new` simultaneos a la rama de estado de GitHub acaban con 3 IDs distintos publicados y la carrera observada (registro del hook con mas de 3 pushes y algun reintento)
- [ ] Identidad real en GitHub: el `asignado_a` publicado tras `start` lleva el id y login de `GET /user` del token de persona; la fila `start` dice `decidido_por` `agente` y el commit de estado es del bot de la App 5832411
- [ ] Los E2E refactorizados de GitHub (`persona_aprueba_pr_del_agente`, `review_abre_el_pr_del_agente_contra_develop`) siguen en verde con red, y la suite local sin `--ignored` en verde

### Parte b: GitLab real y limite declarado

`agente_servicio` en `plataforma_gitlab_e2e.rs` y el test `equipo_real_contra_gitlab` sobre el mismo recorrido; `## Resultado` con el limite de F2-13.

Duracion estimada: 50 min (1 fichero de tests; 1 capa; 3 criterios; 1 ejecucion real con red)

- [ ] `cargo test -p tc2 --test plataforma_gitlab_e2e -- --ignored equipo_real_contra_gitlab`: tres `new` simultaneos a la rama de estado de GitLab acaban con 3 IDs distintos publicados y la carrera observada
- [ ] Identidad real en GitLab: `asignado_a` con el id y login de la persona del token; `decidido_por` `agente` y el commit de estado de la cuenta de servicio
- [ ] El `## Resultado` declara que F2-13 con tres usuarios reales de plataforma no queda probado (limite aceptado por Carlos)
