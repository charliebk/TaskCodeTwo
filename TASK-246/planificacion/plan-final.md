# Plan — TASK-246: F11-9c Lote de aprobar y cerrar por POST desde el panel

(Lo consolida el unificador a partir de 3 roles: arquitectura, riesgos, testing; los desacuerdos se señalan, no se promedian. Las tres salidas estaban completas. Hay desacuerdos reales entre ellos (abajo), así que no salta la alarma de «todos de acuerdo». Base leída: develop `dc64963b`. El unificador no ha ejecutado cargo; las referencias fichero:línea las dan los roles y se han comprobado con grep las de `Cerrojo::tomar` (estado/cerrojo.rs:37), `MAX_HITO` (plan/aprobar.rs:303), `leer_peticion` (panel/servidor.rs:301), `responder` (panel/servidor.rs:409), `Desafio` (presencia.rs:74), `quien_confirmado` (presencia.rs:234), `version_del_plan` (presencia.rs:300), `version_de_la_rama` (presencia.rs:309), `accion::ejecutar` (panel/accion.rs:124), `MODO_LECTURA` (panel/datos.rs:33), `vivo::confirmado` (panel/vivo.rs:116), `paso_aprobar_version` (plan/mod.rs:383) y `config::de_base` (config/mod.rs:673).)

Complejidad: declarada **alta**, heurística **simple**. El plan da la razón a la declarada: la TASK-223 ya estimaba la parte c en 110 min, y las contenciones de riesgos la suben. El enunciado no reflejaba lo que cuesta.

## Enfoque propuesto

Duracion estimada: 170 min

**Idea central (arquitectura, con el respaldo de riesgos C3.1): un solo proceso hijo por lote.** El panel lanza una vez `tc2 approve TASK-a TASK-b … --confirmar so --vistas TASK-a=<v>,TASK-b=<v>`. Ese hijo relee la rama de estado, compara cada versión con la vista, construye **un** desafío con la lista ordenada de `(id, versión)`, pide **un** gesto, resuelve a la persona **una** vez y recorre las tareas en orden, con una transacción y un commit por tarea. Para en el primer fallo. Entre procesos no viaja ninguna firma ni ningún portador (riesgos, R3). El panel solo valida, lanza, guarda el estado del trabajo en memoria y lo enseña.

**Alcance por defecto: el lote es solo de `approve`** (riesgos C1.1, que gana a arquitectura, ver Desacuerdo 1). El POST no acepta `finish`. `tc2 finish --confirmar so` sigue funcionando para una tarea, como dejó la TASK-245.

### Lado del hijo (CLI)

1. `presencia.rs`: `Desafio` pasa a llevar una lista, `Desafio { verbo, tareas: Vec<(id, version)>, nonce }`, creada con `Desafio::nuevo(verbo, &[(id, version)])`. `texto()` firma una línea `tarea=<id> version=<v>` por tarea. Un lote de 1 es el caso de hoy. El `NAMESPACE` no cambia y las firmas no se guardan, así que no se rompe nada persistido (arquitectura).
2. `presencia.rs`: nueva `lote_confirmado(...)`, el único bucle de lote (Regla 4D):
   1. toma el **cerrojo de confirmación del SO** `<comun>/taskcodetwo/confirmacion.lock` con `try_lock` y sin espera. Si está ocupado, `rechazada motivo=confirmacion-ocupada` antes de pedir ningún gesto (riesgos C1.3, ver Desacuerdo 2);
   2. comprueba el tope `MAX_LOTE = 5`, rechaza IDs repetidos y comprueba que todas las tareas siguen esperando `approve`. Si alguna ya está aprobada, rechaza el lote entero con `motivo=no-pendiente` (riesgos R11, en su forma más simple);
   3. lee la versión actual de cada tarea con `version_del_plan`. Si alguna difiere de `--vistas`, **rechaza el lote entero antes del gesto** con `rechazada motivo=version-cambiada id=<id>` y no escribe nada (sección TASK-223 del ADR, regla 2; arquitectura y riesgos R5);
   4. `Desafio::nuevo` con las versiones leídas y una sola llamada a `quien_confirmado`;
   5. llama a `paso_aprobar_version(e, id, Some(version))` por cada tarea, que vuelve a revalidar el `Plan-Blob` al sellar. En el primer fallo para y marca el resto como `no-tocada`.
