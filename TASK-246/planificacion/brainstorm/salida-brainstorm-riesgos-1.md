# Brainstorm TASK-246 — rol riesgos (ronda 1)

Pregunta: ¿por dónde se rompe esto? (POST del panel con `Origin` obligatorio, lote de N con una confirmación, trabajo asíncrono, cerrojo de un escritor, revalidación de la versión.)

Fuentes leídas (develop `dc64963b`): `crates/tc2/src/presencia.rs`, `crates/tc2/src/panel/{servidor,accion,vivo}.rs`, `crates/tc2/src/plan/{mod,aprobar}.rs`, `crates/tc2/src/terminar/mod.rs`, `crates/tc2/src/estado/{cerrojo,transaccion}.rs`, `crates/tc2/src/actualizar_cli.rs` (`ejecutar_con_limite`), `docs/adr/F11-1-panel-web.md` (modo trabajo, sección TASK-223, adendas 244 y 245), `tareas/TASK-223/planificacion/plan-final.md` (Troceo, parte c). No he ejecutado nada: todo lo que sigue sale de leer el código; lo que no he podido comprobar lo marco como **no verificado**.

Contexto nuevo: en la prueba manual de la TASK-245, Windows Hello con reconocimiento facial acepta el diálogo de `--confirmar so` en cuanto Carlos está delante de la cámara. El gesto prueba **presencia**, no **intención**. Carlos acepta ese riesgo (TASK-257). Este documento mide cuánto lo amplía la parte c.

---

## Modos de fallo, ordenados por gravedad

### R1 (CRÍTICO) Un POST que no distingue a Carlos del agente aprueba N tareas con un gesto que, con Hello facial, solo dice «Carlos está delante»

Escenario concreto. Carlos está en su mesa leyendo otra cosa. El agente, que corre como el mismo usuario del SO, tiene tres caminos para lanzar el lote, y ninguno lo para la capa HTTP:

1. **curl con `Origin` falsificado.** Lee `token` de `<git-common-dir>/taskcodetwo/panel.json`, que `vivo::escribir` deja en claro con permisos del usuario (`vivo.rs:28-45,74-79`), y manda `curl -H "Origin: http://127.0.0.1:P" -H "Authorization: Bearer <token>" -X POST …/lote`. `origin_valido` (`servidor.rs:370`) solo compara cadenas. Lo reconoce la propia adenda 245 («`Origin` no es prueba de RR-04», `F11-1-panel-web.md:484`).
2. **Su navegador con la cookie de Carlos.** Con `claude-in-chrome` o `playwright` pulsa el botón dentro del panel de verdad. El `Origin` es el propio y la cookie `SameSite=Strict` viaja (`F11-1-panel-web.md:478`).
3. **Saltarse el panel.** `tc2 approve TASK-X --confirmar so` hace el mismo camino sin servidor (`plan/mod.rs:354-376`).

En los tres casos el sistema abre el diálogo de Hello, que **no dice qué tarea se confirma** (`F11-1-panel-web.md:479`). Con reconocimiento facial se acepta solo. Resultado: el agente aprueba planes que escribió él mismo, que es justo lo que prohíbe RR-04.

**Qué añade la parte c.** El camino 3 ya existe con la TASK-245 y lo cubre la TASK-257. La parte c lo amplía de dos formas:

- **Rendimiento por diálogo.** Si «una confirmación» quiere decir un solo desafío para N tareas, un gesto de presencia vale N aprobaciones en vez de una.
- **Camuflaje.** El lote normaliza una ráfaga de diálogos de Hello (ver R2: un `approve` de N son al menos N+1). Si mientras corre el lote el agente lanza su propio `tc2 approve TASK-Z --confirmar so` o un `git commit -S` (con `user.signingkey` apuntando a la `-sk`, cualquier firma de git saca Hello), ese diálogo de más se pierde en la ráfaga. La cara lo acepta igual. Con PIN, Carlos tampoco se daría cuenta de que ha tecleado N+2 veces en vez de N+1.

**Contenciones concretas** (ninguna cierra el hueco de la cara, que es de la TASK-257; reducen lo que añade el lote):

