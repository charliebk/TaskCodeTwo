---
formato: 2
id: "TASK-126"
titulo: "Seguimiento de F3-13: historia=sin-log en new e import y generador de la paridad"
tipo: "fix"
sprint: 0
etiquetas: ["estimacion"]
complejidad: "simple"
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "fix/task-126-seguimiento-de-f3-13-historia-sin-log-en"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 1256440
tokens_implementacion: 11241656
tokens_revision: null
creado: "2026-11-18"
actualizado: "2026-11-30"
dependencias: []
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Cerrar lo que quedo fuera de los ficheros citados en la revision de TASK-083.

## Criterios de aceptacion
- [x] tc2 new y tc2 import anaden historia=sin-log a su salida cuando el git log de develop falla (test) — `Alta::commits()` y `Tomar::commits()`; `orden_new` (`lib.rs`) e `importar_en` (`importar/mod.rs`, cubre `import` e `import --simular`) llaman a `estimacion::con_historia` solo en exito (D4), y `toma` usa el mismo helper en vez de repetir la condicion (D2 = a). `tests/estimacion.rs::sin_log_en_new_import_y_start`: `develop` del remoto y `origin/develop` del clon apuntan a un commit con padre inexistente (el test comprueba que `git log` falla; `rev-parse` y el `fetch` de `start` siguen bien); `new` sale `ok` con `estimacion=` y `estimacion-n=6`, y `new`, `import --simular`, `import` y `start` llevan `historia=sin-log`. `con_log_sin_clave_historia`: con el log sano ninguna de las cuatro lleva `historia`
- [x] El script que genera tests/fixtures/estimacion/paridad-poc-f1-17.json vive en el repo junto al fixture y regenerarlo da el mismo fichero — `crates/tc2/tests/fixtures/estimacion/generar-paridad.py`, reconstruido de `t083-paridad.py` (recuperado de la transcripcion de TASK-083), carga `poc-f1-17.py` con `importlib` y reutiliza `poc.git`, `Repo`, `leer_historico`, `muestras_agrupadas`, `estimar`, `real`. `python -I -B generar-paridad.py --comprobar` -> `igual`, salida 0; dos regeneraciones dan el mismo sha256 (`bea95566...a354`) y el fixture no cambia (`git diff` vacio). D1: byte a byte con el fixture actual, sin regenerarlo

## Resultado

Dos commits de codigo, `6dc4a82f` (historia=sin-log) y `64c05520`
(generador); D1 = b (resuelto por la via a: byte a byte), D2 = a, D3 = a,
D4 = solo en exito; sin trocear.

- **C1.** La clave la decide solo `estimacion::con_historia`. En
  `importar_en` las dos condiciones de exito consecutivas quedan en un unico
  `if`. S1: `log.date` invalido por `GIT_CONFIG_*` se descarto porque rompe
  tambien `git show` (lo usa la lectura del estado); un `origin/develop` roto
  solo en el clon rompe el `fetch` de `start`, asi que el commit con padre
  inexistente va tambien en el `develop` del remoto.
- **C2.** El script original estaba en la transcripcion de la sesion de
  TASK-083 (Write mas un Edit). Ejecutado tal cual reproducia el fixture
  byte a byte salvo la clave `fuente` (quitada en TASK-169). El generador del
  repo no la escribe, usa `poc.git` con el autor `Prueba` en vez de su propio
  `git` (mismos SHA), deduce las rutas de `__file__` y trabaja en
  `%LOCALAPPDATA%/pruebas-claude/TaskCodeTwo/paridad-f1-17`, que borra al
  empezar y al terminar. `.gitattributes`: `crates/tc2/tests/fixtures/estimacion/* text eol=lf`
  (el fixture ya estaba en LF en el indice; en la copia de trabajo pasaba a
  CRLF por `core.autocrlf`).
