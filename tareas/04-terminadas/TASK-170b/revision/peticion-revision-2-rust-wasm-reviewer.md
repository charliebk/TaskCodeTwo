# Peticion de revision — TASK-170b (ronda 2)

- Tarea: TASK-170b — autorrevision 4D exigida en review y Disfraz mas estricto (parte b de TASK-170)
- Rama revisada: feature/task-170-f7-5-regla-4d-preventiva-en-todo-el-cicl
- Rama base: develop
- Commit revisado (HEAD): 420551e4c976c03f5a75033212d5a9b2047699bf
- Fecha: 2026-12-02
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-170b (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde f3cb0d2c15da377c95af335e1f74f7f14afacfc1 (el commit revisado en la ronda anterior)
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

- tareas/03-en-revision/TASK-170b/tarea.md
- tareas/03-en-revision/TASK-170b/planificacion/
- crates/tc2/src/tarea/cuerpo.rs
- docs/adr/F1-9-formato-de-tarea-plan-y-especificacion.md

## Hallazgos de la ronda 1 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

Tus 1 hallazgo(s) MENOR de la ronda 1 no estan en la tabla: los comprueba quien coordina. No los revises de nuevo, ni el resto de la rama.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/tarea/cuerpo.rs:437 | informe-revision-1-rust-wasm-reviewer.md |

## Commits a revisar (git log f3cb0d2c15da377c95af335e1f74f7f14afacfc1..HEAD)

````
420551e4 docs(TASK-170b): estados de la ronda 1 y autorrevision de la correccion
821c56d1 fix(TASK-170b): la linea 4D admite singular, menores y N sin signo
58c143f2 chore(TASK-170b): peticion de revision ronda 1
````

## Diff desde la ronda anterior (git diff f3cb0d2c15da377c95af335e1f74f7f14afacfc1..HEAD)

````diff
diff --git a/crates/tc2/src/tarea/cuerpo.rs b/crates/tc2/src/tarea/cuerpo.rs
index a82821e8..e96e2a86 100644
--- a/crates/tc2/src/tarea/cuerpo.rs
+++ b/crates/tc2/src/tarea/cuerpo.rs
@@ -304,8 +304,9 @@ impl Cuerpo {
     }
 
     /// La ultima linea 4D de `## Autorrevision` (TASK-170b, adenda a F1-9):
-    /// `- 4D — <sha>: ... N tests mutados` o `- 4D ronda K — <sha>: ...`,
-    /// con el sha en hex minusculas (7 a 64) y N >= 0. Sin seccion o sin
+    /// `- 4D — <sha>: ... N tests mutados` (o `1 test mutado`),
+    /// `- 4D ronda K — <sha>: ...` o `- 4D menores — <sha>: ...`, con el sha
+    /// en hex minusculas (7 a 64) y N entero sin signo. Sin seccion o sin
     /// ninguna linea `- 4D`, `Ok(None)`; si la ultima esta mal formada,
     /// `Err` con esa linea (quien la exige falla cerrado).
     pub fn autorrevision_4d(&self) -> Result<Option<Autorrevision4d>, String> {
@@ -433,8 +434,11 @@ const AUTORREVISION: &str = "Autorrevision";
 const LINEA_4D: &str = "- 4D";
 /// Separador entre la cabecera de la linea 4D y su sha.
 const GUION_4D: &str = " — ";
-/// Lo que sigue al numero de tests mutados en la linea 4D.
-const TESTS_MUTADOS: &str = " tests mutados";
+/// Lo que sigue al numero de tests mutados en la linea 4D, en plural y en
+/// singular (`1 test mutado`).
+const TESTS_MUTADOS: [&str; 2] = [" tests mutados", " test mutado"];
+/// Cabecera de la linea 4D del ciclo corto de menores (`- 4D menores — `).
+const MENORES_4D: &str = " menores";
 
 /// La autorrevision 4D anotada en `## Autorrevision` (TASK-170b): el sha de
 /// la rama que se reviso, cuantos tests se mutaron y la ronda, si la hay.
@@ -444,7 +448,7 @@ pub struct Autorrevision4d {
     pub sha: String,
     /// N de `N tests mutados` (0 vale: tarea sin tests nuevos).
     pub mutados: u32,
-    /// K de `- 4D ronda K`; `None` en la primera.
+    /// K de `- 4D ronda K`; `None` en la primera y en la de menores.
     pub ronda: Option<u32>,
 }
 
@@ -462,21 +466,20 @@ fn leer_linea_4d(linea: &str) -> Option<Autorrevision4d> {
     let (cabecera, resto) = linea.strip_prefix(LINEA_4D)?.split_once(GUION_4D)?;
     let ronda = match cabecera.strip_prefix(" ronda ") {
         Some(k) => Some(numero(k)?),
-        None if cabecera.is_empty() => None,
+        None if cabecera.is_empty() || cabecera == MENORES_4D => None,
         None => return None,
     };
     let (sha, detalle) = resto.split_once(':')?;
     if !(7..=64).contains(&sha.len()) || !distribucion::hex_minuscula(sha) {
         return None;
     }
-    let antes = &detalle[..detalle.find(TESTS_MUTADOS)?];
+    let fin = TESTS_MUTADOS.iter().filter_map(|t| detalle.find(t)).min()?;
+    let antes = &detalle[..fin];
     let cifras = antes.len() - antes.trim_end_matches(|c: char| c.is_ascii_digit()).len();
     let (previo, n) = antes.split_at(antes.len() - cifras);
-    if previo
-        .chars()
-        .next_back()
-        .is_some_and(char::is_alphanumeric)
-    {
+    // N entero sin signo y suelto: detras de un espacio (o al inicio), no
+    // de `-`, `.` ni de una letra
+    if !(previo.is_empty() || previo.ends_with(' ')) {
         return None;
     }
     Some(Autorrevision4d {
@@ -873,4 +876,39 @@ mod tests {
         assert_eq!(leer("- otra cosa").autorrevision_4d(), Ok(None));
         assert_eq!(Cuerpo::plantilla().autorrevision_4d(), Ok(None));
     }
+
+    /// TASK-170b, ronda 1: formas reales de las lineas 4D del repo (singular,
+    /// ciclo corto de menores, texto entre el sha y N) y N con signo,
+    /// decimal o pegado a una letra rechazados.
+    #[test]
+    fn autorrevision_4d_lee_las_formas_reales() {
+        let leer = |t: &str| {
+            Cuerpo::leer(&format!("## Autorrevision\n\n{t}\n## Transiciones\n"))
+                .autorrevision_4d()
+                .map(|a| a.map(|a| (a.sha, a.mutados, a.ronda)))
+        };
+        let real = |sha: &str, n: u32, ronda: Option<u32>| Ok(Some((sha.to_owned(), n, ronda)));
+        assert_eq!(
+            leer(
+                "- 4D ronda 2 — 32bf36c7: usos buscados (DIRECTORIOS_SECRETO solo en es_secreto), 1 test mutado (raiz nunca, rojo)"
+            ),
+            real("32bf36c7", 1, Some(2))
+        );
+        assert_eq!(
+            leer("- 4D menores — 0281794: usos buscados, 0 tests mutados (solo doc)"),
+            real("0281794", 0, None)
+        );
+        assert_eq!(
+            leer("- 4D — e3a242bb: usos buscados, 5 tests mutados, los 5 en rojo"),
+            real("e3a242bb", 5, None)
+        );
+        for mala in [
+            "- 4D — e3a242bb: usos buscados, -3 tests mutados",
+            "- 4D — e3a242bb: usos buscados, 1.5 tests mutados",
+            "- 4D — e3a242bb: usos buscados, x5 tests mutados",
+            "- 4D otra — e3a242bb: 2 tests mutados",
+        ] {
+            assert_eq!(leer(mala), Err(mala.to_owned()));
+        }
+    }
 }
diff --git a/docs/adr/F1-9-formato-de-tarea-plan-y-especificacion.md b/docs/adr/F1-9-formato-de-tarea-plan-y-especificacion.md
index 09a899af..c648128a 100644
--- a/docs/adr/F1-9-formato-de-tarea-plan-y-especificacion.md
+++ b/docs/adr/F1-9-formato-de-tarea-plan-y-especificacion.md
@@ -588,10 +588,13 @@ Sin claves ni estados nuevos. `## Autorrevision` deja de ser opcional
   que no es semver, no se exige: la columna `version` mezcla la de taskctl
   y la de `tc2`, y un umbral `0.x` bloquearía las tareas de taskctl.
 - **Formato**: la última línea que empieza por `- 4D` de la sección manda;
-  tiene que ser `- 4D — <sha>: ... N tests mutados` o
-  `- 4D ronda K — <sha>: ... N tests mutados`, con `<sha>` en hexadecimal
-  minúscula de 7 a 64 cifras y `N` un entero sin signo; `N = 0` vale (una
-  tarea sin tests nuevos). Sin la línea, o si la última está mal formada,
+  tiene que ser `- 4D — <sha>: ... N tests mutados`,
+  `- 4D ronda K — <sha>: ... N tests mutados` o
+  `- 4D menores — <sha>: ... N tests mutados` (ciclo corto), con `<sha>` en
+  hexadecimal minúscula de 7 a 64 cifras y `N` un entero sin signo suelto
+  (detrás de un espacio: `-3`, `1.5` o `x5` no valen); el singular
+  `1 test mutado` vale igual que el plural; `N = 0` vale (una tarea sin
+  tests nuevos). Sin la línea, o si la última está mal formada,
   `review` rechaza con `motivo=sin-autorrevision-4d` antes de empujar.
 - **El sha es de la rama**: tiene que existir, ser ancestro de la rama
   local de la tarea (no igual a su último commit: anotar la línea crea
````

## Excluido del diff (7 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff f3cb0d2c15da377c95af335e1f74f7f14afacfc1..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{02-en-curso => 03-en-revision}/TASK-170b/planificacion/brainstorm/peticion-plan-1.md |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-170b/planificacion/plan-final.md                 |   0
 tareas/03-en-revision/TASK-170b/revision/informe-revision-1-code-quality-reviewer.md         |  49 +++++++
 tareas/03-en-revision/TASK-170b/revision/informe-revision-1-rust-wasm-reviewer.md            |  58 ++++++++
 tareas/03-en-revision/TASK-170b/revision/peticion-revision-1-code-quality-reviewer.md        | 165 +++++++++++++++++++++++
 tareas/03-en-revision/TASK-170b/revision/peticion-revision-1-rust-wasm-reviewer.md           | 720 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/{02-en-curso => 03-en-revision}/TASK-170b/tarea.md                                    |  15 ++-
 7 files changed, 1004 insertions(+), 3 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

