# Auditoría 4D — 2026-11-25

- Commit: 7ce55905fb889d47271e12eb3d98ba7f69703b41
- Zonas: plataforma, git-estado, plan-hallazgos-ciclo, seleccion-tarea, config-init-doctor, raiz-src, i18n-comun-xtask, config-scripts-fixtures

Segunda auditoría 4D, de comprobación de la primera (`docs/auditoria-4d.md`, TASK-138) tras las correcciones TASK-139..150. La tabla de hallazgos incluye, con su ID anterior, los casos de la primera que siguen abiertos o parciales.

## Resumen

| D | CRITICO | IMPORTANTE | MENOR |
|---|---|---|---|
| Duplicacion | 0 | 60 | 1 |
| Desviacion | 0 | 0 | 20 |
| Diluvio | 0 | 0 | 24 |
| Disfraz | 0 | 8 | 1 |
| Total | 0 | 68 | 46 |

## Hallazgos

| ID | D | Severidad | Fichero | Hallazgo | Ola |
|---|---|---|---|---|---|
| 4D-01 | Duplicacion | IMPORTANTE | crates/tc2/src/git/mod.rs:258 | Divergente. Qué es un ID de tarea válido se decide con tres reglas: git::es_id (TASK- y 3 o más cifras), tarea::id_valido en crates/tc2/src/tarea/modelo.rs:109-117 (acepta letra final de troceo) y estado::es_tarea_md en crates/tc2/src/estado/tareas.rs:17-31 (sin distinguir mayúsculas, 1 cifra). alta acepta TASK-012a, pero tc2 start TASK-012a da uso motivo=id-invalido (toma/mod.rs:93), su progreso no se lista (progreso/fichero.rs:232) y AnotacionConDueno::leer la descarta (estado/dueno.rs:80) | 1 |
| 4D-02 | Duplicacion | IMPORTANTE | crates/tc2/src/estado/dueno.rs:98 | La regla formato-1 da arreglo=tc2 actualizar se decide en tres sitios: con_dueno (dueno.rs:98), con_rechazo en crates/tc2/src/ciclo/mod.rs:297 y rechazo_de_toma en crates/tc2/src/toma/mod.rs:124. Pendiente anotado en TASK-149 | 1 |
| 4D-03 | Desviacion | MENOR | crates/tc2/src/estado/dueno.rs:49 | AnotacionConDueno documenta que en approve-hito el id es el número del hito (lo escribe plan/aprobar.rs:363-371), pero leer (dueno.rs:77-87) exige git::es_id y devuelve None. MEN-1 de TASK-149 | 1 |
| 4D-04 | Duplicacion | IMPORTANTE | crates/tc2/src/tablero.rs:282 | Divergente. tablero::sanear tiene su propia lista de caracteres Unicode de formato y le faltan los que sí quita dato::es_de_formato (crates/tc2/src/dato.rs:120-145): 600-605, 6DD, 70F, 206A-206F, FFF9-FFFB y las etiquetas E0001 y E0020-E007F. board, status, solape (solape.rs:405) y el aviso de progreso (lib.rs:481) dejan pasar etiquetas invisibles. Hay un tercer saneado en plataforma/errores.rs:37-44 | 2 |
| 4D-05 | Duplicacion | IMPORTANTE | crates/tc2/src/init/inventario.rs:52 | comillas(s, windows) repite el escape de órdenes para el shell de la persona de orden_borrar (crates/tc2/src/desinstalar/mod.rs:371-380). Ya difieren en cómo eligen el sistema (cfg!(windows) frente a Sistema) y sus tests están separados. Es lógica contra inyección de órdenes | 2 |
| 4D-06 | Duplicacion | IMPORTANTE | crates/tc2/src/hallazgos/orden.rs:609 | Divergente. El SHA de commit se valida de cuatro formas: orden.rs:609-611 (40 o 64 en minúsculas), crates/tc2/src/hallazgos/ronda.rs:209-210 (40 con mayúsculas), verificacion/informe.rs:91-92 (40 en minúsculas) y plataforma/conexion.rs:271 (40 en cualquier caso). Con un repo SHA-256, desde acepta el SHA y ronda::anterior rechaza el check | 3 |
| 4D-07 | Duplicacion | IMPORTANTE | crates/tc2/src/confianza/cierre.rs:219 | sha_hex (ring) es un segundo sha256 en hex junto a distribucion::sha256::hex (crates/distribucion/src/sha256.rs:15), que ya usan seleccion/catalogo.rs:108 e inventario.rs:226; verificacion/ejecutar.rs:156 usa el de cierre | 3 |
| 4D-08 | Duplicacion | IMPORTANTE | crates/tc2/src/estado/transaccion.rs:511 | Divergente. denegada recalcula la primera línea no vacía del stderr, que ya es git::puerto::primera_linea (crates/tc2/src/git/puerto.rs:157-164). Con stderr vacío una da el literal sin traducir y la otra txt::SIN_MENSAJE traducido | 3 |
| 4D-09 | Duplicacion | IMPORTANTE | crates/tc2/src/estado/transaccion.rs:484 | aplicar_en repite la conversión Fallo a Informe de Fallo::informe (transaccion.rs:59-69) con operacion= delante. Pendiente anotado en TASK-149 | 4 |
| 4D-10 | Duplicacion | IMPORTANTE | crates/tc2/src/estado/transaccion.rs:333 | El reparto de Traida (Reescrita, Bloqueada, Fallo sin red, local y denegada) está copiado en crates/tc2/src/estado/montaje.rs:241-251 con las mismas llamadas a rama_reescrita y error_local | 4 |
| 4D-11 | Duplicacion | IMPORTANTE | crates/tc2/src/git/puerto.rs:567 | Construir SalidaGit desde un Output (unwrap_or(-1), from_utf8_lossy y map_err a ErrorGit::Lanzar) aparece tres veces: puerto.rs:444-452, :503-511 y :563-571; SalidaCruda (:482-486) repite el stderr | 4 |
| 4D-12 | Diluvio | MENOR | crates/tc2/src/identidad.rs:299 | El cierre map_err que hace clone_into(&mut i.comando) se repite en unos 24 sitios (identidad.rs:396, :409, :469, plataforma/conexion.rs:237, gitlab.rs:1126, estado/montaje.rs:63-66, estado/transaccion.rs:212-215) aunque existe git::rama::renombrar (crates/tc2/src/git/rama.rs:459). Absorbe A4-11 | 4 |
| 4D-13 | Diluvio | MENOR | crates/tc2/src/git/puerto.rs:293 | con_entorno solo reenvía a con_entorno_extra. Caso A4-12, sigue abierto | 4 |
| 4D-14 | Diluvio | MENOR | crates/tc2/src/git/puerto.rs:753 | git_sin_binario construye Git campo a campo; Git::con_binario (puerto.rs:286-291) ya lo hace | 4 |
| 4D-15 | Duplicacion | IMPORTANTE | crates/tc2/src/plan/aprobar.rs:179 | Caso A8-07, parcial. Aprobar::aplicar (:179-180, :198-200) y aprobable (:229-237) reparten otra copia del preámbulo de tarea_propia (crates/tc2/src/estado/dueno.rs:22-37); sigue el de toma (toma/operacion.rs:163, :183-191) y los métodos dueno() y rechazo() repetidos (plan/guardar.rs:82-88, plan/aprobar.rs:102, :495-501, plan/operacion.rs:212-218, revision/guardar.rs:72, revision/operacion.rs:108, ciclo/operacion.rs:144, :196, ciclo/liberar.rs:105) | 5 |
| 4D-16 | Duplicacion | IMPORTANTE | crates/tc2/src/plan/mod.rs:405 | traer (localizar el principal y hacer fetch si hay remoto, saliendo con su informe) está copiado en línea en crates/tc2/src/ciclo/mod.rs:201-209 y :330-338, revision/mod.rs:200-207 y toma/mod.rs:133-140 | 5 |
| 4D-17 | Duplicacion | IMPORTANTE | crates/tc2/src/revision/operacion.rs:162 | Escribir la fase en tarea.md (actualizado, anadir_transicion con fecha, fase, modo, decidido_por y VERSION, y el Cambio) está copiado en crates/tc2/src/ciclo/operacion.rs:96-110, plan/aprobar.rs:257-273, plan/operacion.rs:493-507 y toma/operacion.rs:236-246 | 5 |
| 4D-18 | Duplicacion | IMPORTANTE | crates/tc2/src/lib.rs:719 | La secuencia del alta (ids_con_rama, renombrar y pendiente=no sin red, con_ocupados, con_commits, transacción, referencia_a_uso; unas 17-20 líneas) se repite en crates/tc2/src/importar/mod.rs:318-341. Pendiente anotado en TASK-149 | 6 |
| 4D-19 | Duplicacion | IMPORTANTE | crates/tc2/src/importar/mod.rs:336 | Que la transacción regenera el ROADMAP (personas, generador, Contexto con generador) se decide en cinco sitios: aquí, toma::Entorno::escribir (crates/tc2/src/toma/mod.rs:71-76), lib.rs:736-739, revision/mod.rs:267-269 y roadmap/mod.rs:526-528. Absorbe A8-09 (parcial: revision añade asignado= a mano en revision/mod.rs:214, :312, :422) | 6 |
| 4D-20 | Duplicacion | IMPORTANTE | crates/tc2/src/hallazgos/orden.rs:441 | La política config de la base o el suelo con aviso config-de-base-no-leida está copiada en crates/tc2/src/revision/mod.rs:462-465 y seleccion/orden.rs:435-438 y :597-600, sin función propia junto a config::de_base y de_base_o_suelo | 6 |
| 4D-21 | Diluvio | MENOR | crates/tc2/src/seleccion/orden.rs:485 | Caso A5-10, abierto. tabla_ilegible reescrito en línea (frente a :237-240), los dos cierres de error iguales (:411-417 y :563-569) y las tres lecturas con tope | 6 |
| 4D-22 | Duplicacion | IMPORTANTE | crates/tc2/src/plataforma/github.rs:466 | La entrada neutral de estado_puertas (revisor rechazado y exigir_persona) es idéntica en crates/tc2/src/plataforma/gitlab.rs:599-607, y el rechazo del revisor de leer_plan en github.rs:793-795 y gitlab.rs:932-934. TASK-139 sacó la de merge-pr a operaciones.rs pero no estas | 7 |
| 4D-23 | Disfraz | IMPORTANTE | crates/tc2/tests/plataforma.rs:531 | La aserción del revisor en estado_puertas solo mira el código 3 con un adaptador que solo tiene token de persona. Si se borra github.rs:467-469, sale identidad falta=revisor, también código 3, y sigue en verde. La regla de gitlab.rs:600-602 no tiene test | 7 |
| 4D-24 | Disfraz | IMPORTANTE | crates/tc2/src/plataforma/operaciones.rs:70 | La validación de entrada de abrir-pr (rama-invalida y titulo-invalido, :70-75) y la de rama en validar_puertas (:221-223) no tienen ningún test: borrarlas sigue en verde | 7 |
| 4D-25 | Duplicacion | IMPORTANTE | crates/tc2/tests/plataforma.rs:100 | Leer el fixture y sacar politica.exigir_impuestas está en línea; equivale a fixture() y exigidas() de crates/tc2/tests/plataforma_gitlab.rs:65-80. Resto de A1-04 | 7 |
| 4D-26 | Duplicacion | MENOR | crates/tc2/src/plataforma/github.rs:33 | LEER_PERMISOS_CI, FIRMA_COMMIT, IDENTIDAD y LEER_PLAN repetidas en crates/tc2/src/plataforma/gitlab.rs:33-36, más literales en conexion.rs:283 y mod.rs:504; operaciones.rs:18-28 ya centraliza otras cuatro | 7 |
| 4D-27 | Diluvio | MENOR | crates/tc2/src/plataforma/puertas.rs:120 | pub fn mergeado y pub fn pr_cerrado ya no tienen llamadores | 7 |
| 4D-28 | Diluvio | MENOR | crates/tc2/src/plataforma/gitlab.rs:681 | Caso A1-12, abierto (frente a solo_nivel en gitlab.rs:104-108) | 7 |
| 4D-29 | Duplicacion | IMPORTANTE | crates/tc2/src/plataforma/prueba.rs:18 | Parcial, inesperada y Doble (unas 70 líneas) son copia casi literal de crates/tc2/tests/comun/plataforma.rs:15-89, introducida por TASK-148f. Ya hay precedente de compartir con #[path] (github.rs:1006) o con una feature de pruebas | 8 |
| 4D-30 | Duplicacion | IMPORTANTE | crates/tc2/src/estado/montaje.rs:326 | El helper de carpeta temporal de tests unitarios (temp_dir/tc2-tests/x-nombre-pid y borrarla) está copiado en unos 19 ficheros de src (estado/frescura.rs:330, estado/cerrojo.rs:69, git/prueba.rs:54 y :69, git/estado.rs:505, lectura.rs:137...), y struct Carpeta con Drop y sin_catalogo son idénticos en crates/tc2/src/ciclo/mod.rs:394-413 y plan/mod.rs:494-505. Su sitio es git::prueba | 8 |
| 4D-31 | Duplicacion | IMPORTANTE | crates/tc2/src/ciclo/prueba.rs:11 | AHORA y ana() de test siguen copiados en plan/operacion.rs:522-531, crates/tc2/src/revision/operacion.rs:197-206, toma/operacion.rs:275 y :281-287 y plan/guardar.rs:155-161; estado/dueno.rs:107 importa ciclo::prueba. Corrección de A7-04 y A8-18 a medias | 8 |
| 4D-32 | Duplicacion | IMPORTANTE | crates/tc2/tests/init.rs:45 | git_ssh, git_sin_red y git_con_ssh son idénticos a crates/tc2/tests/identidad.rs:138-162 y rehacen Fixture::entorno_ssh y entorno_sin_red (tests/comun/remoto.rs:34-62); más variantes en siguiente.rs:138-148, frescura.rs:26-34 y tablero.rs:465-472. Residuo de A8-01 | 9 |
| 4D-33 | Duplicacion | IMPORTANTE | crates/tc2/tests/identidades.rs:385 | Puerto local cerrado (bind a 127.0.0.1:0 y soltar) cuatro veces: aquí y en línea en crates/tc2/tests/actualizar_cli.rs:218-221, identidad.rs:316-319 y plataforma.rs:493-496. Además Arnes::intentar_con solo reenvía (plataforma_e2e.rs:95-103) | 9 |
| 4D-34 | Duplicacion | IMPORTANTE | crates/tc2/tests/estado_casos.rs:477 | La clave SSH desechable (ssh-keygen ed25519 sin frase) está en línea aquí, en crates/tc2/src/git/estado.rs:630-636, en el helper clave() de tests/aprobar.rs:122-132 y en identidades.rs:45 y :54 | 9 |
| 4D-35 | Duplicacion | IMPORTANTE | crates/tc2/tests/git_casos_limite.rs:111 | El hook pre-receive que deniega (guion y chmod 755) aparece en git_casos_limite.rs:111-117, :135-147 y crates/tc2/tests/estado_casos.rs:147-153 | 9 |
| 4D-36 | Duplicacion | IMPORTANTE | crates/tc2/tests/estado_casos.rs:186 | ls-tree de la rama de estado en línea en estado_casos.rs:186, :285, :517 y :537; crates/tc2/tests/estado_bordes.rs:18-23 ya lo tiene como ficheros() | 9 |
| 4D-37 | Duplicacion | IMPORTANTE | crates/tc2/tests/tablero.rs:643 | Rehace en línea comun::remoto::identificar (crates/tc2/tests/comun/remoto.rs:242-246) | 9 |
| 4D-38 | Desviacion | MENOR | crates/tc2/tests/estado_casos.rs:36 | git lanzado sin aislar la configuración del usuario, contra la regla de A8-20; igual en crates/tc2/tests/revision.rs:477-485. comun no ofrece un git aislado que pueda fallar | 9 |
| 4D-39 | Desviacion | MENOR | crates/tc2/tests/actualizar_cli.rs:130 | Lanza la copia del binario sin la base de orden_tc2 (LC_ALL, GIT_TERMINAL_PROMPT y tokens quitados) | 9 |
| 4D-40 | Desviacion | MENOR | crates/tc2/tests/agente_git/mod.rs:56 | Rehace la carpeta temporal, el gitconfig aislado y el Drop de Fixture::nueva (crates/tc2/tests/comun/mod.rs:42-63) | 9 |
| 4D-41 | Desviacion | MENOR | crates/tc2/tests/progreso.rs:266 | Crea una carpeta temporal fuera de una Fixture que nadie borra | 9 |
| 4D-42 | Duplicacion | IMPORTANTE | crates/tc2/tests/tablero.rs:27 | El lanzador que devuelve (código, stdout, stderr) se repite con pequeñas diferencias en siete ficheros: crates/tc2/tests/siguiente.rs:18-38, frescura.rs:38-52, progreso.rs:20-23, roadmap.rs:22-29, estimacion.rs:200-203, doctor.rs:132-150 y recursos.rs:132-161. Absorbe A5-07 (parcial) | 10 |
| 4D-43 | Duplicacion | IMPORTANTE | crates/tc2/tests/convivencia_016.rs:137 | Lanza tc2 en línea en vez de comun::lanzar (crates/tc2/tests/comun/lanzador.rs:36-43) | 10 |
| 4D-44 | Duplicacion | IMPORTANTE | crates/tc2/tests/tablero.rs:134 | La clausura es_hora es idéntica a la de crates/tc2/tests/frescura.rs:65-75 | 10 |
| 4D-45 | Duplicacion | IMPORTANTE | crates/tc2/tests/recursos.rs:93 | tarea() de prueba copia comun::tareas::tarea (crates/tc2/tests/comun/tareas.rs:51-60), también en tablero.rs:49-58 | 10 |
| 4D-46 | Duplicacion | IMPORTANTE | crates/tc2/tests/estimacion.rs:215 | bloque es idéntico a estimacion de crates/tc2/tests/toma.rs:507-511, y leer2 (estimacion.rs:221-226) a tarea.rs:113-118 | 10 |
| 4D-47 | Duplicacion | IMPORTANTE | crates/tc2/tests/recursos.rs:373 | Las fotos de test siguen fuera de comun. huella_carpeta y recorrer (crates/tc2/tests/convivencia_016.rs:78-94) reimplementan comun::instantanea, ya con diferencias; y la foto de git (for-each-ref, worktree list, status) de Fixture::huella (tests/comun/mod.rs:126-137) está copiada en doctor.rs:962-969, init.rs:132-145, tablero.rs:268-285 y frescura.rs:261-284. Residuo de A8-12 | 10 |
| 4D-48 | Duplicacion | IMPORTANTE | crates/tc2/tests/aprobar.rs:546 | Caso A8-16, parcial. plan_approve_review_usan_la_seleccion repite paso a paso Fixture::preparar (crates/tc2/tests/comun/remoto.rs:81-96) | 10 |
| 4D-49 | Duplicacion | IMPORTANTE | crates/tc2/tests/progreso.rs:442 | Bucle try_wait con plazo y sleep, la misma lógica que proceso::esperar_con_plazo (crates/tc2/src/proceso.rs:32-51). Pendiente anotado en TASK-150 | 10 |
| 4D-50 | Diluvio | MENOR | crates/tc2/tests/identidades.rs:364 | iso_formatea_como_github repite el test de fecha::instante de crates/tc2/src/fecha.rs:51-56 | 10 |
| 4D-51 | Duplicacion | IMPORTANTE | crates/tc2/src/alta.rs:714 | hoy() calcula a mano los segundos desde 1970, que es identidad::ahora (crates/tc2/src/identidad.rs:272-276); hay otra copia en plataforma/app_github.rs:306-311 y otra en línea en plataforma/errores.rs:67-70. Su sitio es crate::fecha | 11 |
| 4D-52 | Desviacion | MENOR | crates/tc2/src/inventario.rs:660 | dias_desde_epoca, dias_del_mes y ms_de_iso siguen en inventario aunque fecha.rs:1-3 promete la fecha civil una sola vez. Pendiente anotado en TASK-150 | 11 |
| 4D-53 | Duplicacion | IMPORTANTE | xtask/src/main.rs:431 | fecha_utc copia el algoritmo de crates/tc2/src/fecha.rs:10-35. El motivo anotado (otro crate) no se sostiene: distribucion es la caja hoja que comparten xtask y tc2 | 11 |
| 4D-54 | Duplicacion | IMPORTANTE | crates/tc2/src/inventario.rs:282 | leer_fichero (lee, NotFound da None) es la lógica de lectura::opcional (crates/tc2/src/lectura.rs:44-50) | 11 |
| 4D-55 | Duplicacion | IMPORTANTE | crates/tc2/src/progreso/mod.rs:363 | Lectura de stdin con tope en línea que trunca en silencio sin usar crate::lectura; copiada en crates/tc2/src/verificacion/ejecutar.rs:137-138. Un stdin no UTF-8 deja la entrada vacía sin aviso | 11 |
| 4D-56 | Duplicacion | IMPORTANTE | crates/tc2/src/lib.rs:338 | El fallo de current_exe (NO_SE_LEE_EL_EJECUTABLE, ruta=current_exe, error) está igual en crates/tc2/src/actualizar_cli.rs:151-159 | 11 |
| 4D-57 | Duplicacion | IMPORTANTE | crates/tc2/src/proceso.rs:93 | TASK-150 metió otra copia de la orden de shell según el sistema (cmd /c o sh -c), ya unificada en shell de crates/tc2/src/actualizar_cli.rs:770-782; otra en verificacion/ejecutar.rs:326 | 11 |
| 4D-58 | Desviacion | MENOR | crates/tc2/src/seleccion/orden.rs:420 | El doc (orden.rs:9-11) promete tratar las rutas igual por fichero y por stdin, pero --rutas - se decodifica estricto (:423) y --rutas fichero lossy (:425). Anterior a TASK-150 | 11 |
| 4D-59 | Duplicacion | IMPORTANTE | crates/tc2/src/tarea/cuerpo.rs:229 | Divergente. La tabla de Transiciones se lee de dos formas: en_pausa y ultima_fecha por posición y con ms_de_iso laxo; estimacion::real::eventos (crates/tc2/src/estimacion/real.rs:132-191) por cabecera y con segundos_de estricto. La misma fila cuenta como actividad en uno y como mala en el otro | 12 |
| 4D-60 | Duplicacion | IMPORTANTE | crates/tc2/src/estimacion/real.rs:133 | El partido de celdas de una tabla Markdown está repetido en crates/tc2/src/seleccion/tabla.rs:139-144, con variantes en plan/operacion.rs:242 y doctor/capacidades.rs:668 | 12 |
| 4D-61 | Duplicacion | IMPORTANTE | crates/tc2/src/progreso/calculo.rs:70 | La lista de eventos (commits, coste y transiciones, ordenados y sin repetir) se decide aparte de crates/tc2/src/estimacion/real.rs:265-269 | 12 |
| 4D-62 | Duplicacion | IMPORTANTE | crates/tc2/src/progreso/calculo.rs:21 | Los nombres de estado se redefinen como constantes en varios sitios (aquí, crates/tc2/src/toma/operacion.rs:47, revision/operacion.rs:38, estimacion/historico.rs:23, grafo.rs:27-29, ciclo/liberar.rs:69) y como literales en roadmap/generar.rs:102-104, aunque la lista cerrada es tarea::ESTADOS (tarea/modelo.rs:17-24) | 12 |
| 4D-63 | Duplicacion | IMPORTANTE | crates/tc2/src/seleccion/tabla.rs:17 | CARRILES escrito a mano otra vez; la fuente es Carril::TODOS y Carril::nombre (crates/tc2/src/carril.rs:27-43) | 12 |
| 4D-64 | Duplicacion | IMPORTANTE | crates/tc2/src/verificacion/ejecutar.rs:40 | La lista de perfiles de F1-7 está en PERFILES de ejecutar.rs:40, en crates/tc2/src/verificacion/informe.rs:21 y en el match de perfil_de (ejecutar.rs:305-310), sin test que las compare | 13 |
| 4D-65 | Duplicacion | IMPORTANTE | crates/tc2/src/hallazgos/ronda.rs:112 | Qué check revision-ia cuenta se decide dos veces en el mismo fichero: revision_de_origen (:112-115) y el retain de elegir (:159-164) | 13 |
| 4D-66 | Duplicacion | IMPORTANTE | crates/tc2/src/plan/operacion.rs:253 | Dos lectores de los nombres peticion-x-n.md con reglas de número distintas: ronda_mayor y juegos_de_rondas (crates/tc2/src/plan/aprobar.rs:126-150) | 13 |
| 4D-67 | Duplicacion | IMPORTANTE | crates/tc2/src/i18n/catalogo/cli.rs:13 | Divergente. El USO global reescribe a mano el uso de cada orden y ya le faltan doctor --recursos, init --aplicar-puertas, status --seguir y la orden seleccion entera; la fuente son los USO_* de cada orden | 13 |
| 4D-68 | Duplicacion | IMPORTANTE | crates/tc2/src/i18n/catalogo/mod.rs:33 | todos() repite a mano los pub mod de mod.rs:4-27; si se quita uno, catalogo_completo (crates/tc2/src/i18n/mod.rs:441) deja de revisarlo sin avisar | 13 |
| 4D-69 | Duplicacion | IMPORTANTE | crates/tc2/src/i18n/mod.rs:289 | El recorrido de huecos con llaves está en Mensaje::texto y en huecos (crates/tc2/src/i18n/mod.rs:341-357); si cambia la sintaxis, catalogo_completo compara otros huecos | 13 |
| 4D-70 | Duplicacion | IMPORTANTE | crates/tc2/src/seleccion/catalogo.rs:227 | Caso A5-01, parcial. Sin --plugin, los skills ilegibles de inventario::leer no llegan a avisos (crates/tc2/src/seleccion/orden.rs:121-131) | 14 |
| 4D-71 | Desviacion | MENOR | crates/tc2/src/seleccion/orden.rs:124 | Caso A5-04, abierto. Los agentes del proyecto siguen sin entrar en el catálogo | 14 |
| 4D-72 | Disfraz | IMPORTANTE | crates/tc2/src/seleccion/mod.rs:1113 | El comentario promete repetir la selección con el catálogo en otro orden, pero solo compara Catalogo::nuevo(rs) con cat; una seleccion que dependa del orden sigue en verde. El vector hash (:1072, :1111) se rellena y no se lee. Absorbe A5-13 | 14 |
| 4D-73 | Disfraz | MENOR | crates/tc2/tests/seleccion.rs:96 | 7 de los 10 estratos solo se comparan con la tabla dorada generada por el propio código (crates/tc2/tests/fixtures/seleccion-taskcodetwo/tabla.md), con la columna de comprobación a mano vacía: es caracterización, no corrección | 14 |
| 4D-74 | Desviacion | MENOR | crates/tc2/src/tarea/modelo.rs:65 | Caso A3-07, abierto. El comentario dice que el modelo no tiene el roles ampliado de F1-15, y sí lo tiene (modelo.rs:283-301) | 14 |
| 4D-75 | Duplicacion | IMPORTANTE | crates/tc2/src/init/mod.rs:188 | Caso A7-01, parcial. Siguen copiados entre init y desinstalar los métodos de Accion (init/mod.rs:188-226 frente a crates/tc2/src/desinstalar/mod.rs:213-251), impl Paso (:269-280 frente a :303-314) y struct Hecho (:292-308 frente a :328-344); el plan de TASK-145 lo cifró en 4 líneas | 15 |
| 4D-76 | Diluvio | MENOR | crates/tc2/src/init/mod.rs:228 | Caso A7-08, abierto. linea() y json() repiten extra y comun(); desinstalar/mod.rs:264-276 ya lo resuelve | 15 |
| 4D-77 | Duplicacion | IMPORTANTE | crates/tc2/src/desinstalar/maquina.rs:483 | El bloque de avisos de hooks (hooks_con_tc2 y Accion ajeno con motivo nombra-tc2) está copiado en crates/tc2/src/desinstalar/proyecto.rs:338-348 | 15 |
| 4D-78 | Desviacion | MENOR | crates/tc2/src/init/aplicar.rs:160 | Si falla publicar, el diagnóstico se envuelve dos veces en FALLO_AL_APLICAR (init/mod.rs:451 y :499-503) y stderr repite el mensaje; ningún test cubre ese fallo | 15 |
| 4D-79 | Diluvio | MENOR | crates/tc2/src/doctor/plataforma.rs:301 | Vuelve a buscar la lectura de RAMA_CHECKS que ya se buscó en :277-282 | 15 |
| 4D-80 | Diluvio | MENOR | crates/tc2/src/doctor/recursos.rs:41 | Casos A5-11 y A5-12, abiertos. Dos enums Estado con un match que traduce (doctor/mod.rs:55-64) y los dos bucles de skills y agentes (recursos.rs:162-190) | 15 |
| 4D-81 | Disfraz | IMPORTANTE | crates/tc2/src/actualizar_cli.rs:720 | Caso A9-02, parcial. Las comprobaciones de target (:720) y de protocolo (:726) siguen sin test: examples/tc2_falso.rs siempre da el target y el protocolo actuales, y un if false en cualquiera sigue en verde | 16 |
| 4D-82 | Disfraz | IMPORTANTE | crates/tc2/src/i18n/guarda.rs:12 | Caso A7-10, parcial. La guarda no ve la prosa que entra por .con con un literal, por Err(format!) ni por plan_dato::externo: cambiar desinstalar/mod.rs:546 por un texto fijo sigue en verde, y actualizar_cli.rs:707-724 tiene cuatro Err(format!) en prosa | 16 |
| 4D-83 | Disfraz | IMPORTANTE | crates/tc2/tests/inyeccion.rs:391 | La precondición de que cada ruta hostil llega al diff acepta contains de comillas y doc/, que la segunda ruta cumple siempre fuera de Windows: si la primera ruta (INY-03) no se escribe, sigue en verde | 16 |
| 4D-84 | Disfraz | IMPORTANTE | crates/tc2/tests/inyeccion.rs:733 | INY-13 (crates/tc2/tests/fixtures/inyeccion/casos.json:156) mete HTML, emoji y una tabla, que el invariante nombra, pero ninguna está en la lista hostil que se comprueba | 16 |
| 4D-85 | Desviacion | MENOR | crates/tc2/src/git/puerto.rs:660 | Caso A4-10, parcial. La parte de Disfraz está cerrada, pero el código usa lista prohibida y el ADR F1-4 D3 promete lista permitida (docs/adr/F1-4-operaciones-git-y-contrato-de-salida.md:424), sin adenda | 16 |
| 4D-86 | Disfraz | IMPORTANTE | instalar/install.sh:52 | Caso A10-05, abierto por decisión de la persona (TASK-147). El comentario de :47 promete solo redirecciones a https y la rama wget no lo limita (tampoco :72 en ultima_version); lo acota el sha256 | 17 |
| 4D-87 | Duplicacion | IMPORTANTE | .github/scripts/probar-instalador.sh:286 | ultima_estable (TASK-147) copia ultima_version de instalar/install.sh:63-89, y el oráculo de sin_version (:325-327) calcula lo esperado con el mismo algoritmo que el producto: un defecto común seguiría en verde | 17 |
| 4D-88 | Duplicacion | IMPORTANTE | .github/workflows/release.yml:207 | El montaje de la release de ensayo en 127.0.0.1 (SHA256SUMS, carpeta malo con el mismo awk, guarda cmp y http.server con espera) está otra vez en .github/scripts/probar-actualizar.sh:49-70 | 17 |
| 4D-89 | Duplicacion | IMPORTANTE | xtask/src/workflows.rs:1719 | El bucle de mutaciones del lint está escrito siete veces: :1719, :1836, :2798, :2848, :2903, :2959 y :3005 | 17 |
| 4D-90 | Duplicacion | IMPORTANTE | xtask/src/workflows.rs:997 | Lanzar bash con un run: y convertir su salida se repite en xtask/src/workflows.rs:1091-1105 (runner_propio) | 17 |
| 4D-91 | Duplicacion | IMPORTANTE | crates/tc2/src/grafo.rs:616 | Dos lectores del fixture toolsaweb tareas.tsv con el mismo contrato: el otro en crates/tc2/tests/roadmap.rs:527-549, ya distintos (unwrap_or(u32::MAX) frente a unwrap); los include_str! también se repiten (grafo.rs:611-613 y roadmap.rs:520-522) | 17 |
| 4D-92 | Diluvio | MENOR | crates/distribucion/src/lib.rs:258 | Caso A9-04, abierto. Predicado del sufijo y mensaje de error repetidos (frente a :170-174) | 17 |
| 4D-93 | Desviacion | MENOR | plantillas/gitlab/verificacion.gitlab-ci.yml:103 | Caso A10-03, abierto. La clave sigue con 4 campos y sin ordenes (frente a .github/workflows/verificacion.yml:242-243) | 17 |
| 4D-94 | Diluvio | MENOR | crates/tc2/tests/fixtures/plataforma/github/observado.json:1 | Caso A10-04, abierto. observado.json y gitlab/observado-e2e.json no los lee ningún test y los 6 de GitLab citan un observado.json que no está en su carpeta | 17 |
| 4D-95 | Desviacion | MENOR | crates/tc2/src/hallazgos/mod.rs:11 | Caso A2-07, abierto. La cabecera sigue diciendo versión 2 (el esquema crates/tc2/esquemas/hallazgos.schema.json:3 es la 3), eso es de F6-6 y la línea de veredicto sin tope | 18 |
| 4D-96 | Desviacion | MENOR | crates/tc2/src/hallazgos/mod.rs:949 | Caso A2-08, abierto. El esquema exige hallazgos y validar_con acepta una respuesta solo con cierres | 18 |
| 4D-97 | Diluvio | MENOR | crates/tc2/src/hallazgos/orden.rs:255 | Caso A2-09, abierto. Siete brazos idénticos | 18 |
| 4D-98 | Diluvio | MENOR | crates/tc2/src/alta.rs:545 | Caso A3-09, abierto. Envoltorio que solo reenvía a estado::tareas | 18 |
| 4D-99 | Desviacion | MENOR | crates/tc2/src/recursos.rs:13 | Caso A5-05, abierto. La cabecera dice que init, start y seleccionar usan evaluar_recursos; solo lo llama doctor y Momento::Init no se construye | 18 |
| 4D-100 | Diluvio | MENOR | crates/tc2/src/inventario.rs:1196 | Caso A5-14, abierto. Cuatro bloques en línea iguales al ayudante incidencias (:1403-1405) | 18 |
| 4D-101 | Diluvio | MENOR | crates/tc2/src/solape.rs:405 | Caso A6-08, abierto. Función que solo reenvía a tablero::sanear | 18 |
| 4D-102 | Diluvio | MENOR | crates/tc2/src/lib.rs:360 | Caso A8-14, abierto. Siete bloques current_dir aunque existe tablero::carpeta_actual (tablero.rs:811-816) | 18 |
| 4D-103 | Diluvio | MENOR | crates/tc2/src/lib.rs:140 | Caso A8-21, abierto. 25 veces con_json(resto); además --json solo se acepta primero en lib.rs:124-134 y con_json lo acepta en cualquier posición | 18 |
| 4D-104 | Desviacion | MENOR | crates/tc2/src/main.rs:34 | Caso A11-05, abierto. ExitCode escritos a mano en :34 y :75 en vez de Resultado::codigo | 18 |
| 4D-105 | Desviacion | MENOR | .github/workflows/ci.yml:3 | Caso A11-06, abierto. La cabecera dice que la CI de verdad llega con F5-1 | 19 |
| 4D-106 | Desviacion | MENOR | CHANGELOG.md:67 | Caso A11-07, abierto. Sigue poniendo F2-12 taskctl actualizar --cli | 19 |
| 4D-107 | Desviacion | MENOR | crates/tc2/src/i18n/catalogo/plataforma.rs:208 | ARREGLO_RAMA_PROTEGIDA_GITLAB remite a taskctl setup (0.16) en vez de tc2 init --aplicar-puertas | 19 |
| 4D-108 | Desviacion | MENOR | crates/tc2/src/ciclo/mod.rs:524 | El test de config::de_base_o_suelo vive en ciclo y repite a mano la publicación de config (:543-553 frente a :577-585) | 19 |
| 4D-109 | Diluvio | MENOR | crates/tc2/tests/revision.rs:304 | El bloque de config con revisor_id está dos veces (:304-311 y :454-461) y los informes van en línea aunque existen rojo() y pendiente() (:426-435) | 19 |
| 4D-110 | Diluvio | MENOR | crates/tc2/tests/hallazgos.rs:107 | La carga del esquema se repite tres veces (:107-113, :482-488 y :743-749) | 19 |
| 4D-111 | Diluvio | MENOR | crates/tc2/src/tarea/modelo.rs:681 | El cierre linea se define dos veces, idéntico, en Tarea::escribir (:681-686 y :717-722) | 19 |
| 4D-112 | Diluvio | MENOR | crates/tc2/src/roadmap/mod.rs:434 | Las ramas Ok(None) y Err(r) construyen el mismo informe y solo cambia el motivo | 19 |
| 4D-113 | Diluvio | MENOR | crates/tc2/tests/fixtures/seleccion-taskcodetwo/TASK-046/tarea.md:25 | Los 10 tarea.md del fixture llevan entre el 70 y el 85 por ciento de secciones que seleccion no lee | 19 |
| 4D-114 | Diluvio | MENOR | crates/tc2/tests/fixtures/estimacion/paridad-poc-f1-17.json:209 | Unos 44 KB son 21 tarea.md casi idénticos y campos (pct, fuente) que el test no lee; bastarían especificaciones compactas | 19 |

