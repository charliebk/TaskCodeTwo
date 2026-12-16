# Informe de revision — TASK-199 (ronda 1)

- Commit revisado: 147bfdc9e9fa2c2808e4db65f6350fed85bf1797
- Revisor: code-quality-reviewer
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| H-1 | IMPORTANTE | corregido | crates/tc2/src/migrar/aplicar.rs | implementacion |
| H-2 | MENOR | corregido | crates/tc2/tests/actualizar_proyecto.rs | implementacion |
| H-3 | MENOR | aceptado | crates/tc2/src/migrar/aplicar.rs | implementacion |
| H-4 | MENOR | aceptado | crates/tc2/src/i18n/catalogo/actualizar.rs | implementacion |
| H-5 | MENOR | aceptado | crates/tc2/src/migrar.rs | implementacion |

- H-1: con `taskcodetwo/tareas` ya publicada en otro commit (otro clon), `--plan` sale `actualizar rechazada rama=taskcodetwo/tareas intentos=1 marcador=...` (3) sin `motivo`, diagnostico `push: ; reintenta con red...`; el segundo `--plan` igual y sin salida indicada. Mismo hallazgo que IMP-1 del revisor de Rust.
- H-2: ninguna asercion comprueba la orden de `glab`; la mutacion que invierte `--target-branch`/`--source-branch` sobrevive. Trivial: se corrige.
- H-3: migracion terminada sin `origin`: `denegada motivo=remoto-no-existe` (8) con «el remoto deniega el push», sin `sin-remoto`. No es peligroso (no deshace, conserva el marcador); desviacion ya declarada. Aceptado.
- H-4: `gh pr create`/`glab mr create` sin `--fill`/`--title` piden datos de forma interactiva. Aceptado: la orden es para la persona; `rama` y `base` van como claves en `--json`.
- H-5: comentarios de doc sin reflujar; `sin-aplicar` sigue en el texto historico del ADR F1-12 (lineas 448 y 459), que el plan deja intacto (la nota nueva es de TASK-201). Aceptado.

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: H-2 (orden de glab sin asercion)

## Reproduccion

Clon propio en 8b36f5d7: `--test actualizar_proyecto` 27 ok, `--lib actualizar` 9 ok. Reproducidos H-1 y H-3 con tests desechables. Mutacion propia: flags de `glab` invertidos en `ESPERANDO_PR`, sobrevive (H-2). Tests adaptados revisados: no se debilitan; `cortar_tras_fijar` correcto y mas estricto.

## Lecturas fuera del contexto permitido

- `crates/tc2/src/git/remoto.rs`, `crates/tc2/src/migrar.rs` y `tests/actualizar_proyecto.rs` completos, `docs/adr/F1-12-actualizacion-entre-versiones.md` por grep.