- **C1.1 Lote sin `finish` en esta tarea**, o `finish` con N=1. `finish` en `local` integra la rama en `develop` (`terminar/mod.rs:347-379`, `integrar`), y eso no tiene vuelta atrás. Un `approve` no querido se neutraliza con un plan v2 (adenda 245). Si se mantiene `finish` en el lote, el tope tiene que ser 1.
- **C1.2 Tope de N** en el cuerpo del POST, con el mismo número que ya existe para lotes firmados: `MAX_HITO = 20` (`plan/aprobar.rs:303`). Para el lote del panel recomiendo bastante menos (5), por el número de diálogos (R2) y el plazo (R7).
- **C1.3 Ventana de confirmación exclusiva.** Un cerrojo del SO en un fichero propio (`<común>/taskcodetwo/confirmacion.lock`, con el mismo patrón que `estado/cerrojo.rs:37`, `File::try_lock`) que toma el lote durante toda su duración. Cualquier `--confirmar so` que no sea del lote, y que llegue mientras tanto, sale con `rechazada motivo=confirmacion-ocupada` **antes** de pedir el gesto. Corta el camuflaje con el binario honesto. Un `tc2` compilado por el agente se lo salta (límite ya aceptado en la adenda 245, A5), y un `git commit -S` suelto también: eso queda para la TASK-257.
- **C1.4 Huella auditable.** Cada commit del lote lleva un trailer `Origen: panel` y `Lote: <id> <k>/<N>` (ya previsto como seguimiento en `F11-1-panel-web.md:479`). Además, `tc2 board` o `tc2 doctor` avisan de «N aprobaciones desde el panel en las últimas 24 h». Es detección, no prevención: se dice así en la adenda.
- **C1.5 El lote apagado por defecto.** Se enciende con una clave de la configuración de la **base** (`origin/develop`, leída con `config::de_base`, como `terminar/mod.rs:328`). Para encenderlo el agente necesita un PR revisado, no basta con editar un fichero local.
- **C1.6 `panel.json` sin token en modo trabajo.** El panel de trabajo no escribe el token en `panel.json`; o no escribe `panel.json` y usa un fichero propio (ver R9). La URL solo sale por la terminal de quien lo lanza, como pide la adenda 245 (`F11-1-panel-web.md:485`). Esto cierra el camino 1 para un agente que no lanzó el panel. No cierra el 2 ni el 3.
- **C1.7 Honestidad en la adenda al ADR.** Una frase explícita: «con Windows Hello facial, el lote equivale a *Carlos presente* × N; `Origin`, token y cookie solo cierran CSRF y DNS rebinding, nunca un proceso local». Y en la página del lote, antes de enviar: «vas a ver N+1 diálogos; si ves más, cancela».

### R2 (CRÍTICO para el criterio 2) «Una confirmación» no puede querer decir un solo gesto en `approve`: cada commit firmado pide el suyo

Evidencia:
- `Aprobar::sello` es `Sello::Firmado` (`plan/aprobar.rs:184-188`) y el commit se firma con `ejecutar_firmado` (`git/estado.rs:733`).
- La adenda 245 lo dice: «un `approve` confirmado son dos gestos» (`F11-1-panel-web.md:466`). Con la clave `-sk`, cada firma pide Hello (fase 0, paso 3).
- Un lote de N `approve` que deje **N commits** (lo que pide el criterio) son **N firmas de commit**, es decir N gestos, más el de la confirmación: **N+1** como mínimo.
- Con PIN son N+1 PIN. Con la cara no se nota, y por eso el criterio parecería cumplirse en la prueba manual de Carlos y no se cumpliría con PIN.

Además, el reintento de la transacción multiplica los gestos. `transaccion.rs:263-288` repite el `intento` hasta 5 veces si el remoto avanza, y cada intento **construye y firma un commit nuevo**: otro diálogo. Si el agente empuja a la rama de estado mientras corre el lote (cosa normal: `review`, `plan` de otra tarea), Carlos ve diálogos de más que no sabe explicar. Eso entrena justo el hábito que R1 explota.

