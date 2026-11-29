# Peticion de revision — TASK-169 (ronda 1)

- Tarea: TASK-169 — Regla 4D: Menores de documentacion, tests y fixtures
- Rama revisada: fix/task-169-regla-4d-menores-de-documentacion-tests
- Rama base: develop
- Commit revisado (HEAD): 1a65fcc427f7df776d7028248866ff862bd2aef8
- Fecha: 2026-11-29
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-169 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-169/tarea.md
- tareas/03-en-revision/TASK-169/planificacion/
- crates/tc2/src/ciclo/mod.rs
- crates/tc2/src/i18n/catalogo/plataforma.rs
- crates/tc2/src/i18n/mod.rs
- crates/tc2/src/roadmap/mod.rs
- crates/tc2/src/tarea/modelo.rs
- crates/tc2/tests/config.rs
- crates/tc2/tests/estimacion.rs
- crates/tc2/tests/hallazgos.rs
- crates/tc2/tests/revision.rs
- crates/tc2/tests/roadmap.rs
- crates/tc2/tests/seleccion.rs

## Commits a revisar (git log develop..HEAD)

````
1a65fcc chore(TASK-169): resultado y autorrevision
267185f fix(TASK-169): 4D-113 4D-114 fixtures recortados a lo que se lee
657f9e3 fix(TASK-169): 4D-108 4D-109 4D-110 tests en su sitio y sin bloques repetidos
8c51d9a fix(TASK-169): 4D-111 4D-112 cierres simplificados en escribir y roadmap
29d1c78 fix(TASK-169): 4D-105 4D-106 4D-107 textos de la 0.16 y fases viejas
3429a1d chore(TASK-169): tarea en curso
````

## Diff de tu dominio (11 fichero(s) de 24; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/ciclo/mod.rs b/crates/tc2/src/ciclo/mod.rs
index be09474..4c47dda 100644
--- a/crates/tc2/src/ciclo/mod.rs
+++ b/crates/tc2/src/ciclo/mod.rs
@@ -481,48 +481,6 @@ mod tests {
         Ok(())
     }
 
-    /// A8-10: la politica comun de `plan` y de `liberar`: sin configuracion
-    /// en la base, el suelo; con una que no vale, su rechazo a nombre de la
-    /// orden que la pidio.
-    #[test]
-    fn config_de_la_base_o_suelo_a_nombre_de_la_orden() -> R<()> {
-        let Repo {
-            _borrar,
-            raiz,
-            clon,
-            git: g,
-        } = repo_con_remoto(
-            "ciclo-suelo",
-            &[(
-                "README.md",
-                "linea 1
-",
-            )],
-            &[],
-        )?;
-        assert_eq!(
-            crate::config::de_base_o_suelo(&g, &clon, "plan").map_err(|i| i.linea()),
-            Ok(crate::config::Config::suelo())
-        );
-        std::fs::create_dir_all(clon.join(".taskcode"))?;
-        std::fs::write(
-            clon.join(crate::config::RUTA),
-            "---
-formato: 9
-",
-        )?;
-        sh(&raiz, &clon, &["add", "."])?;
-        sh(&raiz, &clon, &["commit", "-q", "-m", "config"])?;
-        sh(&raiz, &clon, &["push", "-q", "origin", "develop"])?;
-        sh(&raiz, &clon, &["fetch", "-q", "origin"])?;
-        let i = crate::config::de_base_o_suelo(&g, &clon, "plan")
-            .err()
-            .ok_or("acepto formato 9")?;
-        assert_eq!(i.comando, "plan", "{}", i.linea());
-        assert_eq!(i.resultado, Resultado::Rechazada, "{}", i.linea());
-        Ok(())
-    }
-
     /// M-4 de la ronda 1: sin configuracion, el umbral de por defecto; con
     /// una que no vale, el rechazo de la configuracion a nombre de la orden
     /// (no el de por defecto en silencio); con una valida, su valor.
diff --git a/crates/tc2/src/i18n/catalogo/plataforma.rs b/crates/tc2/src/i18n/catalogo/plataforma.rs
index ae38690..b577ada 100644
--- a/crates/tc2/src/i18n/catalogo/plataforma.rs
+++ b/crates/tc2/src/i18n/catalogo/plataforma.rs
@@ -205,8 +205,8 @@ crate::i18n::textos! {
         en: "GitLab does not enforce approvals in this project: create an approval rule with at least one approval (requires Premium or Ultimate) or remove the guarantee from the policy",
     }
     ARREGLO_RAMA_PROTEGIDA_GITLAB {
-        es: "la rama destino no esta protegida con merge solo para Maintainers y sin force-push: protegela (taskctl setup lo propone)",
-        en: "the target branch is not protected with merge only for Maintainers and no force-push: protect it (taskctl setup proposes it)",
+        es: "la rama destino no esta protegida con merge solo para Maintainers y sin force-push: protegela (tc2 init --aplicar-puertas la protege)",
+        en: "the target branch is not protected with merge only for Maintainers and no force-push: protect it (tc2 init --aplicar-puertas protects it)",
     }
 
     // --- Puertas (puertas.rs) ---
