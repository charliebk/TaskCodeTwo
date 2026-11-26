# Informe de revision — TASK-154 (ronda 1)

- Commit revisado: 61390fa908859fac9bfb740a315595f45d59fc16
- Revisor: rust-wasm-reviewer
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/confianza/mod.rs:328 | implementacion |
| MEN-1 | MENOR | corregido | docs/adr/F1-6-identidades-agente-revisor-persona.md:837 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

### IMPORTANTE-1 — 4D-12 incompleto: quedan dos cierres que renombran el comando de un `Informe` a mano
- Donde: crates/tc2/src/confianza/mod.rs:328 y crates/tc2/src/verificacion/ejecutar.rs:211
- Que pasa: los dos sitios hacen `crate::config::del_arbol(&repo.raiz).map_err(|mut i| { i.comando = NOMBRE.to_owned(); i })?`, que es exactamente el cierre que `Informe::renombrado` sustituye en el resto del codigo (mismo efecto, otra forma de escribirlo: asignacion en vez de `clone_into`). El criterio 4D-12 pide quitar la duplicacion de ese cierre y la Regla 4D pide buscar todos los usos. La propia tarea los encontro (su autorrevision cita `.comando = ` entre los usos buscados y el `## Resultado` los anota como «candidatos a `Informe::renombrado` en otra ola») y los dejo. Tras el cambio, `Informe::renombrado` existe y esos dos son una duplicacion real del mismo comportamiento con la nueva API disponible.
- Reproduccion: en el clon de la rama, `git grep -n "\.comando = " -- crates/tc2/src` da `confianza/mod.rs:328` y `verificacion/ejecutar.rs:211` (los demas resultados son campos y parametros). Lectura de ambos: el cuerpo del cierre es solo la asignacion del comando seguida de `i`. Comprobado que `Informe::renombrado(self, &str) -> Self` (contrato.rs:139) los sustituye sin cambiar tipos: `.map_err(|i| i.renombrado(NOMBRE))`.
- Impacto: la ola 4 se cierra con 4D-12 resuelto «salvo dos» y el patron sigue vivo en dos modulos mas; el siguiente que copie el cierre lo hara con la forma antigua. Duplicacion real = IMPORTANTE como minimo (Regla 4D). No cambia comportamiento.
- Sugerencia: convertir los dos a `.map_err(|i| i.renombrado(NOMBRE))?` en esta tarea (dos lineas) y volver a buscar con `git grep "comando = "` y `git grep "clone_into(&mut i.comando"`; si se prefiere dejarlos fuera por alcance, que sea una tarea con ID y no una nota en el `## Resultado`.

### MENOR-1 — Tres referencias a `Git::con_entorno_extra` (ya borrada) en un ADR
- Donde: docs/adr/F1-6-identidades-agente-revisor-persona.md:784, :837 y :928
- Que pasa: el ADR F1-6 sigue nombrando `Git::con_entorno_extra` como API vigente («`Git::con_entorno_extra` añade variables a las que ya haya», «`con_entorno_extra` consume el puerto y `Git` no es `Clone`»). Tras 4D-13 el metodo no existe; la tarea corrigio los enlaces de doc de `entorno_git.rs` pero no estas menciones.
- Reproduccion: `git grep -n con_entorno_extra` sobre el clon: fuera de `docs/auditoria-4d*.md` y `tareas/**` (historicos), solo salen estas tres lineas del ADR.
- Impacto: documentacion que apunta a un nombre inexistente; no afecta al codigo ni a la compilacion (no son enlaces rustdoc).
- Sugerencia: una nota de adenda en el ADR («renombrada `con_entorno` en TASK-154») o dejarlo como esta si se considera registro historico; en ese caso marcar `aceptado` con ese motivo.

## Alcance

