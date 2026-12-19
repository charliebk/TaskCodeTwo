---
formato: 2
id: "TASK-200b"
titulo: "revert, congelacion y publicacion (parte b de TASK-200)"
tipo: "feature"
sprint: 9
etiquetas: []
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-200-tc2-actualizar-deshacer-revert-por-pr-y"
asignado_a: "agente-claude"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 1391085
tokens_implementacion: 12272791
tokens_revision: 13566884
creado: "2026-12-16"
actualizado: "2026-12-16"
dependencias: ["TASK-200a"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte b del troceo de TASK-200 (tc2 actualizar --deshacer: revert por PR y congelacion (parte c de TASK-064c)), partes TASK-200a, TASK-200b en la rama feature/task-200-tc2-actualizar-deshacer-revert-por-pr-y.

Con el merge localizado, el revert (`merge-tree --write-tree --merge-base=<M> <punta> <M^1>` y `commit-tree`) en `actualizar/deshacer`, la congelacion por fast-forward de la rama de estado con `Congelada-por:`, la publicacion de las dos con `publicar_ramas` (con la orden a repetir) y `desmontar`; sale `esperando motivo=pr rama=actualizar/deshacer`; desaparece `sin-implementar`.

## Criterios de aceptacion
- [x] `crates/tc2/src/migrar/deshacer.rs` construye el revert sin tocar arbol de trabajo ni indice; el arbol de `actualizar/deshacer` en el bare es el de `git revert -m 1 M` sobre `origin/develop`, con `tareas/` y la config 0.16 (test `actualizar_proyecto::deshacer_revierte_y_congela_sin_borrar`)
- [x] La rama de estado avanza por fast-forward (`estado::adelantar`) un commit con el mismo arbol y el trailer `Congelada-por:`; el remoto la tiene sin force y ninguna ref de `for-each-ref` desaparece; `actualizar/formato-2` sigue en su SHA
- [x] Repetir `--deshacer` solo republica, sin un segundo commit de congelacion (test `deshacer::tests::repetir_solo_republica`); tras `--deshacer`, `tareas/.git` no existe y HEAD esta en `develop`
- [x] `publicar_ramas` recibe la orden a repetir (`REF_OCUPADA`, `RAMA_REMOTA_DIVERGE`, `PUBLICACION_A_MEDIAS` con `{orden}`) y `esperando_pr` se generaliza a `pr_pendiente`; desaparece `sin-implementar`

## Resultado

Implementado por un subagente en la rama de la tarea (2e54abdd, 05511e7c, 1f795ff2, 2e554fda), revisado por quien orquesta. Parte b del troceo de TASK-200; plan aprobado entero con 130 min por decision de Carlos.

- **Extracciones (4D)**: `historia::lleva_trailer` (la usan `raiz` con `Migrado-desde:` y `deshacer` con `Deshace:`/`Congelada-por:`), `historia::adelantar_estado` (sale de `fijar`), `git::arbol_de_fusion` (`merge-tree` con codigo 1 = conflicto; `hallazgos/orden.rs` pasa a usarlo y `tests/hallazgos.rs` sigue en verde).
- **Generalizaciones**: `publicar_ramas(.., orden)` con `{orden}` en `REF_OCUPADA`, `RAMA_REMOTA_DIVERGE` y `PUBLICACION_A_MEDIAS`; `esperando_pr` -> `pr_pendiente(plan, rama, base, texto)` con `migracion_pr` para TASK-199; las ordenes de `gh`/`glab` en el fragmento `ABRIR_PR`. `RAMA_DESHACER` en `huella.rs`, fuera de `RamaPropia`.
- **`migrar/deshacer.rs`**: `ejecutar` guarda el cerrojo de `abrir_clon` hasta el final; `leer` exige tambien `m.estado`; `localizar_merge` devuelve `Merge { sha, punta }`. Fase 1 (solo objetos): `revertir` (`merge-tree --merge-base=M <punta> M^1`, `commit-tree -p <punta>` con `Deshace: <M>`; reutiliza una `actualizar/deshacer` con esa linea; sin ella `rechazada motivo=deshacer-existente`; conflicto `rechazada motivo=conflicto merge=<M>`) y `congelar` (`commit-tree` del mismo arbol sobre la punta de estado con `Congelada-por: <revert>`, o la reutiliza). Fase 2, local y despues red: `branch` sin `-f`, `adelantar_estado`, `desmontar`, `publicar_ramas([estado, deshacer], "--deshacer")`, `esperando motivo=pr rama=actualizar/deshacer base=<rama>` (7). Repetir da la misma salida sin escribir nada. Desaparece `sin-implementar`.
- Textos `DESHACER_PR`, `CONFLICTO_DESHACER`, `DESHACER_EXISTENTE`, `ABRIR_PR` (es/en); `USO_ACTUALIZAR` y `docs/referencia*.md` regenerados.
- Tests: `deshacer_revierte_y_congela_sin_borrar` (merge «malvado» con un fichero propio y un commit posterior; arbol de `actualizar/deshacer` igual al de `git revert -m 1` en otro clon; padre `origin/develop`; congelada con padre la punta de estado, mismo arbol y trailer; `for-each-ref` sin perdidas; `actualizar/formato-2` intacta; `tareas/.git` fuera y HEAD en `develop`), `deshacer_revierte_sobre_el_develop_local`, `deshacer_remoto_por_delante_pide_repetir_deshacer`, `deshacer_sin_merge_no_toca_nada` (solo squash: H-3 de TASK-200a resuelto), y de unidad `repetir_solo_republica` y `existente_y_conflicto_no_tocan_nada`.

**Mutaciones** (15, todas en rojo): base `M^2`/`M^2^`; `-p M`; punta local en vez de `origin`; no publicar el estado; congelar con otro arbol; borrar `actualizar/formato-2`; no detectar `Congelada-por:`; no detectar `Deshace:`; no `desmontar`; orden fija `--plan`; buscar solo en `origin`; `pr_pendiente` sin `plan`; `--deshacer` en `publicar_marcador`; reutilizar siempre la `actualizar/deshacer`; conflicto como exito en `arbol_de_fusion`.

**Evidencia**: clippy `-D warnings` rc=0; `cargo xtask verificar --perfil rapida` en verde (lib 762 ok; `actualizar_proyecto` 33; `referencia` 7; `hallazgos` 13). Suposiciones del plan comprobadas: `Mensaje` tolera claves sin hueco; el puerto deja pasar `--merge-base=`; `adelantar` con la punta ya en su sitio da `SinMontar`/`AlDia`.

**Revision ronda 1** (rust-wasm-reviewer y code-quality-reviewer, `cambios-solicitados`):
- IMP-1 (los dos): con `origin/taskcodetwo/tareas` por delante, `--deshacer` no convergia (congelada sobre la local, `no-fast-forward` sin fin) y el texto aconsejaba borrar la rama remota de estado. Corregido en a066f551 y 4181107a: `congelar` compara la punta local con `origin/taskcodetwo/tareas`: remota ausente o contenida -> sobre la local; remota por delante -> sobre la remota; congelada vieja cuyo padre ya esta en la remota -> commit con el arbol de la remota y dos padres (remota, vieja), para que `adelantar` y el push sigan siendo fast-forward; divergencia real -> `rechazada motivo=estado-diverge rama=taskcodetwo/tareas` en la fase 1, sin escribir refs, con `ESTADO_DIVERGE` (integrar la remota y repetir). En `publicar_ramas`, la rama de estado usa `ESTADO_REMOTO_DIVERGE` (fetch, integrar, repetir `{orden}`, «nunca se borra»), tambien en `--plan`; las ramas `actualizar/*` conservan `RAMA_REMOTA_DIVERGE`.
- IMP-2 (calidad): `--plan` tras `--deshacer` daba `no-fast-forward`. Corregido: en `publicar_ramas`, un rechazo sin contencion cuyo SHA ya esta contenido en `origin/<rama>` (`git::contiene`) cuenta como al dia; `--plan` sale `sin-cambios motivo=terminada`.
- MEN-4 (trivial): `leer` devuelve la punta de estado y `congelar` la recibe; desaparece la rama muda `sin-rama-de-estado`.
- Tests: `deshacer_con_el_estado_remoto_por_delante_congela_sobre_el` (7, congelada sobre la remota), `deshacer_con_el_estado_divergente_no_toca_nada` (3, sin cambios, sin «borra esa rama»), `deshacer_revierte_y_congela_sin_borrar` ampliado con `--plan` final (0, bare intacto), `rama_remota_divergente_no_fast_forward` ampliado, y de unidad `congelada_vieja_converge_sobre_la_remota` (sin fetch: `no-fast-forward` con «repite --deshacer»; tras fetch: congelada de dos padres; tercera: igual). Mutaciones (7, en rojo): no leer la remota; congelar sobre la local con la remota por delante; aceptar la divergencia; reutilizar la congelada vieja; «borra» para la rama de estado (dos tests); quitar la regla de «ya contenido».
- Aceptados: `tareas/` sucia con el error crudo de git; PR del revert ya mergeado; textos de `CONFLICTO_DESHACER`/`DESHACER_EXISTENTE`; orden de publicacion y `m.estado.is_some()` sin test; `develop` local no comprobado en el test principal.
- `--lib migrar` 46, `--lib git` 63, `--test actualizar_proyecto` 34, `--test referencia` 7, `--test hallazgos` 13; fmt y clippy rc=0.

**Revision ronda 2** (los dos `cambios-solicitados`): IMP-1, IMP-2 y MEN-4 verificados; la correccion abre dos IMPORTANTES. Tope de rondas: Carlos decide una ronda extra.
- IMP-3 (rust): la regla «SHA contenido = al dia» se fiaba del tracking (`refs/remotes/origin/*`) y `tc2` no hace fetch: con la rama de estado reescrita en el remoto decia «las dos publicadas» sin estarlo. Corregido en c5dc5a71: `contenido_en_origin` consulta la punta real con `ls-remote` (`git::remoto::consultar_remoto`), solo tras un rechazo, y da al dia si esa punta existe en el clon y el SHA es su ancestro (`git::contiene`). Test `deshacer_con_el_estado_reescrito_sin_fetch_no_dice_publicadas` (3, `no-fast-forward`, bare intacto). Mutacion: volver al tracking -> rojo.
- IMP-4 (calidad): en `--plan`, `ESTADO_REMOTO_DIVERGE` aconsejaba «integra y repite», que no cambia el SHA publicado (bucle). Corregido: `orden: &str` pasa a `Repetir { Plan, Deshacer }`; con `Plan` la rama de estado usa `ESTADO_PUBLICADO_DISTINTO` (no se fuerza ni se borra, tc2 no puede resolverlo solo, comparar y decidir con quien la publico); `ESTADO_REMOTO_DIVERGE` queda para `--deshacer`. `rama_remota_divergente_no_fast_forward` lo exige. Mutaciones: `--plan` con `ESTADO_REMOTO_DIVERGE` o con `RAMA_REMOTA_DIVERGE`; `--deshacer` con `RAMA_REMOTA_DIVERGE`: rojo.
- MEN-6: asercion vacua sustituida por el helper `propone_borrar` (busca «borra» fuera de «nunca se borra»/«ni se borra»).
- `--lib migrar` 46, `--lib git` 63, `--test actualizar_proyecto` 35, `--test referencia` 7; fmt y clippy rc=0. Sin test: la convergencia tras fetch en el escenario reescrito concreto (el mecanismo lo cubre `congelada_vieja_converge_sobre_la_remota`).
- Aceptados (previos, no de esta tarea): `MARCADOR_INVALIDO` y `DESHACER_A_MANO` proponen borrar la rama de estado en algun caso; nota de `congelar` con un patron repetido tres veces.

**Revision ronda 3** (extra, decidida por Carlos): rust-wasm-reviewer `aprobada`, code-quality-reviewer `aprobada-con-correcciones`. IMP-3, IMP-4 y MEN-6 verificados por mutacion. Aceptados: sin test de `ls-remote` fallido tras un rechazo (propaga `sinred`, clasificacion comprobada); punta remota desconocida obliga a un fetch manual (lado seguro, tc2 no hace fetch a proposito); «decidelo» sin tilde (el catalogo va sin tildes); `propone_borrar` solo busca «borra». Queda anotado que `RAMA_REMOTA_DIVERGE` sigue proponiendo borrar a mano una rama `actualizar/*` sobrante (previo, nunca la de estado).

**Desviaciones y avisos**:
- Test extra `existente_y_conflicto_no_tocan_nada`; commit `POSTERIOR.md` en el test principal (sin el, `-p M` no se detecta).
- El aviso de `no-fast-forward` sobre la rama de estado con `--deshacer` aconseja «borra esa rama remota a mano» (texto generico de TASK-199): borrar la rama de estado publicada por otro es arriesgado; para la revision.
- La congelacion va sobre la punta local de `taskcodetwo/tareas` (la del marcador si no existe), no siempre sobre `m.estado`.
- Sin test, como preveia el plan: corte entre los dos push, `desmontar` con `tareas/` sucia, PR del revert ya mergeado.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-16T11:43:28Z | plan | automatico | persona | 0.22.0 |
| 2026-12-16T11:49:12Z | approve | automatico | persona | 0.22.0 |
| 2026-12-16T11:49:13Z | start | automatico | persona | 0.22.0 |
| 2026-12-16T13:00:53Z | review | automatico | persona | 0.22.0 |
| 2026-12-16T13:22:23Z | review | automatico | persona | 0.22.0 |
| 2026-12-16T13:46:50Z | review | automatico | persona | 0.22.0 |
| 2026-12-16T14:20:17Z | finish | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-16T11:48:46Z | diseno | agente:a16f3a52294ccae8d | 48 | 79537 | 1288320 | 23180 | 28 | 1391085 | - | - |
| 2026-12-16T13:00:53Z | implementacion | sesion:d579cd00-f56b-4aed-a2cb-784b334c6317 | 12 | 8892 | 1235696 | 4370 | 0 | 1248970 | - | - |
| 2026-12-16T13:00:53Z | implementacion | agente:ac91827009b858250 | 146 | 619139 | 10343815 | 60721 | 6 | 11023821 | - | - |
| 2026-12-16T13:11:38Z | revision | agente:a0750965b42a75e91 | 34 | 127476 | 1724030 | 14145 | 7 | 1865685 | 1 | rust-wasm-reviewer |
| 2026-12-16T13:11:38Z | revision | agente:a89885de1c0048ade | 52 | 127018 | 2297337 | 12587 | 4 | 2436994 | 1 | code-quality-reviewer |
| 2026-12-16T13:34:13Z | revision | agente:a6d74c982010d3451 | 50 | 144979 | 2761399 | 33764 | 7 | 2940192 | 2 | rust-wasm-reviewer |
| 2026-12-16T13:34:13Z | revision | agente:afd65537098f67500 | 46 | 139121 | 2320045 | 40926 | 2 | 2500138 | 2 | code-quality-reviewer |
| 2026-12-16T13:55:27Z | revision | agente:a23a4bb8ba2a56699 | 42 | 128435 | 2077885 | 22879 | 2 | 2229241 | 3 | rust-wasm-reviewer |
| 2026-12-16T13:55:27Z | revision | agente:a2d4b06eb2dadc066 | 38 | 106254 | 1474419 | 13923 | 2 | 1594634 | 3 | code-quality-reviewer |

## Autorrevision

- rust-wasm-reviewer — 2e554fda
- code-quality-reviewer — 2e554fda
- 4D — 2e554fda: helper buscado (`abrir_clon`, `desmontar`, `publicar_ramas`, `adelantar`, `mensaje_de`, `commit_de`, `objeto_de`, fixtures `deshacer_montado`/`merge_no_ff`/`repo_016`), usos buscados (`merge-tree` con codigo de salida en `hallazgos/orden.rs`, trailer en `historia::raiz`, ordenes de PR en `ESPERANDO_PR`: extraidos), criterios citados (C1-C4), 15 mutaciones
- rust-wasm-reviewer — 4181107a
- code-quality-reviewer — 4181107a
- 4D ronda 1 — 4181107a: helper buscado (`git::contiene` reutilizado para «ya contenido»), usos buscados (textos de `no-fast-forward` por rama en `publicar_ramas`; llamadores de `congelar`), 4 tests mutados (7 mutaciones)

## Rondas extra

- Ronda 3: Carlos (2026-12-16), para corregir y verificar IMP-3 (regla de SHA contenido fiada del tracking) e IMP-4 (texto de --plan en bucle), abiertos por la correccion de la ronda 1.
- rust-wasm-reviewer — 3138c309
- code-quality-reviewer — 3138c309
- 4D ronda 2 — 3138c309: helper buscado (`git::remoto::consultar_remoto`, `git::contiene`), usos buscados (textos de `no-fast-forward` por rama y orden en `publicar_ramas`; asertos de «borra» en los tests), 3 tests mutados (5 mutaciones)

## Duracion

- Estimada: 130 min
- Real (de la rama abierta al cierre con merge, sin pausas): 151 min
- Paso de la hora: 151 min reales frente a 130 estimados
- Cierre (finish): 1480 s, de 2026-12-16T13:55:37Z a 2026-12-16T14:20:17Z
