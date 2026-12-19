## Reglas e invariantes que el enfoque debe respetar
- Confiar en una orden de verificación es confiar en ejecutar el código de la rama; la confianza la da quien lo ha revisado, en su máquina. — F1-8 dec. 5, `docs/adr/F1-8-seguridad-modelo-de-amenazas.md` l. 458-459
- La huella suma la orden con su shell (`cmd\ncargo xtask verificar`), los globs de `confianza_incluye` y el contenido de lo que casan. Cambiar cualquiera de las tres cosas da `cambiado`, y volver al contenido confiado da otra vez `confiado`. — `crates/tc2/src/confianza/mod.rs` l. 9-19 y 125-133
- Lo que se ejecuta a través de herramientas (`cargo test`, `build.rs`, dependencias) queda fuera del cierre, y es un límite aceptado: «hashearlo es hashear el árbol entero y pedir confianza en cada commit». Por eso `crates/**` no va en la lista. — F1-8 l. 452-458
- `confianza_incluye` no admite negación, rutas absolutas, `..` ni todo el árbol (`**`, `*`). — F1-11, tabla del esquema, l. 571
- La confianza vive fuera del repo y va por directorio común de Git: los worktrees de las tareas la comparten y otro clon u otra máquina empieza en `nunca`. — `confianza/mod.rs` l. 11-16
- Sin `confianza_incluye`, `cargo xtask` da `motivo=sin-ejecutable`, y es justo el caso para el que se pensó la clave. — `docs/ci/verificacion-reutilizable.md` l. 459-467 (ese texto ya pone como ejemplo `xtask/**` y `Cargo.lock`)

## Vocabulario
- confiar / confianza — acto local de quien acepta ejecutar la orden tal como está ahora en el árbol — coincide con la tarea
- cierre — ficheros que ejecuta la orden y entran en la huella — los criterios dicen «los ficheros que ejecuta», que es lo mismo
- `nunca` / `cambiado` / `confiado` — los tres estados de la confianza — el criterio 2 dice «la pide de nuevo», que en el contrato es `confianza=cambiado` con `motivo=sin-confianza` y código 3 (`verificacion-reutilizable.md` l. 471-472). El criterio debería nombrar el estado exacto.
- orden — lo que se hashea es `verificacion.shell` más `verificacion.comando`, no solo `cargo xtask verificar`

## Casos reales que un enfoque técnico trataría mal
- El alias `xtask` está definido en `.cargo/config.toml` (`run --quiet --locked -p xtask --`) — hoy decide qué se ejecuta de verdad — si `.cargo/**` se tratara como configuración y no como código, cambiar el alias a otro paquete seguiría dando `confiado`. Su sitio en la lista es correcto.
- El `Cargo.toml` raíz decide `members` y los perfiles, y `rust-toolchain.toml` decide qué toolchain corre — hoy entran en lo que ejecuta `cargo xtask` — ninguno de los dos está en el criterio 1: el de `[workspace]` puede cambiar qué es `-p xtask` sin invalidar la confianza. Hay que decidir de forma explícita si entran o no.
- Modo de flujo `automatico` (`.taskcode/config.yml`): si una tarea toca `xtask/**` o `Cargo.lock`, el siguiente `tc2 verificar` se para en `cambiado` — hoy no hay una regla escrita sobre si el agente puede ejecutar `tc2 confiar` él mismo — si lo hace, se confía a sí mismo su propio cambio y la confianza no protege nada.
- Las subidas de dependencias tocan `Cargo.lock` — es el comportamiento buscado (otras dependencias son otro código), pero cada subida pide confiar otra vez en todas las máquinas de Carlos. Hay que contárselo, no esconderlo.

## Lo ya existente
Hoy ninguna máquina tiene confianza válida para esta orden (sin `confianza_incluye`, `confiar` se niega), así que no se invalida nada. Tras el merge, cada clon o máquina empieza en `nunca` y necesita un `tc2 confiar` hecho por la persona.

## Desacuerdos previstos
- Con el criterio 1 — la lista `xtask/**`, `.cargo/**`, `Cargo.lock` se queda corta para lo que ejecuta `cargo xtask` — propongo añadir `Cargo.toml` (raíz) y `rust-toolchain.toml`, o dejar escrito en el Resultado por qué no se añaden.
- Con TASK-197 (valor por defecto de `confianza_incluye`, pendiente en `docs/plan/PLAN-CIERRE.md` l. 62) — es la misma regla en dos sitios — esta tarea solo fija la lista de este repo; no debe inventar un valor por defecto ni adelantarse a la 197.
- Con el criterio 2 — repite una propiedad que la PoC de F1-11 ya demostró («fichero de confianza_incluye cambiado: cambiado») — solo aporta algo si se comprueba con la config real de este repo y con un cambio real en `xtask/src/main.rs`.

## Suposiciones no verificadas
- Que `tc2 confiar` solo lo ejecuta la persona y nunca el agente en la cadena automática — no hay regla escrita; preguntar a Carlos y llevarlo al checkpoint (F1-8 / F5-6).
- Que en CI `tc2 verificar` no depende de esta confianza local — no lo he comprobado; preguntar al rol de riesgos o mirar F1-7.
- Por qué se revirtió `23a9dbac` en TASK-040b (¿solo por la subida de carril?) — mirar el `## Resultado` de TASK-040b.
- Que `rust-toolchain.toml` puede cambiar lo que se ejecuta sin tocar nada de la lista — sin fuente; confirmarlo con la persona.
