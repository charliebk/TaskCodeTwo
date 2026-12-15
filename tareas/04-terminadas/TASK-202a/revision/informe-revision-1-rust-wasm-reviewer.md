# Informe de revision — TASK-202a (ronda 1)

- Commit revisado: ad8bcf96147a2b97c78be30e3c20d034fd7826ce
- Revisor: rust-wasm-reviewer
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/tests/plugin.rs:117-121; .gitattributes | implementacion |
| MEN-2 | MENOR | aceptado | .github/workflows/revision-ia.yml:117,121; docs/ci/revision-ia.md:191 | plan |
| MEN-3 | MENOR | aceptado | crates/tc2/tests/plugin.rs:96 | implementacion |

- IMP-1: el test busca `"\nname: ...\n"` sobre el SKILL.md en disco; con `core.autocrlf=true` salen en CRLF (`git ls-files --eol`: `i/lf w/crlf`) y falla `tests\plugin.rs:117:9: taskcodetwo:angular-vue-reviewer: name`. Con LF pasa 3/3. Propuesta: `plugin/skills/** text eol=lf` en `.gitattributes`.
- MEN-2: defaults `plugin-ruta`/`plugin-nombre` y la doc siguen en `taskcode-plugin` y el repo privado; es de TASK-202b.
- MEN-3: `ids.len() == 5` rigido ante una sexta revisora; deliberado.

Reproduccion: clon de la rama (d817719e), `CARGO_TARGET_DIR` propio; fmt, clippy y validate limpios; `--lib seleccion` 20, `revisoras` 10, `hallazgos` 4, `inyeccion` 10, `revision` 10, `seleccion` 3 en verde; `--test plugin` 2 ok y 1 falla (IMP-1). Mutaciones (con LF): prefijo viejo en S08 (solo lo caza el test nuevo), en S09, `|S08|`, id inexistente, `name`, `rol`, LICENSE borrado: todas en rojo. Sin cambios en el limite JS-WASM. No queda `taskcode-plugin:*-reviewer` que deba cambiar (restos: metricas/fila.rs y docs/auditoria-4d.md, historicos); S02-S07 y PLUGIN_016 intactos.

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple

## Lecturas fuera del contexto permitido

- crates/tc2/src/seleccion/tabla.rs:1-20 (include_str! del ADR).
- .gitattributes y `git ls-files --eol` (IMP-1).
- plugin/.claude-plugin/plugin.json (`name`).
