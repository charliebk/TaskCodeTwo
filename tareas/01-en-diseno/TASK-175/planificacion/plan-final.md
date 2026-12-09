# Plan — TASK-175: orden que escriba la Autorrevision en la rama de estado

(Esta tarea no lanza brainstorm: su complejidad resuelve cero roles.
El plan se redacta directamente a partir del enunciado.)

## Enfoque propuesto

Duracion estimada: 50 min (de la rama abierta al cierre con merge; senales: 1 fichero de codigo nuevo, `ciclo/autorrevision.rs`, y 5 tocados, `ciclo/mod.rs`, `lib.rs`, `tarea/cuerpo.rs`, el catalogo y un test de integracion; 2 criterios; una capa, la rama de estado)

Una orden nueva con la forma de `tc2 resultado` (TASK-184):
`tc2 autorrevision [--json] TASK-NNN <linea...>`. Los argumentos tras el id
se unen con un espacio y forman la linea (`- 4D — <sha>: ... N tests mutados`,
`- 4D ronda K — ...` o `- 4D menores — ...`).

- Operacion `ciclo::autorrevision::AnotarAutorrevision` (base `Lanzada`):
  tarea de quien la lanza (`Lanzada::tarea`), estado `en-curso` o
  `en-revision` (si no, `por_estado`); la linea tiene que leerse con la misma
  regla que exige `review` (`leer_linea_4d`): si no, `rechazada
  motivo=linea-4d-invalida`. La anade al final de `## Autorrevision`
  (crea la seccion antes de `## Transiciones` si no esta); si esa misma linea
  ya esta, `sin-cambios`. No es una fase: sin fila de transicion. Exige red,
  como `resultado`.
- Orden: `orden_autorrevision(args, e)` en `ciclo/mod.rs`, con uso
  `sin-id`, `id-invalido` y `sin-linea`; `fetch`, quien la lanza y la
  transaccion con el roadmap, igual que `paso_resultado`.
- La skill `auto` (implementador) nombra `tc2 autorrevision` donde pide
  anotar la linea; la referencia se regenera.

## Reutilizacion (Regla 4D)

- Se reutiliza: `Lanzada` y `Lanzada::tarea`, `AnotacionConDueno`,
  `por_estado`, `Cuerpo::seccion` y `Cuerpo::poner_seccion`,
  `transaccion_con_roadmap`/`con_dueno`, `de_una_tarea` en `lib.rs`, y la
  regla de la linea 4D de `tarea/cuerpo.rs` (`es_linea_4d` y `leer_linea_4d`):
  se expone una funcion `pub(crate) fn linea_4d(l) -> Option<Autorrevision4d>`
  que las une, para no copiar el parser.
- Se crea nuevo `ciclo/autorrevision.rs`: la semantica no es la de
  `resultado` (anade una linea y valida su forma, en otros estados), asi que
  no se fuerza una operacion comun.

## Riesgos aceptados y que los contiene

- El sha de la linea no se comprueba aqui: lo comprueba `review`
  (`autorrevision-4d-fuera-de-rama`), que es donde importa.
- Una linea con salto (argumento entrecomillado con `\n`) se rechaza como
  `linea-4d-invalida`: una linea por llamada.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):

- C1 (anota la linea en la rama de estado): 2 tests.
  - Unitario en `ciclo/autorrevision.rs`: anade a la seccion existente y la
    crea si falta; otro estado da `estado-no-valido`; linea mal formada,
    `linea-4d-invalida`; la misma linea, sin cambios; de otra persona,
    `de-otra-persona`.
  - Integracion en `tests/terminar.rs` (repos reales, como
    `resultado_publica_y_finish_cierra`): la orden publica la linea en la
    rama de estado del remoto.
- C2 (con esa linea, `review` con la puerta activa no rechaza): 1 test
  unitario en `revision/operacion.rs`: tarea aprobada con 2.0.0 sin linea,
  `Revisar` rechaza `sin-autorrevision-4d`; tras `AnotarAutorrevision`, el
  mismo `Revisar` pasa.
- Ningun test pesado.

## Lo que necesita decision de una persona

Nada abierto: misma forma que `tc2 resultado`, ya aceptada en TASK-184.
