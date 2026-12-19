# Peticion de revision — TASK-158 (ronda 1)

- Tarea: TASK-158 — Regla 4D: Soporte de tests unitarios
- Rama revisada: fix/task-158-regla-4d-soporte-de-tests-unitarios
- Rama base: develop
- Commit revisado (HEAD): a4858af31eb826271843c220c7c81ada737e8afe
- Fecha: 2026-11-26
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-158 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-158/tarea.md
- tareas/03-en-revision/TASK-158/planificacion/
- crates/tc2/src/actualizar_cli.rs
- crates/tc2/src/ciclo/liberar.rs
- crates/tc2/src/ciclo/mod.rs
- crates/tc2/src/ciclo/operacion.rs
- crates/tc2/src/ciclo/prueba.rs
- crates/tc2/src/config/mod.rs
- crates/tc2/src/desinstalar/mod.rs
- crates/tc2/src/desinstalar/puertos.rs
- crates/tc2/src/escritura.rs
- crates/tc2/src/estado/cerrojo.rs
- crates/tc2/src/estado/dueno.rs
- crates/tc2/src/estado/frescura.rs
- crates/tc2/src/estado/montaje.rs
- crates/tc2/src/estado/prueba.rs
- crates/tc2/src/git/estado.rs
- crates/tc2/src/git/mod.rs
- crates/tc2/src/git/prueba.rs
- crates/tc2/src/huella.rs
- crates/tc2/src/identidad.rs
- crates/tc2/src/init/aplicar.rs
- crates/tc2/src/inventario.rs
- crates/tc2/src/lectura.rs
- crates/tc2/src/lib.rs
- crates/tc2/src/plan/aprobar.rs
- crates/tc2/src/plan/guardar.rs
- crates/tc2/src/plan/mod.rs
- crates/tc2/src/plan/operacion.rs
- crates/tc2/src/plataforma/prueba.rs
- crates/tc2/src/progreso/fichero.rs
- crates/tc2/src/progreso/mod.rs
- crates/tc2/src/revision/operacion.rs
- crates/tc2/src/seleccion/orden.rs
- crates/tc2/src/toma/operacion.rs
- crates/tc2/tests/comun/plataforma.rs

## Commits a revisar (git log develop..HEAD)

````
a4858af chore(TASK-158): autorrevision rust-wasm-reviewer
343f76e chore(TASK-158): resultado y autorrevision
735489d fix(TASK-158): 4D-31 AHORA, ana y el soporte de ciclo en estado::prueba
3ead7d1 fix(TASK-158): 4D-30 una sola carpeta temporal para los tests unitarios
26e28e3 fix(TASK-158): 4D-29 un solo doble de Plataforma para unitarios e integracion
03a8ef6 chore(TASK-158): tarea en curso
````