Contenciones:
- **C2.1** El criterio y la adenda cuentan **desafíos**, no gestos. El test con el doble cuenta llamadas a `Confirmador::confirmar`, y el guion manual anota el número real de diálogos (N+1 sin reintentos).
- **C2.2** Si Carlos quiere de verdad un solo gesto, la única forma que no rompe RR-04 es **un commit firmado con N `Plan-Blob`**, que ya existe en `AprobarHito` (`plan/aprobar.rs:308-414`, todo o nada). Pero eso contradice «N commits» y «se para e informa por tarea». Es una decisión humana, no técnica. Firmar los commits con otra clave sí rompe RR-04: GitHub dejaría de verificarlos como de Carlos (`F11-1-panel-web.md:480`).

### R3 (CRÍTICO) Pasar «una confirmación» de un proceso a N hijos crea un portador que se puede reutilizar

El plan de la 223 dice «subproceso, uno por tarea» (`plan-final.md:5`) y el código de la parte b lanza un hijo por tarea, cada uno con **su propio** desafío (`panel/accion.rs:124-178`; el hijo llama a `quien_confirmado` en `plan/mod.rs:364` y `terminar/mod.rs:157`). Hoy la firma se crea y se verifica **dentro del mismo proceso**, en un temporal propio que se borra al soltarlo (`presencia.rs:379-395,531-563`): no hay nada que reutilizar.

Para tener «una confirmación para N» con hijos por tarea, el panel (o el primer hijo) tendría que firmar un desafío de lote y **pasárselo** a los demás, por argumento, fichero o entorno. Ese artefacto es un portador: el agente lo lee, porque es el mismo usuario, y lo vuelve a presentar:
- tras un fallo parcial, para correr la tarea k+1 cuando Carlos ya ha dejado el lote;
- o en otro hijo con otra tarea, si la verificación no ata el ID y la versión de cada uno.

Además, la decisión (a) del ADR pone la confirmación «en el camino de la firma», en el proceso que opera (`F11-1-panel-web.md:222-227`). Verificarla en un hijo distinto de quien la pidió la aleja de ese camino.

Contenciones:
- **C3.1 (recomendada)** Un **solo hijo por lote**, algo como `tc2 approve --lote TASK-A@<blob>,TASK-B@<blob> --confirmar so`. Hace un desafío con la lista ordenada de `(id, versión)`, un gesto, y después las N transacciones en secuencia dentro del mismo proceso. No viaja ningún artefacto entre procesos, y la regla «se construye en el proceso que opera» sigue valiendo.
- **C3.2** Si arquitectura mantiene un hijo por tarea, el artefacto tiene que ser de un solo uso por `(lote, id)`, con caducidad corta (menos que `ESPERA_GESTO`, 180 s, `presencia.rs:63`) y un registro de nonces consumidos en disco **con cerrojo del SO**, porque son procesos distintos. Cada hijo verifica que su `(id, versión)` está en la lista firmada. Es bastante más superficie, y yo no la elegiría.

### R4 (IMPORTANTE) La versión de `finish` no se exige: el desafío la firma y después se integra otra punta

Evidencia:
- En `terminar/mod.rs:155-157`, `version_de_la_rama` entra en el desafío y no se vuelve a usar en ningún otro sitio. El grep de `version` en ese fichero solo da esas líneas.
- `paso` (`terminar/mod.rs:315-379`) trae el remoto e integra la rama tal como esté en ese momento.
- `approve` sí compara: `Aprobar::aplicar` rechaza con `version-cambiada` (`plan/aprobar.rs:201-212`).

Escenario: Carlos revisa en la bandeja el `merge-pr` de TASK-Y con la punta `abc`. Entre la bandeja y el gesto, o entre el gesto y `integrar`, el agente empuja `def` a la rama de la tarea. `finish` cierra e integra `def`. Si la puerta de la Regla 4D sobre el informe del commit lo pararía es algo que **no he verificado**: depende de que `en_seco` exija el informe del head exacto en `local`.

Además, `version_de_la_rama` devuelve `-` si no encuentra la rama (`presencia.rs:309-327`). Un desafío con `version=-` no ata nada.

El criterio 3 («plan cambiado se rechaza») solo habla de `approve`. Si el lote incluye `finish`, el mismo TOCTOU queda abierto en la operación que no tiene vuelta atrás.

Contenciones: `finish` confirmado compara la punta del desafío con la que integra, dentro del mismo proceso y justo antes de `integrar`, y con `-` se rechaza. Si eso no entra en esta tarea, C1.1 (sin `finish` en el lote).