3. `plan::orden_approve_confirmado` acepta 1..5 IDs. `--vistas` es obligatoria con más de uno (con uno, opcional, como hoy). `--hito` y `--pedir-cambios` siguen dando `confirmar-solo-tarea`. `finish` con más de un ID sigue dando `confirmar-solo-tarea`.
4. `lib.rs:359-394`: en el camino confirmado del lote se imprime una línea de contrato por tarea (`approve ok id=… commit=…`, `approve rechazada id=… motivo=…`, `approve no-tocada id=…`) y una de cierre, `approve lote hechas=k de=N`. Un lote de 1 imprime exactamente la línea de hoy.
5. Una invocación `--confirmar so` de una sola tarea (approve o finish) también toma `confirmacion.lock`. Así, mientras dura un lote, ningún otro `--confirmar so` del binario honesto puede colar su diálogo en la ráfaga (riesgos R1, camuflaje).

### Lado del panel

6. `panel/datos.rs`: campo aditivo `pendiente_de_ti[].version` (el `Plan-Blob` en `approve`), calculado con la misma `presencia::version_del_plan` que usa el hijo, para que la versión salga de un solo sitio. Constante `MODO_TRABAJO = "trabajo"`.
7. `panel/accion.rs`: `ejecutar(verbo, &[Vista], e) -> Result<Vec<String>, Informe>` para lotes de 1..N. Conserva todo lo de la parte b: hijo por `current_exe`, entorno limpio y comprobación previa de `presencia::disponible`/`admite`. Valida IDs con `tarea::id_valido`, rechaza duplicados, aplica el tope y construye `--vistas`. Devuelve **todas** las líneas de contrato. Una tarea sin línea (hijo muerto, `sin-respuesta`) sale como `desconocido` y no como `fallo` (riesgos, tabla de estados intermedios). El plazo pasa a depender del lote: `PLAZO_BASE + N × ESPERA_GESTO` (riesgos R7, arquitectura).
8. `panel/trabajo.rs` (**nuevo**): `Trabajos { actual: Mutex<Option<Trabajo>> }` dentro de `servidor::Contexto`. `Trabajo { id: aleatorio_hex(16), verbo, vistas, estado: EnCurso|Terminado, resultados: Vec<PorTarea> }`, solo en memoria. `lanzar` devuelve `Ocupado` (409) si ya hay uno en curso; si no, lanza un hilo con `accion::ejecutar`. El hueco se libera también cuando el lote falla. **El panel no toma ningún cerrojo de fichero**: el de un escritor entre procesos es `confirmacion.lock` y lo toma el hijo (ver Desacuerdo 2).
9. `panel/servidor.rs`:
   - `leer_peticion` lee el cuerpo por `Content-Length`, con un tope de 8 KiB (413). Un `POST` sin `Content-Length` da 411; con `Transfer-Encoding`, 400. Solo admite `Content-Type: application/json` (415) y la petición entera tiene un plazo total de 10 s (riesgos R8, frente a emisores lentos).
   - Orden de `responder`: `Host` (421) → **en todo método que no sea `GET`/`HEAD`, `Origin` obligatorio y exacto (403)** → método o ruta (405) → token (401). Con esto se cumple el criterio 1 y «`POST` sin `Origin` → 403» de la adenda TASK-245. `Origin: null` y otros puertos de `127.0.0.1` dan 403 (riesgos R10).
   - En `MODO_LECTURA`, cualquier `POST` con `Origin` propio da el 405 de hoy, y se mantiene la garantía estructural del ADR. En `MODO_TRABAJO` se montan:
     - `POST /api/v1/trabajos` con `{"verbo":"approve","tareas":[{"id","version"}]}`, que devuelve 202 `{"trabajo":"<id>","dialogos_esperados":N+1}`. Los errores son 400 (cuerpo malo o verbo distinto de `approve`), 409 (ocupado), 403 (`Origin`) y 400 claro (no 500) en proyectos `Fuente016`.
     - `GET /api/v1/trabajos/<id>`, que devuelve el estado y el resultado por tarea.
   - `Opciones` gana `trabajo: bool`. **En modo trabajo, `arrancar` no escribe `panel.json` ni ningún fichero con el token**, y tampoco reutiliza un panel vivo. La URL con el token solo sale por la terminal de quien lo lanza (riesgos R9 y C1.6, ver Desacuerdo 3).
