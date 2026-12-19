---
formato: 2
id: "TASK-202a"
titulo: "skills en el plugin y prefijo taskcodetwo (parte a de TASK-202)"
tipo: "fix"
sprint: 9
etiquetas: ["ci"]
complejidad: "alta"
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "fix/task-202-skills-revisoras-en-el-plugin-de-taskcod"
asignado_a: "agente-claude"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 2742957
tokens_implementacion: 10298636
tokens_revision: 5580704
creado: "2026-12-15"
actualizado: "2026-12-15"
dependencias: []
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte a del troceo de TASK-202 (Skills revisoras en el plugin de TaskCodeTwo para la revision IA de la CI), partes TASK-202a, TASK-202b en la rama fix/task-202-skills-revisoras-en-el-plugin-de-taskcod.

Crear las cinco SKILL.md en `plugin/skills`, cambiar S08/S09 y la adenda del ADR F1-15 y renombrar el prefijo solo de las revisoras en binario, tests y fixtures, borrando la fixture duplicada; aplica las decisiones 1, 2 y 4.

Objetivo de la tarea entera:

> revision-ia.yml lee las skills de las revisoras de charliebk/TaskCode, que ahora es taskcode-labs/TaskCode y privado: el job preparar falla (run 49556387219 del repo E2E, TASK-196b) y la revision IA de la 2.0.0 dependeria de un repo privado. Decision de Carlos (2026-12-15): las cinco skills revisoras que elige tc2 revisoras (angular-vue, code-quality, csharp-autocad-ifc, java-spring, rust-wasm) pasan al plugin de TaskCodeTwo y el workflow las toma del checkout de TaskCodeTwo que ya hace (tc2-src), sin repo externo.

## Criterios de aceptacion

- [x] Las cinco skills con «Que se revisa» en `plugin/skills`, ids de `seleccion::mod.rs`, y `claude plugin validate plugin` pasa
- [x] Prefijo `taskcodetwo` en S08/S09; `tc2 revisoras` y `tc2 hallazgos` pasan sus tests (`cargo test -p tc2`)


## Resultado

**Implementado** (a864ee01, fc5e3bfc):
- Las cinco revisoras (angular-vue, code-quality, csharp-autocad-ifc, java-spring, rust-wasm) en `plugin/skills/<n>-reviewer/`, copiadas de la 0.23 de TaskCode con su `LICENSE` propietario en cada carpeta. Solo se adaptan las referencias a `task-workflow/revision.md`, `duplicacion.md` y `taskctl` (ahora «la peticion»; en la CI, el prompt de `tc2 hallazgos`) y la `description`. Bloque yaml identico al de la 0.16.2; criterios y severidades sin cambios (comparado con `diff --strip-trailing-cr`).
- Prefijo `taskcodetwo:` en S08/S09 del ADR F1-15 (con adenda TASK-202) y en `seleccion`, `hallazgos/prompt.rs`, tests y `docs/ci/revision-ia.md`. S02-S07 y `PLUGIN_016` sin cambios.
- Fixture `tests/fixtures/revisoras` borrada: los tests leen `plugin/skills`; `claude_con_brainstorm` instala ademas el plugin `taskcodetwo`.
- Test nuevo `las_revisoras_del_adr_estan_en_el_plugin` (ADR <-> skills: prefijo = `huella::NOMBRE`, `name`, `rol: revisor`, `patrones_archivo`, «Que se revisa» con texto, LICENSE); 4 mutaciones propias y 7 de la revision en rojo.
- `.gitattributes`: `plugin/skills/** text eol=lf`.

**Evidencia**: `claude plugin validate plugin` pasa; `--lib` 751, `revisoras`, `hallazgos`, `inyeccion`, `revision`, `seleccion`, `plan`, `aprobar`, `plugin` en verde; clon fresco con `core.autocrlf=true`: `plugin` 3/3 y `revisoras` 10/10.

