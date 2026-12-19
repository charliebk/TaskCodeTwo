---
formato: 2
id: "TASK-187c"
titulo: "marcador y escritura hasta `fijar` (55 min; criterio 10, y 2 y 3 hasta `fijar`) (parte c de TASK-187)"
tipo: "feature"
sprint: 9
etiquetas: []
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-187-transaccion-vuelta-atras-y-reanudacion-d"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 1793114
tokens_implementacion: 11216392
tokens_revision: 8274976
creado: "2026-12-11"
actualizado: "2026-12-12"
dependencias: ["TASK-187b"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte c del troceo de TASK-187 (transaccion, vuelta atras y reanudacion de tc2 actualizar (parte c de TASK-064b)), partes TASK-187a, TASK-187b, TASK-187c, TASK-187d, TASK-187e en la rama feature/task-187-transaccion-vuelta-atras-y-reanudacion-d.

- Marcador con version y escritura atomica (temporal y renombrado) [riesgos]; primera escritura antes de `construir` y **segunda escritura tras `fijar` con los SHA creados** [riesgos]; cerrojo de aplicar tomado **antes de leer el marcador** [riesgos].
- Aplicar **lee y clasifica el marcador antes de validar `--plan`** [riesgos]: esto cambia el orden que deja la parte b.
- Vuelta atras de refs, exclude, cache de subtree y carpeta: **borra ramas solo por CAS con los SHA del marcador** (si la punta no coincide, rechaza sin borrar) y **para en el primer paso que falle conservando el marcador** [riesgos]. Cache de subtree borrada tambien cuando sale bien [arquitectura].

## Criterios de aceptacion
- [x] Con el cerrojo de aplicar tomado antes de leer el marcador, escribe el marcador (version, rama y SHA previos, si anade /tareas/ a .git/info/exclude; escritura atomica con temporal y renombrado), la historia de TASK-186 y una segunda escritura del marcador con los SHA de las ramas creadas.
- [x] Un fallo hasta `fijar` lanza la vuelta atras: borra las ramas creadas solo por CAS con los SHA del marcador (si una punta ya no coincide, rechaza sin borrar), quita la linea de exclude si la anadio y borra la cache de subtree y .git/taskcodetwo/actualizar/ al final; si un paso de la vuelta atras falla, para ahi y conserva el marcador.
- [x] Tambien con exito se borra .git/subtree-cache tras el split, y un fallo de adelantar despues de crear actualizar/formato-2 la quita con la vuelta atras: 0 refs nuevas y git status limpio (MEN-2 y MEN-3 de la ronda 1 de TASK-186).

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-12T11:35:04Z | plan | automatico | persona | 0.22.0 |
| 2026-12-12T11:49:37Z | approve | automatico | persona | 0.22.0 |
| 2026-12-12T11:49:38Z | start | automatico | persona | 0.22.0 |
| 2026-12-12T12:08:19Z | review | automatico | persona | 0.22.0 |
| 2026-12-12T12:21:39Z | review | automatico | persona | 0.22.0 |
| 2026-12-12T13:17:30Z | finish | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-12T11:49:29Z | diseno | agente:a1c52ad775aa8b8aa | 54 | 95703 | 1670476 | 26881 | 37 | 1793114 | - | - |
| 2026-12-12T12:08:19Z | implementacion | sesion:c7684cd2-c0b7-4cbe-9de1-c2f5fd969e95 | 118 | 100031 | 11066080 | 50163 | 0 | 11216392 | - | - |
| 2026-12-12T12:21:36Z | revision | agente:aff1b44d397bb3611 | 24 | 129640 | 1216034 | 10837 | 5 | 1356535 | 1 | rust-wasm-reviewer |
| 2026-12-12T12:21:36Z | revision | agente:a3b314e4a2660a79b | 28 | 119457 | 1300515 | 11916 | 5 | 1431916 | 1 | code-quality-reviewer |
| 2026-12-12T12:31:35Z | revision | agente:a5768f3f039567b0e | 34 | 130874 | 1702261 | 23737 | 6 | 1856906 | 2 | rust-wasm-reviewer |
| 2026-12-12T12:31:35Z | revision | agente:ad5c3e498ae522966 | 30 | 130577 | 1469083 | 30704 | 4 | 1630394 | 2 | code-quality-reviewer |
| 2026-12-12T12:57:11Z | revision | agente:a4a036dd1a3e42bd1 | 22 | 90192 | 759248 | 12962 | 0 | 862424 | - | - |
| 2026-12-12T12:57:11Z | revision | agente:a0c28eb802d8e8988 | 28 | 95334 | 1023947 | 17492 | 0 | 1136801 | - | - |

## Autorrevision

- rust-wasm-reviewer — 79d7fd57
- code-quality-reviewer — 79d7fd57
- 4D — 79d7fd57: helper buscado (escritura::atomica, Cerrojo, borrar_rama, excluir, error_de_fichero, fixtures repo_016/preparar), usos buscados (exclude/excluir/borrar_rama: inversa de exclude y borrar_propia unificadas con desinstalar), criterios citados, 12 tests mutados
- rust-wasm-reviewer — 4bb54eae
- code-quality-reviewer — 4bb54eae
- 4D ronda 1 — bc610900: helper buscado (escritura::si_existia comparte la regla de borrado tolerante con progreso::quitar_si_existe; borrar_carpeta para los dos remove_dir_all; informe_de_fichero unifica marcador::error y error_de_exclude), usos buscados (remove_dir_all con NotFound en migrar y git), criterios citados, 4 tests mutados (1 vivo: orden fallo/cache, MEN-2 rust-wasm, sin test)
- rust-wasm-reviewer — 9b2ef695
- code-quality-reviewer — 9b2ef695
- 4D ronda 2 — 9b2ef695: helper buscado (con_la_cache nuevo, sin otro igual; RamaPropia::nombre reutilizado en MARCADOR_INVALIDO), usos buscados (precedencia de errores en hasta_fijar; usos de MARCADOR_INVALIDO y a_mano), criterios citados, 1 test mutado

## Verificacion posterior a la ronda 2

taskctl no abre otra ronda con la ronda 2 aprobada. Por decision de Carlos (2026-12-12), los dos revisores verificaron `d4911dde..HEAD` (bc610900, aviso 4D, y 9b2ef695, MEN-4 y MEN-3 de la ronda 2) fuera del ciclo de rondas: ver `revision/anexo-verificacion-*.md`. Los dos proponen aprobar, sin CRITICO ni IMPORTANTE, y la tarea se cierra con `finish --aceptar-sin-revisar`. Quedan documentados sin corregir estos MENOR (corregirlos dejaria otra vez codigo sin revisar):

- VR-1 (rust-wasm): en `MARCADOR_INVALIDO`, los pasos tras las ramas no dependen de que el marcador se lea.
- MEN-5 (code-quality): el texto de `MARCADOR_INVALIDO` no tiene test que lo fije, y la frase «en ellos» es ambigua. Las tildes que faltan siguen la convencion del catalogo.
- MEN-6 (code-quality): ningun test comprueba que `escritura::si_existia` propague errores distintos de NotFound.
- MEN-7 (code-quality): con los dos fallos, `con_la_cache` deja `cache-subtree=sin-borrar` pero no la ruta ni el error de la cache.

## Duracion

- Estimada: 60 min
- Real (de la rama abierta al cierre con merge, sin pausas): 88 min
- Paso de la hora: 88 min reales frente a 60 estimados
- Cierre (finish): 1217 s, de 2026-12-12T12:57:13Z a 2026-12-12T13:17:30Z

## Codigo integrado sin revisar

- 2026-12-12T12:57:13Z: taskctl finish --aceptar-sin-revisar; integrado sin revisar ni verificacion ligera el codigo de d4911dd..feature/task-187-transaccion-vuelta-atras-y-reanudacion-d (ronda 2): crates/tc2/src/escritura.rs, crates/tc2/src/i18n/catalogo/actualizar.rs, crates/tc2/src/migrar/aplicar.rs, crates/tc2/src/migrar/marcador.rs, crates/tc2/src/progreso/fichero.rs
