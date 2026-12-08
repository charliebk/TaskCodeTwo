# Peticion de revision — TASK-089a (ronda 1)

- Tarea: TASK-089a — datos de eleccion, hallazgos desglosados y escapados (parte a de TASK-089)
- Rama revisada: feature/task-089-f8-6-medicion-del-acierto-de-skills-agen
- Rama base: develop
- Commit revisado (HEAD): 90e203543eadf440dea4e4008106765ab2627391
- Fecha: 2026-12-08
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-089a (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-089a/tarea.md
- tareas/03-en-revision/TASK-089a/planificacion/
- crates/tc2/src/lote/informe.rs
- crates/tc2/src/metricas/acierto.rs
- crates/tc2/src/metricas/agregado.rs
- crates/tc2/src/metricas/fila.rs
- crates/tc2/src/metricas/hallazgos.rs
- crates/tc2/src/metricas/informe.rs
- crates/tc2/src/metricas/mod.rs
- crates/tc2/src/tarea/coste.rs

## Commits a revisar (git log develop..HEAD)

````
90e20354 chore(TASK-089a): autorrevision
121374bc feat(TASK-089a): datos de acierto en metricas: eleccion por rol, hallazgos unicos y escapados
89294f2b chore(TASK-089a): tarea en curso
````

## Diff de tu dominio (8 fichero(s) de 8; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/lote/informe.rs b/crates/tc2/src/lote/informe.rs
index 8f356596..80c61cb5 100644
--- a/crates/tc2/src/lote/informe.rs
+++ b/crates/tc2/src/lote/informe.rs
@@ -276,6 +276,7 @@ mod tests {
             veredicto_ronda1: None,
             a_la_primera: false,
             carril: None,
+            acierto: Default::default(),
         }
     }
 