Ficheros del diff que casan con los patrones (todos `*.rs`, 26 de 26): `config/mod.rs`, `contrato.rs`, `desinstalar/proyecto.rs`, `doctor/entorno.rs`, `estado/{frescura,montaje,transaccion}.rs`, `estimacion/mod.rs`, `git/{puerto,rama,remoto,worktree}.rs`, `identidad.rs`, `importar/mod.rs`, `init/inventario.rs`, `lib.rs`, `plan/mod.rs`, `plataforma/{conexion,entorno_git,gitlab,mod}.rs`, `roadmap/mod.rs`, `seleccion/orden.rs`, `siguiente.rs`, `tablero.rs`, `tests/identidades.rs`. Limite JS-WASM: el diff no toca ninguna firma `#[wasm_bindgen]` ni tipo que cruce el limite (es un crate de CLI nativo, sin wasm32); no aplica.

## Reproduccion

- Clon: `git clone --branch fix/task-154-regla-4d-capa-de-ordenes-de-git-y-estado` en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-154-r1\clon` (HEAD a233e75, solo anade la peticion sobre 61390fa; sin cambios de codigo), con `CARGO_TARGET_DIR` propio en esa carpeta. Repo original sin tocar salvo este informe.
- `cargo fmt --all --check`: limpio (exit 0). `cargo clippy -p tc2 --all-targets -- -D warnings`: sin avisos.
- Suite: `cargo test --workspace --no-fail-fast` una sola vez: **51 binarios de test, 882 ok, 0 fallidos, 13 ignorados**. Coincide con lo que anota la tarea.
- Mutantes propios (cada uno con su test o binario concreto, restaurado con `git checkout` despues; el clon queda limpio):
  1. `contrato.rs`: `Informe::renombrado` sin cambiar el comando (`let _ = op;`) → rojo `contrato::tests::renombrado_cambia_solo_el_comando`.
  2. `frescura.rs`: `Traida::repartir` entrega `FalloRemoto::SinRed` como `Repartida::Denegada` → rojo `estado::frescura::tests::repartir_resuelve_reescrita_bloqueada_y_local_y_deja_el_resto`.
  3. `transaccion.rs`: rechazo de `aplicar_en` como `f.informe(OP)` (pierde `operacion=`) → rojo `tests/estado_casos.rs::repo_sin_remoto_el_commit_local_es_la_transaccion` (`assertion left == right`), no los tests de `lib`.
  4. `puerto.rs`: `salida` con `code().unwrap_or(0)` en vez de `-1` → **sigue verde en Windows** (`ExitStatus::code()` nunca es `None` aqui; la rama `#[cfg(unix)]` con senal 9 del test no se compila). La tarea ya lo declara como divergencia; el CI tiene `ubuntu-latest` en la matriz (`.github/workflows/ci.yml`), donde la rama unix si corre. No lo abro como hallazgo; queda anotado.
  5. `transaccion.rs`: `Err(f) => Err(f.informe(OP))` cambiado por `Ok(Some(Intento::Hecho(f.informe(OP))))` → verde en `--lib transaccion` y en `--test estado_casos`. Es la rama `Fallo::Error` de `aplicar_en`; su comportamiento ya era asi antes (`Err(error(d))`) y el cambio no se distingue en la salida. No es un fallo del diff; solo indica que esa rama no tiene test que fije `Err` frente a `Ok`.

## Candidatos 4D comprobados