## Plan por olas

### Ola 1: Identidad de tarea y arreglo de formato-1

- Hallazgos: 4D-01, 4D-02, 4D-03
- Qué se cambia: una sola regla de ID de tarea (con troceo) que usen git, tarea, estado y toma, y una sola decisión del arreglo de formato-1; AnotacionConDueno lee el número de hito o deja de prometerlo.
- Duración estimada: 55 min

### Ola 2: Saneado de texto y escape de órdenes

- Hallazgos: 4D-04, 4D-05
- Qué se cambia: tablero::sanear y plataforma/errores pasan por dato::es_de_formato; una sola función de comillas por Sistema para init y desinstalar, con sus tests juntos.
- Duración estimada: 45 min

### Ola 3: SHA y primera línea de stderr

- Hallazgos: 4D-06, 4D-07, 4D-08
- Qué se cambia: una validación única de SHA de commit (40 y 64), un único sha256 hex (distribucion) y denegada usa git::puerto::primera_linea.
- Duración estimada: 45 min

### Ola 4: Capa de órdenes de git y estado

- Hallazgos: 4D-09, 4D-10, 4D-11, 4D-12, 4D-13, 4D-14
- Qué se cambia: aplicar_en usa Fallo::informe, un reparto común de Traida, From Output para SalidaGit, renombrar en vez del cierre map_err y fuera los envoltorios que solo reenvían.
- Duración estimada: 60 min

