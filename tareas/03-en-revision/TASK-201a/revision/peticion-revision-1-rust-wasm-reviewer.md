# Peticion de revision — TASK-201a (ronda 1)

- Tarea: TASK-201a — claves del criterio en verde y notas del ADR F1-12 (parte a de TASK-201)
- Rama revisada: feature/task-201-tc2-actualizar-medida-real-sobre-una-cop
- Rama base: develop
- Commit revisado (HEAD): 3a04a036fd060bb22fc20dbd43501cad4e5fcf9d
- Fecha: 2026-12-16
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-201a (criterios de aceptacion y plan)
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
informe de esta ronda (informe-revision-1-rust-wasm-reviewer.md), sin borrar la
peticion.

## Contexto permitido

Lee solo esto: el enunciado y el plan de la tarea, y los ficheros de tu parte del diff.
Si necesitas algo mas, leelo y anotalo con su motivo en `## Lecturas fuera del
contexto permitido` de tu informe.

- tareas/03-en-revision/TASK-201a/tarea.md
- tareas/03-en-revision/TASK-201a/planificacion/
- crates/tc2/src/migrar/aplicar.rs
- crates/tc2/tests/actualizar_proyecto.rs

## Commits a revisar (git log develop..HEAD)

````
3a04a036 chore(TASK-201a): resultado y autorrevision
7c57935c docs(TASK-201a): notas del ADR F1-12 sobre la salida real de --plan y --deshacer
94d37f5c test(TASK-201a): exigir las claves del criterio en la linea de verde
46575fbf feat(TASK-201a): claves del criterio en la linea de verde de actualizar --plan
59b29502 chore(TASK-201a): tarea en curso
````

