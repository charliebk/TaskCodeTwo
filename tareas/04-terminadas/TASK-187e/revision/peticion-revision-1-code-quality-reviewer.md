# Peticion de revision — TASK-187e (ronda 1)

- Tarea: TASK-187e — reanudacion (55 min; criterio 5 y la mitad "migra" del 9) (parte e de TASK-187)
- Rama revisada: feature/task-187-transaccion-vuelta-atras-y-reanudacion-d
- Rama base: develop
- Commit revisado (HEAD): 3b7a54b2d67b467a8db323afec2a3c0b4891913e
- Fecha: 2026-12-12
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-187e (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-187e/tarea.md
- tareas/03-en-revision/TASK-187e/planificacion/
- docs/adr/F1-12-actualizacion-entre-versiones.md

## Commits a revisar (git log develop..HEAD)

````
3b7a54b2 chore(TASK-187e): autorrevision
04518ac9 test(TASK-187e): el hash al reanudar es el del marcador
1f940e68 test(TASK-187e): reanudar con HEAD en formato-2 y texto de no-reanudable
6f42f801 feat(TASK-187e): reanudacion de tc2 actualizar --plan
e5383e5d chore(TASK-187e): tarea en curso
1eb21c80 merge(TASK-187e): develop en feature/task-187-transaccion-vuelta-atras-y-reanudacion-d para seguir con la parte
````

## Diff de tu dominio (1 fichero(s) de 8; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/docs/adr/F1-12-actualizacion-entre-versiones.md b/docs/adr/F1-12-actualizacion-entre-versiones.md
index c95af2a7..f14cbf94 100644
--- a/docs/adr/F1-12-actualizacion-entre-versiones.md
+++ b/docs/adr/F1-12-actualizacion-entre-versiones.md
@@ -438,7 +438,7 @@ algo: sin `tareas-json` la migración se niega (código y ficheros cambiados:
      `fijar` va a poner: si `adelantar` falla con `actualizar/formato-2` ya
      creada, la vuelta atrás tiene el SHA para borrarla por CAS. El cerrojo
      del clon se toma antes de leer el marcador, y el marcador se lee antes
-     de validar `--plan` (`cerrojo`, `migracion-a-medias`,
+     de validar `--plan` (`cerrojo`, `migracion-a-medias` hasta TASK-187e,
      `marcador-invalido`); sin `--config` sale `config-a-declarar`. La caché
      de `git subtree` se borra tras `construir`, salga bien o mal. Una vuelta
      atrás por un fallo sale con el informe y el código del fallo y
@@ -457,6 +457,23 @@ algo: sin `tareas-json` la migración se niega (código y ficheros cambiados:
      marcador. El ensayo sigue: hasta que existan el criterio (punto 5) y la
      reanudación, un plan válido hace también el switch y el montaje, lo
      deshace todo y sale `rechazada motivo=sin-aplicar`.
+   - *Nota de TASK-187e (2026-12-12, decisiones de Carlos en TASK-187e):*
+     el marcador se clasifica con el cerrojo tomado y antes de planificar.
+     Uno con `completa: true` es de una migración terminada: sale
+     `sin-cambios motivo=terminada` y nunca se deshace (lo pondrá quien deje
+     la migración puesta, TASK-064c; un marcador sin el campo es `false`).
+     Uno con los dos SHA, las ramas propias ausentes o en ellos y una
+     historia que cuadra es reanudable: la historia se relee del repo sin
+     `git subtree` (el aplanado lleva el trailer `Migrado-desde: <base>`, el
+     split es su padre y su árbol es el de `<base>:tareas`: se compara la
+     raíz, no la punta), el plan se recalcula sobre el SHA del marcador y no
+     sobre HEAD (sin las precondiciones del árbol de trabajo), el hash tiene
+     que ser el del marcador, y se sigue desde `fijar` (que no rehace lo que
+     ya está en su SHA; sin switch si HEAD ya está en `actualizar/formato-2`)
+     con `reanudada=si`. Cualquier otro se deshace al entrar y la orden para:
+     `rechazada motivo=no-reanudable vuelta-atras=hecha`. El ensayo sigue
+     también al reanudar. Una base con un submódulo sin inicializar migra
+     de punta a punta y `actualizar/formato-2` conserva el gitlink.
    - Todo en local: marcador `.git/taskcodetwo/actualizar/previo.json` con la
      rama y el SHA previos; ref de la rama de estado; rama
      `actualizar/formato-2` con un commit que quita `tareas/`, la ignora y
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-187e/planificacion/brainstorm/peticion-plan-1.md | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-187e/planificacion/plan-final.md                 | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-187e/tarea.md                                    | 9 ++++++++-
 3 files changed, 8 insertions(+), 1 deletion(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `Previo` (crates/tc2/src/migrar/aplicar.rs:115) ~ `previa` (crates/tc2/src/hallazgos/ronda.rs:402), `Previo` (crates/tc2/src/init/inventario.rs:244)
- `clasificar` (crates/tc2/src/migrar/aplicar.rs:130) ~ `planificar` (crates/tc2/src/lote/planificar.rs:98), `planificar` (crates/tc2/src/migrar.rs:491), `Planificar` (crates/tc2/src/plan/operacion.rs:109) y 1 mas
- `reanudar` (crates/tc2/src/migrar/aplicar.rs:158) ~ `reanudar` (crates/tc2/src/git/rama.rs:446)
- `montar` (crates/tc2/src/migrar/aplicar.rs:322) ~ `contar` (crates/tc2/src/doctor/capacidades.rs:388), `montar` (crates/tc2/src/estado/montaje.rs:150), `contar` (crates/tc2/src/estado/pendientes.rs:71)
- `trailer` (crates/tc2/src/migrar/historia.rs:259) ~ `trailers` (crates/tc2/tests/lote.rs:367)
- `raiz` (crates/tc2/src/migrar/historia.rs:270) ~ `raiz` (crates/tc2/src/doctor/recursos.rs:62), `raiz` (crates/tc2/src/estimacion/historico.rs:490)

