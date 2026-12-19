## Enfoque propuesto
Duracion estimada: 110 min (de la rama abierta al cierre con merge; senales: 1 fichero de datos y ninguno de codigo, 1 capa (config), 2 criterios, carril riesgo-alto con revision empirica)
Segun arquitectura, solo cambia un fichero de datos: `.taskcode/config.yml` gana la clave `confianza_incluye: ['xtask/**', '.cargo/**', 'Cargo.lock', 'Cargo.toml', 'rust-toolchain.toml', 'crates/distribucion/**']`. No se toca `crates/tc2/src`.
Orden (arquitectura y testing): 1) linea base en un clon aislado; 2) `git ls-files` de cada glob; 3) un commit solo con la config; 4) evidencia de C1 y C2 en el clon, con el almacen aislado; 5) el limite de lo que se confia, escrito en el `## Resultado`.
Mecanismo que se usa sin cambios (arquitectura, dominio): huella = shell + orden + globs + contenido (`confianza/mod.rs` l. 9-19 y 125-133).

## Reutilizacion (Regla 4D)
- `confianza::estado` y el cierre — `crates/tc2/src/confianza/mod.rs` (`git ls-files` l. 107) y `cierre.rs` — calculan la huella y el estado `cambiado`; no hay pieza nueva (arquitectura).
- Validador de globs — `crates/tc2/src/config/validar.rs:260-288` — rechaza `..`, negacion, rutas absolutas y el arbol entero; ninguno de los 6 globs cae ahi (arquitectura).
- Red generica ya existente — `crates/tc2/tests/verificar.rs:82` (P4) y `:885` (`una_orden_sin_ficheros_no_se_confia_salvo_con_confianza_incluye`) — no se repiten (testing).
- Mensaje `sin-ejecutable` — `crates/tc2/src/i18n/catalogo/verificacion.rs:38` — se queda igual (arquitectura). Busqueda del unificador: `cargo xtask verificar` solo aparece en `.taskcode/config.yml:6` y no en `crates/tc2/src` ni en `plugin/`, asi que no hay plantilla de `tc2 init` que replicar.

## Desacuerdos entre roles, y como se resuelven
- Lista de globs — arquitectura: 6 globs, con `crates/distribucion/**` porque `xtask/Cargo.toml` depende de ese crate / riesgos: anadir los mismos 3 o justificarlo por escrito / dominio: anadir `Cargo.toml` y `rust-toolchain.toml`, sin nombrar `distribucion` / criterio 1: 3 globs — gana arquitectura — es el unico que funda los 6 en lo que compila `run -p xtask`, y la lista contiene la del criterio. Va a decision humana porque se sale de la letra del criterio.
- Que cubre la confianza (`cargo test --workspace` ejecuta todo `crates/**`) — riesgos: con estos globs, `confiar ok` no cumple el objetivo salvo que el limite se escriba / arquitectura: la confianza cubre el ejecutor, no lo verificado, y meter `crates/tc2/**` anula la clave / dominio: limite ya aceptado en F1-8 l. 452-458 — ganan arquitectura y dominio en no meter `crates/**` (es una decision de ADR ya tomada). Gana riesgos en que el limite quede escrito en el `## Resultado` citando F1-8 dec. 5.
- Fichero nuevo sin versionar en `xtask/` — riesgos: comprobar C2 tambien con un fichero nuevo sin versionar / testing: fuera a proposito, es el limite de `ls-files` de F1-8 — gana testing — esa prueba daria `confiado` por diseno y cambiarlo exige codigo y reabrir F1-8. El hallazgo de riesgos se conserva como riesgo aceptado.
- Donde se ejecuta `tc2 confiar` — arquitectura, pasos 3-4: confiar y verificar sin decir en que almacen / testing: nunca con el almacen real; un clon con `LOCALAPPDATA` aislado que se borra al terminar — gana testing — de lo contrario el agente deja una confianza real en la maquina de la persona (es el caso que senala dominio).
- Prueba de fijacion en CI que lea la config real — testing: opcional, la unica defensa contra un glob que se degrada en silencio / arquitectura: no hay pieza nueva, solo cambia la config — gana arquitectura — testing la deja en «si el plan la quiere» y trae 2 suposiciones sin verificar sobre la CI de Linux (`shell: 'cmd'`, checkout). Lo que cubre (globs vacios) ya lo exige la evidencia de C1.
- Ningun rol dejo de entregar: llegaron las 4 salidas con contenido.

