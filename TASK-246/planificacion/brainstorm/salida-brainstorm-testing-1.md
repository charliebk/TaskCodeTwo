# Brainstorm TASK-246 — rol testing, ronda 1

Pregunta: ¿cómo se demuestra que esto funciona y cómo envejece?
Fuentes leídas (develop `dc64963b`): `tareas/TASK-223/planificacion/plan-final.md` (Troceo, Parte c), adenda TASK-245 y sección TASK-223 de `docs/adr/F11-1-panel-web.md` (líneas 205-235, 274-295, 445-510), `crates/tc2/src/presencia.rs`, `crates/tc2/src/panel/{servidor,accion,datos,vivo}.rs`, `crates/tc2/src/plan/mod.rs:325-376`, `crates/tc2/src/terminar/mod.rs:108-164`, `crates/tc2/src/estado/cerrojo.rs`, `crates/tc2/tests/{presencia,panel_servidor,panel,aprobar}.rs`, `crates/tc2/tests/comun/{mod,presencia}.rs`. No he ejecutado cargo.

## Qué es observable sin llamar a ningún agente

1. **La respuesta HTTP del servidor real** (`tc2 panel` como hijo, el patrón `Servidor::arrancar` de `tests/panel_servidor.rs:82`): estado (403/202/409/405), cabeceras y cuerpo JSON. Hoy `responder` (`servidor.rs:409`) comprueba `Host` (421), luego `Origin` **solo si viene** (`is_some_and`, `:413`), luego método (405), luego token (401). El orden importa para los tests: un POST sin token da 401 antes de llegar a ninguna lógica nueva.
2. **La rama de estado y el remoto**: `Fixture::huella(bare, clon)` (`tests/comun/mod.rs:206`, refs del remoto y del clon más el status de los worktrees), `Fixture::rama_en` (`:167`) y `f.punta(bare)` + `rev-list --count antes..punta`. El trailer `Plan-Blob` de cada commit de `approve` (lo lee ya `t1_2_…` en `tests/aprobar.rs:675`) dice **qué versión** se selló, no solo cuántos commits hay.
3. **Las llamadas a los dobles**, con el `Registro` único y ordenado de `tests/comun/presencia.rs` (`confirmar <verbo> <id> <version>`, `token`, `resolver`) y el doble de `Lanzador` (`panel/accion.rs:70`, ya inyectable por `Entorno::lanzador`). Cuántas veces se pidió el gesto y cuántos hijos se lanzaron es observable sin Windows Hello.
4. **La línea de contrato por tarea** que devuelve cada hijo (`approve ok id=… commit=…`, `approve rechazada id=… motivo=version-cambiada`), que `accion::ejecutar` ya extrae del stdout del hijo sin reenviar stderr.
5. **El cerrojo del SO** `estado.lock` (`estado/cerrojo.rs`, `File::try_lock`), que toman `transaccion.rs:265` y `montaje.rs:194`: si el panel lo retiene durante el lote, el hijo espera `espera_cerrojo` y sale `Ocupado`. Es observable con escrituras reales, no con un doble que no escribe.

Lo que **no** es observable automáticamente, y hay que decirlo así en el `## Resultado`: cuántos diálogos de Hello ve Carlos. Con los dobles solo se cuenta `Confirmador::confirmar`; la firma del commit (`Git::ejecutar_firmado`) es un segundo gesto por `approve` (adenda TASK-245, decisión 4) que con la clave desechable de la fixture no se ve. Y en la prueba manual de la 245 el diálogo se aceptó por reconocimiento facial: un gesto así prueba presencia ante la pantalla, no intención sobre un lote concreto. Ningún test automático lo cubre; va al guion manual (ver «Cómo envejece»).

Cómo no depender de Hello en los tests (sin variables de entorno, que prohíbe `accion::tests::ninguna_variable_elige_el_confirmador`):
- **Camino HTTP** (servidor como proceso): la fixture aísla la configuración global de git (`GIT_CONFIG_GLOBAL` a su `gitconfig`, `comun/mod.rs:104`). Si además el test fija `user.signingkey` a la clave desechable sin frase (`f.clave_ssh()`), la comprobación previa de la acción da `clave-sin-proteger` (Windows con OpenSSH del sistema), `confirmacion` (Windows sin él) o `confirmacion-no-disponible` (fuera de Windows), **sin abrir ningún diálogo**: la misma tabla de motivos que `confirmar_so_por_el_binario_va_al_camino_confirmado` (`tests/aprobar.rs:791`). El motivo fijado hace de canario: si un día sale otro (o `ok`), es que se ha colado la configuración real y Hello pudo abrirse.
- **Camino del lote en proceso**: la función del lote (se llame como la llame arquitectura) recibe `&dyn Lanzador`. Un doble nuevo, `EnProceso`, en vez de lanzar un hijo llama a `tc2::plan::aprobar_confirmado` (o `terminar::terminar_confirmado`) con los dobles `Fijo`/`FirmaDesechable`, `Tokens` y `resolver` de `comun/presencia.rs` sobre un remoto y clon reales (`planificada(&f)`, `guardar_plan`, `comun::remoto::con_quien`, como `tests/aprobar.rs:592`), y devuelve un `Output` con la línea del informe. Así los commits son reales, la firma del desafío se verifica de verdad y no hay Hello.

