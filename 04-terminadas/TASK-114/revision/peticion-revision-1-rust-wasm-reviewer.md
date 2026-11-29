# Peticion de revision — TASK-114 (ronda 1)

- Tarea: TASK-114 — F2-12b Lanzador del plugin que fija la version del CLI
- Rama revisada: feature/task-114-f2-12b-lanzador-del-plugin-que-fija-la-v
- Rama base: develop
- Commit revisado (HEAD): 68c163bd8a991a72c346bd3d964eabdfea5797d2
- Fecha: 2026-11-29
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-114 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-114/tarea.md
- tareas/03-en-revision/TASK-114/planificacion/
- crates/tc2/src/grafo.rs
- crates/tc2/src/i18n/catalogo/actualizar.rs
- crates/tc2/src/inventario.rs
- crates/tc2/src/lib.rs
- crates/tc2/src/plataforma/github.rs
- crates/tc2/src/version.rs
- crates/tc2/tests/init.rs
- crates/tc2/tests/soporte.rs
- xtask/src/instaladores.rs
- xtask/src/lanzadores.rs
- xtask/src/main.rs
- xtask/src/workflows.rs

## Commits a revisar (git log develop..HEAD)

````
68c163b chore(TASK-114): resultado y autorrevision
3a3c235 feat(TASK-114): git_en_fija_locale_y_prompt con un echo por variable
1ff571e feat(TASK-114): git_en_fija_locale_y_prompt con printf, que en macOS printenv solo admite un nombre
1b0401c feat(TASK-114): dos tests previos que fallaban en la CI de Linux y macOS
0819840 feat(TASK-114): http_mock fuera de mod tests en github.rs para cargo fmt en Linux y macOS
164c25d feat(TASK-114): toolsaweb fuera de mod tests para que cargo fmt la encuentre en Linux y macOS
9c754ca feat(TASK-114): job lanzador-ensayo en release.yml para Windows, macOS y Linux
237a879 feat(TASK-114): tests de xtask de los lanzadores del plugin
14efe17 feat(TASK-114): lanzadores tc2.cmd y tc2.ps1 del plugin para Windows
3e66107 feat(TASK-114): lanzador sh del plugin que ejecuta el tc2 de cli.lock
7ce8d19 feat(TASK-114): la regla de TC2_BASE_URL de los instaladores en una funcion
57d68a6 feat(TASK-114): los instaladores fallan si el sha256 no son 64 hex
2bc6bd5 feat(TASK-114): compatible da el arreglo segun la direccion y quien gestiona tc2 (D1)
7605c81 chore(TASK-114): tarea en curso
````

## Diff de tu dominio (12 fichero(s) de 20; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/grafo.rs b/crates/tc2/src/grafo.rs
index 51fd30d..10ea66d 100644
--- a/crates/tc2/src/grafo.rs
+++ b/crates/tc2/src/grafo.rs
@@ -343,6 +343,16 @@ pub fn en_marcha(o: &Orden, nodos: &[Nodo]) -> Vec<String> {
         .collect()
 }
 