diff --git a/crates/tc2/src/i18n/mod.rs b/crates/tc2/src/i18n/mod.rs
index db7d94d..052a967 100644
--- a/crates/tc2/src/i18n/mod.rs
+++ b/crates/tc2/src/i18n/mod.rs
@@ -366,4 +366,20 @@ mod tests {
         }
         assert!(total > 1, "el catalogo esta vacio");
     }
+
+    /// 4D-107: los mensajes remiten a ordenes de `tc2`, no a las de la 0.16;
+    /// la rama protegida de GitLab la pone `tc2 init --aplicar-puertas`.
+    #[test]
+    fn catalogo_sin_ordenes_de_taskctl() {
+        for t in catalogo::todos() {
+            assert!(
+                !t.es.contains("taskctl") && !t.en.contains("taskctl"),
+                "{}: remite a taskctl",
+                t.clave
+            );
+        }
+        let t = &catalogo::plataforma::ARREGLO_RAMA_PROTEGIDA_GITLAB;
+        assert!(t.es.contains("tc2 init --aplicar-puertas"), "{}", t.es);
+        assert!(t.en.contains("tc2 init --aplicar-puertas"), "{}", t.en);
+    }
 }
diff --git a/crates/tc2/src/roadmap/mod.rs b/crates/tc2/src/roadmap/mod.rs
index a710c36..440ceb8 100644
--- a/crates/tc2/src/roadmap/mod.rs
+++ b/crates/tc2/src/roadmap/mod.rs
@@ -149,6 +149,11 @@ fn roto(donde: &str, motivo: &str) -> Fallo {
     )
 }
 
+/// El informe de una zona rota: [`roto`] con su `roto=<motivo>`.
+fn informe_roto(donde: &str, motivo: &str) -> Informe {
+    roto(donde, motivo).informe(NOMBRE).con("roto", motivo)
+}
+
 /// La zona manual de un ROADMAP para comparar ediciones: la zona; sin zona,
 /// ninguna; rota, el texto entero (cualquier cambio cuenta).
 fn zona_de(texto: &str) -> Option<String> {
@@ -362,10 +367,7 @@ fn imprimir(g: &Git, dir: &Path, ahora: u64) -> Result<(String, Informe, Frescur
 
 fn zona_rota(s: &Situacion, commit: &str) -> Informe {
     let motivo = s.roadmap_roto().map_or("", zona::Rota::motivo);
-    roto(ROADMAP, motivo)
-        .informe(NOMBRE)
-        .con("roto", motivo)
-        .con("commit", commit)
+    informe_roto(ROADMAP, motivo).con("commit", commit)
 }
 
 /// `--comparar`: `ok` si el `ROADMAP.md` publicado es el que toca;
@@ -447,18 +449,11 @@ fn editado_en(g: &Git, carpeta: &Path) -> Result<Lectura, Informe> {
         &["blob", sha.trim()],
     )?;
     let mia = match zona::extraer(&texto) {
-        Ok(Some(z)) => z.to_owned(),
-        Ok(None) => {
-            return Err(roto(&donde(), "sin-zona")
-                .informe(NOMBRE)
-                .con("roto", "sin-zona"));
-        }
-        Err(r) => {
-            return Err(roto(&donde(), r.motivo())
-                .informe(NOMBRE)
-                .con("roto", r.motivo()));
-        }
-    };
+        Ok(Some(z)) => Ok(z.to_owned()),
+        Ok(None) => Err("sin-zona"),
+        Err(r) => Err(r.motivo()),
+    }
+    .map_err(|motivo| informe_roto(&donde(), motivo))?;
     let base = crate::git::estado::leer_blob(g, carpeta, NOMBRE, "HEAD", ROADMAP)
         .ok()
         .and_then(|t| zona_de(&t));
diff --git a/crates/tc2/src/tarea/modelo.rs b/crates/tc2/src/tarea/modelo.rs
index c795825..0773f0f 100644
--- a/crates/tc2/src/tarea/modelo.rs
+++ b/crates/tc2/src/tarea/modelo.rs
@@ -696,27 +696,34 @@ impl Tarea {
                 ampliado(x)
             )
         };
