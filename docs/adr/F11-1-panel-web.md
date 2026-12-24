# ADR F11-1 — Panel web de tc2: servidor síncrono embebido en `tc2 panel`, en `127.0.0.1:0`, con página Vue compilada dentro del binario, un único productor de datos (`panel::datos`) y contrato JSON v1; modo lectura sin endpoints de escritura y modo trabajo como extensión con garantía propia

- Estado: **aceptada** (2026-12-20)
- Tarea: TASK-129
- Plan: [F11-1](../plan/PLAN-TASKCODE-2.md) (Fase 11, líneas 478-485)
- Requisitos: RR-04 (la persona aprueba y cierra; el agente no), RR-01 (lo hace el CLI, sin tokens del agente); en lo que toca, RR-19 (progreso y estimación) y RF-15 (acierto)
- Depende de: [ADR F1-1](F1-1-carpeta-fija-y-rama-de-estado.md) (rama de estado), [ADR F1-2](F1-2-escrituras-atomicas-ids-y-toma.md) (punto único de escritura, `estado.lock`), [ADR F1-6](F1-6-identidades-agente-revisor-persona.md) (identidades, D4a/D4b), [ADR F1-8](F1-8-seguridad-modelo-de-amenazas.md) (amenazas), [ADR F1-12](F1-12-actualizacion-entre-versiones.md) (huella en `.git/taskcodetwo/`), [ADR F1-17](F1-17-progreso-y-estimacion.md) (progreso)
- Lo recibe: TASK-223 (panel de trabajo), y F11-2..F11-8 del plan
- Decide: Carlos, el 2026-12-19 («lo recomendado»): ADR entero sin trocear; garantía RR-04 de la 223 con la opción (a); la 129 cumple «no escribe nada» en modo lectura y el modo trabajo queda como extensión con garantía propia; los proyectos 0.16 son de solo lectura; el panel como gestor de tareas queda recogido como dirección (sección propia)

## Contexto

El enunciado pide que `tc2 panel` sirva una página Vue en un puerto local, con
los mismos bloques y estadísticas que el panel de Topoplanet (decisión de
Carlos de 2026-12-01), sin puerto fijo (reformulación de 2026-12-17) y antes de
la 2.0.0. Hay que decidir cómo se sirve, de dónde salen los datos, qué
contrato recibe la página, qué seguridad tiene y cómo se reparten los puertos
entre proyectos.

Hechos comprobados en el código (rutas bajo `crates/tc2`):

- tc2 es síncrono y **no tiene servidor HTTP**. Solo hay `TcpListener` en una
  prueba de descarga (`src/descarga.rs:418`, `bind("127.0.0.1:0")`) y en los
  dobles de tests (`tests/comun/http_mock.rs:96` y `:109`; queda uno en línea
  en `tests/git_push.rs:277`). Precedente de puerto libre, no de servidor.
- Los datos ya tienen dueño: `situacion::calcular(&dyn Estado)`
  (`src/situacion.rs:147`) da fichas, orden, listas, en marcha y roadmap;
  `metricas::fuente::filas(&dyn Estado, proyecto)` (`src/metricas/fuente.rs:151`)
  da una `Fila` por tarea (tiempos, rondas, hallazgos, tokens por las cinco
  fases de `FASES_TOKENS`, `src/metricas/fila.rs:40`); `metricas::fuente::abrir`
  (`:104`) abre el estado y `progreso::calculo::calcular`
  (`src/progreso/calculo.rs:42`) da el progreso de una tarea en curso.
- `Fuente016` (`src/metricas/fuente.rs:48`) implementa el rasgo `Estado`
  (`:61`): lo que lee `situacion::calcular` y `filas` sobre la rama de estado
  se puede leer también de las carpetas de la 0.16. Que **el resultado sea
  equivalente** con `Fuente016` no está verificado (ver «Suposiciones»).
- La carpeta propia del proyecto está en el directorio común de git
  (`huella::CARPETA_COMUN`, `src/huella.rs:60`; resuelta en `:111`), con el
  cerrojo `estado.lock` (`:63`) y `identidad.yml` (`:66`). Es común a todos los
  worktrees del clon.
- **No existe en el repo ninguna tabla de precios.** F8-1 (`metricas`) mide
  tokens por fase, no dinero, y `Fila` no distingue entrada, salida y caché.
  El `precios.toml` de Topoplanet (`sonnet = 0.50`, `opus = 0.85`, US$ por
  millón de tokens sumando entrada, caché y salida) es propio de aquel panel.

## Alternativas

| Alternativa | Descripción | Veredicto |
|---|---|---|
| **A. Servidor embebido en `tc2 panel`** | El propio ejecutable abre un `TcpListener` síncrono (`std::net`, sin runtime asíncrono) en `127.0.0.1:0`, sirve la página Vue compilada (embebida con `include_bytes!`) y el JSON de `panel::datos`. | **Elegida.** Una sola pieza instalada (RR-01, F1-14), datos en vivo, sin Node ni red para el usuario. |
| **B. Página estática generada** | `tc2 panel --html` escribe un `.html` con los datos incrustados; se abre con `file://`. | Descartada como panel; **se conserva `tc2 panel --json`** (misma salida que el endpoint). Un fichero estático envejece al instante, no refresca y obliga a escribir en el árbol de trabajo; el modo trabajo (TASK-223) no cabe. |
| **C. Vista en la plataforma** | Pestaña o Pages de GitHub/GitLab con los datos. | Descartada. Exige publicar el estado fuera de la máquina (conflicto con F1-8), depende de la red y de cada plataforma (F1-13) y no ve la rama de estado sin subirla ni los proyectos 0.16 locales. |
| **D. HTML sin JS al estilo Topoplanet** | El servidor pinta la página completa (`pagina.rs` de Topoplanet) con `<meta http-equiv="refresh">` cada 60 s y el tema por `prefers-color-scheme`. | Descartada como forma, **aprovechada en el fondo** (lectura en cada carga, 127.0.0.1, refresco 60 s, tema claro/oscuro, sin recursos externos). El enunciado y la reformulación de 2026-12-17 piden Vue; la página HTML regenerada no admite filtros por persona e hito (F11-5), pestañas (F11-6/F11-7) ni los lotes de la 223 sin reescribirla. |

