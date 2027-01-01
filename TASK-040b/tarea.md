---
formato: 2
id: "TASK-040b"
titulo: "corte y limpieza con tc2 (parte b de TASK-040)"
tipo: "feature"
sprint: 4
etiquetas: []
complejidad: null
carril: "funcionalidad"
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-040b-corte-y-limpieza"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "opus", skills: [], regla: null, agentes: ["taskcode-plugin:brainstorm-arquitectura", "taskcode-plugin:brainstorm-riesgos", "taskcode-plugin:brainstorm-unificador"], reglas: ["M05", "S02", "S05"], senales: ["puertas-seguridad:palabra:merge"], inventario: "0afccbb2f049", catalogo: "d9bb852737b6"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M05"], senales: ["puertas-seguridad:palabra:merge"], inventario: "0afccbb2f049", catalogo: "d9bb852737b6"}
  revision: {agente: "general-purpose", modelo: "opus", skills: ["taskcode-plugin:rust-wasm-reviewer"], regla: null, reglas: ["M05", "S08", "S11", "S12", "S14"], senales: ["puertas-seguridad:palabra:merge", "puertas-seguridad:ruta:.claude/**"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer", "desviacion:.gitignore"]}
estimacion:
  calculada: "2026-12-19T15:16:47Z"
  nivel: "repo"
  n: 235
  por_fase: {implementacion: [45, 65], rondas: [0, 45], cierre: [36, 59]}
  total: [95, 144]
  agente: null
tokens_diseno: 1878395
tokens_implementacion: null
tokens_revision: 2509804
creado: "2026-12-19"
actualizado: "2026-12-19"
dependencias: ["TASK-040a"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte b del troceo de TASK-040 (F4-5 Punto de relevo), partes TASK-040a, TASK-040b en la rama feature/task-040-f4-5-punto-de-relevo.

Objetivo: TaskCodeTwo migrado sin perdida y sin rastro operativo de la 0.23, con esta parte trabajada ya con tc2.

## Criterios de aceptacion
- [ ] Migracion real hecha y su PR mergeado; `tc2 actualizar --informe --desde <sha>` con `perdidos=0` anotado
- [ ] `tc2 desinstalar --taskcode --proyecto --desde <sha>` aplicado y sus ordenes `git rm` (`docs/BOARD.md`, `docs/INDEX.md`, ...) en un unico commit que llega a `develop`
- [ ] `CLAUDE.md` (`:3`, `:11`, `:14-33`), `README.md` (`:9-10`) y `.gitignore:5` reescritos o retirados para el flujo de tc2
- [ ] `tc2 doctor` sin el aviso de la 0.23 activa (TASK-217a) y la busqueda final con su lista blanca sin resultados
- [ ] TASK-040b recorre plan → aprobar → empezar → revision → terminar con `tc2`

## Autorrevision

- 4D — 4b417fc6: helper buscado (comun::Fixture, GIT_CEILING_DIRECTORIES de doctor.rs/recursos.rs reutilizado), usos buscados (CARGO_MANIFEST_DIR que lee el repo: 4 sitios, 2 afectados), criterios citados (2, 3 y 4; tests rotos por el corte), 3 tests mutados (hallazgos sin techo: rojo; plataforma con la cita vieja: rojo; corpus sin fixture: rojo)

## Resultado

Primera tarea de este repo con el ciclo entero de `tc2` (plan → approve → start → review → finish).

### Corte (migracion real, fuera de tarea; criterio 1)

- `tc2 actualizar --simular` → `tareas=262 descartadas=0 precondiciones=0 plan=7be3d7e2...`.
- `tc2 actualizar --plan 7be3d7e2...` (1641 s) → `tareas=262/262 formato2=262/262 diferencias=0 roadmap=iguales historia=262/262 follow=262/262`; publico `taskcodetwo/tareas` (ca541ba1) y `actualizar/formato-2` (4cfa5dbf).
- PR #1 mergeado con merge commit en `develop` (7402b967). Develop antes del corte: `de0a996c`.
- `tc2 actualizar --informe --desde de0a996c...` → `tareas=262 campos=5764 config=4 ficheros=2004 locales=39 cambiados=0 perdidos=0`; repetido antes de `desinstalar`, igual.
- Arranque de tc2 (PR #2, 97f77aa2): `.taskcode/personas.yml` (charliebk), `modo_revision: local`, `/.taskcodetwo/` en `.gitignore` (de `tc2 init`).

### Commits de la tarea (rama `feature/task-040b-corte-y-limpieza`)

- A `3b9d39f5`: `.claude/settings.json` (plugin `taskcode-plugin@taskcode-marketplace` a `false`, status line `tc2 estado --stdin`) y comentario de `.gitignore` en presente correcto (MENOR H1 de la 040a). Con el, `tc2 doctor` en el worktree ya no da `legado taskcode-plugin aviso` (criterio 4).
- B `5d141828`: `tc2 desinstalar --taskcode --proyecto --desde de0a996c...` → `borra=41 conserva=1 persona=2 pendiente=0` (los 41 de `.git/taskcode/`, cada uno con copia en `ca541ba1:legado/git-taskcode/...`); un unico commit con sus dos ordenes `git rm -- docs/BOARD.md docs/INDEX.md` (criterio 2).
- C `6d9bceaf` y `1baaba8a`: `CLAUDE.md` y `README.md` al flujo de tc2; `.gitignore:5` reescrito conservando `/logs/` (riesgos: `desinstalar` conserva `logs/`) (criterio 3).
- D `23a9dbac`, revertido en `32b06c61`: `confianza_incluye` en `.taskcode/config.yml` subia el carril a `riesgo-alto` (`tc2 auto` → `detener motivo=vuelve-a-plan`); por decision de Carlos sale a la TASK-221.
- `c5a5aea5`: `tests/hallazgos.rs` se lanza fuera del repo (`GIT_CEILING_DIRECTORIES`, `GIT_DIR` inexistente); tras el corte leia la config real del repo y perdia el aviso `config-de-base-no-leida`.
- `4b417fc6`: la evidencia observada de TASK-021/022 pasa a `crates/tc2/tests/fixtures/observado/` (las 12 fixtures de plataforma la citan alli); `tests/tarea.rs` lee una muestra fija de 40 tareas de la 0.16 copiadas byte a byte de `de0a996c` (`tests/fixtures/corpus-016/`), con `assert_eq!(n, 40)` en vez de `n >= 90`. Sin esto, `develop` quedaba en rojo tras el PR #1.
- `tc2 verificar --perfil rapida` → `verificar ok resultado=verde segundos=2607` (en `4b417fc6`; el revert solo devuelve `.taskcode/config.yml` a la base).

### Busqueda final (criterio 4)

`git grep -n -I -E 'taskctl|taskcode-plugin|TaskCode 0\.(1|2)'` con la lista blanca cerrada antes de buscar:

- Rutas excluidas (documentacion del producto o historia, decision de Carlos): `docs/adr/**`, `docs/plan/**`, `docs/auditoria*`, `CHANGELOG.md`, `crates/**` (tests y la migracion), `docs/guia*.md`, `docs/distribucion/**`, `docs/ci/**`, `instalar/**`, `plugin/skills/*/LICENSE`, `xtask/**`.
- Excepciones por texto exacto de linea (7): la clave del propio interruptor en `.claude/settings.json`; los comentarios de `.gitignore` sobre `logs/` y sobre `settings.json`; el punto 7 de `CLAUDE.md` (convivencia con la 0.23); `README.md` (migradas sin perdida; requisitos y auditoria de la 0.16).
- Resultado: 0 lineas fuera de la lista blanca. Ninguna referencia operativa a `taskctl` queda en el repo.

### Hallazgos del uso real de tc2 (para TASK-210)

- Las partes troceadas con la 0.23 heredan la rama de la madre (`feature/task-040-...`) y `tc2 start` las rechaza con `rama-invalida`; se corrigio a mano en el `tarea.md` de la rama de estado (`fb3aa78a`). Afecta a toda parte troceada migrada.
- `tc2 identidad` sin `personas.yml` en `origin/develop` no deja la cache y no lo dice con claridad al ejecutarse desde el script; la primera vez parecio ir bien.
- `doctor` da `status-line aviso motivo=pegar-a-mano` sobre `.claude/settings.local.json` aunque la status line ya este en `.claude/settings.json` del proyecto.
- `desinstalar` escribe sus ordenes `git rm` en stderr: PowerShell lo pinta como `NativeCommandError` aunque el resultado sea `ok`.
- No hay orden para devolver al plan una tarea en curso (`tc2 plan` solo admite `planificada`/`en-diseno`).
- `tc2 new --tipo` no admite `chore`.
- `review` exige la identidad de agente: la App tuvo que instalarse en el repo a mano desde la web (la API no deja sin token de App).
- `tc2 review` avisa `dominio-sin-revisora:puertas-seguridad`, `no-instalado:taskcodetwo:code-quality-reviewer` y `desviacion:.gitignore` (el cambio de `.gitignore` esta en el criterio 3: falso positivo).

### Revision por pares (local, ronda 1)

- Revisora `taskcode-plugin:rust-wasm-reviewer` (opus, agente independiente) sobre `32b06c61`; `tc2 hallazgos validar` → `aceptados=1 rechazados=0`; veredicto `verde` (0 CRITICO, 0 IMPORTANTE, 1 MENOR); informe `TASK-040b/revision/revision-ia-32b06c61fb57.json`.
- Reproduccion en clon: `hallazgos` 13/13, `plataforma` 19/19, `plataforma_gitlab` 13/13, `tarea` 9/9 (1 ignorado); 40/40 fixtures con el mismo blob que en `de0a996c`. Mutantes: quitar `GIT_CEILING_DIRECTORIES` o `current_dir` → rojo; borrar una tarea del corpus → rojo (`assert_eq!(n, 40)`).
- MENOR R1 (no corregido, ciclo corto): `crates/tc2/tests/hallazgos.rs:52` pone `GIT_DIR`, que tc2 ya quita del entorno de cada `git` (`puerto.rs`, `ENTORNO_QUITADO`): linea inerte, y la cabecera del modulo aun le atribuye el aislamiento. Queda para la TASK-210.

## Duracion

| fase | estimado_min | real_min | error_min | relativo | razon |
|---|---|---|---|---|---|
| implementacion | 45 | 45 | 0 | 0.00 | 1.00 |
| rondas | 0 | 0 | 0 | 0.00 | 0.00 |
| cierre | 36 | 7 | 29 | 4.39 | 5.39 |
| total | 95 | 52 | 43 | 0.84 | 1.84 |

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-19T15:04:35Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-19T15:16:01Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-19T15:16:47Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-19T18:17:59Z | review | automatico | agente | 0.1.0-rc.1 |
| 2026-12-19T18:24:40Z | finish | automatico | persona | 0.1.0-rc.1 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-19T18:24:40Z | diseno | agente:ae63ed1249e733d35 | 40 | 44281 | 628769 | 10640 | - | 683730 | - | - |
| 2026-12-19T18:24:40Z | diseno | agente:aaa9df783f3c39cb4 | 32 | 48743 | 525888 | 13477 | - | 588140 | - | - |
| 2026-12-19T18:24:40Z | diseno | agente:accf9028f816a341e | 30 | 62825 | 532547 | 11123 | - | 606525 | - | - |
| 2026-12-19T18:24:40Z | revision | agente:ac42e23ad1733aa43 | 46 | 127900 | 2363555 | 18303 | - | 2509804 | - | - |

## Modelos

| fuente | modelo |
|---|---|
| agente:aaa9df783f3c39cb4 | claude-opus-5-5 |
| agente:ac42e23ad1733aa43 | claude-opus-5-5 |
| agente:accf9028f816a341e | claude-opus-5-5 |
| agente:ae63ed1249e733d35 | claude-opus-5-5 |
