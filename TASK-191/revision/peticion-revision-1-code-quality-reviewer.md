# Peticion de revision — TASK-191 (ronda 1)

- Tarea: TASK-191 — plataforma.api solo hacia el host de origin o una lista local (F9-6 N2)
- Rama revisada: fix/task-191-plataforma-api-solo-hacia-el-host-de-ori
- Rama base: develop
- Commit revisado (HEAD): d794be4415bcef3540e12a21dce220528b258058
- Fecha: 2026-12-13
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-191 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-191/tarea.md
- tareas/03-en-revision/TASK-191/planificacion/
- crates/tc2/tests/fixtures/inyeccion/casos.json
- docs/adr/F1-13-adaptador-de-plataforma.md
- docs/adr/F1-8-seguridad-modelo-de-amenazas.md

## Commits a revisar (git log develop..HEAD)

````
d794be44 chore(TASK-191): autorrevision
1cd761e1 fix(TASK-191): plataforma.api solo hacia el host de origin o TC2_API_HOSTS (N2)
d717ad34 chore(TASK-191): tarea en curso
````

## Diff de tu dominio (3 fichero(s) de 14; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/docs/adr/F1-13-adaptador-de-plataforma.md b/docs/adr/F1-13-adaptador-de-plataforma.md
index 916cd3b7..ebc9d436 100644
--- a/docs/adr/F1-13-adaptador-de-plataforma.md
+++ b/docs/adr/F1-13-adaptador-de-plataforma.md
@@ -654,3 +654,16 @@ del 2026-12-08 en el plan de TASK-061.
   aviso de frescura en stderr, sin hablar con la plataforma: no pisa con un
   tablero viejo el que otra persona ya publicó (ronda 1 de la revisión,
   decisión de la persona). No escribe en la rama de estado ni en `tareas/`.
+
+## Adenda (TASK-191) — la API de un host propio, en el host de origin
+
+La decisión 7 se completa tras el hallazgo N2 de la auditoría externa
+(`docs/auditoria/AUDITORIA-EXTERNA-2026-12-13.md`): con `origin` en un host
+propio, la `api` de la clave `plataforma` (que se lee de `origin/develop`)
+tiene que estar en el host de `origin`, con cualquier puerto, o en la lista
+local de la máquina `TC2_API_HOSTS` (hosts o `host:puerto` separados por
+comas, la misma fuente que los `TC2_TOKEN_*`). Si no, `detectar` rechaza
+(`motivo=plataforma`) antes de crear el adaptador: no sale ninguna petición
+ni se lee ningún token. Un mock en 127.0.0.1 también se declara en la lista;
+no hay excepción para el bucle local. GitHub Enterprise con la API en otro
+subdominio se declara igual.
diff --git a/docs/adr/F1-8-seguridad-modelo-de-amenazas.md b/docs/adr/F1-8-seguridad-modelo-de-amenazas.md
index 14476933..6e10cbf8 100644
--- a/docs/adr/F1-8-seguridad-modelo-de-amenazas.md
+++ b/docs/adr/F1-8-seguridad-modelo-de-amenazas.md
@@ -964,3 +964,14 @@ fichero ejecutable y no el que corre (`python -m x tools/otro.bat`) se confía
 sin el código de `x`. Lo decide el valor por defecto de `confianza_incluye`,
 que queda para una tarea aparte. Detalle en
 `docs/ci/verificacion-reutilizable.md`.
+
+## Adenda (TASK-191) — los tokens solo van al host de origin
+
+N2 de la auditoría externa: quien escribía `plataforma.api` en `develop`
+desviaba los tokens (`TC2_TOKEN_*`, A5 y los de agente y revisor) de todo el
+equipo a su servidor en un host propio. Ahora la API tiene que estar en el
+host de `origin` o en la lista local `TC2_API_HOSTS` de cada máquina (detalle
+en la adenda TASK-191 de F1-13). Caso SEG-11 del catálogo
+`tests/fixtures/inyeccion/casos.json`, superficie `credenciales`. Riesgo
+residual: un host de `origin` comprometido recibe los tokens (es la propia
+plataforma).
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-191/planificacion/brainstorm/peticion-unificador-1.md | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-191/planificacion/plan-final.md                       | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-191/tarea.md                                          | 8 +++++++-
 3 files changed, 7 insertions(+), 1 deletion(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/fixtures/inyeccion/casos.json"
````

````
crates/tc2/tests/fixtures/inyeccion/casos.json | 10 ++++++++++
 1 file changed, 10 insertions(+)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `destino_de` (crates/tc2/src/identidad.rs:442) ~ `destino_de` (crates/tc2/src/ciclo/mod.rs:325)

