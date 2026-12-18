# Informe de revision — TASK-215 (ronda 1)

- Commit revisado: 36f8d33b80da76581a0e5f43a036c7e5ec8c5a81
- Revisor: code-quality-reviewer (agente general-purpose, sonnet, copia y bare propios en %LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-215-calidad, ya borrados; rama en e46a5a54)
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| H1 | MENOR | aceptado | tareas/03-en-revision/TASK-215/evidencia/oraculo_legado.py:120 | implementacion |
| H2 | MENOR | aceptado | tareas/03-en-revision/TASK-215/tarea.md:37 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Sin CRITICO ni IMPORTANTE. Cifras de los dos criterios reproducidas de forma independiente.

### H1 — El oraculo da OK con mutantes que no cambian nada fuera del bloque

Dos commits mutantes sobre `19050dc9` en la copia: (A) `legado:` con `  clave_inventada: 42` en TASK-001 y (B) una sola tarea con valores distintos (`ultimo_commit_revisado: abc`, `revision_codex: true`); los dos dan `VEREDICTO=OK solo legado`. El veredicto (linea 120) no exige 1200 ficheros, ni las claves exactas, ni los valores de la base. Impacto acotado: el criterio 2 («solo cambia lineas bajo legado:») se cumple tal como esta escrito, y recuento y valores se verifican por otras vias (salida de tc2, `--shortstat`, comprobacion de valores contra 267673ec: 1200 tareas con `null|false`). El control negativo sobre la migracion si da FALLA.

### H2 — «61 refs del bare» en el Resultado

En la replica, `ls-remote origin` da 60 refs y el bare tiene 60. Las «60 ramas» y el SHA de `taskcodetwo/tareas` coinciden; la diferencia puede ser el `HEAD` del bare. Sin efecto en los criterios.

### Reproduccion

- tc2 release desde develop `e4842f37c12e3d038a8ce4eac76bc571eb1579ab`, `CARGO_TARGET_DIR` propio.
- `git clone --no-local` de la carpeta local de Topoplanet y bare propio (`+refs/remotes/origin/*:refs/heads/*` y tags); `taskcodetwo/tareas` = `19050dc980d45ec95875ec59d46e2f7ca358d58b`. Blindaje antes de `--simular` y de `--plan`: `remote -v` al bare, sin `pushurl` ni `insteadOf`, `core.hooksPath` vacio, `ls-remote` solo del bare; GitHub nunca contactado.
- `git rev-parse 80a9f67^1` = `267673ecf1c2a11f25a70d320795f2fbb788727e`.
- `--simular`: `recuperadas=1200 claves-anadidas=2400 ausentes=0 plan=5651725b...a786` (mismo plan que el Resultado). `--plan`: commit `c3286485c3bd8024205e6e09f552e2461c200c9a`, padre unico `19050dc9`. `--simular` nuevo: `sin-cambios ... claves-anadidas=0`.
- `--shortstat`: `1200 files changed, 3600 insertions(+)`; 1200 de cada una de `+legado:`, `+  ultimo_commit_revisado: null`, `+  revision_codex: false`; ninguna `-`. Oraculo: `VEREDICTO=OK solo legado`; control negativo: `FALLA`.
- Topoplanet real despues: `status` limpio, `develop` en `feff5953`, `taskcodetwo/tareas` y `origin/taskcodetwo/tareas` en `19050dc9`.

Resolucion: H1 y H2 aceptados (ciclo corto). H1: el oraculo cubre lo que pide el criterio 2; el recuento (1200) y los valores (`null|false` de la base) quedan probados aparte por tc2, `--shortstat` y esta revision. H2: errata de redaccion sin efecto (60 ramas mas el `HEAD` del bare).

## Regla 4D

- Duplicacion: cumple (el oraculo no reutiliza `sin_legado`, a proposito)
- Desviacion: cumple
- Diluvio: cumple (script unico en `evidencia/`)
- Disfraz: cumple con matiz (H1: el oraculo es mas laxo que las cifras, que se prueban aparte)

## Lecturas fuera del contexto permitido

- Topoplanet real, solo lectura: `rev-parse` de refs y `status`.
