# Plan — TASK-132: F11-4 Esqueleto web Vue servido por tc2 panel: pestanas, tema y build embebido

(Lo consolida el unificador a partir de 2 roles: arquitectura, riesgos; los desacuerdos se senalan, no se promedian. 2 roles por complejidad: declarada media, heuristica simple.)

## Enfoque propuesto

Duracion estimada: 500 min (132a ~300 + 132b ~200, de la rama abierta al cierre con merge; senales: ~6 ficheros nuevos en `panel/` + web, 3 capas CLI/HTTP/xtask, 4 criterios, verificacion ~45 min por pasada)
- Decidido por la persona: se trocea en 132a y 132b; la 132 arranca cuando la TASK-130 este en develop; sin dependencias nuevas en Cargo.toml/Cargo.lock; nada de `.github/` (una 132c en riesgo-alto no se crea).
- 132a: `tc2 panel` sin `--json` deja de dar `uso("solo-json")` (`panel/mod.rs:91`, arquitectura) y arranca `panel/servidor.rs` sobre `std::net`, con un hilo por conexion, read_timeout y `Connection: close` (riesgos). Le acompanan `vivo.rs` (`panel.json`, token, reuso del panel vivo), `navegador.rs`, `web.rs` (embebido) y una pagina estatica minima con Dashboard, Planificacion y tema claro/oscuro, sin Node.
- 132b: `crates/tc2/web/` con SFC precompilados, `cargo xtask web` (Node solo ahi, lockfile), `dist` versionado con nombres fijos sin hash, `.gitattributes` `-text`, `dist/manifiesto.json` comprobado por un test Rust (arquitectura). La 132b sustituye la pagina estatica en `web.rs`.

## Reutilizacion (Regla 4D)

- `panel::panel_de` — `panel/mod.rs:37` (TASK-130, todavia no esta en develop) — `GET /api/v1/panel` y `--json` llaman al mismo productor (ADR decision 2, arquitectura).
- `huella::en_comun` (`huella.rs:159`; el ADR cita `:110`, que esta desfasado) y `escritura::atomica` (`escritura.rs:34`) — ruta y escritura de `panel.json` (arquitectura). Token y nonce con `ring::rand::SystemRandom`, igual que `verificacion/ejecutar.rs:148` y `plataforma/app_github.rs:191`.
- Tests: el listener de `tests/comun/http_mock.rs:109` mantiene `--puerto N` ocupado. Por la regla de la TASK-159, el bind de los tests solo se hace en `http_mock.rs`. `puerto_cerrado` (`:95`) no vale porque suelta el puerto (riesgos). El lanzamiento del proceso sale de `comun/verificacion.rs:152-167` y se le anade un guardian con `Drop`.
- Nuevo: `servidor.rs`, `vivo.rs`, `navegador.rs`, `web.rs` y `xtask web`. En el crate no hay ningun servidor HTTP (arquitectura, con grep de `TcpListener`) ni ningun helper que abra el navegador. `descarga.rs:418` solo sirve de precedente para el bind.

## Desacuerdos entre roles, y como se resuelven

- Estimacion: arquitectura da ~130 min (70+60) y riesgos da 420-540 min (a~240, b~180, c~90). Se queda la de riesgos, ajustada a 500 sin la 132c. Motivo: la de arquitectura no cuenta las pasadas de verificacion (~45 min), la revision, el guardian de procesos ni el ensayo de release de 6 targets que dispara `xtask/**` (riesgos). Ademas, la 132a crece con el token y `panel.json`.
- `panel.json`, token y reuso del panel vivo en la 132: arquitectura los mete en la 132a (`vivo.rs`); riesgos lo deja como suposicion no verificada. Gana arquitectura. El ADR F11-1 los asigna a F11-4 («Puerto y reutilizacion»; en Consecuencias, `panel.json` llega a referencia «cuando exista el codigo (F11-4)»). Entran en la 132a, con una cookie nombrada por puerto (riesgos, modo 4).
- De donde sale la URL del puerto: arquitectura y el ADR citan `http_mock.rs:96` como precedente; riesgos dice que salga de `local_addr()` del listener abierto y no del patron fragil de `:95-98`. Gana riesgos: el patron de `puerto_cerrado` suelta el puerto antes de usarlo, y eso es una carrera.
- Reserva si se veta el `dist`: arquitectura propone Vue sin bundler, aunque ella misma admite que las plantillas en DOM chocan con la CSP; riesgos senala `h()` o SFC. Si se veta, gana la reserva de riesgos (`h()`), porque es la unica compatible con `default-src 'self'` sin `eval`. Mientras tanto se mantiene el `dist` (decision 2).
- Dependencia de la TASK-130: riesgos dice que es obligatoria (el test `tests/panel.rs:490-494` se colgaria hasta el `timeout-minutes: 30`); arquitectura la da por supuesta en el orden. Lo resolvio la persona (decision 4): se depende de la 130 y se reescribe ese test.
- Concurrencia: riesgos avisa de que un bucle de un solo hilo no basta. Arquitectura ya proponia un hilo por conexion, asi que no chocan de verdad. El tope de vida del servidor en los tests lo trae solo riesgos y entra en el plan.

## Riesgos aceptados y que los contiene

