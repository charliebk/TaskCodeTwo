# Brainstorm TASK-246 — rol arquitectura (ronda 1)

Pregunta: dado lo que ya existe, ¿dónde encaja este cambio y qué forma tiene?

Base leída (develop `dc64963b`): `crates/tc2/src/presencia.rs`, `crates/tc2/src/panel/{accion,servidor,vivo,datos,mod}.rs`, `crates/tc2/src/plan/mod.rs:288-400`, `crates/tc2/src/plan/aprobar.rs` (`AprobarHito`, `MAX_HITO`), `crates/tc2/src/terminar/mod.rs:108-174`, `crates/tc2/src/lib.rs:358-394`, `crates/tc2/src/estado/cerrojo.rs`, `crates/tc2/src/estado/transaccion.rs:105-112,388`, `docs/adr/F11-1-panel-web.md` (Seguridad, «Sección TASK-223», adendas TASK-244 y TASK-245), `tareas/TASK-223/planificacion/plan-final.md` (Troceo, parte c) y `tareas/TASK-257/tarea.md`.

## Hechos del código que condicionan la forma

1. **La confirmación la hace hoy el hijo, por tarea.** `plan::aprobar_confirmado` (plan/mod.rs:354) y `terminar::terminar_confirmado_con_tokens` (terminar/mod.rs:146) leen la rama de estado, construyen un `presencia::Desafio { verbo, id, version, nonce }` de **una** tarea y llaman a `presencia::quien_confirmado` (presencia.rs:234), que pide el gesto, lee el token con `gh auth token` y exige a la persona. Si el panel llamase N veces a `panel::accion::ejecutar` (accion.rs:124) saldrían N diálogos de Hello: no cumple «una confirmación».
2. **`approve` firma además el commit.** `Aprobar::sello` es `Sello::Firmado` (aprobar.rs:184) y va por `Git::ejecutar_firmado` (git/estado.rs:733) con la clave `-sk`: cada commit pide otro gesto (adenda TASK-245, decisión 4: «un `approve` confirmado son dos gestos»). `finish` no firma (`Sello::Normal` por defecto, transaccion.rs:111). Por tanto un lote de N `approve` son **1 gesto de desafío + N gestos de firma de commit**; el de N `finish` en `local`, 1 gesto.
3. **Ya existe un lote de `approve`, pero es otro.** `AprobarHito` (aprobar.rs:310-449) hace un único commit firmado con un `Plan-Blob` por tarea, todo o nada, con tope `MAX_HITO = 20`. El criterio pide N commits y parada con informe por tarea, y la sección TASK-223 del ADR (punto 3) pide unidad reanudable por tarea: no se reutiliza su operación, sí su tope y su patrón de informe por tarea (`tareas=<id>:<motivo>`, plan/mod.rs:272).
4. **El servidor no lee cuerpos.** `leer_peticion` (servidor.rs:301) corta en `\r\n\r\n`; no hay `Content-Length`. `responder` (servidor.rs:409) acepta peticiones **sin** `Origin` (`is_some_and`, :413) y devuelve 405 a todo lo que no sea `GET`/`HEAD` (:418).
5. **No hay modo trabajo.** `MODO_LECTURA` (datos.rs:33) es el único; `arrancar` lo escribe fijo en `panel.json` (servidor.rs:194) y reutiliza un panel vivo por `vivo::confirmado` (vivo.rs:116), que no compara `modo`. La adenda TASK-245 ya exige para la parte c que un panel de trabajo **nunca** se reutilice por `panel.json` y que `confirmado` compare `modo`.
6. **`accion::ejecutar` no tiene llamadas de producción** (solo sus tests): la parte b la dejó lista para que la parte c la enchufe; se puede cambiar su firma sin romper a nadie.
7. **`pendiente_de_ti[]` no lleva versión** (`Pendiente { id, titulo, puerta, desde }`, datos.rs:119). La adenda TASK-244 (decisión 3) ya reservaba «la lista con hash, para revalidar antes de actuar» para las partes b y c.
8. **El cerrojo entre procesos ya existe**: `estado::Cerrojo` (`<comun>/taskcodetwo/estado.lock`, `File::try_lock`, estado/cerrojo.rs:37) lo toma cada transacción. El hijo lo tomará; el panel no puede tenerlo mientras el hijo trabaja (se bloquearían).
9. **`de_una_tarea` imprime una sola línea de contrato** (lib.rs:359-394): un hijo que hace N tareas necesita una salida de N líneas.

## Enfoque propuesto, con rutas y nombres concretos

