# Plan — TASK-090c: metricas finales del lote (parte c de TASK-090)

(Es la respuesta del unico rol de brainstorm, arquitectura,
volcada aqui por quien orquesta.
Con un solo rol no hay unificador ni desacuerdos que resolver; en su lugar,
el plan senala lo que ese rol no cubrio.)

## Enfoque propuesto

Duracion estimada: 105 min

Senales:
- 2 ficheros de produccion (`lote/mod.rs`, `lote/informe.rs`) mas retoques en `metricas/fuente.rs` y `metricas/agregado.rs`;
- un paso nuevo con E/S en el lote: el cierre en `fin`;
- 3 criterios, uno de ellos de integracion (`tests/lote.rs`).

**Hallazgo que condiciona el criterio 3, verificado en el codigo: ningun paso de `tc2` pasa a `terminada` las tareas de un lote.**
- `Terminar::aplicar` es el unico que escribe `TERMINADA`;
- `finish` rechaza una base `lote/*` con `carril-no-soportado`;
- `Paso::Fin` solo espera a la persona.

Hay que crear ese paso. Se crea reutilizando la propia `Terminar` de `finish`, y asi `## Duracion` sale del mismo `error_de_tarea`, en el mismo commit que pasa la tarea a `terminada` (D6).

Piezas:
1. **`lote/mod.rs`, `filas_del_lote`** (criterio 1): pasa a `fuente::fila_de_tarea` y devuelve `Result`; se adaptan sus dos usos (`informe_en`, `final_`).
2. **`lote/informe.rs`** (criterios 1 y 2):
   - «Terminadas» gana las columnas `Estimado`, `Real` (de la fila `total` de `## Duracion`; sin ella, `-`) y `Hallazgos` (`C/I/M`; sin dato, `-`);
   - «Totales» gana el error medio del lote con su n, de `calibracion_de(.., "total")`; sin ninguna `## Duracion`, «no disponible», nunca 0;
   - de «No disponible» sale la linea «Hallazgos sin corregir».
3. **`lote/mod.rs`, paso `fin`** (criterio 3): `Paso::Fin(pr) => self.fin(pr)`.
   - El PR final cuenta como mergeado si el `sha` de cada `integrada` del diario esta en `origin/develop` (`git::contiene`).
   - Sin merge: `esperando fin motivo=merge-pr`, como hoy.
   - Con merge: un `estimacion::commits_de` y, por cada integrada, `Terminar::nueva(..).con_commits(..)` en su propia transaccion; repetir converge.
   - Linea: `lote ok etapa=fin accion=detener pr=N cerradas=A,B [sin-cerrar=C:<motivo>]`; sin nada que cerrar, `sin-cambios`.
4. Doc del modulo `lote` (la etapa `fin` y las claves nuevas).

Orden: `filas_del_lote`, luego el informe, luego el paso `fin`, luego el test de integracion.

## Reutilizacion (Regla 4D)

Lo que ya existe y se usa:
- `fuente::fila_de_tarea`, que es su tercer uso;
- `ciclo::Terminar` + `con_commits`, el cierre de `finish` entero, sin llamar a `error_de_tarea` aparte;
- `estimacion::commits_de`;
- `git::contiene`;
- `agregado::calibracion_de`, que pasa a `pub(crate)`;
- `Duracion::fila`;
- `Lote::escribir`;
- `que_progreso`;
- `fila_vacia`;
- el arnes de `tests/lote.rs`.

Duplicacion que se elimina: `fuente::informes_de` se queda sin usos (duplica `revision_de`) y se borra.

Revisados y que no se tocan: las llamadas `metricas::fila("", &doc, &[])` de `auto`, `ciclo` y `gasto_del_lote`, que solo leen tokens.

Lo nuevo: `Lote::fin` y las claves `cerradas=` y `sin-cerrar=`. Ninguna operacion de estado, evento de diario ni metodo de `Plataforma` nuevos.

## Lo que el rol no cubrio

- Que los informes del arnes de `tests/lote.rs` traigan una tabla `## Hallazgos` legible (afecta al test de integracion del criterio 1).
- Que las tareas lleguen a `fin` en `en-revision`, con `## Resultado` y la Regla 4D (lo que exige `Terminar`), y que `quien` sea su dueno.
- Que `Commits::de_tarea` encuentre los commits de una tarea que llego a `develop` por `lote/<nombre>`.
- Un PR final mergeado con squash.
- El plan de pruebas no lo ha contrastado un rol de testing.

