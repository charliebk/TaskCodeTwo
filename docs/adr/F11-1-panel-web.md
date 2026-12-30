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

## Adenda TASK-245 (F11-9b): confirmación personal por firma con la clave protegida

- Estado: **aceptada** (decisiones de Carlos del 2026-12-24; fase 0 medida con él el 2026-12-25).
- Tarea: TASK-245, parte b de la TASK-223. Código: `crates/tc2/src/presencia.rs` (el camino `--confirmar so` de `approve` y `finish`) y `crates/tc2/src/panel/accion.rs` (la acción de una tarea como subproceso). Sin `POST` ni modo trabajo: eso es la parte c.
- Cumple la decisión (a) de la sección «Modo trabajo» y no la contradice: el Confirmador **es** la firma en el camino de la operación, no un aviso delante del endpoint.

### Alternativas

| Alternativa | Qué es | Por qué no (o sí) |
|---|---|---|
| 1. `UserConsentVerifier` (crate `windows`) delante de la operación | Diálogo de Windows Hello que devuelve sí/no | Un «sí» en un proceso del mismo usuario no libera ningún secreto: el agente lo sortea parcheando el proceso, sustituyendo `tc2.exe` o firmando sin panel con la clave en claro. Además, dependencia nueva (Carlos: sin dependencias). **Descartada (Disfraz)** |
| 2. PowerShell con WinRT (`UserConsentVerifier`) | Lo mismo sin crate | Mismo defecto que la 1 y una consola que el agente controla. **Descartada** |
| 3. Hello en la clave de firma (`ecdsa-sk` del OpenSSH del sistema) | Cada firma pide el gesto de Windows Hello (`webauthn.dll`), sin llave física | La firma solo existe tras el PIN o la huella; GitHub la verifica. Sin dependencias. **Elegida** |
| 4. Clave con frase sin caché | `ssh-keygen` pide la frase en cada firma | Más débil: un proceso del mismo usuario puede leer el teclado o la consola. **Respaldo** si Hello no valiera; la fase 0 lo descartó |
| 5. Diálogo o consola propios de tc2 | tc2 pinta su ventana | El agente controla lo que tc2 pinta y puede pulsarlo. **Descartada** |

### Decisión

1. **La confirmación es una firma**: el proceso que hace la operación (`tc2 approve TASK-NNN --confirmar so` o `tc2 finish TASK-NNN --confirmar so`) construye un desafío con el verbo, el ID, la versión (el `Plan-Blob` en `approve`; la punta de la rama de la tarea en `finish`, leídos de la rama de estado sin traer nada) y un `nonce`, y lo firma con la clave de `user.signingkey` por `C:\Windows\System32\OpenSSH\ssh-keygen.exe -Y sign -n tc2-confirmacion` (por ruta absoluta: ni `gpg.ssh.program` ni el `ssh-keygen` del `PATH`). La firma se verifica con `-Y verify` contra un `allowed_signers` sin `no-touch-required`. Solo con la firma buena sigue; si no, `rechazada motivo=confirmacion` (cancelada, denegada o que no verifica).
2. **La clave tiene que ser FIDO** (decisión 1 de Carlos): una `-sk` (el gesto de Windows Hello en cada firma). Sin frase, con la frase en el agente, de un tipo desconocido **o con frase** (ronda 1 de la revisión, H1: el respaldo D4b no se usa y una frase la puede contestar un `SSH_ASKPASS` de quien lanza la orden), `rechazada motivo=clave-sin-proteger` sin pedir nada (`presencia::admite`). Los `ssh-keygen` y `ssh-add` de la confirmación se lanzan sin `SSH_ASKPASS`, `SSH_ASKPASS_REQUIRE`, `SSH_SK_PROVIDER`, `SSH_AUTH_SOCK` ni `DISPLAY` (`presencia::SSH_QUITADAS`). La acción del panel hace la misma comprobación antes de lanzar el hijo.
3. **El token, solo tras el gesto y en el hijo** (decisión 2): `gh auth token --hostname <host de origin>` con `GH_TOKEN` y `GITHUB_TOKEN` quitados, nunca por el entorno ni por argumentos, sin honrar `TC2_GH`. Con ese token y terminal se resuelve quién es (`identidad::resolver`, la API y la lista de personas) y se exige a la persona (`identidad::exigir_persona`). Con el agente, `rechazada motivo=identidad rol=persona`. La identidad se resuelve en cada acción; el panel no la guarda.
4. **Un `approve` confirmado son dos gestos**: el del desafío y el de la firma del commit (`Git::ejecutar_firmado`, sin cambios). Si el plan cambia entre el gesto y el sello, `rechazada motivo=version-cambiada` sin commit.
5. **`finish` confirmado solo con `modo_revision: local`**; con puertas, `rechazada motivo=modo-revision modo=ci` (en `ci` `finish` espera la CI y mergea en `develop`, sin vuelta atrás). En el camino confirmado `finish` exige a la persona; el `finish` de terminal sigue igual (seguimiento con tarea propia: «`finish` exige persona siempre»). Cerrado por TASK-285, ver la adenda TASK-285 de F11-2.
6. **macOS y Linux** (decisión 3): solo lectura; `rechazada motivo=confirmacion-no-disponible`.
7. **La acción del panel** (`panel::accion::ejecutar`) lanza `std::env::current_exe()` con `[verbo, id, --confirmar, so]` (el ID validado, un solo argumento), entrada estándar nula, el entorno sin `TC2_TOKEN_*`, los tokens de `gh` (`presencia::TOKENS_GH`) ni las variables de SSH de `presencia::SSH_QUITADAS` (askpass, `SSH_SK_PROVIDER`, `SSH_SK_HELPER`, `SSH_PKCS11_HELPER`, `SSH_AUTH_SOCK`, `DISPLAY`), y un tope de espera (`panel::accion::PLAZO`) al que se mata el árbol del hijo. Devuelve solo la línea de contrato del hijo; su stderr no se reenvía.
8. **Los hijos de `git` no reciben tokens**: el puerto quita las tres `TC2_TOKEN_*` (`Rol::TODOS`) del entorno de cada `git`, también de los hooks de la persona.

