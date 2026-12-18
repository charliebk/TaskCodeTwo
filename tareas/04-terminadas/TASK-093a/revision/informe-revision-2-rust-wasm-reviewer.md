# Informe de revision — TASK-093a (ronda 2)

- Commit revisado: 484dfa9a4c4cd7b1176cf859727ebcfdd4675b29
- Revisor: rust-wasm-reviewer (agente general-purpose, verificacion acotada de la ronda 2)
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|

Sin hallazgos nuevos en esta ronda. Ningun CRITICO ni IMPORTANTE abierto. Los dos hallazgos de la ronda 1 (H1 IMPORTANTE, H2 MENOR) estan resueltos, con la verificacion de abajo.

## Verificacion de los hallazgos de la ronda 1

- H1 (IMPORTANTE, `crates/tc2/src/desinstalar/mod.rs:494`, despacho de `Efecto::FicheroSi` en `aplicar`): **corregido**. El test `fichero_si_cambiado_al_aplicar_es_error` (mod.rs, unitario) construye un plan con `FicheroSi`, cambia los bytes del fichero antes de aplicar y comprueba que el fichero sigue, que sale `Resultado::Error`, que el diagnostico es `FALLO_AL_APLICAR` y que la linea queda `pendiente motivo=error`. Repetida la mutacion (`Efecto::FicheroSi { ruta, hash: _ } => no_existe(std::fs::remove_file(ruta))`): `cargo test -p tc2 --lib -- desinstalar` pasa a `FAILED` (13 passed, 1 failed; falla `fichero_si_cambiado_al_aplicar_es_error`). Con la mutacion, `cargo test -p tc2 --test desinstalar` sigue en verde (28/28): la garantia la cubre solo el test unitario, no la integracion. Sin la mutacion, ambos en verde.
- H2 (MENOR, `crates/tc2/src/desinstalar/taskcode.rs:168-178`, motivo de `(None, _)`): **corregido**. El motivo `no-esta-en-el-legado` se da cuando el fichero no tiene copia local (`local.is_none()`) y `CAMBIADO` cuando la tiene. Mutacion `let motivo = CAMBIADO;`: `cambiado_tras_migrar_bloquea` pasa a `FAILED`. El test de integracion `versionado_distinto_del_legado_se_conserva` (tests/desinstalar.rs) fija `motivo=distinto-del-legado` para el caso de versionado, sin cambio de expectativa en los demas.

Ambas mutaciones se restauraron en el clon, que luego se borro.

## Verificacion de la correccion (el fallo que podia abrir)

Revisado el diff de la ronda (`b3cb5637..HEAD`):

- `desinstalar` se parte en `plan` + `con_plan(op, c, acciones)`. Mismo orden de llamadas, mismo `Hecho` de salida. El nuevo `con_plan` es el cuerpo que antes tenia `desinstalar`, movido, no copiado. Ninguna rama cambia.
- `aplicar` con `FicheroSi`: si el fichero no existe, `borrar_si` devuelve `Ok` (`no_existe`); si existe con otros bytes, `Err(CAMBIO_DESDE_EL_PLAN)`, que `aplicar_en_orden` convierte en `Resultado::Error` sin tocar el fichero. Sin panic ni `unwrap` nuevos.
- `taskcode::diagnostico`: el brazo `(_, Some(SIN_COPIA))` va despues del de `CAMBIADO` y solo lo alcanza ese motivo. Ningun motivo existente cambia de texto.
- `git_taskcode`: el brazo `(None, Some(Tipo::Regenerado))` no se ve afectado. Lo comprobe leyendo `migrar/informe.rs:432-451`: `ver.locales` solo contiene ficheros con `al_legado(ruta)` Some, y `cadena.lock` (fila 77, `R`) no tiene legado, asi que su `local` siempre es None y nunca llega con bytes cambiados. No es un hallazgo; queda como nota.
- Ningun fichero nuevo fuera de los tests y del diagnostico.

## Regla 4D

