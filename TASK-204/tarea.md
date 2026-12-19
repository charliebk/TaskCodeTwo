---
formato: 2
id: "TASK-204"
titulo: "E2E de la revision IA con las revisoras de TaskCodeTwo (criterio 2 de TASK-202b)"
tipo: "fix"
sprint: 9
etiquetas: ["ci"]
complejidad: "simple"
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "fix/task-204-revision-ia-con-taskcodetwo-privado-cred"
asignado_a: "agente-claude"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 809792
tokens_implementacion: 5725901
tokens_revision: 1179680
creado: "2026-12-15"
actualizado: "2026-12-15"
dependencias: ["TASK-202b"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Reformulada el 2026-12-15 por decision de Carlos. Se probo TaskCodeTwo privado y la cuenta es GitHub Free: en privado GitHub desactiva rulesets y proteccion de ramas (F1-5) y, en el E2E, el entorno `revisor` con sus secretos (API: «Upgrade to GitHub Pro or make this repository public»). Carlos decide volver TaskCodeTwo a publico; las skills revisoras se publican con su LICENSE propietaria (Source Available). Ya no hace falta credencial: esta tarea queda en el criterio 2 que TASK-202b traslado aqui. Subir develop con TASK-202a/b, fijar el llamador del repo E2E al SHA nuevo (sin entradas `plugin-*`) y demostrar con un PR real que `preparar` lee las revisoras de `tc2-src/plugin`.

## Criterios de aceptacion
- [x] TaskCodeTwo de nuevo publico (API: `visibility` PUBLIC; sin rulesets ni proteccion de ramas, como antes del cambio) y develop con TASK-202a/b en GitHub
- [x] Run real del E2E con el llamador al SHA nuevo: `preparar` en verde; `resumen.txt` con `taskcodetwo:rust-wasm-reviewer`, sin `taskcode-plugin:` ni `no-instalado`; `detalle.json` con `skill` bajo `tc2-src/plugin/skills`; cada `prompts/<i>.md` con un fragmento de «Que se revisa» igual al de `git show <sha>:plugin/skills/...`; citado en el Resultado

## Resultado

**Evidencia** (2026-12-15):
- Criterio 1: `gh api repos/charliebk/TaskCodeTwo` -> `visibility: public`; `rulesets` -> 0 y `branches/{develop,main}/protection` -> 404 «Branch not protected», igual que antes del cambio (el repo E2E tampoco tiene rulesets). develop subido: `ad81e38c9a111e0ca8c95fed6301646a6ca95e3a`, con `plugin/skills/rust-wasm-reviewer/SKILL.md` en GitHub (`gh api .../contents/...?ref=ad81e38c`).
- Repo E2E: el llamador `revision-ia.yml` de `main` (sin entradas `plugin-*`) y el `verificacion.yml` de `develop` pasan de `@a606ecf1` a `@ad81e38c`; PR #32 (`fix/task-900-humo-196b`) con un commit nuevo `e2e/src/suma.rs` (head `5e1ef9f`).
- Criterio 2: run `verificacion` 49586214543 success; run `revision-ia` 49586335451 success en los cuatro jobs (`preparar`, `consultar`, `validar` y `revision-ia`, el que publica); en el log de `preparar`, el checkout de `charliebk/TaskCodeTwo` con `path: tc2-src` usa `ref: ad81e38c9a111e0ca8c95fed6301646a6ca95e3a` (el SHA fijado, no `develop`); `referenced_workflows` = `charliebk/TaskCodeTwo/.github/workflows/revision-ia.yml@ad81e38c...`. Artefacto `revision-ia-prompts` (`gh run download`):
  - `resumen.txt`: `revisoras=taskcodetwo:code-quality-reviewer,taskcodetwo:rust-wasm-reviewer ... reglas=M05,S08,S12 avisos=tarea-no-leida:no-existe,complejidad-desconocida` — sin `taskcode-plugin:` ni `no-instalado` (grep sobre todo el artefacto: nada).
  - `detalle.json`: `skill` = `/home/runner/work/.../tc2-src/plugin/skills/<n>/SKILL.md` en las dos.
  - `prompts/0.md` y `prompts/1.md`: cabecera «Tu SKILL.md» y el SKILL.md entero (revision: integro, CRLF normalizado; difiere del de la cache 0.22/0.23), empezando por la primera linea de «Que se revisa» de `git show ad81e38c:plugin/skills/<n>-reviewer/SKILL.md` («El orden importa: **correccion antes que estilo**...», «**Ownership, prestamos y lifetimes.**...»).
  - Check `revision-ia` publicado en `5e1ef9f` por la App 5846307: `completed success`, «revision-ia: verde (ronda=1 criticos=0 importantes=0 menores=1)».
- Una consulta real (dos revisoras) con la cuota OAuth de la suscripcion, aceptada por Carlos.

**Revision**: ronda 1 de code-quality, aprobada con correcciones; MEN-1 (nombre del cuarto job) y MEN-2 (la asercion por fragmento no prueba el SHA: se cita el log del checkout) corregidos en este Resultado.

**Notas**: el contraejemplo con el run viejo (49556387219) no aplica: fallo en `preparar` y no dejo artefacto. `avisos=tarea-no-leida` es esperado (la rama `fix/task-900-...` no tiene tarea en el E2E). Topoplanet es privado y sin entornos (GitHub Free): su revision IA no tiene `revisor`; fuera de esta tarea.

## Autorrevision

- code-quality-reviewer — sin codigo: solo evidencia en tarea.md
- 4D — sin codigo de producto: helper buscado (no aplica), usos buscados (llamadores del E2E: `grep a606ecf1\|plugin-` en .github), criterios citados (los 2), 0 tests mutados (E2E sin tests nuevos)

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-15T16:05:28Z | plan | automatico | persona | 0.22.0 |
| 2026-12-15T16:11:54Z | approve | automatico | automatico | 0.22.0 |
| 2026-12-15T16:11:56Z | start | automatico | persona | 0.22.0 |
| 2026-12-15T16:17:23Z | review | automatico | persona | 0.22.0 |
| 2026-12-15T16:20:36Z | finish | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-15T16:11:54Z | diseno | agente:a2cdb91bf7b5c0182,a2976f176f550c5ae,a67b09b3f282172fc | 44 | 142339 | 645138 | 22271 | 32 | 809792 | - | - |
| 2026-12-15T16:17:23Z | implementacion | sesion:d579cd00-f56b-4aed-a2cb-784b334c6317 | 42 | 9950 | 5709259 | 6650 | 0 | 5725901 | - | - |
| 2026-12-15T16:20:22Z | revision | agente:a64a5edb5bf8fb0ae | 28 | 93797 | 1077794 | 8061 | 3 | 1179680 | 1 | - |

## Verificacion de documentacion

- 2026-12-15T16:20:27Z: la tarea solo cambia documentacion (16 fichero(s) dentro de rutas_documentacion de "develop"); no se ejecuta `cargo xtask verificar --perfil rapida`, sin comprobacion de documentacion declarada

## Duracion

- Estimada: 60 min
- Real (de la rama abierta al cierre con merge, sin pausas): 9 min
- Cierre (finish): 9 s, de 2026-12-15T16:20:27Z a 2026-12-15T16:20:36Z
