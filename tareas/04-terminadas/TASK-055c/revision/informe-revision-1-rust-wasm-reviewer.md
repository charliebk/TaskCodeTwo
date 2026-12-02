# Informe de revision — TASK-055c (ronda 1)

- Commit revisado: 1b488fc5788a0f10fa10936503c81bebf40401cf
- Revisor: rust-wasm-reviewer (agente independiente, sobre clon propio en 947d57fb)
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | aceptado | crates/tc2/src/revision/guardar.rs:369 | plan |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

### MEN-1 — un JSON ilegible de la ronda mas alta hace caer a una ronda anterior (no es "fallar en cerrado")

`informes_de_ultima_ronda` descarta con `.ok()?` los JSON que no deserializan y calcula la ronda mas alta
solo entre los legibles. Si el JSON de la ronda 2 es ilegible (p. ej. `deny_unknown_fields` ante un JSON
de version futura, o corrupcion) y el de la ronda 1 esta completo, `finish` pasa con el informe de la
ronda 1. El plan (Riesgos aceptados) dice que ese caso "falla en cerrado y relanzar `review` lo
reescribe": solo es cierto si no queda ningun otro JSON legible. Es un hueco estrecho (requiere un JSON
corrupto o de otra version en la rama de estado, y la puerta `revision-ia` del head sigue en `finish`),
por eso MENOR. Arreglo posible: contar el JSON ilegible como ronda maxima (rechazar) o corregir el texto
del plan/documentacion para decir que se ignora. No reproducido con test; razonado sobre el codigo.

### Lo comprobado y sin hallazgo (reproducido en el clon)

Tests ejecutados (en verde): `cargo test -p tc2 --lib -- ciclo:: revision::` (33), `--test terminar` (8),
`--test revision` (7).

Mutantes aplicados solo en el clon (todos MATADOS por algun test):
- `.max()` por `.min()` en `informes_de_ultima_ronda`: caen `terminar_exige_regla_4d` y `ultima_ronda_por_ronda_no_por_nombre`.
- `*r == alta` por `*r <= alta` (exigir todas las rondas): caen los mismos dos.
- `all(regla_4d_completa)` por `any(...)` en `Terminar::aplicar`: cae `terminar_exige_regla_4d` (caso empate).
- `informes.is_empty()` por `false`: cae `terminar_exige_regla_4d` (`regla-4d-sin-informe`).
- `.md` ausente que pasa a contar como valido (en vez de `""`): cae `ultima_ronda_por_ronda_no_por_nombre`.
- Sin `arreglo` en `terminar/mod.rs`: cae `finish_sin_informe_rechaza_sin_merge`.
- Prefijo del filtro roto (`trim_end_matches('/')`): caen tres unitarios.

Preguntas de la peticion:
- Ronda mas alta y empatados: elige el maximo por el campo `ronda` del JSON (no por el nombre) y exige todos los empatados. Confirmado por los mutantes M1, M2 y M3.
- Cruce de tareas (TASK-0010 frente a TASK-001): no se cuela. El prefijo incluye `TASK-001/revision/revision-ia-`, y `/` corta la coincidencia. Verificado con un test temporal en el clon (descartado, no queda en el repo): cada id solo ve su propio informe.
- `.md` ausente: cuenta como `""`, `regla_4d_completa("")` es falso y da `regla-4d-sin-seccion` (en cerrado). `.md` huerfano sin JSON: se ignora.
- Tarea ya `terminada`: devuelve `Ok(vec![])` antes de leer informes (`operacion.rs:266`); el unitario de la linea 619 lo cubre con un estado sin informes. `resultado-sin-rellenar` se evalua antes y no cambia.
- Con una sola ronda sin informe guardado: `regla-4d-sin-informe` con `arreglo=tc2 review TASK-001`, como se decidio.

## Regla 4D

- Duplicacion: cumple (las rutas salen de una sola `fn ruta`; los candidatos del informe son homonimos sin relacion real)
- Desviacion: MEN-1 (el texto del plan sobre JSON ilegible no coincide con el comportamiento; el resto sigue el plan)
- Diluvio: cumple
- Disfraz: cumple (los tests matan los mutantes aplicados)

## Lecturas fuera del contexto permitido

- `crates/tc2/src/hallazgos/mod.rs` (`regla_4d_completa`) y `crates/tc2/src/estado/lectura.rs` (`leer_varios`): para razonar si un `.md` vacio falla en cerrado y si el orden de lecturas se conserva.

Veredicto propuesto: aprobada-con-correcciones (solo MEN-1, MENOR; sin CRITICO ni IMPORTANTE)

## Decision sobre MEN-1

Aceptado: un JSON ilegible en la ronda mas alta hace caer a la anterior si esta completa; hueco estrecho, la puerta revision-ia del head sigue en finish y relanzar tc2 review reescribe el informe. Endurecerlo (contar los ilegibles para la ronda) queda como mejora aparte.
