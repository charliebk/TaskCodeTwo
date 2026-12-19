# Informe de revision — TASK-209d (ronda 1)

- Commit revisado: bdd9128d604a9b78b06fb2865b619c365ac44182
- Revisor: rust-wasm-reviewer (general-purpose, sonnet)
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | aceptado | crates/tc2/src/terminar/mod.rs (atajo de idempotencia de `revisado_en_ci`) y crates/tc2/tests/terminar.rs | implementacion |
| MEN-2 | MENOR | aceptado | crates/tc2/src/plataforma/github.rs (`pr_mergeado`, filtro `merge_commit_sha`) | plan |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Sin CRITICO ni IMPORTANTE.

- MEN-1: el atajo de idempotencia (`guardado.is_some_and(|(_, i)| i.origen == Origen::Ci && i.veredicto == Dictamen::Verde)`) no tiene red. Mutante M8 (`if false && ...`): `cargo test -p tc2 --locked --test terminar finish_en_ci` -> `ok. 5 passed; 0 failed`. El segundo `finish` del test integrado sale por `SinCambios` (tarea ya terminada) sin llegar a `revisado_en_ci`. El caso real (informe `Ci` verde guardado, tarea aun `en-revision`, plataforma `Nada`) no lo ejercita ningun test. El comportamiento es correcto; falta el test (guardar el informe con `guardar_informe_de`, merge a mano, `finish` con `Nada` -> `Ok`).
- MEN-2: `pr_mergeado` depende de que `merge_commit_sha` sea el merge que ve git en `origin/<base>`; solo probado contra el mock, E2E sin ejecutar. Si GitHub diera otro sha, `finish` rechaza con `sin-pr-mergeado` (falla cerrado). Riesgo abierto hasta ejecutar el E2E.

Reproduccion: clones propios `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-209d-rust` y `...-rust-mut` en bdd9128d, target propio, borrados al terminar y limpios. Sin `--ignored`, sin `claude`, sin push.
- `cargo fmt --check -p tc2`: 0. `cargo clippy -p tc2 --all-targets --locked -- -D warnings`: 0, sin avisos.
- `cargo test -p tc2 --locked --no-fail-fast`: 59 binarios, 1386 pasados, 0 fallados (lib 772, terminar 27, plataforma 19, soporte 26).
- Mutantes: M1 sin filtro `merge_commit_sha` ROJO; M2 sin `leida.sha != head` ROJO; M3 config de `{merge}` en vez de `{merge}^1` ROJO; M4 `(Modo::Local, Some(sha))` ROJO; M5 sin filtro `Verde` ROJO; M6 `mergeada_en_ci` false ROJO (4 failed); M7 sin filtro `propio` ROJO; M8 atajo de idempotencia anulado VERDE (MEN-1); M9 sin `sin_revisor` ROJO.

Revisado sin hallazgos: `config::de_commit`/`texto_de`; `GitHub::pr_mergeado` (cero/uno/varios, rol Revisor, GitLab `no-soportada`, forks); orden `merge_de_la_rama` -> `tras_el_merge` -> `revisado_en_ci` con modo de `<merge>^1`; motivos `rechazada`; i18n con `{id}`; Regla 4D aplazada en `Ci` sin atasco (`InformeTarea::nuevo` trae siempre `## Regla 4D`); hotfix con `integrar_pr`; `release` sin cambios; Ci con PR abierto sin cambio de flujo. Sin `unsafe`, sin `wasm_bindgen`, sin `unwrap`/`panic!` en produccion.

## Regla 4D

- Duplicacion: cumple (candidatos falsos positivos o ya unificados; `PrListaApi::propio` elimina una duplicacion previa)
- Desviacion: cumple (desviaciones declaradas en el Resultado)
- Diluvio: cumple
- Disfraz: MEN-1 (en tests, el atajo de idempotencia no tiene test que falle si se anula)

## Lecturas fuera del contexto permitido

- `crates/tc2/src/terminar/mod.rs` y `crates/tc2/src/ciclo/operacion.rs` completos: `Terminar::aplicar` y auxiliares.
- `crates/tc2/src/plataforma/operaciones.rs` (`sin_revisor`).
- `crates/tc2/src/revision/guardar.rs` (`informe_del_commit`, `admitido`, `md_del_commit`).
- `crates/tc2/src/revision/mod.rs` (`guardar_informe`, `publicar`, `prs_abiertos`).
- `crates/tc2/src/estado/transaccion.rs` (`Fallo::de_tarea`).
- `crates/tc2/src/hallazgos/mod.rs` (`regla_4d_completa`, `InformeTarea::nuevo`).
