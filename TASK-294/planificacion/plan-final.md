# Plan final de TASK-294: rellenar los tokens de las tareas cerradas sin coste desde el 2026-12-19

## Recuento antes (medido el 2027-01-01, solo lectura)

- **Candidatas: 61**, no 58: las tareas en estado `terminada` con `tokens_diseno`, `tokens_implementacion` y `tokens_revision` a null, desde la TASK-040b (finish 2026-12-19T18:24:40Z) hasta la TASK-297 (2026-12-31T04:46:30Z). Ninguna cerró antes del 2026-12-19.
- Las 3 de más respecto al enunciado son TASK-262, TASK-295 y TASK-297. Cerraron después de escribirse la tarea, y las tres después del arreglo de la TASK-262.
- **Transcripciones:** 813 `agent-*.meta.json` en `~/.claude/projects/C--Users-nullcad2025-Documents-sources-Personal-TaskCodeTwo`; 603 nombran un solo ID de tarea. Las 61 candidatas tienen al menos un subagente cuya descripción nombra solo su ID (entre 2 y 9 cada una). Este cruce solo mira la descripción: la cifra exacta la dará `--simular`, porque el filtro de instante y de `cwd` de `agentes_de_tarea` puede descartar alguno.
- La transcripción más antigua es del 2026-11-30 y hoy sigue ahí. El plazo del 18-01 se mantiene.

## Enfoque

Una orden nueva, `tc2 rellenar-coste [--json] [--simular]`, en `crates/tc2/src/ciclo/rellenar_coste.rs`, junto a su precedente `ciclo/modelos.rs` (TASK-185a). No se escribe lógica nueva de coste: se reutiliza la de la TASK-262.

1. **Antes de la transacción** (como R10 de la TASK-262 en `finish`): `git::traer` da el principal, `(e.quien)()` dice quién la lanza, y se leen la vista (`estado::leer`) y todas las tareas (`estado::tareas`).
2. **Candidatas:** `estado == TERMINADA`, las tres primeras fases de `t.tokens_por_fase()` (`tarea/modelo.rs:456`) a `None` y al menos una fila `finish` con fecha.
3. **Agentes de cada candidata:** `transcripcion::agentes_de_tarea(claude, &principal, id, &cuerpo, hasta_ms)`, con `hasta_ms` = instante del último `finish` de la tarea (D4).
4. **Operación `RellenarCoste`**, por el punto único de escritura (`roadmap::transaccion_con_roadmap`). En `aplicar`, sobre el estado fresco y para cada tarea:
   - se comprueba de nuevo que sigue terminada y sin coste, y que no es de otra persona (`estado::de_otra_persona`);
   - se llama a `tarea::anotar_agentes(&mut t, &mut c, &instante(fin), &agentes)`, que ya escribe las filas `agente:<id>` con su desglose, suma `tokens_<fase>` y añade `## Modelos`; es todo o nada y salta las fuentes que ya están;
   - si anotó algo, `Cambio::nuevo("<id>/tarea.md", t.escribir(&c))`, sin fila en `## Transiciones` y sin tocar `actualizado` (como `AnotarModelos`).

   Todo sale en un solo commit de `taskcodetwo/tareas`, con push sin force y CAS con reintentos.
5. **Salida:**
   - `rellenar-coste ok candidatas=<n> rellenadas=<m> agentes=<total> [sin-agentes=<ids>] [ajenas=<ids>] [omitidas=<id>:<motivo>,...]`
   - Con `--simular`: la misma lectura, sin transacción, con `simulado=si con-agentes=<m>`.
   - Sin nada que hacer: `sin-cambios candidatas=0`.

   Nunca se inventa una cifra: una tarea sin agentes legibles queda en null y se nombra en `sin-agentes=`.

## Decisiones

- **D1. Orden nueva `rellenar-coste` (elegida).**
  - Se descarta `finish` sobre una tarea ya terminada: devuelve `ya-terminada` a propósito (TASK-233 y TASK-262), exige persona, red y plataforma, y habría que lanzarlo 61 veces.
  - Se descarta `modelos --terminadas`: cambiaría el sentido de `modelos`, que solo anota modelos de fuentes que ya están en `## Coste` (sería un disfraz).