diff --git a/crates/tc2/src/metricas/acierto.rs b/crates/tc2/src/metricas/acierto.rs
new file mode 100644
index 00000000..2b47badd
--- /dev/null
+++ b/crates/tc2/src/metricas/acierto.rs
@@ -0,0 +1,203 @@
+//! Datos para medir el acierto de la eleccion de skills, agentes y modelo
+//! (F8-6, RF-15; ADR F1-15 decision 12): que se eligio por rol, los
+//! hallazgos unicos con su revisora, clase y ronda, los tokens de revision
+//! por revisora y los escapados de puertas.
+//!
+//! Puro: trabaja sobre lo que [`super::fila`] ya leyo.
+
+use std::collections::BTreeMap;
+
+use crate::hallazgos::Clase;
+use crate::tarea::{Cuerpo, Documento, Rol};
+
+use super::hallazgos::HallazgoUnico;
+
+/// Los roles, en el orden de [`DatosAcierto::eleccion`].
+pub const ROLES: [&str; 3] = ["diseno", "implementacion", "revision"];
+
+/// Agente de diseno que cubre la clase `puerta-seguridad` (F1-15, S03).
+const AGENTE_RIESGOS: &str = "brainstorm-riesgos";
+
+/// Aviso de la seleccion cuando `puertas-seguridad` no tiene revisora.
+const AVISO_PUERTAS_SIN_REVISORA: &str = "dominio-sin-revisora:puertas-seguridad";
+
+/// Lo elegido para un rol.
+#[derive(Debug, Clone, PartialEq, Eq, Default)]
+pub struct Eleccion {
+    pub modelo: Option<String>,
+    pub agentes: Vec<String>,
+    pub skills: Vec<String>,
+    /// Ids de las filas de las tablas de F1-15 que se aplicaron (2.0).
+    pub reglas: Vec<String>,
+    pub avisos: Vec<String>,
+    /// Con que tareas se compara: el `M0x` de `tabla-modelo` (2.0) o
+    /// `016/<tipo>/<complejidad>` (0.16); `None` si no hay.
+    pub estrato: Option<String>,
+}
+
+/// Lo que se cruza de una tarea para medir el acierto.
+#[derive(Debug, Clone, PartialEq, Eq, Default)]
+pub struct DatosAcierto {
+    /// Por rol, en el orden de [`ROLES`].
+    pub eleccion: [Eleccion; 3],
+    /// Hallazgos unicos; `None` sin dato (sin informes o sin tabla).
+    pub hallazgos: Option<Vec<HallazgoUnico>>,
+    /// Tokens de las filas de revision de `## Coste`, por revisora.
+    pub tokens_revisora: BTreeMap<String, u64>,
+    /// Escapados de puertas (2.0); `None` en la 0.16, que no anota la
+    /// eleccion de diseno ni los avisos.
+    pub escapados: Option<u32>,
+}
+
+impl Eleccion {
+    fn de_rol(r: &Rol) -> Self {
+        // Revision: el agente singular de F1-9 tambien es un agente elegido.
+        let mut agentes = r.agentes.clone();
+        if let Some(a) = &r.agente
+            && !agentes.contains(a)
+        {
+            agentes.push(a.clone());
+        }
+        Eleccion {
+            modelo: r.modelo.clone(),
+            agentes,
+            skills: r.skills.clone(),
+            reglas: r.reglas.clone(),
+            avisos: r.avisos.clone(),
+            estrato: r.reglas.first().filter(|id| id.starts_with('M')).cloned(),
+        }
+    }
+}
+
+/// La eleccion por rol de `doc`: `roles` en el formato 2; en el 1,
+/// `modelo_sugerido` para los tres roles, `skills_recomendados` en la
+/// implementacion y `agente_revisor` en la revision.
+pub fn eleccion(doc: &Documento) -> [Eleccion; 3] {
+    match doc {
+        Documento::Formato2(t, _) => [
+            Eleccion::de_rol(&t.roles.diseno),
+            Eleccion::de_rol(&t.roles.implementacion),
+            Eleccion::de_rol(&t.roles.revision),
+        ],
+        Documento::Formato1(t, _) => {
+            let base = Eleccion {
+                modelo: Some(t.modelo_sugerido.clone()).filter(|m| !m.is_empty()),
+                estrato: Some(format!(
+                    "016/{}/{}",
+                    t.tipo,
+                    t.complejidad.as_deref().unwrap_or("-")
+                )),
+                ..Eleccion::default()
+            };
+            let mut implementacion = base.clone();
+            implementacion.skills.clone_from(&t.skills_recomendados);
+            let mut revision = base.clone();
+            revision.agentes = vec![t.agente_revisor.clone()]
+                .into_iter()
+                .filter(|a| !a.is_empty())
+                .collect();
+            [base, implementacion, revision]
+        }
+    }
+}
+
+/// Tokens de las filas `revision` de `## Coste` por revisora; las filas sin
+/// revisora (`-`) o sin total entero no cuentan.
+pub fn tokens_por_revisora(cuerpo: &Cuerpo) -> BTreeMap<String, u64> {
+    let mut m = BTreeMap::new();
+    for f in cuerpo.costes() {
+        let total = f.numeros[5].parse::<u64>();
+        if f.fase == "revision"
+            && !f.revisor.is_empty()
+            && f.revisor != "-"
+            && let Ok(n) = total
+        {
+            let v: &mut u64 = m.entry(f.revisor.to_owned()).or_default();
+            *v = v.saturating_add(n);
+        }
+    }
+    m
+}
+
+/// Escapados (F1-15 decision 12): hallazgos IMPORTANTES o CRITICOS de clase
+/// `puerta-seguridad` cuando el diseno no lanzo el rol de riesgos o la
+/// revision avisa de que `puertas-seguridad` no tiene revisora. Las demas
+/// clases no cuentan: el ADR solo fija su rol de diseno para puertas.
+pub fn escapados(eleccion: &[Eleccion; 3], hallazgos: &[HallazgoUnico]) -> u32 {
+    let [diseno, _, revision] = eleccion;
+    let sin_riesgos = !diseno
+        .agentes
+        .iter()
+        .any(|a| a.rsplit(':').next() == Some(AGENTE_RIESGOS));
+    let sin_revisora = revision
+        .avisos
+        .iter()
+        .any(|a| a == AVISO_PUERTAS_SIN_REVISORA);
+    if !(sin_riesgos || sin_revisora) {
+        return 0;
+    }
+    let n = hallazgos
+        .iter()
+        .filter(|h| h.clase == Some(Clase::PuertaSeguridad) && matches!(h.severidad, Some(0 | 1)))
+        .count();
+    u32::try_from(n).unwrap_or(u32::MAX)
+}
+
+#[cfg(test)]
+mod tests {
+    use super::*;
+
+    fn h(id: &str, sev: usize, clase: Clase) -> HallazgoUnico {
+        HallazgoUnico {
+            revisora: "code-quality-reviewer".to_owned(),
+            id: id.to_owned(),
+            severidad: Some(sev),
+            clase: Some(clase),
+            primera_ronda: 1,
+        }
+    }
+
+    fn roles(diseno: &[&str], avisos: &[&str]) -> [Eleccion; 3] {
+        let mut e: [Eleccion; 3] = Default::default();
+        e[0].agentes = diseno.iter().map(|s| (*s).to_owned()).collect();
+        e[2].avisos = avisos.iter().map(|s| (*s).to_owned()).collect();
+        e
+    }
+
+    /// TASK-089a, criterio 3: solo cuentan IMPORTANTES y CRITICOS de
+    /// `puerta-seguridad`, y solo sin el rol de riesgos o con el aviso de
+    /// dominio sin revisora.
+    #[test]
+    fn escapados_de_puertas() {
+        let hs = [
+            h("IMP-1", 1, Clase::PuertaSeguridad),
+            h("CRI-1", 0, Clase::PuertaSeguridad),
+            h("MEN-1", 2, Clase::PuertaSeguridad),
+            h("IMP-2", 1, Clase::Correccion),
+        ];
+        let con_riesgos = [
+            "taskcode-plugin:brainstorm-arquitectura",
+            "taskcode-plugin:brainstorm-riesgos",
+        ];
+        assert_eq!(escapados(&roles(&con_riesgos, &[]), &hs), 0);
+        assert_eq!(
+            escapados(
+                &roles(&["taskcode-plugin:brainstorm-arquitectura"], &[]),
+                &hs
+            ),
+            2
+        );
+        assert_eq!(
+            escapados(&roles(&con_riesgos, &[AVISO_PUERTAS_SIN_REVISORA]), &hs),
+            2
+        );
+        assert_eq!(
+            escapados(
+                &roles(&con_riesgos, &["dominio-sin-revisora:rendimiento"]),
+                &hs
+            ),
+            0
+        );
+        assert_eq!(escapados(&roles(&[], &[]), &hs[3..]), 0);
+    }
+}
diff --git a/crates/tc2/src/metricas/agregado.rs b/crates/tc2/src/metricas/agregado.rs
index 180485a1..925b28fc 100644
--- a/crates/tc2/src/metricas/agregado.rs
+++ b/crates/tc2/src/metricas/agregado.rs
@@ -172,6 +172,7 @@ mod tests {
             veredicto_ronda1: None,
             a_la_primera: false,
             carril: None,
+            acierto: Default::default(),
         }
     }
 