### Por qué el agente no puede producirla

La pide el sistema operativo (Windows Hello vía `webauthn.dll`) cuando el `ssh-keygen` del sistema usa la clave `-sk`: exige el PIN o la huella de Carlos, o la cara, en un diálogo que pinta el SO; con la cara basta estar delante (nota TASK-257). El agente no conoce el PIN ni tiene la huella. La clave privada `-sk` en disco solo es un identificador: sin el autenticador no firma.

### Lo que no garantiza (límites honestos)

- El agente tiene herramientas de navegador y de pantalla (`claude-in-chrome`, `playwright`, `computer-use`, captura de UI): puede pulsar el botón del panel con la cookie de Carlos y hacer clic en cualquier diálogo que solo pida un clic. No puede dar el PIN ni la huella.
- **El aviso de Hello no dice qué tarea se confirma.** Si Carlos confirma un gesto que lanzó el agente a la vez (su propio `tc2 approve TASK-B --confirmar so` o un `ssh-keygen -Y sign`), o en una página falsa, la firma es del agente. Contención: el desafío ata verbo, ID, versión y `nonce`; `approve` rechaza si el `Plan-Blob` cambió; la línea que vuelve dice qué ID se hizo; un `approve` no querido se neutraliza con un plan v2 y, si hace falta, rotando la clave. Seguimiento: trailer de origen «panel» en el commit de estado.
- **El agente puede saltarse el panel** (A5, un `tc2` compilado por él, una consola que fabrica `tty`). La garantía de `approve` es que GitHub solo da por buena la firma de una clave protegida, y eso exige que la clave vieja sin proteger (`id_ed25519`) deje de ser clave de firma en GitHub. **Retirada el 2026-12-25** (paso 7 de la parada 1): en GitHub solo queda la `ecdsa-sk` con Hello, y el `approve` viejo `bb4035a7` sigue `verified: true`.
- **El token no es la confirmación** (A5 sigue abierto): cualquier proceso del usuario puede ejecutar `gh auth token`. Leerlo en el hijo tras el gesto acorta su exposición, no la cierra. Seguimiento: token propio cifrado con Hello y `gh` sin token guardado. **El 2026-12-25 Carlos revocó la autorización de `gh`, que tenía el scope `admin:ssh_signing_key`**, para volver a entrar sin él (`gh auth refresh --remove-scopes` no lo retira): con él, un proceso del usuario podría dar de alta una clave de firma suya.
- **Sustitución de la clave en la configuración**: el agente puede poner en `user.signingkey` una clave suya. Con frase ya no pasa (H1). Con una `-sk` suya necesitaría un autenticador FIDO que conteste sin el gesto de Carlos: el OpenSSH de Windows hace todo lo de las claves `-sk` con `ssh-sk-helper.exe`, cuya ruta toma de `SSH_SK_HELPER`, así que un ayudante falso es ese autenticador (H5 de la ronda 2, reproducido por el revisor). Por eso los `ssh-keygen` de la confirmación se lanzan con el entorno vaciado y solo una lista blanca corta (`presencia::SSH_HEREDADAS`: `SystemRoot`, `windir`, `SystemDrive`, la carpeta de la persona y la temporal; `PATH` solo si el programa no va por ruta absoluta, y el real va por la de System32; en Windows, `ProgramData` fijo a `C:\ProgramData`, sin la cual el OpenSSH de Windows no arranca, medido): no heredan `SSH_SK_HELPER`, `SSH_SK_PROVIDER`, `SSH_PKCS11_HELPER`, `SSH_ASKPASS` ni `SSH_AUTH_SOCK`. El agente de SSH sigue alcanzable en Windows por la tubería por defecto `\\.\pipe\openssh-ssh-agent`, y lo que tc2 garantiza no es que cada firma pida el gesto, sino que la firma se verifica sin `no-touch-required` (`presencia::veredicto_de_firma`): sin el bit de presencia no vale. Que Windows Hello pida un gesto para ponerlo, y cuál, lo decide Windows (M-R3-1 de TASK-245, nota TASK-257). Aun así no gana nada que no tenga ya: GitHub no verificará su firma como de Carlos, y `finish` en `local` ya lo puede lanzar sin panel.
- **Hijo huérfano**: sin Job Object (exigiría el crate `windows`), al cumplirse el tope se mata el árbol del hijo con `taskkill /T`; un diálogo de Hello abierto caduca solo (cuánto tarda, se mide en la prueba manual).
- **`Origin` no es prueba de RR-04**: cierra CSRF desde otra web y la parte c lo exige en `POST`, pero `curl -H "Origin: …"` con el token de `panel.json` pasa. El test de la parte c «`POST` sin `Origin` → 403» es defensa CSRF, nunca prueba de persona.
- **`panel.json` falsificable** (requisito para la parte c): un panel de trabajo **nunca** se reutiliza por `panel.json`; siempre arranca uno nuevo e imprime la URL en la terminal de quien lo lanza, y `vivo::confirmado` compara `modo`. En la parte b no hay modo trabajo, así que no se escribe código para él.

### Fase 0 (medida con Carlos, 2026-12-25)