### Ola 5: Preámbulo de órdenes con dueño

- Hallazgos: 4D-15, 4D-16, 4D-17
- Qué se cambia: Aprobar y toma usan tarea_propia, dueno() y rechazo() en un sitio, traer común y una función que escribe la fase en tarea.md.
- Duración estimada: 60 min

### Ola 6: Alta, importar y regeneración del ROADMAP

- Hallazgos: 4D-18, 4D-19, 4D-20, 4D-21
- Qué se cambia: un ayudante de alta que comparten lib e importar, una función de transacción con ROADMAP en estado o roadmap, una política de config de base con aviso y los restos de seleccion/orden.
- Duración estimada: 60 min

### Ola 7: Adaptadores de plataforma

- Hallazgos: 4D-22, 4D-23, 4D-24, 4D-25, 4D-26, 4D-27, 4D-28
- Qué se cambia: entrada neutral de estado_puertas y leer_plan en operaciones, tests en rojo para el revisor y la validación de abrir-pr, constantes y fixture comunes, fuera las funciones sin llamador.
- Duración estimada: 60 min

### Ola 8: Soporte de tests unitarios

- Hallazgos: 4D-29, 4D-30, 4D-31
- Qué se cambia: un solo Doble de plataforma, carpeta temporal y AHORA/ana en git::prueba o estado::prueba.
- Duración estimada: 50 min

