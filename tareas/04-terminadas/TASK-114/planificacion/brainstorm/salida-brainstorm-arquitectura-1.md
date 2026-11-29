# Brainstorm — TASK-114, rol arquitectura (ronda 1)

- Rol: `brainstorm-arquitectura`
- Agente: brainstorm-arquitectura (subagente de la sesion; salida volcada por quien orquesta)

## Enfoque

Tres scripts fijos en una carpeta nueva del plugin, sin logica de compatibilidad propia: el camino caliente lee solo `version:` de `cli.lock` y ejecuta `<cache>/cli/<version>/tc2[.exe]`. Si el binario no esta, lo descarga y comprueba con el sha256 de `cli.lock`; si no hay red, recurre a un `tc2` instalado aparte y le pregunta `tc2 compatible --protocolo A-B`, cuyo codigo y linea `arreglo=` se devuelven tal cual. `cli.lock`, protocolo, targets y rutas ya los fija TASK-027 y aqui no se redefinen.

Duracion estimada: 300 min (sin contar la espera de la CI en macOS).

## Piezas y limites

- `plugin/bin/tc2` (sh), `tc2.cmd` y `tc2.ps1`: nuevos (no hay ningun lanzador en el repo, buscado con Glob y Grep). `tc2.cmd` solo resuelve la cache y ejecuta (ADR F1-14 p.4: el .cmd suma 38 ms y el .ps1, 304); si falta el binario delega en `tc2.ps1` (`Invoke-WebRequest`, `Get-FileHash`), asi PowerShell queda fuera del camino caliente.
- `plugin/cli.lock`: lo genera `cargo xtask cli-lock`, que ya existe (`distribucion::cli_lock`, `crates/distribucion/src/lib.rs:298`), y no se edita a mano. Los lanzadores leen su forma de linea exacta (`  <alias>: {fichero: "...", sha256: "..."}`): ese formato pasa a ser contrato y lo fija un test, no un parser YAML en shell.
- Descargar, detectar el alias y calcular el sha256 en sh y ps1: se apoyan en `instalar/install.sh` (`detectar_alias`, `descargar` con redirecciones solo https, `sha256_de`) e `install.ps1`. Propuesta: copiar esas funciones sin cambiarlas y que `xtask/src/instaladores.rs` exija que sean identicas byte a byte (precedente: `funcion_sh(...)` y `MARCA_INICIO_PERFIL`). No se pueden compartir en ejecucion: `install.sh` va por `curl | sh` y el plugin no lo lleva.
- Variable de ensayo `TC2_BASE_URL`, mismo contrato que en `install.sh` (solo https, o http a 127.0.0.1): lo unico que permite probar sin GitHub.
- Rutas de cache: `Entorno::raices_de_cache` y `detectar_modo` (`crates/tc2/src/instalacion.rs`) ya reconocen `taskcodetwo/cli/<v>/`; los lanzadores dejan el binario exactamente ahi. En macOS Rust admite `~/Library/Caches` y `~/.cache`: el lanzador escoge una y solo una.
- El `tc2` de Rust no se toca: `version --json` y `compatible` (`crates/tc2/src/version.rs`) ya devuelven `rechazada` (3) con `arreglo=tc2 actualizar --cli`. El lanzador no procesa `version --json` (leer JSON en cmd o sh duplicaria a `compatible`).

## Orden de construccion

1. `plugin/cli.lock` de ensayo con `cargo xtask cli-lock` y test de xtask que lee sus lineas con la misma expresion que los lanzadores.
2. `plugin/bin/tc2` (sh): cache, descarga comprobada con `TC2_BASE_URL` y alternativa sin red con `compatible`.
3. `tc2.ps1` con el mismo flujo, y `tc2.cmd` (solo camino caliente, delega en ps1).
4. En `xtask/src/instaladores.rs`: test de igualdad de funciones, tabla de alias P12 en los tres lanzadores y finales LF en sh.
5. `.github/scripts/probar-lanzador.sh`, que reutiliza `release-ensayo.sh` (`ensayo_montar`), y job `lanzador-ensayo` de 3 sistemas en `release.yml`.

## Alternativa descartada

- Lanzador que delega en `install.sh`/`install.ps1` con `TC2_INSTALL_DIR=<cache>/cli/<v>`: compara contra `SHA256SUMS` de la release y no contra `cli.lock`, rompiendo F1-14 p.4 (solo vale el hash revisado en el PR del plugin); ademas el plugin tendria que llevar el instalador.
- Lanzador como binario minimo en Rust: vuelve a meter binarios en el repo del marketplace, que D3b descarto por el peso del historial.

## Desacuerdos previstos

- Riesgos: buscar en el PATH un `tc2` aparte puede encontrar el propio lanzador. Se resuelve por estructura excluyendo la carpeta `plugin/bin` del lanzador.
- Dominio: el arreglo de `compatible` es siempre `tc2 actualizar --cli`, erroneo para un `tc2` de gestor de paquetes o de la cache del plugin. Posicion: el lanzador propaga el de `compatible`; si hay que corregirlo, se corrige en `version.rs` (con `detectar_modo` y `orden_del_gestor`), no en tres scripts.
- Testing: el criterio 1 pide un test por sistema; en macOS solo puede ser el job de CI (no verificable sin push). No se sustituye por simulacion local.

## Suposiciones no verificadas

- Que la carpeta del plugin sea `plugin/` dentro de este repo (no existe plugin.json ni marketplace.json). Lo decide una persona: fija la estructura del marketplace.
- Que el `tc2` aparte solo se pruebe sin red (texto de F1-14 p.4), no antes de descargar. Lo decide una persona: cambia la precedencia.
- Que `cmd` lea la linea `version:` con `for /f` sin problemas de comillas o BOM.
- Que `cli.lock` se publica antes de la release 2.0.0 (los hashes aun no existen). Lo decide una persona: uno de ensayo solo en tests, o ninguno en el plugin hasta la release.
- Que shell usa Claude Code para lanzar `bin/` en Windows (`.cmd` o sh de Git): F1-14 lo deja sin verificar y de eso depende cual es el camino caliente real.

## Plan de pruebas por criterio (aportado por el rol)

- C1, job `lanzador-ensayo` en Windows, macOS y Linux: cache vacia; el lanzador ejecuta `version --json` y la version coincide con `cli.lock`; el binario queda en `cli/<v>/`; una segunda llamada sin servidor funciona. Rojo si ignora `version:`, lee el alias de otro target o guarda en otra carpeta. Variante con hash alterado: sale distinto de 0 y sin binario en cache (rojo si se elimina la comparacion del sha256).
- C1, local (xtask): la tabla de alias de los tres lanzadores es igual a `TARGETS`, la expresion de linea casa con la salida de `cli_lock` y las funciones copiadas son identicas a las de `install.sh`. Rojo si se borra un alias, cambia el formato de `cli_lock` o se edita una copia.
- C2: sin servidor, `cli.lock` con `protocolo: [2, 2]` y el `tc2` real en el PATH; el lanzador sale con 3 y muestra `arreglo=tc2 actualizar --cli`. Rojo si devuelve 0, omite `compatible` o sustituye su salida.

Ficheros de referencia del rol: `docs/adr/F1-14-distribucion-e-instalacion.md` (puntos 4 y 5), `crates/distribucion/src/lib.rs`, `crates/tc2/src/version.rs`, `crates/tc2/src/instalacion.rs`, `instalar/install.sh`, `xtask/src/instaladores.rs`, `.github/scripts/probar-actualizar.sh`.
