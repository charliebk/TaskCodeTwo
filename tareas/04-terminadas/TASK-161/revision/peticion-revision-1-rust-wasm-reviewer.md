# Peticion de revision — TASK-161 (ronda 1)

- Tarea: TASK-161 — Regla 4D: Fecha, lectura y proceso
- Rama revisada: fix/task-161-regla-4d-fecha-lectura-y-proceso
- Rama base: develop
- Commit revisado (HEAD): e99731ce07390282cdf92bbec98a4ac4aa7a5537
- Fecha: 2026-11-27
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-161 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-161/tarea.md
- tareas/03-en-revision/TASK-161/planificacion/
- crates/distribucion/src/fecha.rs
- crates/distribucion/src/lib.rs
- crates/tc2/src/actualizar_cli.rs
- crates/tc2/src/alta.rs
- crates/tc2/src/ciclo/mod.rs
- crates/tc2/src/ciclo/operacion.rs
- crates/tc2/src/estado/frescura.rs
- crates/tc2/src/estado/montaje.rs
- crates/tc2/src/estado/transaccion.rs
- crates/tc2/src/estimacion/real.rs
- crates/tc2/src/fecha.rs
- crates/tc2/src/git/mod.rs
- crates/tc2/src/identidad.rs
- crates/tc2/src/importar/mod.rs
- crates/tc2/src/inventario.rs
- crates/tc2/src/lectura.rs
- crates/tc2/src/lib.rs
- crates/tc2/src/main.rs
- crates/tc2/src/plan/mod.rs
- crates/tc2/src/plataforma/app_github.rs
- crates/tc2/src/plataforma/errores.rs
- crates/tc2/src/proceso.rs
- crates/tc2/src/progreso/mod.rs
- crates/tc2/src/roadmap/mod.rs
- crates/tc2/src/seleccion/orden.rs
- crates/tc2/src/siguiente.rs
- crates/tc2/src/tablero.rs
- crates/tc2/src/tarea/cuerpo.rs
- crates/tc2/src/toma/operacion.rs
- crates/tc2/src/verificacion/ejecutar.rs
- crates/tc2/src/version.rs
- crates/tc2/tests/arnes_e2e/mod.rs
- crates/tc2/tests/comun/remoto.rs
- crates/tc2/tests/estimacion.rs
- crates/tc2/tests/frescura.rs
- crates/tc2/tests/identidades.rs
- crates/tc2/tests/plataforma.rs
- crates/tc2/tests/progreso.rs
- crates/tc2/tests/revision.rs
- crates/tc2/tests/revisoras.rs
- crates/tc2/tests/solape.rs
- crates/tc2/tests/soporte.rs
- crates/tc2/tests/toma.rs
- xtask/src/main.rs
- xtask/src/workflows.rs

## Commits a revisar (git log develop..HEAD)

````
e99731c chore(TASK-161): autorrevision rust-wasm-reviewer
df5d96f chore(TASK-161): resultado y autorrevision de la union de leer_fichero
ffbb896 fix(TASK-161): un solo leer_fichero para importar y plan
706531e chore(TASK-161): resultado y autorrevision
3e943bf chore(TASK-161): cargo fmt y clippy sobre los cambios de la tarea
10a8b48 fix(TASK-161): 4D-57 orden_de_shell en proceso y prueba::shell para los tests
7b2b5aa fix(TASK-161): 4D-56 version::ejecutable e ilegible, un solo fallo de current_exe
dfe0b39 fix(TASK-161): 4D-58 --rutas - y --rutas fichero con el mismo texto lossy y el mismo informe
f0ec323 fix(TASK-161): 4D-55 lectura::texto_acotado_lossy y stdin_de_claude_code para la status line y el hook
d008f24 fix(TASK-161): 4D-54 lectura::si_existe, sin leer_fichero en inventario
4b750f6 fix(TASK-161): MEN-4 es_sha unico en distribucion, xtask sin copias propias
8cc15a7 fix(TASK-161): 4D-52 dias_desde_epoca y dias_del_mes en distribucion::fecha, ms_de_iso en crate::fecha
4d44512 fix(TASK-161): 4D-51 ahora unico en distribucion::fecha, hoy en crate::fecha, sin copias en src, tests ni xtask
dd6bb6b fix(TASK-161): 4D-53 fecha civil e instante en distribucion::fecha, sin copia en xtask
9983d0b chore(TASK-161): tarea en curso
````

## Diff de tu dominio (45 fichero(s) de 45; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/distribucion/src/fecha.rs b/crates/distribucion/src/fecha.rs
new file mode 100644
index 0000000..d9ee4cb
--- /dev/null
+++ b/crates/distribucion/src/fecha.rs
@@ -0,0 +1,116 @@
+//! Fechas UTC sin dependencias (A8-03, 4D-53): el reloj en segundos desde
+//! 1970, el instante `AAAA-MM-DDTHH:MM:SSZ` y la fecha civil del algoritmo de
+//! Howard Hinnant, una sola vez para `tc2` (que las reexporta en
+//! `tc2::fecha`) y `xtask`.
+
+/// Segundos desde 1970 (0 si el reloj esta antes, que deja cualquier cache
+/// por caducada o del futuro). Es la unica lectura del reloj (4D-51).
+pub fn ahora() -> u64 {
+    std::time::SystemTime::now()
+        .duration_since(std::time::UNIX_EPOCH)
+        .map_or(0, |d| d.as_secs())
+}
+
+/// Instante UTC `AAAA-MM-DDTHH:MM:SSZ` de unos segundos desde 1970, con la
+/// fecha de [`fecha_de_dias`].
+pub fn instante(segundos: u64) -> String {
+    let dias = i64::try_from(segundos / 86_400).unwrap_or(0);
+    let resto = segundos % 86_400;
+    format!(
+        "{}T{:02}:{:02}:{:02}Z",
+        fecha_de_dias(dias),
+        resto / 3600,
+        resto % 3600 / 60,
+        resto % 60
+    )
+}
+
+/// Fecha civil `AAAA-MM-DD` de un numero de dias desde 1970-01-01
+/// (algoritmo de Howard Hinnant, `civil_from_days`).
+pub fn fecha_de_dias(dias: i64) -> String {
+    let z = dias + 719_468;
+    let era = z.div_euclid(146_097);
+    let doe = z.rem_euclid(146_097);
+    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
+    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
+    let mp = (5 * doy + 2) / 153;
+    let d = doy - (153 * mp + 2) / 5 + 1;
+    let m = if mp < 10 { mp + 3 } else { mp - 9 };
+    let a = yoe + era * 400 + i64::from(m <= 2);
+    format!("{a:04}-{m:02}-{d:02}")
+}
+
+/// Dias desde 1970-01-01 de una fecha civil, la inversa de [`fecha_de_dias`]
+/// (algoritmo de Howard Hinnant, `days_from_civil`).
+pub fn dias_desde_epoca(anio: i64, mes: i64, dia: i64) -> i64 {
+    let y = if mes <= 2 { anio - 1 } else { anio };
+    let era = y.div_euclid(400);
+    let yoe = y - era * 400;
+    let mp = (mes + 9) % 12;
+    let doy = (153 * mp + 2) / 5 + dia - 1;
+    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
+    era * 146_097 + doe - 719_468
+}
+
+/// Dias del mes `mes` (1-12) del ano `anio` (gregoriano proleptico).
+pub fn dias_del_mes(anio: i64, mes: i64) -> i64 {
+    match mes {
+        2 if anio % 4 == 0 && (anio % 100 != 0 || anio % 400 == 0) => 29,
+        2 => 28,
+        4 | 6 | 9 | 11 => 30,
+        _ => 31,
+    }
+}
+
+#[cfg(test)]
+mod tests {
+    use super::*;
+
+    /// Los asserts de fechas que estaban en `alta` y en `toma`, juntos.
+    #[test]
+    fn fechas_civiles() {
+        assert_eq!(fecha_de_dias(0), "1970-01-01");
+        assert_eq!(fecha_de_dias(11_016), "2000-02-29");
+        assert_eq!(fecha_de_dias(20_772), "2026-11-15");
+        assert_eq!(fecha_de_dias(-1), "1969-12-31");
+        // Antes del 0000-03-01 la era es negativa: exige `div_euclid`.
+        assert_eq!(fecha_de_dias(-719_469), "0000-02-29");
+    }
+
+    /// 4D-52: `dias_desde_epoca` deshace `fecha_de_dias`, tambien en los 29
+    /// de febrero y antes de 1970.
+    #[test]
+    fn dias_desde_epoca_es_la_inversa_de_fecha_de_dias() {
+        for (dias, a, m, d) in [
+            (-1, 1969, 12, 31),
+            (0, 1970, 1, 1),
+            (11_016, 2000, 2, 29),
+            (19_782, 2024, 2, 29),
+            (20_772, 2026, 11, 15),
+        ] {
+            assert_eq!(dias_desde_epoca(a, m, d), dias, "{a}-{m}-{d}");
+            assert_eq!(fecha_de_dias(dias), format!("{a:04}-{m:02}-{d:02}"));
+        }
+        assert_eq!(dias_del_mes(2024, 2), 29);
+        assert_eq!(dias_del_mes(1900, 2), 28);
+        assert_eq!(dias_del_mes(2000, 2), 29);
+    }
+
+    /// 4D-51: el reloj da un instante posterior al 2026-11-15 (cuando se
+    /// escribio) y anterior al 2100.
+    #[test]
+    fn ahora_es_reciente() {
+        let s = ahora();
+        assert!(s > 20_772 * 86_400, "{s}");
+        assert!(s < 4_102_444_800, "{s}");
+    }
+
+    #[test]
+    fn instante_en_utc() {
+        assert_eq!(instante(0), "1970-01-01T00:00:00Z");
+        assert_eq!(instante(86_399), "1970-01-01T23:59:59Z");
+        assert_eq!(instante(951_868_799), "2000-02-29T23:59:59Z");
+        assert_eq!(instante(1_794_910_830), "2026-11-17T10:20:30Z");
+        assert_eq!(instante(1_794_931_452), "2026-11-17T16:04:12Z");
+    }
+}
diff --git a/crates/distribucion/src/lib.rs b/crates/distribucion/src/lib.rs
index 8f974b5..1861e3d 100644
--- a/crates/distribucion/src/lib.rs
+++ b/crates/distribucion/src/lib.rs
@@ -2,11 +2,13 @@
 //! cada binario publicado, el sha256, el formato de `SHA256SUMS` (escribirlo
 //! y leerlo) y la regla tag↔version.
 //!
-//! Es logica pura, sin E/S, para probarla en local. La comparten `xtask`
+//! Es logica pura, sin E/S, para probarla en local; lo unico que lee de
+//! fuera es el reloj, en [`fecha::ahora`] (4D-51). La comparten `xtask`
 //! (empaquetado y release de `.github/workflows/release.yml`) y `tc2`
 //! (`tc2 version --json` y `tc2 actualizar --cli`): asi el nombre que se
 //! publica y el que se busca al actualizar salen de la misma tabla.
 
+pub mod fecha;
 pub mod sha256;
 
 /// Protocolo entre el plugin y el CLI (ADR F1-14, punto 5): sube cuando
@@ -212,6 +214,13 @@ pub fn hash_valido(hash: &str) -> bool {
     hash.len() == 64 && hash.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
 }
 
