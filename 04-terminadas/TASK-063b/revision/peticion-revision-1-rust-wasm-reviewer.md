# Peticion de revision — TASK-063b (ronda 1)

- Tarea: TASK-063b — bloques de adopcion (uso, hecho a mano, sin clasificar) (parte b de TASK-063)
- Rama revisada: feature/task-063-f9-1-taskctl-actualizar-simular
- Rama base: develop
- Commit revisado (HEAD): 9588526024901c3b98f9f4fcbe249971b4329344
- Fecha: 2026-12-10
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-063b (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-063b/tarea.md
- tareas/03-en-revision/TASK-063b/planificacion/
- crates/tc2/src/i18n/catalogo/actualizar.rs
- crates/tc2/src/migrar.rs
- crates/tc2/src/migrar/adopcion.rs
- crates/tc2/src/tarea/mod.rs
- crates/tc2/tests/actualizar_proyecto.rs

## Commits a revisar (git log develop..HEAD)

````
95885260 chore(TASK-063b): autorrevision
f82f8908 refactor(TASK-063b): sin_clasificar no repite el filtro de tareas/ que ya hace quien llama; test que lo fija
70cc48a6 feat(TASK-063b): bloques de adopcion en actualizar --simular (uso, hecho a mano con --inventario, sin clasificar)
2deb0929 chore(TASK-063b): tarea en curso
d28be49c merge(TASK-063b): develop en feature/task-063-f9-1-taskctl-actualizar-simular para seguir con la parte
````

## Diff de tu dominio (5 fichero(s) de 7; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/i18n/catalogo/actualizar.rs b/crates/tc2/src/i18n/catalogo/actualizar.rs
index bf86e9af..c5f5ce8b 100644
--- a/crates/tc2/src/i18n/catalogo/actualizar.rs
+++ b/crates/tc2/src/i18n/catalogo/actualizar.rs
@@ -39,8 +39,12 @@ crate::i18n::textos! {
         en: "this tc2 speaks protocol {protocolo} and {rango} is required; it was installed by {gestor}: motivo=protocolo-incompatible arreglo=\"update tc2 with {gestor}\"",
     }
     USO_ACTUALIZAR {
-        es: "uso: actualizar --simular [--json] (plan de migracion del proyecto de la 0.16 a la 2.0, sin tocar nada; todavia no se puede aplicar) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]",
-        en: "usage: actualizar --simular [--json] (migration plan of the project from 0.16 to 2.0, without touching anything; it cannot be applied yet) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]",
+        es: "uso: actualizar --simular [--inventario <fichero>] [--json] (plan de migracion del proyecto de la 0.16 a la 2.0, sin tocar nada; todavia no se puede aplicar) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]",
+        en: "usage: actualizar --simular [--inventario <file>] [--json] (migration plan of the project from 0.16 to 2.0, without touching anything; it cannot be applied yet) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]",
+    }
+    INVENTARIO_INVALIDO {
+        es: "el inventario de lo hecho a mano no vale: {error}",
+        en: "the inventory of hand-made practices is not valid: {error}",
     }
     QUE_ACTUALIZAR {
         es: "Con --simular, dice que cambiaria al pasar el proyecto de la 0.16 a la 2.0; con --cli, actualiza el propio tc2 a la ultima version o a la indicada.",
diff --git a/crates/tc2/src/migrar.rs b/crates/tc2/src/migrar.rs
index 7db8e716..fdd34a3d 100644
--- a/crates/tc2/src/migrar.rs
+++ b/crates/tc2/src/migrar.rs
@@ -13,12 +13,17 @@
 //! TASK-NNN` a `TASK-NNN`, las archivadas a `descartada` con el motivo de
 //! `## Descartada`), la config antes y despues, las precondiciones (tareas
 //! en diseno, en curso o en revision; arbol sucio) y el estado real. Con
-//! `formato: 2` el plan sale vacio. Los bloques de adopcion son de TASK-063b.
+//! `formato: 2` el plan sale vacio. Los bloques de adopcion (uso de campos,
+//! hecho a mano con `--inventario` y lo que nombra TaskCode sin clasificar)
+//! estan en [`adopcion`] (TASK-063b).
 //!
 //! La orden la despacha `actualizar` sin `--cli` (`--cli` es la
 //! autoactualizacion de F2-12, [`crate::actualizar_cli`]).
 
-use std::path::Path;
+pub mod adopcion;
+
+use std::collections::{BTreeMap, BTreeSet};
+use std::path::{Path, PathBuf};
 
 use crate::Salida;
 use crate::contrato::{Informe, LineaAccion, Resultado};
@@ -118,6 +123,14 @@ pub struct Plan {
     pub descartadas: usize,
     pub claves_retiradas: usize,
     pub precondiciones: usize,
+    /// Uso de los campos de las tareas de formato 1 (F1-9).
+    pub uso: adopcion::Uso,
+    /// Totales de lo hecho a mano; `None` sin inventario.
+    pub hecho_a_mano: Option<adopcion::Totales>,
+    /// Ficheros fuera de `tareas/` que nombran TaskCode, y de ellos los que
+    /// no estan clasificados.
+    pub nombran: usize,
+    pub sin_clasificar: usize,
 }
 
 impl Plan {
@@ -192,6 +205,9 @@ fn movimientos(vista: &Vista<'_>, plan: &mut Plan) -> Result<Vec<Accion>, Inform
                 let fm = texto
                     .as_deref()
                     .and_then(|t| crate::tarea::yaml::partir(t).ok());
+                if let Some(p) = &fm {
+                    plan.uso.sumar(&p.yaml());
+                }
                 RETIRADAS
                     .iter()
                     .filter(|k| fm.as_ref().is_some_and(|p| p.tiene(k)))
@@ -302,8 +318,56 @@ fn arbol_sucio(g: &Git, dir: &Path) -> Result<usize, Informe> {
     Ok(s.lines().filter(|l| !l.trim().is_empty()).count())
 }
 
-/// El plan de migracion del repo de `dir`, sin escribir nada.
-pub fn planificar(g: &Git, dir: &Path) -> Result<Plan, Informe> {
+/// Un inventario que no vale: `error motivo=inventario`.
+fn inventario_invalido(error: String) -> Informe {
+    Informe::nuevo(NOMBRE, Resultado::Error)
+        .con("motivo", "inventario")
+        .diagnostico(crate::i18n::Mensaje::nuevo(&txt::INVENTARIO_INVALIDO).con("error", error))
+}
+
+/// Los bloques de adopcion (TASK-063b): uso, hecho a mano y lo que nombra
+/// TaskCode sin clasificar. Lee de una vez los ficheros fuera de `tareas/`.
+fn adopcion(
+    vista: &Vista<'_>,
+    inventario: Option<&[adopcion::Practica]>,
+    plan: &mut Plan,
+) -> Result<Vec<Accion>, Informe> {
+    let mut acciones = plan.uso.acciones();
+    let rutas: Vec<String> = vista
+        .rutas()
+        .into_iter()
+        .filter(|r| r != "tareas" && !r.starts_with("tareas/"))
+        .collect();
+    let leidos = vista.leer_varios(&rutas).map_err(error_de)?;
+    let textos: BTreeMap<String, String> = rutas
+        .into_iter()
+        .zip(leidos)
+        .filter_map(|(r, t)| t.map(|t| (r, t)))
+        .collect();
+    let mut clasificados: BTreeSet<&str> = BTreeSet::from([CONFIG]);
+    match inventario {
+        Some(inv) => {
+            let (a, t) = adopcion::hecho_a_mano(inv, &textos).map_err(inventario_invalido)?;
+            acciones.extend(a);
+            plan.hecho_a_mano = Some(t);
+            clasificados.extend(inv.iter().map(|p| p.fichero.as_str()));
+        }
+        None => acciones.push(Accion::nueva("-", "hecho-a-mano", "sin-inventario")),
+    }
+    let (nombran, sin) = adopcion::sin_clasificar(&textos, &clasificados);
+    plan.nombran = nombran;
+    plan.sin_clasificar = sin.len();
+    acciones.extend(sin);
+    Ok(acciones)
+}
+
+/// El plan de migracion del repo de `dir`, sin escribir nada. Con
+/// `inventario`, el bloque «hecho a mano» (F1-11).
+pub fn planificar(
+    g: &Git,
+    dir: &Path,
+    inventario: Option<&[adopcion::Practica]>,
+) -> Result<Plan, Informe> {
     let principal = git::localizar_principal(g, dir).map_err(|i| i.renombrado(NOMBRE))?;
     let Some(c) = git::commit_de(g, &principal, NOMBRE, "HEAD")? else {
         return Err(Informe::nuevo(NOMBRE, Resultado::Rechazada).con("motivo", "sin-commit"));
@@ -348,14 +412,18 @@ pub fn planificar(g: &Git, dir: &Path) -> Result<Plan, Informe> {
         );
     }
     acciones.extend(estado_real(g, &principal)?);
+    acciones.extend(adopcion(&vista, inventario, &mut plan)?);
     plan.acciones = acciones;
     Ok(plan)
 }
 
-/// Lee `--simular` (sin `--json`): actualizar de verdad es de F9-2.
-fn leer_opciones(args: &[String]) -> Result<(), Informe> {
+/// Lee `--simular [--inventario <ruta>]` (sin `--json`): actualizar de
+/// verdad es de F9-2. Devuelve la ruta del inventario.
+fn leer_opciones(args: &[String]) -> Result<Option<PathBuf>, Informe> {
+    let simular = |a: &String| a == "--simular";
     match args {
-        [a] if a == "--simular" => Ok(()),
+        [a] if simular(a) => Ok(None),
+        [a, b, r] | [b, r, a] if simular(a) && b == "--inventario" => Ok(Some(PathBuf::from(r))),
         _ => Err(Informe::nuevo(NOMBRE, Resultado::Uso)
             .con(
                 "motivo",
@@ -371,7 +439,18 @@ fn leer_opciones(args: &[String]) -> Result<(), Informe> {
 
 /// La orden `actualizar --simular` en `dir`.
 pub fn orden(args: &[String], g: &Git, dir: &Path, json: bool, idioma: Idioma) -> Salida {
-    let plan = match leer_opciones(args).and_then(|()| planificar(g, dir)) {
+    let plan = match leer_opciones(args).and_then(|ruta| {
+        let inventario = match ruta {
+            Some(r) => Some(
+                std::fs::read_to_string(dir.join(&r))
+                    .map_err(|e| e.to_string())
+                    .and_then(|t| adopcion::leer_inventario(&t))
+                    .map_err(|e| inventario_invalido(format!("{}: {e}", r.display())))?,
+            ),
+            None => None,
+        };
+        planificar(g, dir, inventario.as_deref())
+    }) {
         Ok(p) => p,
         Err(i) => return i.salida_en(json, idioma),
     };
@@ -382,12 +461,22 @@ pub fn orden(args: &[String], g: &Git, dir: &Path, json: bool, idioma: Idioma) -
             .con("formato", "2")
             .con("plan", hash)
     } else {
-        Informe::nuevo(NOMBRE, Resultado::Ok)
+        let mut i = Informe::nuevo(NOMBRE, Resultado::Ok)
             .con("simulado", "si")
             .con("tareas", plan.tareas.to_string())
             .con("descartadas", plan.descartadas.to_string())
             .con("claves-retiradas", plan.claves_retiradas.to_string())
-            .con("precondiciones", plan.precondiciones.to_string())
+            .con("precondiciones", plan.precondiciones.to_string());
+        if let Some(t) = &plan.hecho_a_mano {
+            i = i
+                .con("retiran", t.retiran.to_string())
+                .con("quedan", t.quedan.to_string())
+                .con("retiran-2.0", t.retiran_2_0.to_string())
+                .con("quedan-2.0", t.quedan_2_0.to_string())
+                .con("huecos-bloqueantes", t.huecos_bloqueantes.to_string());
+        }
+        i.con("nombran", plan.nombran.to_string())
+            .con("sin-clasificar", plan.sin_clasificar.to_string())
             .con("plan", hash)
     }
     .salida_en(json, idioma);
diff --git a/crates/tc2/src/migrar/adopcion.rs b/crates/tc2/src/migrar/adopcion.rs
new file mode 100644
index 00000000..a0407f75
--- /dev/null
+++ b/crates/tc2/src/migrar/adopcion.rs
@@ -0,0 +1,418 @@
+//! Bloques de adopcion del plan de `actualizar --simular` (F9-1, TASK-063b;
+//! ADR F1-9, F1-11 y F1-12 punto 8): uso de los campos de la tarea de la
+//! 0.16, lo hecho a mano segun un inventario declarado y lo que nombra
+//! TaskCode sin clasificar. Son mas acciones del mismo plan.
+//!
+//! La medida es la del PoC de TASK-013 (`poc-f1-12.py`, `uso_campos`,
+//! `hecho_a_mano` y la busqueda de `seccion_a`), traducida sin cambiar el
+//! criterio, para que las cifras de OpenDockTrading del ADR se reproduzcan.
+
+use std::collections::{BTreeMap, BTreeSet};
+
+use serde::Deserialize;
+use serde_json::{Value, json};
+
+use super::Accion;
+use crate::tarea::CLAVES_V1;
+
+/// Defecto de cada campo de la tarea de la 0.16 (ADR F1-9, tabla
+/// `campos-tarea`; `DEFECTOS_016` del PoC). `id`, `titulo`, `creado`,
+/// `actualizado` y `rama` tienen su propio criterio en [`distinto`].
+fn defecto(campo: &str) -> Option<Value> {
+    Some(match campo {
+        "tipo" => json!("feature"),
+        "sprint" => json!(0),
+        "etiquetas" | "skills_recomendados" | "dependencias" => json!([]),
+        "modelo_sugerido" => json!("sonnet"),
+        "estado" => json!("planificada"),
+        "plan_aprobado" | "revision_codex" => json!(false),
+        "agente_revisor" => json!("general-purpose"),
+        "complejidad"
+        | "asignado_a"
+        | "regla_seleccion_skill"
+        | "ultimo_commit_revisado"
+        | "tokens_diseno"
+        | "tokens_implementacion"
+        | "tokens_revision" => Value::Null,
+        _ => return None,
+    })
+}
+
+/// El slug de la rama en la 0.16 (`slugify()` de `src/commands/new.ts`,
+/// copiado en el PoC de F1-9): plegado, lo que no es `[a-z0-9]` a un
+/// guion, los 40 primeros caracteres y `tarea` si no queda nada. No es el
+/// de la 2.0 ([`crate::tarea::texto::slug`] corta en un guion).
+fn slug_016(titulo: &str) -> String {
+    let mut s = String::new();
+    for c in crate::tarea::texto::plegar(titulo).chars() {
+        if c.is_ascii_lowercase() || c.is_ascii_digit() {
+            s.push(c);
+        } else if !s.ends_with('-') {
+            s.push('-');
+        }
+    }
+    let s: String = s.trim_matches('-').chars().take(40).collect();
+    let s = s.trim_matches('-');
+    if s.is_empty() {
+        "tarea".to_owned()
+    } else {
+        s.to_owned()
+    }
+}
+
+/// Si el campo de una tarea esta fuera del valor por defecto de la 0.16.
+fn distinto(campo: &str, fm: &serde_json::Map<String, Value>) -> bool {
+    // Un `null` explicito vale lo mismo que la clave ausente.
+    let valor = |k: &str| fm.get(k).filter(|v| !v.is_null());
+    match campo {
+        "id" | "titulo" | "creado" => true,
+        "actualizado" => valor("actualizado") != valor("creado"),
+        // `rama` se mide (decision de Carlos, TASK-063b) con el criterio
+        // del PoC de F1-9: distinta de la que deriva la 0.16.
+        "rama" => {
+            let texto = |k: &str| valor(k).and_then(Value::as_str).unwrap_or("None");
+            valor("rama").and_then(Value::as_str)
+                != Some(&format!(
+                    "{}/{}-{}",
+                    texto("tipo"),
+                    texto("id").to_lowercase(),
+                    slug_016(texto("titulo"))
+                ))
+        }
+        _ => match defecto(campo) {
+            Some(Value::Null) => valor(campo).is_some(),
+            Some(d) if d == json!([]) => valor(campo).is_some_and(|v| v != &d),
+            Some(d) => valor(campo) != Some(&d),
+            None => false,
+        },
+    }
+}
+
+/// El uso de los campos: cuantas tareas de formato 1 sacan cada campo de su
+/// defecto, y cuantas se leyeron.
+#[derive(Debug, Clone, PartialEq, Eq, Default)]
+pub struct Uso {
+    pub distintas: BTreeMap<&'static str, usize>,
+    pub leidas: usize,
+}
+
+impl Uso {
+    /// Suma una tarea de formato 1 por el texto YAML de su frontmatter; si
+    /// no se decodifica, no cuenta.
+    pub fn sumar(&mut self, yaml: &str) {
+        let Ok(Value::Object(fm)) =
+            serde_saphyr::from_str_with_options::<Value>(yaml, crate::yaml::opciones())
+        else {
+            return;
+        };
+        self.leidas += 1;
+        for campo in CLAVES_V1 {
+            if distinto(campo, &fm) {
+                *self.distintas.entry(campo).or_default() += 1;
+            }
+        }
+    }
+
+    /// Una accion por campo, en el orden de la 0.16; los campos sin uso
+    /// salen con `distintas=0`.
+    pub fn acciones(&self) -> Vec<Accion> {
+        CLAVES_V1
+            .iter()
+            .map(|c| {
+                Accion::nueva(format!("tareas#{c}"), "uso", "informar")
+                    .con(
+                        "distintas",
+                        self.distintas.get(c).copied().unwrap_or(0).to_string(),
+                    )
+                    .con("de", self.leidas.to_string())
+            })
+            .collect()
+    }
+}
+
+/// Lo que ya cubre la migracion sin 2.0: lo que hace el propio
+/// `actualizar` (ADR F1-12 punto 8; `CAP_POC` del PoC).
+const CAPACIDADES_SIN_2_0: [&str; 2] = ["estado-descartada", "config-formato-2"];
+
+/// Lo que anuncia la 2.0.0 prevista (`CAP_2_0` del PoC).
+const CAPACIDADES_2_0: [&str; 6] = [
+    "estado-descartada",
+    "config-formato-2",
+    "tareas-json",
+    "puertas-en-ci",
+    "cli-2",
+    "roadmap-nativo",
+];
+
+/// Capacidades que leen las carpetas de tareas: sin ellas el proyecto se
+/// rompe al migrar, y su hueco bloquea (`LEEN_CARPETAS` del PoC).
+const LEEN_CARPETAS: [&str; 1] = ["tareas-json"];
+
+/// Un bloque de lineas de un fichero y un texto que tiene que contener
+/// (asi el inventario se comprueba contra el commit, F1-11).
+#[derive(Debug, Clone, Deserialize)]
+#[serde(deny_unknown_fields)]
+pub struct Bloque {
+    pub desde: usize,
+    pub hasta: usize,
+    pub texto: String,
+}
+
+/// El alcance de una practica: el fichero entero o unos bloques.
+#[derive(Debug, Clone, Deserialize)]
+#[serde(untagged)]
+pub enum Alcance {
+    Entero(String),
+    Bloques(Vec<Bloque>),
+}
+
+/// Una practica hecha a mano del inventario (F1-11).
+#[derive(Debug, Clone, Deserialize)]
+#[serde(deny_unknown_fields)]
+pub struct Practica {
+    pub fichero: String,
+    pub alcance: Alcance,
+    pub cubierto_por: String,
+    pub motivo: String,
+    /// Codigo del proyecto que hay que sustituir al retirarlo (una
+    /// funcion; el PoC las detecta con `ast`, aqui se declaran).
+    #[serde(default)]
+    pub sustitucion: bool,
+}
+
+/// Lee el inventario: una lista YAML de practicas. El error es el texto que
+/// da el parser o la validacion.
+pub fn leer_inventario(texto: &str) -> Result<Vec<Practica>, String> {
+    let v: Vec<Practica> = serde_saphyr::from_str_with_options(texto, crate::yaml::opciones())
+        .map_err(|e| e.to_string())?;
+    for p in &v {
+        if !CAPACIDADES_2_0.contains(&p.cubierto_por.as_str()) {
+            return Err(format!(
+                "{}: capacidad desconocida «{}»",
+                p.fichero, p.cubierto_por
+            ));
+        }
+        match &p.alcance {
+            Alcance::Entero(s) if s != "entero" => {
+                return Err(format!("{}: alcance «{s}» (entero o bloques)", p.fichero));
+            }
+            Alcance::Bloques(b)
+                if b.is_empty() || b.iter().any(|b| b.desde == 0 || b.hasta < b.desde) =>
+            {
+                return Err(format!("{}: bloque sin lineas validas", p.fichero));
+            }
+            _ => {}
+        }
+    }
+    Ok(v)
+}
+
+/// La accion de una practica con unas capacidades.
+fn decision(p: &Practica, sustitucion: bool, capacidades: &[&str]) -> &'static str {
+    if capacidades.contains(&p.cubierto_por.as_str()) {
+        if sustitucion {
+            "retirar-con-sustitucion"
+        } else {
+            "retirar"
+        }
+    } else if LEEN_CARPETAS.contains(&p.cubierto_por.as_str()) {
+        "hueco-bloqueante"
+    } else {
+        "hueco"
+    }
+}
+
+/// Espacios seguidos como uno (el PoC compara asi el texto de un bloque).
+fn plano(s: &str) -> String {
+    s.split_whitespace().collect::<Vec<_>>().join(" ")
+}
+
+/// Totales de lo hecho a mano, sin 2.0 y con la 2.0.0 prevista.
+#[derive(Debug, Clone, PartialEq, Eq, Default)]
+pub struct Totales {
+    pub retiran: usize,
+    pub quedan: usize,
+    pub retiran_2_0: usize,
+    pub quedan_2_0: usize,
+    pub huecos_bloqueantes: usize,
+}
+
+/// Las acciones de lo hecho a mano y sus totales. `textos` son los ficheros
+/// de `HEAD` por ruta; `rutas`, todas las del commit (para ver quien carga
+/// un fichero entero). Un fichero que falta o un bloque sin su texto es
+/// error: el inventario no casa con el commit.
+pub fn hecho_a_mano(
+    inventario: &[Practica],
+    textos: &BTreeMap<String, String>,
+) -> Result<(Vec<Accion>, Totales), String> {
+    let mut acciones = Vec::new();
+    let mut t = Totales::default();
+    // Lineas de parche y total por fichero, para el resto propio.
+    let mut por_fichero: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
+    for p in inventario {
+        let Some(fuente) = textos.get(&p.fichero) else {
+            return Err(format!("{}: no esta en el commit", p.fichero));
+        };
+        let fuente = fuente.replace("\r\n", "\n");
+        let lineas: Vec<&str> = fuente.trim_end_matches('\n').split('\n').collect();
+        let total = lineas.len();
+        let (n, donde, sustitucion) = match &p.alcance {
+            Alcance::Entero(_) => {
+                // Un fichero entero que otro de su carpeta nombra lo carga
+                // el proyecto: se retira con sustitucion (`cargado_por`).
+                let carpeta = p.fichero.rsplit_once('/').map_or("", |(c, _)| c);
+                let base = p.fichero.rsplit('/').next().unwrap_or_default();
+                let cargado = textos.iter().any(|(r, s)| {
+                    r != &p.fichero
+                        && r.rsplit_once('/').map_or("", |(c, _)| c) == carpeta
+                        && s.contains(base)
+                });
+                (total, format!("1-{total}"), p.sustitucion || cargado)
+            }
+            Alcance::Bloques(bloques) => {
+                let mut s = BTreeSet::new();
+                let mut donde = Vec::new();
+                for b in bloques {
+                    let trozo = lineas
+                        .get(b.desde - 1..b.hasta.min(total))
+                        .unwrap_or_default();
+                    if b.hasta > total || !plano(&trozo.join(" ")).contains(&plano(&b.texto)) {
+                        return Err(format!(
+                            "{}:{}-{} no contiene «{}»",
+                            p.fichero, b.desde, b.hasta, b.texto
+                        ));
+                    }
+                    s.extend(b.desde..=b.hasta);
+                    donde.push(if b.desde == b.hasta {
+                        b.desde.to_string()
+                    } else {
+                        format!("{}-{}", b.desde, b.hasta)
+                    });
+                }
+                (s.len(), donde.join(","), p.sustitucion)
+            }
+        };
+        let sin = decision(p, sustitucion, &CAPACIDADES_SIN_2_0);
+        let con = decision(p, sustitucion, &CAPACIDADES_2_0);
+        sumar(&mut t, sin, con, n);
+        let e = por_fichero.entry(&p.fichero).or_insert((0, total));
+        e.0 += n;
+        acciones.push(
+            Accion::nueva(format!("{}:{donde}", p.fichero), "hecho-a-mano", sin)
+                .con("con-2.0", con)
+                .con("cubierto-por", p.cubierto_por.clone())
+                .con("lineas", n.to_string())
+                .con("de", total.to_string())
+                .con("motivo", p.motivo.clone()),
+        );
+    }
+    // Lo que no es parche en un fichero partido es del proyecto y se queda.
+    for (fichero, (n, total)) in por_fichero {
+        if n < total {
+            let resto = total - n;
+            sumar(&mut t, "queda-propio", "queda-propio", resto);
+            acciones.push(
+                Accion::nueva(format!("{fichero}:resto"), "hecho-a-mano", "queda-propio")
+                    .con("con-2.0", "queda-propio")
+                    .con("lineas", resto.to_string())
+                    .con("de", total.to_string()),
+            );
+        }
+    }
+    Ok((acciones, t))
+}
+
+fn sumar(t: &mut Totales, sin: &str, con: &str, n: usize) {
+    if sin.starts_with("retirar") {
+        t.retiran += n;
+    } else {
+        t.quedan += n;
+    }
+    if con.starts_with("retirar") {
+        t.retiran_2_0 += n;
+    } else {
+        t.quedan_2_0 += n;
+    }
+    if sin == "hueco-bloqueante" {
+        t.huecos_bloqueantes += n;
+    }
+}
+
+/// Si `c` forma palabra (el `\b` de una expresion regular).
+fn de_palabra(c: Option<char>) -> bool {
+    c.is_some_and(|c| c.is_alphanumeric() || c == '_')
+}
+
+/// Si una linea nombra TaskCode: `taskctl` como palabra, `TaskCode` o
+/// `taskcode` (la busqueda `git grep -E` del PoC).
+fn nombra(linea: &str) -> bool {
+    if linea.contains("TaskCode") || linea.contains("taskcode") {
+        return true;
+    }
+    linea.match_indices("taskctl").any(|(i, m)| {
+        !de_palabra(linea[..i].chars().next_back())
+            && !de_palabra(linea[i + m.len()..].chars().next())
+    })
+}
+
+/// De `textos` (los ficheros fuera de `tareas/`: los filtra quien llama),
+/// los que nombran TaskCode (los que no son texto se saltan, como `git grep
+/// -I`) y sus lineas. Devuelve cuantos son y una accion por cada uno sin
+/// clasificar (ni en el inventario ni la config).
+pub fn sin_clasificar(
+    textos: &BTreeMap<String, String>,
+    clasificados: &BTreeSet<&str>,
+) -> (usize, Vec<Accion>) {
+    let mut nombran = 0;
+    let mut acciones = Vec::new();
+    for (ruta, texto) in textos {
+        if texto.contains('\0') {
+            continue;
+        }
+        let lineas: Vec<usize> = texto
+            .lines()
+            .enumerate()
+            .filter(|(_, l)| nombra(l))
+            .map(|(i, _)| i + 1)
+            .collect();
+        if lineas.is_empty() {
+            continue;
+        }
+        nombran += 1;
+        if clasificados.contains(ruta.as_str()) {
+            continue;
+        }
+        let primeras: Vec<String> = lineas.iter().take(6).map(usize::to_string).collect();
+        acciones.push(
+            Accion::nueva(ruta.clone(), "sin-clasificar", "informar")
+                .con("lineas", lineas.len().to_string())
+                .con("en", primeras.join(",")),
+        );
+    }
+    (nombran, acciones)
+}
+
+#[cfg(test)]
+mod tests {
+    use super::*;
+
+    /// Cada campo de la 0.16 tiene criterio: o un defecto, o uno propio.
+    #[test]
+    fn la_tabla_de_defectos_cubre_las_claves_de_la_016() {
+        let propios = ["id", "titulo", "creado", "actualizado", "rama"];
+        for c in CLAVES_V1 {
+            assert!(
+                defecto(c).is_some() != propios.contains(&c),
+                "{c} sin criterio o con dos"
+            );
+        }
+    }
+
+    #[test]
+    fn nombra_respeta_la_palabra() {
+        assert!(nombra("usa taskctl review"));
+        assert!(nombra("taskctl"));
+        assert!(nombra("la carpeta .taskcode/"));
+        assert!(!nombra("mitaskctl y taskctl_x"));
+    }
+}
diff --git a/crates/tc2/src/tarea/mod.rs b/crates/tc2/src/tarea/mod.rs
index f454b566..1e863912 100644
--- a/crates/tc2/src/tarea/mod.rs
+++ b/crates/tc2/src/tarea/mod.rs
@@ -24,6 +24,7 @@ pub use cuerpo::{
     AUTORREVISION, Autorrevision4d, Cuerpo, FilaTransicion, PAUSA, REANUDAR, Retomada, Seccion,
     Transicion, linea_4d,
 };
+pub(crate) use modelo::CLAVES_V1;
 pub use modelo::{
     ABIERTOS, Asignado, CERRADOS, COMPLEJIDADES, DESCARTADA, EN_CURSO, EN_DISENO, EN_REVISION,
     ESTADOS, Heredado, LOGIN_MAX, PLANIFICADA, PREFIJO_HOTFIX, PREFIJO_LOTE, REGLAS, Rol, Roles,
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-063b/planificacion/brainstorm/peticion-plan-1.md | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-063b/planificacion/plan-final.md                 | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-063b/tarea.md                                    | 9 ++++++++-
 3 files changed, 8 insertions(+), 1 deletion(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/actualizar_proyecto.rs"
````

````
crates/tc2/tests/actualizar_proyecto.rs | 225 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++-
 1 file changed, 224 insertions(+), 1 deletion(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `planificar` (crates/tc2/src/migrar.rs:366) ~ `planificar` (crates/tc2/src/lote/planificar.rs:98), `Planificar` (crates/tc2/src/plan/operacion.rs:109), `clasificar` (crates/tc2/src/plataforma/http.rs:350) y 1 mas
- `leer_opciones` (crates/tc2/src/migrar.rs:422) ~ `leer_opciones` (crates/tc2/src/actualizar_cli.rs:52), `leer_opciones` (crates/tc2/src/desinstalar/mod.rs:57), `leer_opciones` (crates/tc2/src/doctor/mod.rs:403) y 1 mas
- `defecto` (crates/tc2/src/migrar/adopcion.rs:21) ~ `Efecto` (crates/tc2/src/desinstalar/mod.rs:136), `Efecto` (crates/tc2/src/init/mod.rs:123), `Efecto` (crates/tc2/src/lote/paso.rs:74) y 1 mas
- `Uso` (crates/tc2/src/migrar/adopcion.rs:94) ~ `uso` (crates/tc2/src/alta.rs:140), `uso` (crates/tc2/src/ciclo/mod.rs:97), `uso` (crates/tc2/src/git/guardar.rs:220) y 10 mas
- `sumar` (crates/tc2/src/migrar/adopcion.rs:102) ~ `sumas` (crates/distribucion/src/lib.rs:318)
- `Bloque` (crates/tc2/src/migrar/adopcion.rs:155) ~ `bloque` (crates/tc2/src/dato.rs:36), `bloque` (crates/tc2/src/roadmap/mermaid.rs:78), `Bloque` (crates/tc2/src/seleccion/catalogo.rs:120) y 4 mas
- `decision` (crates/tc2/src/migrar/adopcion.rs:211) ~ `Decision` (crates/tc2/src/desinstalar/mod.rs:102), `Decision` (crates/tc2/src/hallazgos/ronda.rs:46), `Decision` (crates/tc2/src/init/mod.rs:86)
- `plano` (crates/tc2/src/migrar/adopcion.rs:226) ~ `plano` (crates/tc2/src/dato.rs:54), `plan_ok` (crates/tc2/src/plan/aprobar.rs:600)
- `de_palabra` (crates/tc2/src/migrar/adopcion.rs:342) ~ `de_palabra` (crates/tc2/src/estimacion/historico.rs:79)
- `nombra` (crates/tc2/src/migrar/adopcion.rs:348) ~ `nombre` (crates/tc2/src/alta.rs:402), `nombre` (crates/tc2/src/auto/fase.rs:24), `nombre` (crates/tc2/src/carril.rs:39) y 56 mas

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `Totales` (crates/tc2/src/migrar/adopcion.rs:232) ~ `FilaDuracion` (crates/tc2/src/estimacion/duracion.rs:34): 100 %
- `Totales` (crates/tc2/src/migrar/adopcion.rs:232) ~ `CierreAceptado` (crates/tc2/src/hallazgos/mod.rs:428): 100 %
- `Totales` (crates/tc2/src/migrar/adopcion.rs:232) ~ `Grupo` (crates/tc2/src/metricas/acierto.rs:193): 100 %

