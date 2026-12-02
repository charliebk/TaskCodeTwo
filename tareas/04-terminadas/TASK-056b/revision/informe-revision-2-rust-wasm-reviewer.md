# Informe de revision — TASK-056b (ronda 2)

- Commit revisado: 5ea955cf1b6298e829853678c4fa8bf844715c21
- Revisor: rust-wasm-reviewer (agente independiente, clon propio en %LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-056b-r2, borrado al terminar)
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|

Sin hallazgos nuevos. Estado de los de la ronda 1, verificados en el clon:

- IMP-1 (IMPORTANTE, `crates/tc2/src/release/mod.rs:79`): **corregido**. El atajo exige ahora `git::es_merge_del_primer_padre`, y el test `release_con_el_tag_fuera_del_merge_de_main_no_converge` lo cubre (ver mutante 1 abajo).
- MEN-1 (MENOR, `crates/tc2/src/release/mod.rs:155`): **aceptado** en la ronda 1; no se revisa de nuevo.
- MEN-2 (MENOR, `crates/tc2/tests/release.rs:119`): **corregido**. `develop` avanza tras el merge en T6(b) y el mutante 2 sale en rojo (ver abajo).

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Debajo, la reproduccion de cada hallazgo, o "sin hallazgos" explicito.

Sin hallazgos nuevos en el diff de la ronda (`e9884e9b..HEAD`, solo `crates/tc2/`). Revisado y limpio: el guardia nuevo `es_merge_del_primer_padre` (el commit se resuelve con `rev-parse --verify <ref>^{commit}`, asi que el tag anotado se desreferencia y la comparacion con `%H` del log es sobre el mismo formato completo); el paso 4 sigue buscando el merge con el `sha` evaluado (`pr.sha`), no con la punta de `develop`; el atajo solo converge sin conectar, sin mover refs.

Nota fuera de la tabla (no es hallazgo, no abre ronda): `merges_del_primer_padre` recorre toda la historia de `origin/main` en cada llamada del atajo y de `merge_con_segundo_padre`. Coste lineal en merges de `main`; aceptable para el volumen de un proyecto de esta escala, sin medir.

## Reproduccion

- Clon y rama: `git clone` del repo a `task-056b-r2`, `git switch feature/task-056-f7-3-release-y-hotfix-con-tag-y-notas-de`. HEAD del clon: `0c0da851` (la peticion de la ronda 2). `git diff 5ea955cf HEAD` solo toca `tareas/`, asi que el codigo revisado es el de `5ea955cf`.
- Build: `cargo build -p tc2 --examples` en verde (EXIT=0), `CARGO_TARGET_DIR` dentro del clon. Sin "Acceso denegado".
- Suite de la ronda: `rtk proxy cargo test -p tc2 --test release`: 6 ok de 6 (incluye el nuevo `release_con_el_tag_fuera_del_merge_de_main_no_converge` y el mock HTTP de `comun`).
- Suite de git: `rtk proxy cargo test -p tc2 --lib -- git::`: 35 ok, 0 fallos.
- Mutante 1 (guardia viejo): en `release/mod.rs:83` se cambia `git::es_merge_del_primer_padre(g, p, NOMBRE, &main, &c)?` por `git::es_ancestro(g, p, NOMBRE, &c, &main)?`. Resultado: `release_con_el_tag_fuera_del_merge_de_main_no_converge` FAILED (`release.rs:275`), los demas 5 ok. El mutante muere.
- Mutante 2 (develop en vez de pr.sha): en `release/mod.rs:134` se cambia `(pr.sha, Some(pr.numero))` por `(develop.clone(), Some(pr.numero))`. Resultado: `release_abre_el_pr_mergea_pone_el_tag_y_repetir_converge` FAILED (`release.rs:192`), los demas 5 ok. El mutante muere.
- El fichero se restauro tras cada mutante (`git status` limpio en el clon).
- No ejecutado (no pedido en esta ronda): `cargo fmt --check`, `cargo clippy`, `cargo xtask verificar`.

## Regla 4D

- Duplicacion: cumple. `es_merge_del_primer_padre` reutiliza el parser comun `merges_del_primer_padre`; no hay copia del log.
- Desviacion: cumple. La firma publica de `release` no cambia; el atajo sigue la divergencia ya declarada en la autorrevision.
- Diluvio: cumple. Una funcion nueva de cuatro lineas de logica.
- Disfraz: cumple. El test nuevo comprueba motivo, ausencia de tags nuevos y el resultado; los dos mutantes salen en rojo.

## Lecturas fuera del contexto permitido

- `crates/tc2/src/git/mod.rs` (funcion `commit_de`, linea 129): para confirmar que la comparacion de commits del guardia nuevo usa el mismo formato de sha.
- `tareas/03-en-revision/TASK-056b/revision/informe-revision-1-rust-wasm-reviewer.md`: para confirmar el estado de IMP-1, MEN-1 y MEN-2 pendientes de esta ronda.
- `C:\Users\nullcad2025\.claude\plugins\cache\taskcode-marketplace\taskcode-plugin\0.20.0\skills\rust-wasm-reviewer\SKILL.md`: la skill revisora, leida como indica la peticion. No se leyo `revision.md` (la skill lo referencia).

Veredicto propuesto: aprobada (IMP-1 y MEN-2 verificados como corregidos con tests que fallan al revertirlos; MEN-1 aceptado; sin hallazgos nuevos).