## Diff de tu dominio (2 fichero(s) de 3; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/migrar/aplicar.rs b/crates/tc2/src/migrar/aplicar.rs
index a7dd1ffd..807727f6 100644
--- a/crates/tc2/src/migrar/aplicar.rs
+++ b/crates/tc2/src/migrar/aplicar.rs
@@ -177,12 +177,13 @@ pub(super) fn reanudar(
 /// publicar sus dos ramas con [`publicar_ramas`], que con la ref ya al dia
 /// no publica nada (corte entre los dos push, ADR F1-12). Las dos al dia, o
 /// sin SHA en el marcador: `sin-cambios motivo=terminada`; alguna publicada:
-/// [`migracion_pr`] con `reintento=si` (decision de Carlos en TASK-199); un
-/// push que falla: su informe con el marcador. Nunca deshace ni toca refs
-/// locales ni el marcador.
+/// [`migracion_pr`] con `reintento=si` y sin las claves del criterio, que
+/// no se vuelve a evaluar (decision de Carlos en TASK-199); un push que
+/// falla: su informe con el marcador. Nunca deshace ni toca refs locales
+/// ni el marcador.
 pub(super) fn reintentar(g: &Git, principal: &Path, comun: &Path, m: &Marcador) -> Informe {
     match publicar_marcador(g, principal, comun, m) {
-        Ok(true) => migracion_pr(m).con("reintento", "si"),
+        Ok(true) => migracion_pr(m, None).con("reintento", "si"),
         Ok(false) => Informe::nuevo(NOMBRE, Resultado::SinCambios)
             .con("motivo", "terminada")
             .diagnostico(
@@ -217,8 +218,8 @@ pub(super) fn deshacer_no_reanudable(
 /// claves. En verde, el marcador pasa a `completa` antes del primer push
 /// (ADR F1-12, corte entre los dos push: una migracion completa nunca se
 /// deshace) y se publican las dos ramas ([`publicar_ramas`]): `Ok` es
-/// [`migracion_pr`], con el clon en `actualizar/formato-2` y `tareas/`
-/// montada. Un fallo hasta escribir `completa` lanza la vuelta atras (lleva
+/// [`migracion_pr`] con las claves del criterio (TASK-201a), con el clon
+/// en `actualizar/formato-2` y `tareas/` montada. Un fallo hasta escribir `completa` lanza la vuelta atras (lleva
 /// `vuelta-atras=hecha` o la parada); un push que falla, no: sale el
 /// informe de la publicacion con `marcador=<ruta>` y el siguiente `--plan`
 /// lo reintenta ([`reintentar`]).
@@ -231,15 +232,17 @@ fn cierre(
 ) -> Result<Informe, Informe> {
     let terminado = hecho
         .and_then(|()| criterio(g, principal, m))
-        .and_then(|()| {
+        .and_then(|c| {
             let t = Marcador {
                 completa: true,
                 ..m.clone()
             };
-            t.escribir(comun).map(|()| t)
+            t.escribir(comun).map(|()| (t, c))
         });
     match terminado {
-        Ok(t) => publicar_marcador(g, principal, comun, &t).map(|_| migracion_pr(&t)),
+        Ok((t, c)) => {
+            publicar_marcador(g, principal, comun, &t).map(|_| migracion_pr(&t, Some(&c)))
+        }
         Err(i) => Err(match vuelta_atras(g, principal, comun, m) {
             Ok(()) => i.con("vuelta-atras", "hecha"),
             Err((paso, v)) => parada(i, paso, v, comun),
@@ -379,14 +382,21 @@ fn contenido_en_origin(g: &Git, principal: &Path, rama: &str, sha: &str) -> Resu
 }
 
 /// El PR de la migracion de `m`: [`pr_pendiente`] con el hash del plan,
-/// `actualizar/formato-2` y la rama previa del marcador como base.
-fn migracion_pr(m: &Marcador) -> Informe {
-    pr_pendiente(
+/// `actualizar/formato-2` y la rama previa del marcador como base, y
+/// detras las claves del criterio `c` si se acaba de evaluar
+/// ([`criterio::Criterio::claves`], el mismo formateador que en rojo;
+/// TASK-201a). El reintento no lo evalua y sale sin ellas.
+fn migracion_pr(m: &Marcador, c: Option<&criterio::Criterio>) -> Informe {
+    let i = pr_pendiente(
         Some(&m.plan),
         RamaPropia::Formato2.nombre(),
         &m.rama,
         &txt::ESPERANDO_PR,
-    )
+    );
+    match c {
+        Some(c) => c.claves(i),
+        None => i,
+    }
 }
 
 /// `esperando motivo=pr` (7) con `plan=<hash>` si lo hay, `rama` y `base`
@@ -419,14 +429,17 @@ pub(super) fn pr_pendiente(
 }
 
 /// [`criterio::evaluar`] sobre la base (`m.sha`) y la rama de estado del
-/// marcador, y su [`criterio::Criterio::exigir`]. Tras `fijar` el
-/// marcador siempre la tiene; sin ella, `error motivo=sin-rama-de-estado`
-/// (nunca un verde sin evaluar).
-fn criterio(g: &Git, principal: &Path, m: &Marcador) -> Result<(), Informe> {
+/// marcador, y su [`criterio::Criterio::exigir`]; en verde devuelve el
+/// [`criterio::Criterio`] para que [`migracion_pr`] lleve sus claves. Tras
+/// `fijar` el marcador siempre la tiene; sin ella, `error
+/// motivo=sin-rama-de-estado` (nunca un verde sin evaluar).
+fn criterio(g: &Git, principal: &Path, m: &Marcador) -> Result<criterio::Criterio, Informe> {
     let Some(estado) = m.estado.as_deref() else {
         return Err(Informe::nuevo(NOMBRE, Resultado::Error).con("motivo", "sin-rama-de-estado"));
     };
-    criterio::evaluar(g, principal, &m.sha, estado)?.exigir()
+    let c = criterio::evaluar(g, principal, &m.sha, estado)?;
+    c.exigir()?;
+    Ok(c)
 }
 
 /// La vuelta atras se paro en `paso` con `v`, tras el fallo `i`: el informe
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-201a/planificacion/brainstorm/peticion-plan-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-201a/planificacion/plan-final.md                 |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-201a/tarea.md                                    | 27 ++++++++++++++++++++++-----
 3 files changed, 22 insertions(+), 5 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/actualizar_proyecto.rs"
````

````
crates/tc2/tests/actualizar_proyecto.rs | 29 +++++++++++++++++++++++------
 1 file changed, 23 insertions(+), 6 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `criterio` (crates/tc2/src/migrar/aplicar.rs:436) ~ `criterio` (crates/tc2/src/importar/fichero.rs:371), `Criterio` (crates/tc2/src/migrar/criterio.rs:170), `criterios` (crates/tc2/src/estimacion/historico.rs:304)

