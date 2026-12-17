# Peticion de revision — TASK-209a (ronda 1)

- Tarea: TASK-209a — modo de revision y review local (parte a de TASK-209)
- Rama revisada: feature/task-209-revision-local-y-cierre-sin-puertas
- Rama base: develop
- Commit revisado (HEAD): 1d8627340f3f98fa097b1d9f9a75ca41d81ca9e7
- Fecha: 2026-12-17
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-209a (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-209a/tarea.md
- tareas/03-en-revision/TASK-209a/planificacion/
- crates/tc2/src/config/claves.rs
- crates/tc2/src/config/mod.rs
- crates/tc2/src/config/validar.rs
- crates/tc2/src/hallazgos/mod.rs
- crates/tc2/src/hallazgos/orden.rs
- crates/tc2/src/i18n/catalogo/config.rs
- crates/tc2/src/i18n/catalogo/revision.rs
- crates/tc2/src/plataforma/github.rs
- crates/tc2/src/revision/mod.rs
- crates/tc2/tests/config.rs
- crates/tc2/tests/revision.rs

## Commits a revisar (git log develop..HEAD)

````
1d862734 chore(TASK-209a): resultado y autorrevision
74c82bb7 test(TASK-209a): review local con git real y config hostil
5df3a6ca feat(TASK-209a): modo_revision y review --informe sin puertas
29af0cdb chore(TASK-209a): tarea en curso
````

## Diff de tu dominio (11 fichero(s) de 16; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/config/claves.rs b/crates/tc2/src/config/claves.rs
index 327ad897..2d6b68c1 100644
--- a/crates/tc2/src/config/claves.rs
+++ b/crates/tc2/src/config/claves.rs
@@ -11,8 +11,12 @@ use crate::i18n::{Idioma, Texto};
 
 /// Tope de claves de primer nivel (plan, F2-7; F1-11, decision 1). 13 desde
 /// la adenda de TASK-081 en F1-11 (`dias_sin_actividad`, F3-10 D1a); 14
-/// desde la de TASK-060b (`rutas_metodo`, F8-3).
-pub const TOPE_CLAVES: usize = 14;
+/// desde la de TASK-060b (`rutas_metodo`, F8-3); 15 desde la de TASK-209a
+/// (`modo_revision`, F1-10 paradas locales).
+pub const TOPE_CLAVES: usize = 15;
+
+/// Clave del modo de revision (TASK-209a): `ci` o `local` (sin puertas).
+pub(crate) const MODO_REVISION: &str = "modo_revision";
 
 /// Fases de `tc2` en las que puede correr un derivado (F1-11 se lo pide a
 /// F2-7): las ordenes que escriben en la rama de estado.
@@ -538,6 +542,13 @@ pub(crate) fn tabla() -> Vec<Campo> {
         )
         .con_defecto(json!("manual"))
         .de("F1-12 decision 1 (convivencia); RF-21"),
+        Campo::opcional(
+            MODO_REVISION,
+            uno_de(&["ci", "local"]),
+            "como se revisa: ci, el check revision-ia de la App revisora (plataforma.revisor_id); local, sin puertas: tc2 review --informe guarda la revision local y la persona mergea el PR; local no admite plataforma.revisor_id",
+        )
+        .con_defecto(json!("ci"))
+        .de("F1-11 adenda de TASK-209a; F1-10 paradas locales"),
         Campo::opcional(
             "tope_rondas",
             entero(1, 10),
@@ -672,8 +683,8 @@ mod tests {
     fn claves_de_primer_nivel_no_pasan_del_tope_y_cada_una_cita_su_adr() {
         let t = tabla();
         assert_eq!(
-            TOPE_CLAVES, 14,
-            "el tope lo fija el plan (F2-7) y las adendas de TASK-081 y TASK-060b en F1-11"
+            TOPE_CLAVES, 15,
+            "el tope lo fija el plan (F2-7) y las adendas de TASK-081, TASK-060b y TASK-209a en F1-11"
         );
         assert!(t.len() <= TOPE_CLAVES, "{} claves", t.len());
         for c in &t {
diff --git a/crates/tc2/src/config/mod.rs b/crates/tc2/src/config/mod.rs
index 57591a8e..180e66dd 100644
--- a/crates/tc2/src/config/mod.rs
+++ b/crates/tc2/src/config/mod.rs
@@ -68,6 +68,8 @@ pub struct Config {
     pub seleccion: Seleccion,
     /// Modo del flujo.
     pub modo_flujo: ModoFlujo,
+    /// Como se revisa (TASK-209a): el check de la CI o sin puertas.
+    pub modo_revision: ModoRevision,
     /// Rondas de revision sin preguntar.
     pub tope_rondas: u8,
     /// Presupuesto por defecto de los lotes (F1-16); `None` si no se declara.
@@ -316,6 +318,19 @@ impl ModoFlujo {
     }
 }
 
+/// `modo_revision` (TASK-209a). Las ordenes no lo leen directamente: pasan
+/// por [`crate::revision::modo`], la fuente unica del modo.
+#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
+#[serde(rename_all = "lowercase")]
+pub enum ModoRevision {
+    /// El check `revision-ia` que publica la App revisora en la CI (por
+    /// defecto: sin la clave nunca se esta sin puertas).
+    Ci,
+    /// Sin puertas (F1-10, paradas locales): `review --informe` guarda la
+    /// revision local y la persona mergea el PR.
+    Local,
+}
+
 /// `lote` (F1-16): sin cifras por defecto.
 #[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
 #[serde(deny_unknown_fields)]
@@ -348,6 +363,7 @@ impl Config {
                 dominios_extra: BTreeMap::new(),
             },
             modo_flujo: ModoFlujo::Manual,
+            modo_revision: ModoRevision::Ci,
             tope_rondas: 2,
             lote: None,
             dias_sin_actividad: 7,
@@ -574,19 +590,30 @@ pub fn de_base(git: &Git, dir: &Path) -> Result<Config, Informe> {
 pub fn de_base_o_suelo(git: &Git, dir: &Path, orden: &str) -> Result<Config, Informe> {
     match de_base(git, dir) {
         Ok(c) => Ok(c),
-        Err(i) if matches!(i.valor("motivo"), Some("sin-base" | "sin-config")) => {
-            Ok(Config::suelo())
-        }
+        Err(i) if falta(&i) => Ok(Config::suelo()),
         Err(i) => Err(i.renombrado(orden)),
     }
 }
 
+/// Si el rechazo `i` de [`de_base`] es que no hay base o configuracion (el
+/// caso del suelo), no una que no vale o no se lee.
+pub fn falta(i: &Informe) -> bool {
+    matches!(i.valor("motivo"), Some("sin-base" | "sin-config"))
+}
+
 /// La politica de lectura de la base que nunca falla (4D-20), para las
 /// ordenes que solo la consultan: la configuracion de la base o, si no se
 /// lee por lo que sea, el [`Config::suelo`] con el aviso
 /// `config-de-base-no-leida` en `avisos`.
 pub fn de_base_o_suelo_con_aviso(git: &Git, dir: &Path, avisos: &mut Vec<String>) -> Config {
-    de_base(git, dir).unwrap_or_else(|_| {
+    o_suelo_con_aviso(de_base(git, dir), avisos)
+}
+
+/// La politica de [`de_base_o_suelo_con_aviso`] sobre una lectura ya hecha
+/// con [`de_base`] (TASK-209a: `review` la lee una vez y el modo de
+/// revision si distingue el error).
+pub fn o_suelo_con_aviso(leida: Result<Config, Informe>, avisos: &mut Vec<String>) -> Config {
+    leida.unwrap_or_else(|_| {
         avisos.push("config-de-base-no-leida".to_owned());
         Config::suelo()
     })
diff --git a/crates/tc2/src/config/validar.rs b/crates/tc2/src/config/validar.rs
index 41b6d445..9163372a 100644
--- a/crates/tc2/src/config/validar.rs
+++ b/crates/tc2/src/config/validar.rs
@@ -5,7 +5,7 @@
 use serde_json::Value;
 
 use super::ErrorConfig;
-use super::claves::{CLAVES_016, Campo, Nodo, Regla};
+use super::claves::{CLAVES_016, Campo, MODO_REVISION, Nodo, Regla};
 use crate::i18n::catalogo::config as t;
 use crate::i18n::{Mensaje, Texto};
 use crate::plataforma::http::Base;
@@ -135,6 +135,15 @@ pub(crate) fn cruzadas(raiz: &Value, errores: &mut Vec<ErrorConfig>) {
             }
         }
     }
+    // TASK-209a: sin puertas y con App revisora a la vez es incoherente:
+    // nunca se elige uno de los dos en silencio.
+    let con_revisor = raiz
+        .pointer("/plataforma/revisor_id")
+        .and_then(Value::as_u64)
+        .is_some_and(|id| id != 0);
+    if con_revisor && raiz.get(MODO_REVISION).and_then(Value::as_str) == Some("local") {
+        errores.push(ErrorConfig::nuevo(MODO_REVISION, &t::LOCAL_CON_REVISOR));
+    }
     if let Some(rs) = raiz.get("recursos").and_then(Value::as_array) {
         let mut vistos = Vec::new();
         for (i, r) in rs.iter().enumerate() {
diff --git a/crates/tc2/src/hallazgos/mod.rs b/crates/tc2/src/hallazgos/mod.rs
index 7339fc0d..736f2128 100644
--- a/crates/tc2/src/hallazgos/mod.rs
+++ b/crates/tc2/src/hallazgos/mod.rs
@@ -1594,6 +1594,50 @@ fn titulo_v2(d: Dictamen, (criticos, importantes, menores): (usize, usize, usize
     )
 }
 
+/// Por que no se leen los aceptados de un check ([`aceptados_de_check`]).
+#[derive(Debug, Clone, Copy, PartialEq, Eq)]
+pub enum CheckInvalido {
+    /// Un `raw_details` que falta, no es un [`AceptadoDe`] o trae la
+    /// evidencia incompleta.
+    Aceptado,
+    /// El titulo no casa con la conclusion o con los aceptados.
+    NoCasa,
+}
+
+impl CheckInvalido {
+    /// Como se escribe en la linea (`causa=`).
+    pub fn texto(self) -> &'static str {
+        match self {
+            CheckInvalido::Aceptado => "aceptado-invalido",
+            CheckInvalido::NoCasa => "no-casa",
+        }
+    }
+}
+
+/// Los aceptados de un check `revision-ia`, el publicado por la App
+/// revisora (`leer-revision`) o la salida local de `veredicto` (`review
+/// --informe`, TASK-209a): la unica lectura del check. Cada `raw_details`
+/// (`crudos`, uno por anotacion) es un [`AceptadoDe`] con la evidencia
+/// completa de su tipo (la regla de [`validar`]) y el titulo casa con la
+/// conclusion y con ellos ([`dictamen_publicado`]). Falla cerrado.
+pub fn aceptados_de_check(
+    titulo: &str,
+    conclusion: &str,
+    crudos: &[Option<&str>],
+) -> Result<Vec<AceptadoDe>, CheckInvalido> {
+    let aceptados = crudos
+        .iter()
+        .map(|c| {
+            let a: AceptadoDe = serde_json::from_str((*c)?).ok()?;
+            evidencia_completa(&a.hallazgo.evidencia).ok()?;
+            Some(a)
+        })
+        .collect::<Option<Vec<_>>>()
+        .ok_or(CheckInvalido::Aceptado)?;
+    dictamen_publicado(titulo, conclusion, &aceptados).ok_or(CheckInvalido::NoCasa)?;
+    Ok(aceptados)
+}
+
 /// El dictamen de un check `revision-ia` publicado, solo si su titulo casa
 /// con su conclusion y con los aceptados leidos de sus anotaciones: el
 /// titulo es el que daria [`Veredicto::titulo`] con esos recuentos, la
@@ -1929,9 +1973,28 @@ pub fn resumen_veredicto(v: &Veredicto, extra: &str) -> String {
     s
 }
 
+/// De donde sale el informe de la tarea (TASK-209a).
+#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
+#[serde(rename_all = "lowercase")]
+pub enum Origen {
+    /// El check `revision-ia` publicado por la App revisora (F6-5).
+    #[default]
+    Ci,
+    /// La salida local de `tc2 hallazgos veredicto`, guardada por `tc2
+    /// review --informe` en modo sin puertas.
+    Local,
+}
+
+impl Origen {
+    /// Si es el de la CI (el que no se escribe: el JSON de siempre).
+    pub fn es_ci(&self) -> bool {
+        *self == Origen::Ci
+    }
+}
+
 /// El informe de la revision IA en la carpeta de la tarea (F6-5,
-/// `$defs/informe-tarea`): leido del check publicado, sin la prosa del
-/// modelo.
+/// `$defs/informe-tarea`): leido del check publicado (o, TASK-209a, de la
+/// salida local de `veredicto`), sin la prosa del modelo.
 #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
 #[serde(deny_unknown_fields)]
 pub struct InformeTarea {
@@ -1955,6 +2018,10 @@ pub struct InformeTarea {
     /// El resumen del check (ya pasado por [`plano`]).
     pub resumen: String,
     pub aceptados: Vec<AceptadoDe>,
+    /// TASK-209a: solo se escribe si es `local`; sin la clave, `ci` (un
+    /// informe de la CI sale igual que antes).
+    #[serde(default, skip_serializing_if = "Origen::es_ci")]
+    pub origen: Origen,
 }
 
 impl InformeTarea {
@@ -1993,9 +2060,16 @@ impl InformeTarea {
             cerrados: aceptados.iter().filter(|a| !a.abierto()).count(),
             resumen: resumen.to_owned(),
             aceptados,
+            origen: Origen::Ci,
         }
     }
 
+    /// El mismo informe con origen `local` (TASK-209a).
+    pub fn local(mut self) -> Self {
+        self.origen = Origen::Local;
+        self
+    }
+
     /// El mismo informe en Markdown: veredicto, tabla de aceptados por
     /// [`plano`] y la seccion de la Regla 4D.
     pub fn markdown(&self) -> String {
@@ -2016,6 +2090,11 @@ impl InformeTarea {
             self.importantes,
             self.menores
         );
+        if self.origen == Origen::Local {
+            s.push_str(
+                "Origen: revision local (`tc2 review --informe`, modo sin puertas), sin el check de la App revisora.\n\n",
+            );
+        }
         if self.aceptados.is_empty() {
             s.push_str("Sin hallazgos aceptados.\n");
         } else {
@@ -2582,9 +2661,23 @@ mod tests {
             "r",
             Vec::new(),
         );
+        // TASK-209a: el de la CI no escribe `origen` (sale igual que antes);
+        // el local, si, y el esquema lo declara sin exigirlo.
+        let local = serde_json::to_value(informe.clone().local()).unwrap_or_else(|x| panic!("{x}"));
         let informe = serde_json::to_value(&informe).unwrap_or_else(|x| panic!("{x}"));
         assert!(requeridas("informe-tarea").contains(&"aceptados".to_owned()));
         assert_eq!(requeridas("informe-tarea"), claves(&informe));
+        assert_eq!(local["origen"], "local");
+        assert_eq!(
+            claves(&e["$defs"]["informe-tarea"]["properties"]),
+            claves(&local)
+        );
+        assert_eq!(
+            e["$defs"]["informe-tarea"]["properties"]["origen"]["enum"],
+            serde_json::json!(["ci", "local"])
+        );
+        let leido: InformeTarea = serde_json::from_value(local).unwrap_or_else(|x| panic!("{x}"));
+        assert_eq!(leido.origen, Origen::Local);
         let de = serde_json::to_value(&v.aceptados).unwrap_or_else(|x| panic!("{x}"));
         assert_eq!(requeridas("aceptado-de"), claves(&de[0]));
         // F6-6: el cierre y el cierre aceptado, con las claves del codigo.
diff --git a/crates/tc2/src/hallazgos/orden.rs b/crates/tc2/src/hallazgos/orden.rs
index c06e13de..1a3e8cbd 100644
--- a/crates/tc2/src/hallazgos/orden.rs
+++ b/crates/tc2/src/hallazgos/orden.rs
@@ -375,7 +375,7 @@ fn veredicto(a: &[String]) -> Result<Informe, Informe> {
     };
     let primero = lotes.first().map(Vec::as_slice).unwrap_or_default();
     escribir_json(
-        &dir.join("check.json"),
+        &dir.join(CHECK_JSON),
         &serde_json::json!({
             "conclusion": v.dictamen.conclusion(),
             "output": salida_de(primero),
@@ -403,6 +403,87 @@ fn veredicto(a: &[String]) -> Result<Informe, Informe> {
         .con("cerrados", v.cerrados.to_string()))
 }
 
+/// Fichero del check que escribe `veredicto --salida <dir>`.
+pub const CHECK_JSON: &str = "check.json";
+
+/// La salida de `veredicto --salida <dir>` leida de vuelta (TASK-209a: la
+/// revision local que guarda `tc2 review --informe <dir>`).
+#[derive(Debug, Clone, PartialEq, Eq)]
+pub struct SalidaVeredicto {
+    /// `success` o `failure`.
+    pub conclusion: String,
+    /// `output.title`.
+    pub titulo: String,
+    /// `output.summary`.
+    pub resumen: String,
+    /// Los de las anotaciones de `check.json` y de cada `anotaciones-<k>.json`.
+    pub aceptados: Vec<super::AceptadoDe>,
+}
+
+/// `output` de `check.json` y de cada `anotaciones-<k>.json`.
+#[derive(serde::Deserialize)]
+#[serde(deny_unknown_fields)]
+struct SalidaCheck {
+    title: String,
+    summary: String,
+    annotations: Vec<super::Anotacion>,
+}
+
+/// `check.json` ([`veredicto`]).
+#[derive(serde::Deserialize)]
+#[serde(deny_unknown_fields)]
+struct CheckEscrito {
+    conclusion: String,
+    output: SalidaCheck,
+}
+
+/// Cada `anotaciones-<k>.json` ([`veredicto`]).
+#[derive(serde::Deserialize)]
+#[serde(deny_unknown_fields)]
+struct LoteEscrito {
+    output: SalidaCheck,
+}
+
+/// Lee la salida de [`veredicto`] en `dir` (`check.json` y los
+/// `anotaciones-<k>.json` seguidos desde 1) con la misma lectura que el
+/// check publicado ([`super::aceptados_de_check`]). `Err` con la causa:
+/// `sin-check` (no se lee), `grande` (pasa de [`TOPE_JSON`]),
+/// `no-es-veredicto` (no es JSON del contrato: prosa, por ejemplo),
+/// `aceptado-invalido` o `no-casa`.
+pub fn leer_salida_veredicto(dir: &Path) -> Result<SalidaVeredicto, &'static str> {
+    fn leer<T: serde::de::DeserializeOwned>(p: &Path) -> Result<T, &'static str> {
+        let texto = crate::lectura::texto_con_tope(p, TOPE_JSON)
+            .map_err(|_| "sin-check")?
+            .ok_or("grande")?;
+        serde_json::from_str(&texto).map_err(|_| "no-es-veredicto")
+    }
+    let check: CheckEscrito = leer(&dir.join(CHECK_JSON))?;
+    let mut anotaciones = check.output.annotations;
+    for k in 1.. {
+        let p = dir.join(format!("anotaciones-{k}.json"));
+        if !p.exists() {
+            break;
+        }
+        let lote: LoteEscrito = leer(&p)?;
+        anotaciones.extend(lote.output.annotations);
+    }
+    let crudos: Vec<Option<&str>> = anotaciones
+        .iter()
+        .map(|a| Some(a.raw_details.as_str()))
+        .collect();
+    let aceptados = super::aceptados_de_check(&check.output.title, &check.conclusion, &crudos)
+        .map_err(super::CheckInvalido::texto)?;
+    // Un `incompleta` sin anotaciones casa con cualquier titulo: sin ronda
+    // legible tampoco es de `veredicto`.
+    super::ronda_de_titulo(&check.output.title).ok_or("no-casa")?;
+    Ok(SalidaVeredicto {
+        conclusion: check.conclusion,
+        titulo: check.output.title,
+        resumen: check.output.summary,
+        aceptados,
+    })
+}
+
 // --- Rondas (F6-6) ------------------------------------------------------------
 
 /// Bytes que se leen como mucho de cada volcado de check-runs, pagina de
diff --git a/crates/tc2/src/i18n/catalogo/config.rs b/crates/tc2/src/i18n/catalogo/config.rs
index 2e083515..69be5f14 100644
--- a/crates/tc2/src/i18n/catalogo/config.rs
+++ b/crates/tc2/src/i18n/catalogo/config.rs
@@ -170,6 +170,10 @@ crate::i18n::textos! {
         es: "prohibida en un derivado de tipo comprueba",
         en: "forbidden in a derivado of tipo comprueba",
     }
+    LOCAL_CON_REVISOR {
+        es: "local (sin puertas) no admite plataforma.revisor_id: con la App revisora la revision es la del check revision-ia de la CI; quita uno de los dos",
+        en: "local (no gates) does not allow plataforma.revisor_id: with the reviewer App the review is the CI revision-ia check; remove one of them",
+    }
     CLAVE_NO_ADMITIDA_016 {
         es: "clave no admitida: es de la configuracion de la 0.16 (tc2 actualizar la traduce)",
         en: "key not accepted: it belongs to the 0.16 configuration (tc2 actualizar translates it)",
diff --git a/crates/tc2/src/i18n/catalogo/revision.rs b/crates/tc2/src/i18n/catalogo/revision.rs
index 5e80718c..35baf99e 100644
--- a/crates/tc2/src/i18n/catalogo/revision.rs
+++ b/crates/tc2/src/i18n/catalogo/revision.rs
@@ -2,8 +2,16 @@
 
 crate::i18n::textos! {
     USO_REVIEW {
-        es: "uso: review [--json] TASK-NNN",
-        en: "usage: review [--json] TASK-NNN",
+        es: "uso: review [--json] TASK-NNN [--informe <dir>]; --informe, solo con modo_revision: local, guarda la salida de tc2 hallazgos veredicto --salida <dir>",
+        en: "usage: review [--json] TASK-NNN [--informe <dir>]; --informe, only with modo_revision: local, saves the output of tc2 hallazgos veredicto --salida <dir>",
+    }
+    REVISION_NO_LOCAL {
+        es: "review --informe de la tarea {id} solo vale sin puertas: la configuracion de origin/develop no declara modo_revision: local, y la revision la publica el check revision-ia de la CI; quita --informe o declara modo_revision: local (sin plataforma.revisor_id)",
+        en: "review --informe of task {id} only works without gates: the origin/develop configuration does not declare modo_revision: local, and the review is published by the CI revision-ia check; drop --informe or declare modo_revision: local (without plataforma.revisor_id)",
+    }
+    INFORME_LOCAL_INVALIDO {
+        es: "{ruta} no es la salida de tc2 hallazgos veredicto --salida para la tarea {id} ({causa}): valida cada respuesta con tc2 hallazgos validar, juntalas con tc2 hallazgos veredicto --salida <dir> y repite review --informe <dir>; no se escribio nada",
+        en: "{ruta} is not the output of tc2 hallazgos veredicto --salida for task {id} ({causa}): validate each answer with tc2 hallazgos validar, join them with tc2 hallazgos veredicto --salida <dir> and repeat review --informe <dir>; nothing was written",
     }
     QUE_REVIEW {
         es: "Empuja la rama de la tarea y abre su PR para la revision.",
diff --git a/crates/tc2/src/plataforma/github.rs b/crates/tc2/src/plataforma/github.rs
index c64732d9..d998b7e1 100644
--- a/crates/tc2/src/plataforma/github.rs
+++ b/crates/tc2/src/plataforma/github.rs
@@ -948,25 +948,17 @@ impl Plataforma for GitHub {
                 .parsear::<Vec<AnotacionApi>>(op, c)
                 .map(|v| v.into_iter().map(|a| a.raw_details).collect())
         })?;
-        // Cada `raw_details` es un aceptado que escribio `tc2 hallazgos
-        // veredicto`; uno que falta o no tiene esa forma falla cerrado.
-        let aceptados = crudos
-            .iter()
-            .map(|c| {
-                c.as_deref()
-                    .and_then(|c| serde_json::from_str::<crate::hallazgos::AceptadoDe>(c).ok())
-                    .ok_or_else(|| self.con.invalida_por(op, &t::RAW_DETAILS_REVISION))
-            })
-            .collect::<Paso<Vec<_>>>()?;
         let salida = check.output.unwrap_or_default();
         let conclusion = check.conclusion.unwrap_or_default();
         let titulo = salida.title.unwrap_or_default();
-        // El titulo tiene que casar con la conclusion y con los aceptados
-        // leidos: un lote de anotaciones que no llego, o un check alterado,
-        // falla cerrado en vez de dar un informe incoherente.
-        if crate::hallazgos::dictamen_publicado(&titulo, &conclusion, &aceptados).is_none() {
-            return Err(self.con.invalida_por(op, &t::RAW_DETAILS_REVISION));
-        }
+        // Cada `raw_details` es un aceptado que escribio `tc2 hallazgos
+        // veredicto` y el titulo casa con la conclusion y con ellos: un lote
+        // de anotaciones que no llego, o un check alterado, falla cerrado en
+        // vez de dar un informe incoherente (la misma lectura que la
+        // revision local, TASK-209a).
+        let crudos: Vec<Option<&str>> = crudos.iter().map(Option::as_deref).collect();
+        let aceptados = crate::hallazgos::aceptados_de_check(&titulo, &conclusion, &crudos)
+            .map_err(|_| self.con.invalida_por(op, &t::RAW_DETAILS_REVISION))?;
         Ok(RevisionPublicada {
             sha: p.head.sha,
             conclusion,
diff --git a/crates/tc2/src/revision/mod.rs b/crates/tc2/src/revision/mod.rs
index c13ea413..ebe2d8ce 100644
--- a/crates/tc2/src/revision/mod.rs
+++ b/crates/tc2/src/revision/mod.rs
@@ -32,8 +32,14 @@
 //! y de su plan en la rama de estado; `board` ya enlaza PR y tarea por la
 //! rama.
 //!
+//! TASK-209a (modo sin puertas, `modo_revision: local` en la configuracion
+//! de la base, [`modo`]): no hay check que leer (`revision-ia=local`) y
+//! `review --informe <dir>` guarda la salida de `tc2 hallazgos veredicto
+//! --salida <dir>` por el mismo [`GuardarRevision`] (misma ruta, `origen:
+//! local`), leida y validada antes de empujar nada.
+//!
 //! Linea: `review ok id=TASK-NNN rama=<r> pr=<n> estado=en-revision
-//! revision-ia=<ok|pendiente|fallo|sin-revisor|sin-leer>
+//! revision-ia=<ok|pendiente|fallo|sin-revisor|sin-leer|local>
 //! [hallazgos=<rojo|verde|incompleta|tope|sin-leer> [informe=<ruta> ronda=R
 //! nuevos=N cerrados=C sha=<head revisado>]] revisoras=<ids>
 //! modelo=<m> reglas=<ids> avisos=<...>` (la seleccion de F6-3, anotada en
@@ -50,9 +56,10 @@ use crate::config;
 use crate::contrato::{Informe, Resultado, Valor};
 use crate::estado::{self, Fallo, Operacion, como_orden};
 use crate::git::{self, Git};
+use crate::hallazgos::InformeTarea;
 use crate::i18n::Mensaje;
 use crate::i18n::catalogo::revision as txt;
-use crate::plataforma::{ModeloPuertas, Paso, Plataforma, Rol};
+use crate::plataforma::{ModeloPuertas, Paso, Plataforma, RevisionPublicada, Rol};
 use crate::seleccion;
 use crate::tarea::{EN_REVISION, Tarea};
 use crate::toma;
@@ -85,22 +92,75 @@ pub struct Entorno<'a> {
     pub claude: Option<&'a Path>,
 }
 
-/// `review TASK-NNN` (sin `--json`, que quita `lib.rs`).
+/// Opcion de la revision local (TASK-209a): la carpeta que deja `tc2
+/// hallazgos veredicto --salida <dir>`.
+pub const OPCION_INFORME: &str = "--informe";
+
+/// `revision-ia=` de la linea en modo sin puertas: no hay check que leer.
+pub const LOCAL: &str = "local";
+
+/// Como se revisa una tarea (TASK-209a): la fuente unica del modo, que
+/// consulta `review` (y las partes b y c de TASK-209, `auto` y `finish`).
+#[derive(Debug, Clone, Copy, PartialEq, Eq)]
+pub enum Modo {
+    /// El check `revision-ia` de la CI, con su origen
+    /// (`plataforma.revisor_id`); sin el, `sin-revisor`.
+    Ci {
+        /// El `app_id` (GitHub) o `user.id` (GitLab) del revisor, nunca 0.
+        origen: Option<u64>,
+    },
+    /// Sin puertas (`modo_revision: local`, F1-10 paradas locales): la
+    /// revision local la guarda `review --informe` y la persona mergea.
+    Local,
+}
+
+/// El modo de revision de la configuracion de la base `leida` (la de
+/// [`config::de_base`]). Sin base o sin configuracion, `Ci` sin origen (el
+/// suelo: nunca sin puertas por accidente); una que no vale o no se lee,
+/// `Err` con su informe a nombre de `review` (falla cerrado). `local` con
+/// `plataforma.revisor_id` no llega aqui: lo rechaza la propia lectura.
+pub fn modo(leida: &Result<config::Config, Informe>) -> Result<Modo, Informe> {
+    match leida {
+        Ok(c) if c.modo_revision == config::ModoRevision::Local => Ok(Modo::Local),
+        Ok(c) => Ok(Modo::Ci {
+            origen: c
+                .plataforma
+                .as_ref()
+                .and_then(|p| p.revisor_id)
+                .filter(|id| *id != 0),
+        }),
+        Err(i) if config::falta(i) => Ok(Modo::Ci { origen: None }),
+        Err(i) => Err(i.clone().renombrado(NOMBRE)),
+    }
+}
+
+/// `review TASK-NNN [--informe <dir>]` (sin `--json`, que quita `lib.rs`).
+/// `<dir>` es relativo a la carpeta de la orden.
 pub fn orden(args: &[String], e: &Entorno<'_>) -> Informe {
     let uso = |motivo: &str| {
         Informe::nuevo(NOMBRE, Resultado::Uso)
             .con("motivo", motivo)
             .diagnostico(&txt::USO_REVIEW)
     };
-    match crate::tarea::id_unico(args) {
-        Ok(id) => review_en(e, id),
-        Err(motivo) => uso(motivo),
-    }
+    let (id, informe) = match crate::tarea::id_primero(args) {
+        Err(motivo) => return uso(motivo),
+        Ok((id, [])) => (id, None),
+        Ok((_, [o])) if o == OPCION_INFORME => return uso("sin-informe"),
+        Ok((id, [o, dir])) if o == OPCION_INFORME => (id, Some(e.base.dir.join(dir))),
+        Ok(_) => return uso("argumentos-de-mas"),
+    };
+    revision_en(e, id, informe.as_deref())
 }
 
 /// `review` de la tarea `id` en el repo de `e`.
 pub fn review_en(e: &Entorno<'_>, id: &str) -> Informe {
-    let i = match paso(e, id) {
+    revision_en(e, id, None)
+}
+
+/// `review` de la tarea `id`, con la revision local de la carpeta `informe`
+/// si se da (TASK-209a).
+pub fn revision_en(e: &Entorno<'_>, id: &str, informe: Option<&Path>) -> Informe {
+    let i = match paso(e, id, informe) {
         Ok(i) | Err(i) => i,
     };
     como_orden(i, NOMBRE, "id", id)
@@ -261,7 +321,52 @@ fn autorrevision_en_rama(
     .con("rama", rama))
 }
 
-fn paso(e: &Entorno<'_>, id: &str) -> Result<Informe, Informe> {
+/// La revision local de la carpeta `dir` para la tarea `id` (TASK-209a),
+/// leida y validada antes de escribir nada, con el head de `rama` como
+/// commit revisado. Solo en modo [`Modo::Local`]: en `Ci`, `rechazada
+/// motivo=revision-no-local`; la salida que no es la de `veredicto` (prosa,
+/// un aceptado sin evidencia...), `rechazada motivo=informe-invalido
+/// causa=<c>`.
+fn revision_local(
+    (g, principal): (&Git, &Path),
+    (id, rama): (&str, &str),
+    modo: Modo,
+    dir: &Path,
+) -> Result<RevisionPublicada, Informe> {
+    if modo != Modo::Local {
+        return Err(Fallo::de_tarea(
+            "revision-no-local",
+            Mensaje::nuevo(&txt::REVISION_NO_LOCAL),
+            id,
+        )
+        .informe(NOMBRE));
+    }
+    let s = crate::hallazgos::orden::leer_salida_veredicto(dir).map_err(|causa| {
+        Fallo::de_tarea(
+            "informe-invalido",
+            Mensaje::nuevo(&txt::INFORME_LOCAL_INVALIDO)
+                .con("ruta", dir.display().to_string())
+                .con("causa", causa),
+            id,
+        )
+        .informe(NOMBRE)
+        .con("causa", causa)
+    })?;
+    let Some(sha) = git::commit_de(g, principal, NOMBRE, &format!("refs/heads/{rama}"))? else {
+        return Err(
+            Fallo::de_tarea("sin-rama", Mensaje::nuevo(&txt::SIN_RAMA), id).informe(NOMBRE),
+        );
+    };
+    Ok(RevisionPublicada {
+        sha,
+        conclusion: s.conclusion,
+        titulo: s.titulo,
+        resumen: s.resumen,
+        aceptados: s.aceptados,
+    })
+}
+
+fn paso(e: &Entorno<'_>, id: &str, informe: Option<&Path>) -> Result<Informe, Informe> {
     let (g, dir, ahora) = (e.base.git, e.base.dir, e.base.ahora);
     // 1. Lo de ahora del remoto: el estado y la rama.
     let principal = git::traer(g, dir, NOMBRE)?;
@@ -302,7 +407,19 @@ fn paso(e: &Entorno<'_>, id: &str) -> Result<Informe, Informe> {
     // TASK-060b: la configuracion de la base y el diff de la rama, una sola
     // vez: los usan la regla del metodo, la seleccion y `revisor_id`.
     let mut avisos_cfg = Vec::new();
-    let cfg = config::de_base_o_suelo_con_aviso(g, &principal, &mut avisos_cfg);
+    let leida = config::de_base(g, &principal);
+    // TASK-209a: el modo de revision. Con `--informe`, una configuracion
+    // que no vale rechaza; sin el, `Ci` sin origen como hasta ahora (el
+    // aviso `config-de-base-no-leida`): nunca sin puertas por un error.
+    let modo = match (modo(&leida), informe) {
+        (Ok(m), _) => m,
+        (Err(i), Some(_)) => return Err(i),
+        (Err(_), None) => Modo::Ci { origen: None },
+    };
+    let cfg = config::o_suelo_con_aviso(leida, &mut avisos_cfg);
+    let local = informe
+        .map(|dir| revision_local((g, &principal), (id, &rama), modo, dir))
+        .transpose()?;
     let rutas: Option<Vec<String>> =
         git::ficheros_de_rama(g, &principal, NOMBRE, &git::en_origin(&base), &rama)
             .ok()
@@ -347,8 +464,10 @@ fn paso(e: &Entorno<'_>, id: &str) -> Result<Informe, Informe> {
     let escribir = |op: &dyn estado::Operacion| {
         crate::roadmap::transaccion_con_roadmap(g, dir, e.base.catalogo, op)
     };
-    let revisor = cfg.plataforma.as_ref().and_then(|p| p.revisor_id);
-    let origen = revisor.filter(|id| *id != 0);
+    let origen = match modo {
+        Modo::Ci { origen } => origen,
+        Modo::Local => None,
+    };
     let con_pr = |i: Informe, pr: u64| i.con("rama", rama.as_str()).con("pr", pr.to_string());
     let mut previo: Option<Guardado> = None;
     if let (Some(origen), true) = (origen, t.estado == EN_REVISION)
@@ -392,9 +511,13 @@ fn paso(e: &Entorno<'_>, id: &str) -> Result<Informe, Informe> {
             ));
         }
     }
-    // 7. `revision-ia`, leido con el agente.
-    let ria = revision_ia(p.as_ref(), publicado.pr, revisor);
-    // 8. F6-5: con el check terminado, su informe en la carpeta de la tarea.
+    // 7. `revision-ia`, leido con el agente (sin puertas no hay check).
+    let ria = match modo {
+        Modo::Ci { origen } => revision_ia(p.as_ref(), publicado.pr, origen),
+        Modo::Local => LOCAL,
+    };
+    // 8. F6-5: con el check terminado, su informe en la carpeta de la tarea;
+    // TASK-209a: sin puertas, la revision local por el mismo punto unico.
     let mut leido_tras_push: Option<Option<Guardado>> = None;
     if let (Some(origen), "ok" | "fallo") = (origen, ria) {
         leido_tras_push = Some(
@@ -402,6 +525,15 @@ fn paso(e: &Entorno<'_>, id: &str) -> Result<Informe, Informe> {
                 .map_err(|i| con_pr(i, publicado.pr))?,
         );
     }
+    if let Some(r) = &local {
+        let informe = informe_de(id, publicado.pr, r).map(InformeTarea::local);
+        leido_tras_push = Some(
+            informe
+                .map(|i| guardar(&escribir, (id, &quien), &i))
+                .transpose()
+                .map_err(|i| con_pr(i, publicado.pr))?,
+        );
+    }
     let guardado = previo.as_ref().is_some_and(|g| g.escrito)
         || leido_tras_push
             .as_ref()
@@ -482,28 +614,45 @@ fn guardar_informe(
     pr: u64,
     origen: u64,
 ) -> Result<Option<Guardado>, Informe> {
-    let leido = p.leer_revision(Rol::Agente, pr, origen).ok().and_then(|r| {
-        let d = crate::hallazgos::Dictamen::de_titulo(&r.titulo)?;
-        let ronda = crate::hallazgos::ronda_de_titulo(&r.titulo)?;
-        Some(crate::hallazgos::InformeTarea::nuevo(
-            id,
-            (pr, &r.sha, ronda),
-            (&r.conclusion, d),
-            &r.resumen,
-            r.aceptados,
-        ))
-    });
+    let leido = p
+        .leer_revision(Rol::Agente, pr, origen)
+        .ok()
+        .and_then(|r| informe_de(id, pr, &r));
     let Some(informe) = leido else {
         return Ok(None);
     };
-    let op = GuardarRevision::nueva(id, quien, &informe);
+    guardar(escribir, (id, quien), &informe).map(Some)
+}
+
+/// El informe de la tarea `id` con la revision `r` del PR `pr` (la del
+/// check o, TASK-209a, la local); `None` si su titulo no es de tc2.
+fn informe_de(id: &str, pr: u64, r: &RevisionPublicada) -> Option<InformeTarea> {
+    let d = crate::hallazgos::Dictamen::de_titulo(&r.titulo)?;
+    let ronda = crate::hallazgos::ronda_de_titulo(&r.titulo)?;
+    Some(InformeTarea::nuevo(
+        id,
+        (pr, &r.sha, ronda),
+        (&r.conclusion, d),
+        &r.resumen,
+        r.aceptados.clone(),
+    ))
+}
+
+/// Guarda `informe` en la carpeta de la tarea por el punto unico de
+/// escritura ([`GuardarRevision`]); `Err` si la escritura fallo.
+fn guardar(
+    escribir: &dyn Fn(&dyn estado::Operacion) -> Informe,
+    (id, quien): (&str, &crate::identidad::Quien),
+    informe: &InformeTarea,
+) -> Result<Guardado, Informe> {
+    let op = GuardarRevision::nueva(id, quien, informe);
     let gr = escribir(&op);
     let escrito = match gr.resultado {
         Resultado::Ok => true,
         Resultado::SinCambios => false,
         _ => return Err(estado::con_dueno(gr, op.dueno.login())),
     };
-    Ok(Some(Guardado {
+    Ok(Guardado {
         veredicto: informe.veredicto.texto(),
         informe: Some((
             op.ruta_json(),
@@ -513,7 +662,7 @@ fn guardar_informe(
         )),
         sha: Some(informe.sha.clone()),
         escrito,
-    }))
+    })
 }
 
 /// Los avisos de desviacion y diluvio (TASK-176) de la tarea `id` con el
@@ -649,6 +798,56 @@ mod tests {
         assert_eq!(revision_ia(&p, 7, Some(99)), "sin-leer");
     }
 
+    /// TASK-209a (C2, unitario): el modo sale de la marca explicita. Sin
+    /// configuracion, o sin la clave, `Ci` (con el origen si lo hay, nunca
+    /// 0); `local`, `Local`; `local` con `revisor_id` o una configuracion
+    /// que no se lee, `Err` a nombre de `review`: nunca `Local` por un
+    /// error.
+    #[test]
+    fn modo_de_la_configuracion_de_la_base() {
+        let leer = |t: &str| config::leer(t).map_err(|e| e.informe());
+        let ci = |origen| Some(Modo::Ci { origen });
+        let revisor = "---\nformato: 2\nplataforma: {proveedor: github, api: 'https://api.github.com', revisor_id: ";
+        assert_eq!(modo(&leer("---\nformato: 2\n")).ok(), ci(None));
+        assert_eq!(
+            modo(&leer("---\nformato: 2\nmodo_revision: ci\n")).ok(),
+            ci(None)
+        );
+        assert_eq!(modo(&leer(&format!("{revisor}99}}\n"))).ok(), ci(Some(99)));
+        assert_eq!(modo(&leer(&format!("{revisor}0}}\n"))).ok(), ci(None));
+        assert_eq!(
+            modo(&leer("---\nformato: 2\nmodo_revision: local\n")).ok(),
+            Some(Modo::Local)
+        );
+        let falta =
+            Informe::nuevo(config::NOMBRE, Resultado::Rechazada).con("motivo", "sin-config");
+        assert_eq!(modo(&Err(falta)).ok(), ci(None));
+        for (texto, motivo) in [
+            (
+                format!("{revisor}99}}\nmodo_revision: local\n"),
+                "config-invalida",
+            ),
+            (
+                "---\nformato: 2\nmodo_revision: [local\n".to_owned(),
+                "yaml",
+            ),
+            (
+                "---\nformato: 2\nmodo_revision: remoto\n".to_owned(),
+                "config-invalida",
+            ),
+        ] {
+            let i = modo(&leer(&texto)).err();
+            assert_eq!(
+                i.as_ref().map(|i| (
+                    i.linea().starts_with("review rechazada "),
+                    i.valor("motivo")
+                )),
+                Some((true, Some(motivo))),
+                "{texto}"
+            );
+        }
+    }
+
     /// TASK-207: `estado_de_check` pide el check y el origen que se le dan
     /// (la puerta de `verificacion` del lote), no `revision-ia`.
     #[test]
````

## Excluido del diff (10 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-209a/tarea.md                                                                        | 51 ---------------------------------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-209a/planificacion/brainstorm/peticion-brainstorm-arquitectura-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-209a/planificacion/brainstorm/peticion-brainstorm-riesgos-1.md      |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-209a/planificacion/brainstorm/peticion-brainstorm-testing-1.md      |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-209a/planificacion/brainstorm/peticion-unificador-1.md              |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-209a/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md   |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-209a/planificacion/brainstorm/salida-brainstorm-riesgos-1.md        |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-209a/planificacion/brainstorm/salida-brainstorm-testing-1.md        |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-209a/planificacion/plan-final.md                                    |  0
 tareas/02-en-curso/TASK-209a/tarea.md                                                                         | 71 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 10 files changed, 71 insertions(+), 51 deletions(-)
````

## Tests del diff (2 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/config.rs" ":(literal)crates/tc2/tests/revision.rs"
````

````
crates/tc2/tests/config.rs   |  12 ++++++++++
 crates/tc2/tests/revision.rs | 205 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++-
 2 files changed, 216 insertions(+), 1 deletion(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `falta` (crates/tc2/src/config/mod.rs:600) ~ `Falsa` (crates/tc2/src/identidad.rs:630), `Falsa` (crates/tc2/src/tablero.rs:1076), `Falsa` (crates/tc2/tests/tablero.rs:94) y 2 mas
- `texto` (crates/tc2/src/hallazgos/mod.rs:1609) ~ `texto` (crates/tc2/src/actualizar_cli.rs:391), `texto` (crates/tc2/src/config/claves.rs:100), `texto` (crates/tc2/src/config/claves.rs:181) y 37 mas
- `Origen` (crates/tc2/src/hallazgos/mod.rs:1979) ~ `Origen` (crates/tc2/src/descarga.rs:54), `Origen` (crates/tc2/src/inventario.rs:75), `origin` (crates/tc2/tests/identidad.rs:69)
- `local` (crates/tc2/src/hallazgos/mod.rs:2068) ~ `Local` (crates/tc2/src/estado/lectura.rs:239)
- `SalidaCheck` (crates/tc2/src/hallazgos/orden.rs:426) ~ `SalidaCheck` (crates/tc2/src/hallazgos/ronda.rs:89)
- `leer` (crates/tc2/src/hallazgos/orden.rs:454) ~ `leer` (crates/tc2/src/config/mod.rs:476), `leer` (crates/tc2/src/estado/dueno.rs:100), `leer` (crates/tc2/src/estado/frescura.rs:211) y 33 mas
- `Modo` (crates/tc2/src/revision/mod.rs:105) ~ `Modo` (crates/tc2/src/hallazgos/ronda.rs:17), `Modo` (crates/tc2/src/instalacion.rs:13), `modo` (crates/tc2/src/instalacion.rs:289) y 3 mas
- `modo` (crates/tc2/src/revision/mod.rs:122) ~ `Modo` (crates/tc2/src/hallazgos/ronda.rs:17), `Modo` (crates/tc2/src/instalacion.rs:13), `modo` (crates/tc2/src/instalacion.rs:289) y 3 mas
- `revision_en` (crates/tc2/src/revision/mod.rs:162) ~ `revision_de` (crates/tc2/src/metricas/fuente.rs:189), `revision_ia` (crates/tc2/src/revision/mod.rs:174), `revision_con` (crates/tc2/src/seleccion/mod.rs:519)
- `paso` (crates/tc2/src/revision/mod.rs:369) ~ `paso` (.github/scripts/primera-tarea.sh:147), `Paso` (crates/tc2/src/auto/fase.rs:44), `paso` (crates/tc2/src/auto/mod.rs:169) y 13 mas
- `informe_de` (crates/tc2/src/revision/mod.rs:629) ~ `informe_de` (crates/tc2/src/siguiente.rs:116), `informes_de` (crates/tc2/src/metricas/mod.rs:278)
- `guardar` (crates/tc2/src/revision/mod.rs:643) ~ `guardar` (crates/tc2/src/confianza/mod.rs:313), `guardar` (crates/tc2/src/estado/dueno.rs:28), `guardar` (crates/tc2/src/estado/pendientes.rs:99) y 4 mas

### Posible duplicacion dentro de la tarea

Definiciones nuevas parecidas entre si: la misma tarea puede estar escribiendo dos veces lo mismo.

- `Modo` (crates/tc2/src/revision/mod.rs:105) ~ `modo` (crates/tc2/src/revision/mod.rs:122)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `texto` (crates/tc2/src/hallazgos/mod.rs:1609) ~ `motivo` (crates/tc2/src/desinstalar/texto.rs:40): 100 %
- `texto` (crates/tc2/src/hallazgos/mod.rs:1609) ~ `texto` (crates/tc2/src/inventario.rs:65): 100 %
- `texto` (crates/tc2/src/hallazgos/mod.rs:1609) ~ `nombre` (crates/tc2/src/plan/operacion.rs:76): 100 %
- `texto` (crates/tc2/src/hallazgos/mod.rs:1609) ~ `nombre` (crates/tc2/src/plataforma/mod.rs:60): 100 %
- `texto` (crates/tc2/src/hallazgos/mod.rs:1609) ~ `titulo` (crates/tc2/src/plataforma/mod.rs:68): 100 %
- `falta` (crates/tc2/src/config/mod.rs:600) ~ `es_rojo` (crates/tc2/src/verificacion/ejecutar.rs:336): 96 %
- `texto` (crates/tc2/src/hallazgos/mod.rs:1609) ~ `orden` (crates/tc2/src/migrar/aplicar.rs:359): 96 %
- `texto` (crates/tc2/src/hallazgos/mod.rs:1609) ~ `texto` (crates/tc2/src/verificacion/informe.rs:30): 96 %
- `texto` (crates/tc2/src/hallazgos/mod.rs:1609) ~ `nombre` (crates/tc2/tests/identidad.rs:40): 96 %
- `texto` (crates/tc2/src/hallazgos/mod.rs:1609) ~ `origin` (crates/tc2/tests/identidad.rs:69): 96 %
- ... y 3 mas