1. `ssh-keygen -t ecdsa-sk` del OpenSSH del sistema (OpenSSH_for_Windows_9.5p2) creó `id_ecdsa_sk_firma` con Windows Hello **sin llave física**.
2. `ssh-keygen -Y sign` con ella pidió Hello y `-Y verify` dio `Good "tc2-prueba" signature`. En PowerShell 5.1, canalizar el texto a `-Y verify` añade un salto de línea y rompe la verificación: el texto va por la entrada estándar **desde el fichero**, tal cual (así lo hace `presencia::veredicto_de_firma`).
3. `git commit-tree -S` lanzado desde un proceso oculto, sin consola y con la entrada estándar desde un fichero vacío, sacó el diálogo de Hello y firmó.
4. GitHub marcó `verified: true, reason: valid` un commit firmado con ella (`sk-ecdsa`).
5. git global: `user.signingkey` a la `.pub` de la clave nueva, `gpg.ssh.program` al `ssh-keygen` de System32, `gpg.format=ssh`.

### Guion de la prueba manual (parada 2; repetirlo al cambiar de máquina o de OpenSSH)

En el repo E2E o en uno de prueba, con una tarea en `approve` y otra mergeada en `local`; el resultado, con fecha y salida, va al `## Resultado` de la tarea.

1. `tc2 approve TASK-X --confirmar so` lanzado por el agente (sin terminal): sale Hello; Carlos acepta; `approve ok` y un commit «Verified» en GitHub. Sale un segundo diálogo para la firma del commit.
2. Igual, y Carlos cancela: `rechazada motivo=confirmacion`, la rama de estado sin cambios (`git ls-remote` antes y después).
3. PIN erróneo hasta agotar intentos: sin commit.
4. Con `user.signingkey` apuntando temporalmente a la clave vieja sin frase: `rechazada motivo=clave-sin-proteger`, sin diálogo. Se restaura la configuración.
5. Con un diálogo abierto, el agente intenta aceptarlo con sus herramientas de pantalla o con `SendKeys`/UI Automation. Se anota lo que pasa; no se supone.
6. Se deja el diálogo sin contestar y se mide cuánto tarda en caducar.
7. `tc2 finish TASK-Y --confirmar so` en `local`: un diálogo, `finish ok`; con el token de otra cuenta o sin estar en `personas.yml`: `motivo=identidad`.
8. El test `manual_windows_hello_concede_con_el_gesto` (`tests/presencia.rs`, `#[ignore]`) con `cargo test -p tc2 --test presencia -- --ignored`: Hello, aceptar, verde.

### Pruebas automáticas

`tests/aprobar.rs` (`t1_1_…`, `t1_2_…`, `t1_3_…`, `t2_…`) y `tests/terminar.rs` (`t1_finish_…`, `t2_1_finish_…`) con dobles en proceso del confirmador y de la fuente del token (nunca una variable de entorno); `tests/presencia.rs` (la firma se verifica de verdad con claves desechables; el firmador real se niega con una clave sin proteger); `presencia::tests` (la tabla de protección y la puerta de plataforma); `panel::accion::tests` (el hijo limpio y que ninguna variable elige el confirmador); `tests/git_binario.rs` (`los_hijos_de_git_no_reciben_tokens`).

### Nota TASK-257 (2026-12-30): con la cara, presencia y no intención

- **Lo visto en la parada 2 (2026-12-25)**: el diálogo de Windows Hello de `--confirmar so` se aceptó en 1-2 s sin que Carlos pulsara nada. Con Windows Hello Face (reconocimiento facial) eso es lo esperado: basta estar delante de la cámara. **Con la cara, el gesto es presencia, no intención**: prueba que Carlos estaba delante, no que quisiera esa operación.
- **Decisión de Carlos (2026-12-25)**: no quitar el reconocimiento facial de Windows Hello. Es un **riesgo aceptado**.
- **Lo que lo contiene**: el desafío ata verbo, ID, versión y `nonce` (un gesto no vale para otra operación ni para otra versión); `MAX_LOTE` acota lo que vale un gesto en un lote; un `approve` es reversible (plan v2); `confirmacion.lock` impide dos confirmaciones a la vez del mismo usuario; y `tc2 doctor` lo dice con el aviso `entorno hello aviso motivo=cara-es-presencia inscrita=<si|no|desconocido> arreglo=ver-adenda-TASK-245-F11-1` (`doctor::hello`). El aviso lee, sin privilegios ni escrituras, `reg query HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\WinBio /s` (`FaceBioUnitConfigured`, `SensorInfo\AvailableFactors` y `AccountInfo\<SID>\EnrolledFactors` del usuario, bit `0x2`) y el SID con `whoami /user`, los dos por la ruta de System32 y con plazo; fuera de Windows no hay hallazgo; si no se puede leer, `no-comprobado motivo=hello-ilegible`. Es `aviso`, no `falla`: el código de salida de `doctor` no cambia. No se ha validado en un equipo con cara (las tres señales van en OR).
- **Medida del 2026-12-30 en el equipo de la parada 2 (solo lectura)**: `FaceBioUnitConfigured = 0x0`, `AvailableFactors = 0x0`, sin `AccountInfo` del usuario (solo `.DEFAULT` con `EnrolledFactors = 0x0`), ningún dispositivo de clase `Biometric`, y el evento 5702 de `Microsoft-Windows-HelloForBusiness/Operational` dice «Protector de PIN = true, Protector biométrico = false». **En ese equipo Hello solo tiene PIN**: la aceptación sin pulsar de la parada 2 no la explica la cara, y el aviso de `doctor` no salta allí (`entorno hello ok`). Se trata igual, como presencia sin intención sea cual sea el factor, y queda como hallazgo no corregido con su tarea de seguimiento de seguridad (reproducirlo y explicarlo).
- **Descartado (rechazar lotes si `doctor` ve la cara)**: ver el seguimiento de la adenda TASK-246 (D9).
- **H4 de TASK-245 (`gh` por el `PATH`), descartado con motivo**: `gh auth token` se lanza solo tras el gesto y su token pasa por `identidad::exigir_persona`; quien pueda poner otro `gh` en el `PATH` del usuario ya tiene su sesión (A5). Una ruta absoluta rompería instalaciones legítimas (scoop, choco) sin ganar nada. Se corrigió la documentación que decía lo contrario (`lib.rs`, `presencia.rs`).
- **M-R3-1 de TASK-245 (la tubería `openssh-ssh-agent`), descartado el cambio de código**: la documentación ya no promete que «con una `-sk` cada firma pide el gesto»; lo garantizado es que la firma se verifica sin `no-touch-required`, y qué gesto exige Hello lo decide Windows. Fijar `SSH_AUTH_SOCK` no mejora esa propiedad y obligaría a repetir la prueba manual de Hello.
- **H3 de TASK-245, corregido**: la resolución de quién es tras el gesto vive en `resolver_tras_el_gesto` (`lib.rs`), siempre con terminal, y un test lo fija.
- **Tests**: `doctor::hello::tests::t257_factores_y_hallazgo_de_hello`, `tests/doctor.rs` `t257_doctor_avisa_de_la_cara_con_el_lector`, y en `lib.rs` `t257_doctor_mira_hello_solo_en_windows` y `t257_resolver_tras_el_gesto_va_con_terminal`.