## Decisión

1. **`tc2 panel` sirve una aplicación Vue ya compilada y embebida**, con un
   servidor síncrono sobre `std::net` en `127.0.0.1`. Node solo se usa en el
   `xtask` de construcción (F11-4); quien instala el binario no lo necesita ni
   necesita red. Si resultara que `std::net` no basta (cabeceras, conexiones
   concurrentes), la elección de una biblioteca HTTP síncrona mínima se decide
   en F11-4 con su ADR corto; el axum + tokio de Topoplanet no encaja en un tc2
   síncrono.
2. **Un único productor de datos**: el módulo nuevo `panel::datos` compone
   `situacion`, `metricas::fuente` y `progreso::calculo` y devuelve el objeto
   del contrato. **`GET /api/v1/panel` y `tc2 panel --json` llaman a la misma
   función** y serializan el mismo valor. Si falta un dato, se amplía el
   módulo dueño; el panel no recalcula (Regla 4D, Duplicación).
3. **Dos modos con garantías distintas** (sección Seguridad): *lectura* es lo
   que entrega la TASK-129 y las tareas F11-2..F11-8; *trabajo* es una
   extensión posterior (TASK-223) con su propia garantía, **no** una ampliación
   inocua del modo lectura.
4. **Sin puerto fijo**: `127.0.0.1:0` y `panel.json` en la carpeta común.
5. **Caché en memoria** por (sha de la rama de estado, sha de `develop`): un
   `GET` repetido no relee todos los `tarea.md` ni relanza `git log`; se
   invalida cuando cambia cualquiera de los dos.

## Contrato JSON v1

Raíz: `{"version": 1, ...}`. Un cambio incompatible sube `version` y el
servidor entrega las dos mientras dure la transición; campos nuevos opcionales
no la suben. Cada campo tiene **un módulo dueño**; `panel::datos` solo los
reúne. Fechas en ISO-8601 UTC; tiempos en minutos enteros; dinero en US$ con el
indicador de si es exacto o estimado.

| Campo | Contenido | Módulo dueño |
|---|---|---|
| `version` | `1` | `panel::datos` (constante) |
| `proyecto` | `{id, nombre, formato}`; `formato` es `"2.0"` o `"0.16"` | `huella` / `metricas::fuente` (`abrir`) |
| `generado` | instante del cálculo, sha de la rama de estado y sha de `develop` (la clave de la caché) | `panel::datos` |
| `modo` | `"lectura"` o `"trabajo"` | `panel` (servidor) |
| `tareas[]` | `id`, `titulo`, `estado`, `hito`, `persona` (`@login`, heredado o `null`), `dependencias`, `rama`, `en_pausa`, `ultima_transicion`, `carril` | `situacion::Ficha` y `Situacion` (`src/situacion.rs:20`, `:120`); `persona` por `situacion::quien` (`:106`); `carril` por `metricas::fila::Fila` (`src/metricas/fila.rs:50`), que es quien lo tiene |
| `por_estado[]` | `{estado, n}` en el orden de las cinco etapas | derivado de `tareas[]` en `panel::datos` (una pasada, sin otra lectura) |
| `en_marcha[]`, `listas[]`, `siguiente` | ids en el orden de trabajo | `Situacion::en_marcha`, `Situacion::listas` (`src/situacion.rs:134`, `:132`) |
| `bloqueadas[]` | `{id, titulo, falta}` con lo que impide empezar | `Situacion::orden` (atascadas, `grafo::Orden`, `:130`) para los ciclos; `falta` (dependencias sin terminar de cada tarea) no existe hoy: F11-2 amplía `situacion`, su dueño, en vez de calcularlo en `panel::datos` |
| `hitos[]` | orden del roadmap, `codigo`, `titulo`, totales y terminadas | `Situacion::hitos` (`:128`); totales por `panel::datos` |
| `metricas[]` | por tarea: `total_min`, `diseno_min`, `curso_min`, `revision_min`, `rondas`, `hallazgos`, `tokens` por fase (`diseno`, `implementacion`, `revision`, `verificacion`, `operaciones_git`), `dia_cierre`, `version_cierre`, `a_la_primera`, `duracion` | `metricas::fila::Fila` (`src/metricas/fila.rs:50`) vía `metricas::fuente::filas` |
| `progreso[]` | de las tareas en curso o en revisión: fase, transcurrido, lo que falta, nivel y `n` | `progreso::calculo::calcular` (`src/progreso/calculo.rs:42`) y `estimacion` de la tarea (F1-17) |
| `coste` | por tarea: `modelo`, `tokens`, `usd`, `exacto` (booleano) y `fuente_tarifa`; total y medio por terminada | `metricas` (F11-3 lo añade con la tabla de tarifas; hasta entonces el campo falta, no vale 0) |
| `por_dia[]` | tareas cerradas y coste por día, con acumulados | `panel::datos` sobre `Fila::dia_cierre` y `coste` |
| `horas[]` | por tarea con las dos cifras: estimada y real, y desviación | `estimacion` (F1-17) y `Fila::total_min` |
| `ritmo` | cerradas en 7 días entre 7, y días restantes (`null` si el ritmo es 0) | `panel::datos` |
| `avisos[]` | lectura: `ilegibles` (carpetas de `tarea.md` que no se entienden), `roadmap_roto`, avisos del orden, hallazgos de forma | `Situacion::ilegibles`, `Situacion::roadmap_roto` (`:126`, `:141`), `grafo::Orden` |
| `bandeja[]` | solo en modo trabajo (TASK-223): tareas en `approve` y en `merge-pr`, con el hash de lo mostrado | `panel::acciones` (TASK-223) |

