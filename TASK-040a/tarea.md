---
formato: 2
id: "TASK-040a"
titulo: "ensayo y preparacion con la 0.23 (parte a de TASK-040)"
tipo: "feature"
sprint: 4
etiquetas: []
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-040-f4-5-punto-de-relevo"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 1214659
tokens_implementacion: 24302467
tokens_revision: 1070203
creado: "2026-11-14"
actualizado: "2026-12-19"
dependencias: ["TASK-039", "TASK-064c", "TASK-217b"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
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

- [x] Copia en `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-040` como en TASK-215 (`git clone --no-local`, `origin` a un bare local, `core.hooksPath` vacio, `remote -v` y `--get-regexp "^(remote|url)\."` anotados antes de escribir nada)
- [x] En la copia, el recorrido completo: `--simular` (hash, precondiciones=0), `--plan`, merge local, `--informe --desde` con `perdidos=0`, `desinstalar --taskcode --proyecto --desde`, commit de los `git rm`, `tc2 doctor` sin aviso de la 0.23 y busqueda final vacia, con las cifras anotadas
- [x] TASK-069b devuelta a `00-planificadas` con su `planificacion/` intacta
- [x] `.github/scripts/comprobar-repo.sh` sin las comprobaciones a)-c) (`:25-122`), como manda el ADR F1-1 (`docs/adr/F1-1-carpeta-fija-y-rama-de-estado.md:154-158`); comentario `:9-11` y `.github/workflows/ci.yml:1` ajustados
- [x] `.gitignore:9` (`.claude/`) pasa a `.claude/*` + `!.claude/settings.json`, y queda preparado (probado en la copia; lo commitea la TASK-040b tras migrar, porque en este repo aun sin migrar apagaria `taskctl`) `.claude/settings.json` con `enabledPlugins."taskcode-plugin@taskcode-marketplace": false` y la `statusLine` de tc2
- [x] El `--config` de la 2.0, fuera del repo, en la carpeta de pruebas de la tarea

## Resultado

En este repo (rama de la tarea): ccf187d4 (TASK-069b vuelve a `00-planificadas` con `planificacion/` intacta; `taskctl` no tiene orden para esto: `git mv` + `estado: planificada`, ROADMAP regenerado), c213edc3 (`.github/scripts/comprobar-repo.sh` sin las comprobaciones a)-c) ni el `shopt -s nullglob`; cabecera, resumen y comentario/paso de `ci.yml` ajustados), 333d9401 (`.gitignore`: `.claude/*` + `!.claude/settings.json`; `git check-ignore` confirma que `settings.local.json` y `dashboard/` siguen ignorados). Sin codigo Rust.

Ensayo en la copia blindada `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-040` (`git clone --no-local`, `origin` a un bare local `origen.git`, `core.hooksPath` vacio en copia y bare; `remote -v`, `--get-regexp "^(remote|url)\."` y `ls-remote` anotados antes de escribir: nada apunta a GitHub, sin `insteadOf` ni `pushurl`). `tc2` compilado de 333d9401 (0.1.0-rc.1). Salidas en `evidencia/`.

