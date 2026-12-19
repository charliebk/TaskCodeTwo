---
formato: 2
id: "TASK-211"
titulo: "Inventario sin perdida de TaskCode 0.16/0.2x hacia la 2.0"
tipo: "feature"
sprint: 9
etiquetas: ["migracion", "adr"]
complejidad: "media"
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-211-inventario-sin-perdida-de-taskcode-0-16"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 1034341
tokens_implementacion: 15701507
tokens_revision: 4068261
creado: "2026-12-17"
actualizado: "2026-12-17"
dependencias: []
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Antes de sustituir TaskCode actual por TaskCodeTwo hay que saber todo lo que deja la 0.16/0.2x en un proyecto y a donde va cada dato en la 2.0, sin perder ninguno (decision de Carlos 2026-12-17: conservar y traducir; lo que la 2.0 no usa queda legible en un bloque legado). Hoy tc2 actualizar descarta revision_codex y ultimo_commit_revisado (migrar.rs), la desinstalacion borra .git/taskcode/ y BOARD, INDEX y CHANGELOG no se tratan. Inventario de tareas (frontmatter, cuerpo, revision/, planificacion/, archivadas), .taskcode/config.yml, .git/taskcode/*, logs/, ROADMAP, BOARD, INDEX, CHANGELOG, hooks y status line, con su destino. Adenda del ADR docs/adr/F1-12-actualizacion-entre-versiones.md.

## Criterios de aceptacion
- [x] Adenda en docs/adr/F1-12-actualizacion-entre-versiones.md con una fila por dato de la 0.16/0.2x (origen, destino en la 2.0 traducido o en legado, y como se comprueba) y ninguna fila sin destino
- [x] El inventario se contrasta con una copia de Topoplanet anterior a su migracion y con TaskCodeTwo: todo fichero y campo que aparece en ellas esta en la tabla (lista de lo encontrado en la adenda)
- [x] Dice como se recupera lo que la migracion de Topoplanet de la TASK-069a ya descarto, a partir del commit anterior a la migracion

## Resultado

Implementado en 921b1f55 (solo documentacion: adenda «TASK-211 (2026-12-17)» de `docs/adr/F1-12-actualizacion-entre-versiones.md`, +304 lineas); `cargo xtask verificar --perfil rapida` en verde.

- Introduccion con lo que hoy se pierde y donde (`migrar.rs:64` y `:412`, `formato2.rs:41`, `:67` y `:197`, `modelo.rs:685`) y los cuatro tipos de destino.
- Tabla de 82 filas, todas con destino y seguimiento (TASK-212 o TASK-093): 35 traducido, 40 legado (entre ellas `revision_codex`, `ultimo_commit_revisado`, `config.yml` entera con comentarios, una fila por cada una de las 28 claves de `CLAVES_016` retiradas, BOARD, INDEX y 5 ficheros de `.git/taskcode`), 3 regenerado (`cadena.lock`, hooks, status line) y 4 del proyecto (`CHANGELOG.md` por decision de Carlos, `logs/`, `.claude/`, ramas de tarea).
- Regla por defecto: lo no inventariado va a legado con aviso `no-inventariado`, nunca se retira en silencio.
- Recuperacion de Topoplanet desde `80a9f67^1` = `267673e` (confirmado con `git log --first-parent`): tarea a tarea por `id`, solo las claves que faltan bajo `legado:`, sin reemplazar ficheros; `.git/taskcode` se copia del clon de Carlos antes de desinstalar; prohibido volver a ejecutar `tc2 actualizar`. Ensayo de solo lectura: 1200 tareas, 2400 claves por anadir, 0 tareas solo previas; con `80a9f67^2` sale 0 (base equivocada visible).
- Criterio 2: script de contraste en la adenda (git ls-tree, ls-files, `.git\taskcode`, `logs`, claves de frontmatter solo entre los dos primeros `---`, claves de config, `CLAVES_V1` y `CLAVES_016` del codigo). Salida del 2026-12-17: `filas=82 ficheros=3992 claves=31964 unicos=3851 sin-fila=0`. Mutacion: quitar la fila de `progreso-contador`, `fm:revision_codex` o `cfg:rama_base` da `sin-fila=1` con lo que falta.

Desviaciones: el ensayo de recuperacion son lecturas de git sobre Topoplanet (sigue con `git status` limpio), sin clon; que la 2.0 lee una tarea con `legado:` sale de leer `tarea/yaml.rs` y `modelo.rs`, sin ejecutarlo.

Pendiente: en Topoplanet y TaskCodeTwo `revision_codex` vale siempre `false` y `ultimo_commit_revisado` `null` (se recuperan por fidelidad); ajustar el criterio 1 de TASK-212 (CHANGELOG se queda en el proyecto) y TASK-093 (`logs/` es del proyecto, no se borra); no verificado que la 0.16 borre `.git/taskcode/` (el riesgo real es reclonar antes de copiarlo); `fm:estado` distinto de la carpeta iria a `legado.estado` (TASK-212); sin equivalente verificado en la 2.0 para la mayoria de claves retiradas (van a legado).

Revision ronda 1 (commit 4b6dc817), code-quality-reviewer: aprobada con correcciones. Reprodujo el contraste (`sin-fila=0` en clon y en el repo real), 5 mutaciones de filas en rojo, las cifras de Topoplanet (`80a9f67^1 = 267673e`, 1200 tareas, 2400 claves, 0/0/0 con `80a9f67^2`) y todas las lineas de codigo citadas salvo una. MEN-1 corregido en 4a4ea837 (la fila 81 citaba la desinstalacion como si instalara la status line; ahora cita `init/inventario.rs:428`, `pegar-a-mano`). MEN-3 corregido en 4a4ea837 (el contraste solo veia claves `[a-z_]+`; ahora `[a-z0-9_-]+` como `clave_admitida`; vuelto a ejecutar: `filas=82 ficheros=3994 claves=31964 unicos=3853 sin-fila=0`). Aceptados: MEN-2 (`docs/METRICAS.md`, `docs/registro-puertas.md` y `docs/doctor-deploy/**` que puede escribir el plugin 0.23 no estan en la tabla ni en la regla por defecto; no se pierden, quedan para TASK-212) y MEN-4 (tipo discutible de las filas 8 y 35, ensayo de TASK-001 sin su comando, version 0.22 frente a 0.23).

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-17T21:42:53Z | plan | automatico | persona | 0.22.0 |
| 2026-12-17T21:48:26Z | approve | automatico | persona | 0.22.0 |
| 2026-12-17T21:48:28Z | start | automatico | persona | 0.22.0 |
| 2026-12-17T22:36:14Z | review | automatico | persona | 0.22.0 |
| 2026-12-17T22:43:46Z | finish | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-17T21:47:55Z | diseno | agente:a80b9f42c850c6d92,a525245b28f093a09,aee2f7009fc42c42c | 66 | 123264 | 886716 | 24295 | 44 | 1034341 | - | - |
| 2026-12-17T22:36:14Z | implementacion | sesion:d579cd00-f56b-4aed-a2cb-784b334c6317 | 14 | 8812 | 1763890 | 4461 | 0 | 1777177 | - | - |
| 2026-12-17T22:36:14Z | implementacion | agente:aac19b19581ffd79d | 184 | 209991 | 13645546 | 68609 | 23 | 13924330 | - | - |
| 2026-12-17T22:42:48Z | revision | agente:aa9a73be9953a6563 | 68 | 143015 | 3894698 | 30480 | 2 | 4068261 | 1 | - |

## Autorrevision

- code-quality-reviewer — 921b1f55
- 4D — 921b1f55: helper buscado (CLAVES_V1, CLAVES_016, formato2::Destino, tabla campos-tarea de F1-9), usos buscados (Destino::Retirar en migrar.rs y formato2.rs, CLAVES_016 en config/validar.rs y config/mod.rs, desde_v1), criterios citados, 3 mutaciones del contraste

## Verificacion ligera

- 2026-12-17T22:43:21Z: ronda 1; commit revisado 4b6dc81765467386bb28fa53e7dbfad1d14b0424; commit verificado 4a4ea837b382246057d5bea8532ba531d855700d; ficheros: docs/adr/F1-12-actualizacion-entre-versiones.md; corregidos: MEN-1, MEN-3; pendientes: ninguno
- 4D menores — 4a4ea837: usos buscados (las 3 apariciones del patron `[a-z_]+` en la adenda y la cita de `maquina.rs:490-497`), 0 tests mutados (documentacion; contraste re-ejecutado con `sin-fila=0`)

## Verificacion de documentacion

- 2026-12-17T22:43:34Z: la tarea solo cambia documentacion (17 fichero(s) dentro de rutas_documentacion de "develop"); no se ejecuta `cargo xtask verificar --perfil rapida`, sin comprobacion de documentacion declarada

## Duracion

- Estimada: 150 min
- Real (de la rama abierta al cierre con merge, sin pausas): 55 min
- Cierre (finish): 12 s, de 2026-12-17T22:43:34Z a 2026-12-17T22:43:46Z