Reglas del contrato:

- **Lo que no se sabe no se inventa**: sin tarifa, `usd` es `null`; sin ritmo,
  no hay fechas ni «días restantes»; sin muestras, el progreso dice `sin-datos`
  como F1-17.
- **Lo que nunca sale** (ver Seguridad): tokens, identidades, rutas de clave.
- Un campo nuevo exige nombrar su módulo dueño en este ADR o en una adenda.

## Bloques del panel de Topoplanet

Referencia: `herramientas/panel` de Topoplanet (`src/pagina.rs`, `src/calculos.rs`,
`src/lectura.rs`, `precios.toml`; TASK-024a de Topoplanet). Bloques que pinta
(pagina.rs:217 a :520):

| Bloque de Topoplanet | Qué muestra | En tc2 | Fuente en tc2 |
|---|---|---|---|
| **Tarjetas** (`tarjetas`, :217) | Avance %, terminadas de total, pendientes, coste total, coste medio por terminada, tokens (con diseño, implementación y revisión), ritmo de 7 días, días restantes | **Se reproduce.** Diferencia: tokens con cinco fases (se añaden `verificacion` y `operaciones_git`, que F8-2 mide y Topoplanet no) | `tareas`, `metricas`, `coste`, `ritmo` |
| **Tareas por estado** (:271) | Una fila con las cinco etapas y su cuenta | **Se reproduce** | `por_estado` |
| **En marcha** (:271-310) | Tareas en diseño, curso o revisión | **Se reproduce**, con la persona de cada una (F11-5) | `en_marcha` |
| **Siguiente lista** (:271-310) | Primera de «Listas para empezar» y cuántas hay | **Se reproduce**; el orden es el de `tc2 next` (`Situacion::listas`), no el de la lista manual de Topoplanet | `siguiente`, `listas` |
| **Por hito** (:312) | Terminadas, progreso, coste, horas plan, horas estimadas, faltan y real/estimada | **Se reproduce.** Diferencia: el orden de hitos es el de la zona manual del ROADMAP de tc2 (`Hitos`); «horas plan» de Topoplanet viene de `docs/roadmap-hitos.md`, que tc2 no lee: en tc2 se omite esa columna salvo que el hito la declare en la zona manual (se decide en F11-5, no se inventa) | `hitos`, `horas`, `coste` |
| **Tareas y coste por día** (:355) | Barras de tareas cerradas por día y coste, con acumulados | **Se reproduce** (SVG o canvas en Vue); el día de cierre sale de `Fila::dia_cierre` y no de la fecha del último commit en `develop` | `por_dia` |
| **Coste por tarea** (:405) | Tarea, modelo, tokens y coste (tabla paginada) | **Se reproduce.** Diferencia: coste exacto donde haya desglose y estimación marcada donde no (F11-3); Topoplanet usa una tarifa única por modelo | `coste` |
| **Horas estimadas y reales** (:429) | Estimada, real y desviación por tarea | **Se reproduce.** Diferencia: la real sale de `## Transiciones` con el tope de 45 min por hueco (F1-17), no de `## Duracion` | `horas` |
| **Bloqueadas** (:461) | Tarea y qué falta | **Diferencia justificada.** En Topoplanet es un bloqueo externo escrito en el título (`— bloqueada: <fuente>`); tc2 no tiene ese marcador y lo que impide empezar son las dependencias sin terminar y los ciclos (`Situacion::orden`), más la pausa (`en_pausa`, con su nota) para lo externo. El bloque muestra esas tres causas; `falta` sale de `situacion` ampliado (ver el contrato) | `bloqueadas` |
| **Forma de `tareas/`** (:500) | Avisos de forma de la carpeta de tareas | **Se reproduce como aviso**: en tc2 son `ilegibles` y el estado del ROADMAP | `avisos` |
| **Avisos de lectura** (:513) | El resto de avisos al pie | **Se reproduce** | `avisos` |
| **Cabecera, tema y refresco** (:165-190, CSS :595) | Título, selector de tema, `prefers-color-scheme`, refresco de 60 s | **Se reproduce.** Diferencia: el refresco es de la página Vue (`fetch` cada 60 s a `/api/v1/panel`), no `<meta refresh>`; tema claro/oscuro igual | página Vue |
| **Paginación por tabla** (`Vista`/`trozo`) | Páginas por tabla elegidas con la consulta | **Diferencia justificada**: la hace el cliente Vue con los datos ya cargados (mismo resultado, sin recarga) | página Vue |
| **Ruta `/salud`** | `ok` | **Se reproduce** como `GET /api/v1/salud`, que además devuelve id de proyecto y nonce (ver Puerto) | servidor |

Lo que tc2 añade y Topoplanet no tiene: persona de cada tarea, filtros por
persona e hito (F11-5), progreso y estimación por fase (F1-17), pestañas de
planificación y proyección de fechas (F11-6, F11-7). El criterio de paridad lo
comprueba F11-8 contra una copia de Topoplanet; este ADR no afirma que las
cifras coincidan, solo que los bloques existen y de dónde sale cada uno.

