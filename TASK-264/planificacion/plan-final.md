# Plan — TASK-264: Panel: tres familias de pestanas Informacion, Trabajo y Accion

(Respuesta del unico rol, arquitectura, publicada con tc2 plan guardar; sin unificador: el plan senala lo que el rol no cubrio.)

## Enfoque propuesto

Duracion estimada: 75 min

**Idea.** Es la pieza 1 del ADR F11-2 (alternativa B, «tres `tablist` con
cabecera, color e icono propios»). La garantía sigue siendo la del servidor;
el panel solo **hace visible** la separación. El cambio cruza tres capas y se
construye en este orden, cada paso apoyado en lo que ya hay:

1. **Front: el código de Acción en un chunk aparte (diferido).** La app Vue
   (`crates/tc2/web/src`) pasa de dos pestañas planas (`App.vue:49-66`) a tres
   familias. Información y Trabajo viven en el bundle principal (`app.js`);
   Acción vive **entera** (su cabecera, su `tablist` y su contenido) en un
   módulo `web/src/accion/index.js` que `App.vue` solo carga con
   `defineAsyncComponent(() => import("./accion/index.js"))` y que solo pinta
   con `v-if="panel?.modo === 'trabajo'"`. Como ese `v-if` no se cumple en
   lectura, el cargador nunca se llama: ni nodo en el DOM ni petición del
   chunk. `vite.config.js` ya está preparado: `chunkFileNames:
   "app-[name].js"` (`:29`) da `app-accion.js` y `modulePreload: false`
   (`:24`) evita que `index.html` lo precargue. No se toca la configuración de
   Vite (el nombre exacto del chunk se comprueba tras `cargo xtask web` y es
   el que entra en la tabla del paso 2).
   - El modo se lee de `panel.modo` del contrato v1, que ya existe
     (`datos.rs:33`, `:37`; el servidor lo pone a `trabajo` en
     `servidor.rs:544-546`). Sin datos (error o carga) se trata como lectura:
     por defecto, sin Acción.
   - Del chunk salen dos componentes (`Nav` y `Contenido`) desde el mismo
     módulo: los dos cargadores importan `./accion/index.js`, así que el
     navegador descarga **un** fichero y la familia Acción ocupa los mismos
     dos sitios que las otras (fila de familias arriba, marco de contenido
     abajo).

2. **Servidor: el chunk de Acción no se sirve en lectura.** `web.rs` separa la
   tabla cerrada en dos constantes del mismo tipo `Recurso`: `RECURSOS`
   (`/`, `/app.css`, `/app.js`, como hoy) y `RECURSOS_TRABAJO`
   (`/app-accion.js`). `buscar(ruta)` pasa a `buscar(ruta, trabajo: bool)` y
   solo mira la segunda tabla si `trabajo`. Su único llamador,
   `servidor.rs:566`, pasa `ctx.trabajos.is_some()` (la misma señal de modo
   que ya usan `:506` y `:544`). En lectura, `GET /app-accion.js` da **404**
   como cualquier ruta fuera de la tabla. La rama de métodos
   (`servidor.rs:495-515`: 403 sin `Origin`, 405 con `Allow: GET, HEAD` en
   lectura) **no cambia**: el criterio 2 se cumple hoy y la tarea lo blinda
   con más casos (ruta del chunk incluida).

