# Informe de revision — TASK-209e (ronda 1)

- Commit revisado: accedff8166b359b26a93b7be82a5072d3e510d3
- Revisor: code-quality-reviewer (general-purpose, sonnet)
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | corregido (1d57415a) | crates/tc2/tests/referencia.rs:339-366 | implementacion |
| MEN-2 | MENOR | aceptado | docs/guia.md, docs/guia.en.md (paso 5) | plan |
| MEN-3 | MENOR | aceptado | docs/guia.md, docs/guia.en.md (Atajo) | plan |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Sin CRITICO ni IMPORTANTE.

- MEN-1: la condicion «con merge commit» (decidida por Carlos) no esta aseverada. Mutar «hazlo con merge commit» -> «hazlo como quieras» en `guia.md` y «do it with a merge commit» -> «do it however» en `guia.en.md`: `3 passed`, verde. Sugerencia: anadir `merge commit` a `buscado` del tramo de `finish`.
- MEN-2: el paso 5 dice que la persona aprueba el PR/MR «sin mergearlo» y dos parrafos despues que hacer si lo mergea; correcto por separado, puede dudar quien lee de corrido. Sin margen de lineas.
- MEN-3: el «Atajo» sigue diciendo que `/auto` para solo en las dos puertas; en `local` para en el merge de la persona (`terminar/mod.rs:37`, `:304`). Ya consta como pendiente en `tarea.md`.

Reproduccion: clon propio `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-209e-calidad` en accedff8, target propio, borrado al terminar y limpio. Sin `--ignored`, sin `claude`, sin push.
- `cargo test -p tc2 --test referencia`: 7 passed, 0 failed; las dos guias en 100 lineas.
- Mutantes: frase vieja ES y EN ROJO (:356); `modo_revision: x` ES y EN ROJO (:361); sin `--informe` ES y EN ROJO (:361); sin `no-soportada` ES y EN ROJO (:345); sin «con merge commit» ES y EN VERDE (MEN-1).
- Contraste con el codigo: `pr_mergeado` por defecto `no-soportada` (GitLab); squash o rebase no se ven (`terminar/mod.rs:346`); `Local` sin puertas con merge de la persona; `--informe <dir>` solo con `modo_revision: local`. Las guias dicen lo mismo que el codigo.
- Lectura como persona: paridad ES/EN 1 a 1; los recortes solo cambian texto en el paso 2, equivalente; siguen `revision-ia`, `regla-4d-sin-informe`, `TC2_TOKEN_PERSONA` y el enlace a `ci/revision-ia.md`.

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple (los 6 recortes compensatorios son los decididos)
- Diluvio: cumple
- Disfraz: cumple (8 mutaciones en rojo; MEN-1 es una carencia, no una asercion aparente)

## Lecturas fuera del contexto permitido

- `crates/tc2/tests/referencia.rs`: test revisado y mutado.
- `crates/tc2/src/plataforma/mod.rs`, `terminar/mod.rs`, `revision/mod.rs`, `config/mod.rs`, `config/claves.rs`, `i18n/catalogo/revision.rs`: contraste de las guias con el comportamiento real.
- `skills/task-workflow/revision.md` (plugin 0.23.0): plantilla del informe.
