# Peticion de revision — TASK-212a (ronda 1)

- Tarea: TASK-212a — catálogo y modelo (120 min) (parte a de TASK-212)
- Rama revisada: feature/task-212-actualizar-conserva-todo-y-demuestra-que
- Rama base: develop
- Commit revisado (HEAD): cb5b7fdf6e664d5bf375b09f8b26ffdf9b8cb93b
- Fecha: 2026-12-17
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-212a (criterios de aceptacion y plan)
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
informe de esta ronda (informe-revision-1-code-quality-reviewer.md), sin borrar la
peticion.

## Contexto permitido

Lee solo esto: el enunciado y el plan de la tarea, y los ficheros de tu parte del diff.
Si necesitas algo mas, leelo y anotalo con su motivo en `## Lecturas fuera del
contexto permitido` de tu informe.

- tareas/03-en-revision/TASK-212a/tarea.md
- tareas/03-en-revision/TASK-212a/planificacion/
- docs/adr/F1-12-actualizacion-entre-versiones.md

## Commits a revisar (git log develop..HEAD)

````
cb5b7fdf docs(TASK-212a): resultado y autorrevision
26711b8b feat(TASK-212a): catalogo unico migrar/legado.rs, Destino::Legado y legado en la tarea
26737940 docs(TASK-212a): filas 83-85 de la adenda TASK-211 y recuento
43d00870 chore(TASK-212a): tarea en curso
````

## Diff de tu dominio (1 fichero(s) de 9; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/docs/adr/F1-12-actualizacion-entre-versiones.md b/docs/adr/F1-12-actualizacion-entre-versiones.md
index 49268ba0..6c4eaa30 100644
--- a/docs/adr/F1-12-actualizacion-entre-versiones.md
+++ b/docs/adr/F1-12-actualizacion-entre-versiones.md
@@ -937,7 +937,9 @@ de primer nivel del frontmatter de `tarea.md` y `cfg:` clave de la config
 plana `.taskcode/config.yml`. «R» en el destino: hoy `Destino::Retirar`;
 pasa a `legado/.taskcode/config.yml` (fila 34) y el plan dice `legado` en vez
 de `retirar` (`migrar.rs:412`, avisos de `config/validar.rs:188` y
-`config/mod.rs:468`). La tabla `campos-tarea` de F1-9 sigue mandando en la
+`config/mod.rs:468`). Hecho en TASK-212a: `Destino::Legado` de
+`migrar/legado.rs`; la copia del fichero en la rama de estado es de
+TASK-212b. La tabla `campos-tarea` de F1-9 sigue mandando en la
 forma del formato 2; aquí solo se dice a dónde va cada dato.
 
 | # | Ruta o clave | Origen | Dueño | Destino 2.0 | Tipo | Cómo se comprueba | Seguimiento |
@@ -1024,9 +1026,16 @@ forma del formato 2; aquí solo se dice a dónde va cada dato.
 | 80 | `<plugin>/hooks/hooks.json` | hooks `Stop`, `SubagentStop`, `PreToolUse` del plugin 0.2x (en la caché del plugin, no en el proyecto) | TaskCode (máquina) | sin dato propio: lo que escriben ya tiene fila (`## Coste` en el cuerpo, `.git/taskcode/`); la 2.0 trae los suyos | regenerado | ningún hook de `settings.json` de usuario ni de proyecto nombra `taskctl` (comprobado) | TASK-093 |
 | 81 | `~/.claude/settings.json#statusLine` | la instala `taskctl doctor` con su flag, con copia de `settings.json` | TaskCode (máquina) | no se toca; la 2.0 propone la suya en `.claude/settings.local.json` del proyecto para pegarla a mano (`init/inventario.rs:428`, `motivo=pegar-a-mano`) y su desinstalacion solo quita la propia (`desinstalar/maquina.rs:490-497`) | regenerado | `statusLine.command` antes y después | TASK-093 |
 | 82 | `feature/task-*` | ramas de tarea, merges `--no-ff` y tags del Git-Flow de la 0.16 | proyecto | se quedan en el repo | del-proyecto | `git for-each-ref` igual antes y después | — |
-
-Recuento: 82 filas, ninguna sin destino; 35 traducido, 40 legado, 3
-regenerado, 4 del-proyecto.
+| 83 | `docs/METRICAS.md` | lo escribe el plugin 0.2x (`metricas.ts:127` de la 0.23); no está en las muestras | TaskCode | `legado/docs/METRICAS.md`; en `develop` sigue igual | legado | hash en legado | TASK-212b, TASK-093 |
+| 84 | `docs/registro-puertas.md` | lo escribe el plugin 0.2x (`finish-verificacion.ts:116` de la 0.23); no está en las muestras | TaskCode | `legado/docs/registro-puertas.md`; en `develop` sigue igual | legado | hash en legado | TASK-212b, TASK-093 |
+| 85 | `docs/doctor-deploy/**` | lo escribe `taskctl doctor-deploy` (0.2x; `doctor-deploy.ts:13`, `:228` de la 0.23); no está en las muestras | TaskCode | `legado/docs/doctor-deploy/**`; en `develop` sigue igual | legado | hash en legado, por fichero | TASK-212b, TASK-093 |
+
+Recuento: 85 filas, ninguna sin destino; 35 traducido, 43 legado, 3
+regenerado, 4 del-proyecto. Las filas 83-85 (MEN-2 de la revisión de
+TASK-211) las añadió TASK-212a por decisión de Carlos del 2026-12-17. La
+tabla es la de `crates/tc2/src/migrar/legado.rs`, el catálogo único de
+destinos: su test `es_la_tabla_del_adr` compara número, patrón y tipo de
+cada fila con esta tabla.
 
 ### Regla por defecto: lo que no está en la tabla
