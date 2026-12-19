## Enfoque
`tc2 panel` es un módulo nuevo, `crates/tc2/src/panel/`, con un servidor HTTP síncrono sobre `std::net::TcpListener` en `127.0.0.1:0`. Sirve una app Vue ya compilada y embebida en el binario, y un único productor de datos, `panel::datos::calcular`, que alimenta a la vez `GET /api/v1/panel` y `tc2 panel --json` (F11-2). Ese productor compone lo que ya existe (`situacion`, `metricas::fuente`, `progreso`) sin recalcularlo.
La 129 deja fijados el contrato v1 de lectura y la costura de escritura de la TASK-223 (`POST /api/v1/acciones` + un puerto `Confirmador`), pero no la implementa. RR-04 no depende del token, sino del `Confirmador` y de la identidad de la persona.
La decisión que más preocupa: el token vive en `.git/taskcodetwo/panel.json`, que el agente puede leer. Por eso el token solo sirve para frenar a otros orígenes del navegador, y el ADR tiene que decirlo sin rodeos.

## Piezas y limites
- `panel::orden` + entrada en el `match` de `crates/tc2/src/lib.rs` — siguiendo el patrón de `orden_metricas`/`orden_tablero` — una orden más del despacho, sin binario aparte.
- `panel::datos` (contrato JSON v1, `version: 1`) — compone `situacion::calcular(&dyn Estado)`, `metricas::fuente::{abrir, filas}` (que ya leen la rama de estado o las carpetas 0.16 a través de `Fuente016`) y `progreso` — no se duplica la lectura de tareas ni el cálculo de coste: si falta un dato, se amplía el módulo dueño.
- `panel::servidor` — el único precedente es `TcpListener::bind("127.0.0.1:0")` en `descarga.rs:418` y `tests/comun/http_mock.rs` — no se copia el axum+tokio de Topoplanet, porque tc2 es síncrono (`ureq` bloqueante) y no tiene runtime async.
- `huella::FICHERO_PANEL = "panel.json"` dentro de `CARPETA_COMUN` — se extiende `huella.rs` (donde viven `estado.lock`, `identidad.yml`, `sincronizacion`) — guarda url, puerto, pid y token. El segundo arranque comprueba el pid y hace `GET /api/v1/salud` con el token: si responde, reutiliza; si no, sustituye.
- `web/panel/` (Vue) + `dist/` embebido con `include_bytes!` — del visor F10-15 no hay código que aprovechar (Fase 10 descartada), solo la idea de "app embebida + token" — la compilación con Node la hace `xtask`, no `cargo build`.
- `Confirmador` (trait; producción con Windows Hello, pruebas con un doble) — solo como puerto en la 223. Las acciones llaman a las mismas `plan::orden_approve` y `terminar::orden` mediante `transicion`/`con_plataforma` de `lib.rs`, sin vía paralela.

## Orden de construccion
1. ADR (129): contrato v1, puerto libre y `panel.json`, y un modelo de seguridad en dos capas (token frente a orígenes; `Confirmador` + identidad de persona frente al agente, para la 223).
2. `panel::datos` y `tc2 panel --json`, sin servidor (F11-2, F11-3).
3. `panel::servidor` + `panel.json` + `GET /api/v1/{panel,salud}` + estáticos embebidos (F11-4).
4. Pestañas Vue sobre el contrato (F11-5 a F11-7).
5. TASK-223: `POST /api/v1/acciones` (lote de ids, una sola confirmación, N transiciones) detrás de `Confirmador`.

## Alternativa descartada
- HTML generado en el servidor sin JS, como Topoplanet (`pagina.rs`) — choca con la decisión de Vue del 2026-12-17 y con la bandeja de selección múltiple de la 223. Se conservan los bloques y cifras de `calculos.rs` como referencia de paridad.
- Vista en la plataforma o página estática generada — no puede tener botones con confirmación local, y sus datos se quedan viejos.

## Desacuerdos previstos
- Riesgos — si el token basta para las acciones — no: el agente lo lee de `.git/taskcodetwo/`. Lo que impide al agente actuar es la confirmación fuera de banda (Windows Hello). El token solo protege frente a DNS rebinding y otras pestañas.
- Dominio — el título y el criterio de la 129 dicen "solo lectura" — el ADR deja la v1 en solo lectura y documenta la escritura de la 223 como extensión v1.1 del mismo servidor.
- Rendimiento — recalcular en cada GET lee todos los `tarea.md` y lanza `git log` — cachear por (sha de la rama de estado, sha de `develop`) en memoria.

## Suposiciones no verificadas
- `approve` exige un commit con firma verificada de la persona (F1-5, P3): el servidor tendría que firmar con la clave de la persona — mirar `plan/aprobar` y F1-6.
- `finish` desde el panel necesita la credencial de la persona en el proceso, y choca con D2a de F1-16 (`lote::con_credencial_de_persona`) si se modela como lote.
- Windows Hello desde Rust necesita el crate `windows` (UserConsentVerifier) — validar contra la política de dependencias de F1-14; en macOS y Linux falta equivalente.
- `metricas::fuente::filas` da coste y horas por tarea suficientes para F11-3 — comprobar contra `calculos.rs` de Topoplanet.
- `situacion::calcular` funciona sobre `Fuente016` igual que sobre la rama de estado.
