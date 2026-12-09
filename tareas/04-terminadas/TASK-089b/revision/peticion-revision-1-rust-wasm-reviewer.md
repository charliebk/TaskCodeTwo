# Peticion de revision — TASK-089b (ronda 1)

- Tarea: TASK-089b — formula pura y `tc2 metricas --acierto` (parte b de TASK-089)
- Rama revisada: feature/task-089-f8-6-medicion-del-acierto-de-skills-agen
- Rama base: develop
- Commit revisado (HEAD): 3fa980d9d577661f2c95d03ff62bdbb2ba81dd50
- Fecha: 2026-12-09
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-089b (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-089b/tarea.md
- tareas/03-en-revision/TASK-089b/planificacion/
- crates/tc2/src/i18n/catalogo/metricas.rs
- crates/tc2/src/metricas/acierto.rs
- crates/tc2/src/metricas/fila.rs
- crates/tc2/src/metricas/mod.rs
- crates/tc2/tests/metricas.rs

## Commits a revisar (git log develop..HEAD)

````
3fa980d9 chore(TASK-089b): autorrevision
d19e046e test(TASK-089b): el peor del test no coincide con el desempate alfabetico
0ff78d78 feat(TASK-089b): tc2 metricas --acierto con la formula de rinde peor para su coste
68aceeb7 chore(TASK-089b): tarea en curso
d56e7ce4 merge(TASK-089b): develop en feature/task-089-f8-6-medicion-del-acierto-de-skills-agen para seguir con la parte
````

## Diff de tu dominio (5 fichero(s) de 7; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/i18n/catalogo/metricas.rs b/crates/tc2/src/i18n/catalogo/metricas.rs
index 64c06b09..388e5613 100644
--- a/crates/tc2/src/i18n/catalogo/metricas.rs
+++ b/crates/tc2/src/i18n/catalogo/metricas.rs
@@ -2,8 +2,8 @@
 
 crate::i18n::textos! {
     USO_METRICAS {
-        es: "uso: metricas [--json] [--por-version | --informe X.Y.Z] [--hasta AAAA-MM-DD] [--repo DIR]...",
-        en: "usage: metricas [--json] [--por-version | --informe X.Y.Z] [--hasta YYYY-MM-DD] [--repo DIR]...",
+        es: "uso: metricas [--json] [--por-version | --informe X.Y.Z | --acierto] [--hasta AAAA-MM-DD] [--repo DIR]...",
+        en: "usage: metricas [--json] [--por-version | --informe X.Y.Z | --acierto] [--hasta YYYY-MM-DD] [--repo DIR]...",
     }
     QUE_METRICAS {
         es: "Mide tiempo por fase, rondas, hallazgos y tokens por tarea y por version.",
@@ -49,6 +49,22 @@ crate::i18n::textos! {
         es: "CI repetidos: pares (arbol, perfil) con mas de una linea «ejecutada» en check-run verdes verificacion (app Actions) leidos por la API. No son minutos de reloj. «—» = no se leyo (sin credencial, sin PR, GitLab o fallo).",
         en: "Repeated CI: (tree, profile) pairs with more than one «ejecutada» line in green verificacion check-runs (Actions app) read via the API. Not wall-clock minutes. «—» = not read (no credential, no PR, GitLab, or failure).",
     }
+    CABECERA_ACIERTO {
+        es: "| dimension | rol | estrato | valor | tareas | tokens medios | puntos medios | indice |",
+        en: "| dimension | role | stratum | value | tasks | mean tokens | mean points | index |",
+    }
+    CABECERA_VEREDICTO {
+        es: "| dimension | rol | estrato | peor | veredicto |",
+        en: "| dimension | role | stratum | worst | verdict |",
+    }
+    CABECERA_ESCAPADOS {
+        es: "| proyecto | tarea | escapados |",
+        en: "| project | task | escaped |",
+    }
+    NOTA_ACIERTO {
+        es: "Acierto de la eleccion (F8-6): por (dimension, valor, rol, estrato), tokens y puntos medios de las tareas con dato (hallazgos CRITICO 5, IMPORTANTE 3, MENOR 1; en diseno e implementacion solo los que llegaron a la ronda 1). Indice: tokens / (1 + puntos) en revision, tokens x (1 + puntos) en diseno e implementacion; mayor, peor. Peor con diferencia clara si su indice es al menos 1,5 veces el del mejor, entre grupos con 3 tareas o mas. El modelo es el anotado en la tarea, no el usado (## Coste no lo guarda). Los tokens de una fase cuentan enteros para cada agente o skill del rol: se comparan tareas con X frente a tareas con Y, no un coste marginal. Escapados: IMPORTANTES o CRITICOS de puerta-seguridad sin el rol de riesgos en el diseno o sin revisora del dominio (solo tareas 2.0).",
+        en: "Choice accuracy (F8-6): per (dimension, value, role, stratum), mean tokens and points of the tasks with data (findings CRITICAL 5, IMPORTANT 3, MINOR 1; in design and implementation only those that reached round 1). Index: tokens / (1 + points) in review, tokens x (1 + points) in design and implementation; higher is worse. Worst with a clear difference if its index is at least 1.5 times the best one, among groups with 3 tasks or more. The model is the one written in the task, not the one used (## Coste does not record it). A phase's tokens count in full for each agent or skill of the role: tasks with X are compared with tasks with Y, not a marginal cost. Escaped: IMPORTANT or CRITICAL puerta-seguridad findings without the risk role in design or without a domain reviewer (2.0 tasks only).",
+    }
     VERSION_SIN_TAREAS {
         es: "ningun proyecto tiene tareas terminadas con la version de cierre {version}: mira las versiones con --por-version",
         en: "no project has finished tasks with closing version {version}: see the versions with --por-version",
diff --git a/crates/tc2/src/metricas/acierto.rs b/crates/tc2/src/metricas/acierto.rs
index 2b47badd..a308b793 100644
--- a/crates/tc2/src/metricas/acierto.rs
+++ b/crates/tc2/src/metricas/acierto.rs
@@ -3,13 +3,22 @@
 //! hallazgos unicos con su revisora, clase y ronda, los tokens de revision
 //! por revisora y los escapados de puertas.
 //!
+//! Con eso, [`medir`] dice que valor rinde peor para su coste en cada
+//! conjunto comparable (formula del plan de TASK-089, decidida por Carlos el
+//! 2026-12-08): por grupo `(dimension, valor, rol, estrato)`, tokens medios
+//! `T` y puntos medios `P` de los hallazgos (pesos [`PESO`]); indice
+//! `T / (1 + P)` en la revision (mas hallazgos por token es mejor) y
+//! `T × (1 + P)` en diseno e implementacion (con `P` de los defectos que
+//! llegaron a la ronda 1). Mayor indice, peor.
+//!
 //! Puro: trabaja sobre lo que [`super::fila`] ya leyo.
 
-use std::collections::BTreeMap;
+use std::collections::{BTreeMap, BTreeSet};
 
 use crate::hallazgos::Clase;
 use crate::tarea::{Cuerpo, Documento, Rol};
 
+use super::fila::Fila;
 use super::hallazgos::HallazgoUnico;
 
 /// Los roles, en el orden de [`DatosAcierto::eleccion`].
@@ -143,9 +152,366 @@ pub fn escapados(eleccion: &[Eleccion; 3], hallazgos: &[HallazgoUnico]) -> u32 {
     u32::try_from(n).unwrap_or(u32::MAX)
 }
 
+/// Peso de cada severidad: CRITICO, IMPORTANTE, MENOR y desconocida (el
+/// orden de [`super::SEVERIDADES`]).
+pub const PESO: [u64; 4] = [5, 3, 1, 0];
+
+/// Tareas con dato que necesita un grupo para entrar en la comparacion.
+pub const N_MIN: usize = 3;
+
+/// Cuantas veces el indice del mejor tiene que ser el del peor para que la
+/// diferencia sea clara.
+pub const UMBRAL_CLARO: f64 = 1.5;
+
+/// Las dimensiones que se comparan, en el orden de la salida.
+pub const DIMENSIONES: [&str; 4] = ["modelo", "agente", "skill", "revisora"];
+
+/// Estrato de un rol sin estrato anotado.
+const SIN_ESTRATO: &str = "-";
+
+/// Un valor elegido y lo que costo y dio en sus tareas.
+#[derive(Debug, Clone, PartialEq)]
+pub struct Grupo {
+    pub valor: String,
+    /// Tareas con tokens y hallazgos.
+    pub n: usize,
+    pub tokens_medios: f64,
+    pub puntos_medios: f64,
+    /// Coste por resultado: mayor, peor.
+    pub indice: f64,
+}
+
+/// Lo que se concluye de un conjunto comparable.
+#[derive(Debug, Clone, PartialEq, Eq)]
+pub enum Veredicto {
+    /// Un solo valor: no hay con que comparar.
+    SinContraste,
+    /// Menos de dos grupos con [`N_MIN`] tareas.
+    SinDatosSuficientes,
+    /// El de mayor indice no llega a [`UMBRAL_CLARO`] veces el del mejor.
+    SinDiferenciaClara(String),
+    /// El valor que rinde peor para su coste, con diferencia clara.
+    Clara(String),
+}
+
+impl Veredicto {
+    /// Como se escribe en la salida.
+    pub fn texto(&self) -> &'static str {
+        match self {
+            Veredicto::SinContraste => "sin-contraste",
+            Veredicto::SinDatosSuficientes => "sin-datos-suficientes",
+            Veredicto::SinDiferenciaClara(_) => "sin-diferencia-clara",
+            Veredicto::Clara(_) => "clara",
+        }
+    }
+
+    /// El valor de mayor indice, si se llego a comparar.
+    pub fn peor(&self) -> Option<&str> {
+        match self {
+            Veredicto::SinDiferenciaClara(v) | Veredicto::Clara(v) => Some(v),
+            _ => None,
+        }
+    }
+}
+
+/// Los grupos de una `(dimension, rol, estrato)` y su veredicto.
+#[derive(Debug, Clone, PartialEq)]
+pub struct Conjunto {
+    pub dimension: &'static str,
+    pub rol: &'static str,
+    pub estrato: String,
+    /// Por valor, en orden.
+    pub grupos: Vec<Grupo>,
+    pub veredicto: Veredicto,
+}
+
+impl Conjunto {
+    /// `dimension:valor:rol:estrato` del peor con diferencia clara.
+    pub fn culpable(&self) -> Option<String> {
+        match &self.veredicto {
+            Veredicto::Clara(v) => Some(format!(
+                "{}:{v}:{}:{}",
+                self.dimension, self.rol, self.estrato
+            )),
+            _ => None,
+        }
+    }
+}
+
+fn puntos<'a>(hs: impl Iterator<Item = &'a HallazgoUnico>) -> u64 {
+    hs.map(|h| PESO[h.severidad.unwrap_or(3).min(3)]).sum()
+}
+
+/// Muestras `(tokens, puntos)` por `(dimension, rol, estrato, valor)`, en
+/// indices de [`DIMENSIONES`] y [`ROLES`].
+type Muestras = BTreeMap<(usize, usize, String, String), Vec<(u64, u64)>>;
+
+fn muestras_de(f: &Fila, m: &mut Muestras) {
+    let Some(hs) = f.acierto.hallazgos.as_deref() else {
+        return;
+    };
+    for (r, e) in f.acierto.eleccion.iter().enumerate() {
+        let estrato = e.estrato.clone().unwrap_or_else(|| SIN_ESTRATO.to_owned());
+        if let Some(t) = f.tokens[r] {
+            let p = if r == 2 {
+                puntos(hs.iter())
+            } else {
+                puntos(hs.iter().filter(|h| h.primera_ronda == 1))
+            };
+            let valores: BTreeSet<(usize, &str)> = e
+                .modelo
+                .iter()
+                .map(|v| (0, v.as_str()))
+                .chain(e.agentes.iter().map(|v| (1, v.as_str())))
+                .chain(e.skills.iter().map(|v| (2, v.as_str())))
+                .collect();
+            for (d, v) in valores {
+                m.entry((d, r, estrato.clone(), v.to_owned()))
+                    .or_default()
+                    .push((t, p));
+            }
+        }
+        if r == 2 {
+            let revisoras: BTreeSet<&str> = hs
+                .iter()
+                .map(|h| h.revisora.as_str())
+                .chain(f.acierto.tokens_revisora.keys().map(String::as_str))
+                .filter(|v| !v.is_empty())
+                .collect();
+            for rev in revisoras {
+                if let Some(&t) = f.acierto.tokens_revisora.get(rev) {
+                    let p = puntos(hs.iter().filter(|h| h.revisora == rev));
+                    m.entry((3, 2, estrato.clone(), rev.to_owned()))
+                        .or_default()
+                        .push((t, p));
+                }
+            }
+        }
+    }
+}
+
+fn media(xs: impl Iterator<Item = u64>, n: usize) -> f64 {
+    // Suma entera: el resultado no depende del orden de las tareas.
+    let s: u128 = xs.map(u128::from).sum();
+    s as f64 / n.max(1) as f64
+}
+
+fn veredicto(grupos: &[Grupo]) -> Veredicto {
+    if grupos.len() < 2 {
+        return Veredicto::SinContraste;
+    }
+    let mut elegibles: Vec<&Grupo> = grupos.iter().filter(|g| g.n >= N_MIN).collect();
+    if elegibles.len() < 2 {
+        return Veredicto::SinDatosSuficientes;
+    }
+    elegibles.sort_by(|a, b| {
+        b.indice
+            .total_cmp(&a.indice)
+            .then(a.n.cmp(&b.n))
+            .then(a.valor.cmp(&b.valor))
+    });
+    let peor = elegibles[0];
+    let mejor = elegibles
+        .iter()
+        .map(|g| g.indice)
+        .fold(f64::INFINITY, f64::min);
+    if peor.indice > mejor && peor.indice >= UMBRAL_CLARO * mejor {
+        Veredicto::Clara(peor.valor.clone())
+    } else {
+        Veredicto::SinDiferenciaClara(peor.valor.clone())
+    }
+}
+
+/// Los conjuntos comparables de `filas`, en orden de dimension, rol,
+/// estrato y valor (no depende del orden de las filas).
+pub fn medir(filas: &[Fila]) -> Vec<Conjunto> {
+    let mut m = Muestras::new();
+    for f in filas {
+        muestras_de(f, &mut m);
+    }
+    let mut conjuntos: BTreeMap<(usize, usize, String), Vec<Grupo>> = BTreeMap::new();
+    for ((d, r, estrato, valor), ms) in m {
+        let n = ms.len();
+        let tokens_medios = media(ms.iter().map(|x| x.0), n);
+        let puntos_medios = media(ms.iter().map(|x| x.1), n);
+        let indice = if r == 2 {
+            tokens_medios / (1.0 + puntos_medios)
+        } else {
+            tokens_medios * (1.0 + puntos_medios)
+        };
+        conjuntos.entry((d, r, estrato)).or_default().push(Grupo {
+            valor,
+            n,
+            tokens_medios,
+            puntos_medios,
+            indice,
+        });
+    }
+    conjuntos
+        .into_iter()
+        .map(|((d, r, estrato), grupos)| Conjunto {
+            dimension: DIMENSIONES[d],
+            rol: ROLES[r],
+            estrato,
+            veredicto: veredicto(&grupos),
+            grupos,
+        })
+        .collect()
+}
+
+/// Los escapados de `filas`: el total y las tareas con alguno.
+pub fn escapados_de(filas: &[Fila]) -> (u32, Vec<(&str, &str, u32)>) {
+    let tareas: Vec<(&str, &str, u32)> = filas
+        .iter()
+        .filter_map(|f| {
+            f.acierto
+                .escapados
+                .filter(|n| *n > 0)
+                .map(|n| (f.proyecto.as_str(), f.id.as_str(), n))
+        })
+        .collect();
+    (tareas.iter().map(|t| t.2).sum(), tareas)
+}
+
 #[cfg(test)]
 mod tests {
     use super::*;
+    use crate::metricas::fila::fila_vacia;
+
+    /// Una tarea con tokens de revision `t`, revisora `rev` con esos tokens
+    /// y un hallazgo de severidad `sev` (o ninguno), en el estrato `M02`.
+    fn tarea(id: &str, modelo: &str, t: u64, sev: Option<usize>) -> Fila {
+        let mut f = fila_vacia("p", id, "terminada", [None, None, Some(t), None, None]);
+        f.acierto.eleccion[2].modelo = Some(modelo.to_owned());
+        f.acierto.eleccion[2].estrato = Some("M02".to_owned());
+        f.acierto.hallazgos = Some(
+            sev.map(|s| HallazgoUnico {
+                revisora: "rev".to_owned(),
+                id: "X-1".to_owned(),
+                severidad: Some(s),
+                clase: None,
+                primera_ronda: 1,
+            })
+            .into_iter()
+            .collect(),
+        );
+        f
+    }
+
+    fn revision_de_modelos(c: &[Conjunto]) -> &Conjunto {
+        c.iter()
+            .find(|c| c.dimension == "modelo" && c.rol == "revision")
+            .unwrap_or_else(|| unreachable!("sin conjunto de modelos de revision"))
+    }
+
+    /// TASK-089b, criterio 1: el peor es el de mayor indice, con diferencia
+    /// clara, y el resultado no cambia al permutar las tareas.
+    #[test]
+    fn peor_es_el_de_mayor_indice_y_es_determinista() {
+        let mut filas = Vec::new();
+        for k in 0..3 {
+            // opus: 300 tokens y un IMPORTANTE (indice 300 / 4 = 75).
+            filas.push(tarea(&format!("A{k}"), "opus", 300, Some(1)));
+            // haiku: 100 tokens y un MENOR (100 / 2 = 50).
+            filas.push(tarea(&format!("B{k}"), "haiku", 100, Some(2)));
+            // sonnet: 400 tokens sin hallazgos (400 / 1 = 400); el peor no
+            // es el primero por orden alfabetico, que es el desempate.
+            filas.push(tarea(&format!("C{k}"), "sonnet", 400, None));
+        }
+        let c = medir(&filas);
+        let m = revision_de_modelos(&c);
+        assert_eq!(m.veredicto, Veredicto::Clara("sonnet".to_owned()));
+        assert_eq!(m.culpable().as_deref(), Some("modelo:sonnet:revision:M02"));
+        let mut al_reves = filas.clone();
+        al_reves.reverse();
+        al_reves.swap(0, 4);
+        assert_eq!(medir(&al_reves), c);
+    }
+
+    /// TASK-089b, criterio 1: con menos de `N_MIN` tareas por grupo, o con un
+    /// solo valor, no se nombra culpable.
+    #[test]
+    fn bajo_n_min_no_se_nombra_culpable() {
+        let dos: Vec<Fila> = (0..2)
+            .flat_map(|k| {
+                [
+                    tarea(&format!("A{k}"), "opus", 900, None),
+                    tarea(&format!("B{k}"), "sonnet", 10, Some(0)),
+                ]
+            })
+            .collect();
+        let c = medir(&dos);
+        assert_eq!(
+            revision_de_modelos(&c).veredicto,
+            Veredicto::SinDatosSuficientes
+        );
+        assert_eq!(revision_de_modelos(&c).culpable(), None);
+        let uno: Vec<Fila> = (0..5)
+            .map(|k| tarea(&format!("A{k}"), "opus", 900, None))
+            .collect();
+        assert_eq!(
+            revision_de_modelos(&medir(&uno)).veredicto,
+            Veredicto::SinContraste
+        );
+    }
+
+    /// TASK-089b, criterio 2: pesos 5/3/1/0, `N_MIN = 3`, `UMBRAL_CLARO = 1.5`
+    /// e indice exacto; la banda clara empieza justo en 1,5.
+    #[test]
+    fn formula_fija_pesos_y_umbrales() {
+        assert_eq!(PESO, [5, 3, 1, 0]);
+        assert_eq!(N_MIN, 3);
+        assert!((UMBRAL_CLARO - 1.5).abs() < f64::EPSILON);
+        // Un CRITICO (5 puntos) y 600 tokens: 600 / (1 + 5) = 100.
+        let filas: Vec<Fila> = (0..3)
+            .flat_map(|k| {
+                [
+                    tarea(&format!("A{k}"), "opus", 600, Some(0)),
+                    // 150 / (1 + 0) = 150: justo 1,5 veces 100, clara.
+                    tarea(&format!("B{k}"), "sonnet", 150, None),
+                ]
+            })
+            .collect();
+        let c = medir(&filas);
+        let m = revision_de_modelos(&c);
+        let indice = |v: &str| m.grupos.iter().find(|g| g.valor == v).map(|g| g.indice);
+        assert_eq!(indice("opus"), Some(100.0));
+        assert_eq!(indice("sonnet"), Some(150.0));
+        assert_eq!(m.veredicto, Veredicto::Clara("sonnet".to_owned()));
+        // 149 tokens: 1,49 veces, sin diferencia clara.
+        let filas: Vec<Fila> = (0..3)
+            .flat_map(|k| {
+                [
+                    tarea(&format!("A{k}"), "opus", 600, Some(0)),
+                    tarea(&format!("B{k}"), "sonnet", 149, None),
+                ]
+            })
+            .collect();
+        let c = medir(&filas);
+        assert_eq!(
+            revision_de_modelos(&c).veredicto,
+            Veredicto::SinDiferenciaClara("sonnet".to_owned())
+        );
+        // En diseno el indice multiplica: 100 tokens y un MENOR de ronda 1
+        // dan 100 x (1 + 1) = 200; uno de ronda 2 no cuenta.
+        let mut f = fila_vacia("p", "D", "terminada", [Some(100), None, None, None, None]);
+        f.acierto.eleccion[0].modelo = Some("opus".to_owned());
+        let menor = |ronda| HallazgoUnico {
+            revisora: "rev".to_owned(),
+            id: format!("M-{ronda}"),
+            severidad: Some(2),
+            clase: None,
+            primera_ronda: ronda,
+        };
+        f.acierto.hallazgos = Some(vec![menor(1), menor(2)]);
+        let c = medir(&[f]);
+        let d = c
+            .iter()
+            .find(|c| c.dimension == "modelo" && c.rol == "diseno")
+            .and_then(|c| c.grupos.first())
+            .map(|g| g.indice);
+        assert_eq!(d, Some(200.0));
+    }
 
     fn h(id: &str, sev: usize, clase: Clase) -> HallazgoUnico {
         HallazgoUnico {
diff --git a/crates/tc2/src/metricas/fila.rs b/crates/tc2/src/metricas/fila.rs
index 8e243b6f..3ceade02 100644
--- a/crates/tc2/src/metricas/fila.rs
+++ b/crates/tc2/src/metricas/fila.rs
@@ -171,7 +171,7 @@ pub fn fila(proyecto: &str, doc: &Documento, informes: &[&str]) -> Fila {
     f
 }
 
-fn fila_vacia(proyecto: &str, id: &str, estado: &str, tokens: [Option<u64>; 5]) -> Fila {
+pub(crate) fn fila_vacia(proyecto: &str, id: &str, estado: &str, tokens: [Option<u64>; 5]) -> Fila {
     Fila {
         proyecto: proyecto.to_owned(),
         id: id.to_owned(),
diff --git a/crates/tc2/src/metricas/mod.rs b/crates/tc2/src/metricas/mod.rs
index 3545993d..119dea0c 100644
--- a/crates/tc2/src/metricas/mod.rs
+++ b/crates/tc2/src/metricas/mod.rs
@@ -74,6 +74,7 @@ pub const NOMBRE: &str = "metricas";
 #[derive(Debug, Clone, PartialEq, Eq, Default)]
 struct Opciones {
     por_version: bool,
+    acierto: bool,
     informe: Option<String>,
     hasta: Option<String>,
     repos: Vec<PathBuf>,
@@ -96,6 +97,7 @@ fn opciones(args: &[String]) -> Result<Opciones, Informe> {
     while let Some(a) = it.next() {
         match a.as_str() {
             "--por-version" if !o.por_version => o.por_version = true,
+            "--acierto" if !o.acierto => o.acierto = true,
             "--hasta" if o.hasta.is_none() => {
                 let v = valor_de(&mut it, uso)?;
                 if !es_dia(&v) {
@@ -118,6 +120,12 @@ fn opciones(args: &[String]) -> Result<Opciones, Informe> {
     if o.por_version && o.informe.is_some() {
         return Err(uso("informe-y-por-version"));
     }
+    if o.acierto && o.por_version {
+        return Err(uso("acierto-y-por-version"));
+    }
+    if o.acierto && o.informe.is_some() {
+        return Err(uso("acierto-e-informe"));
+    }
     Ok(o)
 }
 
@@ -222,6 +230,9 @@ pub fn orden(args: &[String], json: bool, idioma: Idioma, dir: &Path, g: &Git) -
         let informes = informes_de(&filas, &proyectos, &raices, v, &ci_tareas, &sin_leer);
         return salida_informe(i, v, &informes, json, idioma);
     }
+    if o.acierto {
+        return salida_acierto(i, &filas, &ci_tareas, &ci_repos, json, idioma);
+    }
     let grupos: Vec<(String, Vec<GrupoVersion>)> = if o.por_version {
         proyectos
             .iter()
@@ -557,6 +568,116 @@ fn ci_json(tareas: &[CiTarea], repos: &[CiRepo]) -> Value {
     })
 }
 
+/// La linea `peor=` de `--acierto`: los culpables con diferencia clara o,
+/// sin ninguno, por que no se nombra (nunca se inventa un culpable).
+fn peor_de(conjuntos: &[acierto::Conjunto]) -> Vec<String> {
+    let culpables: Vec<String> = conjuntos
+        .iter()
+        .filter_map(acierto::Conjunto::culpable)
+        .collect();
+    if !culpables.is_empty() {
+        return culpables;
+    }
+    let comparados = conjuntos.iter().any(|c| c.veredicto.peor().is_some());
+    vec![
+        if comparados {
+            "sin-diferencia-clara"
+        } else {
+            "sin-datos-suficientes"
+        }
+        .to_owned(),
+    ]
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
+    let conjuntos = acierto::medir(filas);
+    let (total, tareas) = acierto::escapados_de(filas);
+    let i = i
+        .con_lista("peor", peor_de(&conjuntos))
+        .con("escapados", total.to_string());
+    let nota = Mensaje::nuevo(&txt::NOTA_ACIERTO).texto(idioma);
+    if json {
+        let datos = json!({
+            "conjuntos": conjuntos.iter().map(|c| json!({
+                "dimension": c.dimension,
+                "rol": c.rol,
+                "estrato": c.estrato,
+                "veredicto": c.veredicto.texto(),
+                "peor": c.veredicto.peor(),
+                "grupos": c.grupos.iter().map(|g| json!({
+                    "valor": g.valor,
+                    "n": g.n,
+                    "tokens_medios": g.tokens_medios,
+                    "puntos_medios": g.puntos_medios,
+                    "indice": g.indice,
+                })).collect::<Vec<_>>(),
+            })).collect::<Vec<_>>(),
+            "escapados": {
+                "total": total,
+                "tareas": tareas.iter().map(|(p, id, n)| json!({"proyecto": p, "id": id, "escapados": n})).collect::<Vec<_>>(),
+            },
+            "nota": nota,
+        });
+        return con_datos_y_ci(&i, idioma, ("acierto", datos), ci_json(ci_tareas, ci_repos));
+    }
+    let mut s = i.salida_en(false, idioma);
+    let mut t = format!(
+        "{}\n|{}\n",
+        Mensaje::nuevo(&txt::CABECERA_ACIERTO).texto(idioma),
+        "---|".repeat(8)
+    );
+    for c in &conjuntos {
+        for g in &c.grupos {
+            t.push_str(&format!(
+                "| {} | {} | {} | {} | {} | {} | {} | {} |\n",
+                c.dimension,
+                c.rol,
+                c.estrato,
+                g.valor,
+                g.n,
+                millones(g.tokens_medios),
+                decimal((g.puntos_medios * 100.0).round() / 100.0),
+                decimal(g.indice.round()),
+            ));
+        }
+    }
+    t.push_str(&format!(
+        "\n{}\n|{}\n",
+        Mensaje::nuevo(&txt::CABECERA_VEREDICTO).texto(idioma),
+        "---|".repeat(5)
+    ));
+    for c in &conjuntos {
+        t.push_str(&format!(
+            "| {} | {} | {} | {} | {} |\n",
+            c.dimension,
+            c.rol,
+            c.estrato,
+            c.veredicto.peor().unwrap_or("—"),
+            c.veredicto.texto(),
+        ));
+    }
+    t.push_str(&format!(
+        "\n{}\n|{}\n",
+        Mensaje::nuevo(&txt::CABECERA_ESCAPADOS).texto(idioma),
+        "---|".repeat(3)
+    ));
+    for (p, id, n) in &tareas {
+        t.push_str(&format!("| {p} | {id} | {n} |\n"));
+    }
+    t.push_str(&nota);
+    t.push('\n');
+    s.stdout.push_str(&t);
+    s
+}
+
 /// La linea en JSON con `datos` y el hermano `ci`.
 fn con_datos_y_ci(i: &Informe, idioma: Idioma, (clave, datos): (&str, Value), ci: Value) -> Salida {
     let mut s = i.salida_en(true, idioma);
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-089b/planificacion/brainstorm/peticion-plan-1.md | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-089b/planificacion/plan-final.md                 | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-089b/tarea.md                                    | 9 ++++++++-
 3 files changed, 8 insertions(+), 1 deletion(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/metricas.rs"
````

````
crates/tc2/tests/metricas.rs | 51 +++++++++++++++++++++++++++++++++++++++++++++++++++
 1 file changed, 51 insertions(+)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `Grupo` (crates/tc2/src/metricas/acierto.rs:174) ~ `grupos` (crates/tc2/src/tablero.rs:110)
- `Veredicto` (crates/tc2/src/metricas/acierto.rs:186) ~ `Veredicto` (crates/tc2/src/desinstalar/maquina.rs:364), `Veredicto` (crates/tc2/src/hallazgos/mod.rs:1531), `veredicto` (crates/tc2/src/hallazgos/mod.rs:1632) y 2 mas
- `texto` (crates/tc2/src/metricas/acierto.rs:199) ~ `texto` (crates/tc2/src/actualizar_cli.rs:391), `texto` (crates/tc2/src/config/claves.rs:100), `texto` (crates/tc2/src/config/claves.rs:181) y 40 mas
- `Conjunto` (crates/tc2/src/metricas/acierto.rs:219) ~ `conjunto` (crates/tc2/src/solape.rs:446)
- `puntos` (crates/tc2/src/metricas/acierto.rs:241) ~ `Punto` (crates/tc2/src/progreso/fichero.rs:40), `punto` (crates/tc2/src/progreso/linea.rs:68)
- `media` (crates/tc2/src/metricas/acierto.rs:293) ~ `medir` (.github/scripts/probar-instalador.sh:111), `medir` (crates/tc2/src/estimacion/mod.rs:299), `medir` (crates/tc2/src/transcripcion.rs:228) y 1 mas
- `veredicto` (crates/tc2/src/metricas/acierto.rs:299) ~ `Veredicto` (crates/tc2/src/desinstalar/maquina.rs:364), `Veredicto` (crates/tc2/src/hallazgos/mod.rs:1531), `veredicto` (crates/tc2/src/hallazgos/mod.rs:1632) y 2 mas
- `medir` (crates/tc2/src/metricas/acierto.rs:327) ~ `medir` (.github/scripts/probar-instalador.sh:111), `medir` (crates/tc2/src/estimacion/mod.rs:299), `pedir` (crates/tc2/src/plataforma/conexion.rs:125) y 1 mas
- `tarea` (crates/tc2/src/metricas/acierto.rs:383) ~ `tarea` (crates/tc2/src/ciclo/operacion.rs:122), `tarea` (crates/tc2/src/lote/mod.rs:876), `tarea` (crates/tc2/src/lote/planificar.rs:143) y 9 mas

### Posible duplicacion dentro de la tarea

Definiciones nuevas parecidas entre si: la misma tarea puede estar escribiendo dos veces lo mismo.

- `Veredicto` (crates/tc2/src/metricas/acierto.rs:186) ~ `veredicto` (crates/tc2/src/metricas/acierto.rs:299)
- `media` (crates/tc2/src/metricas/acierto.rs:293) ~ `medir` (crates/tc2/src/metricas/acierto.rs:327)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `Grupo` (crates/tc2/src/metricas/acierto.rs:174) ~ `CierreAceptado` (crates/tc2/src/hallazgos/mod.rs:428): 100 %
- `Conjunto` (crates/tc2/src/metricas/acierto.rs:219) ~ `Rechazo` (crates/tc2/src/hallazgos/mod.rs:440): 95 %