La idea central: **un solo hijo por lote**. El panel lanza `tc2 <approve|finish> TASK-a TASK-b … --confirmar so --vistas TASK-a=<v>,TASK-b=<v>` una vez; ese hijo construye un desafío con todas las tareas y sus versiones, pide **un** gesto, resuelve a la persona **una** vez y recorre las tareas en orden, una transacción y un commit por tarea, parando en el primer fallo. El panel solo valida, lanza, guarda el estado del trabajo en memoria y lo enseña.

### Lado del hijo (CLI)

- `presencia.rs`: `Desafio` pasa de una tarea a una lista: `Desafio { verbo, tareas: Vec<(id, version)>, nonce }` con `Desafio::nuevo(verbo, &[(id, version)])`. `texto()` firma `tc2-confirmacion\nverbo=…\ntarea=<id> version=<v>\n…\nnonce=…\n` (el `NAMESPACE` no cambia; las firmas no se guardan, así que cambiar el texto no rompe nada persistido). Un lote de 1 es el caso de hoy.
- `presencia.rs`: función nueva `lote_confirmado(op, mensaje, vistas, leer_version, c, paso) -> Vec<Informe>`, el único bucle de lote:
  1. lee la versión actual de cada tarea (`version_del_plan` para `approve`, `version_de_la_rama` para `finish`; los dos ya existen, presencia.rs:300,309);
  2. si alguna difiere de la vista que mandó el panel, **rechaza el lote entero antes del gesto** (`rechazada motivo=version-cambiada id=<id>`, el motivo que ya usa la decisión 4 de la adenda TASK-245), sin escribir nada (sección TASK-223, punto 2);
  3. `Desafio::nuevo` con las versiones leídas y `quien_confirmado` una vez;
  4. por cada tarea, `paso(id, version, &quien)`; en el primer fallo para y marca el resto `no-tocada`.
  `plan` y `terminar` le pasan su paso: `paso_aprobar_version(e, id, Some(version))` (plan/mod.rs:383, que ya revalida el `Plan-Blob` al sellar) y `paso(&e, id, tokens, true)` (terminar/mod.rs:169). Así no hay dos bucles (Regla 4D) y la revalidación queda en dos sitios: antes del gesto (lo visto contra lo leído) y en el sello (lo leído contra lo que se escribe).
- `plan::orden_approve_confirmado` (plan/mod.rs:328) y `terminar::orden_confirmada` (terminar/mod.rs:111) aceptan uno o varios IDs con `--vistas` obligatoria cuando hay más de uno (`--hito` y `--pedir-cambios` siguen dando `confirmar-solo-tarea`). Tope: el `aprobar::MAX_HITO` existente (o uno propio más bajo, ver la decisión).
- `lib.rs:359-394`: el camino confirmado deja de pasar por `de_una_tarea` de una línea; imprime una línea de contrato por tarea (`approve ok id=… commit=…`, `approve rechazada id=… motivo=…`, `approve no-tocada id=…`) y una de cierre del lote. El formato exacto es del rol de dominio; la forma (N líneas + cierre) es la que el panel necesita.

### Lado del panel

- `panel/datos.rs`: campo aditivo `pendiente_de_ti[].version` (el `Plan-Blob` en `approve`, la punta de la rama en `merge-pr`), calculado con las mismas `presencia::version_del_plan` / `version_de_la_rama` que usa el hijo: una sola fuente de la versión. Constante `MODO_TRABAJO = "trabajo"`; `Panel::modo` sale del arranque.
- `panel/accion.rs`: `ejecutar(verbo, &[Vista], e) -> Result<Vec<String>, Informe>` (lote de 1..N). Conserva todo lo de la parte b (hijo por `current_exe`, entorno sin `TC2_TOKEN_*`/`TOKENS_GH`/`SSH_QUITADAS`, comprobación previa de `presencia::disponible` y `admite`). Valida cada ID con `tarea::id_valido`, rechaza duplicados y el tope, y construye `--vistas`. Devuelve **todas** las líneas de contrato del stdout (hoy solo la primera, accion.rs:158). `PLAZO` pasa a depender del lote (base + por tarea: cada `approve` puede esperar su gesto de firma, `ESPERA_GESTO` = 180 s, presencia.rs:63).
- `panel/trabajo.rs` (**nuevo**): el trabajo asíncrono y el cerrojo de un escritor.
  - `Trabajos { actual: Mutex<Option<Trabajo>> }` dentro de `servidor::Contexto`. `Trabajo { id: aleatorio_hex(16), verbo, vistas, estado: EnCurso | Terminado, resultados: Vec<PorTarea { id, resultado: ok|fallo|no-tocada, linea }> }`. En memoria, no se persiste (decisión de la TASK-223).
  - `lanzar(&self, …) -> Result<String, Ocupado>`: si hay uno `EnCurso`, `Ocupado` (409); si no, lo apunta y lanza un hilo con `accion::ejecutar`, que al acabar rellena `resultados`.
  - Cerrojo entre paneles: como un panel de trabajo siempre arranca nuevo, puede haber dos en el mismo clon. Se toma un cerrojo de fichero `<comun>/taskcodetwo/trabajo.lock` mientras dura el trabajo, con el mismo mecanismo que `estado::Cerrojo` (extender `Cerrojo::tomar` con el nombre del fichero en vez de duplicarlo). **No** se toma `estado.lock`: lo necesita el hijo en cada transacción.
