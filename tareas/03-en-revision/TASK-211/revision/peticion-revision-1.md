# Peticion de revision — TASK-211 (ronda 1)

- Tarea: TASK-211 — Inventario sin perdida de TaskCode 0.16/0.2x hacia la 2.0
- Rama revisada: feature/task-211-inventario-sin-perdida-de-taskcode-0-16
- Rama base: develop
- Commit revisado (HEAD): 4b6dc81765467386bb28fa53e7dbfad1d14b0424
- Fecha: 2026-12-17
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-211 (criterios de aceptacion y plan)
- Alcance: completa (motivo: primera ronda de revision)

## Instrucciones para el agente revisor

Eres un revisor INDEPENDIENTE del agente que implemento. Tu trabajo es
reproducir empiricamente, no leer el diff y opinar: clona el repo a un
directorio temporal, corre la suite tu mismo (salvo que esta
peticion ya traiga la verificacion de la ronda en verde para el commit revisado;
entonces vale ese resultado) y construye el caso que
rompe el codigo antes de reportarlo. Clasifica cada hallazgo como
CRITICO (perdida de datos, corrupcion de estado, el comando hace lo
contrario de lo que dice), IMPORTANTE (comportamiento incorrecto en un
caso real, no de borde) o MENOR (todo lo demas). Un "sin hallazgos"
explicito tambien vale; inventar hallazgos, no. Vuelca tu salida en el
informe de esta ronda (informe-revision-1.md), sin borrar la
peticion.

## Contexto permitido

Lee solo esto: el enunciado y el plan de la tarea, y los ficheros de tu parte del diff.
Si necesitas algo mas, leelo y anotalo con su motivo en `## Lecturas fuera del
contexto permitido` de tu informe.

- tareas/03-en-revision/TASK-211/tarea.md
- tareas/03-en-revision/TASK-211/planificacion/
- docs/adr/F1-12-actualizacion-entre-versiones.md

## Commits a revisar (git log develop..HEAD)

````
4b6dc817 docs(TASK-211): resultado y autorrevision
921b1f55 docs(TASK-211): adenda de F1-12 con el inventario sin perdida de la 0.16/0.2x, regla por defecto y recuperacion de Topoplanet
e6b4b076 chore(TASK-211): tarea en curso
````

## Diff completo (git diff develop..HEAD)

````diff
diff --git a/docs/adr/F1-12-actualizacion-entre-versiones.md b/docs/adr/F1-12-actualizacion-entre-versiones.md
index ed9e04e5..6fc042e3 100644
--- a/docs/adr/F1-12-actualizacion-entre-versiones.md
+++ b/docs/adr/F1-12-actualizacion-entre-versiones.md
@@ -901,3 +901,307 @@ Lo que queda abierto:
 - **Hallazgos**: (A) cambiar a un `develop` anterior a la migracion con el worktree `tareas/` montado pisa sus ficheros (borro `ROADMAP.md`, recuperado identico; mientras falto, el panel perdio los hitos y la lista de siguientes); (B) el panel propio de Topoplanet pone el coste a 0 con el formato 2 (lee `modelo_sugerido`, que pasa a `roles.implementacion.modelo`); (C, D) `doctor` avisa de `exclude`, `gitignore` y `versionar` aunque estan. Quedan para revisar en la parada tras TASK-069.
 - `--deshacer` sobre GitHub real no se ha ejecutado (no hizo falta).
 
