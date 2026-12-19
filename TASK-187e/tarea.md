---
formato: 2
id: "TASK-187e"
titulo: "reanudacion (55 min; criterio 5 y la mitad \"migra\" del 9) (parte e de TASK-187)"
tipo: "feature"
sprint: 9
etiquetas: []
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-187-transaccion-vuelta-atras-y-reanudacion-d"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 779073
tokens_implementacion: 12565281
tokens_revision: 3330958
creado: "2026-12-11"
actualizado: "2026-12-12"
dependencias: ["TASK-187d"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte e del troceo de TASK-187 (transaccion, vuelta atras y reanudacion de tc2 actualizar (parte c de TASK-064b)), partes TASK-187a, TASK-187b, TASK-187c, TASK-187d, TASK-187e en la rama feature/task-187-transaccion-vuelta-atras-y-reanudacion-d.

- **"Reanudable" se redefine: compara la raiz (el split, `base:tareas`, historia.rs:432) o el arbol recalculado, nunca la punta**; no vuelve a llamar a `construir`, y recalcula el plan sobre el SHA del marcador, no sobre HEAD [riesgos]. Un marcador de una migracion completa es "terminada" y nunca se deshace [riesgos].
- Unificador: se parte la c de arquitectura (110 min) en c y d por la frontera del switch; e (reanudacion) pasa de 40 a 55 min por las mitigaciones de riesgos.

## Criterios de aceptacion
- [x] El marcador se lee y clasifica antes de validar --plan, recalculando sobre el SHA del marcador y no sobre HEAD: una migracion a medias reanudable (la raiz de taskcodetwo/tareas, el split, tiene el arbol de tareas/ en la base) se reanuda sin volver a llamar a construir y sin duplicarse; una migracion completa queda terminada y nunca se deshace; un marcador no reanudable lanza la vuelta atras al entrar.
- [x] Una base con un submodulo migra de punta a punta y la rama actualizar/formato-2 conserva el gitlink (IMP-3 de la ronda 1 de TASK-186).

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-12T17:30:30Z | plan | automatico | persona | 0.22.0 |
| 2026-12-12T17:35:39Z | approve | automatico | persona | 0.22.0 |
| 2026-12-12T17:35:43Z | start | automatico | persona | 0.22.0 |
| 2026-12-12T19:02:18Z | review | automatico | persona | 0.22.0 |
| 2026-12-12T19:40:07Z | finish | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-12T17:35:35Z | diseno | agente:acfffbb628b053720 | 26 | 88623 | 673670 | 16754 | 21 | 779073 | - | - |
| 2026-12-12T19:02:18Z | implementacion | sesion:c7684cd2-c0b7-4cbe-9de1-c2f5fd969e95 | 142 | 127076 | 12385946 | 52117 | 4 | 12565281 | - | - |
| 2026-12-12T19:11:58Z | revision | agente:aba975ac3d8d30f1b | 26 | 100305 | 1059567 | 6309 | 2 | 1166207 | 1 | code-quality-reviewer |
| 2026-12-12T19:11:58Z | revision | agente:a0d1cbdab56696497 | 38 | 128504 | 2022761 | 13448 | 4 | 2164751 | 1 | rust-wasm-reviewer |

## Autorrevision

- rust-wasm-reviewer — 04518ac9
- code-quality-reviewer — 04518ac9
- 4D — 04518ac9: helper buscado (git::objeto_de generaliza commit_de; historia::raiz relee con commit_de y ge::mensaje_de; trailer compartido con construir; con_submodulo compartido por los dos tests del gitlink), usos buscados (planificar delega en planificar_sobre; ensayo comun a ejecutar y reanudar; montar comun a los dos caminos de cambiar_y_montar), criterios citados (C1 y C2 en los doc de los tests), 10 tests mutados

## Verificacion ligera

- 2026-12-12T19:15:43Z: ronda 1; commit revisado 3b7a54b2d67b467a8db323afec2a3c0b4891913e; commit verificado dd5c063dfdb5a19ee73446af68d95a584ba18e94; ficheros: crates/tc2/src/migrar.rs, crates/tc2/tests/actualizar_proyecto.rs, docs/adr/F1-12-actualizacion-entre-versiones.md; corregidos: MEN-1, MEN-2, MEN-1; pendientes: ninguno
- 4D menores — dd5c063d: usos buscados (planificar_sobre solo tiene la llamada de reanudar con comprobar_arbol variable; rama_actual ya lo usa cambiar_y_montar), 1 test mutado (comprobar_arbol forzado a false pone rojo marcador_con_los_sha_y_paro)

## Duracion

- Estimada: 70 min
- Real (de la rama abierta al cierre con merge, sin pausas): 124 min
- Paso de la hora: 124 min reales frente a 70 estimados
- Cierre (finish): 1451 s, de 2026-12-12T19:15:56Z a 2026-12-12T19:40:07Z
