# Informe de revision — TASK-187b (ronda 1)

- Commit revisado: 505cdc017203e5d78118c6b213527a1ec6d16695
- Revisor: code-quality-reviewer
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/migrar.rs:402 | implementacion |
| MEN-1 | MENOR | corregido | crates/tc2/src/migrar.rs:717 | implementacion |
| MEN-2 | MENOR | corregido | crates/tc2/src/migrar.rs:412 | implementacion |
| MEN-3 | MENOR | corregido | crates/tc2/src/migrar.rs:642 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Debajo, la reproduccion de cada hallazgo, o "sin hallazgos" explicito.

Puerta: clon propio en la rama de la tarea (commit 505cdc01 mas la peticion),
`cargo build -p tc2` verde y `cargo test -p tc2 --test actualizar_proyecto --test
referencia`: 20 tests, 0 fallos. Pase generico (el diff de mi parte es
documentacion; revise tambien el codigo porque la peticion lo cita en los
candidatos 4D y el plan lo exige).

### IMP-1 — la limitacion a `tareas/` de `sueltos_en_tareas` no tiene ningun test que la proteja

`sueltos_en_tareas` (migrar.rs:402-427) lanza `git status --porcelain -z
--ignored=matching --untracked-files=all -- tareas`. El pathspec `tareas` es lo
que impide que cualquier ignorado del repo (`target/`, `node_modules/`, `.env`)
bloquee la migracion como `precondicion`; el plan lo declara el centro del
diseno. Mutacion: quitar `"--", "tareas"` (clon, `cargo test -p tc2 --test
actualizar_proyecto` y `--lib migrar::aplicar`): **sobrevive**, los 14 tests y
el unitario siguen en verde. Ningun test crea un ignorado o un no versionado
fuera de `tareas/` y comprueba que `--plan` no lo cuenta. Sin pathspec el
comando haria lo contrario de lo que promete en un repo real (rechazaria
cualquier proyecto con `target/` ignorado y listaria un fichero por linea).
Caso a anadir: `.gitignore` con `*.log`, `x.log` en la raiz y `--plan` con el
hash recien simulado sale `sin-aplicar`, no `precondicion`.

### MEN-1 — ramas sin test y sin comprobacion de hash con proyecto ya migrado

`orden_plan` (migrar.rs:717-727): con `formato: 2` devuelve `sin-cambios` (0)
con **cualquier** hash, sin compararlo (manual: `tc2 actualizar --plan bbbb...`
en un repo con `formato: 2` sale `actualizar sin-cambios formato=2 plan=e3b0...`,
rc=0). Es defendible (idempotente, ADR punto 4), pero ningun test lo fija:
mutacion M7 (cambiar esa rama a `rechazada sin-aplicar`) sobrevive. Tampoco hay
test de que `--plan` acepte el hash en mayusculas (`to_ascii_lowercase`
quitado: sobrevive; comprobado a mano que hoy funciona). Anadir un caso a
`ya_migrado_uso_y_cli` y otro con el hash en mayusculas.

### MEN-2 — `--untracked-files=all` sin test

Con `--untracked-files=normal` (mutacion M9) sobreviven todos los tests: un
directorio nuevo sin versionar saldria como una sola linea `tareas/sub/` en
lugar de sus ficheros. El criterio pide nombrarlos "uno a uno" (ADR nota del
punto 4). El caso `no-versionado` de `precondiciones_bloquean_y_se_nombran` solo
usa un fichero dentro de una carpeta ya versionada. Anadir un caso con un
directorio nuevo con dos ficheros.

### MEN-3 — `--plan` fuera de un repo git da `error git=rev-parse`, no `rechazada motivo=no-es-repo`

`es_worktree_enlazado` corre antes de `planificar` y su fallo sale tal cual
como `Error` (1). Reproduccion en una carpeta sin repo:
`tc2 actualizar --plan <64 hex>` -> `actualizar error git=rev-parse` / `git
rev-parse fallo: fatal: not a git repository`, rc=1; `tc2 actualizar --simular`
en la misma carpeta -> `actualizar rechazada motivo=no-es-repo` con el texto
"lanza el comando dentro de un repositorio git". Dos modos de la misma orden
dan contratos distintos para el mismo caso. Arreglo: tratar el "no es repo" de
`rev-parse` como lo hace `planificar` (o llamar a `es_worktree_enlazado` solo
tras confirmar el repo).