- Integracion en `develop` de la copia sin `git merge`, **por decision de Carlos** (2026-12-18): el guardian de la 0.23 bloquea cualquier merge local de un commit sin verificacion de `taskctl`, tambien en la copia. Se hizo con `git merge-tree --write-tree` + `git commit-tree` de dos padres + `git update-ref`: 040a en 805f5d30 (padres a345dcd8, cbf1b1f2) y `actualizar/formato-2` en 05df1e87 (padres 805f5d30, 53f31f1d). Nada en el repo real ni en GitHub.
- `--simular` en 805f5d30: `tareas=262 descartadas=0 claves-legado=524 precondiciones=0 plan=ac221a41...`, 1 s.
- `--plan ac221a41...`: `esperando motivo=pr ... tareas=262/262 formato2=262/262 diferencias=0 roadmap=iguales historia=262/262 follow=262/262`, codigo 7, **1380 s** (`git subtree split` y `log --follow` sobre 3684 commits). Solo imprime la orden `gh pr create`, no la ejecuta. Un primer intento fallo (`motivo=criterio roadmap=distinto`) porque el cierre simulado a mano dejo el ROADMAP viejo; se deshizo entero sin publicar nada; `taskctl finish` real lo regenera.
- `--informe --desde 805f5d30`: `recuperaciones=0 tareas=262 campos=5764 config=4 ficheros=1990 perdidos=0`.
- Mutacion: rehacer el commit de migracion sin TASK-001 da `rechazada motivo=perdidos perdidos=28` (codigo 3); restaurado, `perdidos=0`. Un borrado posterior en la punta de la rama de estado no lo ve el informe (por diseno: compara con el commit de la migracion).
- `desinstalar --taskcode --proyecto --desde`: `persona=2` (`git rm -- 'docs/BOARD.md'`, `git rm -- 'docs/INDEX.md'`, `dato=legado`); ejecutadas en un commit (532 lineas borradas); un `--simular` posterior da `persona=0 pendiente=0`; `comprobar-repo.sh` en verde sin `tareas/` (249 enlaces, 0 fallos; con a) restaurado: 5 fallos, codigo 1).
- `tc2 doctor`: sin `settings.json`, `legado taskcode-plugin aviso motivo=habilitado`; con el `settings.json` preparado, `ok`; mutacion plugin a `true`, vuelve el aviso.
- Busqueda final con la lista blanca: 29 lineas; lo operativo (`CLAUDE.md`, `README.md`, `.gitignore:5`) lo limpia la 040b; `.claude/settings.json:3` es el propio interruptor; el resto es documentacion del producto sobre la convivencia (`docs/guia*.md:99`, `docs/distribucion/instalar.md`, `docs/ci/revision-ia.md:463`, `instalar/install.*`, `plugin/skills/*/LICENSE:39`, `xtask/src/workflows.rs:3118`): por la decision de Carlos (solo lo operativo) se suman a la lista blanca en la 040b.
- `--config` de la 2.0 (`evidencia/config-2.0.yml`): `verificacion.comando: 'cargo xtask verificar'`, `shell: 'cmd'`, perfiles `rapida` (timeout 3600) y `completa` (runner `windows`). Probado en un repo minimo: con `shell: 'bash'` tc2 resuelve `bash` al de WSL y falla (`execvpe(/bin/bash) failed`); con `cmd`, `verificar ok ... resultado=verde`; `pwsh` no esta instalado y `powershell` no es un valor valido. Eleccion: `cmd` (decision de Carlos: probar y elegir).

Revision (ronda 1, code-quality-reviewer): aprobada con correcciones; H1 MENOR aceptado (comentario de `.gitignore:8-9` en presente: se revisa en la 040b al commitear `settings.json`).

Pendiente para el corte y la 040b: `--plan` real tarda unos 23 min; tras migrar hara falta `tc2 confiar verificacion.comando` (y quiza `confianza_incluye`); `doctor` da otros avisos tras migrar (`instalacion gitignore/exclude falta`, `versionar sin-versionar`, `recursos no-instalados`) a revisar en la 040b; con la 0.23 activa en la sesion, el merge local en formato 2 se bloquea: el PR real lo mergea Carlos en GitHub. La copia se conserva para la 040b.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-19T02:20:27Z | plan | automatico | persona | 0.22.0 |
| 2026-12-19T02:26:17Z | approve | automatico | persona | 0.22.0 |
| 2026-12-19T02:26:19Z | start | automatico | persona | 0.22.0 |
| 2026-12-19T03:43:39Z | review | automatico | persona | 0.22.0 |
| 2026-12-19T04:23:42Z | finish | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-19T02:25:28Z | diseno | agente:a11a92d72a6e589b6 | 54 | 65749 | 1130463 | 18393 | 31 | 1214659 | - | - |
| 2026-12-19T03:43:39Z | implementacion | sesion:d579cd00-f56b-4aed-a2cb-784b334c6317 | 22 | 317712 | 2643104 | 10716 | 0 | 2971554 | - | - |
| 2026-12-19T03:43:39Z | implementacion | agente:aca6df1c0bde58b7e | 260 | 234011 | 21034131 | 62511 | 29 | 21330913 | - | - |
| 2026-12-19T03:46:57Z | revision | agente:a220e2aecb127ecff | 22 | 113389 | 945189 | 11603 | 6 | 1070203 | 1 | - |

## Autorrevision

- code-quality-reviewer — 333d9401
- 4D — 333d9401: helper buscado (tc2 actualizar/desinstalar/doctor existentes, procedimiento de copia de TASK-215; taskctl sin orden de devolver a planificadas), usos buscados (comprobaciones de tareas/ solo en comprobar-repo.sh; .claude/ en .gitignore), criterios citados, 3 mutaciones (perdidos, comprobacion a) restaurada, plugin a true)

## Duracion

- Estimada: 50 min
- Real (de la rama abierta al cierre con merge, sin pausas): 117 min
- Paso de la hora: 117 min reales frente a 50 estimados
- Cierre (finish): 2199 s, de 2026-12-19T03:47:03Z a 2026-12-19T04:23:42Z