diff --git a/crates/tc2/src/metricas/fila.rs b/crates/tc2/src/metricas/fila.rs
index c9c1ce22..c3d12e5e 100644
--- a/crates/tc2/src/metricas/fila.rs
+++ b/crates/tc2/src/metricas/fila.rs
@@ -26,9 +26,11 @@ use crate::estimacion::real::{Paso, sin_pausas, ventanas_pausa};
 use crate::hallazgos::InformeTarea;
 use crate::tarea::{Cuerpo, Documento, FilaTransicion};
 
+use super::acierto::{DatosAcierto, eleccion, escapados, tokens_por_revisora};
 use super::hallazgos::{
     Informe016, ResumenHallazgos, VeredictoInforme, aprobada_a_la_primera_016,
-    aprobada_a_la_primera_20, resumir_016, resumir_20, veredicto_ronda1_016, veredicto_ronda1_20,
+    aprobada_a_la_primera_20, desglose_016, desglose_20, resumir_016, resumir_20,
+    veredicto_ronda1_016, veredicto_ronda1_20,
 };
 
 /// Las fases de los tokens, en el orden de [`Fila::tokens`] (F8-2: cinco
@@ -75,6 +77,8 @@ pub struct Fila {
     pub a_la_primera: bool,
     /// Carril del frontmatter (2.0); las de la 0.16 no lo tienen.
     pub carril: Option<String>,
+    /// Lo que se cruza para medir el acierto de la eleccion (F8-6).
+    pub acierto: DatosAcierto,
 }
 
 impl Fila {
@@ -155,6 +159,8 @@ pub fn fila(proyecto: &str, doc: &Documento, informes: &[&str]) -> Fila {
     };
     let mut f = fila_vacia(proyecto, id, estado, tokens);
     f.carril = carril;
+    f.acierto.eleccion = eleccion(doc);
+    f.acierto.tokens_revisora = tokens_por_revisora(cuerpo);
     let solo_nombres: Vec<&str> = informes
         .iter()
         .filter(|n| ronda_de_informe(n).is_some() || es_revision_ia(n))
@@ -182,6 +188,7 @@ fn fila_vacia(proyecto: &str, id: &str, estado: &str, tokens: [Option<u64>; 5])
         veredicto_ronda1: None,
         a_la_primera: false,
         carril: None,
+        acierto: DatosAcierto::default(),
     }
 }
 
@@ -224,11 +231,13 @@ pub fn con_hallazgos(
             f.rondas = json.iter().map(|i| i.ronda).max().filter(|n| *n > 0);
             let v1 = veredicto_ronda1_20(&json);
             f.hallazgos = resumir_20(&json);
+            f.acierto.hallazgos = desglose_20(&json);
             f.veredicto_ronda1 = None;
             f.a_la_primera = aprobada_a_la_primera_20(f.rondas, v1);
         }
         _ => {
             f.hallazgos = resumir_016(&md);
+            f.acierto.hallazgos = desglose_016(&md);
             f.veredicto_ronda1 = veredicto_ronda1_016(&md);
             if f.rondas.is_none() {
                 f.rondas = rondas_de_nombres(nombres);
@@ -236,6 +245,9 @@ pub fn con_hallazgos(
             f.a_la_primera = aprobada_a_la_primera_016(f.rondas, f.veredicto_ronda1);
         }
     }
+    if let (Documento::Formato2(..), Some(hs)) = (doc, &f.acierto.hallazgos) {
+        f.acierto.escapados = Some(escapados(&f.acierto.eleccion, hs));
+    }
     f
 }
 
@@ -391,6 +403,100 @@ pub(crate) mod tests {
         Ok(())
     }
 
