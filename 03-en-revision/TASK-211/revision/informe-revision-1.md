# Informe de revision — TASK-211 (ronda 1)

- Commit revisado: 4b6dc81765467386bb28fa53e7dbfad1d14b0424
- Revisor: code-quality-reviewer (general-purpose, sonnet)
- Veredicto: aprobada con correcciones

Alcance: tarea solo de documentacion, un unico fichero (`docs/adr/F1-12-actualizacion-entre-versiones.md`, +304 lineas, 0 quitadas). Sin codigo ni suite que correr. Queda sin comprobar lo que depende de TASK-212 (que `tc2` lea una tarea con `legado:`).

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | corregido (4a4ea837) | docs/adr/F1-12-actualizacion-entre-versiones.md (fila 81) | implementacion |
| MEN-2 | MENOR | aceptado | docs/adr/F1-12-actualizacion-entre-versiones.md (regla por defecto y fila 78) | plan |
| MEN-3 | MENOR | corregido (4a4ea837) | docs/adr/F1-12-actualizacion-entre-versiones.md (script de contraste, `[a-z_]+`) | implementacion |
| MEN-4 | MENOR | aceptado | docs/adr/F1-12-actualizacion-entre-versiones.md (tipo de las filas 8 y 35; ensayo TASK-001; version del plugin) | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

Sin CRITICO ni IMPORTANTE.

- MEN-1: la fila 81 dice «la 2.0 instala la suya (`desinstalar/maquina.rs:490-497`)», pero esas lineas son la desinstalacion (quitan el `statusLine` solo si es la orden de la 2.0). La 2.0 no instala nada: `init/inventario.rs:414-430` la propone con `motivo=pegar-a-mano` en `.claude/settings.local.json` del proyecto. La copia de seguridad que cita no tiene linea que la respalde.
- MEN-2: la regla por defecto solo mira `tareas/`, `.taskcode/` y `.git/taskcode/`; el plugin 0.23.0 tambien puede escribir `docs/METRICAS.md` (`metricas.ts:127`), `docs/registro-puertas.md` (`finish-verificacion.ts:116`) y `docs/doctor-deploy/**` (`doctor-deploy.ts:13`, `:228`), ausentes de las dos muestras. No se pierden (la desinstalacion no borra lo que no esta en la tabla), pero no tienen tipo ni seguimiento. La fila 78 deja `logs/*` como del proyecto aunque versiones antiguas del script escribian en `logs/gitflow/`.
- MEN-3: el contraste usa `[a-z_]+` para claves de frontmatter y de config; el codigo admite `a-z0-9_-` (`tarea/yaml.rs:76-81`, `clave_admitida`). Comprobado: `"foo-bar: 1" -match '^[a-z_]+:'` da `False`. Hoy no afecta (las 22 claves son `[a-z_]`).
- MEN-4: la fila 8 (`.gitkeep`) y la 35 (`config-2.yml`, mixta) llevan tipo «traducido» discutible; el ensayo de TASK-001 (`lineas-anadidas=3`) no trae el comando que lo produjo; la adenda dice «taskctl 0.22.0» y tambien hay 0.23.0 en la cache (mismos hooks y rutas).

Comprobaciones reproducidas (clon propio en `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-211-calidad`, borrado; Topoplanet solo lectura, `git status` limpio antes y despues):
1. Contraste de la adenda tal cual: `filas=82 ficheros=3955 claves=31964 unicos=3826 sin-fila=0` en el clon (sin los 37 ficheros de `.git/taskcode` de TaskCodeTwo); con el repo real `ficheros=3994 unicos=3853 sin-fila=0` (+2 de `revision/` posteriores). Coherente.
2. Mutaciones (copia del ADR sin una fila): sin la 76 `SIN FILA: .git/taskcode/progreso-contador`; sin la 26 `fm:revision_codex`; sin la 41 `cfg:rama_base`; sin la 18 `fm:estado`; sin la 4 `sin-fila=1416`. Todas en rojo.
3. Topoplanet: `80a9f67^1 = 267673e`, `80a9f67^2 = 321692d`; 1200 `tarea.md` en la base (1131 planificadas, 69 terminadas); las 22 claves de `CLAVES_V1` 1200 veces cada una; `revision_codex: false` y `ultimo_commit_revisado: null` x1200; config con 8 claves y 20 comentarios; 12 ficheros en `.git/taskcode`; recuperacion con `80a9f67^1`: 1200 tareas, 2400 claves, 0 solo previas; con `80a9f67^2`: 0/0/0. `estado:` = carpeta en 1200/1200 y en 250/250 de TaskCodeTwo.
4. TaskCodeTwo: 2149 ficheros, 250 `tarea.md`, config con 4 claves y 9 comentarios, 37 ficheros en `.git/taskcode`.
5. Lineas de codigo citadas: todas dicen lo que la adenda afirma (`migrar.rs:57`, `:64`, `:173`, `:412`; `formato2.rs:41`, `:46-51`, `:67`, `:197`; `modelo.rs:685`, `:702`, `:708`, `:723`, `:1141`; `claves.rs:45` con 30 claves = 2 renombradas + 28 retiradas; `historia.rs`, `estado/mod.rs:63-65`, `config/validar.rs:188`, `config/mod.rs:468`, `yaml.rs`), salvo la de MEN-1.
6. Decisiones de Carlos: fuera de `tareas/` solo cambia el ADR; `CHANGELOG.md` no cambia y la fila 71 lo deja en el proyecto; `.git/taskcode/` del clon donde se migra (filas 72-76 y paso 4); BOARD e INDEX a `legado/` (filas 69-70); toda fila apunta a TASK-212, TASK-093 o «—».
7. Recuento: 82 filas numeradas 1..82, destino y tipo no vacios; 35/40/3/4.

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple

## Lecturas fuera del contexto permitido

- Plantilla `informe-revision-1.md` y `skills/task-workflow/revision.md` del plugin 0.23.0: para la forma del informe.
- `crates/tc2/src/` (`migrar.rs`, `migrar/formato2.rs`, `migrar/historia.rs`, `tarea/modelo.rs`, `tarea/yaml.rs`, `config/claves.rs`, `config/validar.rs`, `config/mod.rs`, `estado/mod.rs`, `desinstalar/maquina.rs`, `desinstalar/proyecto.rs`, `init/inventario.rs`): para comprobar las lineas citadas, como pedia el encargo.
- Plugin `taskcode-plugin` 0.22.0 y 0.23.0 (`hooks/hooks.json`, `src/*.ts`, `scripts/*`): para contrastar hooks, `.git/taskcode`, `cadena.lock` y lo que la 0.2x escribe en `docs/` (origen de MEN-2).
- Topoplanet (solo lectura: `git log/rev-parse/ls-tree/grep/show`, `Get-ChildItem`) y `.git/taskcode`, `logs/`, `.git/hooks` y `.gitignore` de TaskCodeTwo: para el contraste y las cifras.
