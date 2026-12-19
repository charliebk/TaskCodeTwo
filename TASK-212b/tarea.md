---
formato: 2
id: "TASK-212b"
titulo: "plan e historia (120 min) (parte b de TASK-212)"
tipo: "feature"
sprint: 9
etiquetas: ["migracion", "cli"]
complejidad: "alta"
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-212-actualizar-conserva-todo-y-demuestra-que"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 3640675
tokens_implementacion: 30373627
tokens_revision: 18745631
creado: "2026-12-17"
actualizado: "2026-12-18"
dependencias: ["TASK-212a"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte b del troceo de TASK-212 (actualizar conserva todo y demuestra que no pierde datos), partes TASK-212a, TASK-212b, TASK-212c, TASK-212d en la rama feature/task-212-actualizar-conserva-todo-y-demuestra-que.

Una acción de legado por fichero, con su hash; `legado/**` en el commit de formato 2 (`construir_commit_de_entradas`); la copia de `.git/taskcode/` hasheada en la misma lectura. Test: el tercero de C1, sin la parte de `--informe`.

## Criterios de aceptacion
- [x] `tc2 actualizar` deja en `legado/` de la rama `taskcodetwo/tareas`, en el mismo commit de formato 2, `.taskcode/config.yml` byte a byte (comentarios incluidos), `docs/BOARD.md`, `docs/INDEX.md`, `docs/METRICAS.md`, `docs/registro-puertas.md`, `docs/doctor-deploy/**`, `.taskcode/doctor-deploy.yml` y `.git/taskcode/**` del clon, con test de git real; quitar una ruta de la lista lo pone en rojo
- [x] El plan lista una accion de legado por fichero con su hash, y `CHANGELOG.md` del proyecto queda con el mismo hash, con test

## Resultado

Implementado en 159f93e2 (catalogo de ficheros al legado y deteccion de tokens), b139f562 (plan y commit 3), da54294c (adenda de F1-12 «Legado de ficheros en `tc2 actualizar`») y ee013c87 (test por objeto, sin `Command` de git). `cargo fmt`, `cargo clippy --workspace --all-targets -D warnings` y `cargo xtask verificar --perfil rapida` en verde.

- C1: `migrar/legado.rs` gana `fila_fichero` y `al_legado`, derivados de `FILAS` con `crate::glob::compilar` (sin otra lista de rutas). `.git/taskcode/X` va a `legado/git-taskcode/X`; lo demas a `legado/<ruta>`; la fila 35 (`config-2.yml`) sigue traducida y ademas se copia (`TAMBIEN_EN_LEGADO`). Un fichero sin fila bajo `.taskcode/` o `.git/taskcode/` va al legado con `motivo=no-inventariado`. `historia::construir` monta el commit 3 con `construir_commit_de_entradas(aplanado, aplanadas + legado, cambios)`: lo versionado reutiliza objeto y modo de la base; `.git/taskcode/` se escribe con `ge::blobs_de_bytes` desde los bytes de la lectura del plan. `tareas/legado/` ya existente da `destino-repetido` (`LEGADO_OCUPADO`). Test `legado_en_el_mismo_commit_byte_a_byte` (rutas literales en `AL_LEGADO` y `LOCALES`, CRLF, byte 0xF1, mismo commit, aplanado/`actualizar/formato-2`/`develop` sin `legado/`).
- C2: una linea `clase=legado decision=legado a=<destino>` por fichero, con `blob=<objeto>` para lo versionado y `hash=<sha256> bytes=<n>` para `.git/taskcode/` (leido una vez desde `dir_comun`); sin `.git/taskcode/`, `decision=ausente`. `CHANGELOG.md` sin codigo propio, cubierto por test. Tests `simular_lista_el_legado_fichero_a_fichero`, `legado_cambiado_tras_simular_es_plan_distinto`, `historia::tests::legado_de_la_lectura_del_plan`.
- Decisiones de Carlos: `.git/taskcode/**` en el hash del plan (`plan-distinto`); token (`ghp_`/`glpat-` con 20+ caracteres, URL con usuario) y ruta invalida son precondiciones (`motivo=token`, `motivo=ruta-invalida`) con la ruta y sin el valor, antes de escribir. Test `token_y_ruta_invalida_bloquean`; unitarios `legado::tests::filas_de_fichero` y `legado::tests::tokens`.
- Mutaciones (15, cada una en rojo y restaurada): ruta quitada de `al_legado`, bytes por `String`, `construir` relee disco, legado fuera del commit, fuera del hash, sin URL con usuario, sin `ruta-invalida`, hash del texto decodificado, una accion menos, legado «sin clasificar», `CHANGELOG.md` filtrado, sin `destino-repetido`, `blob=` sin comparar, umbral de token a 0, fila 35 fuera del legado.

Desviaciones: los prefijos de token exigen 20+ caracteres detras (la palabra sola en documentacion no para la migracion; un token real mas corto no se veria); `bytes=` anadido a las lineas de `.git/taskcode/`; `--simular` ahora rechaza con `ruta-no-utf8` un repo con nombres no UTF-8 (antes fallaba al aplicar). `repo_aplicable` escribe `.git/taskcode/`, asi que reanudacion, `--deshacer` y cortes se prueban ya con legado, sin cambiar ninguna asercion. `COMUN_016` pasa a `tests/comun/mod.rs`.

Pendiente: `cadena.lock` (fila 77) ni se copia ni bloquea; un gitlink bajo `docs/doctor-deploy/` y un nombre no UTF-8 en `.git/taskcode/` sin test.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-18T00:47:32Z | plan | automatico | persona | 0.22.0 |
| 2026-12-18T00:59:46Z | approve | automatico | persona | 0.22.0 |
| 2026-12-18T00:59:48Z | start | automatico | persona | 0.22.0 |
| 2026-12-18T02:38:08Z | review | automatico | persona | 0.22.0 |
| 2026-12-18T02:50:44Z | review | automatico | persona | 0.22.0 |
| 2026-12-18T08:12:25Z | review | automatico | persona | 0.22.0 |
| 2026-12-18T09:35:42Z | finish | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-18T00:54:42Z | diseno | agente:ac84eab14e1d968fa,ad25e7e68c39d79a5,a1cf9a2f374a06928,ad9955c7d688f0d33 | 124 | 335869 | 3254018 | 50664 | 92 | 3640675 | - | - |
| 2026-12-18T02:38:08Z | implementacion | sesion:d579cd00-f56b-4aed-a2cb-784b334c6317 | 14 | 86698 | 869905 | 5146 | 3 | 961763 | - | - |
| 2026-12-18T02:38:08Z | implementacion | agente:ad23b2fbab8961247 | 228 | 351127 | 28970625 | 89884 | 35 | 29411864 | - | - |
| 2026-12-18T02:50:43Z | revision | agente:a0bad3015561f16bc | 22 | 129502 | 1076176 | 12746 | 11 | 1218446 | 1 | rust-wasm-reviewer |
| 2026-12-18T02:50:43Z | revision | agente:ad0113d0af696fc3c | 40 | 142621 | 2188169 | 14751 | 16 | 2345581 | 1 | code-quality-reviewer |
| 2026-12-18T03:36:40Z | revision | agente:aff2c80dd089cccfb | 98 | 146776 | 5492205 | 30103 | 1 | 5669182 | 2 | rust-wasm-reviewer |
| 2026-12-18T03:36:40Z | revision | agente:a933be8a06e5c4e2d | 64 | 130339 | 3311623 | 28527 | 9 | 3470553 | 2 | code-quality-reviewer |
| 2026-12-18T08:56:48Z | revision | agente:a674e88373940ad30 | 82 | 446634 | 3536445 | 18548 | 7 | 4001709 | 3 | code-quality-reviewer |
| 2026-12-18T08:56:48Z | revision | agente:aaf6d926c7eedb39e | 42 | 109815 | 1916818 | 13485 | 12 | 2040160 | 3 | rust-wasm-reviewer |

## Autorrevision

- rust-wasm-reviewer — ee013c87
- code-quality-reviewer — ee013c87
- 4D — ee013c87: helper buscado (crate::glob::compilar, distribucion::sha256::hex, ruta_valida, dir_comun, HASH_DISTINTO, construir_commit_de_entradas), usos buscados (hash-object en git/estado.rs unificado en escribir_blobs para entradas_de_cambios y blobs_de_bytes; cierre valor de historia::movimientos pasado a Accion::valor; estado/montaje.rs:359 justificado como fixture de test; lectura fuera de tareas/ compartida en textos_fuera_de_tareas), criterios citados, 15 tests mutados
- rust-wasm-reviewer — a11a25e6
- code-quality-reviewer — a11a25e6
- 4D ronda 2 — a11a25e6: usos buscados (tiene_token en legado_de_ficheros para lo versionado y .git/taskcode; extra.iter().find en migrar y historia, cambiado a Accion::valor en historia.rs:661; fs::read en leer_git_taskcode), 1 test mutado
- rust-wasm-reviewer — 3f1700f7
- code-quality-reviewer — 3f1700f7
- 4D ronda 2 — 3f1700f7: usos buscados (fs::read y al_legado en leer_git_taskcode y legado_de_ficheros), 1 test mutado

## Rondas extra

- Ronda 3: la decide Carlos, para verificar el test de 3f1700f7 que corrige el IMPORTANTE R2-01 de la ronda 2

## Duracion

- Estimada: 150 min
- Real (de la rama abierta al cierre con merge, sin pausas): 516 min
- Paso de la hora: 516 min reales frente a 150 estimados
- Cierre (finish): 2329 s, de 2026-12-18T08:56:53Z a 2026-12-18T09:35:42Z
