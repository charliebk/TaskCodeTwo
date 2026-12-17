# Informe de revision — TASK-209b (ronda 1)

- Commit revisado: fbb120a124667905bd5580a384da30a13a927c45
- Revisor: code-quality-reviewer (general-purpose sonnet)
- Veredicto: aprobada

Alcance: pase generico sobre su parte del diff, `plugin/skills/auto/SKILL.md`, a fondo con sus dos tests; el Rust de auto, revision y lote es del otro revisor y solo se leyo donde la skill lo cita.

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| H1 | MENOR | aceptado | crates/tc2/src/auto/mod.rs:461-508 | implementacion |
| H2 | MENOR | aceptado | crates/tc2/src/auto/mod.rs:495-503 | implementacion |
| H3 | MENOR | aceptado | plugin/skills/auto/SKILL.md:37-48 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Sin CRITICO ni IMPORTANTE.

- **H1 — extraccion de la vineta copiada en dos tests (aviso del 88 %).** `skill_auto_pide_la_autorrevision_al_implementador` y `skill_auto_delega_la_revision_local` repiten `include_str!` + `split("\n   - ")` + `find` + normalizar + `unwrap_or_default()`. Solo hay esos dos usos (grep). Duplicacion pequena de test, no de decision; si cambia el separador fallan los dos a la vez (vineta vacia), no en silencio. Sugerencia: helper `vineta_de(clave)` cuando haya un tercer test.
- **H2 — el test de la vineta local no fija todo lo del plan.** Cubre `tc2 hallazgos veredicto`, `tc2 review --informe`, revisor distinto y «nunca merges»; no `tc2 hallazgos validar` ni «por cada skill de `revisoras`». Mutacion: borrar «nunca merges» deja `skill_auto_delega_la_revision_local` en FAILED (`auto/mod.rs:504`) y el otro test en ok.
- **H3 — la vineta `delegar=local` no dice que hacer si falla un paso** (`hallazgos validar` rechaza o `review --informe` falla). El bucle solo dice «repite»; no rompe el invariante (nunca `merge-pr` sin informe del sha del head) pero puede gastar iteraciones. Basta una frase: «si falla, para y dile a la persona el motivo».

Verificacion de la skill contra el CLI: los flags citados existen (`hallazgos/orden.rs` 1-20 y 191-195, `review --informe`); las claves de `delegar=local` (`plan`, `worktree`, `modelo`, `revisoras`, `informe`) coinciden con `Ctx::delegar` y `Ctx::review` (`auto/mod.rs:331-334, 396-402`); la vineta del lote coincide con `etapa=parar motivo=lote-sin-modo-local`; la regla 3 (nunca approve/finish/merge) sigue intacta.

Evidencia (clon propio en `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-209b-calidad`, c822a4f8, target propio, sin `--ignored`):
- `cargo test --locked -p tc2 --test auto --test lote --test revision`: 36 tests, 0 fallos.
- `cargo test --locked -p tc2 --lib -- auto:: revision::guardar`: 10 passed, 0 failed.
- Mutacion de la skill descrita en H2, revertida; clon borrado tras comprobar que no habia nada que conservar.

## Regla 4D

- Duplicacion: H1 (menor, de test; sin helper de produccion reimplementado)
- Desviacion: cumple (desviaciones del plan declaradas en `## Resultado`)
- Diluvio: cumple
- Disfraz: cumple (aserciones concretas que fallan por mutacion; negativas contra la vineta ajena)

## Lecturas fuera del contexto permitido

- `crates/tc2/src/auto/mod.rs` (310-430 y 460-510) y `auto/fase.rs` por grep: comprobar que las claves y tests que cita la skill existen.
- Cabecera de `crates/tc2/src/hallazgos/orden.rs`: flags de `hallazgos validar/veredicto`.
- `revision.md` de la skill revisora, como instruccion.
