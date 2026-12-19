---
formato: 2
id: "TASK-193a"
titulo: "manifiestos, test xtask y ensayo con la forma real (parte a de TASK-193)"
tipo: "feature"
sprint: 0
etiquetas: ["distribucion", "plugin"]
complejidad: "media"
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-193-plugin-instalable-desde-el-marketplace-n"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 1039907
tokens_implementacion: 4830201
tokens_revision: 4685379
creado: "2026-12-13"
actualizado: "2026-12-15"
dependencias: []
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte a del troceo de TASK-193 (Plugin instalable desde el marketplace (N6)), partes TASK-193a, TASK-193b en la rama feature/task-193-plugin-instalable-desde-el-marketplace-n.

Los manifiestos del plugin y del marketplace, el test que los ata a `huella::NOMBRE` y a la version del workspace, y el ensayo del lanzador con la forma real del plugin.

Objetivo de la tarea entera:

> Que el plugin de TaskCodeTwo se instale con /plugin en Claude Code: hoy git ls-files plugin solo da plugin/bin/tc2, tc2.cmd, tc2.ps1 y plugin/skills/auto/SKILL.md, sin .claude-plugin/plugin.json ni cli.lock, y el lanzador falla en plugin/bin/tc2:238 con 'no hay cli.lock junto al lanzador' (hallazgo N6 de docs/auditoria/AUDITORIA-EXTERNA-2026-12-13.md, ensayo de TASK-071b)

## Criterios de aceptacion

- [x] `.claude-plugin/marketplace.json` y `plugin/.claude-plugin/plugin.json` creados y validos con `claude plugin validate .`
- [x] `crates/tc2/tests/plugin.rs` en verde con `cargo test -p tc2 --test plugin`: nombre igual a `huella::NOMBRE`, version del workspace y source `git-subdir` con `ref` al tag `plugin-v<version>` (en tc2 y no en xtask, que no ve `huella::NOMBRE`; el `cli.lock` lo exige la parte b)
- [x] El job `lanzador-ensayo` de `.github/workflows/release.yml` monta todo `plugin/` (con `plugin/.claude-plugin/plugin.json`) y le pone junto a `bin/` el `cli.lock` de ensayo que recibe en `lock/cli.lock`, y pasa en las 3 plataformas

## Resultado

**Implementado:**

- `.claude-plugin/marketplace.json`: marketplace `taskcodetwo-marketplace`, con un plugin `taskcodetwo` y source `git-subdir` (`url: charliebk/TaskCodeTwo`, `path: plugin`, `ref: plugin-v<version>`).
- `plugin/.claude-plugin/plugin.json`. Los dos pasan `claude plugin validate`.
- Test `crates/tc2/tests/plugin.rs`. Comprueba que el nombre del plugin y el del marketplace salen de `huella::NOMBRE`, que la version es la del workspace y que el source tiene la forma de arriba con el `ref` al tag.
- `probar-lanzador.sh`: `plugin_de` monta todo `plugin/` (con su `.claude-plugin`) y comprueba el manifiesto y el +x de `bin/tc2`.
- Run de release 49430111783 en la rama: verde, con `lanzador-ensayo` en win-x64, darwin-arm64 y linux-x64.

**Decisiones:**

- La persona decidio fijar el source a un tag de release. El tag es `plugin-v<version>` y no `v*`: el `cli.lock` lleva los sha256 de los builds del propio `v*`, asi que ese tag no puede contenerlo. `plugin-v*` va sobre el commit que añade el lock (parte b) y no dispara `release.yml`.
- El test va en `tc2` y no en xtask, porque xtask no ve `huella::NOMBRE`.
- Hasta que la parte b cree el tag, el marketplace de `develop` apunta a `plugin-v0.0.0`, que no existe: la instalacion falla en git y no instala nada equivocado.

**Revision:**

- Ronda 1:
  - code-quality: IMP-1 (a la 193b le faltaban el tag `plugin-v*`, la subida de version y `ls-remote`), corregido en los criterios de la 193b. MEN-2 (el orden de publicacion) y MEN-3 (criterios de 193a), corregidos. MEN-4 (`ICON_MISSING`, informativo) y MEN-5 (comprobacion debil en `plugin_de`), aceptados.
  - rust: MEN-1 (el nombre del marketplace sin test), corregido y verificado en rojo.
- Ronda 2: rust aprobada; code-quality aprobada con MEN-3 (frase del criterio 3) y MEN-6 (orden del criterio 4 de la 193b), corregidos en 5cd054a0. `verificar-menores` no los ve porque solo estan en `tareas/` (nota en `menores-pendientes.md`).

