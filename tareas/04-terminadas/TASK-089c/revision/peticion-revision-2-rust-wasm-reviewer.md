# Peticion de revision — TASK-089c (ronda 2)

- Tarea: TASK-089c — el acierto en el informe por version (parte c de TASK-089)
- Rama revisada: feature/task-089-f8-6-medicion-del-acierto-de-skills-agen
- Rama base: develop
- Commit revisado (HEAD): 920a7af0c32431e8f5e637a3e33b7a615a1d9ae9
- Fecha: 2026-12-09
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-089c (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde 8f45b48a91a61976160bd3416e11509b42e00cf2 (el commit revisado en la ronda anterior)
- Alcance: verificacion acotada al diff de las correcciones (motivo: la ronda anterior pidio cambios (3 hallazgo(s)))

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

- tareas/03-en-revision/TASK-089c/tarea.md
- tareas/03-en-revision/TASK-089c/planificacion/
- crates/tc2/src/metricas/mod.rs

## Hallazgos de la ronda 1 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

Tus 1 hallazgo(s) MENOR de la ronda 1 no estan en la tabla: los comprueba quien coordina. No los revises de nuevo, ni el resto de la rama.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido |  | informe-revision-1-rust-wasm-reviewer.md |

## Commits a revisar (git log 8f45b48a91a61976160bd3416e11509b42e00cf2..HEAD)

````
920a7af0 chore(TASK-089c): estado de los hallazgos de la ronda 1 y autorrevision
fa75fad2 fix(TASK-089c): el filtro de version dentro de salida_informe y test con escapados
91933e7c chore(TASK-089c): peticion de revision ronda 1
````

## Diff desde la ronda anterior (git diff 8f45b48a91a61976160bd3416e11509b42e00cf2..HEAD)

````diff
diff --git a/crates/tc2/src/metricas/mod.rs b/crates/tc2/src/metricas/mod.rs
index c04cc808..5ed2866f 100644
--- a/crates/tc2/src/metricas/mod.rs
+++ b/crates/tc2/src/metricas/mod.rs
@@ -233,8 +233,7 @@ pub fn orden(args: &[String], json: bool, idioma: Idioma, dir: &Path, g: &Git) -
     }
     if let Some(v) = o.informe.as_deref() {
         let informes = informes_de(&filas, &proyectos, &raices, v, &ci_tareas, &sin_leer);
-        let de_version = de_version(&filas, v);
-        return salida_informe(i, v, &informes, &de_version, json, idioma);
+        return salida_informe(i, v, &informes, &filas, json, idioma);
     }
     if o.acierto {
         return salida_acierto(i, &filas, &ci_tareas, &ci_repos, json, idioma);
@@ -322,13 +321,13 @@ fn de_version(filas: &[Fila], version: &str) -> Vec<Fila> {
 }
 
 /// La salida de `--informe`: rechazada si ningun proyecto tiene la version.
-/// Lleva el bloque de acierto (TASK-089c) de `de_version`, las tareas que
+/// Lleva el bloque de acierto (TASK-089c) de las tareas de `filas` que
 /// cierran en esa version.
 fn salida_informe(
     i: Informe,
     version: &str,
     informes: &[(String, informe::InformeVersion)],
-    de_version: &[Fila],
+    filas: &[Fila],
     json: bool,
     idioma: Idioma,
 ) -> Salida {
@@ -357,7 +356,7 @@ fn salida_informe(
             "auditoria-externa",
             lista(&|x| x.auditorias.externa.clave().to_owned()),
         );
-    let (i, acierto, tabla_acierto) = bloque_acierto(i, de_version, idioma);
+    let (i, acierto, tabla_acierto) = bloque_acierto(i, &de_version(filas, version), idioma);
     if json {
         let mut s = i.salida_en(true, idioma);
         if let Ok(Value::Object(mut raiz)) = serde_json::from_str::<Value>(&i.json_en(idioma)) {
@@ -1078,8 +1077,7 @@ mod tests {
             informe::Auditoria::Presente("AUDITORIA-v1.1.0-2026-12-07.md".to_owned())
         );
         let base = || Informe::nuevo(NOMBRE, Resultado::Ok);
-        let de = de_version(&filas, "1.1.0");
-        let texto = salida_informe(base(), "1.1.0", &informes, &de, false, Idioma::Es).stdout;
+        let texto = salida_informe(base(), "1.1.0", &informes, &filas, false, Idioma::Es).stdout;
         for esperado in [
             // TASK-089c: el bloque de acierto, con una sola tarea sin culpable.
             "peor=sin-datos-suficientes escapados=0",
@@ -1093,7 +1091,7 @@ mod tests {
         ] {
             assert!(texto.contains(esperado), "{esperado:?} en {texto}");
         }
-        let json = salida_informe(base(), "1.1.0", &informes, &de, true, Idioma::Es).stdout;
+        let json = salida_informe(base(), "1.1.0", &informes, &filas, true, Idioma::Es).stdout;
         let v: Value = serde_json::from_str(&json)?;
         assert_eq!(v["claves"]["peor"], json!(["sin-datos-suficientes"]));
         assert!(v["acierto"]["conjuntos"].is_array(), "{json}");
@@ -1125,33 +1123,50 @@ mod tests {
         Ok(())
     }
 
-    /// TASK-089c, criterio 1: el bloque de acierto del informe se calcula
-    /// solo con las tareas de esa version. En 1.1.0 sonnet rinde peor con
-    /// diferencia clara; las de 1.0.0, que lo darian al reves, no cuentan.
+    /// TASK-089c, criterio 1 (IMP-1 y MEN-1 de la ronda 1): `salida_informe`
+    /// recibe las tareas de todas las versiones y su bloque de acierto solo
+    /// ve las de la del informe. En 1.1.0 sonnet rinde peor con diferencia
+    /// clara; las de 1.0.0, que lo darian al reves, no cuentan, ni sus
+    /// escapados.
     #[test]
-    fn acierto_del_informe_solo_con_su_version() {
-        let tarea = |id: String, v: &str, modelo: &str, t: u64| {
+    fn acierto_del_informe_solo_con_su_version() -> Result<(), serde_json::Error> {
+        let tarea = |id: String, v: &str, modelo: &str, t: u64, escapados: u32| {
             let mut f = fila::fila_vacia("p", &id, "terminada", [None, None, Some(t), None, None]);
             f.version_cierre = Some(v.to_owned());
             f.acierto.eleccion[2].modelo = Some(modelo.to_owned());
             f.acierto.hallazgos = Some(Vec::new());
+            f.acierto.escapados = Some(escapados);
             f
         };
         let mut filas = Vec::new();
         for k in 0..3 {
-            filas.push(tarea(format!("A{k}"), "1.1.0", "opus", 100));
-            filas.push(tarea(format!("B{k}"), "1.1.0", "sonnet", 400));
-            filas.push(tarea(format!("C{k}"), "1.0.0", "opus", 9_000));
+            filas.push(tarea(format!("A{k}"), "1.1.0", "opus", 100, 0));
+            filas.push(tarea(format!("B{k}"), "1.1.0", "sonnet", 400, k));
+            filas.push(tarea(format!("C{k}"), "1.0.0", "opus", 9_000, 5));
         }
-        let base = Informe::nuevo(NOMBRE, Resultado::Ok);
-        let (i, datos, _) = bloque_acierto(base, &de_version(&filas, "1.1.0"), Idioma::Es);
-        let linea = i.salida_en(false, Idioma::Es).stdout;
-        assert!(linea.contains("peor=modelo:sonnet:revision:-"), "{linea}");
-        let opus = datos["conjuntos"][0]["grupos"]
+        let informes = informes_de(
+            &filas,
+            &["p".to_owned()],
+            &[PathBuf::from("no-existe")],
+            "1.1.0",
+            &[],
+            &[],
+        );
+        let base = || Informe::nuevo(NOMBRE, Resultado::Ok);
+        let texto = salida_informe(base(), "1.1.0", &informes, &filas, false, Idioma::Es).stdout;
+        assert!(
+            texto.contains("peor=modelo:sonnet:revision:- escapados=3"),
+            "{texto}"
+        );
+        let json = salida_informe(base(), "1.1.0", &informes, &filas, true, Idioma::Es).stdout;
+        let v: Value = serde_json::from_str(&json)?;
+        let opus = v["acierto"]["conjuntos"][0]["grupos"]
             .as_array()
             .and_then(|g| g.iter().find(|x| x["valor"] == "opus"))
             .map(|x| (x["n"].clone(), x["tokens_medios"].clone()));
         assert_eq!(opus, Some((json!(3), json!(100.0))));
+        assert_eq!(v["acierto"]["escapados"]["total"], 3);
+        Ok(())
     }
 
     #[test]
````

## Excluido del diff (5 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff 8f45b48a91a61976160bd3416e11509b42e00cf2..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{02-en-curso => 03-en-revision}/TASK-089c/planificacion/brainstorm/peticion-plan-1.md |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-089c/planificacion/plan-final.md                 |   0
 tareas/03-en-revision/TASK-089c/revision/informe-revision-1-rust-wasm-reviewer.md            |  51 +++++++++++++++
 tareas/03-en-revision/TASK-089c/revision/peticion-revision-1-rust-wasm-reviewer.md           | 336 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/{02-en-curso => 03-en-revision}/TASK-089c/tarea.md                                    |  17 ++++-
 5 files changed, 401 insertions(+), 3 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

