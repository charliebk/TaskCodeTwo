# Peticion de revision — TASK-167 (ronda 2)

- Tarea: TASK-167 — Regla 4D: Scripts, workflows y xtask
- Rama revisada: fix/task-167-regla-4d-scripts-workflows-y-xtask
- Rama base: develop
- Commit revisado (HEAD): 3a12d7f9525023def463c176da9e5623d4341190
- Fecha: 2026-11-29
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-167 (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde dac4dd3c9cca8b12225baa8732763b4631f32ff0 (el commit revisado en la ronda anterior)
- Alcance: verificacion acotada al diff de las correcciones (motivo: la ronda anterior pidio cambios (1 hallazgo(s)))

## Instrucciones para el agente revisor (verificacion acotada)

Eres un revisor INDEPENDIENTE del agente que implemento. La rama ya paso una
revision completa: esta ronda verifica las correcciones de la ronda anterior,
no vuelve a revisar la rama entera ni los MENORES de la ronda anterior (tu
tabla solo trae CRITICOS e IMPORTANTES). Haz esto, y nada mas:

1. Comprueba, uno por uno, que cada hallazgo pendiente de tu tabla de abajo
   queda resuelto por el diff de esta ronda (los marcados `corregido` tambien:
   verificalo, no lo des por bueno). Para un CRITICO o IMPORTANTE, reproduce el
   fallo original y comprueba que ya no ocurre; puedes leer el repo entero si la
   causa no esta en el diff.
2. Ejecuta la suite (o el comando de verificacion del proyecto) sobre el commit
   revisado y di el resultado: verificar sin ejecutar no vale. Si esta peticion
   ya trae la verificacion de la ronda en verde para ese mismo commit, no la
   repitas: cita ese resultado y corre solo los tests de lo que verificas.
3. Busca en el diff de esta ronda el fallo que la correccion abre: es justo
   donde se cuelan los fallos nuevos. Si encuentras uno, construye el caso que
   lo rompe antes de reportarlo.

Solo abre un hallazgo NUEVO si es CRITICO o si lo introduce la propia correccion
(algo que el diff de esta ronda rompe). Lo demas que veas fuera de eso va como
nota al final del informe, no en la tabla: no abre otra ronda.

Clasifica cada hallazgo como
CRITICO (perdida de datos, corrupcion de estado, el comando hace lo
contrario de lo que dice), IMPORTANTE (comportamiento incorrecto en un
caso real, no de borde) o MENOR (todo lo demas). Un "sin hallazgos"
explicito tambien vale; inventar hallazgos, no. En la tabla, cada hallazgo pendiente que ya este
resuelto va como `corregido`; el que no, `abierto`. Vuelca tu salida en el
informe de esta ronda (informe-revision-2-code-quality-reviewer.md), sin borrar la peticion.

## Contexto permitido

Lee solo esto: el enunciado y el plan de la tarea, y los ficheros de tu parte del diff.
Si necesitas algo mas, leelo y anotalo con su motivo en `## Lecturas fuera del
contexto permitido` de tu informe.

- tareas/03-en-revision/TASK-167/tarea.md
- tareas/03-en-revision/TASK-167/planificacion/
- instalar/install.sh
- xtask/src/instaladores.rs

## Hallazgos de la ronda 1 pendientes de verificar

No tienes hallazgos pendientes propios: recibes esta ronda porque la correccion
toca ficheros de tu dominio. Revisa en el diff de esta ronda lo que la correccion
cambia en tu terreno y si abre un fallo.

## Commits a revisar (git log dac4dd3c9cca8b12225baa8732763b4631f32ff0..HEAD)

````
3a12d7f fix(TASK-167): MEN-1 destinos deja solo la URL sin [following] de GNU wget
afeb201 chore(TASK-167): peticion de revision ronda 1
````

## Diff desde la ronda anterior (git diff dac4dd3c9cca8b12225baa8732763b4631f32ff0..HEAD)

````diff
diff --git a/instalar/install.sh b/instalar/install.sh
index d19dca7..b2b4fb0 100644
--- a/instalar/install.sh
+++ b/instalar/install.sh
@@ -44,10 +44,11 @@ hay() {
   command -v "$1" >/dev/null 2>&1
 }
 
-# destinos <cabeceras>: los Location de la salida de `wget -S`, uno por linea
-# y sin \r.
+# destinos <cabeceras>: los Location de la salida de `wget -S`, uno por linea,
+# sin \r y sin lo que va tras la URL (GNU wget anade ` [following]`). El
+# nombre de la cabecera no distingue mayusculas.
 destinos() {
-  printf '%s\n' "$1" | sed -n 's/^ *[Ll]ocation: *//p' | tr -d '\r'
+  printf '%s\n' "$1" | sed -n 's/^ *[Ll][Oo][Cc][Aa][Tt][Ii][Oo][Nn]: *\([^ ]*\).*/\1/p' | tr -d '\r'
 }
 
 # redirecciones_https <cabeceras>: falla si algun Location de `wget -S` no
diff --git a/xtask/src/instaladores.rs b/xtask/src/instaladores.rs
index 2e25074..dc48921 100644
--- a/xtask/src/instaladores.rs
+++ b/xtask/src/instaladores.rs
@@ -241,6 +241,20 @@ fn redirecciones_https_solo_acepta_https() {
     }
 }
 
