# Peticion de revision — TASK-152 (ronda 1)

- Tarea: TASK-152 — Regla 4D: Saneado de texto y escape de ordenes
- Rama revisada: fix/task-152-regla-4d-saneado-de-texto-y-escape-de-or
- Rama base: develop
- Commit revisado (HEAD): e14f2d50355d898fc97fedec3dff8e38228362d1
- Fecha: 2026-11-26
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-152 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-152/tarea.md
- tareas/03-en-revision/TASK-152/planificacion/
- crates/tc2/src/desinstalar/mod.rs
- crates/tc2/src/init/inventario.rs
- crates/tc2/src/instalacion.rs
- crates/tc2/src/lectura.rs
- crates/tc2/src/plataforma/errores.rs
- crates/tc2/src/tablero.rs

## Commits a revisar (git log develop..HEAD)

````
e14f2d5 chore(TASK-152): autorrevision rust-wasm-reviewer
28ea173 chore(TASK-152): resultado y autorrevision
6a27d96 fix(TASK-152): 4D-05 un solo escape de comillas para el shell de la persona
39946c5 fix(TASK-152): 4D-04 una sola lista de caracteres de formato
5a4846b chore(TASK-152): tarea en curso
````

## Diff de tu dominio (6 fichero(s) de 6; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/desinstalar/mod.rs b/crates/tc2/src/desinstalar/mod.rs
index a8e8165..b71471f 100644
--- a/crates/tc2/src/desinstalar/mod.rs
+++ b/crates/tc2/src/desinstalar/mod.rs
@@ -372,10 +372,10 @@ pub(crate) fn orden_borrar(sistema: Sistema, ruta: &Path) -> String {
     let r = ruta.display().to_string();
     match sistema {
         Sistema::Windows => format!(
-            "Remove-Item -LiteralPath '{}' -Recurse -Force",
-            r.replace('\'', "''")
+            "Remove-Item -LiteralPath {} -Recurse -Force",
+            sistema.comillas(&r)
         ),
-        Sistema::Mac | Sistema::Linux => format!("rm -rf '{}'", r.replace('\'', "'\\''")),
+        Sistema::Mac | Sistema::Linux => format!("rm -rf {}", sistema.comillas(&r)),
     }
 }
 
