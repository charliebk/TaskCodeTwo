# Informe de revision — TASK-160 (ronda 1)

- Commit revisado: 9099afd91091c46e71927364ce31d10bd439535a
- Revisor: rust-wasm-reviewer
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/tests/tablero.rs:37 | implementacion |
| MEN-1 | MENOR | aceptado | crates/tc2/tests/recursos.rs:371 | plan |
| MEN-2 | MENOR | aceptado | crates/tc2/tests/tablero.rs:537 | plan |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

### IMPORTANTE-1 (IMP-1) — Duplicacion: el lanzador comun deja dos copias nuevas de la conversion del entorno y once de `partes(&lanzar(..))`
- Donde: crates/tc2/tests/tablero.rs:37 y crates/tc2/tests/doctor.rs:140 (copia de crates/tc2/tests/comun/remoto.rs:79)
- Que pasa: al pasar los lanzadores locales a `comun::partes(&comun::lanzar(..))` (4D-42), `tablero.rs:37` y `doctor.rs:140` escriben la misma expresion `e.extend(env.iter().map(|(k, v)| ((*k).into(), (*v).into())))` para convertir `&[(&str, &str)]` en entorno. Es la tercera copia: ya existia en `comun/remoto.rs:79` (`git_ssh_con`). Ademas, el par `partes(&lanzar(dir, <entorno>, args))` queda como cuerpo de once funciones locales: `doctor.rs:141`, `estimacion.rs:197` (identica a `progreso.rs:21`), `frescura.rs:38`, `progreso.rs:21` y `:523`, `recursos.rs:143`, `roadmap.rs:23`, `siguiente.rs:24` y `:125`, `tablero.rs:38`. 4D-42 pedia justo un lanzador comun «con partes de Output»; `partes` solo da la mitad, y quien quiere (codigo, stdout, stderr) sigue escribiendo el envoltorio y, si lleva variables de mas, la conversion.
- Reproduccion: `git grep -n "(\*k).into()" -- crates/tc2/tests` da `comun/remoto.rs:79`, `doctor.rs:140`, `tablero.rs:37`. `git grep -n "comun::partes(&comun::lanzar" -- crates/tc2/tests` da las once lineas de arriba. En `origin/develop` (antes del diff) `tablero.rs` y `doctor.rs` no tenian la conversion: la introduce esta tarea.
- Impacto: la proxima variable de entorno o el proximo cambio del contrato del lanzador (p. ej. otra variable base) hay que tocarlo en tres sitios la conversion y en once el envoltorio; es el mismo defecto que 4D-42 describia, reducido pero no resuelto.
- Sugerencia: un ayudante en `comun` (p. ej. `comun::correr(dir, entorno, args) -> (Option<i32>, String, String)`, y una forma de anadir `&[(&str, &str)]` a un entorno, que `git_ssh_con` tambien use). `tablero.rs:37`, `doctor.rs:140` y `remoto.rs:79` pasan a usarla y los envoltorios de una linea se reducen a `comun::correr(dir, f.entorno_ssh(), args)`. Un test en `soporte.rs` con su mutante.

### MENOR-1 (MEN-1) — La huella de `recursos` pierde la fecha de modificacion: reescribir un fichero con el mismo contenido ya no la pone en rojo
- Donde: crates/tc2/tests/recursos.rs:371
- Que pasa: `huella_carpeta` incluia `m.modified()` de cada fichero; `comun::instantanea(dir, &[".git"])` solo mira longitud y sha256. `no_escribe_nada` ya no detecta que `doctor --recursos` reescriba un fichero con bytes identicos. Es la decision 2 del plan (se acepto por ser el criterio de los 55 usos de `instantanea`), no un error de implementacion; se documenta porque es una perdida de deteccion real.
- Reproduccion: en el clon de revision se inserto en `no_escribe_nada`, tras cada `tc2(..)`, una reescritura del primer fichero de `claude` con sus mismos bytes tras `sleep(1100 ms)` (cambia la mtime, no el contenido). `cargo test -p tc2 --test recursos no_escribe_nada` sigue en verde (`1 passed`). Con `huella_carpeta` de `develop` el cambio de mtime la habria puesto en rojo (el codigo borrado lo leia).
- Impacto: un `doctor` que tocara ficheros sin cambiarlos (escrituras redundantes, bloqueos) pasaria. Bajo: el criterio no observable es el mismo del resto de tests «no escribe nada».
- Sugerencia: aceptarlo con ese motivo (decision 2 del plan, anotada en el `## Resultado`), o dar a `instantanea` un parametro opcional de mtime si se quiere conservar en este caso. Propongo aceptarlo.

