---
id: TASK-040a
titulo: "ensayo y preparacion con la 0.23 (parte a de TASK-040)"
tipo: feature
sprint: 4
etiquetas: []
complejidad: null
modelo_sugerido: sonnet
estado: en-curso
plan_aprobado: true
rama: feature/task-040-f4-5-punto-de-relevo
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 1214659
tokens_implementacion: null
tokens_revision: null
creado: 2026-11-14
actualizado: 2026-12-19
dependencias: [TASK-039, TASK-064c, TASK-217b]
---
## Objetivo

Parte a del troceo de TASK-040 (F4-5 Punto de relevo), partes TASK-040a, TASK-040b en la rama feature/task-040-f4-5-punto-de-relevo.

Objetivo: dejar `develop` sin tareas a medias y con todo lo que la migracion real necesita, despues de demostrar el recorrido entero en una copia.

Objetivo de la tarea entera:

> Punto de relevo: TaskCodeTwo pasa a desarrollarse con la 2.0
>
> Tarea F4-5 del plan (docs/plan/PLAN-TASKCODE-2.md). Dependencias en el plan: F4-4, F9-2.
>
> Estrategia de Carlos (2026-12-18, patron estrangulador; ver docs/plan/PLAN-CIERRE.md): esta tarea migra ESTE repo a tc2 antes de la 2.0.0, tras la convivencia (TASK-217); desde ahi el panel y los arreglos que queden se hacen ya con tc2. Quitar cualquier indicio de TaskCode legacy lo hace esta tarea, no tc2: tc2 da las ordenes `git rm` y esta tarea las ejecuta en un commit, limpia `.claude/` a mano y comprueba que no queda rastro. Ya no depende del piloto de Topoplanet (TASK-069b), que pasa a despues de la 2.0.0.

## Criterios de aceptacion

- [ ] Copia en `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-040` como en TASK-215 (`git clone --no-local`, `origin` a un bare local, `core.hooksPath` vacio, `remote -v` y `--get-regexp "^(remote|url)\."` anotados antes de escribir nada)
- [ ] En la copia, el recorrido completo: `--simular` (hash, precondiciones=0), `--plan`, merge local, `--informe --desde` con `perdidos=0`, `desinstalar --taskcode --proyecto --desde`, commit de los `git rm`, `tc2 doctor` sin aviso de la 0.23 y busqueda final vacia, con las cifras anotadas
- [ ] TASK-069b devuelta a `00-planificadas` con su `planificacion/` intacta
- [ ] `.github/scripts/comprobar-repo.sh` sin las comprobaciones a)-c) (`:25-122`), como manda el ADR F1-1 (`docs/adr/F1-1-carpeta-fija-y-rama-de-estado.md:154-158`); comentario `:9-11` y `.github/workflows/ci.yml:1` ajustados
- [ ] `.gitignore:9` (`.claude/`) pasa a `.claude/*` + `!.claude/settings.json`, y se commitea `.claude/settings.json` con `enabledPlugins."taskcode-plugin@taskcode-marketplace": false` y la `statusLine` de tc2
- [ ] El `--config` de la 2.0, fuera del repo, en la carpeta de pruebas de la tarea

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-19T02:20:27Z | plan | automatico | persona | 0.22.0 |
| 2026-12-19T02:26:17Z | approve | automatico | persona | 0.22.0 |
| 2026-12-19T02:26:19Z | start | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-19T02:25:28Z | diseno | agente:a11a92d72a6e589b6 | 54 | 65749 | 1130463 | 18393 | 31 | 1214659 | - | - |