## Plan de pruebas, cada una con su mutación

Presupuesto: de 1 a 3 por criterio; propongo 7. Todas con los dobles de la 245; ninguna con Hello.

### Criterio 1 — POST sin Origin propio responde 403 y la rama de estado no cambia

**P1.1 · `post_sin_origin_da_403_y_no_lanza_nada`** (en proceso, en `servidor.rs` `#[cfg(test)]` o con la entrada POST expuesta para tests).
Una petición POST a cada ruta de escritura (recorrer la lista declarada de rutas POST y `Verbo::TODOS`), con `Host` propio, **token bueno** y cuerpo JSON válido (`{ids, versiones}` de un lote real), y: (a) sin `Origin`, (b) `Origin: null`, (c) `Origin: http://evil.example`, (d) `Origin: http://127.0.0.1:<otro puerto>`. Esperado: exactamente 403; el doble de `Lanzador` con 0 órdenes; el `Registro` vacío; `f.huella(bare, clon)` igual antes y después. Control positivo en el mismo test: la misma petición con `Origin: http://127.0.0.1:<puerto>` **sí** llega al lanzador (≥1 orden o 202). Sin el control positivo, un servidor que diera 403 a todo POST pasaría.
- Mutación que la pone roja: volver a `p.cabecera("origin").is_some_and(|o| !origin_valido(..))` para POST (Origin opcional, como hoy en `servidor.rs:413`). Con el token bueno, (a) llegaría al lanzador.
- Segunda mutación: comprobar `Origin` solo en una ruta (p. ej. aprobar y no cerrar): la iteración sobre todas las rutas POST la caza.

**P1.2 · `post_como_curl_da_403_con_el_servidor_real`** (en `tests/panel_servidor.rs`, servidor como proceso, panel arrancado en modo trabajo con la orden que fije la tarea).
Lo que pide el criterio literalmente: «curl» con `Authorization: Bearer <token de panel.json>` y sin `Origin` → 403; `f.rama_en(&repo)` y `f.refs(&repo, &[])` iguales antes y después. Control positivo en el mismo test: con `Origin` propio responde 202 con un id de trabajo, y al consultar el trabajo (sondeo con plazo, no `sleep` fijo) el informe por tarea dice `rechazada motivo=<canario>` para la primera y `no-tocada` para la segunda; la rama sigue igual. Este control cubre además la fontanería asíncrona del criterio 2 por el camino real.
- Mutación: Origin opcional en POST → el caso sin Origin da 202 en vez de 403.
- Mutación: POST síncrono sin ruta de consulta del trabajo → la consulta da 404.
- Aviso de honestidad: aquí «la rama no cambia» casi no prueba nada, porque sin Hello el hijo se rechazaría igual. La prueba fuerte de «no escribe» es P1.1 (lanzador con 0 órdenes); P1.2 prueba el 403 en el binario real.

### Criterio 2 — Un lote de N tareas pide una confirmación y deja N commits; con fallo en una se para e informa por tarea

**P2.1 · `lote_de_tres_pide_un_gesto_y_deja_tres_commits`** (en proceso, `EnProceso` con escrituras reales).
Tres tareas en `approve` con plan guardado; lote `[TASK-001, TASK-002, TASK-003]` con las versiones leídas de la bandeja. Un único `Registro` compartido por el confirmador del lote y por los dobles de cada tarea. Esperado: `r.cuantas("confirmar") == 1` y esa línea nombra las tres tareas con sus tres versiones; `rev-list --count antes..punta` en el bare = 3; el trailer `Plan-Blob` de cada commit es la versión de **su** tarea (y el asunto, su ID); el informe trae tres `ok` por tarea.
- Mutación: confirmar por tarea (un `confirmar` por hijo, como hace hoy cada `aprobar_confirmado`) → `cuantas("confirmar") == 3`.
- Mutación: que el panel retenga `estado.lock` mientras corren los hijos → el segundo `approve` sale `Ocupado` y hay menos de 3 commits. Solo la caza un doble que escribe de verdad; con un `Lanzador` que solo apunta, pasaría en verde.
- Mutación: que la versión del desafío del lote no sea la de cada tarea (p. ej. la de la primera para todas) → el `Plan-Blob` de TASK-002/003 no casa.