### R5 (IMPORTANTE) La bandeja no lleva versión: el TOCTOU del criterio 3 no tiene contra qué comparar

Evidencia:
- `pendiente_de_ti[]` es `{id, titulo, puerta, desde}` (adenda 244, `F11-1-panel-web.md:436`), sin hash. La adenda dice que «esa lista (con hash) llega con las partes b y c» (`:442`).
- Hoy el hijo **relee** la versión del plan en su arranque (`plan/mod.rs:361-362`) y la confirma. Si el plan cambió entre la bandeja y el POST, el hijo confirma el **nuevo**, y Hello no enseña la versión.

Así que, sin que el POST lleve la versión vista y el hijo la reciba, el criterio 3 no se cumple aunque el test pase con una comparación en el servidor. Comparar en el servidor y lanzar después deja una ventana entre esa comparación y la lectura del hijo.

Contenciones:
- La versión vista viaja en el POST (`[{id, version}]`), y el hijo la recibe como argumento (por ejemplo `TASK-A@<blob>`, C3.1).
- El hijo la compara con la que lee **antes de pedir el gesto**, y otra vez dentro de `aplicar` (ya existe con `con_version`). Si son distintas, `rechazada motivo=version-cambiada` sin diálogo.
- El campo nuevo de la bandeja es aditivo (ver Compatibilidad).

### R6 (IMPORTANTE) El cerrojo de un escritor, mal elegido, se bloquea con el hijo o no cubre dos paneles

- **Bloqueo mutuo.** La transacción del hijo toma `estado.lock` con 60 s de espera (`transaccion.rs:132,140,265`). Si el panel toma **ese mismo** cerrojo durante el lote, el hijo espera 60 s y sale con `agotada motivo=cerrojo`. Todas las tareas fallan con un motivo que parece de concurrencia. El cerrojo del lote tiene que ser un fichero distinto (`lote.lock`; o el `confirmacion.lock` de C1.3, que puede hacer de los dos).
- **Dos paneles.** La adenda 245 manda que un panel de trabajo «nunca se reutiliza; siempre arranca uno nuevo» (`F11-1-panel-web.md:485`), así que puede haber **dos paneles de trabajo vivos** en el mismo clon, o uno en cada worktree (comparten carpeta común). Un `Mutex` en memoria no los coordina. El cerrojo tiene que ser del SO, en `<común>/taskcodetwo/` (`huella::en_comun`), que se suelta solo si el proceso muere (`cerrojo.rs:6-9`).
- **Hello con el cerrojo tomado.** La firma del commit ocurre **dentro** de `intento`, con `estado.lock` tomado (`transaccion.rs:265-279`; `commit-tree -S` en `git/estado.rs:733`). Mientras Carlos tarda en el diálogo (hasta el `PLAZO` de 600 s, `accion.rs:31`), cualquier escritura del agente en la rama de estado espera 60 s y sale `agotada`. Con un lote de N, el agente se queda N veces sin escribir. Si su automatización reintenta en bucle, empuja en cuanto el cerrojo se suelta, y eso provoca reintentos del lote y más diálogos (R2). Hay que medirlo y avisar en la página; no lo arregla esta tarea.

### R7 (IMPORTANTE) Plazos que no casan: el gesto, la transacción y el `PLAZO` del hijo

- `PLAZO = 600 s` por hijo (`accion.rs:31`). Con C3.1 (un hijo por lote), N tareas con su firma de commit cada una, más reintentos con espera exponencial (`base` de 2 s, hasta 5 intentos, `transaccion.rs:138-139,294-299`), pueden pasar de 600 s.
- Al cumplirse, `ejecutar_con_limite` mata el árbol del hijo (`actualizar_cli.rs:462+`) **a mitad de una tarea**. Lo que queda depende de en qué punto lo mate (ver Estados intermedios).
- El plazo del lote tiene que ser una función de N (por ejemplo `N × (ESPERA_GESTO + margen)`), con el tope de N de C1.2, y no la constante de una tarea.

### R8 (IMPORTANTE) El servidor hoy no lee cuerpos: un POST mal leído es un 400 aleatorio o una conexión colgada