- `panel/servidor.rs`:
  - `leer_peticion` lee el cuerpo por `Content-Length` con tope (p. ej. 8 KiB → 413; sin `Content-Length` en `POST` → 411), solo `Content-Type: application/json`.
  - `responder`: para todo lo que no sea `GET`/`HEAD`, `Origin` **obligatorio y propio** antes que el token (sin él o ajeno, 403): es el criterio 1 y cumple «`POST` sin `Origin` → 403» de la adenda TASK-245. `GET` queda como está.
  - En `MODO_LECTURA` sigue el 405 de hoy para cualquier `POST` (la garantía estructural del ADR no se toca). En `MODO_TRABAJO` se montan:
    - `POST /api/v1/trabajos` con `{"verbo":"approve"|"finish","tareas":[{"id","version"}]}` → 202 `{"trabajo":"<id>"}`; 400 cuerpo malo, 409 ocupado, 403 sin `Origin`.
    - `GET /api/v1/trabajos/<id>` → estado y resultados por tarea.
  - `Opciones` gana `trabajo: bool`; `arrancar` escribe `modo` real en `panel.json` y, en trabajo, **no** reutiliza ningún panel vivo.
- `panel/mod.rs`: la orden lee `--trabajo` (nombre a fijar; el ADR dice «se arranca con una orden distinta, la fija la 223»).
- `panel/vivo.rs`: `confirmado(comun, id, modo)` solo reutiliza un panel del mismo `modo` y nunca uno de trabajo.
- La UI (botones y selección múltiple en Vue) no entra: la TASK-223 la dejó a la TASK-241.

### Orden de construcción

1. `presencia::Desafio` de lista + `lote_confirmado` + `--vistas` en `approve`/`finish` + salida de N líneas (el hijo funciona solo, probado desde terminal).
2. `pendiente_de_ti[].version` (contrato aditivo).
3. `accion::ejecutar` de lote.
4. `servidor`: cuerpo, `Origin` obligatorio en `POST`, modo trabajo, rutas; `trabajo.rs` con el registro y el cerrojo; `vivo::confirmado` con `modo`.
5. Adenda TASK-246 en `docs/adr/F11-1-panel-web.md`.

## Qué se extiende y qué se crea

| Pieza | Qué | Motivo |
|---|---|---|
| `presencia.rs` | **Extiende** `Desafio` a lista; **nueva** `lote_confirmado` | Es donde vive la confirmación; un solo bucle para los dos verbos |
| `plan/mod.rs` (`orden_approve_confirmado`, `aprobar_confirmado`) | **Extiende** a N IDs con `--vistas` | Reutiliza `paso_aprobar_version` y su revalidación en el sello |
| `terminar/mod.rs` (`orden_confirmada`, `terminar_confirmado_con_tokens`) | **Extiende** igual | Reutiliza `paso` |
| `lib.rs:359-394` | **Extiende** la salida del camino confirmado a N líneas | `de_una_tarea` es de una línea |
| `panel/datos.rs` | **Extiende** `Pendiente` con `version`; `MODO_TRABAJO` | Lo que se ve es lo que se revalida |
| `panel/accion.rs` | **Extiende** `ejecutar` a lote; `PLAZO` por lote | Sin llamadas de producción todavía |
| `panel/servidor.rs` | **Extiende** `leer_peticion`, `responder`, `Opciones`, `Contexto` | Entrada única ya existente |
| `panel/vivo.rs` | **Extiende** `confirmado` con `modo` | Requisito de la adenda TASK-245 |
| `estado/cerrojo.rs` | **Extiende** `Cerrojo::tomar` con nombre de fichero | No duplicar el mecanismo de `try_lock` |
| `panel/trabajo.rs` | **Nuevo** | En `panel/` no hay registro de trabajos ni hilo de fondo (buscado: ni `Mutex` ni `Trabajo` en `panel/`) |
| `docs/adr/F11-1-panel-web.md` | **Nueva** adenda TASK-246 | Lo pide el enunciado |
| No se reutiliza | `AprobarHito` (un commit, todo o nada) ni `tc2 lote` (otro concepto: tareas de agente integradas en `lote/<nombre>`) | Criterio de N commits y unidad por tarea; para no confundir, el recurso del panel se llama «trabajo», no «lote» |

