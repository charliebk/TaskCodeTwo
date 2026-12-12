# Peticion de revision — TASK-187b (ronda 2)

- Tarea: TASK-187b — `--plan` y rechazos sin escribir (55 min; criterios 1, 6 y 12) (parte b de TASK-187)
- Rama revisada: feature/task-187-transaccion-vuelta-atras-y-reanudacion-d
- Rama base: develop
- Commit revisado (HEAD): af3100ee2f79e1f30872d79192156fc1b2174f67
- Fecha: 2026-12-11
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-187b (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde 505cdc017203e5d78118c6b213527a1ec6d16695 (el commit revisado en la ronda anterior)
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
informe de esta ronda (informe-revision-2-code-quality-reviewer.md), sin borrar la peticion.

## Contexto permitido

Lee solo esto: el enunciado y el plan de la tarea, y los ficheros de tu parte del diff.
Si necesitas algo mas, leelo y anotalo con su motivo en `## Lecturas fuera del
contexto permitido` de tu informe.

- tareas/03-en-revision/TASK-187b/tarea.md
- tareas/03-en-revision/TASK-187b/planificacion/
- crates/tc2/src/migrar.rs
- crates/tc2/tests/actualizar_proyecto.rs

## Hallazgos de la ronda 1 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

Tus 3 hallazgo(s) MENOR de la ronda 1 no estan en la tabla: los comprueba quien coordina. No los revises de nuevo, ni el resto de la rama.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/migrar.rs:402 | informe-revision-1-code-quality-reviewer.md |

## Commits a revisar (git log 505cdc017203e5d78118c6b213527a1ec6d16695..HEAD)

````
af3100ee chore(TASK-187b): ronda 1 corregida
0e3ae801 fix(TASK-187b): IMP-1 y MEN-1..3 de la ronda 1
5d1ca89f chore(TASK-187b): peticion de revision ronda 1
````

## Diff desde la ronda anterior (git diff 505cdc017203e5d78118c6b213527a1ec6d16695..HEAD)

````diff
diff --git a/crates/tc2/src/migrar.rs b/crates/tc2/src/migrar.rs
index 1edc4b93..97cf3d49 100644
--- a/crates/tc2/src/migrar.rs
+++ b/crates/tc2/src/migrar.rs
@@ -638,8 +638,12 @@ pub fn orden(args: &[String], g: &Git, dir: &Path, json: bool, idioma: Idioma) -
     let (modo, plan) = match leer_opciones(args).and_then(|o| {
         // Antes de planificar: `planificar` lee desde el principal y
         // taparia el worktree (MEN-4 de F9-1). `--simular` si vale ahi.
+        // Fuera de un repo, el mismo rechazo que `--simular` (MEN-3 de la
+        // ronda 1 de TASK-187b).
         if matches!(o.modo, Some(Modo::Plan(_)))
-            && git::estado::es_worktree_enlazado(g, dir, NOMBRE)?
+            && git::localizar_principal(g, dir)
+                .map_err(|i| i.renombrado(NOMBRE))
+                .and_then(|_| git::estado::es_worktree_enlazado(g, dir, NOMBRE))?
         {
             return Err(Informe::nuevo(NOMBRE, Resultado::Rechazada)
                 .con("motivo", "worktree-enlazado")
@@ -742,3 +746,44 @@ fn orden_plan(plan: &Plan, esperado: &str, json: bool, idioma: Idioma) -> Salida
 pub fn es_de_proyecto(args: &[String]) -> bool {
     !args.iter().any(|a| a == "--cli")
 }
+
+#[cfg(test)]
+mod tests {
+    use super::*;
+
+    /// MEN-2 de la ronda 1 de TASK-187b: el hash de `--plan` son 64 cifras
+    /// hexadecimales, ni una mas ni una menos, ni otra letra.
+    #[test]
+    fn forma_del_hash() {
+        let bueno = "ab".repeat(32);
+        assert!(es_hash(&bueno));
+        assert!(es_hash(&bueno.to_ascii_uppercase()));
+        for malo in [
+            "z".repeat(64),
+            format!("{}g", &bueno[..63]),
+            bueno[..63].to_owned(),
+            format!("{bueno}0"),
+            String::new(),
+        ] {
+            assert!(!es_hash(&malo), "{malo}");
+        }
+    }
+
+    /// MEN-1 de la ronda 1 de TASK-187b: ya en formato 2 no hay nada que
+    /// aplicar, sea cual sea el hash (la migracion es idempotente, ADR
+    /// F1-12 punto 1): `sin-cambios` con el hash del plan vacio y sin
+    /// lineas de causas.
+    #[test]
+    fn plan_ya_migrado_no_mira_el_hash() {
+        let plan = Plan {
+            ya_migrado: true,
+            ..Plan::default()
+        };
+        let s = orden_plan(&plan, &"0".repeat(64), false, Idioma::Es);
+        assert_eq!(s.codigo, Resultado::SinCambios.codigo(), "{}", s.stdout);
+        assert_eq!(
+            s.stdout,
+            format!("actualizar sin-cambios formato=2 plan={}\n", plan.hash())
+        );
+    }
+}
````

## Excluido del diff (7 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff 505cdc017203e5d78118c6b213527a1ec6d16695..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{02-en-curso => 03-en-revision}/TASK-187b/planificacion/brainstorm/peticion-plan-1.md |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-187b/planificacion/plan-final.md                 |   0
 tareas/03-en-revision/TASK-187b/revision/informe-revision-1-code-quality-reviewer.md         | 121 ++++++++++++++++++++++
 tareas/03-en-revision/TASK-187b/revision/informe-revision-1-rust-wasm-reviewer.md            | 131 ++++++++++++++++++++++++
 tareas/03-en-revision/TASK-187b/revision/peticion-revision-1-code-quality-reviewer.md        | 185 +++++++++++++++++++++++++++++++++
 tareas/03-en-revision/TASK-187b/revision/peticion-revision-1-rust-wasm-reviewer.md           | 550 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/{02-en-curso => 03-en-revision}/TASK-187b/tarea.md                                    |  13 ++-
 7 files changed, 997 insertions(+), 3 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff 505cdc017203e5d78118c6b213527a1ec6d16695..HEAD -- ":(literal)crates/tc2/tests/actualizar_proyecto.rs"
````

````
crates/tc2/tests/actualizar_proyecto.rs | 51 +++++++++++++++++++++++++++++++++++++++++++--------
 1 file changed, 43 insertions(+), 8 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