-        let mut s = String::from("---\nformato: 2\n");
-        let mut linea = |clave: &str, valor: String| {
+        // Una linea `clave: valor` del frontmatter.
+        fn linea(s: &mut String, clave: &str, valor: &str) {
             s.push_str(clave);
             s.push_str(": ");
-            s.push_str(&valor);
+            s.push_str(valor);
             s.push('\n');
-        };
-        linea("id", yaml::cadena(&self.id));
-        linea("titulo", yaml::cadena(&self.titulo));
-        linea("tipo", yaml::cadena(&self.tipo));
-        linea("sprint", self.sprint.to_string());
-        linea("etiquetas", yaml::lista(&self.etiquetas));
-        linea("complejidad", yaml::opcional(self.complejidad.as_deref()));
-        linea("carril", yaml::opcional(self.carril.as_deref()));
-        linea("estado", yaml::cadena(&self.estado));
-        linea("motivo", yaml::opcional(self.motivo.as_deref()));
-        linea("plan_aprobado", self.plan_aprobado.to_string());
-        linea("rama", yaml::opcional(self.rama.as_deref()));
+        }
+        let mut s = String::from("---\nformato: 2\n");
+        linea(&mut s, "id", &yaml::cadena(&self.id));
+        linea(&mut s, "titulo", &yaml::cadena(&self.titulo));
+        linea(&mut s, "tipo", &yaml::cadena(&self.tipo));
+        linea(&mut s, "sprint", &self.sprint.to_string());
+        linea(&mut s, "etiquetas", &yaml::lista(&self.etiquetas));
+        linea(
+            &mut s,
+            "complejidad",
+            &yaml::opcional(self.complejidad.as_deref()),
+        );
+        linea(&mut s, "carril", &yaml::opcional(self.carril.as_deref()));
+        linea(&mut s, "estado", &yaml::cadena(&self.estado));
+        linea(&mut s, "motivo", &yaml::opcional(self.motivo.as_deref()));
+        linea(&mut s, "plan_aprobado", &self.plan_aprobado.to_string());
+        linea(&mut s, "rama", &yaml::opcional(self.rama.as_deref()));
         linea(
+            &mut s,
             "asignado_a",
-            self.asignado_a
+            &self
+                .asignado_a
                 .as_ref()
                 .map_or_else(|| "null".to_owned(), Asignado::yaml),
         );
@@ -733,23 +740,22 @@ impl Tarea {
             Some(crudo) => s.push_str(crudo),
             None => s.push_str("estimacion: null\n"),
         }
-        let mut linea = |clave: &str, valor: String| {
-            s.push_str(clave);
-            s.push_str(": ");
-            s.push_str(&valor);
-            s.push('\n');
-        };
-        linea("tokens_diseno", yaml::numero(self.tokens_diseno));
+        linea(&mut s, "tokens_diseno", &yaml::numero(self.tokens_diseno));
         linea(
+            &mut s,
             "tokens_implementacion",
-            yaml::numero(self.tokens_implementacion),
+            &yaml::numero(self.tokens_implementacion),
+        );
+        linea(
+            &mut s,
+            "tokens_revision",
+            &yaml::numero(self.tokens_revision),
         );
-        linea("tokens_revision", yaml::numero(self.tokens_revision));
-        linea("creado", yaml::cadena(&self.creado));
-        linea("actualizado", yaml::cadena(&self.actualizado));
-        linea("dependencias", yaml::lista(&self.dependencias));
+        linea(&mut s, "creado", &yaml::cadena(&self.creado));
+        linea(&mut s, "actualizado", &yaml::cadena(&self.actualizado));
+        linea(&mut s, "dependencias", &yaml::lista(&self.dependencias));
         if let Some(l) = &self.lote {
-            linea("lote", yaml::cadena(l));
+            linea(&mut s, "lote", &yaml::cadena(l));
         }
         for (_, crudo) in &self.desconocidas {
             s.push_str(crudo);
````

## Excluido del diff (5 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-169/tarea.md                                                     |  52 ---------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-169/planificacion/brainstorm/peticion-plan-1.md |   0
 tareas/{01-en-diseno => 02-en-curso}/TASK-169/planificacion/plan-final.md                 |   0
 tareas/02-en-curso/TASK-169/tarea.md                                                      | 200 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/04-terminadas/TASK-027/tarea.md                                                    |   2 +-
 5 files changed, 201 insertions(+), 53 deletions(-)
````

## Tests del diff (6 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/config.rs" ":(literal)crates/tc2/tests/estimacion.rs" ":(literal)crates/tc2/tests/hallazgos.rs" ":(literal)crates/tc2/tests/revision.rs" ":(literal)crates/tc2/tests/roadmap.rs" ":(literal)crates/tc2/tests/seleccion.rs"
````

````
crates/tc2/tests/config.rs     | 32 ++++++++++++++++++++++++++++++++
 crates/tc2/tests/estimacion.rs |  6 ++++--
 crates/tc2/tests/hallazgos.rs  | 38 ++++++++++----------------------------
 crates/tc2/tests/revision.rs   | 11 ++---------
 crates/tc2/tests/roadmap.rs    | 19 +++++++++++++++++++
 crates/tc2/tests/seleccion.rs  |  3 +++
 6 files changed, 70 insertions(+), 39 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `linea` (crates/tc2/src/tarea/modelo.rs:700) ~ `linea` (crates/tc2/src/contrato.rs:153), `linea` (crates/tc2/src/desinstalar/mod.rs:214), `linea` (crates/tc2/src/doctor/mod.rs:116) y 15 mas

