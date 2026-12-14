---
id: TASK-189
titulo: "Hooks del proyecto en tc2 guardar y en los push de codigo"
tipo: feature
sprint: 0
etiquetas: [seguridad, git]
complejidad: simple
modelo_sugerido: sonnet
estado: en-curso
plan_aprobado: true
rama: feature/task-189-hooks-del-proyecto-en-tc2-guardar-y-en-l
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: 2026-12-13
actualizado: 2026-12-14
dependencias: []
---
## Objetivo

Desde TASK-067a ningun git de tc2 ejecuta hooks (core.hooksPath=/dev/null), tampoco en tc2 guardar ni en el push de la rama de la tarea: un pre-commit de lint o el pre-push de Git LFS del proyecto ya no corren ahi. Decidir con la persona si esas operaciones de codigo, que equivalen a su propio git, recuperan los hooks y como, sin reabrir el hueco de F9-5 en las operaciones de estado.

## Criterios de aceptacion
- [ ] Decision de la persona documentada: hooks en guardar y push de codigo si o no, con motivo
- [ ] Si se recuperan, solo en esas operaciones; tests/seguridad.rs sigue en verde y un test prueba el pre-push de LFS o equivalente

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-14T00:34:07Z | plan | automatico | persona | 0.22.0 |
| 2026-12-14T00:34:08Z | approve | automatico | automatico | 0.22.0 |
| 2026-12-14T00:34:10Z | start | automatico | persona | 0.22.0 |
