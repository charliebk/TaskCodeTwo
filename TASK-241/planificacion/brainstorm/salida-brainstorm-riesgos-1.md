> Nota: salida reutilizada de la TASK-132 (ronda 1), troceada en 240 (parte a) y 241 (parte b). A esta tarea le aplica lo que toca a la parte b: app Vue embebida, `cargo xtask web`, `dist` versionado y manifiesto.

# Salida del brainstorm: riesgos (ronda 1)

## Modos de fallo, de mayor a menor gravedad

1. **Servidor colgado, página en blanco.** Un `accept` secuencial sobre `std::net` que lee cada conexión hasta el final se bloquea con el *preconnect* de Chrome/Edge (conexión sin datos) y el *keep-alive*. Mitigación: `set_read_timeout` por conexión, `Connection: close` y un hilo por conexión (o pool corto).
2. **Un test de la TASK-130 deja de terminar.** `tests/panel.rs:490-494` (worktree TASK-130) ejecuta `tc2 panel` sin argumentos y espera `uso("solo-json")` (`src/panel/mod.rs:91`); con la 132 arrancaría un servidor sin fin y la CI se colgaría hasta `timeout-minutes: 30` (`ci.yml:39`). El enunciado solo depende de TASK-129: conflicto seguro en `lib.rs:376` y `orden_panel`. Mitigación: depender de la 130, reescribir ese test, tope de vida del servidor en pruebas.
3. **Procesos huérfanos que bloquean `target\debug\tc2.exe` en Windows** si un test hace `panic!` antes de `kill`. Mitigación: guardián con `Drop` que mate al hijo; el servidor sale al cerrarse su stdin o tras N segundos si lo lanza un test.
4. **Choque de cookies entre dos paneles** (las cookies no se separan por puerto): el token-cookie del ADR se pisaría. Mitigación: nombre de cookie con el puerto o el id del proyecto.
5. **CSP y Vue:** plantillas en DOM necesitan `new Function`, bloqueado por `default-src 'self'`; MIME equivocado + `nosniff` rechaza módulos. Mitigación: SFC precompilados o `h()`, tabla de MIME cerrada.
6. **Reproducibilidad:** `xtask reproducible` copia solo `git ls-files --cached --others --exclude-standard` (`xtask/src/main.rs:510-535`); un `dist` en `.gitignore` rompe `include_bytes!`; `build.rs` con `npm` exige Node en CI; `.gitattributes` sin regla para `.js/.css/.html/.svg` → bytes distintos con `autocrlf`; tabla con rutas absolutas u orden de `read_dir` mete el checkout en el binario. Mitigación: `dist` versionado y `-text`, tabla en orden fijo con rutas relativas, Node fijado solo en `xtask`.
7. **Puerto:** la URL sale de `local_addr()` del listener abierto (no del patrón frágil `http_mock.rs:95-98`); `--puerto N` en rangos excluidos de Hyper-V da `WSAEACCES` (10013), no `AddrInUse`, hay que dar el motivo real; imprimir y abrir siempre `127.0.0.1`, nunca `localhost` (Windows resuelve `::1` primero); el test de «ocupado» mantiene vivo su listener.

## Estados intermedios y fallos parciales
- Fallo al abrir el navegador (CI, headless, sin `xdg-open`, `cmd /c start` corta en `&`): aviso con la URL, nunca error ni bloqueo; interruptor `--sin-navegador` o variable para la suite.
- Orden al arrancar: bind, imprimir, abrir.
- Ctrl-C/kill en Windows no limpia: `panel.json` viejo; borrar solo si el `nonce` coincide. `ctrlc` sería dependencia nueva.
- Muerte a mitad de respuesta: sin estado, el modo lectura no escribe.

## Compatibilidad hacia atrás
- `tc2 panel` sin argumentos pasa de «uso, salida 2» a servidor que no termina: documentarlo en `docs/referencia.md`.
- `tc2 panel --json` intacto.
- Proyectos 0.16: el panel arranca en solo lectura sobre `Fuente016` (no verificado).
- Tema en `localStorage` se pierde con puerto aleatorio (el origen cambia).

## Vuelta atrás
- Reversible (no escribe en el repo ni en la rama de estado). Irreversible: blobs del `dist` en el historial (evitar nombres con hash), binarios publicados, y un servidor sin validar `Host`/`Origin`: esa validación y el 405 entran ya en la 132.

## El riesgo que más me preocupa
1 + 3: servidor síncrono bloqueado por conexiones ociosas y tests que lo dejan huérfano; fallo intermitente como el de `soporte.rs:385`.

## Carriles, troceo y estimación
- `.github/` sube a riesgo-alto (`carril.rs:428`): job de dist, `humo.sh`, `paths` de `release.yml:28-43`.
- Pesan: `Cargo.toml`/`Cargo.lock` si entra `tiny_http` o `ctrlc` (el ADR exige ADR corto para la biblioteca HTTP); `.gitattributes`; `xtask/**` dispara el ensayo de release de 6 targets.
- Troceo: 132a servidor `std::net` + puerto + Host/Origin + 405 + MIME + página estática embebida, sin Node; 132b app Vue + `xtask` + `dist` + `.gitattributes`; 132c solo si hace falta, `.github/` en riesgo-alto.
- Estimación: entera 420–540 min; troceada 132a ~240, 132b ~180, 132c ~90.

## Desacuerdos previstos
- F2-1 «sin binarios en el repo» (`PLAN-TASKCODE-2.md:329`) frente a no tener Node en CI: debe decidirlo la persona.
- Un bucle `std::net` de un solo hilo no basta para un navegador real.

## Suposiciones no verificadas
- Si `panel.json` y el reuso de panel vivo entran en esta tarea.
- Si la CSP del ADR se aplica ya en la 132.
- Si la configuración define `rutas_carril` adicionales.
- Bind de 127.0.0.1:N con otro proceso en 0.0.0.0:N en Windows.
