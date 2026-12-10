# Peticion de revision — TASK-185a (ronda 1)

- Tarea: TASK-185a — `## Modelos` y la orden `tc2 modelos` (parte a de TASK-185)
- Rama revisada: feature/task-185-columna-modelo-en-coste-para-medir-el-mo
- Rama base: develop
- Commit revisado (HEAD): 21dabab3899d494db25158ce74563bacc3053a7b
- Fecha: 2026-12-10
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-185a (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-185a/tarea.md
- tareas/03-en-revision/TASK-185a/planificacion/
- crates/tc2/src/ciclo/mod.rs
- crates/tc2/src/ciclo/modelos.rs
- crates/tc2/src/i18n/catalogo/ciclo.rs
- crates/tc2/src/lib.rs
- crates/tc2/src/tarea/coste.rs
- crates/tc2/src/tarea/mod.rs
- crates/tc2/src/tarea/modelos.rs
- crates/tc2/src/transcripcion.rs

## Commits a revisar (git log develop..HEAD)

````
21dabab3 chore(TASK-185a): autorrevision
0380bfc8 docs(TASK-185a): referencia con tc2 modelos
024a3627 feat(TASK-185a): tc2 modelos anota el modelo de cada fuente de ## Coste
91cac15f feat(TASK-185a): modelo de una transcripcion y transcripcion de un subagente
be6998fb feat(TASK-185a): seccion ## Modelos en tarea.md
0abb9616 chore(TASK-185a): tarea en curso
````

## Diff de tu dominio (8 fichero(s) de 10; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/ciclo/mod.rs b/crates/tc2/src/ciclo/mod.rs
index d968c2c8..1ab0dc1b 100644
--- a/crates/tc2/src/ciclo/mod.rs
+++ b/crates/tc2/src/ciclo/mod.rs
@@ -61,6 +61,7 @@
 
 pub mod autorrevision;
 pub mod liberar;
+pub mod modelos;
 pub mod operacion;
 pub mod resultado;
 
@@ -172,6 +173,39 @@ pub fn orden_autorrevision(args: &[String], e: &Entorno<'_>) -> Informe {
     como_orden(i, autorrevision::NOMBRE, "id", id)
 }
 
+/// `modelos TASK-NNN` (TASK-185a; sin `--json`, que quita `lib.rs`): los
+/// argumentos antes de nada; despues el remoto, quien la lanza, la tarea y
+/// sus transcripciones en `claude`, y la transaccion. Las fuentes sin
+/// modelo leido van en `sin-modelo=`.
+pub fn orden_modelos(args: &[String], e: &Entorno<'_>, claude: Option<&Path>) -> Informe {
+    let id = match crate::tarea::id_unico(args) {
+        Ok(id) => id,
+        Err(motivo) => return uso(modelos::NOMBRE, motivo, &txt::USO_MODELOS),
+    };
+    let i = match paso_modelos(e, id, claude) {
+        Ok(i) | Err(i) => i,
+    };
+    como_orden(i, modelos::NOMBRE, "id", id)
+}
+
+fn paso_modelos(e: &Entorno<'_>, id: &str, claude: Option<&Path>) -> Result<Informe, Informe> {
+    git::traer(e.git, e.dir, modelos::NOMBRE)?;
+    let quien = (e.quien)()?;
+    let vista = estado::leer(e.git, e.dir)?;
+    let (leidos, faltan) = match estado::tarea_de(&vista, id) {
+        Ok((_, cuerpo)) => modelos::leer_modelos(&cuerpo, claude),
+        // La transaccion dice por que no hay tarea.
+        Err(_) => Default::default(),
+    };
+    let op = modelos::AnotarModelos::nueva(id, &quien, leidos, e.ahora);
+    let t = crate::roadmap::transaccion_con_roadmap(e.git, e.dir, e.catalogo, &op);
+    match t.resultado {
+        Resultado::Ok | Resultado::SinCambios if faltan.is_empty() => Ok(t),
+        Resultado::Ok | Resultado::SinCambios => Ok(t.con("sin-modelo", faltan.join(","))),
+        _ => Err(con_dueno(t, op.base.dueno.login())),
+    }
+}
+
 fn paso_autorrevision(e: &Entorno<'_>, id: &str, linea: &str) -> Result<Informe, Informe> {
     git::traer(e.git, e.dir, autorrevision::NOMBRE)?;
     let quien = (e.quien)()?;
diff --git a/crates/tc2/src/ciclo/modelos.rs b/crates/tc2/src/ciclo/modelos.rs
new file mode 100644
index 00000000..93297498
--- /dev/null
+++ b/crates/tc2/src/ciclo/modelos.rs
@@ -0,0 +1,230 @@
+//! `tc2 modelos TASK-NNN` como operacion de la rama de estado (TASK-185a):
+//! anota en `## Modelos` el modelo que uso cada fuente de `## Coste`
+//! (`agente:<id>` o `sesion:<id>`), leido de su transcripcion de Claude
+//! Code ([`crate::transcripcion::modelo_de`]).
+//!
+//! - Solo con la tarea abierta ([`ABIERTOS`]) y de quien la lanza.
+//! - Las transcripciones se leen antes de la transaccion ([`leer_modelos`]);
+//!   la operacion solo anade las filas de las fuentes que siguen en
+//!   `## Coste` y aun no tienen modelo: repetir no escribe nada.
+//! - Una fuente cuya transcripcion no esta (Claude Code borra las viejas) no
+//!   se anota: la orden la nombra en `sin-modelo=`, nunca inventa el modelo.
+//!   Exige red, como `resultado`.
+
+use std::collections::BTreeMap;
+use std::path::Path;
+
+use super::operacion::Lanzada;
+use crate::estado::{AnotacionConDueno, Cambio, Estado, Fallo, Operacion, por_estado};
+use crate::identidad::Quien;
+use crate::tarea::{ABIERTOS, Cuerpo, PREFIJO_AGENTE, PREFIJO_SESION};
+use crate::transcripcion::{modelo_de, ruta_de_agente, ruta_de_sesion, sesion_valida};
+
+/// Nombre de la orden y de la operacion.
+pub const NOMBRE: &str = "modelos";
+
+/// Los modelos de las fuentes de `## Coste` de `cuerpo` que aun no tienen
+/// fila en `## Modelos`, leidos de sus transcripciones en `claude` (la
+/// carpeta de Claude Code), y las fuentes cuyo modelo no se pudo leer.
+pub fn leer_modelos(
+    cuerpo: &Cuerpo,
+    claude: Option<&Path>,
+) -> (BTreeMap<String, String>, Vec<String>) {
+    let ya = cuerpo.modelos();
+    let mut hallados = BTreeMap::new();
+    let mut faltan = Vec::new();
+    for fuente in cuerpo.fuentes_de_coste() {
+        if ya.contains_key(&fuente) {
+            continue;
+        }
+        let ruta = claude.and_then(|c| {
+            if let Some(id) = fuente.strip_prefix(PREFIJO_AGENTE) {
+                ruta_de_agente(c, id).ok()
+            } else {
+                fuente
+                    .strip_prefix(PREFIJO_SESION)
+                    .filter(|id| sesion_valida(id))
+                    .and_then(|id| ruta_de_sesion(c, id).ok())
+            }
+        });
+        let modelo = ruta
+            .and_then(|r| std::fs::read(r).ok())
+            .and_then(|b| modelo_de(&String::from_utf8_lossy(&b)));
+        match modelo {
+            Some(m) => {
+                hallados.insert(fuente, m);
+            }
+            None => faltan.push(fuente),
+        }
+    }
+    (hallados, faltan)
+}
+
+/// Anadir a `## Modelos` los modelos leidos.
+#[derive(Debug)]
+pub struct AnotarModelos {
+    pub(super) base: Lanzada,
+    modelos: BTreeMap<String, String>,
+}
+
+impl AnotarModelos {
+    /// `modelos` de la tarea `id` por `quien`, con lo leido de las
+    /// transcripciones.
+    pub fn nueva(id: &str, quien: &Quien, modelos: BTreeMap<String, String>, ahora: u64) -> Self {
+        Self {
+            base: Lanzada::nueva(id, quien.asignado(), quien.decidido_por(), ahora),
+            modelos,
+        }
+    }
+}
+
+impl Operacion for AnotarModelos {
+    fn nombre(&self) -> &str {
+        NOMBRE
+    }
+
+    fn anotacion(&self) -> String {
+        AnotacionConDueno {
+            orden: NOMBRE,
+            id: &self.base.id,
+            asignado: self.base.asignado.clone(),
+            resto: None,
+        }
+        .escribir()
+    }
+
+    fn exige_red(&self) -> bool {
+        // Los modelos no caben en la anotacion: sin red falla, nunca queda
+        // pendiente (como `resultado`).
+        true
+    }
+
+    fn aplicar(&self, estado: &dyn Estado) -> Result<Vec<Cambio>, Fallo> {
+        let id = &self.base.id;
+        let (t, mut c) = self.base.tarea(estado, NOMBRE)?;
+        if !ABIERTOS.contains(&t.estado.as_str()) {
+            return Err(por_estado(id, &t.estado, NOMBRE, &ABIERTOS));
+        }
+        // Solo fuentes que siguen en `## Coste` (la tarea pudo cambiar entre
+        // la lectura de las transcripciones y la transaccion).
+        let fuentes = c.fuentes_de_coste();
+        let nuevos: BTreeMap<String, String> = self
+            .modelos
+            .iter()
+            .filter(|(f, _)| fuentes.contains(f))
+            .map(|(f, m)| (f.clone(), m.clone()))
+            .collect();
+        if c.anadir_modelos(&nuevos) == 0 {
+            return Ok(Vec::new());
+        }
+        Ok(vec![Cambio::nuevo(
+            format!("{id}/tarea.md"),
+            t.escribir(&c),
+        )])
+    }
+}
+
+#[cfg(test)]
+mod tests {
+    use super::*;
+    use crate::estado::prueba::{AHORA, EnMemoria, Extra, ana, estado, md, motivo};
+
+    const COSTE: &str = "## Coste\n\n| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |\n|---|---|---|---|---|---|---|---|---|---|---|\n| 2026-12-10T10:00:00Z | revision | agente:a1 | 1 | 1 | 1 | 1 | - | 4 | 1 | - |\n| 2026-12-10T11:00:00Z | implementacion | sesion:s1 | 1 | 1 | 1 | 1 | - | 4 | - | - |\n| 2026-12-10T12:00:00Z | revision | agente:a2 | 1 | 1 | 1 | 1 | - | 4 | 1 | - |\n";
+
+    fn tarea(estado_: &str) -> String {
+        let base = md(
+            "TASK-001",
+            estado_,
+            Some(ana().asignado()),
+            Extra::default(),
+        );
+        format!("{}\n{COSTE}", base.trim_end())
+    }
+
+    fn cuerpo_de(texto: &str) -> Result<Cuerpo, String> {
+        match crate::tarea::leer(texto).map_err(|e| format!("{e:?}"))? {
+            crate::tarea::Documento::Formato1(_, c) | crate::tarea::Documento::Formato2(_, c) => {
+                Ok(c)
+            }
+        }
+    }
+
+    /// Una linea de asistente con modelo.
+    fn linea(modelo: &str) -> String {
+        format!(
+            "{{\"type\":\"assistant\",\"message\":{{\"id\":\"x\",\"model\":\"{modelo}\",\"usage\":{{\"output_tokens\":3}}}}}}\n"
+        )
+    }
+
+    /// C2 de TASK-185a: lee el modelo de un agente y de una sesion de sus
+    /// transcripciones; la fuente sin transcripcion se nombra y no se
+    /// inventa; una fuente que ya tiene fila no se vuelve a leer; sin
+    /// carpeta de Claude Code, faltan todas.
+    #[test]
+    fn leer_modelos_de_las_transcripciones() -> Result<(), Box<dyn std::error::Error>> {
+        let dir = crate::git::prueba::carpeta("modelos-leer")?;
+        let sesion = dir.join("projects").join("p");
+        let sub = sesion.join("s0").join("subagents");
+        std::fs::create_dir_all(&sub)?;
+        std::fs::write(sub.join("agent-a1.jsonl"), linea("claude-sonnet-5-5"))?;
+        std::fs::write(sesion.join("s1.jsonl"), linea("claude-opus-5-5"))?;
+        let c = cuerpo_de(&tarea("en-curso"))?;
+        let (hallados, faltan) = leer_modelos(&c, Some(&dir));
+        assert_eq!(
+            hallados.into_iter().collect::<Vec<_>>(),
+            vec![
+                ("agente:a1".to_owned(), "claude-sonnet-5-5".to_owned()),
+                ("sesion:s1".to_owned(), "claude-opus-5-5".to_owned()),
+            ]
+        );
+        assert_eq!(faltan, vec!["agente:a2".to_owned()]);
+        let mut con = c.clone();
+        con.anadir_modelos(&BTreeMap::from([(
+            "agente:a1".to_owned(),
+            "claude-haiku-5-5".to_owned(),
+        )]));
+        let (hallados, _) = leer_modelos(&con, Some(&dir));
+        assert!(!hallados.contains_key("agente:a1"));
+        let (hallados, faltan) = leer_modelos(&c, None);
+        assert!(hallados.is_empty());
+        assert_eq!(faltan.len(), 3);
+        Ok(())
+    }
+
+    fn anotar(e: &EnMemoria, modelos: &[(&str, &str)]) -> Result<Vec<Cambio>, Fallo> {
+        let m = modelos
+            .iter()
+            .map(|(f, x)| ((*f).to_owned(), (*x).to_owned()))
+            .collect();
+        AnotarModelos::nueva("TASK-001", &ana(), m, AHORA).aplicar(e)
+    }
+
+    /// C2 de TASK-185a: la operacion anade solo las fuentes de `## Coste`
+    /// sin fila; repetir no cambia nada; una tarea cerrada se rechaza.
+    #[test]
+    fn la_operacion_es_idempotente_y_solo_en_abiertas() -> Result<(), String> {
+        let e = estado(&[("TASK-001", tarea("en-revision"))]);
+        let c = anotar(
+            &e,
+            &[("agente:a1", "claude-sonnet-5-5"), ("agente:zz", "x")],
+        )
+        .map_err(|f| format!("{f:?}"))?;
+        let texto = c.first().map(|c| c.contenido.clone()).unwrap_or_default();
+        let leido = cuerpo_de(&texto)?.modelos();
+        assert_eq!(
+            leido.into_iter().collect::<Vec<_>>(),
+            vec![("agente:a1".to_owned(), "claude-sonnet-5-5".to_owned())]
+        );
+        let otra = estado(&[("TASK-001", texto)]);
+        assert_eq!(
+            anotar(&otra, &[("agente:a1", "claude-sonnet-5-5")]).map(|c| c.len()),
+            Ok(0)
+        );
+        let cerrada = estado(&[("TASK-001", tarea("terminada"))]);
+        assert_eq!(
+            motivo(&anotar(&cerrada, &[("agente:a1", "m")])),
+            Some("terminada")
+        );
+        Ok(())
+    }
+}
diff --git a/crates/tc2/src/i18n/catalogo/ciclo.rs b/crates/tc2/src/i18n/catalogo/ciclo.rs
index 46c79add..57d1c7ad 100644
--- a/crates/tc2/src/i18n/catalogo/ciclo.rs
+++ b/crates/tc2/src/i18n/catalogo/ciclo.rs
@@ -63,6 +63,14 @@ crate::i18n::textos! {
         es: "la linea no tiene la forma de la autorrevision 4D: `- 4D — <sha>: ... N tests mutados` (o `- 4D ronda K — ...`, `- 4D menores — ...`)",
         en: "the line does not have the 4D self-review form: `- 4D — <sha>: ... N tests mutados` (or `- 4D ronda K — ...`, `- 4D menores — ...`)",
     }
+    USO_MODELOS {
+        es: "uso: modelos [--json] TASK-NNN",
+        en: "usage: modelos [--json] TASK-NNN",
+    }
+    QUE_MODELOS {
+        es: "Anota en ## Modelos el modelo que uso cada agente y sesion de ## Coste, leido de su transcripcion.",
+        en: "Records in ## Modelos the model each agent and session of ## Coste used, read from its transcript.",
+    }
     USO_DESCARTAR {
         es: "uso: descartar [--json] TASK-NNN \"<motivo>\"",
         en: "usage: descartar [--json] TASK-NNN \"<reason>\"",
diff --git a/crates/tc2/src/lib.rs b/crates/tc2/src/lib.rs
index 2a95efcd..ccfcba1a 100644
--- a/crates/tc2/src/lib.rs
+++ b/crates/tc2/src/lib.rs
@@ -195,6 +195,12 @@ where
                 ciclo::orden_autorrevision(&resto, e)
             })
         }