3. **Cómo se ve: diferencia «súper clara» (decisión tomada, ver abajo).**

   - **Tres columnas de familia** en una banda bajo la cabecera, cada una con
     barra superior de 4 px de su color, **icono SVG en línea**, nombre en
     negrita, una línea que dice qué se hace ahí y, debajo, sus pestañas
     (`role="tablist"` con `aria-labelledby` a la cabecera de la familia):
     - **Información** — azul (`--acento` actual: `#0969da` / `#58a6ff`),
       icono de ojo, «Ver el proyecto · solo lectura». Pestaña: Dashboard.
     - **Trabajo** — violeta (`#8250df` / `#a371f7`), icono de actividad
       (pulso), «Seguir el trabajo en curso · solo lectura». Pestaña:
       Planificación (el ADR la lleva a Trabajo > Planificación por persona,
       «Cómo cambian», TASK-134).
     - **Acción** — ámbar (`#bc4c00` / `#f0883e`), icono de rayo, «Decidir ·
       cambia el proyecto». Pestaña: Bandeja.
   - **Marco del contenido** con el color de la familia activa: borde
     izquierdo de 4 px y una franja «icono Familia › Pestaña», para que la
     familia se vea también al desplazarse. En Acción la franja lleva además
     el aviso fijo «Lo que pulses aquí cambia el proyecto; cada decisión pide
     tu confirmación con Windows Hello».
   - **Distintivo de modo** en la cabecera: «Modo lectura» / «Modo trabajo»
     (de `panel.modo`). En lectura el distintivo no nombra la familia Acción
     ni lleva nodos suyos; su `title` dice que para decidir se abre
     `tc2 panel --trabajo`.
   - El color **nunca va solo** (WCAG 1.4.1): icono + nombre + la línea
     «solo lectura / cambia el proyecto». Los seis colores dan contraste ≥ 4,5
     sobre el fondo de su tema (claro `#ffffff`, oscuro `#0d1117`). Iconos
     en SVG en línea, sin emojis ni ficheros: la CSP `default-src 'self'`
     (`servidor.rs:422`) no cambia.
   - **Por qué así**: Carlos pide la diferencia «súper clara»
     (decisión 8 del ADR). Tres señales independientes (posición, color con
     icono y texto explícito de qué hace la familia) más el marco del
     contenido hacen que nunca se esté «en Acción sin saberlo». El ámbar, no
     el rojo, porque el rojo ya significa error y la familia no es un
     peligro sino un sitio donde se decide. Columnas en fila y no una barra
     lateral porque hoy hay una pestaña por familia y la barra lateral
     restaría ancho a las diez vistas de la TASK-133.

4. **Contenido de Acción en esta tarea: la Bandeja, aún sin botones.** Lista
   de solo lectura de `pendiente_de_ti[]` (campo que ya da el contrato,
   `datos.rs:122`, adenda TASK-244): ID, título y puerta, con el texto «Los
   botones de decisión llegan con la TASK-268». Motivo: el chunk necesita
   contenido real para demostrar el diferido, y la bandeja es lo primero que
   la pieza 2 pone en Acción (N5). No se añade el botón del lote de
   `approve` (es de N5) ni ningún `fetch` de escritura: ninguna función que
   aún no tiene uso (Regla 4D, Diluvio).

5. **Textos y documentación.** `i18n.js` gana los textos es/en de familias,
   descripciones, distintivo y aviso (un solo origen de textos; las claves de
   Acción en el bundle principal son texto, no código de escritura).
   `i18n/catalogo/panel.rs:9` (ayuda de `tc2 panel`) cambia «página con
   Dashboard y Planificación» por las tres familias y que Acción solo existe
   con `--trabajo`; `docs/referencia.md` y `.en.md` se regeneran con
   `TC2_ESCRIBIR_REFERENCIA=1 cargo test -p tc2 --test referencia`.

6. **Construcción y evidencia.** `cargo xtask web` regenera `web/dist`
   (incluido `app-accion.js` y `manifiesto.json`, que ya lista todo `dist`,
   `distribucion/src/manifiesto.rs:69-80`). Tras los tests, evidencia
   ejecutada con el navegador (Chrome DevTools MCP) para el `## Resultado`:
   en `tc2 panel` (lectura), `document.getElementById("familia-accion") ===
   null` y la lista de peticiones sin `app-accion.js`; en
   `tc2 panel --trabajo`, el nodo existe y el chunk se pide una vez. Más dos
   capturas (lectura y trabajo) para que Carlos juzgue «súper clara».

**Definición que usan los criterios.** «Control que cambia estado» = un
control cuya acción hace una petición que no es `GET`/`HEAD` o lanza una
orden. Pestañas, tema y filtros (los de la TASK-133) cambian la vista, no el
proyecto, y están permitidos en Información y Trabajo.

**Ficheros previstos**

| Fichero | Qué |
|---|---|
| `crates/tc2/web/src/App.vue` | Tres familias, distintivo de modo, carga diferida de Acción con `v-if` por `panel.modo` |
| `crates/tc2/web/src/Familia.vue` (nuevo) | Cabecera de familia (icono, nombre, descripción) + su `tablist`; la usan las tres |
| `crates/tc2/web/src/Marco.vue` (nuevo) | Marco del contenido con el color y la franja «Familia › Pestaña» |
| `crates/tc2/web/src/familias.js` (nuevo) | Tabla única de las tres familias: clave, variable de color y trazo SVG del icono |
| `crates/tc2/web/src/accion/index.js` (nuevo) | Exporta `Nav` y `Contenido`; único punto de entrada del chunk |
| `crates/tc2/web/src/accion/Nav.vue`, `accion/Contenido.vue` (nuevos) | Familia Acción con `id="familia-accion"` literal; Bandeja de solo lectura |
| `crates/tc2/web/src/Dashboard.vue`, `Planificacion.vue` | Sin cambio de contenido (TASK-133 y 134 los rehacen); solo quedan dentro de su marco |
| `crates/tc2/web/src/i18n.js`, `estilos.css` | Textos es/en; variables `--informacion`, `--trabajo`, `--accion` en los tres bloques de tema (`estilos.css:3-30`) |
| `crates/tc2/web/dist/*` | Regenerado por `cargo xtask web` (nuevo `app-accion.js`) |
| `crates/tc2/src/panel/web.rs` | `RECURSOS_TRABAJO`, `buscar(ruta, trabajo)`, tests del bundle |
| `crates/tc2/src/panel/servidor.rs` | `:566` pasa el modo; tests unitarios de `responder` |
| `crates/tc2/tests/panel_servidor.rs` | Amplía `solo_get_y_head` (`:632`); test nuevo con servidor real en los dos modos; `:369` y `:792` revisados |
| `crates/tc2/src/i18n/catalogo/panel.rs`, `docs/referencia.md`, `docs/referencia.en.md` | Ayuda de `tc2 panel` y su regeneración |

