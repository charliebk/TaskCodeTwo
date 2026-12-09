# Peticion de revision — TASK-173 (ronda 1)

- Tarea: TASK-173 — tc2 finish encola en la merge queue
- Rama revisada: feature/task-173-tc2-finish-encola-en-la-merge-queue
- Rama base: develop
- Commit revisado (HEAD): 9b12aa1d39989810397f7b2f63e789c6bf8ced58
- Fecha: 2026-12-09
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-173 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-173/tarea.md
- tareas/03-en-revision/TASK-173/planificacion/
- crates/tc2/src/i18n/catalogo/plataforma.rs
- crates/tc2/src/plataforma/github.rs
- crates/tc2/tests/comun/plataforma.rs
- crates/tc2/tests/plataforma.rs
- crates/tc2/tests/terminar.rs

## Commits a revisar (git log develop..HEAD)

````
9b12aa1d chore(TASK-173): autorrevision tras la guarda
6c477d0b fix(TASK-173): comentario sin la palabra que vigila la guarda de literales
0d8bc458 chore(TASK-173): autorrevision
006db177 test(TASK-173): errors de GraphQL con datos parciales
0733484a feat(TASK-173): merge-pr encola en la merge queue si la base la tiene
e8fee549 chore(TASK-173): tarea en curso
````

## Diff de tu dominio (5 fichero(s) de 5; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/i18n/catalogo/plataforma.rs b/crates/tc2/src/i18n/catalogo/plataforma.rs
index 26239e47..393141b2 100644
--- a/crates/tc2/src/i18n/catalogo/plataforma.rs
+++ b/crates/tc2/src/i18n/catalogo/plataforma.rs
@@ -180,6 +180,14 @@ crate::i18n::textos! {
         es: "el PR esta cerrado sin mergear",
         en: "the PR is closed without being merged",
     }
