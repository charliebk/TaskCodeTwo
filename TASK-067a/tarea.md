---
formato: 2
id: "TASK-067a"
titulo: "catalogo comun y ningun contenido hostil ejecuta codigo (parte a de TASK-067)"
tipo: "feature"
sprint: 9
etiquetas: []
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-067-f9-5-prueba-de-seguridad"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 2985780
tokens_implementacion: 21065816
tokens_revision: 5721835
creado: "2026-11-14"
actualizado: "2026-12-13"
dependencias: ["TASK-053"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte a del troceo de TASK-067 (F9-5 Prueba de seguridad), partes TASK-067a, TASK-067b en la rama feature/task-067-f9-5-prueba-de-seguridad.

Entrega el catalogo hostil compartido en `tests/comun/catalogo.rs` (trasladado de `inyeccion.rs`), los casos SEG de la superficie `ejecucion` y `tests/seguridad.rs` con los dos tests de ejecucion; si destapa un hueco (p. ej. hooks versionados), su correccion en un punto unico de produccion y el ajuste de los E2E de la 066d/188.

Objetivo de la tarea entera:

> Prueba de seguridad (PR malicioso, config hostil, inyección en tareas)
>
> Tarea F9-5 del plan (docs/plan/PLAN-TASKCODE-2.md). Dependencias en el plan: F6-7.

## Criterios de aceptacion

- [x] Los auxiliares del catalogo se trasladan a `tests/comun/catalogo.rs`; `inyeccion.rs` sigue en verde con los mismos 15 casos y sin copias de esos auxiliares
- [x] Ninguna orden del barrido (`verificar`, `verificar --hook`, `carril`, `revisoras`, `new`, `import`, `plan`, `start`, `board`, `roadmap`) escribe el testigo con un PR hostil (script del cierre, orden y shell de `verificacion`, `derivados`, `huella_local`, `comando_sincronizacion`, `.githooks/` versionado) ni con titulos, objetivos, criterios o ficheros de `import` hostiles (`$(..)`, `&`, `%TESTIGO%`, `--upload-pack=`, `-` inicial); la rama sale como slug sin opciones de git

## Resultado

Implementado (commit f79e3bef; produccion: una constante y una linea):
- **Hueco real corregido.** Con `core.hooksPath` en hooks versionados, `tc2 new` ejecutaba los `reference-transaction` y `pre-push` que trajera un PR. `Git::comando` fija ahora `-c core.hooksPath=/dev/null` (`SIN_HOOKS`), que gana a `GIT_CONFIG_*` del entorno: ningun git de `tc2` ejecuta hooks. Es la decision 3 del plan (se corrige en un punto unico). La decision 4 (neutralizarlos siempre) se tomo por delegacion.
- **Consecuencia aceptada por esa decision, pendiente de la persona:** `tc2 guardar` y el push de la rama de la tarea tampoco ejecutan los hooks del proyecto (`pre-commit` de lint, `pre-push` de Git LFS). La premisa del plan («`tc2` solo hace commits de estado») no era cierta. Se abre TASK-189 para que Carlos decida.
- `tests/seguridad.rs`, con los casos SEG-01..07 del catalogo comun:
  - PR hostil: script, orden y shell, `derivados`, `huella_local`, `comando_sincronizacion` y `.githooks/`.
  - Texto hostil en `new` e `import`.
  - Despues de cada caso, el barrido de ordenes: cada una sale bien y no deja el testigo. La rama sale con el slug exacto.
  - Controles positivos: la base confiada si deja el testigo, y un `git commit` normal si ejecuta los hooks.
- **Traslados sin copia:**
  - El catalogo de `inyeccion.rs` va a `comun/catalogo.rs`, con `comprobar_catalogo(superficies, casos)`.
  - `Caso` de `verificar.rs` va a `comun/verificacion.rs`, con `Caso::sobre`.
- **Arrastrados por el cambio:**
  - El git falso de `git/estado.rs` busca el subcomando en el septimo argumento.
  - Dos tests de `actualizar_proyecto.rs` provocan el fallo del montaje con un filtro `smudge` obligatorio y `.git/info/exclude` de solo lectura, en vez de un hook.
  - Los E2E de equipo (TASK-066d y TASK-188) cuentan los push con `GIT_TRACE` en vez de un hook `pre-push` con `sleep 2`.

Verificacion:
- `cargo xtask verificar --perfil rapida` en verde: fmt, clippy `--all-targets` y toda la suite.
- E2E reales `equipo_real_contra_github` (38 s) y `equipo_real_contra_gitlab` (41 s) en verde tras el cambio: la carrera se ve sin la espera.
- Mutaciones, las 4 en rojo: sin `SIN_HOOKS`, `Cambiado` tomado como `Confiado`, rama sin slug y un caso SEG fuera de `CASOS_PR`.
- Los revisores hicieron otras 3 mutaciones, todas en rojo: quitar `SIN_HOOKS`, quitarlo solo en `Push`, `Fetch` y `Worktree`, y que `verificar` lance la orden con confianza `Nunca`, que pone en rojo a `verificar.rs`.

Revision (ronda 1): las dos revisoras aprueban; aprobada con correcciones por sus MENORES, todos aceptados (ciclo corto):
- R1-1 y M4: el git falso localiza el subcomando por posicion.
- M1: literal de `perfiles` frente a `config_con`, y rutas repetidas en `Caso::sobre`.
- M2: carrera del E2E sin ventana forzada. Mitigado: verificado con red una vez por plataforma.
- M3: `.git/info/exclude` de solo lectura no falla como root en Linux.

Lo que no se ha comprobado: `/dev/null` en Unix (se afirma por la semantica de `access()`); filtros, fsmonitor y textconv exigen config local que un PR no versiona (fuera del criterio; defensa en profundidad posible con `-c core.fsmonitor=false`).

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-13T06:47:43Z | plan | automatico | persona | 0.22.0 |
| 2026-12-13T06:55:32Z | approve | automatico | automatico | 0.22.0 |
| 2026-12-13T06:55:34Z | start | automatico | persona | 0.22.0 |
| 2026-12-13T07:45:07Z | review | automatico | persona | 0.22.0 |
| 2026-12-13T08:16:34Z | finish | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-13T06:55:16Z | diseno | agente:a38aaa67353e21186 | 82 | 104902 | 2855132 | 25664 | 56 | 2985780 | - | - |
| 2026-12-13T07:45:07Z | implementacion | sesion:d579cd00-f56b-4aed-a2cb-784b334c6317 | 194 | 259063 | 20725723 | 80836 | 30 | 21065816 | - | - |
| 2026-12-13T07:54:00Z | revision | agente:a93696ab0a8ea2c02 | 32 | 102174 | 1239623 | 7850 | 2 | 1349679 | 1 | rust-wasm-reviewer |
| 2026-12-13T07:54:00Z | revision | agente:ac51b761eae7b01c0 | 84 | 132128 | 4223347 | 16597 | 19 | 4372156 | 1 | code-quality-reviewer |

## Autorrevision
- rust-wasm-reviewer — f79e3bef
- code-quality-reviewer — f79e3bef
- 4D — f79e3bef: helper buscado (catalogo de inyeccion.rs y Caso de verificar.rs trasladados a comun, no copiados; sin lanzador con stdin en comun), usos buscados (todos los Command::new("git") de src: solo Git::comando fuera de tests unitarios; git falso de git/estado.rs y hooks de actualizar_proyecto.rs y agente_git/equipo.rs adaptados), criterios citados (criterio 1: traslado; criterio 2: barrido sin testigo y rama slug), 4 tests mutados (sin SIN_HOOKS, Cambiado como Confiado, rama sin slug, caso SEG fuera de CASOS_PR: los 4 en rojo)

## Duracion

- Estimada: 60 min
- Real (de la rama abierta al cierre con merge, sin pausas): 81 min
- Paso de la hora: 81 min reales frente a 60 estimados
- Cierre (finish): 1337 s, de 2026-12-13T07:54:17Z a 2026-12-13T08:16:34Z