### Nota TASK-295 (2026-12-30): confirmar desde el móvil

`--confirmar so` exige estar delante del PC. Para confirmar `approve` y `finish` desde el móvil en remote control, el [ADR F11-3](F11-3-confirmacion-remota.md) decide `--confirmar github`: una review «Approve» de `charliebk` en GitHub Mobile sobre un PR de confirmación que abre la App del agente y cuyo único commit lleva este mismo desafío (`Desafio::texto()`), verificada por tc2 y por la puerta `carril`. Solo se implementa si en el PC no quedan credenciales de la persona con escritura en PR (D7 de F11-3, que es el A5 de arriba); si no, el plan B es una página WebAuthn con la passkey del móvil. Este camino no cambia.

## Adenda TASK-246 (F11-9c): lote de `approve` por `POST` desde el panel

- Estado: **aceptada** con las decisiones por defecto del plan (recomendadas, revisables por Carlos al aprobar).
- Tarea: TASK-246, parte c de la TASK-223. Código: `crates/tc2/src/plan/mod.rs` (`aprobar_lote_confirmado`, el único bucle del lote), `crates/tc2/src/presencia.rs` (`Desafio` de lista, `MAX_LOTE`, `tomar_confirmacion`), `crates/tc2/src/panel/accion.rs` (la acción de lote), `crates/tc2/src/panel/trabajo.rs` (el trabajo en memoria) y `crates/tc2/src/panel/servidor.rs` (`POST`, `Origin` obligatorio y modo trabajo).
- Sigue la sección «Modo trabajo», la sección TASK-223 y la adenda TASK-245; donde esta adenda cambia algo de ellas, lo dice.

### Decisiones, alternativas y motivo

