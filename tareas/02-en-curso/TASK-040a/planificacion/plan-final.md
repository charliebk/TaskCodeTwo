# Plan — TASK-040: Punto de relevo: migrar este repo a tc2

(Es la respuesta del unico rol de brainstorm, arquitectura, volcada aqui por
quien orquesta. Con un solo rol no hay unificador ni desacuerdos que
resolver; en su lugar, el plan senala lo que ese rol no cubrio.)

## Enfoque propuesto

Duracion estimada: 50 min (parte a del troceo; la tarea entera estimaba 95 min)

El problema de forma: `tc2 actualizar` no puede migrar este repo mientras TASK-040 exista. Cualquier tarea en `en-diseno`, `en-curso` o `en-revision` es una precondicion que bloquea (`crates/tc2/src/migrar.rs:69` y `:456-463`) y `validar` rechaza el plan con `precondiciones > 0` (`crates/tc2/src/migrar/aplicar.rs:45-50`). Hoy hay dos a medias: `tareas/01-en-diseno/TASK-040` y `tareas/01-en-diseno/TASK-069b`. Las de `00-planificadas` se mueven sin problema (`migrar.rs:392-398`). Sin tocar tc2, el corte cae entre dos tareas:

1. **TASK-040a, con `taskctl` (0.23)**: ensayo en una copia y deja el repo listo para migrar (TASK-069b de vuelta a planificadas, comprobaciones a)-c) de la CI retiradas, `.claude/settings.json`). Termina con `taskctl finish`.
2. **Corte, fuera de toda tarea y con `develop` limpio**: `tc2 actualizar --simular --config <f>` → `--plan <hash>` → PR `actualizar/formato-2` → merge → `--informe --desde <sha>` con `perdidos=0`. La rama de codigo pierde `tareas/` y gana `/tareas/` en `.gitignore` (`crates/tc2/src/migrar/historia.rs:16-17`). Despues, sesion nueva de Claude Code.
3. **TASK-040b, con `tc2` de principio a fin**: `desinstalar --taskcode`, commit de los `git rm`, `CLAUDE.md` y `README.md` al flujo de tc2, busqueda final y cierre con tc2; la evidencia del corte va en su `## Resultado`.

## Troceo

### Parte a: ensayo y preparacion con la 0.23
Objetivo: dejar `develop` sin tareas a medias y con todo lo que la migracion real necesita, despues de demostrar el recorrido entero en una copia.
- [ ] Copia en `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-040` como en TASK-215 (`git clone --no-local`, `origin` a un bare local, `core.hooksPath` vacio, `remote -v` y `--get-regexp "^(remote|url)\."` anotados antes de escribir nada)
- [ ] En la copia, el recorrido completo: `--simular` (hash, precondiciones=0), `--plan`, merge local, `--informe --desde` con `perdidos=0`, `desinstalar --taskcode --proyecto --desde`, commit de los `git rm`, `tc2 doctor` sin aviso de la 0.23 y busqueda final vacia, con las cifras anotadas
- [ ] TASK-069b devuelta a `00-planificadas` con su `planificacion/` intacta
- [ ] `.github/scripts/comprobar-repo.sh` sin las comprobaciones a)-c) (`:25-122`), como manda el ADR F1-1 (`docs/adr/F1-1-carpeta-fija-y-rama-de-estado.md:154-158`); comentario `:9-11` y `.github/workflows/ci.yml:1` ajustados
- [ ] `.gitignore:9` (`.claude/`) pasa a `.claude/*` + `!.claude/settings.json`, y se commitea `.claude/settings.json` con `enabledPlugins."taskcode-plugin@taskcode-marketplace": false` y la `statusLine` de tc2
- [ ] El `--config` de la 2.0, fuera del repo, en la carpeta de pruebas de la tarea
Duracion estimada: 50 min

### Parte b: corte y limpieza con tc2
Objetivo: TaskCodeTwo migrado sin perdida y sin rastro operativo de la 0.23, con esta parte trabajada ya con tc2.
- [ ] Migracion real hecha y su PR mergeado; `tc2 actualizar --informe --desde <sha>` con `perdidos=0` anotado
- [ ] `tc2 desinstalar --taskcode --proyecto --desde <sha>` aplicado y sus ordenes `git rm` (`docs/BOARD.md`, `docs/INDEX.md`, ...) en un unico commit que llega a `develop`
- [ ] `CLAUDE.md` (`:3`, `:11`, `:14-33`), `README.md` (`:9-10`) y `.gitignore:5` reescritos o retirados para el flujo de tc2
- [ ] `tc2 doctor` sin el aviso de la 0.23 activa (TASK-217a) y la busqueda final con su lista blanca sin resultados
- [ ] TASK-040b recorre plan → aprobar → empezar → revision → terminar con `tc2`
Duracion estimada: 45 min

## Reutilizacion (Regla 4D)

