# Plan — TASK-090: F8-7 Metricas finales de cada tarea y de cada lote

(Plan del rol de arquitectura, volcado tal cual; la verificacion de D6 la
anadio quien orquesta.)

## Enfoque propuesto

Duracion estimada: 120 min (parte a del troceo; la tarea entera estimaba 270 min)

Senales:
- cruza 4 modulos: `ciclo`/`terminar`, `estimacion`, `metricas` y `lote`;
- crea un formato nuevo en `tarea.md`, la seccion `## Duracion`;
- cambia el contrato de salida de `finish`, con texto detras de la linea;
- amplia `CIFRAS` del informe por version;
- el precedente mas parecido, TASK-089 (F8-6), se entrego en tres partes con dos rondas.

Pasa de 60 min, asi que va troceada (ver `## Troceo`).

La forma: el error de la estimacion se calcula **una sola vez, dentro de la transaccion de `finish`**, y se congela en una seccion `## Duracion` del `tarea.md`, en el mismo commit de estado que pasa la tarea a `terminada`. El resumen de `finish`, el informe del lote y el informe por version **solo leen** esa seccion a traves de `Fila`.

1. **`estimacion`** (se extiende):
   - se saca de `medir` (`estimacion/mod.rs:299`) la funcion pura `error_de_tarea(t, c, commits) -> Result<Vec<ErrorFase>, MotivoSinError>`, que usan `tc2 estimar --error` y `finish`;
   - `estimacion/duracion.rs`, unico dueno del formato, con `escribir(&[ErrorFase], agente)` y `leer(&Cuerpo)`;
   - columnas `fase | estimado_min | real_min | error_min | relativo | razon`;
   - filas `implementacion`, `rondas`, `cierre`, `total` y `agente`.
2. **`tarea::Cuerpo`**: `poner_seccion(titulo, texto)`, que reemplaza la seccion o la crea antes de `## Transiciones`. Generaliza `poner_retomada` (`tarea/cuerpo.rs:338`), que pasa a usarla.
3. **`ciclo::Terminar`**:
   - recibe `con_commits(Commits)`, como `start` (`toma/operacion.rs:229`);
   - en `aplicar`, tras la fila `finish`, calcula `error_de_tarea` sobre el cuerpo ya escrito y pone `## Duracion`;
   - sin estimacion o sin real, escribe el motivo y ninguna cifra.
4. **`metricas::fuente`**: el cuerpo del bucle de `filas` se saca a `fila_de_tarea(...) -> Result<Fila, Fallo>`, la fila completa con sus hallazgos. La usan `fuente::filas`, `finish` y `lote::filas_del_lote`; esta ultima hoy se salta `con_hallazgos`, y por eso el informe del lote dice «Hallazgos sin corregir: no disponible».
5. **`metricas::Fila`**:
   - gana `duracion: Option<Duracion>`, que solo se lee en formato 2;
   - `metricas/resumen.rs`, puro: `resumen_tarea(&Fila, Idioma) -> String`, con estimado frente a real por fase, tokens, rondas y hallazgos.
6. **`terminar::orden`**:
   - devuelve `(Informe, Option<String>)`, como `lote::orden_informe`;
   - el texto va detras de la linea solo sin `--json` y con exito;
   - sale del cuerpo escrito por el op (`RefCell`, como `Rellenar::ids`) o de la vista si ya estaba terminada: un `finish` repetido da `sin-cambios` y su resumen;
   - en JSON, el hermano `resumen`.
7. **`metricas::agregado` e `informe`**: `GrupoVersion` gana las cifras de calibracion (segun D3), y a `CIFRAS` (`metricas/informe.rs:110`) se le anaden filas.
8. **`lote::informe`**: la tabla «Terminadas» gana las columnas `Estimado`, `Real` y `Hallazgos`, y «Totales» el error medio del lote.

Congelar el error en `finish` deja el informe por version en O(N) lecturas sin `git log`, y la cifra de una version cerrada no se mueve si cambia el algoritmo.

## Troceo

