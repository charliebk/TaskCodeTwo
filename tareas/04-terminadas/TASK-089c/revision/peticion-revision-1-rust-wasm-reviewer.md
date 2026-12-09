# Peticion de revision — TASK-089c (ronda 1)

- Tarea: TASK-089c — el acierto en el informe por version (parte c de TASK-089)
- Rama revisada: feature/task-089-f8-6-medicion-del-acierto-de-skills-agen
- Rama base: develop
- Commit revisado (HEAD): 8f45b48a91a61976160bd3416e11509b42e00cf2
- Fecha: 2026-12-09
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-089c (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-089c/tarea.md
- tareas/03-en-revision/TASK-089c/planificacion/
- crates/tc2/src/metricas/acierto.rs
- crates/tc2/src/metricas/mod.rs

## Commits a revisar (git log develop..HEAD)

````
8f45b48a docs(TASK-089c): enlace no ambiguo al modulo fila en acierto
88fe4d4c chore(TASK-089c): autorrevision
baef8181 docs(TASK-089c): --acierto y el bloque del informe en la cabecera de metricas
7aaaf9c5 feat(TASK-089c): bloque de acierto en metricas --informe con las tareas de la version
5387c491 chore(TASK-089c): tarea en curso
ec7d84f1 merge(TASK-089c): develop en feature/task-089-f8-6-medicion-del-acierto-de-skills-agen para seguir con la parte
````

## Diff de tu dominio (2 fichero(s) de 2; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/metricas/acierto.rs b/crates/tc2/src/metricas/acierto.rs
index 3e95c7dc..e2e6c3df 100644
--- a/crates/tc2/src/metricas/acierto.rs
+++ b/crates/tc2/src/metricas/acierto.rs
@@ -11,7 +11,7 @@
 //! `T × (1 + P)` en diseno e implementacion (con `P` de los defectos que
 //! llegaron a la ronda 1). Mayor indice, peor.
 //!
-//! Puro: trabaja sobre lo que [`super::fila`] ya leyo.
+//! Puro: trabaja sobre lo que [`fila`](mod@super::fila) ya leyo.
 
 use std::collections::{BTreeMap, BTreeSet};
 
diff --git a/crates/tc2/src/metricas/mod.rs b/crates/tc2/src/metricas/mod.rs
index 33013fce..c04cc808 100644
--- a/crates/tc2/src/metricas/mod.rs
+++ b/crates/tc2/src/metricas/mod.rs
@@ -18,7 +18,12 @@
 //! - `--informe X.Y.Z` (F8-3, [`informe`](mod@informe)): en vez de las tablas,
 //!   la version frente a la anterior, con `version=`, `anterior=` y las dos
 //!   auditorias en la linea y una tabla por proyecto; con `--json`, el
-//!   hermano `informe`. Incompatible con `--por-version`.
+//!   hermano `informe`. Incompatible con `--por-version`. Lleva el bloque de
+//!   acierto de las tareas de esa version (TASK-089c).
+//! - `--acierto` (F8-6, [`acierto`]): `peor=` y `escapados=` en la linea y,
+//!   detras, que skill, agente, modelo o revisora rinde peor para su coste;
+//!   con `--json`, el hermano `acierto`. Incompatible con `--por-version` y
+//!   `--informe`.
 
 pub mod acierto;
 pub mod agregado;
@@ -228,7 +233,8 @@ pub fn orden(args: &[String], json: bool, idioma: Idioma, dir: &Path, g: &Git) -
     }
     if let Some(v) = o.informe.as_deref() {
         let informes = informes_de(&filas, &proyectos, &raices, v, &ci_tareas, &sin_leer);
-        return salida_informe(i, v, &informes, json, idioma);
+        let de_version = de_version(&filas, v);
+        return salida_informe(i, v, &informes, &de_version, json, idioma);
     }
     if o.acierto {
         return salida_acierto(i, &filas, &ci_tareas, &ci_repos, json, idioma);
@@ -305,11 +311,24 @@ fn informes_de(
         .collect()
 }
 
+/// Las filas que cierran en `version`: el bloque de acierto del informe no
+/// ve las de otras versiones (TASK-089c).
+fn de_version(filas: &[Fila], version: &str) -> Vec<Fila> {
+    filas
+        .iter()
+        .filter(|f| f.version_cierre.as_deref() == Some(version))
+        .cloned()
+        .collect()
+}
+
 /// La salida de `--informe`: rechazada si ningun proyecto tiene la version.
+/// Lleva el bloque de acierto (TASK-089c) de `de_version`, las tareas que
+/// cierran en esa version.
 fn salida_informe(
     i: Informe,
     version: &str,
     informes: &[(String, informe::InformeVersion)],
+    de_version: &[Fila],
     json: bool,
     idioma: Idioma,
 ) -> Salida {
@@ -338,6 +357,7 @@ fn salida_informe(
             "auditoria-externa",
             lista(&|x| x.auditorias.externa.clave().to_owned()),
         );
+    let (i, acierto, tabla_acierto) = bloque_acierto(i, de_version, idioma);
     if json {
         let mut s = i.salida_en(true, idioma);
         if let Ok(Value::Object(mut raiz)) = serde_json::from_str::<Value>(&i.json_en(idioma)) {
@@ -345,12 +365,15 @@ fn salida_informe(
                 "informe".to_owned(),
                 Value::Array(informes.iter().map(informe_json).collect()),
             );
+            raiz.insert("acierto".to_owned(), acierto);
             s.stdout = format!("{}\n", Value::Object(raiz));
         }
         return s;
     }
     let mut s = i.salida_en(false, idioma);
     s.stdout.push_str(&tabla_informe(informes, idioma));
+    s.stdout.push('\n');
+    s.stdout.push_str(&tabla_acierto);
     s
 }
 
@@ -589,46 +612,37 @@ fn peor_de(conjuntos: &[acierto::Conjunto]) -> Vec<String> {
     ]
 }
 
