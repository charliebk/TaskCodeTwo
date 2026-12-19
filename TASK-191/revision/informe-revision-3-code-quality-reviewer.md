# Informe de revision — TASK-191 (ronda 3)

- Commit revisado: 040ed26a039cd7a88bf8b4b4aba4e6b005b64ebb
- Revisor: code-quality-reviewer (agente independiente, verificacion acotada de la ronda 3)
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/espejo.rs:82-91 (texto en crates/tc2/src/i18n/catalogo/tablero.rs:36-39) | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Ningun hallazgo nuevo CRITICO ni introducido por la correccion. Las notas de abajo no son hallazgos.

### IMP-1 — `espejo` con la API en otro host (corregido en 71279744)

- Verificado: `espejo` con `Consulta::ApiOtroHost` sale `espejo rechazada causa=api-otro-host motivo=plataforma` y el diagnostico es `ESPEJO_API_OTRO_HOST`, distinto de `ESPEJO_SIN_PLATAFORMA` (ya no agrupa las dos ramas).
- El texto nombra `TC2_API_HOSTS` y es cierto: la API no esta en el host de origin, los tokens irian a otro servidor, y la declaracion en la lista local (`host` o `host:puerto`, que `plataforma/deteccion.rs` acepta comparando `autoridad`) es la via valida.
- El test `espejo_con_la_api_en_otro_host_nombra_tc2_api_hosts` (crates/tc2/tests/tablero.rs) comprueba la linea JSON exacta, que stderr contenga `TC2_API_HOSTS` y que no contenga `configura la clave`. Pasa.
- `consulta_de_deteccion` (identidad.rs:575-585) compara la clave exacta `plataforma::API_OTRO_HOST.clave`; el resto de motivos sigue en `NoConfigurada`.
- Reproduccion ejecutada: `cargo test -p tc2 --locked --test tablero` en el clon `task-191-r3-cal` (commit `3147ec4a`; desde `040ed26a` solo cambian ficheros de `tareas/`, verificado con `git diff --stat 040ed26a 3147ec4a -- crates`): `12 passed` (36.74 s). Son 11 de la ronda 2 mas el test nuevo.

### Otros consumidores de `Consulta` (grep `Consulta::` en crates/tc2/src)

- `doctor/plataforma.rs:248-251` llama a `consulta.nombre()` y pasa `api-otro-host` a `sin_plataforma(n)`, que solo pone `motivo` en los hallazgos `no-comprobado`. No hay texto de consejo que se equivoque: `doctor` no decia nada de `no-configurada` tampoco. Sin consejo equivocado; no es hallazgo.
- `doctor/plataforma.rs:266-297` usa `Consulta::de_fallo`, que no genera `ApiOtroHost`: el camino de `doctor` nunca llega a `api-otro-host` por esa via. Sin consecuencia.
- `metricas/mod.rs:486-490` descarta el `Err` (`Err(_)`): deja `—` sin texto. Sin consejo equivocado.
- `tablero.rs:701` y `lib.rs:849/870` (`board`, `status`, `espejo`, `doctor`) usan `conectar_produccion`; `board` ya tiene su aviso propio (`AVISO_PLATAFORMA_API_OTRO_HOST`, con `host:puerto` tambien desde 71279744).
- No hay ningun otro `match` sobre `Consulta` que agrupe `ApiOtroHost` con `NoConfigurada`.

## Notas (no son hallazgos, no abren ronda)

- NOTA-1 (MENOR, para la Regla 4D, no bloquea): `ESPEJO_API_OTRO_HOST` y `AVISO_PLATAFORMA_API_OTRO_HOST` (catalogo/tablero.rs) dicen casi lo mismo en es/en, con textos distintos. Son mensajes de dos comandos distintos, asi que no hay decision duplicada; si se quiere, se podria unificar el sentido en un solo texto con dos variantes. Se acepta.
- NOTA-2 (MENOR, preexistente, fuera de este diff): `doctor` marca `motivo=api-otro-host` sin texto de consejo; lo mismo que ya pasaba con `no-configurada`. No es el consejo equivocado de IMP-1.

## Regla 4D

- Duplicacion: cumple (NOTA-1 es un parecido de texto entre dos comandos, no una decision repetida; no abre hallazgo).
- Desviacion: cumple (el diff de la ronda 3 solo cambia lo que IMP-1 pedia).
- Diluvio: cumple (un test nuevo, con el caso que falla con el texto anterior: el `!contains("configura la clave")` discrimina la rama antigua).
- Disfraz: cumple (el test de `espejo` afirma el codigo JSON y el texto, no solo que no haya panico).

Candidatos 4D de la peticion: ninguno que haya que mutar; el test nuevo se comprueba por su propia salida, no con mutante.

## Lecturas fuera del contexto permitido

- crates/tc2/src/identidad.rs lineas 505-535 (`Consulta::nombre` y `Consulta::de_fallo`): fichero permitido, region fuera del diff, para confirmar que `de_fallo` no genera `ApiOtroHost`.
- crates/tc2/src/doctor/plataforma.rs lineas 245-300: para confirmar que `doctor` solo pasa el nombre y no da consejo por motivo (es el consumidor que pedia la verificacion de `Consulta`).
- crates/tc2/src/tablero.rs lineas 835-860 (mapeo de `plataforma=` a aviso de `board`): para confirmar que `api-otro-host` ya tiene su aviso.
- crates/tc2/src/plataforma/deteccion.rs lineas 95-115 (`API_OTRO_HOST` y la lista `permitidos`): para confirmar que `host:puerto` se acepta, que es lo que dice el texto.
- crates/tc2/src/i18n/catalogo/plataforma.rs lineas 276-284 (texto de `API_OTRO_HOST`): para comparar con el de `espejo`.
- crates/tc2/src/metricas/mod.rs lineas 480-510 y crates/tc2/src/lib.rs lineas 843-880: consumidores de `conectar_produccion`, para la busqueda de consejos equivocados.

## Ejecucion

- Clon de pruebas: `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-191-r3-cal`, CARGO_TARGET_DIR dentro del clon. Borrado al terminar.
- Corrido: `cargo test -p tc2 --locked --test tablero` (12 passed).
- No corrido (fuera de la orden acotada): suite completa, `espejo` por CLI, mutaciones.