**Precios.** Se hizo la búsqueda antes de proponer nada: en este repo no hay
`precios.toml` ni otra tabla de tarifas (F8-1 y `metricas` miden tokens, no
dinero). La tabla de tarifas la crea F11-3 (el plan ya la pide «configurable»)
dentro de `metricas`, no en `panel`, con la clave del modelo en minúsculas
como en Topoplanet y con entrada, salida y caché por separado; donde F8-1 no
da el desglose (hoy, toda fila), el coste se marca **estimado** y se calcula
con la tarifa combinada. Este ADR no fija las cifras.

## Seguridad

Amenazas que se contemplan (F1-8): otro proceso del mismo usuario, una página
web abierta en el navegador de la persona (CSRF, DNS rebinding) y un agente
con acceso al sistema de ficheros de la persona. El **token de
`.git/taskcodetwo/panel.json` lo lee el agente** (es un fichero del mismo
usuario): solo sirve frente a otros orígenes, **nunca frente a un agente local**.

### Modo lectura (lo que entrega la TASK-129)

- **Sin endpoints de escritura montados**: el servidor solo enruta `GET` (y
  `HEAD`); cualquier otro método devuelve 405. No hay código de acción en el
  binario cargado en este modo, de modo que la garantía es estructural y no
  una comprobación en tiempo de ejecución.
- **Ningún `GET` escribe** nada, ni en el repo, ni en la rama de estado, ni en
  `.git`. La única escritura de `tc2 panel` es `panel.json` (y su borrado al
  salir) en la carpeta propia del proyecto, que no es el repo ni la rama de
  estado. La lectura de estado no toma `estado.lock` en exclusiva.
- **Frescura de los datos, decidida**: el panel lee la rama de estado local
  con `estado::leer` (el camino de `metricas::fuente::abrir`), **sin `fetch`**.
  No usa `leer_fresco`, el de `tc2 board`, `next` y `roadmap`, porque escribe
  `refs/remotes/...` y la marca `sincronizacion` en `.git` y rompería la
  prueba de F11-2 que compara `.git` antes y después. Para que en un equipo
  no se enseñen datos viejos sin avisar, el contrato lleva en `generado` la
  fecha de la última sincronización conocida y la cabecera muestra su
  antigüedad con el aviso «datos locales: `tc2 board` sincroniza». Sincronizar
  desde el panel es una acción y queda para el modo trabajo.
- **Solo `127.0.0.1`** (nunca `0.0.0.0` ni `::`); sin opción para cambiarlo.
- **Token** aleatorio de al menos 128 bits en cada arranque, exigido en cada
  petición (cabecera `Authorization: Bearer` o cookie `SameSite=Strict` puesta
  al abrir la URL con `?t=`); comparación en tiempo constante; la URL con `?t=`
  se canjea por la cookie y se redirige para que el token no quede en el
  historial ni en `Referer`.
- **Validación de `Host`** (solo `127.0.0.1:<puerto>` y `localhost:<puerto>`;
  cualquier otro, 421) y de **`Origin`** cuando exista (solo el propio; si no,
  403). No depende de secretos: cubre el DNS rebinding aunque el token se
  filtrase.
- **Sin CORS**: no se emite `Access-Control-Allow-*`; otra página no puede
  leer las respuestas.
- Cabeceras: `Content-Security-Policy: default-src 'self'` (sin recursos
  externos ni `eval`), `X-Content-Type-Options: nosniff`,
  `Referrer-Policy: no-referrer`, `Cache-Control: no-store` en `/api`.
- **Lo que no sale nunca** del JSON, de los logs del servidor ni de las
  páginas de error: tokens (de GitHub, GitLab, el de `panel.json`, el de la
  persona), identidades de las Apps y su caché (`identidad.yml`), rutas de
  claves de firma o de ficheros de credenciales, el contenido de
  `settings*.json`, variables de entorno y rutas absolutas fuera del repo. El
  texto de una tarea (título, motivo, avisos) se trata como **no confiable**
  (F1-15): se serializa como dato y la página lo pinta como texto, nunca como
  HTML.
- **Criterio «no escribe nada» (enunciado)**: en modo lectura se cumple
  literalmente. Una prueba de F11-2 compara el árbol de trabajo, la rama de
  estado y `.git` antes y después de una ráfaga de peticiones.

### Modo trabajo (extensión; lo implementa la TASK-223)

El modo trabajo monta endpoints de escritura (aprobar, cerrar, lotes). **No
hereda la garantía del modo lectura** y no se presenta como ampliación
inocua; se arranca con una orden distinta (la fija la 223) y la página lo
muestra de forma visible. La garantía que debe tener es la siguiente.

- **Un Confirmador (aviso de Windows Hello o similar) delante del endpoint
  `POST` NO cumple RR-04 frente a un agente del mismo usuario.** Protege el
  botón, no la firma: el agente, que corre como la misma persona, no necesita
  el botón; puede ejecutar `git commit -S` con la clave de firma ya
  desbloqueada o usar el token `gh` que la persona ya tiene cargado y hacer el
  merge directamente (F1-6, «Claves en la misma máquina», RN-06: la clave de
  la App del agente y la de firma de la persona conviven; si la persona carga
  su clave en un `ssh-agent` o un llavero desbloqueado, el agente puede firmar
  como ella). Poner el Confirmador solo delante del endpoint sería un
  **Disfraz** (Regla 4D): parecería una garantía sin serlo.
- **Decisión (a) de Carlos (2026-12-19)**: la confirmación personal va **en
  el camino de la firma y del merge**, donde ya la exige F1-6 (D4a: SSH
  `ed25519-sk`, cada firma exige tocar la llave; D4b: clave con frase de paso
  y sin caché), no en el endpoint. El panel solo puede lanzar `approve` y
  `finish` si la operación subyacente sigue exigiendo ese toque o esa frase
  a la persona; el panel no sustituye la puerta, la reutiliza.