### Ola 9: tests/comun, entornos y git

- Hallazgos: 4D-32, 4D-33, 4D-34, 4D-35, 4D-36, 4D-37, 4D-38, 4D-39, 4D-40, 4D-41
- Qué se cambia: entorno ssh y sin red, puerto cerrado, clave ssh, hook que deniega, ficheros de la rama de estado, identificar y un git aislado que puede fallar, todo desde tests/comun.
- Duración estimada: 60 min

### Ola 10: tests/comun, lanzadores y fotos

- Hallazgos: 4D-42, 4D-43, 4D-44, 4D-45, 4D-46, 4D-47, 4D-48, 4D-49, 4D-50
- Qué se cambia: un lanzador con partes de Output, es_hora, tarea, bloque/leer2, fotos de carpeta y git y Fixture::preparar desde comun; espera con plazo común; fuera el test repetido.
- Duración estimada: 60 min

### Ola 11: Fecha, lectura y proceso

- Hallazgos: 4D-51, 4D-52, 4D-53, 4D-54, 4D-55, 4D-56, 4D-57, 4D-58
- Qué se cambia: ahora y la fecha civil solo en crate::fecha (con instante en distribucion para xtask), lectura::opcional y acotado en inventario, progreso y verificacion, un fallo de current_exe y un shell.
- Duración estimada: 60 min

