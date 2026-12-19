---
formato: 2
id: "TASK-056a"
titulo: "primitivas Git de tag y notas (parte a de TASK-056)"
tipo: "feature"
sprint: 7
etiquetas: []
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-056-f7-3-release-y-hotfix-con-tag-y-notas-de"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 3018162
tokens_implementacion: 9311026
tokens_revision: 8684694
creado: "2026-11-14"
actualizado: "2026-12-02"
dependencias: ["TASK-017"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte a del troceo de TASK-056 (F7-3 release y hotfix con tag y notas desde los PR), partes TASK-056a, TASK-056b, TASK-056c en la rama feature/task-056-f7-3-release-y-hotfix-con-tag-y-notas-de.

Entrega: `git::ultimo_tag` (con `start` ya usandola), `git::notas_release` con el filtro de F1-3 y el formato de las tres plataformas, y `tag_anotado` con mensaje. Sin orden nueva todavia.

Objetivo de la tarea entera:

> `release` y `hotfix` con tag y notas desde los PR
>
> Tarea F7-3 del plan (docs/plan/PLAN-TASKCODE-2.md). Dependencias en el plan: F2-2.

## Criterios de aceptacion

- [x] T1 y T2 en verde: el ultimo tag es el de mayor version contenido en `origin/main` y `start` de un hotfix no cambia (tests en `crates/tc2/src/git/` y `crates/tc2/tests/toma.rs`)
- [x] T3 y T4 en verde: las notas de v0.2.0 omiten la vuelta del hotfix y el formato reconoce `#N`, `!N` y el respaldo
- [x] T5 en verde: el tag anotado lleva las notas y repetirlo da `sin-cambios`
- [x] Cada mutacion de T1 a T5 deja su test en rojo
- [x] Adenda en `docs/adr/F1-4-*.md`: sin comando `hotfix` (basta `new --tipo hotfix` + `start`/`review`/`finish`, F1-3) y las notas de la release en la descripcion del PR y en el mensaje del tag, sin fichero en el repo (el fichero es el CHANGELOG de TASK-057), con el motivo y la fecha
- [x] `cargo xtask verificar --perfil rapida` en verde

## Resultado

- Hecho: primitivas Git en `crates/tc2/src/git/`: `ultimo_tag` (ultimo tag de release `vX.Y.Z` sin sufijo contenido en una referencia, por version; `toma::base_de` la usa y `start` no cambia), `es_tag_de_release`, `notas_release` + `linea_de_merge` en `git/notas.rs` (merges del primer padre, omitiendo los ya contenidos en el tag anterior, filtro de F1-3; formatos GitHub `(#N)`, GitLab `(!N)`, 0.16 y respaldo al asunto) y `tag_anotado` con mensaje (con `--cleanup=verbatim`). Adenda en `docs/adr/F1-4-operaciones-git-y-contrato-de-salida.md` (decision de Carlos: sin comando `hotfix`; notas en el PR y en el tag, sin fichero) con las filas superadas marcadas.
- Evidencia: T1-T5 en verde (`git::tag`, `git::notas`, `tests/toma.rs`), llamadores de `tag_anotado` (`git_casos_limite`, `git_ciclo`, `git_push`) en verde; `cargo xtask verificar --perfil rapida` en verde; 10 mutantes del implementador y 3 de la correccion, en rojo.
- Revision: ronda 1 cambios-solicitados (Rust IMP-1: `ultimo_tag` devolvia prereleases y tags que no son version; corregido) y aprobada (calidad). Corregidos tambien MEN-1 y MEN-2 Rust (T1 sin casos sucios; `#` al inicio de linea perdido en el tag) y MEN-1 calidad (filas de F1-4 superadas sin marcar). Aceptados sin corregir: MEN-3 Rust (validacion de `notas_release` mas laxa que la de `tag.rs`; cierra con `--`), MEN-4 Rust (bordes del parseo y mensaje vacio sin test) y MEN-2 calidad (TASK-057 no cita aun las notas; su plan leera la adenda). Ronda 2 aprobada por las dos; nota de calidad: la frase de la adenda sobre `validar-base` es mejorable y `tests/ciclo.rs` tiene un test lento e intermitente bajo carga.

## Autorrevision

- rust-wasm-reviewer — d37eba39
- code-quality-reviewer — d37eba39
- 4D — d37eba39: helper buscado (busqueda del ultimo tag de toma::base_de, movida a git::ultimo_tag y llamada desde base_de; git::exigir, es_ancestro, Subcomando::ForEachRef/Log, git::prueba; descartados lote/primer_padre.rs por validar procedencia de lote y git::historia por no traer cuerpo ni padres); usos buscados (todos los llamadores de tag_anotado: tests git_casos_limite, git_ciclo y git_push, con el nombre como mensaje); criterios citados (C1 a C5 de la parte a y la adenda de F1-4); 10 tests mutados, los 10 en rojo
- Divergencias: ultimo_tag devuelve el nombre corto (base_de antepone refs/tags/); notas_release rechaza rangos vacios, con `-` o `..`; T3 calcula las notas sobre el segundo padre del merge de release (v0.1.1..develop), como el PoC 3; la adenda es una vineta fechada, el formato habitual de F1-4.

- rust-wasm-reviewer — ea8e29de
- code-quality-reviewer — ea8e29de
- 4D ronda 1 — ea8e29de: usos buscados (llamadores de ultimo_tag: toma::base_de; la validacion de version reutiliza distribucion::version_valida; filas de F1-4 afectadas por la adenda); 3 tests mutados (sin filtro de release, admitiendo prerelease, sin --cleanup=verbatim), los 3 en rojo

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-02T07:08:45Z | plan | automatico | persona | 0.20.0 |
| 2026-12-02T08:50:53Z | approve | automatico | persona | 0.20.0 |
| 2026-12-02T08:50:54Z | start | automatico | persona | 0.20.0 |
| 2026-12-02T09:29:25Z | review | automatico | persona | 0.20.0 |
| 2026-12-02T09:43:43Z | review | automatico | persona | 0.20.0 |
| 2026-12-02T11:01:52Z | finish | automatico | persona | 0.20.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-02T08:50:41Z | diseno | agente:a305c2244d03a56ed | 68 | 132382 | 2859746 | 25966 | 59 | 3018162 | - | - |
| 2026-12-02T09:29:25Z | implementacion | sesion:6d482018-73bb-4d45-a5fe-cfaccadcf4be | 16 | 14512 | 3941486 | 5133 | 0 | 3961147 | - | - |
| 2026-12-02T09:29:25Z | implementacion | agente:aae9311655f949c86 | 80 | 159368 | 5160163 | 30268 | 19 | 5349879 | - | - |
| 2026-12-02T09:39:38Z | revision | agente:a69b6f15e87ddee65 | 26 | 129697 | 1361841 | 16112 | 3 | 1507676 | 1 | rust-wasm-reviewer |
| 2026-12-02T09:39:38Z | revision | agente:afc56b87b7905b72c | 16 | 122064 | 695839 | 8666 | 10 | 826585 | 1 | code-quality-reviewer |
| 2026-12-02T10:29:52Z | revision | agente:a10d9cc63382d1774 | 48 | 133540 | 2575673 | 15810 | 6 | 2725071 | 2 | rust-wasm-reviewer |
| 2026-12-02T10:29:52Z | revision | agente:a158d450525bcaa75 | 62 | 531738 | 3072902 | 20660 | 17 | 3625362 | 2 | code-quality-reviewer |

## Duracion

- Estimada: 90 min
- Real (de la rama abierta al cierre con merge, sin pausas): 131 min
- Paso de la hora: 131 min reales frente a 90 estimados
- Cierre (finish): 1910 s, de 2026-12-02T10:30:02Z a 2026-12-02T11:01:52Z