10. `panel/mod.rs`: `tc2 panel --trabajo`. Se actualiza el texto de `uso`.
11. Lo que no entra: la UI (botones y selección múltiple) es de la TASK-241, como dejó la TASK-223.

### Orden de construcción

Hijo (pasos 1-5) → bandeja con versión y lote en `accion` y `trabajo.rs` (6-8) → servidor y modo trabajo (9-10) → adenda TASK-246 en `docs/adr/F11-1-panel-web.md`, `docs/referencia.md` y guion manual ampliado. Ver `## Troceo`.

## Reutilizacion (Regla 4D)

| Qué existe | Dónde | Cómo se reutiliza |
|---|---|---|
| `Desafio` y `quien_confirmado` | presencia.rs:74, :234 (los usan `plan/mod.rs:354-376` y `terminar/mod.rs:146-169`) | Se **extiende** `Desafio` a lista. Un lote de 1 es el caso actual y no aparece un segundo tipo de desafío |
| `version_del_plan` | presencia.rs:300 (la usan `plan/mod.rs:362` y `terminar`) | La usan a la vez la bandeja (`datos.rs`) y el hijo: una sola fuente de la versión |
| `paso_aprobar_version` | plan/mod.rs:383 (la usa `aprobar_confirmado`) | Es el paso por tarea del bucle del lote y conserva la revalidación del `Plan-Blob` al sellar (`Aprobar::aplicar`, `version-cambiada`, plan/aprobar.rs:201-212) |
| `estado::Cerrojo::tomar` | estado/cerrojo.rs:37 (lo usan `transaccion.rs:265` y `montaje.rs:194`) | Se **extiende** con el nombre del fichero (`estado.lock` por defecto, `confirmacion.lock` para el lote), sin duplicar el mecanismo `File::try_lock` |
| `MAX_HITO = 20` | plan/aprobar.rs:303 (`AprobarHito`) | **No** se reutiliza como tope. `MAX_LOTE = 5` es una constante propia en `presencia.rs` porque el riesgo es distinto: N gestos de presencia frente a un commit firmado todo o nada. El panel importa esa misma constante y no repite el número |
| Patrón de informe por tarea `tareas=<id>:<motivo>` | plan/mod.rs:272 | Mismo estilo de motivo por tarea en las N líneas |
| `accion::ejecutar` | panel/accion.rs:124 (sin llamadas de producción, solo tests) | Se **extiende** a lote. No rompe a nadie |
| `leer_peticion`, `responder`, `origin_valido`, `host_valido` | panel/servidor.rs:301, :409, :370, :362 | Se **extienden**. Sigue habiendo una sola entrada HTTP |
| `MODO_LECTURA` | panel/datos.rs:33 | Se le añade `MODO_TRABAJO` al lado |
| `vivo::confirmado` | panel/vivo.rs:116 | **No se toca**: como el modo trabajo no escribe `panel.json`, no puede confundirse un panel de trabajo con uno de lectura, ni siquiera con binarios viejos |
| Dobles de la TASK-245 (`Registro`, `Fijo`/`FirmaDesechable`, `Tokens`, `resolver`) | tests/comun/presencia.rs | Los usan los tests del lote. El formato del `Registro` es aditivo: un lote de 1 escribe la línea de hoy |
| `Servidor::arrancar` y `pedir` de los tests | tests/panel_servidor.rs:82, :250 | Se usan en P1.2 |
| **Nuevo: `panel/trabajo.rs`** | — | En `panel/` no hay registro de trabajos ni hilo de fondo (arquitectura buscó `Mutex` y `Trabajo` en `panel/` y no encontró nada) |
| **No se reutiliza `AprobarHito`** | plan/aprobar.rs:310-449 | Hace un commit todo o nada, y el criterio pide N commits y parada con informe por tarea |
| **No se reutiliza `tc2 lote`** | — | Es otro concepto (integrar tareas de agente). Para no confundirlo, el recurso HTTP se llama «trabajo» y el texto no habla de «lote» como si fuera `--hito` (riesgos, Compatibilidad) |

