# Informe de revision — TASK-170b (ronda 2)

- Commit revisado: 420551e4c976c03f5a75033212d5a9b2047699bf
- Revisor: code-quality-reviewer (agente independiente; verificacion acotada al diff `f3cb0d2c..420551e4` y `58c143f2..1a289d49`; el codigo de `crates/` y `docs/` es identico en `420551e4` y `1a289d49`. Ejecutado en una copia exportada con `git archive 1a289d49` en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-170b-r2-revisor2`, sin tocar el repo)
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-2 | MENOR | corregido | crates/tc2/src/tarea/cuerpo.rs:482 | implementacion |
| MEN-R2-1 | MENOR | aceptado | crates/tc2/src/tarea/cuerpo.rs:476 | implementacion |
| MEN-R2-2 | MENOR | aceptado | docs/adr/F1-9-formato-de-tarea-plan-y-especificacion.md:595 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Debajo, la reproduccion de cada hallazgo, o "sin hallazgos" explicito.

### MEN-2 (ronda 1) — corregido, verificado

N con signo o decimal, o pegado a una letra, ya no se acepta. En la copia, con `leer_linea_4d`:

- `- 4D — e3a242bb: usos buscados, -3 tests mutados` → rechazada (`Err`).
- `- 4D — e3a242bb: usos buscados, 1.5 tests mutados` → rechazada.
- `- 4D — e3a242bb: usos buscados, x5 tests mutados` → rechazada.
- `- 4D — e3a242bb: usos, +3 tests mutados` → rechazada.
- `- 4D — e3a242bb: usos, 12a tests mutados` → rechazada.
- `- 4D ronda -2 — e3a242bb: usos, 1 test mutado` → rechazada.

El test `autorrevision_4d_lee_las_formas_reales` (`crates/tc2/src/tarea/cuerpo.rs`) pasa y cubre las cuatro formas de su lista `mala`. La adenda de F1-9 describe las formas que acepta el codigo: plural y singular, `menores`, y N entero sin signo suelto. Coincide con el codigo, salvo el matiz de MEN-R2-2.

### MEN-R2-1 (nuevo, introducido por la correccion) — MENOR, abierto

`let fin` toma la menor posicion de `" tests mutados"` y de `" test mutado"` (cuerpo.rs:476). Si antes de la N aparece en la prosa la forma singular, el parser corta ahi, deja la N fuera del tramo y rechaza una linea valida. El codigo anterior (58c143f2) solo buscaba el plural, y por lectura (no ejecutado) la aceptaba.

Reproduccion en la copia:

- `- 4D — e3a242bb: usos (el test mutado de X), 3 tests mutados` → `None` (rechazada). Deberia dar N=3.

Es un fallo cerrado: la review rechaza la linea, no deja pasar nada falso. No afecta a las lineas reales del repo. Caso de borde, por eso MENOR. Correccion sugerida, no aplicada: tomar para cada forma la ocurrencia que va precedida de una N valida (por ejemplo, la ultima aparicion de `, N tests mutados`), en lugar de la primera de las dos palabras.

### MEN-R2-2 (nuevo, documentacion) — MENOR, abierto

La adenda dice que N va "detrás de un espacio". El codigo acepta tambien N pegado a los dos puntos (su comentario dice "(o al inicio)"). Reproducido en la copia:

- `- 4D — e3a242bb:5 tests mutados` → `Some(5)`.

Al reves, `(5 tests mutados)` ahora se rechaza, y antes se aceptaba. Ninguna linea real del repo tiene esa forma y la adenda la excluye al decir "suelto", pero la adenda deberia decir cual de los dos casos es el valido, o el codigo deberia cerrar el otro.

### Verificacion ejecutada

- Suite completa del workspace sobre `1a289d49` (copia exportada): `cargo test --workspace --no-fail-fast`. 56 binarios, 1169 tests en verde, 0 fallos, 13 ignorados. Incluye los 13 tests de `tarea::cuerpo`, con `autorrevision_4d_lee_las_formas_reales` en verde.
- Fallo intermitente sin reproducir: la primera pasada `cargo test --workspace` (sin `--no-fail-fast`) se detuvo en `tests/auto.rs` con "test failed", y el log no guardo el detalle. Ejecutado solo, `auto` da 5 passed, 0 failed, y en la pasada completa con `--no-fail-fast` no hubo ningun fallo. No he podido determinar la causa del fallo puntual. El diff de la ronda solo toca `cuerpo.rs`, que no lo ejercita.
- Sondeo con las 238 lineas `- 4D` del repo (`tareas/` y `docs/`): 90 se aceptan. Las rechazadas son lineas envueltas (la primera fisica no lleva N) o formas que ya se rechazaban antes ("mutantes vistos en rojo", "tests mutados por el corrector"). Ninguna se rechaza por la regla nueva.

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple (MEN-R2-2 es de documentacion, no de alcance)
- Diluvio: cumple
- Disfraz: cumple (el test de formas reales compara tuplas exactas, no un `assert.ok` que pasaria con la funcion rota)

## Lecturas fuera del contexto permitido

- Lineas `- 4D` de `tareas/*/tarea.md` y `docs/` (`git grep` sobre `1a289d49`), para comprobar que el endurecimiento no rechaza lineas reales.
- `.taskcode/config.yml`, para saber el comando de verificacion del proyecto (`cargo xtask verificar --perfil rapida`); la suite se ejecuto con `cargo test --workspace`, no con el xtask.
- `Cargo.toml` del workspace, para ubicar los binarios de test.

Veredicto propuesto: aprobada. No hay CRITICO ni IMPORTANTE. MEN-2 queda corregido y verificado. MEN-R2-1 y MEN-R2-2 son MENORES: el primero falla en cerrado y solo en un caso de borde, y el segundo es de wording de la adenda. Ninguno bloquea, y el ciclo corto admite MENOR salvo trivial. MEN-1 y MEN-3 de la ronda 1 siguen aceptados.

## Decisiones (orquestador)

- MENOR nuevos aceptados (ciclo corto): una linea con «test mutado» en la prosa antes de la N falla cerrado (ninguna de las 215 lineas reales); buscar primero el plural queda como mejora aparte.