+    /// TASK-089a, criterio 2: la fila lleva la eleccion por rol (0.16:
+    /// `modelo_sugerido` en los tres, skills en implementacion, revisora
+    /// del frontmatter; 2.0: `roles`, con el `M0x` como estrato), los tokens
+    /// de revision por revisora de `## Coste` y, en la 2.0, los escapados.
+    #[test]
+    fn fila_lleva_la_eleccion_y_los_escapados() -> Result<(), Box<dyn std::error::Error>> {
+        let md = md_016(&[]).replace("skills_recomendados: []", "skills_recomendados: [rust-wasm-reviewer]")
+            + "
+## Coste
+
+| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
+|---|---|---|---|---|---|---|---|---|---|---|
+               | 2026-12-08T20:46:27Z | revision | agente:a | 1 | 1 | 1 | 1 | 1 | 100 | 1 | rust-wasm-reviewer |
+               | 2026-12-08T21:46:27Z | revision | agente:b | 1 | 1 | 1 | 1 | 1 | 50 | 2 | rust-wasm-reviewer |
+               | 2026-12-08T22:46:27Z | revision | manual | 1 | 1 | 1 | 1 | 1 | 7 | - | - |
+";
+        let f = fila("p", &crate::tarea::leer(&md)?, &[]);
+        let [d, i, r] = &f.acierto.eleccion;
+        assert_eq!(d.modelo.as_deref(), Some("sonnet"));
+        assert_eq!(r.modelo.as_deref(), Some("sonnet"));
+        assert_eq!(i.skills, ["rust-wasm-reviewer"]);
+        assert_eq!(r.agentes, ["general-purpose"]);
+        assert_eq!(d.estrato.as_deref(), Some("016/feature/media"));
+        assert_eq!(
+            f.acierto.tokens_revisora.get("rust-wasm-reviewer"),
+            Some(&150)
+        );
+        assert_eq!(f.acierto.tokens_revisora.len(), 1);
+        assert_eq!(f.acierto.escapados, None);
+
+        let md2 = "---
+formato: 2
+id: TASK-090
+titulo: \"x\"
+tipo: feature
+sprint: 8
+etiquetas: []
+complejidad: media
+carril: completo
+estado: terminada
+motivo: null
+plan_aprobado: true
+rama: null
+asignado_a: null
+roles:
+  diseno: {modelo: opus, skills: [], regla: null, agentes: [taskcode-plugin:brainstorm-arquitectura], reglas: [M02, S01]}
+  implementacion: {modelo: sonnet, skills: [], regla: null, reglas: [M02]}
+  revision: {agente: taskcode-plugin:code-quality-reviewer, modelo: sonnet, skills: [], regla: null, reglas: [S05, M02]}
+estimacion: null
+tokens_diseno: 10
+tokens_implementacion: 20
+tokens_revision: 30
+tokens_verificacion: null
+tokens_operaciones_git: null
+creado: 2026-12-05
+actualizado: 2026-12-05
+dependencias: []
+---
+## Objetivo
+
+x.
+";
+        let doc = crate::tarea::leer(md2)?;
+        let aceptado: crate::hallazgos::AceptadoDe = serde_json::from_str(
+            r#"{"revisora":"rev:a","hallazgo":{"id":"IMP-1","severidad":"IMPORTANTE","clase":"puerta-seguridad","fichero":"a.txt","linea":1,"descripcion":"d","evidencia":{"tipo":"borde","entrada":"x","esperado":"1","obtenido":"2"}},"ronda":1,"estado":"abierto"}"#,
+        )?;
+        let informe = InformeTarea::nuevo(
+            "TASK-090",
+            (1, &"c".repeat(40), 1),
+            ("failure", crate::hallazgos::Dictamen::Rojo),
+            "r",
+            vec![aceptado],
+        );
+        let json = serde_json::to_string(&informe)?;
+        let nombre = "revision-ia-cccccccccccc.json";
+        let f = con_hallazgos(
+            fila("p", &doc, &[nombre]),
+            &doc,
+            &[nombre],
+            &[Some(json.to_owned())],
+        );
+        let [d, i, r] = &f.acierto.eleccion;
+        assert_eq!(d.modelo.as_deref(), Some("opus"));
+        assert_eq!(d.estrato.as_deref(), Some("M02"));
+        assert_eq!(i.estrato.as_deref(), Some("M02"));
+        // La primera regla de la revision no es de `tabla-modelo`: sin estrato.
+        assert_eq!(r.estrato, None);
+        assert_eq!(r.agentes, ["taskcode-plugin:code-quality-reviewer"]);
+        assert_eq!(f.acierto.hallazgos.as_ref().map(Vec::len), Some(1));
+        // Sin `brainstorm-riesgos` en el diseno, el IMPORTANTE de puertas escapa.
+        assert_eq!(f.acierto.escapados, Some(1));
+        Ok(())
+    }
+
     #[test]
     fn rondas_por_el_mayor_informe() -> Result<(), ErrorTarea> {
         let d = doc_016(&[("2026-11-01T10:00:00Z", "finish", "0.16.1")])?;
diff --git a/crates/tc2/src/metricas/hallazgos.rs b/crates/tc2/src/metricas/hallazgos.rs
index 0bc16142..6aa90958 100644
--- a/crates/tc2/src/metricas/hallazgos.rs
+++ b/crates/tc2/src/metricas/hallazgos.rs
@@ -4,7 +4,7 @@
 
 use std::collections::BTreeMap;
 
-use crate::hallazgos::{Dictamen, InformeTarea, Severidad};
+use crate::hallazgos::{Clase, Dictamen, InformeTarea, Severidad};
 use crate::tabla_md::celdas;
 
 /// CRITICO, IMPORTANTE, MENOR, desconocida (indice en [`ResumenHallazgos::por_severidad`]).
@@ -45,6 +45,24 @@ pub struct ResumenHallazgos {
 pub struct HallazgoLeido {
     pub id: String,
     pub severidad: Option<usize>,
+    /// Columna `Clase` (F1-15 decision 12); `None` sin columna o con un
+    /// valor fuera de la lista cerrada.
+    pub clase: Option<Clase>,
+}
+
+/// Un hallazgo de una tarea contado una vez por `(revisora, id)` (F8-6):
+/// severidad y clase como en [`resumir_016`] / [`resumir_20`], y la primera
+/// ronda en que aparecio.
+#[derive(Debug, Clone, PartialEq, Eq)]
+pub struct HallazgoUnico {
+    /// Revisora (sufijo del informe 0.16, vacio sin fragmentar).
+    pub revisora: String,
+    /// Id en mayusculas.
+    pub id: String,
+    /// Indice en [`SEVERIDADES`]; `None` si no se reconoce.
+    pub severidad: Option<usize>,
+    pub clase: Option<Clase>,
+    pub primera_ronda: u32,
 }
 
 /// `true` si `rondas == 1` y el veredicto de la ronda 1 fue aprobada (0.16).
@@ -264,6 +282,7 @@ pub fn leer_tabla_016(texto: &str) -> Option<Vec<HallazgoLeido>> {
     let i_id = indice_columna(&cab, "id")?;
     let i_estado = indice_columna(&cab, "estado")?;
     let i_sev = indice_columna(&cab, "severidad");
+    let i_clase = indice_columna(&cab, "clase");
     let mut out = Vec::new();
     i += 1;
     while i < lineas.len() {
@@ -290,20 +309,23 @@ pub fn leer_tabla_016(texto: &str) -> Option<Vec<HallazgoLeido>> {
             continue;
         }
         let severidad = severidad_de(sev_celda);
+        let clase = i_clase
+            .and_then(|ix| c.get(ix))
+            .map(|s| s.trim().trim_matches('`').to_ascii_lowercase())
+            .and_then(|s| Clase::TODAS.into_iter().find(|k| k.texto() == s));
         out.push(HallazgoLeido {
             id: id.to_owned(),
             severidad,
+            clase,
         });
         i += 1;
     }
     Some(out)
 }
 
-fn resumir_con_claves(
-    informes: usize,
-    sin_tabla_en: usize,
-    por_clave: BTreeMap<(String, String), Option<usize>>,
-) -> ResumenHallazgos {
+type Unicos = BTreeMap<(String, String), HallazgoUnico>;
+
+fn resumir_con_claves(informes: usize, sin_tabla_en: usize, unicos: &Unicos) -> ResumenHallazgos {
     if informes == 0 || sin_tabla_en > 0 {
         return ResumenHallazgos {
             por_severidad: None,
@@ -311,8 +333,8 @@ fn resumir_con_claves(
         };
     }
     let mut conteo = [0u32; 4];
-    for sev in por_clave.values() {
-        let ix = sev.unwrap_or(3);
+    for h in unicos.values() {
+        let ix = h.severidad.unwrap_or(3);
         conteo[ix] = conteo[ix].saturating_add(1);
     }
     ResumenHallazgos {
@@ -321,10 +343,11 @@ fn resumir_con_claves(
     }
 }
 
-/// Hallazgos 0.16: una vez por `(revisor, id)`; severidad de la ultima ronda.
-pub fn resumir_016(informes: &[Informe016<'_>]) -> ResumenHallazgos {
+/// Unicos 0.16 y cuantos informes no tenian tabla: una vez por
+/// `(revisor, id)`; severidad y clase de la ultima ronda que las da.
+fn unicos_016(informes: &[Informe016<'_>]) -> (usize, Unicos) {
     let mut sin_tabla = 0;
-    let mut por_clave: BTreeMap<(String, String), Option<usize>> = BTreeMap::new();
+    let mut unicos = Unicos::new();
     let mut ordenados: Vec<&Informe016<'_>> = informes.iter().collect();
     ordenados.sort_by(|a, b| a.ronda.cmp(&b.ronda).then_with(|| a.fichero.cmp(b.fichero)));
     for inf in ordenados {
@@ -332,47 +355,84 @@ pub fn resumir_016(informes: &[Informe016<'_>]) -> ResumenHallazgos {
             None => sin_tabla += 1,
             Some(filas) => {
                 for h in filas {
-                    let clave = (inf.revisor.to_owned(), h.id.to_ascii_uppercase());
-                    let previo = por_clave.get(&clave).copied().flatten();
-                    let sev = h.severidad.or(previo);
-                    por_clave.insert(clave, sev);
+                    let id = h.id.to_ascii_uppercase();
+                    let u = unicos
+                        .entry((inf.revisor.to_owned(), id.clone()))
+                        .or_insert(HallazgoUnico {
+                            revisora: inf.revisor.to_owned(),
+                            id,
+                            severidad: None,
+                            clase: None,
+                            primera_ronda: inf.ronda,
+                        });
+                    u.severidad = h.severidad.or(u.severidad);
+                    u.clase = h.clase.or(u.clase);
                 }
             }
         }
     }
-    resumir_con_claves(informes.len(), sin_tabla, por_clave)
+    (sin_tabla, unicos)
 }
 
-/// Hallazgos 2.0 desde JSON `revision-ia`: unicos `(revisora, id)`; severidad
-/// de la ronda mas alta que lo reconoce.
-pub fn resumir_20(informes: &[InformeTarea]) -> ResumenHallazgos {
-    if informes.is_empty() {
-        return ResumenHallazgos::default();
-    }
-    let mut por_clave: BTreeMap<(String, String), (u32, Option<usize>)> = BTreeMap::new();
+/// Hallazgos 0.16: una vez por `(revisor, id)`; severidad de la ultima ronda.
+pub fn resumir_016(informes: &[Informe016<'_>]) -> ResumenHallazgos {
+    let (sin_tabla, unicos) = unicos_016(informes);
+    resumir_con_claves(informes.len(), sin_tabla, &unicos)
+}
+
+/// Los hallazgos unicos 0.16 (F8-6); `None` sin informes o si alguno no
+/// tiene tabla (sin dato, como [`ResumenHallazgos::por_severidad`]).
+pub fn desglose_016(informes: &[Informe016<'_>]) -> Option<Vec<HallazgoUnico>> {
+    let (sin_tabla, unicos) = unicos_016(informes);
+    (!informes.is_empty() && sin_tabla == 0).then(|| unicos.into_values().collect())
+}
+
+/// Unicos 2.0 desde JSON `revision-ia`: una vez por `(revisora, id)`;
+/// severidad y clase de la ronda mas alta que lo reconoce.
+fn unicos_20(informes: &[InformeTarea]) -> Unicos {
+    let mut unicos = Unicos::new();
+    // Ronda en que se leyo la severidad (la mas alta).
+    let mut ronda_sev: BTreeMap<(String, String), u32> = BTreeMap::new();
     for inf in informes {
         for a in &inf.aceptados {
-            let clave = (a.revisora.clone(), a.hallazgo.id.to_ascii_uppercase());
+            let id = a.hallazgo.id.to_ascii_uppercase();
+            let clave = (a.revisora.clone(), id.clone());
             let sev = match a.hallazgo.severidad {
-                Severidad::Critico => Some(0),
-                Severidad::Importante => Some(1),
-                Severidad::Menor => Some(2),
+                Severidad::Critico => 0,
+                Severidad::Importante => 1,
+                Severidad::Menor => 2,
             };
-            let ronda = a.ronda;
-            match por_clave.get(&clave) {
-                Some((r_prev, s_prev)) if *r_prev > ronda => {}
-                Some((r_prev, s_prev)) if *r_prev == ronda => {
-                    por_clave.insert(clave, (ronda, sev.or(*s_prev)));
-                }
-                _ => {
-                    por_clave.insert(clave, (ronda, sev));
-                }
+            let u = unicos.entry(clave.clone()).or_insert(HallazgoUnico {
+                revisora: a.revisora.clone(),
+                id,
+                severidad: None,
+                clase: None,
+                primera_ronda: a.ronda,
+            });
+            u.primera_ronda = u.primera_ronda.min(a.ronda);
+            let previa = ronda_sev.get(&clave).copied();
+            if previa.is_none_or(|r| a.ronda >= r) {
+                u.severidad = Some(sev);
+                u.clase = Some(a.hallazgo.clase);
+                ronda_sev.insert(clave, a.ronda);
             }
         }
     }
-    let flat: BTreeMap<(String, String), Option<usize>> =
-        por_clave.into_iter().map(|(k, (_, s))| (k, s)).collect();
-    resumir_con_claves(informes.len(), 0, flat)
+    unicos
+}
+
+/// Hallazgos 2.0 desde JSON `revision-ia`: unicos `(revisora, id)`; severidad
+/// de la ronda mas alta que lo reconoce.
+pub fn resumir_20(informes: &[InformeTarea]) -> ResumenHallazgos {
+    if informes.is_empty() {
+        return ResumenHallazgos::default();
+    }
+    resumir_con_claves(informes.len(), 0, &unicos_20(informes))
+}
+
+/// Los hallazgos unicos 2.0 (F8-6); `None` sin informes.
+pub fn desglose_20(informes: &[InformeTarea]) -> Option<Vec<HallazgoUnico>> {
+    (!informes.is_empty()).then(|| unicos_20(informes).into_values().collect())
 }
 
 #[cfg(test)]
@@ -472,4 +532,116 @@ mod tests {
         assert_eq!(resumir_20(&[]).por_severidad, None);
         assert_eq!(informe.ronda, 1);
     }
+
+    fn aceptado(
+        revisora: &str,
+        id: &str,
+        sev: &str,
+        clase: &str,
+        ronda: u32,
+    ) -> crate::hallazgos::AceptadoDe {
+        serde_json::from_str(&format!(
+            r#"{{"revisora":"{revisora}","hallazgo":{{"id":"{id}","severidad":"{sev}","clase":"{clase}","fichero":"a.txt","linea":1,"descripcion":"d","evidencia":{{"tipo":"borde","entrada":"x","esperado":"1","obtenido":"2"}}}},"ronda":{ronda},"estado":"abierto"}}"#
+        ))
+        .unwrap()
+    }
+
+    /// TASK-089a, criterio 2: el desglose cuenta una vez por `(revisora, id)`
+    /// con la misma clave que `resumir_*`, conserva la revisora, la clase
+    /// (columna `Clase` en la 0.16; fuera de lista, `None`) y la primera
+    /// ronda, y su recuento coincide con el resumen.
+    #[test]
+    fn desglose_por_revisora_clase_y_dedup() {
+        let r1 = "## Hallazgos
+
+| ID | Severidad | Estado | Clase |
+|---|---|---|---|
+                  | imp-1 | IMPORTANTE | abierto | puerta-seguridad |
+                  | MEN-1 | MENOR | abierto | inventada |
+";
+        let r2 = "## Hallazgos
+
+| ID | Severidad | Estado | Clase |
+|---|---|---|---|
+                  | IMP-1 | CRITICO | corregido | puerta-seguridad |
+";
+        let otra = "## Hallazgos
+
+| ID | Severidad | Estado |
+|---|---|---|
+| IMP-1 | IMPORTANTE | abierto |
+";
+        let infs = [
+            inf(1, "rev-a", r1),
+            inf(2, "rev-a", r2),
+            inf(2, "rev-b", otra),
+        ];
+        let d = desglose_016(&infs).unwrap();
+        type Visto<'a> = (&'a str, &'a str, Option<usize>, Option<Clase>, u32);
+        let v: Vec<Visto<'_>> = d
+            .iter()
+            .map(|h| {
+                (
+                    h.revisora.as_str(),
+                    h.id.as_str(),
+                    h.severidad,
+                    h.clase,
+                    h.primera_ronda,
+                )
+            })
+            .collect();
+        assert_eq!(
+            v,
+            [
+                ("rev-a", "IMP-1", Some(0), Some(Clase::PuertaSeguridad), 1),
+                ("rev-a", "MEN-1", Some(2), None, 1),
+                ("rev-b", "IMP-1", Some(1), None, 2),
+            ]
+        );
+        assert_eq!(resumir_016(&infs).por_severidad, Some([1, 1, 1, 0]));
+        assert_eq!(
+            desglose_016(&[inf(
+                1,
+                "rev-a",
+                "# sin tabla
+"
+            )]),
+            None
+        );
+        assert_eq!(desglose_016(&[]), None);
+
+        let json = [
+            InformeTarea::nuevo(
+                "TASK-001",
+                (1, &"c".repeat(40), 1),
+                ("failure", Dictamen::Rojo),
+                "r",
+                vec![aceptado("rev:a", "imp-1", "IMPORTANTE", "contrato", 1)],
+            ),
+            InformeTarea::nuevo(
+                "TASK-001",
+                (2, &"d".repeat(40), 1),
+                ("success", Dictamen::Verde),
+                "r",
+                vec![
+                    aceptado("rev:a", "IMP-1", "MENOR", "correccion", 2),
+                    aceptado("rev:b", "IMP-1", "IMPORTANTE", "puerta-seguridad", 2),
+                ],
+            ),
+        ];
+        let d = desglose_20(&json).unwrap();
+        let v: Vec<(&str, Option<usize>, Option<Clase>, u32)> = d
+            .iter()
+            .map(|h| (h.revisora.as_str(), h.severidad, h.clase, h.primera_ronda))
+            .collect();
+        assert_eq!(
+            v,
+            [
+                ("rev:a", Some(2), Some(Clase::Correccion), 1),
+                ("rev:b", Some(1), Some(Clase::PuertaSeguridad), 2),
+            ]
+        );
+        assert_eq!(resumir_20(&json).por_severidad, Some([0, 1, 1, 0]));
+        assert_eq!(desglose_20(&[]), None);
+    }
 }
diff --git a/crates/tc2/src/metricas/informe.rs b/crates/tc2/src/metricas/informe.rs
index e573eae9..a870aa98 100644
--- a/crates/tc2/src/metricas/informe.rs
+++ b/crates/tc2/src/metricas/informe.rs
@@ -312,6 +312,7 @@ mod tests {
             veredicto_ronda1: None,
             a_la_primera: false,
             carril: carril.map(str::to_owned),
+            acierto: Default::default(),
         }
     }
 
diff --git a/crates/tc2/src/metricas/mod.rs b/crates/tc2/src/metricas/mod.rs
index 1095cd40..3545993d 100644
--- a/crates/tc2/src/metricas/mod.rs
+++ b/crates/tc2/src/metricas/mod.rs
@@ -20,6 +20,7 @@
 //!   auditorias en la linea y una tabla por proyecto; con `--json`, el
 //!   hermano `informe`. Incompatible con `--por-version`.
 
+pub mod acierto;
 pub mod agregado;
 pub mod ci;
 pub mod fila;
diff --git a/crates/tc2/src/tarea/coste.rs b/crates/tc2/src/tarea/coste.rs
index e946b8cb..cdf83472 100644
--- a/crates/tc2/src/tarea/coste.rs
+++ b/crates/tc2/src/tarea/coste.rs
@@ -127,6 +127,10 @@ pub struct FilaCoste<'a> {
     /// `entrada`, `cache_escritura`, `cache_lectura`, `salida`, `lecturas`
     /// y `total`, en ese orden.
     pub numeros: [&'a str; 6],
+    /// Ronda de revision (`-` fuera de la revision o sin dato; F8-6).
+    pub ronda: &'a str,
+    /// Revisora de la fila de revision (`-` sin dato; F8-6).
+    pub revisor: &'a str,
 }
 
 impl Cuerpo {
@@ -152,6 +156,8 @@ impl Cuerpo {
                         c("lecturas"),
                         c("total"),
                     ],
+                    ronda: c("ronda"),
+                    revisor: c("revisor"),
                 }
             })
             .collect()
@@ -377,6 +383,34 @@ mod tests {
         assert_eq!(filas[0].fuente, "sesion:s-1");
         assert_eq!(filas[0].numeros, ["1", "20", "300", "4", "-", "325"]);
         assert_eq!(filas[0].fecha, crate::fecha::segundos_de(FECHA));
+        assert_eq!((filas[0].ronda, filas[0].revisor), ("-", "-"));
+    }
+
+    /// TASK-089a: `costes()` da la ronda y la revisora de cada fila, con
+    /// una tabla como la que deja `taskctl registrar-coste --fase revision`.
+    #[test]
+    fn costes_da_ronda_y_revisora() {
+        let c = Cuerpo::leer(&format!(
+            "## Coste
+
+{CABECERA_COSTE}             | 2026-12-08T19:56:22Z | diseno | agente:a1 | 36 | 64366 | 815155 | 17420 | 29 | 896977 | - | - |
+             | 2026-12-08T20:46:27Z | revision | agente:ae | 20 | 99214 | 773933 | 7387 | 1 | 880554 | 1 | rust-wasm-reviewer |
+             | 2026-12-08T21:10:00Z | revision | agente:a0 | 20 | 9 | 7 | 3 | 1 | 39 | 2 | code-quality-reviewer |
+"
+        ));
+        let v: Vec<(&str, &str, &str)> = c
+            .costes()
+            .iter()
+            .map(|f| (f.fase, f.ronda, f.revisor))
+            .collect();
+        assert_eq!(
+            v,
+            [
+                ("diseno", "-", "-"),
+                ("revision", "1", "rust-wasm-reviewer"),
+                ("revision", "2", "code-quality-reviewer")
+            ]
+        );
     }
 
     /// C2: la misma cifra otra vez no escribe nada (ni toca los tokens); una
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-089a/planificacion/brainstorm/peticion-plan-1.md | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-089a/planificacion/plan-final.md                 | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-089a/tarea.md                                    | 8 +++++++-
 3 files changed, 7 insertions(+), 1 deletion(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `Eleccion` (crates/tc2/src/metricas/acierto.rs:26) ~ `Eleccion` (crates/tc2/src/hallazgos/ronda.rs:147), `Seleccion` (crates/tc2/src/config/mod.rs:270), `seleccion` (crates/tc2/src/plan/operacion.rs:159) y 3 mas
- `eleccion` (crates/tc2/src/metricas/acierto.rs:75) ~ `Eleccion` (crates/tc2/src/hallazgos/ronda.rs:147), `Seleccion` (crates/tc2/src/config/mod.rs:270), `seleccion` (crates/tc2/src/plan/operacion.rs:159) y 3 mas
- `roles` (crates/tc2/src/metricas/acierto.rs:160) ~ `roles` (crates/tc2/src/plan/aprobar.rs:87), `Roles` (crates/tc2/src/tarea/modelo.rs:370)
- `aceptado` (crates/tc2/src/metricas/hallazgos.rs:536) ~ `Aceptado` (crates/tc2/src/hallazgos/mod.rs:401), `aceptado` (crates/tc2/tests/revision.rs:459)

### Posible duplicacion dentro de la tarea

Definiciones nuevas parecidas entre si: la misma tarea puede estar escribiendo dos veces lo mismo.

- `Eleccion` (crates/tc2/src/metricas/acierto.rs:26) ~ `eleccion` (crates/tc2/src/metricas/acierto.rs:75)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `HallazgoUnico` (crates/tc2/src/metricas/hallazgos.rs:57) ~ `Objetivo` (crates/tc2/src/estimacion/estimar.rs:38): 100 %
- `HallazgoUnico` (crates/tc2/src/metricas/hallazgos.rs:57) ~ `InformeVersion` (crates/tc2/src/metricas/informe.rs:78): 100 %
- `HallazgoUnico` (crates/tc2/src/metricas/hallazgos.rs:57) ~ `FilaModelo` (crates/tc2/src/seleccion/tabla.rs:73): 100 %
- `HallazgoUnico` (crates/tc2/src/metricas/hallazgos.rs:57) ~ `Perfiles` (crates/tc2/src/config/mod.rs:121): 88 %
- `HallazgoUnico` (crates/tc2/src/metricas/hallazgos.rs:57) ~ `EntradaLote` (crates/tc2/src/importar/fichero.rs:77): 88 %
- `HallazgoUnico` (crates/tc2/src/metricas/hallazgos.rs:57) ~ `Plugin` (crates/tc2/src/inventario.rs:136): 88 %
- `HallazgoUnico` (crates/tc2/src/metricas/hallazgos.rs:57) ~ `Lectura` (crates/tc2/src/inventario.rs:254): 88 %
- `HallazgoUnico` (crates/tc2/src/metricas/hallazgos.rs:57) ~ `Diario` (crates/tc2/src/lote/diario.rs:128): 88 %
- `HallazgoUnico` (crates/tc2/src/metricas/hallazgos.rs:57) ~ `Persona` (crates/tc2/src/plataforma/personas.rs:38): 88 %
- `HallazgoUnico` (crates/tc2/src/metricas/hallazgos.rs:57) ~ `FilaSeleccion` (crates/tc2/src/seleccion/tabla.rs:58): 88 %
- ... y 2 mas

