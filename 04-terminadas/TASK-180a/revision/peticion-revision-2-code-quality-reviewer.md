# Peticion de revision — TASK-180a (ronda 2)

- Tarea: TASK-180a — tc2 carril y workflow que publica el check carril (parte a de TASK-180)
- Rama revisada: fix/task-180-publicar-el-check-carril-en-ci
- Rama base: develop
- Commit revisado (HEAD): 717b79c0aa019978c61b0d8126fc8960ea8b03bd
- Fecha: 2026-12-09
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-180a (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde 28aa5f5552f0c34327fc314f84f31ef2c268d8ca (el commit revisado en la ronda anterior)
- Alcance: verificacion acotada al diff de las correcciones (motivo: la ronda anterior pidio cambios (11 hallazgo(s)))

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

- tareas/03-en-revision/TASK-180a/tarea.md
- tareas/03-en-revision/TASK-180a/planificacion/
- .github/workflows/carril.yml
- crates/tc2/src/seleccion/carril.rs
- crates/tc2/tests/carril.rs
- docs/ci/carril.md
- xtask/src/workflows.rs

## Hallazgos de la ronda 1 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

Tus 2 hallazgo(s) MENOR de la ronda 1 no estan en la tabla: los comprueba quien coordina. No los revises de nuevo, ni el resto de la rama.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | xtask/src/workflows.rs:3241 | informe-revision-1-code-quality-reviewer.md |
| IMP-2 | IMPORTANTE | corregido | xtask/src/workflows.rs:618 | informe-revision-1-code-quality-reviewer.md |

## Commits a revisar (git log 28aa5f5552f0c34327fc314f84f31ef2c268d8ca..HEAD)

````
717b79c0 chore(TASK-180a): informes de la ronda 1 y nota en TASK-180b
3e879095 test(TASK-180a): ronda 1, usos de tc2 carril y la politica sale de origin/develop
f92569db fix(TASK-180a): ronda 1, tarea de la rama sin leer da rojo y delimitador aleatorio
dc6e2912 fix(TASK-180a): ronda 1, el check carril falla cerrado con test de comportamiento
59c8609c chore(TASK-180a): peticion de revision ronda 1
````

## Diff desde la ronda anterior (git diff 28aa5f5552f0c34327fc314f84f31ef2c268d8ca..HEAD)

````diff
diff --git a/.github/workflows/carril.yml b/.github/workflows/carril.yml
index bd501646..6791a9b1 100644
--- a/.github/workflows/carril.yml
+++ b/.github/workflows/carril.yml
@@ -46,7 +46,7 @@ on:
         type: string
         required: true
       base:
-        description: Rama base del PR, de la que sale la politica de carriles
+        description: Rama base del PR (la del diff); la politica de carriles es siempre la de origin/develop, como en todo tc2
         type: string
         default: develop
       rama:
@@ -154,21 +154,30 @@ jobs:
           (cd base && tc2 carril --json --rutas "$salida/rutas.txt" --nul "${tarea[@]}") > "$salida/carril.json" || codigo=$?
           cat "$salida/carril.json"
           resultado=$(jq -r '.resultado // "sin-informe"' "$salida/carril.json" 2>/dev/null || echo sin-informe)
-          if [ "$codigo" = 0 ] && [ "$resultado" = ok ]; then
+          # Una rama de tarea (task-NNN) cuya tarea no se lee falla cerrado:
+          # sin ella el carril podria bajar (MEN-2 de la ronda 1).
+          no_leida=$(jq -r '[.claves.avisos[]? | select(startswith("tarea-no-leida"))] | join(",")' "$salida/carril.json" 2>/dev/null || echo "")
+          if [ "$codigo" = 0 ] && [ "$resultado" = ok ] && { [ -z "$id" ] || [ -z "$no_leida" ]; }; then
             conclusion=success
             titulo=$(jq -r '"carril: \(.claves.carril)"' "$salida/carril.json")
             resumen=$(jq -r '.claves | "carril=\(.carril) minimo=\(.minimo) declarado=\(.declarado) ruta=\(.ruta // "-") avisos=\(.avisos | join(","))"' "$salida/carril.json")
+          elif [ "$codigo" = 0 ] && [ "$resultado" = ok ]; then
+            conclusion=failure
+            titulo="carril: sin la tarea $id"
+            resumen="$no_leida: la rama nombra $id y no se lee de la rama de estado"
           else
             conclusion=failure
             titulo="carril: sin carril ($resultado)"
             resumen=$(jq -r '"\(.claves.motivo // "-"): \(.diagnostico // "")"' "$salida/carril.json" 2>/dev/null || echo "tc2 carril salio con $codigo sin informe")
           fi
+          # Delimitador aleatorio: el resumen lleva texto del PR (MEN-1).
+          fin="FIN_$(od -An -N8 -tx1 /dev/urandom | tr -d ' \n')"
           {
             echo "conclusion=$conclusion"
             echo "titulo=$titulo"
-            echo "resumen<<FIN_CARRIL"
+            echo "resumen<<$fin"
             printf '%s\n' "$resumen"
-            echo "FIN_CARRIL"
+            echo "$fin"
           } >> "$GITHUB_OUTPUT"
 
   publicar:
diff --git a/crates/tc2/src/seleccion/carril.rs b/crates/tc2/src/seleccion/carril.rs
index a69d16aa..2dc11ef1 100644
--- a/crates/tc2/src/seleccion/carril.rs
+++ b/crates/tc2/src/seleccion/carril.rs
@@ -4,8 +4,8 @@
 //!
 //! Las rutas se leen como en `tc2 revisoras` ([`super::orden::rutas_de`]);
 //! en CI, del `git diff --name-only -z --no-renames base...head` sobre el
-//! checkout de la base. La politica (`rutas_carril`) es la de la base
-//! (`origin/develop`): sin base o sin configuracion, el suelo; una
+//! checkout de la base. La politica (`rutas_carril`) es siempre la de
+//! `origin/develop` ([`crate::config::BASE`]), tambien en un PR contra `main`: sin base o sin configuracion, el suelo; una
 //! configuracion que no vale **falla cerrado** con su informe (F1-10,
 //! decision 2), y el check sale en rojo.
 //!
diff --git a/docs/ci/carril.md b/docs/ci/carril.md
index 517a5c35..53be28c6 100644
--- a/docs/ci/carril.md
+++ b/docs/ci/carril.md
@@ -25,8 +25,9 @@ Actions (ADR F1-5 y F1-10). Sin un workflow que lo publique, se quedan en
    - En rojo si no hay carril: una politica de la base que no vale (falla
      cerrado), una ruta que no vale o un job caido.
 
-El carril efectivo es el mayor entre el minimo por las rutas (con
-`rutas_carril` de la configuracion de la base) y el de la tarea. Imponer las
+El carril efectivo es el mayor entre el minimo por las rutas y el de la
+tarea. El minimo usa `rutas_carril` de la configuracion de `origin/develop`,
+como el resto de tc2, tambien en un PR contra `main`. Imponer las
 puertas de cada carril (la aprobacion del plan en funcionalidad y riesgo
 alto, `revision-ia` en hotfix) es de TASK-180b.
 
diff --git a/xtask/src/workflows.rs b/xtask/src/workflows.rs
index 6213e3bf..1272d644 100644
--- a/xtask/src/workflows.rs
+++ b/xtask/src/workflows.rs
@@ -621,8 +621,12 @@ fn lint_con(texto: &str, perfil: &Perfil) -> Vec<String> {
                     }
                 }
                 if perfil.sin_head {
-                    if normalizado.contains("inputs.") {
-                        errores.push(format!("job {nombre}: inputs. en run"));
+                    // `inputs.`, y las salidas de otro paso o job (llevan
+                    // datos del PR: rutas, diagnosticos), solo por `env:`.
+                    for dato in ["inputs.", "needs.", "steps."] {
+                        if normalizado.contains(dato) {
+                            errores.push(format!("job {nombre}: {dato} en run"));
+                        }
                     }
                     // `git [-C dir] checkout ...`: la orden de git en
                     // cualquier posicion de una linea que llama a git.
@@ -3280,6 +3284,13 @@ fn el_workflow_del_carril_pasa_el_lint() {
             ),
             "checkout en clase privilegio",
         ),
+        (
+            texto.replace(
+                "-f \"output[summary]=${RESUMEN:-sin resumen}\"",
+                "-f \"output[summary]=${{ needs.calcular.outputs.resumen }}\"",
+            ),
+            "needs. en run",
+        ),
     ];
     for (malo, error) in &malos {
         assert_ne!(malo, &texto, "{error}");
@@ -3290,3 +3301,100 @@ fn el_workflow_del_carril_pasa_el_lint() {
         );
     }
 }
