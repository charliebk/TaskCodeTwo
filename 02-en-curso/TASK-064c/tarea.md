---
id: TASK-064c
titulo: "tc2 actualizar: criterio de salida y vuelta atras en rojo (parte c de TASK-064)"
tipo: feature
sprint: 9
etiquetas: []
complejidad: null
modelo_sugerido: sonnet
estado: en-curso
plan_aprobado: true
rama: feature/task-064-f9-2-taskctl-actualizar
asignado_a: agente-claude
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 2595687
tokens_implementacion: null
tokens_revision: null
creado: 2026-12-10
actualizado: 2026-12-16
dependencias: [TASK-187e]
---
## Objetivo

Parte c del troceo de TASK-064 (F9-2 taskctl actualizar), partes TASK-064a, TASK-064b, TASK-064c en la rama feature/task-064-f9-2-taskctl-actualizar.

Troceo (decision de Carlos, 2026-12-15): esta tarea se queda con la parte a del plan, el criterio de salida y la vuelta atras en rojo. El push en verde pasa a TASK-199, `--deshacer` a TASK-200 y la medida real a TASK-201 (sobre una copia de Topoplanet, porque ToolsaWeb se descarto como piloto), porque taskctl no trocea una parte.

`migrar/criterio.rs` evalua el criterio sobre la base y la rama de estado ya fijadas; en rojo, `--plan` deshace todo con la `vuelta_atras` existente y sale `rechazada motivo=criterio vuelta-atras=hecha` (3); en verde, de momento, sigue el ensayo.

## Criterios de aceptacion
- [ ] `crates/tc2/src/migrar/criterio.rs` con `evaluar(...)`: instantanea (id, titulo, estado, dependencias, sprint y etiquetas) de la base y de la rama de estado, `formato: 2` en cada `tarea.md`, ROADMAP por estructura (las descartadas no cuentan), `merge-base` vacio, commits por ruta y `--follow` al menos como en la base. Tests de unidad en el mismo fichero.
- [ ] La lectura de las carpetas 0.16 sale de `movimientos` (`migrar.rs`) a una funcion compartida `tareas_016(vista)`: no queda un segundo analizador de rutas `tareas/NN-estado/ID/tarea.md`.
- [ ] Con el criterio en rojo (en el test, una dependencia borrada en la rama de estado), `tc2 actualizar --plan <hash>` sale `rechazada motivo=criterio vuelta-atras=hecha` (codigo 3) con las claves del criterio, y refs y `status` quedan como antes. Test en `crates/tc2/tests/actualizar_proyecto.rs`.
- [ ] Commits por ruta con un `git log --name-only` por lado (2 procesos); `--follow` uno por tarea, como en la PoC.

## Criterios de aceptacion
- [ ] La instantanea (id, titulo, estado, dependencias, sprint y etiquetas) es igual desde la base y desde la rama de estado, y el ROADMAP casa por estructura. Ademas: - `merge-base` vacio; - al menos tantos commits por ruta como en develop; - `--follow` igual o mayor. Si no, sale con 6 y vuelve atras.
- [ ] Con el criterio en verde: push de las dos ramas y `pendiente motivo=pr`, con la orden para abrir el PR.
- [ ] `tc2 actualizar --deshacer` revierte el commit de develop por PR y deja un commit de congelacion en la rama de estado, sin forzar ni borrar (F1-5).
- [ ] La copia de ToolsaWeb migrada conserva las N tareas de su plan, con las mismas dependencias y el roadmap igual. El tiempo del split y la cifra real se anotan en `## Resultado`.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-15T12:11:02Z | plan | automatico | persona | 0.22.0 |
| 2026-12-15T12:20:53Z | approve | automatico | persona | 0.22.0 |
| 2026-12-16T03:34:02Z | start | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-15T12:17:41Z | diseno | agente:afc13f6911a5ef07b | 62 | 111634 | 2459733 | 24258 | 46 | 2595687 | - | - |
