---
formato: 2
id: "TASK-192"
titulo: "Hooks desactivados de verdad en Windows: core.hooksPath sin /dev/null (F9-6 N3)"
tipo: "fix"
sprint: 9
etiquetas: ["seguridad", "git"]
complejidad: "simple"
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "fix/task-192-hooks-desactivados-de-verdad-en-windows"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: null
tokens_implementacion: 9466057
tokens_revision: 5228201
creado: "2026-12-13"
actualizado: "2026-12-14"
dependencias: []
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

La auditoria externa F9-6 (docs/auditoria/AUDITORIA-EXTERNA-2026-12-13.md, N3, MEDIO) muestra que core.hooksPath=/dev/null, la correccion de TASK-067a, en Windows se resuelve como C:/dev/null/<hook>, carpeta que cualquier usuario autenticado puede crear: no desactiva los hooks. Desactivarlos con una ruta que no pueda existir ni crear otro usuario.

## Criterios de aceptacion
- [x] En Windows, git -c core.hooksPath=<valor elegido> rev-parse --git-path hooks/pre-commit apunta a una ruta que tc2 controla o que no se puede crear (test unitario en git/puerto.rs)
- [x] Un hook pre-commit en la ruta que resolvia /dev/null no se ejecuta con tc2 guardar (test con la ruta de la unidad simulada dentro de la carpeta temporal)
- [x] La adenda F9-5 de docs/adr/F1-8-seguridad-modelo-de-amenazas.md recoge el cambio

## Resultado

- **Implementado**: `core.hooksPath` que pasa tc2 a cada git es ahora un
  fichero que existe: en Windows el propio `tc2.exe` (`current_exe`, o
  `%SystemRoot%\System32\ntdll.dll` si no se sabe); fuera, `/dev/null`.
  Bajo un fichero no puede existir ningun hook (`git/puerto.rs`,
  `sin_hooks` y `ruta_sin_hooks`).
- **Hallazgo de la reproduccion**: con Git 2.56.0.windows.4 el ataque de N3
  no se reproduce: ni `/dev/null` ni `\dev\null` ejecutan un `pre-commit`
  puesto en `X:\dev\null` (unidad de `subst`); solo la ruta completa con
  letra. El cambio queda como defensa en profundidad y la adenda TASK-192
  de F1-8 lo cuenta asi.
- **Criterio 1**: `git::puerto::tests::los_hooks_se_buscan_bajo_un_fichero`
  (el padre del hook existe y no es carpeta; rojo si se vuelve a
  `/dev/null` en Windows).
- **Criterio 2** (MEN-1 de calidad, aceptado): se cumple de forma trivial,
  porque con Git 2.56 tampoco corria antes del cambio. El test con `subst`
  (`un_hook_en_la_raiz_de_la_unidad_no_corre_con_guardar`) es un control de
  no regresion: rojo solo si tc2 apuntara los hooks a la raiz de su unidad.
- **Revision**: ronda 1, IMPORTANTES corregidos (el unitario fallaba fuera de
  Windows con `is_file`; el test de `subst` no distinguia el valor); MENORES
  de textos corregidos. Ronda 2 aprobada por los dos revisores. Sin
  ejecutar en Linux/macOS en local: lo confirma la CI.
- **Incidente**: en la ronda 1 un revisor creo por error 5 commits `t` en la
  rama del repo original; los deshizo (`reset` a 6998ef1b) y se comprobo
  con el reflog. No se subio nada.
- **No corregido (notas)**: la doc llama «fichero» a `/dev/null` fuera de
  Windows (es un dispositivo; el test ya lo acepta).

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-13T23:37:47Z | plan | automatico | persona | 0.22.0 |
| 2026-12-13T23:37:48Z | approve | automatico | automatico | 0.22.0 |
| 2026-12-13T23:37:49Z | start | automatico | persona | 0.22.0 |
| 2026-12-13T23:48:55Z | review | automatico | persona | 0.22.0 |
| 2026-12-13T23:59:29Z | review | automatico | persona | 0.22.0 |
| 2026-12-14T00:29:38Z | finish | automatico | persona | 0.22.0 |

## Autorrevision
- rust-wasm-reviewer — 67e7a15d
- code-quality-reviewer — 67e7a15d
- 4D — 67e7a15d: helper buscado (Git::comando ya pone el -c; git::prueba::carpeta, aislar y entorno para el unitario; Fixture, crear_rama_y_worktree y el tc2() de git_binario.rs para el de integracion), usos buscados (SIN_HOOKS solo en Git::comando; ejecutar_firmado pasa por comando), criterios citados (1: padre del hook es un fichero; 2: pre-commit en la raiz de la unidad de subst no corre con guardar; 3: adenda TASK-192 en F1-8), 3 tests mutados (vuelta a /dev/null y a \dev\null: rojo el unitario; raiz de la unidad con letra: rojo el de integracion)

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-13T23:48:55Z | implementacion | sesion:d579cd00-f56b-4aed-a2cb-784b334c6317 | 56 | 30964 | 9414675 | 20362 | 12 | 9466057 | - | - |
| 2026-12-13T23:59:12Z | revision | agente:ac219528a95a3eed9 | 52 | 106060 | 2257482 | 17040 | 4 | 2380634 | 1 | rust-wasm-reviewer |
| 2026-12-13T23:59:12Z | revision | agente:af30a1a6751d0c423 | 16 | 89010 | 549794 | 5896 | 4 | 644716 | 1 | code-quality-reviewer |
| 2026-12-14T00:03:15Z | revision | agente:a332665c80abc8fde | 30 | 108366 | 1302549 | 17292 | 5 | 1428237 | 2 | rust-wasm-reviewer |
| 2026-12-14T00:03:15Z | revision | agente:a599c3ed5b7ca5a52 | 18 | 95872 | 667348 | 11376 | 5 | 774614 | 2 | code-quality-reviewer |
- rust-wasm-reviewer — 5c4c7011
- code-quality-reviewer — 5c4c7011
- 4D ronda 2 — 5c4c7011: helper buscado (sin helper nuevo), usos buscados (ruta_sin_hooks solo en sin_hooks y el test), criterios citados (1 y 3; IMP-1/IMP-2 y MEN de la ronda 1), 1 test mutado (vuelta a /dev/null en Windows: rojo el unitario)

## Duracion

- Estimada: 50 min
- Real (de la rama abierta al cierre con merge, sin pausas): 52 min
- Cierre (finish): 1520 s, de 2026-12-14T00:04:18Z a 2026-12-14T00:29:38Z