| # | Decisión | Alternativas | Motivo |
|---|---|---|---|
| 1 | **El lote es solo de `approve`.** `POST /api/v1/trabajos` con otro verbo da 400; `tc2 finish TASK-NNN --confirmar so` de una tarea sigue como en la TASK-245. | Lote de `approve` y `finish`; `finish` con N=1. | Un gesto no querido en `approve` se neutraliza con un plan v2; en `finish` hay que revertir en `develop`. Además la versión de `finish` (la punta de la rama) entra en el desafío pero no se vuelve a exigir antes de `integrar`. Seguimiento: «`finish` por `POST` con N=1 y la punta exigida antes de `integrar`, rechazando `-`». |
| 2 | **«Una confirmación» es un desafío.** Un solo hijo por lote (`tc2 approve A B … --confirmar so --vistas A=<v>,B=<v>`) firma un desafío con la lista ordenada `tarea=<id> version=<v>` y hace un commit firmado por tarea. Un lote de 1 es el caso de la TASK-245 y da su misma línea. | Un hijo por tarea (N desafíos, o un portador de la firma entre procesos); un commit todo o nada (`AprobarHito`). | N hijos o rompen «una confirmación» o pasan un secreto reutilizable entre procesos; un commit único contradice el criterio de N commits. |
| 3 | **Carlos ve 1 + N diálogos**: el del desafío y uno por cada commit firmado (adenda TASK-245, decisión 4). El `POST` devuelve `dialogos_esperados` para que la página diga «verás N+1 diálogos; si ves más, cancela». | Un solo diálogo (exigiría un commit único o firmar sin gesto). | Cada commit de `approve` se firma con la clave `-sk`. |
| 4 | **Tope `MAX_LOTE = 5`** (`presencia::MAX_LOTE`, la usa también el panel). | `MAX_HITO` (20). | Limita lo que vale un gesto de presencia y los diálogos (6 como mucho). `MAX_HITO` es otro riesgo: un commit todo o nada. |
| 5 | **Revalidación doble de la versión.** Antes del gesto, el hijo lee la versión de cada plan (`presencia::version_del_plan`) y, si alguna difiere de la vista que mandó la bandeja (`pendiente_de_ti[].version`, calculada con la misma función), rechaza **el lote entero** sin pedir nada (`version-cambiada` en esa tarea, `no-tocada` en las demás). Al sellar, `Aprobar::con_version` vuelve a comparar. Una tarea ya aprobada o fuera de diseño rechaza el lote entero con `no-pendiente`. | Quitar las ya aprobadas e informarlas como `ya-hecha`; revalidar solo al sellar. | La bandeja ya no enseña las aprobadas: solo llegan por un reintento a mano, y así hay un camino menos en el bucle. |
| 6 | **Parada en el primer fallo** con una línea por tarea (`approve ok id=…`, `approve rechazada id=… motivo=…`, `approve rechazada id=… motivo=no-tocada`) y la de cierre `approve <resultado> lote=N hechas=k [motivo=…]`, cuyo código es el de salida. | Seguir con las demás; un informe global. | El criterio 2 pide parar e informar por tarea. `no-tocada` va como `motivo` de una `rechazada` porque el contrato (ADR F1-4) no admite resultados nuevos. |
| 7 | **Cerrojo `confirmacion.lock`** en la carpeta propia de la común, tomado **por el hijo** sin esperar en todo `--confirmar so` (un lote o una tarea, `approve` o `finish`) antes de pedir ningún gesto y hasta el final. Ocupado: `rechazada motivo=confirmacion-ocupada` sin diálogo. El panel solo guarda un hueco en memoria (409 dentro del mismo panel). Desde la TASK-266 el cerrojo es por usuario, no por clon (adenda TASK-266 de la pieza 2 del ADR F11-2). | `trabajo.lock` tomado por el panel; `estado.lock`. | El hijo es quien pide el gesto: así ningún otro `--confirmar so` del binario honesto cuela su diálogo en la ráfaga del lote, y dos paneles de trabajo no se pisan. `estado.lock` bloquearía los commits del propio lote. |
| 8 | **Modo trabajo** (`tc2 panel --trabajo`, que se pide en cada arranque): monta `POST /api/v1/trabajos` (`{"verbo":"approve","tareas":[{"id","version"}]}` → 202 `{"trabajo","dialogos_esperados"}`; 400 cuerpo malo, verbo distinto, sin tareas, más de 5 o proyecto de la 0.16; 409 ocupado) y `GET /api/v1/trabajos/<id>` (estado y resultado por tarea). `/api/v1/panel` dice `modo: "trabajo"`. Desde la TASK-258 el `POST` admite también `finish` de una sola tarea y sin `version` (adenda TASK-258). | Modo trabajo siempre activo; clave de la base que lo apague (riesgos C1.5). | Pedirlo en cada arranque, el tope y el cerrojo ya lo contienen; la clave no cierra el hueco de la cara (TASK-257) y es una clave más que mantener. |
| 9 | **En modo trabajo no se escribe `panel.json` ni el token en ningún fichero** y no se reutiliza un panel vivo: la URL con el token solo sale por la terminal de quien lo lanza. `vivo::confirmado` no cambia. | Escribir el `modo` en `panel.json` y que `vivo::confirmado` lo compare (lo que proponía la adenda TASK-245). | Los `tc2` ya instalados no comparan `modo` y reutilizarían el panel de trabajo imprimiendo su token; un fichero con el token se lo da a cualquier agente que no lanzó el panel. Con esto la regla «un panel de trabajo nunca se reutiliza» se cumple por construcción. |
| 10 | **`Origin` obligatorio y exacto en todo método que no es `GET`/`HEAD`.** Orden: `Host` (421) → `Origin` (403) → método o ruta (405) → token (401). Cuerpo solo por `Content-Length` (sin él, 411; con `Transfer-Encoding`, 400), como mucho 8 KiB (413), `Content-Type: application/json` (415) y un plazo total de 10 s por petición. En modo lectura un `POST` con `Origin` propio sigue en 405. | `Origin` opcional (como en la TASK-240); tope de 16 KiB. | Cierra CSRF y DNS rebinding; 8 KiB caben un lote de 5 de sobra y dejan menos superficie. |
| 11 | **El trabajo vive en memoria** (`panel::trabajo::Trabajos`): un hilo por trabajo, el hueco se libera al terminar, bien o mal, y también si el hilo se interrumpe. Una tarea sin línea del hijo (muerto, `sin-respuesta`) sale `desconocido`, no `fallo`. El plazo del hijo es `PLAZO_BASE` (420 s) más un gesto (180 s) por tarea: 600 s con una, como en la TASK-245. | Persistir el trabajo. | Tras reiniciar el panel la consulta da 404 y la bandeja se recalcula de la rama de estado, que es la verdad. |

### Lo que no garantiza (límites honestos)

- **Con Windows Hello facial, el lote vale «Carlos presente × N», no «Carlos quiso estas N».** Riesgo aceptado (sigue la línea de la adenda TASK-245 y su seguimiento TASK-257). Lo contienen: solo `approve` (reversible con un plan v2), el tope de 5, el desafío atado a la lista exacta `(id, versión)`, la revalidación antes del gesto y al sellar, `confirmacion.lock`, el token fuera de disco en modo trabajo y `dialogos_esperados`. **No** lo contienen un `tc2` compilado por el agente ni un `git commit -S` suelto (TASK-257; A5 de la adenda TASK-245).
- **`Origin` no prueba que sea la persona**: un proceso local con `curl`, el token y el `Origin` falsificado pasa la capa HTTP. Los tests del 403 son defensa CSRF.
- **Matar el panel no cancela el lote**: el hijo sigue en su grupo. Para cancelar, se cierra el diálogo de Hello.
- **Mientras Carlos tarda en el diálogo de firma de un commit, `estado.lock` está tomado**: las escrituras del agente esperan hasta 60 s y pueden salir `agotada motivo=cerrojo` (reintentable).
- **Si el hijo muere tras publicar y antes de imprimir su línea**, la tarea sale `desconocido`: hay que recargar la bandeja.
- **Restos de `%TEMP%\tc2-confirmacion-*` tras un `taskkill`**: inocuos (la firma no se reutiliza); barrerlos queda fuera.

### Guion de la prueba manual del lote (va al `## Resultado` de la tarea)

1. `tc2 panel --trabajo` en un repo de prueba con tres tareas en `approve`: no aparece `.git/taskcodetwo/panel.json`; la URL solo sale en la terminal.
2. Desde la página (o con `POST /api/v1/trabajos` con el `Origin` propio), un lote de las tres: se cuentan los diálogos reales (se esperan 1 + 3), se anota qué dice cada uno y si el reconocimiento facial los acepta sin pulsar nada. `GET /api/v1/trabajos/<id>` termina con tres `ok`; en GitHub, tres commits «Verified».
3. Durante el lote, `tc2 approve TASK-X --confirmar so` desde otra consola: `rechazada motivo=confirmacion-ocupada`, sin diálogo.
4. Un lote con un plan cambiado tras cargar la bandeja (`plan guardar` de un v2): `version-cambiada` sin ningún diálogo.
5. Cancelar el diálogo del desafío: todas `no-tocada` y el cierre `motivo=confirmacion`; la rama de estado sin cambios.