## Riesgos aceptados y que los contiene
- Disfraz: un PR que solo toca `crates/**` (tests, `build.rs`, macros) sigue `confiado` y su codigo se ejecuta — riesgos — lo contiene el limite escrito en el `## Resultado` con la referencia a F1-8 dec. 5.
- Un `.rs` nuevo sin versionar bajo `xtask/` se compila y la huella no cambia — riesgos — es el limite aceptado de `ls-files`; se escribe en el `## Resultado`.
- Varios worktrees comparten una sola huella por clave: vaivenes de `cambiado` y confianza sin mirar — riesgos — se asume y se documenta; si molesta, lo decide arquitectura (varias huellas).
- `confiar` da `ok` aunque un glob no case con nada (el aviso solo sale por stderr) — riesgos, testing — la evidencia de C1 exige que no salga `globs-sin-ficheros` y anota `ficheros=`.
- Cada subida de dependencias (`Cargo.lock`) pide confiar otra vez en todas las maquinas — dominio — se avisa a la persona; es el comportamiento buscado.
- C2 solo se comprueba en Windows (cache por tamano y mtime y rutas sin distinguir mayusculas, `cierre.rs:63-69`) — riesgos — se dice en el `## Resultado` en que plataforma se comprobo.
- Sin vuelta atras: ninguno; un revert basta (riesgos).
- Suposicion no verificada: `.cargo/config.toml`, `rust-toolchain.toml` y `Cargo.lock` estan versionados — arquitectura — `git ls-files` (paso 2).
- Suposicion no verificada: `rust-toolchain.toml` cambia lo que se ejecuta — arquitectura lo da por verificado; dominio dice que no tiene fuente — mirarlo antes de fijar la lista.
- Suposicion no verificada: ningun workflow ni hook depende de esta confianza local en CI; `tc2 doctor` acepta la clave — riesgos, dominio — revisar `.github/workflows` y ejecutar `tc2 doctor` en el clon. La clave ya esta en `claves.rs` y en `config.schema.json` (busqueda del unificador).

## Plan de pruebas
Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; evidencia empirica con el binario real, sin tests de Rust nuevos):
- Linea base: antes del cambio, `tc2 confiar verificacion.comando` da `rechazada motivo=sin-ejecutable`, codigo 3 — clon en `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-221` con `LOCALAPPDATA` aislado — si no sale rojo, C1 no demuestra nada — testing.
- C1: `confiar ok` sin `globs-sin-ficheros`; el JSON del almacen trae `xtask/src/main.rs`, `.cargo/config.toml`, `Cargo.lock` y un fichero de cada glob extra — mismo clon — mutacion: escribir mal `.cargo/**` hace que salga `globs-sin-ficheros` o que falte la ruta — testing, riesgos.
- C2a: tras confiar, cambiar `xtask/src/main.rs` hace que `tc2 verificar --perfil rapida` de `confianza=cambiado motivo=sin-confianza`, codigo 3, nombre `tc2 confiar verificacion.comando` y no ejecute nada — mismo clon — mutacion: quitar `'xtask/**'`, confiar y repetir da `confiado` — testing, dominio.
- C2b: cambiar un fichero de `crates/distribucion/` da `cambiado` — mismo clon — mutacion: quitar `'crates/distribucion/**'` da `confiado` — riesgos.
- Limpieza: el clon y el almacen aislado se borran al terminar, sin tocar nunca el almacen real — testing.

## Lo que necesita decision de una persona
- Lista de 6 globs o los 3 literales del criterio 1. Recomendacion: los 6 (arquitectura). Con los 3, quien cambie `Cargo.toml`, `rust-toolchain.toml` o `crates/distribucion` cambia el binario de xtask sin que la confianza se entere. Cambiar la letra del criterio no lo decide el unificador.
- Quien ejecuta el `tc2 confiar` real en la cadena automatica — dominio: no hay regla escrita, y si lo ejecuta el agente se confia su propio cambio. Recomendacion: solo la persona; el agente, solo en el almacen aislado de las pruebas.
- Aceptar como limite escrito (y no como fallo del objetivo) que `crates/**` y los ficheros sin versionar quedan fuera de la confianza — riesgos dice que, si no, la tarea promete mas de lo que da. Recomendacion: aceptarlo citando F1-8 dec. 5.
- Aprobar el plan entero con `tc2 approve` (checkpoint obligatorio). Tambien que no haya prueba de fijacion en CI: recomendacion, no ponerla (arquitectura); si se quiere, es una tarea aparte.

## Decisiones de la persona (Carlos, 2026-12-19)
- Entera, sin trocear: es un unico cambio de configuracion; trocearlo no aporta nada aunque la estimacion pase de 60 min (la evidencia empirica en el clon es lo largo).
- Los 6 globs: `xtask/**`, `.cargo/**`, `Cargo.lock`, `Cargo.toml`, `rust-toolchain.toml`, `crates/distribucion/**`.
- Solo la persona ejecuta el `tc2 confiar` real; el agente solo confia en el almacen aislado de las pruebas.
- Se acepta como limite escrito en el `## Resultado` (F1-8 dec. 5) que `crates/**` y los ficheros sin versionar quedan fuera; sin prueba de fijacion en CI.