- Duplicacion: cumple. Los candidatos son falsos positivos: `desinstalar` (mod.rs:400) y `con_plan` (mod.rs:408) no duplican logica, el cuerpo solo se movio para poder inyectar un plan en el test (89 % por cuerpo). Los `con_plan` de `importar/mod.rs:436` y `lote/mod.rs:536` son homonimos de firma distinta (no comparten cuerpo).
- Desviacion: cumple. La separacion `plan`/`con_plan` es necesaria para el test de H1; no cambia el alcance de la tarea.
- Diluvio: cumple.
- Disfraz: cumple. Los tests nuevos fallan con la mutacion de cada correccion (H1 y H2), no son stubs.

## Reproduccion

- Clon: `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-093a-rust-r2`, rama `feature/task-093-f9-10-desinstalacion-limpia-de-taskcode`, HEAD `d31126c4`. El diff de codigo es el de `484dfa9a` (`d31126c4` solo anade la peticion de revision). `CARGO_TARGET_DIR` dentro del clon. Repo original no tocado.
- `cargo fmt --check`: limpio.
- `cargo build --locked -p tc2`: OK. Build para `wasm32`: no aplica (el crate `tc2` es CLI nativo; no se intento).
- `cargo clippy --locked -p tc2 --all-targets -- -D warnings`: limpio.
- `cargo test --locked -p tc2` (suite del crate tocado, una pasada): exit 0, todos los binarios en verde (40 bloques `test result`, 0 failed). No se ejecuto `--workspace` completo: el crate tocado es `tc2` y la puerta de la rama de ronda 1 uso el mismo alcance. La pasada tardo unos 40 minutos en Windows (tests que lanzan `git` y `tc2.exe`).
- Mutaciones, cada una en el clon y restaurada:
  - H1 (`FicheroSi` sin hash, como `Fichero`): rojo en `fichero_si_cambiado_al_aplicar_es_error`.
  - H2 (motivo siempre `CAMBIADO`): rojo en `cambiado_tras_migrar_bloquea`.
- No se ejecuto `--ignored`, `claude`, ni la desinstalacion sobre repos reales.

## Revisado sin hallazgos

- `desinstalar` / `con_plan` (split del plan): mismo comportamiento.
- `aplicar` / `borrar_si` / `no_existe` para `FicheroSi`: rutas NotFound, bytes iguales, bytes cambiados.
- `diagnostico` y motivos `cambiado-tras-migrar` / `no-esta-en-el-legado`.
- Tests nuevos de ronda 2 (`versionado_distinto_del_legado_se_conserva`, `fichero_si_cambiado_al_aplicar_es_error`): expectativas derivadas del comportamiento de la tarea (lista de acciones y linea final), no de la primera ejecucion.

## Notas fuera de hallazgos (no abren ronda)

- `informe-revision-2-code-quality-reviewer.md` aparece modificado en el repo original (`git status`): es de otro revisor en curso, no se ha tocado.
- Estado del repo original al cerrar: solo ese fichero modificado; este informe es el unico cambio de este revisor.

## Lecturas fuera del contexto permitido

- `C:\Users\nullcad2025\.claude\plugins\cache\taskcode-marketplace\taskcode-plugin\0.23.0\skills\task-workflow\revision.md`: guia comun de revision (lo pide la skill).
- `crates/tc2/src/migrar/informe.rs:420-455`: para confirmar que `ver.locales` solo incluye ficheros con legado (motivo: la rama `Regenerado` de `git_taskcode`).
- `crates/tc2/src/migrar/legado.rs` (filas 74-180, grep de `Regenerado`): para confirmar que `cadena.lock` es `R` sin legado.
- Grep en `crates/tc2/src` por `con_plan`, `fn aplicar_en_orden`, `fn rechazar` y por `cambiados|locales|regenerado`: para descartar duplicados de `con_plan` y localizar el uso de `locales`/`cambiados`.
- `tareas/03-en-revision/TASK-093a/revision/informe-revision-1-rust-wasm-reviewer.md`: lo pide la peticion.
