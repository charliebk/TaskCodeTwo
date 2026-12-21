# Plan — TASK-240: F11-4a Servidor local de tc2 panel: puerto libre, seguridad y pagina estatica

(Parte a de la TASK-132, troceada por la regla de una hora. Consolida las salidas de arquitectura y riesgos de la TASK-132, ronda 1, reutilizadas aqui; los desacuerdos y su resolucion son los del plan unificado de la TASK-132, que sigue en `tareas/TASK-132/planificacion/plan-final.md`.)

## Enfoque propuesto

Duracion estimada: 300 min (de la rama abierta al cierre con merge; senales: ~5 ficheros nuevos en `crates/tc2/src/panel/`, tests de integracion nuevos, 2 capas CLI/HTTP, 4 criterios, verificacion ~45 min por pasada). Pasa de 60: no se trocea mas porque el servidor, la seguridad y la pagina son una sola unidad que no se puede probar por separado (la 132 ya se troceo en a y b).

- Depende de la TASK-130 (`panel_de`, `tc2 panel --json`): arranca cuando la 130 este en develop.
- `tc2 panel` sin `--json` deja de dar `uso("solo-json")` (`panel/mod.rs:91`) y arranca `panel/servidor.rs` sobre `std::net`: un hilo por conexion, `set_read_timeout`, `Connection: close`, solo `127.0.0.1`.
- Puerto: `bind("127.0.0.1:0")` o `--puerto N`; la URL sale siempre de `local_addr()` del listener abierto. Con `--puerto N` ocupado sale con codigo distinto de 0 y el motivo real del error de bind (incluido WSAEACCES de los rangos de Hyper-V). Se imprime y se abre siempre `127.0.0.1`, nunca `localhost`.
- Orden de arranque: bind, imprimir la URL, abrir el navegador (`panel/navegador.rs`: `cmd /c start ""` con la URL entre comillas, `open`, `xdg-open`). Si abrir falla, aviso con la URL y el servidor sigue. `--sin-navegador` (y la costura de los tests) no lo abre.
- Seguridad (ADR F11-1, «Modo lectura» y «Puerto y reutilizacion»): solo GET/HEAD (405 al resto); `Host` distinto de `127.0.0.1:<puerto>` da 421; `Origin` ajeno se rechaza; token aleatorio (`ring::rand::SystemRandom`) en `/?t=` que se canjea por una cookie `HttpOnly; SameSite=Strict` nombrada por puerto; sin token, 401/403. Cabeceras: CSP `default-src 'self'`, `X-Content-Type-Options: nosniff`, `Referrer-Policy: no-referrer`; tabla de MIME cerrada.
- `panel/vivo.rs`: `panel.json` en `huella::en_comun(dir_comun)` con `escritura::atomica`; reuso del panel vivo solo si `/api/v1/salud` devuelve el mismo `id` y `nonce`; al salir se borra solo si el `nonce` coincide.
- Rutas: `GET /` (pagina), recursos estaticos de `panel/web.rs`, `GET /api/v1/panel` (llama a `panel_de`, el mismo productor que `--json`) y `GET /api/v1/salud`.
- `panel/web.rs`: tabla fija `&[(ruta, &[u8], mime)]` con `include_bytes!` de una pagina estatica escrita a mano en `crates/tc2/src/panel/estatico/` (`index.html`, `app.css`, `app.js` sin `eval`): pestanas Dashboard y Planificacion vacias y tema claro/oscuro (`prefers-color-scheme` + selector). Sin Node. La TASK-241 la sustituye por el `dist` de Vue.
- i18n en `i18n/catalogo/panel.rs` (es/en) y `docs/referencia.md` + `.en.md` regenerados: el cambio de contrato de `tc2 panel` sin argumentos se documenta.
- Sin dependencias nuevas en `Cargo.toml`/`Cargo.lock`; nada de `.github/` ni `xtask/`.

## Reutilizacion (Regla 4D)

- `panel::panel_de` (`panel/mod.rs:37`, TASK-130) para `/api/v1/panel`.
- `huella::en_comun` (`huella.rs:159`) y `escritura::atomica` (`escritura.rs:34`) para `panel.json`.
- `ring::rand::SystemRandom` como en `verificacion/ejecutar.rs:148` y `plataforma/app_github.rs:191`.
- Tests: el listener de `tests/comun/http_mock.rs:109` mantiene ocupado `--puerto N` (regla de la TASK-159: el bind de los tests solo en `http_mock.rs`); no se usa `puerto_cerrado` (`:95`). El lanzamiento del proceso sale de `comun/verificacion.rs:152-167`, con un guardian `Drop` que mata al hijo.
- Precedente de bind: `descarga.rs:418`. Nuevo: `servidor.rs`, `vivo.rs`, `navegador.rs`, `web.rs` (no hay servidor HTTP ni helper de navegador en el crate).

## Riesgos aceptados y que los contiene

- Servidor colgado por preconnect o keep-alive: hilo por conexion, read_timeout, `Connection: close` y test de conexion ociosa.
- Procesos huerfanos que bloquean `tc2.exe` en Windows: guardian `Drop`; en modo prueba el servidor sale al cerrarse su stdin o tras un tope.
- `panel.json` viejo tras Ctrl-C (sin `ctrlc`): reuso solo con `id` y `nonce`, borrado solo si el nonce coincide.
- Tema en `localStorage` perdido con puerto aleatorio: aceptado; por defecto `prefers-color-scheme`.
- Cache del ADR (decision 5) aplazada a F11-5; `--nueva-instancia` fuera.
- Suposiciones a comprobar en los tests: que `std::net` baste; bind a 127.0.0.1:N con otro proceso en 0.0.0.0:N; panel sobre `Fuente016`.

## Plan de pruebas

- C1, pesado: `tc2 panel` con el navegador sustituido por un registrador recibe `http://127.0.0.1:<p>/?t=`; tras canjear el token, `GET /` sirve Dashboard y Planificacion. Rojo si no se llama a abrir o falta una pestana. Mas: navegador que falla da aviso con la URL y el servidor sigue.
- C2, pesado: dos proyectos a la vez imprimen puertos distintos y cada `/api/v1/salud` da su `id`; con `--puerto N` sujeto por el mock, sale con codigo distinto de 0 y motivo. Rojo con puerto fijo o soltando el listener.
- C3 (seguridad, se pasa del presupuesto porque el ADR lo exige ya en F11-4): Host ajeno da 421, POST da 405, sin token falla, cookie nombrada por puerto, una conexion ociosa no bloquea un segundo GET. Rojo quitando una validacion o con un bucle de un hilo.
- C4: ningun recurso servido contiene `http(s)://` externos; toda respuesta lleva CSP y `nosniff`; la CSS tiene `prefers-color-scheme` y selector; tabla de `web.rs` en orden fijo con rutas relativas y MIME cerrado.
- Compatibilidad: se reescribe `tests/panel.rs:494` de la 130 (`panel` sin `--json` ya no da uso); el reuso del panel vivo exige `id` y `nonce` (rojo reusando solo por pid).

## Lo que necesita decision de una persona

- Decidido con «lo recomendado»: trocear la 132 en 240 y 241; sin dependencias nuevas; nada de `.github/`.
- A confirmar por Carlos a la vuelta: que el «e2e» de C1 con navegador sustituido basta (el navegador real queda para F11-8), y el cambio de contrato de `tc2 panel` sin argumentos.