+
+/// El check carril falla cerrado (IMP-1 de la ronda 1 de TASK-180a): con
+/// `git`, `tc2` y `gh` de pega, «Carril efectivo» da `success` solo con `tc2`
+/// en `ok`; «Publicar» publica `success` solo si `calcular` acabo bien y dio
+/// `success`, y `publicar` corre siempre (`if: always()`), tambien si
+/// `calcular` cae. Una tarea de la rama que no se lee da rojo (MEN-2).
+#[test]
+fn el_check_carril_falla_cerrado() {
+    let texto = leer(".github/workflows/carril.yml");
+    let raiz = yaml(&texto);
+    let publicar_job = raiz.get("jobs").and_then(|j| j.get("publicar"));
+    assert_eq!(
+        publicar_job.and_then(|j| j.get("if")).and_then(Nodo::texto),
+        Some("always()")
+    );
+    let dir = std::env::temp_dir().join(format!("xtask-carril-{}", std::process::id()));
+    let _ = std::fs::remove_dir_all(&dir);
+    std::fs::create_dir_all(dir.join("base")).unwrap_or_else(|e| panic!("{e}"));
+    let dir_s = dir.to_string_lossy().replace('\\', "/");
+    let efectivo = run_del_paso(&texto, "calcular", "Carril efectivo");
+    let calcular = |json: &str, codigo: u8, rama: &str| -> String {
+        let salida = format!("{dir_s}/salida.txt");
+        let _ = std::fs::remove_file(&salida);
+        let script = format!(
+            "cd '{dir_s}'\ngit() {{ :; }}\ntc2() {{ printf '%s' '{json}'; return {codigo}; }}\n{efectivo}"
+        );
+        let r = bash(
+            &script,
+            &[
+                ("RUNNER_TEMP", dir_s.as_str()),
+                ("GITHUB_OUTPUT", salida.as_str()),
+                ("HEAD_SHA", "abc123"),
+                ("BASE", "develop"),
+                ("RAMA", rama),
+            ],
+        );
+        assert!(r.is_ok(), "{r:?}");
+        std::fs::read_to_string(&salida).unwrap_or_default()
+    };
+    let ok = r#"{"comando":"carril","resultado":"ok","claves":{"carril":"fix","minimo":"fix","declarado":"ninguno","avisos":[]}}"#;
+    let sin_tarea = r#"{"comando":"carril","resultado":"ok","claves":{"carril":"fix","minimo":"fix","declarado":"ninguno","avisos":["tarea-no-leida:no-existe"]}}"#;
+    let rechazada = r#"{"comando":"carril","resultado":"rechazada","claves":{"motivo":"formato"},"diagnostico":"no vale"}"#;
+    let s = calcular(ok, 0, "fix/task-001-x");
+    assert!(
+        s.contains("conclusion=success\n") && s.contains("titulo=carril: fix\n"),
+        "{s}"
+    );
+    let s = calcular(sin_tarea, 0, "otra-rama");
+    assert!(
+        s.contains("conclusion=success\n"),
+        "sin tarea en la rama, el aviso no cuenta: {s}"
+    );
+    let s = calcular(sin_tarea, 0, "fix/task-999-x");
+    assert!(
+        s.contains("conclusion=failure\n"),
+        "tarea de la rama sin leer: {s}"
+    );
+    let s = calcular(rechazada, 3, "fix/task-001-x");
+    assert!(
+        s.contains("conclusion=failure\n") && s.contains("formato: no vale"),
+        "{s}"
+    );
+    let s = calcular("", 101, "fix/task-001-x");
+    assert!(s.contains("conclusion=failure\n"), "{s}");
+
+    let publicar = run_del_paso(&texto, "publicar", "Publicar el check carril");
+    let publica = |resultado: &str, conclusion: &str| {
+        let script = format!("gh() {{ echo \"gh $*\"; }}\n{publicar}");
+        bash(
+            &script,
+            &[
+                ("REPO", "o/r"),
+                ("HEAD_SHA", "abc123"),
+                ("RESULTADO", resultado),
+                ("CONCLUSION", conclusion),
+                ("TITULO", ""),
+                ("RESUMEN", ""),
+                ("EJECUCION", "https://x"),
+            ],
+        )
+    };
+    let r = publica("success", "success");
+    assert!(
+        r.as_ref().is_ok_and(|s| s.contains("conclusion=success")),
+        "{r:?}"
+    );
+    for (resultado, conclusion) in [
+        ("success", "failure"),
+        ("success", ""),
+        ("failure", ""),
+        ("cancelled", "success"),
+    ] {
+        let r = publica(resultado, conclusion);
+        assert!(r.is_err(), "{resultado}/{conclusion}: {r:?}");
+    }
+    let _ = std::fs::remove_dir_all(&dir);
+}
````