- **Verificación pendiente**: que el toque o la frase se pidan de verdad al
  firmar, que el texto del aviso no lo controle el agente y que el equivalente
  exista en Linux y macOS **no está verificado** (F1-8 ya dice «no verificado
  con una llave real»). Se verifica en la TASK-223; si no se puede, **la 223 se
  reformula** y no promete «sin perder RR-04».
- Mientras tanto, y en cualquier caso, cada petición de trabajo lleva su
  token, `Host` y `Origin` validados como en lectura; con identidad de agente
  o sin la confirmación personal, el servidor rechaza (criterios de la 223).

### Proyectos 0.16

El panel en un proyecto con formato 0.16 (`Fuente016`) es **solo lectura**, sin
bandeja ni modo trabajo, porque la bandeja se lee de la rama de estado. Afecta
a TaskCodeTwo y CivilBoots mientras sigan en 0.16. El contrato lleva
`proyecto.formato` para que la página no ofrezca lo que no hay.

## Puerto y reutilización

- Cada arranque hace `TcpListener::bind("127.0.0.1:0")` y lee el puerto que
  asignó el sistema (precedente: `src/descarga.rs:418`,
  `tests/comun/http_mock.rs:96`). Nada de puerto fijo ni de rango con
  reintento.
- `--puerto N` es opcional; con `N` ocupado, `tc2 panel` falla con un mensaje
  claro y no busca otro.
- **`panel.json`** en la carpeta propia del proyecto, junto a `estado.lock` e
  `identidad.yml`: `<git-common-dir>/taskcodetwo/panel.json`, calculada con
  `huella::en_comun` (`src/huella.rs:110`) a partir del directorio común, así
  que es **única por clon** aunque se arranque desde cualquier worktree. Lleva
  `url`, `puerto`, `pid`, `token`, `nonce` (aleatorio por arranque), `id` de
  proyecto, `modo` e instante de arranque. Se escribe con el mismo patrón
  temporal + `rename` que el resto de ficheros de la huella, con permisos del
  usuario, y se borra al salir con normalidad.
- **Segundo arranque en el mismo proyecto**: lee `panel.json` y **reutiliza el
  panel vivo solo si** `GET /api/v1/salud` (con el token del fichero) responde
  con el mismo `id` de proyecto y el mismo `nonce`. Un pid vivo no basta:
  Windows reutiliza pids y puertos. Si lo confirma, imprime la URL del vivo y
  sale con código 0 (con `--nueva-instancia` no, solo si se pide). Si el
  fichero es viejo (no responde, otro `id` u otro `nonce`) se descarta y se
  arranca uno nuevo.
- **Dos proyectos nunca chocan**: cada clon tiene su `panel.json` y cada
  proceso un puerto asignado por el sistema; ni siquiera con un fichero viejo
  copiado a mano puede un panel confundirse con el de otro, porque el `id` y el
  `nonce` no coinciden.
- Arranque en un directorio sin proyecto de tc2: error con código distinto de
  cero, sin crear ficheros.

## Sección TASK-223: bandeja, lotes y unidad reanudable

Lo que la 129 deja decidido para la 223 (que lo implementa y lo verifica):

1. **Bandeja «Pendiente de ti»**: las tareas que esperan la puerta de la
   persona, es decir en `approve` y en `merge-pr`, leídas de la rama de estado
   (por eso no hay bandeja en 0.16). Campo `bandeja[]` del contrato.
2. **Lotes atados a lo que se ve**: la petición de un lote lleva la lista de
   ids **y el hash de lo mostrado** (el `Plan-Blob` que definen F1-5 y F1-6; F1-16 ya describe el lote firmado con un `Plan-Blob` por tarea) de cada
   tarea. Si entre pintar y hacer clic cambió algo (un plan v2 empujado, una
   tarea movida), **el servidor rechaza el lote entero** y la página vuelve a
   cargar. Una sola confirmación para N tareas solo vale para esas N versiones.
3. **Cada tarea del lote es una unidad reanudable con su propio resultado**:
   `approve` o `finish` termina con su commit y su resultado por tarea; un
   lote cortado a medias (merge sin `finish`, cierre a medias) se reanuda por
   tarea y **nunca** devuelve un «hecho» global. El merge en `develop` no tiene
   vuelta atrás, de modo que el estado intermedio debe ser visible y
   recuperable.
4. **Texto de la confirmación**: el aviso y la lista de lo que se firma no
   salen de datos que escriba el agente (que podría poner tareas suyas en el
   lote); se construyen a partir de la rama de estado leída por el servidor.
5. **Garantía**: la de la decisión (a) de la sección Seguridad.

## Dirección: el panel como gestor de tareas

Idea de Carlos (2026-12-19): que el panel sea, además de un tablero, el sitio
desde el que la persona **ve el plan y decide, arranca una tarea o un lote,
sigue su fase, lee los hallazgos, cierra, ordena prioridades y da de alta**
tareas, sin ir a la terminal. Se recoge aquí como **dirección del modo
trabajo**, no como alcance de la 129 ni de la 223 (que solo cubre aprobar y
cerrar).

Límites que se dejan escritos:

- **El trabajo de agente lo hace Claude Code, no el panel.** El panel puede
  lanzar las operaciones deterministas de tc2 (`approve`, `start`, `finish`,
  `new`, ordenar), pero planificar, implementar y revisar sigue haciéndolo un
  agente en su sesión; el panel solo muestra su estado y sus resultados. No
  sustituye a la terminal del agente ni oculta que hay un agente detrás.