- `tc2 actualizar` (`--simular`, `--plan`, `--informe`, `--desde`, `--config`, `--inventario`; `crates/tc2/src/i18n/catalogo/actualizar.rs:42`): sin cambios en tc2.
- `tc2 desinstalar --taskcode --proyecto --desde <sha>` (TASK-093a) con su candado `perdidos=0`.
- Aviso de `tc2 doctor` (`crates/tc2/src/doctor/legado.rs`) como comprobacion de que la 0.23 esta apagada.
- Status line de tc2, que calla fuera del formato 2 (TASK-217b): puede ir en `settings.json` antes del corte.
- Copia blindada de TASK-215.
- Nuevo: `.claude/settings.json` y su excepcion en `.gitignore` (`.claude/` esta ignorado entero, `.gitignore:9`); el fichero del `--config` fuera del repo. Sin script ni `xtask` para la busqueda: un `git grep` con lista blanca anotado en el Resultado.
- `.taskcode/config.yml` no es rastro: es la ruta de la config de la 2.0 (`crates/tc2/src/config/mod.rs:39`).

## Lo que el rol no cubrio

- Solo arquitectura; riesgos, testing y dominio no se revisaron aparte.
- Criterio «cumple F4-5»: mirada la fila del plan (`docs/plan/PLAN-TASKCODE-2.md:372`), no los requisitos de `REQUISITOS-FUNCIONALES.md`.
- F9-8b (10 tareas con la 2.0) queda en TASK-092 (hito de pruebas).
- Sin comprobar si `actualizar --plan` o `pr_pendiente` (`aplicar.rs:404`) llaman a `gh`; el ensayo lo dira y la copia blindada lo contiene.

## Riesgos aceptados y que los contiene

- La migracion real rompe datos: ensayo completo en la copia, `--informe` con `perdidos=0` antes de `desinstalar` (candado de TASK-093a) y `actualizar --deshacer`.
- La CI del PR de migracion sale roja porque desaparece `tareas/`: retirar a)-c) en la parte a.
- El guardian de la 0.23 bloquea merges en formato 2: `settings.json` en la parte a y sesion nueva tras el corte. `~/.claude/settings.json` no se toca (CivilBoots y Topoplanet lo necesitan).
- El ensayo toca GitHub: copia blindada (bare como `origin`, hooks vacios).

## Plan de pruebas

- Migradas sin perdida: `--informe --desde` con `perdidos=0` en la copia y en el real; mutacion en la copia: borrar una tarea de la rama de estado → `perdidos>0`.
- Trabajadas con la 2.0: `tc2 board` muestra TASK-040b terminada y su merge sale de `tc2`.
- Desinstalar aplicado: `desinstalar --taskcode --simular` posterior sin nada pendiente y `git show --stat` del commit de `git rm`; mutacion: dejar `docs/INDEX.md` → la simulacion lo lista.
- `.claude/` sin la 0.23: `tc2 doctor` sin aviso; mutacion: plugin a `true` → doctor avisa.
- Sin rastro: `git grep -nE "taskctl|taskcode-plugin|TaskCode 0\\.(1|2)"` con la lista blanca → 0 lineas; mutacion: `taskctl board` en `CLAUDE.md` → aparece.
- CI de la parte a: `comprobar-repo.sh` en verde sin `tareas/`; mutacion: restaurar a) → falla.

## Lo que necesita decision de una persona

1. Donde cae el corte: (a, recomendada) troceo 040a con la 0.23, migracion entre tareas y 040b con tc2; (b) archivar TASK-040 y crear una tarea nueva en tc2; (c) cambiar tc2 para admitir tareas a medias (descartada: reabre `A_MEDIAS` del ADR F1-12).
2. TASK-069b: (a, recomendada) devolverla a planificadas con su `planificacion/`; (b) archivarla con motivo.
3. Comprobaciones a)-c) de `comprobar-repo.sh`: (a, recomendada) retirarlas (`F1-1:157`); (b) moverlas a la rama de estado.
4. Lista blanca de la busqueda: (a, recomendada) excluir historial, `legado/`, `crates/`, `docs/adr`, `docs/plan`, `docs/auditoria*` y `CHANGELOG.md`, y limpiar solo lo operativo (`CLAUDE.md`, `README.md`, `.gitignore`, `.github/scripts`, BOARD e INDEX); (b) reescribir tambien la documentacion.
5. Quien mergea el PR de la migracion real: (a, recomendada) Carlos en GitHub; (b) el agente.

## Decidido por la persona

- Corte: trocear en 040a (con taskctl: ensayo y preparacion) y 040b (con tc2: limpieza y cierre); la migracion real va entre las dos, fuera de toda tarea.
- TASK-069b: vuelve a planificadas conservando su planificacion/.
- Comprobaciones a)-c) de comprobar-repo.sh: se retiran (lo recomendado, segun el ADR F1-1).
- Busqueda sin rastro: solo lo operativo (CLAUDE.md, README.md, .gitignore, scripts de CI, BOARD e INDEX); se excluyen historial, legado/, crates/, docs/adr, docs/plan, auditorias y CHANGELOG.
- El PR de la migracion real lo mergea Carlos en GitHub.

## Troceo aceptado

Troceo aceptado por una persona el 2026-12-19: TASK-040a, TASK-040b, todas en la misma rama. Este plan es el de TASK-040a; las demas partes se planifican al empezarlas.