- `renombrado` (contrato.rs) ~ los tres `renombrado` locales: los tres locales estan borrados en la rama (`git grep "fn renombrado"` solo da el nuevo); `de_estimar` tambien. No hay duplicado. Pero ver IMP-1 (dos sitios con la forma `.comando = `).
- `repartir` (frescura.rs) ~ `repartir` de `git/guardar.rs` y `hallazgos/ronda.rs`: mismo nombre, otro concepto (no tocan `Traida`). Falso positivo. El reparto de `Traida` (`Reescrita`/`Bloqueada`/`Fallo`) esta solo en `Traida::repartir`: `git grep "Traida::"` fuera de frescura.rs solo da `lectura.rs` (`Bloqueada` para reintentar, y tests), que no es el reparto.
- `salida` (puerto.rs) ~ `salida` de `contrato.rs`, `doctor/*` y otras: nombres homonimos de otros conceptos, privados en su modulo. Falso positivo. `git grep "from_utf8_lossy(&salida"` y `status.code().unwrap_or(-1)` en `src/` dejan solo `puerto.rs:472` (la conversion de `SalidaCruda`, con stdout en bytes: otra forma, una linea; la tarea lo deja anotado), `verificacion/ejecutar.rs:377` (`Fin::Codigo`, otro tipo) y los ayudantes de `tests/` que leen la salida del binario `tc2`.
- `texto_de` (puerto.rs) ~ `texto_de` de `plataforma/personas.rs` y `tests/inyeccion.rs`: homonimo de otro concepto (la de personas formatea un `Usuario`). Falso positivo.
- `con_entorno` ~ `con_entorno_extra`: **el candidato no es real en la rama**: `con_entorno_extra` esta borrada (`git grep` solo la encuentra en docs, ver MEN-1), queda `con_entorno` con el cuerpo de las dos y sus llamadas (incluidas `derivado`, el test de acumulacion y `tests/identidades.rs`) ya la usan; compila y la suite pasa.

## Revisado sin hallazgos

- Equivalencia de `Fallo::sobre` con el codigo anterior: `Fallo::informe(c)` (`sobre(Informe::nuevo(c, Error))`) da lo mismo que antes en las dos ramas; en `aplicar_en` el rechazo conserva `operacion=` antes de `motivo=` (lo fija el test unitario y el de `estado_casos`) y el error pasa a `f.informe(OP)`, igual que el `error(d)` anterior.
- `Traida::repartir` y `Repartida`: las cinco salidas de `Traida` se reparten como antes en `transaccion::intento` y `montaje::paso` (`Bloqueada` y `Fallo Local` → `error_local`, `Reescrita` → `rama_reescrita`, `SinRed` → sin red propio, otro → denegada propia con `stderr` en la transaccion y `primera` en el montaje); sin `unwrap` ni `unreachable!`.
- `salida` y `texto_de`: los tres sitios que construian `SalidaGit` conservan codigo, stdout y stderr lossy y el `map_err` a `ErrorGit::Lanzar`; `lanzar_con_entrada` sigue con su propio `map_err` (devuelve `SalidaCruda`). Reordenar los campos de `SalidaCruda` no cambia nada.
- `estimacion::leer`: `de_estimar` ademas quitaba `operacion=`; ahora solo renombra. Comprobado que `estado::leer` (lectura) no pasa por `transaccion` y que `"operacion"` solo se pone en `transaccion::informe`, asi que no hay clave que quitar; en `rellenar` el `retain` queda en linea. Sin cambio de salida.
- Los ~35 cierres sustituidos por `renombrado(...)`: mecanicos, mismo `comando` final; `como_orden` conserva su comportamiento (renombra y luego filtra claves). `tablero.rs` mantiene el tipo `Informe` en los cierres.
- `unsafe`, f64, rendimiento y limite JS-WASM: el diff no los toca.

## Regla 4D

- Duplicacion: IMP-1
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple

## Lecturas fuera del contexto permitido

- crates/tc2/src/confianza/mod.rs (lineas 318-340): contexto del segundo uso de `.comando = ` encontrado con `git grep` (IMP-1).
- crates/tc2/src/verificacion/ejecutar.rs (lineas 200-220): idem.
- docs/adr/F1-6-identidades-agente-revisor-persona.md: solo las lineas que salen de `git grep con_entorno_extra` (MEN-1).
- .github/workflows/ci.yml: solo `git grep` de `runs-on`/matriz para saber si CI corre en Unix (mutante 4).
- crates/tc2/src/estado/lectura.rs y `git grep` de `"operacion"` en crates/tc2/src: para comprobar que `estado::leer` no lleva la clave `operacion=` (equivalencia de `de_estimar`).

## Veredicto recomendado

`cambios-solicitados`: IMP-1 es una duplicacion real (4D-12 incompleto, dos usos hallados y no unificados) y la Regla 4D la fija como IMPORTANTE. Corregido IMP-1 (dos lineas) y con MEN-1 anotado o aceptado, la rama queda aprobable.
