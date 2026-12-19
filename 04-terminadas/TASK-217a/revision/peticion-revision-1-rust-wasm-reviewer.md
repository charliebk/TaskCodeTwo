# Peticion de revision — TASK-217a (ronda 1)

- Tarea: TASK-217a — tc2 doctor avisa de la 0.23 activa en un proyecto migrado (parte a de TASK-217)
- Rama revisada: feature/task-217-convivencia-de-tc2-y-taskcode-0-23-en-la
- Rama base: develop
- Commit revisado (HEAD): dc5fe1cc628a5dc09256d100a35bd2d12b4d3cc1
- Fecha: 2026-12-18
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-217a (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-217a/tarea.md
- tareas/03-en-revision/TASK-217a/planificacion/
- crates/tc2/src/desinstalar/maquina.rs
- crates/tc2/src/desinstalar/texto.rs
- crates/tc2/src/doctor/legado.rs
- crates/tc2/src/doctor/mod.rs
- crates/tc2/src/doctor/recursos.rs
- crates/tc2/src/inventario.rs
- crates/tc2/tests/doctor.rs

## Commits a revisar (git log develop..HEAD)

````
dc5fe1cc docs(TASK-217a): resultado y autorrevision
2a89bc3c feat(TASK-217a): tc2 doctor avisa de la 0.23 activa en un proyecto de formato 2
c3ad0453 feat(TASK-217a): el inventario da la statusLine efectiva de los settings
143d5005 refactor(TASK-217a): reconocedor de la status line taskctl en desinstalar/texto
721bbd46 chore(TASK-217a): tarea en curso
````

## Diff de tu dominio (7 fichero(s) de 7; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/desinstalar/maquina.rs b/crates/tc2/src/desinstalar/maquina.rs
index 9d00d511..8dbb34f7 100644
--- a/crates/tc2/src/desinstalar/maquina.rs
+++ b/crates/tc2/src/desinstalar/maquina.rs
@@ -8,7 +8,7 @@ use std::path::{Path, PathBuf};
 
 use distribucion::{MARCA_INICIO_PERFIL, STATUS_LINE};
 
-use super::texto::{quitar_bloque, quitar_del_path, quitar_miembro};
+use super::texto::{quitar_bloque, quitar_del_path, quitar_miembro, status_line_de_taskctl};
 use super::{Accion, Contexto, Decision, Efecto, NOMBRE, avisos_de_hooks, orden_borrar, t};
 use crate::contrato::Informe;
 use crate::git::misma_ruta;
@@ -515,7 +515,7 @@ fn claude(
                             ),
                         }
                     } else {
-                        let dueno = if cmd.trim_start().starts_with("taskctl") {
+                        let dueno = if status_line_de_taskctl(cmd) {
                             crate::huella::DUENO_TASKCODE
                         } else {
                             "ajeno"
diff --git a/crates/tc2/src/desinstalar/texto.rs b/crates/tc2/src/desinstalar/texto.rs
index addd36b7..9d153089 100644
--- a/crates/tc2/src/desinstalar/texto.rs
+++ b/crates/tc2/src/desinstalar/texto.rs
@@ -199,6 +199,13 @@ pub fn nombra_tc2(command: &str) -> bool {
         .any(|p| p.eq_ignore_ascii_case("tc2") || p.eq_ignore_ascii_case("tc2.exe"))
 }
 
+/// Si el `command` de una `statusLine` es la de TaskCode 0.16/0.23 (empieza
+/// por `taskctl`). Lo usan `desinstalar --maquina` (para nombrar su dueno) y
+/// `doctor` (hallazgo `legado status-line`, TASK-217a).
+pub fn status_line_de_taskctl(command: &str) -> bool {
+    command.trim_start().starts_with("taskctl")
+}
+
 /// Los `command` de los hooks de un `settings.json` que nombran `tc2`.
 pub fn hooks_con_tc2(v: &serde_json::Value) -> Vec<String> {
     fn recorrer(v: &serde_json::Value, out: &mut Vec<String>) {
@@ -320,6 +327,17 @@ mod tests {
         assert_eq!(hooks_con_tc2(&v), vec!["tc2 estado", "/x/tc2.exe guardar"]);
     }
 
+    /// TASK-217a: la status line de la 0.16/0.23, con o sin espacios
+    /// delante; la de tc2 o una ajena, no.
+    #[test]
+    fn status_line_de_taskctl_reconoce_la_de_taskcode() {
+        assert!(status_line_de_taskctl("taskctl estado --stdin"));
+        assert!(status_line_de_taskctl("  taskctl estado"));
+        assert!(!status_line_de_taskctl("tc2 estado --stdin"));
+        assert!(!status_line_de_taskctl("bash -c taskctl"));
+        assert!(!status_line_de_taskctl(""));
+    }
+
     #[test]
     fn quitar_del_path_inversa_de_add_path_usuario() {
         let exp = |e: &str| e.replace("%LOCALAPPDATA%", r"C:\U\L");
diff --git a/crates/tc2/src/doctor/legado.rs b/crates/tc2/src/doctor/legado.rs
new file mode 100644
index 00000000..8ffff3f5
--- /dev/null
+++ b/crates/tc2/src/doctor/legado.rs
@@ -0,0 +1,147 @@
+//! Hallazgos del area `legado` (TASK-217a): en un proyecto de formato 2, si
+//! TaskCode 0.16/0.23 sigue activa desde Claude Code. Su plugin habilitado
+//! (con la misma precedencia usuario, proyecto, local que Claude Code) corre
+//! sus hooks, y el guardian de merges de la 0.23 bloquea los merges de un
+//! proyecto migrado; su status line `taskctl` se veria en lugar de la de
+//! tc2. Solo lee, con [`crate::inventario::leer`].
+//!
+//! - `legado taskcode-plugin aviso motivo=habilitado clave=<nombre@mk>
+//!   arreglo=...`: poner la clave a `false` en `enabledPlugins` de
+//!   `.claude/settings.json` del proyecto.
+//! - `legado status-line aviso motivo=taskctl ruta=<fichero> arreglo=...`:
+//!   la `statusLine` efectiva es la de `taskctl`.
+//!
+//! Sin carpeta de Claude Code, los dos `no-comprobado`.
+
+use super::{Entorno, Estado, Hallazgo, recursos};
+use crate::desinstalar::texto::status_line_de_taskctl;
+use crate::inventario::{self, Lectura};
+
+/// Area de los hallazgos.
+pub const AREA: &str = "legado";
+
+/// Nombre del plugin de TaskCode 0.16/0.23 (el de `desinstalar --maquina`).
+pub const PLUGIN: &str = "taskcode-plugin";
+
+/// Arreglo del plugin habilitado.
+pub const ARREGLO_PLUGIN: &str = "enabledPlugins-false-en-.claude/settings.json";
+
+/// Arreglo de la status line de `taskctl`.
+pub const ARREGLO_STATUS_LINE: &str = "status-line-de-tc2-en-.claude/settings.json";
+
+/// Los hallazgos `legado` de una lectura del inventario (funcion pura).
+pub fn de_lectura(l: &Lectura) -> Vec<Hallazgo> {
+    let ilegible = |ids: &[&str]| l.ilegibles.iter().any(|i| ids.contains(&i.id.as_str()));
+    let plugin = match l.inventario.plugin(PLUGIN) {
+        Some(p) => Hallazgo::nuevo(AREA, PLUGIN, Estado::Aviso)
+            .motivo("habilitado")
+            .con("clave", p.clave.clone())
+            .arreglo(ARREGLO_PLUGIN),
+        None if ilegible(&["settings", "plugins"]) => {
+            Hallazgo::nuevo(AREA, PLUGIN, Estado::NoComprobado).motivo("ajustes-ilegibles")
+        }
+        None => Hallazgo::nuevo(AREA, PLUGIN, Estado::Ok),
+    };
+    let status = match &l.status_line {
+        Some(s) if status_line_de_taskctl(&s.command) => {
+            Hallazgo::nuevo(AREA, "status-line", Estado::Aviso)
+                .motivo("taskctl")
+                .con("ruta", s.ruta.clone())
+                .arreglo(ARREGLO_STATUS_LINE)
+        }
+        _ if ilegible(&["settings"]) => {
+            Hallazgo::nuevo(AREA, "status-line", Estado::NoComprobado).motivo("ajustes-ilegibles")
+        }
+        _ => Hallazgo::nuevo(AREA, "status-line", Estado::Ok),
+    };
+    vec![plugin, status]
+}
+
+/// Los hallazgos `legado` del proyecto de `e` (solo se llama en uno de
+/// formato 2).
+pub fn comprobar(e: &Entorno<'_>) -> Vec<Hallazgo> {
+    let Some(claude) = e.claude else {
+        return [PLUGIN, "status-line"]
+            .into_iter()
+            .map(|id| {
+                Hallazgo::nuevo(AREA, id, Estado::NoComprobado)
+                    .motivo("sin-carpeta-de-claude")
+                    .arreglo("definir-CLAUDE_CONFIG_DIR-o-HOME")
+            })
+            .collect();
+    };
+    match recursos::raiz(e) {
+        Ok(raiz) => de_lectura(&inventario::leer(Some(claude), &raiz)),
+        Err(i) => [PLUGIN, "status-line"]
+            .into_iter()
+            .map(|id| {
+                Hallazgo::nuevo(AREA, id, Estado::NoComprobado)
+                    .motivo(i.valor("motivo").unwrap_or("sin-raiz").to_owned())
+            })
+            .collect(),
+    }
+}
+
+#[cfg(test)]
+mod tests {
+    use super::*;
+    use crate::inventario::{Incidencia, Inventario, Plugin, StatusLine};
+
+    fn lectura(plugins: &[&str], status: Option<&str>) -> Lectura {
+        Lectura {
+            inventario: Inventario::nuevo(
+                Vec::new(),
+                plugins
+                    .iter()
+                    .map(|n| Plugin {
+                        nombre: (*n).to_owned(),
+                        clave: format!("{n}@mk"),
+                        version: None,
+                        carpeta: None,
+                    })
+                    .collect(),
+            ),
+            status_line: status.map(|c| StatusLine {
+                command: c.to_owned(),
+                ruta: "u/settings.json".to_owned(),
+            }),
+            ..Lectura::default()
+        }
+    }
+
+    fn lineas(l: &Lectura) -> Vec<String> {
+        de_lectura(l).iter().map(Hallazgo::linea).collect()
+    }
+
+    #[test]
+    fn avisa_del_plugin_y_de_la_status_line_de_taskctl() {
+        assert_eq!(
+            lineas(&lectura(
+                &["taskcode-plugin", "taskcodetwo"],
+                Some("taskctl estado --stdin")
+            )),
+            [
+                "legado taskcode-plugin aviso motivo=habilitado clave=taskcode-plugin@mk arreglo=enabledPlugins-false-en-.claude/settings.json",
+                "legado status-line aviso motivo=taskctl ruta=u/settings.json arreglo=status-line-de-tc2-en-.claude/settings.json",
+            ]
+        );
+        assert_eq!(
+            lineas(&lectura(&["taskcodetwo"], Some("tc2 estado --stdin"))),
+            ["legado taskcode-plugin ok", "legado status-line ok"]
+        );
+        // Con los settings ilegibles, no se da por bueno.
+        let mut l = lectura(&[], None);
+        l.ilegibles.push(Incidencia {
+            id: "settings".to_owned(),
+            motivo: "json-invalido",
+            ruta: "x".to_owned(),
+        });
+        assert_eq!(
+            lineas(&l),
+            [
+                "legado taskcode-plugin no-comprobado motivo=ajustes-ilegibles",
+                "legado status-line no-comprobado motivo=ajustes-ilegibles",
+            ]
+        );
+    }
+}
diff --git a/crates/tc2/src/doctor/mod.rs b/crates/tc2/src/doctor/mod.rs
index 47bbaf65..ffa4c3f9 100644
--- a/crates/tc2/src/doctor/mod.rs
+++ b/crates/tc2/src/doctor/mod.rs
@@ -27,6 +27,7 @@
 pub mod capacidades;
 mod entorno;
 mod estado;
+pub mod legado;
 pub mod plataforma;
 pub mod recursos;
 
@@ -55,7 +56,7 @@ pub const ARREGLO_INIT: &str = "tc2-init";
 #[derive(Debug, Clone, PartialEq, Eq)]
 pub struct Hallazgo {
     /// Zona: `entorno`, `estado`, `instalacion`, `proteccion`, `permisos`,
-    /// `check`, `garantia`...
+    /// `check`, `garantia`, `legado`...
     pub area: &'static str,
     /// Que se comprobo dentro de la zona (`git`, `develop`, `G03`...).
     pub id: String,
@@ -376,7 +377,11 @@ pub fn comprobar(e: &Entorno<'_>) -> Result<(Vec<Hallazgo>, Resumen), Informe> {
         ));
     }
     entorno::repo(e.git, e.dir)?;
-    hs.push(entorno::config(e.git, e.dir));
+    let config = entorno::config(e.git, e.dir);
+    // Solo en un proyecto de formato 2: en uno de la 0.16 la 0.23 es la que
+    // debe actuar (TASK-217a).
+    let formato2 = config.estado == Estado::Ok;
+    hs.push(config);
     let (h, commit) = estado::rama(e.git, e.dir);
     hs.extend(h);
     hs.extend(estado::instalacion(e.git, e.dir));
@@ -385,6 +390,9 @@ pub fn comprobar(e: &Entorno<'_>) -> Result<(Vec<Hallazgo>, Resumen), Informe> {
     if e.claude.is_some() {
         hs.push(recursos::agregado(e));
     }
+    if formato2 {
+        hs.extend(legado::comprobar(e));
+    }
     // La hora de la marca, sin `fetch` (D4a de F3-5b: doctor solo lee).
     let sincronizado =
         crate::estado::sincronizado_texto(crate::estado::sincronizado_en(e.git, e.dir));
diff --git a/crates/tc2/src/doctor/recursos.rs b/crates/tc2/src/doctor/recursos.rs
index acb9c35c..fa5360af 100644
--- a/crates/tc2/src/doctor/recursos.rs
+++ b/crates/tc2/src/doctor/recursos.rs
@@ -59,7 +59,7 @@ pub fn hallazgo(x: &Recurso) -> Hallazgo {
 
 /// La raiz del worktree desde el que se lanza (donde esta `.claude/` del
 /// proyecto). Fuera de un repo, el rechazo de `doctor`.
-fn raiz(e: &Entorno<'_>) -> Result<PathBuf, Informe> {
+pub(super) fn raiz(e: &Entorno<'_>) -> Result<PathBuf, Informe> {
     entorno::repo(e.git, e.dir)?;
     let s = correr(
         e.git,
diff --git a/crates/tc2/src/inventario.rs b/crates/tc2/src/inventario.rs
index e67ca6e0..9a51af07 100644
--- a/crates/tc2/src/inventario.rs
+++ b/crates/tc2/src/inventario.rs
@@ -263,6 +263,18 @@ pub struct Lectura {
     /// nivel conveniente de F1-14): `.claude.json`, `.mcp.json` del proyecto y
     /// de cada plugin habilitado.
     pub mcp: BTreeSet<String>,
+    /// `statusLine` efectiva de los settings (usuario, proyecto, local; gana
+    /// la ultima). `None` si ninguno la tiene o sin carpeta de Claude Code.
+    pub status_line: Option<StatusLine>,
+}
+
+/// Una `statusLine` de los settings de Claude Code.
+#[derive(Debug, Clone, PartialEq, Eq)]
+pub struct StatusLine {
+    /// Su `command` (vacio si no es texto o no hay).
+    pub command: String,
+    /// Fichero de settings del que sale.
+    pub ruta: String,
 }
 
 /// Lo que se va acumulando al leer.
@@ -535,19 +547,23 @@ fn servidores_mcp(v: &Value, a: &mut Acumulado) {
     }
 }
 
-/// Lo que dicen los settings sobre los plugins.
+/// Lo que dicen los settings sobre los plugins y la status line.
 struct Ajustes {
     /// `enabledPlugins` de los tres ficheros, el ultimo gana.
     habilitados: BTreeMap<String, bool>,
     /// `syncClaudeAiPlugins` del usuario (por defecto `true`).
     sincronizar: bool,
+    /// `statusLine` efectiva: la del ultimo fichero que la tiene.
+    status_line: Option<StatusLine>,
 }
 
-/// `enabledPlugins` de los tres ficheros de settings (el ultimo gana) y
-/// `syncClaudeAiPlugins` de los del usuario.
+/// `enabledPlugins` de los tres ficheros de settings (el ultimo gana),
+/// `syncClaudeAiPlugins` de los del usuario y la `statusLine` efectiva
+/// (usuario, proyecto, local; gana la ultima).
 fn ajustes(dir_claude: &Path, raiz: &Path, a: &mut Acumulado) -> Ajustes {
     let mut m = BTreeMap::new();
     let mut sincronizar = true;
+    let mut status_line = None;
     let claude = raiz.join(".claude");
     for (i, p) in [
         dir_claude.join("settings.json"),
@@ -570,10 +586,21 @@ fn ajustes(dir_claude: &Path, raiz: &Path, a: &mut Acumulado) -> Ajustes {
         if i == 0 && v.get("syncClaudeAiPlugins").and_then(Value::as_bool) == Some(false) {
             sincronizar = false;
         }
+        if let Some(sl) = v.get("statusLine") {
+            status_line = Some(StatusLine {
+                command: sl
+                    .get("command")
+                    .and_then(Value::as_str)
+                    .unwrap_or_default()
+                    .to_owned(),
+                ruta: t(p),
+            });
+        }
     }
     Ajustes {
         habilitados: m,
         sincronizar,
+        status_line,
     }
 }
 
@@ -897,8 +924,10 @@ fn ruta_claude_json(dir_claude: &Path) -> PathBuf {
 /// lee.
 pub fn leer(dir_claude: Option<&Path>, raiz: &Path) -> Lectura {
     let mut a = Acumulado::default();
+    let mut status_line = None;
     if let Some(d) = dir_claude {
         let ajustes = ajustes(d, raiz, &mut a);
+        status_line.clone_from(&ajustes.status_line);
         leer_plugins(d, raiz, &ajustes, &mut a);
         // Despues de los instalados: un sincronizado cede ante otro origen
         // con el mismo nombre (doc «Plugin loading reference», Name
@@ -942,6 +971,7 @@ pub fn leer(dir_claude: Option<&Path>, raiz: &Path) -> Lectura {
         ilegibles: a.ilegibles,
         avisos: a.avisos,
         mcp: a.mcp,
+        status_line,
     }
 }
 
@@ -1613,4 +1643,75 @@ mod tests {
         assert_eq!(nombre_del_frontmatter(&c).as_deref(), Some("grande"));
         Ok(())
     }
+
+    /// TASK-217a: `true` del usuario y `false` del `.claude/settings.json`
+    /// del proyecto deja `taskcode-plugin` fuera de `plugins()`; la
+    /// `statusLine` efectiva es la del ultimo fichero que la tiene (usuario,
+    /// proyecto, local).
+    #[test]
+    fn el_proyecto_apaga_el_plugin_y_gana_su_status_line() -> std::io::Result<()> {
+        let m = Tmp::nueva("legado")?;
+        let claude = m.0.join("claude");
+        let raiz = m.0.join("proyecto");
+        let cache = m.0.join("cache").join("tc");
+        m.escribir(
+            "cache/tc/.claude-plugin/plugin.json",
+            r#"{"name": "taskcode-plugin"}"#,
+        );
+        let instalados = serde_json::json!({"version": 2, "plugins": {
+            "taskcode-plugin@mk": [{"scope": "user", "installPath": cache}]
+        }});
+        m.escribir(
+            "claude/plugins/installed_plugins.json",
+            &instalados.to_string(),
+        );
+        m.escribir(
+            "claude/settings.json",
+            r#"{"enabledPlugins": {"taskcode-plugin@mk": true}, "statusLine": {"type": "command", "command": "taskctl estado --stdin"}}"#,
+        );
+        let nombres = |l: &Lectura| -> Vec<String> {
+            l.inventario
+                .plugins()
+                .iter()
+                .map(|p| p.nombre.clone())
+                .collect()
+        };
+        // Solo el usuario: habilitado y su status line.
+        let l = leer(Some(&claude), &raiz);
+        assert_eq!(nombres(&l), ["taskcode-plugin"]);
+        assert_eq!(
+            l.status_line,
+            Some(StatusLine {
+                command: "taskctl estado --stdin".to_owned(),
+                ruta: t(&claude.join("settings.json")),
+            })
+        );
+        // El proyecto lo apaga y pone la suya.
+        m.escribir(
+            "proyecto/.claude/settings.json",
+            r#"{"enabledPlugins": {"taskcode-plugin@mk": false}, "statusLine": {"type": "command", "command": "tc2 estado --stdin"}}"#,
+        );
+        let l = leer(Some(&claude), &raiz);
+        assert!(nombres(&l).is_empty(), "{:?}", nombres(&l));
+        assert_eq!(
+            l.status_line.as_ref().map(|s| s.command.as_str()),
+            Some("tc2 estado --stdin")
+        );
+        // El local gana al proyecto.
+        m.escribir(
+            "proyecto/.claude/settings.local.json",
+            r#"{"statusLine": {"type": "command", "command": "taskctl x"}}"#,
+        );
+        let l = leer(Some(&claude), &raiz);
+        assert_eq!(
+            l.status_line.map(|s| (s.command, s.ruta)),
+            Some((
+                "taskctl x".to_owned(),
+                t(&raiz.join(".claude").join("settings.local.json"))
+            ))
+        );
+        // Sin carpeta de Claude Code no se lee ninguna.
+        assert_eq!(leer(None, &raiz).status_line, None);
+        Ok(())
+    }
 }
````

## Excluido del diff (4 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-217a/tarea.md                                                           | 53 -----------------------------------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-217a/planificacion/brainstorm/peticion-unificador-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-217a/planificacion/plan-final.md                       |  0
 tareas/02-en-curso/TASK-217a/tarea.md                                                            | 74 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 4 files changed, 74 insertions(+), 53 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/doctor.rs"
````

````
crates/tc2/tests/doctor.rs | 116 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 1 file changed, 116 insertions(+)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `comprobar` (crates/tc2/src/doctor/legado.rs:62) ~ `comprobar` (crates/tc2/src/config/validar.rs:236), `comprobar` (crates/tc2/src/doctor/mod.rs:355), `comprobar` (crates/tc2/src/doctor/plataforma.rs:244) y 2 mas
- `lectura` (crates/tc2/src/doctor/legado.rs:90) ~ `Lectura` (crates/tc2/src/inventario.rs:254), `Lectura` (crates/tc2/src/progreso/fichero.rs:158), `Lectura` (crates/tc2/src/roadmap/mod.rs:454) y 2 mas
- `lineas` (crates/tc2/src/doctor/legado.rs:112) ~ `linea` (crates/tc2/src/auto/mod.rs:112), `linea` (crates/tc2/src/ciclo/modelos.rs:153), `linea` (crates/tc2/src/contrato.rs:153) y 21 mas
- `raiz` (crates/tc2/src/doctor/recursos.rs:62) ~ `raiz` (crates/tc2/src/estimacion/historico.rs:490), `raiz` (crates/tc2/src/migrar/historia.rs:385), `raiz` (crates/tc2/tests/agente_git/mod.rs:54)
- `StatusLine` (crates/tc2/src/inventario.rs:273) ~ `status_line` (crates/tc2/src/init/inventario.rs:421)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `status_line_de_taskctl_reconoce_la_de_taskcode` (crates/tc2/src/desinstalar/texto.rs:333) ~ `contencion_frente_a_denegacion` (crates/tc2/src/git/remoto.rs:716): 100 %