+        ciclo::modelos::NOMBRE => {
+            let claude = dir_claude();
+            de_una_tarea(ciclo::modelos::NOMBRE, (json, idioma), |e| {
+                ciclo::orden_modelos(&resto, e, claude.as_deref())
+            })
+        }
         ciclo::DESCARTAR => de_una_tarea(ciclo::DESCARTAR, (json, idioma), |e| {
             ciclo::orden_descartar(&resto, e)
         }),
@@ -1508,10 +1514,11 @@ mod tests {
     }
 
     /// MEN-2 de la ronda 1 de TASK-175: `autorrevision` (y `resultado`, de
-    /// TASK-184) llegan por el despacho a su orden: sin id, `uso`.
+    /// TASK-184, y `modelos`, de TASK-185a) llegan por el despacho a su
+    /// orden: sin id, `uso`.
     #[test]
     fn autorrevision_y_resultado_pasan_por_el_despacho() {
-        for orden in ["autorrevision", "resultado"] {
+        for orden in ["autorrevision", "resultado", "modelos"] {
             let s = ejecutar([orden]);
             assert_eq!(
                 (s.codigo, s.stdout),
diff --git a/crates/tc2/src/tarea/coste.rs b/crates/tc2/src/tarea/coste.rs
index cdf83472..077792cf 100644
--- a/crates/tc2/src/tarea/coste.rs
+++ b/crates/tc2/src/tarea/coste.rs
@@ -224,7 +224,7 @@ impl<'a> FilaCoste<'a> {
 
 /// Los ids de una fuente `sesion:a,dif:b`, con si son diferencia; vacio si
 /// no es de sesion (`idsDeFuente` de la 0.16, para el prefijo `sesion:`).
-fn ids_de_sesion(fuente: &str) -> Vec<(&str, bool)> {
+pub(super) fn ids_de_sesion(fuente: &str) -> Vec<(&str, bool)> {
     let Some(resto) = fuente.strip_prefix(PREFIJO_SESION) else {
         return Vec::new();
     };
diff --git a/crates/tc2/src/tarea/mod.rs b/crates/tc2/src/tarea/mod.rs
index d249462b..38c6b9bb 100644
--- a/crates/tc2/src/tarea/mod.rs
+++ b/crates/tc2/src/tarea/mod.rs
@@ -13,6 +13,7 @@
 mod coste;
 mod cuerpo;
 mod modelo;
+mod modelos;
 pub mod texto;
 pub(crate) mod yaml;
 
@@ -29,6 +30,7 @@ pub use modelo::{
     TERMINADA, TIPOS, Tarea, TareaV1, base_de, id_de_carpeta, id_primero, id_unico, id_valido,
     login_valido, rama_de_lote_valida, titulo_valido,
 };
+pub use modelos::{MODELOS, PREFIJO_AGENTE, PREFIJO_SESION, modelo_valido};
 
 /// Un `tarea.md` leido.
 // Se lee uno a uno y se destructura enseguida: la diferencia de tamano entre
diff --git a/crates/tc2/src/tarea/modelos.rs b/crates/tc2/src/tarea/modelos.rs
new file mode 100644
index 00000000..37d7c7e6
--- /dev/null
+++ b/crates/tc2/src/tarea/modelos.rs
@@ -0,0 +1,201 @@
+//! `## Modelos` de `tarea.md` (TASK-185a): el modelo que uso cada fuente de
+//! `## Coste` (`agente:<id>` o `sesion:<id>`), en una tabla aparte
+//! `| fuente | modelo |`. No es una columna de `## Coste` porque el plugin
+//! (`leerCostes` de la 0.16) descarta las filas que no tienen 9 u 11
+//! columnas (decision de Carlos del 2026-12-10).
+//!
+//! Se lee por cabecera, como `## Coste`. Sin la seccion o sin fila, el
+//! modelo de una fuente es «sin dato»: nunca se inventa. Escribir solo
+//! anade filas, nunca reescribe las que hay.
+//!
+//! Puro: no lee ficheros; los modelos salen de [`crate::transcripcion`].
+
+use std::collections::BTreeMap;
+
+use super::Cuerpo;
+use super::coste::ids_de_sesion;
+use crate::tabla_md::{celda, tabla};
+
+/// Titulo de la seccion.
+pub const MODELOS: &str = "Modelos";
+
+/// Cabecera de la tabla con su separador.
+const CABECERA_MODELOS: &str = "| fuente | modelo |\n|---|---|\n";
+
+/// Prefijo de la fuente de un subagente en `## Coste`.
+pub const PREFIJO_AGENTE: &str = "agente:";
+
+/// Prefijo de la fuente del hilo principal de una sesion.
+pub const PREFIJO_SESION: &str = "sesion:";
+
+/// Un modelo que cabe en una celda: letras, cifras, `.`, `-` y `_`, como
+/// los ids de modelo de Claude (`claude-sonnet-5-5`). Lo demas no se anota.
+pub fn modelo_valido(m: &str) -> bool {
+    !m.is_empty()
+        && m.len() <= 64
+        && m.bytes()
+            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_'))
+}
+
+impl Cuerpo {
+    /// Fuente -> modelo de `## Modelos`; las filas sin fuente o con un
+    /// modelo que no vale no cuentan, y la primera fila de una fuente gana.
+    pub fn modelos(&self) -> BTreeMap<String, String> {
+        let texto = self.seccion(MODELOS).map_or("", |s| s.texto.as_str());
+        let mut m = BTreeMap::new();
+        for f in tabla(texto) {
+            let fuente = celda(&f, "fuente").unwrap_or_default();
+            let modelo = celda(&f, "modelo").unwrap_or_default();
+            if !fuente.is_empty() && modelo_valido(modelo) {
+                m.entry(fuente.to_owned())
+                    .or_insert_with(|| modelo.to_owned());
+            }
+        }
+        m
+    }
+
+    /// Las fuentes de `## Coste` una a una, sin repetir y en orden: cada id
+    /// de `agente:a,b` como `agente:<id>` y cada sesion de `sesion:<id>` o
+    /// `sesion:dif:<id>` como `sesion:<id>`. `manual` no tiene modelo.
+    pub fn fuentes_de_coste(&self) -> Vec<String> {
+        let mut v: Vec<String> = Vec::new();
+        for f in self.costes() {
+            let ids: Vec<String> = match f.fuente.strip_prefix(PREFIJO_AGENTE) {
+                Some(resto) => resto
+                    .split(',')
+                    .map(str::trim)
+                    .filter(|s| !s.is_empty())
+                    .map(|id| format!("{PREFIJO_AGENTE}{id}"))
+                    .collect(),
+                None => ids_de_sesion(f.fuente)
+                    .into_iter()
+                    .map(|(id, _)| format!("{PREFIJO_SESION}{id}"))
+                    .collect(),
+            };
+            for id in ids {
+                if !v.contains(&id) {
+                    v.push(id);
+                }
+            }
+        }
+        v
+    }
+
+    /// Anade a `## Modelos` las fuentes de `nuevos` que aun no tienen fila,
+    /// en orden; las que ya la tienen o con un modelo que no vale se saltan.
+    /// Devuelve cuantas filas anadio.
+    pub fn anadir_modelos(&mut self, nuevos: &BTreeMap<String, String>) -> usize {
+        let ya = self.modelos();
+        // La fila sigue la cabecera que haya (se lee por cabecera: las
+        // columnas pueden ir en otro orden); sin tabla, la de siempre.
+        let cabecera: Vec<String> = self
+            .seccion(MODELOS)
+            .and_then(|s| s.texto.lines().find_map(crate::tabla_md::celdas))
+            .map(|c| c.into_iter().map(str::to_owned).collect())
+            .unwrap_or_else(|| vec!["fuente".to_owned(), "modelo".to_owned()]);
+        let mut n = 0;
+        for (fuente, modelo) in nuevos {
+            let fuente_valida = !fuente.is_empty() && !fuente.contains(['|', '\n', '\r']);
+            if ya.contains_key(fuente) || !fuente_valida || !modelo_valido(modelo) {
+                continue;
+            }
+            let celdas: Vec<&str> = cabecera
+                .iter()
+                .map(|k| match k.as_str() {
+                    "fuente" => fuente.as_str(),
+                    "modelo" => modelo.as_str(),
+                    _ => "-",
+                })
+                .collect();
+            self.anadir_fila(
+                MODELOS,
+                CABECERA_MODELOS,
+                &format!("| {} |\n", celdas.join(" | ")),
+            );
+            n += 1;
+        }
+        n
+    }
+}
+
+#[cfg(test)]
+mod tests {
+    use std::collections::BTreeMap;
+
+    use crate::tarea::{Cuerpo, Documento, leer};
+
+    const COSTE: &str = "## Coste\n\n| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |\n|---|---|---|---|---|---|---|---|---|---|---|\n| 2026-12-10T10:00:00Z | revision | agente:a1,b2 | 1 | 1 | 1 | 1 | - | 4 | 1 | - |\n| 2026-12-10T11:00:00Z | implementacion | sesion:s1 | 1 | 1 | 1 | 1 | - | 4 | - | - |\n| 2026-12-10T12:00:00Z | implementacion | sesion:dif:s1 | 1 | 1 | 1 | 1 | - | 4 | - | - |\n| 2026-12-10T13:00:00Z | diseno | manual | - | - | - | - | - | 9 | - | - |\n";
+
+    fn cuerpo(resto: &str) -> Result<Cuerpo, String> {
+        let base = crate::estado::prueba::md(
+            "TASK-001",
+            "en-curso",
+            None,
+            crate::estado::prueba::Extra::default(),
+        );
+        let md = format!("{}\n{resto}", base.trim_end());
+        match leer(&md).map_err(|e| format!("{e:?}"))? {
+            Documento::Formato1(_, c) | Documento::Formato2(_, c) => Ok(c),
+        }
+    }
+
+    fn mapa(pares: &[(&str, &str)]) -> BTreeMap<String, String> {
+        pares
+            .iter()
+            .map(|(f, m)| ((*f).to_owned(), (*m).to_owned()))
+            .collect()
+    }
+
+    /// C1 de TASK-185a: sin `## Modelos`, ningun modelo (sin dato, no
+    /// inventado); las fuentes de `## Coste` se parten por id, la sesion
+    /// `dif:` es la misma y `manual` no cuenta.
+    #[test]
+    fn sin_seccion_sin_modelos_y_fuentes_por_id() -> Result<(), String> {
+        let c = cuerpo(COSTE)?;
+        assert!(c.modelos().is_empty());
+        assert_eq!(
+            c.fuentes_de_coste(),
+            vec!["agente:a1", "agente:b2", "sesion:s1"]
+        );
+        Ok(())
+    }
+
+    /// C1 de TASK-185a: se lee por cabecera (columnas en otro orden), una
+    /// celda que no es un modelo no cuenta, y anadir solo escribe las
+    /// fuentes sin fila, sin tocar las que hay; repetir no anade nada.
+    #[test]
+    fn leer_y_anadir_sin_reescribir() -> Result<(), String> {
+        let mut c = cuerpo(&format!(
+            "{COSTE}\n## Modelos\n\n| modelo | fuente |\n|---|---|\n| claude-opus-5-5 | sesion:s1 |\n| a b | agente:zz |\n"
+        ))?;
+        assert_eq!(c.modelos(), mapa(&[("sesion:s1", "claude-opus-5-5")]));
+        let nuevos = mapa(&[
+            ("sesion:s1", "otro-modelo"),
+            ("agente:a1", "claude-sonnet-5-5"),
+            ("agente:b2", "con|barra"),
+        ]);
+        assert_eq!(c.anadir_modelos(&nuevos), 1);
+        assert_eq!(
+            c.modelos(),
+            mapa(&[
+                ("sesion:s1", "claude-opus-5-5"),
+                ("agente:a1", "claude-sonnet-5-5"),
+            ])
+        );
+        assert_eq!(c.anadir_modelos(&nuevos), 0);
+
+        let mut sin = cuerpo(COSTE)?;
+        assert_eq!(
+            sin.anadir_modelos(&mapa(&[("agente:a1", "claude-haiku-5-5")])),
+            1
+        );
+        let texto = sin.seccion(super::MODELOS).map(|s| s.texto.clone());
+        assert_eq!(
+            texto.as_deref(),
+            Some(
+                "## Modelos\n\n| fuente | modelo |\n|---|---|\n| agente:a1 | claude-haiku-5-5 |\n"
+            )
+        );
+        Ok(())
+    }
+}
diff --git a/crates/tc2/src/transcripcion.rs b/crates/tc2/src/transcripcion.rs
index 9f907811..44938e2e 100644
--- a/crates/tc2/src/transcripcion.rs
+++ b/crates/tc2/src/transcripcion.rs
@@ -144,20 +144,11 @@ fn campo(usage: &Map<String, Value>, k: &str) -> u64 {
 pub fn sumar_uso(texto: &str, incluir: impl Fn(&Map<String, Value>) -> bool) -> Option<Uso> {
     let mut por_id: HashMap<String, Uso> = HashMap::new();
     let mut sin_id: Vec<Uso> = Vec::new();
-    for linea in texto.lines() {
-        if linea.trim().is_empty() {
+    for obj in lineas_de_asistente(texto) {
+        if !incluir(&obj) {
             continue;
         }
-        let Ok(Value::Object(obj)) = serde_json::from_str::<Value>(linea) else {
-            continue;
-        };
-        if obj.get("type").and_then(Value::as_str) != Some("assistant") || !incluir(&obj) {
-            continue;
-        }
-        let Some(mensaje) = obj.get("message").and_then(Value::as_object) else {
-            continue;
-        };
-        let Some(usage) = mensaje.get("usage").and_then(Value::as_object) else {
+        let Some((mensaje, usage)) = mensaje_con_uso(&obj) else {
             continue;
         };
         let uso = Uso {
@@ -205,6 +196,102 @@ pub fn ruta_de_sesion(config: &Path, id: &str) -> Result<PathBuf, &'static str>
     }
 }
 
+/// Las lineas de asistente de una transcripcion como objetos JSON; lo que
+/// no es JSON (la ultima linea a medio escribir) se salta.
+fn lineas_de_asistente(texto: &str) -> impl Iterator<Item = Map<String, Value>> + '_ {
+    texto.lines().filter_map(|linea| {
+        let Ok(Value::Object(obj)) = serde_json::from_str::<Value>(linea.trim()) else {
+            return None;
+        };
+        (obj.get("type").and_then(Value::as_str) == Some("assistant")).then_some(obj)
+    })
+}
+
+/// Un objeto JSON de una transcripcion.
+type Objeto = Map<String, Value>;
+
+/// El `message` de una linea de asistente con su `usage`, si los trae.
+fn mensaje_con_uso(obj: &Objeto) -> Option<(&Objeto, &Objeto)> {
+    let mensaje = obj.get("message").and_then(Value::as_object)?;
+    let usage = mensaje.get("usage").and_then(Value::as_object)?;
+    Some((mensaje, usage))
+}
+
+/// El modelo que uso la transcripcion `texto` (TASK-185a): el de mas
+/// tokens de salida entre sus lineas de asistente con `message.model` y
+/// `usage` (cada `message.id` una vez, con su ultima aparicion; con empate,
+/// el primero por nombre). Los que no son un id de modelo
+/// ([`crate::tarea::modelo_valido`], p. ej. `<synthetic>`) no cuentan.
+/// `None` si ninguna linea lo dice.
+pub fn modelo_de(texto: &str) -> Option<String> {
+    let mut por_id: HashMap<String, (String, u64)> = HashMap::new();
+    let mut sin_id: Vec<(String, u64)> = Vec::new();
+    for obj in lineas_de_asistente(texto) {
+        let Some((mensaje, usage)) = mensaje_con_uso(&obj) else {
+            continue;
+        };
+        let Some(modelo) = mensaje
+            .get("model")
+            .and_then(Value::as_str)
+            .filter(|m| crate::tarea::modelo_valido(m))
+        else {
+            continue;
+        };
+        let par = (modelo.to_owned(), campo(usage, "output_tokens"));
+        match mensaje.get("id").and_then(Value::as_str) {
+            Some(id) if !id.is_empty() => {
+                por_id.insert(id.to_owned(), par);
+            }
+            _ => sin_id.push(par),
+        }
+    }
+    let mut salida: std::collections::BTreeMap<String, u64> = std::collections::BTreeMap::new();
+    for (m, s) in por_id.into_values().chain(sin_id) {
+        let t = salida.entry(m).or_default();
+        *t = t.saturating_add(s);
+    }
+    let mut mejor: Option<(String, u64)> = None;
+    for (m, s) in salida {
+        if mejor.as_ref().is_none_or(|(_, b)| s > *b) {
+            mejor = Some((m, s));
+        }
+    }
+    mejor.map(|(m, _)| m)
+}
+
+/// La transcripcion del subagente `id` (TASK-185a):
+/// `<config>/projects/*/*/subagents/agent-<id>.jsonl`. Un id que no vale
+/// ([`sesion_valida`]), `id-invalido`; ninguna, `sin-transcripcion`; mas de
+/// una, `agente-ambiguo`.
+pub fn ruta_de_agente(config: &Path, id: &str) -> Result<PathBuf, &'static str> {
+    if !sesion_valida(id) {
+        return Err("id-invalido");
+    }
+    let nombre = format!("agent-{id}.jsonl");
+    let mut halladas = Vec::new();
+    for proyecto in std::fs::read_dir(config.join("projects"))
+        .into_iter()
+        .flatten()
+        .flatten()
+    {
+        for sesion in std::fs::read_dir(proyecto.path())
+            .into_iter()
+            .flatten()
+            .flatten()
+        {
+            let p = sesion.path().join("subagents").join(&nombre);
+            if p.is_file() {
+                halladas.push(p);
+            }
+        }
+    }
+    match halladas.as_slice() {
+        [] => Err("sin-transcripcion"),
+        [una] => Ok(una.clone()),
+        _ => Err("agente-ambiguo"),
+    }
+}
+
 /// Lo que hace falta para medir una sesion al parar una tarea.
 pub struct Medida<'a> {
     /// Carpeta de configuracion de Claude Code; `None` si no se sabe.
@@ -407,4 +494,58 @@ mod tests {
         std::fs::remove_dir_all(&dir)?;
         Ok(())
     }
+    /// Una linea de asistente con modelo, id y tokens de salida.
+    fn con_modelo(id: &str, modelo: &str, salida: u64) -> String {
+        let id = if id.is_empty() {
+            String::new()
+        } else {
+            format!("\"id\":\"{id}\",")
+        };
+        format!(
+            "{{\"type\":\"assistant\",\"message\":{{{id}\"model\":\"{modelo}\",\"usage\":{{\"output_tokens\":{salida}}}}}}}\n"
+        )
+    }
+
+    /// C2 de TASK-185a: el modelo de mas tokens de salida; cada id una vez
+    /// con su ultima aparicion (el streaming repite el id); `<synthetic>` y
+    /// las lineas sin modelo no cuentan; sin ninguna, `None`.
+    #[test]
+    fn modelo_de_la_transcripcion() {
+        let texto = [
+            con_modelo("m1", "claude-sonnet-5-5", 10),
+            con_modelo("m1", "claude-sonnet-5-5", 30),
+            con_modelo("", "claude-haiku-5-5", 20),
+            con_modelo("m2", "<synthetic>", 500),
+            "no es json\n".to_owned(),
+        ]
+        .concat();
+        assert_eq!(modelo_de(&texto).as_deref(), Some("claude-sonnet-5-5"));
+        let mas = format!("{texto}{}", con_modelo("m3", "claude-haiku-5-5", 11));
+        assert_eq!(modelo_de(&mas).as_deref(), Some("claude-haiku-5-5"));
+        let empate = [con_modelo("a", "zeta", 5), con_modelo("b", "alfa", 5)].concat();
+        assert_eq!(modelo_de(&empate).as_deref(), Some("alfa"));
+        assert_eq!(modelo_de(&con_modelo("m2", "<synthetic>", 5)), None);
+        assert_eq!(modelo_de(""), None);
+    }
+
+    /// C2 de TASK-185a: la transcripcion de un subagente por su id, en la
+    /// carpeta de la sesion que lo lanzo; ninguna, una o mas de una; un id
+    /// con ruta no se compone.
+    #[test]
+    fn transcripcion_del_agente() -> Result<(), Box<dyn std::error::Error>> {
+        let dir = crate::git::prueba::carpeta("transcripcion-agente")?;
+        let sub = |p: &str, s: &str| dir.join("projects").join(p).join(s).join("subagents");
+        assert_eq!(ruta_de_agente(&dir, "a1"), Err("sin-transcripcion"));
+        std::fs::create_dir_all(sub("p", "s1"))?;
+        std::fs::write(sub("p", "s1").join("agent-a1.jsonl"), "")?;
+        assert_eq!(
+            ruta_de_agente(&dir, "a1"),
+            Ok(sub("p", "s1").join("agent-a1.jsonl"))
+        );
+        assert_eq!(ruta_de_agente(&dir, "../a1"), Err("id-invalido"));
+        std::fs::create_dir_all(sub("q", "s2"))?;
+        std::fs::write(sub("q", "s2").join("agent-a1.jsonl"), "")?;
+        assert_eq!(ruta_de_agente(&dir, "a1"), Err("agente-ambiguo"));
+        Ok(())
+    }
 }
````

## Excluido del diff (7 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-185a/planificacion/brainstorm/peticion-brainstorm-arquitectura-1.md | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-185a/planificacion/brainstorm/peticion-brainstorm-riesgos-1.md      | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-185a/planificacion/brainstorm/peticion-unificador-1.md              | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-185a/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md   | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-185a/planificacion/brainstorm/salida-brainstorm-riesgos-1.md        | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-185a/planificacion/plan-final.md                                    | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-185a/tarea.md                                                       | 9 ++++++++-
 7 files changed, 8 insertions(+), 1 deletion(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `nueva` (crates/tc2/src/ciclo/modelos.rs:73) ~ `nueva` (crates/tc2/src/alta.rs:54), `nueva` (crates/tc2/src/alta.rs:323), `nueva` (crates/tc2/src/ciclo/autorrevision.rs:36) y 67 mas
- `nombre` (crates/tc2/src/ciclo/modelos.rs:82) ~ `nombre` (crates/tc2/src/alta.rs:402), `nombre` (crates/tc2/src/auto/fase.rs:24), `nombre` (crates/tc2/src/carril.rs:39) y 57 mas
- `anotacion` (crates/tc2/src/ciclo/modelos.rs:86) ~ `anotacion` (crates/tc2/src/alta.rs:405), `anotacion` (crates/tc2/src/ciclo/autorrevision.rs:49), `anotacion` (crates/tc2/src/ciclo/liberar.rs:225) y 37 mas
- `exige_red` (crates/tc2/src/ciclo/modelos.rs:96) ~ `exige_red` (crates/tc2/src/alta.rs:408), `exige_red` (crates/tc2/src/ciclo/autorrevision.rs:59), `exige_red` (crates/tc2/src/ciclo/autorrevision.rs:166) y 36 mas
- `aplicar` (crates/tc2/src/ciclo/modelos.rs:102) ~ `aplica` (crates/tc2/src/inventario.rs:779), `aplicar` (crates/tc2/src/alta.rs:412), `aplicar` (crates/tc2/src/ciclo/autorrevision.rs:65) y 40 mas
- `tarea` (crates/tc2/src/ciclo/modelos.rs:134) ~ `tarea` (crates/tc2/src/ciclo/operacion.rs:123), `tarea` (crates/tc2/src/lote/mod.rs:883), `tarea` (crates/tc2/src/lote/planificar.rs:143) y 10 mas
- `linea` (crates/tc2/src/ciclo/modelos.rs:153) ~ `linea` (crates/tc2/src/auto/mod.rs:108), `linea` (crates/tc2/src/contrato.rs:153), `linea` (crates/tc2/src/desinstalar/mod.rs:214) y 20 mas
- `anotar` (crates/tc2/src/ciclo/modelos.rs:194) ~ `anotar` (crates/tc2/src/ciclo/autorrevision.rs:125), `anotar` (crates/tc2/src/estado/frescura.rs:323), `Anotar` (crates/tc2/src/lote/diario.rs:373) y 6 mas
- `modelos` (crates/tc2/src/tarea/modelos.rs:43) ~ `modelo` (crates/tc2/src/plataforma/puertas.rs:199), `modelo` (crates/tc2/src/seleccion/tabla.rs:258), `modelo` (crates/tc2/tests/plataforma.rs:19) y 3 mas
- `cuerpo` (crates/tc2/src/tarea/modelos.rs:129) ~ `cuerpo` (crates/tc2/src/plataforma/operaciones.rs:508), `cuerpo` (crates/tc2/src/referencia.rs:38), `Cuerpo` (crates/tc2/src/tarea/cuerpo.rs:61) y 1 mas
- `mapa` (crates/tc2/src/tarea/modelos.rs:142) ~ `mapa` (xtask/src/workflows.rs:148)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `anotacion` (crates/tc2/src/ciclo/modelos.rs:86) ~ `anotacion` (crates/tc2/src/ciclo/autorrevision.rs:49): 100 %
- `anotacion` (crates/tc2/src/ciclo/modelos.rs:86) ~ `anotacion` (crates/tc2/src/ciclo/resultado.rs:63): 100 %
- `anotacion` (crates/tc2/src/ciclo/modelos.rs:86) ~ `anotacion` (crates/tc2/src/plan/aprobar.rs:155): 93 %
- `anotacion` (crates/tc2/src/ciclo/modelos.rs:86) ~ `anotacion` (crates/tc2/src/plan/aprobar.rs:507): 93 %
- `anotacion` (crates/tc2/src/ciclo/modelos.rs:86) ~ `anotacion` (crates/tc2/src/toma/operacion.rs:140): 93 %
- `anotacion` (crates/tc2/src/ciclo/modelos.rs:86) ~ `anotacion` (crates/tc2/src/plan/aprobar.rs:361): 92 %
- `modelo_valido` (crates/tc2/src/tarea/modelos.rs:33) ~ `nombre_valido` (crates/tc2/src/importar/fichero.rs:138): 86 %