````

## Excluido del diff (10 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-212a/tarea.md                                                                        | 52 ----------------------------------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-212a/planificacion/brainstorm/peticion-brainstorm-arquitectura-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-212a/planificacion/brainstorm/peticion-brainstorm-riesgos-1.md      |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-212a/planificacion/brainstorm/peticion-brainstorm-testing-1.md      |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-212a/planificacion/brainstorm/peticion-unificador-1.md              |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-212a/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md   |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-212a/planificacion/brainstorm/salida-brainstorm-riesgos-1.md        |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-212a/planificacion/brainstorm/salida-brainstorm-testing-1.md        |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-212a/planificacion/plan-final.md                                    |  0
 tareas/02-en-curso/TASK-212a/tarea.md                                                                         | 72 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 10 files changed, 72 insertions(+), 52 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `Tipo` (crates/tc2/src/migrar/legado.rs:16) ~ `Tipo` (crates/tc2/src/inventario.rs:56)
- `nombre` (crates/tc2/src/migrar/legado.rs:29) ~ `nombre` (crates/tc2/src/alta.rs:402), `nombre` (crates/tc2/src/auto/fase.rs:27), `nombre` (crates/tc2/src/carril.rs:39) y 60 mas
- `Fila` (crates/tc2/src/migrar/legado.rs:41) ~ `fila` (crates/tc2/src/auto/fase.rs:255), `fila` (crates/tc2/src/ciclo/operacion.rs:689), `Fila` (crates/tc2/src/doctor/capacidades.rs:49) y 11 mas
- `fila` (crates/tc2/src/migrar/legado.rs:181) ~ `fila` (crates/tc2/src/auto/fase.rs:255), `fila` (crates/tc2/src/ciclo/operacion.rs:689), `Fila` (crates/tc2/src/doctor/capacidades.rs:49) y 11 mas
- `Destino` (crates/tc2/src/migrar/legado.rs:199) ~ `destino` (crates/tc2/src/ciclo/liberar.rs:292), `Destino` (crates/tc2/src/estado/pendientes.rs:35), `Destino` (crates/tc2/src/migrar/formato2.rs:28) y 4 mas
- `destino` (crates/tc2/src/migrar/legado.rs:211) ~ `destino` (crates/tc2/src/ciclo/liberar.rs:292), `Destino` (crates/tc2/src/estado/pendientes.rs:35), `Destino` (crates/tc2/src/migrar/formato2.rs:28) y 4 mas

### Posible duplicacion dentro de la tarea

Definiciones nuevas parecidas entre si: la misma tarea puede estar escribiendo dos veces lo mismo.

- `Fila` (crates/tc2/src/migrar/legado.rs:41) ~ `fila` (crates/tc2/src/migrar/legado.rs:181)
- `Destino` (crates/tc2/src/migrar/legado.rs:199) ~ `destino` (crates/tc2/src/migrar/legado.rs:211)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `nombre` (crates/tc2/src/migrar/legado.rs:29) ~ `nombre` (crates/tc2/src/auto/fase.rs:27): 100 %
- `nombre` (crates/tc2/src/migrar/legado.rs:29) ~ `nombre` (crates/tc2/src/carril.rs:39): 100 %
- `nombre` (crates/tc2/src/migrar/legado.rs:29) ~ `nombre` (crates/tc2/src/config/mod.rs:391): 100 %
- `nombre` (crates/tc2/src/migrar/legado.rs:29) ~ `texto` (crates/tc2/src/desinstalar/mod.rs:115): 100 %
- `nombre` (crates/tc2/src/migrar/legado.rs:29) ~ `texto` (crates/tc2/src/doctor/capacidades.rs:144): 100 %
- `nombre` (crates/tc2/src/migrar/legado.rs:29) ~ `motivo` (crates/tc2/src/estimacion/real.rs:112): 100 %
- `nombre` (crates/tc2/src/migrar/legado.rs:29) ~ `motivo` (crates/tc2/src/git/remoto.rs:64): 100 %
- `nombre` (crates/tc2/src/migrar/legado.rs:29) ~ `texto` (crates/tc2/src/hallazgos/mod.rs:215): 100 %
- `nombre` (crates/tc2/src/migrar/legado.rs:29) ~ `texto` (crates/tc2/src/hallazgos/mod.rs:273): 100 %
- `nombre` (crates/tc2/src/migrar/legado.rs:29) ~ `texto` (crates/tc2/src/hallazgos/mod.rs:1408): 100 %
- ... y 7 mas