## Desacuerdos entre roles, y como se resuelven

1. **¿Entra `finish` en el lote?** Arquitectura lo incluye (`approve` y `finish`, con `paso` de terminar/mod.rs:169). Riesgos (C1.1, R4) lo quiere fuera o limitado a N=1: `finish` en `local` integra en `develop` sin vuelta atrás, y además hoy la versión de `finish` no se exige (`version_de_la_rama` entra en el desafío y no se vuelve a comparar antes de `integrar`, y con `-` no ata nada). **Gana riesgos**: el lote es solo de `approve` y el POST no acepta `finish`. Motivo: con Hello facial, un gesto no querido en `approve` se neutraliza con un plan v2, pero en `finish` hay que revertir en `develop` y la tarea queda `terminada`. Arreglar R4 es una pieza aparte. **Decisión por defecto (recomendada), revisable por Carlos al aprobar.** Se abre un seguimiento: «`finish` por POST con N=1 y la punta exigida justo antes de `integrar`, rechazando `-`». Se aparta del título («aprobar y cerrar»), pero ninguno de los tres criterios habla de `finish`.
2. **¿Qué cerrojo, dónde y quién lo toma?** Arquitectura propone `trabajo.lock` tomado por el **panel** mientras dura el trabajo. Riesgos (C1.3, R6) propone `confirmacion.lock`, que además rechace **cualquier** otro `--confirmar so` mientras dura el lote. Testing (P2.3) pide un 409 sin lanzar nada. **Gana riesgos en el fichero y el alcance, y arquitectura en la pieza en memoria**: hay un solo cerrojo del SO (`confirmacion.lock`, con `Cerrojo::tomar` extendido) y lo toma **el hijo**, que es quien confirma. También lo toma un `--confirmar so` de una sola tarea. El panel guarda solo el hueco en memoria (409 dentro del mismo panel). Motivo: el hijo es el proceso que pide el gesto, así que el cerrojo corta el camuflaje (R1) y coordina dos paneles de trabajo (R6) sin que el panel retenga nada que el hijo necesite. Con dos paneles, el segundo lote sale `confirmacion-ocupada` antes del gesto. **No** se usa `estado.lock`, porque bloquearía al hijo (riesgos R6, testing mutación de P2.1).
3. **`panel.json` en modo trabajo.** Arquitectura propone escribir el `modo` real en `panel.json` y hacer que `vivo::confirmado` compare `modo`. Riesgos (R9, C1.6) señala que los `tc2` ya instalados no comparan `modo` y reutilizarían el panel de trabajo, imprimiendo su token, y que un fichero con el token se lo da a cualquier agente que no lanzó el panel. **Gana riesgos**: el modo trabajo no escribe `panel.json` ni ningún otro fichero con el token. Con eso, la regla de la adenda TASK-245 («un panel de trabajo nunca se reutiliza») se cumple por construcción y `vivo.rs` no cambia.
4. **Tope del lote.** Arquitectura duda entre `MAX_HITO` (20) o uno propio más bajo. Riesgos (C1.2) pide 5. **Se queda en 5** (`MAX_LOTE`, en `presencia.rs`), porque limita lo que vale un gesto de presencia y el número de diálogos (1+5 = 6). **Decisión por defecto (recomendada), revisable por Carlos al aprobar.**
5. **Un hijo por tarea frente a un hijo por lote.** El plan de la TASK-223 decía «subproceso, uno por tarea», y testing escribió P2.2 contando «2 órdenes al lanzador». Arquitectura y riesgos (C3.1) quieren un hijo por lote. **Gana un hijo por lote**: con N hijos, o hay N desafíos (no cumple «una confirmación»), o hay un portador reutilizable que pasa de un proceso a otro (R3). Los tests de testing se reescriben: el bucle se prueba en proceso contra la función del hijo, el lanzador recibe **1** orden por lote, y la parada se ve en los commits y en el informe (ver Plan de pruebas). El doble `EnProceso` de testing ya no hace falta para P2.x.
6. **Lote apagado por defecto desde la configuración de la base (riesgos C1.5).** Arquitectura no lo propone. **Se rechaza en esta tarea.** Motivo: el agente puede hacer 5 `tc2 approve X --confirmar so` sueltos, cada uno con su gesto, y con reconocimiento facial lo acepta igual. La clave no cierra el hueco de la cara (TASK-257) y añade una clave de configuración que mantener. Ya contienen el lote el modo trabajo, que hay que pedir en cada arranque, el tope de 5 y `confirmacion.lock`. **Decisión por defecto (recomendada), revisable por Carlos al aprobar.**
7. **Trailers `Origen: panel` y `Lote: <id> k/N` (riesgos C1.4).** **Se aplazan** a un seguimiento (ya previsto en el ADR, F11-1-panel-web.md:479). Riesgos mismo marca como **no verificado** que los lectores actuales (`AnotacionConDueno::leer`, detección de `Plan-Blob`) ignoren un trailer desconocido, y meterlo sin comprobarlo es riesgo nuevo sin necesidad. Mientras tanto, la huella es la línea por tarea en el panel.
8. **Rechazo de un lote >1 si `tc2 doctor` detecta sensor facial (arquitectura, opción e).** **Se aplaza** a la TASK-257, que es donde se define esa detección. Si se metiera aquí, la tarea dependería de un criterio que aún no existe.
9. **Tope del cuerpo**: arquitectura dice 8 KiB y riesgos 16 KiB. **8 KiB**, porque un lote de 5 cabe de sobra y un tope menor deja menos superficie.
10. **Tareas ya aprobadas dentro del lote** (riesgos R11 proponía quitarlas e informarlas como `ya-hecha`). **Se simplifica**: se rechaza el lote entero antes del gesto con `motivo=no-pendiente`. La bandeja ya no las enseña, así que solo llegan por un reintento hecho a mano, y así hay un camino menos en el bucle.