### Pruebas automáticas

`tests/aprobar.rs`: `lote_de_tres_pide_un_desafio_y_deja_tres_commits` (P2.1, con `confirmacion-ocupada` dentro), `lote_que_falla_en_la_del_medio_para_e_informa_por_tarea` (P2.2), `plan_cambiado_tras_la_bandeja_rechaza_el_lote_entero` (P3.1), `la_version_confirmada_es_la_que_sella_el_hijo` (P3.2) y los casos de `--vistas` y del lote por el binario en `confirmar_so_por_el_binario_va_al_camino_confirmado`. `panel::trabajo::tests::un_segundo_trabajo_con_el_primero_en_marcha_da_409` (P2.3), `panel::servidor::tests::post_sin_origin_da_403_y_no_lanza_nada` (P1.1), `tests/panel_servidor.rs::post_como_curl_da_403_con_el_servidor_real` (P1.2, con el servidor real), `panel::accion::tests::un_lote_lanza_un_solo_hijo_con_las_vistas` y el campo `version` en `tests/panel.rs`. Ninguna abre Windows Hello: dobles de la TASK-245 y configuración de git aislada.

### Seguimientos

- `finish` por `POST` con N=1 y la punta de la rama exigida justo antes de `integrar`, rechazando `-` (decisión 1). Hecho en la TASK-258 (adenda TASK-258).
- Trailers `Origen: panel` y `Lote: <id> k/N` en los commits del lote, tras comprobar que los lectores (`AnotacionConDueno::leer`, la detección de `Plan-Blob`) ignoran un trailer desconocido. Hecho en la TASK-259 (adenda TASK-259).
- Rechazo de un lote de más de una tarea si `tc2 doctor` detecta un sensor facial: **descartado en la TASK-257 (D9)**. Queda fuera de sus criterios, Carlos aceptó el riesgo y el detector no se ha validado en un equipo con cara; `doctor` solo avisa (`entorno hello`, nota TASK-257 de la adenda TASK-245).

## Adenda TASK-263 (2026-12-26) — el panel como puesto de trabajo

La sección «Dirección: el panel como gestor de tareas» y el modo trabajo acotado a `approve` y `finish` los continúa el [ADR F11-2](F11-2-panel-puesto-de-trabajo.md): tres familias de pestañas (Información, Trabajo y Acción, esta solo con `--trabajo`), bandeja de decisiones que generaliza `pendiente_de_ti[]` en `decisiones[]`, editor del plan, consola del agente embebida condicionada a la PoC N6 (con `Origin` exacto también en `GET` y autenticación que no depende solo de la cookie), y la lanzadora: `tc2 panel` sin proyecto abre «Inicio» en vez de fallar, lo que cambia el comportamiento descrito en «Arranque en un directorio sin proyecto» cuando entre la N13. Las rutas nuevas y sus garantías se deciden allí; aquí no se repiten.

## Adenda TASK-258: `finish` por `POST` de una tarea y la punta de la rama exigida

- Estado: **aceptada** con las decisiones por defecto del plan (D1-D7, lo recomendado y más seguro).
- Tarea: TASK-258, seguimiento de la decisión 1 de la adenda TASK-246. Código: `crates/tc2/src/terminar/mod.rs` (`terminar_confirmado`, `paso`, `integrar`), `crates/tc2/src/panel/servidor.rs` (`post_trabajo`), `crates/tc2/src/panel/accion.rs` (`Verbo::dialogos`), `crates/tc2/src/panel/trabajo.rs` y `crates/tc2/src/i18n/catalogo/presencia.rs`. La página no cambia: el botón de `finish` en la familia Acción queda para la N5.

### Contrato nuevo del `POST /api/v1/trabajos`

- `{"verbo":"approve","tareas":[{"id","version"}]}`: como en la adenda TASK-246; `version` sigue obligatoria (sin ella o `null`, 400 `cuerpo-invalido`).
- `{"verbo":"finish","tareas":[{"id"}]}`: **exactamente una tarea** (con dos o más, 400 `tareas-invalidas` sin lanzar nada; la acción mantiene su segunda barrera `uso motivo=id-invalido`) y **sin `version`** (falta o `null`; con valor, 400 `cuerpo-invalido`): la punta la lee y la firma el hijo, el panel no la expone. 202 con `dialogos_esperados: 1` (`finish` sella sin firmar commits; `approve` sigue en 1 + N).
- Otro verbo, 400 `verbo-invalido`.

### Decisiones, alternativas y motivo

| # | Decisión | Alternativas | Motivo |
|---|---|---|---|
| D1 | `finish` por `POST` solo de una tarea. | Lote de `finish`. | Un `finish` no querido se revierte en `develop`; un gesto vale una tarea. |
| D2 | **La punta firmada se exige en el punto de uso**: `integrar` compara el `head` de `merge_de_la_rama` (lo que va a cerrar, tras el `fetch` de `paso`) con la punta del desafío; si difiere, `rechazada motivo=version-cambiada rama=<r>` sin escribir. Una sola lectura. Sin `fetch` antes del gesto. | Revalidar justo tras `git::traer` (dos lecturas); `fetch` antes del gesto (pieza 2.4 de F11-2). | Comparar lo mismo que se cierra no deja hueco entre lectura y uso; el `fetch` previo provocaría tráfico sin gesto (TASK-245/285) y queda para la N2. |
| D3 | Un hotfix (`base == main`) con `--confirmar so` sale `rechazada motivo=carril-no-soportado` antes de integrar. | Comparar el sha del PR con la punta firmada. | El hotfix mergea en `main` el sha de la API, no la punta firmada; se cierra desde la terminal. |
| D4 | En el `POST` de `finish`, `version` falta o es `null`. | Exponer la versión vista y pasar `--vistas`. | Lo vería la bandeja de la N2/N5; hoy no hay de dónde sacarla. |
| D6 | Punta `-` (sin `origin/<rama>` ni rama local): `rechazada motivo=sin-punta` antes del gesto y sin traer nada. | Firmar el desafío con `-` (lo de antes). | Un desafío con `-` no ata el gesto a ningún commit. |
| D7 | `dialogos_esperados` de `finish` = 1 (`Verbo::dialogos`). | `1 + N` para todos. | `finish` no firma commits. |