No se toca: contrato v1 (sin campo nuevo), rutas de la API, `accion.rs`,
`trabajo.rs`, `vivo.rs`, `vite.config.js`, `package.json` (sin dependencias
nuevas).

## Reutilizacion (Regla 4D)

Se reutiliza (buscados todos los usos antes de proponer nada nuevo):

- `panel/servidor.rs:495-515` — la rama de métodos: 403 sin `Origin` y 405
  con `Allow: GET, HEAD` en lectura. Es la garantía del criterio 2 y no se
  cambia; solo se prueban más casos.
- `panel/web.rs:21` (`RECURSOS`) y `:28` (`buscar`) — la tabla cerrada se
  parte en dos constantes **del mismo tipo** `Recurso` (`:16`), no en un
  mecanismo nuevo. Usos de `buscar`: uno solo, `servidor.rs:566` (comprobado
  con búsqueda en `crates/`). Usos de `RECURSOS`: solo los tests de `web.rs`
  (`:69`, `:71`, `:102`, `:142`), que pasan a recorrer las dos tablas.
- `ctx.trabajos.is_some()` — la señal de modo que ya usan `servidor.rs:506`
  y `:544`; no se crea otra bandera.
- `panel.modo` del contrato (`datos.rs:33`, `:37`, `:101`; lo fija
  `servidor.rs:545`) — la app decide con él; no hace falta campo nuevo.
- `pendiente_de_ti[]` (`datos.rs:122`, `:519`) — contenido de la Bandeja.
- `vite.config.js:24` (`modulePreload: false`) y `:29`
  (`chunkFileNames: "app-[name].js"`) — el diferido sale sin tocar la
  configuración.
- `distribucion::manifiesto::calcular` (`crates/distribucion/src/manifiesto.rs:69`)
  — ya recorre todo `dist`; cubre el chunk nuevo sin cambio.
- `web.rs:90` (`el_dist_y_la_tabla_tienen_los_mismos_ficheros`) — ya
  detecta un chunk que Vite emita sin entrar en la tabla; se adapta a las dos.
- `web.rs:114` (`la_app_trae_las_pestanas_y_el_tema`) — se amplía a las
  familias en vez de escribir otro test de bundle.
- `tests/panel_servidor.rs:632` (`solo_get_y_head`) — se amplía (más rutas y
  métodos), no se duplica.
- `estilos.css:3-30` (variables de tema) y `i18n.js` (`TEXTOS`) — se añaden
  claves al mismo sitio.

Se crea nuevo, y por qué no sirve lo que hay:

- `Familia.vue`, `Marco.vue` y `familias.js`: no existe ningún componente de
  cabecera de grupo; hoy las pestañas son dos `<button>` sueltos en
  `App.vue`. Uno genérico para las tres familias evita triplicar la cabecera
  (Duplicación).
- `accion/` (`index.js`, `Nav.vue`, `Contenido.vue`): tiene que ser un
  módulo aparte para que Vite lo emita como chunk propio; si viviera en
  `App.vue` el criterio 1 sería imposible.
- `RECURSOS_TRABAJO`: hace falta una lista de lo que solo se sirve con
  `--trabajo`; es una segunda constante del tipo existente, no un tipo nuevo.

Nombres comprobados sin homónimos con otro significado: `familia`/`Familia`
y `RECURSOS_TRABAJO` no aparecen en `crates/tc2/src/panel` ni en `web/src`.

## Lo que el rol no cubrio

Esta tarea se planificó con un solo rol (arquitectura); no se miró:

