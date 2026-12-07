# Informe de revision — TASK-056c (ronda 1)

- Commit revisado: 950c12329efaff9ca8f52b9af4c63454611c3e14
- Revisor: rust-wasm-reviewer (agente independiente, clon propio en pruebas-claude/taskcodetwo/task-056c-r1)
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | aceptado | crates/tc2/tests/terminar.rs:550 | implementacion |
| MEN-2 | MENOR | aceptado | crates/tc2/src/terminar/hotfix.rs:520 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Debajo, la reproduccion de cada hallazgo, o "sin hallazgos" explicito.

Verificacion reproducida en el clon (commit d09c451f): `cargo build -p tc2 --examples` ok; `cargo test -p distribucion` 15 ok; `--lib -- revision:: terminar:: release::` 8 ok; `--test terminar` 10 ok; `--test release` 6 ok; `--test revision` ok. Sin «Acceso denegado».

Mutantes en `terminar/hotfix.rs` (solo en el clon): `{merge}^1` -> `{merge}` muerto por `ciclo_release_hotfix_release_reproducible`; quitar la guarda `sin-release-previa` muerto por `hotfix_sin_release_previa_rechaza_sin_conectar`; saltar la vuelta a develop (`if false`) muerto por el ciclo; poner el tag sobre `origin/main` en vez de sobre el merge SOBREVIVE (MEN-1).

**MEN-1** — ningun test pone un commit en `main` entre el merge del hotfix y su tag. En `ciclo_release_hotfix_release_reproducible` el merge es siempre la punta de `main`, asi que el mutante «tag sobre la punta» pasa los 10 tests. El codigo es correcto (`merge_en_main` busca por segundo padre y `ultimo_tag(M^1)` no depende de lo posterior, razonado a mano), pero la invariante «nunca la punta a ciegas» del hotfix no esta fijada por un test del hotfix. Reproduccion: mutante M4 anterior. Arreglo: un test que haga una release (o un commit en main) tras el merge y relance `finish`, esperando el tag en el merge y no en la punta.

**MEN-2** — `hotfix.rs:520-522`: si `siguiente_parche` da `None` (ultimo tag con parche en el limite de `version_valida`, p. ej. `v0.1.999999999`), sale `Informe::nuevo(NOMBRE, Resultado::Error)` sin `motivo` ni diagnostico, con solo `rama=`. Ya existe el mismo patron en `release/mod.rs` (rama inalcanzable de `sin_pr`), pero aqui si es alcanzable con datos reales. Mejor un `rechazada motivo=parche-no-valido` con mensaje i18n, para no dejar un error mudo.

Respuestas a las preguntas del encargo (todas razonadas sobre el codigo y respaldadas por los mutantes):
- Escribir `terminada` sin la vuelta mergeada: no. La etapa c devuelve `Err` salvo que la rama sea ya ancestro de `origin/develop` o `integrar_pr` mergee el PR; `sin_pr` nunca da `Ok`. La transaccion de estado solo corre despues de `hotfix::integrar`.
- Tag sobre la punta o mal calculado al repetir: el tag va sobre el merge hallado por segundo padre y el ultimo tag se lee de `M^1` (estable al repetir; el mutante sin `^1` rompe el ciclo). Al repetir, el tag ya existente sobre el mismo commit converge.
- Rama que no es `hotfix/` contra main: `rama_y_base` la rechaza con `carril-no-soportado` (con y sin `con_lote`, test unitario) y `finish` solo entra en `hotfix::integrar` tras esa guarda.
- Release entre el merge y su tag: el tag sigue cayendo en el merge y calcula el parche desde `M^1`; solo colisionaria si esa release publica justo el mismo `vX.Y.Z`, y entonces `tag_anotado` rechaza (no se probo; fuera de lo cubierto).
- Extraccion y `release`: mismo orden (merge por segundo padre, luego notas, luego tag) y mismas claves; solo cambia el texto del diagnostico `merge-no-encontrado`, que ahora es comun y nombra la orden.

## Regla 4D

- Duplicacion: cumple (la logica comun de release y hotfix quedo extraida en `terminar::{merge_en_main, tag_sobre_merge, abrir_esperando}`; `hotfix::integrar` solo comparte nombre con `lote::integrar`)
- Desviacion: cumple (sin divergencias con el plan que cambien el comportamiento)
- Diluvio: cumple
- Disfraz: MEN-2 (error mudo sin motivo)

## Lecturas fuera del contexto permitido

ninguna

Veredicto propuesto: aprobada-con-correcciones (solo MENOR; MEN-1 y MEN-2 son aceptables o de un commit).

## Decisiones (orquestador)

- MEN-1: aceptado (ciclo corto): el tag va sobre el merge hallado por segundo padre, como en release (cuyo test si hace avanzar main); falta el test equivalente del hotfix con un commit en main entre merge y tag. Mejora aparte.
- MEN-2: aceptado: con un parche en el limite (v0.1.999999999) sale un error sin motivo; caso extremo. Mejora aparte: rechazada motivo=parche-no-valido con texto i18n.
