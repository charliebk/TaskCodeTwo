---
formato: 2
id: "TASK-215"
titulo: "Ensayo de recuperacion del legado en una copia de Topoplanet"
tipo: "feature"
sprint: 9
etiquetas: ["migracion", "cli"]
complejidad: "media"
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-215-ensayo-de-recuperacion-del-legado-en-una"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 629640
tokens_implementacion: 3541013
tokens_revision: 1533962
creado: "2026-12-18"
actualizado: "2026-12-18"
dependencias: ["TASK-212d"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Sacado de TASK-212d por decision de Carlos (2026-12-18): ensayar tc2 actualizar --desde <sha> --simular y --plan sobre una copia de Topoplanet desde 80a9f67^1, con origin apuntando a un bare local copiado (nunca al remoto real), y dejar las cifras en el Resultado.

## Criterios de aceptacion
- [x] En una copia de Topoplanet en C:\Users\nullcad2025\AppData\Local\pruebas-claude\taskcodetwo\<carpeta de la tarea>, con origin a un bare local copiado (git remote -v anotado en el Resultado) y tras confirmar que 80a9f67^1 es la base de la migracion, tc2 actualizar --desde 80a9f67^1 da 1200 tareas y 2400 claves anadidas, y repetirlo da 0, anotado en el Resultado
- [x] El diff de git por tarea entre la punta anterior y el commit de recuperacion solo cambia lineas bajo legado: en las 1200 tareas, con el comando y su salida en el Resultado

## Resultado

Ensayo sin cambios de codigo, con `tc2 0.1.0-rc.1` compilado en release desde develop `e4842f37c12e3d038a8ce4eac76bc571eb1579ab` (target propio, 3 min 47 s). Cifras exactas: no hizo falta preguntar a Carlos (decision 2).

- Copia y bare en `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-215`: `git clone --no-local` de la carpeta local de Topoplanet (sin contactar GitHub); bare con `fetch <copia> +refs/remotes/origin/*:refs/heads/* ^refs/remotes/origin/HEAD +refs/tags/*:refs/tags/*` (60 ramas; `taskcodetwo/tareas` = `19050dc980d45ec95875ec59d46e2f7ca358d58b`, igual que en el Topoplanet real). Blindaje comprobado antes de `--simular` y antes de `--plan`: `git remote -v` da `origin ...\task-215\bare.git` (fetch y push); `config --show-origin --get-regexp "^(remote|url)\."` solo `remote.origin.url` al bare y su `fetch`; sin `pushurl` ni `insteadOf` en ninguna capa; `core.hooksPath` a `task-215\hooks-vacios`; `ls-remote origin` con las 61 refs del bare.
- Base: `git rev-parse 80a9f67^1` = `267673ecf1c2a11f25a70d320795f2fbb788727e`; es el primer padre del commit «taskcodetwo: proyecto en formato 2» (`321692dc`) y el trailer `Migrado-desde` de `1e9c5e01`. Se paso el SHA completo. Base con 1200 `tarea.md` (1131 planificadas, 69 terminadas) y punta de estado con 1200, ninguna con `legado:`.
- C1: `--simular --desde 267673ec...` (1,38 s; `ls-remote` previo = `estado=`): `actualizar ok recuperacion=si desde=267673ec... estado=19050dc9... recuperadas=1200 claves-anadidas=2400 ausentes=0 simulado=si plan=5651725b...786`, 1200 lineas `accion` con `claves=ultimo_commit_revisado,revision_codex`. `--plan 5651725b... --desde 267673ec...` (20,98 s): `actualizar ok recuperacion=si commit=b621a860e332 intentos=1 tareas=al-dia ... recuperadas=1200 claves-anadidas=2400`; commit `b621a860e332d493a95bd9639c8d5eb25c158d9b` con padre unico `19050dc9` (avance normal, sin `--force`), asunto «estado: recuperar-legado»; las demas ramas del bare sin cambios. Repeticion con un `--simular` nuevo (2,08 s): `actualizar sin-cambios ... recuperadas=0 claves-anadidas=0 ausentes=0`; `for-each-ref` del bare antes y despues igual.
- C2: `git diff --shortstat --no-textconv --no-ext-diff b621a860^1 b621a860` = `1200 files changed, 3600 insertions(+)`, lo mismo con `-- '*/tarea.md'`; lineas anadidas: 1200 `legado:`, 1200 `  ultimo_commit_revisado: null`, 1200 `  revision_codex: false` (los valores de la base 0.16); cero lineas `-`. Oraculo propio `evidencia/oraculo_legado.py` (`python -I`, sin reutilizar `sin_legado`): `ficheros-cambiados-total=1200 ficheros-fuera-de-tarea.md=0 tarea.md-cambiados=1200 lineas-menos=0 lineas-mas=3600 lineas-mas-legado:=1200 ficheros-que-no-cumplen=0 VEREDICTO=OK solo legado`. Control negativo sobre el commit de migracion `19050dc9` frente a su padre: `VEREDICTO=FALLA` (1200 ficheros, 14600 lineas fuera del bloque). Contrastado por lectura con la fixture `sin_legado_publicado` (bloque nuevo y claves detras de un `legado:` existente: los dos son inserciones dentro del bloque).
- Topoplanet real despues: `taskcodetwo/tareas` y `origin/taskcodetwo/tareas` en `19050dc9`, `develop` en `feff5953`, `status` limpio; nunca se contacto GitHub. Carpeta `task-215` borrada (`Test-Path` False).

Desviaciones: ninguna en el ensayo. Un primer `git clone` fallo sin crear nada porque una variable de PowerShell se piso por mayusculas; se repitio.

Pendiente: H2 de la 212d (`--simular` sin aviso con el remoto inalcanzable) sigue sin corregir; aqui se cubrio con `ls-remote` antes de cada simulacion.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-18T14:45:01Z | plan | automatico | persona | 0.22.0 |
| 2026-12-18T14:49:30Z | approve | automatico | persona | 0.22.0 |
| 2026-12-18T14:49:31Z | start | automatico | persona | 0.22.0 |
| 2026-12-18T14:56:53Z | review | automatico | persona | 0.22.0 |
| 2026-12-18T15:04:59Z | finish | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-18T14:48:57Z | diseno | agente:a5bdf23ef666cec6a,a009c8a73c43797dc,aed4ca1df7564ad5a | 42 | 116231 | 490417 | 22950 | 23 | 629640 | - | - |
| 2026-12-18T14:56:53Z | implementacion | sesion:d579cd00-f56b-4aed-a2cb-784b334c6317 | 10 | 10518 | 700276 | 5600 | 0 | 716404 | - | - |
| 2026-12-18T14:56:53Z | implementacion | agente:a31110afcfc6e29a5 | 56 | 118069 | 2685426 | 21058 | 5 | 2824609 | - | - |
| 2026-12-18T15:04:42Z | revision | agente:ac64fc2fb105ac590 | 34 | 101562 | 1420430 | 11936 | 4 | 1533962 | 1 | - |

## Autorrevision

- code-quality-reviewer — 87c27270
- 4D — 87c27270: helper buscado (recuperar.rs tal cual, fixture sin_legado_publicado), usos buscados (sin codigo nuevo; oraculo fuera de sin_legado a proposito), criterios citados, 1 test mutado (control negativo del oraculo sobre el commit de migracion)

## Verificacion de documentacion

- 2026-12-18T15:04:47Z: la tarea solo cambia documentacion (17 fichero(s) dentro de rutas_documentacion de "develop"); no se ejecuta `cargo xtask verificar --perfil rapida`, sin comprobacion de documentacion declarada

## Duracion

- Estimada: 55 min
- Real (de la rama abierta al cierre con merge, sin pausas): 15 min
- Cierre (finish): 12 s, de 2026-12-18T15:04:47Z a 2026-12-18T15:04:59Z
