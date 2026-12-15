---
id: TASK-064c
titulo: "criterio de salida, push, deshacer y medida en ToolsaWeb (parte c de TASK-064)"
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
tokens_diseno: 2595687
tokens_implementacion: null
tokens_revision: null
creado: 2026-12-10
actualizado: 2026-12-15
dependencias: [TASK-187e]
---
## Objetivo

Parte c del troceo de TASK-064 (F9-2 taskctl actualizar), partes TASK-064a, TASK-064b, TASK-064c en la rama feature/task-064-f9-2-taskctl-actualizar.

`migrar/criterio.rs`, el push, `--deshacer` y la ejecucion real sobre una copia de ToolsaWeb.

## Criterios de aceptacion
- [ ] La instantanea (id, titulo, estado, dependencias, sprint y etiquetas) es igual desde la base y desde la rama de estado, y el ROADMAP casa por estructura. Ademas: - `merge-base` vacio; - al menos tantos commits por ruta como en develop; - `--follow` igual o mayor. Si no, sale con 6 y vuelve atras.
- [ ] Con el criterio en verde: push de las dos ramas y `pendiente motivo=pr`, con la orden para abrir el PR.
- [ ] `tc2 actualizar --deshacer` revierte el commit de develop por PR y deja un commit de congelacion en la rama de estado, sin forzar ni borrar (F1-5).
- [ ] La copia de ToolsaWeb migrada conserva las N tareas de su plan, con las mismas dependencias y el roadmap igual. El tiempo del split y la cifra real se anotan en `## Resultado`.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-15T12:11:02Z | plan | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-15T12:17:41Z | diseno | agente:afc13f6911a5ef07b | 62 | 111634 | 2459733 | 24258 | 46 | 2595687 | - | - |
