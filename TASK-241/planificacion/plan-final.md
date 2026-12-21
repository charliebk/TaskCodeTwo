# Plan — TASK-241: F11-4b App Vue embebida en tc2 panel: build reproducible con xtask web

(Parte b de la TASK-132, troceada por la regla de una hora. Consolida las salidas de arquitectura y riesgos de la TASK-132, ronda 1, reutilizadas aqui; los desacuerdos y su resolucion son los del plan unificado de la TASK-132, que sigue en `tareas/TASK-132/planificacion/plan-final.md`. La parte a, TASK-240, deja el servidor, la seguridad y la pagina estatica en `crates/tc2/src/panel/estatico/`.)

## Enfoque propuesto

Duracion estimada: 200 min (de la rama abierta al cierre con merge; senales: ~12 ficheros, la mayoria web; 3 capas web/xtask/panel; 4 criterios; una verificacion ~50 min). Ya es una parte de un troceo: no se vuelve a trocear (decision tomada con lo recomendado).

- `crates/tc2/web/`: `package.json` y `package-lock.json` con versiones exactas (vue, vite, @vitejs/plugin-vue), `vite.config.js`, `index.html` y `src/` con SFC (`App.vue`, `Dashboard.vue`, `Planificacion.vue`, tema). Las SFC se precompilan: el bundle usa el runtime de Vue sin compilador, compatible con la CSP `default-src 'self'` sin `eval` (riesgos).
- `cargo xtask web` (nuevo en `xtask/src/web.rs`): `npm ci` y `vite build` en `crates/tc2/web/`, salida con nombres fijos sin hash (`index.html`, `app.js`, `app.css`) en `crates/tc2/web/dist/`, y escribe `dist/manifiesto.json` con el sha256 de cada fuente (`src/**`, `index.html`, `package.json`, `package-lock.json`, `vite.config.js`) y de cada fichero del dist, en orden fijo y rutas relativas con `/`. Node solo aqui; sha256 con la caja `distribucion` que ya usa xtask (sin dependencias nuevas en Cargo).
- `panel/web.rs`: la tabla de recursos embebidos pasa de `estatico/` a `web/dist/` con `include_bytes!`; se borra `estatico/`. MIME cerrado y orden fijo se conservan.
- `.gitattributes`: `crates/tc2/web/dist/** -text` (bytes exactos) en lugar de la regla de `estatico/`.
- Sin tocar `.github/`, ni `Cargo.toml` / `Cargo.lock` salvo que la orden nueva de xtask no lo exija (no lo exige).

## Reutilizacion (Regla 4D)

- Tabla y servicio de `panel/web.rs` y `panel/servidor.rs` de la TASK-240: se cambia la fuente de los bytes, no el servicio.
- sha256: `distribucion` (la misma que usa xtask para `SHA256SUMS`); el test Rust del manifiesto la reutiliza tambien si `tc2` ya depende de ella; si no, el test vive donde ya este disponible, sin dependencia nueva.
- i18n: los textos de la app los da la propia app (claves en un modulo de la web); los mensajes de `xtask web` siguen el estilo de los demas de xtask.
- Nuevo: `web/`, `xtask/src/web.rs`, `dist/manifiesto.json`. No hay nada equivalente en el repo (arquitectura, grep de `vite`/`npm`).

## Desacuerdos entre roles, y como se resuelven

- Los de la TASK-132 (ver su plan). Para esta parte: reserva si se veta el `dist` (arquitectura: Vue sin bundler; riesgos: `h()`) — se mantiene el `dist` versionado (decision 2 provisional); la reserva queda para la vuelta de Carlos.

## Riesgos aceptados y que los contiene

- `dist` desactualizado frente a `web/src` — arquitectura — el test del manifiesto falla si cambia una fuente o el lockfile sin regenerar.
- Edicion a mano del dist — arquitectura — el manifiesto tambien guarda el hash del dist: el test recalcula y compara ambos lados.
- Bytes distintos segun `autocrlf` — riesgos — `-text` en `dist/**`.
- Build no determinista de vite — riesgos — nombres fijos, sin hash ni sourcemaps; se comprueba ejecutando `cargo xtask web` dos veces y comparando el manifiesto (anotado en el informe, no test automatico porque exige Node).
- URLs externas en el bundle (enlaces de error de Vue) — riesgos — el test de C4 prohibe cargas externas (`src=`/`href=`/`import`/`fetch` a `http(s)://`), y la CSP las bloquea igualmente.
- Suposicion no verificada: la salida de vite es identica entre Windows y Linux con los mismos fuentes — se anota.

## Plan de pruebas

Tests nuevos por criterio (de 1 a 3):
- C1: `GET /` sirve la app (index con `app.js` y `app.css`); el bundle contiene las pestanas Dashboard y Planificacion y la CSS `prefers-color-scheme` y el selector de tema; los tests de `tests/panel_servidor.rs` de la 240 siguen verdes adaptados — se pone rojo quitando una pestana del SFC y regenerando — arquitectura.
- C2: la tabla de `web.rs` tiene orden fijo, rutas relativas, MIME cerrado y lee de `web/dist` — se pone rojo reordenando o con un fichero fuera de tabla — arquitectura.
- C3: test Rust que recalcula los sha256 de fuentes y dist y los compara con `manifiesto.json` — rojo editando un SFC o el lockfile sin regenerar, y editando el dist a mano — arquitectura y riesgos.
- C4: ningun recurso del dist carga URLs externas; `xtask verificar` no invoca Node (test o comprobacion sobre el codigo de xtask) — rojo anadiendo un CDN o llamando a npm desde verificar — riesgos.

## Lo que necesita decision de una persona

- Confirmar a la vuelta que el `dist` versionado como texto generado cabe en F2-1 (provisional, como en la 132).
- Versiones exactas de vue/vite elegidas el dia de implementar (se anotan en el Resultado).

## Decisiones tomadas con lo recomendado

- No se trocea mas: es ya la parte b de un troceo.
- Dist en `crates/tc2/web/dist/` (junto a sus fuentes), no en `src/panel/`.
