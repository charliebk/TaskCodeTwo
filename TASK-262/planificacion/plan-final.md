# Plan final: TASK-262. Hueco de tokens de las tareas cerradas desde el 2026-12-19

Ronda 1, en una sola pasada: arquitectura, riesgos y unificacion por un mismo agente (la falta de discrepancias de fondo no prueba nada).

## Enfoque propuesto

### Causa, con evidencia (solo lectura)

1. **Medida sobre `tareas/`:** 295 terminadas. Las 234 cerradas antes del 2026-12-19 tienen tokens. De las 61 cerradas desde entonces, 3 los tienen (TASK-217a, TASK-217b, TASK-040a, cerradas por TaskCode `0.22.0`) y 58 los tienen todos a null (cerradas por tc2 `0.1.0-rc.1`, de TASK-218/224/221 a TASK-289). Ninguna de las 58 tiene filas en `## Coste`. La TASK-213 midio 38 de 276 el 2026-12-26: el hueco crece con cada cierre.
2. **Quien escribia antes:** filas `agente:<id>` y `sesion:<id>` (p. ej. `tareas/TASK-217b/tarea.md:69-75`) escritas por los hooks `Stop`/`SubagentStop` del plugin de TaskCode 0.2x con `taskctl registrar-coste`.
3. **Que cambio el 2026-12-19:** `3b9d39f5` (TASK-040b) apaga TaskCode en este repo; el plugin de tc2 no declara hooks por diseno (`tests/plugin.rs::el_plugin_no_declara_hooks`). Desde entonces nadie registra el coste de los subagentes.
4. **Lo que tc2 trae y no se usa:** `tc2 pausa --sesion` (solo hilo principal, manual) y `tc2 finish --tokens` (TASK-233, manual). En el flujo real (agente principal con subagentes; vigilante con `tc2 finish TASK-NNN` sin `--tokens`) hay 0 usos en 58 cierres.
5. **Lo que tc2 puede leer sin coste:** las transcripciones de Claude Code (`projects/<proyecto>/<sesion>/subagents/agent-<id>.jsonl` y `.meta.json` con `description`, `model`...). Las descripciones nombran la tarea («Implementar la TASK-257»); cada linea trae `timestamp` y `cwd` (`gitBranch` es la del principal y no sirve). El instante de arranque de cada agente frente a `## Transiciones` da su fase. tc2 ya sabe leerlas: `transcripcion::sumar_uso`, `modelo_de`, `ruta_de_agente` (TASK-185a).

**Causa:** al apagar TaskCode (TASK-040b) el registro de coste se quedo sin escritor; lo que tc2 puso en su lugar es manual y nadie lo lanza. Corregible: `finish` puede leer las transcripciones de los subagentes de la tarea en la maquina donde se cierra.

### Cambios

1. **Lectura (`crates/tc2/src/transcripcion.rs`):** `pub struct Agente { id, fase, uso, modelo }`; `pub fn agentes_de_tarea(config, raiz, id, cuerpo, hasta_ms) -> Vec<Agente>`, ordenado por arranque e id. Recorre `config/projects/*/*/subagents/agent-<aid>.meta.json` (`sesion_valida`; `meta` con tope de 64 KiB via `lectura::con_tope`); la `description` nombra `id` como palabra y ningun otro `TASK-...` (`nombra_solo`); la primera linea del `jsonl` con `timestamp` y `cwd` cae dentro de `raiz` (se extrae `dentro_de` de `Filtro::dentro` y lo comparten) y su instante esta entre la primera transicion y `hasta_ms`; fase por `fase_de(cuerpo, ms)` (con `review` en o antes: revision; si no, con `start`: implementacion; si no: diseno); uso con `sumar_uso(texto, |_| true)` > 0; modelo con `modelo_de`. `nombra_solo` reutiliza `de_palabra` (`estimacion/historico.rs:79`, pasa a `pub(crate)`) y `tarea::id_valido`.
2. **Escritura (`crates/tc2/src/tarea/coste.rs`):** `anotar_tokens_de_finish` se generaliza en `anotar_filas(t, cuerpo, fecha, filas)` que suma por fase antes de comprobar el rango (todo o nada); `anotar_tokens_de_finish` queda como envoltorio. Nuevo `anotar_agentes(t, cuerpo, fecha, &[Agente]) -> Result<usize, &'static str>`: salta los `agente:<id>` ya presentes (`fuentes_de_coste`), escribe filas con `fila_de_coste`, suma `tokens_<fase>` con `tokens_de` y anade los modelos con `anadir_modelos`.
3. **Operacion (`crates/tc2/src/ciclo/operacion.rs`, `Terminar`):** campo `agentes`, `con_agentes(...)` (como `con_tokens`) y `agentes_resultado`. En `aplicar`, al pasar a `terminada` y solo si `tokens` esta vacio, `anotar_agentes`; un `Err` no tumba el cierre (no escribe agentes y anota el motivo). Ya `terminada`, nada.
4. **Orden (`crates/tc2/src/terminar/mod.rs`, `paso`):** con `pendiente` y `e.claude` presente, antes de la transaccion, `agentes_de_tarea(claude, &principal, id, &cuerpo, ahora*1000)` y `op.con_agentes(...)`. La linea gana `agentes=<n>` o `agentes=omitido:<motivo>` solo si `e.claude` es `Some`. Vale para terminal y `--confirmar so`.
5. **Documentacion:** `plugin/skills/auto/SKILL.md:61-66` pide poner el ID `TASK-NNN` (y ningun otro) en la descripcion de cada agente; `docs/referencia.md` y `docs/referencia.en.md` explican `agentes=`; adenda «TASK-262» en `docs/adr/F1-11-extensiones-declaradas.md` (causa, regla de pertenencia y fase, limites); el Resultado con la causa y los numeros.

