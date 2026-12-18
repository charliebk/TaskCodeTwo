# Peticion de revision — TASK-212b (ronda 3)

- Tarea: TASK-212b — plan e historia (120 min) (parte b de TASK-212)
- Rama revisada: feature/task-212-actualizar-conserva-todo-y-demuestra-que
- Rama base: develop
- Commit revisado (HEAD): 14c4e02b025e197f0b29f5ee8e4468cd4e5a71e2
- Fecha: 2026-12-18
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-212b (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde ef2f673dea7c4b6ae44a3a34b25eb20ec17f7d2f (el commit revisado en la ronda anterior)
- Alcance: verificacion acotada al diff de las correcciones (motivo: la ronda anterior pidio cambios (2 hallazgo(s)))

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
informe de esta ronda (informe-revision-3-code-quality-reviewer.md), sin borrar la peticion.

## Contexto permitido

Lee solo esto: el enunciado y el plan de la tarea, y los ficheros de tu parte del diff.
Si necesitas algo mas, leelo y anotalo con su motivo en `## Lecturas fuera del
contexto permitido` de tu informe.

- tareas/03-en-revision/TASK-212b/tarea.md
- tareas/03-en-revision/TASK-212b/planificacion/
- crates/tc2/src/migrar.rs

## Hallazgos de la ronda 2 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| R2-01 | IMPORTANTE | corregido (3f1700f7) | crates/tc2/src/migrar.rs:479 | informe-revision-2-code-quality-reviewer.md |

## Commits a revisar (git log ef2f673dea7c4b6ae44a3a34b25eb20ec17f7d2f..HEAD)

````
14c4e02b docs(TASK-212b): ronda extra decidida por Carlos
9edd1693 docs(TASK-212b): autorrevision de la ronda 3
3f1700f7 test(TASK-212b): leer_git_taskcode no lee lo que no va al legado
97ee53d4 chore(TASK-212b): peticion de revision ronda 2
````

## Diff desde la ronda anterior (git diff ef2f673dea7c4b6ae44a3a34b25eb20ec17f7d2f..HEAD)

````diff
diff --git a/crates/tc2/src/migrar.rs b/crates/tc2/src/migrar.rs
index 895274a5..03952cdf 100644
--- a/crates/tc2/src/migrar.rs
+++ b/crates/tc2/src/migrar.rs
@@ -1154,6 +1154,25 @@ pub fn es_de_proyecto(args: &[String]) -> bool {
 mod tests {
     use super::*;
 
+    /// `leer_git_taskcode` solo lee lo que va al legado: `cadena.lock`
+    /// (fila 77) ni se lee ni entra en el plan (revision ronda 2 de TASK-212b).
+    #[test]
+    fn git_taskcode_solo_lee_lo_que_va_al_legado() {
+        let comun = crate::git::prueba::carpeta("migrar-git-taskcode").unwrap();
+        let dir = comun.join("taskcode");
+        std::fs::create_dir_all(dir.join("gitflow")).unwrap();
+        std::fs::write(dir.join("cadena.lock"), b"pid 1\n").unwrap();
+        std::fs::write(dir.join("gitflow").join("x.log"), b"merge\n").unwrap();
+        assert!(legado::al_legado(".git/taskcode/cadena.lock").is_none());
+        let rutas: Vec<String> = leer_git_taskcode(&comun)
+            .unwrap()
+            .unwrap()
+            .into_iter()
+            .map(|l| l.ruta)
+            .collect();
+        assert_eq!(rutas, [".git/taskcode/gitflow/x.log"]);
+    }
+
     /// MEN-2 de la ronda 1 de TASK-187b: el hash de `--plan` son 64 cifras
     /// hexadecimales, ni una mas ni una menos, ni otra letra.
     #[test]
````

## Excluido del diff (7 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff ef2f673dea7c4b6ae44a3a34b25eb20ec17f7d2f..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/03-en-revision/TASK-212b/revision/informe-revision-1-code-quality-reviewer.md  |  48 +++++++++++++++++++++++++------
 tareas/03-en-revision/TASK-212b/revision/informe-revision-1-rust-wasm-reviewer.md     |  41 +++++++++++++++++++++------
 tareas/03-en-revision/TASK-212b/revision/informe-revision-2-code-quality-reviewer.md  |  28 +++++++++++++++++++
 tareas/03-en-revision/TASK-212b/revision/informe-revision-2-rust-wasm-reviewer.md     |  28 +++++++++++++++++++
 tareas/03-en-revision/TASK-212b/revision/peticion-revision-2-code-quality-reviewer.md | 163 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/03-en-revision/TASK-212b/revision/peticion-revision-2-rust-wasm-reviewer.md    | 161 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/03-en-revision/TASK-212b/tarea.md                                              |  12 +++++++-
 7 files changed, 463 insertions(+), 18 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