Evidencia: `leer_peticion` (`servidor.rs:301-340`) corta en `\r\n\r\n` y **descarta** lo que llegó detrás en el mismo búfer. No conoce `Content-Length` ni `Transfer-Encoding`. `ESPERA_LECTURA` (5 s) cuenta por lectura, no en total (`:34,288`). `MAX_CONEXIONES = 64` (`:40`).

Riesgos al añadir el POST:
- Leer el cuerpo con `read_to_end` cuelga, porque la conexión no se cierra.
- Aceptar `chunked` sin parsearlo bien.
- No poner tope al cuerpo, o JSON sin límite de N.
- Un emisor lento que manda un byte cada 4 s ocupa un hilo indefinidamente. Lo puede hacer cualquier proceso local para agotar los 64 hilos y dejar el panel sin `GET` durante el lote.

Contenciones: exigir `Content-Length` (sin `chunked`: 411/400) con un tope (por ejemplo 16 KiB, como `MAX_CABECERA`); plazo total por petición; `Content-Type: application/json` obligatorio. Esto último además obliga al navegador a una *preflight* CORS en cualquier envío desde otro origen, y la *preflight* acaba en 405 (`servidor.rs:418-419`) sin `Access-Control-Allow-*`. Es una segunda barrera contra CSRF aunque fallara `Origin`. El POST solo se monta en modo trabajo: en lectura sigue el 405 actual, y el criterio «no escribe nada» de la F11-2 sigue en pie.

### R9 (IMPORTANTE) `panel.json` compartido entre lectura y trabajo, y binarios viejos que lo reutilizan

- `vivo::confirmado` (`vivo.rs:116-120`) **no compara `modo`**. La adenda 245 lo exige para la parte c, pero **el `tc2` que ya está instalado** en la máquina, o cualquier binario anterior a esta tarea, no lo hará. Si el panel de trabajo escribe `panel.json` en la ruta de siempre, un `tc2 panel` viejo, lanzado por el agente o por Carlos desde otro proyecto, lo da por vivo e imprime y abre **su URL con el token** (`servidor.rs:149-162`): reutiliza un panel de trabajo como si fuera de lectura.
- El panel de trabajo, que «siempre arranca uno nuevo», sobrescribe el `panel.json` del de lectura vivo. `borrar_si_es_mio` (`vivo.rs:83-87`) evita el borrado cruzado, pero el de lectura se queda sin fichero.

Contención: el modo trabajo no escribe `panel.json`. Si necesita estado propio, usa un fichero con otro nombre (`panel-trabajo.json`, sin token) que los binarios viejos no conocen.

### R10 (MENOR) CSRF y DNS rebinding: cubiertos si `Origin` es obligatorio y exacto. Ojo con dos detalles

- **Otros puertos de `127.0.0.1` son del mismo sitio.** Las cookies no se separan por puerto y `SameSite` ignora el puerto. Una página servida por otro proceso local, por ejemplo un servidor de desarrollo que lance el agente en `127.0.0.1:5173`, envía la cookie `tc2_panel_P` en un `<form method=POST>`. La cookie de `SameSite=Strict` (`servidor.rs:433-437`) **no** lo para. Lo para `Origin` (`http://127.0.0.1:5173` ≠ propio). Por eso `Origin` tiene que ser obligatorio en POST, y no `is_some_and` (`servidor.rs:413-414`), que deja pasar la ausencia.
- **`Origin: null`** (iframes en *sandbox*, `file://`, redirecciones entre orígenes) tiene que dar 403. Con la comparación exacta ya lo da; hay que mantenerlo.
- **DNS rebinding**: lo cierra `host_valido` con 421 (`servidor.rs:362-367,410`), y además el `Origin` no coincidiría. No veo hueco nuevo.
- **Cabeceras duplicadas**: `cabecera` toma la primera (`servidor.rs:67-72`). Un navegador no manda dos `Origin`. Un proceso local sí, pero ese ya pasa con una sola falsa (R1).

### R11 (MENOR) Gesto desperdiciado en tareas ya hechas

`approve` de una tarea ya aprobada sale `SinCambios` sin comparar la versión (`plan/aprobar.rs:201`, `.filter(|_| !t.plan_aprobado)`). Pero el hijo pide el gesto **antes** (`plan/mod.rs:363-364`). Un reintento del lote entero, tras un fallo parcial, pide gestos de tareas ya hechas: más diálogos sin motivo, que alimentan R1 y R2. Contención: comprobar antes del gesto (solo como orientación, nunca como autoridad) y quitar del lote lo ya aprobado, informándolo como `ya-hecha`.