## Riesgos aceptados y que los contiene

- **R1+R2 (riesgos, CRÍTICO): con Hello facial, el lote vale «Carlos presente × N», no «Carlos quiso estas N».** «Una confirmación» es **un desafío**, pero Carlos ve **1+N diálogos**, porque cada commit de `approve` se firma (plan/aprobar.rs:184, git/estado.rs:733; adenda TASK-245, decisión 4). Cada reintento de transacción firma otra vez (transaccion.rs:263-288). Se acepta porque el criterio pide N commits y la alternativa de un solo commit es `AprobarHito`. Lo contienen: el lote solo de `approve` (reversible con un plan v2), el tope de 5, el desafío atado a la lista exacta de `(id, versión)`, la doble revalidación (antes del gesto y al sellar), `confirmacion.lock` contra diálogos colados del binario honesto, la ausencia de token en disco en modo trabajo, `dialogos_esperados` en la respuesta del POST para que la página diga «verás N+1 diálogos; si ves más, cancela», y una frase explícita en la adenda. **No lo contienen**: un `tc2` compilado por el agente ni un `git commit -S` suelto, que quedan en la TASK-257 (límite ya aceptado en la adenda 245, A5).
- **`Origin` no prueba que sea la persona** (riesgos R1 y R10, testing trampa 9). `Origin`, token y cookie solo cierran CSRF y DNS rebinding. Un proceso local con `curl` y el `Origin` falsificado pasa la capa HTTP. Los tests del 403 se llaman y se comentan como defensa CSRF.
- **Matar el panel no cancela el lote** (riesgos, estados intermedios): el hijo sigue en su grupo propio. Lo dice la adenda, y para cancelar hay que cerrar el diálogo de Hello. El trabajo vive en memoria, así que tras reiniciar el panel la consulta da 404 y la bandeja se recalcula desde la rama de estado.
- **El hijo muere después de publicar y antes de imprimir su línea**: la tarea sale como `desconocido`, no como `fallo`, y la página pide recargar la bandeja.
- **Mientras Carlos tarda en el diálogo de firma, `estado.lock` está tomado** (R6): las escrituras del agente esperan hasta 60 s y pueden salir `agotada`. Se acepta y se avisa en la adenda. `agotada motivo=cerrojo` se informa como reintentable.
- **Restos de `%TEMP%\tc2-confirmacion-*` tras un `taskkill`**: son inocuos, porque la firma no se puede reutilizar. Barrerlos queda fuera.
- **La versión de `finish` no se exige (R4)**: queda abierta para el `finish --confirmar so` suelto que ya existe. Sale del lote y se abre seguimiento (Desacuerdo 1).

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):