### Parte a: error guardado al cerrar y resumen de finish
Toca `estimacion/` (`error_de_tarea`, `duracion.rs`), `tarea/cuerpo.rs` (`poner_seccion`), `ciclo` y `terminar` (Terminar con commits, resumen tras la linea), `metricas/fuente.rs` (`fila_de_tarea`) y `metricas/resumen.rs`; tests del criterio 1.
Duracion estimada: 120 min
- [ ] `error_de_tarea` existe y `tc2 estimar --error TASK-NNN` da la misma salida que antes (tests existentes de `medir`)
- [ ] `finish` de una tarea con `estimacion` deja `## Duracion` en el mismo commit de estado que la pasa a `terminada`, con las filas por fase, `total` y `agente`
- [ ] Sin estimacion o sin real, `## Duracion` lleva el motivo (`sin-estimacion`, `sin-real:<causa>`) y ninguna cifra
- [ ] La salida de `finish` en texto termina con el resumen (estimado frente a real por fase, tokens, rondas y hallazgos por severidad); `--json` lleva el hermano `resumen`; un `finish` repetido sobre una `terminada` da el mismo resumen
- [ ] `fuente::filas` usa `fila_de_tarea` y `tc2 metricas` no cambia

### Parte b: calibracion en el informe por version
Toca `metricas/fila.rs` (`duracion`), `metricas/agregado.rs` e `metricas/informe.rs` (`CIFRAS` de calibracion de F1-17 punto 4); tests del criterio 2.
Duracion estimada: 75 min
- [ ] `Fila` lee `## Duracion` (`None` en formato 1 o sin la seccion)
- [ ] `tc2 metricas --informe X.Y.Z` da la fila `estimacion_error_medio_relativo`, la del agente y las que fije D3, con `—` si la version no tiene tareas con `## Duracion`, nunca 0
- [ ] El JSON de `--informe` lleva las mismas cifras en `cifras`

### Parte c: metricas finales del lote
Toca `lote/mod.rs` (`filas_del_lote` con `fila_de_tarea`, `## Duracion` al marcar terminadas) y `lote/informe.rs` (estimado, real, hallazgos, error medio); tests del criterio 3.
Duracion estimada: 75 min
- [ ] `lote::filas_del_lote` usa `fila_de_tarea`, y el informe del lote saca los hallazgos por tarea (ya no «no disponible»)
- [ ] «Terminadas» lleva estimado/real (total) por tarea y «Totales» el error medio del lote
- [ ] Las tareas del lote quedan con `## Duracion` al pasar a `terminada`, por el mismo `error_de_tarea` (segun D6)

## Reutilizacion (Regla 4D)

Lo que ya existe y se usa:
- `estimacion::error` y `ErrorFase` (`estimar.rs:343-383`);
- `real::real` + `eventos` + `Commits::de_tarea`;
- `Estimacion::leer`;
- el patron `con_commits` de `start`;
- `Cuerpo::seccion` y el algoritmo de `poner_retomada`;
- `metricas::fila`, `con_hallazgos` e `informes_de`;
- `CIFRAS` y `GrupoVersion`;
- `estimacion::mediana` y `cuantil`;
- el patron `(Informe, Option<String>)`;
- el `RefCell` del op;
- `decimal`, `minutos` y `millones`, que pasan a `pub(crate)`.

Duplicaciones que se unifican, en todos sus sitios:
- la medicion del error (`medir` y `finish`, en `error_de_tarea`);
- la `Fila` completa (`fuente::filas`, `lote::filas_del_lote` y `finish`, en `fila_de_tarea`);
- insertar antes de `## Transiciones` (`poner_retomada` y `## Duracion`, en `poner_seccion`).

Lo nuevo:
- `estimacion/duracion.rs`: no hay lector ni escritor de `## Duracion`;
- `metricas/resumen.rs`: no hay bloque de una sola tarea.

## Lo que el rol no cubrio

Plan de un solo rol, arquitectura. Quedan sin revisar:
- **Riesgos sistematicos:** `finish` re-ejecutado desde una anotacion, tareas de la 0.16 a medias, concurrencia y reloj.
- **Testing:** el plan de pruebas no lo ha contrastado un rol de testing.
- **Dominio:** queda abierto
  - si el error medio es el relativo o el absoluto (se propone el relativo, D4a de F1-17);
  - si el diseno entra en estimado frente a real (F1-17 D7a lo deja sin calibrar);
  - si los hallazgos van por severidad o como «sin corregir».
- **Fuera de alcance:** la parte en vivo de RR-19 (status line, `status --seguir`) es de F3-12 y F4-9.