### Ola 12: Tablas Markdown, eventos y estados

- Hallazgos: 4D-59, 4D-60, 4D-61, 4D-62, 4D-63
- Qué se cambia: un lector de celdas y de Transiciones, una lista de eventos que comparten progreso y estimación, y los estados y carriles desde tarea::ESTADOS y Carril.
- Duración estimada: 60 min

### Ola 13: Listas repetidas en verificación, revisión e i18n

- Hallazgos: 4D-64, 4D-65, 4D-66, 4D-67, 4D-68, 4D-69
- Qué se cambia: perfiles, check revision-ia y nombres de petición con una sola fuente; USO global generado de los USO_*, todos() comprobado contra los módulos y un solo recorrido de huecos.
- Duración estimada: 60 min

### Ola 14: Selección

- Hallazgos: 4D-70, 4D-71, 4D-72, 4D-73, 4D-74
- Qué se cambia: avisos de ilegibles sin --plugin, agentes del proyecto, el test de orden del catálogo que de verdad repite la selección y comentarios al día.
- Duración estimada: 50 min

### Ola 15: init, desinstalar y doctor

- Hallazgos: 4D-75, 4D-76, 4D-77, 4D-78, 4D-79, 4D-80
- Qué se cambia: Accion, Paso y Hecho compartidos, avisos de hooks en un ayudante, un solo envoltorio del fallo de publicar con su test y los restos de doctor.
- Duración estimada: 60 min

