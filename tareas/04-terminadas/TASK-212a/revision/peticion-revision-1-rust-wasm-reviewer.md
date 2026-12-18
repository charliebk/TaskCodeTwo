# Peticion de revision — TASK-212a (ronda 1)

- Tarea: TASK-212a — catálogo y modelo (120 min) (parte a de TASK-212)
- Rama revisada: feature/task-212-actualizar-conserva-todo-y-demuestra-que
- Rama base: develop
- Commit revisado (HEAD): cb5b7fdf6e664d5bf375b09f8b26ffdf9b8cb93b
- Fecha: 2026-12-17
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-212a (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-212a/tarea.md
- tareas/03-en-revision/TASK-212a/planificacion/
- crates/tc2/src/i18n/catalogo/config.rs
- crates/tc2/src/migrar.rs
- crates/tc2/src/migrar/formato2.rs
- crates/tc2/src/migrar/legado.rs
- crates/tc2/src/tarea/modelo.rs
- crates/tc2/src/tarea/yaml.rs
- crates/tc2/tests/actualizar_proyecto.rs
- crates/tc2/tests/tarea.rs

## Commits a revisar (git log develop..HEAD)

````
cb5b7fdf docs(TASK-212a): resultado y autorrevision
26711b8b feat(TASK-212a): catalogo unico migrar/legado.rs, Destino::Legado y legado en la tarea
26737940 docs(TASK-212a): filas 83-85 de la adenda TASK-211 y recuento
43d00870 chore(TASK-212a): tarea en curso
````

## Diff de tu dominio (8 fichero(s) de 9; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/i18n/catalogo/config.rs b/crates/tc2/src/i18n/catalogo/config.rs
index 69be5f14..174c7cbe 100644
--- a/crates/tc2/src/i18n/catalogo/config.rs
+++ b/crates/tc2/src/i18n/catalogo/config.rs
@@ -31,8 +31,8 @@ crate::i18n::textos! {
         en: "fix the YAML in {ruta}",
     }
     ARREGLO_CLAVES_016 {
-        es: "quedan claves de la 0.16: tc2 actualizar las traduce",
-        en: "0.16 keys remain: tc2 actualizar translates them",
+        es: "quedan claves de la 0.16: tc2 actualizar las traduce o las guarda en legado",
+        en: "0.16 keys remain: tc2 actualizar translates them or keeps them in legado",
     }
     ARREGLO_ESQUEMA {
         es: "corrige {ruta} (esquema: crates/tc2/esquemas/config.schema.json)",
@@ -175,8 +175,8 @@ crate::i18n::textos! {
         en: "local (no gates) does not allow plataforma.revisor_id: with the reviewer App the review is the CI revision-ia check; remove one of them",
     }
     CLAVE_NO_ADMITIDA_016 {
-        es: "clave no admitida: es de la configuracion de la 0.16 (tc2 actualizar la traduce)",
-        en: "key not accepted: it belongs to the 0.16 configuration (tc2 actualizar translates it)",
+        es: "clave no admitida: es de la configuracion de la 0.16 (tc2 actualizar la traduce o la guarda en legado)",
+        en: "key not accepted: it belongs to the 0.16 configuration (tc2 actualizar translates it or keeps it in legado)",
     }
     CLAVE_NO_ADMITIDA {
         es: "clave no admitida",
diff --git a/crates/tc2/src/migrar.rs b/crates/tc2/src/migrar.rs
index 49c80cc9..eef5b0cc 100644
--- a/crates/tc2/src/migrar.rs
+++ b/crates/tc2/src/migrar.rs
@@ -30,6 +30,7 @@ mod criterio;
 mod deshacer;
 pub mod formato2;
 pub mod historia;
+pub mod legado;
 mod marcador;
 
 use std::collections::{BTreeMap, BTreeSet};
@@ -60,9 +61,6 @@ const CARPETAS: [(&str, &str); 6] = [
 /// Estados de la 0.16 con trabajo a medias: bloquean la migracion.
 const A_MEDIAS: [&str; 3] = ["en-diseno", "en-curso", "en-revision"];
 
-/// Claves del frontmatter de la 0.16 que la 2.0 retira (F1-9).
-const RETIRADAS: [&str; 2] = ["revision_codex", "ultimo_commit_revisado"];
-
 /// Ruta de la config.
 const CONFIG: &str = crate::config::RUTA;
 
@@ -127,7 +125,9 @@ pub struct Plan {
     pub ya_migrado: bool,
     pub tareas: usize,
     pub descartadas: usize,
-    pub claves_retiradas: usize,
+    /// Claves del frontmatter que van al legado de su tarea
+    /// ([`legado::de_v1`]).
+    pub claves_legado: usize,
     pub precondiciones: usize,
     /// Uso de los campos de las tareas de formato 1 (F1-9).
     pub uso: adopcion::Uso,
@@ -311,14 +311,14 @@ fn movimientos(vista: &Vista<'_>, plan: &mut Plan) -> Result<Vec<Accion>, Inform
         let partes = texto
             .as_deref()
             .and_then(|t| crate::tarea::yaml::partir(t).ok());
-        let retiradas = match (&doc, &partes) {
-            (Some(Ok(Documento::Formato1(..))), Some(p)) => {
+        let a_legado = match (&doc, &partes) {
+            (Some(Ok(Documento::Formato1(v1, _))), Some(p)) => {
                 plan.uso.sumar(&p.yaml());
-                RETIRADAS.iter().filter(|k| p.tiene(k)).count()
+                legado::de_v1(v1, estado).len()
             }
             _ => 0,
         };
-        plan.claves_retiradas += retiradas;
+        plan.claves_legado += a_legado;
         plan.tareas += 1;
         let decision = if estado == "descartada" {
             plan.descartadas += 1;
@@ -329,7 +329,7 @@ fn movimientos(vista: &Vista<'_>, plan: &mut Plan) -> Result<Vec<Accion>, Inform
         let mut a = Accion::nueva(carpeta.clone(), "tarea", decision)
             .con("a", id.clone())
             .con("estado", estado)
-            .con("claves-retiradas", retiradas.to_string());
+            .con("claves-legado", a_legado.to_string());
         let mut avisos = Vec::new();
         let m = match &doc {
             Some(Ok(d)) if estado == "descartada" => {
@@ -397,20 +397,26 @@ fn movimientos(vista: &Vista<'_>, plan: &mut Plan) -> Result<Vec<Accion>, Inform
 }
 
 /// La config antes y despues: una accion por clave de la 0.16 (renombrar,
-/// retirar o conservar, [`formato2::destino`]) y la de `formato: 2`, con el
-/// hash de la config que se escribira (`convertida`) o `a-declarar` si el
-/// proyecto no ha dado la suya (`--config`, TASK-064a).
+/// conservar o legado, [`legado::destino`]; la que no tiene fila, con
+/// `motivo=no-inventariado`) y la de `formato: 2`, con el hash de la config
+/// que se escribira (`convertida`) o `a-declarar` si el proyecto no ha dado
+/// la suya (`--config`, TASK-064a).
 fn config(plana: &[(String, serde_json::Value)], convertida: Option<&str>) -> Vec<Accion> {
     let mut v: Vec<Accion> = plana
         .iter()
         .map(|(k, _)| {
             let ruta = format!("{CONFIG}#{k}");
-            match formato2::destino(k) {
-                formato2::Destino::Renombrar(a) => {
+            match legado::destino(k) {
+                legado::Destino::Renombrar(a) => {
                     Accion::nueva(ruta, "config", "renombrar").con("a", a.join("."))
                 }
-                formato2::Destino::Retirar => Accion::nueva(ruta, "config", "retirar"),
-                formato2::Destino::Conservar => Accion::nueva(ruta, "config", "conservar"),
+                legado::Destino::Conservar => Accion::nueva(ruta, "config", "conservar"),
+                legado::Destino::Legado { inventariada: true } => {
+                    Accion::nueva(ruta, "config", "legado")
+                }
+                legado::Destino::Legado {
+                    inventariada: false,
+                } => Accion::nueva(ruta, "config", "legado").con("motivo", legado::NO_INVENTARIADO),
             }
         })
         .collect();
@@ -823,7 +829,7 @@ fn simulado(plan: &Plan, json: bool, idioma: Idioma) -> Salida {
             .con("simulado", "si")
             .con("tareas", plan.tareas.to_string())
             .con("descartadas", plan.descartadas.to_string())
-            .con("claves-retiradas", plan.claves_retiradas.to_string())
+            .con("claves-legado", plan.claves_legado.to_string())
             .con("precondiciones", plan.precondiciones.to_string());
         if let Some(t) = &plan.hecho_a_mano {
             i = i
@@ -995,7 +1001,7 @@ pub fn es_de_proyecto(args: &[String]) -> bool {
 }
 
 #[cfg(test)]
-#[allow(clippy::unwrap_used)]
+#[allow(clippy::unwrap_used, clippy::panic)]
 mod tests {
     use super::*;
 
@@ -1046,6 +1052,63 @@ mod tests {
         }
     }
 
+    /// C3 de TASK-212a: toda clave de la config de la 0.16 que no se
+    /// traduce sale `decision=legado` en el plan y nunca llega a la config
+    /// de formato 2; la que no tiene fila en el catalogo, ademas, con
+    /// `motivo=no-inventariado`.
+    #[test]
+    fn config_016_que_no_se_traduce_va_a_legado() {
+        let valor = |k: &str| {
+            if k == "timeout_verificacion" {
+                "60".to_owned()
+            } else {
+                format!("v.{k}.")
+            }
+        };
+        let mut texto: String = crate::config::CLAVES_016
+            .iter()
+            .map(|k| format!("{k}: {}\n", valor(k)))
+            .collect();
+        texto.push_str("modo_flujo: manual\nclave_inventada: v.clave_inventada.\n");
+        let declarada = "verificacion:\n  shell: 'bash'\n  perfiles:\n    completa:\n      runner: {github: 'linux'}\n";
+        let convertida = formato2::config(&texto, declarada).unwrap();
+        let plana = formato2::plana_016(&texto).unwrap();
+        let lineas: Vec<String> = config(&plana, Some(&convertida))
+            .iter()
+            .map(|a| a.escribir(false))
+            .collect();
+        let linea = |k: &str, resto: &str| {
+            format!(
+                "accion ruta=.taskcode/config.yml#{k} clase=config dueno=taskcode-0.16 decision={resto}"
+            )
+        };
+        let mut a_legado = 0;
+        for k in crate::config::CLAVES_016 {
+            match legado::destino(k) {
+                legado::Destino::Renombrar(a) => {
+                    assert!(lineas.contains(&linea(k, &format!("renombrar a={}", a.join(".")))));
+                }
+                legado::Destino::Legado { .. } => {
+                    a_legado += 1;
+                    assert!(lineas.contains(&linea(k, "legado")), "{k}: {lineas:?}");
+                    assert!(!convertida.contains(&valor(k)), "{k}: {convertida}");
+                }
+                legado::Destino::Conservar => panic!("{k} pasaria a la config de formato 2"),
+            }
+        }
+        assert_eq!(a_legado, 28);
+        assert!(
+            lineas.contains(&linea("modo_flujo", "conservar")),
+            "{lineas:?}"
+        );
+        assert!(
+            lineas.contains(&linea("clave_inventada", "legado motivo=no-inventariado")),
+            "{lineas:?}"
+        );
+        assert!(!convertida.contains("clave_inventada"), "{convertida}");
+        assert!(crate::config::leer(&convertida).is_ok());
+    }
+
     /// MEN-1 de la ronda 1 de TASK-187b: ya en formato 2 no hay nada que
     /// aplicar, sea cual sea el hash (la migracion es idempotente, ADR
     /// F1-12 punto 1): `sin-cambios` con el hash del plan vacio y sin
diff --git a/crates/tc2/src/migrar/formato2.rs b/crates/tc2/src/migrar/formato2.rs
index 6bc47c57..4d0e38be 100644
--- a/crates/tc2/src/migrar/formato2.rs
+++ b/crates/tc2/src/migrar/formato2.rs
@@ -7,47 +7,16 @@
 
 use serde_json::{Map, Value};
 
-use crate::config::CLAVES_016;
+use super::legado::{self, Destino};
 use crate::i18n::Mensaje;
 use crate::i18n::catalogo::actualizar as txt;
 use crate::tarea::{Cuerpo, Tarea, TareaV1};
 
-/// Claves de la config de la 0.16 que cambian de nombre, con su ruta en la
-/// 2.0 (ADR F1-12 decision 2); las demas de [`CLAVES_016`] no existen en la
-/// 2.0 y se retiran.
-const RENOMBRADAS: [(&str, &[&str]); 2] = [
-    ("comando_verificacion", &["verificacion", "comando"]),
-    (
-        "timeout_verificacion",
-        &["verificacion", "perfiles", "completa", "timeout"],
-    ),
-];
-
-/// Lo que pasa con una clave de la config de la 0.16.
-#[derive(Debug, Clone, Copy, PartialEq, Eq)]
-pub enum Destino {
-    /// Pasa a esta ruta de la 2.0.
-    Renombrar(&'static [&'static str]),
-    /// No existe en la 2.0.
-    Retirar,
-    /// Es tambien de la 2.0 (`modo_flujo`, `tope_rondas`...): pasa tal cual.
-    Conservar,
-}
-
-/// El destino de la clave `clave` de la config de la 0.16.
-pub fn destino(clave: &str) -> Destino {
-    match RENOMBRADAS.iter().find(|(de, _)| *de == clave) {
-        Some((_, a)) => Destino::Renombrar(a),
-        None if CLAVES_016.contains(&clave) => Destino::Retirar,
-        None => Destino::Conservar,
-    }
-}
-
 /// `tarea.md` de la 0.16 en formato 2: el frontmatter de
-/// [`Tarea::desde_v1`] y `cuerpo`, el texto tras el frontmatter, byte a
-/// byte.
+/// [`Tarea::desde_v1`] con el legado del catalogo ([`legado::de_v1`]) y
+/// `cuerpo`, el texto tras el frontmatter, byte a byte.
 pub fn tarea(v1: &TareaV1, cuerpo: &str, estado: &str, motivo: Option<String>) -> String {
-    Tarea::desde_v1(v1, estado, motivo).escribir(&Cuerpo::leer(cuerpo))
+    Tarea::desde_v1(v1, estado, motivo, legado::de_v1(v1, estado)).escribir(&Cuerpo::leer(cuerpo))
 }
 
 /// Las claves de la config plana de la 0.16 con su valor, linea a linea
@@ -178,9 +147,10 @@ fn por_comas(v: &str) -> Vec<&str> {
 
 /// La config de la 2.0: `declarada` (lo que el proyecto declara, un mapa
 /// YAML) con los valores de la 0.16 (`texto_016`) que no declara: las
-/// renombradas en su ruta y las conservadas tal cual; las retiradas no
-/// pasan. Empieza por `---` y `formato: 2` (D2a) y tiene que valer para
-/// [`crate::config::leer`]; si no, el error dice la clave.
+/// renombradas en su ruta y las conservadas tal cual ([`legado::destino`]);
+/// las de legado no pasan nunca. Empieza por `---` y `formato: 2` (D2a) y
+/// tiene que valer para [`crate::config::leer`]; si no, el error dice la
+/// clave.
 pub fn config(texto_016: &str, declarada: &str) -> Result<String, Mensaje> {
     // La politica YAML comun (MEN-2 de rust-wasm, ronda 1).
     let leida: Value = serde_saphyr::from_str_with_options(declarada, crate::yaml::opciones())
@@ -192,9 +162,9 @@ pub fn config(texto_016: &str, declarada: &str) -> Result<String, Mensaje> {
     };
     m.remove("formato");
     for (k, valor) in plana_016(texto_016)? {
-        match destino(&k) {
+        match legado::destino(&k) {
             Destino::Renombrar(ruta) => poner_si_falta(&mut m, ruta, valor),
-            Destino::Retirar => {}
+            Destino::Legado { .. } => {}
             Destino::Conservar => {
                 m.entry(k).or_insert(valor);
             }
@@ -299,24 +269,10 @@ fn plano(clave: &str, v: &Value) -> String {
 }
 
 #[cfg(test)]
+#[allow(clippy::panic)]
 mod tests {
     use super::*;
 
-    #[test]
-    fn destino_de_las_claves_de_la_016() {
-        assert_eq!(
-            destino("comando_verificacion"),
-            Destino::Renombrar(&["verificacion", "comando"])
-        );
-        assert_eq!(destino("rama_base"), Destino::Retirar);
-        assert_eq!(destino("modo_flujo"), Destino::Conservar);
-        // Cada clave de la 0.16 se retira o se renombra: ninguna pasa a la
-        // 2.0 con un nombre que la 2.0 rechaza.
-        for k in CLAVES_016 {
-            assert_ne!(destino(k), Destino::Conservar, "{k}");
-        }
-    }
-
     #[test]
     fn plana_016_lee_como_la_016() {
         let s = |x: &str| Value::from(x);
@@ -436,7 +392,12 @@ mod tests {
         };
         let nuevo = tarea(&v1, cuerpo, "descartada", Some("La cubre otra.".to_owned()));
         assert_eq!(nuevo.split_once("\n---\n").map(|x| x.1), Some(cuerpo));
-        assert!(!nuevo.contains("revision_codex") && !nuevo.contains("ultimo_commit"));
+        // TASK-212a: lo que la 2.0 no usa va a `legado:` (antes se retiraba),
+        // y `estado`, porque no casa con la carpeta (fila 18).
+        assert!(
+            nuevo.contains("dependencias: [\"TASK-001\", \"TASK-002\"]\nlegado:\n  estado: planificada\n  ultimo_commit_revisado: abc1234\n  revision_codex: true\n  extra: [1, 2]\n---\n"),
+            "{nuevo}"
+        );
         let leida = crate::tarea::leer(&nuevo);
         assert!(
             matches!(leida, Ok(crate::tarea::Documento::Formato2(..))),
@@ -478,14 +439,72 @@ mod tests {
             (t.creado.as_str(), t.actualizado.as_str()),
             ("2026-11-01", "2026-11-05")
         );
-        assert_eq!(t.claves_desconocidas().len(), 1);
-        assert_eq!(t.claves_desconocidas()[0].0, "extra");
+        assert!(t.claves_desconocidas().is_empty());
         // Una archivada sin `## Descartada` da `motivo: null`, que la 2.0 no
         // lee: por eso el plan la bloquea (IMP-1 de rust-wasm, ronda 1).
         let sin = tarea(&v1, cuerpo, "descartada", None);
         assert!(crate::tarea::leer(&sin).is_err(), "{sin}");
     }
 
+    /// C2 de TASK-212a: una tarea de la 0.16 con las 22 claves fuera de su
+    /// valor por defecto (los de F1-9 que mide [`super::super::adopcion`]) y
+    /// una desconocida sale con `revision_codex`, `ultimo_commit_revisado` y
+    /// la desconocida bajo `legado:` con su texto crudo; se vuelve a leer sin
+    /// claves desconocidas y se reescribe byte a byte igual.
+    #[test]
+    fn tarea_016_sin_perder_nada() {
+        let extra = "zonas:\n  - 'a: b'   # nota\n\n  - {c: [1, 2]}\n# fin\n";
+        let texto = format!(
+            "---\nid: TASK-010\ntitulo: \"Diez\"\ntipo: fix\nsprint: 4\netiquetas: [a]\ncomplejidad: alta\nmodelo_sugerido: opus\nestado: terminada\nplan_aprobado: true\nrama: fix/otra\nasignado_a: ana\nagente_revisor: rust-wasm-reviewer\nskills_recomendados: [s1]\nregla_seleccion_skill: llm\nultimo_commit_revisado: \"abc1234\"   # revisado\nrevision_codex: true\ntokens_diseno: 10\ntokens_implementacion: 20\ntokens_revision: 30\ncreado: 2026-11-01\nactualizado: 2026-11-05\ndependencias: [TASK-001]\n{extra}---\n## Objetivo\n\nDiez.\n"
+        );
+        let partes = crate::tarea::yaml::partir(&texto).unwrap_or_else(|e| panic!("{e}"));
+        let mut uso = super::super::adopcion::Uso::default();
+        uso.sumar(&partes.yaml());
+        let fuera: Vec<&str> = crate::tarea::CLAVES_V1
+            .iter()
+            .copied()
+            .filter(|k| uso.distintas.get(k) == Some(&1))
+            .collect();
+        assert_eq!(fuera, crate::tarea::CLAVES_V1, "no estan las 22 fuera");
+        let Ok(crate::tarea::Documento::Formato1(v1, _)) = crate::tarea::leer(&texto) else {
+            panic!("{texto}");
+        };
+        let nuevo = tarea(&v1, partes.cuerpo, "terminada", None);
+        let leida = crate::tarea::leer(&nuevo);
+        let Ok(crate::tarea::Documento::Formato2(t, c)) = leida else {
+            panic!("{nuevo}: {leida:?}");
+        };
+        assert!(t.claves_desconocidas().is_empty(), "{nuevo}");
+        let legado: Vec<(&str, &str)> = t
+            .legado()
+            .iter()
+            .map(|(k, v)| (k.as_str(), v.as_str()))
+            .collect();
+        assert_eq!(
+            legado,
+            [
+                (
+                    "ultimo_commit_revisado",
+                    "ultimo_commit_revisado: \"abc1234\"   # revisado\n"
+                ),
+                ("revision_codex", "revision_codex: true\n"),
+                ("zonas", extra),
+            ]
+        );
+        assert_eq!(t.escribir(&c), nuevo);
+        // Lo lee igual un parser YAML estandar: el valor no ha cambiado.
+        let fm = nuevo.split("---\n").nth(1).unwrap_or_default();
+        let v: Value = serde_saphyr::from_str(fm).unwrap_or_default();
+        assert_eq!(
+            v["legado"],
+            serde_json::json!({
+                "ultimo_commit_revisado": "abc1234",
+                "revision_codex": true,
+                "zonas": ["a: b", {"c": [1, 2]}]
+            })
+        );
+    }
+
     const DECLARADA: &str = "verificacion:\n  shell: 'bash'\n  perfiles:\n    completa:\n      runner: {github: 'linux'}\n";
 
     /// C3 de TASK-064a: la config de la 2.0 sale de la declarada y de la
diff --git a/crates/tc2/src/migrar/legado.rs b/crates/tc2/src/migrar/legado.rs
new file mode 100644
index 00000000..ce86f119
--- /dev/null
+++ b/crates/tc2/src/migrar/legado.rs
@@ -0,0 +1,331 @@
+//! Catalogo unico de destinos de lo que deja la 0.16/0.2x (TASK-212a; ADR
+//! F1-12, adenda TASK-211): las filas 1-85 de su tabla de inventario y la
+//! regla por defecto (`legado motivo=no-inventariado`). Sin E/S: lo usan la
+//! conversion de la tarea ([`de_v1`]), la de la config ([`destino`]) y el
+//! plan; ninguno repite la lista.
+//!
+//! «Legado» es lo que la 2.0 no usa y se guarda legible: una clave del
+//! frontmatter, bajo el mapa `legado:` de la tarea; una clave de la config,
+//! en `legado/.taskcode/config.yml` de la rama de estado (TASK-212b), nunca
+//! en la config de formato 2.
+
+use crate::tarea::TareaV1;
+
+/// Tipo de destino de una fila (adenda TASK-211, «Tipos de destino»).
+#[derive(Debug, Clone, Copy, PartialEq, Eq)]
+pub enum Tipo {
+    /// La 2.0 tiene el mismo dato, en la misma clave o en otra.
+    Traducido,
+    /// La 2.0 no lo usa: se guarda legible y byte a byte.
+    Legado,
+    /// No lleva dato propio: la 2.0 pone el suyo.
+    Regenerado,
+    /// No es de TaskCode: ni la migracion ni la desinstalacion lo tocan.
+    DelProyecto,
+}
+
+impl Tipo {
+    /// El nombre de la columna «Tipo» del ADR.
+    pub fn nombre(self) -> &'static str {
+        match self {
+            Self::Traducido => "traducido",
+            Self::Legado => "legado",
+            Self::Regenerado => "regenerado",
+            Self::DelProyecto => "del-proyecto",
+        }
+    }
+}
+
+/// Una fila de la tabla de inventario.
+#[derive(Debug, Clone, Copy, PartialEq, Eq)]
+pub struct Fila {
+    /// Su numero en el ADR.
+    pub n: u8,
+    /// La columna «Ruta o clave»: ruta relativa a la raiz, `fm:<clave>` del
+    /// frontmatter de `tarea.md` o `cfg:<clave>` de la config plana.
+    pub patron: &'static str,
+    pub tipo: Tipo,
+    /// La ruta en la config de la 2.0 de una clave `cfg:` traducida; vacia
+    /// en las demas filas.
+    pub ruta: &'static [&'static str],
+}
+
+const fn f(n: u8, patron: &'static str, tipo: Tipo) -> Fila {
+    Fila {
+        n,
+        patron,
+        tipo,
+        ruta: &[],
+    }
+}
+
+/// Una clave `cfg:` traducida a `ruta` de la config de la 2.0.
+const fn cfg(n: u8, patron: &'static str, ruta: &'static [&'static str]) -> Fila {
+    Fila {
+        n,
+        patron,
+        tipo: Tipo::Traducido,
+        ruta,
+    }
+}
+
+use Tipo::{DelProyecto as P, Legado as L, Regenerado as R, Traducido as T};
+
+/// La tabla de inventario de la adenda TASK-211 de F1-12, fila a fila (el
+/// test `es_la_tabla_del_adr` la compara con el ADR).
+pub const FILAS: [Fila; 85] = [
+    f(1, "tareas/*/TASK-*/tarea.md", T),
+    f(2, "tarea.md#cuerpo", T),
+    f(3, "tareas/*/TASK-*/planificacion/**", T),
+    f(4, "tareas/*/TASK-*/revision/**", T),
+    f(
+        5,
+        "tareas/*/TASK-*/{evidencia,evidencias,medicion,poc,seguimiento}/**",
+        T,
+    ),
+    f(6, "tareas/*/TASK-*/evidencia-efecto.md", T),
+    f(7, "tareas/05-archivadas/TASK-*/**", T),
+    f(8, "tareas/*/.gitkeep", T),
+    f(9, "tareas/ROADMAP.md", T),
+    f(10, "git log -- tareas", T),
+    f(11, "fm:id", T),
+    f(12, "fm:titulo", T),
+    f(13, "fm:tipo", T),
+    f(14, "fm:sprint", T),
+    f(15, "fm:etiquetas", T),
+    f(16, "fm:complejidad", T),
+    f(17, "fm:modelo_sugerido", T),
+    f(18, "fm:estado", T),
+    f(19, "fm:plan_aprobado", T),
+    f(20, "fm:rama", T),
+    f(21, "fm:asignado_a", T),
+    f(22, "fm:agente_revisor", T),
+    f(23, "fm:skills_recomendados", T),
+    f(24, "fm:regla_seleccion_skill", T),
+    f(25, "fm:ultimo_commit_revisado", L),
+    f(26, "fm:revision_codex", L),
+    f(27, "fm:tokens_diseno", T),
+    f(28, "fm:tokens_implementacion", T),
+    f(29, "fm:tokens_revision", T),
+    f(30, "fm:creado", T),
+    f(31, "fm:actualizado", T),
+    f(32, "fm:dependencias", T),
+    f(33, "fm:<otra>", L),
+    f(34, ".taskcode/config.yml", L),
+    f(35, ".taskcode/config-2.yml", T),
+    f(36, ".taskcode/doctor-deploy.yml", L),
+    cfg(37, "cfg:comando_verificacion", &["verificacion", "comando"]),
+    cfg(
+        38,
+        "cfg:timeout_verificacion",
+        &["verificacion", "perfiles", "completa", "timeout"],
+    ),
+    cfg(39, "cfg:modo_flujo", &["modo_flujo"]),
+    cfg(40, "cfg:tope_rondas", &["tope_rondas"]),
+    f(41, "cfg:rama_base", L),
+    f(42, "cfg:agente_revisor_por_defecto", L),
+    f(43, "cfg:limite_wip", L),
+    f(44, "cfg:comando_sincronizacion", L),
+    f(45, "cfg:rutas_sincronizacion", L),
+    f(46, "cfg:timeout_sincronizacion", L),
+    f(47, "cfg:fases_sincronizacion", L),
+    f(48, "cfg:excluir_de_revision", L),
+    f(49, "cfg:contexto_revision", L),
+    f(50, "cfg:cierre_por_defecto", L),
+    f(51, "cfg:plataforma_remota", L),
+    f(52, "cfg:url_base_remoto", L),
+    f(53, "cfg:comando_verificacion_selectiva", L),
+    f(54, "cfg:timeout_verificacion_selectiva", L),
+    f(55, "cfg:comando_heldout", L),
+    f(56, "cfg:informe_cobertura", L),
+    f(57, "cfg:umbral_cobertura", L),
+    f(58, "cfg:rutas_documentacion", L),
+    f(59, "cfg:comando_verificacion_documentacion", L),
+    f(60, "cfg:rutas_verificacion_parcial", L),
+    f(61, "cfg:documento_estado", L),
+    f(62, "cfg:comando_verificacion_freno", L),
+    f(63, "cfg:presupuesto_freno_s", L),
+    f(64, "cfg:verificacion_por_lote", L),
+    f(65, "cfg:comando_verificacion_pesada", L),
+    f(66, "cfg:verificacion_pesada_en", L),
+    f(67, "cfg:umbral_crecimiento_suite", L),
+    f(68, "cfg:tareas_entre_podas", L),
+    f(69, "docs/BOARD.md", L),
+    f(70, "docs/INDEX.md", L),
+    f(71, "CHANGELOG.md", P),
+    f(72, ".git/taskcode/gitflow/gitflow-*.log", L),
+    f(73, ".git/taskcode/puertas.log", L),
+    f(74, ".git/taskcode/freno-ultimo-verde.json", L),
+    f(75, ".git/taskcode/progreso.json", L),
+    f(76, ".git/taskcode/progreso-contador", L),
+    f(77, ".git/taskcode/cadena.lock", R),
+    f(78, "logs/*", P),
+    f(79, ".claude/**", P),
+    f(80, "<plugin>/hooks/hooks.json", R),
+    f(81, "~/.claude/settings.json#statusLine", R),
+    f(82, "feature/task-*", P),
+    f(83, "docs/METRICAS.md", L),
+    f(84, "docs/registro-puertas.md", L),
+    f(85, "docs/doctor-deploy/**", L),
+];
+
+/// El indice en [`FILAS`] de la fila 33: cualquier otra clave de primer
+/// nivel del frontmatter.
+const OTRA_FM: usize = 32;
+
+/// Motivo del plan de lo que no casa con ninguna fila (regla por defecto):
+/// va al legado y el plan lo avisa.
+pub const NO_INVENTARIADO: &str = "no-inventariado";
+
+/// La fila de patron `patron`, tal cual.
+fn fila(patron: &str) -> Option<&'static Fila> {
+    FILAS.iter().find(|x| x.patron == patron)
+}
+
+/// La fila de la clave `clave` del frontmatter de una tarea de la 0.16: la
+/// suya o, si no la tiene, la 33.
+pub fn fila_tarea(clave: &str) -> &'static Fila {
+    fila(&format!("fm:{clave}")).unwrap_or(&FILAS[OTRA_FM])
+}
+
+/// La fila de la clave `clave` de la config plana de la 0.16; `None` si no
+/// tiene (regla por defecto).
+pub fn fila_config(clave: &str) -> Option<&'static Fila> {
+    fila(&format!("cfg:{clave}"))
+}
+
+/// Lo que pasa con una clave de la config plana de la 0.16.
+#[derive(Debug, Clone, Copy, PartialEq, Eq)]
+pub enum Destino {
+    /// Pasa a esta ruta de la 2.0.
+    Renombrar(&'static [&'static str]),
+    /// Es tambien de la 2.0 (`modo_flujo`, `tope_rondas`): pasa tal cual.
+    Conservar,
+    /// Va al legado; `inventariada` es falso con la regla por defecto (el
+    /// plan dice `motivo=no-inventariado`).
+    Legado { inventariada: bool },
+}
+
+/// El destino de la clave `clave` de la config plana de la 0.16: toda clave
+/// que no se traduce va al legado, nunca a la config de formato 2.
+pub fn destino(clave: &str) -> Destino {
+    match fila_config(clave) {
+        Some(x) if x.tipo == Tipo::Traducido && x.ruta == [clave] => Destino::Conservar,
+        Some(x) if x.tipo == Tipo::Traducido => Destino::Renombrar(x.ruta),
+        Some(_) => Destino::Legado { inventariada: true },
+        None => Destino::Legado {
+            inventariada: false,
+        },
+    }
+}
+
+/// Las entradas del frontmatter de `v1` que van al legado de su tarea de
+/// formato 2 en `estado` (el de su carpeta), con su texto crudo y en su
+/// orden: las de tipo legado (filas 25, 26 y 33) y `estado` si no casa con
+/// la carpeta (fila 18). El unico sitio que lo decide: lo usan la
+/// conversion y el recuento del plan.
+pub fn de_v1(v1: &TareaV1, estado: &str) -> Vec<(String, String)> {
+    v1.entradas
+        .iter()
+        .filter(|(k, _)| {
+            fila_tarea(k).tipo == Tipo::Legado || (k == "estado" && v1.estado != estado)
+        })
+        .cloned()
+        .collect()
+}
+
+#[cfg(test)]
+#[allow(clippy::panic)]
+mod tests {
+    use super::*;
+    use crate::config::CLAVES_016;
+    use crate::tarea::CLAVES_V1;
+
+    const ADR: &str = include_str!("../../../../docs/adr/F1-12-actualizacion-entre-versiones.md");
+
+    /// Las filas de la tabla de inventario del ADR: numero, patron (lo que va
+    /// entre las primeras comillas invertidas de la segunda columna) y tipo.
+    fn del_adr() -> Vec<(u8, String, String)> {
+        let tabla = ADR
+            .split_once("### Tabla de inventario")
+            .map(|x| x.1)
+            .unwrap_or_default();
+        tabla
+            .lines()
+            .take_while(|l| !l.starts_with("##"))
+            .filter_map(|l| {
+                let c: Vec<&str> = l.split('|').map(str::trim).collect();
+                let n = c.get(1)?.parse().ok()?;
+                let patron = c.get(2)?.split('`').nth(1)?.to_owned();
+                Some((n, patron, (*c.get(6)?).to_owned()))
+            })
+            .collect()
+    }
+
+    /// El catalogo es la tabla del ADR: mismas filas, en orden, con el mismo
+    /// patron y tipo; cambiar una sin la otra pone esto en rojo.
+    #[test]
+    fn es_la_tabla_del_adr() {
+        let adr = del_adr();
+        let catalogo: Vec<(u8, String, String)> = FILAS
+            .iter()
+            .map(|x| (x.n, x.patron.to_owned(), x.tipo.nombre().to_owned()))
+            .collect();
+        assert_eq!(catalogo, adr);
+        let numeros: Vec<u8> = FILAS.iter().map(|x| x.n).collect();
+        assert_eq!(numeros, (1..=85).collect::<Vec<u8>>());
+        // Solo las `cfg:` traducidas llevan ruta.
+        for x in FILAS {
+            let con_ruta = x.patron.starts_with("cfg:") && x.tipo == Tipo::Traducido;
+            assert_eq!(!x.ruta.is_empty(), con_ruta, "{}", x.n);
+        }
+    }
+
+    /// C1 de TASK-212a: toda clave de `CLAVES_V1` y de `CLAVES_016` tiene su
+    /// propia fila (no la 33 ni la regla por defecto), y ninguna clave de la
+    /// config de la 0.16 que no se traduce llega a la config de formato 2.
+    #[test]
+    fn recorre_claves_v1_y_claves_016_enteras() {
+        for k in CLAVES_V1 {
+            assert_eq!(fila_tarea(k).patron, format!("fm:{k}"), "{k}");
+        }
+        assert_eq!(fila_tarea("zonas").patron, "fm:<otra>");
+        assert_eq!(fila_tarea("zonas").tipo, Tipo::Legado);
+        let legado_fm: Vec<&str> = CLAVES_V1
+            .iter()
+            .copied()
+            .filter(|k| fila_tarea(k).tipo == Tipo::Legado)
+            .collect();
+        assert_eq!(legado_fm, ["ultimo_commit_revisado", "revision_codex"]);
+        for k in CLAVES_016 {
+            let x = fila_config(k);
+            assert!(x.is_some(), "{k} sin fila");
+            let Some(x) = x else { continue };
+            match destino(k) {
+                Destino::Renombrar(ruta) => {
+                    assert_eq!((x.tipo, ruta), (Tipo::Traducido, x.ruta), "{k}")
+                }
+                Destino::Legado { inventariada } => {
+                    assert!(inventariada && x.tipo == Tipo::Legado, "{k}")
+                }
+                // Una clave de la 0.16 que la 2.0 conserva con su nombre la
+                // rechazaria la 2.0 (`CLAVES_016` no son de la 2.0).
+                Destino::Conservar => panic!("{k} pasaria a la config de formato 2"),
+            }
+        }
+        assert_eq!(
+            destino("comando_verificacion"),
+            Destino::Renombrar(&["verificacion", "comando"])
+        );
+        assert_eq!(destino("modo_flujo"), Destino::Conservar);
+        assert_eq!(destino("tope_rondas"), Destino::Conservar);
+        assert_eq!(destino("rama_base"), Destino::Legado { inventariada: true });
+        // Regla por defecto: una clave sin fila va al legado y se avisa.
+        assert_eq!(
+            destino("clave_inventada"),
+            Destino::Legado {
+                inventariada: false
+            }
+        );
+    }
+}
diff --git a/crates/tc2/src/tarea/modelo.rs b/crates/tc2/src/tarea/modelo.rs
index 147f9562..290572a9 100644
--- a/crates/tc2/src/tarea/modelo.rs
+++ b/crates/tc2/src/tarea/modelo.rs
@@ -71,14 +71,20 @@ pub(crate) const CLAVES: [&str; 21] = [
 /// escriben con valor, despues de `dependencias` (adenda de TASK-029 a F1-9:
 /// una tarea de antes se lee y se reescribe byte a byte igual).
 /// `tokens_verificacion` y `tokens_operaciones_git` (F8-2) van aqui para no
-/// romper la ida y vuelta de tareas anteriores a esa tarea.
-pub(crate) const OPCIONALES: [&str; 4] = [
+/// romper la ida y vuelta de tareas anteriores a esa tarea; `legado`
+/// (TASK-212a), lo que la 2.0 no usa de la tarea de la 0.16.
+pub(crate) const OPCIONALES: [&str; 5] = [
     "lote",
     "base",
     "tokens_verificacion",
     "tokens_operaciones_git",
+    LEGADO,
 ];
 
+/// Clave del mapa con lo que la 2.0 no usa de una tarea de la 0.16 (ADR
+/// F1-12, adenda TASK-211): cada clave con su texto crudo.
+const LEGADO: &str = "legado";
+
 /// Prefijo de la rama de un lote (ADR F1-3, prefijo reservado; F1-16).
 pub const PREFIJO_LOTE: &str = "lote/";
 
@@ -434,6 +440,11 @@ pub struct Tarea {
     /// ahi y su PR va contra ahi. La escribe `tc2 lote`; sin ella, la base
     /// sale del prefijo de la rama ([`base_de`]). Opcional.
     pub base: Option<String>,
+    /// El mapa `legado:` (TASK-212a): lo que la 2.0 no usa de la tarea de
+    /// la 0.16, cada clave con su texto crudo de primer nivel, en su orden.
+    /// Privado: solo llega de una lectura, que lo ha validado, o de
+    /// [`Tarea::desde_v1`].
+    legado: Vec<(String, String)>,
     /// Claves desconocidas con su texto crudo, en su orden (F1-9 D4a: se
     /// conservan en la ida y vuelta; `doctor` avisa). Privadas: solo llegan
     /// de una lectura, que las ha validado y comprobado sin duplicadas.
@@ -480,6 +491,8 @@ struct CrudoV2 {
     dependencias: Option<Vec<String>>,
     lote: Option<String>,
     base: Option<String>,
+    /// Para ver sus claves: los valores van crudos ([`yaml::desanidar`]).
+    legado: Option<serde_json::Value>,
 }
 
 /// Valor obligatorio (presente y no `null`).
@@ -622,6 +635,33 @@ fn faltan(partes: &Partes<'_>, claves: &[&str]) -> Result<(), ErrorTarea> {
     }
 }
 
+/// El mapa `legado:` de `partes`, con `decodificado` lo que vio el parser
+/// YAML: el separador ([`yaml::desanidar`]) y el parser tienen que ver las
+/// mismas claves.
+fn legado(
+    partes: &Partes<'_>,
+    decodificado: Option<serde_json::Value>,
+) -> Result<Vec<(String, String)>, ErrorTarea> {
+    let Some(e) = partes.entradas.iter().find(|e| e.clave == LEGADO) else {
+        return Ok(Vec::new());
+    };
+    let entradas = yaml::desanidar(LEGADO, &e.crudo)?;
+    let mut vistas: Vec<&String> = entradas.iter().map(|(k, _)| k).collect();
+    vistas.sort();
+    let parser = match &decodificado {
+        Some(serde_json::Value::Object(m)) => {
+            let mut k: Vec<&String> = m.keys().collect();
+            k.sort();
+            Some(k)
+        }
+        _ => None,
+    };
+    if parser != Some(vistas) {
+        return Err(ErrorTarea::en(LEGADO, yaml::FORMA_ANIDADA));
+    }
+    Ok(entradas)
+}
+
 /// Entradas de `partes` cuya clave no esta en `claves`.
 fn desconocidas(partes: &Partes<'_>, claves: &[&str]) -> Vec<(String, String)> {
     partes
@@ -671,6 +711,7 @@ impl Tarea {
             dependencias: Vec::new(),
             lote: None,
             base: None,
+            legado: Vec::new(),
             desconocidas: Vec::new(),
         }
     }
@@ -678,11 +719,17 @@ impl Tarea {
     /// La tarea de la 0.16 `v1` en formato 2 (ADR F1-12 decision 2, F9-2):
     /// `modelo_sugerido`, `skills_recomendados` y `regla_seleccion_skill` van
     /// a `roles.implementacion` y `agente_revisor` a `roles.revision.agente`;
-    /// `revision_codex` y `ultimo_commit_revisado` se retiran; `carril` y
-    /// `estimacion` quedan a `null`; las claves desconocidas se conservan
-    /// (F1-9 D4a). `estado` es el de la carpeta y `motivo`, el de
-    /// `## Descartada` de una archivada.
-    pub fn desde_v1(v1: &TareaV1, estado: &str, motivo: Option<String>) -> Self {
+    /// `carril` y `estimacion` quedan a `null`. `legado` son las entradas de
+    /// `v1` que la 2.0 no usa, crudas: las decide el catalogo de la
+    /// migracion (`migrar::legado::de_v1`, adenda TASK-211 de F1-12), y no
+    /// queda ninguna clave desconocida. `estado` es el de la carpeta y
+    /// `motivo`, el de `## Descartada` de una archivada.
+    pub fn desde_v1(
+        v1: &TareaV1,
+        estado: &str,
+        motivo: Option<String>,
+        legado: Vec<(String, String)>,
+    ) -> Self {
         Self {
             id: v1.id.clone(),
             titulo: v1.titulo.clone(),
@@ -720,7 +767,8 @@ impl Tarea {
             dependencias: v1.dependencias.clone(),
             lote: None,
             base: None,
-            desconocidas: v1.desconocidas.clone(),
+            legado,
+            desconocidas: Vec::new(),
         }
     }
 
@@ -734,6 +782,12 @@ impl Tarea {
         &self.desconocidas
     }
 
+    /// El mapa `legado:`: cada clave con su texto crudo de primer nivel
+    /// (`clave: valor\n`, sin la sangria del mapa).
+    pub fn legado(&self) -> &[(String, String)] {
+        &self.legado
+    }
+
     /// Entrada `estimacion:` cruda tal como se leyo; `None` si es `null`.
     pub fn estimacion(&self) -> Option<&str> {
         self.estimacion.as_deref()
@@ -827,6 +881,7 @@ impl Tarea {
                 .collect::<Result<_, _>>()?,
             lote: lote(c.lote)?,
             base: base(c.base)?,
+            legado: legado(partes, c.legado)?,
             desconocidas: desconocidas(partes, &[&CLAVES[..], &OPCIONALES[..]].concat()),
         })
     }
@@ -933,6 +988,9 @@ impl Tarea {
         if let Some(b) = &self.base {
             linea(&mut s, "base", &yaml::cadena(b));
         }
+        if !self.legado.is_empty() {
+            s.push_str(&yaml::anidar(LEGADO, &self.legado));
+        }
         for (_, crudo) in &self.desconocidas {
             s.push_str(crudo);
         }
@@ -969,8 +1027,19 @@ pub struct TareaV1 {
     pub creado: String,
     pub actualizado: String,
     pub dependencias: Vec<String>,
-    /// Claves desconocidas con su texto crudo, en su orden.
-    pub desconocidas: Vec<(String, String)>,
+    /// Todas las entradas del frontmatter con su texto crudo, en su orden:
+    /// de aqui sale el legado de la tarea de formato 2 (TASK-212a).
+    pub entradas: Vec<(String, String)>,
+}
+
+impl TareaV1 {
+    /// Las entradas cuya clave no es de la 0.16 ([`CLAVES_V1`]).
+    pub fn desconocidas(&self) -> Vec<&(String, String)> {
+        self.entradas
+            .iter()
+            .filter(|(k, _)| !CLAVES_V1.contains(&k.as_str()))
+            .collect()
+    }
 }
 
 #[derive(Deserialize)]
@@ -1138,12 +1207,14 @@ impl TareaV1 {
             creado: texto("creado", exigir("creado", c.creado)?)?,
             actualizado: texto("actualizado", exigir("actualizado", c.actualizado)?)?,
             dependencias: textos("dependencias", exigir("dependencias", c.dependencias)?)?,
-            desconocidas: desconocidas(partes, &CLAVES_V1),
+            // Sin clave conocida que excluir: todas.
+            entradas: desconocidas(partes, &[]),
         })
     }
 }
 
 #[cfg(test)]
+#[allow(clippy::panic)]
 mod tests {
     use super::{ABIERTOS, CERRADOS, ESTADOS, ESTADOS_V1, id_de_carpeta, id_primero, id_unico};
 
@@ -1207,6 +1278,59 @@ mod tests {
         }
     }
 
+    /// TASK-212a: el mapa `legado:` lo reconoce el lector de formato 2 (no
+    /// es una clave desconocida), guarda cada valor crudo y se reescribe
+    /// byte a byte igual; otra forma que la que escribe se rechaza.
+    #[test]
+    fn legado_se_lee_y_se_reescribe_igual() {
+        use super::Tarea;
+        use crate::tarea::{Cuerpo, Documento, leer};
+        let base = Tarea::nueva("TASK-001", "Uno", "2026-12-17").escribir(&Cuerpo::plantilla());
+        let bloque = "legado:\n  x: [1]   # c\n  # nota\n\n  y: |\n    t\n";
+        let con = base.replacen(
+            "dependencias: []\n",
+            &format!("dependencias: []\n{bloque}"),
+            1,
+        );
+        assert_ne!(con, base);
+        let leida = leer(&con);
+        let Ok(Documento::Formato2(t, c)) = leida else {
+            panic!("{con}: {leida:?}");
+        };
+        assert!(t.claves_desconocidas().is_empty(), "{con}");
+        let claves: Vec<(&str, &str)> = t
+            .legado()
+            .iter()
+            .map(|(k, v)| (k.as_str(), v.as_str()))
+            .collect();
+        assert_eq!(
+            claves,
+            [("x", "x: [1]   # c\n# nota\n\n"), ("y", "y: |\n  t\n")]
+        );
+        assert_eq!(t.escribir(&c), con);
+        for malo in [
+            "legado: {x: 1}\n",
+            "legado:\n",
+            "legado: null\n",
+            "legado:\n   x: 1\n",
+            "legado:\n  \"x\": 1\n",
+            "legado:\n  - x\n",
+            "legado:\n x: 1\n",
+        ] {
+            let texto = base.replacen(
+                "dependencias: []\n",
+                &format!("dependencias: []\n{malo}"),
+                1,
+            );
+            let e = leer(&texto).err();
+            assert_eq!(
+                e.as_ref().and_then(|e| e.clave.as_deref()),
+                Some("legado"),
+                "{malo:?}: {e:?}"
+            );
+        }
+    }
+
     /// F4-7 (D2a de TASK-086): la base de una tarea es su `base:` (solo
     /// `lote/<nombre>`) y, sin ella, la del prefijo; `base:` se escribe tras
     /// `dependencias` solo con valor y se vuelve a leer igual.
diff --git a/crates/tc2/src/tarea/yaml.rs b/crates/tc2/src/tarea/yaml.rs
index c2b4de1a..15b4b08b 100644
--- a/crates/tc2/src/tarea/yaml.rs
+++ b/crates/tc2/src/tarea/yaml.rs
@@ -148,6 +148,62 @@ pub(crate) fn partir(texto: &str) -> Result<Partes<'_>, ErrorTarea> {
     })
 }
 
+/// Sangria de una entrada de un mapa anidado en bloque ([`anidar`]).
+const SANGRIA: &str = "  ";
+
+/// El error de un mapa anidado que no tiene la forma de [`anidar`].
+pub(crate) const FORMA_ANIDADA: &str =
+    "se espera un mapa en bloque con cada clave sangrada dos espacios";
+
+/// Las entradas `entradas` (clave y texto crudo de primer nivel, como las
+/// da [`partir`]) como el mapa en bloque `clave:`: cada linea no vacia
+/// sangrada [`SANGRIA`]. [`desanidar`] lo deshace byte a byte.
+pub(crate) fn anidar(clave: &str, entradas: &[(String, String)]) -> String {
+    let mut s = format!("{clave}:\n");
+    for (_, crudo) in entradas {
+        for l in crudo.split_inclusive('\n') {
+            if l != "\n" {
+                s.push_str(SANGRIA);
+            }
+            s.push_str(l);
+        }
+    }
+    s
+}
+
+/// Las entradas del mapa en bloque `crudo` de la clave `clave`, como las
+/// escribe [`anidar`]: `clave:` sola en su linea y cada linea no vacia con
+/// [`SANGRIA`] delante; una linea que tras ella empieza por blanco o `#`
+/// sigue a la entrada anterior. Otra forma es un error: lo que se reescribe
+/// tiene que salir byte a byte igual.
+pub(crate) fn desanidar(clave: &str, crudo: &str) -> Result<Vec<(String, String)>, ErrorTarea> {
+    let forma = || ErrorTarea::en(clave, FORMA_ANIDADA);
+    let mut lineas = crudo.split_inclusive('\n');
+    if lineas.next().map(|l| l.trim_end()) != Some(&format!("{clave}:")) {
+        return Err(forma());
+    }
+    let mut entradas: Vec<(String, String)> = Vec::new();
+    for l in lineas {
+        let resto = if l == "\n" {
+            l
+        } else {
+            l.strip_prefix(SANGRIA).ok_or_else(forma)?
+        };
+        if resto == "\n" || resto.starts_with([' ', '\t', '#']) {
+            entradas.last_mut().ok_or_else(forma)?.1.push_str(resto);
+            continue;
+        }
+        match resto.split_once(':') {
+            Some((k, _)) if clave_admitida(k) => entradas.push((k.to_owned(), resto.to_owned())),
+            _ => return Err(forma()),
+        }
+    }
+    if entradas.is_empty() {
+        return Err(forma());
+    }
+    Ok(entradas)
+}
+
 /// Valida el YAML entero y decodifica las claves conocidas en `T` (las
 /// desconocidas se validan como YAML y se ignoran: las conserva [`partir`]).
 pub(crate) fn decodificar<T: DeserializeOwned>(yaml: &str) -> Result<T, ErrorTarea> {
````

## Excluido del diff (10 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-212a/tarea.md                                                                        | 52 ----------------------------------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-212a/planificacion/brainstorm/peticion-brainstorm-arquitectura-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-212a/planificacion/brainstorm/peticion-brainstorm-riesgos-1.md      |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-212a/planificacion/brainstorm/peticion-brainstorm-testing-1.md      |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-212a/planificacion/brainstorm/peticion-unificador-1.md              |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-212a/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md   |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-212a/planificacion/brainstorm/salida-brainstorm-riesgos-1.md        |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-212a/planificacion/brainstorm/salida-brainstorm-testing-1.md        |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-212a/planificacion/plan-final.md                                    |  0
 tareas/02-en-curso/TASK-212a/tarea.md                                                                         | 72 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 10 files changed, 72 insertions(+), 52 deletions(-)
````

## Tests del diff (2 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/actualizar_proyecto.rs" ":(literal)crates/tc2/tests/tarea.rs"
````

````
crates/tc2/tests/actualizar_proyecto.rs | 18 +++++++++---------
 crates/tc2/tests/tarea.rs               |  4 ++--
 2 files changed, 11 insertions(+), 11 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `Tipo` (crates/tc2/src/migrar/legado.rs:16) ~ `Tipo` (crates/tc2/src/inventario.rs:56)
- `nombre` (crates/tc2/src/migrar/legado.rs:29) ~ `nombre` (crates/tc2/src/alta.rs:402), `nombre` (crates/tc2/src/auto/fase.rs:27), `nombre` (crates/tc2/src/carril.rs:39) y 60 mas
- `Fila` (crates/tc2/src/migrar/legado.rs:41) ~ `fila` (crates/tc2/src/auto/fase.rs:255), `fila` (crates/tc2/src/ciclo/operacion.rs:689), `Fila` (crates/tc2/src/doctor/capacidades.rs:49) y 11 mas
- `fila` (crates/tc2/src/migrar/legado.rs:181) ~ `fila` (crates/tc2/src/auto/fase.rs:255), `fila` (crates/tc2/src/ciclo/operacion.rs:689), `Fila` (crates/tc2/src/doctor/capacidades.rs:49) y 11 mas
- `Destino` (crates/tc2/src/migrar/legado.rs:199) ~ `destino` (crates/tc2/src/ciclo/liberar.rs:292), `Destino` (crates/tc2/src/estado/pendientes.rs:35), `Destino` (crates/tc2/src/migrar/formato2.rs:28) y 4 mas
- `destino` (crates/tc2/src/migrar/legado.rs:211) ~ `destino` (crates/tc2/src/ciclo/liberar.rs:292), `Destino` (crates/tc2/src/estado/pendientes.rs:35), `Destino` (crates/tc2/src/migrar/formato2.rs:28) y 4 mas

### Posible duplicacion dentro de la tarea

Definiciones nuevas parecidas entre si: la misma tarea puede estar escribiendo dos veces lo mismo.

- `Fila` (crates/tc2/src/migrar/legado.rs:41) ~ `fila` (crates/tc2/src/migrar/legado.rs:181)
- `Destino` (crates/tc2/src/migrar/legado.rs:199) ~ `destino` (crates/tc2/src/migrar/legado.rs:211)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `nombre` (crates/tc2/src/migrar/legado.rs:29) ~ `nombre` (crates/tc2/src/auto/fase.rs:27): 100 %
- `nombre` (crates/tc2/src/migrar/legado.rs:29) ~ `nombre` (crates/tc2/src/carril.rs:39): 100 %
- `nombre` (crates/tc2/src/migrar/legado.rs:29) ~ `nombre` (crates/tc2/src/config/mod.rs:391): 100 %
- `nombre` (crates/tc2/src/migrar/legado.rs:29) ~ `texto` (crates/tc2/src/desinstalar/mod.rs:115): 100 %
- `nombre` (crates/tc2/src/migrar/legado.rs:29) ~ `texto` (crates/tc2/src/doctor/capacidades.rs:144): 100 %
- `nombre` (crates/tc2/src/migrar/legado.rs:29) ~ `motivo` (crates/tc2/src/estimacion/real.rs:112): 100 %
- `nombre` (crates/tc2/src/migrar/legado.rs:29) ~ `motivo` (crates/tc2/src/git/remoto.rs:64): 100 %
- `nombre` (crates/tc2/src/migrar/legado.rs:29) ~ `texto` (crates/tc2/src/hallazgos/mod.rs:215): 100 %
- `nombre` (crates/tc2/src/migrar/legado.rs:29) ~ `texto` (crates/tc2/src/hallazgos/mod.rs:273): 100 %
- `nombre` (crates/tc2/src/migrar/legado.rs:29) ~ `texto` (crates/tc2/src/hallazgos/mod.rs:1408): 100 %
- ... y 7 mas