### MENOR-2 (MEN-2) — Quedan constructores de tarea con la misma base que `tarea_con` que este no puede cubrir
- Donde: crates/tc2/tests/tablero.rs:537
- Que pasa: el closure `md` de `c9_c10_inactivas_y_ya_no_tuyas` hace `Tarea::nueva(id, "Titulo de {id}", "2026-01-01")` y pone estado, rama y asignado: la misma base que `tarea_con` (que el mismo fichero ya usa en `tarea()`, linea 44), pero con cuerpo propio (`Cuerpo::leer(vieja)`), que `tarea_con` no admite porque devuelve el texto ya escrito. Lo mismo, con menos parecido, en `roadmap.rs:385`.
- Reproduccion: `git grep -n "Tarea::nueva(" -- crates/tc2/tests`: `tablero.rs:537` y `roadmap.rs:385` siguen; la lista de 4D-45 citaba `tablero.rs:49-58`, que si esta corregido.
- Impacto: la regla de la base (titulo, fecha) sigue en dos sitios del mismo fichero; el riesgo es bajo (no hay una regla que se pueda olvidar, como la de la descartada).
- Sugerencia: aceptarlo (cuerpo propio), o hacer que `tarea_con` pase tambien un cuerpo al `ajustar`/aceptar `Option<&str>`.

## Regla 4D

- Duplicacion: IMP-1, MEN-2
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: MEN-1

## Alcance

Ficheros del diff que casan con los patrones (todos `**/*.rs`): `crates/tc2/src/lib.rs`, `crates/tc2/src/proceso.rs`, `crates/tc2/tests/comun/{lanzador,mod,remoto,tareas}.rs` y los 25 ficheros de `crates/tc2/tests/` de la peticion.

Limite JS-WASM: sin cambios. El unico cambio de produccion es la visibilidad de `proceso` (`mod` a `pub mod`) y de `esperar_con_plazo` (`pub(crate)` a `pub`); ningun `#[wasm_bindgen]`, ningun tipo que cruce el limite. `git diff origin/develop..HEAD --stat -- crates ':!crates/tc2/tests'` da solo esos dos ficheros, 2+/5-. `proceso.rs` sigue con una sola otra funcion (`grupo_propio`, `pub(crate)`), asi que la unica API nueva es `esperar_con_plazo`; el resto de sus usos en `src/` (`actualizar_cli.rs:579`, `verificacion/ejecutar.rs:373`) no cambia. El cambio de visibilidad sigue la decision 3 del plan.

## Reproduccion

- Clon de `fix/task-160-regla-4d-tests-comun-lanzadores-y-fotos` en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-160-r1\clon` (HEAD 2fd156c; difiere de 9099afd solo en el commit de la peticion, `git diff 9099afd HEAD -- crates` vacio), `CARGO_TARGET_DIR` en `...\task-160-r1\target`. (Un primer `git clone` salio por error dentro del repo original, en `clon/`, antes de haber fijado la ruta: se borro al instante, sin nada que conservar, y el repo original no tiene mas cambios que este informe.)
- `cargo fmt --all -- --check`: limpio. `cargo clippy -p tc2 --all-targets -- -D warnings`: sin avisos.
- Suite: `cargo test --workspace --no-fail-fast`, una vez: 51 binarios, **906 en verde, 0 fallos, 13 ignorados**; coincide con el recuento del `## Resultado`. No se construyo para `wasm32` (el diff solo toca tests y una visibilidad; el crate es nativo).
- Mutantes propios (sobre ayudantes nuevos y la conversion de 4D-49), con el fichero de test concreto:
  - M1 `Fixture::worktrees_con` recorre solo el primer worktree (`wts.lines().take(1)`): ROJO en `worktrees_con_lanza_las_ordenes_en_cada_worktree` (soporte.rs:229). Restaurado.
  - M2 `comun::partes` devuelve stdout como stderr: ROJO en `partes_da_codigo_stdout_y_stderr_en_su_sitio` (soporte.rs:148). Restaurado.
  - M3 `comun::tareas::bloque_estimacion` corta 11 caracteres mas alla (se come `tokens_diseno:`): ROJO en `c4_new_import_y_estimar_rellenan_sin_tocar_las_terminadas` (estimacion.rs:331); el ayudante no tiene test propio (plan) y esto confirma que lo cubren sus usos. Restaurado.
  - M4 `proceso::esperar_con_plazo` devuelve `Ok(None)` aunque el hijo haya terminado: ROJO en `r1_01_status_seguir_termina_al_cerrarse_stdout_con_la_linea_fija` («sigue vivo 10s», progreso.rs:442): la sustitucion del bucle conserva la fuerza del test. Restaurado.
  - M5 (MEN-1): reescritura con los mismos bytes en `recursos::no_escribe_nada`: sigue VERDE (ver MENOR-1). Restaurado.