## Límites que cruza

- **CLI pública**: `approve` y `finish` con `--confirmar so` aceptan varios IDs y la opción nueva `--vistas`. `confirmar-solo-tarea` deja de cubrir «varios IDs» para `approve` (sigue cubriendo `--hito` y `--pedir-cambios`). Hay que actualizar `docs/referencia.md`.
- **Contrato de línea**: el camino confirmado pasa de una línea a N + cierre; quien lo lee hoy es solo `accion::ejecutar`.
- **Texto firmado del desafío**: cambia de formato (lista de tareas). No se persiste, pero `tests/presencia.rs` firma y verifica de verdad y tendrá que seguirlo.
- **Contrato JSON v1**: aditivo — `pendiente_de_ti[].version` y el valor `"trabajo"` en `modo`. Lo vigila `contrato_v1_solo_crece_de_forma_aditiva`. Las respuestas de `/api/v1/trabajos` son un recurso nuevo, fuera del objeto `Panel`.
- **HTTP**: primer `POST`; `Origin` pasa a obligatorio para métodos que no son `GET`/`HEAD`; lectura de cuerpo con tope; códigos nuevos 202/409/411/413.
- **`panel.json`**: `modo` con dos valores y regla de no reutilizar un panel de trabajo.
- **Fichero nuevo en la carpeta propia**: `trabajo.lock` junto a `estado.lock` (lo tiene que conocer `desinstalar/proyecto.rs:173`, que limpia esa carpeta).
- **ADR F11-1**: adenda TASK-246 que fije el modo trabajo, `POST` con `Origin` obligatorio, la versión vista, el trabajo en memoria, el cerrojo y el riesgo del lote con Hello facial (abajo).

## La decisión de diseño que más me preocupa

**Que la confirmación única de N tareas viva en un solo hijo que firma un desafío con la lista de (id, versión), y no en el panel ni en N hijos.**

Por qué es la buena: mantiene la regla de la adenda TASK-245 («el proceso que hace la operación construye el desafío, leyendo la rama de estado») y la sección TASK-223, punto 4 (la lista de lo que se firma no sale de datos del agente: el hijo la relee y rechaza si no coincide con la vista). La alternativa de que el panel firme el lote y pase la firma a N hijos deja en manos del panel una prueba reutilizable (el hijo no sabría si ese `nonce` ya se usó) y rompe esa regla; la de N hijos da N gestos.

Por qué preocupa, en dos frentes:

1. **«Una confirmación» no es un solo diálogo en `approve`.** El desafío es un gesto, pero cada commit firmado pide otro (hecho 2): un lote de 5 `approve` son 6 diálogos de Hello; uno de 5 `finish`, 1. El test del criterio («pide una confirmación») podrá contar las llamadas a `Confirmador::confirmar` con un doble (1), pero la persona verá 1+N. La única forma de bajar a 2 gestos sería un commit para todo el lote (`AprobarHito`), que contradice «N commits». Hay que decirlo en la adenda y que lo decida Carlos, no dejar que la palabra «una» lo tape.
2. **Hello facial amplía el riesgo aceptado en la TASK-257.** Con la cara, el gesto es presencia, no intención: hoy un gesto no querido aprueba una tarea; con el lote, aprueba hasta el tope (20 si se reutiliza `MAX_HITO`). Y los N gestos de firma de commit **no** añaden intención con la cara: pasan solos si Carlos sigue delante. Contención que esta arquitectura permite sin piezas nuevas: (a) el desafío ata el conjunto exacto de (id, versión), así que el agente no puede colar una tarea en un lote ya confirmado; (b) la revalidación antes del gesto y en el sello; (c) N líneas de resultado por tarea en el panel; (d) un tope de lote propio y bajo (`panel::trabajo::MAX_LOTE`, propongo 5 en lugar de 20) mientras siga abierta la TASK-257; (e) que el hijo rechace el lote de más de 1 tarea si `tc2 doctor` (criterio de la TASK-257) detecta sensor facial activo, como hace hoy con la clave sin proteger. El tope y (e) son decisión de Carlos; la arquitectura los deja en un solo sitio (`accion::ejecutar` antes de lanzar y `lote_confirmado` en el hijo), igual que `presencia::admite`.
