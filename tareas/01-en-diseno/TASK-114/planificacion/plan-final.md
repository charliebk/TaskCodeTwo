# Plan — TASK-114: F2-12b Lanzador del plugin que fija la version del CLI

(Lo consolida el agente unificador a partir de 2 roles de brainstorm lanzados en paralelo: arquitectura, riesgos. 2 roles porque la complejidad declarada es media y la heuristica simple; se lanza el mayor. Los desacuerdos se senalan, no se promedian. Este plan no vale hasta que una persona lo apruebe con `taskctl approve`.)

## Enfoque propuesto
Duracion estimada: 420 min
Senales (unificador): 7 ficheros previstos (3 lanzadores, `plugin/cli.lock`, `xtask/src/instaladores.rs`, `probar-lanzador.sh`, `release.yml`), 3 capas (sh/cmd/ps1, xtask, CI de 3 sistemas), 2 criterios; arquitectura daba 300 min sin la espera de CI en macOS y sin las contenciones de riesgos (descarga temporal + renombrado, `\r`, validar `version`, 64 hex).
- Nuevos (arquitectura): `plugin/bin/tc2` (sh), `tc2.ps1` y `tc2.cmd`; camino caliente = leer `version:` de `cli.lock` y ejecutar `<cache>/cli/<v>/tc2[.exe]`; si falta, descargar y comprobar sha256 de `cli.lock`; sin red, `tc2` aparte + `tc2 compatible --protocolo A-B`.
- `tc2.cmd` solo camino caliente y delega el frio en `tc2.ps1` (arquitectura y riesgos coinciden, por ADR F1-14 p.4: 38 ms frente a 304 ms, y por los fallos de `.cmd` con `certutil`, `%*` y Ctrl+C que trae riesgos).
- Descarga a `.tc2-<v>-<pid>.descarga` en la misma carpeta, hash, y solo entonces renombrar; si el renombrado falla porque el destino existe, verificar el destino y darlo por bueno (riesgos; arquitectura no lo trata).
- Orden (arquitectura): 1 `cli.lock` de ensayo + test xtask del formato de linea; 2 sh; 3 ps1 y cmd; 4 tests de igualdad y alias en `instaladores.rs`; 5 `probar-lanzador.sh` y job `lanzador-ensayo` en `release.yml`.

## Reutilizacion (Regla 4D)
- `cargo xtask cli-lock` / `distribucion::cli_lock` — `crates/distribucion/src/lib.rs:298` — genera `cli.lock`; su forma de linea pasa a contrato fijado por test (arquitectura).
- `detectar_alias`, `descargar`, `sha256_de` — `instalar/install.sh` e `install.ps1` — se copian identicas y `xtask/src/instaladores.rs` exige igualdad byte a byte, precedente `funcion_sh(...)` y `MARCA_INICIO_PERFIL` (arquitectura). Es Duplicacion contenida por test: no se pueden compartir en ejecucion (`curl | sh`).
- `Entorno::raices_de_cache`, `detectar_modo` (`crates/tc2/src/instalacion.rs`), `version_valida` (`distribucion/src/lib.rs:162`), `ensayo_montar` (`.github/scripts/release-ensayo.sh`) — ruta de cache, regla de version y montaje del ensayo (arquitectura; `version_valida` la trae riesgos).
- Nuevo: los 3 lanzadores — no hay ninguno en el repo (arquitectura, buscado con Glob y Grep). Hueco 4D: la regla de `version_valida` reescrita en sh/ps1/cmd seria otra copia y ningun rol propone test que la ate a la de Rust; y nadie listo todos los sitios que conocen la ruta `cli/<v>/` (F2-14 `desinstalar` incluido, ver riesgos).

## Desacuerdos entre roles, y como se resuelven
- Arreglo de la incompatibilidad — arquitectura: el lanzador propaga tal cual el `arreglo=` de `compatible`; si esta mal, se corrige en `version.rs` / riesgos: el lanzador compone el arreglo segun la direccion del desajuste (plugin viejo o `tc2` en la cache, donde `actualizar --cli` se niega con `gestionado-por-plugin`) — no lo decide el unificador: los dos coinciden en que el arreglo actual (`version.rs:133`) es erroneo en esos casos y discrepan en donde se corrige; va a D1.
- Descargar desde la status line — riesgos: no, falla rapido con el arreglo (hasta 30 s por intento en cada refresco) / arquitectura: su flujo descarga siempre que falta el binario, sin distinguir quien llama — no lo decide el unificador: cambia el comportamiento visible del primer uso; va a D2.
- Invocar `version --json` — arquitectura: el lanzador no lo procesa (leer JSON en cmd/sh duplicaria a `compatible`) / riesgos: aceptar como `tc2` aparte solo binarios que respondan a `version --json` (anti-bucle) — gana arquitectura en el anti-bucle: la exclusion de `plugin/bin` lo resuelve por estructura y los dos la proponen; pero el objetivo dice literalmente "comprueba la version con tc2 version --json", asi que apartarse del enunciado va a D3.
- Comprobacion de hash — arquitectura: copiar `sha256_de` sin cambiarla / riesgos: abortar si la herramienta falla o no devuelve 64 hex — gana riesgos en el requisito (si no, es Disfraz 4D); si `sha256_de` no lo cumple hoy, se corrige en `install.sh` y la copia sigue identica (lo exige el test de igualdad de arquitectura).