-/// La salida de `--acierto` (F8-6).
-fn salida_acierto(
-    i: Informe,
-    filas: &[Fila],
-    ci_tareas: &[CiTarea],
-    ci_repos: &[CiRepo],
-    json: bool,
-    idioma: Idioma,
-) -> Salida {
+/// El bloque de acierto (F8-6) de `filas`, comun a `--acierto` y a
+/// `--informe`: la linea gana `peor=` y `escapados=`, y se devuelven el JSON
+/// (`conjuntos`, `escapados`, `nota`) y las tablas con la nota.
+fn bloque_acierto(i: Informe, filas: &[Fila], idioma: Idioma) -> (Informe, Value, String) {
     let conjuntos = acierto::medir(filas);
     let (total, tareas) = acierto::escapados_de(filas);
     let i = i
         .con_lista("peor", peor_de(&conjuntos))
         .con("escapados", total.to_string());
     let nota = Mensaje::nuevo(&txt::NOTA_ACIERTO).texto(idioma);
-    if json {
-        let datos = json!({
-            "conjuntos": conjuntos.iter().map(|c| json!({
-                "dimension": c.dimension,
-                "rol": c.rol,
-                "estrato": c.estrato,
-                "veredicto": c.veredicto.texto(),
-                "peor": c.veredicto.peor(),
-                "grupos": c.grupos.iter().map(|g| json!({
-                    "valor": g.valor,
-                    "n": g.n,
-                    "tokens_medios": g.tokens_medios,
-                    "puntos_medios": g.puntos_medios,
-                    "indice": g.indice,
-                })).collect::<Vec<_>>(),
+    let datos = json!({
+        "conjuntos": conjuntos.iter().map(|c| json!({
+            "dimension": c.dimension,
+            "rol": c.rol,
+            "estrato": c.estrato,
+            "veredicto": c.veredicto.texto(),
+            "peor": c.veredicto.peor(),
+            "grupos": c.grupos.iter().map(|g| json!({
+                "valor": g.valor,
+                "n": g.n,
+                "tokens_medios": g.tokens_medios,
+                "puntos_medios": g.puntos_medios,
+                "indice": g.indice,
             })).collect::<Vec<_>>(),
-            "escapados": {
-                "total": total,
-                "tareas": tareas.iter().map(|(p, id, n)| json!({"proyecto": p, "id": id, "escapados": n})).collect::<Vec<_>>(),
-            },
-            "nota": nota,
-        });
-        return con_datos_y_ci(&i, idioma, ("acierto", datos), ci_json(ci_tareas, ci_repos));
-    }
-    let mut s = i.salida_en(false, idioma);
+        })).collect::<Vec<_>>(),
+        "escapados": {
+            "total": total,
+            "tareas": tareas.iter().map(|(p, id, n)| json!({"proyecto": p, "id": id, "escapados": n})).collect::<Vec<_>>(),
+        },
+        "nota": nota,
+    });
     let mut t = format!(
         "{}\n|{}\n",
         Mensaje::nuevo(&txt::CABECERA_ACIERTO).texto(idioma),
@@ -674,7 +688,24 @@ fn salida_acierto(
     }
     t.push_str(&nota);
     t.push('\n');
-    s.stdout.push_str(&t);
+    (i, datos, t)
+}
+
+/// La salida de `--acierto` (F8-6).
+fn salida_acierto(
+    i: Informe,
+    filas: &[Fila],
+    ci_tareas: &[CiTarea],
+    ci_repos: &[CiRepo],
+    json: bool,
+    idioma: Idioma,
+) -> Salida {
+    let (i, datos, tabla) = bloque_acierto(i, filas, idioma);
+    if json {
+        return con_datos_y_ci(&i, idioma, ("acierto", datos), ci_json(ci_tareas, ci_repos));
+    }
+    let mut s = i.salida_en(false, idioma);
+    s.stdout.push_str(&tabla);
     s
 }
 
@@ -1047,8 +1078,13 @@ mod tests {
             informe::Auditoria::Presente("AUDITORIA-v1.1.0-2026-12-07.md".to_owned())
         );
         let base = || Informe::nuevo(NOMBRE, Resultado::Ok);
-        let texto = salida_informe(base(), "1.1.0", &informes, false, Idioma::Es).stdout;
+        let de = de_version(&filas, "1.1.0");
+        let texto = salida_informe(base(), "1.1.0", &informes, &de, false, Idioma::Es).stdout;
         for esperado in [
+            // TASK-089c: el bloque de acierto, con una sola tarea sin culpable.
+            "peor=sin-datos-suficientes escapados=0",
+            "| dimension | rol | estrato | peor | veredicto |",
+            "no el usado",
             "anterior=1.0.0",
             "auditoria-interna=presente",
             "auditoria-externa=no-aplica",
@@ -1057,8 +1093,11 @@ mod tests {
         ] {
             assert!(texto.contains(esperado), "{esperado:?} en {texto}");
         }
-        let json = salida_informe(base(), "1.1.0", &informes, true, Idioma::Es).stdout;
+        let json = salida_informe(base(), "1.1.0", &informes, &de, true, Idioma::Es).stdout;
         let v: Value = serde_json::from_str(&json)?;
+        assert_eq!(v["claves"]["peor"], json!(["sin-datos-suficientes"]));
+        assert!(v["acierto"]["conjuntos"].is_array(), "{json}");
+        assert_eq!(v["acierto"]["escapados"]["total"], 0);
         let plan = v["informe"][0]["cifras"]
             .as_array()
             .and_then(|a| {
@@ -1077,7 +1116,7 @@ mod tests {
             v["informe"][0]["auditorias"]["interna"]["estado"],
             "presente"
         );
-        let ninguno = salida_informe(base(), "9.9.9", &[], false, Idioma::Es);
+        let ninguno = salida_informe(base(), "9.9.9", &[], &[], false, Idioma::Es);
         assert!(
             ninguno.stdout.contains("motivo=version-sin-tareas"),
             "{}",
@@ -1086,6 +1125,35 @@ mod tests {
         Ok(())
     }
 
+    /// TASK-089c, criterio 1: el bloque de acierto del informe se calcula
+    /// solo con las tareas de esa version. En 1.1.0 sonnet rinde peor con
+    /// diferencia clara; las de 1.0.0, que lo darian al reves, no cuentan.
+    #[test]
+    fn acierto_del_informe_solo_con_su_version() {
+        let tarea = |id: String, v: &str, modelo: &str, t: u64| {
+            let mut f = fila::fila_vacia("p", &id, "terminada", [None, None, Some(t), None, None]);
+            f.version_cierre = Some(v.to_owned());
+            f.acierto.eleccion[2].modelo = Some(modelo.to_owned());
+            f.acierto.hallazgos = Some(Vec::new());
+            f
+        };
+        let mut filas = Vec::new();
+        for k in 0..3 {
+            filas.push(tarea(format!("A{k}"), "1.1.0", "opus", 100));
+            filas.push(tarea(format!("B{k}"), "1.1.0", "sonnet", 400));
+            filas.push(tarea(format!("C{k}"), "1.0.0", "opus", 9_000));
+        }
+        let base = Informe::nuevo(NOMBRE, Resultado::Ok);
+        let (i, datos, _) = bloque_acierto(base, &de_version(&filas, "1.1.0"), Idioma::Es);
+        let linea = i.salida_en(false, Idioma::Es).stdout;
+        assert!(linea.contains("peor=modelo:sonnet:revision:-"), "{linea}");
+        let opus = datos["conjuntos"][0]["grupos"]
+            .as_array()
+            .and_then(|g| g.iter().find(|x| x["valor"] == "opus"))
+            .map(|x| (x["n"].clone(), x["tokens_medios"].clone()));
+        assert_eq!(opus, Some((json!(3), json!(100.0))));
+    }
+
     #[test]
     fn formatos_de_celda() {
         assert_eq!(decimal(2.62), "2,62");
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-089c/planificacion/brainstorm/peticion-plan-1.md | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-089c/planificacion/plan-final.md                 | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-089c/tarea.md                                    | 9 ++++++++-
 3 files changed, 8 insertions(+), 1 deletion(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