+/// Instantanea de ToolsaWeb (D1): el lector de `tareas.tsv` de los tests de
+/// integracion, el mismo fichero (4D-91). En ese commit
+/// `grafo-tareas.py --comprobar` sale 0. Fuera de `mod tests`: alli la ruta
+/// pasaria por `src/grafo/tests/`, que no existe, y en Linux y macOS
+/// `cargo fmt` no la resuelve (TASK-114).
+#[cfg(test)]
+#[path = "../tests/comun/toolsaweb.rs"]
+#[allow(dead_code, clippy::panic)]
+mod toolsaweb;
+
 #[cfg(test)]
 mod tests {
     use super::*;
@@ -599,13 +609,7 @@ mod tests {
         assert_eq!(Nodo::de(&d2).estado(), Some("en-curso"));
     }
 
-    /// Instantanea de ToolsaWeb (D1): el lector de `tareas.tsv` de los tests
-    /// de integracion, el mismo fichero (4D-91). En ese commit
-    /// `grafo-tareas.py --comprobar` sale 0.
-    #[path = "../../../tests/comun/toolsaweb.rs"]
-    #[allow(dead_code, clippy::panic)]
-    mod toolsaweb;
-    use toolsaweb::{TW_ESPERADO, TW_HITOS, TW_TAREAS};
+    use super::toolsaweb::{self, TW_ESPERADO, TW_HITOS, TW_TAREAS};
 
     /// Los nodos de las filas de `tareas.tsv`.
     fn nodos_tsv(tsv: &str) -> Vec<Nodo> {
diff --git a/crates/tc2/src/i18n/catalogo/actualizar.rs b/crates/tc2/src/i18n/catalogo/actualizar.rs
index 02726e9..923b0d7 100644
--- a/crates/tc2/src/i18n/catalogo/actualizar.rs
+++ b/crates/tc2/src/i18n/catalogo/actualizar.rs
@@ -22,6 +22,14 @@ crate::i18n::textos! {
         es: "este tc2 habla el protocolo {protocolo} y se pide {rango}: motivo=protocolo-incompatible arreglo=\"tc2 actualizar --cli\"",
         en: "this tc2 speaks protocol {protocolo} and {rango} is required: motivo=protocolo-incompatible arreglo=\"tc2 actualizar --cli\"",
     }
+    PROTOCOLO_INCOMPATIBLE_PLUGIN {
+        es: "este tc2 habla el protocolo {protocolo} y el plugin pide {rango}: motivo=protocolo-incompatible arreglo=\"actualiza el plugin taskcodetwo con /plugin en Claude Code\"",
+        en: "this tc2 speaks protocol {protocolo} and the plugin requires {rango}: motivo=protocolo-incompatible arreglo=\"update the taskcodetwo plugin with /plugin in Claude Code\"",
+    }
+    PROTOCOLO_INCOMPATIBLE_GESTOR {
+        es: "este tc2 habla el protocolo {protocolo} y se pide {rango}; lo ha instalado {gestor}: motivo=protocolo-incompatible arreglo=\"actualiza tc2 con {gestor}\"",
+        en: "this tc2 speaks protocol {protocolo} and {rango} is required; it was installed by {gestor}: motivo=protocolo-incompatible arreglo=\"update tc2 with {gestor}\"",
+    }
     USO_ACTUALIZAR {
         es: "uso: actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json] (actualizar un proyecto, sin --cli, llega con F9-2)",
         en: "usage: actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json] (updating a project, without --cli, comes with F9-2)",
diff --git a/crates/tc2/src/inventario.rs b/crates/tc2/src/inventario.rs
index 60487e7..7fba954 100644
--- a/crates/tc2/src/inventario.rs
+++ b/crates/tc2/src/inventario.rs
@@ -1455,6 +1455,10 @@ mod tests {
     /// H2 (ronda 1): un nombre de carpeta o fichero que no es UTF-8 es una
     /// incidencia `nombre-no-utf8`, no un descarte silencioso.
     #[test]
+    #[cfg_attr(
+        target_os = "macos",
+        ignore = "APFS no admite nombres que no son UTF-8: no se puede crear el caso"
+    )]
     fn nombre_no_utf8_es_incidencia() -> std::io::Result<()> {
         let m = Tmp::nueva("h2-utf8")?;
         let claude = m.0.join("claude");
diff --git a/crates/tc2/src/lib.rs b/crates/tc2/src/lib.rs
index 6d8822e..1f8a9df 100644
--- a/crates/tc2/src/lib.rs
+++ b/crates/tc2/src/lib.rs
@@ -149,7 +149,13 @@ where
         roadmap::NOMBRE => roadmap::orden(&resto, json, idioma, &catalogo),
         tablero::STATUS | tablero::BOARD => orden_tablero(orden, &resto, json, idioma),
         version::VERSION => orden_version(json, &resto, idioma),
-        version::COMPATIBLE => version::compatible(&resto).salida_en(json, idioma),
+        version::COMPATIBLE => {
+            // Sin `current_exe` (no deberia pasar) se toma el del
+            // instalador: el arreglo por defecto del ADR F1-14, punto 5.
+            let modo = instalacion::Entorno::del_proceso()
+                .map_or(instalacion::Modo::Instalador, |e| e.modo());
+            version::compatible(&resto, modo).salida_en(json, idioma)
+        }
         actualizar_cli::NOMBRE => actualizar_cli::orden(&resto).salida_en(json, idioma),
         desinstalar::NOMBRE => desinstalar::orden(&resto, json, idioma),
         init::NOMBRE => init::orden(&resto, json, idioma),
diff --git a/crates/tc2/src/plataforma/github.rs b/crates/tc2/src/plataforma/github.rs
index 4d46052..e9b15d0 100644
--- a/crates/tc2/src/plataforma/github.rs
+++ b/crates/tc2/src/plataforma/github.rs
@@ -973,6 +973,14 @@ impl GitHub {
     }
 }
 
+/// El doble HTTP de los tests de integracion, el mismo fichero. Fuera de
+/// `mod tests`: alli la ruta pasaria por `src/plataforma/github/tests/`, que
+/// no existe, y en Linux y macOS `cargo fmt` no la resuelve (TASK-114).
+#[cfg(test)]
+#[path = "../../tests/comun/http_mock.rs"]
+#[allow(dead_code, clippy::expect_used, clippy::panic, clippy::unwrap_used)]
+mod http_mock;
+
 #[cfg(test)]
 mod tests {
     use super::*;
@@ -990,10 +998,7 @@ mod tests {
         }
     }
 
-    /// El doble HTTP de los tests de integracion, el mismo fichero.
-    #[path = "../../../../tests/comun/http_mock.rs"]
-    #[allow(dead_code, clippy::expect_used, clippy::panic, clippy::unwrap_used)]
-    mod http_mock;
+    use super::http_mock;
 
     const SHA: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
 
diff --git a/crates/tc2/src/version.rs b/crates/tc2/src/version.rs
index df7b092..f86d70c 100644
--- a/crates/tc2/src/version.rs
+++ b/crates/tc2/src/version.rs
@@ -14,6 +14,7 @@ use distribucion::Target;
 use crate::contrato::{Informe, Resultado, cadena_json};
 use crate::i18n::Mensaje;
 use crate::i18n::catalogo::actualizar as txt;
+use crate::instalacion::Modo;
 
 /// Protocolo entre el plugin y el CLI: sube cuando cambia algo que el plugin
 /// usa (subcomandos, `--json`, codigos de salida). ADR F1-14, punto 5. Es
@@ -108,9 +109,12 @@ pub fn leer_rango(texto: &str) -> Option<(u32, u32)> {
     (a <= b).then_some((a, b))
 }
 
-/// `compatible --protocolo A-B`: `ok` si [`PROTOCOLO`] cae en el rango;
-/// si no, `rechazada` (3) con `motivo=protocolo-incompatible` y el arreglo.
-pub fn compatible(args: &[String]) -> Informe {
+/// `compatible --protocolo A-B` sobre este `tc2`, que gestiona `modo`
+/// ([`crate::instalacion::Entorno::modo`]): `ok` si [`PROTOCOLO`] cae en el
+/// rango; si no, `rechazada` (3) con `motivo=protocolo-incompatible` y el
+/// arreglo de [`fuera_de_rango`]. Lo pregunta el lanzador del plugin a un
+/// `tc2` instalado aparte y propaga su salida tal cual (D1 de TASK-114).
+pub fn compatible(args: &[String], modo: Modo) -> Informe {
     let rango = match args {
         [p, r] if p == "--protocolo" => leer_rango(r).map(|x| (x, r.as_str())),
         _ => None,
@@ -128,14 +132,37 @@ pub fn compatible(args: &[String]) -> Informe {
     if (a..=b).contains(&PROTOCOLO) {
         return base(Resultado::Ok);
     }
-    base(Resultado::Rechazada)
-        .con("motivo", "protocolo-incompatible")
-        .con("arreglo", "tc2 actualizar --cli")
-        .diagnostico(
-            Mensaje::nuevo(&txt::PROTOCOLO_INCOMPATIBLE)
-                .con("protocolo", PROTOCOLO.to_string())
-                .con("rango", texto),
-        )
+    fuera_de_rango(base(Resultado::Rechazada), modo, PROTOCOLO > b, texto)
+}
+
+/// El arreglo de un protocolo fuera de rango, segun hacia donde va el
+/// desajuste y quien gestiona este `tc2` (D1 de TASK-114):
+///
+/// - este `tc2` es mas nuevo que el rango (`mas_nuevo`): el viejo es el
+///   plugin, y se actualiza el plugin;
+/// - es mas viejo: se actualiza este `tc2` con quien lo gestiona: el
+///   instalador (`tc2 actualizar --cli`), el plugin (es el de su cache, donde
+///   `actualizar --cli` se niega con `gestionado-por-plugin`) o su gestor de
+///   paquetes.
+fn fuera_de_rango(informe: Informe, modo: Modo, mas_nuevo: bool, rango: &str) -> Informe {
+    let informe = informe.con("motivo", "protocolo-incompatible");
+    let mensaje = |m: &'static crate::i18n::Texto| {
+        Mensaje::nuevo(m)
+            .con("protocolo", PROTOCOLO.to_string())
+            .con("rango", rango)
+    };
+    match (mas_nuevo, modo) {
+        (true, _) | (false, Modo::Plugin) => informe
+            .con("arreglo", "actualizar-el-plugin")
+            .diagnostico(mensaje(&txt::PROTOCOLO_INCOMPATIBLE_PLUGIN)),
+        (false, Modo::Instalador) => informe
+            .con("arreglo", "tc2 actualizar --cli")
+            .diagnostico(mensaje(&txt::PROTOCOLO_INCOMPATIBLE)),
+        (false, Modo::Gestor(g)) => informe
+            .con("arreglo", "actualizar-con-el-gestor")
+            .con("gestor", g)
+            .diagnostico(mensaje(&txt::PROTOCOLO_INCOMPATIBLE_GESTOR).con("gestor", g)),
+    }
 }
 
 #[cfg(test)]
@@ -164,6 +191,56 @@ mod tests {
         }
     }
 
+    /// D1 de TASK-114: el arreglo segun la direccion del desajuste y quien
+    /// gestiona el `tc2`: el instalador se actualiza solo, la cache del plugin
+    /// y un plugin viejo con el plugin, y un gestor con el gestor.
+    #[test]
+    fn el_arreglo_depende_de_la_direccion_y_del_modo() {
+        let mas_viejo = format!("{}-{}", PROTOCOLO + 1, PROTOCOLO + 2);
+        let mas_nuevo = format!("0-{}", PROTOCOLO - 1);
+        let linea = |rango: &str, modo| {
+            compatible(&["--protocolo".to_owned(), rango.to_owned()], modo).linea()
+        };
+        let fin = |rango: &str, arreglo: &str| {
+            format!(
+                "compatible rechazada protocolo={PROTOCOLO} rango={rango} motivo=protocolo-incompatible arreglo={arreglo}"
+            )
+        };
+        assert_eq!(
+            linea(&mas_viejo, Modo::Instalador),
+            fin(&mas_viejo, "tc2%20actualizar%20--cli")
+        );
+        assert_eq!(
+            linea(&mas_viejo, Modo::Plugin),
+            fin(&mas_viejo, "actualizar-el-plugin")
+        );
+        assert_eq!(
+            linea(&mas_viejo, Modo::Gestor("scoop")),
+            format!(
+                "{} gestor=scoop",
+                fin(&mas_viejo, "actualizar-con-el-gestor")
+            )
+        );
+        for modo in [Modo::Instalador, Modo::Plugin, Modo::Gestor("npm")] {
+            assert_eq!(
+                linea(&mas_nuevo, modo),
+                fin(&mas_nuevo, "actualizar-el-plugin"),
+                "{modo:?}"
+            );
+        }
+        let gestor = compatible(
+            &["--protocolo".to_owned(), mas_viejo.clone()],
+            Modo::Gestor("winget"),
+        );
+        assert!(
+            gestor
+                .diagnostico_en(crate::i18n::Idioma::Es)
+                .is_some_and(|d| d.ends_with("arreglo=\"actualiza tc2 con winget\"")),
+            "{:?}",
+            gestor.diagnostico_en(crate::i18n::Idioma::Es)
+        );
+    }
+
     #[test]
     fn json_con_las_cuatro_claves() {
         let d = DatosVersion {
diff --git a/xtask/src/instaladores.rs b/xtask/src/instaladores.rs
index dc48921..1d18f3e 100644
--- a/xtask/src/instaladores.rs
+++ b/xtask/src/instaladores.rs
@@ -12,17 +12,21 @@ use std::path::PathBuf;
 
 use distribucion::TARGETS;
 
-fn leer(nombre: &str) -> String {
+/// Un fichero del repositorio, por su ruta relativa a la raiz.
+pub(crate) fn leer_del_repo(relativa: &str) -> String {
     let ruta = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
         .join("..")
-        .join("instalar")
-        .join(nombre);
+        .join(relativa);
     std::fs::read_to_string(&ruta).unwrap_or_else(|e| panic!("{}: {e}", ruta.display()))
 }
 
+fn leer(nombre: &str) -> String {
+    leer_del_repo(&format!("instalar/{nombre}"))
+}
+
 /// Alias de la forma de P12 que aparecen en `texto`: `win-`, `darwin-` o
 /// `linux-` al principio de una palabra, seguido de minusculas y digitos.
-fn alias_en(texto: &str) -> BTreeSet<String> {
+pub(crate) fn alias_en(texto: &str) -> BTreeSet<String> {
     let mut encontrados = BTreeSet::new();
     for prefijo in ["win-", "darwin-", "linux-"] {
         for (i, _) in texto.match_indices(prefijo) {
@@ -43,7 +47,7 @@ fn alias_en(texto: &str) -> BTreeSet<String> {
     encontrados
 }
 
-fn alias_de_p12(windows: bool) -> BTreeSet<String> {
+pub(crate) fn alias_de_p12(windows: bool) -> BTreeSet<String> {
     TARGETS
         .iter()
         .filter(|t| t.es_windows() == windows)
@@ -179,7 +183,7 @@ fn install_sh_usa_las_marcas_que_quita_desinstalar() {
 
 /// La definicion de la funcion `nombre` de un script sh: de `nombre() {` a la
 /// primera `}` en la columna 0.
-fn funcion_sh(texto: &str, nombre: &str) -> String {
+pub(crate) fn funcion_sh(texto: &str, nombre: &str) -> String {
     let inicio = format!("{nombre}() {{\n");
     let desde = texto
         .find(&inicio)
diff --git a/xtask/src/lanzadores.rs b/xtask/src/lanzadores.rs
new file mode 100644
index 0000000..c64f41c
--- /dev/null
+++ b/xtask/src/lanzadores.rs
@@ -0,0 +1,474 @@
+//! Pruebas de los lanzadores del plugin (`plugin/bin/tc2`, `tc2.ps1` y
+//! `tc2.cmd`; TASK-114, F2-12b, ADR F1-14 punto 4).
+//!
+//! Lo que copian de los instaladores tiene que ser identico byte a byte; la
+//! tabla de alias, la de P12; la lectura de `cli.lock`, la del formato que
+//! escribe `distribucion::cli_lock` (tambien con CRLF); la regla de version,
+//! la de `distribucion::version_valida`. Las protecciones de la descarga
+//! (sha256 de 64 hex, temporal y renombrado) se ejecutan de verdad con bash
+//! y con PowerShell. El recorrido entero, con el binario real, lo prueba el
+//! job `lanzador-ensayo` de `release.yml` en Windows, macOS y Linux.
+#![allow(clippy::panic)] // modulo solo de test: panic! es la forma de fallar
+
+use std::path::PathBuf;
+use std::sync::atomic::{AtomicUsize, Ordering};
+
+use distribucion::{PROTOCOLO, STATUS_LINE, TARGETS, sha256, version_valida};
+
+use crate::instaladores::{alias_de_p12, alias_en, funcion_sh, leer_del_repo};
+use crate::workflows::bash;
+
+const SH: &str = "plugin/bin/tc2";
+const PS1: &str = "plugin/bin/tc2.ps1";
+const CMD: &str = "plugin/bin/tc2.cmd";
+
+/// Funciones de `install.sh` que el lanzador sh copia tal cual.
+const COPIAS_SH: [&str; 7] = [
+    "hay",
+    "destinos",
+    "redirecciones_https",
+    "descargar",
+    "detectar_alias",
+    "sha256_de",
+    "base_admitida",
+];
+
+/// Funciones de `install.ps1` que `tc2.ps1` copia tal cual.
+const COPIAS_PS1: [&str; 4] = [
+    "Get-Descarga",
+    "Get-AliasP12",
+    "Assert-BaseUrl",
+    "Get-Sha256",
+];
+
+/// La definicion de la funcion anidada `nombre` de un script de PowerShell:
+/// de `    function <nombre>` a la primera `    }` en la columna 4.
+fn funcion_ps1(texto: &str, nombre: &str) -> String {
+    let inicio = format!("    function {nombre}");
+    let desde = texto
+        .match_indices(&inicio)
+        .map(|(i, _)| i)
+        .find(|&i| {
+            texto[i + inicio.len()..]
+                .chars()
+                .next()
+                .is_some_and(|c| c == '(' || c == ' ')
+        })
+        .unwrap_or_else(|| panic!("sin funcion {nombre}"));
+    let resto = &texto[desde..];
+    let fin = resto
+        .find("\n    }\n")
+        .unwrap_or_else(|| panic!("{nombre} sin cerrar"));
+    resto[..fin + 6].to_owned()
+}
+
+/// Una carpeta nueva y vacia en el temporal del sistema.
+fn temporal(prefijo: &str) -> PathBuf {
+    static N: AtomicUsize = AtomicUsize::new(0);
+    let dir = std::env::temp_dir().join(format!(
+        "tc2-xtask-lanzador-{prefijo}-{}-{}",
+        std::process::id(),
+        N.fetch_add(1, Ordering::Relaxed)
+    ));
+    let _ = std::fs::remove_dir_all(&dir);
+    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
+    dir
+}
+
+/// Ejecuta `script` con PowerShell (`pwsh` o, en Windows, el `powershell`
+/// de serie) desde un fichero: `Ok` con lo que imprime, recortado, o `Err`
+/// con el codigo y el error. Sin PowerShell la prueba falla: los runners de
+/// la CI lo traen en los tres sistemas.
+fn powershell(script: &str) -> Result<String, String> {
+    let dir = temporal("ps1");
+    let ruta = dir.join("prueba.ps1");
+    std::fs::write(&ruta, script).unwrap_or_else(|e| panic!("{}: {e}", ruta.display()));
+    let candidatos: &[&str] = if cfg!(windows) {
+        &["pwsh", "powershell"]
+    } else {
+        &["pwsh"]
+    };
+    let salida = candidatos
+        .iter()
+        .find_map(|exe| {
+            std::process::Command::new(exe)
+                .args([
+                    "-NoProfile",
+                    "-NonInteractive",
+                    "-ExecutionPolicy",
+                    "Bypass",
+                    "-File",
+                ])
+                .arg(&ruta)
+                .output()
+                .ok()
+        })
+        .unwrap_or_else(|| panic!("sin PowerShell (pwsh) en el PATH"));
+    let _ = std::fs::remove_dir_all(&dir);
+    if salida.status.success() {
+        Ok(String::from_utf8_lossy(&salida.stdout).trim().to_owned())
+    } else {
+        Err(format!(
+            "{:?}: {}{}",
+            salida.status.code(),
+            String::from_utf8_lossy(&salida.stdout).trim(),
+            String::from_utf8_lossy(&salida.stderr).trim()
+        ))
+    }
+}
+
+/// Cabecera de los scripts de PowerShell de las pruebas: el modo estricto
+/// del lanzador y un `Fallo` que lanza, como el suyo.
+const CABECERA_PS1: &str = "Set-StrictMode -Version 2.0\n$ErrorActionPreference = 'Stop'\n\
+     function Fallo([string]$p, [string]$a) { throw \"FALLO $p\" }\n";
+
+/// `fallo` del lanzador sh, para los trozos que se ejecutan con bash.
+fn fallo_sh() -> String {
+    funcion_sh(&leer_del_repo(SH), "fallo")
+}
+
+#[test]
+fn las_copias_son_identicas_a_los_instaladores() {
+    let (sh, install_sh) = (leer_del_repo(SH), leer_del_repo("instalar/install.sh"));
+    for nombre in COPIAS_SH {
+        assert_eq!(
+            funcion_sh(&sh, nombre),
+            funcion_sh(&install_sh, nombre),
+            "{nombre}: la copia de {SH} no es la de install.sh"
+        );
+    }
+    let (ps1, install_ps1) = (leer_del_repo(PS1), leer_del_repo("instalar/install.ps1"));
+    for nombre in COPIAS_PS1 {
+        assert_eq!(
+            funcion_ps1(&ps1, nombre),
+            funcion_ps1(&install_ps1, nombre),
+            "{nombre}: la copia de {PS1} no es la de install.ps1"
+        );
+    }
+}
+
+#[test]
+fn la_tabla_de_alias_de_los_lanzadores_es_la_de_p12() {
+    assert_eq!(alias_en(&leer_del_repo(SH)), alias_de_p12(false));
+    assert_eq!(alias_en(&leer_del_repo(PS1)), alias_de_p12(true));
+}
+
+/// sh sin `\r` (lo ejecuta su shebang) y `.cmd` con CRLF (lo lee cmd.exe),
+/// los tres ASCII; en el `.cmd`, cada ejecucion va seguida de
+/// `exit /b %ERRORLEVEL%` y sin bloques entre parentesis (alli `%ERRORLEVEL%`
+/// se leeria antes de ejecutar).
+#[test]
+fn lanzadores_ascii_con_sus_finales_de_linea() {
+    let (sh, ps1, cmd) = (leer_del_repo(SH), leer_del_repo(PS1), leer_del_repo(CMD));
+    for (nombre, texto) in [(SH, &sh), (PS1, &ps1), (CMD, &cmd)] {
+        assert!(texto.is_ascii(), "{nombre} tiene caracteres no ASCII");
+    }
+    assert!(sh.starts_with("#!/bin/sh\n"));
+    assert!(!sh.contains('\r'), "{SH} tiene \\r");
+    assert_eq!(sh.lines().last(), Some("main \"$@\""));
+    assert_eq!(ps1.lines().last(), Some("exit $LASTEXITCODE"));
+    assert_eq!(
+        cmd.matches('\n').count(),
+        cmd.matches("\r\n").count(),
+        "{CMD} sin CRLF"
+    );
+    let lineas: Vec<&str> = cmd.lines().map(|l| l.trim_end_matches('\r')).collect();
+    let ejecuciones: Vec<usize> = (0..lineas.len())
+        .filter(|&i| lineas[i].ends_with(" %*"))
+        .collect();
+    assert_eq!(ejecuciones.len(), 2, "{CMD}: el exe y tc2.ps1");
+    for i in ejecuciones {
+        assert_eq!(
+            lineas.get(i + 1),
+            Some(&"exit /b %ERRORLEVEL%"),
+            "{}",
+            lineas[i]
+        );
+        assert!(lineas[i].starts_with('"') || lineas[i].contains(" -File \"%~dp0"));
+    }
+    assert!(
+        !lineas
+            .iter()
+            .any(|l| !l.starts_with("rem ") && (l.ends_with('(') || l.starts_with(')'))),
+        "{CMD} con un bloque entre parentesis"
+    );
+}
+
+/// D2: la status line (`tc2 estado --stdin`, la de `distribucion`) no
+/// descarga; los dos lanzadores con camino frio la reconocen igual.
+#[test]
+fn los_lanzadores_reconocen_la_status_line() {
+    let palabras: Vec<&str> = STATUS_LINE.split(' ').collect();
+    let [_, orden, opcion] = palabras.as_slice() else {
+        panic!("STATUS_LINE no es tc2 <orden> <opcion>: {STATUS_LINE}");
+    };
+    assert!(leer_del_repo(SH).contains(&format!(
+        "[ \"$#\" -eq 2 ] && [ \"$1\" = {orden} ] && [ \"$2\" = {opcion} ]"
+    )));
+    assert!(leer_del_repo(PS1).contains(&format!(
+        "$argumentos.Count -eq 2 -and $argumentos[0] -ceq '{orden}' -and $argumentos[1] -ceq '{opcion}'"
+    )));
+}
+
+/// El `cli.lock` de una release de ensayo, con un hash distinto por target.
+fn lock_de_ensayo() -> (String, Vec<String>) {
+    let hashes: Vec<String> = (0..TARGETS.len())
+        .map(|i| format!("{:x}", i + 10).repeat(64))
+        .collect();
+    let entradas: Vec<(String, String)> = TARGETS
+        .iter()
+        .zip(&hashes)
+        .map(|(t, h)| (t.fichero("2.0.0"), h.clone()))
+        .collect();
+    let sumas = distribucion::sumas(&entradas).unwrap_or_else(|e| panic!("{e}"));
+    let lock =
+        distribucion::cli_lock("v2.0.0-rc.1", "2.0.0", &sumas).unwrap_or_else(|e| panic!("{e}"));
+    (lock, hashes)
+}
+
+/// Lo que tienen que leer los dos lanzadores de [`lock_de_ensayo`]: por
+/// target, `formato|version|protocolo|base|fichero|sha256`.
+fn esperado_del_lock(hashes: &[String]) -> String {
+    TARGETS
+        .iter()
+        .zip(hashes)
+        .map(|(t, h)| {
+            format!(
+                "1|2.0.0|{PROTOCOLO}-{PROTOCOLO}|https://github.com/charliebk/TaskCodeTwo/releases/download/v2.0.0-rc.1/|{}|{h}",
+                t.fichero("2.0.0")
+            )
+        })
+        .collect::<Vec<_>>()
+        .join("\n")
+}
+
+/// `leer_lock` (sh) y `Read-CliLock` (ps1) sobre `lock` escrito en un fichero.
+fn leer_lock_con_los_dos(lock: &str) -> (Result<String, String>, Result<String, String>) {
+    let dir = temporal("lock");
+    let ruta = dir.join("cli.lock");
+    std::fs::write(&ruta, lock).unwrap_or_else(|e| panic!("{}: {e}", ruta.display()));
+    let alias: Vec<&str> = TARGETS.iter().map(|t| t.alias).collect();
+    let sh = bash(
+        &format!(
+            "{}for a in {}; do leer_lock \"$LOCK\" \"$a\"; printf '%s|%s|%s|%s|%s|%s\\n' \
+             \"$lock_formato\" \"$lock_version\" \"$lock_protocolo\" \"$lock_base\" \
+             \"$lock_fichero\" \"$lock_sha256\"; done",
+            funcion_sh(&leer_del_repo(SH), "leer_lock"),
+            alias.join(" ")
+        ),
+        &[("LOCK", &ruta.to_string_lossy())],
+    );
+    let ps1 = powershell(&format!(
+        "{CABECERA_PS1}{}\nforeach ($a in @('{}')) {{\n    $l = Read-CliLock '{}' $a\n    \
+         Write-Output ('{{0}}|{{1}}|{{2}}|{{3}}|{{4}}|{{5}}' -f $l.formato, $l.version, \
+         $l.protocolo, $l.base, $l.fichero, $l.sha256)\n}}\n",
+        funcion_ps1(&leer_del_repo(PS1), "Read-CliLock"),
+        alias.join("', '"),
+        ruta.to_string_lossy().replace('\'', "''")
+    ));
+    let _ = std::fs::remove_dir_all(&dir);
+    (sh, ps1.map(|s| s.replace("\r\n", "\n")))
+}
+
+/// La forma de linea de `cli.lock` es contrato: los dos lanzadores leen de
+/// la salida de `distribucion::cli_lock` la version, el protocolo, la base y
+/// el fichero y el sha256 de cada target.
+#[test]
+fn los_lanzadores_leen_lo_que_escribe_cli_lock() {
+    let (lock, hashes) = lock_de_ensayo();
+    let esperado = esperado_del_lock(&hashes);
+    let (sh, ps1) = leer_lock_con_los_dos(&lock);
+    assert_eq!(sh, Ok(esperado.clone()), "{SH}");
+    assert_eq!(ps1, Ok(esperado), "{PS1}");
+}
+
+/// Proteccion de riesgos: con un checkout CRLF de `cli.lock`, el `\r` no
+/// entra en ningun valor (si no, la version seria `2.0.0\r` y el hash nunca
+/// casaria).
+#[test]
+fn el_cr_de_un_cli_lock_con_crlf_no_entra_en_los_valores() {
+    let (lock, hashes) = lock_de_ensayo();
+    let (sh, ps1) = leer_lock_con_los_dos(&lock.replace('\n', "\r\n"));
+    let esperado = esperado_del_lock(&hashes);
+    assert_eq!(sh, Ok(esperado.clone()), "{SH}");
+    assert_eq!(ps1, Ok(esperado), "{PS1}");
+}
+
+/// La regla de version de los dos lanzadores es la de
+/// `distribucion::version_valida`, caso a caso (incluidos los que sacarian
+/// la ruta de la cache).
+#[test]
+fn la_regla_de_version_de_los_lanzadores_es_la_de_rust() {
+    let casos = [
+        "1.2.3",
+        "10.20.30",
+        "0.0.0",
+        "1.2.3-rc.1",
+        "1.2.3-a-b",
+        "1.2.3--",
+        "123456789.0.0",
+        "1234567890.0.0",
+        "01.02.03",
+        "1.2",
+        "1.2.3.4",
+        "",
+        "1..3",
+        ".1.2",
+        "1.2.",
+        "1.2.3-",
+        "1.2.x",
+        "a.b.c",
+        "1.2.3-a b",
+        "1.2.3-a/b",
+        "1.2.3-a\\b",
+        "../x",
+        "-1.2.3",
+        "1.2.3_x",
+        "1.2.3-.",
+    ];
+    let esperado: Vec<&str> = casos
+        .iter()
+        .map(|v| if version_valida(v) { "1" } else { "0" })
+        .collect();
+    assert!(esperado.contains(&"1") && esperado.contains(&"0"));
+    let sh = bash(
+        &format!(
+            "{}printf '%s\\n' \"$CASOS\" | while IFS= read -r v; do \
+             if version_valida \"$v\"; then echo 1; else echo 0; fi; done",
+            funcion_sh(&leer_del_repo(SH), "version_valida")
+        ),
+        &[("CASOS", &casos.join("\n"))],
+    );
+    assert_eq!(sh, Ok(esperado.join("\n")), "{SH}");
+    let lista: Vec<String> = casos.iter().map(|c| format!("'{c}'")).collect();
+    let ps1 = powershell(&format!(
+        "{CABECERA_PS1}{}\nforeach ($v in @({})) {{ if (Test-VersionValida $v) {{ '1' }} else {{ '0' }} }}\n",
+        funcion_ps1(&leer_del_repo(PS1), "Test-VersionValida"),
+        lista.join(", ")
+    ));
+    assert_eq!(
+        ps1.map(|s| s.replace("\r\n", "\n")),
+        Ok(esperado.join("\n")),
+        "{PS1}"
+    );
+}
+
+/// Proteccion de riesgos: si la herramienta de sha256 falla o no da 64 hex,
+/// no se sigue (nunca se compara una suma vacia con otra). En sh, con un
+/// `sha256sum` falso; en PowerShell, con un `Get-FileHash` falso (una funcion
+/// gana a la cmdlet).
+#[test]
+fn sin_64_hex_la_suma_no_sigue() {
+    let dir = temporal("suma");
+    std::fs::write(dir.join("f"), "abc").unwrap_or_else(|e| panic!("{e}"));
+    let buena = sha256::hex(b"abc");
+    let funciones = format!(
+        "{}{}{}",
+        fallo_sh(),
+        funcion_sh(&leer_del_repo(SH), "hay"),
+        funcion_sh(&leer_del_repo(SH), "sha256_de")
+    );
+    let script = format!(
+        "cd \"$DIR\" && mkdir -p falsos && printf '#!/bin/sh\\nprintf \"%%s\\\\n\" \"$FALSO_SALIDA\"\\nexit \"$FALSO_CODIGO\"\\n' >falsos/sha256sum && chmod +x falsos/sha256sum && PATH=\"$PWD/falsos:$PATH\"\n{funciones}sha256_de f"
+    );
+    let dir_texto = dir.to_string_lossy().into_owned();
+    let correr = |salida: &str, codigo: &str| {
+        bash(
+            &script,
+            &[
+                ("DIR", &dir_texto),
+                ("FALSO_SALIDA", salida),
+                ("FALSO_CODIGO", codigo),
+            ],
+        )
+    };
+    assert_eq!(correr(&format!("{buena}  f"), "0"), Ok(buena.clone()));
+    assert_eq!(correr(&format!("\\{buena}  f"), "0"), Ok(buena.clone()));
+    for (salida, codigo) in [
+        ("zz  f".to_owned(), "0"),
+        (String::new(), "0"),
+        (format!("{buena}  f"), "1"),
+        (format!("{}  f", &buena[..63]), "0"),
+        (format!("{}  f", buena.to_uppercase()), "0"),
+    ] {
+        let r = correr(&salida, codigo);
+        assert!(r.is_err(), "{salida:?} {codigo}: {r:?}");
+    }
+    let ps1 = |hash: &str| {
+        powershell(&format!(
+            "{CABECERA_PS1}function Get-FileHash {{ [pscustomobject]@{{ Hash = '{hash}' }} }}\n{}\nGet-Sha256 'x'\n",
+            funcion_ps1(&leer_del_repo(PS1), "Get-Sha256")
+        ))
+    };
+    assert_eq!(ps1(&buena.to_uppercase()), Ok(buena.clone()));
+    for malo in ["", "zz", &buena[..63]] {
+        assert!(ps1(malo).is_err(), "{malo:?}");
+    }
+    let _ = std::fs::remove_dir_all(&dir);
+}
+
+/// Proteccion de riesgos: `instalar_en_cache` baja a un temporal con el pid
+/// y solo renombra al nombre final lo que casa con el sha256; con el hash
+/// equivocado o la descarga cortada no queda ni el binario ni el temporal.
+/// Con un `curl` falso que escribe en `-o` y sale con el codigo dado.
+#[test]
+fn la_descarga_solo_deja_en_la_cache_un_binario_comprobado() {
+    let sh = leer_del_repo(SH);
+    let funciones: String = [
+        "fallo",
+        "hay",
+        "destinos",
+        "redirecciones_https",
+        "descargar",
+        "sha256_de",
+        "instalar_en_cache",
+    ]
+    .iter()
+    .map(|n| funcion_sh(&sh, n))
+    .collect();
+    let curl = "#!/bin/sh\\nwhile [ \"$#\" -gt 0 ]; do [ \"$1\" = -o ] && printf %%s \"$FALSO_CONTENIDO\" >\"$2\"; shift; done\\nexit \"$FALSO_CODIGO\"\\n";
+    let script = format!(
+        "cd \"$DIR\" && mkdir -p falsos cli/2.0.0 && printf '{curl}' >falsos/curl && chmod +x falsos/curl && PATH=\"$PWD/falsos:$PATH\"\nREPO=o/r\n{funciones}instalar_en_cache http://127.0.0.1:1/tc2-x \"$SUMA\" cli/2.0.0/tc2 || echo \"devuelve $?\""
+    );
+    let correr = |suma: &str, codigo: &str| {
+        let dir = temporal("cache");
+        let r = bash(
+            &script,
+            &[
+                ("DIR", &dir.to_string_lossy()),
+                ("SUMA", suma),
+                ("FALSO_CONTENIDO", "binario"),
+                ("FALSO_CODIGO", codigo),
+            ],
+        );
+        let mut quedan: Vec<String> = std::fs::read_dir(dir.join("cli").join("2.0.0"))
+            .map(|d| {
+                d.flatten()
+                    .map(|e| e.file_name().to_string_lossy().into_owned())
+                    .collect()
+            })
+            .unwrap_or_default();
+        quedan.sort();
+        let contenido = std::fs::read_to_string(dir.join("cli").join("2.0.0").join("tc2"));
+        let _ = std::fs::remove_dir_all(&dir);
+        (r, quedan, contenido.ok())
+    };
+    let buena = sha256::hex(b"binario");
+    // Bueno: solo el binario, con lo bajado.
+    let (r, quedan, contenido) = correr(&buena, "0");
+    assert_eq!(r, Ok(String::new()));
+    assert_eq!(quedan, ["tc2"]);
+    assert_eq!(contenido.as_deref(), Some("binario"));
+    // Hash que no casa: sale con 3 y no queda nada.
+    let (r, quedan, _) = correr(&"0".repeat(64), "0");
+    assert!(
+        r.as_ref()
+            .is_err_and(|e| e.starts_with("Some(3)") && e.contains("no casa con cli.lock")),
+        "{r:?}"
+    );
+    assert!(quedan.is_empty(), "{quedan:?}");
+    // Descarga cortada (curl escribe y falla): devuelve 1, sin nada.
+    let (r, quedan, _) = correr(&buena, "56");
+    assert_eq!(r, Ok("devuelve 1".to_owned()));
+    assert!(quedan.is_empty(), "{quedan:?}");
+}
diff --git a/xtask/src/main.rs b/xtask/src/main.rs
index 7c4bb34..43371ca 100644
--- a/xtask/src/main.rs
+++ b/xtask/src/main.rs
@@ -29,6 +29,8 @@
 #[cfg(test)]
 mod instaladores;
 #[cfg(test)]
+mod lanzadores;
+#[cfg(test)]
 mod workflows;
 
 use std::path::{Path, PathBuf};
diff --git a/xtask/src/workflows.rs b/xtask/src/workflows.rs
index a298bf0..d195885 100644
--- a/xtask/src/workflows.rs
+++ b/xtask/src/workflows.rs
@@ -973,14 +973,17 @@ fn ruta_bash() -> PathBuf {
     ruta
 }
 
-/// Ejecuta `script` con el `bash` de [`ruta_bash`] (`bash -c`) y el `entorno`
-/// dado: `Ok` con lo que imprime, recortado, o `Err` con el codigo de salida y
-/// el error. La unica forma de lanzar un `run:` o un trozo de script desde
-/// las pruebas de `xtask` (4D-90).
+/// Ejecuta `script` con el `bash` de [`ruta_bash`] y el `entorno` dado: `Ok`
+/// con lo que imprime, recortado, o `Err` con el codigo de salida y el error.
+/// La unica forma de lanzar un `run:` o un trozo de script desde las pruebas
+/// de `xtask` (4D-90). El script va en una variable de entorno y no como
+/// argumento de `bash -c`: en Windows, el bash de Git deshace un `\\` de la
+/// linea de ordenes y `${x#\\}` llegaria como `${x#\}` (TASK-114).
 pub(crate) fn bash(script: &str, entorno: &[(&str, &str)]) -> Result<String, String> {
     let proceso = std::process::Command::new(ruta_bash())
         .arg("-c")
-        .arg(script)
+        .arg("eval \"$XTASK_SCRIPT\"")
+        .env("XTASK_SCRIPT", script)
         .envs(entorno.iter().copied())
         .output()
         .unwrap_or_else(|e| panic!("bash no arranca (hace falta bash en el PATH): {e}"));
````

## Excluido del diff (8 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-114/tarea.md                                                                        |  44 ------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-114/planificacion/brainstorm/peticion-brainstorm-arquitectura-1.md |   0
 tareas/{01-en-diseno => 02-en-curso}/TASK-114/planificacion/brainstorm/peticion-brainstorm-riesgos-1.md      |   0
 tareas/{01-en-diseno => 02-en-curso}/TASK-114/planificacion/brainstorm/peticion-unificador-1.md              |   0
 tareas/{01-en-diseno => 02-en-curso}/TASK-114/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md   |   0
 tareas/{01-en-diseno => 02-en-curso}/TASK-114/planificacion/brainstorm/salida-brainstorm-riesgos-1.md        |   0
 tareas/{01-en-diseno => 02-en-curso}/TASK-114/planificacion/plan-final.md                                    |   0
 tareas/02-en-curso/TASK-114/tarea.md                                                                         | 203 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 8 files changed, 203 insertions(+), 44 deletions(-)
````

## Tests del diff (2 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/init.rs" ":(literal)crates/tc2/tests/soporte.rs"
````

````
crates/tc2/tests/init.rs    | 13 ++++---------
 crates/tc2/tests/soporte.rs |  4 +++-
 2 files changed, 7 insertions(+), 10 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `rojo` (.github/scripts/probar-lanzador.sh:40) ~ `rojo` (.github/scripts/probar-actualizar.sh:34), `rojo` (.github/scripts/probar-instalador.sh:42), `rojo` (crates/tc2/tests/revision.rs:423)
- `lanzar` (.github/scripts/probar-lanzador.sh:52) ~ `lanzar` (crates/tc2/src/git/puerto.rs:539), `lanzar` (crates/tc2/src/plan/plantillas.rs:62), `lanzar` (crates/tc2/src/verificacion/ejecutar.rs:302) y 4 mas
- `leer` (xtask/src/instaladores.rs:23) ~ `leer` (crates/tc2/src/config/mod.rs:463), `leer` (crates/tc2/src/estado/dueno.rs:100), `leer` (crates/tc2/src/estado/frescura.rs:211) y 24 mas
- `temporal` (xtask/src/lanzadores.rs:66) ~ `Temporal` (crates/tc2/src/descarga.rs:438), `Temporal` (crates/tc2/src/git/estado.rs:198)
- `powershell` (xtask/src/lanzadores.rs:82) ~ `powershell` (crates/tc2/src/desinstalar/puertos.rs:111)
- `Fallo` (xtask/src/lanzadores.rs:123) ~ `fallo` (.github/scripts/comprobar-repo.sh:20), `Fallo` (crates/tc2/src/descarga.rs:97), `Fallo` (crates/tc2/src/estado/transaccion.rs:34) y 4 mas
- `fallo_sh` (xtask/src/lanzadores.rs:126) ~ `fallos` (crates/tc2/src/plan/aprobar.rs:309)
- `la_tabla_de_alias_de_los_lanzadores_es_la_de_p12` (xtask/src/lanzadores.rs:151) ~ `la_tabla_de_alias_de_los_instaladores_es_la_de_p12` (xtask/src/instaladores.rs:65)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `leer_del_repo` (xtask/src/instaladores.rs:16) ~ `leer` (xtask/src/instaladores.rs:15): 94 %

