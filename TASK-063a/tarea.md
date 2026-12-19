---
formato: 2
id: "TASK-063a"
titulo: "planificar y --simular con movimientos, config, precondiciones y estado real (parte a de TASK-063)"
tipo: "feature"
sprint: 9
etiquetas: []
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-063-f9-1-taskctl-actualizar-simular"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 297006
tokens_implementacion: 12921466
tokens_revision: 8870160
creado: "2026-11-14"
actualizado: "2026-12-10"
dependencias: ["TASK-013", "TASK-020"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte a del troceo de TASK-063 (F9-1 taskctl actualizar --simular), partes TASK-063a, TASK-063b en la rama feature/task-063-f9-1-taskctl-actualizar-simular.

`planificar` como funcion pura de lectura con su hash y `tc2 actualizar --simular`, que imprime los movimientos de tareas, la config antes y despues, las precondiciones y el estado real, sin cambiar un byte. Cubre los dos criterios de la tarea para estos bloques. Unos 55 min.

Objetivo de la tarea entera:

> `taskctl actualizar --simular`: informe de lo que cambiaría al pasar un proyecto de la 0.16 a la 2.0
>
> Tarea F9-1 del plan (docs/plan/PLAN-TASKCODE-2.md). Dependencias en el plan: F1-12, F2-5.

## Criterios de aceptacion

- [x] `tc2 actualizar --simular` sobre copias de ToolsaWeb y de OpenDockTrading no cambia ningun fichero (el hash del arbol y de `.git` es igual antes y despues) y lista: - cada tarea (`de -> a`); - las archivadas a `descartada`, con su motivo; - la config antes y despues; - las precondiciones.
- [x] Dos llamadas seguidas dan el mismo hash de plan; con `formato: 2` el plan sale vacio y con codigo 0
- [x] `--json` y salida en espanol e ingles por el catalogo i18n, como las demas ordenes
- [x] `actualizar --cli` sigue funcionando igual (los tests de `actualizar_cli` en verde)

## Resultado

Implementado (`crates/tc2/src/migrar.rs`, despacho en `lib.rs`, catalogo `actualizar.rs`):
- `tc2 actualizar --simular` lee el HEAD por `Vista` (ls-tree y un solo `cat-file --batch`) y `status --porcelain`, sin escribir nada.
- Da una linea `accion` por tarea (`mover`/`descartar` con `a`, `estado`, `claves-retiradas` y el `motivo` de `## Descartada`, o `a-pedir`), por clave de config (conservar, renombrar y anadir `formato` valor=2), por la rama de estado y por el marcador. Las precondiciones son las tareas a medias y el arbol sucio.
- La linea final lleva los totales y el sha256 del plan. Con `formato: 2` sale `sin-cambios`; una config 2.0 invalida, de formato mas nuevo o con YAML roto se rechaza con el motivo de `config`. Sin `--simular`, uso; `--cli` sigue en la autoactualizacion.

Evidencia:
- Clon de OpenDockTrading: 96 tareas, 2 descartadas con motivo y 192 claves retiradas, como el ADR; 0 cambios y el mismo hash dos veces.
- Clon de ToolsaWeb: 441 tareas, 28 descartadas y 3 precondiciones, en 1,9 s.
- La revision lo reprodujo byte a byte, con `.git` y mtimes.
- Tests: `actualizar_proyecto` (4) y `actualizar_cli` (12) en verde; verificacion rapida en verde.

Revision:
- Ronda 1. Rust: IMP-1 (config 2.0 invalida planificada como 0.16) y MEN-1..3, corregidos; MEN-4 (worktree enlazado, el plan sale de la carpeta principal) y MEN-5 (`Accion` propia en vez de `plan_dato::Accion`), aceptados para F9-2. Calidad: MEN-1 y MEN-2 (textos), corregidos.
- Ronda 2: aprobada. MEN-6 (dos claves `aviso`) y MEN-7 (`config-config-invalida`), corregidos con verificar-menores.

No corregido: MEN-4 y MEN-5 (ver arriba). Los bloques de uso, «hecho a mano» y sin clasificar van en la TASK-063b.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-10T16:02:12Z | plan | automatico | persona | 0.22.0 |
| 2026-12-10T16:11:05Z | approve | automatico | automatico | 0.22.0 |
| 2026-12-10T16:11:07Z | start | automatico | persona | 0.22.0 |
| 2026-12-10T16:52:53Z | review | automatico | persona | 0.22.0 |
| 2026-12-10T17:44:53Z | review | automatico | persona | 0.22.0 |
| 2026-12-10T18:39:39Z | finish | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-10T16:10:19Z | diseno | agente:a10b83b243947065d | 14 | 61211 | 227272 | 8509 | 21 | 297006 | - | - |
| 2026-12-10T16:52:53Z | implementacion | sesion:942a5ce5-2815-4c33-ad99-605763613359 | 92 | 72110 | 12814033 | 35231 | 2 | 12921466 | - | - |
| 2026-12-10T17:18:36Z | revision | agente:acccba4e1547402ac | 72 | 139647 | 4075469 | 26176 | 6 | 4241364 | 1 | rust-wasm-reviewer |
| 2026-12-10T17:18:36Z | revision | agente:ac704caf8d4d011ff | 18 | 94446 | 638122 | 5835 | 7 | 738421 | 1 | code-quality-reviewer |
| 2026-12-10T18:14:11Z | revision | agente:a9485cbcd04d48b47 | 28 | 107345 | 1202449 | 12401 | 2 | 1322223 | 2 | rust-wasm-reviewer |
| 2026-12-10T18:14:11Z | revision | agente:a28f139a7c39b9884 | 56 | 105940 | 2444940 | 17216 | 5 | 2568152 | 2 | code-quality-reviewer |

## Autorrevision

- rust-wasm-reviewer — 4a6f40d0
- code-quality-reviewer — 4a6f40d0
- 4D — 4a6f40d0: helper buscado (Vista::nueva y leer_varios para leer el commit con un cat-file --batch, LineaAccion de init y desinstalar, tarea::leer y yaml::partir, config::leer, git::commit_de, exigir y localizar_principal, huella, distribucion::sha256; GIT_OPTIONAL_LOCKS ya lo fija el puerto y se quito el entorno propio), usos buscados (despacho de actualizar y sin-cli en src y tests), criterios citados (TASK-063a, ADR F1-12 decisiones 1 y 2, decision de Carlos de trocear), 8 tests mutados (1 equivalente, quitado)
- rust-wasm-reviewer — 739ef4ca
- code-quality-reviewer — 739ef4ca
- 4D ronda 1 — 739ef4ca: helper buscado (config::Motivo e Invalida para distinguir la 0.16 de una 2.0 invalida; id_de_carpeta para el ID canonico), usos buscados (lectores de config::leer y de id_de_carpeta en migrar), criterios citados (IMP-1, MEN-1, MEN-2 y MEN-3 de rust-wasm; MEN-1 y MEN-2 de code-quality), 4 tests mutados
- 4D menores — 047f5c58: helper buscado (Motivo::nombre de config, el mismo que usan init y config), usos buscados (claves aviso en migrar y motivos config-* en tests), criterios citados (MEN-6 y MEN-7 de la ronda 2 de rust-wasm), 2 tests mutados

## Verificacion ligera

- 2026-12-10T18:14:26Z: ronda 2; commit revisado 8fbe82daaf6c632372fd47ad4db9c515d9934ad8; commit verificado 047f5c58128556e27cb3eb8deaf69b797bf7e359; ficheros: crates/tc2/src/migrar.rs, crates/tc2/tests/actualizar_proyecto.rs; corregidos: MEN-6, MEN-7; pendientes: ninguno

## Duracion

- Estimada: 55 min
- Real (de la rama abierta al cierre con merge, sin pausas): 149 min
- Paso de la hora: 149 min reales frente a 55 estimados
- Cierre (finish): 1493 s, de 2026-12-10T18:14:46Z a 2026-12-10T18:39:39Z