Duracion estimada: 130 min

(Implementacion ~60 min: ~120 lineas de codigo y ~170 de tests. Verificacion rapida completa ~50 min. Revision y cierre ~20 min.)

### Decisiones

- **D1.** Se corrige: la causa esta probada y los datos estan en la maquina que cierra, sin coste de API.
- **D2.** Registra `finish` solo, sin paso manual (`--tokens` lleva 58 cierres sin usarse).
- **D3.** Pertenencia: descripcion con el ID y ningun otro; `cwd` dentro del principal; arranque entre la primera transicion y el `finish`. El prompt no se mira.
- **D4.** Fase por instante frente a `## Transiciones`, no por el verbo de la descripcion.
- **D5.** Con `--tokens`, gana la cifra a mano y no se leen agentes.
- **D6.** Idempotente: un `agente:<id>` ya presente no se reescribe; `finish` repetido sobre terminada no toca nada.
- **D7.** `## Modelos` se rellena en el mismo commit (necesario para `usd_micro`).
- **D8.** Fuera de alcance (hallazgos en el Resultado): hilo principal (sigue con `pausa --sesion`), cierre por `tc2 lote`, relleno de las 58 tareas ya cerradas.
- **D9.** Se da de alta ya una tarea de relleno de las 58 con la misma `agentes_de_tarea`, antes de que Claude Code borre las transcripciones antiguas (`cleanupPeriodDays`, 30 dias por defecto).
- **D10.** No se trocea.

## Reutilizacion (Regla 4D)

| Pieza | Donde | Papel aqui |
|---|---|---|
| `sumar_uso`, `modelo_de` | `transcripcion.rs:144`, `:226` | uso y modelo de cada agente |
| `ruta_de_agente`, `sesion_valida` | `transcripcion.rs:266`, `:38` | recorrido y validacion |
| `Filtro::dentro`, `normalizar` | `transcripcion.rs:109`, `:74` | se extrae `dentro_de` compartido |
| `Cuerpo::transiciones` | | instantes de plan/start/review |
| `fila_de_coste`, `tokens_de`, `ENTERO_SEGURO` | `tarea/coste.rs:347`, `:254`, `:45` | filas y suma por fase |
| `anotar_tokens_de_finish` | `tarea/coste.rs:367` | se generaliza en `anotar_filas` |
| `fuentes_de_coste`, `anadir_modelos`, `PREFIJO_AGENTE` | `tarea/modelos.rs` | deduplicacion y `## Modelos` |
| `Terminar::con_tokens` / `tokens_resultado` | `ciclo/operacion.rs:346`, `:354` | molde de `con_agentes` |
| `revision::Entorno::claude` / `dir_claude` | `revision/mod.rs:98`, `lib.rs:1059` | carpeta de Claude Code ya presente en `finish` |
| `de_palabra`, `id_valido` | `estimacion/historico.rs:79`, `tarea/modelo.rs:167` | frontera de palabra e ID |
| `lectura::con_tope` | `lectura.rs` | tope del `meta.json` |
| `lanzar_como`, `en_revision_local`, `mergear_a_mano`, `tarea_en` | `tests/comun/terminar.rs`, `tests/terminar.rs` | T3 |

Nuevo: `Agente`, `agentes_de_tarea`, `fase_de`, `nombra_solo`, `anotar_agentes`. Deuda previa sin tocar: `PREFIJO_SESION` duplicado.

## Desacuerdos entre roles, y como se resuelven

1. Orden explicita frente a descubrimiento en `finish`: gana riesgos (D2).
2. Fase por verbo frente a `## Transiciones`: gana `## Transiciones` (D4); precio aceptado R1.
3. Pertenencia por prompt frente a descripcion: gana descripcion con un unico ID (D3).
4. Rellenar las 58 aqui o aparte: aparte (D8, D9).