+/// Un SHA de commit completo (SHA-1 o SHA-256), en minusculas, como lo dan
+/// git y las APIs de GitHub y GitLab. La unica regla para `tc2` y `xtask`
+/// (MEN-4 de TASK-153).
+pub fn es_sha(t: &str) -> bool {
+    matches!(t.len(), 40 | 64) && t.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
+}
+
 /// Una linea con el formato de `sha256sum` (modo texto): `<hex>  <fichero>`.
 pub fn linea_suma(hash: &str, fichero: &str) -> String {
     format!("{hash}  {fichero}\n")
@@ -315,6 +324,29 @@ pub fn cli_lock(tag: &str, version: &str, texto_sumas: &str) -> Result<String, S
 mod tests {
     use super::*;
 
+    /// 4D-06: la unica regla de SHA de commit admite SHA-1 y SHA-256 en
+    /// minusculas y nada mas.
+    #[test]
+    fn es_sha_admite_40_y_64_en_minusculas() {
+        for t in [
+            "0123456789abcdef".repeat(4)[..40].to_owned(),
+            "a".repeat(64),
+        ] {
+            assert!(es_sha(&t), "{t}");
+        }
+        let mayusculas = "A".repeat(40);
+        let con_g = format!("{}g", "a".repeat(39));
+        for t in [
+            "a".repeat(39),
+            "a".repeat(41),
+            mayusculas,
+            con_g,
+            String::new(),
+        ] {
+            assert!(!es_sha(&t), "{t}");
+        }
+    }
+
     #[test]
     fn cli_lock_con_los_6_targets_desde_sha256sums() {
         let entradas: Vec<(String, String)> = TARGETS
diff --git a/crates/tc2/src/actualizar_cli.rs b/crates/tc2/src/actualizar_cli.rs
index 8b05cba..01a4ffb 100644
--- a/crates/tc2/src/actualizar_cli.rs
+++ b/crates/tc2/src/actualizar_cli.rs
@@ -148,17 +148,9 @@ pub fn orden(args: &[String]) -> Informe {
                 .diagnostico(m);
         }
     };
-    let exe = match std::env::current_exe() {
+    let exe = match crate::version::ejecutable(NOMBRE) {
         Ok(e) => e,
-        Err(e) => {
-            return crate::lectura::no_se_lee(
-                NOMBRE,
-                &txt::NO_SE_LEE_EL_EJECUTABLE,
-                Path::new("current_exe"),
-                e,
-                false,
-            );
-        }
+        Err(i) => return i,
     };
     let gh = gh_de_variable(std::env::var(VARIABLE_GH).ok().as_deref(), &origen);
     actualizar(&exe, &op, &origen, &Descargador::nuevo(), gh.as_deref())
@@ -766,22 +758,7 @@ pub fn sustituir_con(
 #[cfg(test)]
 mod tests {
     use super::*;
-
-    /// Una orden de shell segun el sistema (`cmd /c` en Windows, `sh -c` en
-    /// los demas), con `TC2_PRUEBA=1`.
-    fn shell(windows: &str, unix: &str) -> Command {
-        let mut c = if cfg!(windows) {
-            let mut c = Command::new("cmd");
-            c.args(["/c", windows]);
-            c
-        } else {
-            let mut c = Command::new("sh");
-            c.args(["-c", unix]);
-            c
-        };
-        c.env("TC2_PRUEBA", "1");
-        c
-    }
+    use crate::proceso::prueba::shell;
 
     /// Revision 2, MEN-6: el plazo se cumple aunque el hijo deje un nieto
     /// con las tuberias heredadas (aqui, un shell que lanza una espera larga
diff --git a/crates/tc2/src/alta.rs b/crates/tc2/src/alta.rs
index c684177..a8c58ed 100644
--- a/crates/tc2/src/alta.rs
+++ b/crates/tc2/src/alta.rs
@@ -9,7 +9,6 @@
 
 use std::cell::{Cell, RefCell};
 use std::collections::BTreeSet;
-use std::time::{SystemTime, UNIX_EPOCH};
 
 use crate::estado::{Cambio, Estado, Fallo, Leida, Operacion};
 use crate::estimacion::{Commits, Estimacion, Historico, historico};
@@ -321,7 +320,7 @@ pub struct Alta {
 impl Alta {
     /// Alta con `titulo` y la fecha de hoy (UTC).
     pub fn nueva(titulo: &str) -> Self {
-        Self::con_fecha(titulo, &hoy())
+        Self::con_fecha(titulo, &crate::fecha::hoy())
     }
 
     /// Alta con una fecha `AAAA-MM-DD` dada.
@@ -331,7 +330,7 @@ impl Alta {
 
     /// Alta de `entrada` con la fecha de hoy (UTC).
     pub fn con_entrada(entrada: Entrada) -> Self {
-        Self::de_entrada(entrada, &hoy())
+        Self::de_entrada(entrada, &crate::fecha::hoy())
     }
 
     fn de_entrada(entrada: Entrada, fecha: &str) -> Self {
@@ -341,7 +340,7 @@ impl Alta {
             ocupados: BTreeSet::new(),
             id: Cell::new(None),
             parecidas: RefCell::new(Vec::new()),
-            ahora: crate::identidad::ahora(),
+            ahora: crate::fecha::ahora(),
             commits: Commits::vacios(),
             estimacion: RefCell::new(None),
         }
@@ -717,15 +716,6 @@ fn tarea_y_cuerpo(id: &str, e: &Entrada, fecha: &str) -> (Tarea, Cuerpo) {
     (t, Cuerpo::con_enunciado(&e.objetivo, &e.criterios))
 }
 
-/// Fecha de hoy en UTC, `AAAA-MM-DD`, sin dependencias.
-pub(crate) fn hoy() -> String {
-    let segundos = SystemTime::now()
-        .duration_since(UNIX_EPOCH)
-        .map(|d| d.as_secs())
-        .unwrap_or(0);
-    crate::fecha::fecha_de_dias(i64::try_from(segundos / 86_400).unwrap_or(0))
-}
-
 #[cfg(test)]
 mod tests {
     use super::*;
diff --git a/crates/tc2/src/ciclo/mod.rs b/crates/tc2/src/ciclo/mod.rs
index ac10ad7..be09474 100644
--- a/crates/tc2/src/ciclo/mod.rs
+++ b/crates/tc2/src/ciclo/mod.rs
@@ -451,7 +451,7 @@ mod tests {
         let c = estado::Contexto::nuevo(&g, &clon, &sin_catalogo, None);
         let i = estado::transaccion(&c, &alta);
         assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
-        let ahora = crate::identidad::ahora();
+        let ahora = crate::fecha::ahora();
         let beto = || -> Result<Quien, Informe> { Ok(persona(1002, "beto")) };
         let e = Entorno {
             dir: &clon,
diff --git a/crates/tc2/src/ciclo/operacion.rs b/crates/tc2/src/ciclo/operacion.rs
index 5612521..a5f087d 100644
--- a/crates/tc2/src/ciclo/operacion.rs
+++ b/crates/tc2/src/ciclo/operacion.rs
@@ -230,7 +230,7 @@ pub fn desde_anotacion(a: &str) -> Option<Box<dyn Operacion>> {
     let resto = resto?;
     match nombre {
         DESCARTAR if motivo_valido(resto) => Some(Box::new(Descartar {
-            base: Lanzada::nueva(id, asignado, "agente", crate::identidad::ahora()),
+            base: Lanzada::nueva(id, asignado, "agente", crate::fecha::ahora()),
             motivo: resto.to_owned(),
         })),
         PAUSA | REANUDAR => {
diff --git a/crates/tc2/src/estado/frescura.rs b/crates/tc2/src/estado/frescura.rs
index c57d47e..a7e9a9c 100644
--- a/crates/tc2/src/estado/frescura.rs
+++ b/crates/tc2/src/estado/frescura.rs
@@ -209,7 +209,7 @@ impl Marca {
     /// Segundos desde 1970 del ultimo `fetch` con exito; `None` si no hay
     /// marca, no se entiende o es posterior a ahora (se trata como «nunca»).
     pub fn leer(&self) -> Option<u64> {
-        self.leer_en(crate::identidad::ahora())
+        self.leer_en(crate::fecha::ahora())
     }
 
     /// Como [`Marca::leer`] con `ahora` dado. Una hora posterior a `ahora`
diff --git a/crates/tc2/src/estado/montaje.rs b/crates/tc2/src/estado/montaje.rs
index 38a0932..1040940 100644
--- a/crates/tc2/src/estado/montaje.rs
+++ b/crates/tc2/src/estado/montaje.rs
@@ -227,7 +227,7 @@ fn paso(git: &Git, dir: &Path, politica: Politica, puede_crear: bool) -> Result<
         // El mismo `fetch` que la transaccion y la lectura fresca: con
         // exito renueva la marca de la ultima sincronizacion.
         let marca = Marca::en(&comun);
-        match traer_estado(git, &principal, &marca, crate::identidad::ahora())?.repartir(OP)? {
+        match traer_estado(git, &principal, &marca, crate::fecha::ahora())?.repartir(OP)? {
             Repartida::Hecha => {
                 exigir(git, &principal, OP, Subcomando::Branch, &[RAMA, &remota])?;
             }
diff --git a/crates/tc2/src/estado/transaccion.rs b/crates/tc2/src/estado/transaccion.rs
index 7292a56..00221f8 100644
--- a/crates/tc2/src/estado/transaccion.rs
+++ b/crates/tc2/src/estado/transaccion.rs
@@ -339,7 +339,7 @@ fn intento(
         // 1 de TASK-079, H1): no se guardan como pendiente. La rama reescrita
         // no la arregla reintentar; la ref bloqueada es un fallo de este
         // clon, como `FalloRemoto::Local`.
-        match traer_estado(git, principal, marca, crate::identidad::ahora())?.repartir(OP)? {
+        match traer_estado(git, principal, marca, crate::fecha::ahora())?.repartir(OP)? {
             Repartida::Hecha => commit_de(git, principal, OP, &rama_remota())?,
             // El remoto aun no tiene la rama. Si existe la local (un repo
             // que se monto sin remoto y al que luego se anadio `origin`),
@@ -443,7 +443,7 @@ fn intento(
             // el clon esta sincronizado ahora (C5 de TASK-079: tambien el
             // primer `new` de un remoto sin rama de estado, cuyo `fetch` no
             // salio). Un fallo al escribir la marca no cambia el resultado.
-            let _ = marca.registrar(crate::identidad::ahora());
+            let _ = marca.registrar(crate::fecha::ahora());
             let (publicadas, rechazadas) = pendientes::resolver(git, principal, &destinos)?;
             let t = adelantar(git, principal, &sha)?;
             Ok(Intento::Hecho(ok(op, &sha, n, t, publicadas, rechazadas)))
diff --git a/crates/tc2/src/estimacion/real.rs b/crates/tc2/src/estimacion/real.rs
index 94b27e3..8dd5730 100644
--- a/crates/tc2/src/estimacion/real.rs
+++ b/crates/tc2/src/estimacion/real.rs
@@ -123,7 +123,7 @@ pub fn segundos_de(fecha: &str) -> Option<i64> {
     if !forma {
         return None;
     }
-    crate::inventario::ms_de_iso(fecha).map(|ms| ms.div_euclid(1000))
+    crate::fecha::ms_de_iso(fecha).map(|ms| ms.div_euclid(1000))
 }
 
 /// Las filas de la primera tabla Markdown de `texto` como mapas cabecera →
diff --git a/crates/tc2/src/fecha.rs b/crates/tc2/src/fecha.rs
index d222492..4d248bb 100644
--- a/crates/tc2/src/fecha.rs
+++ b/crates/tc2/src/fecha.rs
@@ -2,57 +2,120 @@
 //! de las transiciones, la marca de sincronizacion y la estimacion (F3-5b,
 //! D6a), y la fecha civil del algoritmo de Howard Hinnant, una sola vez.
 //!
-//! `xtask` (`fecha_utc` de `xtask/src/main.rs`) tiene su propia copia: solo
-//! depende de `distribucion`, no de `tc2`.
+//! El calculo y el reloj viven en `distribucion::fecha` (4D-53, 4D-51), que
+//! tambien usa `xtask`; aqui se reexportan para que `tc2` siga llamando a
+//! `crate::fecha`.
 
-/// Instante UTC `AAAA-MM-DDTHH:MM:SSZ` de unos segundos desde 1970, con la
-/// fecha de [`fecha_de_dias`].
-pub fn instante(segundos: u64) -> String {
-    let dias = i64::try_from(segundos / 86_400).unwrap_or(0);
-    let resto = segundos % 86_400;
-    format!(
-        "{}T{:02}:{:02}:{:02}Z",
-        fecha_de_dias(dias),
-        resto / 3600,
-        resto % 3600 / 60,
-        resto % 60
-    )
+pub(crate) use distribucion::fecha::fecha_de_dias;
+pub use distribucion::fecha::{ahora, instante};
+use distribucion::fecha::{dias_del_mes, dias_desde_epoca};
+
+/// Fecha de hoy en UTC, `AAAA-MM-DD`.
+pub(crate) fn hoy() -> String {
+    fecha_de_dias(i64::try_from(ahora() / 86_400).unwrap_or(0))
 }
 
-/// Fecha civil `AAAA-MM-DD` de un numero de dias desde 1970-01-01
-/// (algoritmo de Howard Hinnant, `civil_from_days`).
-pub(crate) fn fecha_de_dias(dias: i64) -> String {
-    let z = dias + 719_468;
-    let era = z.div_euclid(146_097);
-    let doe = z.rem_euclid(146_097);
-    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
-    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
-    let mp = (5 * doy + 2) / 153;
-    let d = doy - (153 * mp + 2) / 5 + 1;
-    let m = if mp < 10 { mp + 3 } else { mp - 9 };
-    let a = yoe + era * 400 + i64::from(m <= 2);
-    format!("{a:04}-{m:02}-{d:02}")
+/// Milisegundos desde la epoca de un texto ISO 8601 / RFC 3339
+/// (`AAAA-MM-DD`, opcionalmente `THH:MM[:SS[.fff]]` y `Z` o `+HH:MM`);
+/// `None` si no tiene esa forma o algun campo esta fuera de rango.
+pub(crate) fn ms_de_iso(s: &str) -> Option<i64> {
+    let num = |x: &str| -> Option<i64> {
+        (!x.is_empty() && x.bytes().all(|b| b.is_ascii_digit()))
+            .then(|| x.parse().ok())
+            .flatten()
+    };
+    let (fecha, resto) = s.split_at_checked(10)?;
+    let mut f = fecha.split('-');
+    let (anio, mes, dia) = (num(f.next()?)?, num(f.next()?)?, num(f.next()?)?);
+    if f.next().is_some()
+        || !(1..=12).contains(&mes)
+        || !(1..=dias_del_mes(anio, mes)).contains(&dia)
+    {
+        return None;
+    }
+    let mut ms = dias_desde_epoca(anio, mes, dia) * 86_400_000;
+    if resto.is_empty() {
+        return Some(ms);
+    }
+    let resto = resto.strip_prefix(['T', 't', ' '])?;
+    // Zona: `Z`, `+HH:MM` o `-HH:MM` al final.
+    let (hora, zona) = match resto.find(['Z', 'z', '+', '-']) {
+        Some(i) => resto.split_at(i),
+        None => (resto, ""),
+    };
+    let desfase = match zona {
+        "" | "Z" | "z" => 0,
+        z => {
+            let signo = if z.starts_with('-') { -1 } else { 1 };
+            let (h, m) = z.get(1..)?.split_once(':')?;
+            let (h, m) = (num(h)?, num(m)?);
+            if h > 23 || m > 59 {
+                return None;
+            }
+            signo * (h * 60 + m) * 60_000
+        }
+    };
+    let (hms, frac) = hora.split_once('.').unwrap_or((hora, ""));
+    let mut p = hms.split(':');
+    let h = num(p.next()?)?;
+    let mi = num(p.next()?)?;
+    let se = p.next().map_or(Some(0), num)?;
+    // Sin segundo intercalar (como `strptime` de la PoC de F1-17).
+    if p.next().is_some() || h > 23 || mi > 59 || se > 59 {
+        return None;
+    }
+    let fr = if frac.is_empty() {
+        0
+    } else {
+        if !frac.bytes().all(|b| b.is_ascii_digit()) {
+            return None;
+        }
+        // Los tres primeros digitos son milisegundos.
+        let mut d: String = frac.chars().take(3).collect();
+        while d.len() < 3 {
+            d.push('0');
+        }
+        num(&d)?
+    };
+    ms += ((h * 60 + mi) * 60 + se) * 1000 + fr - desfase;
+    Some(ms)
 }
 
 #[cfg(test)]
 mod tests {
     use super::*;
 
-    /// Los asserts de fechas que estaban en `alta` y en `toma`, juntos.
-    #[test]
-    fn fechas_civiles() {
-        assert_eq!(fecha_de_dias(0), "1970-01-01");
-        assert_eq!(fecha_de_dias(11_016), "2000-02-29");
-        assert_eq!(fecha_de_dias(20_772), "2026-11-15");
-        assert_eq!(fecha_de_dias(-1), "1969-12-31");
-    }
-
+    /// Dias que no existen en su mes y segundo 60 (H2 de TASK-083, ronda
+    /// 1): ninguna fecha, como `strptime`. Venian de `inventario` (4D-52).
     #[test]
-    fn instante_en_utc() {
-        assert_eq!(instante(0), "1970-01-01T00:00:00Z");
-        assert_eq!(instante(86_399), "1970-01-01T23:59:59Z");
-        assert_eq!(instante(951_868_799), "2000-02-29T23:59:59Z");
-        assert_eq!(instante(1_794_910_830), "2026-11-17T10:20:30Z");
-        assert_eq!(instante(1_794_931_452), "2026-11-17T16:04:12Z");
+    fn ms_de_iso_rechaza_lo_que_no_es_fecha() {
+        for malo in [
+            "2026-02-29T10:00:00Z",
+            "2026-02-31T10:00:00Z",
+            "2026-04-31T10:00:00Z",
+            "2026-06-31",
+            "2026-09-31",
+            "2026-11-31",
+            "1900-02-29",
+            "2026-01-01T10:00:60Z",
+            "2026-01-32",
+            "2026-01-00",
+        ] {
+            assert_eq!(ms_de_iso(malo), None, "{malo}");
+        }
+        for bueno in [
+            "2024-02-29T10:00:00Z",
+            "2000-02-29",
+            "2026-02-28T23:59:59Z",
+            "2026-04-30",
+            "2026-12-31T00:00:00Z",
+            "2026-01-31",
+        ] {
+            assert!(ms_de_iso(bueno).is_some(), "{bueno}");
+        }
+        assert_eq!(
+            ms_de_iso("2024-02-29"),
+            ms_de_iso("2024-03-01").map(|x| x - 86_400_000)
+        );
     }
 }
diff --git a/crates/tc2/src/git/mod.rs b/crates/tc2/src/git/mod.rs
index 7c2d0ab..c637163 100644
--- a/crates/tc2/src/git/mod.rs
+++ b/crates/tc2/src/git/mod.rs
@@ -185,11 +185,9 @@ pub(crate) fn es_protegida(rama: &str) -> bool {
     rama == "develop" || rama == "main"
 }
 
-/// Un SHA de commit completo (SHA-1 o SHA-256), en minusculas, como lo dan
-/// git y las APIs de GitHub y GitLab.
-pub(crate) fn es_sha(t: &str) -> bool {
-    matches!(t.len(), 40 | 64) && t.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
-}
+/// La regla de SHA de commit vive en `distribucion` (MEN-4 de TASK-153), que
+/// tambien usa `xtask`.
+pub(crate) use distribucion::es_sha;
 
 /// Base de una rama de tarea segun su prefijo (ADR F1-3): `hotfix/` sale de
 /// `main`; el resto, de `develop`.
@@ -316,29 +314,6 @@ mod tests {
         Ok(())
     }
 
-    /// 4D-06: la unica regla de SHA de commit admite SHA-1 y SHA-256 en
-    /// minusculas y nada mas.
-    #[test]
-    fn es_sha_admite_40_y_64_en_minusculas() {
-        for t in [
-            "0123456789abcdef".repeat(4)[..40].to_owned(),
-            "a".repeat(64),
-        ] {
-            assert!(es_sha(&t), "{t}");
-        }
-        let mayusculas = "A".repeat(40);
-        let con_g = format!("{}g", "a".repeat(39));
-        for t in [
-            "a".repeat(39),
-            "a".repeat(41),
-            mayusculas,
-            con_g,
-            String::new(),
-        ] {
-            assert!(!es_sha(&t), "{t}");
-        }
-    }
-
     #[test]
     fn status_z_con_renombrado_y_espacios() {
         let s = " M a b.txt\0R  nuevo.txt\0viejo.txt\0C  copia.txt\0orig.txt\0?? d/\0";
diff --git a/crates/tc2/src/identidad.rs b/crates/tc2/src/identidad.rs
index 230cc98..7980b86 100644
--- a/crates/tc2/src/identidad.rs
+++ b/crates/tc2/src/identidad.rs
@@ -19,7 +19,6 @@
 //! sigue siendo la firma de F1-6/F4-2 (riesgo aceptado en el plan).
 
 use std::path::{Path, PathBuf};
-use std::time::{SystemTime, UNIX_EPOCH};
 
 use serde::Deserialize;
 
@@ -267,14 +266,6 @@ impl Cache {
     }
 }
 
-/// Segundos desde 1970 (0 si el reloj esta antes, que deja cualquier cache
-/// por caducada o del futuro).
-pub fn ahora() -> u64 {
-    SystemTime::now()
-        .duration_since(UNIX_EPOCH)
-        .map_or(0, |d| d.as_secs())
-}
-
 /// Rechazo por falta de una identidad guardada que valga.
 fn sin_guardada(estado: &'static str, que: Mensaje) -> Informe {
     Informe::nuevo(NOMBRE, Resultado::Rechazada)
diff --git a/crates/tc2/src/importar/mod.rs b/crates/tc2/src/importar/mod.rs
index 9d2ab8b..9ecf31d 100644
--- a/crates/tc2/src/importar/mod.rs
+++ b/crates/tc2/src/importar/mod.rs
@@ -35,6 +35,7 @@ use crate::git;
 use crate::i18n::Mensaje;
 use crate::i18n::catalogo::cli as txt_cli;
 use crate::i18n::catalogo::importar as txt;
+use crate::lectura::{TextosDeFichero, fichero_o_uso};
 use fichero::{EntradaLote, ErrorLote, Limites};
 
 /// Nombre de la operacion y de la orden.
@@ -72,10 +73,10 @@ impl Importar {
             lote: lote.to_owned(),
             sprint,
             entradas,
-            fecha: alta::hoy(),
+            fecha: crate::fecha::hoy(),
             ocupados: BTreeSet::new(),
             plan: RefCell::new(None),
-            ahora: crate::identidad::ahora(),
+            ahora: crate::fecha::ahora(),
             commits: crate::estimacion::Commits::vacios(),
         }
     }
@@ -240,25 +241,15 @@ fn de_error(e: ErrorLote) -> Informe {
     i.diagnostico(e.mensaje)
 }
 
-/// Lee el fichero con [`crate::lectura::fichero`] (tope de `limites`,
-/// UTF-8, no vacio; ruta y error saneados, F1-8). Un fallo es `uso`.
-fn leer_fichero(ruta: &Path, limites: Limites) -> Result<String, Informe> {
-    use crate::lectura::{self, Motivo};
-    lectura::fichero(ruta, limites.bytes).map_err(|n| {
-        let (motivo, m) = match n.motivo {
-            Motivo::Grande => return de_error(fichero::grande(limites)),
-            Motivo::NoSeLee => (
-                "no-se-lee",
-                Mensaje::nuevo(&txt::NO_SE_LEE).con("error", n.error),
-            ),
-            Motivo::NoUtf8 => ("no-utf8", Mensaje::nuevo(&txt::NO_UTF8)),
-            Motivo::Vacio => ("vacio", Mensaje::nuevo(&txt::VACIO)),
-        };
-        Informe::nuevo(NOMBRE, Resultado::Uso)
-            .con("motivo", motivo)
-            .diagnostico(m.con("ruta", n.ruta))
-    })
-}
+/// Textos de la lectura del fichero de `import`
+/// ([`crate::lectura::fichero_o_uso`]: tope de `limites`, UTF-8, no vacio;
+/// ruta y error saneados, F1-8; un fallo es `uso`). Pasar del tope es
+/// `motivo=fichero-grande` con su `limite=` ([`fichero::grande`]).
+const TEXTOS: TextosDeFichero = TextosDeFichero {
+    no_se_lee: &txt::NO_SE_LEE,
+    no_utf8: &txt::NO_UTF8,
+    vacio: &txt::VACIO,
+};
 
 /// `import [--simular] [--sprint N] <fichero>` en la carpeta actual. Las
 /// tareas abiertas parecidas quedan en `parecidas` para el aviso.
@@ -287,7 +278,9 @@ fn importar_en(
 ) -> Informe {
     let limites = Limites::default();
     let ruta = dir.join(&o.fichero);
-    let texto = match leer_fichero(&ruta, limites) {
+    let texto = match fichero_o_uso(NOMBRE, &ruta, limites.bytes, &TEXTOS, |_| {
+        de_error(fichero::grande(limites))
+    }) {
         Ok(t) => t,
         Err(i) => return i,
     };
@@ -444,7 +437,11 @@ mod tests {
         let ruta = std::env::temp_dir()
             .join("tc2-tests")
             .join("no\nexiste\u{1b}[31m.md");
-        let i = leer_fichero(&ruta, Limites::default()).err();
+        let l = Limites::default();
+        let i = fichero_o_uso(NOMBRE, &ruta, l.bytes, &TEXTOS, |_| {
+            de_error(fichero::grande(l))
+        })
+        .err();
         assert_eq!(
             i.as_ref().map(|i| (i.resultado, i.valor("motivo"))),
             Some((Resultado::Uso, Some("no-se-lee")))
diff --git a/crates/tc2/src/inventario.rs b/crates/tc2/src/inventario.rs
index a666d3e..f5c4cc1 100644
--- a/crates/tc2/src/inventario.rs
+++ b/crates/tc2/src/inventario.rs
@@ -278,15 +278,6 @@ fn t(p: &Path) -> String {
     p.display().to_string()
 }
 
-/// Lee un fichero; `Ok(None)` si no existe.
-fn leer_fichero(p: &Path) -> std::io::Result<Option<Vec<u8>>> {
-    match std::fs::read(p) {
-        Ok(b) => Ok(Some(b)),
-        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
-        Err(e) => Err(e),
-    }
-}
-
 /// Ruta de `installed_plugins.json` en la carpeta de Claude Code.
 pub fn ruta_instalados(dir_claude: &Path) -> PathBuf {
     INSTALADOS
@@ -300,13 +291,16 @@ pub fn ruta_instalados(dir_claude: &Path) -> PathBuf {
 pub fn leer_instalados(
     dir_claude: &Path,
 ) -> std::io::Result<Option<Result<Value, serde_json::Error>>> {
-    Ok(leer_fichero(&ruta_instalados(dir_claude))?.map(|b| serde_json::from_slice(&b)))
+    Ok(
+        crate::lectura::si_existe(&ruta_instalados(dir_claude))?
+            .map(|b| serde_json::from_slice(&b)),
+    )
 }
 
 /// Un JSON de configuracion: `None` si no existe; incidencia si no se lee o
 /// no es JSON.
 fn json_de(p: &Path, a: &mut Acumulado, id: &str) -> Option<Value> {
-    match leer_fichero(p) {
+    match crate::lectura::si_existe(p) {
         Ok(None) => None,
         Ok(Some(b)) => match serde_json::from_slice(&b) {
             Ok(v) => Some(v),
@@ -657,93 +651,6 @@ fn cargar_plugin(
     true
 }
 
-/// Dias desde 1970-01-01 de una fecha civil (algoritmo de H. Hinnant).
-fn dias_desde_epoca(anio: i64, mes: i64, dia: i64) -> i64 {
-    let y = if mes <= 2 { anio - 1 } else { anio };
-    let era = y.div_euclid(400);
-    let yoe = y - era * 400;
-    let mp = (mes + 9) % 12;
-    let doy = (153 * mp + 2) / 5 + dia - 1;
-    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
-    era * 146_097 + doe - 719_468
-}
-
-/// Dias del mes `mes` (1-12) del ano `anio` (gregoriano proleptico).
-fn dias_del_mes(anio: i64, mes: i64) -> i64 {
-    match mes {
-        2 if anio % 4 == 0 && (anio % 100 != 0 || anio % 400 == 0) => 29,
-        2 => 28,
-        4 | 6 | 9 | 11 => 30,
-        _ => 31,
-    }
-}
-
-/// Milisegundos desde la epoca de un texto ISO 8601 / RFC 3339
-/// (`AAAA-MM-DD`, opcionalmente `THH:MM[:SS[.fff]]` y `Z` o `+HH:MM`);
-/// `None` si no tiene esa forma o algun campo esta fuera de rango.
-pub(crate) fn ms_de_iso(s: &str) -> Option<i64> {
-    let num = |x: &str| -> Option<i64> {
-        (!x.is_empty() && x.bytes().all(|b| b.is_ascii_digit()))
-            .then(|| x.parse().ok())
-            .flatten()
-    };
-    let (fecha, resto) = s.split_at_checked(10)?;
-    let mut f = fecha.split('-');
-    let (anio, mes, dia) = (num(f.next()?)?, num(f.next()?)?, num(f.next()?)?);
-    if f.next().is_some()
-        || !(1..=12).contains(&mes)
-        || !(1..=dias_del_mes(anio, mes)).contains(&dia)
-    {
-        return None;
-    }
-    let mut ms = dias_desde_epoca(anio, mes, dia) * 86_400_000;
-    if resto.is_empty() {
-        return Some(ms);
-    }
-    let resto = resto.strip_prefix(['T', 't', ' '])?;
-    // Zona: `Z`, `+HH:MM` o `-HH:MM` al final.
-    let (hora, zona) = match resto.find(['Z', 'z', '+', '-']) {
-        Some(i) => resto.split_at(i),
-        None => (resto, ""),
-    };
-    let desfase = match zona {
-        "" | "Z" | "z" => 0,
-        z => {
-            let signo = if z.starts_with('-') { -1 } else { 1 };
-            let (h, m) = z.get(1..)?.split_once(':')?;
-            let (h, m) = (num(h)?, num(m)?);
-            if h > 23 || m > 59 {
-                return None;
-            }
-            signo * (h * 60 + m) * 60_000
-        }
-    };
-    let (hms, frac) = hora.split_once('.').unwrap_or((hora, ""));
-    let mut p = hms.split(':');
-    let h = num(p.next()?)?;
-    let mi = num(p.next()?)?;
-    let se = p.next().map_or(Some(0), num)?;
-    // Sin segundo intercalar (como `strptime` de la PoC de F1-17).
-    if p.next().is_some() || h > 23 || mi > 59 || se > 59 {
-        return None;
-    }
-    let fr = if frac.is_empty() {
-        0
-    } else {
-        if !frac.bytes().all(|b| b.is_ascii_digit()) {
-            return None;
-        }
-        // Los tres primeros digitos son milisegundos.
-        let mut d: String = frac.chars().take(3).collect();
-        while d.len() < 3 {
-            d.push('0');
-        }
-        num(&d)?
-    };
-    ms += ((h * 60 + mi) * 60 + se) * 1000 + fr - desfase;
-    Some(ms)
-}
-
 /// Clave de orden de `lastUpdated`: milisegundos desde la epoca, de un
 /// numero (ms) o de un texto ISO 8601. Un valor ausente, negativo, no
 /// finito, fuera de rango o que no es fecha da `None`, que nunca gana a una
@@ -763,7 +670,7 @@ fn orden_de_fecha(v: Option<&Value>) -> Option<i64> {
             let ms = (f.is_finite() && (0.0..9.0e15).contains(&f)).then(|| f.trunc() as i64);
             ms
         }
-        Value::String(s) => ms_de_iso(s.trim()).filter(|ms| *ms >= 0),
+        Value::String(s) => crate::fecha::ms_de_iso(s.trim()).filter(|ms| *ms >= 0),
         _ => None,
     }
 }
@@ -1680,36 +1587,6 @@ mod tests {
             assert_eq!(f(malo.clone()), None, "{malo}");
         }
         assert_eq!(orden_de_fecha(None), None);
-        // Dias que no existen en su mes y segundo 60 (H2 de TASK-083, ronda
-        // 1): ninguna fecha, como `strptime`.
-        for malo in [
-            "2026-02-29T10:00:00Z",
-            "2026-02-31T10:00:00Z",
-            "2026-04-31T10:00:00Z",
-            "2026-06-31",
-            "2026-09-31",
-            "2026-11-31",
-            "1900-02-29",
-            "2026-01-01T10:00:60Z",
-            "2026-01-32",
-            "2026-01-00",
-        ] {
-            assert_eq!(ms_de_iso(malo), None, "{malo}");
-        }
-        for bueno in [
-            "2024-02-29T10:00:00Z",
-            "2000-02-29",
-            "2026-02-28T23:59:59Z",
-            "2026-04-30",
-            "2026-12-31T00:00:00Z",
-            "2026-01-31",
-        ] {
-            assert!(ms_de_iso(bueno).is_some(), "{bueno}");
-        }
-        assert_eq!(
-            ms_de_iso("2024-02-29"),
-            ms_de_iso("2024-03-01").map(|x| x - 86_400_000)
-        );
         // Numero mas reciente contra texto ISO mas antiguo (y contra uno
         // invalido que, por texto, ordenaria despues): gana el numero.
         let m = Tmp::nueva("h4")?;
diff --git a/crates/tc2/src/lectura.rs b/crates/tc2/src/lectura.rs
index 0ec4688..fb7933a 100644
--- a/crates/tc2/src/lectura.rs
+++ b/crates/tc2/src/lectura.rs
@@ -55,16 +55,21 @@ pub(crate) fn no_se_lee(
     )
 }
 
-/// Lee un fichero; `None` si no existe y [`no_se_lee`] (con `ruta=`) si
-/// no se lee.
-pub(crate) fn opcional(op: &str, ruta: &Path) -> Result<Option<Vec<u8>>, Informe> {
+/// Lee un fichero; `Ok(None)` si no existe y el error del sistema si no se
+/// lee (el inventario lo necesita, 4D-54).
+pub(crate) fn si_existe(ruta: &Path) -> io::Result<Option<Vec<u8>>> {
     match std::fs::read(ruta) {
         Ok(b) => Ok(Some(b)),
         Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
-        Err(e) => Err(no_se_lee(op, &NO_SE_LEE, ruta, e, true)),
+        Err(e) => Err(e),
     }
 }
 
+/// [`si_existe`] con el informe [`no_se_lee`] (con `ruta=`) si no se lee.
+pub(crate) fn opcional(op: &str, ruta: &Path) -> Result<Option<Vec<u8>>, Informe> {
+    si_existe(ruta).map_err(|e| no_se_lee(op, &NO_SE_LEE, ruta, e, true))
+}
+
 /// Lee de `r` como mucho `tope` bytes: se lee un byte de mas, y si llega a
 /// leerse, `None` (sin carrera entre mirar el tamano y leer).
 pub(crate) fn acotado(r: impl io::Read, tope: u64) -> io::Result<Option<Vec<u8>>> {
@@ -86,10 +91,28 @@ pub(crate) fn texto_con_tope(ruta: &Path, tope: u64) -> io::Result<Option<String
         .transpose()
 }
 
-/// El texto de `ruta` con [`con_tope`]: `None` si pasa de `tope`, y los
-/// bytes que no son UTF-8 como `U+FFFD` (IMP-1 de TASK-150).
+/// El texto de `r` con [`acotado`]: `None` si pasa de `tope`, y los bytes
+/// que no son UTF-8 como `U+FFFD` (IMP-1 de TASK-150). Vale para stdin
+/// (4D-55).
+pub(crate) fn texto_acotado_lossy(r: impl io::Read, tope: u64) -> io::Result<Option<String>> {
+    Ok(acotado(r, tope)?.map(|b| String::from_utf8_lossy(&b).into_owned()))
+}
+
+/// El texto de `ruta` con [`texto_acotado_lossy`].
 pub(crate) fn texto_con_tope_lossy(ruta: &Path, tope: u64) -> io::Result<Option<String>> {
-    Ok(con_tope(ruta, tope)?.map(|b| String::from_utf8_lossy(&b).into_owned()))
+    texto_acotado_lossy(std::fs::File::open(ruta)?, tope)
+}
+
+/// Tope del JSON que Claude Code pasa por stdin (status line y hook `Stop`).
+const TOPE_STDIN: u64 = 1 << 20;
+
+/// El JSON que Claude Code pasa por stdin, con [`texto_acotado_lossy`] y
+/// [`TOPE_STDIN`]: vacio si no se lee o pasa del tope (D3 de TASK-161).
+pub(crate) fn stdin_de_claude_code() -> String {
+    texto_acotado_lossy(io::stdin().lock(), TOPE_STDIN)
+        .ok()
+        .flatten()
+        .unwrap_or_default()
 }
 
 /// Tope de un fichero externo (D4 de TASK-029).
@@ -141,6 +164,44 @@ pub fn fichero(ruta: &Path, tope: usize) -> Result<String, NoSeLeyo> {
     Ok(texto)
 }
 
+/// Los textos del catalogo de una orden para [`fichero_o_uso`].
+pub(crate) struct TextosDeFichero {
+    /// No se abre o falla la lectura (`{ruta}` y `{error}`).
+    pub(crate) no_se_lee: &'static Texto,
+    /// No es UTF-8 (`{ruta}`).
+    pub(crate) no_utf8: &'static Texto,
+    /// Vacio o solo con espacios (`{ruta}`).
+    pub(crate) vacio: &'static Texto,
+}
+
+/// El texto de [`fichero`] o el informe `{op} uso` con su `motivo=`
+/// (`no-se-lee`, `no-utf8`, `vacio`) y el diagnostico de `textos` con la ruta
+/// saneada; pasar del tope da lo que diga `grande` con esa ruta (cada orden
+/// tiene su motivo y su limite). La lectura de `import` y de `plan guardar`
+/// / `approve --pedir-cambios`, una sola vez.
+pub(crate) fn fichero_o_uso(
+    op: &str,
+    ruta: &Path,
+    tope: usize,
+    textos: &TextosDeFichero,
+    grande: impl FnOnce(String) -> Informe,
+) -> Result<String, Informe> {
+    fichero(ruta, tope).map_err(|n| {
+        let (motivo, m) = match n.motivo {
+            Motivo::Grande => return grande(n.ruta),
+            Motivo::NoSeLee => (
+                "no-se-lee",
+                Mensaje::nuevo(textos.no_se_lee).con("error", n.error),
+            ),
+            Motivo::NoUtf8 => ("no-utf8", Mensaje::nuevo(textos.no_utf8)),
+            Motivo::Vacio => ("vacio", Mensaje::nuevo(textos.vacio)),
+        };
+        Informe::nuevo(op, Resultado::Uso)
+            .con("motivo", motivo)
+            .diagnostico(m.con("ruta", n.ruta))
+    })
+}
+
 #[cfg(test)]
 mod tests {
     use super::*;
@@ -161,6 +222,32 @@ mod tests {
         Ok(())
     }
 
+    /// 4D-54: lo que no existe da `Ok(None)`; lo que existe y no se lee (una
+    /// carpeta), el error del sistema, nunca `None`.
+    #[test]
+    fn si_existe_distingue_ausente_de_ilegible() -> io::Result<()> {
+        let dir = crate::git::prueba::carpeta("lectura-si-existe")?;
+        let f = dir.join("f");
+        std::fs::write(&f, "x")?;
+        assert_eq!(si_existe(&dir.join("no-esta"))?, None);
+        assert_eq!(si_existe(&f)?, Some(b"x".to_vec()));
+        assert!(si_existe(&dir).is_err());
+        Ok(())
+    }
+
+    /// 4D-55: lo de un `Read` (stdin) que no es UTF-8 sale con `U+FFFD`, no
+    /// vacio; `tope + 1` bytes, `None`.
+    #[test]
+    fn texto_acotado_lossy_reemplaza_y_respeta_el_tope() -> io::Result<()> {
+        let bytes = [b'{', 0xff, b'}'];
+        assert_eq!(
+            texto_acotado_lossy(&bytes[..], 3)?,
+            Some("{\u{fffd}}".to_owned())
+        );
+        assert_eq!(texto_acotado_lossy(&bytes[..], 2)?, None);
+        Ok(())
+    }
+
     /// Frontera del tope: `tope` bytes se leen enteros; `tope + 1`, `None`.
     #[test]
     fn acotado_en_la_frontera() -> io::Result<()> {
diff --git a/crates/tc2/src/lib.rs b/crates/tc2/src/lib.rs
index ebad748..2e5412f 100644
--- a/crates/tc2/src/lib.rs
+++ b/crates/tc2/src/lib.rs
@@ -341,17 +341,7 @@ fn orden_version(json: bool, args: &[String], idioma: Idioma) -> Salida {
             .diagnostico(&i18n::catalogo::actualizar::USO_VERSION)
             .salida_en(json, idioma);
     }
-    let datos = std::env::current_exe()
-        .map_err(|e| {
-            lectura::no_se_lee(
-                version::VERSION,
-                &i18n::catalogo::actualizar::NO_SE_LEE_EL_EJECUTABLE,
-                std::path::Path::new("current_exe"),
-                e,
-                false,
-            )
-        })
-        .and_then(|exe| version::datos(&exe));
+    let datos = version::ejecutable(version::VERSION).and_then(|exe| version::datos(&exe));
     match datos {
         Ok(d) if json => Salida {
             codigo: 0,
@@ -409,7 +399,7 @@ fn orden_identidad(args: &[String]) -> Informe {
             git: &g,
             tty: std::io::stdin().is_terminal(),
             credenciales: plataforma::de_entorno(),
-            ahora: identidad::ahora(),
+            ahora: fecha::ahora(),
         },
     )
 }
@@ -439,7 +429,7 @@ fn de_una_tarea(
         }
     };
     let g = git::Git::nuevo();
-    let ahora = identidad::ahora();
+    let ahora = fecha::ahora();
     let i = transicion(&dir, &g, ahora, orden);
     // `start` que publico la toma (`estado=`) ya escribio el progreso con lo
     // que calculo dentro (un solo `git log` y una sola lectura de todos los
@@ -595,7 +585,7 @@ fn orden_revisoras(args: &[String]) -> Informe {
     let g = git::Git::nuevo();
     let claude = dir_claude();
     // Con tope: la orden falla si pasa, como con fichero.
-    let stdin = || lectura::acotado(std::io::stdin(), seleccion::orden::TOPE_RUTAS);
+    let stdin = || lectura::texto_acotado_lossy(std::io::stdin(), seleccion::orden::TOPE_RUTAS);
     seleccion::orden::orden(
         args,
         &seleccion::orden::Entorno {
@@ -618,7 +608,7 @@ fn orden_seleccion(args: &[String]) -> Informe {
     };
     let g = git::Git::nuevo();
     let claude = dir_claude();
-    let stdin = || Ok(Some(Vec::new()));
+    let stdin = || Ok(Some(String::new()));
     seleccion::orden::orden_seleccion(
         args,
         &seleccion::orden::Entorno {
@@ -647,7 +637,7 @@ fn orden_estimar(args: &[String], json: bool, idioma: Idioma) -> Salida {
         dir: &dir,
         git: &g,
         catalogo: &catalogo,
-        ahora: identidad::ahora(),
+        ahora: fecha::ahora(),
     };
     let (i, linea) = estimacion::orden(args, &e);
     let mut s = i.salida_en(json, idioma);
diff --git a/crates/tc2/src/main.rs b/crates/tc2/src/main.rs
index e6875fc..b7aa00f 100644
--- a/crates/tc2/src/main.rs
+++ b/crates/tc2/src/main.rs
@@ -47,7 +47,7 @@ fn main() -> ExitCode {
         let _ = tc2::progreso::seguir(
             &dir,
             &mut stdout,
-            &tc2::identidad::ahora,
+            &tc2::fecha::ahora,
             &|| false,
             tc2::progreso::ESPERA_SEGUIR,
             repetir,
diff --git a/crates/tc2/src/plan/mod.rs b/crates/tc2/src/plan/mod.rs
index fb6660f..7805a4b 100644
--- a/crates/tc2/src/plan/mod.rs
+++ b/crates/tc2/src/plan/mod.rs
@@ -59,6 +59,7 @@ use crate::git::{self, Git};
 use crate::i18n::Mensaje;
 use crate::i18n::catalogo::plan as txt;
 use crate::identidad::Quien;
+use crate::lectura::{MAX_BYTES, TextosDeFichero, fichero_o_uso};
 use crate::plataforma::errores::sanear;
 use crate::toma::Entorno;
 
@@ -127,35 +128,33 @@ fn orden_guardar(args: &[String], e: &Entorno<'_>) -> Informe {
                     .con("roles", nombres.join(", ")),
             );
     }
-    let contenido = match leer_fichero(&e.dir.join(fichero)) {
+    let contenido = match fichero_o_uso(NOMBRE, &e.dir.join(fichero), MAX_BYTES, &TEXTOS, grande) {
         Ok(c) => c,
         Err(i) => return i,
     };
     guardar_en(e, id, destino, &contenido)
 }
 
-/// Lee el fichero a publicar con [`crate::lectura::fichero`]: UTF-8, no
-/// vacio y de [`crate::lectura::MAX_BYTES`] como mucho. Un fallo es `uso`
-/// (como el fichero de `import`).
-fn leer_fichero(ruta: &Path) -> Result<String, Informe> {
-    use crate::lectura::{self, Motivo};
-    lectura::fichero(ruta, lectura::MAX_BYTES).map_err(|n| {
-        let (motivo, m) = match n.motivo {
-            Motivo::NoSeLee => (
-                "no-se-lee",
-                Mensaje::nuevo(&txt::NO_SE_LEE).con("error", n.error),
-            ),
-            Motivo::Grande => (
-                "grande",
-                Mensaje::nuevo(&txt::GRANDE).con("max", lectura::MAX_BYTES.to_string()),
-            ),
-            Motivo::NoUtf8 => ("no-utf8", Mensaje::nuevo(&txt::NO_UTF8)),
-            Motivo::Vacio => ("vacio", Mensaje::nuevo(&txt::VACIO)),
-        };
-        Informe::nuevo(NOMBRE, Resultado::Uso)
-            .con("motivo", motivo)
-            .diagnostico(m.con("ruta", n.ruta))
-    })
+/// Textos de la lectura del fichero a publicar
+/// ([`crate::lectura::fichero_o_uso`]: UTF-8, no vacio y de
+/// [`crate::lectura::MAX_BYTES`] como mucho; un fallo es `uso`, como el
+/// fichero de `import`).
+const TEXTOS: TextosDeFichero = TextosDeFichero {
+    no_se_lee: &txt::NO_SE_LEE,
+    no_utf8: &txt::NO_UTF8,
+    vacio: &txt::VACIO,
+};
+
+/// El fichero a publicar que pasa de [`crate::lectura::MAX_BYTES`]:
+/// `motivo=grande`, con el tope y la ruta saneada en el diagnostico.
+fn grande(ruta: String) -> Informe {
+    Informe::nuevo(NOMBRE, Resultado::Uso)
+        .con("motivo", "grande")
+        .diagnostico(
+            Mensaje::nuevo(&txt::GRANDE)
+                .con("max", MAX_BYTES.to_string())
+                .con("ruta", ruta),
+        )
 }
 
 /// `plan` de la tarea `id` con el carril pedido en el repo de `e`.
@@ -201,7 +200,7 @@ pub fn orden_approve(args: &[String], e: &Entorno<'_>) -> Informe {
     }
     match fichero {
         None => aprobar_en(e, id),
-        Some(f) => match leer_fichero(&e.dir.join(f)) {
+        Some(f) => match fichero_o_uso(NOMBRE, &e.dir.join(f), MAX_BYTES, &TEXTOS, grande) {
             Ok(c) => pedir_cambios_en(e, id, &c),
             Err(i) => i.renombrado(aprobar::NOMBRE),
         },
@@ -590,7 +589,7 @@ mod tests {
         ] {
             let ruta = raiz.join(nombre);
             std::fs::write(&ruta, bytes)?;
-            let r = leer_fichero(&ruta);
+            let r = fichero_o_uso(NOMBRE, &ruta, MAX_BYTES, &TEXTOS, grande);
             assert_eq!(
                 r.as_ref().err().and_then(|i| i.valor("motivo")),
                 motivo,
@@ -598,9 +597,25 @@ mod tests {
             );
             if let Err(i) = r {
                 assert_eq!(i.resultado, Resultado::Uso, "{nombre}");
+                // El diagnostico nombra el fichero; el de grande, tambien el
+                // tope (texto propio de `plan`, no el de `import`).
+                let d = i.diagnostico_en(Idioma::Es).unwrap_or_default();
+                assert!(d.contains(nombre), "{d}");
+                assert_eq!(
+                    nombre == "grande.md",
+                    d.contains(&format!("{tope} bytes")),
+                    "{d}"
+                );
             }
         }
-        let i = leer_fichero(&raiz.join("no\nexiste.md")).err();
+        let i = fichero_o_uso(
+            NOMBRE,
+            &raiz.join("no\nexiste.md"),
+            MAX_BYTES,
+            &TEXTOS,
+            grande,
+        )
+        .err();
         assert_eq!(
             i.as_ref().and_then(|i| i.valor("motivo")),
             Some("no-se-lee")
diff --git a/crates/tc2/src/plataforma/app_github.rs b/crates/tc2/src/plataforma/app_github.rs
index 537255f..c1520d8 100644
--- a/crates/tc2/src/plataforma/app_github.rs
+++ b/crates/tc2/src/plataforma/app_github.rs
@@ -16,7 +16,6 @@
 
 use std::cell::{Cell, RefCell};
 use std::path::Path;
-use std::time::{SystemTime, UNIX_EPOCH};
 
 use base64::Engine as _;
 use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
@@ -28,6 +27,7 @@ use super::credenciales::{Credenciales, FalloCredencial, Rol, Secreto, causas, i
 use super::errores::sanear;
 use super::github::repo_valido;
 use super::http::{Base, Cliente, FalloHttp, Metodo, Respuesta};
+use crate::fecha::ahora;
 
 /// Antes de `expires_at` se deja de usar un token y se pide otro (los
 /// tokens de instalacion duran 1 h).
@@ -254,7 +254,7 @@ impl CredencialesApp {
             return Err(fallo_estado(&r, causas::PERMISOS_NO_CONCEDIDOS));
         }
         let t: TokenApi = leer(&r)?;
-        let expira = crate::inventario::ms_de_iso(&t.expires_at)
+        let expira = crate::fecha::ms_de_iso(&t.expires_at)
             .and_then(|ms| u64::try_from(ms / 1000).ok())
             .ok_or_else(|| FalloCredencial::Acunar {
                 causa: causas::RESPUESTA_INESPERADA,
@@ -303,13 +303,6 @@ impl Credenciales for CredencialesApp {
     }
 }
 
-/// Segundos desde 1970.
-fn ahora() -> u64 {
-    SystemTime::now()
-        .duration_since(UNIX_EPOCH)
-        .map_or(0, |d| d.as_secs())
-}
-
 /// Primer permiso del rol que el token no concede con el nivel pedido
 /// (`write` cubre `read`), como `permiso:nivel`.
 fn permiso_que_falta(
diff --git a/crates/tc2/src/plataforma/errores.rs b/crates/tc2/src/plataforma/errores.rs
index 280290e..b43a75a 100644
--- a/crates/tc2/src/plataforma/errores.rs
+++ b/crates/tc2/src/plataforma/errores.rs
@@ -66,10 +66,7 @@ fn espera(r: &Respuesta) -> String {
     if let Some(s) = r.reintentar.as_deref().filter(|s| es_numero(s)) {
         return s.to_owned();
     }
-    let ahora = std::time::SystemTime::now()
-        .duration_since(std::time::UNIX_EPOCH)
-        .map(|d| d.as_secs())
-        .unwrap_or(0);
+    let ahora = crate::fecha::ahora();
     r.reinicio
         .as_deref()
         .and_then(|s| s.parse::<u64>().ok())
diff --git a/crates/tc2/src/proceso.rs b/crates/tc2/src/proceso.rs
index 7c531f1..0e21305 100644
--- a/crates/tc2/src/proceso.rs
+++ b/crates/tc2/src/proceso.rs
@@ -24,6 +24,51 @@ pub(crate) fn grupo_propio(c: &mut Command) -> &mut Command {
     c
 }
 
+/// La orden que lanza `linea` con la shell `shell` (`cmd`, `pwsh` o una
+/// POSIX con `-c`), la unica de `tc2` (4D-57): la de `tc2 verificar` y la
+/// de los tests de [`prueba::shell`].
+pub(crate) fn orden_de_shell(shell: &str, linea: &str) -> Command {
+    match shell {
+        "cmd" => {
+            let mut c = Command::new("cmd");
+            #[cfg(windows)]
+            {
+                use std::os::windows::process::CommandExt;
+                c.raw_arg(format!("/d /s /c \"{linea}\""));
+            }
+            #[cfg(not(windows))]
+            c.args(["/d", "/s", "/c", linea]);
+            c
+        }
+        "pwsh" => {
+            let mut c = Command::new("pwsh");
+            c.args(["-NoProfile", "-NonInteractive", "-Command", linea]);
+            c
+        }
+        otra => {
+            let mut c = Command::new(otra);
+            c.args(["-c", linea]);
+            c
+        }
+    }
+}
+
+/// Soporte de los tests que lanzan una shell.
+#[cfg(test)]
+pub(crate) mod prueba {
+    use std::process::Command;
+
+    /// [`super::orden_de_shell`] con la shell del sistema: `cmd` con
+    /// `windows` en Windows y `sh` con `unix` en los demas.
+    pub(crate) fn shell(windows: &str, unix: &str) -> Command {
+        if cfg!(windows) {
+            super::orden_de_shell("cmd", windows)
+        } else {
+            super::orden_de_shell("sh", unix)
+        }
+    }
+}
+
 /// Espera a `hijo` como mucho `plazo`: `Ok(Some(estado))` si acabo y
 /// `Ok(None)` si se cumplio el plazo. Al cumplirse, o si falla `try_wait`
 /// (sin saber si sigue vivo), se mata el arbol entero ([`matar_arbol`]) y el
@@ -87,18 +132,10 @@ mod tests {
     #[test]
     fn al_plazo_mata_el_arbol_entero() -> io::Result<()> {
         use std::io::Read as _;
-        let mut c = if cfg!(windows) {
-            let mut c = Command::new("cmd");
-            c.args([
-                "/c",
-                "start /b ping -n 30 127.0.0.1 & ping -n 30 127.0.0.1 >nul",
-            ]);
-            c
-        } else {
-            let mut c = Command::new("sh");
-            c.args(["-c", "sleep 30 & sleep 30"]);
-            c
-        };
+        let mut c = prueba::shell(
+            "start /b ping -n 30 127.0.0.1 & ping -n 30 127.0.0.1 >nul",
+            "sleep 30 & sleep 30",
+        );
         grupo_propio(&mut c)
             .stdin(Stdio::null())
             .stdout(Stdio::piped())
diff --git a/crates/tc2/src/progreso/mod.rs b/crates/tc2/src/progreso/mod.rs
index a8887f6..ed1dd64 100644
--- a/crates/tc2/src/progreso/mod.rs
+++ b/crates/tc2/src/progreso/mod.rs
@@ -17,7 +17,6 @@ pub mod calculo;
 pub mod fichero;
 pub mod linea;
 
-use std::io::Read;
 use std::path::{Path, PathBuf};
 
 pub use calculo::calcular;
@@ -30,9 +29,6 @@ use crate::git::Git;
 /// [`distribucion::STATUS_LINE`]).
 pub const ESTADO: &str = "estado";
 
-/// Bytes como mucho del JSON de la status line que se leen de stdin.
-pub const LIMITE_STDIN: u64 = 1024 * 1024;
-
 /// Bytes como mucho de un fichero `.git` o `commondir`.
 const LIMITE_GIT: u64 = 4096;
 
@@ -361,13 +357,9 @@ pub fn seguir(
 /// `tc2 estado --stdin` en el proceso: lee stdin (con tope), la carpeta
 /// actual y el reloj. Siempre codigo 0 y stderr vacio.
 pub fn estado_del_proceso() -> Salida {
-    let mut entrada = String::new();
-    let _ = std::io::stdin()
-        .lock()
-        .take(LIMITE_STDIN)
-        .read_to_string(&mut entrada);
+    let entrada = crate::lectura::stdin_de_claude_code();
     let cwd = std::env::current_dir().ok();
-    let l = orden_estado(&entrada, cwd.as_deref(), crate::identidad::ahora());
+    let l = orden_estado(&entrada, cwd.as_deref(), crate::fecha::ahora());
     Salida {
         codigo: 0,
         stdout: format!("{l}\n"),
diff --git a/crates/tc2/src/roadmap/mod.rs b/crates/tc2/src/roadmap/mod.rs
index f6253a0..a710c36 100644
--- a/crates/tc2/src/roadmap/mod.rs
+++ b/crates/tc2/src/roadmap/mod.rs
@@ -271,7 +271,7 @@ pub fn orden(args: &[String], json: bool, idioma: Idioma, catalogo: Catalogo<'_>
         }
     };
     let g = Git::nuevo();
-    let ahora = crate::identidad::ahora();
+    let ahora = crate::fecha::ahora();
     // La frescura de las dos que leen (F3-5b): en el texto de `roadmap`, la
     // hora va a stderr (el stdout es el ROADMAP byte a byte, C9).
     let mut frescura = None;
@@ -340,7 +340,7 @@ fn personas_con_avisos(g: &Git, dir: &Path) -> (Personas, Vec<&'static str>) {
 /// (su `commit=`, sus `avisos=`, `remoto=` y `sincronizado=`). Con la zona
 /// rota, `rechazada motivo=roadmap-roto`.
 pub fn imprimir_en(g: &Git, dir: &Path) -> Result<(String, Informe), Informe> {
-    imprimir(g, dir, crate::identidad::ahora()).map(|(t, i, _)| (t, i))
+    imprimir(g, dir, crate::fecha::ahora()).map(|(t, i, _)| (t, i))
 }
 
 /// [`imprimir_en`] con su frescura. El texto es solo el ROADMAP: la hora
@@ -373,7 +373,7 @@ fn zona_rota(s: &Situacion, commit: &str) -> Informe {
 /// su zona esta rota (D3). Trae antes la rama de estado (F3-5b) y no escribe
 /// nada mas.
 pub fn comparar_en(g: &Git, dir: &Path) -> Informe {
-    comparar(g, dir, crate::identidad::ahora()).0
+    comparar(g, dir, crate::fecha::ahora()).0
 }
 
 /// [`comparar_en`] con su frescura (`None` si no se llego a leer).
diff --git a/crates/tc2/src/seleccion/orden.rs b/crates/tc2/src/seleccion/orden.rs
index 20b2091..667887f 100644
--- a/crates/tc2/src/seleccion/orden.rs
+++ b/crates/tc2/src/seleccion/orden.rs
@@ -79,9 +79,9 @@ pub struct Entorno<'a> {
     /// Carpeta de Claude Code, si se sabe.
     pub claude: Option<&'a Path>,
     /// Lee la entrada estandar (para `--rutas -`) con un tope de
-    /// [`TOPE_RUTAS`] bytes (`crate::lectura::acotado`): `None` si pasa, y
-    /// la orden falla igual que con fichero.
-    pub stdin: &'a dyn Fn() -> std::io::Result<Option<Vec<u8>>>,
+    /// [`TOPE_RUTAS`] bytes y `U+FFFD` (`crate::lectura::texto_acotado_lossy`):
+    /// `None` si pasa, y la orden falla igual que con fichero.
+    pub stdin: &'a dyn Fn() -> std::io::Result<Option<String>>,
 }
 
 /// Inventario y catalogo con los que se selecciona, y los avisos de
@@ -245,7 +245,23 @@ fn tabla_ilegible(comando: &str, error: String) -> Informe {
 /// lee o pasa del tope.
 fn leer_con_tope(comando: &str, ruta: &str) -> Result<String, Informe> {
     let p = Path::new(ruta);
-    crate::lectura::texto_con_tope_lossy(p, TOPE_RUTAS)
+    texto_o_informe(
+        comando,
+        p,
+        crate::lectura::texto_con_tope_lossy(p, TOPE_RUTAS),
+    )
+}
+
+/// Lo `leido` de `p` (un fichero, o `-` para stdin) con
+/// `texto_con_tope_lossy` o `texto_acotado_lossy`, o el informe
+/// [`no_se_lee`] de `comando` si no se leyo o paso del tope: el mismo
+/// camino por fichero y por stdin (4D-58).
+fn texto_o_informe(
+    comando: &str,
+    p: &Path,
+    leido: std::io::Result<Option<String>>,
+) -> Result<String, Informe> {
+    leido
         .map_err(|x| no_se_lee(comando, &txt::NO_SE_LEE, p, x, false))?
         .ok_or_else(|| {
             let e = format!("mas de {TOPE_RUTAS} bytes");
@@ -423,13 +439,7 @@ pub fn orden(a: &[String], e: &Entorno<'_>) -> Informe {
 fn paso(a: &[String], e: &Entorno<'_>) -> Result<Informe, Informe> {
     let a = args(a)?;
     let texto = match a.rutas.as_deref() {
-        Some("-") => {
-            let ilegible = |x: String| no_se_lee(NOMBRE, &txt::NO_SE_LEE, Path::new("-"), x, false);
-            let b = (e.stdin)()
-                .map_err(|x| ilegible(x.to_string()))?
-                .ok_or_else(|| ilegible(format!("mas de {TOPE_RUTAS} bytes")))?;
-            String::from_utf8(b).map_err(|x| ilegible(x.to_string()))?
-        }
+        Some("-") => texto_o_informe(NOMBRE, Path::new("-"), (e.stdin)())?,
         Some(f) => leer_con_tope(NOMBRE, f)?,
         None => return Err(uso("sin-rutas")),
     };
diff --git a/crates/tc2/src/siguiente.rs b/crates/tc2/src/siguiente.rs
index 9ecd244..8065eeb 100644
--- a/crates/tc2/src/siguiente.rs
+++ b/crates/tc2/src/siguiente.rs
@@ -42,7 +42,7 @@ pub fn orden(args: &[String], json: bool, idioma: Idioma) -> Salida {
     }
     match std::env::current_dir() {
         Ok(dir) => {
-            let (i, aviso) = siguiente(&Git::nuevo(), &dir, crate::identidad::ahora());
+            let (i, aviso) = siguiente(&Git::nuevo(), &dir, crate::fecha::ahora());
             let mut s = i.salida_en(json, idioma);
             if let (0, Some(a)) = (s.codigo, aviso) {
                 s.stderr.push_str(&a.texto(idioma));
@@ -58,7 +58,7 @@ pub fn orden(args: &[String], json: bool, idioma: Idioma) -> Salida {
 
 /// `next` sobre el estado recien traido al clon de `dir` (F3-5b).
 pub fn siguiente_en(g: &Git, dir: &Path) -> Informe {
-    siguiente(g, dir, crate::identidad::ahora()).0
+    siguiente(g, dir, crate::fecha::ahora()).0
 }
 
 /// `next` tras traer la rama de estado: el informe (con `remoto=` y
diff --git a/crates/tc2/src/tablero.rs b/crates/tc2/src/tablero.rs
index 7ef22ea..3da589d 100644
--- a/crates/tc2/src/tablero.rs
+++ b/crates/tc2/src/tablero.rs
@@ -425,7 +425,7 @@ struct Leido {
 /// estado (F3-5b), con los avisos de personas. Sin rama de estado,
 /// `rechazada motivo=sin-rama-de-estado`.
 fn tablero_en(g: &Git, dir: &Path, op: &str, con_local: bool) -> Result<Leido, Informe> {
-    let ahora = crate::identidad::ahora();
+    let ahora = crate::fecha::ahora();
     let (vista, frescura) =
         estado::leer_fresco(g, dir, ahora).map_err(|i: Informe| i.renombrado(op))?;
     let local = if con_local {
diff --git a/crates/tc2/src/tarea/cuerpo.rs b/crates/tc2/src/tarea/cuerpo.rs
index 7ddf476..38c93bc 100644
--- a/crates/tc2/src/tarea/cuerpo.rs
+++ b/crates/tc2/src/tarea/cuerpo.rs
@@ -246,7 +246,7 @@ impl Cuerpo {
             .lines()
             .rev()
             .filter_map(|l| l.trim().strip_prefix('|')?.split('|').next())
-            .find_map(|fecha| crate::inventario::ms_de_iso(fecha.trim()))
+            .find_map(|fecha| crate::fecha::ms_de_iso(fecha.trim()))
             .and_then(|ms| u64::try_from(ms / 1000).ok())
     }
 }
diff --git a/crates/tc2/src/toma/operacion.rs b/crates/tc2/src/toma/operacion.rs
index a08e560..591e25c 100644
--- a/crates/tc2/src/toma/operacion.rs
+++ b/crates/tc2/src/toma/operacion.rs
@@ -251,7 +251,7 @@ pub fn desde_anotacion(a: &str) -> Option<Box<dyn Operacion>> {
         a.id,
         a.asignado,
         "agente",
-        crate::identidad::ahora(),
+        crate::fecha::ahora(),
     )))
 }
 
diff --git a/crates/tc2/src/verificacion/ejecutar.rs b/crates/tc2/src/verificacion/ejecutar.rs
index a4f9705..4d474fc 100644
--- a/crates/tc2/src/verificacion/ejecutar.rs
+++ b/crates/tc2/src/verificacion/ejecutar.rs
@@ -19,7 +19,7 @@
 
 use std::io::{IsTerminal, Read};
 use std::path::{Path, PathBuf};
-use std::process::{Command, Stdio};
+use std::process::Stdio;
 use std::time::{Duration, Instant};
 
 use crate::Salida;
@@ -42,9 +42,6 @@ pub const PERFILES: [&str; 4] = ["rapida", "impacto", "completa", "pesada"];
 /// Lineas de la salida del comando que `--hook` pasa al agente en rojo.
 const LINEAS_RESUMEN: usize = 15;
 
-/// Tope de lo que se lee de stdin con `--hook`.
-const LIMITE_STDIN: u64 = 1 << 20;
-
 /// `tc2 verificar` con los argumentos ya sin `--json`.
 pub fn orden(args: &[String], json: bool, idioma: Idioma) -> Salida {
     // Con `--hook`, nada que no sea el rojo de la rapida bloquea la parada:
@@ -134,8 +131,7 @@ fn stop_hook_activo() -> bool {
     if stdin.is_terminal() {
         return false;
     }
-    let mut entrada = String::new();
-    let _ = stdin.lock().take(LIMITE_STDIN).read_to_string(&mut entrada);
+    let entrada = crate::lectura::stdin_de_claude_code();
     serde_json::from_str::<serde_json::Value>(&entrada)
         .ok()
         .and_then(|v| {
@@ -316,33 +312,6 @@ enum Fin {
     Timeout,
 }
 
-/// La linea de la shell: `<shell> <opciones> "<comando> --perfil <p>"`.
-fn orden_de_shell(shell: &str, linea: &str) -> Command {
-    match shell {
-        "cmd" => {
-            let mut c = Command::new("cmd");
-            #[cfg(windows)]
-            {
-                use std::os::windows::process::CommandExt;
-                c.raw_arg(format!("/d /s /c \"{linea}\""));
-            }
-            #[cfg(not(windows))]
-            c.args(["/d", "/s", "/c", linea]);
-            c
-        }
-        "pwsh" => {
-            let mut c = Command::new("pwsh");
-            c.args(["-NoProfile", "-NonInteractive", "-Command", linea]);
-            c
-        }
-        otra => {
-            let mut c = Command::new(otra);
-            c.args(["-c", linea]);
-            c
-        }
-    }
-}
-
 fn lanzar(
     raiz: &Path,
     v: &Verificacion,
@@ -351,7 +320,7 @@ fn lanzar(
     captura: Option<&Path>,
 ) -> std::io::Result<Fin> {
     let linea = format!("{} --perfil {perfil}", v.comando);
-    let mut c = orden_de_shell(&v.shell, &linea);
+    let mut c = crate::proceso::orden_de_shell(&v.shell, &linea);
     c.current_dir(raiz)
         .env("TC2_PERFIL", perfil)
         .stdin(Stdio::null());
diff --git a/crates/tc2/src/version.rs b/crates/tc2/src/version.rs
index 4b4215e..df7b092 100644
--- a/crates/tc2/src/version.rs
+++ b/crates/tc2/src/version.rs
@@ -7,7 +7,7 @@
 //! compararlo con `cli.lock`, pero quien comprueba es siempre otro proceso
 //! (punto 4): un binario manipulado podria mentir sobre si mismo.
 
-use std::path::Path;
+use std::path::{Path, PathBuf};
 
 use distribucion::Target;
 
@@ -59,11 +59,21 @@ pub fn target_actual() -> String {
     )
 }
 
+/// El ejecutable de este proceso (`current_exe`), o el informe `{op} error`
+/// de [`ilegible`] si no se sabe (4D-56: `version` y `actualizar --cli`).
+pub(crate) fn ejecutable(op: &str) -> Result<PathBuf, Informe> {
+    std::env::current_exe().map_err(|e| ilegible(op, Path::new("current_exe"), e))
+}
+
+/// Informe `{op} error` de que el ejecutable de `ruta` no se lee
+/// (`NO_SE_LEE_EL_EJECUTABLE`, sin `ruta=` en la linea).
+fn ilegible(op: &str, ruta: &Path, e: impl std::fmt::Display) -> Informe {
+    crate::lectura::no_se_lee(op, &txt::NO_SE_LEE_EL_EJECUTABLE, ruta, e, false)
+}
+
 /// Datos de `version` para el ejecutable de `ruta`.
 pub fn datos(ruta: &Path) -> Result<DatosVersion, Informe> {
-    let bytes = std::fs::read(ruta).map_err(|e| {
-        crate::lectura::no_se_lee(VERSION, &txt::NO_SE_LEE_EL_EJECUTABLE, ruta, e, false)
-    })?;
+    let bytes = std::fs::read(ruta).map_err(|e| ilegible(VERSION, ruta, e))?;
     Ok(DatosVersion {
         version: crate::VERSION.to_owned(),
         protocolo: PROTOCOLO,
@@ -132,6 +142,18 @@ pub fn compatible(args: &[String]) -> Informe {
 mod tests {
     use super::*;
 
+    /// 4D-56: el fallo de `current_exe` es `{op} error` sin `ruta=` en la
+    /// linea, y el diagnostico dice `current_exe` y el error.
+    #[test]
+    fn ilegible_sin_ruta_en_la_linea() {
+        let i = ilegible(VERSION, Path::new("current_exe"), "sin permiso");
+        assert_eq!(i.linea(), "version error");
+        assert_eq!(
+            i.diagnostico_en(crate::i18n::Idioma::Es).as_deref(),
+            Some("no se puede leer el ejecutable de tc2 (current_exe): sin permiso")
+        );
+    }
+
     #[test]
     fn rangos_de_protocolo() {
         assert_eq!(leer_rango("1-1"), Some((1, 1)));
diff --git a/xtask/src/main.rs b/xtask/src/main.rs
index 9f04280..7c4bb34 100644
--- a/xtask/src/main.rs
+++ b/xtask/src/main.rs
@@ -259,7 +259,7 @@ fn verificar(perfil: Perfil) -> Result<(), String> {
     let destino = std::env::var_os("TC2_INFORME")
         .filter(|v| !v.is_empty())
         .map(PathBuf::from);
-    let inicio = segundos_unix();
+    let inicio = distribucion::fecha::ahora();
     let mut pasos = Vec::new();
     let resultado = verificar_pasos(perfil, &mut pasos);
     let Some(ruta) = destino else {
@@ -270,7 +270,7 @@ fn verificar(perfil: Perfil) -> Result<(), String> {
         verde: resultado.is_ok(),
         commit: commit_actual(),
         inicio,
-        fin: segundos_unix(),
+        fin: distribucion::fecha::ahora(),
         pasos,
     };
     match (escribir_informe(&ruta, &informe.json()), resultado) {
@@ -391,8 +391,8 @@ impl InformeVerificacion {
             "{{\n  \"version\": 1,\n  \"perfil\": \"{}\",\n  \"resultado\": \"{}\",\n  \"commit\": {commit},\n  \"inicio\": \"{}\",\n  \"fin\": \"{}\",\n  \"pasos\": [\n{}\n  ]\n}}\n",
             self.perfil.nombre(),
             resultado(self.verde),
-            fecha_utc(self.inicio),
-            fecha_utc(self.fin),
+            distribucion::fecha::instante(self.inicio),
+            distribucion::fecha::instante(self.fin),
             pasos.join(",\n")
         )
     }
@@ -405,13 +405,7 @@ fn escribir_informe(ruta: &Path, json: &str) -> Result<(), String> {
     std::fs::write(ruta, json).map_err(|e| format!("informe {}: {e}", ruta.display()))
 }
 
-fn segundos_unix() -> u64 {
-    std::time::SystemTime::now()
-        .duration_since(std::time::UNIX_EPOCH)
-        .map_or(0, |d| d.as_secs())
-}
-
-/// `git rev-parse HEAD`, solo si da 40 hex en minusculas.
+/// `git rev-parse HEAD`, solo si es un SHA de commit ([`dist::es_sha`]).
 fn commit_actual() -> Option<String> {
     let raiz = raiz_workspace().ok()?;
     let salida = Command::new("git")
@@ -421,31 +415,7 @@ fn commit_actual() -> Option<String> {
         .ok()?;
     let texto = String::from_utf8(salida.stdout).ok()?;
     let sha = texto.trim();
-    let hex = |c: char| c.is_ascii_digit() || ('a'..='f').contains(&c);
-    (salida.status.success() && sha.len() == 40 && sha.chars().all(hex)).then(|| sha.to_owned())
-}
-
-/// `AAAA-MM-DDTHH:MM:SSZ` de unos segundos Unix (algoritmo de dias civiles de
-/// H. Hinnant). Copia de `tc2::fecha::instante` a proposito (A8-03): xtask
-/// solo depende de `distribucion`, no de `tc2`.
-fn fecha_utc(segundos: u64) -> String {
-    let dias = segundos / 86_400;
-    let resto = segundos % 86_400;
-    let z = dias + 719_468;
-    let era = z / 146_097;
-    let doe = z - era * 146_097;
-    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
-    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
-    let mp = (5 * doy + 2) / 153;
-    let dia = doy - (153 * mp + 2) / 5 + 1;
-    let mes = if mp < 10 { mp + 3 } else { mp - 9 };
-    let anio = yoe + era * 400 + u64::from(mes <= 2);
-    format!(
-        "{anio:04}-{mes:02}-{dia:02}T{:02}:{:02}:{:02}Z",
-        resto / 3600,
-        resto % 3600 / 60,
-        resto % 60
-    )
+    (salida.status.success() && dist::es_sha(sha)).then(|| sha.to_owned())
 }
 
 fn raiz_workspace() -> Result<PathBuf, String> {
@@ -707,8 +677,6 @@ mod tests {
             pasos: vec![p("fmt", true, 1), p("clippy", false, 42)],
         };
         assert_eq!(Ok(rojo.json()), fixture("xtask-rojo.json"));
-        assert_eq!(fecha_utc(0), "1970-01-01T00:00:00Z");
-        assert_eq!(fecha_utc(951_868_799), "2000-02-29T23:59:59Z");
     }
 
     #[test]
diff --git a/xtask/src/workflows.rs b/xtask/src/workflows.rs
index 8629447..4d33084 100644
--- a/xtask/src/workflows.rs
+++ b/xtask/src/workflows.rs
@@ -41,6 +41,8 @@
 use std::collections::BTreeSet;
 use std::path::PathBuf;
 
+use distribucion::es_sha;
+
 #[derive(Debug, Clone, PartialEq, Eq)]
 enum Nodo {
     Escalar(String),
@@ -412,10 +414,6 @@ fn escribe(permisos: Option<&Nodo>) -> Result<bool, String> {
     }
 }
 
-fn es_sha(texto: &str) -> bool {
-    texto.len() == 40 && texto.chars().all(|c| c.is_ascii_hexdigit())
-}
-
 /// Lo que cambia entre los workflows de la lista blanca: el de verificacion
 /// (F5-1) y el del revisor IA (F6-3).
 struct Perfil {
@@ -1855,13 +1853,17 @@ fn uses_a_nivel_de_job_exige_sha() {
         lint_github(&llamador("0123456789abcdef0123456789abcdef01234567")),
         Vec::<String>::new()
     );
-    let errores = lint_github(&llamador("v1"));
-    assert!(
-        errores
-            .iter()
-            .any(|e| e.contains("job v: workflow reutilizable sin fijar por SHA")),
-        "{errores:?}"
-    );
+    // MEN-4 (TASK-153): la regla es `distribucion::es_sha`, en minusculas
+    // como lo da git; un pin en mayusculas no vale.
+    for version in ["v1", "0123456789ABCDEF0123456789ABCDEF01234567"] {
+        let errores = lint_github(&llamador(version));
+        assert!(
+            errores
+                .iter()
+                .any(|e| e.contains("job v: workflow reutilizable sin fijar por SHA")),
+            "{version}: {errores:?}"
+        );
+    }
 }
 
 /// El grupo de concurrencia incluye la PR o la ref: solo se encolan las
````

## Excluido del diff (4 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-161/tarea.md                                                     |  50 -----------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-161/planificacion/brainstorm/peticion-plan-1.md |   0
 tareas/{01-en-diseno => 02-en-curso}/TASK-161/planificacion/plan-final.md                 |   0
 tareas/02-en-curso/TASK-161/tarea.md                                                      | 228 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 4 files changed, 228 insertions(+), 50 deletions(-)
````

## Tests del diff (12 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/arnes_e2e/mod.rs" ":(literal)crates/tc2/tests/comun/remoto.rs" ":(literal)crates/tc2/tests/estimacion.rs" ":(literal)crates/tc2/tests/frescura.rs" ":(literal)crates/tc2/tests/identidades.rs" ":(literal)crates/tc2/tests/plataforma.rs" ":(literal)crates/tc2/tests/progreso.rs" ":(literal)crates/tc2/tests/revision.rs" ":(literal)crates/tc2/tests/revisoras.rs" ":(literal)crates/tc2/tests/solape.rs" ":(literal)crates/tc2/tests/soporte.rs" ":(literal)crates/tc2/tests/toma.rs"
````

````
crates/tc2/tests/arnes_e2e/mod.rs |  5 +----
 crates/tc2/tests/comun/remoto.rs  |  6 +++---
 crates/tc2/tests/estimacion.rs    |  6 +++---
 crates/tc2/tests/frescura.rs      |  2 +-
 crates/tc2/tests/identidades.rs   | 11 +++--------
 crates/tc2/tests/plataforma.rs    |  6 +-----
 crates/tc2/tests/progreso.rs      | 53 +++++++++++++++++++++++++++++++++++++++++------------
 crates/tc2/tests/revision.rs      |  4 ++--
 crates/tc2/tests/revisoras.rs     | 25 +++++++++++++++++++++++++
 crates/tc2/tests/solape.rs        |  2 +-
 crates/tc2/tests/soporte.rs       |  2 +-
 crates/tc2/tests/toma.rs          |  4 ++--
 12 files changed, 84 insertions(+), 42 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `ahora` (crates/distribucion/src/fecha.rs:8) ~ `ahora` (crates/tc2/src/identidad.rs:272), `ahora` (crates/tc2/src/plataforma/app_github.rs:307), `ahora` (crates/tc2/tests/identidades.rs:60)
- `instante` (crates/distribucion/src/fecha.rs:16) ~ `instante` (crates/tc2/src/fecha.rs:10)
- `fecha_de_dias` (crates/distribucion/src/fecha.rs:30) ~ `fecha_de_dias` (crates/tc2/src/fecha.rs:24)
- `dias_desde_epoca` (crates/distribucion/src/fecha.rs:45) ~ `dias_desde_epoca` (crates/tc2/src/inventario.rs:661)
- `dias_del_mes` (crates/distribucion/src/fecha.rs:56) ~ `dias_del_mes` (crates/tc2/src/inventario.rs:672)
- `fechas_civiles` (crates/distribucion/src/fecha.rs:71) ~ `fechas_civiles` (crates/tc2/src/fecha.rs:43)
- `instante_en_utc` (crates/distribucion/src/fecha.rs:109) ~ `instante_en_utc` (crates/tc2/src/fecha.rs:51)
- `es_sha` (crates/distribucion/src/lib.rs:220) ~ `es_sha` (crates/tc2/src/git/mod.rs:190), `es_sha` (xtask/src/workflows.rs:415)
- `es_sha_admite_40_y_64_en_minusculas` (crates/distribucion/src/lib.rs:330) ~ `es_sha_admite_40_y_64_en_minusculas` (crates/tc2/src/git/mod.rs:322)
- `hoy` (crates/tc2/src/fecha.rs:14) ~ `hoy` (crates/tc2/src/alta.rs:721)
- `ms_de_iso` (crates/tc2/src/fecha.rs:21) ~ `ms_de_iso` (crates/tc2/src/inventario.rs:684)
- `opcional` (crates/tc2/src/lectura.rs:69) ~ `opcional` (crates/tc2/src/config/claves.rs:150), `opcional` (crates/tc2/src/tarea/yaml.rs:186)
- `grande` (crates/tc2/src/plan/mod.rs:150) ~ `grande` (crates/tc2/src/importar/fichero.rs:173)
- `orden_de_shell` (crates/tc2/src/proceso.rs:30) ~ `orden_de_shell` (crates/tc2/src/verificacion/ejecutar.rs:320)
- `shell` (crates/tc2/src/proceso.rs:63) ~ `shell` (crates/tc2/src/actualizar_cli.rs:772)
- ... y 1 mas (tope 15)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `instante` (crates/distribucion/src/fecha.rs:16) ~ `instante` (crates/tc2/src/fecha.rs:10): 100 %
- `instante_en_utc` (crates/distribucion/src/fecha.rs:109) ~ `instante_en_utc` (crates/tc2/src/fecha.rs:51): 100 %
- `es_sha_admite_40_y_64_en_minusculas` (crates/distribucion/src/lib.rs:330) ~ `es_sha_admite_40_y_64_en_minusculas` (crates/tc2/src/git/mod.rs:322): 100 %
- `ms_de_iso` (crates/tc2/src/fecha.rs:21) ~ `ms_de_iso` (crates/tc2/src/inventario.rs:684): 100 %
- `dias_desde_epoca` (crates/distribucion/src/fecha.rs:45) ~ `dias_desde_epoca` (crates/tc2/src/inventario.rs:661): 99 %
- `dias_del_mes` (crates/distribucion/src/fecha.rs:56) ~ `dias_del_mes` (crates/tc2/src/inventario.rs:672): 98 %
- `ahora` (crates/distribucion/src/fecha.rs:8) ~ `segundos_unix` (xtask/src/main.rs:408): 97 %
- `orden_de_shell` (crates/tc2/src/proceso.rs:30) ~ `orden_de_shell` (crates/tc2/src/verificacion/ejecutar.rs:320): 96 %
- `fecha_de_dias` (crates/distribucion/src/fecha.rs:30) ~ `fecha_de_dias` (crates/tc2/src/fecha.rs:24): 96 %
- `si_existe` (crates/tc2/src/lectura.rs:60) ~ `leer_fichero` (crates/tc2/src/inventario.rs:282): 94 %
- ... y 1 mas