+## Adenda TASK-211 (2026-12-17): inventario sin pérdida de la 0.16/0.2x
+
+Decisión de Carlos del 2026-12-17: sustituir TaskCode 0.16/0.2x por la 2.0
+**sin perder ningún dato**; lo que la 2.0 traduce se traduce y lo que no usa
+queda legible en un **legado**. Esta adenda revisa la decisión 2 en ese punto:
+hoy `tc2 actualizar` retira `revision_codex` y `ultimo_commit_revisado`
+(`migrar.rs:64`, `Tarea::desde_v1` en `tarea/modelo.rs:685`) y 28 claves de la
+config (`formato2::Destino::Retirar`, `migrar/formato2.rs:41` y `:197`,
+acción `retirar` en `migrar.rs:412`), no copia los comentarios de la config
+(`plana_016`, `formato2.rs:67`) ni trata `docs/BOARD.md`, `docs/INDEX.md` ni
+`.git/taskcode/`. Esas pérdidas siguen hasta que se cierren TASK-212
+(actualizar) y TASK-093 (desinstalar); todo el código cabe en esas dos, sin
+altas nuevas (Carlos).
+
+Tipos de destino:
+
+- **traducido**: la 2.0 tiene el mismo dato, en la misma clave o en otra;
+- **legado**: la 2.0 no lo usa y se guarda legible y byte a byte: en el
+  frontmatter, bajo un mapa `legado:` de la tarea; un fichero, bajo
+  `legado/` en la raíz de la rama de estado `taskcodetwo/tareas` con su ruta
+  de origen. Hoy un `legado:` ya se lee y se conserva crudo como clave
+  desconocida (`tarea/yaml.rs:98-140`, `modelo.rs:1141`; `doctor` avisa); que
+  deje de avisar y entre en el informe es de TASK-212 (leído del código, no
+  ejecutado);
+- **regenerado**: no lleva dato propio y la 2.0 pone el suyo;
+- **del-proyecto**: no es de TaskCode o la persona decidió que se queda donde
+  está; ni la migración ni la desinstalación lo tocan.
+
+### Tabla de inventario
+
+La segunda columna es el patrón que usa el contraste: rutas relativas a la
+raíz del repo (`*` sin `/`, `**` con `/`, `{a,b}` alternativas), `fm:` clave
+de primer nivel del frontmatter de `tarea.md` y `cfg:` clave de la config
+plana `.taskcode/config.yml`. «R» en el destino: hoy `Destino::Retirar`;
+pasa a `legado/.taskcode/config.yml` (fila 34) y el plan dice `legado` en vez
+de `retirar` (`migrar.rs:412`, avisos de `config/validar.rs:188` y
+`config/mod.rs:468`). La tabla `campos-tarea` de F1-9 sigue mandando en la
+forma del formato 2; aquí solo se dice a dónde va cada dato.
+
+| # | Ruta o clave | Origen | Dueño | Destino 2.0 | Tipo | Cómo se comprueba | Seguimiento |
+|---|---|---|---|---|---|---|---|
+| 1 | `tareas/*/TASK-*/tarea.md` | fichero de la tarea, versionado | TaskCode | `TASK-NNN/tarea.md` en `taskcodetwo/tareas`, formato 2 (`formato2::tarea`) | traducido | `actualizar ... formato2=N/N diferencias=0`; campo a campo, filas `fm:` | TASK-212 (`--informe`) |
+| 2 | `tarea.md#cuerpo` | texto tras el frontmatter: `## Objetivo`, `## Criterios de aceptacion`, `## Transiciones`, `## Coste`, `## Duracion`, `## Autorrevision`, `## Resultado`, `## Descartada` y cualquier otra sección | TaskCode y persona | el mismo cuerpo, byte a byte (`formato2.rs:46-51`) | traducido | hash del cuerpo antes y después, por tarea | TASK-212 |
+| 3 | `tareas/*/TASK-*/planificacion/**` | plan-final, peticiones y salidas del brainstorm | TaskCode | `TASK-NNN/planificacion/**`, byte a byte y con su modo (`historia.rs:109-138`) | traducido | `diferencias=0` (hash por fichero) | — |
+| 4 | `tareas/*/TASK-*/revision/**` | peticiones, informes, `menores-pendientes.md`, anexos | TaskCode | `TASK-NNN/revision/**`, byte a byte | traducido | `diferencias=0` | — |
+| 5 | `tareas/*/TASK-*/{evidencia,evidencias,medicion,poc,seguimiento}/**` | adjuntos de la tarea (`.md`, `.png`, `.sh`, `.py`, `.json`, `.log`, `Cargo.toml`...) | persona | la misma ruta bajo `TASK-NNN/`, byte a byte | traducido | `diferencias=0` | — |
+| 6 | `tareas/*/TASK-*/evidencia-efecto.md` | fichero suelto en la carpeta de una tarea | persona | `TASK-NNN/evidencia-efecto.md` | traducido | `diferencias=0` | — |
+| 7 | `tareas/05-archivadas/TASK-*/**` | tareas archivadas (0 en las dos muestras) | TaskCode | `TASK-NNN/` con `estado: descartada` y `motivo` del primer párrafo de `## Descartada` (`migrar.rs:57`, `:173`); sin esa sección, la migración se para | traducido | precondición del plan y `formato2=N/N` | — |
+| 8 | `tareas/*/.gitkeep` | marcadores de las carpetas de estado, 0 bytes | TaskCode | nada que guardar; la carpeta de estado pasa a `estado:` de cada tarea (`historia.rs:124`) | traducido | tamaño 0; `estado:` = carpeta en 1200/1200 de Topoplanet | — |
+| 9 | `tareas/ROADMAP.md` | generado por taskctl, con zona manual | TaskCode y persona | `ROADMAP.md` en la raíz de `taskcodetwo/tareas`, byte a byte | traducido | `roadmap=iguales` (`migrar/criterio.rs`) | — |
+| 10 | `git log -- tareas` | historia Git de cada carpeta de tarea | Git | historia de la rama de estado (split con `--follow`) | traducido | `historia=N/N follow=N/N` | — |
+| 11 | `fm:id` | frontmatter | TaskCode | `id` | traducido | igual antes y después | TASK-212 |
+| 12 | `fm:titulo` | frontmatter | persona | `titulo` | traducido | igual | TASK-212 |
+| 13 | `fm:tipo` | frontmatter | persona | `tipo` | traducido | igual | TASK-212 |
+| 14 | `fm:sprint` | frontmatter | persona | `sprint` | traducido | igual | TASK-212 |
+| 15 | `fm:etiquetas` | frontmatter | persona | `etiquetas` | traducido | igual | TASK-212 |
+| 16 | `fm:complejidad` | frontmatter | persona | `complejidad` | traducido | igual | TASK-212 |
+| 17 | `fm:modelo_sugerido` | frontmatter | TaskCode | `roles.implementacion.modelo` (`modelo.rs:702`) | traducido | mismo valor en la nueva ruta | TASK-212 |
+| 18 | `fm:estado` | frontmatter (duplica la carpeta) | TaskCode | `estado` de la carpeta (`migrar.rs:51-58`); si no casara con la carpeta, el del frontmatter va a `legado.estado` | traducido | `estado:` = carpeta: 1200/1200 en Topoplanet | TASK-212 |
+| 19 | `fm:plan_aprobado` | frontmatter | TaskCode | `plan_aprobado` | traducido | igual | TASK-212 |
+| 20 | `fm:rama` | frontmatter | TaskCode | `rama` | traducido | igual | TASK-212 |
+| 21 | `fm:asignado_a` | frontmatter | persona | `asignado_a` | traducido | igual | TASK-212 |
+| 22 | `fm:agente_revisor` | frontmatter | TaskCode | `roles.revision.agente` (`modelo.rs:708`) | traducido | mismo valor en la nueva ruta | TASK-212 |
+| 23 | `fm:skills_recomendados` | frontmatter | TaskCode | `roles.implementacion.skills` | traducido | mismo valor en la nueva ruta | TASK-212 |
+| 24 | `fm:regla_seleccion_skill` | frontmatter | TaskCode | `roles.implementacion.regla` | traducido | mismo valor en la nueva ruta | TASK-212 |
+| 25 | `fm:ultimo_commit_revisado` | frontmatter | TaskCode | hoy se retira (`migrar.rs:64`); pasa a `legado.ultimo_commit_revisado` | legado | `--informe` campo a campo; hoy `null` en 1200/1200 de Topoplanet y 250/250 de TaskCodeTwo | TASK-212 |
+| 26 | `fm:revision_codex` | frontmatter | TaskCode | hoy se retira (`migrar.rs:64`); pasa a `legado.revision_codex` | legado | `--informe`; hoy `false` en 1200/1200 y 250/250 | TASK-212 |
+| 27 | `fm:tokens_diseno` | frontmatter | TaskCode | `tokens_diseno` | traducido | igual | TASK-212 |
+| 28 | `fm:tokens_implementacion` | frontmatter | TaskCode | `tokens_implementacion` | traducido | igual | TASK-212 |
+| 29 | `fm:tokens_revision` | frontmatter | TaskCode | `tokens_revision` | traducido | igual | TASK-212 |
+| 30 | `fm:creado` | frontmatter | TaskCode | `creado` | traducido | igual | TASK-212 |
+| 31 | `fm:actualizado` | frontmatter | TaskCode | `actualizado` | traducido | igual | TASK-212 |
+| 32 | `fm:dependencias` | frontmatter | persona | `dependencias` | traducido | igual | TASK-212 |
+| 33 | `fm:<otra>` | cualquier otra clave de primer nivel (`zonas`, `hito`, las de versiones fuera de la muestra) | persona o TaskCode | hoy se conserva cruda como desconocida (`modelo.rs:723`, `:1141`); pasa a `legado` | legado | `claves_desconocidas()` vacío tras migrar; si no, `doctor` avisa | TASK-212 |
+| 34 | `.taskcode/config.yml` | config plana de la 0.16, entera, con sus comentarios `#` (20 líneas de comentario en Topoplanet, que `plana_016` salta) | persona | valores: filas `cfg:`; texto entero: `legado/.taskcode/config.yml`, byte a byte | legado | hash en legado = `git show <previo>:.taskcode/config.yml` | TASK-212 |
+| 35 | `.taskcode/config-2.yml` | config de formato 2 que el proyecto declara para `--config` (solo Topoplanet, TASK-1177b; borrada en feff595), 17 líneas de comentario | persona | valores en `.taskcode/config.yml` de formato 2; texto entero en `legado/.taskcode/config-2.yml` | traducido | hash `formato=` del plan; `git show <previo>:.taskcode/config-2.yml` | TASK-212 |
+| 36 | `.taskcode/doctor-deploy.yml` | capa del proyecto de `taskctl doctor-deploy` (0.2x); no está en las muestras | persona | sin equivalente: `legado/.taskcode/doctor-deploy.yml`; en `develop` no se toca | legado | mismo hash en legado | TASK-212, TASK-093 |
+| 37 | `cfg:comando_verificacion` | config plana | persona | `verificacion.comando` (`formato2.rs:19`) | traducido | acción `renombrar a=verificacion.comando` | — |
+| 38 | `cfg:timeout_verificacion` | config plana | persona | `verificacion.perfiles.completa.timeout` | traducido | acción `renombrar` | — |
+| 39 | `cfg:modo_flujo` | config plana | persona | `modo_flujo` (`Destino::Conservar`) | traducido | acción `conservar` | — |
+| 40 | `cfg:tope_rondas` | config plana | persona | `tope_rondas` (`Destino::Conservar`) | traducido | acción `conservar` | — |
+| 41 | `cfg:rama_base` | config plana | persona | R | legado | `--informe`: clave en legado | TASK-212 |
+| 42 | `cfg:agente_revisor_por_defecto` | config plana | persona | R | legado | `--informe` | TASK-212 |
+| 43 | `cfg:limite_wip` | config plana | persona | R | legado | `--informe` | TASK-212 |
+| 44 | `cfg:comando_sincronizacion` | config plana | persona | R | legado | `--informe` | TASK-212 |
+| 45 | `cfg:rutas_sincronizacion` | config plana | persona | R | legado | `--informe` | TASK-212 |
+| 46 | `cfg:timeout_sincronizacion` | config plana | persona | R | legado | `--informe` | TASK-212 |
+| 47 | `cfg:fases_sincronizacion` | config plana | persona | R | legado | `--informe` | TASK-212 |
+| 48 | `cfg:excluir_de_revision` | config plana | persona | R | legado | `--informe` | TASK-212 |
+| 49 | `cfg:contexto_revision` | config plana | persona | R | legado | `--informe` | TASK-212 |
+| 50 | `cfg:cierre_por_defecto` | config plana | persona | R | legado | `--informe` | TASK-212 |
+| 51 | `cfg:plataforma_remota` | config plana | persona | R | legado | `--informe` | TASK-212 |
+| 52 | `cfg:url_base_remoto` | config plana | persona | R | legado | `--informe` | TASK-212 |
+| 53 | `cfg:comando_verificacion_selectiva` | config plana | persona | R; en Topoplanet la persona lo declaró a mano como la misma orden con `--perfil rapida` (`config-2.yml`) | legado | `--informe` | TASK-212 |
+| 54 | `cfg:timeout_verificacion_selectiva` | config plana | persona | R; sin equivalente (la rápida de la 2.0 es un presupuesto que no bloquea) | legado | `--informe` | TASK-212 |
+| 55 | `cfg:comando_heldout` | config plana | persona | R | legado | `--informe` | TASK-212 |
+| 56 | `cfg:informe_cobertura` | config plana | persona | R | legado | `--informe` | TASK-212 |
+| 57 | `cfg:umbral_cobertura` | config plana | persona | R | legado | `--informe` | TASK-212 |
+| 58 | `cfg:rutas_documentacion` | config plana | persona | R | legado | `--informe` | TASK-212 |
+| 59 | `cfg:comando_verificacion_documentacion` | config plana | persona | R | legado | `--informe` | TASK-212 |
+| 60 | `cfg:rutas_verificacion_parcial` | config plana | persona | R | legado | `--informe` | TASK-212 |
+| 61 | `cfg:documento_estado` | config plana | persona | R | legado | `--informe` | TASK-212 |
+| 62 | `cfg:comando_verificacion_freno` | config plana | persona | R; en Topoplanet, a mano, `--perfil rapida` | legado | `--informe` | TASK-212 |
+| 63 | `cfg:presupuesto_freno_s` | config plana | persona | R; en Topoplanet, a mano, `verificacion.perfiles.rapida.timeout` | legado | `--informe` | TASK-212 |
+| 64 | `cfg:verificacion_por_lote` | config plana | persona | R | legado | `--informe` | TASK-212 |
+| 65 | `cfg:comando_verificacion_pesada` | config plana | persona | R; en Topoplanet, a mano, `--perfil pesada` | legado | `--informe` | TASK-212 |
+| 66 | `cfg:verificacion_pesada_en` | config plana | persona | R; sin equivalente en la 2.0 | legado | `--informe` | TASK-212 |
+| 67 | `cfg:umbral_crecimiento_suite` | config plana | persona | R | legado | `--informe` | TASK-212 |
+| 68 | `cfg:tareas_entre_podas` | config plana | persona | R | legado | `--informe` | TASK-212 |
+| 69 | `docs/BOARD.md` | generado por `taskctl finish` («No editar a mano») | TaskCode | `legado/docs/BOARD.md` antes de que la 2.0 genere el suyo; en `develop` sigue igual | legado | hash en legado = `git show <previo>:docs/BOARD.md` | TASK-212, TASK-093 |
+| 70 | `docs/INDEX.md` | generado por `taskctl finish` | TaskCode | `legado/docs/INDEX.md`; en `develop` sigue igual | legado | hash en legado | TASK-212, TASK-093 |
+| 71 | `CHANGELOG.md` | raíz del proyecto; lo actualiza `taskctl finish` | proyecto (Carlos) | se queda donde está y no se toca; el de la 2.0 vive solo en la raíz de la rama de estado (`estado/mod.rs:63-65`) | del-proyecto | mismo hash en `develop` antes y después de migrar y de desinstalar | TASK-093 |
+| 72 | `.git/taskcode/gitflow/gitflow-*.log` | local, sin versionar, distinto en cada clon | TaskCode | `legado/git-taskcode/gitflow/`, del clon donde se migra y antes de desinstalar | legado | mismo número de ficheros y mismos hashes | TASK-212 (copia), TASK-093 (se niega sin ella) |
+| 73 | `.git/taskcode/puertas.log` | local | TaskCode | `legado/git-taskcode/puertas.log` | legado | mismo hash | TASK-212, TASK-093 |
+| 74 | `.git/taskcode/freno-ultimo-verde.json` | local | TaskCode | `legado/git-taskcode/freno-ultimo-verde.json` | legado | mismo hash | TASK-212, TASK-093 |
+| 75 | `.git/taskcode/progreso.json` | local | TaskCode | `legado/git-taskcode/progreso.json` | legado | mismo hash | TASK-212, TASK-093 |
+| 76 | `.git/taskcode/progreso-contador` | local (0 bytes en Topoplanet) | TaskCode | `legado/git-taskcode/progreso-contador` | legado | mismo tamaño | TASK-212, TASK-093 |
+| 77 | `.git/taskcode/cadena.lock` | cerrojo de `taskctl cadena` (0.2x), solo mientras corre | TaskCode | ninguno: si existe hay una cadena en marcha y la migración se para (precondición) | regenerado | ausente al migrar | TASK-212 |
+| 78 | `logs/*` | `servidor.log`, `maqueta.log`, `panel.log` de Topoplanet (ignorados; «logs del arnés» en su `.gitignore`) | proyecto | se quedan | del-proyecto | `.gitignore` los atribuye a `start-all` | TASK-093 (no los borra) |
+| 79 | `.claude/**` | settings de Claude Code del proyecto | proyecto | se queda; no existe versionado en `80a9f67^1` ni en TaskCodeTwo | del-proyecto | `git ls-tree` vacío | TASK-093 |
+| 80 | `<plugin>/hooks/hooks.json` | hooks `Stop`, `SubagentStop`, `PreToolUse` del plugin 0.2x (en la caché del plugin, no en el proyecto) | TaskCode (máquina) | sin dato propio: lo que escriben ya tiene fila (`## Coste` en el cuerpo, `.git/taskcode/`); la 2.0 trae los suyos | regenerado | ningún hook de `settings.json` de usuario ni de proyecto nombra `taskctl` (comprobado) | TASK-093 |
+| 81 | `~/.claude/settings.json#statusLine` | la instala `taskctl doctor` con su flag, con copia de `settings.json` | TaskCode (máquina) | la 2.0 instala la suya (`desinstalar/maquina.rs:490-497`); la copia de seguridad se conserva | regenerado | `statusLine.command` antes y después | TASK-093 |
+| 82 | `feature/task-*` | ramas de tarea, merges `--no-ff` y tags del Git-Flow de la 0.16 | proyecto | se quedan en el repo | del-proyecto | `git for-each-ref` igual antes y después | — |
+
+Recuento: 82 filas, ninguna sin destino; 35 traducido, 40 legado, 3
+regenerado, 4 del-proyecto.
+
+### Regla por defecto: lo que no está en la tabla
+
+La muestra son Topoplanet y TaskCodeTwo; no cubre las 0.17-0.20 ni
+OpenDockTrading ni ToolsaWeb. Lo que la migración encuentre y no case con
+ninguna fila (fichero bajo `tareas/`, `.taskcode/` o `.git/taskcode/`, clave
+de frontmatter o de config) **va al legado con su ruta o clave de origen y el
+plan lo avisa** (`legado motivo=no-inventariado`); nunca se retira en
+silencio. Un fichero bajo la carpeta de una tarea viaja con ella aunque no
+tenga fila (`aplanar` mueve la carpeta entera). La desinstalación (TASK-093)
+no borra nada que no esté traducido, en legado o marcado del-proyecto. Lo
+implementa TASK-212 (lo que hoy es `Destino::Conservar` para una clave
+desconocida de la config hace fallar `config::leer`: para, pero no guarda).
+
+### Recuperación de lo que ya descartó la migración de Topoplanet (TASK-069a)
+
+Base: **`80a9f67^1` = `267673e`**, primer padre del merge del PR #1
+(`git -C <topoplanet> log --first-parent --oneline -3 80a9f67` da `80a9f67`,
+`267673e`, `231e0c2`; ejecutado el 2026-12-17). `80a9f67^2` (`321692d`) es la
+rama `actualizar/formato-2`, ya sin `tareas/`: no sirve. Prohibido
+re-ejecutar `tc2 actualizar`: con `formato: 2` el plan sale vacío.
+
+1. Antes de escribir, guardar la ref de `taskcodetwo/tareas`
+   (`git rev-parse origin/taskcodetwo/tareas`, hoy `19050dc`); ensayo en un
+   clon bajo `%LOCALAPPDATA%\pruebas-claude\topoplanet\task-212` y después el
+   real (decisión de Carlos).
+2. **Tarea a tarea, por `id`**: para cada `TASK-NNN` de
+   `git ls-tree -r --name-only 80a9f67^1 -- tareas` que siga en
+   `taskcodetwo/tareas`, leer su frontmatter en `80a9f67^1` y, de las claves
+   de tipo legado (filas 25, 26 y 33), **añadir bajo `legado:` solo las que
+   falten**, con su valor tal cual. No se reemplaza el fichero ni se toca otra
+   clave ni el cuerpo: el trabajo posterior a la 069a (H9) se queda. Una
+   tarea creada después de la migración no se toca; una que estaba en
+   `80a9f67^1` y ya no está se lista, no se recrea.
+3. **Ficheros**: `git show 80a9f67^1:<ruta>` a `legado/<ruta>` para
+   `.taskcode/config.yml`, `.taskcode/config-2.yml`, `docs/BOARD.md` y
+   `docs/INDEX.md` (filas 34, 35, 69 y 70).
+4. **`.git/taskcode/` no está en ningún commit**: `git show` no lo devuelve.
+   El del clon de Carlos sigue en disco (12 ficheros, lista abajo) y se copia
+   a `legado/git-taskcode/` antes de cualquier desinstalación; el de otros
+   clones se pierde salvo que se migre también desde ellos. Es el punto sin
+   retorno: borrar, limpiar o reclonar antes de copiarlo lo pierde.
+5. Un commit en `taskcodetwo/tareas`, sin `--force`.
+
+Ensayo de solo lectura del paso 2 (2026-12-17, sin escribir en Topoplanet;
+`git status` siguió limpio), con `git grep -E '^(revision_codex|ultimo_commit_revisado):' 80a9f67^1 -- 'tareas/*/tarea.md'`
+contra `git ls-tree --name-only origin/taskcodetwo/tareas` y
+`git grep -E '^(revision_codex|ultimo_commit_revisado|legado):' origin/taskcodetwo/tareas -- '*/tarea.md'`:
+
+```text
+recuperar pre=80a9f67^1 tareas-en-pre=1200 tareas-a-completar=1200 claves-a-anadir=2400 solo-en-pre=0 vivas-en-estado=1200
+  revision_codex: false x1200
+  ultimo_commit_revisado: null x1200
+ensayo TASK-001 lineas-anadidas=3 lineas-quitadas-o-cambiadas=0
+```
+
+Mutación: con `80a9f67^2` sale `tareas-en-pre=0 ... claves-a-anadir=0`: la
+base equivocada no recupera nada y se ve. En Topoplanet la migración perdió
+claves con su valor por defecto en las 1200 tareas, no información distinta
+por tarea; se recuperan igual, por fidelidad.
+
+### Contraste (criterio 2)
+
+Comandos, en PowerShell, con `$T` el clon de Topoplanet, `$R` el de
+TaskCodeTwo y `$Adr` este fichero. Lee los patrones de la tabla y comprueba
+que todo fichero y toda clave encontrados casan con alguna fila:
+
+```powershell
+$pre = '80a9f67^1'
+$lin = Get-Content $Adr -Encoding UTF8
+$i0 = [array]::IndexOf($lin, '### Tabla de inventario')
+$pat = @()
+for ($i = $i0 + 1; $i -lt $lin.Count -and $lin[$i] -notmatch '^#{2,3} '; $i++) {
+  $c = $lin[$i] -split '\|'
+  if ($c.Count -gt 3 -and $c[2] -match '`([^`]+)`') {
+    $g = [regex]::Escape($Matches[1]) -replace '\\\*\\\*', '.*' -replace '\\\*', '[^/]*'
+    $g = $g -replace '\\\{', '(' -replace '}', ')' -replace ',', '|'
+    $pat += "^$g$"
+  }
+}
+$f = @()
+$f += git -C $T ls-tree -r --name-only $pre -- tareas .taskcode docs/BOARD.md docs/INDEX.md CHANGELOG.md .claude
+$f += git -C $R ls-files tareas .taskcode docs/BOARD.md docs/INDEX.md CHANGELOG.md .claude
+foreach ($raiz in $T, $R) {
+  $f += Get-ChildItem -Recurse -File "$raiz\.git\taskcode" | ForEach-Object { '.git/taskcode/' + $_.FullName.Substring("$raiz\.git\taskcode\".Length).Replace('\', '/') }
+  $f += Get-ChildItem -File "$raiz\logs" -ErrorAction SilentlyContinue | ForEach-Object { 'logs/' + $_.Name }
+}
+$k = @()
+foreach ($rv in @($T, $pre), @($R, 'HEAD')) {
+  $n = @{}
+  $k += git -C $rv[0] grep -n -o -E '^(---|[a-z_]+:)' $rv[1] -- 'tareas/*/tarea.md' | ForEach-Object {
+    $p = $_ -split ':'
+    if ($p[3] -eq '---') { $n[$p[1]]++ } elseif ($n[$p[1]] -eq 1) { 'fm:' + $p[3] }
+  }
+}
+$c16 = @()
+$c16 += git -C $T show "${pre}:.taskcode/config.yml"
+$c16 += git -C $R show HEAD:.taskcode/config.yml
+$k += $c16 | Where-Object { $_ -match '^\s*([a-z_]+)\s*:' -and $_ -notmatch '^\s*#' } | ForEach-Object { 'cfg:' + $Matches[1] }
+$src = Get-Content "$R\crates\tc2\src\tarea\modelo.rs", "$R\crates\tc2\src\config\claves.rs" -Raw
+foreach ($b in 'CLAVES_V1', 'CLAVES_016') {
+  $pref = if ($b -eq 'CLAVES_V1') { 'fm:' } else { 'cfg:' }
+  $cuerpo = [regex]::Match($src, "const ${b}: \[&str; \d+\] = \[([^\]]*)\]").Groups[1].Value
+  $k += [regex]::Matches($cuerpo, '"([a-z_0-9]+)"') | ForEach-Object { $pref + $_.Groups[1].Value }
+}
+$todo = @($f) + @($k) | Sort-Object -Unique
+$sin = $todo | Where-Object { $x = $_; -not ($pat | Where-Object { $x -match $_ }) }
+"filas=$($pat.Count) ficheros=$(@($f).Count) claves=$(@($k).Count) unicos=$($todo.Count) sin-fila=$(@($sin).Count)"
+$sin | ForEach-Object { "SIN FILA: $_" }
+```
+
+Salida del 2026-12-17 (TaskCodeTwo en `e6b4b076`, Topoplanet en `80a9f67^1`):
+
+```text
+filas=82 ficheros=3992 claves=31964 unicos=3851 sin-fila=0
+```
+
+Las 31964 claves son 1200 × 22 de Topoplanet, 250 × 22 de TaskCodeTwo, 8 + 4
+de las dos configs y las 22 + 30 de `CLAVES_V1` y `CLAVES_016`. La primera
+versión del contraste leía claves de todo `tarea.md` y sacó tres falsas
+(`bloqueante:`, `espera:`, `tablero:`, líneas del cuerpo de TASK-059, 169 y
+152); por eso solo cuenta las que van entre los dos primeros `---`.
+
+Mutación (copia de este fichero sin una fila, fuera del repo): sin la fila 76
+sale `sin-fila=1` y `SIN FILA: .git/taskcode/progreso-contador`; sin la 26,
+`SIN FILA: fm:revision_codex`; sin la 41, `SIN FILA: cfg:rama_base`. Además,
+toda fila tiene destino y uno de los cuatro tipos (recorrer las columnas 5 y 6
+de la tabla: 0 filas sin ellos).
+
+### Lo encontrado
+
+Ejecutado el 2026-12-17, solo lectura.
+
+- **Topoplanet `80a9f67^1`** (`git ls-tree -r --name-only 80a9f67^1 -- tareas .taskcode docs/BOARD.md docs/INDEX.md CHANGELOG.md .claude`):
+  1791 ficheros. 1200 `tarea.md` (1131 en `00-planificadas`, 69 en
+  `04-terminadas`; ninguna en diseño, en curso, en revisión ni archivada);
+  de las terminadas, 69 `planificacion/plan-final.md`, 178 ficheros de
+  `planificacion/brainstorm/`, 331 de `revision/` (peticiones e informes
+  de `code-quality`, `rust-wasm`, `angular-vue` y genéricos, 15
+  `menores-pendientes.md`) y 2 `evidencias/*.png`; 5 `.gitkeep`;
+  `tareas/ROADMAP.md`; `.taskcode/config.yml` (8 claves, 20 líneas de
+  comentario) y `.taskcode/config-2.yml`; `docs/BOARD.md`, `docs/INDEX.md`,
+  `CHANGELOG.md`. Sin `.claude/` ni `05-archivadas`.
+- **Frontmatter de Topoplanet** (`git grep -h -o -E '^[a-z_]+:' 80a9f67^1 -- 'tareas/*/tarea.md'`):
+  las 22 claves de `CLAVES_V1`, cada una 1200 veces; ninguna otra ni
+  anidada.
+- **Config de Topoplanet**: `comando_verificacion`,
+  `comando_verificacion_selectiva`, `comando_verificacion_freno`,
+  `comando_verificacion_pesada`, `verificacion_pesada_en`,
+  `timeout_verificacion`, `timeout_verificacion_selectiva`,
+  `presupuesto_freno_s`. Sin secretos.
+- **`.git/taskcode/` de Topoplanet** (`Get-ChildItem -Recurse -File <topoplanet>\.git\taskcode`):
+  12 ficheros: `freno-ultimo-verde.json`, `progreso-contador` (0 bytes),
+  `progreso.json`, `puertas.log` y 8 `gitflow/gitflow-AAAA-MM-DD.log` (del
+  2026-11-26 al 2026-12-16).
+- **Fuera de git en Topoplanet**: `logs/` (`maqueta.log`, `panel.log`,
+  `servidor.log`) y `.estado/*.pid` del arnés del proyecto; sin
+  `.claude/settings.json` de proyecto ni hooks en `.git/hooks`.
+- **TaskCodeTwo** (`git ls-files tareas .taskcode docs/BOARD.md docs/INDEX.md CHANGELOG.md .claude`):
+  2149 ficheros; 250 `tarea.md` (22 planificadas, 1 en diseño, 1 en curso,
+  226 terminadas) con las mismas 22 claves; adjuntos en `evidencia/`,
+  `evidencias/`, `medicion/`, `poc/`, `seguimiento/` y un
+  `evidencia-efecto.md` suelto; `.taskcode/config.yml` (`modo_flujo`,
+  `comando_verificacion`, `timeout_verificacion`, `rutas_documentacion`; 9
+  líneas de comentario); `.git/taskcode/` con 37 ficheros (los cuatro de
+  arriba y 33 `gitflow-*.log`).
+- **taskctl 0.22.0** (el plugin instalado): `CLAVES_CONFIG` son las 30 de
+  `CLAVES_016` más `modo_flujo` y `tope_rondas`; `TASK_FIELD_ORDER`, las 22 de
+  `CLAVES_V1`; escribe en `.git/taskcode/` además `cadena.lock`; lee
+  `.taskcode/doctor-deploy.yml`; sus hooks viven en el plugin; la status line
+  la pone `taskctl doctor` en `~/.claude/settings.json` (hoy esta máquina
+  tiene otra, `echo TASK-110 ...`, de una prueba).
+- **No verificado**: que la desinstalación de la 0.16 borre `.git/taskcode/`.
+  Ni `tc2 desinstalar --proyecto` (`desinstalar/proyecto.rs`: lo de la 0.16
+  se lista y se conserva) ni `taskctl` 0.22 tienen una orden que lo borre; el
+  riesgo real es reclonar o limpiar el clon. Tampoco se ha ejecutado `tc2`
+  sobre una tarea con `legado:`: su lectura sale del código (fila de tipos).
+
````

## Excluido del diff (8 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-211/tarea.md                                                                        | 45 ---------------------------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-211/planificacion/brainstorm/peticion-brainstorm-arquitectura-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-211/planificacion/brainstorm/peticion-brainstorm-riesgos-1.md      |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-211/planificacion/brainstorm/peticion-unificador-1.md              |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-211/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md   |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-211/planificacion/brainstorm/salida-brainstorm-riesgos-1.md        |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-211/planificacion/plan-final.md                                    |  0
 tareas/02-en-curso/TASK-211/tarea.md                                                                         | 65 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 8 files changed, 65 insertions(+), 45 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

