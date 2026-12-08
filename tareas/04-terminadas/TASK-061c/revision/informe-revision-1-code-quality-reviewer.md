# Informe de revision — TASK-061c (ronda 1)

- Commit revisado: 8ebdcd4ead8eee123fd6034423aa267236046026
- Revisor: code-quality-reviewer (agente independiente, general-purpose sonnet)
- Veredicto: aprobada con correcciones

Pase generico (clon en 42913e84, la peticion de revision encima). Veredicto propuesto por el revisor: aprobada-con-correcciones.

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | corregido | crates/tc2/src/espejo.rs:33-40 y 59-62 (sin test en crates/tc2/tests/tablero.rs) | implementacion |
| MEN-2 | MENOR | corregido | crates/tc2/src/espejo.rs:46-69 (`escribir`) | implementacion |
| MEN-3 | MENOR | corregido | crates/tc2/src/lib.rs:799-803 (`orden_tablero`) | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Sin CRITICO ni IMPORTANTE.

### MEN-1: tres ramas de la orden sin ningun test
No reproduce un fallo: falta red de regresion. La unica llamada a `espejo::orden` en tests es `espejo_idioma` (`tests/tablero.rs:737`), con `args = &[]`, plataforma conectada y sin mirar el stderr de frescura. Sin cubrir: argumentos de mas (`espejo uso motivo=argumentos`); `Consulta::NoConfigurada` (`espejo rechazada motivo=plataforma` con `ESPEJO_SIN_PLATAFORMA`, unico camino con ese motivo); el aviso de frescura en stderr. Un cambio que borre esas ramas (p. ej. `Ok((i, None))` al final de `escribir`) deja la suite en verde (deducido por lectura; esos mutantes no se ejecutaron por tiempo). Correccion: un test con `args = ["x"]` y otro con `conectar` devolviendo `Err(Consulta::NoConfigurada)`.

### MEN-2: el aviso de frescura se pierde cuando la orden falla
En `escribir`, el aviso solo sale en `Ok((i, l.frescura.aviso(l.ahora)))`; los rechazos por `?` (sin persona, sin plataforma, PR ilegibles) devuelven `(i, None)` aunque la lectura venga de un estado viejo. Aceptable porque el fallo ya detiene la escritura; queda como mejora.

### MEN-3: el despacho de `espejo` usa `_ =>` como comodin hacia `board`
En `orden_tablero`, `match` con `STATUS`, `espejo::NOMBRE` y `_ => orden_board`. Si se anade otro nombre al brazo de `run` y se olvida aqui, cae en silencio en `board`. Ningun test pasa por `tc2::run("espejo")` ni por el binario: el cableado de `lib.rs` no tiene cobertura. Mas seguro: brazo explicito `tablero::BOARD`, o un test de `run` con `espejo`.

## Reproduccion empirica

Clon temporal en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-061c-r1-cq` con `target` propio, borrado al terminar (comprobado con `Test-Path`: False; sin commits sin subir).

- `cargo test -p tc2 --test tablero --test plataforma --test plataforma_gitlab`: 10 + 14 + 13 passed, 0 fallos.
- `cargo test -p tc2 --lib cuerpo_espejo`: 1 passed.
- Mutantes: quitar `.con("commit", ...)` de `espejo.rs`, MATADO. M1 a M4 (conservar `sincronizado`, conservar `inactivas`, valla fija, quitar la comprobacion de persona): el clasificador del script era laxo (confundia `error: test failed` con fallo de compilacion); probablemente matados, NO VERIFICADO. M6 a M12 no ejecutados (maquina cargada, ~10 min por mutante); por lectura, c2a, c2b y c1a cubren PR fallidos, idioma y cruce de PR; argumentos, `motivo=plataforma` y frescura no los toca ningun test (MEN-1).
- Lectura: `c1a`, `c1b`, `c2a` y `c2b` aseveran comportamiento (bytes del `POST`/`PATCH`, ramas de estado antes y despues, IDs de `board --json`); el unitario cubre la valla de cuatro comillas. D2 (falla cerrado sin PR) y la negativa sin persona sin llamadas, comprobados por los tests; sin secretos; la ADR describe lo que hace el codigo.

## Regla 4D

- Duplicacion: cumple. Las pistas del generador son falsos positivos (`orden`, `escribir`); `sin_persona` de `espejo.rs` es propia de la orden, distinta de `plan::sin_persona` y `verificacion::ejecutar::uso`. `persona_en`, `issue` e `issues_en` movidos a `tests/comun/adaptadores.rs`, sin copias.
- Desviacion: cumple; diff limitado a lo del plan.
- Diluvio: cumple.
- Disfraz: cumple; MEN-1 es falta de cobertura, no disfraz.

## Lecturas fuera del contexto permitido

Ninguna: el diff, el enunciado, el plan y la plantilla del informe.