### Ola 16: Tests que no prueban

- Hallazgos: 4D-81, 4D-82, 4D-83, 4D-84, 4D-85
- Qué se cambia: tests en rojo para target y protocolo, guarda de i18n que ve la prosa externa, precondiciones de inyección exactas y adenda al ADR F1-4 por la lista prohibida.
- Duración estimada: 60 min

### Ola 17: Scripts, workflows y xtask

- Hallazgos: 4D-86, 4D-87, 4D-88, 4D-89, 4D-90, 4D-91, 4D-92, 4D-93, 4D-94
- Qué se cambia: oráculo independiente para ultima_estable, un script común para la release de ensayo, ayudantes de mutación y de bash en xtask, un lector del TSV y los menores de distribucion, plantillas y fixtures. 4D-86 (A10-05) sigue a decisión de la persona.
- Duración estimada: 60 min

### Ola 18: Menores de código

- Hallazgos: 4D-95, 4D-96, 4D-97, 4D-98, 4D-99, 4D-100, 4D-101, 4D-102, 4D-103, 4D-104
- Qué se cambia: cabeceras y esquema de hallazgos, envoltorios que reenvían, ayudantes ya existentes en inventario y lib, --json en cualquier posición y ExitCode desde Resultado.
- Duración estimada: 50 min

