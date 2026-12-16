# Informe de revision — TASK-190 (ronda 3)

- Commit revisado: 75f01e840f196dca8e3ea77c2baa5c0de977d6ff
- Revisor: rust-wasm-reviewer
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/confianza/mod.rs:226 | plan |
| IMP-2 | IMPORTANTE | aceptado | crates/tc2/src/confianza/cierre.rs:132 | plan |
| IMP-3 | IMPORTANTE | corregido | crates/tc2/src/confianza/cierre.rs:145 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Ningun hallazgo nuevo de CRITICO ni IMPORTANTE. IMP-2 se mantiene `aceptado` por decision de la
persona (limite documentado en la adenda TASK-190 de `docs/adr/F1-8-seguridad-modelo-de-amenazas.md`);
esta ronda solo comprueba que la documentacion lo dice.

### IMP-1 (corregido): `.\chequeo README.md` sigue en `sin-ejecutable`

Reproducido sobre el binario compilado del commit 75f01e84 (`target/debug/tc2.exe`) en un repo
de prueba con `chequeo.bat`, `README.md` versionados y `comando: '.\chequeo README.md'`,
`confianza_incluye: []`: `tc2 confiar verificacion.comando` sale 3 con `motivo=sin-ejecutable`
y no guarda nada. El mensaje nuevo describe la condicion con precision.

### IMP-2 (aceptado): `python -m chequeo tools\otro.bat` confía sin `chequeo.py`

Reproducido con `tools/otro.bat` y `chequeo.py` versionados, `chequeo.py` sin nombrar:
`tc2 confiar` sale 0 con `ficheros=1` (solo `otro.bat`). Es el limite que la adenda de F1-8 y
`docs/ci/verificacion-reutilizable.md` (lineas 588-596) documentan con ese mismo ejemplo: el
texto coincide con el comportamiento observado. Aceptado por decision de la persona; no se
reabre.

### IMP-3 (corregido): `ruby tasks/build.rb` y `java -jar tools/x.jar` se rechazaban

Reproducido con `tasks/build.rb` y `tools/x.jar` versionados y sin `confianza_incluye`:
ahora `tc2 confiar` sale 0 en ambos casos (`ficheros=1`, `hasheados=7` y `hasheados=4`).
La causa del rechazo ya no existe: `nombra_ejecutable` trata como ejecutable todo fichero
versionado que no este en `DATOS`, y `calcular` incluye en el cierre todo fichero versionado
que la orden nombra (no solo los de `SCRIPT`), de modo que el `.rb` o el `.jar` entran en lo
confiado. Comprobado tambien que el cambio posterior se detecta: tras modificar
`tasks/build.rb` o `tools/x.jar` y commitear, `tc2 verificar --perfil rapida` sale 3 con
`confianza=cambiado` y no ejecuta la orden. Con `.\chequeo README.md` tras el mismo ciclo,
`confianza=nunca`.

### Nuevo fallo buscado en el diff de la correccion (lista DATOS): sin hallazgos

Se busco un fallo que la lista `DATOS` abra. Resultado: ninguno nuevo.

- `DATOS` solo cambia la compuerta de `nombra_ejecutable` (si hace falta
  `confianza_incluye`). No cambia lo que se cubre: `calcular` incluye todo fichero versionado
  nombrado por la orden, sea cual sea su extension, asi que un fichero con extension de datos
  que la orden si nombra entra en el cierre igualmente.
- Para que una orden pase sin `confianza_incluye` hace falta que nombre al menos un fichero no
  de datos. Si la orden nombra solo datos, se rechaza (fallo cerrado). Por tanto un fichero de
  datos ejecutado solo sale por el mismo limite que IMP-2 (nombrar otro fichero y ejecutar un
  tercero sin nombrarlo), que ya esta aceptado y documentado.
- Los nombres que cruzan `DATOS` y son ejecutables en la practica (`.xml` de ant o de maven,
  `.yml` de CI, `.txt` que se pasa a `sh`) quedan en el mismo caso: solo se confian si la orden
  nombra ademas un fichero no de datos, y entonces entran en el cierre.
- Caso de fallo cerrado para una orden legitima (no de seguridad, MENOR, sin fila en la tabla):
  `ant -f build.xml` con `build.xml` versionado sale 3 con `motivo=sin-ejecutable`. Se rechaza
  con un mensaje que pide declarar `confianza_incluye`, que es una salida razonable. No
  bloquea la tarea.

## Alcance

- Ficheros del diff desde la ronda 2 (`a02a5026..75f01e84`) que casan con los patrones de la
  skill: `crates/tc2/src/confianza/cierre.rs` y `crates/tc2/src/confianza/mod.rs` (Rust),
  `crates/tc2/src/i18n/catalogo/verificacion.rs` (solo texto del mensaje, sin logica).
  `crates/tc2/tests/verificar.rs` es Rust y tambien casa, pero su diff lo cubre la verificacion
  acotada de los tests.
- Limite JS-WASM: **no aplica**. El diff no cambia ninguna firma `#[wasm_bindgen]` ni tipo que
  cruce el limite; `tc2` es un binario CLI nativo. No hace falta leer llamador TypeScript ni
  `.d.ts`.
