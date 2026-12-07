# Informe de revision — TASK-170b (ronda 1)

- Commit revisado: f3cb0d2c15da377c95af335e1f74f7f14afacfc1
- Revisor: rust-wasm-reviewer (agente independiente, clon propio en pruebas-claude/taskcodetwo/task-170b-rust)
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/tarea/cuerpo.rs:437 | plan |
| MEN-1 | MENOR | corregido | crates/tc2/src/tarea/cuerpo.rs:465 | plan |
| MEN-2 | MENOR | aceptado | crates/tc2/src/revision/operacion.rs:194 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Debajo, la reproduccion de cada hallazgo, o "sin hallazgos" explicito.

Reproduccion (clon en la rama, `CARGO_TARGET_DIR` propio; sin tocar el repo original):

Verificacion: `cargo test -p distribucion` 15 ok; `cargo test -p tc2 --lib -- revision:: tarea:: hallazgos:: ciclo:: git::` 130 ok; `--test revision` 8 ok; `--test hallazgos` 11 ok. Sin «Acceso denegado» ni lentitud anormal. No se paso la suite completa; `ciclo::commit_disponible` (refactor a `git::contiene`) no tiene test unitario que lo ejerza (ver MEN-2).

**IMP-1. «1 test mutado» (singular) se rechaza.** `TESTS_MUTADOS = " tests mutados"` exige el plural. Sonda con un test temporal en el clon sobre lineas reales del repo (`grep '^- 4D' tareas/**/tarea.md`, 143 lineas):
- `- 4D ronda 2 — 32bf36c7: usos buscados (DIRECTORIOS_SECRETO solo en es_secreto), 1 test mutado (raiz nunca, rojo)` -> `Err(<la linea>)`, o sea `sin-autorrevision-4d` en review.
- `- 4D ronda 1 — e4dd026f: ..., 5 tests mutados` y `- 4D — e3a242bb: usos buscados, 5 tests mutados, los 5 en rojo` -> `Ok` (los formatos citados en la peticion estan bien).
- `1 tests mutados` se acepta pero `1 test mutado` no: hay mas de una docena de lineas reales con el singular. Con una tarea aprobada por tc2 >= 2.0.0 y un solo test mutado (caso corriente), la puerta bloquea review con un mensaje que no dice que el singular no vale. El propio plan lo anotaba como C1 «sin enumerar». Arreglo: aceptar `test mutado` y `tests mutados` (p. ej. buscar ` test mutado` y comprobar el sufijo `s?`), con test.

**MEN-1. `- 4D menores — <sha>: ... N tests mutados` falla cerrado.** `leer_linea_4d` solo admite cabecera vacia o ` ronda K`; la linea del ciclo corto `- 4D menores — 0281794: usos buscados, 0 tests mutados (...)` (11 lineas reales) da `Err`. Como `es_linea_4d` la cuenta como linea 4D y manda la ultima, una tarea con la 4D de menores como ultima linea no pasaria un review posterior. Origen plan: la adenda solo enumera dos formas. Decidir si `menores` se admite (recomendable, es la convencion actual) o dejarlo escrito en la adenda.

**MEN-2. Mutantes supervivientes (tests que no los distinguen).** Mutados a mano en el clon (15; 10 muertos):
- `operacion.rs:194`: quitar `.rev()` (la ultima fila `approve`, no la primera) sobrevive; ningun test tiene dos filas `approve` con versiones distintas (p. ej. 0.20.0 y luego 2.0.0).
- `cuerpo.rs:469`: `7..=64` -> `1..=64` sobrevive (ningun test con sha corto de 6 cifras).
- `cuerpo.rs:478`: quitar la comprobacion alfanumerica previa al numero (`x5 tests mutados`) sobrevive.
- `cuerpo.rs:465`: `None if cabecera.is_empty()` -> `None =>` es equivalente hoy; sin efecto.
- `git/mod.rs` `contiene` sin el `commit_de(referencia)` y `ciclo/mod.rs` `commit_disponible` con `Ok(true)` sobreviven en los filtros pedidos: la rama local inexistente no se prueba. Lectura del codigo: con la rama local inexistente `commit_de` da `None` y `contiene` da `false`, asi que `autorrevision_en_rama` falla cerrado con `autorrevision-4d-fuera-de-rama` (correcto), pero no hay test que lo fije.

Comprobado sin hallazgo: severidad minima (`MENOR < IMPORTANTE < CRITICO`; mutar `>=` y los pesos lo matan; duplicacion MENOR rechazada, disfraz CRITICO y desviacion MENOR aceptadas); la puerta no bloquea tareas de taskctl (0.16.x, 0.20.0), tc2 0.0.0, prerelease 2.0.0-rc.1, version no semver ni sin fila `approve` (test + mutante `!= Less` -> `== Greater` muerto); `hex_minuscula` publico sin mas efecto; esquema y `MOTIVOS` coherentes con `severidad-bajo-minimo-4d`; sha de la base o inexistente rechazado, base remota ausente no bloquea (el paso 1 hace el fetch).

## Regla 4D

- Duplicacion: cumple (`git::contiene` reutiliza `commit_de` y `es_ancestro`; `hex_minuscula` se hace publico en vez de copiarlo; los homonimos `contiene` y `numero` del reporte son locales y no hacen lo mismo)
- Desviacion: IMP-1 y MEN-1 (el lector se aparta de las lineas 4D reales que el propio repo escribe)
- Diluvio: cumple
- Disfraz: MEN-2 (tests que no distinguen los mutantes citados)

## Lecturas fuera del contexto permitido

ninguna

Veredicto propuesto: aprobada-con-correcciones (IMP-1 por corregir; MEN-1 y MEN-2 aceptables segun el ciclo corto).

## Correcciones y decisiones (orquestador)

- IMP-1: corregido en 821c56d1: el lector acepta `1 test mutado` y `N tests mutados`; probadas las 143 lineas reales: se leen las 89 con la forma de la adenda. Mutante sin singular en rojo.
- MEN-1: corregido en 821c56d1: la forma `- 4D menores — <sha>` se acepta. Mutante en rojo.
- MEN-2: aceptado: mutantes supervivientes (.rev() de la ultima fila approve, limite de 7 cifras, existencia de la referencia en git::contiene, commit_disponible tras el refactor); reforzarlos queda como mejora aparte.
