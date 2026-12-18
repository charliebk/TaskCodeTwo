# Informe de revision — TASK-093a (ronda 1)

- Commit revisado: b3cb5637f08a96d68ec2f7dadd0f91086cc6a62b
- Revisor: code-quality-reviewer (agente general-purpose, sonnet, clon propio en f24f0154, ya borrado)
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| H1 | IMPORTANTE | corregido (197df07c) | crates/tc2/src/desinstalar/taskcode.rs:216 | implementacion |
| H2 | MENOR | corregido (bd25cd32) | crates/tc2/src/desinstalar/taskcode.rs:160 | implementacion |
| H3 | MENOR | corregido (9db144d9) | crates/tc2/src/desinstalar/mod.rs:14 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Sin borrado indebido: con el informe en rojo no se toca nada; solo se borra con `FicheroSi { hash }` lo que esta en `locales` y no en `cambiados`; el plan no toca rama de estado, `develop` ni config; `CarpetaSiVacia` respeta lo conservado; `logs/` y `.claude/` solo `conserva`.

### H1 — La rama `distinto-del-legado` de `versionados` no tiene test

Mutacion en `taskcode.rs:216`: `if en_legado.get(&al.destino) == Some(&e.sha)` pasa a `if true || ...` (siempre se ofrece `git rm` aunque el fichero difiera del legado). `cargo test -p tc2 --test desinstalar -- taskcode`: 2 passed, el mutante sobrevive. Falta un test que modifique tras migrar un versionado (p. ej. `docs/BOARD.md`) y asevere `decision=conserva motivo=distinto-del-legado` sin `orden=`. No es CRITICO: el `git rm` solo se ofrece y el contenido queda en el historial.

### H2 — Motivo `cambiado-tras-migrar` para un fichero que nunca llego al legado

Un fichero de `.git/taskcode/` fuera de `locales` (con token que `tiene_token` impide copiar, o que desaparece entre informe y plan) sale con `CAMBIADO_TRAS_MIGRAR` («cambio despues de la migracion»), que no es cierto. Comportamiento seguro (conserva y bloquea); solo el texto no distingue el caso.

### H3 — Comentario de modulo sin `--taskcode`/`--desde`

`desinstalar/mod.rs:14` describe `--config` y `--borrar-tareas`, no las opciones nuevas.

### Reproduccion

- `cargo test -p tc2 --test desinstalar`: 27 passed. `cargo test -p tc2 --lib -- desinstalar:: migrar::`: 75 passed. `cargo test -p tc2 --test actualizar_proyecto`: 46 passed.
- Mutacion H1 restaurada con `git checkout`.

Resolucion: H1 con `versionado_distinto_del_legado_se_conserva` (197df07c; el mutante `if true || ...` lo pone rojo). H2 con el motivo `no-esta-en-el-legado` y su texto (bd25cd32). H3: comentario de modulo con `--taskcode --proyecto --desde` (9db144d9).

## Regla 4D

- Duplicacion: cumple (`taskcode-016` unificado; `migrar::DUENO` es otro valor; fixtures movidas, no copiadas)
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: H1

## Lecturas fuera del contexto permitido

- `desinstalar/{taskcode.rs, mod.rs}`, `migrar.rs`, `migrar/informe.rs`, `migrar/legado.rs`, `i18n/catalogo/desinstalar.rs`, `tests/desinstalar.rs`, `tests/comun/migrado.rs`: contraste con criterios y tests.
