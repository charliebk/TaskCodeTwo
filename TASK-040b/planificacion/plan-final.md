# Plan — TASK-040b: corte y limpieza con tc2 (parte b de TASK-040)

(Lo consolida el unificador a partir de 2 roles: arquitectura, riesgos; los desacuerdos se senalan, no se promedian.)

## Enfoque propuesto

Duracion estimada: 150 min (de la rama abierta al cierre con merge; senales: 0 ficheros Rust, 4 ficheros de config/doc, 4 commits, 5 criterios, ciclo tc2 completo con revision y merge de Carlos)
0. Antes de `tc2 empezar`: `git merge-base --is-ancestor feature/task-040-f4-5-punto-de-relevo develop` y, si da 0, `git branch -f` de la rama a `develop` (motivo en Desacuerdos; unificador, verificado en codigo).
1. Commit A (arquitectura): `.claude/settings.json` igual a `tareas/TASK-040a/evidencia/settings.json` + comentario `.gitignore:8-9` (H1 MENOR de la 040a); sesion nueva y `tc2 doctor` con `legado taskcode-plugin ok` antes de seguir (riesgos, modo 4).
2. Commit B: `tc2 actualizar --informe --desde de0a996c` relanzado, `tc2 desinstalar --taskcode --proyecto --desde de0a996c` y solo sus `git rm` (`docs/BOARD.md`, `docs/INDEX.md`). Commit C: `CLAUDE.md:3,11,14-33`, `README.md:8-11`, `.gitignore:5`. Commit D solo si `doctor` lo pide. Busqueda final con lista blanca cerrada antes de ejecutarla.

## Reutilizacion (Regla 4D)

- `plan_proyecto` — `crates/tc2/src/desinstalar/taskcode.rs:94-110` — puerta `perdidos=0` y ordenes `git rm`; llama a `sin_perdida` (`migrar.rs:364`), el mismo calculo que `--informe` (`migrar/informe.rs:365-371`): sus dos usos comparten `--desde`.
- Aviso de `doctor` — `crates/tc2/src/doctor/legado.rs:27,30` (arquitectura) — criterio 4, lee `enabledPlugins`/`statusLine`.
- Orden de busqueda y sus 29 resultados — `TASK-040a/tarea.md:66`, `TASK-040a/evidencia/busqueda.txt` (arquitectura) — criterio 4, sin script nuevo.
- Nuevo: `.claude/settings.json` — probado y no commiteado a proposito en la 040a (`TASK-040a/tarea.md:50`); no hay otro interruptor por proyecto.

## Desacuerdos entre roles, y como se resuelven

- `--desde` — arquitectura: `7402b967` (merge del PR, su suposicion) / riesgos: `de0a996c` (relanzar `--informe` con ese sha) — gana riesgos — `desinstalar` pasa `--desde` a `sin_perdida` (`desinstalar/taskcode.rs:99`), que es `informe::evaluar`; con un sha posterior a la migracion no hay tareas 0.16 en el arbol y da `rechazada motivo=sin-origen` (`migrar/informe.rs:378-382`), que la puerta convierte en bloqueo (`taskcode.rs:105-107`). El ensayo uso igual el develop previo (805f5d30, `TASK-040a/tarea.md:62`).
- Rama existente — arquitectura: `tc2 empezar` la acepta sin mas (suposicion) / riesgos: peligrosa, `switch` en la raiz pisaria el worktree `tareas/`; avanzarla a `develop` — gana la mitigacion de riesgos, con el escenario corregido: `start` no hace `switch` en la raiz; con rama local existente va a `git::reanudar` (`toma/mod.rs:362-378`), que hace `worktree add` en `.taskcodetwo/worktrees/TASK-040b` sobre la punta tal cual (`git/rama.rs:473-486`), sin moverla a la base. El worktree de estado no se toca, pero la tarea trabajaria sobre el arbol pre-migracion (con `tareas/` versionado y el `CLAUDE.md`/`.gitignore` viejos). Por eso el paso 0: fast-forward a `develop` solo si la rama es ancestro; si no lo es, parar y decide Carlos.
- Lista blanca — arquitectura: dos capas, rutas enteras + excepciones por texto exacto de linea (`settings.json` y `README.md:24-25`) / riesgos: `settings.json` por nombre de fichero, lista cerrada con motivo por entrada antes de ejecutar — gana arquitectura en la forma (por texto exacto: protege la clave y sigue viendo cualquier otro rastro que entre en `settings.json`) y riesgos en el procedimiento (cerrada y motivada en `## Resultado` antes de la busqueda, para que no se amplie a posteriori).
- `.gitignore:5-6` — arquitectura: retirar `/logs/` (tc2 no escribe `logs/` en el repo) / riesgos: reescribir solo el comentario de la linea 5, porque `desinstalar` conserva `logs/` como del proyecto (`taskcode.rs:18,48`) y sin la regla un `git add -A` lo versiona — gana riesgos: el criterio admite "reescrito" y retirar la regla abre un fallo sin ganar nada.
- Comprobacion de CI permanente contra el rastro — arquitectura la descarta y anticipa que riesgos la pediria / riesgos no la pide — sin desacuerdo real: queda descartada (`TASK-040a/planificacion/plan-final.md:45`, citado por arquitectura).

