# Peticion de revision — TASK-212b (ronda 1)

- Tarea: TASK-212b — plan e historia (120 min) (parte b de TASK-212)
- Rama revisada: feature/task-212-actualizar-conserva-todo-y-demuestra-que
- Rama base: develop
- Commit revisado (HEAD): 16133af5d0e057b51aee7dee7b3a81f74d4ed768
- Fecha: 2026-12-18
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-212b (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-212b/tarea.md
- tareas/03-en-revision/TASK-212b/planificacion/
- docs/adr/F1-12-actualizacion-entre-versiones.md

## Commits a revisar (git log develop..HEAD)

````
16133af5 docs(TASK-212b): resultado y autorrevision
ee013c87 test(TASK-212b): bytes del legado por su objeto, sin lanzar git a mano
da54294c docs(TASK-212b): adenda de F1-12 con el legado de ficheros
b139f562 feat(TASK-212b): el plan lista el legado por fichero y el commit 3 lo lleva
159f93e2 feat(TASK-212b): catalogo de ficheros al legado y deteccion de tokens
e16ce91e chore(TASK-212b): tarea en curso
bcf7c875 merge(TASK-212b): develop en feature/task-212-actualizar-conserva-todo-y-demuestra-que para seguir con la parte
````

## Diff de tu dominio (1 fichero(s) de 9; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/docs/adr/F1-12-actualizacion-entre-versiones.md b/docs/adr/F1-12-actualizacion-entre-versiones.md
index 2f7ec3a2..1c43e93d 100644
--- a/docs/adr/F1-12-actualizacion-entre-versiones.md
+++ b/docs/adr/F1-12-actualizacion-entre-versiones.md
@@ -1050,6 +1050,33 @@ no borra nada que no esté traducido, en legado o marcado del-proyecto. Lo
 implementa TASK-212 (lo que hoy es `Destino::Conservar` para una clave
 desconocida de la config hace fallar `config::leer`: para, pero no guarda).
 
+### Legado de ficheros en `tc2 actualizar` (TASK-212b)
+
+Decisiones de Carlos del 2026-12-17, que amplían esta adenda:
+
+- **Una acción por fichero**: el plan dice `clase=legado decision=legado
+  a=<destino>` por cada fichero que va al legado (`legado::al_legado`): lo
+  versionado con `blob=<objeto de la base>`, que se copia sin leerlo; lo de
+  `.git/taskcode/` con `hash=<sha256> bytes=<n>` de los bytes leídos una vez
+  desde la carpeta común (`git rev-parse --git-common-dir`), que son los que
+  se copian. Sin `.git/taskcode/`, una línea `decision=ausente`.
+- **`.git/taskcode/**` entra en el hash del plan**: si cambia entre
+  `--simular` y `--plan` (o la reanudación), `rechazada motivo=plan-distinto`
+  y se vuelve a simular (fallo cerrado).
+- **Fila 35**: `.taskcode/config-2.yml` sigue `traducido` y además se copia
+  entera a `legado/.taskcode/config-2.yml` (`TAMBIEN_EN_LEGADO`).
+- **Bloquean antes de escribir nada** (precondición con la ruta y el
+  motivo): un fichero que va al legado con un patrón de token (`ghp_` o
+  `glpat-` seguidos de 20 caracteres o más, o una URL `http(s)://` con
+  usuario; `motivo=token`, sin mostrar el valor, porque el push de la rama de
+  estado no tiene vuelta atrás) y un destino que la rama de estado no
+  admite (`motivo=ruta-invalida`: `,`, `:`, nombres reservados, nombre que
+  no es UTF-8...).
+- `legado/**` va en el commit de formato 2 de `taskcodetwo/tareas`, junto a
+  los `tarea.md`; si `tareas/legado/` ya existía, `rechazada
+  motivo=destino-repetido`. Lo que va al legado no sale como «sin
+  clasificar» en el bloque de adopción.
+
 ### Recuperación de lo que ya descartó la migración de Topoplanet (TASK-069a)
 
 Base: **`80a9f67^1` = `267673e`**, primer padre del merge del PR #1
````

## Excluido del diff (10 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-212b/tarea.md                                                                        | 46 ----------------------------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-212b/planificacion/brainstorm/peticion-brainstorm-arquitectura-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-212b/planificacion/brainstorm/peticion-brainstorm-riesgos-1.md      |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-212b/planificacion/brainstorm/peticion-brainstorm-testing-1.md      |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-212b/planificacion/brainstorm/peticion-unificador-1.md              |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-212b/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md   |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-212b/planificacion/brainstorm/salida-brainstorm-riesgos-1.md        |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-212b/planificacion/brainstorm/salida-brainstorm-testing-1.md        |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-212b/planificacion/plan-final.md                                    |  0
 tareas/02-en-curso/TASK-212b/tarea.md                                                                         | 66 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 10 files changed, 66 insertions(+), 46 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `valor` (crates/tc2/src/migrar.rs:104) ~ `Valor` (crates/tc2/src/contrato.rs:81), `valor` (crates/tc2/src/contrato.rs:145), `valor` (crates/tc2/src/doctor/mod.rs:107) y 2 mas
- `Local` (crates/tc2/src/migrar.rs:449) ~ `Local` (crates/tc2/src/estado/lectura.rs:239), `local` (crates/tc2/src/hallazgos/mod.rs:2068)
- `anadir` (crates/tc2/src/migrar.rs:505) ~ `anadir` (crates/tc2/src/carril.rs:296), `anadir` (crates/tc2/src/git/rama.rs:390), `anadir` (crates/tc2/src/init/aplicar.rs:91) y 1 mas
- `de_legado` (crates/tc2/src/migrar/historia.rs:110) ~ `Delegado` (crates/tc2/src/auto/fase.rs:13)
- `es_de_fichero` (crates/tc2/src/migrar/legado.rs:203) ~ `desde_fichero` (crates/tc2/src/plataforma/app_github.rs:140)
- `globs` (crates/tc2/src/migrar/legado.rs:210) ~ `globs` (crates/tc2/src/seleccion/mod.rs:133)
- `tokens` (crates/tc2/src/migrar/legado.rs:538) ~ `token` (crates/tc2/src/plataforma/app_github.rs:282), `token` (crates/tc2/src/plataforma/conexion.rs:77), `token` (crates/tc2/src/plataforma/credenciales.rs:125) y 4 mas

### Posible duplicacion dentro de la tarea

Definiciones nuevas parecidas entre si: la misma tarea puede estar escribiendo dos veces lo mismo.

- `AlLegado` (crates/tc2/src/migrar/legado.rs:238) ~ `al_legado` (crates/tc2/src/migrar/legado.rs:249)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `valor` (crates/tc2/src/migrar.rs:104) ~ `valor` (crates/tc2/src/doctor/mod.rs:107): 100 %

