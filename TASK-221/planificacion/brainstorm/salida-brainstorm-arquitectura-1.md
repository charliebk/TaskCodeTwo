## Enfoque
Es un cambio de datos, no de código. Se añade la clave de primer nivel `confianza_incluye` a `.taskcode/config.yml` y se usa tal cual el mecanismo que ya existe: `crates/tc2/src/confianza/{mod.rs,cierre.rs}`, la validación de `config/validar.rs` y el esquema `crates/tc2/esquemas/config.schema.json`. No se toca `crates/tc2/src`. La decisión real es qué globs entran en el cierre. Propongo derivarlos de lo que `cargo xtask verificar` compila y ejecuta, no limitarse a los tres del enunciado.

## Piezas y límites
- `.taskcode/config.yml` — se extiende con `confianza_incluye: ['xtask/**', '.cargo/**', 'Cargo.lock', 'Cargo.toml', 'rust-toolchain.toml', 'crates/distribucion/**']`. Es el único fichero que cambia.
- Motivo de los tres globs que añado al enunciado (verificado). El alias `xtask = "run --quiet --locked -p xtask --"` de `.cargo/config.toml` compila xtask con el manifiesto raíz `Cargo.toml`, que fija miembros, lints y perfiles. `rust-toolchain.toml` elige el compilador. `xtask/Cargo.toml` depende de `distribucion = { path = "../crates/distribucion" }`. Sin esos tres, cambiar el código que xtask enlaza no invalidaría la confianza.
- Mecanismo de confianza (`confianza::estado`, huella = orden + globs + contenido del cierre) — se usa sin cambios. Ya resuelve el criterio 2: un fichero de `confianza_incluye` que cambia pasa a `cambiado` (ADR `docs/adr/F1-11-extensiones-declaradas.md`, PoC de la línea 287).
- Validador de globs (`config/validar.rs:260-288`: sin `..`, sin negación, sin rutas absolutas y sin «todo el árbol») — se usa sin cambios. Ninguno de los globs propuestos abarca el árbol entero.
- Mensaje `sin-ejecutable` de `i18n/catalogo/verificacion.rs:38` — se queda igual. Su ejemplo («xtask/**» y «Cargo.lock») coincide con lo que se declara aquí y no hay que tocarlo.
- Ninguna pieza nueva: no hace falta otra clave, ni un «perfil de confianza para Rust», ni detectar `cargo xtask` en `cierre.rs`. Sería diluvio (más piezas de las que pide el problema), porque la frontera F1-8 decisión 5 ya dice «lo que se carga por nombre de módulo se declara en `confianza_incluye`» (`cierre.rs:5-10`).

## Orden de construcción
1. Comprobar que cada glob casa con ficheros versionados. El cierre se construye con `git ls-files` (`mod.rs:107`) y un glob vacío solo da aviso.
2. Editar `.taskcode/config.yml` con la lista anterior, en un commit propio. El commit revertido de TASK-040b (`23a9dbac`, revertido en `32b06c61`) es el precedente de este cambio con la lista corta.
3. Ejecutar `tc2 confiar verificacion.comando`: debe dar `confiar ok` y ningún aviso de globs vacíos.
4. Tocar un fichero de `xtask/**` y comprobar que `tc2 verificar` sale con `rechazada motivo=sin-confianza confianza=cambiado`. Volver a confiar.

## Alternativa descartada
- Solo los tres globs del enunciado (`xtask/**`, `.cargo/**`, `Cargo.lock`) — se dejan fuera `Cargo.toml`, `rust-toolchain.toml` y `crates/distribucion/**`. Son código o configuración que el binario de xtask compila y ejecuta, y un cambio en ellos seguiría confiado.
- Enseñar a `cierre.rs` a resolver `cargo xtask` → `xtask/**` — mete conocimiento de cargo en un módulo que es genérico por clave (`mod.rs:6-7`, «no sabe de hooks ni de perfiles») y contradice F1-8 decisión 5 sin nombrarla.

## Desacuerdos previstos
- Con dominio — sobre qué se confía. `cargo xtask verificar` ejecuta `cargo test --workspace --locked` (`xtask/src/main.rs:313`), y con eso corre el código de prueba de todo el workspace, no solo xtask. Mi posición: `confianza_incluye` cubre el ejecutor (xtask y lo que lo compila), no lo que se verifica. Meter `crates/tc2/**` invalidaría la confianza en cada PR y anularía la clave. Si dominio dice que lo verificado también cuenta, hay que reabrir F1-8 decisión 5, no inflar los globs.
- Con riesgos — los tres globs que añado al enunciado. Lo previsible es que pida más todavía (`crates/**`); mi posición se queda en la lista de seis y en el motivo del punto anterior.
- Con quien lea el criterio 1 al pie de la letra — los criterios dicen «con xtask/**, .cargo/** y Cargo.lock». Mi lista los contiene; el criterio se cumple como mínimo, no como lista cerrada.

## Suposiciones no verificadas
- `.cargo/config.toml`, `rust-toolchain.toml` y `Cargo.lock` están versionados (los vi con Glob, no con `git ls-files`) — mirar `git ls-files .cargo rust-toolchain.toml Cargo.lock`.
- La huella no incluye el resto de `.taskcode/config.yml` (perfiles, shell), solo la orden y los globs — confirmar en `confianza/mod.rs` cerca de la línea 390, en el cálculo de la huella.
- El coste de hashear `crates/distribucion/**` en cada `verificar` es despreciable gracias a la caché por tamaño y mtime de `cierre.rs` (D2a) — no lo he medido.
- Ninguna plantilla de `tc2 init` ni ningún fixture replica el config de este repo y obligaría a sincronizarlo (posible duplicación 4D) — buscar `cargo xtask verificar` en `crates/tc2/src` y `plugin/`.