## Riesgos aceptados y que los contiene

- Borrar la clave `taskcode-plugin@...: false` para conseguir 0 resultados — riesgos (modo 2) — excepcion por texto exacto en la lista blanca.
- Ampliar la lista blanca hasta dar 0 o reescribir licencias/guia/xtask — riesgos (modo 3) — lista cerrada antes de ejecutar; sus entradas, las que Carlos ya decidio (arquitectura, `TASK-040a/tarea.md:66`).
- Hooks de la 0.23 escriben en `.git/taskcode/` y `desinstalar` bloquea con `cambiado-tras-migrar` — riesgos (modo 4) — commit A, sesion nueva, `doctor ok` antes del commit B.
- `desinstalar` sale por stderr y PowerShell lo pinta como error — riesgos (modo 7) — decidir por la linea `desinstalar ...` de stdout.
- Borrado de `.git/taskcode/` fuera de git — riesgos — anotar el sha del legado antes de aplicar; solo borra si los bytes coinciden (`taskcode.rs:13-16`).
- Criterio 2 incumplido mientras el merge no lo haga Carlos — riesgos — no se da por bueno hasta ver el sha en `develop`.
- Suposicion no verificada: `.claude/settings.local.json` con el plugin a `true` — riesgos (modo 5) — mirarlo a mano antes del commit B.
- Suposicion no verificada: la 2.a pasada de `desinstalar` da `persona=2 pendiente=0` igual — riesgos — se ve en el `--simular` posterior (en la copia dio `persona=0`).
- Suposicion no verificada: las otras 20 ramas locales con `tareas/` versionado — riesgos — fuera de alcance; no se reutilizan aqui.
- Sin cubrir: ningun rol revisa el contenido nuevo de `CLAUDE.md` frente a los comandos reales de tc2 — se contrasta con `docs/referencia.md:104,152,208,336` (citas de arquitectura) en la revision.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):
No hay codigo: son comprobaciones con evidencia, no tests de `cargo`.
- C1: `perdidos=0` con 262 tareas — `tc2 actualizar --informe --desde de0a996c` relanzado antes del commit B — un `--desde 7402b967` da `sin-origen` (control negativo) — riesgos.
- C2: commit unico con solo los dos `git rm` — `git show --stat` del commit B y `--simular` posterior con `persona=0` — un tercer fichero en el commit lo invalida — arquitectura.
- C3/C4: `doctor` con `legado taskcode-plugin ok` — `tc2 doctor` en la rama — plugin a `true` devuelve el aviso (mutacion del ensayo, `TASK-040a/tarea.md:65`) — arquitectura y riesgos.
- C4: busqueda final vacia con la lista blanca cerrada — `git grep` de `TASK-040a/tarea.md:66` — reintroducir `taskctl` en `CLAUDE.md` la pone roja — riesgos.
- C5: transiciones plan→terminar escritas por `tc2` — tabla `## Transiciones` de la tarea — arquitectura.

## Lo que necesita decision de una persona

- Mantener o quitar la regla de commits sin tildes de `CLAUDE.md:10-12` — los dos roles la dejan como suposicion; el unificador no encontro en `crates/tc2/src` ninguna comprobacion de ASCII en mensajes de commit (busqueda acotada, no exhaustiva). Propuesta: mantenerla, es inocua. Decide Carlos.
- Si la rama de la 040a no es ancestro de `develop`, que hacer (rama nueva o fast-forward forzado) — cambia el `rama:` compartido con la 040a.
- Aprobar el plan entero con `tc2 approve`: no se implementa nada antes.

## Troceo

No se trocea: 150 min, sin codigo, y la 040b ya es una parte de TASK-040.