**Revision**: ronda 1 cambios solicitados por los dos (IMP-1 CRLF, mismo hallazgo); ronda 2 aprobada por los dos.
- Corregidos: IMP-1 (LF), MEN-2 (`duplicacion.md`), MEN-3 (lo que trae la peticion), MEN-4 (redaccion) de code-quality.
- Aceptados: MEN-5 code-quality (las skills piden ejecutar la suite y la CI no tiene herramientas: viene de la 0.23, decision de no tocar criterios); MEN-6 code-quality y MEN-2 rust (workflow y doc aun con `plugin-repo`: TASK-202b); MEN-7 code-quality (dato historico en `metricas/fila.rs`); MEN-3 rust (`len == 5` deliberado).


## Autorrevision

- rust-wasm-reviewer — a864ee01
- code-quality-reviewer — a864ee01
- 4D — a864ee01: helper buscado (`catalogo::revisora_de` y `--plugin` ya leian `<carpeta>/skills`; `claude_con_brainstorm` de tests/comun se amplia con un segundo plugin, no se duplica), usos buscados (`git grep "taskcode-plugin:[a-z-]*-reviewer"`: ADR, docs/ci, seleccion, prompt, tests hallazgos/inyeccion/revision/revisoras; se dejan `metricas/fila.rs` (datos historicos de tareas) y `docs/auditoria-4d.md`; `fixtures/revisoras` borrada y sus 4 usos pasan a `plugin/`), criterios citados (los 2), 4 tests mutados (`las_revisoras_del_adr_estan_en_el_plugin`: prefijo del ADR, `rol`, «Que se revisa», `name`: rojo los 4)
- rust-wasm-reviewer — fc5e3bfc
- code-quality-reviewer — fc5e3bfc
- 4D ronda 2 — fc5e3bfc: helper buscado (`.gitattributes` ya fija LF por patron; se anade `plugin/skills/**`, sin normalizar en el test), usos buscados (las 5 SKILL.md: `grep "instrucciones de la\|duplicacion.md"` sin restos; los lectores de `plugin/skills`: tests/plugin.rs, seleccion, revisoras, comun), criterios citados (IMP-1 y MEN-2/3/4 de la ronda 1), 0 tests nuevos; IMP-1 reproducido en clon fresco con `core.autocrlf=true`: 11 ficheros `w/lf`, `--test plugin` 3/3 y `--test revisoras` 10/10

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-15T13:59:07Z | plan | automatico | persona | 0.22.0 |
| 2026-12-15T14:09:26Z | approve | automatico | persona | 0.22.0 |
| 2026-12-15T14:10:12Z | start | automatico | persona | 0.22.0 |
| 2026-12-15T14:20:00Z | review | automatico | persona | 0.22.0 |
| 2026-12-15T14:33:05Z | review | automatico | persona | 0.22.0 |
| 2026-12-15T15:01:28Z | finish | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-15T14:06:13Z | diseno | agente:a088473d8713c782a,a5ba3fa86046d62d6,a399c564384be5e81,adcf8d320837fa3c1 | 120 | 224942 | 2472462 | 45433 | 105 | 2742957 | - | - |
| 2026-12-15T14:20:00Z | implementacion | sesion:d579cd00-f56b-4aed-a2cb-784b334c6317 | 60 | 48226 | 10231673 | 18677 | 12 | 10298636 | - | - |
| 2026-12-15T14:29:24Z | revision | agente:afe63f8a5269c49c0 | 38 | 112940 | 1774962 | 11802 | 1 | 1899742 | 1 | rust-wasm-reviewer |
| 2026-12-15T14:29:24Z | revision | agente:a8118a8ba9ac54819 | 28 | 149149 | 1728193 | 10604 | 2 | 1887974 | 1 | code-quality-reviewer |
| 2026-12-15T14:37:50Z | revision | agente:a8b3d0c30d3a6dbc2 | 22 | 69461 | 843965 | 4425 | 4 | 917873 | 2 | rust-wasm-reviewer |
| 2026-12-15T14:37:50Z | revision | agente:abf9d529ea0fd5073 | 20 | 78750 | 790196 | 6149 | 6 | 875115 | 2 | code-quality-reviewer |

## Duracion

- Estimada: 95 min
- Real (de la rama abierta al cierre con merge, sin pausas): 51 min
- Cierre (finish): 1401 s, de 2026-12-15T14:38:07Z a 2026-12-15T15:01:28Z