## Riesgos aceptados y que los contiene

- `finish` re-ejecutado desde una anotacion pendiente no lleva los commits: el op vuelve a llamar a `commits_de`, como `start`. Si el `git log` falla, `## Duracion` deja constancia (`historia=sin-log`) y no inventa el real.
- El real de `estimacion` (implementacion/rondas/cierre, tope de 45 min) no es el calendario de `Fila`: lo resuelve D2, y el resumen lo rotula.
- Contrato de `finish`: la linea no cambia; el resumen va detras, solo en texto y con exito; en JSON es un hermano nuevo.
- Pocas tareas al principio: las cifras van con `n` y `—` sin dato, nunca 0.

## Plan de pruebas

Criterio 1 (`finish` termina con su resumen):
- `terminar_escribe_duracion_en_el_commit_de_cierre`;
- `finish_sin_estimacion_deja_motivo_sin_cifras`;
- `finish_resumen_detras_de_la_linea_y_repetible` (integracion sin red).

Criterio 2 (error medio en el informe por version):
- `fila_lee_duracion`;
- `informe_error_medio_de_la_version` (tres tareas de 1.1.0 con relativos 0,2, 0,4 y 0,6 frente a una de 1.0.0 con 3,0: delta -2,6);
- `informe_sin_duracion_es_guion`.

Criterio 3 (F8-7, lote y unificacion):
- `lote_informe_con_hallazgos_y_estimado_real`;
- `estimar_error_igual_tras_extraer`;
- `poner_seccion_conserva_retomada`.

Cada uno con su mutacion. Ninguno pesado.

## Lo que necesita decision de una persona

- **D1. Donde se guardan las metricas finales.** (a) Seccion `## Duracion`, escrita por `finish` en el mismo commit (TASK-083 D4a): recomendada. (b) Frontmatter. (c) Recalcular al leer.
- **D2. Contra que real.** (a) `estimacion::real`, las fases con las que se estimo: recomendada. (b) El calendario de `Fila`.
- **D3. Alcance de la calibracion.** (a) Lo de F1-17 punto 4 (error medio, mediana, p80, p90 y ±50 %, del modelo y del agente; 10 filas): recomendada. (b) Solo el error medio de los dos, con la divergencia anotada.
- **D4. Recalcular la estimacion en finish.** (a) No: se mide la guardada, fuera de muestra, con una adenda al punto 6 de F1-17: recomendada. (b) Recalcular.
- **D5. Troceo.** (a) a, b y c en automatico: recomendada. (b) Una sola tarea.
- **D6. Lote.** Verificado por quien orquesta: las tareas del lote no pasan por `Terminar`; el diario las anota `integrada` y el PR final del lote las cierra. (a) Escribir su `## Duracion` en el paso que las marca terminadas, con el mismo `error_de_tarea`: recomendada. (b) El informe del lote calcula al vuelo (duplicacion).

Suposiciones sin verificar:
- `Terminar` puede recibir `Commits` como `start`;
- `cuantil` sirve para p80 y p90;
- ningun lector de la 0.16 lee secciones por posicion.

## Decisiones de Carlos (2026-12-09)

1. D5: trocear en a, b y c, encadenadas en automatico.
2. D3: la calibracion completa de F1-17 punto 4, del modelo y del agente: error medio, mediana, p80, p90 y % dentro de ±50 %.
3. D4: se mide la estimacion guardada, sin recalcularla en `finish`. Va una adenda al punto 6 de F1-17.
4. D1: `## Duracion` en `tarea.md`, escrita por `finish` en el mismo commit que la pasa a `terminada`.
5. D2: el real es el de `estimacion::real`.
6. D6: en el lote, `## Duracion` se escribe en el paso que marca las tareas como terminadas, con el mismo `error_de_tarea`.

## Troceo aceptado

Troceo aceptado por una persona el 2026-12-09: TASK-090a, TASK-090b, TASK-090c, todas en la misma rama. Este plan es el de TASK-090a; las demas partes se planifican al empezarlas.

## Motivo para no trocear mas

Carlos (2026-12-09) aprobo el troceo en a, b y c con estas duraciones (a: 120 min). La parte a es una sola costura: el error se calcula y se congela en la transaccion de `finish`, y el resumen lo lee de ahi. Partirla dejaria `## Duracion` escrita sin lector o un resumen sin dato.
