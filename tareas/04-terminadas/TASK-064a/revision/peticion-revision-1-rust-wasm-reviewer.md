# Peticion de revision — TASK-064a (ronda 1)

- Tarea: TASK-064a — conversion a formato 2 y plan con hash de contenido (parte a de TASK-064)
- Rama revisada: feature/task-064-f9-2-taskctl-actualizar
- Rama base: develop
- Commit revisado (HEAD): afbe8be2c8c25b6382539569efe28fb5e2f39e43
- Fecha: 2026-12-10
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-064a (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-064a/tarea.md
- tareas/03-en-revision/TASK-064a/planificacion/
- crates/tc2/src/i18n/catalogo/actualizar.rs
- crates/tc2/src/migrar.rs
- crates/tc2/src/migrar/formato2.rs
- crates/tc2/src/tarea/modelo.rs
- crates/tc2/tests/actualizar_proyecto.rs

## Commits a revisar (git log develop..HEAD)

````
afbe8be2 fix(TASK-064a): tests de formato2 sin unwrap ni panic (clippy de la lib)
007b58c0 chore(TASK-064a): autorrevision
871c04e8 test(TASK-064a): el hash es del contenido convertido de la tarea y de la config
c2589b46 feat(TASK-064a): conversion pura a formato 2 y hash de contenido en el plan
c7e59f84 chore(TASK-064a): tarea en curso
````

## Diff de tu dominio (5 fichero(s) de 7; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/i18n/catalogo/actualizar.rs b/crates/tc2/src/i18n/catalogo/actualizar.rs
index cdb40536..3dd7f717 100644
--- a/crates/tc2/src/i18n/catalogo/actualizar.rs
+++ b/crates/tc2/src/i18n/catalogo/actualizar.rs
@@ -39,14 +39,14 @@ crate::i18n::textos! {
         en: "this tc2 speaks protocol {protocolo} and {rango} is required; it was installed by {gestor}: motivo=protocolo-incompatible arreglo=\"update tc2 with {gestor}\"",
     }
     USO_ACTUALIZAR {
-        es: "uso: actualizar --simular [--inventario <fichero>] [--json] (plan de migracion del proyecto de la 0.16 a la 2.0, sin tocar nada; todavia no se puede aplicar) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]",
-        en: "usage: actualizar --simular [--inventario <file>] [--json] (migration plan of the project from 0.16 to 2.0, without touching anything; it cannot be applied yet) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]",
+        es: "uso: actualizar --simular [--inventario <fichero>] [--config <fichero>] [--json] (plan de migracion del proyecto de la 0.16 a la 2.0, sin tocar nada; --config da los valores de la config de la 2.0 que la 0.16 no tiene; todavia no se puede aplicar) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]",
+        en: "usage: actualizar --simular [--inventario <file>] [--config <file>] [--json] (migration plan of the project from 0.16 to 2.0, without touching anything; --config gives the 2.0 config values that 0.16 lacks; it cannot be applied yet) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]",
     }
     INVENTARIO_INVALIDO {
         es: "el inventario de lo hecho a mano no vale: {error}",
         en: "the inventory of hand-made practices is not valid: {error}",
     }
-    INVENTARIO_ILEGIBLE {
+    FICHERO_ILEGIBLE {
         es: "no se puede leer {ruta}: {error}",
         en: "cannot read {ruta}: {error}",
     }
@@ -74,6 +74,22 @@ crate::i18n::textos! {
         es: "{fichero}: no esta en el commit",
         en: "{fichero}: it is not in the commit",
     }
+    CONFIG_INVALIDA {
+        es: "la config declarada no vale: {error}",
+        en: "the declared config is not valid: {error}",
+    }
+    CONFIG_YAML {
+        es: "no es un mapa YAML con las claves de la config de la 2.0: {error}",
+        en: "it is not a YAML map with the keys of the 2.0 config: {error}",
+    }
+    CONFIG_NO_MAPA {
+        es: "tiene que ser un mapa YAML con las claves de la config de la 2.0 (verificacion, derivados...)",
+        en: "it has to be a YAML map with the keys of the 2.0 config (verificacion, derivados...)",
+    }
+    CONFIG_CLAVE {
+        es: "con la traduccion de la 0.16, {clave}: {error}",
+        en: "with the 0.16 translation, {clave}: {error}",
+    }
     INVENTARIO_NO_CONTIENE {
         es: "{fichero}:{desde}-{hasta} no contiene \"{texto}\"",
         en: "{fichero}:{desde}-{hasta} does not contain \"{texto}\"",
diff --git a/crates/tc2/src/migrar.rs b/crates/tc2/src/migrar.rs
index ab33ec83..12cd1f2f 100644
--- a/crates/tc2/src/migrar.rs
+++ b/crates/tc2/src/migrar.rs
@@ -15,12 +15,17 @@
 //! en diseno, en curso o en revision; arbol sucio) y el estado real. Con
 //! `formato: 2` el plan sale vacio. Los bloques de adopcion (uso de campos,
 //! hecho a mano con `--inventario` y lo que nombra TaskCode sin clasificar)
-//! estan en [`adopcion`] (TASK-063b).
+//! estan en [`adopcion`] (TASK-063b). La conversion a formato 2 esta en
+//! [`formato2`] (TASK-064a): cada tarea lleva el `hash` del `tarea.md` que
+//! se escribira y `formato`, el de la config de la 2.0 que sale de la de la
+//! 0.16 y de la que declara el proyecto con `--config` (`a-declarar` sin
+//! ella).
 //!
 //! La orden la despacha `actualizar` sin `--cli` (`--cli` es la
 //! autoactualizacion de F2-12, [`crate::actualizar_cli`]).
 
 pub mod adopcion;
+pub mod formato2;
 
 use std::collections::{BTreeMap, BTreeSet};
 use std::path::{Path, PathBuf};
@@ -53,13 +58,6 @@ const A_MEDIAS: [&str; 3] = ["en-diseno", "en-curso", "en-revision"];
 /// Claves del frontmatter de la 0.16 que la 2.0 retira (F1-9).
 const RETIRADAS: [&str; 2] = ["revision_codex", "ultimo_commit_revisado"];
 
-/// Claves de la config de la 0.16 que cambian de nombre (ADR F1-12
-/// decision 2); las demas pasan tal cual.
-const CONFIG_RENOMBRADAS: [(&str, &str); 2] = [
-    ("comando_verificacion", "verificacion.comando"),
-    ("timeout_verificacion", "perfiles.completa.timeout"),
-];
-
 /// Ruta de la config.
 const CONFIG: &str = crate::config::RUTA;
 
@@ -200,18 +198,13 @@ fn movimientos(vista: &Vista<'_>, plan: &mut Plan) -> Result<Vec<Accion>, Inform
         // destino; el plan lo dice (F9-2 no podra aplicarlo asi).
         let repetido = !vistos.insert(id.clone());
         let doc = texto.as_deref().map(crate::tarea::leer);
-        let retiradas = match &doc {
-            Some(Ok(Documento::Formato1(..))) => {
-                let fm = texto
-                    .as_deref()
-                    .and_then(|t| crate::tarea::yaml::partir(t).ok());
-                if let Some(p) = &fm {
-                    plan.uso.sumar(&p.yaml());
-                }
-                RETIRADAS
-                    .iter()
-                    .filter(|k| fm.as_ref().is_some_and(|p| p.tiene(k)))
-                    .count()
+        let partes = texto
+            .as_deref()
+            .and_then(|t| crate::tarea::yaml::partir(t).ok());
+        let retiradas = match (&doc, &partes) {
+            (Some(Ok(Documento::Formato1(..))), Some(p)) => {
+                plan.uso.sumar(&p.yaml());
+                RETIRADAS.iter().filter(|k| p.tiene(k)).count()
             }
             _ => 0,
         };
@@ -228,14 +221,19 @@ fn movimientos(vista: &Vista<'_>, plan: &mut Plan) -> Result<Vec<Accion>, Inform
             .con("estado", estado)
             .con("claves-retiradas", retiradas.to_string());
         let mut avisos = Vec::new();
-        match &doc {
+        let m = match &doc {
             Some(Ok(d)) if estado == "descartada" => {
-                a = a.con("motivo", motivo(d).unwrap_or_else(|| "a-pedir".to_owned()));
+                let m = motivo(d);
+                a = a.con("motivo", m.clone().unwrap_or_else(|| "a-pedir".to_owned()));
+                m
             }
-            Some(Ok(_)) => {}
+            Some(Ok(_)) => None,
             // Una tarea que no se lee se mueve igual; el plan lo dice.
-            _ => avisos.push("ilegible"),
-        }
+            _ => {
+                avisos.push("ilegible");
+                None
+            }
+        };
         if repetido {
             avisos.push("id-repetido");
         }
@@ -244,6 +242,12 @@ fn movimientos(vista: &Vista<'_>, plan: &mut Plan) -> Result<Vec<Accion>, Inform
         if !avisos.is_empty() {
             a = a.con("aviso", avisos.join(","));
         }
+        // El hash del `tarea.md` que se escribira, al final (TASK-064a): el
+        // plan describe el contenido, no solo el movimiento.
+        if let (Some(Ok(Documento::Formato1(v1, _))), Some(p)) = (&doc, &partes) {
+            let nuevo = formato2::tarea(v1, p.cuerpo, estado, m);
+            a = a.con("hash", distribucion::sha256::hex(nuevo.as_bytes()));
+        }
         acciones.push(a);
         if A_MEDIAS.contains(&estado) {
             plan.precondiciones += 1;
@@ -257,30 +261,31 @@ fn movimientos(vista: &Vista<'_>, plan: &mut Plan) -> Result<Vec<Accion>, Inform
     Ok(acciones)
 }
 
-/// Las claves de primer nivel de la config plana de la 0.16, en orden.
-fn claves_016(texto: &str) -> Vec<String> {
-    texto
-        .lines()
-        .filter(|l| !l.starts_with([' ', '\t', '#', '-']))
-        .filter_map(|l| l.split_once(':').map(|(k, _)| k.trim().to_owned()))
-        // `formato` lo fija la accion `anadir` (MEN-2 de la ronda 1).
-        .filter(|k| !k.is_empty() && k != "formato")
-        .collect()
-}
-
-/// La config antes y despues: una accion por clave y la de `formato: 2`.
-fn config(texto: Option<&str>) -> Vec<Accion> {
-    let mut v: Vec<Accion> = claves_016(texto.unwrap_or_default())
+/// La config antes y despues: una accion por clave de la 0.16 (renombrar,
+/// retirar o conservar, [`formato2::destino`]) y la de `formato: 2`, con el
+/// hash de la config que se escribira (`convertida`) o `a-declarar` si el
+/// proyecto no ha dado la suya (`--config`, TASK-064a).
+fn config(texto: Option<&str>, convertida: Option<&str>) -> Vec<Accion> {
+    let mut v: Vec<Accion> = formato2::plana_016(texto.unwrap_or_default())
         .into_iter()
-        .map(|k| {
+        .map(|(k, _)| {
             let ruta = format!("{CONFIG}#{k}");
-            match CONFIG_RENOMBRADAS.iter().find(|(de, _)| *de == k) {
-                Some((_, a)) => Accion::nueva(ruta, "config", "renombrar").con("a", *a),
-                None => Accion::nueva(ruta, "config", "conservar"),
+            match formato2::destino(&k) {
+                formato2::Destino::Renombrar(a) => {
+                    Accion::nueva(ruta, "config", "renombrar").con("a", a.join("."))
+                }
+                formato2::Destino::Retirar => Accion::nueva(ruta, "config", "retirar"),
+                formato2::Destino::Conservar => Accion::nueva(ruta, "config", "conservar"),
             }
         })
         .collect();
-    v.push(Accion::nueva(format!("{CONFIG}#formato"), "config", "anadir").con("valor", "2"));
+    let ruta = format!("{CONFIG}#formato");
+    v.push(match convertida {
+        Some(c) => Accion::nueva(ruta, "config", "anadir")
+            .con("valor", "2")
+            .con("hash", distribucion::sha256::hex(c.as_bytes())),
+        None => Accion::nueva(ruta, "config", "a-declarar").con("valor", "2"),
+    });
     v
 }
 
@@ -318,6 +323,13 @@ fn arbol_sucio(g: &Git, dir: &Path) -> Result<usize, Informe> {
     Ok(s.lines().filter(|l| !l.trim().is_empty()).count())
 }
 
+/// La config declarada que no vale: `error motivo=config`.
+fn config_invalida(error: crate::i18n::Mensaje) -> Informe {
+    Informe::nuevo(NOMBRE, Resultado::Error)
+        .con("motivo", "config")
+        .diagnostico(crate::i18n::Mensaje::nuevo(&txt::CONFIG_INVALIDA).con_mensaje("error", error))
+}
+
 /// Un inventario que no vale: `error motivo=inventario`.
 fn inventario_invalido(error: crate::i18n::Mensaje) -> Informe {
     Informe::nuevo(NOMBRE, Resultado::Error)
@@ -369,6 +381,7 @@ pub fn planificar(
     g: &Git,
     dir: &Path,
     inventario: Option<&[adopcion::Practica]>,
+    declarada: Option<&str>,
 ) -> Result<Plan, Informe> {
     let principal = git::localizar_principal(g, dir).map_err(|i| i.renombrado(NOMBRE))?;
     let Some(c) = git::commit_de(g, &principal, NOMBRE, "HEAD")? else {
@@ -402,8 +415,12 @@ pub fn planificar(
         }
         _ => {}
     }
+    let convertida = declarada
+        .map(|d| formato2::config(texto_config.as_deref().unwrap_or_default(), d))
+        .transpose()
+        .map_err(config_invalida)?;
     let mut acciones = movimientos(&vista, &mut plan)?;
-    acciones.extend(config(texto_config.as_deref()));
+    acciones.extend(config(texto_config.as_deref(), convertida.as_deref()));
     let sucio = arbol_sucio(g, &principal)?;
     if sucio > 0 {
         plan.precondiciones += 1;
@@ -419,14 +436,18 @@ pub fn planificar(
     Ok(plan)
 }
 
-/// Lee `--simular [--inventario <ruta>]` (sin `--json`): actualizar de
-/// verdad es de F9-2. Devuelve la ruta del inventario.
-fn leer_opciones(args: &[String]) -> Result<Option<PathBuf>, Informe> {
-    let simular = |a: &String| a == "--simular";
-    match args {
-        [a] if simular(a) => Ok(None),
-        [a, b, r] | [b, r, a] if simular(a) && b == "--inventario" => Ok(Some(PathBuf::from(r))),
-        _ => Err(Informe::nuevo(NOMBRE, Resultado::Uso)
+/// Las rutas de `--inventario` y `--config`.
+#[derive(Default)]
+struct Opciones {
+    inventario: Option<PathBuf>,
+    config: Option<PathBuf>,
+}
+
+/// Lee `--simular [--inventario <ruta>] [--config <ruta>]`, en cualquier
+/// orden y cada una una vez (sin `--json`): actualizar de verdad es de F9-2.
+fn leer_opciones(args: &[String]) -> Result<Opciones, Informe> {
+    let uso = || {
+        Informe::nuevo(NOMBRE, Resultado::Uso)
             .con(
                 "motivo",
                 if args.is_empty() {
@@ -435,27 +456,54 @@ fn leer_opciones(args: &[String]) -> Result<Option<PathBuf>, Informe> {
                     "argumentos"
                 },
             )
-            .diagnostico(&txt::USO_ACTUALIZAR)),
+            .diagnostico(&txt::USO_ACTUALIZAR)
+    };
+    let mut o = Opciones::default();
+    let mut simular = false;
+    let mut resto = args.iter();
+    while let Some(a) = resto.next() {
+        let hueco = match a.as_str() {
+            "--simular" if !simular => {
+                simular = true;
+                continue;
+            }
+            "--inventario" => &mut o.inventario,
+            "--config" => &mut o.config,
+            _ => return Err(uso()),
+        };
+        match (hueco.is_none(), resto.next()) {
+            (true, Some(r)) => *hueco = Some(PathBuf::from(r)),
+            _ => return Err(uso()),
+        }
     }
+    if simular { Ok(o) } else { Err(uso()) }
+}
+
+/// El texto del fichero `r` (relativo a `dir`) o el error con `ilegible`.
+fn leer_fichero(dir: &Path, r: &Path) -> Result<String, crate::i18n::Mensaje> {
+    std::fs::read_to_string(dir.join(r)).map_err(|e| {
+        crate::i18n::Mensaje::nuevo(&txt::FICHERO_ILEGIBLE)
+            .con("ruta", r.display().to_string())
+            .con("error", e.to_string())
+    })
 }
 
 /// La orden `actualizar --simular` en `dir`.
 pub fn orden(args: &[String], g: &Git, dir: &Path, json: bool, idioma: Idioma) -> Salida {
-    let plan = match leer_opciones(args).and_then(|ruta| {
-        let inventario = match ruta {
+    let plan = match leer_opciones(args).and_then(|o| {
+        let inventario = match &o.inventario {
             Some(r) => Some(
-                std::fs::read_to_string(dir.join(&r))
-                    .map_err(|e| {
-                        crate::i18n::Mensaje::nuevo(&txt::INVENTARIO_ILEGIBLE)
-                            .con("ruta", r.display().to_string())
-                            .con("error", e.to_string())
-                    })
+                leer_fichero(dir, r)
                     .and_then(|t| adopcion::leer_inventario(&t))
                     .map_err(inventario_invalido)?,
             ),
             None => None,
         };
-        planificar(g, dir, inventario.as_deref())
+        let declarada = match &o.config {
+            Some(r) => Some(leer_fichero(dir, r).map_err(config_invalida)?),
+            None => None,
+        };
+        planificar(g, dir, inventario.as_deref(), declarada.as_deref())
     }) {
         Ok(p) => p,
         Err(i) => return i.salida_en(json, idioma),
diff --git a/crates/tc2/src/migrar/formato2.rs b/crates/tc2/src/migrar/formato2.rs
new file mode 100644
index 00000000..901e0b3b
--- /dev/null
+++ b/crates/tc2/src/migrar/formato2.rs
@@ -0,0 +1,371 @@
+//! Conversion pura a formato 2 (F9-2 parte a, TASK-064a; ADR F1-12
+//! decision 2): de `tarea.md` de la 0.16 y de la config plana de la 0.16
+//! mas la config que declara el proyecto (`--config`, decision de Carlos
+//! 2026-12-10). Sin E/S: la usan el plan simulado (que lleva el hash de lo
+//! que se escribira) y, en la parte b, la aplicacion, para que lo simulado
+//! y lo aplicado no puedan divergir.
+
+use serde_json::{Map, Value};
+
+use crate::config::CLAVES_016;
+use crate::i18n::Mensaje;
+use crate::i18n::catalogo::actualizar as txt;
+use crate::tarea::{Cuerpo, Tarea, TareaV1};
+
+/// Claves de la config de la 0.16 que cambian de nombre, con su ruta en la
+/// 2.0 (ADR F1-12 decision 2); las demas de [`CLAVES_016`] no existen en la
+/// 2.0 y se retiran.
+const RENOMBRADAS: [(&str, &[&str]); 2] = [
+    ("comando_verificacion", &["verificacion", "comando"]),
+    (
+        "timeout_verificacion",
+        &["verificacion", "perfiles", "completa", "timeout"],
+    ),
+];
+
+/// Lo que pasa con una clave de la config de la 0.16.
+#[derive(Debug, Clone, Copy, PartialEq, Eq)]
+pub enum Destino {
+    /// Pasa a esta ruta de la 2.0.
+    Renombrar(&'static [&'static str]),
+    /// No existe en la 2.0.
+    Retirar,
+    /// Es tambien de la 2.0 (`modo_flujo`, `tope_rondas`...): pasa tal cual.
+    Conservar,
+}
+
+/// El destino de la clave `clave` de la config de la 0.16.
+pub fn destino(clave: &str) -> Destino {
+    match RENOMBRADAS.iter().find(|(de, _)| *de == clave) {
+        Some((_, a)) => Destino::Renombrar(a),
+        None if CLAVES_016.contains(&clave) => Destino::Retirar,
+        None => Destino::Conservar,
+    }
+}
+
+/// `tarea.md` de la 0.16 en formato 2: el frontmatter de
+/// [`Tarea::desde_v1`] y `cuerpo`, el texto tras el frontmatter, byte a
+/// byte.
+pub fn tarea(v1: &TareaV1, cuerpo: &str, estado: &str, motivo: Option<String>) -> String {
+    Tarea::desde_v1(v1, estado, motivo).escribir(&Cuerpo::leer(cuerpo))
+}
+
+/// Las claves de primer nivel de la config plana de la 0.16 con su valor
+/// como lo lee la 0.16: sin espacios en los extremos y sin las comillas que
+/// lo rodean, sin escapes (un `\v` de una ruta de Windows sigue siendo dos
+/// caracteres, ADR F1-11 PoC B). `formato` lo pone la conversion.
+pub fn plana_016(texto: &str) -> Vec<(String, String)> {
+    texto
+        .lines()
+        .filter(|l| !l.starts_with([' ', '\t', '#', '-']))
+        .filter_map(|l| l.split_once(':'))
+        .map(|(k, v)| (k.trim().to_owned(), sin_comillas(v.trim()).to_owned()))
+        .filter(|(k, _)| !k.is_empty() && k != "formato")
+        .collect()
+}
+
+fn sin_comillas(v: &str) -> &str {
+    for c in ['"', '\''] {
+        if let Some(x) = v.strip_prefix(c).and_then(|x| x.strip_suffix(c)) {
+            return x;
+        }
+    }
+    v
+}
+
+/// Un valor de la 0.16 con su tipo: entero, booleano, nada o texto.
+fn escalar(v: &str) -> Value {
+    match v {
+        "" | "null" => Value::Null,
+        "true" => Value::Bool(true),
+        "false" => Value::Bool(false),
+        _ => v
+            .parse::<u64>()
+            .map_or_else(|_| Value::String(v.to_owned()), Value::from),
+    }
+}
+
+/// La config de la 2.0: `declarada` (lo que el proyecto declara, un mapa
+/// YAML) con los valores de la 0.16 (`texto_016`) que no declara: las
+/// renombradas en su ruta y las conservadas tal cual; las retiradas no
+/// pasan. Empieza por `---` y `formato: 2` (D2a) y tiene que valer para
+/// [`crate::config::leer`]; si no, el error dice la clave.
+pub fn config(texto_016: &str, declarada: &str) -> Result<String, Mensaje> {
+    let leida: Value = serde_saphyr::from_str(declarada)
+        .map_err(|e| Mensaje::nuevo(&txt::CONFIG_YAML).con("error", e.to_string()))?;
+    let mut m = match leida {
+        Value::Object(m) => m,
+        Value::Null => Map::new(),
+        _ => return Err(Mensaje::nuevo(&txt::CONFIG_NO_MAPA)),
+    };
+    m.remove("formato");
+    for (k, crudo) in plana_016(texto_016) {
+        let valor = escalar(&crudo);
+        match destino(&k) {
+            Destino::Renombrar(ruta) => poner_si_falta(&mut m, ruta, valor),
+            Destino::Retirar => {}
+            Destino::Conservar => {
+                m.entry(k).or_insert(valor);
+            }
+        }
+    }
+    let mut s = String::from("---\nformato: 2\n");
+    for (k, v) in &m {
+        emitir(&mut s, 0, k, v);
+    }
+    match crate::config::leer(&s) {
+        Ok(_) => Ok(s),
+        Err(e) => Err(match e.errores.into_iter().next() {
+            Some(err) if !err.ruta.is_empty() => Mensaje::nuevo(&txt::CONFIG_CLAVE)
+                .con("clave", err.ruta)
+                .con_mensaje("error", err.mensaje),
+            Some(err) => err.mensaje,
+            None => Mensaje::nuevo(&txt::CONFIG_NO_MAPA),
+        }),
+    }
+}
+
+/// Pone `valor` en `ruta` si no hay nada; crea los mapas que falten. Si en
+/// el camino hay algo que no es un mapa, no toca nada: lo dira la
+/// validacion.
+fn poner_si_falta(m: &mut Map<String, Value>, ruta: &[&str], valor: Value) {
+    let Some((ultima, camino)) = ruta.split_last() else {
+        return;
+    };
+    let mut actual = m;
+    for k in camino {
+        let siguiente = actual
+            .entry((*k).to_owned())
+            .or_insert_with(|| Value::Object(Map::new()));
+        let Value::Object(x) = siguiente else {
+            return;
+        };
+        actual = x;
+    }
+    actual.entry((*ultima).to_owned()).or_insert(valor);
+}
+
+/// Una clave en YAML de bloque, con `sangria` espacios.
+fn emitir(s: &mut String, sangria: usize, clave: &str, v: &Value) {
+    let pre = " ".repeat(sangria);
+    match v {
+        Value::Object(m) if !m.is_empty() => {
+            s.push_str(&format!("{pre}{clave}:\n"));
+            for (k, x) in m {
+                emitir(s, sangria + 2, k, x);
+            }
+        }
+        Value::Array(l) if l.iter().any(|x| x.is_object() && !es_vacio(x)) => {
+            s.push_str(&format!("{pre}{clave}:\n"));
+            for x in l {
+                elemento(s, sangria + 2, x);
+            }
+        }
+        _ => s.push_str(&format!("{pre}{clave}: {}\n", plano(clave, v))),
+    }
+}
+
+fn es_vacio(v: &Value) -> bool {
+    v.as_object().is_some_and(Map::is_empty)
+}
+
+/// Un elemento de una lista de bloque (`- `).
+fn elemento(s: &mut String, sangria: usize, v: &Value) {
+    let pre = " ".repeat(sangria);
+    match v {
+        Value::Object(m) if !m.is_empty() => {
+            let dentro = " ".repeat(sangria + 2);
+            for (i, (k, x)) in m.iter().enumerate() {
+                let mut linea = String::new();
+                emitir(&mut linea, sangria + 2, k, x);
+                if i == 0 {
+                    linea = format!("{pre}- {}", &linea[dentro.len()..]);
+                }
+                s.push_str(&linea);
+            }
+        }
+        _ => s.push_str(&format!("{pre}- {}\n", plano("", v))),
+    }
+}
+
+/// Un valor en una linea. Textos entre comillas simples, que no tienen
+/// escapes (F1-11 decision 1: el `\v` de una ruta de Windows no es un
+/// escape), salvo `modo_flujo`, que tambien lee la 0.16 y va entre dobles
+/// (variante D de la PoC C), y los que llevan caracteres de control, en
+/// JSON. Listas de escalares en flujo.
+fn plano(clave: &str, v: &Value) -> String {
+    match v {
+        Value::String(t) if clave != "modo_flujo" && !t.chars().any(char::is_control) => {
+            format!("'{}'", t.replace('\'', "''"))
+        }
+        Value::Array(l) if !l.iter().any(|x| x.is_object() || x.is_array()) => {
+            let partes: Vec<String> = l.iter().map(|x| plano("", x)).collect();
+            format!("[{}]", partes.join(", "))
+        }
+        // Numeros, booleanos, nada, `modo_flujo` y lo demas: JSON es YAML.
+        _ => serde_json::to_string(v).unwrap_or_else(|_| "null".to_owned()),
+    }
+}
+
+#[cfg(test)]
+mod tests {
+    use super::*;
+
+    #[test]
+    fn destino_de_las_claves_de_la_016() {
+        assert_eq!(
+            destino("comando_verificacion"),
+            Destino::Renombrar(&["verificacion", "comando"])
+        );
+        assert_eq!(destino("rama_base"), Destino::Retirar);
+        assert_eq!(destino("modo_flujo"), Destino::Conservar);
+        // Cada clave de la 0.16 se retira o se renombra: ninguna pasa a la
+        // 2.0 con un nombre que la 2.0 rechaza.
+        for k in CLAVES_016 {
+            assert_ne!(destino(k), Destino::Conservar, "{k}");
+        }
+    }
+
+    #[test]
+    fn plana_016_quita_comillas_sin_escapes() {
+        let t = "# c\ncomando_verificacion: \"scripts\\verificar.bat\"\n  sangrada: x\nmodo_flujo: 'manual'\nformato: 1\ntope_rondas: 3\n";
+        assert_eq!(
+            plana_016(t),
+            vec![
+                (
+                    "comando_verificacion".to_owned(),
+                    "scripts\\verificar.bat".to_owned()
+                ),
+                ("modo_flujo".to_owned(), "manual".to_owned()),
+                ("tope_rondas".to_owned(), "3".to_owned()),
+            ]
+        );
+        assert_eq!(escalar("3"), Value::from(3u64));
+        assert_eq!(escalar("true"), Value::Bool(true));
+        assert_eq!(escalar("null"), Value::Null);
+    }
+
+    /// C1 y C2 de TASK-064a: la tarea convertida se lee como formato 2 con
+    /// las reglas del ADR F1-12 decision 2 y el cuerpo byte a byte.
+    #[test]
+    fn tarea_016_a_formato_2() {
+        let cuerpo = "## Objetivo\r\n\r\nUno.\r\n\n## Descartada (2026-11-02)\n\n  espacios  \n";
+        let texto = format!(
+            "---\nid: TASK-009\ntitulo: \"Nueve\"\ntipo: fix\nsprint: 3\netiquetas: [a, b]\ncomplejidad: alta\nmodelo_sugerido: opus\nestado: planificada\nplan_aprobado: true\nrama: fix/task-009-nueve\nasignado_a: ana\nagente_revisor: rust-wasm-reviewer\nskills_recomendados: [s1]\nregla_seleccion_skill: llm\nultimo_commit_revisado: abc1234\nrevision_codex: true\ntokens_diseno: 10\ntokens_implementacion: 20\ntokens_revision: null\ncreado: 2026-11-01\nactualizado: 2026-11-05\ndependencias: [TASK-001, TASK-002]\nextra: [1, 2]\n---\n{cuerpo}"
+        );
+        let leida = crate::tarea::leer(&texto);
+        assert!(
+            matches!(leida, Ok(crate::tarea::Documento::Formato1(..))),
+            "{leida:?}"
+        );
+        let Ok(crate::tarea::Documento::Formato1(v1, _)) = leida else {
+            return;
+        };
+        let nuevo = tarea(&v1, cuerpo, "descartada", Some("La cubre otra.".to_owned()));
+        assert_eq!(nuevo.split_once("\n---\n").map(|x| x.1), Some(cuerpo));
+        assert!(!nuevo.contains("revision_codex") && !nuevo.contains("ultimo_commit"));
+        let leida = crate::tarea::leer(&nuevo);
+        assert!(
+            matches!(leida, Ok(crate::tarea::Documento::Formato2(..))),
+            "{nuevo}"
+        );
+        let Ok(crate::tarea::Documento::Formato2(t, _)) = leida else {
+            return;
+        };
+        assert_eq!(
+            (t.id.as_str(), t.titulo.as_str(), t.tipo.as_str(), t.sprint),
+            ("TASK-009", "Nueve", "fix", 3)
+        );
+        assert_eq!(t.etiquetas, ["a", "b"]);
+        assert_eq!(t.dependencias, ["TASK-001", "TASK-002"]);
+        assert_eq!(
+            (t.estado.as_str(), t.motivo.as_deref()),
+            ("descartada", Some("La cubre otra."))
+        );
+        assert_eq!(t.complejidad.as_deref(), Some("alta"));
+        assert!(t.plan_aprobado);
+        assert_eq!(t.rama.as_deref(), Some("fix/task-009-nueve"));
+        let i = &t.roles.implementacion;
+        assert_eq!(
+            (i.modelo.as_deref(), i.skills.as_slice(), i.regla.as_deref()),
+            (Some("opus"), &["s1".to_owned()][..], Some("llm"))
+        );
+        assert_eq!(
+            t.roles.revision.agente.as_deref(),
+            Some("rust-wasm-reviewer")
+        );
+        assert_eq!((t.carril.as_deref(), t.estimacion()), (None, None));
+        assert_eq!(
+            (t.tokens_diseno, t.tokens_implementacion, t.tokens_revision),
+            (Some(10), Some(20), None)
+        );
+        assert_eq!(
+            (t.creado.as_str(), t.actualizado.as_str()),
+            ("2026-11-01", "2026-11-05")
+        );
+        assert_eq!(t.claves_desconocidas().len(), 1);
+        assert_eq!(t.claves_desconocidas()[0].0, "extra");
+        // Una archivada sin `## Descartada`: `motivo: null`.
+        let sin = tarea(&v1, cuerpo, "descartada", None);
+        assert!(sin.contains("\nmotivo: null\n"), "{sin}");
+    }
+
+    const DECLARADA: &str = "verificacion:\n  shell: 'bash'\n  perfiles:\n    completa:\n      runner: {github: 'linux'}\n";
+
+    /// C3 de TASK-064a: la config de la 2.0 sale de la declarada y de la
+    /// 0.16, empieza por `---` y vale para `config::leer`.
+    #[test]
+    fn config_016_y_declarada() {
+        let c016 = "rama_base: develop\nmodo_flujo: automatico\ncomando_verificacion: \"scripts\\verificar.bat\"\ntimeout_verificacion: 60\nlimite_wip: 3\n";
+        let s = config(c016, DECLARADA).unwrap_or_default();
+        assert_eq!(
+            s,
+            "---\nformato: 2\nmodo_flujo: \"automatico\"\nverificacion:\n  comando: 'scripts\\verificar.bat'\n  perfiles:\n    completa:\n      runner:\n        github: 'linux'\n      timeout: 60\n  shell: 'bash'\n"
+        );
+        assert!(crate::config::leer(&s).is_ok());
+        // Lo declarado gana a la 0.16; `formato` declarado no se duplica.
+        let s = config(
+            c016,
+            &format!("formato: 2\n{DECLARADA}  comando: 'otro'\nmodo_flujo: manual\n"),
+        )
+        .unwrap_or_default();
+        assert!(
+            s.contains("  comando: 'otro'\n") && s.contains("modo_flujo: \"manual\"\n"),
+            "{s}"
+        );
+        assert_eq!(s.matches("formato").count(), 1, "{s}");
+    }
+
+    #[test]
+    fn config_declarada_que_no_vale() {
+        let error = |c016: &str, d: &str| {
+            config(c016, d)
+                .err()
+                .map(|m| m.texto(crate::i18n::Idioma::Es))
+                .unwrap_or_default()
+        };
+        assert!(error("", "a: [").starts_with("no es un mapa YAML"));
+        assert!(error("", "- a\n").starts_with("tiene que ser un mapa YAML"));
+        // Sin `shell`: la clave que falta.
+        let e = error(
+            "comando_verificacion: x\ntimeout_verificacion: 5\n",
+            "verificacion:\n  perfiles:\n    completa:\n      runner: {github: 'linux'}\n",
+        );
+        assert!(e.contains("verificacion"), "{e}");
+        assert!(e.starts_with("con la traduccion de la 0.16"), "{e}");
+    }
+
+    #[test]
+    fn plano_y_bloques() {
+        assert_eq!(plano("comando", &Value::from("a\\v'b")), "'a\\v''b'");
+        assert_eq!(plano("modo_flujo", &Value::from("manual")), "\"manual\"");
+        assert_eq!(plano("x", &Value::from("a\nb")), "\"a\\nb\"");
+        let v: Value = serde_json::json!([{"comando": "c", "tipo": "comprueba"}, "s"]);
+        let mut s = String::new();
+        emitir(&mut s, 0, "derivados", &v);
+        assert_eq!(
+            s,
+            "derivados:\n  - comando: 'c'\n    tipo: 'comprueba'\n  - 's'\n"
+        );
+    }
+}
diff --git a/crates/tc2/src/tarea/modelo.rs b/crates/tc2/src/tarea/modelo.rs
index c8f15515..147f9562 100644
--- a/crates/tc2/src/tarea/modelo.rs
+++ b/crates/tc2/src/tarea/modelo.rs
@@ -675,6 +675,55 @@ impl Tarea {
         }
     }
 
+    /// La tarea de la 0.16 `v1` en formato 2 (ADR F1-12 decision 2, F9-2):
+    /// `modelo_sugerido`, `skills_recomendados` y `regla_seleccion_skill` van
+    /// a `roles.implementacion` y `agente_revisor` a `roles.revision.agente`;
+    /// `revision_codex` y `ultimo_commit_revisado` se retiran; `carril` y
+    /// `estimacion` quedan a `null`; las claves desconocidas se conservan
+    /// (F1-9 D4a). `estado` es el de la carpeta y `motivo`, el de
+    /// `## Descartada` de una archivada.
+    pub fn desde_v1(v1: &TareaV1, estado: &str, motivo: Option<String>) -> Self {
+        Self {
+            id: v1.id.clone(),
+            titulo: v1.titulo.clone(),
+            tipo: v1.tipo.clone(),
+            sprint: v1.sprint,
+            etiquetas: v1.etiquetas.clone(),
+            complejidad: v1.complejidad.clone(),
+            carril: None,
+            estado: estado.to_owned(),
+            motivo,
+            plan_aprobado: v1.plan_aprobado,
+            rama: Some(v1.rama.clone()),
+            asignado_a: v1.asignado_a.clone(),
+            roles: Roles {
+                diseno: Rol::default(),
+                implementacion: Rol {
+                    modelo: Some(v1.modelo_sugerido.clone()),
+                    skills: v1.skills_recomendados.clone(),
+                    regla: v1.regla_seleccion_skill.clone(),
+                    ..Rol::default()
+                },
+                revision: Rol {
+                    agente: Some(v1.agente_revisor.clone()),
+                    ..Rol::default()
+                },
+            },
+            estimacion: None,
+            tokens_diseno: v1.tokens_diseno,
+            tokens_implementacion: v1.tokens_implementacion,
+            tokens_revision: v1.tokens_revision,
+            tokens_verificacion: None,
+            tokens_operaciones_git: None,
+            creado: v1.creado.clone(),
+            actualizado: v1.actualizado.clone(),
+            dependencias: v1.dependencias.clone(),
+            lote: None,
+            base: None,
+            desconocidas: v1.desconocidas.clone(),
+        }
+    }
+
     /// La rama base de la tarea con la rama `rama` ([`base_de`]).
     pub fn base_en<'a>(&'a self, rama: &str) -> &'a str {
         base_de(self.base.as_deref(), rama)
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-064a/planificacion/brainstorm/peticion-plan-1.md | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-064a/planificacion/plan-final.md                 | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-064a/tarea.md                                    | 9 ++++++++-
 3 files changed, 8 insertions(+), 1 deletion(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/actualizar_proyecto.rs"
````

````
crates/tc2/tests/actualizar_proyecto.rs | 149 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++-------
 1 file changed, 142 insertions(+), 7 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `config` (crates/tc2/src/migrar.rs:268) ~ `Config` (crates/tc2/src/config/mod.rs:47), `Config` (crates/tc2/src/doctor/capacidades.rs:260), `config` (crates/tc2/src/doctor/capacidades.rs:271) y 3 mas
- `Opciones` (crates/tc2/src/migrar.rs:441) ~ `Opciones` (crates/tc2/src/actualizar_cli.rs:43), `Opciones` (crates/tc2/src/desinstalar/mod.rs:42), `opciones` (crates/tc2/src/desinstalar/mod.rs:530) y 9 mas
- `leer_opciones` (crates/tc2/src/migrar.rs:448) ~ `leer_opciones` (crates/tc2/src/actualizar_cli.rs:52), `leer_opciones` (crates/tc2/src/desinstalar/mod.rs:57), `leer_opciones` (crates/tc2/src/doctor/mod.rs:403) y 1 mas
- `Destino` (crates/tc2/src/migrar/formato2.rs:28) ~ `destino` (crates/tc2/src/ciclo/liberar.rs:292), `Destino` (crates/tc2/src/estado/pendientes.rs:35), `Destino` (crates/tc2/src/plataforma/deteccion.rs:21) y 2 mas
- `destino` (crates/tc2/src/migrar/formato2.rs:38) ~ `destino` (crates/tc2/src/ciclo/liberar.rs:292), `Destino` (crates/tc2/src/estado/pendientes.rs:35), `Destino` (crates/tc2/src/plataforma/deteccion.rs:21) y 2 mas
- `tarea` (crates/tc2/src/migrar/formato2.rs:49) ~ `tarea` (crates/tc2/src/ciclo/modelos.rs:134), `tarea` (crates/tc2/src/ciclo/operacion.rs:123), `tarea` (crates/tc2/src/lote/mod.rs:883) y 11 mas
- `sin_comillas` (crates/tc2/src/migrar/formato2.rs:67) ~ `sin_comillas` (crates/tc2/src/importar/fichero.rs:251), `sin_comillas` (crates/tc2/src/seleccion/tabla.rs:151), `sin_comillas` (xtask/src/workflows.rs:292)
- `escalar` (crates/tc2/src/migrar/formato2.rs:77) ~ `escapar` (crates/tc2/src/roadmap/mermaid.rs:60)
- `config` (crates/tc2/src/migrar/formato2.rs:93) ~ `Config` (crates/tc2/src/config/mod.rs:47), `Config` (crates/tc2/src/doctor/capacidades.rs:260), `config` (crates/tc2/src/doctor/capacidades.rs:271) y 4 mas
- `es_vacio` (crates/tc2/src/migrar/formato2.rs:168) ~ `es_vacio` (crates/tc2/src/grafo.rs:141)
- `plano` (crates/tc2/src/migrar/formato2.rs:196) ~ `plano` (crates/tc2/src/dato.rs:54), `plano` (crates/tc2/src/migrar/adopcion.rs:236), `plan_ok` (crates/tc2/src/plan/aprobar.rs:600)

### Posible duplicacion dentro de la tarea

Definiciones nuevas parecidas entre si: la misma tarea puede estar escribiendo dos veces lo mismo.

- `config` (crates/tc2/src/migrar.rs:268) ~ `config` (crates/tc2/src/migrar/formato2.rs:93)
- `Destino` (crates/tc2/src/migrar/formato2.rs:28) ~ `destino` (crates/tc2/src/migrar/formato2.rs:38)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `config_invalida` (crates/tc2/src/migrar.rs:327) ~ `inventario_invalido` (crates/tc2/src/migrar.rs:322): 88 %