## Excluido del diff (8 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff 28aa5f5552f0c34327fc314f84f31ef2c268d8ca..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/00-planificadas/TASK-180b/tarea.md                                                          |   2 +
 tareas/{02-en-curso => 03-en-revision}/TASK-180a/planificacion/brainstorm/peticion-unificador-1.md |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-180a/planificacion/plan-final.md                       |   0
 tareas/03-en-revision/TASK-180a/revision/informe-revision-1-code-quality-reviewer.md               |  67 +++++++++++++
 tareas/03-en-revision/TASK-180a/revision/informe-revision-1-rust-wasm-reviewer.md                  |  64 ++++++++++++
 tareas/03-en-revision/TASK-180a/revision/peticion-revision-1-code-quality-reviewer.md              | 444 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/03-en-revision/TASK-180a/revision/peticion-revision-1-rust-wasm-reviewer.md                 | 500 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/{02-en-curso => 03-en-revision}/TASK-180a/tarea.md                                          |  18 +++-
 8 files changed, 1092 insertions(+), 3 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff 28aa5f5552f0c34327fc314f84f31ef2c268d8ca..HEAD -- ":(literal)crates/tc2/tests/carril.rs"
````

````
crates/tc2/tests/carril.rs | 30 ++++++++++++++++++++++++++++++
 1 file changed, 30 insertions(+)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