- **D2. Una operación para todas las tareas, en un solo commit.** Es atómico, se audita por un sha y hace una sola búsqueda y un solo push. La anotación va con `AnotacionConDueno { orden: "rellenar-coste", id: <ids unidos por coma>, ... }` y `exige_red() = true`. `metricas::fuente::cierres` solo lee anotaciones `finish`.
- **D3. «Sin coste» significa las tres fases de tokens a null** (diseño, implementación y revisión). `tokens_verificacion` y `tokens_operaciones_git` no cuentan. Una tarea con cualquiera de las tres rellena no se toca. Segunda capa de idempotencia: `anotar_agentes` salta los `agente:<id>` ya anotados.
- **D4. `hasta_ms` y la fecha de las filas son el instante del último `finish`.**
  - Un subagente lanzado después del cierre no es de la tarea.
  - Con esa fecha, las filas de `## Coste` coinciden con una transición y se deduplican, así que no se altera el real de `estimacion/real.rs`.
  - Se añade una función privada, `instante_de_cierre(&Cuerpo) -> Option<i64>`.
- **D5. Sin fila de transición y sin tocar `actualizado`** (precedente: `AnotarModelos`). No es un cambio de fase, y una fila nueva movería el último `finish` que leen las métricas.
- **D6. La lanza el agente (decidido por lo recomendado, según la consigna de Carlos de tomar lo recomendado).**
  - La persona solo es obligatoria en `approve`, `finish`, `criterios`, `ronda-extra` y `reasignar` (RR-04).
  - La orden no recibe ninguna cifra de quien la lanza: solo escribe datos leídos de las transcripciones, y solo en tareas con las tres fases a null.
  - Requisito: la caché de `tc2 identidad` tiene que estar vigente.
  - Si Carlos lo prefiere al aprobar, basta con añadir `identidad::exigir_persona(...)` y lanzarla él.
- **D7. Sin `--desde` ni lista de IDs.** La selección por «terminada y sin coste» ya da exactamente el hueco, y `--simular` da el recuento de antes.
- **D8. Solo subagentes, no la sesión principal.** El objetivo pide filas `agente:`; atribuir las sesiones principales queda fuera.

## Reutilizacion (Regla 4D)

**Sin cambios:**
- `transcripcion::agentes_de_tarea` (`crates/tc2/src/transcripcion.rs:397`; uso actual en `crates/tc2/src/terminar/mod.rs:475`).
- `tarea::anotar_agentes` (`crates/tc2/src/tarea/coste.rs:429`; uso actual en `finish`).
- `Tarea::tokens_por_fase`.
- `estado::{leer, tareas, tarea_de, de_otra_persona}`.
- `fecha::instante`.
- `roadmap::transaccion_con_roadmap`.
- `lib.rs::dir_claude`.
- El patrón de `ciclo::orden_modelos` y `paso_modelos` (`ciclo/mod.rs:202-229`).

**Nuevo:**
- El módulo, con candidatas, operación y orden.
- `instante_de_cierre`. La función de `metricas::fila::duraciones` es privada y tiene otro contrato.
- `USO_RELLENAR_COSTE` y `QUE_RELLENAR_COSTE` en el catálogo.

## Ficheros a tocar

- `crates/tc2/src/ciclo/rellenar_coste.rs` (nuevo).
- `crates/tc2/src/ciclo/mod.rs`: módulo, `orden_rellenar_coste` y línea de cabecera.
- `crates/tc2/src/lib.rs`: rama de despacho junto a `ciclo::modelos::NOMBRE`.
- `crates/tc2/src/i18n/catalogo/ciclo.rs`: textos es/en.
- `docs/referencia.md` y `docs/referencia.en.md`: se regeneran con `TC2_ESCRIBIR_REFERENCIA=1`.
- `crates/tc2/tests/ciclo.rs`: test de integración T3.

## Riesgos

