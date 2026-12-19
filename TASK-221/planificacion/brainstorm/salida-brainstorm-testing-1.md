## Comprobabilidad del enfoque
Sin enfoque previo. Los dos criterios se pueden demostrar desde fuera con el binario real: la línea de contrato de `tc2 confiar` y la de `tc2 verificar` (`confianza=`, código 3), más el JSON del almacén. El mecanismo ya existe y tiene pruebas (`crates/tc2/src/confianza/`); lo único nuevo es el dato de `.taskcode/config.yml`, así que hay que probar ese dato contra el repo real, no la lógica otra vez.

## Pruebas que hacen falta
- Línea base antes de cambiar nada: en el repo real, `tc2 confiar verificacion.comando` da `rechazada motivo=sin-ejecutable` con código 3 (`cierre.rs:135`, `mod.rs:256`) — binario real, almacén aislado — si no sale rojo antes, la evidencia del criterio 1 no demuestra nada.
- Criterio 1: después del cambio, `confiar ok` sin `globs-sin-ficheros`, y la entrada del almacén (`<datos>/taskcodetwo/confianza/<sha>.json`) incluye `xtask/src/main.rs`, `.cargo/config.toml` y `Cargo.lock` — clon local del repo real con `LOCALAPPDATA`/`XDG_CACHE_HOME` apuntando a `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-221` — mutación: quitar `Cargo.lock` o escribir mal `.cargo/**` en la config hace que falte esa ruta o que aparezca `globs-sin-ficheros`.
- Criterio 2: tras confiar, cambiar un fichero **versionado** de `xtask/` (`xtask/src/main.rs`) hace que `tc2 verificar --perfil rapida` dé `confianza=cambiado`, código 3 y el texto `tc2 confiar verificacion.comando`, sin ejecutar nada — mismo clon y almacén aislado — mutación clave: quitar `'xtask/**'` de la config; `confiar` sigue en ok y la prueba solo se pone roja porque da `confiado`. Sin esta mutación, el criterio 2 no está demostrado.
- Prueba automatizada de fijación (si el plan la quiere en CI): una prueba de integración que lee el `.taskcode/config.yml` real (`CARGO_MANIFEST_DIR/../..`) y comprueba que cada glob casa con al menos un fichero de `git ls-files` — mutación: renombrar el glob a `xtasks/**` la pone roja. Es lo único que evita que el dato se degrade en silencio, porque el aviso de `confiar` solo sale por stderr.

## Lo que se rompe de lo existente
- nada: ninguna prueba lee el `.taskcode/config.yml` del propio repo. `tests/config.rs:141` compara el esquema con el ADR, no la config real. P4 (`verificar.rs:82`) y `una_orden_sin_ficheros_no_se_confia_salvo_con_confianza_incluye` (`verificar.rs:885`) siguen valiendo como red del mecanismo genérico.

## No cubierto a propósito
- La rama de vuelta a `confiado` en el repo real: ejecutaría `cargo xtask verificar` completo, recursivo dentro de `cargo test`. Ya la cubre P4 de forma genérica.
- Cambios en `crates/**` (tests, `build.rs`) o en el `Cargo.toml` raíz: `cargo test --workspace` los ejecuta y la confianza sigue en `confiado`. Lo decide quien fije los globs.
- Un fichero nuevo sin versionar en `xtask/`: no entra en el cierre (solo cuenta `ls-files`). Es el límite de F1-8, ya documentado.

## Coste de mantenimiento
Cada vez que `xtask` empiece a depender de algo fuera de los globs, la lista se queda corta sin que nada avise, salvo la prueba de fijación, que solo detecta globs vacíos y no globs que faltan. Más rutas en los globs hacen que la persona tenga que volver a confiar más a menudo.

## Desacuerdos previstos
- Con riesgos — si hay que añadir `crates/**` y `Cargo.toml` — esto no se resuelve con pruebas; si se añaden, la mutación del criterio 2 hay que repetirla para cada glob.
- Con arquitectura — si hace falta un test de Rust nuevo — no hace falta repetir pruebas del mecanismo (Regla 4D). Lo nuevo es la evidencia empírica en el clon, más, como mucho, la prueba de fijación de la config.
- Con quien proponga comprobar el criterio 2 «en `develop`» — nunca con el almacén real de la persona; siempre con `LOCALAPPDATA` aislado y un clon que se borra al terminar.

## Suposiciones no verificadas
- Que una config con `shell: 'cmd'` pasa la validación en Linux y la ruta `cambiado` no lanza la shell — mirar `config/validar.rs` antes de llevar la prueba de fijación a la CI de Linux.
- Que el arnés `Caso` (`tests/comun/verificacion.rs`) puede apuntar a un clon del repo real.
- Que en el mutante sin `xtask/**` se puede impedir la ejecución recursiva de `cargo` con un `PATH` mínimo.
- Que el checkout de la CI tiene `ls-files` completos para una prueba que lee el repo real — revisar `actions/checkout` de `ci.yml`.