- **Cómo se prueba (rol de testing).** El plan de pruebas de abajo es la
  propuesta del arquitecto, sin revisión de un rol de testing. Contra los
  criterios: el 1 se prueba de forma estructural (bundle + servidor) y con
  evidencia manual en navegador, **no** con un test automático de DOM en un
  navegador: el repo no tiene infraestructura para ello (sin Playwright,
  jsdom ni vitest en `crates/` ni en `web/package.json`) y la suite E2E con
  familias es la TASK-136 («Acción ausente en lectura, DOM y 405», ADR
  F11-2, «Cómo cambian»). Quien apruebe debe aceptar que «no aparece en el
  DOM» se demuestra por construcción (el bundle servido en lectura no
  contiene el marcado de Acción y el chunk da 404) más la captura manual.
- **Por dónde se rompe (rol de riesgos).** Solo se listan los riesgos que se
  ven desde la arquitectura; no hay análisis de ataque al diferido (p. ej.
  qué hace una página de otro puerto con la cookie; eso es C4 de la pieza 4
  y no lo toca esta tarea).
- **Reglas de negocio (rol de dominio).** Qué vistas van en cada familia se
  toma del ADR tal cual (Dashboard → Información; Planificación → Trabajo;
  Bandeja → Acción). No se ha revisado si «Tareas en curso» o «Actividad del
  agente» deben existir ya en Trabajo: el ADR las asigna a otras tareas (N8,
  TASK-134) y aquí no se crean pestañas vacías.

## Riesgos aceptados y que los contiene

| Riesgo | Contención |
|---|---|
| Vite 8 (rolldown) parte el código compartido (`Familia.vue`) en un tercer chunk o nombra el de Acción de otra forma | `el_dist_y_la_tabla_tienen_los_mismos_ficheros` falla si hay un fichero fuera de las tablas; un chunk compartido va a `RECURSOS` y el test del criterio 3 comprueba que no escribe |
| La ocultación en el front se toma por garantía | El plan y la ayuda dicen que la garantía es el 405 del servidor y el 404 del chunk; el `v-if` es la parte visible |
| Si `/api/v1/panel` falla en modo trabajo no aparece Acción | Aceptado: por defecto sin Acción; el error ya se pinta («No se pudo leer el panel»). Recargar lo arregla |
| Los textos de Acción viajan en `app.js` (en `i18n.js`) | Aceptado: es texto, no código; el criterio habla del DOM y del código. El test busca el marcador `familia-accion`, no textos |
| Las mutaciones del front exigen regenerar `dist` (Node) | Se documenta en el plan de pruebas; `el_manifiesto_coincide_con_las_fuentes_y_el_dist` (`web.rs:170`) impide olvidarlo |
| Conflictos con TASK-133 y 134, que reescriben `Dashboard.vue` y `Planificacion.vue` | Dependen de N1 (ADR, «Cómo cambian»): llegan después; esta tarea no toca su contenido |
| `app.css` lleva los estilos de Acción también en lectura (`cssCodeSplit: false`, `vite.config.js:23`) | Aceptado: CSS no es código ni DOM; cambiarlo partiría la CSS y la tabla sin ganancia |

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):

Los que leen `dist` se ejecutan tras `cargo xtask web`. Para cada mutación del
front: aplicar en `web/src`, `cargo xtask web`, ejecutar el test, comprobar que
falla, revertir y regenerar. Una sola ejecución de `cargo` a la vez, con
`target` propio de la tarea (memoria «no solapar verificaciones»).

**Criterio 1 — Acción no aparece en el DOM ni se descarga en modo lectura**

1. `web.rs` · `la_app_trae_las_familias_y_el_tema` (amplía `:114`): `app.js`
   contiene `familia-informacion`, `familia-trabajo`, `pestana-dashboard`,
   `pestana-planificacion` y la ruta `app-accion.js` (prueba del `import()`),
   y **no** contiene `familia-accion` ni `pestana-bandeja`; el chunk de
   `RECURSOS_TRABAJO` sí los contiene; `index.html` no nombra el chunk (sin
   precarga). Mutación: importar `accion/index.js` de forma estática en
   `App.vue` → el marcado de Acción entra en `app.js` y desaparece el chunk →
   falla.
2. `servidor.rs` (unitario) · `el_chunk_de_accion_solo_se_sirve_en_trabajo`:
   `responder` en lectura, `GET /app-accion.js` con token → 404; en trabajo →
   200 con MIME JS. Mutación: `web::buscar(ruta, true)` en `:566` → 200 en
   lectura → falla.
