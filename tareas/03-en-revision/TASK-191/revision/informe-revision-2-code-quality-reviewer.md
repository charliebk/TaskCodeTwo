# Informe de revision — TASK-191 (ronda 2)

- Commit revisado: ee77ebc5776563e452bd4d48d819e88f5c3226cc
- Revisor: code-quality-reviewer (agente independiente, verificacion acotada de la ronda 2)
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | abierto (board corregido; espejo no) | crates/tc2/src/espejo.rs:83-86 (texto en crates/tc2/src/i18n/catalogo/tablero.rs:33) | implementacion |
| MEN-1 | MENOR | aceptado | crates/tc2/tests/init.rs:62-76 | implementacion |
| MEN-2 | MENOR | aceptado | docs/referencia.md (sin mencion de TC2_API_HOSTS) | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

### IMP-1 — `board` corregido, `espejo` sigue dando el consejo equivocado

- Donde: crates/tc2/src/espejo.rs:83-86 (la rama `Consulta::NoConfigurada | Consulta::ApiOtroHost` de la ronda 2 manda ambos casos a `ESPEJO_SIN_PLATAFORMA`).
- Que pasa: con `origin` en un host propio y `plataforma.api` en otro host, sin `TC2_API_HOSTS`, `espejo` responde `motivo=plataforma` con el texto "espejo necesita la plataforma de origin: configura la clave plataforma". La clave ya esta configurada (es justo lo que se rechaza) y el consejo manda a tocarla en vez de declarar el host en la maquina. La correccion de `board` no llega a `espejo`: el diff de la ronda 2 agrupa `ApiOtroHost` con `NoConfigurada` a proposito en esa rama.
- Reproduccion: NO EJECUTADA. La orden acotada de esta ronda solo permitia `cargo test -p tc2 --locked --test tablero`, que no cubre `espejo`. Verificado por lectura: `espejo.rs:83` mapea `ApiOtroHost` a `Informe::nuevo(NOMBRE, Resultado::Rechazada).con("motivo", "plataforma").diagnostico(&txt::ESPEJO_SIN_PLATAFORMA)`, y `catalogo/tablero.rs:32-35` dice "configura la clave plataforma". Caso a ejecutar en una ronda posterior: `tc2 espejo` en un repo con `origin` en host propio y `plataforma.api` de `origin/develop` en otro host, sin `TC2_API_HOSTS`. Resultado esperado: el aviso debe nombrar `TC2_API_HOSTS` y no pedir tocar la clave `plataforma`.
- Impacto: quien ejecute `espejo` cambia la clave del repo, que no es el arreglo; la unica via valida (declarar el host en la lista local) no aparece en el mensaje.
- Sugerencia: que `ApiOtroHost` tenga su propio diagnostico en espejo (p. ej. `ESPEJO_API_OTRO_HOST`, con el mismo sentido que `API_OTRO_HOST` y nombrando `TC2_API_HOSTS`), o reusar el diagnostico del rechazo de `detectar` en vez de sustituirlo. Mismo criterio para `metricas` si tambien pasa por esa rama (no verificado).

### MEN-1 — Los tests de `init` ya no ejercitan el rechazo (aceptado en ronda 1)

Sin cambios en esta ronda. Motivo de aceptacion: el rechazo esta cubierto en `identidad` (SEG-11) y `tablero`.

### MEN-2 — Documentacion para la persona (aceptado en ronda 1)

Sin cambios en esta ronda. `TC2_API_HOSTS` solo aparece en las adendas de los ADR y en el mensaje de error.

## Verificacion de IMP-1 (board)

- Clon de pruebas en el commit `2e009756` (el codigo de `src` y `tests` es identico al de `ee77ebc5`; los commits posteriores solo tocan `tareas/`).
- Comando: `cargo test -p tc2 --locked --test tablero` (CARGO_TARGET_DIR dentro del clon): `11 passed`, 30.47 s. Resultado real, no citado de la ronda anterior.
- `board_con_la_plataforma_de_produccion` (crates/tc2/tests/tablero.rs:405-478) pasa. Afirma: exit 0; `"plataforma":"api-otro-host"` en stdout JSON; `TC2_API_HOSTS` en stderr; el mock no recibe ninguna peticion. Despues, con `TC2_API_HOSTS=127.0.0.1`, la plataforma vuelve a `ok`.
- Texto `AVISO_PLATAFORMA_API_OTRO_HOST` (catalogo/tablero.rs:53-54): es cierto (la API no esta en el host de origin; los tokens irian a otro servidor) y dice que hacer (declarar el host en la maquina con `TC2_API_HOSTS`). Dos limites: (a) el test comprueba solo la subcadena `TC2_API_HOSTS` del stderr, no el aviso completo; (b) el aviso no indica el formato (`host` o `host:puerto`), que si aparece en el diagnostico `API_OTRO_HOST` de `plataforma.rs:280`. Es una mejora, no un fallo: no se abre hallazgo.
- Camino de `doctor`: `conectar_produccion` devuelve `ApiOtroHost` (identidad.rs:567-583), y `doctor/plataforma.rs` lo consume por `Consulta::de_fallo`, que no genera `ApiOtroHost`. No verificado: no entra en la orden acotada ni en el test.

## Lo comprobado sin hallazgo

- `consulta_de_deteccion` (identidad.rs:577-585) distingue `API_OTRO_HOST` por la clave del diagnostico; el resto sigue en `NoConfigurada`. Los demas motivos de `detectar` no cambian.
- `identidad.rs:567`: el `map_err` de `adaptador` sigue siendo `NoConfigurada`; no es el caso de N2.
- Ningun otro sitio de `src` hace `match` sobre `Consulta` sin el nuevo variante (`grep` de `Consulta::` en `src`): `espejo.rs` es el unico que lo agrupa.

## Ejecucion

- Clon de pruebas en `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-191-r2-cal` (borrado al terminar).
- Corrido: `cargo test -p tc2 --locked --test tablero` (11 passed).
- No corrido (fuera de la orden acotada): suite completa, `espejo`, `metricas`, `doctor`, mutaciones.

## Regla 4D

- Duplicacion: cumple (la rama de `espejo` agrupa dos motivos con un mismo mensaje; no es duplicacion de decision, es el fallo de IMP-1).
- Desviacion: cumple (el diff de la ronda 2 es la correccion de IMP-1).
- Diluvio: cumple.
- Disfraz: cumple en los tests; el fallo de `espejo` es de mensaje, cubierto por IMP-1.

## Lecturas fuera del contexto permitido

- crates/tc2/src/plataforma/deteccion.rs (lineas 90-121, y `VARIABLE_HOSTS`): para confirmar la rama `(None, Some)` que produce `API_OTRO_HOST`.
- crates/tc2/src/i18n/catalogo/plataforma.rs (lineas 279-282): texto de `API_OTRO_HOST` para comparar con el aviso de `board`.
- crates/tc2/src/doctor/plataforma.rs (lineas 255-275): camino de `doctor`, para saber si consume `ApiOtroHost`.
- crates/tc2/src/init/inventario.rs (lineas 800-812): `motivo_de_deteccion`, para confirmar que `init` deriva el motivo de la clave del mensaje.
- crates/tc2/src/identidad.rs (lineas 518-530): `Consulta::de_fallo`, para confirmar que no genera `ApiOtroHost`.
- crates/tc2/tests/tablero.rs (lineas 360-380): tabla de mapeo `Consulta` a `plataforma`, para confirmar que cubre `api-otro-host`.