**Fuera de alcance:** los literales `taskcodetwo` sueltos en `desinstalar/`, `init/`, `instalacion.rs`, `inventario.rs` y `recursos.rs`, que podrian usar `huella::NOMBRE` (hueco anotado en el plan). Tambien el camino caliente sin volver a comprobar el hash (N7), que es un riesgo heredado.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-15T00:22:44Z | plan | automatico | persona | 0.22.0 |
| 2026-12-15T00:28:33Z | approve | automatico | automatico | 0.22.0 |
| 2026-12-15T00:28:34Z | start | automatico | persona | 0.22.0 |
| 2026-12-15T01:02:34Z | review | automatico | persona | 0.22.0 |
| 2026-12-15T01:07:18Z | review | automatico | persona | 0.22.0 |
| 2026-12-15T01:32:46Z | finish | automatico | persona | 0.22.0 |

## Autorrevision

- rust-wasm-reviewer — 27e9da71
- code-quality-reviewer — 27e9da71
- 4D — 27e9da71: helper buscado (`huella::NOMBRE`, `leer_del_repo`, `leer_lock_con_los_dos`; el test va en `crates/tc2/tests/plugin.rs` porque xtask no ve `huella::NOMBRE`, y el lock es de la parte b), usos buscados (literales `taskcodetwo` fuera del alcance, anotados por el plan), criterios citados (1 y 2 de la parte a), 7 tests mutados (nombre del plugin, nombre en el marketplace, version, ref a una rama, path: rojo los 5; `plugin_de` sin `.claude-plugin`: rojo; el bit +x no se puede mutar en Windows, lo cubre la CI unix)
- rust-wasm-reviewer — 70d13e85
- code-quality-reviewer — 70d13e85
- 4D ronda 1 — 70d13e85: IMP-1 y MEN-2 (calidad) en los criterios de TASK-193b (version a 0.1.0-rc.1 antes del tag, lock exigido por `tests/plugin.rs`, tag `plugin-v*` con `git ls-remote` y el orden escrito en `releases.md`); MEN-3 criterios de 193a reescritos; MEN-1 (rust) asercion del nombre del marketplace contra `huella::NOMBRE` (mutacion a "x": rojo); MEN-4 y MEN-5 aceptados (aviso informativo y `claude plugin validate` cubre el JSON)
- 4D menores — 9a1f653e: usos buscados (solo texto de criterios en las dos tareas), 0 tests mutados (no hay codigo: MEN-3 criterio 3 de 193a dice lo que monta el job; MEN-6 el orden del criterio 4 de 193b habla de la siguiente version de desarrollo)

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-15T00:27:38Z | diseno | agente:a3a901448114beac8,a00d58dcddf8df949,a092c7b245b8deb63 | 54 | 154655 | 860790 | 24408 | 54 | 1039907 | - | - |
| 2026-12-15T01:02:34Z | implementacion | sesion:d579cd00-f56b-4aed-a2cb-784b334c6317 | 58 | 34288 | 4780637 | 15218 | 15 | 4830201 | - | - |
| 2026-12-15T01:06:41Z | revision | agente:a9418a278486932c2 | 18 | 88239 | 634649 | 6343 | 2 | 729249 | 1 | rust-wasm-reviewer |
| 2026-12-15T01:06:41Z | revision | agente:ab3375cc448bc7884 | 34 | 106079 | 1455663 | 12637 | 1 | 1574413 | 1 | code-quality-reviewer |
| 2026-12-15T01:11:23Z | revision | agente:ad506c2b51870ab0d | 28 | 116371 | 1216281 | 24930 | 7 | 1357610 | 2 | code-quality-reviewer |
| 2026-12-15T01:11:23Z | revision | agente:a51b07f742172e416 | 22 | 104495 | 905780 | 13810 | 6 | 1024107 | 2 | rust-wasm-reviewer |

## Verificacion ligera

- 2026-12-15T01:11:24Z: ronda 2; commit revisado dd8bf8cb0f3518e1e8c2e85fcb7cfe2946602798; commit verificado 9a1f653e88478548fd00422b51c001ab981529cf; ficheros: ninguno; corregidos: ninguno; pendientes: MEN-3, MEN-6

## Duracion

- Estimada: 55 min
- Real (de la rama abierta al cierre con merge, sin pausas): 64 min
- Paso de la hora: 64 min reales frente a 55 estimados
- Cierre (finish): 1262 s, de 2026-12-15T01:11:44Z a 2026-12-15T01:32:46Z