---

## Estados intermedios y fallos parciales

| Punto de corte | Qué queda | Qué hay que hacer |
|---|---|---|
| Desafío firmado, hijo muerto antes de `transaccion` | Nada escrito. El temporal de la firma se borra en `Drop` (`presencia.rs:391-395`) **salvo** si lo mata `taskkill /T`: entonces `%TEMP%\tc2-confirmacion-<azar>` se queda con `desafio` y `desafio.sig` | Inocuo, porque la firma no se puede reutilizar: se verifica en el proceso contra un `nonce` que ya no existe. Pero ensucia `%TEMP%`. Barrido de restos de más de un día al arrancar |
| Dentro de `intento`, `estado.lock` tomado y diálogo de firma de commit abierto | El SO suelta el cerrojo si el proceso muere (`cerrojo.rs:6-9`). El commit no está publicado | Nada que reparar. La tarea sale como «no hecha» y el siguiente lote la repite |
| Commit firmado y publicado, hijo muerto antes de imprimir su línea | La rama de estado tiene la aprobación, pero el panel no tiene línea (`sin-respuesta` o `sin-linea`, `accion.rs:157-176`) y la marca como fallo | El informe por tarea no puede decir «falló» cuando es «desconocido». Hay que releer la rama de estado tras cualquier `sin-respuesta` y resolver el estado real (`aprobada` / `no aprobada`) antes de informar. Sin esto, Carlos repite el lote y el reintento pide gestos de más (R11) |
| `finish` en `local` muerto entre `integrar` y el commit de cierre | Merge en `develop` sin el cierre en la rama de estado: es el «merge sin `finish`» de la sección TASK-223 (`F11-1-panel-web.md:289`) | `finish` converge si se relanza (tests de convergencia, `terminar.rs:354,581` según el plan 223; **no verificado por mí**). Pero con el desafío otra vez. Por eso C1.1: sin `finish` en el lote |
| Panel muerto (Ctrl+C, terminal cerrada) con el lote en marcha | El estado del trabajo vive en memoria (`plan-final.md:16`) y se pierde. **El hijo sigue**: `grupo_propio` (`actualizar_cli.rs:469`) lo pone en su propio grupo y no hay Job Object (`F11-1-panel-web.md:483`), así que nada lo mata con el padre. Sigue firmando y escribiendo sin nadie que lea su salida, y los diálogos de Hello siguen saliendo para una página que ya no existe | Aceptable si queda escrito. El siguiente arranque recalcula la bandeja desde la rama de estado. La adenda debe decir que matar el panel **no cancela** el lote, y que para cancelar hay que cerrar el diálogo de Hello |
| Fallo en la tarea k (`version-cambiada`, `agotada`, identidad, Denegada) | k−1 commits; k con su motivo; k+1..N «no tocadas» | Parar en el primer fallo (ya acordado). `agotada motivo=cerrojo` debe marcarse como **reintentable** y distinguirse de un rechazo |
| Dos POST seguidos (doble clic, dos pestañas, agente y persona) | Sin cerrojo del SO, dos lotes concurrentes; con él, 409 en el segundo | 409 con el id del trabajo en curso; nunca dos lotes, tampoco entre dos paneles (R6) |
| Reintento de transacción por carrera con el agente | Cada intento firma un commit nuevo: otro diálogo (R2) | Contar los reintentos en el informe por tarea (`intentos=`), para que los diálogos de más tengan explicación |

---

## Compatibilidad hacia atrás

