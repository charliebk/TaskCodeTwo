> Nota: salida reutilizada de la TASK-132 (ronda 1), troceada en 240 (parte a) y 241 (parte b). A esta tarea le aplica lo que toca a la parte b: app Vue embebida, `cargo xtask web`, `dist` versionado y manifiesto.

# Salida del brainstorm: arquitectura (ronda 1)

## Enfoque propuesto
- Se extiende `crates/tc2/src/panel/` de la TASK-130. Sin `--json`, `panel::orden` deja de devolver `uso("solo-json")` y llama a `panel::servidor::arrancar`. El servidor es síncrono sobre `std::net`, en `127.0.0.1`, como fija el ADR F11-1 (decisión 1). Sirve la web embebida y `GET /api/v1/panel` (llama a `panel_de`, el mismo productor que `--json`) y `GET /api/v1/salud`.
- **Recomendación sobre la web:** un `dist` ya compilado y versionado en `crates/tc2/web/dist/`, generado por una orden nueva `cargo xtask web` (`npm ci` + `vite build` con `package-lock.json`). `cargo build` no ejecuta Node, así que `--locked` y `xtask verificar --perfil completa` siguen siendo reproducibles sin Node. Encaja con el ADR, que ya dice «Node solo se usa en el `xtask` de construcción (F11-4)».
- Vite se configura con nombres fijos (`index.html`, `app.js`, `app.css`, sin hash en el nombre). Así la tabla de `include_bytes!` en Rust no cambia con cada build.
- Para la CI sin Node, una prueba Rust comprueba que `dist/manifiesto.json` (sha256 de cada fuente de `web/src` + `package-lock.json`, escrito por `xtask web`) coincide con las fuentes actuales. Detecta si alguien olvida recompilar. La recompilación de verdad con Node (dist idéntico byte a byte) va en un job aparte y opcional; no entra en la 132.
- **Troceo propuesto (sale de 60 min):**
  - **132a, servidor sin Vue, ~70 min:** puerto, `--puerto N`, `panel.json`, token, `Host`, navegador y una `index.html` mínima escrita a mano.
  - **132b, app Vue, ~60 min:** la app con las pestañas Dashboard y Planificación y el tema, `xtask web`, `dist` y el manifiesto.
  - Total de punta a punta: ~130 min.

## Qué se extiende y qué se crea
- **Se extiende** `panel/mod.rs` (`orden`): flags `--puerto N` y `--sin-navegador` (costura para las pruebas). El `uso("solo-json")` desaparece. `panel_de` no cambia.
- **Se extiende** `i18n/catalogo/panel.rs` (de la 130): «panel en <url>», «puerto N ocupado: <motivo>», «panel vivo reutilizado», «fuera de un proyecto».
- **Se crea** `panel/servidor.rs`: `bind("127.0.0.1:0")` o `N` (precedente `src/descarga.rs:418`); bucle de `accept` con un hilo por conexión y `Connection: close`; solo `GET`/`HEAD` (405 el resto), validación de `Host`/`Origin` y token; cabeceras CSP/nosniff/no-referrer del ADR («Modo lectura»). No hay servidor HTTP en el crate (grep de `TcpListener`). Sin `tiny_http` ni otra dependencia.
- **Se crea** `panel/web.rs`: `const FICHEROS: &[(&str, &[u8], &str)]` con `include_bytes!("../../web/dist/...")`. Precedente: `include_str!` en `seleccion/tabla.rs:13`.
- **Se crea** `panel/vivo.rs`: `panel.json` en `huella::en_comun(dir_comun)` (`huella.rs:159`, `git/estado.rs:78`) con `escritura::atomica` (`escritura.rs:34`), borrado al salir; reutiliza el panel vivo vía `/api/v1/salud` con `id` + `nonce`; token y nonce con `ring::rand::SystemRandom` (ya en el crate, `verificacion/ejecutar.rs:148`).
- **Se crea** `panel/navegador.rs`: `abrir(url)` con `cmd /c start ""` / `open` / `xdg-open`. No existe helper hoy.
- **Solo en la 132b:** `crates/tc2/web/` (`package.json`, `package-lock.json`, `vite.config.js`, `index.html`, `src/App.vue` con las dos pestañas, tema `prefers-color-scheme` + selector) y `dist/` versionado; `Orden::Web` en `xtask/src/main.rs`.
- **No se crea** `build.rs`.
- **Se aplaza** la caché por (sha de estado, sha de `develop`) de la decisión 5 del ADR hasta F11-5.

## Límites que cruza
- Contrato público: `tc2 panel [--puerto N] [--sin-navegador]`, `panel.json`, rutas `/api/v1/*`, `docs/referencia.md`.
- Dependencias: `panel::servidor` → `panel::panel_de` → `metricas`/`situacion`; `datos` no sabe de HTTP.
- Carriles de riesgo: `xtask/src/main.rs`; `.github/workflows/ci.yml` solo si se añade job de Node (no en la 132); `Cargo.lock` y `crates/tc2/Cargo.toml` no deberían cambiar; `.gitattributes` (`crates/tc2/web/dist/** -text`); el `Cargo.toml` del workspace no se toca.
- Orden: 130 en develop; `vivo.rs` + `servidor.rs` con `index.html` a mano (132a); `navegador.rs` + flags + i18n (132a); `web/` + `xtask web` + `dist` + manifiesto (132b); `docs/referencia.md`.

## La decisión de diseño que más me preocupa
- Dónde se genera la web y cómo se garantiza que `dist` corresponde a `web/src` sin Node en la CI. Propuesta: `dist` versionado + manifiesto de hashes comprobado en prueba Rust (detecta el olvido de recompilar, no la edición a mano).
- Posible choque con F2-1 «sin binarios en el repo» (`PLAN-TASKCODE-2.md:329`): el JS minificado es texto, pero generado.
- Descartada 1, `build.rs` con Node: rompe `cargo build --locked` sin Node.
- Descartada 2, Vue sin bundler: plantillas en DOM necesitan `new Function`, choca con la CSP sin `eval`; opción de reserva si se veta el `dist`.

## Suposiciones no verificadas
- Que `std::net` baste para cabeceras y concurrencia.
- Que `include_bytes!` dé el mismo sha256 con `autocrlf` distinto.
- Que token, `Host` y `panel.json` hagan falta ya en la 132 y no en F11-8.
- Las rutas de la 130 se leyeron en su worktree, no en `develop`.
