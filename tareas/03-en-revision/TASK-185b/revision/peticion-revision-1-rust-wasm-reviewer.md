# Peticion de revision — TASK-185b (ronda 1)

- Tarea: TASK-185b — `metricas --acierto` con el modelo usado (parte b de TASK-185)
- Rama revisada: feature/task-185-columna-modelo-en-coste-para-medir-el-mo
- Rama base: develop
- Commit revisado (HEAD): a17ea6fa2e43486b518af2aec6b1ce1203f98764
- Fecha: 2026-12-10
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-185b (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-185b/tarea.md
- tareas/03-en-revision/TASK-185b/planificacion/
- crates/tc2/src/i18n/catalogo/metricas.rs
- crates/tc2/src/metricas/acierto.rs
- crates/tc2/src/metricas/mod.rs
- crates/tc2/src/tarea/mod.rs
- crates/tc2/src/tarea/modelos.rs
- crates/tc2/tests/metricas.rs

## Commits a revisar (git log develop..HEAD)

````
a17ea6fa chore(TASK-185b): autorrevision
7ab0aa0b feat(TASK-185b): metricas --acierto usa el modelo usado de ## Modelos y dice de donde sale
6dfd9316 chore(TASK-185b): tarea en curso
1cb6249d merge(TASK-185b): develop en feature/task-185-columna-modelo-en-coste-para-medir-el-mo para seguir con la parte
````

## Diff de tu dominio (6 fichero(s) de 6; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/i18n/catalogo/metricas.rs b/crates/tc2/src/i18n/catalogo/metricas.rs
index 2d7e7318..2ed0fe4f 100644
--- a/crates/tc2/src/i18n/catalogo/metricas.rs
+++ b/crates/tc2/src/i18n/catalogo/metricas.rs
@@ -61,9 +61,13 @@ crate::i18n::textos! {
         es: "| proyecto | tarea | escapados |",
         en: "| project | task | escaped |",
     }
+    FUENTE_MODELO {
+        es: "Fuente del modelo por grupo (usado: ## Modelos; anotado: la tarea):",
+        en: "Model source per group (used: ## Modelos; written: the task):",
+    }
     NOTA_ACIERTO {
-        es: "Acierto de la eleccion (F8-6), solo tareas terminadas: por (dimension, valor, rol, estrato), tokens y puntos medios de las tareas con dato (hallazgos CRITICO 5, IMPORTANTE 3, MENOR 1; en diseno e implementacion solo los que llegaron a la ronda 1). Indice (en M, como los tokens): tokens / (1 + puntos) en revision, tokens x (1 + puntos) en diseno e implementacion; mayor, peor. Peor con diferencia clara si su indice es al menos 1,5 veces el del mejor, entre grupos con 3 tareas o mas. El modelo es el anotado en la tarea, no el usado (## Coste no lo guarda). Los tokens de una fase cuentan enteros para cada agente o skill del rol: se comparan tareas con X frente a tareas con Y, no un coste marginal. Escapados: IMPORTANTES o CRITICOS de puerta-seguridad sin el rol de riesgos en el diseno o sin revisora del dominio (solo tareas 2.0).",
-        en: "Choice accuracy (F8-6), finished tasks only: per (dimension, value, role, stratum), mean tokens and points of the tasks with data (findings CRITICAL 5, IMPORTANT 3, MINOR 1; in design and implementation only those that reached round 1). Index (in M, like the tokens): tokens / (1 + points) in review, tokens x (1 + points) in design and implementation; higher is worse. Worst with a clear difference if its index is at least 1.5 times the best one, among groups with 3 tasks or more. The model is the one written in the task, not the one used (## Coste does not record it). A phase's tokens count in full for each agent or skill of the role: tasks with X are compared with tasks with Y, not a marginal cost. Escaped: IMPORTANT or CRITICAL puerta-seguridad findings without the risk role in design or without a domain reviewer (2.0 tasks only).",
+        es: "Acierto de la eleccion (F8-6), solo tareas terminadas: por (dimension, valor, rol, estrato), tokens y puntos medios de las tareas con dato (hallazgos CRITICO 5, IMPORTANTE 3, MENOR 1; en diseno e implementacion solo los que llegaron a la ronda 1). Indice (en M, como los tokens): tokens / (1 + puntos) en revision, tokens x (1 + puntos) en diseno e implementacion; mayor, peor. Peor con diferencia clara si su indice es al menos 1,5 veces el del mejor, entre grupos con 3 tareas o mas. El modelo de un rol es el usado (## Modelos, que anota tc2 modelos) si todas las fuentes de su fase lo tienen, mixto si son varios; si no, el anotado en la tarea. Los tokens de una fase cuentan enteros para cada agente o skill del rol: se comparan tareas con X frente a tareas con Y, no un coste marginal. Escapados: IMPORTANTES o CRITICOS de puerta-seguridad sin el rol de riesgos en el diseno o sin revisora del dominio (solo tareas 2.0).",
+        en: "Choice accuracy (F8-6), finished tasks only: per (dimension, value, role, stratum), mean tokens and points of the tasks with data (findings CRITICAL 5, IMPORTANT 3, MINOR 1; in design and implementation only those that reached round 1). Index (in M, like the tokens): tokens / (1 + points) in review, tokens x (1 + points) in design and implementation; higher is worse. Worst with a clear difference if its index is at least 1.5 times the best one, among groups with 3 tasks or more. A role's model is the one used (## Modelos, recorded by tc2 modelos) if every source of its phase has it, mixto if there are several; otherwise the one written in the task. A phase's tokens count in full for each agent or skill of the role: tasks with X are compared with tasks with Y, not a marginal cost. Escaped: IMPORTANT or CRITICAL puerta-seguridad findings without the risk role in design or without a domain reviewer (2.0 tasks only).",
     }
     CABECERA_RESUMEN {
         es: "Resumen de {id} (F8-7): la estimacion guardada frente al real",
diff --git a/crates/tc2/src/metricas/acierto.rs b/crates/tc2/src/metricas/acierto.rs
index 9724a3ed..37d4d921 100644
--- a/crates/tc2/src/metricas/acierto.rs
+++ b/crates/tc2/src/metricas/acierto.rs
@@ -34,6 +34,8 @@ const AVISO_PUERTAS_SIN_REVISORA: &str = "dominio-sin-revisora:puertas-seguridad
 #[derive(Debug, Clone, PartialEq, Eq, Default)]
 pub struct Eleccion {
     pub modelo: Option<String>,
+    /// `modelo` es el usado (de `## Modelos`, TASK-185b) y no el anotado.
+    pub modelo_usado: bool,
     pub agentes: Vec<String>,
     pub skills: Vec<String>,
     /// Ids de las filas de las tablas de F1-15 que se aplicaron (2.0).
@@ -69,6 +71,7 @@ impl Eleccion {
         }
         Eleccion {
             modelo: r.modelo.clone(),
+            modelo_usado: false,
             agentes,
             skills: r.skills.clone(),
             reglas: r.reglas.clone(),
@@ -81,7 +84,23 @@ impl Eleccion {
 /// La eleccion por rol de `doc`: `roles` en el formato 2; en el 1,
 /// `modelo_sugerido` para los tres roles, `skills_recomendados` en la
 /// implementacion y `agente_revisor` en la revision.
+///
+/// El modelo de cada rol es el usado en su fase cuando `## Modelos` lo dice
+/// ([`Cuerpo::modelo_usado_en`]); si no, el anotado (TASK-185b).
 pub fn eleccion(doc: &Documento) -> [Eleccion; 3] {
+    let (Documento::Formato2(_, cuerpo) | Documento::Formato1(_, cuerpo)) = doc;
+    let mut e = anotada(doc);
+    for (rol, e) in ROLES.iter().zip(e.iter_mut()) {
+        if let Some(m) = cuerpo.modelo_usado_en(rol) {
+            e.modelo = Some(m);
+            e.modelo_usado = true;
+        }
+    }
+    e
+}
+
+/// La eleccion anotada en el frontmatter.
+fn anotada(doc: &Documento) -> [Eleccion; 3] {
     match doc {
         Documento::Formato2(t, _) => [
             Eleccion::de_rol(&t.roles.diseno),
@@ -175,6 +194,9 @@ pub struct Grupo {
     pub valor: String,
     /// Tareas con tokens y hallazgos.
     pub n: usize,
+    /// De esas, en cuantas el modelo es el usado y no el anotado (solo en
+    /// la dimension `modelo`; en las demas, 0).
+    pub n_usado: usize,
     pub tokens_medios: f64,
     pub puntos_medios: f64,
     /// Coste por resultado: mayor, peor.
@@ -242,9 +264,9 @@ fn puntos<'a>(hs: impl Iterator<Item = &'a HallazgoUnico>) -> u64 {
     hs.map(|h| PESO[h.severidad.unwrap_or(3).min(3)]).sum()
 }
 
-/// Muestras `(tokens, puntos)` por `(dimension, rol, estrato, valor)`, en
-/// indices de [`DIMENSIONES`] y [`ROLES`].
-type Muestras = BTreeMap<(usize, usize, String, String), Vec<(u64, u64)>>;
+/// Muestras `(tokens, puntos, modelo usado)` por `(dimension, rol, estrato,
+/// valor)`, en indices de [`DIMENSIONES`] y [`ROLES`].
+type Muestras = BTreeMap<(usize, usize, String, String), Vec<(u64, u64, bool)>>;
 
 fn muestras_de(f: &Fila, m: &mut Muestras) {
     let Some(hs) = f.acierto.hallazgos.as_deref() else {
@@ -268,7 +290,7 @@ fn muestras_de(f: &Fila, m: &mut Muestras) {
             for (d, v) in valores {
                 m.entry((d, r, estrato.clone(), v.to_owned()))
                     .or_default()
-                    .push((t, p));
+                    .push((t, p, d == 0 && e.modelo_usado));
             }
         }
         if r == 2 {
@@ -283,7 +305,7 @@ fn muestras_de(f: &Fila, m: &mut Muestras) {
                     let p = puntos(hs.iter().filter(|h| h.revisora == rev));
                     m.entry((3, 2, estrato.clone(), rev.to_owned()))
                         .or_default()
-                        .push((t, p));
+                        .push((t, p, false));
                 }
             }
         }
@@ -338,6 +360,7 @@ pub fn medir(filas: &[Fila]) -> Vec<Conjunto> {
     let mut conjuntos: BTreeMap<(usize, usize, String), Vec<Grupo>> = BTreeMap::new();
     for ((d, r, estrato, valor), ms) in m {
         let n = ms.len();
+        let n_usado = ms.iter().filter(|x| x.2).count();
         let tokens_medios = media(ms.iter().map(|x| x.0), n);
         let puntos_medios = media(ms.iter().map(|x| x.1), n);
         let indice = if r == 2 {
@@ -348,6 +371,7 @@ pub fn medir(filas: &[Fila]) -> Vec<Conjunto> {
         conjuntos.entry((d, r, estrato)).or_default().push(Grupo {
             valor,
             n,
+            n_usado,
             tokens_medios,
             puntos_medios,
             indice,
@@ -410,6 +434,47 @@ mod tests {
             .unwrap_or_else(|| unreachable!("sin conjunto de modelos de revision"))
     }
 
+    /// TASK-185b, criterio 2: con un modelo usado (opus, de `## Modelos`)
+    /// distinto del anotado (sonnet), el rol de revision mide el usado y lo
+    /// marca; los roles sin `## Modelos` siguen con el anotado; y el grupo
+    /// cuenta en cuantas tareas el modelo es el usado.
+    #[test]
+    fn el_modelo_usado_gana_al_anotado() -> Result<(), Box<dyn std::error::Error>> {
+        let md = crate::metricas::fila::tests::md_016(&[]).replace(
+            "## Transiciones",
+            "## Coste
+
+| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
+|---|---|---|---|---|---|---|---|---|---|---|
+| 2026-12-10T10:00:00Z | revision | agente:r1 | 1 | 1 | 1 | 1 | - | 4 | 1 | rev |
+
+## Modelos
+
+| fuente | modelo |
+|---|---|
+| agente:r1 | opus |
+
+## Transiciones",
+        );
+        let [d, i, r] = eleccion(&crate::tarea::leer(&md)?);
+        assert_eq!((r.modelo.as_deref(), r.modelo_usado), (Some("opus"), true));
+        assert_eq!(
+            (i.modelo.as_deref(), i.modelo_usado),
+            (Some("sonnet"), false)
+        );
+        assert_eq!(
+            (d.modelo.as_deref(), d.modelo_usado),
+            (Some("sonnet"), false)
+        );
+
+        let mut filas = vec![tarea("A", "opus", 10, None), tarea("B", "opus", 10, None)];
+        filas[0].acierto.eleccion[2].modelo_usado = true;
+        let c = medir(&filas);
+        let g = &revision_de_modelos(&c).grupos[0];
+        assert_eq!((g.valor.as_str(), g.n, g.n_usado), ("opus", 2, 1));
+        Ok(())
+    }
+
     /// TASK-089b, criterio 1: el peor es el de mayor indice, con diferencia
     /// clara, y el resultado no cambia al permutar las tareas.
     #[test]
diff --git a/crates/tc2/src/metricas/mod.rs b/crates/tc2/src/metricas/mod.rs
index 41641125..ecc440b2 100644
--- a/crates/tc2/src/metricas/mod.rs
+++ b/crates/tc2/src/metricas/mod.rs
@@ -629,13 +629,21 @@ fn bloque_acierto(i: Informe, filas: &[Fila], idioma: Idioma) -> (Informe, Value
             "estrato": c.estrato,
             "veredicto": c.veredicto.texto(),
             "peor": c.veredicto.peor(),
-            "grupos": c.grupos.iter().map(|g| json!({
-                "valor": g.valor,
-                "n": g.n,
-                "tokens_medios": g.tokens_medios,
-                "puntos_medios": g.puntos_medios,
-                "indice": g.indice,
-            })).collect::<Vec<_>>(),
+            "grupos": c.grupos.iter().map(|g| {
+                let mut v = json!({
+                    "valor": g.valor,
+                    "n": g.n,
+                    "tokens_medios": g.tokens_medios,
+                    "puntos_medios": g.puntos_medios,
+                    "indice": g.indice,
+                });
+                // TASK-185b: de donde sale el modelo, solo en su dimension.
+                if c.dimension == acierto::DIMENSIONES[0] {
+                    v["fuente_modelo"] =
+                        json!({"usado": g.n_usado, "anotado": g.n - g.n_usado});
+                }
+                v
+            }).collect::<Vec<_>>(),
         })).collect::<Vec<_>>(),
         "escapados": {
             "total": total,
@@ -663,6 +671,31 @@ fn bloque_acierto(i: Informe, filas: &[Fila], idioma: Idioma) -> (Informe, Value
             ));
         }
     }
+    // TASK-185b: de donde sale el modelo de cada grupo (linea aparte, para
+    // no cambiar las columnas de la tabla).
+    let modelos: Vec<String> = conjuntos
+        .iter()
+        .filter(|c| c.dimension == acierto::DIMENSIONES[0])
+        .flat_map(|c| {
+            c.grupos.iter().map(move |g| {
+                format!(
+                    "- {} {} {}: usado={} anotado={}\n",
+                    c.rol,
+                    c.estrato,
+                    g.valor,
+                    g.n_usado,
+                    g.n - g.n_usado
+                )
+            })
+        })
+        .collect();
+    if !modelos.is_empty() {
+        t.push_str(&format!(
+            "\n{}\n{}",
+            Mensaje::nuevo(&txt::FUENTE_MODELO).texto(idioma),
+            modelos.concat()
+        ));
+    }
     t.push_str(&format!(
         "\n{}\n|{}\n",
         Mensaje::nuevo(&txt::CABECERA_VEREDICTO).texto(idioma),
@@ -1081,7 +1114,7 @@ mod tests {
             // TASK-089c: el bloque de acierto, con una sola tarea sin culpable.
             "peor=sin-datos-suficientes escapados=0",
             "| dimension | rol | estrato | peor | veredicto |",
-            "no el usado",
+            "el usado (## Modelos",
             "anterior=1.0.0",
             "auditoria-interna=presente",
             "auditoria-externa=no-aplica",
@@ -1210,6 +1243,8 @@ mod tests {
             filas.push(tarea(format!("B{k}"), "1.1.0", "sonnet", 400, k));
             filas.push(tarea(format!("C{k}"), "1.0.0", "opus", 9_000, 5));
         }
+        // TASK-185b: una de las tres de opus con el modelo usado.
+        filas[0].acierto.eleccion[2].modelo_usado = true;
         let informes = informes_de(
             &filas,
             &["p".to_owned()],
@@ -1224,13 +1259,29 @@ mod tests {
             texto.contains("peor=modelo:sonnet:revision:- escapados=3"),
             "{texto}"
         );
+        assert!(
+            texto.contains(
+                "- revision - opus: usado=1 anotado=2
+"
+            ),
+            "{texto}"
+        );
         let json = salida_informe(base(), "1.1.0", &informes, &filas, true, Idioma::Es).stdout;
         let v: Value = serde_json::from_str(&json)?;
         let opus = v["acierto"]["conjuntos"][0]["grupos"]
             .as_array()
             .and_then(|g| g.iter().find(|x| x["valor"] == "opus"))
-            .map(|x| (x["n"].clone(), x["tokens_medios"].clone()));
-        assert_eq!(opus, Some((json!(3), json!(100.0))));
+            .map(|x| {
+                (
+                    x["n"].clone(),
+                    x["tokens_medios"].clone(),
+                    x["fuente_modelo"].clone(),
+                )
+            });
+        assert_eq!(
+            opus,
+            Some((json!(3), json!(100.0), json!({"usado": 1, "anotado": 2})))
+        );
         assert_eq!(v["acierto"]["escapados"]["total"], 3);
         Ok(())
     }
diff --git a/crates/tc2/src/tarea/mod.rs b/crates/tc2/src/tarea/mod.rs
index 38c6b9bb..f454b566 100644
--- a/crates/tc2/src/tarea/mod.rs
+++ b/crates/tc2/src/tarea/mod.rs
@@ -30,7 +30,7 @@ pub use modelo::{
     TERMINADA, TIPOS, Tarea, TareaV1, base_de, id_de_carpeta, id_primero, id_unico, id_valido,
     login_valido, rama_de_lote_valida, titulo_valido,
 };
-pub use modelos::{MODELOS, PREFIJO_AGENTE, PREFIJO_SESION, modelo_valido};
+pub use modelos::{MIXTO, MODELOS, PREFIJO_AGENTE, PREFIJO_SESION, modelo_valido};
 
 /// Un `tarea.md` leido.
 // Se lee uno a uno y se destructura enseguida: la diferencia de tamano entre
diff --git a/crates/tc2/src/tarea/modelos.rs b/crates/tc2/src/tarea/modelos.rs
index 9d96b72d..4a7153db 100644
--- a/crates/tc2/src/tarea/modelos.rs
+++ b/crates/tc2/src/tarea/modelos.rs
@@ -10,7 +10,7 @@
 //!
 //! Puro: no lee ficheros; los modelos salen de [`crate::transcripcion`].
 
-use std::collections::BTreeMap;
+use std::collections::{BTreeMap, BTreeSet};
 
 use super::Cuerpo;
 use super::coste::ids_de_sesion;
@@ -28,6 +28,28 @@ pub const PREFIJO_AGENTE: &str = "agente:";
 /// Prefijo de la fuente del hilo principal de una sesion.
 pub const PREFIJO_SESION: &str = "sesion:";
 
+/// Valor del modelo usado de una fase con fuentes de modelos distintos: los
+/// tokens de `## Coste` no se desglosan por modelo (TASK-185b).
+pub const MIXTO: &str = "mixto";
+
+/// Las fuentes de una celda `fuente` de `## Coste`, una a una: cada id de
+/// `agente:a,b` como `agente:<id>` y cada sesion de `sesion:<id>` o
+/// `sesion:dif:<id>` como `sesion:<id>`; `manual` no da ninguna.
+fn fuentes_de(celda: &str) -> Vec<String> {
+    match celda.strip_prefix(PREFIJO_AGENTE) {
+        Some(resto) => resto
+            .split(',')
+            .map(str::trim)
+            .filter(|s| !s.is_empty())
+            .map(|id| format!("{PREFIJO_AGENTE}{id}"))
+            .collect(),
+        None => ids_de_sesion(celda)
+            .into_iter()
+            .map(|(id, _)| format!("{PREFIJO_SESION}{id}"))
+            .collect(),
+    }
+}
+
 /// Un modelo que cabe en una celda: letras, cifras, `.`, `-` y `_`, como
 /// los ids de modelo de Claude (`claude-sonnet-5-5`). Lo demas no se anota.
 pub fn modelo_valido(m: &str) -> bool {
@@ -60,19 +82,7 @@ impl Cuerpo {
     pub fn fuentes_de_coste(&self) -> Vec<String> {
         let mut v: Vec<String> = Vec::new();
         for f in self.costes() {
-            let ids: Vec<String> = match f.fuente.strip_prefix(PREFIJO_AGENTE) {
-                Some(resto) => resto
-                    .split(',')
-                    .map(str::trim)
-                    .filter(|s| !s.is_empty())
-                    .map(|id| format!("{PREFIJO_AGENTE}{id}"))
-                    .collect(),
-                None => ids_de_sesion(f.fuente)
-                    .into_iter()
-                    .map(|(id, _)| format!("{PREFIJO_SESION}{id}"))
-                    .collect(),
-            };
-            for id in ids {
+            for id in fuentes_de(f.fuente) {
                 if !v.contains(&id) {
                     v.push(id);
                 }
@@ -81,6 +91,26 @@ impl Cuerpo {
         v
     }
 
+    /// El modelo usado en la fase `fase` segun `## Modelos` (TASK-185b):
+    /// `Some` solo si todas las fuentes de sus filas de `## Coste` tienen
+    /// modelo; con varios distintos, [`MIXTO`]. Sin filas, sin fuentes con
+    /// modelo posible (`manual`) o con alguna fuente sin fila, `None`: el
+    /// llamador usa el anotado, nunca un modelo a medias.
+    pub fn modelo_usado_en(&self, fase: &str) -> Option<String> {
+        let modelos = self.modelos();
+        let mut usados = BTreeSet::new();
+        for f in self.costes().iter().filter(|f| f.fase == fase) {
+            for fuente in fuentes_de(f.fuente) {
+                usados.insert(modelos.get(&fuente)?.clone());
+            }
+        }
+        match usados.len() {
+            0 => None,
+            1 => usados.pop_first(),
+            _ => Some(MIXTO.to_owned()),
+        }
+    }
+
     /// Anade a `## Modelos` las fuentes de `nuevos` que aun no tienen fila,
     /// en orden; las que ya la tienen o con un modelo que no vale se saltan.
     /// Devuelve cuantas filas anadio.
@@ -155,6 +185,45 @@ mod tests {
             .collect()
     }
 
+    /// C1 de TASK-185b: el modelo usado de una fase solo si todas sus
+    /// fuentes lo tienen; varios distintos, `mixto`; `manual` o una fuente
+    /// sin fila, `None` (se usara el anotado).
+    #[test]
+    fn modelo_usado_por_fase() -> Result<(), String> {
+        let tabla = |filas: &str| {
+            format!(
+                "{COSTE}
+## Modelos
+
+| fuente | modelo |
+|---|---|
+{filas}"
+            )
+        };
+        let c = cuerpo(&tabla(
+            "| agente:a1 | sonnet |
+| sesion:s1 | opus |
+",
+        ))?;
+        assert_eq!(c.modelo_usado_en("implementacion").as_deref(), Some("opus"));
+        assert_eq!(c.modelo_usado_en("revision"), None, "b2 sin fila");
+        assert_eq!(c.modelo_usado_en("diseno"), None, "manual");
+        assert_eq!(c.modelo_usado_en("otra"), None);
+        let c = cuerpo(&tabla(
+            "| agente:a1 | sonnet |
+| agente:b2 | sonnet |
+",
+        ))?;
+        assert_eq!(c.modelo_usado_en("revision").as_deref(), Some("sonnet"));
+        let c = cuerpo(&tabla(
+            "| agente:a1 | sonnet |
+| agente:b2 | haiku |
+",
+        ))?;
+        assert_eq!(c.modelo_usado_en("revision").as_deref(), Some(super::MIXTO));
+        Ok(())
+    }
+
     /// C1 de TASK-185a: sin `## Modelos`, ningun modelo (sin dato, no
     /// inventado); las fuentes de `## Coste` se parten por id, la sesion
     /// `dif:` es la misma y `manual` no cuenta.
````

## Excluido del diff (7 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-185b/planificacion/brainstorm/peticion-brainstorm-arquitectura-1.md | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-185b/planificacion/brainstorm/peticion-brainstorm-riesgos-1.md      | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-185b/planificacion/brainstorm/peticion-unificador-1.md              | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-185b/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md   | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-185b/planificacion/brainstorm/salida-brainstorm-riesgos-1.md        | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-185b/planificacion/plan-final.md                                    | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-185b/tarea.md                                                       | 8 +++++++-
 7 files changed, 7 insertions(+), 1 deletion(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/metricas.rs"
````

````
crates/tc2/tests/metricas.rs | 4 ++--
 1 file changed, 2 insertions(+), 2 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `anotada` (crates/tc2/src/metricas/acierto.rs:103) ~ `Anotada` (crates/tc2/src/tarea/coste.rs:180), `anotada` (crates/tc2/src/tarea/coste.rs:197)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `anotada` (crates/tc2/src/metricas/acierto.rs:103) ~ `eleccion` (crates/tc2/src/metricas/acierto.rs:84): 99 %

