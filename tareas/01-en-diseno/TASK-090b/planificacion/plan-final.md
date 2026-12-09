# Plan — TASK-090b: calibracion en el informe por version (parte b de TASK-090)

(Es la respuesta del unico rol de brainstorm, arquitectura,
volcada aqui por quien orquesta.
Con un solo rol no hay unificador ni desacuerdos que resolver; en su lugar,
el plan senala lo que ese rol no cubrio.)

## Enfoque propuesto

Duracion estimada: 75 min (de la rama abierta al cierre con merge; es la cifra que el padre dio a la parte b)

Senales:
- 3 ficheros de produccion del alcance (`metricas/fila.rs`, `metricas/agregado.rs`, `metricas/informe.rs`) mas 2 de la unificacion de la lectura (`metricas/resumen.rs`, `terminar/mod.rs`);
- 3 helpers de test que construyen `Fila` a mano;
- 3 criterios;
- ningun formato nuevo: el JSON y la tabla de `--informe` ya pintan `CIFRAS` de forma generica.

La forma: `Fila` lleva su `## Duracion` ya leida. `GrupoVersion` saca de ahi dos calibraciones con una funcion pura: la del modelo (fila `total`) y la del agente (fila `agente`). `CIFRAS` gana 12 filas: las 10 de D3 y 2 de n. El JSON (`metricas/mod.rs:396`) y la tabla (`mod.rs:416`) recorren `x.cifras` sin saber que hay dentro, asi que no se tocan. `None` sale como `—` (`celda`) y como `null` en JSON.

Orden de construccion:
1. **`metricas/fila.rs`**:
   - `Fila` gana `pub duracion: Option<Duracion>`;
   - `fila_vacia` la deja en `None`;
   - en `fila()`, solo el brazo `Documento::Formato2` llama a `estimacion::duracion::leer(c)`; el formato 1 queda en `None` (criterio 1).
2. **Helpers de test que construyen `Fila` a mano** (`metricas/agregado.rs`, `metricas/informe.rs`, `lote/informe.rs`): pasan a `fila_vacia(...)` mas los campos que cambian.
3. **`metricas/agregado.rs`**:
   - `pub struct Calibracion { n, media, mediana, p80, p90, pct_dentro_50 }`;
   - `pub(crate) fn calibracion(relativos: &[f64]) -> Calibracion`, que reutiliza `estimacion::mediana`, `cuantil` y `redondeo`;
   - `GrupoVersion` gana `calibracion_modelo` y `calibracion_agente`;
   - `resumen()` junta los `relativo` de las filas `total` y `agente`. Una `## Duracion` con `motivo` no tiene filas y no entra en n.
4. **`metricas/informe.rs`**: 12 filas al final de `CIFRAS`:
   - `estimacion_n`, `estimacion_error_medio_relativo`, `estimacion_error_mediana_relativo`, `estimacion_error_p80_relativo`, `estimacion_error_p90_relativo`, `estimacion_pct_dentro_50`;
   - las mismas seis con el prefijo `estimacion_agente_`;
   - y el doc del modulo.
5. **Unificacion de la lectura** (Regla 4D):
   - `Resumen::de(&Fila)` toma `fila.duracion`;
   - `terminar/mod.rs` deja de leer `## Duracion` por su cuenta.

Coste de ejecucion: una pasada mas sobre las filas de cada grupo, O(N), sin E/S nueva.

## Reutilizacion (Regla 4D)

Lo que ya existe y se usa:
- `estimacion::duracion::leer`, `Duracion::fila` y `FilaDuracion::relativo`;
- `estimacion::mediana`, `cuantil` y `P80` (sin `P90`, que va como constante local en `agregado.rs`);
- `agregado::redondeo` y el patron de `%` de `pct_aprobada_primera`;
- `GrupoVersion` y `resumen()`, `CIFRAS` con su `Extractor`, `informe_json`, `tabla_informe` y `celda`;
- `fila_vacia`.

Duplicaciones que se unifican:
- la lectura de `## Duracion` para una tarea: `terminar/mod.rs` y `fila()` pasan a ser solo `fila()`;
- el literal `Fila { .. }` repetido en tres helpers de test.

