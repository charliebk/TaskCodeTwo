---
formato: 2
id: "TASK-093a"
titulo: "proyecto, puerta y simular (parte a de TASK-093)"
tipo: "feature"
sprint: 9
etiquetas: []
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-093-f9-10-desinstalacion-limpia-de-taskcode"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 1751488
tokens_implementacion: 42043391
tokens_revision: 14662411
creado: "2026-11-14"
actualizado: "2026-12-18"
dependencias: ["TASK-013", "TASK-064c", "TASK-212d"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Parte a del troceo de TASK-093 (F9-10 Desinstalacion limpia de TaskCode 0.16), partes TASK-093a, TASK-093b en la rama feature/task-093-f9-10-desinstalacion-limpia-de-taskcode.

TASK-093a (180 min): pasos 1 a 3 y la parte del paso 5 que les toca. C2, C3, C4 y la mitad de proyecto de C1; tests T1 y T3 a T8. Deja `--016 --proyecto` completo.

Objetivo de la tarea entera:

> Desinstalación limpia de TaskCode 0.16 en la máquina y en los proyectos (plugin, status line, hooks, ficheros de estado bajo `.git`, caché del marketplace; `logs/` es del proyecto y no se borra, fila 78 de la adenda TASK-211 de F1-12), tras actualizar o sin hacerlo, con `--simular` (RR-16)
>
> Tarea F9-10 del plan (docs/plan/PLAN-TASKCODE-2.md). Dependencias en el plan: F9-2, F1-12.
>
> Contexto (Carlos, 2026-11-14, RR-16): hace falta un comando para desinstalar de forma limpia tanto TaskCode (0.16) como TaskCodeTwo, sin dejar rastro en la máquina ni en los proyectos (plugin, CLI, status line, hooks, ficheros de estado, logs, caché del marketplace) y sin perder tareas ni historial salvo confirmación explícita de la persona.
>
> Reformulacion de Carlos (2026-12-17): sustitucion limpia de TaskCode actual sin perder ningun dato. La desinstalacion solo procede con el informe sin perdida de la TASK-212 en verde y no borra nada que no este traducido o en legado.

## Criterios de aceptacion

- [x] En un proyecto migrado con TaskCode legacy (0.16/0.2x), `tc2 desinstalar --taskcode --proyecto --desde <sha>` no deja rastro de ella en el proyecto (`.git/taskcode/` borrado; `logs/` y `.claude/` conservados; lo versionado en `develop` sale como orden `git rm` para la persona), con test
- [x] las tareas y su historial se conservan (`develop`, `taskcodetwo/tareas` y su remota con el mismo sha, y `actualizar --informe` sigue en `perdidos=0`), con test
- [x] Se niega a desinstalar si el informe sin perdida de `tc2 actualizar --informe` (TASK-212) no esta en verde, con test
- [x] `--simular` lista cada cosa que borraria y donde quedo su dato (traducido o legado), con test

## Resultado

Implementado en 7f37ad8e (informe partido en `Veredicto` y presentacion; `migrar::sin_perdida`; un solo recorrido de `.git/taskcode/`), 775411dd (`huella::DUENO_TASKCODE`), 16ae98d3 (fixtures a `tests/comun/migrado.rs`), 78c7a6d0 (`tc2 desinstalar --taskcode --proyecto --desde`) y ebf1ef8d (`instalar.md` y el «No verificado» del ADR F1-12). `cargo fmt --check`, `cargo clippy --workspace --all-targets -D warnings` y `cargo xtask verificar --perfil rapida` en verde.

Cambios de Carlos durante la tarea (2026-12-18): la opcion es `--taskcode` (TaskCode legacy va por la 0.23, no solo la 0.16; la constante `DUENO_TASKCODE` conserva el valor `taskcode-016`, que es contrato de F2-14); la migracion es una herramienta solo suya (se ocultara y se borrara despues; acabado minimo); y «quitar cualquier indicio» (lo versionado con un commit en `develop` y los hooks/status line de `.claude/`) NO lo hace tc2: lo hace la tarea que migra cada proyecto, ejecutando las ordenes `git rm` que da tc2 y limpiando `.claude/` a mano, con comprobacion final (ampliarlo en tc2 exigia abrir el puerto git a commits en `develop` y cambiar las filas 69, 70 y 79-85 del ADR).

- C3: si el informe no esta en verde (`perdidos`, `sin-migracion`, `sin-origen`, `desde`, `config-016`) el plan es una sola linea `clase=informe ... motivo=<motivo>` que bloquea: `rechazada` (3) sin tocar nada, tambien con `--simular`. La linea de `actualizar --informe` no cambia (46/46 de `actualizar_proyecto`).
- C1 (proyecto): `desinstalar/taskcode.rs`. Cada fichero de `.git/taskcode/` igual a su copia del legado se borra con el efecto nuevo `FicheroSi { ruta, hash }` (no borra si los bytes cambiaron desde el plan); `cadena.lock` con `dato=regenerado`; fichero en `cambiados` o no comparado se conserva con `motivo=cambiado-tras-migrar` y bloquea; carpetas con `CarpetaSiVacia`. `logs/` y `.claude/` quedan `dueno=proyecto decision=conserva dato=del-proyecto`. Lo versionado de tipo legado de `HEAD` (filas 36, 69, 70, 83-85) sale `decision=persona orden=git rm -- '<ruta>'` si su blob es igual al del legado; si no, `conserva motivo=distinto-del-legado`.
- C2: el plan no toca la rama de estado, `develop` ni la config de formato 2.
- C4: `Extra` gana `dato` (`Tipo::nombre` via `al_legado`/`fila_fichero`) y `a=<migracion>:<ruta>` (del veredicto), en `linea()` y `json()`.
- Opciones: `--taskcode` y `--desde` se exigen mutuamente; no se combinan con `--config` ni `--borrar-tareas`; `--taskcode --maquina` da `uso motivo=maquina-taskcode` hasta la TASK-093b.
- Tests nuevos: integracion `simular_taskcode_lista_cada_cosa_y_donde_quedo_su_dato` (17 lineas y la final escritas a mano, ningun byte cambia), `desinstalar_taskcode_proyecto_sin_rastro_y_sin_perder_tareas` (`.git/taskcode/` borrado; `logs/`, `.claude/`, `docs/` iguales; `develop`, `taskcodetwo/tareas` y su remota sin moverse; `git log -- tareas` igual; informe sigue en `perdidos=0`), `informe_no_verde_rechaza_sin_tocar_nada` (`sin-migracion`, `desde`, `perdidos`, con y sin `--simular`); unitarios `taskcode::tests::cambiado_tras_migrar_bloquea`, `dato_y_a_en_linea_y_json`, `fichero_si_no_borra_lo_cambiado` y casos nuevos en `opciones`. Ninguno cambia de expectativa.
- Mutaciones (8, en rojo y restauradas): `cadena.lock` conserva; `BorrarRamaEstado` en el plan; `bloquea=false`; `Err` de `sin_perdida` como verde; no mirar `cambiados`; sin `a=`; `dato`/`a` solo en `linea()`; `FicheroSi` sin hash.

Desviaciones: «lo versionado» se lee de `HEAD` (donde actua el `git rm`), no de `develop`; `logs/` no se borra nunca (fila 78, del proyecto).

Revision: ronda 1 con cambios solicitados por dos IMPORTANTES de tests que no se ponian rojos (rust H1: despacho de `FicheroSi` en `aplicar`, corregido en 9db144d9 con `fichero_si_cambiado_al_aplicar_es_error` sobre `con_plan`; calidad H1: rama `distinto-del-legado`, corregido en 197df07c con `versionado_distinto_del_legado_se_conserva`) y tres MENORES corregidos (motivo `no-esta-en-el-legado` en bd25cd32, comentario de modulo en 9db144d9). Ronda 2: Rust aprobada; calidad aprobada con correcciones, N1 (instalar.md) corregido en c213a2c4 con verificacion ligera, N2 (nombre del test `cambiado_tras_migrar_bloquea`) y N3 (ruta repetida en el error de `FicheroSi`) aceptados por cosmeticos.

Pendiente: un fichero versionado de la 0.23 fuera del inventario (filas 36, 69, 70, 83-85) no se lista; sin verificar contra una 0.23 real (lo vera la migracion de este repo). El punto 6 del ADR frente a la fila 81 (status line) queda para la TASK-093b.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-18T16:49:30Z | plan | automatico | persona | 0.22.0 |
| 2026-12-18T18:05:12Z | approve | automatico | persona | 0.22.0 |
| 2026-12-18T18:05:13Z | start | automatico | persona | 0.22.0 |
| 2026-12-18T20:07:47Z | review | automatico | persona | 0.22.0 |
| 2026-12-18T21:05:54Z | review | automatico | persona | 0.22.0 |
| 2026-12-18T22:32:40Z | finish | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-18T16:54:33Z | diseno | agente:ae6767c038236aa13 | 52 | 95151 | 1635713 | 20572 | 36 | 1751488 | - | - |
| 2026-12-18T20:07:47Z | implementacion | sesion:d579cd00-f56b-4aed-a2cb-784b334c6317 | 90 | 46995 | 9193790 | 23004 | 0 | 9263879 | - | - |
| 2026-12-18T20:07:47Z | implementacion | agente:aa4a962e1e289896a | 268 | 1411803 | 31266197 | 101244 | 65 | 32779512 | - | - |
| 2026-12-18T20:21:14Z | revision | agente:a439a0e88d24f53fa | 38 | 124306 | 2005447 | 12035 | 7 | 2141826 | 1 | rust-wasm-reviewer |
| 2026-12-18T20:21:14Z | revision | agente:aa23516258abdbad0 | 50 | 145481 | 2901149 | 16602 | 20 | 3063282 | 1 | code-quality-reviewer |
| 2026-12-18T21:50:40Z | revision | agente:a41f8bb5ace5a129e | 114 | 158396 | 7169008 | 31534 | 19 | 7359052 | 2 | rust-wasm-reviewer |
| 2026-12-18T21:50:40Z | revision | agente:a28df84a334af2cf2 | 40 | 127099 | 1947880 | 23232 | 18 | 2098251 | 2 | code-quality-reviewer |

## Autorrevision

- rust-wasm-reviewer — ebf1ef8d
- code-quality-reviewer — ebf1ef8d
- 4D — ebf1ef8d: helper buscado (al_legado, fila_fichero, Tipo::nombre, entradas_de_arbol, lectura::opcional, Shell::comillas, leer_git_taskcode), usos buscados (literal taskcode-016 en maquina.rs, proyecto.rs e init/inventario.rs unificado en DUENO_TASKCODE; recorrido de .git/taskcode unificado en migrar::recorrer_git_taskcode; migrar::DUENO es otro valor y se deja), criterios citados, 8 tests mutados
- rust-wasm-reviewer — bd25cd32
- code-quality-reviewer — bd25cd32
- 4D ronda 2 — bd25cd32: helper buscado (desinstalar separado en plan y con_plan para inyectar un plan; MaquinaEnMemoria y fixtures de tests/comun), usos buscados (motivo nuevo solo en taskcode.rs y diagnostico), criterios citados, 3 tests mutados

## Verificacion ligera

- 2026-12-18T21:50:45Z: ronda 2; commit revisado 484dfa9a4c4cd7b1176cf859727ebcfdd4675b29; commit verificado c213a2c48ad92562c548f6f89149463e9cf1345d; ficheros: docs/distribucion/instalar.md; corregidos: N1; pendientes: ninguno
- 4D menores — c213a2c4: usos buscados (cambiado-tras-migrar en docs/ y crates/), 0 tests (solo doc)

## Duracion

- Estimada: 180 min
- Real (de la rama abierta al cierre con merge, sin pausas): 267 min
- Paso de la hora: 267 min reales frente a 180 estimados
- Cierre (finish): 2502 s, de 2026-12-18T21:50:58Z a 2026-12-18T22:32:40Z
