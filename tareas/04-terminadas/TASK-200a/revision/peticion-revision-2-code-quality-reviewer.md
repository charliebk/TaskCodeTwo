# Peticion de revision — TASK-200a (ronda 2)

- Tarea: TASK-200a — opcion --deshacer, rechazos y extracciones (parte a de TASK-200)
- Rama revisada: feature/task-200-tc2-actualizar-deshacer-revert-por-pr-y
- Rama base: develop
- Commit revisado (HEAD): 6fa71964b69c2169b652cda7cd20e1c809f1bcef
- Fecha: 2026-12-16
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-200a (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde c889cd3ba8cbbb63f1f57eab622a6addc8920a26 (el commit revisado en la ronda anterior)
- Alcance: verificacion acotada al diff de las correcciones (motivo: la ronda anterior pidio cambios (9 hallazgo(s)))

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

- tareas/03-en-revision/TASK-200a/tarea.md
- tareas/03-en-revision/TASK-200a/planificacion/
- crates/tc2/src/i18n/catalogo/actualizar.rs
- crates/tc2/src/migrar/deshacer.rs
- crates/tc2/tests/actualizar_proyecto.rs

## Hallazgos de la ronda 1 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

Tus 3 hallazgo(s) MENOR de la ronda 1 no estan en la tabla: los comprueba quien coordina. No los revises de nuevo, ni el resto de la rama.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| H-1 | IMPORTANTE | corregido | crates/tc2/tests/actualizar_proyecto.rs | informe-revision-1-code-quality-reviewer.md |

## Commits a revisar (git log c889cd3ba8cbbb63f1f57eab622a6addc8920a26..HEAD)

````
6fa71964 fix(TASK-200a): completa sin formato2 cubierto, SIN_MIGRACION y comentario del acotado
452e9995 test(TASK-200a): merge no-ff en origin/develop con develop local atras
95be8d14 chore(TASK-200a): peticion de revision ronda 1
````

## Diff desde la ronda anterior (git diff c889cd3ba8cbbb63f1f57eab622a6addc8920a26..HEAD)

````diff
diff --git a/crates/tc2/src/i18n/catalogo/actualizar.rs b/crates/tc2/src/i18n/catalogo/actualizar.rs
index 86426ffd..8ef03fdc 100644
--- a/crates/tc2/src/i18n/catalogo/actualizar.rs
+++ b/crates/tc2/src/i18n/catalogo/actualizar.rs
@@ -151,8 +151,8 @@ crate::i18n::textos! {
         en: "the migration does not pass the exit criterion (ADR F1-12 point 4): {problemas}. It has been fully undone and nothing was published",
     }
     SIN_MIGRACION {
-        es: "no hay una migracion terminada en este clon (el marcador {ruta} no existe o no dice completa): no hay nada que deshacer y no se ha tocado nada. --deshacer se lanza en el clon donde --plan publico la migracion, despues del merge de su PR",
-        en: "there is no finished migration in this clone (the marker {ruta} does not exist or does not say complete): there is nothing to undo and nothing was touched. --deshacer is run in the clone where --plan published the migration, after its PR was merged",
+        es: "no hay una migracion terminada en este clon (el marcador {ruta} no existe, no dice completa o no tiene la punta de actualizar/formato-2): no hay nada que deshacer y no se ha tocado nada. --deshacer se lanza en el clon donde --plan publico la migracion, despues del merge de su PR",
+        en: "there is no finished migration in this clone (the marker {ruta} does not exist, does not say complete or lacks the tip of actualizar/formato-2): there is nothing to undo and nothing was touched. --deshacer is run in the clone where --plan published the migration, after its PR was merged",
     }
     SIN_MERGE {
         es: "ni origin/{rama} ni {rama} tienen un merge cuyo segundo padre sea {formato2}, la punta de actualizar/formato-2 que publico la migracion: no se ha tocado nada. Si el PR ya se mergeo, haz git fetch y repite --deshacer (tc2 no hace fetch); si se mergeo con squash o rebase no hay merge que deshacer por PR: revierte a mano esos commits con git revert en una rama nueva y abre su PR",
diff --git a/crates/tc2/src/migrar/deshacer.rs b/crates/tc2/src/migrar/deshacer.rs
index f8faf7a2..f9b027d3 100644
--- a/crates/tc2/src/migrar/deshacer.rs
+++ b/crates/tc2/src/migrar/deshacer.rs
@@ -70,6 +70,8 @@ fn leer(g: &Git, dir: &Path) -> Result<(Marcador, String), Informe> {
 /// desactualizado, squash o rebase): `rechazada motivo=sin-merge`.
 fn localizar_merge(g: &Git, principal: &Path, m: &Marcador) -> Result<String, Informe> {
     let formato2 = m.formato2.as_deref().unwrap_or_default();
+    // `^<m.sha>` solo acota el coste del recorrido: el merge de la
+    // migracion es posterior a `m.sha`, asi que no cambia el resultado.
     let acotado = format!("^{}", m.sha);
     for punta in [
         format!("refs/remotes/origin/{}", m.rama),
@@ -119,7 +121,8 @@ mod tests {
     use crate::git::prueba::sh;
     use crate::migrar::historia::tests::repo_016;
 
-    /// C2 de TASK-200a: sin marcador, o con uno que no dice `completa`,
+    /// C2 de TASK-200a: sin marcador, con uno que no dice `completa` o con
+    /// uno `completa` sin la punta de `actualizar/formato-2`,
     /// `rechazada motivo=sin-migracion`, y refs, `status`, worktrees y
     /// marcador quedan como estaban (un marcador a medias no se deshace,
     /// como haria `--plan`).
@@ -166,7 +169,19 @@ mod tests {
             texto
         );
 
+        // `completa` pero sin la punta de `actualizar/formato-2`, igual.
+        m.completa = true;
+        m.escribir(&comun).unwrap();
+        let texto = std::fs::read_to_string(marcador::ruta(&comun)).unwrap();
+        assert_eq!(motivo(&orden(&g, &r)).as_deref(), Some("sin-migracion"));
+        assert_eq!(foto(), antes);
+        assert_eq!(
+            std::fs::read_to_string(marcador::ruta(&comun)).unwrap(),
+            texto
+        );
+
         // Con los SHA pero sin `completa`, igual.
+        m.completa = false;
         m.formato2 = Some(m.sha.clone());
         m.estado = Some(m.sha.clone());
         m.escribir(&comun).unwrap();
````

## Excluido del diff (7 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff c889cd3ba8cbbb63f1f57eab622a6addc8920a26..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{02-en-curso => 03-en-revision}/TASK-200a/planificacion/brainstorm/peticion-plan-1.md |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-200a/planificacion/plan-final.md                 |   0
 tareas/03-en-revision/TASK-200a/revision/informe-revision-1-code-quality-reviewer.md         |  28 +++++
 tareas/03-en-revision/TASK-200a/revision/informe-revision-1-rust-wasm-reviewer.md            |  28 +++++
 tareas/03-en-revision/TASK-200a/revision/peticion-revision-1-code-quality-reviewer.md        | 108 +++++++++++++++++
 tareas/03-en-revision/TASK-200a/revision/peticion-revision-1-rust-wasm-reviewer.md           | 661 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/{02-en-curso => 03-en-revision}/TASK-200a/tarea.md                                    |   7 +-
 7 files changed, 830 insertions(+), 2 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff c889cd3ba8cbbb63f1f57eab622a6addc8920a26..HEAD -- ":(literal)crates/tc2/tests/actualizar_proyecto.rs"
````

````
crates/tc2/tests/actualizar_proyecto.rs | 136 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++---------------------------------------------------
 1 file changed, 85 insertions(+), 51 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

