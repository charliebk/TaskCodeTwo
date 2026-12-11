---
id: TASK-064b
titulo: "historia, transaccion y vuelta atras (parte b de TASK-064)"
tipo: feature
sprint: 9
etiquetas: []
complejidad: null
modelo_sugerido: sonnet
estado: en-diseno
plan_aprobado: false
rama: feature/task-064-f9-2-taskctl-actualizar
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 1737604
tokens_implementacion: null
tokens_revision: null
creado: 2026-12-10
actualizado: 2026-12-11
dependencias: [TASK-064a]
---
## Objetivo

Parte b del troceo de TASK-064 (F9-2 taskctl actualizar), partes TASK-064a, TASK-064b, TASK-064c en la rama feature/task-064-f9-2-taskctl-actualizar.

`migrar/historia.rs` y `migrar/aplicar.rs`, con el puerto git ampliado en estrecho (decision de Carlos). Se añaden `Subtree` (solo `split -P tareas`), `Switch` y el borrado de `actualizar/formato-2` y de la rama de estado con su SHA, cada uno con su forma comprobada antes de lanzar git. Todavia sin push ni `--deshacer`.

## Criterios de aceptacion
- [ ] Sin escribir nada: un `--plan` distinto del recalculado sale con 3; un hueco bloqueante, con 5; una precondicion (tarea a medias, arbol sucio o ID repetido), con 4.
- [ ] Escribe, en orden: - el marcador; - el split (`taskcodetwo/tareas`, huerfana); - el aplanado (solo renombres, con `Migrado-desde: <sha>`); - el commit de formato 2; - la rama `actualizar/formato-2`. Despues monta `tareas/` con `estado::montaje::montar`.
- [ ] Un fallo en cualquier paso lanza la vuelta atras: quita el worktree, vuelve a la rama y el SHA previos, y borra las dos ramas y `.git/taskcodetwo/actualizar/`. Quedan 0 refs nuevas, `git status` limpio y el mismo plan recalculado.
- [ ] Una migracion a medias (marcador mas rama de estado cuyo arbol es el de `tareas/` en la base) se reanuda sin duplicarse.
- [ ] Desde un worktree enlazado sale `rechazada motivo=worktree-enlazado` (MEN-4 de F9-1).
- [ ] La config plana de la 0.16 se lee como la 0.16 en las lineas, no solo en los valores (notas N-1 a N-4 de la ronda 4 de TASK-064a): las lineas sangradas son claves, el BOM se quita, una linea sin `:` o con la clave vacia y una clave repetida dan error. Ademas, los casos `+5`, `["a\"b", c]` y dos espacios antes de `#` en el test de `plana_016`.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-11T03:46:53Z | plan | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-11T03:53:10Z | diseno | agente:a887de95bcae55ffc,a72e5934c466e79a4,af59b5230242b146c | 72 | 177844 | 1526187 | 33501 | 50 | 1737604 | - | - |
