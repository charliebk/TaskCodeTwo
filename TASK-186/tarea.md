---
formato: 2
id: "TASK-186"
titulo: "historia de la rama de estado de tc2 actualizar (parte b de TASK-064b)"
tipo: "feature"
sprint: 9
etiquetas: []
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-186-historia-de-la-rama-de-estado-de-tc2-act"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 1626549
tokens_implementacion: 11083363
tokens_revision: 8834092
creado: "2026-12-11"
actualizado: "2026-12-11"
dependencias: ["TASK-064b"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte b del troceo de TASK-064b, que ya es parte de TASK-064 y no se puede trocear con taskctl; lo decidio Carlos el 2026-12-11. migrar/historia.rs construye con plumbing (subtree split, commit-tree sobre un indice temporal, la escritura por lotes de TASK-127) los commits de la rama de estado y de actualizar/formato-2, sin switch ni montaje. El plan esta en tareas/01-en-diseno/TASK-064b/planificacion/plan-final.md.

## Criterios de aceptacion
- [x] En un repo real, historia da los SHA del split (taskcodetwo/tareas, huerfana, solo tareas/), del aplanado (solo renombres, con el trailer Migrado-desde: <sha>) y del commit de formato 2; dos ejecuciones sobre la misma base dan los mismos arboles.
- [x] La rama actualizar/formato-2 sale de commit-tree sobre el arbol de la base sin tareas/, con el .gitignore y la config de formato 2, y no mueve la rama de la persona.
- [x] `taskcodetwo/tareas` solo avanza con `estado::transaccion::adelantar` (pasada a `pub(crate)`, sin copiarla): el registro de `Git` no tiene ningun `update-ref refs/heads/`, y una rama de estado previa sale `rechazada motivo=rama-de-estado-previa` antes de escribir (decision de Carlos, 2026-12-11).
- [x] Sin git subtree instalado, sale un error claro antes de escribir nada.

## Resultado

- `migrar/historia.rs` construye con plumbing, sobre la base y sin mover ninguna ref, el split de `tareas/` (`git subtree split`), el aplanado (los mismos blobs y modos en `<ID>/...`, sin los `.gitkeep` de las carpetas de estado, con el trailer `Migrado-desde`), el commit de formato 2 y la rama `actualizar/formato-2`.
- La conversion de cada `tarea.md` sale de `migrar::tarea_2`, el mismo camino que el hash del plan. Un plan cuyo hash ya no coincide sale `rechazada motivo=plan-distinto`.
- `fijar` escribe `actualizar/formato-2` y adelanta `taskcodetwo/tareas` solo con `estado::adelantar`. Una rama de estado o una `actualizar/formato-2` previa, una tarea sin hash y la falta de `git subtree` salen rechazadas antes de escribir.
- En `git/estado.rs`, nuevas `entradas_de_arbol` y `construir_commit_de_entradas`. El bucle de `hash-object` sale a `entradas_de_cambios`, compartido con `construir_commit_sellado`.
- Tests:
  - 6 de `historia` sobre repos reales, entre ellos el encadenado de la historia, sin subtree, el plan distinto y la rama que diverge;
  - 1 de `entradas_de_arbol`;
  - 16 mutantes, todos muertos;
  - `--lib` entera: 725.

### Revision

- **Ronda 1 (sonnet, cambios-solicitados):**
  - IMP-1 (nada comprobaba que la historia quedara encadenada) e IMP-2 (una ruta no UTF-8 se renombraba en silencio; ahora sale `rechazada motivo=ruta-no-utf8`): corregidos en 3a4e3dac.
  - MEN-1 (tests de `rama-formato-2-previa` y de un `.gitignore` que ya ignora `tareas/`): corregido. Se deja el filtro de entradas pisadas, que el revisor marco como equivalente.
- **Ronda 2 (haiku, verificacion acotada, aprobada):** los dos IMPORTANTES verificados con 5 mutantes.

### Lo que no se corrige aqui (pasa a TASK-187 como criterio)

- IMP-3: una base con un submodulo hace fallar `planificar` (codigo de TASK-064b).
- MEN-2: si `adelantar` falla, queda `actualizar/formato-2` creada.
- MEN-3: `git subtree split` deja `.git/subtree-cache`.
- R2-1 (MENOR): una ruta UTF-8 valida con un U+FFFD literal tambien se rechaza. Es un fallo seguro, que no escribe nada.

En la ronda 1, los tests de `doctor` se colgaron en la maquina del revisor; no tienen relacion con el diff, y la verificacion rapida de este equipo salio en verde.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-11T11:49:35Z | plan | automatico | persona | 0.22.0 |
| 2026-12-11T11:57:13Z | approve | automatico | automatico | 0.22.0 |
| 2026-12-11T11:57:15Z | start | automatico | persona | 0.22.0 |
| 2026-12-11T13:36:39Z | review | automatico | persona | 0.22.0 |
| 2026-12-11T14:39:59Z | review | automatico | persona | 0.22.0 |
| 2026-12-11T15:12:23Z | finish | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-11T11:57:08Z | diseno | agente:a7729e7c611f717a2 | 50 | 95775 | 1504424 | 26300 | 46 | 1626549 | - | - |
| 2026-12-11T13:36:39Z | implementacion | sesion:942a5ce5-2815-4c33-ad99-605763613359 | 76 | 85349 | 10959200 | 38738 | 2 | 11083363 | - | - |
| 2026-12-11T14:08:03Z | revision | agente:a1fa9664adc3104d8 | 106 | 157397 | 6639848 | 31657 | 8 | 6829008 | 1 | rust-wasm-reviewer |
| 2026-12-11T14:48:08Z | revision | agente:a04a04b21ab1447c1 | 40 | 117449 | 1866186 | 21409 | 3 | 2005084 | 2 | rust-wasm-reviewer |

## Autorrevision

- rust-wasm-reviewer — 8073b913
- 4D — 8073b913: helper buscado (git::estado::construir_commit, leer_blobs, Temporal, hashear y con_entrada reutilizados; el bucle de hash-object sale a entradas_de_cambios compartido; estado::transaccion::adelantar pasada a pub(crate) sin copiarla; la conversion de una tarea sale de movimientos a convertida/tarea_2, el mismo camino que el hash del plan), usos buscados (construir_commit_de_entradas solo desde migrar::historia; adelantar y Tareas solo desde transaccion y historia; entradas_de_cambios desde construir_commit_sellado y construir_commit_de_entradas), criterios citados (C1 a C4 de TASK-186, decision de Carlos sobre la rama previa, ADR F1-12 punto 3, F1-4 D3), 11 tests mutados
- rust-wasm-reviewer — 3a4e3dac
- 4D ronda 2 — 3a4e3dac: helper buscado (Informe, Mensaje y el catalogo git para el rechazo; repo_016 y preparar reutilizados en los tests), usos buscados (entradas_de_arbol solo desde migrar::historia; con_tareas_ignoradas solo desde construir), criterios citados (IMP-1, IMP-2 y MEN-1 de la ronda 1; IMP-3, MEN-2 y MEN-3 pasan a TASK-187), 5 tests mutados

## Duracion

- Estimada: 60 min
- Real (de la rama abierta al cierre con merge, sin pausas): 195 min
- Paso de la hora: 195 min reales frente a 60 estimados
- Cierre (finish): 1407 s, de 2026-12-11T14:48:56Z a 2026-12-11T15:12:23Z