## Riesgos aceptados y que los contiene
- Binario truncado o sin verificar aceptado para siempre (la cache no se reverifica) — riesgos — descarga temporal con pid, hash y renombrado.
- Bucle de lanzadores al buscar `tc2` en PATH — riesgos (arquitectura lo prevé) — excluir la carpeta del propio lanzador.
- Dos lanzadores a la vez en el primer uso (status line + SessionStart) — riesgos — temporal con pid; destino existente se verifica y se acepta.
- `cli.lock` con CRLF, `formato` != 1, target ausente (`PROCESSOR_ARCHITEW6432` en win-arm64) o `version` con `../` — riesgos — quitar `\r`, validar `version`, comprobar `formato: 1`; si falta algo, precondicion con arreglo.
- Punto sin retorno: estructura `taskcodetwo/cli/<version>/` y `formato: 1` quedan fijadas para siempre al publicar; un hash erroneo ya descargado no se retira — riesgos — se acepta; lo cubre la revision del PR del plugin.
- macOS solo verificable en CI (push) — arquitectura — job `lanzador-ensayo`; no se sustituye por simulacion local.
- Sin cubrir: ningun rol propone test para descarga interrumpida, concurrencia, bucle de PATH ni `cli.lock` con CRLF; sus contenciones quedarian sin demostrar — lo decide la persona al aprobar (ver plan de pruebas).
- Suposicion no verificada: `TC2_BASE_URL` solo cambia la URL, nunca el hash ni la ruta de `cli.lock` — riesgos (arquitectura la propone) — revisar que el contrato de `install.sh` no toque el hash.
- Suposicion no verificada: Claude Code lanza `bin/` en Windows con `.cmd` (y no con sh de Git); `for /f` lee `version:` sin problemas de comillas/BOM; `~/.cache` no es `noexec`; Defender no bloquea el `.exe` al renombrar — arquitectura (las 2 primeras), riesgos (las 2 ultimas) — probar en el job de Windows/Linux.
- Suposicion no verificada: el `tc2` aparte solo se usa sin red (ADR F1-14 p.4); el orden del PATH no deja a hooks y persona con `tc2` distintos; `tc2 desinstalar` (F2-14) conoce la cache del lanzador — arquitectura (la 1.a), riesgos (el resto) — mirar el ADR y el plan de F2-14.

## Plan de pruebas
Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):
- C1: cache vacia, el lanzador descarga via `TC2_BASE_URL`, `version --json` coincide con `cli.lock`, binario en `cli/<v>/`, segunda llamada sin servidor funciona — job `lanzador-ensayo` en Windows, macOS y Linux — rojo si ignora `version:`, lee otro alias o guarda en otra carpeta — arquitectura.
- C1: hash alterado -> sale distinto de 0 y no queda binario final en cache — mismo job — rojo si se quita la comparacion o se compara vacio con vacio — arquitectura (la variante "vacio con vacio" la trae riesgos).
- C1: tabla de alias de los 3 lanzadores = `TARGETS`, la expresion de linea casa con `cli_lock`, copias identicas a `install.sh` — xtask local — rojo si se borra un alias, cambia el formato de `cli_lock` o se edita una copia — arquitectura.
- C2: sin servidor, `cli.lock` con `protocolo: [2, 2]` y el `tc2` real en PATH -> sale 3 y muestra el arreglo — job de ensayo — rojo si devuelve 0, omite `compatible` o sustituye su salida — arquitectura (el texto esperado depende de D1).

## Lo que necesita decision de una persona
- D1 Arreglo de la incompatibilidad. A (recomendada): el lanzador propaga el `arreglo=` de `compatible` y se corrige en `version.rs` con `detectar_modo`, dentro de esta tarea (arquitectura; evita la logica en 3 scripts). B: el lanzador compone el arreglo segun la direccion del desajuste (riesgos). C: propagar tal cual y abrir tarea aparte para `version.rs`. — Discrepan los dos roles y cambia el alcance.
- D2 Red en la status line. A (recomendada): la status line no descarga; falla rapido con el arreglo y descargan hook o persona (riesgos). B: descarga cualquier llamada (flujo de arquitectura). C: descarga con marca de "fallo hace poco". — Comportamiento visible; riesgos lo pide a una persona.
- D3 `version --json` en el lanzador. A (recomendada): no se invoca; solo `compatible`, y se acepta apartarse del texto del objetivo (arquitectura). B: se invoca como filtro del `tc2` aparte (riesgos). — Es cambiar el enunciado.
- D4 Estructura y publicacion (caro de deshacer). A (recomendada): plugin en `plugin/` de este repo y `cli.lock` de ensayo solo en tests hasta la release 2.0.0. B: otra carpeta de marketplace. C: `cli.lock` real ya en el plugin. Y aparte: ¿se anaden tests para las contenciones de riesgos (pasaria el presupuesto de C1)? — Ningun rol pudo fijarlo (arquitectura: no existe `plugin.json` ni `marketplace.json`).

## Respuestas de la persona (consigna 2026-11-28)

Carlos: «si necesitas respuestas usa la opcion recomendada» (2026-11-26) y «terminando todas las tareas de ajuste 4d, terminamos todas las de H0» (2026-11-28).

- D1: A. D2: A. D3: A. D4: A (coherente con ADR F1-14 P12: el repo publico es su propio marketplace). Pregunta abierta de tests de las protecciones de riesgos: si, un test por proteccion barata (hash de 64 hex, `` en `cli.lock`, descarga a temporal y renombrado), aunque pase del presupuesto de C1, por ser Disfraz evitable. Trocear: no.