- Clon restaurado tras cada mutante (`git status` limpio).

## Revisado sin hallazgos

- 4D-49: el bucle de `progreso.rs` pasa a `tc2::proceso::esperar_con_plazo`; la nueva semantica (mata el arbol si vence el plazo) es la esperada, `Hijo` y su `Drop` se conservan. `try_wait` ya no aparece en `tests/`.
- 4D-44: `comun::es_hora` delega en `segundos_de`; no queda otra copia (`b'T'` solo en `src/estimacion/real.rs`). El test rechaza la fecha `2026-02-30`, una hora con texto de mas y la cadena vacia. `tablero.rs::sin_hora` conserva el avance por caracter (`len_utf8`).
- 4D-45/46: `tarea_con` aplica `ajustar` antes de escribir (el test con la rama lo prueba); `bloque_estimacion` y `leer2` sin copias restantes (`Documento::Formato2(` en `estimacion.rs:71` lee solo el cuerpo, otra cosa).
- 4D-47: `refs` y `worktrees_con` con test y mutante; `huella` y las fotos de `doctor`, `init`, `tablero`, `frescura`, `recursos` y `convivencia_016` ya usan `comun`. Los `for-each-ref` que quedan en `tests/` son de otro formato o de otros patrones (los que el plan deja). `convivencia_016` pasa a `instantanea`, que ademas lista las carpetas: mas fuerte, no mas debil.
- 4D-48: `plan_approve_review_usan_la_seleccion` usa `Fixture::preparar`; `subir_a_develop` con test y mutante. Los `push` a `develop` que quedan (`estimacion.rs:638`, `soporte.rs:375`, `comun/mod.rs:109` y `:122`) son los que el resumen explica; los demas push de `tests/` van a otras ramas o al bare por ruta.
- 4D-50: `iso_formatea_como_github` fuera; lo cubre `fecha::tests::instante_en_utc`.
- `tarea.rs` gana `mod comun;` y compila `comun` entero: el 906 frente al 905 es una copia mas de `comun::http_mock::tras_una_respuesta_completa_el_mock_no_manda_fin`, riesgo aceptado del plan; sin avisos de clippy.
- Orden de las variables en los lanzadores locales: `recursos::tc2_con_path` pone `PATH` despues de `f.entorno()` (antes iba antes); `f.entorno()` no lleva `PATH`, asi que no cambia nada.
- Panics: los `expect` nuevos de `comun` (`bloque_estimacion`, `leer2`) son de tests y dicen que falta; no hay `unsafe`, ni `f64`, ni WASM.

## Lecturas fuera del contexto permitido

- crates/tc2/src/estimacion/real.rs: `segundos_de`, para juzgar que `comun::es_hora` es mas estricta y que no queda otra copia de la forma.
- crates/tc2/tests/comun/instantanea.rs: para comprobar que `instantanea` no mira la mtime (MENOR-1) y que lista las carpetas.
- crates/tc2/src/actualizar_cli.rs y crates/tc2/src/verificacion/ejecutar.rs (solo las lineas de `esperar_con_plazo`): para ver los demas usos de la funcion que pasa a `pub`.
- crates/tc2/tests/git_push.rs, inyeccion.rs, siguiente.rs, estado_casos.rs, desinstalar.rs y roadmap.rs (solo con `git grep`): para buscar los usos fuera del diff de las copias de `subir_a_develop`, `refs` y `Tarea::nueva`.

## Respuesta a la ronda 1 (orquestador)

- IMP-1 corregido en ccafeb2: ayudante comun para anadir pares a un entorno (usado por git_ssh_con, tablero y doctor) y `comun::correr`, con test y mutante en soporte.rs; los envoltorios locales se reducen o desaparecen.
- MEN-1 aceptado: decision 2 del plan (instantanea sin mtime, criterio de los 55 usos de «no escribe nada»).
- MEN-2 aceptado: esos constructores llevan cuerpo propio, que `tarea_con` no admite; no hay regla de negocio duplicada.
