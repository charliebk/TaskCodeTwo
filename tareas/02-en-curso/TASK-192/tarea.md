---
id: TASK-192
titulo: "Hooks desactivados de verdad en Windows: core.hooksPath sin /dev/null (F9-6 N3)"
tipo: fix
sprint: 9
etiquetas: [seguridad, git]
complejidad: simple
modelo_sugerido: sonnet
estado: en-curso
plan_aprobado: true
rama: fix/task-192-hooks-desactivados-de-verdad-en-windows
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
actualizado: 2026-12-13
dependencias: []
---
## Objetivo

La auditoria externa F9-6 (docs/auditoria/AUDITORIA-EXTERNA-2026-12-13.md, N3, MEDIO) muestra que core.hooksPath=/dev/null, la correccion de TASK-067a, en Windows se resuelve como C:/dev/null/<hook>, carpeta que cualquier usuario autenticado puede crear: no desactiva los hooks. Desactivarlos con una ruta que no pueda existir ni crear otro usuario.

## Criterios de aceptacion
- [ ] En Windows, git -c core.hooksPath=<valor elegido> rev-parse --git-path hooks/pre-commit apunta a una ruta que tc2 controla o que no se puede crear (test unitario en git/puerto.rs)
- [ ] Un hook pre-commit en la ruta que resolvia /dev/null no se ejecuta con tc2 guardar (test con la ruta de la unidad simulada dentro de la carpeta temporal)
- [ ] La adenda F9-5 de docs/adr/F1-8-seguridad-modelo-de-amenazas.md recoge el cambio

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-13T23:37:47Z | plan | automatico | persona | 0.22.0 |
| 2026-12-13T23:37:48Z | approve | automatico | automatico | 0.22.0 |
| 2026-12-13T23:37:49Z | start | automatico | persona | 0.22.0 |