## Riesgos aceptados y que los contiene

- El PR final se abre antes del cierre, asi que su cuerpo no lleva cifras de duracion; salen en `tc2 lote --informe` despues (P4).
- Un merge con squash no deja los `sha` en `origin/develop`: el lote se queda en `esperando fin`, que falla hacia lo seguro. Queda documentado.
- `Terminar` puede rechazar una tarea: sale en `sin-cerrar=<id>:<motivo>` y las demas se cierran (P3a).
- k commits en la rama de estado en vez de uno: solo una vez por lote, iguales a los de `finish`.
- `filas_del_lote` pasa a poder fallar, como `tc2 metricas`.

## Plan de pruebas

**Criterio 1**:
- `terminadas_con_hallazgos_por_tarea` (unitario): `[1,2,3,0]` da `1/2/3` y `None` da `-`; sin la linea en «No disponible».
- Ampliacion de `pr_final_lleva_informe` (integracion).

**Criterio 2**:
- `terminadas_con_estimado_real_y_error_medio`: relativos 0,25, 0,5 y la reconciliada 1,0 dan una media de 0,58 en «3 de 4»; un `agente` de 9,0 no cuenta y una tarea con solo `motivo` no entra en n.
  - Mutantes: estimado y real cambiados, `agente` por `total`, mediana por media, excluir la reconciliada, contar la de `motivo`.
- `error_medio_sin_duracion_es_no_disponible`: mata `unwrap_or(0.0)`.

**Criterio 3**:
- `fin_cierra_las_integradas_con_duracion` (integracion), en cuatro pasos:
  1. sin merge, `esperando` y las tareas sin tocar;
  2. tras el merge de `lote/noche` en `develop`, `cerradas=TASK-001,TASK-002`;
  3. cada `tarea.md` queda `terminada`, con la fila `finish` y `## Duracion` igual a `duracion::escribir(error_de_tarea(..))`, sin `sin-log`;
  4. repetir da `sin-cambios`, sin ningun commit nuevo.
- `fin_con_una_rechazada_cierra_las_demas`: `cerradas=TASK-001 sin-cerrar=TASK-002:resultado-sin-rellenar`.

Tests que se adaptan: `secciones_y_cifras` y `reconciliada_y_no_disponible`.

## Lo que necesita decision de una persona

- P1. Donde se cierran las tareas del lote: (a) en el paso `fin` de `tc2 lote`, con la `Terminar` de `finish` (recomendada); (b) que `finish` admita `lote/*`; (c) sacar el criterio 3 a otra tarea.
- P2. Guardas de `Terminar` en el lote: (a) las mismas que en `finish` (recomendada); (b) un constructor sin guardas.
- P3. Granularidad: (a) una transaccion por tarea (recomendada); (b) una operacion compuesta.
- P4. PR final sin cifras de duracion: (a) aceptarlo (recomendada); (b) imprimir el informe detras de la linea `fin`.
- P5. Error medio del lote: (a) todas las integradas con `## Duracion`, reconciliadas incluidas (recomendada); (b) solo «Terminadas».
- P6. Columna Hallazgos: (a) `C/I/M` (recomendada); (b) «sin corregir», que hoy no tiene dato.
- P7. Troceo: (a) no trocear (recomendada); (b) c1 con los criterios 1 y 2 (unos 50 min) y c2 con el 3 (unos 70 min).

## Motivo para no trocear mas

Ya es una parte del troceo que aprobo Carlos el 2026-12-09. Pasa de los 75 min del padre por el paso de cierre, que el padre daba por existente y no existe. Partirla en c1 y c2 cuesta otro ciclo completo (unos 30 min) para ahorrar unos 15 min de PR, y la costura es una sola: la `Fila` del lote, el informe y el cierre que la rellena. La memoria del proyecto pide ciclos cortos.

Decision de Carlos (2026-12-09): P1a (cierre en la etapa fin con la Terminar de finish), P7a (no trocear) y las recomendadas en P2 a P6.