+    EN_COLA {
+        es: "el PR {pr} esta en la merge queue de la rama base: la cola lo mergea; repite finish cuando GitHub lo haya integrado",
+        en: "PR {pr} is in the base branch merge queue: the queue merges it; run finish again once GitHub has merged it",
+    }
+    COLA_RECHAZADA {
+        es: "GitHub no dejo leer o encolar el PR {pr} en la merge queue: mira el PR en GitHub (permisos de la identidad, checks requeridos por la cola)",
+        en: "GitHub did not allow reading or queueing PR {pr} in the merge queue: check the PR on GitHub (identity permissions, checks required by the queue)",
+    }
     MR_CERRADO {
         es: "el MR esta cerrado sin mergear",
         en: "the MR is closed without being merged",
diff --git a/crates/tc2/src/plataforma/github.rs b/crates/tc2/src/plataforma/github.rs
index 2e85a2e5..de20e5b0 100644
--- a/crates/tc2/src/plataforma/github.rs
+++ b/crates/tc2/src/plataforma/github.rs
@@ -72,6 +72,8 @@ enum Endpoint<'a> {
     CrearPr,
     Merge(u64),
     ReglasRama(&'a str),
+    /// La API GraphQL (TASK-173: la merge queue solo existe ahi).
+    Graphql,
     Rulesets,
     CrearRuleset,
     CheckRuns(&'a str),
@@ -115,6 +117,7 @@ impl Endpoint<'_> {
             Self::CrearPr => (Metodo::Post, format!("{r}/pulls")),
             Self::Merge(n) => (Metodo::Put, format!("{r}/pulls/{n}/merge")),
             Self::ReglasRama(rama) => (Metodo::Get, format!("{r}/rules/branches/{rama}")),
+            Self::Graphql => (Metodo::Post, "/graphql".into()),
             Self::Rulesets => (Metodo::Get, format!("{r}/rulesets?per_page=100")),
             Self::CrearRuleset => (Metodo::Post, format!("{r}/rulesets")),
             Self::CheckRuns(sha) => (
@@ -579,6 +582,15 @@ impl GitHub {
         if let Err(i) = mismo_head(op, pr, Some(&p.head.sha), sha) {
             return i;
         }
+        // TASK-173: con la merge queue activa en la base, se encola en vez
+        // de mergear (no en un lote: su base es `lote/<nombre>`).
+        if lote.is_none() {
+            match self.cola_activa(op, rol, &p.base.nombre) {
+                Ok(false) => {}
+                Ok(true) => return self.encolar(op, rol, pr, sha),
+                Err(i) => return i,
+            }
+        }
         let mut datos = serde_json::json!({ "merge_method": "merge", "sha": sha });
         if let Some(l) = lote {
             let (titulo, cuerpo) = mensaje_integracion(l.tarea, pr);
@@ -612,6 +624,148 @@ impl GitHub {
     }
 }
 
+impl GitHub {
+    /// Si la rama `base` tiene la merge queue activa: una regla de tipo
+    /// `merge_queue` entre las suyas (TASK-173). Sin reglas que leer (404)
+    /// o con el aviso de plan, no; otro fallo, el informe traducido.
+    fn cola_activa(&self, op: &str, rol: Rol, base: &str) -> Paso<bool> {
+        let r = self
+            .con
+            .pedir(op, rol, self.ep(&Endpoint::ReglasRama(base)), None)?;
+        if r.estado == 404 || es_aviso_de_plan(&r) {
+            return Ok(false);
+        }
+        if !r.exito() {
+            return Err(self.con.traducir(op, rol, "contents:read", &r));
+        }
+        let reglas: Vec<ReglaApi> = self.con.parsear(op, &r.cuerpo)?;
+        Ok(reglas.iter().any(|g| g.tipo == "merge_queue"))
+    }
+
+    /// Una llamada GraphQL con `consulta` y `variables`: su `data` con la
+    /// forma `T`. Con `errors`, `rechazada motivo=cola-rechazada` del PR
+    /// `pr` (sin copiar el texto que da GitHub).
+    fn graphql<T: serde::de::DeserializeOwned>(
+        &self,
+        (op, rol, pr): (&str, Rol, u64),
+        consulta: &str,
+        variables: serde_json::Value,
+    ) -> Paso<T> {
+        let datos = serde_json::json!({ "query": consulta, "variables": variables }).to_string();
+        let r = self
+            .con
+            .pedir(op, rol, self.ep(&Endpoint::Graphql), Some(&datos))?;
+        if !r.exito() {
+            return Err(merge_fallido(
+                pr,
+                self.con.traducir(op, rol, "pull_requests:write", &r),
+            ));
+        }
+        let g: GraphqlApi<T> = self.con.parsear(op, &r.cuerpo)?;
+        match (g.data, g.errors.is_empty()) {
+            (Some(d), true) => Ok(d),
+            (_, false) => Err(Informe::nuevo(op, Resultado::Rechazada)
+                .con("pr", pr.to_string())
+                .con("motivo", "cola-rechazada")
+                .diagnostico(Mensaje::nuevo(&t::COLA_RECHAZADA).con("pr", pr.to_string()))),
+            (None, true) => Err(self.con.invalida(op, "data")),
+        }
+    }
+
+    /// Encola el PR `pr` con el head `sha` (TASK-173): si ya esta en la
+    /// cola, no lo vuelve a encolar. En los dos casos `esperando
+    /// motivo=en-cola` con la posicion, si GitHub la da: el merge lo hace la
+    /// cola y el siguiente `finish` lo encuentra hecho.
+    fn encolar(&self, op: &str, rol: Rol, pr: u64, sha: &str) -> Informe {
+        let (dueno, nombre) = self.repo.split_once('/').unwrap_or_default();
+        let leido: Paso<DatosPrGraphql> = self.graphql(
+            (op, rol, pr),
+            CONSULTA_COLA,
+            serde_json::json!({ "dueno": dueno, "nombre": nombre, "numero": pr }),
+        );
+        let p = match leido.map(|d| d.repository.and_then(|r| r.pull_request)) {
+            Ok(Some(p)) => p,
+            Ok(None) => return self.con.invalida(op, "pullRequest"),
+            Err(i) => return i,
+        };
+        let posicion = if p.is_in_merge_queue {
+            p.merge_queue_entry.and_then(|e| e.position)
+        } else {
+            let encolado: Paso<DatosEncolar> = self.graphql(
+                (op, rol, pr),
+                MUTACION_ENCOLAR,
+                serde_json::json!({ "id": p.id, "sha": sha }),
+            );
+            match encolado {
+                Ok(d) => d
+                    .enqueue_pull_request
+                    .and_then(|e| e.merge_queue_entry)
+                    .and_then(|e| e.position),
+                Err(i) => return i,
+            }
+        };
+        let i = Informe::nuevo(op, Resultado::Esperando)
+            .con("pr", pr.to_string())
+            .con("motivo", "en-cola");
+        let i = match posicion {
+            Some(n) => i.con("posicion", n.to_string()),
+            None => i,
+        };
+        i.diagnostico(Mensaje::nuevo(&t::EN_COLA).con("pr", pr.to_string()))
+    }
+}
+
+/// Lee si el PR esta en la merge queue y su id de nodo (TASK-173).
+const CONSULTA_COLA: &str = "query($dueno:String!,$nombre:String!,$numero:Int!){repository(owner:$dueno,name:$nombre){pullRequest(number:$numero){id isInMergeQueue mergeQueueEntry{position}}}}";
+
+/// Encola el PR con el head evaluado (TASK-173).
+const MUTACION_ENCOLAR: &str = "mutation($id:ID!,$sha:GitObjectID!){enqueuePullRequest(input:{pullRequestId:$id,expectedHeadOid:$sha}){mergeQueueEntry{position}}}";
+
+/// Respuesta GraphQL: `data` y `errors`.
+#[derive(Deserialize)]
+struct GraphqlApi<T> {
+    data: Option<T>,
+    #[serde(default)]
+    errors: Vec<serde_json::Value>,
+}
+
+#[derive(Deserialize)]
+struct DatosPrGraphql {
+    repository: Option<RepoGraphql>,
+}
+
+#[derive(Deserialize)]
+struct RepoGraphql {
+    #[serde(rename = "pullRequest")]
+    pull_request: Option<PrGraphql>,
+}
+
+#[derive(Deserialize)]
+struct PrGraphql {
+    id: String,
+    #[serde(rename = "isInMergeQueue", default)]
+    is_in_merge_queue: bool,
+    #[serde(rename = "mergeQueueEntry")]
+    merge_queue_entry: Option<EntradaColaGraphql>,
+}
+
+#[derive(Deserialize)]
+struct EntradaColaGraphql {
+    position: Option<u64>,
+}
+
+#[derive(Deserialize)]
+struct DatosEncolar {
+    #[serde(rename = "enqueuePullRequest")]
+    enqueue_pull_request: Option<EncoladoGraphql>,
+}
+
+#[derive(Deserialize)]
+struct EncoladoGraphql {
+    #[serde(rename = "mergeQueueEntry")]
+    merge_queue_entry: Option<EntradaColaGraphql>,
+}
+
 impl Plataforma for GitHub {
     fn prs_abiertos(&self, rol: Rol) -> Paso<Vec<PrAbierto>> {
         let leer = || {
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-173/planificacion/brainstorm/peticion-unificador-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-173/planificacion/plan-final.md                       |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-173/tarea.md                                          | 12 +++++++++++-
 3 files changed, 11 insertions(+), 1 deletion(-)
````

## Tests del diff (3 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/comun/plataforma.rs" ":(literal)crates/tc2/tests/plataforma.rs" ":(literal)crates/tc2/tests/terminar.rs"
````

````
crates/tc2/tests/comun/plataforma.rs |  12 +++++++++++-
 crates/tc2/tests/plataforma.rs       | 155 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 crates/tc2/tests/terminar.rs         |  40 ++++++++++++++++++++++++++++++++++++++++
 3 files changed, 206 insertions(+), 1 deletion(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

