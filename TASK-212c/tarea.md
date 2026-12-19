---
formato: 2
id: "TASK-212c"
titulo: "informe (120 min) (parte c de TASK-212)"
tipo: "feature"
sprint: 9
etiquetas: ["migracion", "cli"]
complejidad: "alta"
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-212-actualizar-conserva-todo-y-demuestra-que"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 2760394
tokens_implementacion: 27613092
tokens_revision: 5021651
creado: "2026-12-17"
actualizado: "2026-12-18"
dependencias: ["TASK-212b"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte c del troceo de TASK-212 (actualizar conserva todo y demuestra que no pierde datos), partes TASK-212a, TASK-212b, TASK-212c, TASK-212d en la rama feature/task-212-actualizar-conserva-todo-y-demuestra-que.

Las capas `campos` y `ficheros`, y `Modo::Informe { desde }` en solo lectura, con parada con motivo. Tests: los de C2 y el tercero de C1 completo.

## Criterios de aceptacion
- [x] `tc2 actualizar --informe` solo lee y compara, por tarea, campo y fichero, el origen con lo escrito en la rama de estado (leido con git, no recalculado), y termina en `perdidos=0` mostrando los recuentos del origen, o sale distinto de 0 con cada `TASK-NNN#campo` perdido
- [x] Con el interruptor de prueba que suelta un campo, o uno que altera un valor, `--informe` da `perdidos=1` dentro de la suite; con una base sin tareas ni config plana se para con motivo, con test

## Resultado

Implementado en 7f9654c1 (`leer_objetos`: blobs en bytes con un solo `cat-file`), c3216b4e (`en_tarea_2`: destino de cada clave de la 0.16), 1f8e725a (`actualizar --informe --desde`), d82ad6e3 (tests) y 22e306fd (el informe nombra el destino de `tareas/` con `historia::aplanar`). `cargo fmt --check`, `cargo clippy --workspace --all-targets -D warnings` y `cargo xtask verificar --perfil rapida` en verde.

- C1: `migrar/informe.rs` nuevo. `orden` despacha `--informe` antes de `preparar_aplicacion` y `planificar`: sin cerrojo, sin marcador, sin fetch ni push. Origen desde los bytes de `--desde` (`tareas_016`, `yaml::partir` + `decodificar`, `plana_016`, `entradas_de_arbol`), nunca desde `legado::FILAS`. Destino leido con git del commit de formato 2 de esa migracion (aplanado por el trailer `Migrado-desde: <sha>` confirmado con `lleva_trailer`; su hijo con `historia::ASUNTO_FORMATO_2`), no de la punta. Capas puras `campos` (valor YAML, no texto: comillas, `null`/`~` y CRLF no cuentan; `"10"` frente a `10` si; vale donde lo deja el catalogo o bajo `legado:`), `config` (`config#clave` contra la copia del legado), `ficheros` (objeto y modo, nombrado por la ruta de origen) y `.git/taskcode/` aparte como `cambiado=`, sin contar como perdido. Verde: `actualizar ok informe=si desde= migracion= tareas= campos= config= ficheros= locales= cambiados= perdidos=0`; con perdidas `rechazada motivo=perdidos` (codigo 3) con la lista entera en `perdido=`, tambien en `--json`. `--desde` en `Opciones`, obligatorio con `--informe` y rechazado en los demas modos; uso es/en y `docs/referencia*.md` regenerados.
- C2: sin interruptor en el binario (decision de Carlos): las perdidas se provocan en el test con `amend` sobre la rama `taskcodetwo/tareas` escrita. `motivo=sin-origen` solo si `--desde` no tiene ni tareas 0.16 ni `.taskcode/config.yml`; ademas `sin-migracion` y `desde` (no es commit). Textos `DESDE_NO_ES_COMMIT`, `INFORME_SIN_ORIGEN`, `INFORME_SIN_MIGRACION`, `INFORME_PERDIDOS`.
- Tests nuevos: `informe::tests::campos_por_valor`, `config_por_clave`, `ficheros_por_objeto_y_modo`; integracion `informe_nombra_lo_perdido` (campo quitado, valor cambiado, `legado/docs/BOARD.md` quitado: `perdidos=1` con nombre exacto; config retocada; tarea entera quitada; `.git/taskcode` cambiado sale `cambiado` y `perdidos=0`) e `informe_sin_origen_se_para`; helper `informe_sin_escribir` (instantanea con `.git` y `for-each-ref` del clon y del bare iguales antes y despues). Ampliados: `legado_en_el_mismo_commit_byte_a_byte` (linea verde con recuentos contados a mano `tareas=2 campos=44 config=4 ficheros=11 locales=5`, y sigue verde tras un commit posterior, con `migracion` el commit de la migracion), `deshacer_excluyente` y `es_la_tabla_del_adr` (compara tambien la ruta destino de las claves traducidas). Cambia de expectativa: `git::estado::tests::salida_de_cat_file_batch` espera bytes (caso nuevo con `0xF1`).
- Mutaciones (17, cada una en rojo y restaurada): campo siempre presente, sin buscar bajo `legado:`, leer la punta, ficheros sin legado, ficheros sin objeto ni modo, parada con `||`, tomar el cerrojo, lista recortada a 5, salir 0 con perdidas, `.git/taskcode` como perdido, config solo por presencia, `en_tarea_2` sin renombres, `--desde` en otros modos, bytes lossy en `partir_batch`, cuerpo sin comparar, capa config sin conectar, `aplanar` con `.gitkeep`.

Desviaciones: perdidas de ficheros nombradas por su ruta de origen; tarea ilegible en origen como `TASK-NNN#tarea.md`; cuerpo como `TASK-NNN#cuerpo` (no suma en `campos=`); una config retocada da dos perdidas (`config#clave` y `.taskcode/config.yml`); sin commit de formato 2 se toma el aplanado; la rama se busca local y, si no existe, en `origin`. Los renombres siguen en `Tarea::desde_v1` y en `FILAS` (atados por test, sin fuente unica).

Pendiente: `--desde` solo con `--informe` (212d lo abre para `--plan`); sin aviso cuando `desde` no es el `sha` del marcador; prueba con Topoplanet en 212d.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-18T09:36:03Z | plan | automatico | persona | 0.22.0 |
| 2026-12-18T09:44:07Z | approve | automatico | persona | 0.22.0 |
| 2026-12-18T09:44:08Z | start | automatico | persona | 0.22.0 |
| 2026-12-18T11:00:31Z | review | automatico | persona | 0.22.0 |
| 2026-12-18T11:50:19Z | finish | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-18T09:43:18Z | diseno | agente:a2e2f8ffe8e0ba4bc,a3222810a1c431e48,a93a765c110c30e1b,a4fb1ad63741696ca | 110 | 287693 | 2423254 | 49337 | 84 | 2760394 | - | - |
| 2026-12-18T11:00:31Z | implementacion | sesion:d579cd00-f56b-4aed-a2cb-784b334c6317 | 20 | 16066 | 1675107 | 5752 | 0 | 1696945 | - | - |
| 2026-12-18T11:00:31Z | implementacion | agente:ab9fc3422268f3934 | 202 | 1394806 | 24425471 | 95668 | 64 | 25916147 | - | - |
| 2026-12-18T11:09:33Z | revision | agente:abd238e1235eb293c | 40 | 162094 | 2583346 | 16453 | 17 | 2761933 | 1 | rust-wasm-reviewer |
| 2026-12-18T11:09:33Z | revision | agente:ad21e980b23f85a7a | 36 | 149646 | 2092092 | 17944 | 13 | 2259718 | 1 | code-quality-reviewer |

## Autorrevision

- rust-wasm-reviewer — 22e306fd
- code-quality-reviewer — 22e306fd
- 4D — 22e306fd: helper buscado (tareas_016, ruta_016, yaml::partir/decodificar, plana_016, al_legado, leer_git_taskcode, entradas_de_arbol, leer_blobs, lleva_trailer, con_lista, criterio::evaluar descartado), usos buscados (partir_batch y su unico usuario leer_blobs sobre leer_objetos; config_016 y texto_config extraidos de planificar_sobre para plan e informe; historia::trailer y ASUNTO_FORMATO_2 compartidos con construir; tarea::LEGADO; historia::aplanar y Movimiento reutilizados), criterios citados, 17 tests mutados
- 4D menores — 50087484: usos buscados (fn rechazada en migrar/, estado/transaccion.rs y plataforma/puertas.rs son otros tipos; fm( en legado.rs, 4 filas), 0 tests mutados (sin cambio de comportamiento; 57 lib y 5 de actualizar_proyecto en verde)

## Verificacion ligera

- 2026-12-18T11:11:50Z: ronda 1; commit revisado 833379de5911dbcbf16d530e1bb4a3e20af79ef9; commit verificado 50087484489767613cd0778ac42acec6b2e15acb; ficheros: crates/tc2/src/i18n/catalogo/actualizar.rs, crates/tc2/src/migrar/historia.rs, crates/tc2/src/migrar/informe.rs, crates/tc2/src/migrar/legado.rs; corregidos: MENOR-1, MENOR-2, MENOR-3, H1, H2, H3; pendientes: ninguno

## Duracion

- Estimada: 150 min
- Real (de la rama abierta al cierre con merge, sin pausas): 126 min
- Paso de la hora: 126 min reales frente a 150 estimados
- Cierre (finish): 2303 s, de 2026-12-18T11:11:56Z a 2026-12-18T11:50:19Z
