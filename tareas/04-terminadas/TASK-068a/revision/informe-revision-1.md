# Informe de revision — TASK-068a (ronda 1)

- Commit revisado: b1e96671be0b340815bd6b8e39a140a3fcc42a5d
- Revisor: code-quality-reviewer
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | aceptado | docs/auditoria/AUDITORIA-EXTERNA-2026-12-13.md:107-189 | implementacion |
| MEN-2 | MENOR | aceptado | docs/auditoria/AUDITORIA-EXTERNA-2026-12-13.md:128,130,131 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Debajo, la reproduccion de cada hallazgo.

Alcance: solo documentacion; no se corrio la suite (no hay codigo) ni red. Se leyo el codigo de `develop` en 402d8694 con `git show`, sin checkout ni clon.

### Lo que cumple (comprobado)

- Encargo: recoge agente sin contexto, solo lo negativo, documentacion como afirmaciones por comprobar, las tres preguntas, la tabla con las seis columnas y el barrido de F9-5 (coincide con la adenda de F1-8, que lo deja «para F9-6»). Declara honestamente que es una reconstruccion y que lo elidido son rutas y el `CARGO_TARGET_DIR`.
- Limites del aislamiento: honestos (docs/auditoria ausente pero tareas/ y plan presentes; CLAUDE.md global y memoria no se pudieron quitar; modelo de la original desconocido). El clon temporal esta borrado (`%LOCALAPPDATA%\pruebas-claude\taskcodetwo` vacio).
- Tabla con `| ID | Severidad | Area | Resumen | Evidencia | Verificado |` exacta.
- N1: `cierre.rs:23-25` es `SCRIPT`; `es_script` (l.119-125) y `candidatos` (descarta tokens sin `.` ni `/`, l.~176-200) hacen lo que el informe dice, por lo que `python -m chequeo` no nombra ruta. `ejecutar.rs:226-245` lee el estado de confianza y `:305-327` lanza la shell con la orden: coincide.
- N2: `plataforma/deteccion.rs:57-82` tiene el caso `(None, Some((d, base))) => (d, base)` sin exigir que el host de `api` sea el de `origin`, mientras que con host conocido si lo exige. `identidad.rs:392-397` (en `crates/tc2/src/identidad.rs`) es `clave_plataforma`, que lee la clave de la base. Coincide.
- N3 (`git/puerto.rs:285-290,564`), N4 (`init/inventario.rs:214-222`, ROADMAP:147 TASK-041 terminada) y N6 (no hay `plugin.json` ni `cli.lock` versionados) tambien coinciden.

### MEN-1 — Faltan secciones de la original sin avisarlo

La original tiene «Problemas de adopcion» y «Sugerencias priorizadas»; la nueva no. El encargo reconstruido no las pide, asi que no es un fallo del auditor, pero el documento no dice que la estructura difiere y 068b compara con la original. Sugerencia: una linea en la cabecera («sin secciones de adopcion ni sugerencias: el encargo reconstruido no las pide»). Aceptable.

### MEN-2 — Referencias fichero:linea del auditor algo desplazadas (para 068b)

Texto del auditor sin retocar, asi que no se corrige aqui, pero 068b debe anotarlo: N4 cita `huella.rs:76-78` (esta en `crates/tc2/src/huella.rs`, no en `init/`; la linea 77 si contiene `sin-plantilla`); N6 cita `plugin/bin/tc2:243` para «no hay cli.lock» y el mensaje esta en la linea 238; N7 cita `:262-264,186-205` y las lineas 262-264 no son la ejecucion de la cache. Ninguna cambia la sustancia de N1 ni N2.

## Regla 4D

- Duplicacion: cumple (reutiliza la estructura de la original; no hay helper que reimplementar)
- Desviacion: cumple (solo el fichero de la auditoria)
- Diluvio: cumple
- Disfraz: cumple (sin tests; no se afirma nada ejecutado sin evidencia: los no verificados estan marcados)

## Lecturas fuera del contexto permitido

ninguna (el codigo de develop se leyo con `git show 402d8694:...`, dentro de lo que pedia la tarea: comprobar N1 y N2)