diff --git a/crates/tc2/src/init/inventario.rs b/crates/tc2/src/init/inventario.rs
index 26b5064..f219908 100644
--- a/crates/tc2/src/init/inventario.rs
+++ b/crates/tc2/src/init/inventario.rs
@@ -16,6 +16,7 @@ use crate::git::{
 use crate::huella::{LINEAS_EXCLUDE, LINEAS_GITIGNORE, RUTA_WORKFLOW};
 use crate::i18n::Mensaje;
 use crate::i18n::catalogo::init as txt;
+use crate::instalacion::Sistema;
 use crate::lectura::opcional;
 use crate::plataforma::personas::{self, Personas};
 use crate::plataforma::puertas::{modelo, ruleset_github};
@@ -45,18 +46,6 @@ pub(super) fn misma_linea(a: &str, b: &str) -> bool {
     norm(a) == norm(b)
 }
 
-/// Argumento entrecomillado para el shell de la persona: una ruta con
-/// espacios, `;` o `'` no parte la orden ni ejecuta nada. Comillas simples
-/// en los dos, que no expanden nada; dentro, la `'` se escribe `''` en
-/// PowerShell (`windows`) y `'\''` en `sh`, cuya forma PowerShell trocearia.
-pub(super) fn comillas(s: &str, windows: bool) -> String {
-    if windows {
-        format!("'{}'", s.replace('\'', "''"))
-    } else {
-        format!("'{}'", s.replace('\'', "'\\''"))
-    }
-}
-
 fn sinred(detalle: &str) -> Informe {
     Informe::nuevo(NOMBRE, Resultado::Sinred)
         .con("pendiente", "no")
@@ -203,7 +192,7 @@ pub(super) fn plan(c: &Contexto<'_>, aplicar: bool) -> Result<(Vec<Accion>, Cone
         .motivo("montada-en-otra-ruta")
         .orden(format!(
             "git worktree move {} {}",
-            comillas(&t(&r), cfg!(windows)),
+            Sistema::actual().comillas(&t(&r)),
             CARPETA
         )),
         Previsto::SinRed(_) | Previsto::Denegada(..) => {
@@ -874,29 +863,6 @@ fn puertas(plataforma: &Conexion, v: &mut Vec<Accion>) {
 mod tests {
     use super::*;
 
-    /// Revision 2, MEN-5: en `sh`, la `'` se cierra, se escapa y se reabre;
-    /// el `;` queda dentro de las comillas.
-    #[test]
-    fn comillas_para_sh() {
-        assert_eq!(comillas("/r/a b", false), "'/r/a b'");
-        assert_eq!(
-            comillas("/r/a'; echo X; 'b", false),
-            "'/r/a'\\''; echo X; '\\''b'"
-        );
-    }
-
-    /// Revision 2, MEN-5: en PowerShell la `'` se dobla (`''`) dentro de
-    /// comillas simples, que no expanden `$` ni `` ` ``; el `;` queda
-    /// dentro.
-    #[test]
-    fn comillas_para_powershell() {
-        assert_eq!(comillas("C:/r/a b", true), "'C:/r/a b'");
-        assert_eq!(
-            comillas("C:/r/a'; calc; 'b $x `y", true),
-            "'C:/r/a''; calc; ''b $x `y'"
-        );
-    }
-
     #[test]
     fn misma_regla_con_o_sin_barra_final() {
         assert!(misma_linea("/tareas", "/tareas/"));
diff --git a/crates/tc2/src/instalacion.rs b/crates/tc2/src/instalacion.rs
index 13ba441..9f63be4 100644
--- a/crates/tc2/src/instalacion.rs
+++ b/crates/tc2/src/instalacion.rs
@@ -130,6 +130,18 @@ impl Sistema {
             Self::Mac | Self::Linux => "tc2",
         }
     }
+
+    /// Argumento entrecomillado para el shell de la persona: una ruta con
+    /// espacios, `;` o `'` no parte la orden ni ejecuta nada. Comillas
+    /// simples en los dos, que no expanden nada; dentro, la `'` se escribe
+    /// `''` en PowerShell (Windows) y `'\''` en `sh`, cuya forma PowerShell
+    /// trocearia.
+    pub fn comillas(self, s: &str) -> String {
+        match self {
+            Self::Windows => format!("'{}'", s.replace('\'', "''")),
+            Self::Mac | Self::Linux => format!("'{}'", s.replace('\'', "'\\''")),
+        }
+    }
 }
 
 /// Lo que se lee del entorno del proceso, inyectable en los tests.
@@ -275,6 +287,26 @@ impl Entorno {
 mod tests {
     use super::*;
 
+    /// Revision 2 de init, MEN-5, y TASK-152 (4D-05): en `sh`, la `'` se
+    /// cierra, se escapa y se reabre; en PowerShell se dobla (`''`) dentro
+    /// de comillas simples, que no expanden `$` ni `` ` ``. El `;` queda
+    /// dentro en los dos.
+    #[test]
+    fn comillas_para_sh_y_powershell() {
+        assert_eq!(Sistema::Linux.comillas("/r/a b"), "'/r/a b'");
+        assert_eq!(
+            Sistema::Linux.comillas("/r/a'; echo X; 'b"),
+            "'/r/a'\\''; echo X; '\\''b'"
+        );
+        assert_eq!(Sistema::Mac.comillas("/a'b"), "'/a'\\''b'");
+        assert_eq!(Sistema::Windows.comillas("C:/r/a b"), "'C:/r/a b'");
+        assert_eq!(
+            Sistema::Windows.comillas("C:/r/a'; calc; 'b $x `y"),
+            "'C:/r/a''; calc; ''b $x `y'"
+        );
+        assert_eq!(Sistema::Windows.comillas("C:/a'b"), "'C:/a''b'");
+    }
+
     /// TASK-027, criterio 6: la cache del plugin se reconoce en los tres
     /// sistemas, y no se confunde con una instalacion normal.
     #[test]
diff --git a/crates/tc2/src/lectura.rs b/crates/tc2/src/lectura.rs
index 20079cd..6078b8d 100644
--- a/crates/tc2/src/lectura.rs
+++ b/crates/tc2/src/lectura.rs
@@ -4,7 +4,7 @@
 //!
 //! El fichero lo pasa quien lanza la orden: es un dato no confiable (F1-8),
 //! asi que la ruta y el error del sistema salen ya saneados
-//! ([`sanear`]: controles a espacio, 200 caracteres como mucho).
+//! ([`sanear`]: controles a espacio, sin los de formato, 200 caracteres como mucho).
 //!
 //! Tambien la lectura de un fichero propio del proyecto o de la maquina
 //! (la de `init`, `desinstalar` y la configuracion, A7-01 y A7-09):
diff --git a/crates/tc2/src/plataforma/errores.rs b/crates/tc2/src/plataforma/errores.rs
index 50e6cc2..280290e 100644
--- a/crates/tc2/src/plataforma/errores.rs
+++ b/crates/tc2/src/plataforma/errores.rs
@@ -4,8 +4,8 @@
 //! [`Proveedor`] pone el nombre de la plataforma en el diagnostico.
 //!
 //! El diagnostico dice que hacer. El mensaje de la API es dato no confiable
-//! (F1-8, Z2): se recorta y se quitan los caracteres de control antes de
-//! citarlo. Nunca lleva el token ni cabeceras.
+//! (F1-8, Z2): se recorta y se quitan los caracteres de control y de
+//! formato antes de citarlo. Nunca lleva el token ni cabeceras.
 
 use super::Proveedor;
 use super::credenciales::Rol;
@@ -17,7 +17,7 @@ use crate::i18n::{Mensaje, Texto};
 /// Aviso de GitHub cuando el plan no da rulesets ni proteccion de rama.
 pub const AVISO_PLAN: &str = "Upgrade to GitHub Pro";
 
-/// Mensaje de la API, saneado: sin controles y como mucho 200 caracteres.
+/// Mensaje de la API, saneado: sin controles ni caracteres de formato y como mucho 200 caracteres.
 /// GitHub lo da en `message`; GitLab, en `message` (texto, objeto o lista)
 /// o en `error`.
 pub fn mensaje_api(r: &Respuesta) -> String {
@@ -33,10 +33,12 @@ pub fn mensaje_api(r: &Respuesta) -> String {
     sanear(&m)
 }
 
-/// Texto externo listo para un diagnostico.
+/// Texto externo listo para un diagnostico: sin controles ni caracteres de
+/// formato ([`crate::dato::es_de_formato`]).
 pub fn sanear(t: &str) -> String {
     t.chars()
         .map(|c| if c.is_control() { ' ' } else { c })
+        .filter(|c| !crate::dato::es_de_formato(*c))
         .take(200)
         .collect::<String>()
         .trim()
@@ -253,3 +255,14 @@ fn forma_inesperada(op: &str, p: Proveedor, que: impl FnOnce(Mensaje) -> Mensaje
             Mensaje::nuevo(&t::FORMA_INESPERADA).con("plataforma", p.titulo())
         ))
 }
+
+#[cfg(test)]
+mod tests {
+    use super::*;
+
+    #[test]
+    fn sanear_quita_los_de_formato() {
+        // TASK-152 (4D-04): el bidi no entra en los diagnosticos.
+        assert_eq!(sanear("a\u{202E}b"), "ab");
+    }
+}
diff --git a/crates/tc2/src/tablero.rs b/crates/tc2/src/tablero.rs
index 1de681c..f871030 100644
--- a/crates/tc2/src/tablero.rs
+++ b/crates/tc2/src/tablero.rs
@@ -274,16 +274,13 @@ fn avisos_ya_no_tuyas(v: &[(String, Quien)]) -> Vec<Mensaje> {
 
 /// Texto ajeno listo para imprimir (F1-17, decision 8): sin caracteres de
 /// control ni de formato (bidi, anchura cero), espacios juntados y como
-/// mucho `max` caracteres (con `…` si se corta). De formato: U+00AD (guion
-/// blando), U+061C (marca de letra arabe, bidi), U+180E (separador de
-/// vocales mongol), U+200B..U+200F, U+202A..U+202E, U+2060..U+2064
-/// (union de palabra y operadores invisibles), U+2066..U+2069 y U+FEFF.
+/// mucho `max` caracteres (con `…` si se corta). Los de formato son los de
+/// [`crate::dato::es_de_formato`].
 pub fn sanear(t: &str, max: usize) -> String {
-    let formato = |c: char| matches!(c, '\u{00AD}' | '\u{061C}' | '\u{180E}' | '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2060}'..='\u{2064}' | '\u{2066}'..='\u{2069}' | '\u{FEFF}');
     let limpio: String = t
         .chars()
         .map(|c| if c.is_control() { ' ' } else { c })
-        .filter(|c| !formato(*c))
+        .filter(|c| !crate::dato::es_de_formato(*c))
         .collect();
     let limpio = limpio.split_whitespace().collect::<Vec<_>>().join(" ");
     if limpio.chars().count() <= max {
@@ -987,6 +984,12 @@ mod tests {
         assert_eq!(sanear("  dos   espacios ", 60), "dos espacios");
     }
 
+    #[test]
+    fn sanear_quita_los_de_formato_de_dato() {
+        // TASK-152 (4D-04): etiqueta invisible, anclaje interlineal y bidi.
+        assert_eq!(sanear("a\u{E0041}b\u{FFF9}c\u{2066}d", 60), "abcd");
+    }
+
     /// Plataforma falsa: solo `prs-abiertos`, con la respuesta dada.
     struct Falsa(Paso<Vec<PrAbierto>>);
````

## Excluido del diff (4 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-152/tarea.md                                                           | 38 --------------------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-152/planificacion/brainstorm/peticion-unificador-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-152/planificacion/plan-final.md                       |  0
 tareas/02-en-curso/TASK-152/tarea.md                                                            | 70 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 4 files changed, 70 insertions(+), 38 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `comillas` (crates/tc2/src/instalacion.rs:139) ~ `comillas` (crates/tc2/src/init/inventario.rs:52)
- `comillas_para_sh_y_powershell` (crates/tc2/src/instalacion.rs:295) ~ `comillas_para_powershell` (crates/tc2/src/init/inventario.rs:892)