- **Verificacion.** `cargo fmt --all --check` ok; `cargo clippy --workspace
  --all-targets --locked -- -D warnings` ok; `cargo test --workspace --locked
  --no-fail-fast`: 1007 pasan, 0 fallan, 13 ignorados, 51 resultados (con
  doc-tests). `python -I -B crates/tc2/tests/fixtures/estimacion/generar-paridad.py --comprobar` -> 0.
- **No verificado.** El generador solo se ha ejecutado en Windows (Python
  del sistema, git 2.56); no esta en la CI (D3 = a). El E2E de `sin-log`
  depende de que git siga resolviendo con `rev-parse` un commit cuyo padre
  falta.
- **Revision ronda 1:** rust-wasm-reviewer aprobada sin hallazgos; code-quality-reviewer aprobada con MEN-1 aceptado (carpeta de trabajo fija del generador: se lanza a mano y de uno en uno, fuera de la CI).

## Autorrevision

- 4D — 6dc4a82f: helper buscado, usos buscados, criterios citados, 4 tests mutados
- 4D — 64c05520: helper buscado, usos buscados, criterios citados, 2 tests mutados
- **Detalle 4D:** helper buscado (`estimacion::con_historia`, `SIN_LOG`,
  `Commits::leido`, accesores de `Alta` y `Tomar`, `Fixture::preparar`,
  `terminada`, `comun::correr`, `Fixture::crudo`, `git_intento`; en Python
  `poc.git`, `Repo`, `leer_historico`, `frontmatter`, `muestras_agrupadas`,
  `estimar`, `real`, `FASES`, `NIVELES`, `UMBRAL`, `N_MIN`, `PCT`; ninguna
  funcion de la PoC copiada), usos buscados (`"historia"` y `SIN_LOG` solo en
  `estimacion/mod.rs` tras quitar la copia de `toma`; `t083-paridad` ya solo
  en `tareas/`), criterios citados (C1, C2, D1-D4, S1).
- **Mutantes** (aplicar, test concreto, restaurar reescribiendo el fichero
  con fecha nueva y `git diff` sin restos; 6, todos ROJO): sin
  `con_historia` en `orden_new`, en `importar_en` y en `toma` ->
  `sin_log_en_new_import_y_start`; `con_historia` sin mirar `leido()` ->
  `con_log_sin_clave_historia`; fixture con `"implementacion": 86.0` ->
  `--comprobar` sale 1; `git()` del generador sin fechas fijas ->
  `--comprobar` sale 1.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-11-29T18:18:48Z | plan | automatico | persona | 0.20.0 |
| 2026-11-30T05:51:34Z | approve | automatico | persona | 0.20.0 |
| 2026-11-30T05:51:36Z | start | automatico | persona | 0.20.0 |
| 2026-11-30T06:42:36Z | review | automatico | persona | 0.20.0 |
| 2026-11-30T07:08:04Z | finish | automatico | persona | 0.20.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-11-29T20:19:07Z | diseno | agente:a0e9fc4904d0cab57 | 58 | 75702 | 1161667 | 19013 | 40 | 1256440 | - | - |
| 2026-11-30T06:42:36Z | implementacion | sesion:a3bd0e5a-84a6-493e-88fc-1ee15fd41bce | 8 | 4920 | 688420 | 1874 | 0 | 695222 | - | - |
| 2026-11-30T06:42:36Z | implementacion | agente:af8b2dee398e08b64 | 168 | 168542 | 10328882 | 48842 | 3 | 10546434 | - | - |

## Duracion

- Estimada: — (no se entiende: 160 min (de la rama abierta al merge; ~40 min `historia=sin-log`, ~90 min generador, ~30 revision y cierre). El generador `t083-paridad.py` se perdio (`tareas/04-terminadas/TASK-083/tarea.md:75`): hay que reconstruirlo. Trocear: no; dos commits en la misma rama.)
- Real (de la rama abierta al cierre con merge, sin pausas): 76 min
- Cierre (finish): 1282 s, de 2026-11-30T06:46:42Z a 2026-11-30T07:08:04Z
