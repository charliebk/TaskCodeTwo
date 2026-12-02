# Informe de revision — TASK-170a (ronda 1)

- Commit revisado: 7ffac94c809e847397a9aaf70dc7e3f65cf4f26a
- Revisor: rust-wasm-reviewer (agente independiente, sonnet)
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | aceptado | crates/tc2/src/tarea/cuerpo.rs:195 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Debajo, la reproduccion de cada hallazgo, o "sin hallazgos" explicito.

### MEN-1 — `seccion_rellena` da por rellena una seccion con el hueco de taskctl o solo una subcabecera

Reproduccion (test temporal en el clon sobre `reutilizacion_rellena`, descartado despues):
- `## Reutilizacion (Regla 4D)` seguida solo de la linea de plantilla de taskctl 0.20 («Lo que ya existe y se usa (helpers, funciones, fixtures, tests), buscado en el repo antes de disenar; ...») devuelve `true` (rellena). Esa linea esta en 10+ planes de `tareas/04-terminadas` (TASK-054a...) y es el hueco que deja `taskctl plan`; el hueco que conoce tc2 (`HUECO_REUTILIZACION`) es otro, asi que un plan de taskctl sin rellenar pasaria `tc2 approve`.
- Una seccion con solo `### Sub` y nada mas tambien da `true`; `faltaReutilizacion` de taskctl (`validacion-tarea.ts:39`) ignora las dos cosas.
- Sigue dando `true` con solo «ninguna»: limite conocido de toda comprobacion de presencia, se acepta.
Impacto bajo: solo afecta a planes redactados con la plantilla de taskctl y publicados con `tc2 plan guardar`; el camino normal de tc2 (esqueleto propio) esta cubierto. Sugerencia: aceptar como MENOR o ignorar tambien la linea de taskctl y las lineas `###` vacias.

### Comprobado sin hallazgo
- Suite: `cargo test -p tc2 --lib -- plan:: tarea:: auto::` 69 ok; `cargo test -p tc2 --test aprobar` 11 ok (129 s, el de hito de diez es lento por E2E con remoto bare, sin «Acceso denegado»). Suite completa no pasada (recorte aprobado); no veo nada fuera de lo afectado que use `approve` (`tests/auto.rs`, `lote.rs`, `plan.rs`, `revision.rs` no aprueban).
- Mutantes en el clon, todos matados: quitar la comprobacion en `aprobable` (rojo `approve_exige_la_reutilizacion_4d`); quitar el `replacen` de `es_esqueleto` (rojo `esqueleto_viejo_y_nuevo`); quitar el chequeo del hueco o del `trim` en `seccion_rellena` (rojo en el test nuevo y en `resultado_relleno_*`, asi que la generalizacion conserva el comportamiento de `resultado_relleno`); cambiar el titulo de `REUTILIZACION` (rojo en 4 tests).
- Planes ya aprobados no se bloquean: `aprobable` devuelve `Ok(None)` con `plan_aprobado` antes de llegar a la comprobacion. Los 68 planes del repo en 00..03 que existen traen `## Reutilizacion (Regla 4D)` con ese titulo exacto; ningun plan abierto sin ella.
- CRLF: `titulo()` hace `trim_end` y la sonda con `
` da rellena; el test de TASK-004 lo cubre. Titulo con tilde («Reutilización») o en mayusculas no se reconoce (rechazo): coincide con taskctl, que exige el titulo exacto, y el mensaje cita el titulo correcto; se acepta.
- `es_esqueleto` con la plantilla vieja: solo es esqueleto si el plan es identico byte a byte al nuevo sin la seccion (`replacen(.., 1)` de la seccion exacta); un plan real redactado no puede coincidir. Un plan que rellena la seccion pero deja el resto del esqueleto (p. ej. `Duracion estimada: N min`) no es esqueleto: comportamiento ya existente, fuera de alcance.

## Regla 4D

- Duplicacion: cumple (`seccion_rellena` generaliza `resultado_relleno` sin copiarlo; `plan_ok` del test no duplica `dato::plano`, es un fixture distinto). Solo la logica paralela de taskctl, fuera del repo, difiere: MEN-1
- Desviacion: cumple (titulo ya usado en 68 planes; sin tocar 170b/170c)
- Diluvio: cumple (diff acotado, 137 lineas en aprobar.rs casi todo tests)
- Disfraz: MEN-1 (hueco de taskctl cuenta como contenido); los tests nuevos si fallan al mutar

## Lecturas fuera del contexto permitido

ninguna

Veredicto propuesto: aprobada-con-correcciones (solo MEN-1, aceptable sin corregir).

## Decisiones (orquestador)

- MEN-1: aceptado: la linea-hueco de la plantilla de taskctl 0.20 o una subcabecera sola cuentan como rellena; solo afecta a planes de taskctl publicados con tc2 plan guardar. Mejora aparte.
