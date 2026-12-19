# Peticion de revision — TASK-192 (ronda 2)

- Tarea: TASK-192 — Hooks desactivados de verdad en Windows: core.hooksPath sin /dev/null (F9-6 N3)
- Rama revisada: fix/task-192-hooks-desactivados-de-verdad-en-windows
- Rama base: develop
- Commit revisado (HEAD): c153e78cd7e1a34cbc6da1912d5d26d5ab204c58
- Fecha: 2026-12-13
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-192 (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde ff736919805cbcad365f42d9e9772d4f1864222c (el commit revisado en la ronda anterior)
- Alcance: verificacion acotada al diff de las correcciones (motivo: la ronda anterior pidio cambios (6 hallazgo(s)))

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
informe de esta ronda (informe-revision-2-rust-wasm-reviewer.md), sin borrar la peticion.

## Contexto permitido

Lee solo esto: el enunciado y el plan de la tarea, y los ficheros de tu parte del diff.
Si necesitas algo mas, leelo y anotalo con su motivo en `## Lecturas fuera del
contexto permitido` de tu informe.

- tareas/03-en-revision/TASK-192/tarea.md
- tareas/03-en-revision/TASK-192/planificacion/
- crates/tc2/src/git/puerto.rs
- crates/tc2/tests/git_binario.rs
- docs/adr/F1-8-seguridad-modelo-de-amenazas.md

## Hallazgos de la ronda 1 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

Tus 2 hallazgo(s) MENOR de la ronda 1 no estan en la tabla: los comprueba quien coordina. No los revises de nuevo, ni el resto de la rama.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido (5c4c7011) | crates/tc2/src/git/puerto.rs:858-883 (test `los_hooks_se_buscan_bajo_un_fichero`) | informe-revision-1-rust-wasm-reviewer.md |

## Commits a revisar (git log ff736919805cbcad365f42d9e9772d4f1864222c..HEAD)

````
c153e78c chore(TASK-192): autorrevision ronda 2
5c4c7011 fix(TASK-192): ronda 1, test portable y textos honestos
6998ef1b chore(TASK-192): peticion de revision ronda 1
````

## Diff desde la ronda anterior (git diff ff736919805cbcad365f42d9e9772d4f1864222c..HEAD)

````diff
diff --git a/crates/tc2/src/git/puerto.rs b/crates/tc2/src/git/puerto.rs
index ed505ea5..ca81e20f 100644
--- a/crates/tc2/src/git/puerto.rs
+++ b/crates/tc2/src/git/puerto.rs
@@ -291,10 +291,11 @@ const ENTORNO_FIJO: [(&str, &str); 6] = [
 ///
 /// El valor es un **fichero** que ya existe: git busca `<valor>/<hook>` y
 /// bajo un fichero no puede haber nada. Fuera de Windows, `/dev/null`. En
-/// Windows `/dev/null` no es un fichero: `rev-parse --git-path` lo resuelve
-/// en la raiz de la unidad (`C:\dev\null\pre-commit`), que puede crear
-/// cualquier usuario (N3 de la auditoria externa, TASK-192). Git 2.56 para
-/// Windows no ejecuto un hook alli, pero no se depende de eso: se usa el
+/// Windows `/dev/null` no es un fichero: `rev-parse --git-path` da
+/// `/dev/null/pre-commit`, una ruta sin unidad que la auditoria externa (N3,
+/// TASK-192) leyo como `C:\dev\null\pre-commit`, carpeta que puede crear
+/// cualquier usuario. Git 2.56 para Windows no ejecuto un hook alli, pero no
+/// se depende de eso: se usa el
 /// propio ejecutable de `tc2`, que solo cambia quien ya controla `tc2` (y, si
 /// no se sabe, `ntdll.dll` del sistema).
 fn sin_hooks() -> &'static OsStr {
@@ -856,9 +857,9 @@ mod tests {
     use super::*;
 
     /// TASK-192 (N3 de la auditoria externa): el `core.hooksPath` que pone
-    /// el puerto hace que git busque cada hook bajo un fichero que existe,
-    /// donde no se puede crear nada. Con `/dev/null` en Windows el padre era
-    /// `\dev\null` de la raiz de la unidad, una carpeta que cualquiera crea.
+    /// el puerto hace que git busque cada hook bajo algo que existe y no es
+    /// una carpeta, donde no se puede crear nada. Con `/dev/null` en Windows
+    /// el padre no existe: es una ruta sin unidad (`\dev\null`).
     #[test]
     fn los_hooks_se_buscan_bajo_un_fichero() -> crate::git::prueba::R<()> {
         let raiz = crate::git::prueba::carpeta("puerto-sin-hooks")?;
@@ -874,9 +875,11 @@ mod tests {
             .map_err(|e| format!("{e:?}"))?;
         let hook = Path::new(s.stdout.trim());
         let padre = hook.parent().ok_or("sin padre")?;
+        // Existe y no es una carpeta: un fichero en Windows, el dispositivo
+        // `/dev/null` fuera (ronda 1 de revision: no es `is_file`).
         assert!(
-            padre.is_file(),
-            "{}: el padre no es un fichero",
+            padre.exists() && !padre.is_dir(),
+            "{}: el padre no existe o es una carpeta",
             hook.display()
         );
         assert_eq!(padre.as_os_str(), ruta_sin_hooks().as_os_str());
diff --git a/docs/adr/F1-8-seguridad-modelo-de-amenazas.md b/docs/adr/F1-8-seguridad-modelo-de-amenazas.md
index 7908e4c8..e2d7e220 100644
--- a/docs/adr/F1-8-seguridad-modelo-de-amenazas.md
+++ b/docs/adr/F1-8-seguridad-modelo-de-amenazas.md
@@ -980,9 +980,10 @@ plataforma).
 
 Completa la adenda F9-5 (TASK-067a, «ningún git de `tc2` ejecuta hooks»).
 N3 de la auditoría externa: en Windows, `core.hooksPath=/dev/null` no es un
-fichero y `git rev-parse --git-path hooks/pre-commit` lo resuelve en la raíz
-de la unidad (`C:\dev\null\pre-commit`), una carpeta que cualquier usuario
-autenticado puede crear. Ahora el valor es un **fichero** que ya existe, y
+fichero y `git rev-parse --git-path hooks/pre-commit` da
+`/dev/null/pre-commit`, una ruta sin unidad que la auditoría leyó como
+`C:\dev\null\pre-commit`, una carpeta que cualquier usuario autenticado
+puede crear. Ahora el valor es un **fichero** que ya existe, y
 bajo él no puede haber ningún hook: el propio ejecutable de `tc2` (si no se
 sabe, `%SystemRoot%\System32\ntdll.dll`). Fuera de Windows sigue
 `/dev/null`, que allí es un fichero.
@@ -995,5 +996,7 @@ análoga). El cambio se queda como defensa en profundidad: no depende de cómo
 resuelva cada versión de git una ruta sin unidad. Tests:
 `git::puerto::tests::los_hooks_se_buscan_bajo_un_fichero` y
 `tests/git_binario.rs::un_hook_en_la_raiz_de_la_unidad_no_corre_con_guardar`
-(Windows, con `subst`).
+(Windows, con `subst`). Solo el primero distingue el valor nuevo de
+`/dev/null`; el segundo es un control de no regresión (rojo si `tc2`
+apuntara los hooks a la raíz de su unidad).
````

## Excluido del diff (7 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff ff736919805cbcad365f42d9e9772d4f1864222c..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{02-en-curso => 03-en-revision}/TASK-192/planificacion/brainstorm/peticion-plan-1.md |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-192/planificacion/plan-final.md                 |   0
 tareas/03-en-revision/TASK-192/revision/informe-revision-1-code-quality-reviewer.md         |  28 +++++++++++++++
 tareas/03-en-revision/TASK-192/revision/informe-revision-1-rust-wasm-reviewer.md            |  28 +++++++++++++++
 tareas/03-en-revision/TASK-192/revision/peticion-revision-1-code-quality-reviewer.md        | 102 ++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/03-en-revision/TASK-192/revision/peticion-revision-1-rust-wasm-reviewer.md           | 195 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/{02-en-curso => 03-en-revision}/TASK-192/tarea.md                                    |  18 ++++++++--
 7 files changed, 368 insertions(+), 3 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff ff736919805cbcad365f42d9e9772d4f1864222c..HEAD -- ":(literal)crates/tc2/tests/git_binario.rs"
````

````
crates/tc2/tests/git_binario.rs | 14 +++++++-------
 1 file changed, 7 insertions(+), 7 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