**P2.2 · `lote_que_falla_en_la_segunda_para_e_informa_por_tarea`** (en proceso).
Igual, pero TASK-002 falla por una causa real del `approve` (su plan es el esqueleto, como `c3_el_esqueleto_no_se_aprueba`, `tests/aprobar.rs:189`), no por una línea inventada. Esperado: 1 commit en el bare (el de TASK-001, con su `Plan-Blob`); el lanzador con exactamente 2 órdenes (TASK-003 no se lanza); informe `TASK-001 ok`, `TASK-002 rechazada motivo=<el del esqueleto>`, `TASK-003 no-tocada`; ningún campo global de «hecho» a verdadero.
- Mutación: `continue` en vez de parar → 2 commits y 3 órdenes.
- Mutación: informe global en vez de por tarea (o perder el `ok` de TASK-001 al fallar la 2.ª) → la aserción por tarea se pone roja.
- La tarea que falla es la del **medio** a propósito: con la última fallando no se distingue «para» de «sigue», y con la primera no se ve que se conserve el resultado previo.

**P2.3 · `un_segundo_lote_con_el_primero_en_marcha_se_rechaza`** (en proceso; el cerrojo de un escritor).
Un `Lanzador` doble que se bloquea en un canal hasta que el test lo suelta (sin `sleep`). Con el primer lote en marcha, un segundo POST/lote (otra tarea y la misma) → 409 (u «ocupado») sin orden nueva en el lanzador; al soltar el primero, un tercer lote sí entra (control positivo: el cerrojo se suelta también si el lote falla).
- Mutación: quitar el cerrojo → el segundo lote llega al lanzador.
- Mutación: soltar el cerrojo solo en el camino bueno → el tercer lote, tras un lote fallido, se rechaza.

### Criterio 3 — Un plan cambiado entre la bandeja y la confirmación se rechaza

**P3.1 · `plan_cambiado_tras_la_bandeja_rechaza_el_lote_entero`** (en proceso, escrituras reales).
Tres tareas en `approve`; se lee la bandeja con `panel_de` (las versiones que vería la página); se publica un v2 del plan de **TASK-002** con `guardar_plan`; se lanza el lote con las versiones leídas. Esperado (ADR F11-1, sección TASK-223, regla 2: «el servidor rechaza el lote entero»): 0 commits de `approve` en el bare (el último es el del v2), `r.lineas()` vacío (se rechaza **antes** del gesto: la persona no confirma algo que ya no es lo que vio), lanzador con 0 órdenes e informe con `version-cambiada` en TASK-002 y el lote rechazado.
- Mutación: no revalidar (ignorar las versiones del cuerpo) → 3 commits, uno de ellos sellando el v2 que nadie vio.
- Mutación: revalidar solo la primera tarea → por eso cambia la del medio.
- Mutación: rechazar solo la tarea cambiada y seguir con las demás → 2 commits; la regla 2 pide 0.

**P3.2 · `la_version_confirmada_es_la_que_sella_el_hijo`** (en proceso; la ventana entre la revalidación del panel y la lectura del hijo).
Lote de una tarea; `EnProceso` publica el v2 justo **antes** de delegar en el `approve` confirmado (la carrera tras la revalidación del panel). Esperado: `approve rechazada id=TASK-001 motivo=version-cambiada`, ningún commit de `approve`, v2 en el remoto (como `t1_3_…`, `tests/aprobar.rs:699`, pero por el lote).
- Mutación: que el hijo vuelva a leer la versión de la rama de estado (`version_del_plan` en `plan/mod.rs:362`, lo que hace hoy) en vez de usar la que confirmó la persona en el lote → `approve ok` sellando el v2.
- Si arquitectura decide que el hijo no recibe la versión, esta prueba sale roja con el código de hoy: es justo el hueco TOCTOU que no cubre `t1_3` (que solo mira la ventana entre el gesto y el sello dentro de un mismo proceso).

## Aserciones trampa que hay que evitar en esta tarea concreta

