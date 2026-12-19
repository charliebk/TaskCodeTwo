---
formato: 2
id: "TASK-202b"
titulo: "workflow sin plugin externo y E2E (parte b de TASK-202)"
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
tokens_diseno: 1154908
tokens_implementacion: 6508686
tokens_revision: 4264509
creado: "2026-12-15"
actualizado: "2026-12-15"
dependencias: ["TASK-202a"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte b del troceo de TASK-202 (Skills revisoras en el plugin de TaskCodeTwo para la revision IA de la CI), partes TASK-202a, TASK-202b en la rama fix/task-202-skills-revisoras-en-el-plugin-de-taskcod.

Quitar del reutilizable el checkout y las entradas `plugin-*`, leer las skills de `tc2-src/plugin`, actualizar lint, docs/ci y su test, y demostrarlo con un PR real en el repo E2E. Depende de la parte a.

## Criterios de aceptacion
- [x] `revision-ia.yml` sin checkout externo ni entradas `plugin-*`, lint y test actualizados (`cargo test -p xtask`)
- [ ] PR real en el E2E con el llamador al SHA nuevo pasa `preparar`, con la asercion sobre el artefacto citada en el Resultado — trasladado a TASK-204 (decision de Carlos 2026-12-15: TaskCodeTwo y el E2E pasan a privados, por ahora, para no publicar las skills con licencia propietaria; sin credencial de solo lectura `preparar` no saca `tc2-src`)



## Resultado

**Implementado** (d0f9185d, d6d96426):
- `revision-ia.yml` sin el checkout de `charliebk/TaskCode` ni las entradas `plugin-repo`, `plugin-sha`, `plugin-ruta` y `plugin-nombre`: `PLUGIN=${{ github.workspace }}/tc2-src/plugin` y `PLUGIN_NOMBRE: taskcodetwo` literal; las revisoras salen del mismo SHA que `tc2` (`tc2-sha` las fija tambien).
- Lint `revisoras_del_propio_tc2` en `lint_revision`, sobre el arbol del YAML: sin entradas `plugin-*`, ningun `actions/checkout` con `repository` distinto de `charliebk/TaskCodeTwo`, `PLUGIN`/`PLUGIN_NOMBRE` fijos; 8 mutaciones en `cada_mutacion_del_revisor_da_su_error` (bloque, flujo, comillas, mayusculas) y asercion de entradas en `el_workflow_del_revisor_pasa_el_lint`.
- docs/ci/revision-ia.md: tabla de entradas, aviso de quitar `plugin-*` del llamador al subir el `@sha`, y la regla del cambio de prefijo (decision 5 de la persona): sin equivalencia; la ronda sigue incremental y `tc2 hallazgos abiertos` reparte por fichero; no se puede forzar una completa. Adenda TASK-202 de F1-15 en coherencia.
- Desviacion del plan de TASK-202 anotada: el prefijo es literal (comprobado por el lint), no `jq -r .name` (decision 3 de la persona en esta parte).

**Evidencia**: `cargo test -p xtask --locked` 58/58; mutaciones de la regla (quitarla de `lint_revision`, sin `repository`, sin `plugin-`, sin minusculas): rojo; `tc2 revisoras --plugin taskcodetwo=<clon>/plugin` da `taskcodetwo:*` con `skill` absoluta (revisor de calidad, en local).

**Criterio 2 (E2E) trasladado a TASK-204** por decision de Carlos (2026-12-15): TaskCodeTwo y el repo E2E pasan a privados, por ahora, para no publicar las skills con licencia propietaria; con el repo privado, `preparar` necesita una credencial de solo lectura para sacar `tc2-src`. Nada se ha subido a GitHub.

**Revision**:
- Ronda 1: rust IMP-1 (la regla por lineas se esquivaba con YAML equivalente), MEN-1 (falsos positivos), MEN-2 (mutaciones solo de bloque): corregidos con la regla estructural. code-quality MEN-1 (la doc mandaba una «ronda completa» que no se puede forzar): corregido. El revisor de rust propuso «aprobada con correcciones»; con un IMPORTANTE abierto el veredicto quedo en cambios solicitados para pasar por verificacion (nota en su informe).
- Ronda 2: aprobada por los dos, sin hallazgos nuevos.
- Aceptado (notas de la ronda 2, MENOR): un paso entero en flujo con `with` anidado no lo ve esta regla (lo para `lint_con`); `PLUGIN` en `env` de job o workflow no se mira; `git clone` en `run:` fuera de la regla; la cabecera «Tu SKILL.md, de la rama base» de `prompt.rs:92` ya no es exacta (seguimiento).

## Autorrevision

- rust-wasm-reviewer — d0f9185d
- code-quality-reviewer — d0f9185d
- 4D — d0f9185d: helper buscado (`sin_api_de_pago` como precedente de regla por lineas del perfil revision; `mutaciones_dan_su_error` reutilizado; no se crea campo nuevo en `Perfil`), usos buscados (`grep plugin` en `.github`, `docs/ci`, `xtask`: sin `plugin-*` restantes; el llamador de ejemplo de docs/ci no los pasaba), criterios citados (criterio 1; el 2 trasladado a TASK-204), 6 tests mutados (5 mutaciones nuevas en `cada_mutacion_del_revisor_da_su_error` y la regla quitada de `lint_revision`: rojo)
- rust-wasm-reviewer — d6d96426
- code-quality-reviewer — d6d96426
- 4D ronda 2 — d6d96426: helper buscado (la regla pasa a recorrer el arbol de `leer_yaml` como `lint_con`, sin parser nuevo), usos buscados (`revisoras_del_propio_tc2` solo en `lint_revision` y sus tests; regla del prefijo en docs/ci y en la adenda F1-15), criterios citados (IMP-1, MEN-1/MEN-2 de rust y MEN-1 de code-quality de la ronda 1), 3 mutaciones nuevas (flujo, clave con comillas y mayusculas, entrada `Plugin-Repo`) y 3 mutaciones del codigo (sin `repository`, sin `plugin-`, sin minusculas): rojo las tres

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-15T15:01:42Z | plan | automatico | persona | 0.22.0 |
| 2026-12-15T15:07:49Z | approve | automatico | persona | 0.22.0 |
| 2026-12-15T15:08:13Z | start | automatico | persona | 0.22.0 |
| 2026-12-15T15:29:33Z | review | automatico | persona | 0.22.0 |
| 2026-12-15T15:35:19Z | review | automatico | persona | 0.22.0 |
| 2026-12-15T16:05:17Z | finish | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-15T15:07:48Z | diseno | agente:af146adf604e6069f,a9fe844720e27ef37,a526778bb847854a3,a2caa821811f233d4 | 72 | 168493 | 952891 | 33452 | 59 | 1154908 | - | - |
| 2026-12-15T15:29:33Z | implementacion | sesion:d579cd00-f56b-4aed-a2cb-784b334c6317 | 58 | 31809 | 6460654 | 16165 | 9 | 6508686 | - | - |
| 2026-12-15T15:32:17Z | revision | agente:a2768d7450189322a | 28 | 96319 | 1119225 | 11076 | 2 | 1226648 | 1 | rust-wasm-reviewer |
| 2026-12-15T15:32:17Z | revision | agente:adddf33436cdd7b9f | 24 | 98183 | 954069 | 6543 | 1 | 1058819 | 1 | code-quality-reviewer |
| 2026-12-15T15:37:57Z | revision | agente:a03935d7ca7c7ac80 | 26 | 73607 | 1023800 | 10650 | 1 | 1108083 | 2 | rust-wasm-reviewer |
| 2026-12-15T15:37:57Z | revision | agente:a3009bc4672516187 | 20 | 77669 | 786563 | 6707 | 10 | 870959 | 2 | code-quality-reviewer |

## Duracion

- Estimada: 80 min
- Real (de la rama abierta al cierre con merge, sin pausas): 57 min
- Cierre (finish): 1624 s, de 2026-12-15T15:38:13Z a 2026-12-15T16:05:17Z
