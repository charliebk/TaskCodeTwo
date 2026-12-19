---
formato: 2
id: "TASK-196b"
titulo: "token, secreto y lote E2E real (parte b de TASK-196)"
tipo: "feature"
sprint: 0
etiquetas: ["revision", "ci", "lote"]
complejidad: "alta"
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-196-revision-ia-sin-api-de-pago-subagente-o"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 2134477
tokens_implementacion: 32024746
tokens_revision: 2138860
creado: "2026-12-14"
actualizado: "2026-12-15"
dependencias: ["TASK-196a"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte b del troceo de TASK-196 (Revision IA sin API de pago (subagente o suscripcion)), partes TASK-196a, TASK-196b en la rama feature/task-196-revision-ia-sin-api-de-pago-subagente-o.

Persona: `claude setup-token` y secreto en el entorno `revisor` del repo E2E; subir el SHA del llamador; lote de 2 tareas hasta `lote/<nombre>` con la evidencia del criterio 3. Depende de la parte a.

## Criterios de aceptacion
- [x] La persona ejecuta claude setup-token y CLAUDE_CODE_OAUTH_TOKEN queda en el entorno revisor de charliebk/taskcodetwo-e2e-github, sin ANTHROPIC_API_KEY (gh api .../environments/revisor/secrets)
- [x] Un lote de 2 tareas en el repo E2E integra en lote/<nombre> con 2 check-runs revision-ia success de la App 5846307, sin gasto de API, con la evidencia en el Resultado

## Progreso (2026-12-15)

- Parte a hecha (e87310c0): el doble `leer_revision` de `tests/lote.rs` filtra el origen como GitHub. Mutaciones: `revision/mod.rs:342` (`origen = Some(5_832_411)`) pone rojo 10 de 13 en `--test lote`; `terminar/mod.rs:277` (`Some(5_832_411)`) pone rojo 2 de 17 en `--test terminar`.
- Parte b hecha en el repo E2E: `develop` 7af4b28 (verificacion de prueba con `lote/**`, `scripts/verificar.sh` y config con `revisor_id: 5846307`), `main` 857b28c (llamador `revision-ia` con `checks: read` y `secrets: inherit`, fijado a TaskCodeTwo a606ecf1, que contiene 196a). Subidos con el `gh` de la persona (decision D2/D3 iii).
- Parte c, humo: PR #32; `verificacion` 49556300759 success; `revision-ia` 49556387219 **failure en `preparar`**: el plugin de las skills revisoras (`charliebk/TaskCode`) es ahora `taskcode-labs/TaskCode` y es privado (`repository not found`). No se llamo al modelo: sin cuota gastada.
- Decision de Carlos (2026-12-15): las skills revisoras pasan a TaskCodeTwo en una tarea nueva (TASK-202); esta tarea espera a que se cierre y despues repite el humo con el SHA nuevo.

- Parte c, humo repetido tras TASK-202 y TASK-204 (llamadores del E2E al SHA ad81e38c, con las revisoras en `tc2-src/plugin`): PR #32 con `e2e/src/suma.rs`; `revision-ia` 49586335451 success en los cuatro jobs.
- Parte d: `lote_real_contra_github` (`#[ignore]`, `crates/tc2/tests/plataforma_e2e.rs`) ejecutado contra el repo E2E. Dos intentos fallidos antes del verde, documentados en el Resultado.

## Resultado

**Implementado**
- (a) `tests/lote.rs`: el doble `leer_revision`/`estado_puertas` filtra el origen del check como GitHub (e87310c0, mutaciones en Progreso).
- (b) Repo E2E: `verificacion` en `lote/**`, `scripts/verificar.sh`, `revisor_id: 5846307`, llamador `revision-ia` con `checks: read` y `secrets: inherit` (hoy fijados a ad81e38c por TASK-204).
- (d) `lote_real_contra_github`: el binario `tc2` del agente (App 5832411, sin terminal ni `TC2_TOKEN_PERSONA`) lleva un lote de dos tareas fix hasta el PR final, obedeciendo solo la linea de `tc2 lote` (como la skill `auto`); asevera los merges del primer padre de `lote/<n>` con trailer `Tarea:` y el check `revision-ia` de la App del revisor en el segundo padre; limpia PR y ramas aunque falle. `agente_git::identificar` sale de `EquipoReal` para reutilizarse (4D).
- Fallo real encontrado y corregido (d7a20f80): con otra cabecera `Authorization` para el mismo servidor en el entorno (la que deja `actions/checkout` en `.git/config`, o la de quien lanza), git mandaba dos y GitHub respondia **400** al push de `lote/<n>` (`lote sinred etapa=crear-rama-lote motivo=push`; traza: `GET .../info/refs?service=git-receive-pack` -> `HTTP/1.1 400`, 2 cabeceras). `entorno_git` pone primero un `extraheader` vacio (vacia la lista) y despues el token. Test nuevo `el_agente_manda_una_sola_cabecera_aunque_el_clon_traiga_otra` (git real contra un servidor HTTP local): con la mutacion (sin vaciar) rojo; con el arreglo verde. `entorno_push_de_los_adaptadores` actualizado.

**Evidencia**
- C1: `gh api .../environments/revisor/secrets` -> `CLAUDE_CODE_OAUTH_TOKEN`, `TC2_APP_REVISOR_CLAVE`, `TC2_APP_REVISOR_ID`; `actions/secrets` total 0 (sin `ANTHROPIC_API_KEY`).
- Humo (D3 i): run 49586335451; `consultar` lanza `claude -p --tools "" --disallowedTools "mcp__*" --strict-mcp-config --max-turns 1` y da `ok tokens=2+1351` y `ok tokens=2+3221` con `CLAUDE_CODE_OAUTH_TOKEN` (cuota de la suscripcion); `grep sk-ant-` sobre el artefacto `revision-ia-hallazgos` publicado: nada (rc=1).
- C2 (tercer intento, 579,7 s, `test result: ok. 1 passed`): lote `e2e-1797361319-49292`, tareas TASK-907 y TASK-908 (PR #33 y #34 contra `lote/<n>`, MERGED), PR final #35 contra `develop`:
  - merge 14fd4d4a (`Tarea: TASK-907`), segundo padre 04ba337d; check-run 152823545699 `success` «revision-ia: verde (ronda=1 criticos=0 importantes=0 menores=0)», App 5846307, run 49622593246 (`workflow_run`, success).
  - merge 48ff744e (`Tarea: TASK-908`), segundo padre b8c19e86; check-run 152826464997 `success` «revision-ia: verde (ronda=1 ...)», App 5846307, run 49623562126 (success).
  - Sin gasto de API: la revision usa `CLAUDE_CODE_OAUTH_TOKEN`; el repo no tiene `ANTHROPIC_API_KEY`.
- Limpieza (D2): PR #35 cerrado sin merge, `lote/<n>` y ramas de las tareas borradas; PR #32 cerrado y su rama borrada; clon local borrado. Quedan en la rama de estado del E2E las altas TASK-900..908 (las de los intentos fallidos sin rama ni PR). Los llamadores siguen en `main`/`develop` del E2E para TASK-091 (D3 iii).

**Intentos fallidos (no se relanzo a ciegas: cada uno tuvo su causa)**
1. `sinred` en `crear-rama-lote`: las dos cabeceras (arreglado arriba).
2. La prueba tomo `worktree=` (relativo al clon) relativo a su carpeta: `tc2 guardar` hizo un commit del bot en la rama de esta tarea (5699de1b, sin subir; quitado con `reset --hard` a d7a20f80 y borrada la carpeta). La prueba ahora junta la ruta con el clon y exige que exista (3dc82dfb). Ese intento acabo en `lote sinred ... fetch: no se pudo leer origin` tras 8 min en bucle; en el tercer intento no se repitio (no se investigo mas: anotado).
## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-15T13:28:08Z | plan | automatico | persona | 0.22.0 |
| 2026-12-15T13:40:24Z | approve | automatico | persona | 0.22.0 |
| 2026-12-15T13:40:25Z | start | automatico | persona | 0.22.0 |
| 2026-12-15T19:31:23Z | review | automatico | persona | 0.22.0 |
| 2026-12-15T20:05:34Z | finish | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-15T13:34:37Z | diseno | agente:aa883d3c62a4e1871,a71341366e782e803,a7967a5f618047576,ac7cef24dd91d5a55 | 106 | 214626 | 1879039 | 40706 | 73 | 2134477 | - | - |
| 2026-12-15T19:31:23Z | implementacion | sesion:d579cd00-f56b-4aed-a2cb-784b334c6317 | 276 | 868138 | 31082154 | 74178 | 76 | 32024746 | - | - |
| 2026-12-15T19:42:26Z | revision | agente:a7891a43deee5962e | 42 | 117401 | 2009070 | 12347 | 7 | 2138860 | 1 | rust-wasm-reviewer |

## Autorrevision

- rust-wasm-reviewer — 3dc82dfb
- 4D — 3dc82dfb: helper buscado (`agente_git::identificar` extraido de `EquipoReal::identificar`; `Arnes`, `Limpieza`, `agente_app`, `hasta_no_agotada`, `correr`, `valor` reutilizados; `entorno_git` unico sitio de la cabecera), usos buscados (`entorno_git(` solo en `entorno_push`; `GIT_CONFIG_KEY_0/VALUE_0` solo en su test; `token_del_arnes` busca por prefijo), criterios citados (C1 y C2; el arreglo de la cabecera bloqueaba C2), 1 test mutado (servidor HTTP local: sin vaciar, rojo) mas el E2E real

## Verificacion ligera

- 2026-12-15T19:42:36Z: ronda 1; commit revisado 33cc939e93a6429b9962d1864bcea88a187dc151; commit verificado f9c350b9cb7ecdd5950e71b3b370b2c2c75757cf; ficheros: crates/tc2/tests/plataforma_e2e.rs; corregidos: ninguno; pendientes: ninguno
- 4D menores — f9c350b9: usos buscados (el bucle y las aserciones solo estan en lote_real_contra_github), 0 tests mutados (la prueba es #[ignore] contra GitHub real: no se relanza solo para mutarla; clippy -D warnings y compilacion en verde)

## Duracion

- Estimada: 185 min
- Real (de la rama abierta al cierre con merge, sin pausas): 385 min
- Paso de la hora: 385 min reales frente a 185 estimados
- Cierre (finish): 1366 s, de 2026-12-15T19:42:48Z a 2026-12-15T20:05:34Z
