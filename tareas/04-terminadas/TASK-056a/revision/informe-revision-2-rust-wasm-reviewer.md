# Informe de revision — TASK-056a (ronda 2)

- Commit revisado: b05ca978b03457cd9ee86c5b3d4b67b1e4361abc (HEAD de la rama al revisar: f98f0a015ce3ffbf925081897e6acfd787b0dd06; entre ambos solo cambian ficheros de `tareas/`, el codigo es el mismo)
- Revisor: rust-wasm-reviewer (agente independiente, clon propio en %LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-056a-r2rust, borrado al terminar)
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/git/tag.rs:152 | plan |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Hallazgos nuevos de esta ronda: ninguno. La correccion no abre ningun fallo demostrable.

### Verificacion de los hallazgos de la ronda 1

- **IMP-1 (corregido)**: `ultimo_tag` ya filtra con `es_tag_de_release` (`vX.Y.Z` sin sufijo, validado con `distribucion::version_valida`). Con la mutacion que quita el filtro, T1 falla (`left: Some("zeta")`, `right: Some("v0.10.0")`): el caso `v0.10.1-rc1` y `zeta` en `main` esta cubierto y el filtro es lo que lo resuelve.
- **MEN-1 (corregido)**: T1 ahora prueba prereleases y tags que no son version; la prueba pasa con el codigo corregido y falla sin el filtro (ver arriba).
- **MEN-2 (corregido)**: `tag_anotado` usa `--cleanup=verbatim`; T5 lleva la linea `#5 export`. Sin `--cleanup=verbatim`, T5 falla (`left: "TASK-010 informes (#4)"`, `right: "TASK-010 informes (#4)\n#5 export"`).
- **MEN-3 y MEN-4 (aceptados por el orquestador)**: fuera de esta ronda, no revisados de nuevo.

## Reproduccion de la ronda

Linea base en el clon (commit `b05ca978`, `CARGO_TARGET_DIR` propio):

- `rtk proxy cargo test -p tc2 --lib -- git::tag`: 2 ok (T1 y T5).
- `rtk proxy cargo test -p tc2 --test toma`: 14 ok.

Mutaciones, cada una en el clon con ruta absoluta y restaurada con `git checkout` despues:

1. Quitar el filtro `es_tag_de_release` en `ultimo_tag` (`.find(|t| !t.is_empty())`): `git::tag` FALLA en T1 (1 failed, 1 passed); `--test toma` sigue en verde (14 ok).
2. Quitar `"--cleanup=verbatim"` en `tag_anotado`: `git::tag` FALLA en T5 (1 failed, 1 passed); `--test toma` sigue en verde (14 ok).

Ambos mutantes los mata un test de `git::tag`, no de `toma`. Como en la ronda 1, `toma` no cubre estos dos cambios.

Lo que se ha comprobado de la correccion: el filtro se aplica despues de ordenar con `-v:refname` (un tag fuera de release nunca gana el primer puesto), y `es_tag_de_release` rechaza `+` y `-` porque `version_valida` solo admite digitos en el nucleo. `--count=1` se quita y `ultimo_tag` recorre todos los tags `--merged`: el coste es el mismo para los repos reales.

## Regla 4D

- Duplicacion: cumple (la validacion de argumentos sigue repetida entre `tag_anotado` y `notas_release`, es MEN-3 aceptado; no es duplicacion nueva).
- Desviacion: cumple.
- Diluvio: cumple.
- Disfraz: cumple (T1 y T5 ejercen la promesa: el mutante cambia el resultado observable).

## Lecturas fuera del contexto permitido

- `crates/distribucion/src/lib.rs` (lineas 162-182, `version_valida` y `sufijo_valido`): para saber que acepta `es_tag_de_release`, porque la correccion depende de esa funcion.
- `tareas/03-en-revision/TASK-056a/revision/peticion-revision-2-rust-wasm-reviewer.md` y `informe-revision-1-rust-wasm-reviewer.md`: instrucciones de esta ronda y hallazgos previos.

Veredicto propuesto: aprobada (IMP-1, MEN-1 y MEN-2 corregidos y verificados con mutacion; MEN-3 y MEN-4 siguen aceptados como en la ronda 1; sin hallazgos nuevos).