- Servidor colgado por el preconnect o el keep-alive del navegador — riesgos — se contiene con un hilo por conexion, `set_read_timeout` y `Connection: close`, y con un test de conexion ociosa.
- Procesos huerfanos que bloquean `tc2.exe` en Windows — riesgos — se contiene con el guardian `Drop` en los tests y con la salida del servidor al cerrarse su stdin o tras un tope cuando lo lanza un test.
- `panel.json` viejo tras Ctrl-C (sin `ctrlc`, por la decision 3) — riesgos — se contiene con el reuso solo si coinciden `id` y `nonce` por `/api/v1/salud` y con el borrado solo si el nonce coincide.
- `--puerto N` en un rango excluido de Hyper-V da WSAEACCES y no AddrInUse — riesgos — el mensaje da el motivo real del error de bind.
- `dist` sin recompilar — arquitectura — el manifiesto de hashes lo detecta. La edicion a mano del dist no se detecta: es un riesgo aceptado, porque la recompilacion con Node en la CI queda fuera (decision 1).
- Bytes distintos segun `autocrlf` — riesgos — se contiene con `.gitattributes` `-text` en el dist y una tabla en orden fijo con rutas relativas.
- La cache por (sha de estado, sha de develop) del ADR (decision 5) se aplaza a F11-5 — arquitectura — no la reclama ningun criterio de la 132.
- El tema en `localStorage` se pierde con un puerto aleatorio — riesgos — se acepta; el tema por defecto sigue `prefers-color-scheme`.
- Sin cubrir: `--nueva-instancia`, que aparece en el ADR y ningun rol la recoge — queda fuera de la 132a salvo que la persona la pida.
- Suposicion no verificada: que `std::net` baste (arquitectura y ADR), que `include_bytes!` sea estable con `autocrlf` (arquitectura), el bind a 127.0.0.1:N con otro proceso en 0.0.0.0:N y el panel sobre `Fuente016` (riesgos). Hay que mirarlas en los tests de la 132a.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; se pasa en seguridad porque el ADR exige Host, 405 y token ya en F11-4):
- C1, pesado: `tc2 panel` con el navegador sustituido por un registrador recibe `http://127.0.0.1:<p>/?t=`. Tras canjear el token, `GET /` sirve Dashboard y Planificacion. Se pone rojo si no se llama a `abrir` o si falta una pestana — riesgos y arquitectura.
- C1: si el navegador falla, sale un aviso con la URL y el servidor sigue; se pone rojo si se propaga el error — riesgos.
- C2: la tabla de `web.rs` tiene orden fijo, rutas relativas y MIME cerrado, y en la 132b el test del manifiesto falla si `web/src` cambia sin `xtask web`. Se pone rojo editando una fuente o reordenando la tabla — arquitectura. El `xtask reproducible` existente es pesado y va en la verificacion.
- C3: ningun recurso servido contiene `http(s)://` externos; toda respuesta lleva `default-src 'self'` y `nosniff`; la CSS tiene `prefers-color-scheme` y selector. Se pone rojo con una URL de CDN o quitando la CSP — riesgos.
- C4, pesado: dos proyectos a la vez imprimen puertos distintos y cada `/api/v1/salud` da su `id`; con `--puerto N` sujeto por el Mock, sale con codigo distinto de 0 y motivo. Se pone rojo con un puerto fijo o soltando el listener — riesgos.
- Seguridad: un Host ajeno da 421, un POST da 405, sin token falla, y la cookie va nombrada por puerto. Ademas, una conexion ociosa no bloquea un segundo GET. Se pone rojo quitando una validacion o volviendo al bucle de un hilo — riesgos.
- Compatibilidad: se reescribe `tests/panel.rs:494` (`panel` sin `--json` ya no da uso) y el reuso del panel vivo exige `id` y `nonce`. Se pone rojo reusando solo por pid — riesgos y ADR.

## Lo que necesita decision de una persona

- Aprobar el plan entero y el troceo con `tc2 approve`. Ningun rol ni el unificador lo aprueban, y no se implementa nada antes.
- Confirmar a la vuelta que el `dist` versionado como texto generado cabe en F2-1 «sin binarios» (decision 2, aceptada de forma provisional). Si se veta, la reserva es `h()` sin bundler.
- C1 pide un «e2e» de navegador: el plan lo cubre con un registrador del navegador y HTTP, sin un navegador real, que el ADR deja para F11-8. Hay que confirmar que basta.
- `tc2 panel` sin argumentos pasa de «uso, salida 2» a un servidor que no termina (riesgos). Es un cambio de contrato y se documenta en `docs/referencia.md`.

## Troceo

### Parte a: servidor std::net, seguridad y pagina estatica (~300 min)
Servidor multihilo, puerto con `local_addr()`, `--puerto N` con el motivo real, solo 127.0.0.1, Host/Origin, token con cookie por puerto, `panel.json` y reuso, GET/HEAD (405), CSP/nosniff/MIME, `--sin-navegador`, pagina estatica con las dos pestanas y el tema, guardian de procesos, reescritura del test de la 130, i18n y `docs/referencia.md`.
### Parte b: app Vue embebida (~200 min, depende de la a)
`web/` con SFC, `cargo xtask web`, `dist` sin hash y versionado, `.gitattributes` `-text`, manifiesto comprobado por un test Rust; sin tocar `.github/`.