Todas usan los dobles de la TASK-245 y ninguna abre Hello. Los tests del servidor como proceso aíslan `GIT_CONFIG_GLOBAL` y fijan `user.signingkey` a la clave desechable. El motivo de rechazo resultante (`clave-sin-proteger`, `confirmacion` o `confirmacion-no-disponible`, según la tabla de tests/aprobar.rs:791) hace de canario de que no se coló la configuración real (testing).

**Criterio 1 — POST sin Origin propio responde 403 y la rama de estado no cambia** (2 tests)
- **P1.1 `post_sin_origin_da_403_y_no_lanza_nada`** (en proceso, `servidor.rs` `#[cfg(test)]`). Recorre la lista declarada de rutas POST con `Host` propio, token bueno y cuerpo válido, probando cuatro `Origin`: (a) sin él, (b) `null`, (c) `http://evil.example` y (d) `http://127.0.0.1:<otro puerto>`. Las cuatro deben dar **exactamente 403**, 0 órdenes al doble de `Lanzador` y la `f.huella(bare, clon)` igual. Control positivo: con `Origin` propio llega al lanzador (202). Mutaciones: volver a `is_some_and` (Origin opcional) o comprobar `Origin` solo en una ruta.
- **P1.2 `post_como_curl_da_403_con_el_servidor_real`** (tests/panel_servidor.rs, `tc2 panel --trabajo` como proceso; el token se lee de la **salida de la terminal**, porque ya no está en `panel.json`). Sin `Origin` da 403 con `rama_en` y refs iguales. Control positivo: con `Origin` propio da 202, y al sondear `GET /api/v1/trabajos/<id>` con plazo (sin `sleep` fijo) sale `rechazada motivo=<canario>` y la rama queda igual. También comprueba que en modo trabajo **no existe** `panel.json`.

**Criterio 2 — Un lote de N tareas pide una confirmación y deja N commits; con fallo en una se para e informa por tarea** (3 tests)
- **P2.1 `lote_de_tres_pide_un_desafio_y_deja_tres_commits`** (en proceso, contra `plan::aprobar_confirmado` de lote, con remoto y clon reales). `r.cuantas("confirmar") == 1` y esa línea nombra las tres `(id, versión)`. Hay `rev-list --count` = 3 **en el bare**, el `Plan-Blob` de cada commit es el de su tarea y el informe trae tres `ok`. El nombre dice «desafío» y no «gesto» (trampa 4 de testing). Mutaciones: un desafío por tarea (3); que todas lleven la versión de la primera; que se tome `estado.lock` alrededor del bucle (el segundo commit sale `Ocupado`).
- **P2.2 `lote_que_falla_en_la_del_medio_para_e_informa_por_tarea`**. TASK-002 falla de verdad (su plan es el esqueleto, como `c3_el_esqueleto_no_se_aprueba`, tests/aprobar.rs:189), y por eso no puede ser una línea inventada. Debe quedar 1 commit, el de TASK-001, y el informe `ok` / `rechazada motivo=<el del esqueleto>` / `no-tocada`, con el cierre `hechas=1 de=3`. Mutaciones: `continue` en vez de parar (2 commits); informe global en vez de por tarea. El esqueleto debe pasar la revalidación previa (su versión coincide), así que el fallo llega en el paso y no antes del gesto.
- **P2.3 `un_segundo_trabajo_con_el_primero_en_marcha_da_409`** (en proceso, con un `Lanzador` doble que se bloquea en un canal hasta que el test lo suelta). El segundo POST da 409 y no lanza ninguna orden. Tras soltar un primer lote **fallido**, un tercero sí entra. Mutaciones: sin hueco; soltar el hueco solo en el camino bueno.
- Además, dentro de P2.3 (sin test nuevo): un segundo `--confirmar so` con `confirmacion.lock` tomado sale `rechazada motivo=confirmacion-ocupada` y el `Registro` no tiene ningún `confirmar`. Es la misma pieza de «un escritor», pero entre procesos.