- Cada acción nueva que escriba se somete a la misma regla de la sección
  Seguridad (modo trabajo): la confirmación personal va donde va la firma, y
  la acción no se monta en el modo lectura.
- Su implementación va en **tareas nuevas del bloque del panel**, cada una
  con su ADR corto si cambia la garantía; no en la 129.

## Pruebas de concepto

Ninguna: la 129 es un ADR sin código. Lo único ejecutado fue la lectura del
código de tc2 y del panel de Topoplanet para citar rutas y líneas; las
comprobaciones de las líneas citadas se pueden reproducir con `grep`.

## Suposiciones no verificadas

- Que `metricas::fuente::filas` dé coste y horas suficientes para la paridad
  con `calculos.rs` de Topoplanet. Hoy da tokens por fase y minutos, **no**
  entrada/salida/caché ni dinero; el coste exacto depende de F11-3 y F8-1.
- Que `situacion::calcular` y `filas` den el **mismo resultado** sobre
  `Fuente016` que sobre la rama de estado (el tipo implementa `Estado`, pero
  no se ha comparado el comportamiento). Se comprueba en F11-2 con una copia
  de Topoplanet antes de prometer paridad en proyectos 0.16.
- Que la confirmación personal (toque de llave `ed25519-sk`, frase de paso o
  el token `gh`) sea atable a cada firma y a cada merge y que el texto del
  aviso no lo controle el agente (`UserConsentVerifier` de Windows Hello u otro
  equivalente), y que exista algo parecido en Linux y macOS. Se verifica en la
  TASK-223, no aquí.
- Que `std::net` baste para servir la página y la API con las cabeceras y la
  concurrencia necesarias; se confirma en F11-4.
- Que la caché por (sha de la rama de estado, sha de `develop`) sea suficiente
  para mantener la respuesta rápida con muchas tareas; no medido.
- Que `panel.json` en el directorio común sea escribible en todos los clones
  (worktrees enlazados, `GIT_COMMON_DIR` no estándar); la huella ya lo
  supone para `estado.lock`.

## Requisitos y evidencia

| Criterio de la tarea | Dónde se cumple |
|---|---|
| ADR con alternativas, decisión y motivo | Alternativas y Decisión |
| Contrato JSON v1 | Contrato JSON v1 (cada campo con módulo dueño) |
| Bloques de Topoplanet y diferencias | Bloques del panel de Topoplanet |
| 127.0.0.1 con token, no escribe, no expone secretos | Seguridad, modo lectura |
| Puerto libre, URL/puerto/pid en el estado propio, reutilizar o avisar, dos proyectos | Puerto y reutilización |
| Decisión de la TASK-223 recogida | Sección TASK-223 y modo trabajo |

## Consecuencias

- F11-2 implementa `panel::datos` y `tc2 panel --json`; F11-3 la tabla de
  tarifas en `metricas`; F11-4 el servidor y el esqueleto Vue embebido; F11-5 a
  F11-7 las pestañas; F11-8 las pruebas E2E y la paridad.
- TASK-223 (depende de esta) construye el modo trabajo con la garantía (a) y
  verifica lo que aquí queda como suposición; si no se verifica, se reformula.
- `docs/referencia.md` recogerá `tc2 panel`, `--json`, `--puerto N` y
  `panel.json` cuando exista el código (F11-4).
- Si la recomendación (a) no se pudiera cumplir, esta decisión se reabre con
  una adenda: el título «solo lectura» deja de describir el producto final, y
  el modo trabajo no podrá prometer RR-04.

## Fuera de alcance

- Las cifras de las tarifas por modelo (F11-3).
- Cómo se verifica la confirmación personal en cada sistema operativo (TASK-223).
- La proyección de fechas y el grafo de dependencias (F11-6, F11-7).
- Un panel compartido por varias personas o accesible desde otra máquina:
  `127.0.0.1` y una persona por panel.

## Adenda TASK-130 (F11-2): nombres del contrato v1 que entrega `panel::datos`

- Estado: **aceptada** (2026-12-21; decidida con «lo recomendado» en modo automático, para que Carlos la vea)
- Tarea: TASK-130. Fija los nombres que el contrato dejaba a F11-2 (regla del contrato: un campo nuevo nombra su módulo dueño en este ADR o en una adenda). `tc2 panel --json` entrega ya lo de esta tabla; lo que no aparece (`metricas[]`, `progreso[]`, `coste`, `por_dia[]`, `horas[]`, `ritmo`, `bandeja[]`) sigue reservado a su tarea.