+/// MEN-1 de la revision de TASK-167: `destinos` deja solo la URL, sin el
+/// ` [following]` de GNU wget (si no, `ultima_version` daria
+/// `1.0 [following]`), y reconoce la cabecera en mayusculas.
+#[test]
+fn destinos_deja_solo_la_url() {
+    let funciones = funcion_sh(&leer("install.sh"), "destinos");
+    let url = "https://github.com/o/r/releases/tag/v1.0";
+    let cabeceras =
+        format!("  HTTP/1.1 302 Found\r\n  LOCATION: {url}\r\nLocation: {url} [following]\n");
+    let script = format!("{funciones}destinos \"$CABECERAS\"");
+    let r = crate::workflows::bash(&script, &[("CABECERAS", &cabeceras)]);
+    assert_eq!(r, Ok(format!("{url}\n{url}")));
+}
+
 /// 4D-86: las dos ramas de wget (`descargar` y `ultima_version`) pasan por
 /// `redirecciones_https`, y el Location de la version sale de `destinos`.
 #[test]
@@ -259,7 +273,8 @@ fn las_dos_ramas_de_wget_miran_las_redirecciones() {
         );
     }
     assert_eq!(
-        sh.matches("sed -n 's/^ *[Ll]ocation: *//p'").count(),
+        sh.matches("sed -n 's/^ *[Ll][Oo][Cc][Aa][Tt][Ii][Oo][Nn]: *")
+            .count(),
         1,
         "un solo lector de Location"
     );
````

## Excluido del diff (7 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff dac4dd3c9cca8b12225baa8732763b4631f32ff0..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{02-en-curso => 03-en-revision}/TASK-167/planificacion/brainstorm/peticion-plan-1.md |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-167/planificacion/plan-final.md                 |   0
 tareas/03-en-revision/TASK-167/revision/informe-revision-1-code-quality-reviewer.md         |  28 ++++
 tareas/03-en-revision/TASK-167/revision/informe-revision-1-rust-wasm-reviewer.md            |  28 ++++
 tareas/03-en-revision/TASK-167/revision/peticion-revision-1-code-quality-reviewer.md        | 636 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/03-en-revision/TASK-167/revision/peticion-revision-1-rust-wasm-reviewer.md           | 713 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/{02-en-curso => 03-en-revision}/TASK-167/tarea.md                                    |   7 +-
 7 files changed, 1410 insertions(+), 2 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

