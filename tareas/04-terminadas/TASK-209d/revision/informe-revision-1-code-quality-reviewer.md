# Informe de revision — TASK-209d (ronda 1)

- Commit revisado: bdd9128d604a9b78b06fb2865b619c365ac44182
- Revisor: code-quality-reviewer (general-purpose, sonnet)
- Veredicto: aprobada con correcciones

Alcance: pase generico completo sobre el diff de crates/ (15 ficheros) y la adenda del ADR, en un clon propio con target propio (bdd9128d = HEAD f2249d28 salvo la peticion). Sin `--ignored`, sin E2E, sin `claude`, sin push. Clon borrado, limpio.

## Verificacion ejecutada

- `cargo test -p tc2 --test terminar --test plataforma`: plataforma `19 passed; 0 failed`; terminar `27 passed; 0 failed` (258,9 s, con los 5 tests nuevos de 209d).
- Mutantes a mano, restaurados con arbol limpio, los 3 en rojo:
  - `pr_mergeado` sin `p.merged_at.is_some()` -> rojo `pr_mergeado_filtra_mergeado_base_repo_y_merge`.
  - `tras_el_merge` leyendo `origin/develop` en vez de `<merge>^1` -> rojo `finish_en_ci_tras_merge_a_mano_usa_la_base_de_antes_del_merge` (salio `Ok`).
  - `revisado_en_ci` sin `leida.sha != head` -> rojo `finish_en_ci_tras_merge_a_mano_sin_check_verde_del_commit_rechaza`.

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | aceptado | crates/tc2/src/terminar/mod.rs (`integrar`, `revisado_en_ci`) | plan |
| MEN-2 | MENOR | aceptado | crates/tc2/tests/plataforma.rs:1362 | implementacion |
| MEN-3 | MENOR | aceptado | crates/tc2/src/terminar/mod.rs (`integrar`, brazo `(Modo::Ci, ya)`) | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Sin CRITICO ni IMPORTANTE.

- MEN-1: un `finish` cortado entre el merge propio de tc2 (`merge_method: merge`, github.rs:608, gitlab.rs:1134) y la escritura del estado deja la tarea atascada en GitLab con `ci`: el reintento no ve PR abierto, entra por `merge_de_la_rama`/`tras_el_merge` y GitLab da `no-soportada` para siempre (antes `integrar_con_puertas` cerraba con `Ok(None)`). Desde fuera es indistinguible de un merge a mano (`finish_en_ci_tras_merge_a_mano_en_gitlab_no_soportada`). En GitHub el reintento si cierra. Visto leyendo codigo, sin cortar `finish` a proposito. Propuesta: anotarlo en Pendiente y en la tarea futura de leer el status de GitLab.
- MEN-2: el test de `pr_mergeado` usa una sola pagina; la paginacion es de `leer_paginas`, ya cubierta por `verificacion_de_rama`. Bajo riesgo.
- MEN-3: en `integrar`, el rechazo de `merge_de_la_rama` viaja por una clausura hasta `integrar_pr` (`Err(ya.err().unwrap_or_else(..))` y `con_rama` mirando si ya trae `rama=`). Funciona y esta probado (`finish_en_ci_sin_merge_commit_de_la_rama_no_cierra`); seria mas claro decidir el rechazo antes de `integrar_pr`.

Candidatos 4D de la peticion: ninguno es duplicacion real. `texto_de_base` se renombro a `texto_de(git, dir, rev)`; `de_base` es `de_commit(git, dir, BASE)`; `pr_mergeado` de github.rs frente al default del trait; tests hermanos por operacion; `puertas_sin_origen` es un extractor compartido por `integrar_pr` y `tras_el_merge`; `Guardado`, `informe_de` y `guardar` solo pasan a `pub(crate)`. El filtro de repo propio queda deduplicado en `PrListaApi::propio`.

## Regla 4D

- Duplicacion: cumple (dos deduplicaciones a favor: `PrListaApi::propio` y `puertas_sin_origen`)
- Desviacion: cumple
- Diluvio: cumple (MEN-3 solo legibilidad)
- Disfraz: cumple (3 mutantes en rojo)

## Lecturas fuera del contexto permitido

- crates/tc2/src/** y crates/tc2/tests/** fuera de ADR/tarea, para revisar el diff de codigo (el diff embebido de la peticion era solo el ADR).
- grep de `merge_method` en plataforma/, para confirmar MEN-1.
