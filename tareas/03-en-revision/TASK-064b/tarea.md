---
id: TASK-064b
titulo: "historia, transaccion y vuelta atras (parte b de TASK-064)"
tipo: feature
sprint: 9
etiquetas: []
complejidad: null
modelo_sugerido: sonnet
estado: en-revision
plan_aprobado: true
rama: feature/task-064-f9-2-taskctl-actualizar
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 1737604
tokens_implementacion: 7181410
tokens_revision: null
creado: 2026-12-10
actualizado: 2026-12-11
dependencias: [TASK-064a]
---
## Objetivo

Parte b del troceo de TASK-064 (F9-2 taskctl actualizar), partes TASK-064a, TASK-064b, TASK-064c en la rama feature/task-064-f9-2-taskctl-actualizar.

`migrar/historia.rs` y `migrar/aplicar.rs`, con el puerto git ampliado en estrecho (decision de Carlos). Se añaden `Subtree` (solo `split -P tareas`), `Switch` y el borrado de `actualizar/formato-2` y de la rama de estado con su SHA, cada uno con su forma comprobada antes de lanzar git. Todavia sin push ni `--deshacer`.

Troceo (decision de Carlos, 2026-12-11): esta tarea se queda con la parte a, la config plana y el puerto estrecho. La parte b pasa a TASK-186 (historia) y la c a TASK-187 (transaccion, vuelta atras y reanudacion), porque taskctl no trocea una parte.

## Criterios de aceptacion
- [ ] El puerto git acepta solo estas formas y rechaza las demas antes de lanzar git, con un test por forma rechazada: `Subcomando::Subtree` como `split -P tareas <sha>`; `Subcomando::Switch` como `switch -q <rama>`, sin `-c`, `-C`, `-f` ni `--discard-changes`; y `borrar_rama(dir, RamaPropia::{Estado,Formato2}, viejo_sha)`, que generaliza `borrar_rama_de_estado` en todos sus usos (`desinstalar` incluido).
- [ ] La config plana de la 0.16 se lee como la 0.16 en las lineas, no solo en los valores (notas N-1 a N-4 de la ronda 4 de TASK-064a): las lineas sangradas son claves, el BOM se quita, una linea sin `:` o con la clave vacia y una clave repetida dan error. Ademas, los casos `+5`, `["a\"b", c]` y dos espacios antes de `#` en el test de `plana_016`.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-11T03:46:53Z | plan | automatico | persona | 0.22.0 |
| 2026-12-11T08:53:05Z | approve | automatico | automatico | 0.22.0 |
| 2026-12-11T08:53:07Z | start | automatico | persona | 0.22.0 |
| 2026-12-11T10:08:53Z | review | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-11T03:53:10Z | diseno | agente:a887de95bcae55ffc,a72e5934c466e79a4,af59b5230242b146c | 72 | 177844 | 1526187 | 33501 | 50 | 1737604 | - | - |
| 2026-12-11T10:08:53Z | implementacion | sesion:942a5ce5-2815-4c33-ad99-605763613359 | 74 | 43789 | 7116205 | 21342 | 3 | 7181410 | - | - |

## Autorrevision

- rust-wasm-reviewer — 76cc96bb
- 4D — 76cc96bb: helper buscado (borrar_rama_de_estado generalizado a borrar_rama(RamaPropia), forma_de_update_ref como modelo de las formas de subtree y switch, valor_016 de TASK-064a), usos buscados (borrar_rama_de_estado: solo desinstalar/proyecto.rs; plana_016: migrar::config y formato2::config), criterios citados (decision de Carlos «estrecho», notas N-1 a N-4 de la ronda 4 de TASK-064a, parseBloqueClaveValor y parsearConfig de la 0.16), 9 tests mutados