### Lo que no garantiza (límites honestos)

- **Rechazo falso por una ref local vieja**: si `origin/<rama>` del clon estaba atrasada al firmar, el `fetch` de `paso` trae la punta real y `finish` sale `version-cambiada` (falla cerrado). Se vuelve a lanzar `finish` y ya firma la de ahora. El arreglo de raíz es la N2.
- **Con Windows Hello facial, el gesto vale «Carlos presente», no «Carlos quiso cerrar esta tarea»** (adendas TASK-245 y TASK-246).
- **Un `tc2` compilado por el agente no queda contenido** (TASK-257).
- **El panel no muestra la punta antes del gesto**: la persona confirma lo que diga el diálogo del desafío.
- `lote fin` queda fuera de alcance.

### Pruebas automáticas

`panel::servidor::tests::post_de_finish_solo_con_una_tarea` (T1.1), `tests/panel_servidor.rs::post_como_curl_da_403_con_el_servidor_real` (T1.2, `finish` de dos tareas con el servidor real), y en `tests/terminar.rs`: `t258_finish_confirmado_con_la_punta_cambiada_tras_el_gesto_no_cierra` (T2.1), `t258_finish_confirmado_sin_punta_no_pide_el_gesto` (T2.2) y `t258_finish_confirmado_de_un_hotfix_no_integra` (T2.3); el control positivo sigue siendo `t1_finish_confirmado_solo_cierra_con_la_confirmacion`.

### Nota TASK-265 (2026-12-29): `fetch` antes del gesto

La N2 (TASK-265, adenda TASK-265 de F11-2, pieza 2) cambia D2 y D6 en lo que dicen de la red: `finish --confirmar so` ya trae `origin` **antes** del gesto (`presencia::previo_confirmado`) y compara la punta que tenía el clon con la de ahora; si difieren, `rechazada motivo=version-cambiada` sin desafío ni gesto. Con eso el «rechazo por una ref local vieja» de arriba llega antes del gesto, sin pedirlo (la ref queda al día y relanzar firma la punta de ahora), y `sin-punta` se decide tras el `fetch` (una rama que solo esté en `origin` ya tiene punta; si el clon aún no la tenía, la primera vez sale `version-cambiada` sin gesto, vista `-` frente a la punta, y al relanzar se pide el gesto; TASK-291). La comparación en el punto de uso (`integrar`, D2) no cambia: lo que se empuje durante el gesto sigue saliendo `version-cambiada rama=<r>`. `t258_finish_confirmado_sin_punta_no_pide_el_gesto` borra ahora la rama también en el remoto.

### Nota TASK-289 (2026-12-30): el carril antes del gesto

D3 pasa a decidirse **antes** del gesto, tras el `fetch` y después de `sin-punta` (el `leer(true)` de `terminar_confirmado`): un hotfix, o una rama que `finish` no integra (`rama_y_base`), sale `rechazada motivo=carril-no-soportado` sin desafío, gesto ni token. `paso` lo sigue comprobando tras el gesto con el mismo helper (`carril_confirmado`), por si la rama cambia a `hotfix/*` durante el gesto. Pruebas: `t258_finish_confirmado_de_un_hotfix_no_integra` (ampliado) y `t289_finish_confirmado_con_la_rama_cambiada_a_hotfix_durante_el_gesto_no_integra`.

## Adenda TASK-259: trailers `Origen` y `Lote` en los commits del lote de `approve`

- Estado: **aceptada** con las decisiones por defecto del plan (D1-D9, lo recomendado y más seguro).
- Tarea: TASK-259, seguimiento de la adenda TASK-246. Código: `crates/tc2/src/git/estado.rs` (`Sello::Firmado { fijos }`, `construir_commit_sellado`, `trailer_de`, `lotes_desde`, `lotes_a_avisar`, `lotes_recientes`), `crates/tc2/src/plan/aprobar.rs` (`OrigenLote`, `MarcaLote`, `Aprobar::con_lote`), `crates/tc2/src/plan/mod.rs` (`aprobar_lote_confirmado`, `--origen`, `sacar_valor`), `crates/tc2/src/panel/accion.rs`, `crates/tc2/src/tablero.rs`, `crates/tc2/src/doctor/estado.rs` y los catálogos `git`, `presencia` y `tablero`.

### Formato

Cada commit de `aprobar_lote_confirmado` (también el de un lote de una tarea) lleva, tras `Plan-Blob` y en el mismo párrafo, dentro del mensaje firmado:

```
Origen: panel|cli
Lote: <nonce del desafío, 32 hex> <k>/<N>
```

