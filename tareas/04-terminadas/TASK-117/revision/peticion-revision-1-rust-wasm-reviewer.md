# Peticion de revision — TASK-117 (ronda 1)

- Tarea: TASK-117 — Seguimiento de F2-14: menores aceptados de tc2 desinstalar
- Rama revisada: fix/task-117-seguimiento-de-f2-14-menores-aceptados-d
- Rama base: develop
- Commit revisado (HEAD): f2096f0457de8f5abe273ddf56e0d748b7d2db62
- Fecha: 2026-11-29
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-117 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-117/tarea.md
- tareas/03-en-revision/TASK-117/planificacion/
- crates/tc2/src/desinstalar/maquina.rs
- crates/tc2/src/desinstalar/mod.rs
- crates/tc2/src/desinstalar/proyecto.rs
- crates/tc2/src/init/aplicar.rs
- crates/tc2/src/instalacion.rs
- crates/tc2/src/inventario.rs
- crates/tc2/src/plan_dato.rs
- crates/tc2/tests/comun/mod.rs
- crates/tc2/tests/desinstalar.rs
- crates/tc2/tests/init.rs

## Commits a revisar (git log develop..HEAD)

````
f2096f0 fix(TASK-117): resultado y autorrevision
2da1200 fix(TASK-117): menores aceptados de tc2 desinstalar (F2-14)
b94a6c6 chore(TASK-117): tarea en curso
````