### Ola 19: Menores de documentación, tests y fixtures

- Hallazgos: 4D-105, 4D-106, 4D-107, 4D-108, 4D-109, 4D-110, 4D-111, 4D-112, 4D-113, 4D-114
- Qué se cambia: textos que citan la 0.16 o fases viejas, tests en su sitio y sin bloques repetidos, dos cierres simplificados y fixtures recortados a lo que se lee.
- Duración estimada: 55 min

## Comprobación de la auditoría anterior

Primera auditoría: `docs/auditoria-4d.md` (TASK-138, commit d82ea9d), 116 fichas (108 casos más 8 fusionadas), corregidas en TASK-139..150.

| Estado | Fichas |
|---|---|
| Cerrado (incluidas las fusionadas en una cerrada) | 79 |
| Fusionado en una que sigue parcial (A2-01, A3-04 en A8-07) | 2 |
| Parcial | 9 |
| Abierto | 26 |
| Total | 116 |

- Parciales (siguen como hallazgo): A4-10 (4D-85), A5-01 (4D-70), A5-07 (4D-42), A7-01 (4D-75), A7-10 (4D-82), A8-07 (4D-15), A8-09 (4D-19), A8-16 (4D-48), A9-02 (4D-81).
- Abiertos: A10-05 (4D-86, IMPORTANTE, por decisión de la persona) y 25 MENOR que ninguna tarea pidió: A1-12, A2-07, A2-08, A2-09, A3-07, A3-09, A4-11, A4-12, A5-04, A5-05, A5-10, A5-11, A5-12, A5-13, A5-14, A6-08, A7-08, A8-14, A8-21, A9-04, A10-03, A10-04, A11-05, A11-06, A11-07. Cada uno está en la tabla de hallazgos con su ID anterior.
- Pendientes anotados en las tareas: TASK-147 MEN-2 (ramas wget sin arnés local; corren en la CI alpine, no es Disfraz, sin hallazgo); TASK-149 copias fuera del plan (4D-02, 4D-09, 4D-15, 4D-18, 4D-19; `ciclo/liberar.rs:128` permiso no es duplicación) y MEN-1 (4D-03); TASK-150 fuera del plan (4D-49, 4D-52, 4D-53; `actualizar_cli::sustituir_con` y `descarga.rs:377` no aplican) y la nota de stdin estricto frente a fichero lossy (4D-58).
- Copias que introdujeron las propias correcciones: 4D-29 (TASK-148f), 4D-57 (TASK-150), 4D-87 (TASK-147).

## Método y cobertura

- 8 auditores de solo lectura, uno por zona, sin compilar: Z1 plataforma, Z2 git y estado, Z3 plan, hallazgos y ciclo, Z4a selección y tareas, Z4b config, init y doctor, Z5 raíz de src, Z6 i18n, tests/comun, xtask y distribucion, Z7 configuración, scripts y fixtures. Un noveno leyó enteros los 14 fixtures que el de Z7 dejó a medias.
- Cobertura: 303 de 303 ficheros de `git ls-files` fuera de `tareas/` y `docs/`, todos leídos enteros según la declaración de cada auditor.
- Los mutantes de Disfraz están razonados leyendo el código, no ejecutados: antes de corregir cada ola, su implementador los confirma en rojo y verde.