Lo nuevo: `Calibracion` y `calibracion(&[f64])`. Nada en `src/` calcula el error medio, el p90 ni el «dentro de ±50 %» sobre un conjunto. La parte c (error medio del lote) la reutiliza.

## Lo que el rol no cubrio

Plan de un solo rol, arquitectura. Quedan sin revisar:
- **Riesgos**:
  - dos `## Duracion` en una tarea reabierta;
  - filas con `relativo` mal escrito, que se descartan en silencio;
  - versiones con n=1, en las que p80 y p90 salen iguales.
- **Testing**: el plan de pruebas no lo ha contrastado un rol de testing.
- **Dominio**: E1 a E4, abajo.

## Riesgos aceptados y que los contiene

- **Las cifras con pocas tareas enganan**: las contienen las filas `*_n`.
- **Una `Fila` mas pesada**: una `Duracion` de unas 5 filas por tarea; coste despreciable.
- **Cambia la firma de `Resumen::de`**: es interna al crate, y sus dos usos estan dentro del alcance.
- **El orden de `CIFRAS` es contrato**: las filas nuevas van al final y las existentes no se mueven.

## Plan de pruebas

**Criterio 1**: `fila_lee_duracion_solo_en_formato_2` (`metricas/fila.rs`).
- Datos: formato 2 con la seccion da `Some` con sus filas; sin la seccion, `None`; formato 1 con la seccion pegada, `None`.
- Mutantes: leer en los dos brazos; no leer.

**Criterio 2**:
- `informe_calibracion_del_modelo_y_del_agente` (`metricas/informe.rs`).
  - Datos de 1.1.0, cinco `total` con relativos 0,1, 0,2, 0,4, 0,6 y 1,2: media 0,5, mediana 0,4, p80 0,6, p90 1,2 y 60,0 % dentro de ±50 %.
  - Agente con 0,1 y 0,3: n=2 y media 0,2.
  - Una tarea mas con solo `motivo`: no cuenta en n.
  - Datos de 1.0.0: un `total` de 3,0; delta de -2,5.
  - Mutantes: media por mediana, 0,9 por 0,8, contar la de `motivo`, el agente leido de `total`.
- `informe_sin_duracion_es_guion` (`metricas/informe.rs`).
  - Datos: una tarea de formato 1 y otra con solo `motivo`.
  - Resultado esperado: las 10 cifras salen `None`, y la tabla `| p | estimacion_error_medio_relativo | — | — | — |`.
  - Mutante: `unwrap_or(0.0)`.

**Criterio 3**: `informe_json_lleva_la_calibracion` (`metricas/mod.rs`).
- Resultado esperado: `cifras` lleva `estimacion_error_medio_relativo` con su `actual`, y el p90 del agente con `actual: null`.
- Mutantes: quitar las filas de `CIFRAS`; filtrar los `None` del JSON.

Paso 5: se adapta `finish_resumen_detras_de_la_linea_y_repetible`.

## Lo que necesita decision de una persona

- E1. n como fila propia: (a) dos filas `*_n` con `Some(0)` sin datos (recomendada); (b) n `None` si es 0.
- E2. Unidad del error medio: (a) fraccion con 2 decimales (recomendada); (b) porcentaje.
- E3. Borde de ±50 %: (a) inclusivo, `<= 0.5` (recomendada); (b) exclusivo. La PoC no lo zanja.
- E4. Unificar `Resumen::de` en esta parte: (a) si (recomendada); (b) en la parte c.

## Motivo para no trocear mas

Ya es una parte del troceo que aprobo Carlos el 2026-12-09 (TASK-090a, b y c), con estos 75 min. Es una sola costura (`Fila.duracion`, luego `GrupoVersion`, luego `CIFRAS`): partirla dejaria un campo sin lector o cifras sin dato. Los 15 min por encima de 60 salen de la unificacion de `Resumen::de` y de los tres helpers de test, que la Regla 4D pide en el mismo cambio.

Decision de Carlos (2026-12-09): aprobar tal cual: E1a, E2a, E3a y E4a.