## Diff de tu dominio (10 fichero(s) de 11; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/desinstalar/maquina.rs b/crates/tc2/src/desinstalar/maquina.rs
index db7ff2f..c6ca766 100644
--- a/crates/tc2/src/desinstalar/maquina.rs
+++ b/crates/tc2/src/desinstalar/maquina.rs
@@ -89,11 +89,14 @@ pub(super) fn plan(c: &Contexto<'_>, v: &mut Vec<Accion>) -> Result<(), Informe>
         // Solo es nuestro si es este `tc2`, si esta en la carpeta propia de
         // Windows o si dice ser `tc2` (`version --json`). Un enlace a otra
         // cosa o una herramienta ajena llamada `tc2` se quedan.
-        let hay_bin = bin.is_file() && (es_exe || e.dir_propio(&dir) || es_tc2(&bin));
-        if bin.is_file() && !hay_bin {
-            v.push(
-                Accion::nueva(t(&bin), "binario", "ajeno", Decision::Conserva).motivo("no-es-tc2"),
-            );
+        let ajeno = if !bin.is_file() || es_exe || e.dir_propio(&dir) {
+            None
+        } else {
+            es_tc2(&bin).motivo_de_ajeno()
+        };
+        let hay_bin = bin.is_file() && ajeno.is_none();
+        if let Some(motivo) = ajeno {
+            v.push(Accion::nueva(t(&bin), "binario", "ajeno", Decision::Conserva).motivo(motivo));
         }
         let en_uso = hay_bin
             && windows
@@ -219,7 +222,7 @@ pub(super) fn plan(c: &Contexto<'_>, v: &mut Vec<Accion>) -> Result<(), Informe>
         match e.modo() {
             Modo::Plugin => {
                 let orden = plugins.first().map_or_else(
-                    || "claude plugin uninstall 'taskcodetwo'".to_owned(),
+                    || format!("claude plugin uninstall {}", crate::huella::NOMBRE),
                     Clone::clone,
                 );
                 v.push(
@@ -355,21 +358,52 @@ pub(super) fn plan(c: &Contexto<'_>, v: &mut Vec<Accion>) -> Result<(), Informe>
 /// Tiempo maximo de `<binario> version --json` al comprobar si es `tc2`.
 const ESPERA_VERSION: std::time::Duration = std::time::Duration::from_secs(10);
 
+/// Lo que se sabe de un binario llamado `tc2` tras ejecutar su
+/// `version --json`.
+#[derive(Debug, Clone, Copy, PartialEq, Eq)]
+enum Veredicto {
+    /// Responde como `tc2`.
+    Tc2,
+    /// Arranca (o se pasa del plazo, o es un enlace) y no es `tc2`.
+    Otro,
+    /// No se puede ejecutar.
+    NoArranca,
+}
+
+impl Veredicto {
+    /// Motivo de la linea `ajeno`, o `None` si es `tc2`.
+    fn motivo_de_ajeno(self) -> Option<&'static str> {
+        match self {
+            Self::Tc2 => None,
+            Self::Otro => Some("no-es-tc2"),
+            Self::NoArranca => Some("no-arranca"),
+        }
+    }
+}
+
 /// Si `bin` es un `tc2`: no es un enlace simbolico y responde a
 /// `version --json` con su version y su protocolo (ADR F1-14, punto 5).
-fn es_tc2(bin: &Path) -> bool {
+/// Se ejecuta tambien con `--simular` (`docs/distribucion/instalar.md`).
+fn es_tc2(bin: &Path) -> Veredicto {
     if std::fs::symlink_metadata(bin).is_ok_and(|m| m.file_type().is_symlink()) {
-        return false;
+        return Veredicto::Otro;
     }
     let mut cmd = std::process::Command::new(bin);
     cmd.args(["version", "--json"]);
-    let Ok(Some(o)) = crate::actualizar_cli::ejecutar_con_limite(cmd, ESPERA_VERSION) else {
-        return false;
+    let o = match crate::actualizar_cli::ejecutar_con_limite(cmd, ESPERA_VERSION) {
+        Err(_) => return Veredicto::NoArranca,
+        Ok(None) => return Veredicto::Otro,
+        Ok(Some(o)) => o,
     };
     let v: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap_or_default();
-    o.status.success()
+    if o.status.success()
         && v.get("version").is_some_and(serde_json::Value::is_string)
         && v.get("protocolo").is_some_and(serde_json::Value::is_u64)
+    {
+        Veredicto::Tc2
+    } else {
+        Veredicto::Otro
+    }
 }
 
 /// `plugins/installed_plugins.json` de Claude Code (solo lectura), si esta
@@ -400,7 +434,8 @@ fn seguro(t: &str) -> bool {
 
 /// Ordenes `claude plugin uninstall` del plugin de la 2.0, una por scope en
 /// que este instalado. Una clave o un scope con otros caracteres no se pone
-/// en una orden; la clave va entre comillas simples.
+/// en una orden; asi, sin comillas, la orden vale igual en cmd.exe,
+/// PowerShell y `sh`.
 fn plugins(instalados: Option<&serde_json::Value>) -> Vec<String> {
     let mut ordenes = Vec::new();
     let Some(m) = instalados
@@ -423,10 +458,10 @@ fn plugins(instalados: Option<&serde_json::Value>) -> Vec<String> {
             })
             .unwrap_or_default();
         if scopes.is_empty() {
-            ordenes.push(format!("claude plugin uninstall '{clave}'"));
+            ordenes.push(format!("claude plugin uninstall {clave}"));
         }
         for s in scopes {
-            ordenes.push(format!("claude plugin uninstall '{clave}' --scope {s}"));
+            ordenes.push(format!("claude plugin uninstall {clave} --scope {s}"));
         }
     }
     ordenes
@@ -529,3 +564,37 @@ fn claude(
     }
     Ok(())
 }
+
+#[cfg(test)]
+mod tests {
+    use super::*;
+
+    /// TASK-117: las ordenes de `claude plugin uninstall` no llevan comillas
+    /// ni nada que un shell interprete, asi que valen igual en cmd.exe,
+    /// PowerShell y `sh`; con scope y sin el.
+    #[test]
+    fn ordenes_de_plugin_sin_comillas_ni_metacaracteres() {
+        let instalados = serde_json::json!({"plugins": {
+            "taskcodetwo@m": [{"scope": "user"}, {"scope": "project"}],
+            "taskcodetwo@otro": [],
+            "taskcodetwo@m;rm -rf": [{"scope": "user"}],
+            "taskcodetwo@x": [{"scope": "user'"}],
+        }});
+        let ordenes = plugins(Some(&instalados));
+        assert_eq!(
+            ordenes,
+            vec![
+                "claude plugin uninstall taskcodetwo@m --scope user",
+                "claude plugin uninstall taskcodetwo@m --scope project",
+                "claude plugin uninstall taskcodetwo@otro",
+                "claude plugin uninstall taskcodetwo@x",
+            ]
+        );
+        for o in &ordenes {
+            assert!(
+                !o.contains(['\'', '"', '%', '^', '&', '|', ';', '$']),
+                "{o}"
+            );
+        }
+    }
+}
diff --git a/crates/tc2/src/desinstalar/mod.rs b/crates/tc2/src/desinstalar/mod.rs
index 5b51cd0..7d39d31 100644
--- a/crates/tc2/src/desinstalar/mod.rs
+++ b/crates/tc2/src/desinstalar/mod.rs
@@ -288,9 +288,10 @@ impl Hecho {
     }
 }
 
-/// Orden `rm` para la persona, segun el sistema.
+/// Orden `rm` para la persona, segun el sistema (tambien el separador de la
+/// ruta).
 pub(crate) fn orden_borrar(sistema: Sistema, ruta: &Path) -> String {
-    let r = ruta.display().to_string();
+    let r = sistema.ruta(ruta);
     match sistema {
         Sistema::Windows => format!(
             "Remove-Item -LiteralPath {} -Recurse -Force",
@@ -599,9 +600,11 @@ mod tests {
             "rm -rf '/a'\\''b'"
         );
         // TASK-152 (MEN-1 de la revision 1): la rama de PowerShell dobla la `'`.
+        // TASK-117: y la ruta va con el separador de Windows, en cualquier
+        // anfitrion; la de Unix queda tal cual (arriba).
         assert_eq!(
             orden_borrar(Sistema::Windows, Path::new("C:/a'b")),
-            "Remove-Item -LiteralPath 'C:/a''b' -Recurse -Force"
+            r"Remove-Item -LiteralPath 'C:\a''b' -Recurse -Force"
         );
     }
 }
diff --git a/crates/tc2/src/desinstalar/proyecto.rs b/crates/tc2/src/desinstalar/proyecto.rs
index 3624c5d..d5c3e49 100644
--- a/crates/tc2/src/desinstalar/proyecto.rs
+++ b/crates/tc2/src/desinstalar/proyecto.rs
@@ -6,7 +6,9 @@
 use std::path::{Path, PathBuf};
 use std::time::Duration;
 
-use super::{Accion, Contexto, Decision, Efecto, NOMBRE, Opciones, avisos_de_hooks, t};
+use super::{
+    Accion, Contexto, Decision, Efecto, NOMBRE, Opciones, avisos_de_hooks, orden_borrar, t,
+};
 use crate::contrato::{Informe, Resultado};
 use crate::estado::Cerrojo;
 use crate::git::estado::dir_comun;
@@ -262,16 +264,24 @@ pub(super) fn plan(op: &Opciones, c: &Contexto<'_>, v: &mut Vec<Accion>) -> Resu
     let config = principal.join(crate::config::RUTA);
     let mut de_la_016 = false;
     if let Some(bytes) = opcional(NOMBRE, &config)? {
-        let de_la_2 = match crate::config::leer(&String::from_utf8_lossy(&bytes)) {
-            Ok(_) => true,
-            Err(e) => matches!(
-                e.motivo,
-                crate::config::Motivo::ConfigInvalida | crate::config::Motivo::FormatoNuevo
-            ),
-        };
+        use crate::config::Motivo;
+        let motivo = crate::config::leer(&String::from_utf8_lossy(&bytes))
+            .err()
+            .map(|e| e.motivo);
+        let de_la_2 = matches!(
+            motivo,
+            None | Some(Motivo::ConfigInvalida | Motivo::FormatoNuevo)
+        );
         de_la_016 = !de_la_2;
         v.push(match (de_la_2, op.config) {
             (false, _) => Accion::nueva(t(&config), "config", "taskcode-016", Decision::Conserva),
+            // Con el esquema roto puede ser una config a medio editar: no se
+            // borra sin que la persona lo vea; se le da la orden (TASK-117).
+            (true, true) if motivo == Some(Motivo::ConfigInvalida) => {
+                Accion::nueva(t(&config), "config", "taskcodetwo", Decision::Persona)
+                    .motivo("config-invalida")
+                    .orden(orden_borrar(c.entorno.sistema, &config))
+            }
             (true, true) => {
                 Accion::con_efecto(t(&config), "config", Efecto::Fichero(config.clone()))
             }
diff --git a/crates/tc2/src/init/aplicar.rs b/crates/tc2/src/init/aplicar.rs
index 4cc7e9c..b155a51 100644
--- a/crates/tc2/src/init/aplicar.rs
+++ b/crates/tc2/src/init/aplicar.rs
@@ -16,7 +16,7 @@ use crate::huella::LINEAS_EXCLUDE;
 use crate::i18n::Mensaje;
 use crate::i18n::catalogo::comun::CAMBIO_DESDE_EL_PLAN;
 use crate::i18n::catalogo::init as txt;
-use crate::plan_dato::externo;
+use crate::plan_dato::{externo, t};
 use crate::plataforma::puertas::{APLICAR_PUERTAS, Origenes, modelo};
 
 /// Mensaje del commit raiz de `main` y `develop`.
@@ -78,7 +78,7 @@ fn escribir_nuevo(ruta: &Path, contenido: &str) -> Result<(), Mensaje> {
         .open(ruta)
         .map_err(|e| {
             if e.kind() == std::io::ErrorKind::AlreadyExists {
-                Mensaje::nuevo(&CAMBIO_DESDE_EL_PLAN).con("ruta", ruta.display().to_string())
+                Mensaje::nuevo(&CAMBIO_DESDE_EL_PLAN).con("ruta", t(ruta))
             } else {
                 externo(e)
             }
diff --git a/crates/tc2/src/instalacion.rs b/crates/tc2/src/instalacion.rs
index 9f63be4..463cef6 100644
--- a/crates/tc2/src/instalacion.rs
+++ b/crates/tc2/src/instalacion.rs
@@ -131,6 +131,17 @@ impl Sistema {
         }
     }
 
+    /// Ruta como texto con un solo separador, el de este sistema: en Windows,
+    /// `/` pasa a `\`; en Unix `\` es valido dentro de un nombre y no se toca
+    /// (TASK-117).
+    pub fn ruta(self, p: &Path) -> String {
+        let s = p.display().to_string();
+        match self {
+            Self::Windows => s.replace('/', "\\"),
+            Self::Mac | Self::Linux => s,
+        }
+    }
+
     /// Argumento entrecomillado para el shell de la persona: una ruta con
     /// espacios, `;` o `'` no parte la orden ni ejecuta nada. Comillas
     /// simples en los dos, que no expanden nada; dentro, la `'` se escribe
diff --git a/crates/tc2/src/inventario.rs b/crates/tc2/src/inventario.rs
index 7fba954..e67ca6e 100644
--- a/crates/tc2/src/inventario.rs
+++ b/crates/tc2/src/inventario.rs
@@ -39,6 +39,7 @@ use std::path::{Path, PathBuf};
 use serde_json::Value;
 
 use crate::contrato::cadena_json;
+use crate::plan_dato::t;
 
 /// Agentes integrados de Claude Code que siempre estan.
 pub const INTEGRADOS: [&str; 1] = ["general-purpose"];
@@ -274,10 +275,6 @@ struct Acumulado {
     mcp: BTreeSet<String>,
 }
 
-fn t(p: &Path) -> String {
-    p.display().to_string()
-}
-
 /// Ruta de `installed_plugins.json` en la carpeta de Claude Code.
 pub fn ruta_instalados(dir_claude: &Path) -> PathBuf {
     INSTALADOS
diff --git a/crates/tc2/src/plan_dato.rs b/crates/tc2/src/plan_dato.rs
index 390a33d..2b043da 100644
--- a/crates/tc2/src/plan_dato.rs
+++ b/crates/tc2/src/plan_dato.rs
@@ -189,9 +189,10 @@ pub(crate) fn externo(e: impl std::fmt::Display) -> Mensaje {
     Mensaje::externo(e.to_string())
 }
 
-/// Ruta como texto para la linea.
+/// Ruta como texto para la linea, con un solo separador: el del sistema en
+/// que corre `tc2` ([`Sistema::ruta`]).
 pub(crate) fn t(p: &Path) -> String {
-    p.display().to_string()
+    crate::instalacion::Sistema::actual().ruta(p)
 }
 
 #[cfg(test)]
````

## Excluido del diff (4 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-117/tarea.md                                                     |  48 -----------------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-117/planificacion/brainstorm/peticion-plan-1.md |   0
 tareas/{01-en-diseno => 02-en-curso}/TASK-117/planificacion/plan-final.md                 |   0
 tareas/02-en-curso/TASK-117/tarea.md                                                      | 139 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 4 files changed, 139 insertions(+), 48 deletions(-)
````

## Tests del diff (3 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/comun/mod.rs" ":(literal)crates/tc2/tests/desinstalar.rs" ":(literal)crates/tc2/tests/init.rs"
````

````
crates/tc2/tests/comun/mod.rs   |   6 +++++-
 crates/tc2/tests/desinstalar.rs | 168 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++-----
 crates/tc2/tests/init.rs        |   2 ++
 3 files changed, 170 insertions(+), 6 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `Veredicto` (crates/tc2/src/desinstalar/maquina.rs:364) ~ `Veredicto` (crates/tc2/src/hallazgos/mod.rs:1385), `veredicto` (crates/tc2/src/hallazgos/mod.rs:1486), `veredicto` (crates/tc2/src/hallazgos/orden.rs:340) y 1 mas
- `ruta` (crates/tc2/src/instalacion.rs:137) ~ `ruta` (crates/tc2/src/estado/frescura.rs:205), `ruta` (crates/tc2/src/hallazgos/orden.rs:128), `ruta` (crates/tc2/src/identidad.rs:221) y 5 mas