3. `tests/panel_servidor.rs` · `accion_no_se_descarga_en_lectura` (servidor
   real, los dos modos): en `tc2 panel`, `GET /` y `GET /app.js` 200 y
   `GET /app-accion.js` 404; en `tc2 panel --trabajo`, el chunk 200.
   Mutación: la misma que el 2, sobre el binario → falla (prueba que el
   cableado real usa el modo, no solo la función).

**Criterio 2 — En lectura sigue el 405 a todo lo que no sea GET/HEAD**

1. `tests/panel_servidor.rs` · `solo_get_y_head` (amplía `:632`): métodos
   `POST, PUT, DELETE, PATCH, OPTIONS, TRACE, FOO` y `get` en minúsculas,
   sobre las rutas `/`, `/app.js`, `/app-accion.js`, `/api/v1/panel`,
   `/api/v1/trabajos` y `/no-existe`, con `Origin` propio → 405 con
   `Allow: GET, HEAD`; sin `Origin` → 403. Mutación: en `servidor.rs:495`
   aceptar `OPTIONS` como lectura (`|| p.metodo == "OPTIONS"`) → falla.
2. `servidor.rs` (unitario) · `en_lectura_todo_lo_que_no_es_get_head_da_405`:
   el mismo barrido sobre `responder` con el contexto de lectura y la
   comprobación de que el doble `Apunta` no recibe nada. Mutación: en la
   rama `(None, _, _)` de `:512` servir el recurso de la tabla en vez de 405
   → falla. (Es barato y localiza el fallo sin arrancar el binario.)

**Criterio 3 — Información y Trabajo no tienen controles que cambien estado**

1. `web.rs` · `lo_que_se_sirve_en_lectura_no_escribe`: para cada JS de
   `RECURSOS` (todo lo que se sirve sin `--trabajo`, que es Información,
   Trabajo y lo compartido): sin `method:`, sin `/api/v1/trabajos`, sin
   `XMLHttpRequest`, `sendBeacon`, `WebSocket` ni `EventSource` (medido hoy en
   `dist/app.js`: 0 de cada uno; un único `fetch(`, el `GET` de
   `/api/v1/panel`). Mutación: añadir en `Planificacion.vue` un botón con
   `fetch("/api/v1/trabajos", { method: "POST" })` → falla.
2. `web.rs` · `solo_accion_puede_escribir` (sobre las fuentes): ningún
   fichero de `web/src` fuera de `web/src/accion/` contiene `method` ni
   `/api/v1/trabajos`. Da el fallo en la fuente aunque no se haya regenerado
   `dist`, y fija la regla para las TASK-133 y 134. Mutación: la misma en
   `Dashboard.vue` → falla.

Total: 7 tests (3 + 2 + 2), dentro del presupuesto.

Evidencia manual (no es test, va al `## Resultado`): DOM y peticiones de red
en los dos modos con Chrome DevTools, y dos capturas.

## Lo que necesita decision de una persona

**El checkpoint humano es obligatorio**: este plan no vale hasta que Carlos lo
apruebe con `tc2 approve`. No quedan preguntas abiertas; estas decisiones se
toman por defecto (recomendadas) y Carlos puede cambiarlas al aprobar:

1. **Forma de la diferencia**: tres columnas de familia con barra de color,
   icono y la línea «solo lectura / cambia el proyecto», marco del contenido
   con el color de la familia, aviso fijo en Acción y distintivo de modo en la
   cabecera.
2. **Colores e iconos**: Información azul con ojo, Trabajo violeta con pulso,
   Acción ámbar con rayo (ámbar y no rojo, porque el rojo ya es error).
3. **Contenido de Acción en esta tarea**: Bandeja de solo lectura con
   `pendiente_de_ti[]`; los botones llegan con la TASK-268 (N5).
4. **Planificación pasa a Trabajo** (ADR, TASK-134), Dashboard queda en
   Información.
5. **«No aparece en el DOM»** se demuestra por construcción (bundle y 404 del
   chunk) más evidencia manual; el test de DOM en navegador queda para la
   TASK-136.

## Troceo

Pasa de 60 min (75). **Recomendación: no trocear.** Motivo: los tres
criterios se sostienen juntos. Si se separa el front (chunk diferido) del
servidor (tabla `RECURSOS_TRABAJO`), en medio queda un `dist` con un chunk que
o bien no está en la tabla (falla `el_dist_y_la_tabla_tienen_los_mismos_ficheros`
y en trabajo Acción no carga) o bien se sirve en lectura (incumple el
criterio 1). El cambio de servidor es de pocas líneas (`web.rs` y una llamada
en `servidor.rs:566`) y no justifica una tarea propia; el grueso es el front,
que es una sola pieza. Partirlo añadiría una ronda de revisión y un `finish`
más sin reducir riesgo.
