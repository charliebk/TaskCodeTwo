---
id: TASK-186
titulo: "historia de la rama de estado de tc2 actualizar (parte b de TASK-064b)"
tipo: feature
sprint: 9
etiquetas: []
complejidad: null
modelo_sugerido: sonnet
estado: en-diseno
plan_aprobado: false
rama: feature/task-186-historia-de-la-rama-de-estado-de-tc2-act
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: 2026-12-11
actualizado: 2026-12-11
dependencias: [TASK-064b]
---
## Objetivo

Parte b del troceo de TASK-064b, que ya es parte de TASK-064 y no se puede trocear con taskctl; lo decidio Carlos el 2026-12-11. migrar/historia.rs construye con plumbing (subtree split, commit-tree sobre un indice temporal, la escritura por lotes de TASK-127) los commits de la rama de estado y de actualizar/formato-2, sin switch ni montaje. El plan esta en tareas/01-en-diseno/TASK-064b/planificacion/plan-final.md.

## Criterios de aceptacion
- [ ] En un repo real, historia da los SHA del split (taskcodetwo/tareas, huerfana, solo tareas/), del aplanado (solo renombres, con el trailer Migrado-desde: <sha>) y del commit de formato 2; dos ejecuciones sobre la misma base dan los mismos arboles.
- [ ] La rama actualizar/formato-2 sale de commit-tree sobre el arbol de la base sin tareas/, con el .gitignore y la config de formato 2, y no mueve la rama de la persona.
- [ ] taskcodetwo/tareas solo avanza por fast-forward, con estado::transaccion::adelantar pasada a pub(crate), sin copiarla y sin abrir update-ref sobre refs/heads.
- [ ] Sin git subtree instalado, sale un error claro antes de escribir nada.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-11T11:49:35Z | plan | automatico | persona | 0.22.0 |