### Comprobaciones hechas sin hallazgo

- Criterio 1, a mano con el binario del clon (repos temporales bajo el clon):
  hash distinto -> `rechazada motivo=plan-distinto` (3, con `plan=` y
  `esperado=`); arbol sucio, tarea a medias, ID repetido (3 copias: 2
  precondiciones), HEAD desacoplado, no versionados e ignorados (fichero y
  directorio ignorado) -> `rechazada motivo=precondicion` (3) con una linea por
  causa; ficheros con espacios y acentos (`nota ñandu.md`, `a.log notas.log`)
  se nombran bien (`%20` en texto, literal en `--json`); todo valido ->
  `rechazada motivo=sin-aplicar` (3); en todos, `git for-each-ref` igual y sin
  `.git/taskcodetwo`. `--plan` + `--json` da la misma salida en JSON (acciones
  y resultado). `--plan` con `--simular`, hash corto, sin hash o repetido: uso
  (2). `tareas/` inexistente: plan valido, `sin-aplicar`. Hash en mayusculas: vale.
- Criterio 2: desde `git worktree add` sale `rechazada motivo=worktree-enlazado`
  (3) aunque el hash sea el del principal; `--simular` desde el mismo worktree
  da `ok`; desde el principal y desde una subcarpeta del principal no rechaza.
- Criterio 3 (ADR F1-12): `docs/adr/F1-12-actualizacion-entre-versiones.md` punto 1
  (nota con codigos 3/4/5 -> `rechazada`, `--plan`, hash sin estado real,
  `--inventario` opcional), punto 4 (marcador rico, atomico, rama borrada solo si
  la punta coincide, precondiciones nuevas) y punto 8 (codigo 5 ->
  `hueco-bloqueante`). Presentes. El texto del punto 4 describe en presente lo
  que implementan las partes c-e (marcador rico, vuelta atras); es diseno del
  ADR, no un fallo, pero la nota no avisa de que en 187b solo existe la
  validacion.
- Documentacion: `docs/referencia.md`, `docs/referencia.en.md` y el uso del
  catalogo coinciden entre si y con el comportamiento (`--plan <hash>
  [--inventario] [--config] [--json]`, "todavia no lo aplica"); el test
  `referencia` pasa.
- Mutacion en el clon: matados M1 (worktree siempre false), M2 (sin
  `--ignored`), M3 (sin head-desacoplado), M4 (sin precondicion id-repetido), M5
  (sin hueco-bloqueante), M6 (hash despues de precondicion), M11 (comprobar
  worktree despues de planificar) y M12 (sin causas). Sobreviven M7, M8, M9 y
  M10 (hallazgos arriba).
- Carrera/escritura: `--plan` no escribe (instantanea de ficheros y refs igual en
  todos los casos manuales y en los tests).


## Regla 4D

- Duplicacion: cumple (candidatos 4D revisados: `Modo`, `orden_plan`, `validar`, `causas` y `plan` solo comparten nombre con otros modulos; `con_acciones` extrae la salida que ya existia en `orden`; `es_worktree_enlazado` y `dir_comun` son llamadas distintas)
- Desviacion: cumple (el diff se queda en `--plan`, precondiciones, worktree y ADR/docs de la tarea)
- Diluvio: cumple (un enum de dos variantes y una funcion pura; sin capas nuevas)
- Disfraz: IMP-1 (una proteccion nueva, el pathspec, sin test que la rompa); MEN-1 y MEN-2 (ramas sin test que las discrimine)

## Lecturas fuera del contexto permitido

- `crates/tc2/src/migrar.rs`, `crates/tc2/src/migrar/aplicar.rs`, `crates/tc2/src/git/estado.rs`, `crates/tc2/src/i18n/catalogo/actualizar.rs` y `crates/tc2/tests/actualizar_proyecto.rs`: para reproducir y mutar el comportamiento que documentan el ADR y la referencia (la peticion los cita en los candidatos 4D).