1. **403 sin token**: un POST sin `Authorization` da 401 antes de mirar nada nuevo; si el test acepta «no 2xx» o solo «rama sin cambios», pasa con Origin opcional. Hay que mandar token bueno y `Host` propio, y exigir **exactamente** 403.
2. **«La rama no cambia» como única prueba**: por HTTP y sin Hello, el hijo se rechaza igual con o sin Origin; la rama no cambiaría tampoco con la mutación. Lo que prueba es «0 órdenes al lanzador» (en proceso) más el 403.
3. **Contar commits en el clon y no en el bare**, o contar sin mirar el `Plan-Blob`: 3 commits no dicen que cada uno selle la versión de su tarea.
4. **«Una confirmación» = una llamada a `Confirmador`**: cierto para el desafío, falso para los diálogos que ve Carlos (`approve` firma además el commit: 1 + N gestos en un lote de N). El test debe llamarse por lo que prueba y el `## Resultado` decir el número real medido en la prueba manual.
5. **Doble de `Lanzador` que solo apunta en P2.1**: esconde el bloqueo de `estado.lock` entre panel e hijos. Al menos un test del lote con escrituras reales.
6. **Fallo o cambio en la primera o la última tarea**: no distingue «para» de «sigue» ni «revalida todas» de «revalida la primera». Siempre la del medio.
7. **`sleep` fijo para esperar al trabajo asíncrono**: o se vuelve lento o intermitente. Sondeo con plazo y estado final explícito; y el `pedir` de `panel_servidor.rs:250` corta a los 3 s, así que un POST síncrono que tarde más saldría como «sin respuesta», no como fallo claro.
8. **Comparar textos del diagnóstico en español**: se compara la línea de contrato y el `motivo`, como el resto de la suite.
9. **Un test que afirme que curl no puede**: con `Origin: http://127.0.0.1:<puerto>` y el token de `panel.json`, curl pasa (adenda TASK-245, «`Origin` no es prueba de RR-04»). El test del 403 es defensa CSRF; su nombre y su comentario no pueden venderlo como prueba de persona (sería Disfraz, regla 4D).
10. **Fijar la configuración real de git por descuido**: si un test del servidor no aísla `GIT_CONFIG_GLOBAL` y el panel lee la `user.signingkey` FIDO de Carlos, se abre Hello en mitad de `cargo test`, y con reconocimiento facial puede aceptarse solo. El motivo canario de P1.2 lo detecta.

## Qué pruebas existentes cambian de expectativa

| Test | Hoy | Qué cambia |
|---|---|---|
| `panel_servidor.rs::solo_get_y_head` (`:603`) | POST a `/api/v1/panel` con token y sin Origin → 405, `Allow: GET, HEAD` | Depende del orden de comprobaciones: si Origin se exige a todo POST antes del método, pasa a 403. Propuesta: separar en (a) POST a una ruta que no es de escritura, **con Origin propio** → 405, y (b) PUT/DELETE/PATCH/OPTIONS → 405 (sigue de red); la ruta de acción anuncia `Allow: POST`. El nombre deja de ser cierto en modo trabajo; en modo lectura se queda como está. |
| `panel_servidor.rs::toda_respuesta_lleva_csp_nosniff_y_el_mime_cerrado` (`:681`) | `POST /` con cookie y sin Origin → 405 | Puede pasar a 403. Añadir a la tabla las respuestas nuevas (202 JSON, 409, 403 de POST) para que también lleven CSP, `nosniff` y sin CORS. |
| `panel_servidor.rs::origin_ajeno_se_rechaza` (`:580`) | GET | Sigue valiendo de red; P1.1 añade la variante POST. |
| `panel_servidor.rs::el_segundo_arranque_reutiliza_el_panel_vivo` (`:499`) | Reutiliza por `panel.json` | Sigue en lectura. Falta su contrario (requisito de la adenda 245): un panel en modo trabajo **nunca** se reutiliza. Fuera del presupuesto de criterios; si no entra, anotarlo como hueco. |
| `panel.rs::panel_no_escribe_nada` (`:676`) y `panel.rs:145` (`modo == "lectura"`) | `--json` solo lee | Siguen de red: el modo lectura no puede ganar escrituras. Conviene un control: panel en modo lectura + POST con Origin y token → 405 y ningún hijo (mutación: montar las rutas POST también en lectura). |
| `panel.rs::contrato_v1_solo_crece_de_forma_aditiva` (`:392`) | Raíz nueva exacta `["coste", "pendiente_de_ti"]` | Si la bandeja lleva la versión (hace falta para revalidar: hoy `Pendiente` es `{id, titulo, puerta, desde}`, `datos.rs:119`) o aparece `bandeja[]`, se actualiza la lista y la adenda nombra el módulo dueño. |
| `panel/accion.rs::tests::accion_lanza_un_hijo_limpio` (`:268`) | `args == [orden, id, "--confirmar", "so"]` | Si el hijo recibe la versión confirmada o la firma del lote, cambian los argumentos; la aserción «cada argumento uno solo, sin tokens en el entorno» se conserva. |
| `panel/accion.rs::tests::ninguna_variable_elige_el_confirmador` (`:336`) | Lista **a mano** de 8 ficheros con `include_str!` | Todo fichero nuevo de `panel/` (lote, trabajo) debe entrar en la lista; si no, una lectura de entorno nueva en él pasa sin verse. |
| `aprobar.rs::confirmar_so_por_el_binario_va_al_camino_confirmado` (`:785`) | Casos de `uso` de `--confirmar` | Si se añade una opción para la versión o el lote, añadir los casos de `uso` y que **no** la pueda usar el camino de terminal. |
| `aprobar.rs::t1_1/t1_2/t1_3/t2` y `terminar.rs::t1_finish_…` | Camino de una tarea | Siguen valiendo de red sin cambios: el lote no puede saltárselos. |
| `panel.rs::panel_con_argumentos_que_no_son_suyos_es_uso` (`:690`) | Texto `panel [--json] [--puerto N]` | Cambia si el modo trabajo es una opción de `panel`. |

