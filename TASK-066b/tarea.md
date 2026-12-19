---
formato: 2
id: "TASK-066b"
titulo: "recorrido, fases de altas, toma y tablero (parte b de TASK-066)"
tipo: "feature"
sprint: 9
etiquetas: []
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-066-f9-4-suite-e2e-del-flujo-con-dos-persona"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 2221017
tokens_implementacion: 2611774
tokens_revision: 5101808
creado: "2026-12-12"
actualizado: "2026-12-12"
dependencias: ["TASK-066a"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte b del troceo de TASK-066 (F9-4 Suite E2E del flujo con dos personas a la vez), partes TASK-066a, TASK-066b, TASK-066c, TASK-066d en la rama feature/task-066-f9-4-suite-e2e-del-flujo-con-dos-persona.

`crates/tc2/tests/equipo.rs` con las fases de altas a la vez, toma a la vez y comparacion del tablero de los tres clones tras cada fase.

## Criterios de aceptacion
- [x] `cargo test -p tc2 --test equipo`: tres altas a la vez (dos con el mismo titulo) dejan 3 IDs y 3 ramas distintas en `taskcodetwo/tareas` del bare y aviso de titulo duplicado
- [x] Tres `start` a la vez de la misma tarea: exactamente 1 `ok` y 2 `rechazada motivo=tomada asignado=<login ganador>`; el test falla si no observa al menos un reintento o rechazo de CAS
- [x] Tras cada fase, `board`, `status --json` y `roadmap --json` de los tres clones coinciden salvo la hora de sincronizacion, sin `fetch` del arnes, y con la rama de estado del bare

## Autorrevision
- rust-wasm-reviewer — 8d7fecda
- 4D — 8d7fecda: helper buscado (`sin_hora` en `tablero.rs` y `claves` JSON en `frescura.rs`, movidos a `comun` como `sin_hora` y `claves_json` al tener segundo usuario; el guion del «ssh» falso extraido a `guion_ssh` para no copiarlo en `entorno_ssh_con_registro`); usos buscados (grep de `sin_hora` y `claves(` en `crates/tc2/tests/`: solo `tablero.rs` y `frescura.rs`, migrados; `ciclo.rs::claves` y `solape.rs::claves_solape` son otras funciones de linea, no JSON); criterios citados: C1 altas, C2 toma, C3 tablero; 4 mutaciones: sin registro de pushes -> rojo (altas: pushes=0), fases en serie en vez de a la vez -> rojo (altas: pushes=3, reintentos=0), comparar el tablero sin quitar la hora -> rojo («no ve lo mismo que ana»), quitar el `sleep 1` del «ssh» -> verde (la carrera ocurre igual en esta maquina; el `sleep` solo ensancha la ventana y la guarda de evidencia sigue siendo la que decide).
- `cargo test -p tc2 --test equipo --test tablero --test frescura --test toma` en verde; `equipo` 3 de 3 repeticiones en verde (~26 s); `cargo clippy -p tc2 --tests -- -D warnings` limpio.
- rust-wasm-reviewer — f592e77c
- 4D ronda 1 — f592e77c: causa de IMP-1 en produccion, no en el arnes (decision de Carlos: arreglarlo aqui y no esconderlo escalonando titulos ni cambiando autores); `estado/transaccion.rs::intento`: un `push` que sale «al dia» (`Resultado::SinCambios`) es un commit identico publicado por otro clon y pasa a `Intento::Reintentar` en vez de `Hecho`; usos buscados de `Resultado::SinCambios` tras `publicar` en `src/` (solo este; `pendientes::resolver` y `git/remoto.rs` lo tratan aparte y no cambian); test nuevo `estado_bordes::commit_identico_ya_publicado_se_reintenta_en_vez_de_darse_por_hecho` (determinista: fechas fijas y primera lectura de una foto vieja del remoto), rojo antes del arreglo («left: "x\n"», la escritura de b se perdia con `ok intentos=1`) y verde despues; suite completa `cargo test -p tc2` en verde (57 binarios), clippy `--all-targets -D warnings` limpio, `equipo` 5 de 5 en verde.

## Resultado
- Implementado (8d7fecda): `crates/tc2/tests/equipo.rs::recorrido_de_tres_personas` (ana, beto y carla sobre el mismo bare): altas a la vez (dos con el mismo titulo), toma a la vez y `board`/`status`/`roadmap` iguales en los tres clones tras cada fase, sin `fetch` del arnes y con el `commit` del bare. La carrera se exige: `Fixture::entorno_ssh_con_registro` apunta cada `receive-pack` y lo retrasa 1 s, y cada fase falla si no la observa. `sin_hora` y `claves_json` pasan a `comun`; el guion del «ssh» falso, a `guion_ssh`.
- Fallo de producto encontrado por la suite y corregido (f592e77c, decision de Carlos): dos `new` que reintentaban a la vez con el mismo titulo, autor y segundo sobre la misma base construian un commit identico; el segundo push salia «al dia» y la transaccion lo daba por hecho (dos `new ok id=TASK-002`, una sola tarea; RR-12). Ahora un push «al dia» tras `publicar` se reintenta (`estado/transaccion.rs::intento`). Test determinista nuevo `estado_bordes::commit_identico_ya_publicado_se_reintenta_en_vez_de_darse_por_hecho`, rojo sin el arreglo.
- Evidencia: suite completa `cargo test -p tc2` en verde (57 binarios); clippy `--all-targets -D warnings` limpio; `equipo` 5 de 5 en verde tras el arreglo (antes, 2 rojos de 6 en la ronda 1). Mutaciones: sin registro de pushes, fases en serie y tablero sin quitar la hora ponen rojo el recorrido; `tarea_propia` sin `de_otra_persona` y `rechazo_de_toma` sin `asignado` lo ponen rojo en toma (revisor).
- Revision: ronda 1 cambios solicitados (IMP-1 intermitencia en altas, MEN-1 el mismo fallo visto desde el producto), ambos corregidos; ronda 2 aprobada sin hallazgos nuevos. Nota del revisor no convertida en hallazgo: el mismo login desde dos clones con una operacion idempotente en el mismo segundo y base recibe ahora rechazo o sin cambios en vez de `ok` (cambio de informe, no de datos).
- Limite que se mantiene (decision de Carlos): las tres personas son identidades de cache contra un bare local; la identidad real va en la parte d.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-12T21:00:15Z | plan | automatico | persona | 0.22.0 |
| 2026-12-12T21:13:43Z | approve | automatico | automatico | 0.22.0 |
| 2026-12-12T21:13:44Z | start | automatico | persona | 0.22.0 |
| 2026-12-12T21:20:17Z | review | automatico | persona | 0.22.0 |
| 2026-12-12T22:03:19Z | review | automatico | persona | 0.22.0 |
| 2026-12-12T22:38:07Z | finish | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-12T21:13:42Z | diseno | agente:a36b8a12ff085f7ad | 58 | 113764 | 2081878 | 25317 | 43 | 2221017 | - | - |
| 2026-12-12T21:20:17Z | implementacion | sesion:d579cd00-f56b-4aed-a2cb-784b334c6317 | 22 | 17785 | 2581892 | 12075 | 2 | 2611774 | - | - |
| 2026-12-12T21:35:32Z | revision | agente:afa29d653e172da42 | 34 | 116452 | 1576418 | 11178 | 16 | 1704082 | 1 | rust-wasm-reviewer |
| 2026-12-12T22:10:05Z | revision | agente:ab0ac5b68b0fa08aa | 64 | 140107 | 3226521 | 31034 | 3 | 3397726 | 2 | rust-wasm-reviewer |

## Duracion

- Estimada: 45 min
- Real (de la rama abierta al cierre con merge, sin pausas): 84 min
- Paso de la hora: 84 min reales frente a 45 estimados
- Cierre (finish): 1669 s, de 2026-12-12T22:10:18Z a 2026-12-12T22:38:07Z