## Diff de tu dominio (34 fichero(s) de 34; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/actualizar_cli.rs b/crates/tc2/src/actualizar_cli.rs
index 336308f..8b05cba 100644
--- a/crates/tc2/src/actualizar_cli.rs
+++ b/crates/tc2/src/actualizar_cli.rs
@@ -953,10 +953,8 @@ mod tests {
     /// Vuelta atras (plan, plan de pruebas): si falla el segundo renombrado,
     /// el original vuelve a su sitio intacto y no queda `.old`.
     #[test]
-    fn fallo_en_el_segundo_renombrado_deja_el_original() {
-        let dir = std::env::temp_dir().join(format!("tc2-sustituir-{}", std::process::id()));
-        let _ = std::fs::remove_dir_all(&dir);
-        assert!(std::fs::create_dir_all(&dir).is_ok());
+    fn fallo_en_el_segundo_renombrado_deja_el_original() -> std::io::Result<()> {
+        let dir = crate::git::prueba::carpeta("sustituir")?;
         let viejo = dir.join("tc2.exe");
         let nuevo = dir.join(".tc2-9.9.9-1.descarga");
         assert!(std::fs::write(&viejo, b"viejo").is_ok());
@@ -983,7 +981,7 @@ mod tests {
         );
         limpiar_old(&viejo);
         assert!(!ruta_old(&viejo).exists());
-        let _ = std::fs::remove_dir_all(&dir);
+        Ok(())
     }
 
     #[test]
diff --git a/crates/tc2/src/ciclo/liberar.rs b/crates/tc2/src/ciclo/liberar.rs
index 763fdaa..a939eb0 100644
--- a/crates/tc2/src/ciclo/liberar.rs
+++ b/crates/tc2/src/ciclo/liberar.rs
@@ -382,8 +382,9 @@ pub fn desde_anotacion(a: &str) -> Option<Box<dyn Operacion>> {
 #[cfg(test)]
 mod tests {
     use super::*;
-    use crate::ciclo::prueba::{AHORA, Extra, ana, cuenta, fila};
-    use crate::estado::prueba::{EnMemoria, estado, motivo, texto};
+    use crate::estado::prueba::{
+        AHORA, EnMemoria, Extra, ana, cuenta, estado, fila, motivo, texto,
+    };
     use crate::grafo::DESCARTADA;
 
     const DIA: u64 = 86_400;
@@ -404,7 +405,7 @@ mod tests {
             plan_aprobado: true,
             hace: Some(hace),
         };
-        crate::ciclo::prueba::md(id, estado, asignado, extra)
+        crate::estado::prueba::md(id, estado, asignado, extra)
     }
 
     /// C1 (unitario): el dueno (su agente) libera una en curso: `planificada`,
diff --git a/crates/tc2/src/ciclo/mod.rs b/crates/tc2/src/ciclo/mod.rs
index 0fc3ac7..14953dc 100644
--- a/crates/tc2/src/ciclo/mod.rs
+++ b/crates/tc2/src/ciclo/mod.rs
@@ -34,8 +34,6 @@
 
 pub mod liberar;
 pub mod operacion;
-#[cfg(test)]
-pub(crate) mod prueba;
 
 use std::path::Path;
 
@@ -368,7 +366,8 @@ fn dentro_de(dir: &Path, wt: &Path) -> bool {
 #[cfg(test)]
 mod tests {
     use super::*;
-    use crate::git::prueba::{R, aislar, entorno, sh};
+    use crate::estado::prueba::sin_catalogo;
+    use crate::git::prueba::{Carpeta, R, aislar, carpeta, entorno, sh};
     use crate::identidad::{Cuenta, Quien};
     use crate::plataforma::Proveedor;
     use std::path::PathBuf;
@@ -378,15 +377,6 @@ mod tests {
 
     const DIA: u64 = 86_400;
 
-    /// Carpeta temporal propia del test: se borra al acabar.
-    struct Carpeta(PathBuf);
-
-    impl Drop for Carpeta {
-        fn drop(&mut self) {
-            let _ = std::fs::remove_dir_all(&self.0);
-        }
-    }
-
     fn persona(id: u64, login: &str) -> Quien {
         Quien::Persona(Cuenta {
             proveedor: Proveedor::GitHub,
@@ -395,10 +385,6 @@ mod tests {
         })
     }
 
-    fn sin_catalogo(_: &str) -> Option<Box<dyn Operacion>> {
-        None
-    }
-
     /// Escenario git de los dos tests: un bare `remoto.git` y su clon.
     struct Repo {
         _borrar: Carpeta,
@@ -411,12 +397,8 @@ mod tests {
     /// primer commit de `ficheros` (ruta relativa, contenido), crea `ramas`
     /// en ese commit y publica `develop` y `ramas` en `origin` (el bare).
     fn repo_con_remoto(nombre: &str, ficheros: &[(&str, &str)], ramas: &[&str]) -> R<Repo> {
-        let raiz = std::env::temp_dir()
-            .join("tc2-tests")
-            .join(format!("{nombre}-{}", std::process::id()));
-        let _ = std::fs::remove_dir_all(&raiz);
-        std::fs::create_dir_all(&raiz)?;
-        let borrar = Carpeta(raiz.clone());
+        let borrar = carpeta(nombre)?;
+        let raiz = borrar.to_path_buf();
         aislar(&raiz)?;
         sh(
             &raiz,
diff --git a/crates/tc2/src/ciclo/operacion.rs b/crates/tc2/src/ciclo/operacion.rs
index c7491fa..5612521 100644
--- a/crates/tc2/src/ciclo/operacion.rs
+++ b/crates/tc2/src/ciclo/operacion.rs
@@ -247,17 +247,16 @@ pub fn desde_anotacion(a: &str) -> Option<Box<dyn Operacion>> {
 #[cfg(test)]
 mod tests {
     use super::*;
-    use crate::ciclo::prueba::{AHORA, Extra, ana};
-    use crate::estado::prueba::{estado, motivo, texto};
+    use crate::estado::prueba::{AHORA, Extra, ana, estado, motivo, texto};
 
     /// Sin plan aprobado ni filas de transicion.
     fn md(id: &str, estado: &str, asignado: Option<Asignado>) -> String {
-        crate::ciclo::prueba::md(id, estado, asignado, Extra::default())
+        crate::estado::prueba::md(id, estado, asignado, Extra::default())
     }
 
     /// La fila que anade el agente de Ana.
     fn fila(fase: &str) -> String {
-        crate::ciclo::prueba::fila(fase, "agente")
+        crate::estado::prueba::fila(fase, "agente")
     }
 
     /// C1 (unitario): desde cada estado de origen, `estado: descartada`, el
diff --git a/crates/tc2/src/ciclo/prueba.rs b/crates/tc2/src/ciclo/prueba.rs
deleted file mode 100644
index d4cc8cb..0000000
--- a/crates/tc2/src/ciclo/prueba.rs
+++ /dev/null
@@ -1,92 +0,0 @@
-//! Soporte comun de los tests unitarios de las operaciones de `ciclo`
-//! (A7-04): el instante fijo, la persona de los escenarios, el `tarea.md` de
-//! partida y la fila de transicion que anade una operacion. Lo comun a toda
-//! operacion sobre la rama de estado esta en `estado::prueba`.
-
-use crate::grafo::DESCARTADA;
-use crate::identidad::{Cuenta, Quien};
-use crate::plataforma::Proveedor;
-use crate::tarea::{Asignado, Cuerpo, Tarea};
-
-/// 2026-11-17T10:20:30Z.
-pub(crate) const AHORA: u64 = 1_794_910_830;
-
-/// Cuenta de GitHub con ese id y login.
-pub(crate) fn cuenta(id: u64, login: &str) -> Cuenta {
-    Cuenta {
-        proveedor: Proveedor::GitHub,
-        id,
-        login: login.to_owned(),
-    }
-}
-
-/// Ana desde su agente (sin terminal).
-pub(crate) fn ana() -> Quien {
-    Quien::Agente(cuenta(7, "ana"))
-}
-
-/// Lo que cambia entre los `tarea.md` de partida de cada modulo.
-#[derive(Default)]
-pub(crate) struct Extra {
-    /// `plan_aprobado: true`.
-    pub(crate) plan_aprobado: bool,
-    /// Una fila de transicion `start` de hace tantos segundos (respecto a
-    /// [`AHORA`]); sin ella, la tabla de transiciones queda vacia.
-    pub(crate) hace: Option<u64>,
-}
-
-/// Un `tarea.md` con ese estado y asignado, su rama y lo que diga `extra`.
-/// Una descartada lleva el motivo `el de entonces`.
-pub(crate) fn md(id: &str, estado: &str, asignado: Option<Asignado>, extra: Extra) -> String {
-    let mut t = Tarea::nueva(id, &format!("Tarea {id}"), "2026-11-01");
-    t.estado = estado.to_owned();
-    if estado == DESCARTADA {
-        t.motivo = Some("el de entonces".to_owned());
-    }
-    t.plan_aprobado = extra.plan_aprobado;
-    t.asignado_a = asignado;
-    t.rama = Some(crate::alta::rama_de(id, &t.tipo, &t.titulo));
-    let fila = extra.hace.map_or_else(String::new, |hace| {
-        format!(
-            "| {} | start | manual | persona | 0.1 |\n",
-            crate::fecha::instante(AHORA - hace)
-        )
-    });
-    t.escribir(&Cuerpo::plantilla()) + &fila
-}
-
-/// La fila de transicion de `fase` que anade `por` en [`AHORA`].
-pub(crate) fn fila(fase: &str, por: &str) -> String {
-    format!(
-        "| 2026-11-17T10:20:30Z | {fase} | manual | {por} | {} |\n",
-        crate::VERSION
-    )
-}
-
-#[cfg(test)]
-mod tests {
-    use super::*;
-
-    /// El `tarea.md` de partida: una descartada lleva siempre el motivo
-    /// `el de entonces` (un solo literal en los dos modulos, A7-04); `extra`
-    /// solo cambia `plan_aprobado` y la fila de transicion.
-    #[test]
-    fn md_de_partida() {
-        let liberar = Extra {
-            plan_aprobado: true,
-            hace: Some(0),
-        };
-        for extra in [Extra::default(), liberar] {
-            let (aprobado, con_fila) = (extra.plan_aprobado, extra.hace.is_some());
-            let t = md("TASK-001", DESCARTADA, None, extra);
-            assert!(t.contains("\nmotivo: \"el de entonces\"\n"), "{t}");
-            assert!(t.contains(&format!("\nplan_aprobado: {aprobado}\n")), "{t}");
-            assert_eq!(
-                t.ends_with("| start | manual | persona | 0.1 |\n"),
-                con_fila
-            );
-        }
-        let t = md("TASK-001", "planificada", None, Extra::default());
-        assert!(t.contains("\nmotivo: null\n"), "{t}");
-    }
-}
diff --git a/crates/tc2/src/config/mod.rs b/crates/tc2/src/config/mod.rs
index e36d5c8..a8edfbf 100644
--- a/crates/tc2/src/config/mod.rs
+++ b/crates/tc2/src/config/mod.rs
@@ -629,10 +629,7 @@ mod tests {
     /// fichero, `sin-config`.
     #[test]
     fn del_arbol_distingue_no_existe_de_no_se_lee() -> std::io::Result<()> {
-        let raiz = std::env::temp_dir()
-            .join("tc2-tests")
-            .join(format!("config-del-arbol-{}", std::process::id()));
-        let _ = std::fs::remove_dir_all(&raiz);
+        let raiz = crate::git::prueba::carpeta("config-del-arbol")?;
         std::fs::create_dir_all(raiz.join(".taskcode"))?;
         let sin = del_arbol(&raiz).err();
         let mut utf16 = vec![0xFF, 0xFE];
@@ -643,7 +640,6 @@ mod tests {
         );
         std::fs::write(raiz.join(RUTA), utf16)?;
         let ilegible = del_arbol(&raiz).err();
-        let _ = std::fs::remove_dir_all(&raiz);
         assert_eq!(
             sin.as_ref().map(|i| (i.resultado, i.valor("motivo"))),
             Some((Resultado::Rechazada, Some("sin-config")))
diff --git a/crates/tc2/src/desinstalar/mod.rs b/crates/tc2/src/desinstalar/mod.rs
index b908b45..263b209 100644
--- a/crates/tc2/src/desinstalar/mod.rs
+++ b/crates/tc2/src/desinstalar/mod.rs
@@ -603,15 +603,11 @@ mod tests {
     /// en espanol en `{error}`).
     #[test]
     fn cambio_desde_el_plan_en_ingles() -> std::io::Result<()> {
-        let dir = std::env::temp_dir()
-            .join("tc2-tests")
-            .join(format!("desinstalar-reescribir-{}", std::process::id()));
-        std::fs::create_dir_all(&dir)?;
+        let dir = crate::git::prueba::carpeta("desinstalar-reescribir")?;
         let ruta = dir.join(".profile");
         std::fs::write(&ruta, "cambiado por la persona\n")?;
         let r = reescribir(&ruta, b"original\n", b"");
         let ahora = std::fs::read_to_string(&ruta);
-        let _ = std::fs::remove_dir_all(&dir);
         assert_eq!(ahora?, "cambiado por la persona\n");
         let e = r.err().map(|m| {
             Mensaje::nuevo(&txt::FALLO_AL_APLICAR)
diff --git a/crates/tc2/src/desinstalar/puertos.rs b/crates/tc2/src/desinstalar/puertos.rs
index 9be575a..0763f20 100644
--- a/crates/tc2/src/desinstalar/puertos.rs
+++ b/crates/tc2/src/desinstalar/puertos.rs
@@ -239,10 +239,7 @@ mod tests {
     /// No toca el binario, el PATH ni el registro.
     #[test]
     fn el_auxiliar_real_borra_tras_salir_el_proceso() -> io::Result<()> {
-        let dir = std::env::temp_dir()
-            .join("tc2-tests")
-            .join(format!("autoborrado-{}", std::process::id()));
-        let _ = std::fs::remove_dir_all(&dir);
+        let dir = crate::git::prueba::carpeta("autoborrado")?;
         let sub = dir.join("carpeta con 'comilla' y $");
         std::fs::create_dir_all(&sub)?;
         let fichero = sub.join("tc2.exe");
@@ -264,7 +261,6 @@ mod tests {
         }
         let borrado = !fichero.exists() && !sub.exists();
         let tardo = inicio.elapsed();
-        let _ = std::fs::remove_dir_all(&dir);
         assert!(borrado, "tras {tardo:?} siguen el fichero o la carpeta");
         Ok(())
     }
diff --git a/crates/tc2/src/escritura.rs b/crates/tc2/src/escritura.rs
index 51f067b..1ffa089 100644
--- a/crates/tc2/src/escritura.rs
+++ b/crates/tc2/src/escritura.rs
@@ -75,27 +75,18 @@ fn renombrar(tmp: &Path, destino: &Path, esperas: &[Duration]) -> io::Result<()>
 #[cfg(test)]
 mod tests {
     use super::*;
-    use std::path::PathBuf;
-
-    fn carpeta(nombre: &str) -> PathBuf {
-        let d = std::env::temp_dir()
-            .join("tc2-tests")
-            .join(format!("escritura-{nombre}-{}", std::process::id()));
-        let _ = std::fs::remove_dir_all(&d);
-        d
-    }
+    use crate::git::prueba::carpeta;
 
     /// Crea la carpeta, sustituye el contenido y no deja temporales sueltos.
     #[test]
     fn de_una_vez_y_sin_temporales() -> io::Result<()> {
-        let d = carpeta("escribir");
+        let d = carpeta("escritura-escribir")?;
         let ruta = d.join("sub").join("f.json");
         atomica(&ruta, b"uno")?;
         atomica(&ruta, b"dos")?;
         assert_eq!(std::fs::read(&ruta)?, b"dos");
         let n = std::fs::read_dir(d.join("sub"))?.count();
         assert_eq!(n, 1);
-        let _ = std::fs::remove_dir_all(&d);
         Ok(())
     }
 
@@ -107,7 +98,7 @@ mod tests {
     fn reintenta_con_un_lector_abierto() -> io::Result<()> {
         use std::os::windows::fs::OpenOptionsExt;
         const FILE_SHARE_READ: u32 = 1;
-        let d = carpeta("lector");
+        let d = carpeta("escritura-lector")?;
         let ruta = d.join("f.json");
         atomica(&ruta, b"viejo")?;
         let abrir = || {
@@ -128,7 +119,6 @@ mod tests {
         atomica(&ruta, b"nuevo")?;
         let _ = hilo.join();
         assert_eq!(std::fs::read(&ruta)?, b"nuevo");
-        let _ = std::fs::remove_dir_all(&d);
         Ok(())
     }
 
@@ -136,7 +126,7 @@ mod tests {
     /// da el error, deja la carpeta como estaba y no deja el temporal.
     #[test]
     fn rename_que_falla_borra_el_temporal() -> io::Result<()> {
-        let d = carpeta("rename");
+        let d = carpeta("escritura-rename")?;
         let ruta = d.join("destino");
         std::fs::create_dir_all(&ruta)?;
         std::fs::write(ruta.join("dentro"), b"x")?;
@@ -147,7 +137,6 @@ mod tests {
             .filter_map(|e| e.ok().map(|e| e.file_name()))
             .collect();
         assert_eq!(nombres, vec![std::ffi::OsString::from("destino")]);
-        let _ = std::fs::remove_dir_all(&d);
         Ok(())
     }
 
@@ -157,8 +146,7 @@ mod tests {
     #[test]
     fn sigue_el_enlace_y_conserva_los_permisos() -> io::Result<()> {
         use std::os::unix::fs::PermissionsExt;
-        let d = carpeta("enlace");
-        std::fs::create_dir_all(&d)?;
+        let d = carpeta("escritura-enlace")?;
         let real = d.join("real");
         std::fs::write(&real, b"viejo")?;
         std::fs::set_permissions(&real, std::fs::Permissions::from_mode(0o600))?;
@@ -169,7 +157,6 @@ mod tests {
         assert_eq!(std::fs::read(&real)?, b"nuevo");
         let modo = std::fs::metadata(&real)?.permissions().mode() & 0o777;
         assert_eq!(modo, 0o600);
-        let _ = std::fs::remove_dir_all(&d);
         Ok(())
     }
 }
diff --git a/crates/tc2/src/estado/cerrojo.rs b/crates/tc2/src/estado/cerrojo.rs
index a6fda43..7777e77 100644
--- a/crates/tc2/src/estado/cerrojo.rs
+++ b/crates/tc2/src/estado/cerrojo.rs
@@ -66,11 +66,7 @@ mod tests {
     /// suelto en la carpeta comun.
     #[test]
     fn el_cerrojo_vive_en_la_carpeta_propia() -> std::io::Result<()> {
-        let comun = std::env::temp_dir()
-            .join("tc2-tests")
-            .join(format!("cerrojo-{}", std::process::id()));
-        let _ = std::fs::remove_dir_all(&comun);
-        std::fs::create_dir_all(&comun)?;
+        let comun = crate::git::prueba::carpeta("cerrojo")?;
         let tomado = Cerrojo::tomar(&comun, Duration::from_millis(100));
         assert!(tomado.is_ok(), "{tomado:?}");
         assert!(comun.join("taskcodetwo").join("estado.lock").is_file());
@@ -80,7 +76,6 @@ mod tests {
         }
         assert_eq!(sueltos, ["taskcodetwo"]);
         drop(tomado);
-        let _ = std::fs::remove_dir_all(&comun);
         Ok(())
     }
 }
diff --git a/crates/tc2/src/estado/dueno.rs b/crates/tc2/src/estado/dueno.rs
index 318768e..aebc1d2 100644
--- a/crates/tc2/src/estado/dueno.rs
+++ b/crates/tc2/src/estado/dueno.rs
@@ -144,8 +144,7 @@ pub fn con_arreglo(i: Informe) -> Informe {
 #[cfg(test)]
 mod tests {
     use super::*;
-    use crate::ciclo::prueba::{Extra, md};
-    use crate::estado::prueba::estado;
+    use crate::estado::prueba::{Extra, estado, md};
 
     /// A8-19: ida y vuelta de la operacion entera, sin `resto`, con uno y con
     /// uno que lleva `|`; las anotaciones malas no se leen.
diff --git a/crates/tc2/src/estado/frescura.rs b/crates/tc2/src/estado/frescura.rs
index 5036252..c57d47e 100644
--- a/crates/tc2/src/estado/frescura.rs
+++ b/crates/tc2/src/estado/frescura.rs
@@ -373,19 +373,12 @@ impl Frescura {
 mod tests {
     use super::*;
     use crate::contrato::Resultado;
+    use crate::git::prueba::carpeta;
     use crate::i18n::Idioma;
 
     /// 2026-11-17T16:04:12Z.
     const T: u64 = 1_794_931_452;
 
-    fn carpeta(nombre: &str) -> PathBuf {
-        let d = std::env::temp_dir()
-            .join("tc2-tests")
-            .join(format!("frescura-{nombre}-{}", std::process::id()));
-        let _ = std::fs::remove_dir_all(&d);
-        d
-    }
-
     /// 4D-10 (TASK-154): un solo reparto de la `Traida` para las escrituras.
     #[test]
     fn repartir_resuelve_reescrita_bloqueada_y_local_y_deja_el_resto() {
@@ -436,7 +429,7 @@ mod tests {
 
     #[test]
     fn marca_ida_y_vuelta() -> std::io::Result<()> {
-        let comun = carpeta("ida");
+        let comun = carpeta("frescura-ida")?;
         let m = Marca::en(&comun);
         assert_eq!(m.ruta(), comun.join("taskcodetwo").join("sincronizacion"));
         assert_eq!(m.leer(), None, "sin fichero es nunca");
@@ -450,13 +443,12 @@ mod tests {
             .map(|e| e.file_name())
             .collect();
         assert_eq!(sueltos.len(), 1, "{sueltos:?}");
-        let _ = std::fs::remove_dir_all(&comun);
         Ok(())
     }
 
     #[test]
     fn marca_corrupta_o_enorme_es_nunca() -> std::io::Result<()> {
-        let comun = carpeta("corrupta");
+        let comun = carpeta("frescura-corrupta")?;
         let m = Marca::en(&comun);
         std::fs::create_dir_all(comun.join("taskcodetwo"))?;
         for malo in [
@@ -473,7 +465,6 @@ mod tests {
         }
         std::fs::write(m.ruta(), "1794931452")?;
         assert_eq!(m.leer(), Some(T), "sin salto final tambien vale");
-        let _ = std::fs::remove_dir_all(&comun);
         Ok(())
     }
 
@@ -481,7 +472,7 @@ mod tests {
     /// es «nunca», tambien sin red: nunca mas fresca de lo real.
     #[test]
     fn marca_del_futuro_es_nunca() -> std::io::Result<()> {
-        let comun = carpeta("futuro");
+        let comun = carpeta("frescura-futuro")?;
         let m = Marca::en(&comun);
         m.registrar(T + 1)?;
         assert_eq!(m.leer_en(T), None, "un segundo despues de ahora");
@@ -494,7 +485,6 @@ mod tests {
             sincronizado: m.leer(),
         };
         assert_eq!(f.texto(), "nunca");
-        let _ = std::fs::remove_dir_all(&comun);
         Ok(())
     }
 
diff --git a/crates/tc2/src/estado/montaje.rs b/crates/tc2/src/estado/montaje.rs
index bad3e22..38a0932 100644
--- a/crates/tc2/src/estado/montaje.rs
+++ b/crates/tc2/src/estado/montaje.rs
@@ -301,22 +301,13 @@ fn denegada(f: FalloRemoto, detalle: &str) -> Informe {
 #[cfg(test)]
 mod tests {
     use super::*;
-    use crate::git::prueba::{R, aislar, sh};
+    use crate::git::prueba::{Carpeta, R, aislar, carpeta, sh};
     use std::process::{Command, Stdio};
 
     fn utf8(p: &Path) -> R<&str> {
         Ok(p.to_str().ok_or("ruta no UTF-8")?)
     }
 
-    /// Carpeta temporal propia de cada test (se borra al empezar y al acabar).
-    fn carpeta(nombre: &str) -> PathBuf {
-        let d = std::env::temp_dir()
-            .join("tc2-tests")
-            .join(format!("montaje-{nombre}-{}", std::process::id()));
-        let _ = std::fs::remove_dir_all(&d);
-        d
-    }
-
     /// Commit en el bare con un fichero `f` de contenido `texto` y los padres
     /// dados (ninguno: huerfano).
     fn commit_en_bare(raiz: &Path, bare: &Path, texto: &str, padres: &[&str]) -> R<String> {
@@ -351,8 +342,8 @@ mod tests {
     /// Un bare con `main` y la rama de estado, y un clon que solo tiene
     /// `refs/remotes/origin/taskcodetwo/tareas` (sin rama local). Devuelve
     /// (raiz, bare, clon, commit de la rama de estado).
-    fn escenario(nombre: &str) -> R<(PathBuf, PathBuf, PathBuf, String)> {
-        let raiz = carpeta(nombre);
+    fn escenario(nombre: &str) -> R<(Carpeta, PathBuf, PathBuf, String)> {
+        let raiz = carpeta(&format!("montaje-{nombre}"))?;
         let bare = raiz.join("remoto.git");
         let clon = raiz.join("clon");
         std::fs::create_dir_all(&bare)?;
@@ -446,7 +437,6 @@ mod tests {
             sh(&raiz, &bare, &["rev-parse", &format!("refs/heads/{RAMA}")])?,
             huerfano
         );
-        let _ = std::fs::remove_dir_all(&raiz);
         Ok(())
     }
 
@@ -478,7 +468,6 @@ mod tests {
             sh(&raiz, &bare, &["rev-parse", &format!("refs/heads/{RAMA}")])?,
             siguiente
         );
-        let _ = std::fs::remove_dir_all(&raiz);
         Ok(())
     }
 }
diff --git a/crates/tc2/src/estado/prueba.rs b/crates/tc2/src/estado/prueba.rs
index 267ca84..9eacca1 100644
--- a/crates/tc2/src/estado/prueba.rs
+++ b/crates/tc2/src/estado/prueba.rs
@@ -1,10 +1,77 @@
 //! Soporte comun de los tests unitarios de las operaciones sobre la rama de
 //! estado (A8-18): el doble [`EnMemoria`] y los ayudantes para montarlo y
-//! leer lo que devuelve una operacion.
+//! leer lo que devuelve una operacion, el catalogo vacio de los escenarios
+//! con git real (4D-30), y el instante fijo, la persona de los escenarios, el
+//! `tarea.md` de partida y la fila de transicion que anade una operacion
+//! (A7-04; aqui desde 4D-31, antes en `ciclo::prueba`).
 
 use std::collections::BTreeMap;
 
-use super::{Cambio, Estado, Fallo};
+use super::{Cambio, Estado, Fallo, Operacion};
+use crate::grafo::DESCARTADA;
+use crate::identidad::{Cuenta, Quien};
+use crate::plataforma::Proveedor;
+use crate::tarea::{Asignado, Cuerpo, Tarea};
+
+/// Catalogo de anotaciones que no reconoce ninguna.
+pub(crate) fn sin_catalogo(_: &str) -> Option<Box<dyn Operacion>> {
+    None
+}
+
+/// 2026-11-17T10:20:30Z.
+pub(crate) const AHORA: u64 = 1_794_910_830;
+
+/// Cuenta de GitHub con ese id y login.
+pub(crate) fn cuenta(id: u64, login: &str) -> Cuenta {
+    Cuenta {
+        proveedor: Proveedor::GitHub,
+        id,
+        login: login.to_owned(),
+    }
+}
+
+/// Ana desde su agente (sin terminal).
+pub(crate) fn ana() -> Quien {
+    Quien::Agente(cuenta(7, "ana"))
+}
+
+/// Lo que cambia entre los `tarea.md` de partida de cada modulo.
+#[derive(Default)]
+pub(crate) struct Extra {
+    /// `plan_aprobado: true`.
+    pub(crate) plan_aprobado: bool,
+    /// Una fila de transicion `start` de hace tantos segundos (respecto a
+    /// [`AHORA`]); sin ella, la tabla de transiciones queda vacia.
+    pub(crate) hace: Option<u64>,
+}
+
+/// Un `tarea.md` con ese estado y asignado, su rama y lo que diga `extra`.
+/// Una descartada lleva el motivo `el de entonces`.
+pub(crate) fn md(id: &str, estado: &str, asignado: Option<Asignado>, extra: Extra) -> String {
+    let mut t = Tarea::nueva(id, &format!("Tarea {id}"), "2026-11-01");
+    t.estado = estado.to_owned();
+    if estado == DESCARTADA {
+        t.motivo = Some("el de entonces".to_owned());
+    }
+    t.plan_aprobado = extra.plan_aprobado;
+    t.asignado_a = asignado;
+    t.rama = Some(crate::alta::rama_de(id, &t.tipo, &t.titulo));
+    let fila = extra.hace.map_or_else(String::new, |hace| {
+        format!(
+            "| {} | start | manual | persona | 0.1 |\n",
+            crate::fecha::instante(AHORA - hace)
+        )
+    });
+    t.escribir(&Cuerpo::plantilla()) + &fila
+}
+
+/// La fila de transicion de `fase` que anade `por` en [`AHORA`].
+pub(crate) fn fila(fase: &str, por: &str) -> String {
+    format!(
+        "| 2026-11-17T10:20:30Z | {fase} | manual | {por} | {} |\n",
+        crate::VERSION
+    )
+}
 
 /// Estado en memoria: ruta -> contenido.
 pub(crate) struct EnMemoria(pub(crate) BTreeMap<String, String>);
@@ -55,3 +122,31 @@ pub(crate) fn texto(r: &Result<Vec<Cambio>, Fallo>) -> String {
         otro => format!("{otro:?}"),
     }
 }
+
+#[cfg(test)]
+mod tests {
+    use super::*;
+
+    /// El `tarea.md` de partida: una descartada lleva siempre el motivo
+    /// `el de entonces` (un solo literal en los dos modulos, A7-04); `extra`
+    /// solo cambia `plan_aprobado` y la fila de transicion.
+    #[test]
+    fn md_de_partida() {
+        let liberar = Extra {
+            plan_aprobado: true,
+            hace: Some(0),
+        };
+        for extra in [Extra::default(), liberar] {
+            let (aprobado, con_fila) = (extra.plan_aprobado, extra.hace.is_some());
+            let t = md("TASK-001", DESCARTADA, None, extra);
+            assert!(t.contains("\nmotivo: \"el de entonces\"\n"), "{t}");
+            assert!(t.contains(&format!("\nplan_aprobado: {aprobado}\n")), "{t}");
+            assert_eq!(
+                t.ends_with("| start | manual | persona | 0.1 |\n"),
+                con_fila
+            );
+        }
+        let t = md("TASK-001", "planificada", None, Extra::default());
+        assert!(t.contains("\nmotivo: null\n"), "{t}");
+    }
+}
diff --git a/crates/tc2/src/git/estado.rs b/crates/tc2/src/git/estado.rs
index 836a65f..ec6571f 100644
--- a/crates/tc2/src/git/estado.rs
+++ b/crates/tc2/src/git/estado.rs
@@ -498,14 +498,12 @@ mod tests {
 #[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
 mod tests_stdin {
     use super::*;
-    use crate::git::prueba::{aislar, entorno, sh};
+    use crate::git::prueba::{Carpeta, aislar, carpeta, entorno, sh};
     use crate::i18n::Idioma;
 
     /// Repo vacio de verdad en una carpeta temporal propia.
-    fn repo(nombre: &str) -> PathBuf {
-        let d = std::env::temp_dir().join(format!("tc2-estado-{nombre}-{}", std::process::id()));
-        let _ = std::fs::remove_dir_all(&d);
-        std::fs::create_dir_all(&d).unwrap();
+    fn repo(nombre: &str) -> Carpeta {
+        let d = carpeta(&format!("estado-{nombre}")).unwrap();
         aislar(&d).unwrap();
         sh(&d, &d, &["init", "-q"]).unwrap();
         d
@@ -537,7 +535,6 @@ mod tests_stdin {
                 "n={n}"
             );
         }
-        let _ = std::fs::remove_dir_all(&d);
     }
 
     /// Git falso que delega en el real salvo lo que intercepte su guion:
@@ -588,7 +585,6 @@ mod tests_stdin {
         assert!(i.linea().contains("git=cat-file"), "{}", i.linea());
         let diag = i.diagnostico_en(Idioma::Es).unwrap_or_default();
         assert!(diag.contains("fatal: x"), "{diag}");
-        let _ = std::fs::remove_dir_all(&d);
     }
 
     /// TASK-127: si `hash-object` devuelve menos shas que ficheros,
@@ -617,7 +613,6 @@ mod tests_stdin {
             "{:?}",
             git.registro()
         );
-        let _ = std::fs::remove_dir_all(&d);
     }
 
     /// MEN-2 de TASK-037: con un cambio que modifica el fichero del
@@ -683,7 +678,6 @@ mod tests_stdin {
             cuerpo.ends_with(&format!("Operacion: approve|x\nPlan-Blob: {nuevo}\n")),
             "{cuerpo}"
         );
-        let _ = std::fs::remove_dir_all(&d);
     }
 
     /// TASK-127: si git falla con la entrada por stdin, `con_entrada` da
@@ -730,6 +724,5 @@ mod tests_stdin {
         );
         let shas = String::from_utf8(r.expect("hash-object de un fichero que existe")).unwrap();
         assert_eq!(shas.trim().len(), 40, "{shas}");
-        let _ = std::fs::remove_dir_all(&d);
     }
 }
diff --git a/crates/tc2/src/git/mod.rs b/crates/tc2/src/git/mod.rs
index 0eae5aa..7c2d0ab 100644
--- a/crates/tc2/src/git/mod.rs
+++ b/crates/tc2/src/git/mod.rs
@@ -296,24 +296,16 @@ mod tests {
     /// `fetch` que fallo.
     #[test]
     fn traer_solo_hace_fetch_con_remoto() -> prueba::R<()> {
-        let raiz = std::env::temp_dir()
-            .join("tc2-tests")
-            .join(format!("git-traer-{}", std::process::id()));
-        let _ = std::fs::remove_dir_all(&raiz);
-        std::fs::create_dir_all(&raiz)?;
+        let raiz = prueba::carpeta("git-traer")?;
         prueba::aislar(&raiz)?;
-        let r = (|| -> prueba::R<(Result<PathBuf, Informe>, Result<PathBuf, Informe>)> {
-            prueba::sh(&raiz, &raiz, &["init", "-q", "-b", "develop", "clon"])?;
-            let clon = raiz.join("clon");
-            let git = Git::nuevo().con_entorno(prueba::entorno(&raiz));
-            let sin = traer(&git, &clon, "plan");
-            let falta = raiz.join("no-existe.git");
-            let url = falta.to_str().ok_or("ruta no UTF-8")?;
-            prueba::sh(&raiz, &clon, &["remote", "add", "origin", url])?;
-            Ok((sin, traer(&git, &clon, "plan")))
-        })();
-        let _ = std::fs::remove_dir_all(&raiz);
-        let (sin, con) = r?;
+        prueba::sh(&raiz, &raiz, &["init", "-q", "-b", "develop", "clon"])?;
+        let clon = raiz.join("clon");
+        let git = Git::nuevo().con_entorno(prueba::entorno(&raiz));
+        let sin = traer(&git, &clon, "plan");
+        let falta = raiz.join("no-existe.git");
+        let url = falta.to_str().ok_or("ruta no UTF-8")?;
+        prueba::sh(&raiz, &clon, &["remote", "add", "origin", url])?;
+        let con = traer(&git, &clon, "plan");
         let principal = sin.map_err(|i| i.linea())?;
         assert!(principal.ends_with("clon"), "{principal:?}");
         let i = con
diff --git a/crates/tc2/src/git/prueba.rs b/crates/tc2/src/git/prueba.rs
index 52eaafe..bcf4e5b 100644
--- a/crates/tc2/src/git/prueba.rs
+++ b/crates/tc2/src/git/prueba.rs
@@ -1,14 +1,48 @@
 //! Soporte comun de los tests unitarios que lanzan git de sistema (A8-20):
 //! la configuracion aislada de la del usuario y el git con el que se
-//! preparan los escenarios. Los tests de integracion tienen el suyo en
-//! `tests/comun` (otro crate).
+//! preparan los escenarios, y la carpeta temporal de cada test (4D-30). Los
+//! tests de integracion tienen el suyo en `tests/comun` (otro crate).
 
 use std::ffi::OsString;
-use std::path::Path;
+use std::path::{Path, PathBuf};
 use std::process::Command;
 
 pub(crate) type R<T> = Result<T, Box<dyn std::error::Error>>;
 
+/// Carpeta temporal propia de un test unitario; se borra al soltarla, tambien
+/// si el test falla antes de acabar.
+pub(crate) struct Carpeta(PathBuf);
+
+impl std::ops::Deref for Carpeta {
+    type Target = Path;
+    fn deref(&self) -> &Path {
+        &self.0
+    }
+}
+
+impl AsRef<Path> for Carpeta {
+    fn as_ref(&self) -> &Path {
+        &self.0
+    }
+}
+
+impl Drop for Carpeta {
+    fn drop(&mut self) {
+        let _ = std::fs::remove_dir_all(&self.0);
+    }
+}
+
+/// Crea vacia `temp_dir/tc2-tests/{nombre}-{pid}` (nunca en la raiz de
+/// `C:\`), borrando lo que quedara de otra ejecucion.
+pub(crate) fn carpeta(nombre: &str) -> std::io::Result<Carpeta> {
+    let ruta = std::env::temp_dir()
+        .join("tc2-tests")
+        .join(format!("{nombre}-{}", std::process::id()));
+    let _ = std::fs::remove_dir_all(&ruta);
+    std::fs::create_dir_all(&ruta)?;
+    Ok(Carpeta(ruta))
+}
+
 /// Configuracion de git aislada de la del usuario.
 pub(crate) const CONFIG: &str = "[user]\n\tname = Prueba\n\temail = prueba@example.com\n[core]\n\tautocrlf = false\n[init]\n\tdefaultBranch = develop\n[commit]\n\tgpgsign = false\n[tag]\n\tgpgsign = false\n";
 
@@ -51,31 +85,41 @@ mod tests {
     /// `sh` lee la configuracion que deja `aislar`, no la del usuario.
     #[test]
     fn sh_lee_la_configuracion_aislada() -> R<()> {
-        let raiz = std::env::temp_dir()
-            .join("tc2-tests")
-            .join(format!("git-prueba-{}", std::process::id()));
-        let _ = std::fs::remove_dir_all(&raiz);
-        std::fs::create_dir_all(&raiz)?;
+        let raiz = carpeta("git-prueba")?;
         aislar(&raiz)?;
-        let email = sh(&raiz, &raiz, &["config", "user.email"]);
-        let _ = std::fs::remove_dir_all(&raiz);
-        assert_eq!(email?, "prueba@example.com");
+        assert_eq!(
+            sh(&raiz, &raiz, &["config", "user.email"])?,
+            "prueba@example.com"
+        );
         Ok(())
     }
 
     /// Un git que falla da `Err` con la orden en el mensaje, no un `Ok` vacio.
     #[test]
     fn sh_con_un_git_que_falla_da_error() -> R<()> {
-        let raiz = std::env::temp_dir()
-            .join("tc2-tests")
-            .join(format!("git-prueba-falla-{}", std::process::id()));
-        let _ = std::fs::remove_dir_all(&raiz);
-        std::fs::create_dir_all(&raiz)?;
+        let raiz = carpeta("git-prueba-falla")?;
         aislar(&raiz)?;
         let r = sh(&raiz, &raiz, &["orden-que-no-existe"]);
-        let _ = std::fs::remove_dir_all(&raiz);
         let e = r.err().ok_or("sh tenia que fallar")?;
         assert!(e.to_string().contains("orden-que-no-existe"), "{e}");
         Ok(())
     }
+
+    /// 4D-30: `carpeta` deja la ruta vacia aunque quedara algo de otra
+    /// ejecucion, y soltar la [`Carpeta`] la borra.
+    #[test]
+    fn carpeta_nace_vacia_y_se_borra_al_soltarla() -> R<()> {
+        let ruta = {
+            let d = carpeta("git-prueba-carpeta")?;
+            std::fs::write(d.join("resto"), "x")?;
+            d.to_path_buf()
+        };
+        assert!(!ruta.exists(), "{ruta:?} sigue tras soltar la Carpeta");
+        std::fs::create_dir_all(&ruta)?;
+        std::fs::write(ruta.join("resto"), "x")?;
+        let d = carpeta("git-prueba-carpeta")?;
+        assert!(d.is_dir());
+        assert_eq!(std::fs::read_dir(&d)?.count(), 0);
+        Ok(())
+    }
 }
diff --git a/crates/tc2/src/huella.rs b/crates/tc2/src/huella.rs
index 70e3bc4..36cb1e8 100644
--- a/crates/tc2/src/huella.rs
+++ b/crates/tc2/src/huella.rs
@@ -168,14 +168,10 @@ mod tests {
 
     #[test]
     fn dir_propio_crea_la_carpeta() -> io::Result<()> {
-        let comun = std::env::temp_dir()
-            .join("tc2-tests")
-            .join(format!("huella-{}", std::process::id()));
-        let _ = std::fs::remove_dir_all(&comun);
+        let comun = crate::git::prueba::carpeta("huella")?;
         let d = dir_propio(&comun)?;
         assert_eq!(d, comun.join("taskcodetwo"));
         assert!(d.is_dir());
-        let _ = std::fs::remove_dir_all(&comun);
         Ok(())
     }
 }
diff --git a/crates/tc2/src/identidad.rs b/crates/tc2/src/identidad.rs
index 8add2d9..bbfe0ed 100644
--- a/crates/tc2/src/identidad.rs
+++ b/crates/tc2/src/identidad.rs
@@ -605,6 +605,7 @@ pub fn resolver(e: Entorno<'_>) -> Paso<Quien> {
 #[cfg(test)]
 mod tests {
     use super::*;
+    use crate::git::prueba::{R, carpeta};
     use crate::plataforma::prueba::{Doble, Parcial};
     use std::cell::Cell;
 
@@ -634,21 +635,13 @@ mod tests {
         }
     }
 
-    fn carpeta(nombre: &str) -> PathBuf {
-        let d = std::env::temp_dir()
-            .join("tc2-tests")
-            .join(format!("identidad-{nombre}-{}", std::process::id()));
-        let _ = std::fs::remove_dir_all(&d);
-        d
-    }
-
     const AHORA: u64 = 1_800_000_000;
 
     /// C2 de TASK-116: la cache se escribe en `<comun>/taskcodetwo/` y no
     /// deja nada suelto en la carpeta comun.
     #[test]
-    fn la_cache_vive_en_la_carpeta_propia() {
-        let d = carpeta("huella");
+    fn la_cache_vive_en_la_carpeta_propia() -> std::io::Result<()> {
+        let d = carpeta("identidad-huella")?;
         let cache = Cache::en(&d);
         assert_eq!(cache.ruta(), d.join("taskcodetwo").join("identidad.yml"));
         let ana = Cuenta {
@@ -665,14 +658,14 @@ mod tests {
             .map(|e| e.file_name())
             .collect();
         assert_eq!(sueltos, ["taskcodetwo"]);
-        let _ = std::fs::remove_dir_all(&d);
+        Ok(())
     }
 
     /// C6: una cuenta `Bot` (o `web-flow`, o fuera de la lista) nunca acaba
     /// en `asignado_a`: error tipado. Sin terminal, `Quien` es `Agente` y la
     /// transicion lleva `decidido_por: agente`; con terminal, `persona`.
     #[test]
-    fn bot_nunca_asignado_y_sin_tty_es_agente() {
+    fn bot_nunca_asignado_y_sin_tty_es_agente() -> std::io::Result<()> {
         let personas = Personas::nuevas([7, 8]);
         let u = |login: &str, id, tipo: &str| Usuario {
             login: login.to_owned(),
@@ -697,7 +690,8 @@ mod tests {
             Err(NoAsignable::LoginNoValido)
         );
         let bot = Falsa::de("ci[bot]", 7, "Bot");
-        let cache = Cache::en(&carpeta("bot"));
+        let d = carpeta("identidad-bot")?;
+        let cache = Cache::en(&d);
         let r = quien_ejecuta(&bot, gh, &personas, &cache, true, AHORA);
         assert_eq!(
             r.err().map(|i| i.linea()).as_deref(),
@@ -728,18 +722,19 @@ mod tests {
         assert_eq!(q.as_ref().map(Quien::decidido_por), Ok("agente"));
         assert_eq!(q.map(|q| q.cuenta().clone()), Ok(cuenta));
         assert_eq!(ana.0.llamadas.get(), antes, "sin terminal no hay llamadas");
-        let _ = std::fs::remove_dir_all(carpeta("bot"));
+        Ok(())
     }
 
     /// C7 (biblioteca): cache que falta, caducada, del futuro, de otra
     /// plataforma o de alguien que ya no esta en la lista: rechazada pidiendo
     /// `tc2 identidad`. El login sale de la lista si esta (renombrado).
     #[test]
-    fn cache_vigencia_y_rechazos() -> Result<(), Informe> {
-        let d = carpeta("cache");
+    fn cache_vigencia_y_rechazos() -> R<()> {
+        let d = carpeta("identidad-cache")?;
         let cache = Cache::en(&d);
         let gh = Proveedor::GitHub;
-        let personas = Personas::leer("personas:\n  - {id: 7, login: \"ana-nueva\"}\n")?;
+        let personas = Personas::leer("personas:\n  - {id: 7, login: \"ana-nueva\"}\n")
+            .map_err(|i| i.linea())?;
         let p = Falsa::de("x", 1, "User");
         let linea = |ahora| {
             quien_ejecuta(&p, gh, &personas, &cache, false, ahora)
@@ -779,7 +774,6 @@ mod tests {
         assert!(std::fs::write(cache.ruta(), "---\nid: x\n").is_ok());
         assert!(cache.leer().is_none());
         assert!(linea(AHORA).ends_with("cache=falta"));
-        let _ = std::fs::remove_dir_all(&d);
         Ok(())
     }
 
@@ -811,8 +805,8 @@ mod tests {
     /// La cache se lee con tope (64 KiB): mayor, cuenta como ausente. Un
     /// login de mas de 255 caracteres no vale ni en la API ni en la cache.
     #[test]
-    fn cache_con_tope_y_login_con_longitud_maxima() {
-        let d = carpeta("tope");
+    fn cache_con_tope_y_login_con_longitud_maxima() -> std::io::Result<()> {
+        let d = carpeta("identidad-tope")?;
         let cache = Cache::en(&d);
         let cuenta = |login: &str| Cuenta {
             proveedor: Proveedor::GitHub,
@@ -850,7 +844,7 @@ mod tests {
         assert!(cache.leer().is_some());
         assert_eq!(cache.guardar(&cuenta(&largo), AHORA), Ok(()));
         assert!(cache.leer().is_none(), "login de mas en la cache: ausente");
-        let _ = std::fs::remove_dir_all(&d);
+        Ok(())
     }
 
     #[test]
diff --git a/crates/tc2/src/init/aplicar.rs b/crates/tc2/src/init/aplicar.rs
index 25144a4..13f0166 100644
--- a/crates/tc2/src/init/aplicar.rs
+++ b/crates/tc2/src/init/aplicar.rs
@@ -179,21 +179,18 @@ fn ramas_raiz(
 #[cfg(test)]
 mod tests {
     use super::*;
+    use crate::git::prueba::carpeta;
     use crate::i18n::Idioma;
 
     /// A7-07: un fichero que alguien creo despues del plan no se pisa, y el
     /// diagnostico sale entero en ingles con `en`.
     #[test]
     fn escribir_nuevo_sobre_uno_existente_en_ingles() -> std::io::Result<()> {
-        let dir = std::env::temp_dir()
-            .join("tc2-tests")
-            .join(format!("init-escribir-{}", std::process::id()));
-        std::fs::create_dir_all(&dir)?;
+        let dir = carpeta("init-escribir")?;
         let ruta = dir.join("config.yml");
         std::fs::write(&ruta, "de otra persona\n")?;
         let r = escribir_nuevo(&ruta, "de tc2\n");
         let ahora = std::fs::read_to_string(&ruta);
-        let _ = std::fs::remove_dir_all(&dir);
         assert_eq!(ahora?, "de otra persona\n");
         let r_txt = ruta.display().to_string();
         let e = r.err().map(|m| {
@@ -215,11 +212,9 @@ mod tests {
     /// llega como mensaje y sale en ingles con `en`, igual que el
     /// diagnostico del informe de git (no un texto ya puesto en espanol).
     #[test]
-    fn fallo_de_git_al_excluir_en_ingles() {
-        let principal = std::env::temp_dir()
-            .join("tc2-tests")
-            .join(format!("init-excluir-no-existe-{}", std::process::id()));
-        let _ = std::fs::remove_dir_all(&principal);
+    fn fallo_de_git_al_excluir_en_ingles() -> std::io::Result<()> {
+        let d = carpeta("init-excluir")?;
+        let principal = d.join("no-existe");
         let git = Git::nuevo();
         let credenciales = crate::plataforma::de_entorno;
         let c = Contexto {
@@ -243,6 +238,7 @@ mod tests {
         );
         assert!(en.is_some() && es != en, "{es:?} {en:?}");
         assert_eq!(r.err().map(|m| m.texto(Idioma::En)), en);
+        Ok(())
     }
 
     /// A7-07: el informe de un paso que falla entra en `{error}` como
diff --git a/crates/tc2/src/inventario.rs b/crates/tc2/src/inventario.rs
index 0d3e659..a666d3e 100644
--- a/crates/tc2/src/inventario.rs
+++ b/crates/tc2/src/inventario.rs
@@ -1047,16 +1047,11 @@ mod tests {
 
     /// Carpeta temporal propia que se borra al terminar (nunca el `.claude`
     /// real).
-    struct Tmp(PathBuf);
+    struct Tmp(crate::git::prueba::Carpeta);
 
     impl Tmp {
-        fn nueva(nombre: &str) -> Self {
-            let p = std::env::temp_dir()
-                .join("tc2-tests")
-                .join(format!("inventario-{nombre}-{}", std::process::id()));
-            let _ = std::fs::remove_dir_all(&p);
-            std::fs::create_dir_all(&p).unwrap_or_default();
-            Self(p)
+        fn nueva(nombre: &str) -> std::io::Result<Self> {
+            crate::git::prueba::carpeta(&format!("inventario-{nombre}")).map(Self)
         }
 
         fn escribir(&self, rel: &str, texto: &str) {
@@ -1068,12 +1063,6 @@ mod tests {
         }
     }
 
-    impl Drop for Tmp {
-        fn drop(&mut self) {
-            let _ = std::fs::remove_dir_all(&self.0);
-        }
-    }
-
     fn skill(nombre: &str) -> String {
         format!("---\nname: {nombre}\ndescription: x\n---\n# cuerpo\n")
     }
@@ -1133,8 +1122,8 @@ mod tests {
     /// de otro proyecto; ordenado por (tipo, id); un `name:` distinto del de
     /// su carpeta da el id del frontmatter con aviso.
     #[test]
-    fn lee_lo_instalado_y_habilitado() {
-        let m = Tmp::nueva("c1");
+    fn lee_lo_instalado_y_habilitado() -> std::io::Result<()> {
+        let m = Tmp::nueva("c1")?;
         let claude = m.0.join("claude");
         let raiz = m.0.join("proyecto");
         let bueno = m.0.join("cache").join("bueno");
@@ -1219,13 +1208,14 @@ mod tests {
             lineas(&solo),
             ["skill local proyecto", "agente general-purpose integrado"]
         );
+        Ok(())
     }
 
     /// C8: `installed_plugins.json` corrupto o un `installPath` que no existe
     /// quedan como ilegibles con su motivo; el plugin no cuenta.
     #[test]
-    fn plugins_ilegibles_no_cuentan() {
-        let m = Tmp::nueva("c8");
+    fn plugins_ilegibles_no_cuentan() -> std::io::Result<()> {
+        let m = Tmp::nueva("c8")?;
         let claude = m.0.join("claude");
         m.escribir("claude/plugins/installed_plugins.json", "{ no es json");
         let l = leer(Some(&claude), &m.0);
@@ -1259,6 +1249,7 @@ mod tests {
         m.escribir("claude/plugins/installed_plugins.json", "[1, 2]");
         let l = leer(Some(&claude), &m.0);
         assert_eq!(l.ilegibles[0].motivo, "formato-desconocido");
+        Ok(())
     }
 
     /// Plugins sincronizados desde claude.ai (`plugins/synced/<cuenta>/`):
@@ -1268,8 +1259,8 @@ mod tests {
     /// manifiesto corrupto o un plugin sin carpeta quedan como ilegibles; con
     /// `syncClaudeAiPlugins: false` no se lee nada.
     #[test]
-    fn sincronizados_desde_claude_ai() {
-        let m = Tmp::nueva("sincronizados");
+    fn sincronizados_desde_claude_ai() -> std::io::Result<()> {
+        let m = Tmp::nueva("sincronizados")?;
         let claude = m.0.join("claude");
         let bueno = m.0.join("cache").join("bueno");
         m.escribir("cache/bueno/skills/rev/SKILL.md", &skill("rev"));
@@ -1368,19 +1359,20 @@ mod tests {
         let l = leer(Some(&claude), &m.0.join("p"));
         assert!(l.inventario.plugin("data").is_none());
         assert!(l.ilegibles.is_empty(), "{:?}", l.ilegibles);
+        Ok(())
     }
 
     /// C10 (parte de biblioteca): el mismo contenido creado en otro orden da
     /// el mismo inventario y la misma huella; otro contenido, otra huella.
     #[test]
-    fn determinista_con_otro_orden_de_creacion() {
+    fn determinista_con_otro_orden_de_creacion() -> std::io::Result<()> {
         let nombres = ["c", "a", "b"];
         let mut huellas = Vec::new();
         for (i, orden) in [nombres, [nombres[2], nombres[1], nombres[0]]]
             .iter()
             .enumerate()
         {
-            let m = Tmp::nueva(&format!("c10-{i}"));
+            let m = Tmp::nueva(&format!("c10-{i}"))?;
             for n in orden {
                 m.escribir(&format!("claude/skills/{n}/SKILL.md"), &skill(n));
                 m.escribir(&format!("claude/agents/ag-{n}.md"), "x");
@@ -1398,6 +1390,7 @@ mod tests {
             Vec::new(),
         );
         assert_ne!(otro.huella(), huellas[0].0);
+        Ok(())
     }
 
     fn incidencias(v: &[Incidencia]) -> Vec<String> {
@@ -1409,8 +1402,8 @@ mod tests {
     /// de un plugin apagado no cuenta; un fichero sin `version: 2` no se
     /// interpreta.
     #[test]
-    fn entrada_de_plugin_que_no_es_lista() {
-        let m = Tmp::nueva("h1");
+    fn entrada_de_plugin_que_no_es_lista() -> std::io::Result<()> {
+        let m = Tmp::nueva("h1")?;
         let claude = m.0.join("claude");
         let bueno = m.0.join("cache").join("bueno");
         m.escribir("cache/bueno/skills/rev/SKILL.md", &skill("rev"));
@@ -1453,6 +1446,7 @@ mod tests {
             );
             assert!(l.inventario.plugins().is_empty());
         }
+        Ok(())
     }
 
     /// A5-02 (TASK-143): la carpeta del plugin habilitado sale de una sola
@@ -1460,8 +1454,8 @@ mod tests {
     /// proyecto delante de la de usuario, el inventario guarda la de usuario
     /// y el catalogo lee las revisoras de esa, sin `version` y con la misma.
     #[test]
-    fn la_carpeta_del_plugin_es_la_del_scope_del_proyecto() {
-        let m = Tmp::nueva("a5-02");
+    fn la_carpeta_del_plugin_es_la_del_scope_del_proyecto() -> std::io::Result<()> {
+        let m = Tmp::nueva("a5-02")?;
         let claude = m.0.join("claude");
         let raiz = m.0.join("proyecto");
         let a = m.0.join("cache").join("a");
@@ -1493,6 +1487,7 @@ mod tests {
                 .collect();
             assert_eq!(ids, ["p:de-b"], "{version:?}");
         }
+        Ok(())
     }
 
     /// A5-01 (TASK-143): `skills_de` es la unica lectura de skills de una
@@ -1500,8 +1495,8 @@ mod tests {
     /// prefijo del plugin, tambien por el catalogo (C8); una legible da las
     /// mismas entradas y avisos que [`leer`].
     #[test]
-    fn skills_de_una_carpeta_deja_incidencias() {
-        let m = Tmp::nueva("a5-01");
+    fn skills_de_una_carpeta_deja_incidencias() -> std::io::Result<()> {
+        let m = Tmp::nueva("a5-01")?;
         m.escribir("p/skills", "no soy una carpeta");
         let roto = m.0.join("p").join("skills");
         let o = Origen::Plugin {
@@ -1534,14 +1529,15 @@ mod tests {
         assert_eq!(v.iter().map(|x| &x.entrada).collect::<Vec<_>>(), skills);
         assert_eq!((il, av), (l.ilegibles, l.avisos));
         assert!(v.iter().all(|x| x.cabecera.starts_with("---\nname: ")));
+        Ok(())
     }
 
     /// H2 (ronda 1): una carpeta `skills` o `agents` que no se puede listar
     /// (aqui, un fichero en su lugar: `read_dir` falla sin ser `NotFound`,
     /// como sin permiso) es una incidencia `no-se-lee`, no una carpeta vacia.
     #[test]
-    fn carpeta_que_no_se_lista_es_ilegible() {
-        let m = Tmp::nueva("h2");
+    fn carpeta_que_no_se_lista_es_ilegible() -> std::io::Result<()> {
+        let m = Tmp::nueva("h2")?;
         let claude = m.0.join("claude");
         m.escribir("claude/skills", "no soy una carpeta");
         m.escribir("claude/agents/ag.md", "x");
@@ -1564,13 +1560,14 @@ mod tests {
         // Una carpeta que no existe sigue sin ser incidencia.
         let l = leer(Some(&m.0.join("no-existe")), &m.0.join("no-existe"));
         assert_eq!(l.ilegibles, []);
+        Ok(())
     }
 
     /// H2 (ronda 1): un nombre de carpeta o fichero que no es UTF-8 es una
     /// incidencia `nombre-no-utf8`, no un descarte silencioso.
     #[test]
-    fn nombre_no_utf8_es_incidencia() {
-        let m = Tmp::nueva("h2-utf8");
+    fn nombre_no_utf8_es_incidencia() -> std::io::Result<()> {
+        let m = Tmp::nueva("h2-utf8")?;
         let claude = m.0.join("claude");
         #[cfg(windows)]
         let raro = {
@@ -1599,6 +1596,7 @@ mod tests {
             l.ilegibles
         );
         assert!(l.ilegibles.iter().all(|i| i.id.starts_with('a')));
+        Ok(())
     }
 
     /// H3 (ronda 1): un `name` del manifiesto sincronizado vacio, con
@@ -1606,8 +1604,8 @@ mod tests {
     /// `synced/`): queda como `nombre-invalido`; un `installPath` relativo
     /// queda como `install-path-relativo` y no se resuelve contra el cwd.
     #[test]
-    fn nombres_y_rutas_que_saldrian_de_su_carpeta() {
-        let m = Tmp::nueva("h3");
+    fn nombres_y_rutas_que_saldrian_de_su_carpeta() -> std::io::Result<()> {
+        let m = Tmp::nueva("h3")?;
         let claude = m.0.join("claude");
         // Lo que se leeria si se uniera `../../fuera` a la cuenta.
         m.escribir("claude/plugins/fuera/skills/malo/SKILL.md", &skill("malo"));
@@ -1649,13 +1647,14 @@ mod tests {
                 "rel@mk install-path-relativo",
             ]
         );
+        Ok(())
     }
 
     /// H4 (ronda 1): `lastUpdated` se compara por valor (ms desde la
     /// epoca), venga como numero o como texto ISO; un valor invalido no
     /// gana a uno valido.
     #[test]
-    fn la_fecha_se_compara_por_valor() {
+    fn la_fecha_se_compara_por_valor() -> std::io::Result<()> {
         use serde_json::json;
         let f = |v: Value| orden_de_fecha(Some(&v));
         assert_eq!(f(json!("1970-01-01T00:00:00Z")), Some(0));
@@ -1713,7 +1712,7 @@ mod tests {
         );
         // Numero mas reciente contra texto ISO mas antiguo (y contra uno
         // invalido que, por texto, ordenaria despues): gana el numero.
-        let m = Tmp::nueva("h4");
+        let m = Tmp::nueva("h4")?;
         let claude = m.0.join("claude");
         let s = "claude/plugins/synced";
         for (cuenta, fecha, plugin) in [
@@ -1740,16 +1739,18 @@ mod tests {
                 .collect::<Vec<_>>(),
             ["nuevo"]
         );
+        Ok(())
     }
 
     #[test]
-    fn la_cabecera_de_un_fichero_enorme_se_corta() {
-        let m = Tmp::nueva("enorme");
+    fn la_cabecera_de_un_fichero_enorme_se_corta() -> std::io::Result<()> {
+        let m = Tmp::nueva("enorme")?;
         let mut texto = skill("grande");
         texto.push_str(&"x".repeat(usize::try_from(MAX_CABECERA).unwrap_or(0) * 4));
         m.escribir("s/grande/SKILL.md", &texto);
         let c = cabecera(&m.0.join("s/grande/SKILL.md")).unwrap_or_default();
         assert_eq!(c.len(), usize::try_from(MAX_CABECERA).unwrap_or(0));
         assert_eq!(nombre_del_frontmatter(&c).as_deref(), Some("grande"));
+        Ok(())
     }
 }
diff --git a/crates/tc2/src/lectura.rs b/crates/tc2/src/lectura.rs
index 51aa4d2..0ec4688 100644
--- a/crates/tc2/src/lectura.rs
+++ b/crates/tc2/src/lectura.rs
@@ -149,17 +149,13 @@ mod tests {
     /// el mismo fichero en UTF-8, se lee.
     #[test]
     fn no_utf8_se_rechaza() -> std::io::Result<()> {
-        let dir = std::env::temp_dir()
-            .join("tc2-tests")
-            .join(format!("lectura-{}", std::process::id()));
-        std::fs::create_dir_all(&dir)?;
+        let dir = crate::git::prueba::carpeta("lectura")?;
         let malo = dir.join("binario.md");
         std::fs::write(&malo, [b'a', 0xff, 0xfe, b'b'])?;
         let r = fichero(&malo, MAX_BYTES).map_err(|n| n.motivo);
         let bueno = dir.join("texto.md");
         std::fs::write(&bueno, "a\u{f1}b")?;
         let b = fichero(&bueno, MAX_BYTES).map_err(|n| n.motivo);
-        let _ = std::fs::remove_dir_all(&dir);
         assert_eq!(r, Err(Motivo::NoUtf8));
         assert_eq!(b, Ok("a\u{f1}b".to_owned()));
         Ok(())
@@ -180,17 +176,13 @@ mod tests {
     /// `texto_con_tope_lossy` (IMP-1), el texto con `U+FFFD` y el mismo tope.
     #[test]
     fn texto_con_tope_es_utf8_estricto() -> io::Result<()> {
-        let dir = std::env::temp_dir()
-            .join("tc2-tests")
-            .join(format!("lectura-tope-{}", std::process::id()));
-        std::fs::create_dir_all(&dir)?;
+        let dir = crate::git::prueba::carpeta("lectura-tope")?;
         let malo = dir.join("binario");
         std::fs::write(&malo, [b'a', 0xff])?;
         let texto = texto_con_tope(&malo, 16).map_err(|e| e.kind());
         let bytes = con_tope(&malo, 16)?;
         let lossy = texto_con_tope_lossy(&malo, 16)?;
         let grande = texto_con_tope_lossy(&malo, 1)?;
-        let _ = std::fs::remove_dir_all(&dir);
         assert_eq!(texto, Err(io::ErrorKind::InvalidData));
         assert_eq!(bytes, Some(vec![b'a', 0xff]));
         assert_eq!(lossy, Some("a\u{fffd}".to_owned()));
diff --git a/crates/tc2/src/lib.rs b/crates/tc2/src/lib.rs
index 7778cfa..13efb3f 100644
--- a/crates/tc2/src/lib.rs
+++ b/crates/tc2/src/lib.rs
@@ -70,6 +70,12 @@ pub mod verificacion;
 pub mod version;
 mod yaml;
 
+// 4D-29: el doble de `Plataforma` de `tests/comun/plataforma.rs` escribe
+// `tc2::`; con este alias el mismo fichero compila tambien en los tests
+// unitarios (`plataforma::prueba`).
+#[cfg(test)]
+extern crate self as tc2;
+
 pub use version::PROTOCOLO;
 
 use contrato::{Informe, Resultado};
diff --git a/crates/tc2/src/plan/aprobar.rs b/crates/tc2/src/plan/aprobar.rs
index 28d3c25..207541d 100644
--- a/crates/tc2/src/plan/aprobar.rs
+++ b/crates/tc2/src/plan/aprobar.rs
@@ -557,25 +557,16 @@ impl Operacion for PedirCambios {
 #[cfg(test)]
 mod tests {
     use super::*;
-    use crate::estado::prueba::{EnMemoria, motivo};
-    use crate::identidad::Cuenta;
-    use crate::plataforma::Proveedor;
+    use crate::estado::prueba::{EnMemoria, ana, cuenta, motivo};
     use crate::tarea::{Cuerpo, Transicion};
     use std::collections::BTreeMap;
 
     /// 2026-11-19T10:20:30Z.
     const AHORA: u64 = 1_795_083_630;
 
-    fn cuenta() -> Cuenta {
-        Cuenta {
-            proveedor: Proveedor::GitHub,
-            id: 7,
-            login: "ana".to_owned(),
-        }
-    }
-
+    /// Ana en un terminal.
     fn persona() -> Quien {
-        Quien::Persona(cuenta())
+        Quien::Persona(cuenta(7, "ana"))
     }
 
     fn md(id: &str, estado: &str) -> String {
@@ -595,7 +586,7 @@ mod tests {
     /// Criterio 1: el agente no puede construir un `Aprobar` (RR-04).
     #[test]
     fn solo_una_persona_aprueba() {
-        assert!(Aprobar::nueva("TASK-001", &Quien::Agente(cuenta()), AHORA).is_none());
+        assert!(Aprobar::nueva("TASK-001", &ana(), AHORA).is_none());
         assert!(Aprobar::nueva("TASK-001", &persona(), AHORA).is_some());
     }
 
@@ -756,7 +747,7 @@ mod tests {
                 md("TASK-003", "en-diseno").replace("plan_aprobado: false", "plan_aprobado: true"),
             ),
         ]));
-        let agente = Quien::Agente(cuenta());
+        let agente = ana();
         let op = PedirCambios::nueva("TASK-001", &agente, "cambia a\r\n");
         let r = op.aplicar(&e);
         assert_eq!(
@@ -810,7 +801,7 @@ mod tests {
     /// (RR-04); el sello es firmado y la anotacion lleva el hito.
     #[test]
     fn solo_una_persona_aprueba_un_hito() {
-        assert!(AprobarHito::nueva(4, &Quien::Agente(cuenta()), AHORA).is_none());
+        assert!(AprobarHito::nueva(4, &ana(), AHORA).is_none());
         let op = hito(4);
         assert!(op.exige_red());
         assert_eq!(op.anotacion(), "approve-hito|4|7|ana");
diff --git a/crates/tc2/src/plan/guardar.rs b/crates/tc2/src/plan/guardar.rs
index be3d3ed..ac4f634 100644
--- a/crates/tc2/src/plan/guardar.rs
+++ b/crates/tc2/src/plan/guardar.rs
@@ -139,20 +139,10 @@ impl Operacion for Guardar {
 #[cfg(test)]
 mod tests {
     use super::*;
-    use crate::estado::prueba::EnMemoria;
-    use crate::identidad::Cuenta;
-    use crate::plataforma::Proveedor;
+    use crate::estado::prueba::{EnMemoria, ana};
     use crate::tarea::{Cuerpo, Tarea};
     use std::collections::BTreeMap;
 
-    fn ana() -> Quien {
-        Quien::Agente(Cuenta {
-            proveedor: Proveedor::GitHub,
-            id: 7,
-            login: "ana".to_owned(),
-        })
-    }
-
     /// Criterio 3: la lista de destinos; lo que no esta en ella no vale.
     #[test]
     fn destinos_de_la_lista() {
diff --git a/crates/tc2/src/plan/mod.rs b/crates/tc2/src/plan/mod.rs
index bb578aa..fb6660f 100644
--- a/crates/tc2/src/plan/mod.rs
+++ b/crates/tc2/src/plan/mod.rs
@@ -473,37 +473,16 @@ pub(crate) fn o_guion(s: &str) -> &str {
 #[cfg(test)]
 mod tests {
     use super::*;
-    use crate::estado::Operacion;
+    use crate::estado::prueba::{ana, sin_catalogo};
     use crate::i18n::Idioma;
 
-    /// Carpeta temporal propia del test: se borra al acabar.
-    struct Carpeta(std::path::PathBuf);
-
-    impl Drop for Carpeta {
-        fn drop(&mut self) {
-            let _ = std::fs::remove_dir_all(&self.0);
-        }
-    }
-
-    fn sin_catalogo(_: &str) -> Option<Box<dyn Operacion>> {
-        None
-    }
-
     /// Criterio 1 de TASK-037 (unitario): con el agente o sin identidad,
     /// `approve rechazada motivo=identidad rol=persona` y ni una llamada a
     /// git (ni transaccion ni `commit-tree`); el rechazo de la identidad
     /// conserva su `cache=`.
     #[test]
     fn approve_sin_persona_no_toca_nada() {
-        use crate::identidad::Cuenta;
-        use crate::plataforma::Proveedor;
-        let agente = || -> Result<Quien, Informe> {
-            Ok(Quien::Agente(Cuenta {
-                proveedor: Proveedor::GitHub,
-                id: 7,
-                login: "ana".to_owned(),
-            }))
-        };
+        let agente = || -> Result<Quien, Informe> { Ok(ana()) };
         let sin_cache = || -> Result<Quien, Informe> {
             Err(Informe::nuevo("identidad", Resultado::Rechazada)
                 .con("motivo", "identidad")
@@ -537,15 +516,7 @@ mod tests {
     /// llamado, `uso` sin preguntar siquiera quien es.
     #[test]
     fn approve_hito_sin_persona_o_mal_llamado_no_toca_nada() {
-        use crate::identidad::Cuenta;
-        use crate::plataforma::Proveedor;
-        let agente = || -> Result<Quien, Informe> {
-            Ok(Quien::Agente(Cuenta {
-                proveedor: Proveedor::GitHub,
-                id: 7,
-                login: "ana".to_owned(),
-            }))
-        };
+        let agente = || -> Result<Quien, Informe> { Ok(ana()) };
         type Quienes<'a> = &'a dyn Fn() -> Result<Quien, Informe>;
         let nadie = || -> Result<Quien, Informe> { unreachable!() };
         let casos: [(&[&str], Quienes<'_>, &str); 7] = [
@@ -609,12 +580,7 @@ mod tests {
     /// una ruta con un salto de linea queda en una sola linea.
     #[test]
     fn fichero_vacio_no_utf8_grande_y_ruta_saneada() -> Result<(), std::io::Error> {
-        let raiz = std::env::temp_dir()
-            .join("tc2-tests")
-            .join(format!("plan-fichero-{}", std::process::id()));
-        let _ = std::fs::remove_dir_all(&raiz);
-        std::fs::create_dir_all(&raiz)?;
-        let _borrar = Carpeta(raiz.clone());
+        let raiz = crate::git::prueba::carpeta("plan-fichero")?;
         let tope = crate::lectura::MAX_BYTES;
         for (nombre, bytes, motivo) in [
             ("vacio.md", b" \n\t\n".to_vec(), Some("vacio")),
diff --git a/crates/tc2/src/plan/operacion.rs b/crates/tc2/src/plan/operacion.rs
index 7187097..8ad359f 100644
--- a/crates/tc2/src/plan/operacion.rs
+++ b/crates/tc2/src/plan/operacion.rs
@@ -511,22 +511,9 @@ impl Operacion for Planificar {
 mod tests {
     use super::*;
     use crate::config::ModoFlujo;
-    use crate::estado::prueba::{EnMemoria, motivo};
-    use crate::identidad::Cuenta;
-    use crate::plataforma::Proveedor;
+    use crate::estado::prueba::{AHORA, EnMemoria, ana, motivo};
     use crate::tarea::{Tarea, Transicion};
 
-    /// 2026-11-17T10:20:30Z.
-    const AHORA: u64 = 1_794_910_830;
-
-    fn ana() -> Quien {
-        Quien::Agente(Cuenta {
-            proveedor: Proveedor::GitHub,
-            id: 7,
-            login: "ana".to_owned(),
-        })
-    }
-
     fn md(tipo: &str, estado: &str, criterios: &[&str]) -> String {
         let mut t = Tarea::nueva("TASK-001", "Uno", "2026-11-01");
         t.tipo = tipo.to_owned();
diff --git a/crates/tc2/src/plataforma/prueba.rs b/crates/tc2/src/plataforma/prueba.rs
index a33a81c..55ce05d 100644
--- a/crates/tc2/src/plataforma/prueba.rs
+++ b/crates/tc2/src/plataforma/prueba.rs
@@ -1,99 +1,17 @@
-//! Soporte comun de los dobles de [`Plataforma`] de los tests unitarios
-//! (A8-05): cada doble implementa [`Parcial`] solo con lo que usa y se pasa
-//! envuelto en [`Doble`]. Una operacion que el test no espera hace `panic!`
-//! con su nombre del contrato, en vez de devolver un error en silencio. Los
-//! tests de integracion tienen el suyo en `tests/comun/plataforma.rs` (otro
-//! crate).
+//! Dobles de [`super::Plataforma`] de los tests unitarios (A8-05): el mismo
+//! fichero que los de integracion, `tests/comun/plataforma.rs`, incluido con
+//! `#[path]` para que haya una sola copia (4D-29).
 
-#![allow(clippy::panic)]
+#[path = "../../tests/comun/plataforma.rs"]
+#[allow(clippy::panic)]
+mod comun;
 
-use std::ffi::OsString;
-
-use super::{
-    Firma, ModeloPuertas, Paso, Plataforma, PrAbierto, ReglasLeidas, RevisionPublicada, Rol,
-    Usuario,
-};
-use crate::contrato::Informe;
-
-/// Las operaciones de [`Plataforma`] que un doble puede dar. Por defecto,
-/// todas hacen `panic!` con el nombre de la operacion.
-pub(crate) trait Parcial {
-    fn prs_abiertos(&self, _rol: Rol) -> Paso<Vec<PrAbierto>> {
-        inesperada("prs-abiertos")
-    }
-    fn abrir_pr(&self, _rama: &str, _base: &str, _titulo: &str, _cuerpo: &str) -> Informe {
-        inesperada("abrir-pr")
-    }
-    fn entorno_push(&self, _url_remoto: &str) -> Paso<Vec<(OsString, OsString)>> {
-        inesperada("entorno-push")
-    }
-    fn leer_revision(&self, _rol: Rol, _pr: u64, _origen: u64) -> Paso<RevisionPublicada> {
-        inesperada("leer-revision")
-    }
-    fn estado_puertas(&self, _rol: Rol, _pr: u64, _modelo: &ModeloPuertas) -> Informe {
-        inesperada("estado-puertas")
-    }
-    fn merge_pr(&self, _pr: u64, _sha: &str) -> Informe {
-        inesperada("merge-pr")
-    }
-    fn leer_puertas(&self, _rol: Rol, _rama: &str) -> Paso<ReglasLeidas> {
-        inesperada("leer-puertas")
-    }
-    fn leer_permisos_ci(&self) -> Informe {
-        inesperada("leer-permisos-ci")
-    }
-    fn firma_commit(&self, _sha: &str) -> Paso<Firma> {
-        inesperada("firma-commit")
-    }
-    fn identidad(&self, _rol: Rol) -> Paso<Usuario> {
-        inesperada("identidad")
-    }
-}
-
-fn inesperada(op: &str) -> ! {
-    panic!("doble de Plataforma: {op} no se esperaba")
-}
-
-/// Envoltorio que da [`Plataforma`] a un [`Parcial`]. Las operaciones que
-/// [`Parcial`] no recoge siguen con el defecto del trait.
-pub(crate) struct Doble<P>(pub P);
-
-impl<P: Parcial> Plataforma for Doble<P> {
-    fn prs_abiertos(&self, rol: Rol) -> Paso<Vec<PrAbierto>> {
-        self.0.prs_abiertos(rol)
-    }
-    fn abrir_pr(&self, rama: &str, base: &str, titulo: &str, cuerpo: &str) -> Informe {
-        self.0.abrir_pr(rama, base, titulo, cuerpo)
-    }
-    fn entorno_push(&self, url_remoto: &str) -> Paso<Vec<(OsString, OsString)>> {
-        self.0.entorno_push(url_remoto)
-    }
-    fn leer_revision(&self, rol: Rol, pr: u64, origen: u64) -> Paso<RevisionPublicada> {
-        self.0.leer_revision(rol, pr, origen)
-    }
-    fn estado_puertas(&self, rol: Rol, pr: u64, modelo: &ModeloPuertas) -> Informe {
-        self.0.estado_puertas(rol, pr, modelo)
-    }
-    fn merge_pr(&self, pr: u64, sha: &str) -> Informe {
-        self.0.merge_pr(pr, sha)
-    }
-    fn leer_puertas(&self, rol: Rol, rama: &str) -> Paso<ReglasLeidas> {
-        self.0.leer_puertas(rol, rama)
-    }
-    fn leer_permisos_ci(&self) -> Informe {
-        self.0.leer_permisos_ci()
-    }
-    fn firma_commit(&self, sha: &str) -> Paso<Firma> {
-        self.0.firma_commit(sha)
-    }
-    fn identidad(&self, rol: Rol) -> Paso<Usuario> {
-        self.0.identidad(rol)
-    }
-}
+pub(crate) use comun::{Doble, Parcial};
 
 #[cfg(test)]
 mod tests {
     use super::*;
+    use crate::plataforma::Plataforma;
 
     struct Vacio;
     impl Parcial for Vacio {}
diff --git a/crates/tc2/src/progreso/fichero.rs b/crates/tc2/src/progreso/fichero.rs
index e528c18..9715857 100644
--- a/crates/tc2/src/progreso/fichero.rs
+++ b/crates/tc2/src/progreso/fichero.rs
@@ -239,6 +239,7 @@ pub fn ids(carpeta: &Path) -> Vec<String> {
 #[cfg(test)]
 pub(crate) mod tests {
     use super::*;
+    use crate::git::prueba::carpeta;
 
     /// Un progreso de ejemplo.
     pub(crate) fn ejemplo(id: &str) -> Progreso {
@@ -265,21 +266,13 @@ pub(crate) mod tests {
         }
     }
 
-    fn dir(nombre: &str) -> PathBuf {
-        let d = std::env::temp_dir()
-            .join("tc2-tests")
-            .join(format!("progreso-fichero-{nombre}-{}", std::process::id()));
-        let _ = std::fs::remove_dir_all(&d);
-        d
-    }
-
     /// TASK-128: `escribir` dice que paso con el anterior. Sin progreso,
     /// `SinPrevio`; con uno bueno, `Rotado`; si el anterior no se puede
     /// escribir (aqui, una carpeta ocupa su ruta), `NoEscrito` y el nuevo
     /// queda escrito igual; sobre uno a medias, `NoEscrito`.
     #[test]
     fn escribir_dice_que_paso_con_el_anterior() -> std::io::Result<()> {
-        let d = dir("rotacion");
+        let d = carpeta("progreso-fichero-rotacion")?;
         let mut p = ejemplo("TASK-001");
         assert_eq!(escribir(&d, &p)?, Anterior::SinPrevio);
         p.calculada = 2_000;
@@ -295,7 +288,6 @@ pub(crate) mod tests {
         p.calculada = 4_000;
         assert_eq!(escribir(&d, &p)?, Anterior::NoEscrito);
         assert_eq!(leer(&d, "TASK-001"), Lectura::Bueno(p));
-        let _ = std::fs::remove_dir_all(&d);
         Ok(())
     }
 
@@ -305,7 +297,7 @@ pub(crate) mod tests {
     /// cambia en la ultima cifra; con el progreso re-serializado, falla).
     #[test]
     fn el_anterior_es_el_fichero_que_habia_byte_a_byte() -> std::io::Result<()> {
-        let d = dir("bytes");
+        let d = carpeta("progreso-fichero-bytes")?;
         let mut p = ejemplo("TASK-001");
         p.transcurrido = 0.009_027_842_777_777_777;
         escribir(&d, &p)?;
@@ -315,7 +307,6 @@ pub(crate) mod tests {
         q.calculada = 2_000;
         assert_eq!(escribir(&d, &q)?, Anterior::Rotado);
         assert_eq!(std::fs::read(ruta_anterior(&d, "TASK-001"))?, habia);
-        let _ = std::fs::remove_dir_all(&d);
         Ok(())
     }
 
@@ -323,7 +314,7 @@ pub(crate) mod tests {
     /// fichero a medias da el anterior; sin fichero, ninguno.
     #[test]
     fn anterior_y_fichero_a_medias() -> std::io::Result<()> {
-        let d = dir("anterior");
+        let d = carpeta("progreso-fichero-anterior")?;
         assert_eq!(leer(&d, "TASK-001"), Lectura::Ninguno);
         let mut p = ejemplo("TASK-001");
         escribir(&d, &p)?;
@@ -367,7 +358,6 @@ pub(crate) mod tests {
         borrar(&d, "TASK-001")?;
         assert_eq!(leer(&d, "TASK-001"), Lectura::Ninguno);
         assert!(ids(&d).is_empty());
-        let _ = std::fs::remove_dir_all(&d);
         Ok(())
     }
 
@@ -375,7 +365,7 @@ pub(crate) mod tests {
     /// (aqui, una carpeta con su nombre), el progreso se escribe igual.
     #[test]
     fn sin_anterior_escribe_el_progreso() -> std::io::Result<()> {
-        let d = dir("anterior-roto");
+        let d = carpeta("progreso-fichero-anterior-roto")?;
         let mut p = ejemplo("TASK-001");
         escribir(&d, &p)?;
         std::fs::create_dir_all(ruta_anterior(&d, "TASK-001").join("ocupado"))?;
@@ -383,7 +373,6 @@ pub(crate) mod tests {
         escribir(&d, &p)?;
         assert_eq!(leer(&d, "TASK-001"), Lectura::Bueno(p));
         assert!(ruta_anterior(&d, "TASK-001").is_dir());
-        let _ = std::fs::remove_dir_all(&d);
         Ok(())
     }
 }
diff --git a/crates/tc2/src/progreso/mod.rs b/crates/tc2/src/progreso/mod.rs
index dd8a879..a8887f6 100644
--- a/crates/tc2/src/progreso/mod.rs
+++ b/crates/tc2/src/progreso/mod.rs
@@ -378,21 +378,14 @@ pub fn estado_del_proceso() -> Salida {
 #[cfg(test)]
 mod tests {
     use super::*;
-
-    fn dir(nombre: &str) -> PathBuf {
-        let d = std::env::temp_dir()
-            .join("tc2-tests")
-            .join(format!("progreso-busca-{nombre}-{}", std::process::id()));
-        let _ = std::fs::remove_dir_all(&d);
-        d
-    }
+    use crate::git::prueba::carpeta as dir;
 
     /// La busqueda sin git: `.git` carpeta o fichero (`gitdir:` relativo o
     /// absoluto, con `commondir`), desde una subcarpeta; en un worktree de
     /// tarea, su ID.
     #[test]
     fn busca_sin_git() -> std::io::Result<()> {
-        let raiz = dir("busca");
+        let raiz = dir("progreso-busca-busca")?;
         let principal = raiz.join("p");
         let comun = principal.join(".git");
         std::fs::create_dir_all(principal.join("src").join("a"))?;
@@ -437,7 +430,6 @@ mod tests {
         std::fs::create_dir_all(&raro)?;
         std::fs::write(raro.join(".git"), "basura")?;
         assert_eq!(buscar(&raro), None);
-        let _ = std::fs::remove_dir_all(&raiz);
         Ok(())
     }
 
@@ -477,7 +469,7 @@ mod tests {
     /// ella, da su linea.
     #[test]
     fn c7_fuera_de_un_repo() -> std::io::Result<()> {
-        let raiz = dir("fuera");
+        let raiz = dir("progreso-busca-fuera")?;
         let fuera = raiz.join("fuera");
         std::fs::create_dir_all(&fuera)?;
         assert!(
@@ -507,7 +499,6 @@ mod tests {
         let esperada = linea_en(&principal, 0);
         assert_ne!(esperada, linea::SIN_TAREA);
         assert_eq!(orden_estado("no es json", Some(&principal), 0), esperada);
-        let _ = std::fs::remove_dir_all(&raiz);
         Ok(())
     }
 
@@ -516,7 +507,7 @@ mod tests {
     /// `parar()` es verdadero; con stdout cerrado, termina bien.
     #[test]
     fn c9_seguir_con_reloj_y_parar_inyectados() -> std::io::Result<()> {
-        let raiz = dir("seguir");
+        let raiz = dir("progreso-busca-seguir")?;
         let principal = raiz.join("p");
         let comun = principal.join(".git");
         std::fs::create_dir_all(&comun)?;
@@ -596,7 +587,6 @@ mod tests {
             assert_eq!(texto.lines().count(), esperadas, "{repetir:?}: {texto}");
             assert!(texto.lines().all(|l| l == lineas[1]), "{texto}");
         }
-        let _ = std::fs::remove_dir_all(&raiz);
         Ok(())
     }
 
@@ -606,7 +596,7 @@ mod tests {
     /// le anade un numero si choca).
     #[test]
     fn m4_actividad_con_carpeta_administrativa_de_otro_nombre() -> std::io::Result<()> {
-        let raiz = dir("admin");
+        let raiz = dir("progreso-busca-admin")?;
         let principal = raiz.join("p");
         let comun = principal.join(".git");
         std::fs::create_dir_all(&comun)?;
@@ -639,7 +629,6 @@ mod tests {
         )?;
         let con = linea_en(&principal, ahora);
         assert!(!con.contains("sin actividad"), "{con}");
-        let _ = std::fs::remove_dir_all(&raiz);
         Ok(())
     }
 
@@ -647,7 +636,7 @@ mod tests {
     /// en un worktree de tarea, la suya.
     #[test]
     fn principal_y_worktree() -> std::io::Result<()> {
-        let raiz = dir("principal");
+        let raiz = dir("progreso-busca-principal")?;
         let principal = raiz.join("p");
         let comun = principal.join(".git");
         std::fs::create_dir_all(&comun)?;
@@ -688,7 +677,6 @@ mod tests {
         std::fs::create_dir_all(&wt3)?;
         std::fs::write(wt3.join(".git"), "gitdir: ../../../.git/worktrees/TASK-003")?;
         assert_eq!(linea_en(&wt3, 1_000), linea::SIN_TAREA);
-        let _ = std::fs::remove_dir_all(&raiz);
         Ok(())
     }
 }
diff --git a/crates/tc2/src/revision/operacion.rs b/crates/tc2/src/revision/operacion.rs
index e38726e..d51eb0b 100644
--- a/crates/tc2/src/revision/operacion.rs
+++ b/crates/tc2/src/revision/operacion.rs
@@ -178,22 +178,9 @@ pub fn desde_anotacion(a: &str) -> Option<Box<dyn Operacion>> {
 #[cfg(test)]
 mod tests {
     use super::*;
-    use crate::estado::prueba::{estado, motivo};
-    use crate::identidad::Cuenta;
-    use crate::plataforma::Proveedor;
+    use crate::estado::prueba::{AHORA, ana, estado, motivo};
     use crate::tarea::{Cuerpo, Tarea};
 
-    /// 2026-11-17T10:20:30Z.
-    const AHORA: u64 = 1_794_910_830;
-
-    fn ana() -> Quien {
-        Quien::Agente(Cuenta {
-            proveedor: Proveedor::GitHub,
-            id: 7,
-            login: "ana".to_owned(),
-        })
-    }
-
     fn md(estado: &str, asignado: Option<Asignado>) -> String {
         let mut t = Tarea::nueva("TASK-001", "Uno", "2026-11-01");
         t.estado = estado.to_owned();
diff --git a/crates/tc2/src/seleccion/orden.rs b/crates/tc2/src/seleccion/orden.rs
index dff102d..20b2091 100644
--- a/crates/tc2/src/seleccion/orden.rs
+++ b/crates/tc2/src/seleccion/orden.rs
@@ -638,15 +638,11 @@ mod tests {
     /// `sin-informe`; uno que no existe sigue siendo `sin-informe`.
     #[test]
     fn informe_no_utf8_es_invalido() -> std::io::Result<()> {
-        let dir = std::env::temp_dir()
-            .join("tc2-tests")
-            .join(format!("seleccion-informe-{}", std::process::id()));
-        std::fs::create_dir_all(&dir)?;
+        let dir = crate::git::prueba::carpeta("seleccion-informe")?;
         let malo = dir.join("informe.json");
         std::fs::write(&malo, [b'{', 0xff, b'}'])?;
         let r = informe_revisor(&malo, "artefacto");
         let falta = informe_revisor(&dir.join("no-existe.json"), "artefacto");
-        let _ = std::fs::remove_dir_all(&dir);
         assert_eq!(r, ("invalido", None));
         assert_eq!(falta, ("sin-informe", None));
         Ok(())
diff --git a/crates/tc2/src/toma/operacion.rs b/crates/tc2/src/toma/operacion.rs
index 555e3ba..a08e560 100644
--- a/crates/tc2/src/toma/operacion.rs
+++ b/crates/tc2/src/toma/operacion.rs
@@ -258,26 +258,13 @@ pub fn desde_anotacion(a: &str) -> Option<Box<dyn Operacion>> {
 #[cfg(test)]
 mod tests {
     use super::*;
-    use crate::estado::prueba::{estado, motivo};
-    use crate::identidad::Cuenta;
-    use crate::plataforma::Proveedor;
+    use crate::estado::prueba::{AHORA, ana, estado, motivo};
     use crate::tarea::{Cuerpo, Documento, Tarea};
 
-    /// 2026-11-17T10:20:30Z.
-    const AHORA: u64 = 1_794_910_830;
-
     /// La estimacion que pone la toma sin ninguna terminada en el estado
     /// (F3-13): `sin-datos`, calculada a la hora del `start`.
     const SIN_DATOS: &str = "estimacion:\n  calculada: \"2026-11-17T10:20:30Z\"\n  nivel: \"sin-datos\"\n  n: 0\n  por_fase: null\n  total: null\n  agente: null\n";
 
-    fn ana() -> Quien {
-        Quien::Agente(Cuenta {
-            proveedor: Proveedor::GitHub,
-            id: 7,
-            login: "ana".to_owned(),
-        })
-    }
-
     fn md(id: &str, estado: &str, deps: &[&str], asignado: Option<Asignado>) -> String {
         let mut t = Tarea::nueva(id, &format!("Tarea {id}"), "2026-11-01");
         t.estado = estado.to_owned();
````

## Excluido del diff (4 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-158/tarea.md                                                           |  39 --------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-158/planificacion/brainstorm/peticion-unificador-1.md |   0
 tareas/{01-en-diseno => 02-en-curso}/TASK-158/planificacion/plan-final.md                       |   0
 tareas/02-en-curso/TASK-158/tarea.md                                                            | 146 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 4 files changed, 146 insertions(+), 39 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/comun/plataforma.rs"
````

````
crates/tc2/tests/comun/plataforma.rs | 12 +++++++-----
 1 file changed, 7 insertions(+), 5 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `sin_catalogo` (crates/tc2/src/estado/prueba.rs:17) ~ `sin_catalogo` (crates/tc2/src/ciclo/mod.rs:398), `sin_catalogo` (crates/tc2/src/plan/mod.rs:488), `sin_catalogo` (crates/tc2/tests/comun/ops.rs:191)
- `cuenta` (crates/tc2/src/estado/prueba.rs:25) ~ `cuenta` (crates/tc2/src/ciclo/prueba.rs:15), `Cuenta` (crates/tc2/src/identidad.rs:54), `cuenta` (crates/tc2/src/identidad.rs:74) y 5 mas
- `ana` (crates/tc2/src/estado/prueba.rs:34) ~ `ana` (crates/tc2/src/ciclo/prueba.rs:24), `ana` (crates/tc2/src/plan/guardar.rs:148), `ana` (crates/tc2/src/plan/operacion.rs:522) y 3 mas
- `Extra` (crates/tc2/src/estado/prueba.rs:40) ~ `Extra` (crates/tc2/src/ciclo/prueba.rs:30)
- `fila` (crates/tc2/src/estado/prueba.rs:69) ~ `fila` (crates/tc2/src/ciclo/operacion.rs:259), `fila` (crates/tc2/src/ciclo/prueba.rs:59), `Fila` (crates/tc2/src/doctor/capacidades.rs:49) y 6 mas
- `md_de_partida` (crates/tc2/src/estado/prueba.rs:134) ~ `md_de_partida` (crates/tc2/src/ciclo/prueba.rs:74)
- `repo` (crates/tc2/src/git/estado.rs:505) ~ `Repo` (crates/tc2/src/ciclo/mod.rs:403), `Repo` (crates/tc2/src/confianza/mod.rs:87), `repo` (crates/tc2/src/doctor/entorno.rs:83) y 3 mas
- `Carpeta` (crates/tc2/src/git/prueba.rs:14) ~ `Carpeta` (crates/tc2/src/ciclo/mod.rs:382), `carpeta` (crates/tc2/src/escritura.rs:80), `carpeta` (crates/tc2/src/estado/frescura.rs:381) y 8 mas
- `as_ref` (crates/tc2/src/git/prueba.rs:24) ~ `es_ref` (crates/tc2/src/hallazgos/orden.rs:608)
- `drop` (crates/tc2/src/git/prueba.rs:30) ~ `drop` (crates/tc2/src/actualizar_cli.rs:673), `drop` (crates/tc2/src/ciclo/mod.rs:385), `drop` (crates/tc2/src/descarga.rs:450) y 9 mas
- `carpeta` (crates/tc2/src/git/prueba.rs:37) ~ `Carpeta` (crates/tc2/src/ciclo/mod.rs:382), `carpeta` (crates/tc2/src/escritura.rs:80), `carpeta` (crates/tc2/src/estado/frescura.rs:381) y 8 mas
- `nueva` (crates/tc2/src/inventario.rs:1053) ~ `nueva` (crates/tc2/src/alta.rs:55), `nueva` (crates/tc2/src/alta.rs:323), `nueva` (crates/tc2/src/ciclo/liberar.rs:86) y 57 mas

### Posible duplicacion dentro de la tarea

Definiciones nuevas parecidas entre si: la misma tarea puede estar escribiendo dos veces lo mismo.

- `Carpeta` (crates/tc2/src/git/prueba.rs:14) ~ `carpeta` (crates/tc2/src/git/prueba.rs:37)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `cuenta` (crates/tc2/src/estado/prueba.rs:25) ~ `cuenta` (crates/tc2/src/ciclo/prueba.rs:15): 100 %
- `fila` (crates/tc2/src/estado/prueba.rs:69) ~ `fila` (crates/tc2/src/ciclo/prueba.rs:59): 100 %
- `md_de_partida` (crates/tc2/src/estado/prueba.rs:134) ~ `md_de_partida` (crates/tc2/src/ciclo/prueba.rs:74): 100 %
- `cuenta` (crates/tc2/src/estado/prueba.rs:25) ~ `cuenta` (crates/tc2/tests/comun/remoto.rs:233): 86 %