- Cargo.lock: sin cambios en el diff de la ronda.

## Reproduccion

- Clon: `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-190-r3-rust`, checkout en modo
  detached del commit 75f01e84 (el repo original no se toco: sin checkout ni push). El clon
  se borro al terminar; no tenia commits propios ni cambios sin commitear.
- Build: `cargo build -p tc2 --locked` en verde (`tc2.exe` de 22.7M, `CARGO_TARGET_DIR` dentro
  del clon). Build para `wasm32` no aplica: el crate es CLI nativo.
- `cargo fmt --check` y `cargo clippy`: no se ejecutaron (la peticion limita la verificacion a
  la suite acotada).
- Suite, la pedida por la peticion (`cargo test -p tc2 --locked --test verificar --test seguridad`),
  en verde:
  - seguridad: 6 ok.
  - verificar: 20 ok, 1 ignorado (`presupuesto_de_un_segundo_con_un_cierre_como_el_de_toolsaweb`,
    pesado, solo a mano con `--release`).
- Sondas con el binario compilado (repos de prueba en `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-190-r3-sondas`,
  borrados al terminar; `HOME`, `APPDATA` y `GIT_CONFIG_GLOBAL` apuntando a esa carpeta):
  - `.\chequeo README.md`: `sin-ejecutable`, exit 3 (IMP-1).
  - `python -m chequeo tools\otro.bat`: confiado, exit 0, `ficheros=1` (IMP-2, aceptado).
  - `ruby tasks\build.rb`: confiado, exit 0, `ficheros=1` (IMP-3).
  - `java -jar tools\x.jar`: confiado, exit 0, `ficheros=1` (IMP-3).
  - `ant -f build.xml` con `build.xml` versionado: `sin-ejecutable`, exit 3 (fallo cerrado MENOR).
  - Tras cambiar `tasks/build.rb` o `tools/x.jar` y commitear: `verificar` da
    `confianza=cambiado`, exit 3, sin ejecutar.

## Regla 4D

- Duplicacion: cumple. El candidato `extension` de `cierre.rs:153` no duplica la
  `extension` de `crates/distribucion/src/lib.rs:157`: esa devuelve `.exe` o cadena vacia segun
  la plataforma, no la extension de una ruta. En `cierre.rs` la funcion nueva sustituye la
  logica que antes tenia `es_script` y la comparte con `es_datos`.
- Desviacion: cumple (sin cambios de firma publica; `nombra_ejecutable` y `calcular` no cambian
  de contrato).
- Diluvio: cumple (`DATOS`, `es_datos`, `extension` y `es_script` son funciones y una lista
  de pocas lineas).
- Disfraz: cumple para la suite acotada. Los tests nuevos ejercen el rechazo y el caso
  legitimo de IMP-1 y de la confianza antigua; no cubren los casos `ruby` y `.jar` de IMP-3
  (verificados solo con las sondas de esta ronda, no con un test). Es una nota, no un
  hallazgo: no abre ronda.

## Revisado sin hallazgos

- Lista `DATOS` como fallo nuevo: ver la seccion de hallazgos; ningun fallo nuevo.
- Entrada de `confiar` con cierre vacio tras la correccion: `cambiado` como antes (no se
  reejecuto la prueba de la confianza antigua fuera de la suite acotada, que ya la cubre y
  esta en verde).
- Mensaje `CIERRE_VACIO` en es y en: coincide con el comportamiento (`solo datos como .md o
  .json, o nada`).

## Notas (no son hallazgos de tabla)

- La documentacion de la adenda y de `verificacion-reutilizable.md` dice «solo datos como `.md`
  o `.json`»: la lista real es mas larga (`.txt`, `.yml`, `.toml`, `.lock`, imagenes...). Es una
  simplificacion del mensaje, no un error de comportamiento.
- `ant -f build.xml` se rechaza (fallo cerrado). Si se quiere aceptar, es una tarea aparte:
  cambiar `DATOS` o el valor por defecto de `confianza_incluye`.

## Lecturas fuera del contexto permitido

- `tareas/03-en-revision/TASK-190/revision/informe-revision-2-rust-wasm-reviewer.md`: para
  saber que se pidio verificar en IMP-1, IMP-2 e IMP-3 y cual es su estado anterior.
- `crates/tc2/tests/comun/verificacion.rs` y `crates/tc2/tests/comun/mod.rs`: solo la forma del
  `.taskcode/config.yml` de prueba y las variables de entorno de la fixture, para preparar las
  sondas con el binario.
- `crates/distribucion/src/lib.rs` (lineas 150-170): para comprobar el candidato 4D de
  duplicacion.
- `docs/adr/F1-8-seguridad-modelo-de-amenazas.md` y `docs/ci/verificacion-reutilizable.md`:
  solo los fragmentos del diff de la ronda, para confirmar la documentacion de IMP-2.
- `C:\Users\nullcad2025\.claude\plugins\cache\taskcode-marketplace\taskcode-plugin\0.23.0\skills\task-workflow\revision.md`:
  criterios de la revision (rondas, veredicto y Regla 4D).