1. **Plazo de borrado (18-01).** La orden se aplica en cuanto la revisión esté en verde, antes del `finish`.
2. **Escritura masiva con un binario sin mergear.** Se contiene con `--simular` primero, commit único con su sha en `## Resultado`, todo o nada por tarea y revalidación en `aplicar` (CAS).
3. **No hay vuelta atrás con tc2.** La orden solo rellena campos null y añade filas.
4. **Proceso que muere a mitad.** No deja nada: la lectura va antes de la transacción, que es un solo commit. Relanzarla converge.
5. **Concurrencia.** Un rechazo non-fast-forward reejecuta `aplicar`; las tareas que cambian entre la lectura y la transacción se saltan sin error.
6. **Caché de identidad caducada.** Sale `rechazada motivo=identidad` sin escribir; el arreglo es `tc2 identidad`.
7. **Atribución por fase.** Se usa el mismo criterio que `finish` (R1 de la TASK-262).
8. **Coste de lectura.** Unas 61 × 813 lecturas de metadatos: segundos.
9. **Hallazgo lateral.** TASK-295 y TASK-297 cerraron después de la TASK-262 y siguen sin tokens. El `tc2` instalado es `0.1.0-rc.1` y no lleva la TASK-262, así que el hueco se reabrirá hasta que se actualice. Se anota en `## Resultado`; no se corrige aquí.

## Plan de pruebas

**Criterio 1: orden explícita, idempotente y que no toca las tareas con tokens.**

- **T1, unitario:** `rellena_solo_terminadas_sin_coste_y_es_idempotente`, con cuatro tareas:
  - A, terminada y sin coste: se rellena, con fecha igual a su `finish`;
  - B, terminada con `tokens_revision: 5`: queda intacta;
  - C, `en-revision`: queda intacta;
  - D, terminada y de otra persona: sale en `ajenas`.

  Al reaplicar sobre el resultado, la operación da `Ok(vec![])`.
- **T2, unitario:** `candidatas_y_agentes_hasta_el_cierre`, con transcripciones sintéticas. Un agente anterior al `finish` cuenta y uno posterior no; la tarea con tokens no es candidata.
- **T3, integración y pesado:** en `tests/ciclo.rs`, con remoto bare y un `CLAUDE_CONFIG_DIR` sintético, lanzado como agente:
  - `--simular` da `candidatas=1 con-agentes=1` y no publica nada;
  - la orden da `ok rellenadas=1`;
  - una segunda vez da `sin-cambios candidatas=0`.

**Criterio 2: relleno aplicado en TaskCodeTwo.** La evidencia son las líneas reales de antes y después en `## Resultado`.

## Duración

Duracion estimada: 75 min

Señales:
- un módulo nuevo (unas 150 líneas y 2 tests unitarios);
- 3 ficheros con pocas líneas y 2 documentos regenerados;
- 1 test de integración;
- 0 lógica nueva de coste;
- la aplicación real y su documentación.

## Troceo

Si hubiera que trocear:
- **Parte a:** orden `rellenar-coste` con T1 a T3 y la referencia (unos 55 min).
- **Parte b:** aplicación en TaskCodeTwo y recuento antes y después (unos 20 min).

**Motivo para no trocear (decidido por lo recomendado):** la parte b solo lanza la orden de la parte a. Separarla añade un ciclo de `plan`, `approve` y `finish` (de 36 a 63 min) y retrasa el relleno frente al borrado del 18-01.

## Pasos para aplicar el relleno

1. Tras la revisión en verde, antes del `finish`, compilar en release el binario de la rama del worktree de la tarea.
2. **Antes:** `<binario> rellenar-coste --simular` desde el principal; anotar la línea.
3. **Aplicar:** `<binario> rellenar-coste`; anotar la línea y el sha del commit de la rama de estado.
4. **Idempotencia:** relanzar; debe dar `sin-cambios`, o solo las `sin-agentes`.
5. **Después:** `--simular` otra vez; comprobación cruzada con `tc2 panel --json` en 2-3 tareas.
6. **Documentar:** en `## Resultado`, con `tc2 resultado`, la tabla de antes y después, el sha y el hallazgo del riesgo 9.