**Criterio 3 — Un plan cambiado entre la bandeja y la confirmación se rechaza** (2 tests)
- **P3.1 `plan_cambiado_tras_la_bandeja_rechaza_el_lote_entero`**. Se leen las versiones con `panel_de` (la bandeja real, con el campo nuevo `version`), se publica un v2 de **TASK-002** (la del medio) y se lanza el lote con las versiones leídas. Debe haber 0 commits de `approve` y `r.lineas()` vacío (rechazo **antes** del gesto), con `version-cambiada id=TASK-002`. Mutaciones: no revalidar (3 commits, uno sellando el v2); revalidar solo la primera; rechazar solo la cambiada y seguir (2 commits).
- **P3.2 `la_version_confirmada_es_la_que_sella_el_hijo`**. El v2 se publica entre la revalidación previa y el sello (con un doble de `Confirmador` que publica dentro de `confirmar`). Debe salir `approve rechazada motivo=version-cambiada` sin ningún commit de `approve`. Mutación: sellar con la versión que vuelve a leer en vez de la confirmada.

Total: 7 tests, dentro del presupuesto (2+3+2).

**Pruebas existentes que cambian de expectativa** (testing): `solo_get_y_head` se divide en (a) POST con `Origin` propio en modo lectura → 405 y (b) PUT/DELETE/PATCH/OPTIONS → 405. `toda_respuesta_lleva_csp…` añade 202, 409 y 403 de POST a su tabla. `contrato_v1_solo_crece_de_forma_aditiva` incorpora `pendiente_de_ti[].version` y el valor `"trabajo"`. `accion_lanza_un_hijo_limpio` pasa a los argumentos con `--vistas`. `ninguna_variable_elige_el_confirmador` deja la lista de `include_str!` hecha a mano y recorre `src/panel/` con `read_dir`, para que `trabajo.rs` y cualquier fichero futuro entren solos. `confirmar_so_por_el_binario_va_al_camino_confirmado` añade los casos de `uso` de `--vistas` (sin `--confirmar so`, o `finish` con varios IDs). `panel_con_argumentos_que_no_son_suyos_es_uso` actualiza el texto con `--trabajo`. `t1_1/t1_2/t1_3/t2` de `aprobar.rs` y `t1_finish_…` siguen sin cambios: un lote de 1 debe dar exactamente lo de hoy.

**Guion manual** (no automatizable, va al `## Resultado`): un lote de 3 `approve` desde el panel de trabajo, contando los diálogos reales (se esperan 1+3), qué dice cada uno y si el reconocimiento facial los acepta sin pulsar nada. Y un `tc2 approve X --confirmar so` lanzado durante el lote, que debe salir `confirmacion-ocupada` sin diálogo.

## Lo que necesita decision de una persona

Ninguna bloquea: todas se toman con lo recomendado y se anotan como **decisión por defecto (recomendada), revisable por Carlos al aprobar**.

1. **El lote es solo de `approve`**; `finish` sale del POST, con seguimiento para `finish` con N=1 y la punta exigida antes de `integrar` (Desacuerdo 1).
2. **«Una confirmación» = un desafío**, y en pantalla son 1+N diálogos (N commits firmados). No se cambia a un commit único tipo `AprobarHito`, porque contradiría el criterio de N commits.
3. **`MAX_LOTE = 5`.**
4. **Un solo hijo por lote**, que firma un desafío con la lista `(id, versión)` y revalida antes del gesto y al sellar.
5. **`confirmacion.lock` del SO, tomado por el hijo**, que también bloquea los `--confirmar so` sueltos mientras dura un lote.
6. **El modo trabajo (`tc2 panel --trabajo`) no escribe `panel.json` ni el token en disco** y nunca reutiliza un panel vivo.
7. **`Origin` obligatorio y exacto en todo método que no sea GET/HEAD**, cuerpo `application/json` con `Content-Length` ≤ 8 KiB y plazo total por petición de 10 s.
8. **Sin la clave de base que apaga el lote (C1.5) y sin trailers `Origen`/`Lote` (C1.4)** en esta tarea. Los trailers van a seguimiento. El rechazo por sensor facial va a la TASK-257.
9. **Aceptar el riesgo** «Carlos presente × N» con Hello facial, escrito literalmente en la adenda TASK-246 (sigue la línea aceptada en la TASK-245 y su seguimiento TASK-257).