## Riesgos aceptados y que los contiene

| # | Riesgo | Contencion |
|---|---|---|
| R1 | Un agente de correccion tras la primera `review` cuenta como revision | Aceptado y escrito; el total es correcto |
| R2 | Descripcion sin el ID: el agente se pierde | Contrato en la skill `auto`; `agentes=<n>` visible; `--tokens` como correccion |
| R3 | Mismo ID en otro proyecto | Filtro de `cwd`; caso en T1 |
| R4 | Descripcion con dos tareas | `nombra_solo`; caso en T1 |
| R5 | Doble cuenta | D5 y D6; casos en T2 |
| R6 | Desbordamiento o suma pisada | Suma por fase antes del rango, todo o nada, sin tumbar el cierre; caso en T2 |
| R7 | `finish` sin transcripciones | `agentes=0`; el cierre sigue igual |
| R8 | Lentitud | Solo `meta` (<=64 KiB) y los `jsonl` que coinciden; solo con `pendiente` |
| R9 | Fuga de contenido | Solo cifras, id del agente y del modelo |
| R10 | Proceso que muere a mitad | Lectura antes de la transaccion; todo en el mismo commit |
| R11 | Tests de `finish` que comparan la linea | `agentes=` solo con `claude: Some` |

Vuelta atras: revertir el commit; formatos de `## Coste` y `## Modelos` sin cambios.

## Plan de pruebas

**Criterio 1** (1 nuevo):
- **T1** `transcripcion::tests::t262_agentes_de_la_tarea_por_descripcion_cwd_y_fase`: cuerpo con `plan` T0, `start` T1, `review` T2; agentes que cuentan (diseno, dos de implementacion, revision, con los bordes en T1 y T2) y senuelos que no («TASK-0010», «TASK-001a», «TASK-001 y TASK-002», `cwd` fuera, antes de T0 y despues de `hasta`, `meta` sin TASK, `jsonl` sin `meta`, id invalido). Compara el vector exacto `(id, fase, uso, modelo)`.
- Mutantes: (a) sin filtro de descripcion; (b) `contains` en vez de frontera; (c) varios IDs; (d) sin filtro de `cwd`; (e) sin limite inferior o superior; (f) `<` por `<=` en `start`; (g) `start` y `review` intercambiados en `fase_de`.

**Criterio 2** (2 nuevos):
- **T2** `ciclo::operacion::tests::t262_finish_registra_los_tokens_de_todas_las_fases`: tres `tokens_*` exactos (implementacion suma de dos agentes), filas `agente:<id>` exactas, `## Modelos` con una fila por agente, sin duplicar un `agente:` existente, agentes ignorados con `con_tokens`, nada sobre `terminada`.
- **T3** `tests/terminar.rs::t262_finish_sin_puertas_registra_los_subagentes_de_la_carpeta_de_claude`: `finish` con `claude: Some(..)` y un agente «Revisar la TASK-001» mas un senuelo de TASK-002; `agentes=1`, `tokens_revision: 10`, fila `agente:` y `## Modelos` en la rama de estado.
- Mutantes: (a) no aplicar agentes; (b) sin deduplicacion; (c) aplicar tambien con `--tokens`; (d) sin desglose; (e) comprobacion por fila (suma pisada); (f) sin `## Modelos`; (g) sin `con_agentes` en `paso`; (h) `None` en vez de `e.claude`; (i) sin `agentes=` en la linea.

Regresiones: `tokens_de_finish_filas_y_todo_o_nada`, `finish_con_tokens_*`, `terminar_solo_desde_en_revision`, `terminar_escribe_duracion_en_el_commit_de_cierre`, `filtro_de_lineas_como_la_016`, `leer_modelos_de_las_transcripciones`, `cifras_es_la_lectura_unica_de_una_fila`, `metricas::coste`, `el_plugin_no_declara_hooks`.

Verificacion: `tc2 verificar --perfil rapida`, clippy y fmt; mutantes con `cargo test -p tc2 t262_`.

## Lo que necesita decision de una persona

Nada abierto: D1-D10 toman lo recomendado. La tarea de relleno de D9 se da de alta al guardar este plan.

## Troceo

### Parte a: lectura

`agentes_de_tarea`, `fase_de`, `nombra_solo`, `dentro_de` y T1.

### Parte b: escritura en el cierre

`anotar_filas`, `anotar_agentes`, `Terminar::con_agentes`, cableado en `paso`, T2, T3, skill, referencia y ADR.

Motivo para no trocear: se pasa de 60 min solo por la verificacion completa (~50 min) y el cierre, fijos por entrega. La parte a sola no corrige nada y la b no se prueba sin la a; las dos responden al criterio 2. Se aplica lo recomendado (no trocear), segun la instruccion vigente de Carlos de seguir en automatico con lo recomendado.