| Campo | Contenido | Módulo dueño |
|---|---|---|
| `version`, `modo` | `1`, `"lectura"` | `panel::datos` |
| `proyecto` | `{id, nombre, formato}`; `id` vale hoy lo mismo que `nombre` (la carpeta del repo, la misma etiqueta que `Fila::proyecto`); F11-4 lo fija con el servidor (`panel.json`) | `panel` / `metricas::fuente` |
| `generado` | `{instante, rama_estado, develop}`: instante UTC del cálculo, el sha de la rama de estado leída (`null` en la 0.16) y el de `develop` (o `HEAD`). El sha lo fija `fuente::abrir` en `Abierto` y es el contra el que se lee todo | `panel::datos`, `fuente::abrir` |
| `tareas[]` | `id`, `titulo`, `estado`, `hito` (número, el `sprint`), `asignado_a`, `cerrada_por`, `dependencias`, `falta`, `rama`, `en_pausa`, `ultima_transicion`, `carril`, `tokens`, `fechas` | `situacion::Ficha` y `Situacion`; `metricas::fila::Fila` para `carril`, `tokens` y `fechas` |
| `por_estado[]`, `en_marcha[]`, `listas[]`, `siguiente` | como en la tabla del contrato; `por_estado` cuenta las cinco etapas (las descartadas no entran) | `panel::datos` sobre `Situacion` |
| `bloqueadas[]` | `{id, titulo, falta, ciclo, en_pausa}`: las tres causas de «Bloqueadas» (dependencias sin cumplir, ciclo, pausa) en las tareas sin terminar ni descartar | `Situacion::falta` y `Situacion::orden` |
| `hitos[]` | `{hito, codigo, titulo, total, terminadas}` en el orden de la zona manual del ROADMAP y, detrás, los hitos sin título; `total` no cuenta las descartadas | `Situacion::hitos`; totales en `panel::datos` |
| `avisos[]` | `{codigo, detalle[]}`; códigos: `ilegibles`, `ciclos`, `dependencias_inexistentes`, `depende_de_descartada`, `hitos_sin_titulo`, `duplicadas`, `roadmap_roto`, y los de lectura propios de esta tarea: `restos_016`, `restos_016_no_leidos`, `cierres_no_leidos`, `personas_ilegibles` | `Situacion` y `panel::panel_de` |

Decisiones:

1. **`persona` pasa a llamarse `asignado_a`** (el nombre del frontmatter y del criterio de la tarea): `@login`, el texto heredado de la 0.16 o `null`, por `situacion::quien`.
2. **`cerrada_por`** es el login de la anotación `finish|TASK-NNN|<cuenta>|<login>|<instante>` del commit que cerró la tarea (`@login`), leída con `AnotacionConDueno::leer` en todas las líneas de cada commit, en un solo `git log` contra el sha fijado al abrir (`fuente::cierres`). Vale la más antigua (la del cierre real: `finish` no se repite con efecto, y una repetida no puede quitarle el cierre a quien cerró). Solo cuentan las anotaciones `finish`, no un `review` u otra operación de otra persona. **No es el autor del commit ni su correo**: los commits de la rama de estado salen de `commit-tree` con la identidad git local (que cuando cierra un agente no es la persona) y publicarlo rompería «lo que nunca sale». La persona que firma `finish` es la de la anotación, y `finish` rechaza a otra. Es la lectura de «autor del commit de cierre» del criterio 1. Vale `null` si la tarea no está terminada, en la 0.16 (no hay anotación), en una terminada migrada o con clon superficial (sin la anotación en la historia a mano) y si `git log` falla (con el aviso `cierres_no_leidos`; la orden no falla).
3. **`fechas{alta, inicio, cierre}`**: `alta` es `creado`; `inicio` el primer `start` y `cierre` el último `finish` de `## Transiciones` en el tiempo, **en UTC**, tal cual están escritas (instante `AAAA-MM-DDTHH:MM:SSZ`; si la fila es de solo día, el día). Sin `start` o sin `finish`, `null`: nunca `0` ni `T00:00:00Z`. El dueño es `Fila` (`creado`, `inicio`, `cierre`), calculadas antes del `return` de las filas de solo día. Topoplanet cuenta el cierre por el día local de su commit; el criterio 2 compara conjuntos de tareas, no fechas.
4. **Tokens por fase en `tareas[]`** (`diseno`, `implementacion`, `revision`, `verificacion`, `operaciones_git`; `null` = sin registrar) porque el criterio 1 de la TASK-130 los pide por tarea; `metricas[]` de la tabla de arriba conserva el resto de cifras de `Fila` (minutos, rondas, hallazgos, versión de cierre) y lo entrega F11-5 sin repetirlos.
5. **Un proyecto mixto** (rama de estado y carpetas `tareas/0N-*` en `develop`) se lee solo por la rama, sin mezclar fuentes, y avisa con `restos_016`.
6. **ROADMAP en la 0.16**: `Fuente016` ve `tareas/ROADMAP.md` como el `ROADMAP.md` de la rama de estado, así que `hitos[]` sale de su zona manual y no de la de por defecto. Si la zona no se entiende, `roadmap_roto`.
7. **`situacion.falta`** (por tarea sin terminar, sus dependencias sin cumplir, `grafo::faltan`) es solo aditivo: `next` y `roadmap` no cambian.
8. **`tc2 panel --json`**: una línea con el envoltorio de contrato de las demás órdenes (`comando`, `resultado`, `claves`) y el objeto del contrato en la clave `panel`; `panel::panel_de` es el productor que llamará también `GET /api/v1/panel` (F11-4). Sin `--json` es `uso` hasta F11-4.
9. **Paridad con Topoplanet** (criterio 2): el total son las no descartadas y terminadas y pendientes salen de `estado:`, como `calculos.rs` y `lectura.rs` de su panel (`estado: descartada` ni aparece ni cuenta). El test `paridad_con_topoplanet` lee `tareas/*/tarea.md` del disco de una copia congelada (clon con `git worktree add tareas origin/taskcodetwo/tareas`) y lo compara con lo que lee tc2 de la rama de estado; va `#[ignore]` mientras no haya copia y se ejecuta con `TC2_COPIA_TOPOPLANET=<copia>` (comando en el propio test).

Medido el 2026-12-21 sobre una copia de Topoplanet (sha `feff5953`, 1200 tareas, ninguna descartada): `tc2 panel --json` tarda unos 10 s en frío y da 1200 tareas (1131 planificadas y 69 terminadas), las mismas que su panel; el dato justifica la caché por (sha de la rama de estado, sha de `develop`) de la decisión 5 y sirve de línea base para F11-4.

## Adenda TASK-243 (F11-3b): `coste` en `tc2 panel --json`