El id del lote es el `nonce` del `Desafio` que firmó la persona con el gesto: no hay identificador nuevo. El formato se escribe y se lee solo en `MarcaLote`. Los trailers van como `fijos` literales de `Sello::Firmado` y se validan antes de `commit-tree -S` (clave de letras y `-`, y una clave que no sea reservada: `Plan-Blob`, `Operacion` ni la de un trailer de blob del mismo sello, sin distinguir mayúsculas; valor ASCII imprimible, no vacío y sin saltos de línea): si no, `error motivo=trailer-invalido` sin firmar nada. Así no se puede colar un `Plan-Blob` falso dentro de lo firmado. Antes de escribirlos se comprobó, con un test en verde sobre `develop` (`lectores_ignoran_trailers_desconocidos`), que `aprobacion_vigente`, `anotacion_de`, `AnotacionConDueno::leer` y los trailers de git ignoran un trailer que no conocen.

### Decisiones, alternativas y motivo

| # | Decisión | Alternativas | Motivo |
|---|---|---|---|
| D1 | Todos los commits de `aprobar_lote_confirmado` llevan `Origen` y `Lote`, también con N=1 (`1/1`). `approve` de terminal sin `--confirmar so` y `approve --hito` no cambian. | Solo con N ≥ 2. | Un solo camino de escritura; el lector decide qué avisar. |
| D2 | Id = `nonce` completo; `board` y `doctor` muestran 12. | Id del trabajo del panel. | El `nonce` está firmado y existe también desde la terminal. |
| D3 | **`Origen` es declarativo, no prueba**: `panel` solo con `--origen panel` (lo pasa el panel), `cli` en los demás casos; `--origen` con otro valor, sin valor, repetida o con `=` pegado, `uso motivo=origen-invalido` sin pedir el gesto. | `panel` siempre que haya `--vistas`. | Quien lanza el hijo puede escribir lo que quiera en la línea de órdenes: el trailer dice desde dónde se declaró, no quién estaba delante. |
| D4 | Trailers literales en `Sello::Firmado { fijos }`, validados en el único punto que firma. | Un método más del trait `Operacion`. | Impide inyectar trailers en un commit firmado. |
| D5 | Reciente = 72 h por la fecha del commit (`%ct`); constante sin configuración. Un commit del futuro cuenta como reciente. | `dias_sin_actividad`. | Una configuración inválida lo apagaría en silencio; es otra semántica. |
| D6 | `tc2 board` avisa por stderr de cada lote con N declarado ≥ 2 en la ventana («aprobación por lote … (origen, k de N) … si no la lanzaste tú, guarda un plan nuevo de cada tarea») y añade `lotes-recientes=<id12>:<hechas>/<N>,...`. Si la lectura falla, no avisa ni rompe. `status` y `espejo` no cambian. | Avisar también de N=1. | Un `approve` suelto no es un lote; el aviso es para el gesto que vale N. |
| D7 | `tc2 doctor` da `estado lotes` (`ok`, `aviso motivo=aprobaciones-por-lote lotes=...`, `no-comprobado`), con el mismo lector y sin `fetch`. | Solo en `board`. | `doctor` es el sitio de la revisión periódica. |
| D8 | Una línea `Lote:` ilegible (id que no es de 32 hex, `k` fuera de `1..=N`, sin origen válido) se ignora. | Avisar de ella. | Un commit sin firmar con `Lote:` solo haría ruido (R5). |
| D9 | No se trocea. | 259a escritura, 259b lectura. | El contrato `Lote: <id> k/N` necesita su lector en la misma entrega. |

### Lo que no garantiza (límites honestos)

- **`Origen` no prueba nada** (D3): es una declaración de quien lanza el hijo.
- **Falsos negativos**: un binario anterior o un `git commit -S` suelto no llevan los trailers (TASK-257, A5 de la adenda TASK-245).
- **Avisos falsos**: un commit sin firmar con `Lote:` bien formado en la rama de estado avisa; no da permisos (R5). El lector solo mira los 100 commits más nuevos con `Lote:` de la ventana.

### Pruebas automáticas

`git::estado::tests_stdin::lectores_ignoran_trailers_desconocidos` (T0, en verde sobre `develop` antes de escribir), `git::estado::tests_stdin::fijo_con_salto_de_linea_no_se_firma` (T1c), `git::estado::tests_stdin::lotes_a_avisar_por_ventana_y_tamano` (T2b), `plan::aprobar::tests::marca_de_lote_ida_y_vuelta`, `panel::accion::tests::un_lote_lanza_un_solo_hijo_con_las_vistas` y `accion_lanza_un_hijo_limpio` (`--origen panel`), y en `tests/aprobar.rs`: `lote_de_tres_pide_un_desafio_y_deja_tres_commits` (T1, T2 y T3: trailers con firma verificada, aviso de `board` y hallazgo de `doctor`), `origen_panel_llega_al_commit_y_otro_es_uso` (T1b) y los casos de `--origen` por el binario en `confirmar_so_por_el_binario_va_al_camino_confirmado`. Ninguna abre Windows Hello.

### Nota TASK-290 (2026-12-30): claves reservadas y tests del agrupado

La validación de los `fijos` (`fijo_valido`) rechaza también una clave reservada: `Plan-Blob`, `Operacion` (la de `ANOTACION`) y la de cualquier trailer de blob del mismo sello, sin distinguir mayúsculas como hace git. Sin eso, la promesa de arriba dependía de que los únicos `fijos` salieran de `MarcaLote` con claves fijas: un fijo `Operacion: approve|TASK-999|...` cambiaría la tarea que `anotacion_de` lee como aprobada (toma la última línea) y uno `Plan-Blob` suplantaría el blob de `aprobacion_vigente`. La salida no cambia (`error motivo=trailer-invalido` antes de `commit-tree`). Además se cubren con tests dos partes de `lotes_a_avisar` que ningún caso fijaba: el instante es el del commit más nuevo del lote venga en el orden que venga, y una `k` repetida cuenta una vez. Pruebas: `git::estado::tests_stdin::t290_fijo_con_clave_reservada_no_se_firma`, `t290_lotes_a_avisar_toma_el_instante_mas_nuevo` y `t290_lotes_a_avisar_no_cuenta_dos_veces_una_k_repetida`.