Checkpoint humano obligatorio: el plan no vale hasta `tc2 approve` por Carlos.

## Troceo

**Decision (agente, con lo recomendado para Carlos; revisable al aprobar): no se trocea.** Motivo: la TASK-246 ya es la parte c del troceo de la TASK-223; las cuatro partes de abajo dependen en cadena (b usa el lote de a, c expone b, d documenta a-c) y ninguna aporta valor sola; trocear multiplica por cuatro el coste fijo de cada ciclo (verificacion completa de unos 48 min, revision independiente y cierre por el vigilante) y Carlos pidio ciclos cortos sin tareas eternas. Las partes se usan como orden de commits dentro de la misma rama.

La duración (170 min) pasa de 60, así que se trocea en cuatro partes. Cada una se puede probar por separado y deja develop en verde.

### Parte a: lote en el hijo (CLI) con un desafío y cerrojo de confirmación
`Desafio` de lista; `presencia::lote_confirmado` con `MAX_LOTE`, `no-pendiente`, revalidación previa y parada en el primer fallo; `Cerrojo::tomar` con nombre de fichero y `confirmacion.lock`, tomado también por el `--confirmar so` suelto; `--vistas` y varios IDs en `approve`; N líneas más el cierre en `lib.rs`; formato aditivo del `Registro`. Tests P2.1, P2.2, P3.1 y P3.2, más el caso de `confirmacion-ocupada`, y adaptación de `confirmar_so_por_el_binario_…`. Cubre los criterios 2 (commits e informe) y 3. **55 min.**

### Parte b: bandeja con versión, acción de lote y trabajo asíncrono
`pendiente_de_ti[].version` y `MODO_TRABAJO` en `datos.rs`; `accion::ejecutar` de lote, con `PLAZO` por lote y `desconocido` para el hijo sin línea; `panel/trabajo.rs` con el hueco en memoria, el hilo y el 409; `ninguna_variable_…` recorriendo `src/panel/` con `read_dir`. Test P2.3; adaptación de `accion_lanza_un_hijo_limpio` y de `contrato_v1_…`. Depende de la a. **45 min.**

### Parte c: POST en el servidor con Origin obligatorio y modo trabajo
`leer_peticion` con `Content-Length`, el tope, `application/json` y el plazo total; orden de `responder` con `Origin` obligatorio en no GET/HEAD; rutas `POST /api/v1/trabajos` y `GET /api/v1/trabajos/<id>` solo en modo trabajo; `tc2 panel --trabajo`, sin `panel.json` ni reutilización. Tests P1.1 y P1.2; adaptación de `solo_get_y_head`, `toda_respuesta_lleva_csp…` y `panel_con_argumentos_…`. Cubre el criterio 1. Depende de la b. **50 min.**

### Parte d: adenda TASK-246 al ADR F11-1, referencia y guion manual
Adenda en `docs/adr/F11-1-panel-web.md`, con alternativas, decisión y motivo de cada punto de «Lo que necesita decisión»: el modo trabajo, `Origin` obligatorio, la versión vista, el trabajo en memoria, `confirmacion.lock`, 1+N diálogos, «Carlos presente × N», que matar el panel no cancela y que `finish` queda fuera del lote. `docs/referencia.md` (`--vistas`, `--trabajo`, motivos nuevos). Guion manual ampliado para el lote. Alta de los seguimientos: `finish` con N=1 y la punta exigida, y los trailers `Origen`/`Lote`. **20 min.**