- Estado: **aceptada** (2026-12-22; decidida con «lo recomendado» en modo automático, para que Carlos la vea)
- Tarea: TASK-243 (parte b de la TASK-131; la parte a, el cálculo, es la TASK-242 y su adenda en `F1-11-extensiones-declaradas.md`). Fija los nombres de `coste`, que el contrato reservaba a F11-3. Es **solo aditivo** sobre el contrato v1: `version` sigue en `1` y no cambia ningún campo anterior (`tokens` incluido).

| Campo | Contenido | Módulo dueño |
|---|---|---|
| `tareas[].coste` | `{equivalente_api, usd_micro, completo, exacto, fuente_tarifa, fases[], avisos[]}`; `fases[]` = `{fase, usd_micro, exacto, estimado, fuente_tarifa, avisos[]}` solo para las fases con tokens (nunca `operaciones_git`, que son bytes) | `metricas::coste::de_tarea`; `panel::datos` solo lo serializa |
| `coste` (raíz) | `{equivalente_api, usd_micro, completo, exacto, fuente_tarifa}`: la suma de los de las tareas | `metricas::coste::de_proyecto` |

Decisiones:

1. **`usd_micro` en lugar del `usd` de la tabla del contrato** (fila `coste`, línea 99): es un entero en micro-dólares (µUS$), sin `f64`, y el nombre lleva la unidad. **`equivalente_api` vale siempre `true`**: el importe es el precio público de API de los tokens, no lo que nadie ha pagado (una suscripción no paga por token). La página no debe llamarlo «gasto».
2. **Lo que no se sabe sale `null`, nunca 0**: un alias (`sonnet`), `MIXTO`, un modelo sin tarifa, tokens sin reparto (0.16) o sin modelo dan `usd_micro: null` y su código en `avisos` (`<fase>:<codigo>`). Por eso las tareas de la 0.16 que solo anotan un alias salen sin dinero salvo que la configuración declare esa tarifa (consecuencia aceptada de la regla de honestidad).
3. **`completo`**: todas las fases con tokens tienen importe (si no, `usd_micro` de la tarea es una suma parcial). **`exacto`**: completo y todas las fases con las cuatro celdas que cuadran con el total, modelo usado y sin escritura de caché (ver la cabecera de `metricas::coste`). La raíz es `completo` si lo son todas las tareas y `exacto` si hay alguna con tokens y todas lo son.
4. **`fuente_tarifa`** (por tarea, por fase y en la raíz): `publica:AAAA-MM-DD` (la fecha de las cifras de `TARIFAS_PUBLICAS`) o `config` si alguna fase usó la clave `tarifas` de `origin/develop`. Una tarifa de hoy recalcula las tareas cerradas: la fecha lo deja visible.
5. **La raíz suma, no recalcula**: es la suma de los `usd_micro` de las tareas (que son la suma de sus fases, redondeadas una vez por fase). Puede diferir unos µUS$ de valorar todo junto; F11-5 no debe recalcular en JavaScript.
6. **Lectura de la configuración**: `panel_de` lee `tarifas` con `config::de_base_o_suelo`: sin base ni configuración, solo las públicas; una configuración que no vale hace fallar `tc2 panel` (falla cerrado, como el resto de órdenes; decisión del plan). `GET /api/v1/panel` llama al mismo `panel_de` en cada petición (hoy sin caché), así que ve la configuración de `origin/develop` tal como esté tras el último `fetch`; si F11-4 añade una caché, su clave debe incluir la configuración.
7. **No incluido** (F11-5): coste medio por terminada y coste por día (`por_dia[]`), que se calculan sobre estos mismos importes.

## Adenda TASK-244 (F11-9a): `pendiente_de_ti` en el contrato v1

- Estado: **aceptada** (2026-12-21; modo automático, para que Carlos la vea)
- Tarea: TASK-244, parte a de la TASK-223 (solo lectura). Campo **aditivo** del contrato v1: no cambia ni quita ningún campo existente (lo vigila el test `contrato_v1_solo_crece_de_forma_aditiva`).

| Campo | Contenido | Módulo dueño |
|---|---|---|
| `pendiente_de_ti[]` | `{id, titulo, puerta, desde}` en orden de ID: las tareas que esperan a la persona. `puerta` es `approve` o `merge-pr`; `desde` es la última transición (UTC, `null` si no hay). Siempre presente, vacío sin puertas (también en la 0.16) | `panel::panel_de` (la lectura) y `auto::puerta_de` (la clasificación) |

Decisiones:

1. **Un solo clasificador.** La puerta `approve` es el `Paso::Puerta` de `auto::paso_de`, el mismo que usa `tc2 auto`; `merge-pr` es la que `auto` da tras `review` con la revisión en verde, que aquí se sabe sin red por el informe guardado del head de la rama (`revision::guardar::informe_del_commit`, solo el de ese commit). `auto::puerta_de` junta las dos; el panel no tiene otra lógica.
2. **Sin red ni escritura**, como el resto de `panel --json`: se lee la rama de estado local, la configuración de la base y la rama de la tarea. Una tarea que no se lee, sin rama local o con un informe de otro commit no cuenta.
3. **Nombre.** La sección TASK-223 de este ADR reservaba `bandeja[]` para el modo trabajo, con el hash de lo mostrado. Esa lista (con hash, para revalidar antes de actuar) llega con las partes b y c; `pendiente_de_ti` es la lectura sin acciones que pide el criterio de la TASK-244.
4. **Aproximación conocida de `approve`:** el carril que decide si el plan se exige es el declarado en la tarea, no el efectivo por ficheros (que necesita los ficheros de la rama); una subida de carril puede exigirlo antes de que el panel lo vea.