- **Contrato v1**: añadir la versión por tarea a la bandeja (nuevo `bandeja[]` o un campo en `pendiente_de_ti[]`) es aditivo y lo vigila `contrato_v1_solo_crece_de_forma_aditiva` (adenda 244). Lo que **no** debe hacerse es cambiar la forma de `pendiente_de_ti` (`{id, titulo, puerta, desde}`), ya publicada.
- **`panel.json`**: binarios anteriores no comparan `modo` (R9). La única forma compatible es que el modo trabajo no escriba en ese fichero.
- **Commits de la rama de estado**: los trailers nuevos (`Origen`, `Lote`) tienen que pasar por los lectores existentes sin cambiar nada: `AnotacionConDueno::leer` para `cerrada_por` (adenda 130, decisión 2) y la detección de `Plan-Blob`. **No verificado** que un trailer desconocido se ignore; hay que comprobarlo con un commit real antes de añadirlo. Si no se ignora, el trailer va en el cuerpo, no en las líneas de anotación.
- **CLI**: añadir `--lote` o `ID@version` a `approve` no puede cambiar `sacar_confirmar` (`presencia.rs:331-355`) ni el `uso` de `confirmar-solo-tarea` (`plan/mod.rs:333-344`). Hoy `--hito` con `--confirmar so` es `uso`, y debe seguir siéndolo o pasar a ser explícito, nunca aceptarse por accidente.
- **Proyectos 0.16** (TaskCodeTwo y CivilBoots, `F11-1-panel-web.md:237-242`): sin bandeja ni modo trabajo. El POST tiene que dar un rechazo claro (no un 500) si el proyecto es `Fuente016`.
- **macOS y Linux**: `confirmacion-no-disponible` (`presencia.rs:191-195`). El lote debe rechazar **entero, antes de lanzar nada**, y no N veces.
- **El `approve --hito` existente** (`AprobarHito`, todo o nada en un commit) convive con el lote nuevo (por tarea, parada en el primer fallo). Son dos semánticas de «lote» para el mismo verbo. Si la página llama «lote» a las dos, Carlos puede esperar un todo o nada que no hay. Hay que nombrarlo distinto en el texto.

---

## Vuelta atrás

- **Si la función sale mal**: el modo trabajo se arranca con una orden u opción propia, y el lote debería ir además detrás de la clave de la base (C1.5). Apagarlo es un cambio de configuración en `develop`, sin binario nuevo. `approve`/`finish --confirmar so` de la parte b siguen funcionando. No queda nada inservible salvo los trailers ya escritos, que son inertes.
- **Un `approve` no querido**: no se deshace. Se neutraliza empujando un plan v2 (el `Plan-Blob` sellado deja de coincidir) y, si fue por una clave comprometida, rotándola (adenda 245). El commit firmado se queda en la historia, publicado.
- **Un `finish` no querido en `local`**: el merge en `develop` ya está publicado. Se revierte con un `git revert` en una tarea nueva. No hay orden de reapertura (el grep de `reabrir` y `reopen` en `crates/tc2/src` no da nada), así que la tarea queda `terminada` en la rama de estado aunque el código se revierta. Es otra razón para C1.1.
- **Lote a medias**: se reanuda relanzando el lote con las «no tocadas». Gracias a la idempotencia de `approve` (`SinCambios` si ya está aprobada) no duplica, pero pide gestos de más (R11).
- **Restos**: carpetas `tc2-confirmacion-*` en `%TEMP%` tras un `taskkill`, el cerrojo del lote (que suelta el SO) y `panel-trabajo.json` si se crea. Nada en la rama de estado que haya que limpiar.

---

## El riesgo que más me preocupa

**R1 sumado a R2: el lote convierte un gesto de presencia en N aprobaciones y acostumbra a Carlos a ráfagas de diálogos de Hello.** Ninguna defensa de la capa HTTP (`Origin`, token, cookie, `Host`) distingue a Carlos del agente, que es el mismo usuario y tiene su navegador y su `panel.json`. Con reconocimiento facial, el único factor que queda (el gesto) se cumple con que Carlos esté sentado delante.

La parte c no crea el hueco (es el de la TASK-257), pero le da más rendimiento y lo hace más difícil de ver. Un diálogo inyectado por el agente se pierde entre los N+1 legítimos.

Lo mínimo que lo contiene en esta tarea:
- lote solo de `approve`, con N pequeño (C1.1, C1.2);
- un solo proceso por lote, sin pasar la confirmación entre procesos (C3.1);
- ventana de confirmación exclusiva, que rechaza cualquier otro `--confirmar so` mientras dura el lote (C1.3);
- trailer de origen y aviso posterior (C1.4);
- el lote apagado por defecto y encendido desde la configuración de la base (C1.5);
- la frase honesta en la adenda: con Hello facial, el lote vale «Carlos presente × N», no «Carlos quiso estas N».