## Cómo envejece

1. **Una ruta POST nueva sin Origin.** Si la comprobación va por ruta, la siguiente acción (p. ej. `pedir-cambios` o `merge-pr`) la olvida. Que P1.1 recorra una lista declarada de rutas POST (y `Verbo::TODOS`), no una ruta escrita a mano: una ruta nueva entra en el test sin tocarlo. Mejor aún si la comprobación vive antes del enrutado de POST.
2. **Un verbo nuevo en `Verbo`** (la bandeja ya distingue `merge-pr`, que hoy se resuelve con `finish`): los tests del lote deben iterar `Verbo::TODOS` para fallo a mitad y TOCTOU, porque la versión de `finish` es la punta de la rama (`version_de_la_rama`), no el `Plan-Blob`. Un TOCTOU probado solo con `approve` deja sin red el lote de `finish`.
3. **`ninguna_variable_elige_el_confirmador` con lista fija**: dentro de seis meses habrá `panel/lote.rs` o `panel/trabajo.rs` fuera de la lista. Propuesta: leer `src/panel/` con `read_dir` en tiempo de test (`env!("CARGO_MANIFEST_DIR")`) en vez de `include_str!` fichero a fichero.
4. **El formato del `Registro`** (`confirmar <verbo> <id> <version>`) supone un ID por desafío. El desafío del lote lo rompe; si se cambia sin cuidado, los tests de la 245 (`t1_2` compara `r.lineas()` exactas) se tocan a la vez. Un formato aditivo para el lote (una línea por lote con la lista) los deja intactos.
5. **Estado del trabajo en memoria**: al reiniciar el panel la consulta del trabajo da 404, y el lote cortado a medias solo se reconoce por la rama de estado. Debe estar documentado y, si se toca, con un test de «reanudar reconoce lo hecho» (regla 3 de la sección TASK-223; fuera del presupuesto de esta tarea).
6. **Tiempos**: `PLAZO` de 600 s por hijo, `ESPERA_LECTURA` de 5 s y el corte de 3 s del `pedir` de los tests. Cualquier camino síncrono que se cuele en el POST sale como intermitencia en Windows, no como fallo claro. Los tests de cerrojo con canales, nunca con `sleep`.
7. **Hello y su política**: los tests no ven si el gesto es PIN, huella o cara. En la prueba manual de la 245 bastó la cara, así que un diálogo lanzado por el agente con Carlos delante puede aceptarse sin intención. El guion manual de la parada (adenda 245, pasos 1-8) hay que ampliarlo para el lote: cuántos diálogos salen en un lote de 3 (lo esperado: 1 + 3 con `approve`), qué dice cada uno y si el reconocimiento facial lo acepta sin pulsar nada. Repetirlo al cambiar la política de Hello, de máquina o de OpenSSH.
8. **Plataformas**: los tests en proceso fijan `es_windows: true` en `Entorno` y no dependen de la plataforma; el canario de P1.2 lleva la misma tabla de motivos por plataforma que `aprobar.rs:791`. Si el OpenSSH del sistema cambia de ruta (`SSH_KEYGEN_SISTEMA`), el motivo canario cambia y el test lo dice, en vez de abrir Hello.
