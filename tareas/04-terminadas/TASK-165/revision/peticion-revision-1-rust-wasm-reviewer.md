# Peticion de revision — TASK-165 (ronda 1)

- Tarea: TASK-165 — Regla 4D: init, desinstalar y doctor
- Rama revisada: fix/task-165-regla-4d-init-desinstalar-y-doctor
- Rama base: develop
- Commit revisado (HEAD): 6fecc2afbe8344e974023e5cdb3ce9406cf576b3
- Fecha: 2026-11-28
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-165 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-165/tarea.md
- tareas/03-en-revision/TASK-165/planificacion/
- crates/tc2/src/desinstalar/maquina.rs
- crates/tc2/src/desinstalar/mod.rs
- crates/tc2/src/desinstalar/proyecto.rs
- crates/tc2/src/doctor/mod.rs
- crates/tc2/src/doctor/plataforma.rs
- crates/tc2/src/doctor/recursos.rs
- crates/tc2/src/init/aplicar.rs
- crates/tc2/src/init/inventario.rs
- crates/tc2/src/init/mod.rs
- crates/tc2/src/plan_dato.rs
- crates/tc2/src/recursos.rs
- crates/tc2/tests/init.rs

## Commits a revisar (git log develop..HEAD)

````
6fecc2a chore(TASK-165): resultado y autorrevision
324e02f fix(TASK-165): 4D-80 un solo Estado y un solo bucle de roles en recursos
eb842b2 fix(TASK-165): 4D-79 doctor busca una sola vez la lectura de la rama de checks
7b445d9 fix(TASK-165): 4D-78 un solo envoltorio del fallo de publicar y su test
afac8f1 fix(TASK-165): 4D-77 avisos de hooks en un ayudante de desinstalar
f472093 fix(TASK-165): 4D-75 Accion, Paso y Hecho compartidos entre init y desinstalar
6b2dcaf fix(TASK-165): 4D-76 init usa un solo comun para linea y json
4ca9d6a chore(TASK-165): tarea en curso
````

## Diff de tu dominio (12 fichero(s) de 12; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/desinstalar/maquina.rs b/crates/tc2/src/desinstalar/maquina.rs
index b3d6512..db7ff2f 100644
--- a/crates/tc2/src/desinstalar/maquina.rs
+++ b/crates/tc2/src/desinstalar/maquina.rs
@@ -8,8 +8,8 @@ use std::path::{Path, PathBuf};
 
 use distribucion::{MARCA_INICIO_PERFIL, STATUS_LINE};
 
-use super::texto::{hooks_con_tc2, quitar_bloque, quitar_del_path, quitar_miembro};
-use super::{Accion, Contexto, Decision, Efecto, NOMBRE, orden_borrar, t};
+use super::texto::{quitar_bloque, quitar_del_path, quitar_miembro};
+use super::{Accion, Contexto, Decision, Efecto, NOMBRE, avisos_de_hooks, orden_borrar, t};
 use crate::contrato::Informe;
 use crate::git::misma_ruta;
 use crate::i18n::catalogo::comun::NO_SE_LEE;
@@ -114,12 +114,16 @@ pub(super) fn plan(c: &Contexto<'_>, v: &mut Vec<Accion>) -> Result<(), Informe>
             .collect();
         temporales.sort();
         for p in temporales {
-            grupo.push(Accion::borra(t(&p), "temporal", Efecto::Fichero(p.clone())));
+            grupo.push(Accion::con_efecto(
+                t(&p),
+                "temporal",
+                Efecto::Fichero(p.clone()),
+            ));
             del_grupo.insert(p);
         }
         let old = ruta_old(&bin);
         if old.is_file() {
-            grupo.push(Accion::borra(
+            grupo.push(Accion::con_efecto(
                 t(&old),
                 "binario-old",
                 Efecto::Fichero(old.clone()),
@@ -132,7 +136,7 @@ pub(super) fn plan(c: &Contexto<'_>, v: &mut Vec<Accion>) -> Result<(), Informe>
                 // un proceso auxiliar al salir (D4).
                 autoborrado = Some(v.len() + grupo.len());
                 grupo.push(
-                    Accion::borra(
+                    Accion::con_efecto(
                         t(&bin),
                         "binario",
                         Efecto::Autoborrado {
@@ -143,7 +147,7 @@ pub(super) fn plan(c: &Contexto<'_>, v: &mut Vec<Accion>) -> Result<(), Informe>
                     .motivo("al-salir"),
                 );
             } else {
-                grupo.push(Accion::borra(
+                grupo.push(Accion::con_efecto(
                     t(&bin),
                     "binario",
                     Efecto::Fichero(bin.clone()),
@@ -170,7 +174,7 @@ pub(super) fn plan(c: &Contexto<'_>, v: &mut Vec<Accion>) -> Result<(), Informe>
                         .motivo("al-salir"),
                 );
             } else {
-                grupo.push(Accion::borra(
+                grupo.push(Accion::con_efecto(
                     t(&dir),
                     "carpeta",
                     Efecto::CarpetaSiVacia(dir.clone()),
@@ -182,7 +186,7 @@ pub(super) fn plan(c: &Contexto<'_>, v: &mut Vec<Accion>) -> Result<(), Informe>
         if let Some(valor) = path.clone()
             && let Some(nuevo) = quitar_del_path(&valor, &t(&dir), |x| expandir(c, x))
         {
-            grupo.push(Accion::borra(
+            grupo.push(Accion::con_efecto(
                 format!("HKCU\\Environment\\Path:{}", t(&dir)),
                 "path-usuario",
                 Efecto::PathUsuario {
@@ -262,7 +266,7 @@ pub(super) fn plan(c: &Contexto<'_>, v: &mut Vec<Accion>) -> Result<(), Informe>
             };
             match quitar_bloque(&texto) {
                 Ok(None) => {}
-                Ok(Some(nuevo)) => v.push(Accion::borra(
+                Ok(Some(nuevo)) => v.push(Accion::con_efecto(
                     t(&p),
                     "perfil",
                     Efecto::Reescribir {
@@ -297,7 +301,7 @@ pub(super) fn plan(c: &Contexto<'_>, v: &mut Vec<Accion>) -> Result<(), Informe>
                                 .orden(orden_borrar(e.sistema, &ver)),
                         );
                     } else {
-                        v.push(Accion::borra(
+                        v.push(Accion::con_efecto(
                             t(&ver),
                             "cache-cli",
                             Efecto::Carpeta(ver.clone()),
@@ -305,7 +309,7 @@ pub(super) fn plan(c: &Contexto<'_>, v: &mut Vec<Accion>) -> Result<(), Informe>
                     }
                 }
             } else {
-                v.push(Accion::borra(
+                v.push(Accion::con_efecto(
                     t(&cli),
                     "cache-cli",
                     Efecto::Carpeta(cli.clone()),
@@ -317,7 +321,7 @@ pub(super) fn plan(c: &Contexto<'_>, v: &mut Vec<Accion>) -> Result<(), Informe>
         // vuelve a `nunca` (falla cerrado).
         let confianza = raiz.join("confianza");
         if confianza.is_dir() {
-            v.push(Accion::borra(
+            v.push(Accion::con_efecto(
                 t(&confianza),
                 "confianza",
                 Efecto::Carpeta(confianza.clone()),
@@ -336,7 +340,7 @@ pub(super) fn plan(c: &Contexto<'_>, v: &mut Vec<Accion>) -> Result<(), Informe>
                             .motivo("al-salir"),
                     );
                 }
-                _ => v.push(Accion::borra(
+                _ => v.push(Accion::con_efecto(
                     t(&raiz),
                     "carpeta",
                     Efecto::CarpetaSiVacia(raiz.clone()),
@@ -456,7 +460,7 @@ fn claude(
                     let ruta = format!("{}#statusLine", t(&settings));
                     if cmd.trim() == STATUS_LINE {
                         match quitar_miembro(&texto, "statusLine") {
-                            Some(nuevo) => v.push(Accion::borra(
+                            Some(nuevo) => v.push(Accion::con_efecto(
                                 ruta,
                                 "status-line",
                                 Efecto::Reescribir {
@@ -489,17 +493,7 @@ fn claude(
                         ));
                     }
                 }
-                for _ in hooks_con_tc2(&valor) {
-                    v.push(
-                        Accion::nueva(
-                            format!("{}#hooks", t(&settings)),
-                            "hook",
-                            "ajeno",
-                            Decision::Conserva,
-                        )
-                        .motivo("nombra-tc2"),
-                    );
-                }
+                v.extend(avisos_de_hooks(&settings, &valor));
             }
             _ => v.push(
                 Accion::nueva(t(&settings), "settings", "claude-code", Decision::Conserva)
diff --git a/crates/tc2/src/desinstalar/mod.rs b/crates/tc2/src/desinstalar/mod.rs
index 263b209..5b51cd0 100644
--- a/crates/tc2/src/desinstalar/mod.rs
+++ b/crates/tc2/src/desinstalar/mod.rs
@@ -25,13 +25,13 @@ pub mod texto;
 use std::path::{Path, PathBuf};
 
 use crate::Salida;
-use crate::contrato::{Informe, LineaAccion, Resultado};
+use crate::contrato::{Informe, Resultado};
 use crate::git::Git;
 use crate::i18n::catalogo::comun::CAMBIO_DESDE_EL_PLAN;
 use crate::i18n::catalogo::desinstalar as txt;
 use crate::i18n::{Idioma, Mensaje};
 use crate::instalacion::{Entorno, Sistema};
-use crate::plan_dato::{self, Paso, externo, t};
+use crate::plan_dato::{self, externo, t};
 pub use puertos::{Maquina, MaquinaEnMemoria, MaquinaReal};
 
 /// Nombre de la orden.
@@ -122,10 +122,20 @@ impl Decision {
     }
 }
 
+impl plan_dato::Decision for Decision {
+    const APLICA: Self = Self::Borra;
+    const PENDIENTE: Self = Self::Pendiente;
+
+    fn texto(self) -> &'static str {
+        Self::texto(self)
+    }
+}
+
 /// Lo que hace una accion `borra` al aplicarse.
-#[derive(Debug, Clone, PartialEq, Eq)]
+#[derive(Debug, Clone, PartialEq, Eq, Default)]
 pub enum Efecto {
     /// Nada (lineas informativas).
+    #[default]
     Ninguno,
     /// Borrar un fichero.
     Fichero(PathBuf),
@@ -186,99 +196,36 @@ pub enum Efecto {
     },
 }
 
-/// Una linea del plan.
-#[derive(Debug, Clone, PartialEq, Eq)]
-pub struct Accion {
-    /// Ruta (o ref, o entrada del PATH).
-    pub ruta: String,
-    /// Que es: `binario`, `perfil`, `status-line`, `worktree-estado`...
-    pub clase: &'static str,
-    /// De quien es: `taskcodetwo`, `claude-code`, `taskcode-016`, `gestor`,
-    /// `ajeno`.
-    pub dueno: &'static str,
-    /// Que se hace.
-    pub decision: Decision,
-    /// Por que (si no es evidente).
-    pub motivo: Option<String>,
-    /// La orden que lo quita, cuando la decision es de la persona.
-    pub orden: Option<String>,
+/// Lo propio de una accion de `desinstalar`.
+#[derive(Debug, Clone, PartialEq, Eq, Default)]
+pub struct Extra {
     /// Commit que se pierde si se aplica (la rama de estado adelantada).
-    pub sha: Option<String>,
+    pub(crate) sha: Option<String>,
     /// Si impide aplicar el plan (`rechazada` sin tocar nada).
-    pub bloquea: bool,
-    /// Lo que se hace al aplicar.
-    pub efecto: Efecto,
+    pub(crate) bloquea: bool,
 }
 
-impl Accion {
-    /// Linea informativa sin efecto.
-    pub(crate) fn nueva(
-        ruta: impl Into<String>,
-        clase: &'static str,
-        dueno: &'static str,
-        decision: Decision,
-    ) -> Self {
-        Self {
-            ruta: ruta.into(),
-            clase,
-            dueno,
-            decision,
-            motivo: None,
-            orden: None,
-            sha: None,
-            bloquea: false,
-            efecto: Efecto::Ninguno,
-        }
-    }
-
-    /// Accion `borra` de la 2.0 con su efecto.
-    pub(crate) fn borra(ruta: impl Into<String>, clase: &'static str, efecto: Efecto) -> Self {
-        let mut a = Self::nueva(ruta, clase, "taskcodetwo", Decision::Borra);
-        a.efecto = efecto;
-        a
-    }
-
-    #[must_use]
-    pub(crate) fn motivo(mut self, m: impl Into<String>) -> Self {
-        self.motivo = Some(m.into());
-        self
-    }
-
-    #[must_use]
-    pub(crate) fn orden(mut self, o: impl Into<String>) -> Self {
-        self.orden = Some(o.into());
-        self
-    }
+/// Una linea del plan.
+pub type Accion = plan_dato::Accion<Decision, Efecto, Extra>;
 
+impl Accion {
     /// Linea `accion ruta=... clase=... dueno=... decision=...` (formato
     /// comun de [`LineaAccion`]).
     pub fn linea(&self) -> String {
-        self.comun(|l| l.texto())
+        self.comun(&[("sha", self.extra.sha.as_deref())], |l| l.texto())
     }
 
     /// La misma linea en JSON.
     pub fn json(&self) -> String {
-        self.comun(|l| l.json())
-    }
-
-    fn comun(&self, f: impl Fn(&LineaAccion<'_>) -> String) -> String {
-        f(&LineaAccion {
-            ruta: &self.ruta,
-            clase: self.clase,
-            dueno: self.dueno,
-            decision: self.decision.texto(),
-            extra: &[
-                ("motivo", self.motivo.as_deref()),
-                ("orden", self.orden.as_deref()),
-                ("sha", self.sha.as_deref()),
-            ],
-        })
+        self.comun(&[("sha", self.extra.sha.as_deref())], |l| l.json())
     }
 
     /// Aviso para la persona por stderr (aunque la orden salga bien): la
     /// orden que tiene que ejecutar, o el hook que nombra `tc2`.
     fn aviso(&self) -> Option<Mensaje> {
-        if let (Some("adelantada-del-remoto"), Some(sha)) = (self.motivo.as_deref(), &self.sha) {
+        if let (Some("adelantada-del-remoto"), Some(sha)) =
+            (self.motivo.as_deref(), &self.extra.sha)
+        {
             return Some(
                 Mensaje::nuevo(&txt::AVISO_ADELANTADA)
                     .con("rama", crate::huella::RAMA_ESTADO)
@@ -300,19 +247,6 @@ impl Accion {
     }
 }
 
-impl Paso for Accion {
-    fn aplicable(&self) -> bool {
-        self.decision == Decision::Borra
-    }
-    fn aplazar(&mut self, motivo: &str) {
-        self.decision = Decision::Pendiente;
-        self.motivo = Some(motivo.to_owned());
-    }
-    fn ruta(&self) -> &str {
-        &self.ruta
-    }
-}
-
 /// Lo que se necesita para desinstalar, inyectable en los tests.
 pub struct Contexto<'a> {
     /// HOME, `LOCALAPPDATA`, el ejecutable...
@@ -327,22 +261,9 @@ pub struct Contexto<'a> {
 
 /// Resultado: las acciones (ya aplicadas, salvo con `--simular`) y la linea
 /// final.
-#[derive(Debug, Clone)]
-pub struct Hecho {
-    /// Una por ruta.
-    pub acciones: Vec<Accion>,
-    /// La linea de contrato final.
-    pub informe: Informe,
-}
+pub type Hecho = plan_dato::Hecho<Accion>;
 
 impl Hecho {
-    fn solo(informe: Informe) -> Self {
-        Self {
-            acciones: Vec::new(),
-            informe,
-        }
-    }
-
     /// La salida del proceso: las lineas de accion y la final; en stderr, el
     /// diagnostico si fallo y los avisos para la persona.
     pub fn salida_en(&self, json: bool, idioma: Idioma) -> Salida {
@@ -379,6 +300,23 @@ pub(crate) fn orden_borrar(sistema: Sistema, ruta: &Path) -> String {
     }
 }
 
+/// Una linea `hook ajeno conserva motivo=nombra-tc2` por cada hook de
+/// `settings` que nombra `tc2`: se avisa, nunca se edita (C4).
+pub(crate) fn avisos_de_hooks(settings: &Path, valor: &serde_json::Value) -> Vec<Accion> {
+    texto::hooks_con_tc2(valor)
+        .iter()
+        .map(|_| {
+            Accion::nueva(
+                format!("{}#hooks", t(settings)),
+                "hook",
+                "ajeno",
+                Decision::Conserva,
+            )
+            .motivo("nombra-tc2")
+        })
+        .collect()
+}
+
 /// El plan completo: primero el proyecto y luego la maquina (el orden
 /// recomendado).
 pub fn plan(op: &Opciones, c: &Contexto<'_>) -> Result<Vec<Accion>, Informe> {
@@ -414,7 +352,7 @@ pub fn desinstalar(op: &Opciones, c: &Contexto<'_>) -> Hecho {
             .con("persona", n(Decision::Persona).to_string())
             .con("pendiente", n(Decision::Pendiente).to_string())
     };
-    if let Some(b) = acciones.iter().find(|a| a.bloquea).cloned() {
+    if let Some(b) = acciones.iter().find(|a| a.extra.bloquea).cloned() {
         // No se toca nada: lo que se habria borrado queda pendiente, y el
         // resumen no cuenta borrados que no hay.
         plan_dato::rechazar(&mut acciones);
@@ -566,6 +504,25 @@ pub fn orden(args: &[String], json: bool, idioma: Idioma) -> Salida {
 mod tests {
     use super::*;
 
+    /// Un aviso por cada hook que nombra `tc2`, ninguno por los ajenos.
+    #[test]
+    fn avisos_de_hooks_uno_por_hook_que_nombra_tc2() {
+        let valor = serde_json::json!({"hooks": {"Stop": [
+            {"hooks": [{"command": "tc2 estado"}, {"command": "otra-cosa"}]},
+            {"hooks": [{"command": "/x/tc2.exe guardar"}]},
+        ]}});
+        let v = avisos_de_hooks(Path::new("/p/settings.json"), &valor);
+        let lineas: Vec<String> = v.iter().map(Accion::linea).collect();
+        let esperada = format!(
+            "accion ruta={} clase=hook dueno=ajeno decision=conserva motivo=nombra-tc2",
+            crate::contrato::escapar_valor(
+                &format!("{}#hooks", t(Path::new("/p/settings.json"))),
+                false
+            )
+        );
+        assert_eq!(lineas, [esperada.clone(), esperada]);
+    }
+
     #[test]
     fn opciones() {
         let v = |a: &[&str]| a.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
diff --git a/crates/tc2/src/desinstalar/proyecto.rs b/crates/tc2/src/desinstalar/proyecto.rs
index 330a3dd..3624c5d 100644
--- a/crates/tc2/src/desinstalar/proyecto.rs
+++ b/crates/tc2/src/desinstalar/proyecto.rs
@@ -6,8 +6,7 @@
 use std::path::{Path, PathBuf};
 use std::time::Duration;
 
-use super::texto::hooks_con_tc2;
-use super::{Accion, Contexto, Decision, Efecto, NOMBRE, Opciones, t};
+use super::{Accion, Contexto, Decision, Efecto, NOMBRE, Opciones, avisos_de_hooks, t};
 use crate::contrato::{Informe, Resultado};
 use crate::estado::Cerrojo;
 use crate::git::estado::dir_comun;
@@ -101,12 +100,12 @@ pub(super) fn plan(op: &Opciones, c: &Contexto<'_>, v: &mut Vec<Accion>) -> Resu
             Some(m) => {
                 let mut a =
                     Accion::nueva(t(&w.ruta), clase, "taskcodetwo", Decision::Conserva).motivo(m);
-                a.bloquea = true;
+                a.extra.bloquea = true;
                 v.push(a);
             }
             None => {
                 quitados.push(w.ruta.clone());
-                v.push(Accion::borra(
+                v.push(Accion::con_efecto(
                     t(&w.ruta),
                     clase,
                     Efecto::QuitarWorktree {
@@ -118,7 +117,7 @@ pub(super) fn plan(op: &Opciones, c: &Contexto<'_>, v: &mut Vec<Accion>) -> Resu
         }
     }
     if podar {
-        v.push(Accion::borra(
+        v.push(Accion::con_efecto(
             t(&comun.join("worktrees")),
             "registro-worktree",
             Efecto::PodarWorktrees {
@@ -140,7 +139,7 @@ pub(super) fn plan(op: &Opciones, c: &Contexto<'_>, v: &mut Vec<Accion>) -> Resu
             .unwrap_or(false);
         if todo_se_va {
             quitados.push(d.clone());
-            v.push(Accion::borra(
+            v.push(Accion::con_efecto(
                 t(&d),
                 "carpeta",
                 Efecto::CarpetaSiVacia(d.clone()),
@@ -163,7 +162,7 @@ pub(super) fn plan(op: &Opciones, c: &Contexto<'_>, v: &mut Vec<Accion>) -> Resu
             .filter(|l| !propias.iter().any(|p| l.trim() == *p))
             .collect();
         if nuevo != texto {
-            v.push(Accion::borra(
+            v.push(Accion::con_efecto(
                 t(&exclude),
                 "exclude",
                 Efecto::Reescribir {
@@ -178,7 +177,7 @@ pub(super) fn plan(op: &Opciones, c: &Contexto<'_>, v: &mut Vec<Accion>) -> Resu
     // sincronizacion (F3-5b), indices. Se borra entera.
     let propia = huella::en_comun(&comun);
     if propia.is_dir() {
-        v.push(Accion::borra(
+        v.push(Accion::con_efecto(
             t(&propia),
             "carpeta-comun",
             Efecto::Carpeta(propia.clone()),
@@ -198,7 +197,7 @@ pub(super) fn plan(op: &Opciones, c: &Contexto<'_>, v: &mut Vec<Accion>) -> Resu
             continue;
         };
         if op.borrar_tareas.is_some() {
-            v.push(Accion::borra(
+            v.push(Accion::con_efecto(
                 r,
                 "ref-propia",
                 Efecto::BorrarRef {
@@ -226,7 +225,7 @@ pub(super) fn plan(op: &Opciones, c: &Contexto<'_>, v: &mut Vec<Accion>) -> Resu
                 Some(r) => es_ancestro(g, &principal, NOMBRE, &sha, r)?,
                 None => false,
             };
-            let mut a = Accion::borra(
+            let mut a = Accion::con_efecto(
                 local,
                 "rama-estado",
                 Efecto::BorrarRamaEstado {
@@ -236,7 +235,7 @@ pub(super) fn plan(op: &Opciones, c: &Contexto<'_>, v: &mut Vec<Accion>) -> Resu
             );
             if !publicada {
                 a = a.motivo("adelantada-del-remoto");
-                a.sha = Some(sha);
+                a.extra.sha = Some(sha);
             }
             v.push(a);
         } else {
@@ -273,7 +272,9 @@ pub(super) fn plan(op: &Opciones, c: &Contexto<'_>, v: &mut Vec<Accion>) -> Resu
         de_la_016 = !de_la_2;
         v.push(match (de_la_2, op.config) {
             (false, _) => Accion::nueva(t(&config), "config", "taskcode-016", Decision::Conserva),
-            (true, true) => Accion::borra(t(&config), "config", Efecto::Fichero(config.clone())),
+            (true, true) => {
+                Accion::con_efecto(t(&config), "config", Efecto::Fichero(config.clone()))
+            }
             (true, false) => Accion::nueva(t(&config), "config", "taskcodetwo", Decision::Conserva)
                 .motivo("sin-config"),
         });
@@ -283,7 +284,7 @@ pub(super) fn plan(op: &Opciones, c: &Contexto<'_>, v: &mut Vec<Accion>) -> Resu
         v.push(if de_la_016 {
             Accion::nueva(t(&personas), "config", "taskcode-016", Decision::Conserva)
         } else if op.config {
-            Accion::borra(t(&personas), "config", Efecto::Fichero(personas.clone()))
+            Accion::con_efecto(t(&personas), "config", Efecto::Fichero(personas.clone()))
         } else {
             Accion::nueva(t(&personas), "config", "taskcodetwo", Decision::Conserva)
                 .motivo("sin-config")
@@ -334,17 +335,7 @@ pub(super) fn plan(op: &Opciones, c: &Contexto<'_>, v: &mut Vec<Accion>) -> Resu
         if let Some(bytes) = opcional(NOMBRE, &p)?
             && let Ok(valor) = serde_json::from_slice::<serde_json::Value>(&bytes)
         {
-            for _ in hooks_con_tc2(&valor) {
-                v.push(
-                    Accion::nueva(
-                        format!("{}#hooks", t(&p)),
-                        "hook",
-                        "ajeno",
-                        Decision::Conserva,
-                    )
-                    .motivo("nombra-tc2"),
-                );
-            }
+            v.extend(avisos_de_hooks(&p, &valor));
         }
     }
     Ok(())
diff --git a/crates/tc2/src/doctor/mod.rs b/crates/tc2/src/doctor/mod.rs
index 77e3686..711becf 100644
--- a/crates/tc2/src/doctor/mod.rs
+++ b/crates/tc2/src/doctor/mod.rs
@@ -39,6 +39,7 @@ use crate::i18n::catalogo::doctor as txt;
 use crate::i18n::{Idioma, Mensaje};
 use crate::identidad::Conectar;
 
+pub use crate::recursos::Estado;
 pub use entorno::{hallazgo_git, version_de_git};
 
 /// Nombre de la orden.
@@ -50,31 +51,6 @@ pub const MAX_LINEAS: usize = 5;
 /// Arreglo de lo que deja `tc2 init`.
 pub const ARREGLO_INIT: &str = "tc2-init";
 
-/// Estado de una comprobacion.
-#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
-pub enum Estado {
-    /// Falla: el codigo es 3.
-    Falla,
-    /// Funciona, pero algo esta degradado o falta.
-    Aviso,
-    /// No se pudo comprobar (sin red, sin token...): nunca se da por buena.
-    NoComprobado,
-    /// Bien.
-    Ok,
-}
-
-impl Estado {
-    /// Valor en la linea.
-    pub fn texto(self) -> &'static str {
-        match self {
-            Self::Falla => "falla",
-            Self::Aviso => "aviso",
-            Self::NoComprobado => "no-comprobado",
-            Self::Ok => "ok",
-        }
-    }
-}
-
 /// Lo que se encontro en una comprobacion.
 #[derive(Debug, Clone, PartialEq, Eq)]
 pub struct Hallazgo {
diff --git a/crates/tc2/src/doctor/plataforma.rs b/crates/tc2/src/doctor/plataforma.rs
index 7e962c6..f3a6ecd 100644
--- a/crates/tc2/src/doctor/plataforma.rs
+++ b/crates/tc2/src/doctor/plataforma.rs
@@ -275,12 +275,13 @@ pub(super) fn comprobar(
     for ((nombre, rama), r) in ramas.iter().zip(&leidas) {
         hs.push(proteccion(prov, nombre, rama, r));
     }
-    if let Some(r) = ramas
+    // Lo leido de la rama de los checks (`develop`), una sola busqueda.
+    let de_checks = ramas
         .iter()
         .zip(&leidas)
         .find(|((_, rama), _)| rama == RAMA_CHECKS)
-        .map(|(_, r)| r)
-    {
+        .map(|(_, r)| r);
+    if let Some(r) = de_checks {
         hs.extend(checks(prov, r));
     }
     // Un 403 al leer las puertas: una sola falla con su permiso.
@@ -299,11 +300,7 @@ pub(super) fn comprobar(
     hs.push(permisos_ci(prov, &p.leer_permisos_ci()));
     // `capacidades` con el plan observado y las puertas de `develop`.
     let observado = p.leer_plan(c.rol).ok();
-    let develop = ramas
-        .iter()
-        .zip(&leidas)
-        .find(|((_, rama), _)| rama == RAMA_CHECKS)
-        .and_then(|(_, r)| r.as_ref().ok());
+    let develop = de_checks.and_then(|r| r.as_ref().ok());
     let (h, cuentas) = super::capacidades::de_lo_leido(prov, observado.as_ref(), develop);
     hs.extend(h);
     (hs, plataforma.to_owned(), Some(cuentas))
diff --git a/crates/tc2/src/doctor/recursos.rs b/crates/tc2/src/doctor/recursos.rs
index 5147cbc..5fae5a7 100644
--- a/crates/tc2/src/doctor/recursos.rs
+++ b/crates/tc2/src/doctor/recursos.rs
@@ -24,7 +24,7 @@ use crate::inventario::{self, Inventario};
 use crate::recursos::{
     self, Fuente, Manifiesto, Momento, NO_INSTALADO, Nivel, Recomendado, Recurso, TipoRecurso,
 };
-use crate::tarea::{CERRADOS, Documento};
+use crate::tarea::{CERRADOS, Documento, Roles};
 
 /// Area de los hallazgos.
 pub const AREA: &str = "recursos";
@@ -37,13 +37,7 @@ const CONVENIENTES: [&str; 1] = ["rtk"];
 
 /// El hallazgo de un recurso evaluado (funcion pura).
 pub fn hallazgo(x: &Recurso) -> Hallazgo {
-    let estado = match x.estado {
-        recursos::Estado::Falla => Estado::Falla,
-        recursos::Estado::Aviso => Estado::Aviso,
-        recursos::Estado::NoComprobado => Estado::NoComprobado,
-        recursos::Estado::Ok => Estado::Ok,
-    };
-    let mut h = Hallazgo::nuevo(AREA, x.id.clone(), estado);
+    let mut h = Hallazgo::nuevo(AREA, x.id.clone(), x.estado);
     if let Some(c) = x.comprobacion {
         h = h.motivo(c);
     }
@@ -156,41 +150,32 @@ fn recomendados(e: &Entorno<'_>) -> (Vec<Recomendado>, Vec<Hallazgo>) {
         if !cuenta_la_tarea(&t.estado) {
             continue;
         }
-        let fuente = Fuente::Tarea(t.id.clone());
-        let r = &t.roles;
-        for s in r
-            .diseno
-            .skills
-            .iter()
-            .chain(&r.implementacion.skills)
-            .chain(&r.revision.skills)
-        {
-            v.push(Recomendado {
-                id: s.clone(),
-                tipo: TipoRecurso::Skill,
-                fuente: fuente.clone(),
-            });
-        }
-        // Los agentes que anoto la seleccion (F4-6) y el lanzador de la
-        // revision.
-        for a in r
-            .diseno
-            .agentes
-            .iter()
-            .chain(&r.implementacion.agentes)
-            .chain(&r.revision.agentes)
-            .chain(&r.revision.agente)
-        {
-            v.push(Recomendado {
-                id: a.clone(),
-                tipo: TipoRecurso::Agente,
-                fuente: fuente.clone(),
-            });
-        }
+        v.extend(de_roles(&Fuente::Tarea(t.id.clone()), &t.roles));
     }
     (v, hs)
 }
 
+/// Lo que recomiendan los `roles` de una tarea: primero las skills de las
+/// tres fases, despues los agentes que anoto la seleccion (F4-6) y por
+/// ultimo el lanzador de la revision.
+fn de_roles<'a>(fuente: &'a Fuente, r: &'a Roles) -> impl Iterator<Item = Recomendado> + 'a {
+    let fases = [&r.diseno, &r.implementacion, &r.revision];
+    let skills = fases
+        .into_iter()
+        .flat_map(|f| &f.skills)
+        .map(|id| (id, TipoRecurso::Skill));
+    let agentes = fases
+        .into_iter()
+        .flat_map(|f| &f.agentes)
+        .chain(&r.revision.agente)
+        .map(|id| (id, TipoRecurso::Agente));
+    skills.chain(agentes).map(|(id, tipo)| Recomendado {
+        id: id.clone(),
+        tipo,
+        fuente: fuente.clone(),
+    })
+}
+
 /// Si hay un ejecutable `nombre` en alguna carpeta del PATH (en Windows,
 /// con las extensiones de `PATHEXT`).
 fn en_path(nombre: &str) -> bool {
@@ -289,7 +274,7 @@ pub fn agregado(e: &Entorno<'_>) -> Hallazgo {
 #[cfg(test)]
 mod tests {
     use super::*;
-    use crate::tarea::{DESCARTADA, TERMINADA};
+    use crate::tarea::{DESCARTADA, Rol, TERMINADA};
 
     /// C2 (parte pura): la linea de un recomendado que falta.
     #[test]
@@ -321,6 +306,38 @@ mod tests {
         );
     }
 
+    /// 4D-80: las skills de las tres fases, luego los agentes de las tres y
+    /// por ultimo el lanzador de la revision, cada uno con su tipo.
+    #[test]
+    fn de_roles_ordena_skills_agentes_y_lanzador() {
+        let rol = |skills: &[&str], agentes: &[&str]| Rol {
+            skills: skills.iter().map(|s| (*s).to_owned()).collect(),
+            agentes: agentes.iter().map(|s| (*s).to_owned()).collect(),
+            ..Rol::default()
+        };
+        let r = Roles {
+            diseno: rol(&["s1"], &["a1"]),
+            implementacion: rol(&["s2"], &[]),
+            revision: Rol {
+                agente: Some("lanzador".to_owned()),
+                ..rol(&["s3"], &["a2"])
+            },
+        };
+        let fuente = Fuente::Tarea("TASK-001".to_owned());
+        let v: Vec<(String, TipoRecurso)> = de_roles(&fuente, &r).map(|x| (x.id, x.tipo)).collect();
+        let (s, a) = (TipoRecurso::Skill, TipoRecurso::Agente);
+        let esperado = [
+            ("s1", s),
+            ("s2", s),
+            ("s3", s),
+            ("a1", a),
+            ("a2", a),
+            ("lanzador", a),
+        ]
+        .map(|(id, t)| (id.to_owned(), t));
+        assert_eq!(v, esperado);
+    }
+
     /// H5 (ronda 1): las recomendaciones de una tarea terminada o
     /// descartada no cuentan; las de cualquier otro estado, si.
     #[test]
diff --git a/crates/tc2/src/init/aplicar.rs b/crates/tc2/src/init/aplicar.rs
index 13f0166..4cc7e9c 100644
--- a/crates/tc2/src/init/aplicar.rs
+++ b/crates/tc2/src/init/aplicar.rs
@@ -165,11 +165,9 @@ fn ramas_raiz(
                 &[],
             )?;
             if !p.resultado.es_exito() {
-                return Err(Informe::nuevo(NOMBRE, p.resultado).diagnostico(
-                    Mensaje::nuevo(&txt::FALLO_AL_APLICAR)
-                        .con("ruta", format!("refs/heads/{r}"))
-                        .con("error", p.ultimo),
-                ));
+                // Un solo envoltorio: `FALLO_AL_APLICAR` lo pone `init`.
+                return Err(Informe::nuevo(NOMBRE, p.resultado)
+                    .diagnostico(externo(format!("refs/heads/{r}: {}", p.ultimo))));
             }
         }
     }
diff --git a/crates/tc2/src/init/inventario.rs b/crates/tc2/src/init/inventario.rs
index f6b77d5..e248750 100644
--- a/crates/tc2/src/init/inventario.rs
+++ b/crates/tc2/src/init/inventario.rs
@@ -72,7 +72,7 @@ pub(super) fn plan(c: &Contexto<'_>, aplicar: bool) -> Result<(Vec<Accion>, Cone
     // `plataforma.revisor_id` (TASK-118): el origen de `revision-ia`.
     let mut revisor: Option<u64> = None;
     match opcional(NOMBRE, &ruta_config)? {
-        None => v.push(Accion::crea(
+        None => v.push(Accion::con_efecto(
             t(&ruta_config),
             "config",
             Efecto::Escribir {
@@ -97,7 +97,7 @@ pub(super) fn plan(c: &Contexto<'_>, aplicar: bool) -> Result<(Vec<Accion>, Cone
             Err(e) => {
                 let mut a = Accion::nueva(t(&ruta_config), "config", "ajeno", Decision::Rechaza)
                     .motivo(e.motivo.nombre());
-                a.diagnostico = Some(
+                a.extra.diagnostico = Some(
                     Mensaje::nuevo(&txt::CONFIG_NO_VALE)
                         .con("ruta", config::RUTA)
                         .con("motivo", e.motivo.nombre()),
@@ -116,7 +116,7 @@ pub(super) fn plan(c: &Contexto<'_>, aplicar: bool) -> Result<(Vec<Accion>, Cone
     v.push(if lineas.is_empty() {
         Accion::nueva(t(&gitignore), "gitignore", "taskcodetwo", Decision::Existe)
     } else {
-        Accion::crea(
+        Accion::con_efecto(
             t(&gitignore),
             "gitignore",
             Efecto::Anadir {
@@ -156,7 +156,7 @@ pub(super) fn plan(c: &Contexto<'_>, aplicar: bool) -> Result<(Vec<Accion>, Cone
     v.push(if faltan(&texto, &LINEAS_EXCLUDE).is_empty() {
         Accion::nueva(t(&exclude), "exclude", "taskcodetwo", Decision::Existe)
     } else {
-        Accion::crea(
+        Accion::con_efecto(
             t(&exclude),
             "exclude",
             Efecto::Excluir {
@@ -174,7 +174,7 @@ pub(super) fn plan(c: &Contexto<'_>, aplicar: bool) -> Result<(Vec<Accion>, Cone
             "taskcodetwo",
             Decision::Existe,
         ),
-        Previsto::Local | Previsto::DelRemoto | Previsto::Crear => Accion::crea(
+        Previsto::Local | Previsto::DelRemoto | Previsto::Crear => Accion::con_efecto(
             t(&carpeta),
             "worktree-estado",
             Efecto::MontarEstado {
@@ -283,8 +283,8 @@ fn puertas_a_aplicar(
             a.motivo = Some(motivo.clone());
         }
         if let Some(a) = ls.first_mut() {
-            a.faltan = faltan;
-            a.diagnostico = Some(diag);
+            a.extra.faltan = faltan;
+            a.extra.diagnostico = Some(diag);
         }
         ls
     };
@@ -391,13 +391,13 @@ fn puertas_a_aplicar(
             EstadoPuerta::Falta => {
                 // El efecto en lote va en la primera que se crea; las demas
                 // las hace esa misma linea.
-                let mut a = Accion::crea(
+                let mut a = Accion::con_efecto(
                     nombre.clone(),
                     "ruleset",
                     efecto.take().unwrap_or(Efecto::Ninguno),
                 );
                 if prov == Proveedor::GitHub {
-                    a.propuesta = Some(ruleset_github(puerta, Some(&origenes)));
+                    a.extra.propuesta = Some(ruleset_github(puerta, Some(&origenes)));
                 }
                 a
             }
@@ -428,7 +428,7 @@ fn status_line(principal: &Path) -> Accion {
     )
     .motivo("pegar-a-mano")
     .orden(distribucion::STATUS_LINE);
-    a.propuesta = Some(serde_json::json!({
+    a.extra.propuesta = Some(serde_json::json!({
         "statusLine": {"type": "command", "command": distribucion::STATUS_LINE}
     }));
     a
@@ -439,7 +439,7 @@ fn rechazo_016(ruta: String, clase: &'static str) -> Accion {
     let mut a = Accion::nueva(ruta.clone(), clase, "taskcode-016", Decision::Rechaza)
         .motivo("proyecto-016")
         .orden(ARREGLO_016);
-    a.diagnostico = Some(
+    a.extra.diagnostico = Some(
         Mensaje::nuevo(&txt::PROYECTO_016)
             .con("ruta", ruta)
             .con("arreglo", ARREGLO_016),
@@ -798,7 +798,7 @@ fn personas_yml(principal: &Path, plataforma: &Conexion) -> Result<Accion, Infor
             Err(_) => {
                 let mut a = nueva(Decision::Rechaza).motivo("personas");
                 a.dueno = "ajeno";
-                a.diagnostico =
+                a.extra.diagnostico =
                     Some(Mensaje::nuevo(&txt::PERSONAS_NO_VALE).con("ruta", personas::RUTA));
                 a
             }
@@ -819,7 +819,7 @@ fn personas_yml(principal: &Path, plataforma: &Conexion) -> Result<Accion, Infor
     if Personas::leer(&texto).is_err() {
         return Ok(nueva(Decision::Pendiente).motivo("login-no-valido"));
     }
-    Ok(Accion::crea(
+    Ok(Accion::con_efecto(
         t(&ruta),
         "personas",
         Efecto::Escribir {
@@ -850,7 +850,7 @@ fn puertas(plataforma: &Conexion, v: &mut Vec<Accion>) {
                     .motivo("aplicar-con-task-118")
                     .orden(ORDEN_PUERTAS);
                 if *prov == Proveedor::GitHub {
-                    a.propuesta = Some(ruleset_github(&puerta, None));
+                    a.extra.propuesta = Some(ruleset_github(&puerta, None));
                 }
                 a
             }
diff --git a/crates/tc2/src/init/mod.rs b/crates/tc2/src/init/mod.rs
index 25499ae..007051a 100644
--- a/crates/tc2/src/init/mod.rs
+++ b/crates/tc2/src/init/mod.rs
@@ -36,11 +36,11 @@ mod inventario;
 use std::path::{Path, PathBuf};
 
 use crate::Salida;
-use crate::contrato::{Informe, LineaAccion, Resultado, Valor};
+use crate::contrato::{Informe, Resultado, Valor};
 use crate::git::Git;
 use crate::i18n::catalogo::init as txt;
 use crate::i18n::{Idioma, Mensaje};
-use crate::plan_dato::{self, Paso, t};
+use crate::plan_dato::{self, t};
 use crate::plataforma::Credenciales;
 use crate::plataforma::puertas::Origenes;
 
@@ -108,10 +108,20 @@ impl Decision {
     }
 }
 
+impl plan_dato::Decision for Decision {
+    const APLICA: Self = Self::Crea;
+    const PENDIENTE: Self = Self::Pendiente;
+
+    fn texto(self) -> &'static str {
+        Self::texto(self)
+    }
+}
+
 /// Lo que hace una accion `crea` al aplicarse.
-#[derive(Debug, Clone, PartialEq, Eq)]
-pub(crate) enum Efecto {
+#[derive(Debug, Clone, PartialEq, Eq, Default)]
+pub enum Efecto {
     /// Nada (la hace otra linea, o es informativa).
+    #[default]
     Ninguno,
     /// Crear un fichero que no existe.
     Escribir {
@@ -160,104 +170,30 @@ pub(crate) enum Efecto {
     },
 }
 
-/// Una linea del plan.
-#[derive(Debug, Clone, PartialEq)]
-pub struct Accion {
-    /// Ruta, ref o nombre.
-    pub ruta: String,
-    /// Que es: `config`, `gitignore`, `rama`, `worktree-estado`...
-    pub clase: &'static str,
-    /// De quien es: `taskcodetwo` o `proyecto`.
-    pub dueno: &'static str,
-    /// Que se hace.
-    pub decision: Decision,
-    /// Por que (si no es evidente).
-    pub motivo: Option<String>,
-    /// La orden de la persona.
-    pub orden: Option<String>,
+/// Lo propio de una accion de `init`.
+#[derive(Debug, Clone, PartialEq, Eq, Default)]
+pub struct Extra {
     /// Propuesta para la plataforma (el ruleset), solo en JSON.
-    pub propuesta: Option<serde_json::Value>,
+    pub(crate) propuesta: Option<serde_json::Value>,
     /// Que decir a la persona si bloquea.
     pub(crate) diagnostico: Option<Mensaje>,
     /// Si bloquea, lo que falta (`faltan=` de la linea final).
     pub(crate) faltan: Vec<String>,
-    /// Lo que se hace al aplicar.
-    pub(crate) efecto: Efecto,
 }
 
-impl Accion {
-    pub(crate) fn nueva(
-        ruta: impl Into<String>,
-        clase: &'static str,
-        dueno: &'static str,
-        decision: Decision,
-    ) -> Self {
-        Self {
-            ruta: ruta.into(),
-            clase,
-            dueno,
-            decision,
-            motivo: None,
-            orden: None,
-            propuesta: None,
-            diagnostico: None,
-            faltan: Vec::new(),
-            efecto: Efecto::Ninguno,
-        }
-    }
-
-    /// Accion `crea` de la 2.0 con su efecto.
-    pub(crate) fn crea(ruta: impl Into<String>, clase: &'static str, efecto: Efecto) -> Self {
-        let mut a = Self::nueva(ruta, clase, "taskcodetwo", Decision::Crea);
-        a.efecto = efecto;
-        a
-    }
-
-    #[must_use]
-    pub(crate) fn motivo(mut self, m: impl Into<String>) -> Self {
-        self.motivo = Some(m.into());
-        self
-    }
-
-    #[must_use]
-    pub(crate) fn orden(mut self, o: impl Into<String>) -> Self {
-        self.orden = Some(o.into());
-        self
-    }
-
-    fn comun(&self) -> LineaAccion<'_> {
-        LineaAccion {
-            ruta: &self.ruta,
-            clase: self.clase,
-            dueno: self.dueno,
-            decision: self.decision.texto(),
-            extra: &[],
-        }
-    }
+/// Una linea del plan.
+pub type Accion = plan_dato::Accion<Decision, Efecto, Extra>;
 
+impl Accion {
     /// Linea `accion ruta=... clase=... dueno=... decision=...`.
     pub fn linea(&self) -> String {
-        LineaAccion {
-            extra: &[
-                ("motivo", self.motivo.as_deref()),
-                ("orden", self.orden.as_deref()),
-            ],
-            ..self.comun()
-        }
-        .texto()
+        self.comun(&[], |l| l.texto())
     }
 
     /// La misma linea en JSON, con la propuesta si la hay.
     pub fn json(&self) -> String {
-        let mut s = LineaAccion {
-            extra: &[
-                ("motivo", self.motivo.as_deref()),
-                ("orden", self.orden.as_deref()),
-            ],
-            ..self.comun()
-        }
-        .json();
-        if let Some(p) = &self.propuesta
+        let mut s = self.comun(&[], |l| l.json());
+        if let Some(p) = &self.extra.propuesta
             && let Some(sin_cierre) = s.strip_suffix("}}")
         {
             s = format!("{sin_cierre},\"propuesta\":{p}}}}}");
@@ -266,19 +202,6 @@ impl Accion {
     }
 }
 
-impl Paso for Accion {
-    fn aplicable(&self) -> bool {
-        self.decision == Decision::Crea
-    }
-    fn aplazar(&mut self, motivo: &str) {
-        self.decision = Decision::Pendiente;
-        self.motivo = Some(motivo.to_owned());
-    }
-    fn ruta(&self) -> &str {
-        &self.ruta
-    }
-}
-
 /// Lo que necesita `init`, inyectable en los tests.
 pub struct Contexto<'a> {
     /// Carpeta del proyecto.
@@ -291,22 +214,9 @@ pub struct Contexto<'a> {
 
 /// Resultado: las acciones (ya aplicadas, salvo con `--simular`) y la linea
 /// final.
-#[derive(Debug, Clone)]
-pub struct Hecho {
-    /// Una por artefacto.
-    pub acciones: Vec<Accion>,
-    /// La linea de contrato final.
-    pub informe: Informe,
-}
+pub type Hecho = plan_dato::Hecho<Accion>;
 
 impl Hecho {
-    fn solo(informe: Informe) -> Self {
-        Self {
-            acciones: Vec::new(),
-            informe,
-        }
-    }
-
     /// La salida del proceso: las lineas de accion y la final; en stderr, el
     /// diagnostico si fallo y un aviso si hay acciones de la persona.
     pub fn salida_en(&self, json: bool, idioma: Idioma) -> Salida {
@@ -421,11 +331,11 @@ pub fn init(op: Opciones, c: &Contexto<'_>) -> Hecho {
         if let Some(o) = &b.orden {
             cabeza.push(("arreglo", texto(o)));
         }
-        if !b.faltan.is_empty() {
-            cabeza.push(("faltan", Valor::Lista(b.faltan.clone())));
+        if !b.extra.faltan.is_empty() {
+            cabeza.push(("faltan", Valor::Lista(b.extra.faltan.clone())));
         }
         cabeza.push(("ruta", texto(&b.ruta)));
-        let diag = b.diagnostico.clone().unwrap_or_else(|| {
+        let diag = b.extra.diagnostico.clone().unwrap_or_else(|| {
             Mensaje::nuevo(&txt::BLOQUEADA)
                 .con("ruta", b.ruta.clone())
                 .con("motivo", motivo)
@@ -585,7 +495,7 @@ mod tests {
             a.linea(),
             "accion ruta=taskcodetwo-main clase=ruleset dueno=taskcodetwo decision=persona motivo=aplicar-con-task-118 orden=tc2%20init%20--aplicar-puertas"
         );
-        a.propuesta = Some(serde_json::json!({"name": "taskcodetwo-main"}));
+        a.extra.propuesta = Some(serde_json::json!({"name": "taskcodetwo-main"}));
         let v: serde_json::Value = serde_json::from_str(&a.json()).unwrap_or_default();
         assert_eq!(v["accion"]["propuesta"]["name"], "taskcodetwo-main");
         assert_eq!(v["accion"]["orden"], ORDEN_PUERTAS);
diff --git a/crates/tc2/src/plan_dato.rs b/crates/tc2/src/plan_dato.rs
index f2da919..390a33d 100644
--- a/crates/tc2/src/plan_dato.rs
+++ b/crates/tc2/src/plan_dato.rs
@@ -7,6 +7,7 @@
 
 use std::path::Path;
 
+use crate::contrato::{Informe, LineaAccion};
 use crate::i18n::Mensaje;
 
 /// Una linea del plan, vista desde el bucle de aplicacion.
@@ -20,6 +21,137 @@ pub(crate) trait Paso {
     fn ruta(&self) -> &str;
 }
 
+/// Las decisiones de una orden, vistas desde la [`Accion`] comun.
+pub trait Decision: Copy + Eq {
+    /// La que se aplica al ejecutar el plan (`crea` en init, `borra` en
+    /// desinstalar).
+    const APLICA: Self;
+    /// La que queda tras aplazar una linea aplicable.
+    const PENDIENTE: Self;
+    /// Valor de `decision=`.
+    fn texto(self) -> &'static str;
+}
+
+/// Una linea del plan, igual en `init` y `desinstalar` (A7-01): cada orden
+/// pone su decision `D`, su efecto `E` y las claves propias `X`.
+#[derive(Debug, Clone, PartialEq, Eq)]
+pub struct Accion<D, E, X> {
+    /// Ruta, ref o nombre.
+    pub ruta: String,
+    /// Que es: `config`, `binario`, `worktree-estado`...
+    pub clase: &'static str,
+    /// De quien es.
+    pub dueno: &'static str,
+    /// Que se hace.
+    pub decision: D,
+    /// Por que (si no es evidente).
+    pub motivo: Option<String>,
+    /// La orden de la persona.
+    pub orden: Option<String>,
+    /// Lo que se hace al aplicar.
+    pub(crate) efecto: E,
+    /// Lo propio de cada orden.
+    pub(crate) extra: X,
+}
+
+impl<D: Decision, E: Default, X: Default> Accion<D, E, X> {
+    /// Linea informativa sin efecto.
+    pub(crate) fn nueva(
+        ruta: impl Into<String>,
+        clase: &'static str,
+        dueno: &'static str,
+        decision: D,
+    ) -> Self {
+        Self {
+            ruta: ruta.into(),
+            clase,
+            dueno,
+            decision,
+            motivo: None,
+            orden: None,
+            efecto: E::default(),
+            extra: X::default(),
+        }
+    }
+
+    /// Accion de la 2.0 que se aplica, con su efecto.
+    pub(crate) fn con_efecto(ruta: impl Into<String>, clase: &'static str, efecto: E) -> Self {
+        let mut a = Self::nueva(ruta, clase, "taskcodetwo", D::APLICA);
+        a.efecto = efecto;
+        a
+    }
+
+    #[must_use]
+    pub(crate) fn motivo(mut self, m: impl Into<String>) -> Self {
+        self.motivo = Some(m.into());
+        self
+    }
+
+    #[must_use]
+    pub(crate) fn orden(mut self, o: impl Into<String>) -> Self {
+        self.orden = Some(o.into());
+        self
+    }
+}
+
+impl<D: Decision, E, X> Accion<D, E, X> {
+    /// Formato comun de [`LineaAccion`]: `motivo` y `orden`, y detras las
+    /// claves `mas` de la orden.
+    pub(crate) fn comun<R>(
+        &self,
+        mas: &[(&str, Option<&str>)],
+        f: impl Fn(&LineaAccion<'_>) -> R,
+    ) -> R {
+        let extra = [
+            &[
+                ("motivo", self.motivo.as_deref()),
+                ("orden", self.orden.as_deref()),
+            ][..],
+            mas,
+        ]
+        .concat();
+        f(&LineaAccion {
+            ruta: &self.ruta,
+            clase: self.clase,
+            dueno: self.dueno,
+            decision: self.decision.texto(),
+            extra: &extra,
+        })
+    }
+}
+
+impl<D: Decision, E, X> Paso for Accion<D, E, X> {
+    fn aplicable(&self) -> bool {
+        self.decision == D::APLICA
+    }
+    fn aplazar(&mut self, motivo: &str) {
+        self.decision = D::PENDIENTE;
+        self.motivo = Some(motivo.to_owned());
+    }
+    fn ruta(&self) -> &str {
+        &self.ruta
+    }
+}
+
+/// Resultado de una orden: las acciones (ya aplicadas, salvo con
+/// `--simular`) y la linea final.
+#[derive(Debug, Clone)]
+pub struct Hecho<A> {
+    /// Una por artefacto.
+    pub acciones: Vec<A>,
+    /// La linea de contrato final.
+    pub informe: Informe,
+}
+
+impl<A> Hecho<A> {
+    pub(crate) fn solo(informe: Informe) -> Self {
+        Self {
+            acciones: Vec::new(),
+            informe,
+        }
+    }
+}
+
 /// El plan no se aplica: lo que se habria hecho queda `pendiente
 /// motivo=no-aplicada`, y el resumen no cuenta lo que no se hizo.
 pub(crate) fn rechazar<P: Paso>(acciones: &mut [P]) {
@@ -66,29 +198,38 @@ pub(crate) fn t(p: &Path) -> String {
 mod tests {
     use super::*;
 
-    /// Linea de prueba: (ruta, aplicable, motivo).
-    #[derive(Debug, PartialEq)]
-    struct L(&'static str, bool, Option<String>);
+    /// Decision de prueba: aplica `Hacer`, aplaza a `Luego`.
+    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
+    enum D {
+        Hacer,
+        Nada,
+        Luego,
+    }
 
-    impl Paso for L {
-        fn aplicable(&self) -> bool {
-            self.1
-        }
-        fn aplazar(&mut self, motivo: &str) {
-            self.1 = false;
-            self.2 = Some(motivo.to_owned());
-        }
-        fn ruta(&self) -> &str {
-            self.0
+    impl Decision for D {
+        const APLICA: Self = Self::Hacer;
+        const PENDIENTE: Self = Self::Luego;
+        fn texto(self) -> &'static str {
+            match self {
+                Self::Hacer => "hacer",
+                Self::Nada => "nada",
+                Self::Luego => "luego",
+            }
         }
     }
 
-    fn plan() -> Vec<L> {
+    type A = Accion<D, (), ()>;
+
+    fn linea(ruta: &'static str, d: D) -> A {
+        A::nueva(ruta, "prueba", "taskcodetwo", d)
+    }
+
+    fn plan() -> Vec<A> {
         vec![
-            L("a", true, None),
-            L("b", false, None),
-            L("c", true, None),
-            L("d", true, None),
+            linea("a", D::Hacer),
+            linea("b", D::Nada),
+            linea("c", D::Hacer),
+            linea("d", D::Hacer),
         ]
     }
 
@@ -99,18 +240,18 @@ mod tests {
         let mut v = plan();
         let mut intentadas = Vec::new();
         let fallo = aplicar_en_orden(&mut v, |l| {
-            intentadas.push(l.0);
-            if l.0 == "c" { Err("roto") } else { Ok(()) }
+            intentadas.push(l.ruta.clone());
+            if l.ruta == "c" { Err("roto") } else { Ok(()) }
         });
         assert_eq!(fallo, Some(("c".to_owned(), "roto")));
         assert_eq!(intentadas, ["a", "c"]);
         assert_eq!(
             v,
             [
-                L("a", true, None),
-                L("b", false, None),
-                L("c", false, Some("error".to_owned())),
-                L("d", false, Some("no-aplicada".to_owned())),
+                linea("a", D::Hacer),
+                linea("b", D::Nada),
+                linea("c", D::Luego).motivo("error"),
+                linea("d", D::Luego).motivo("no-aplicada"),
             ]
         );
         let mut v = plan();
@@ -123,15 +264,17 @@ mod tests {
     fn rechazar_aplaza_las_aplicables() {
         let mut v = plan();
         rechazar(&mut v);
-        let no = || Some("no-aplicada".to_owned());
+        let no = |r| linea(r, D::Luego).motivo("no-aplicada");
+        assert_eq!(v, [no("a"), linea("b", D::Nada), no("c"), no("d")]);
+    }
+
+    /// `comun` pone `motivo` y `orden` y detras las claves de la orden.
+    #[test]
+    fn comun_lleva_motivo_orden_y_las_claves_de_la_orden() {
+        let a = linea("x", D::Hacer).motivo("m").orden("o");
         assert_eq!(
-            v,
-            [
-                L("a", false, no()),
-                L("b", false, None),
-                L("c", false, no()),
-                L("d", false, no()),
-            ]
+            a.comun(&[("sha", Some("abc"))], |l| l.texto()),
+            "accion ruta=x clase=prueba dueno=taskcodetwo decision=hacer motivo=m orden=o sha=abc"
         );
     }
 }
diff --git a/crates/tc2/src/recursos.rs b/crates/tc2/src/recursos.rs
index d538931..8b20b83 100644
--- a/crates/tc2/src/recursos.rs
+++ b/crates/tc2/src/recursos.rs
@@ -62,16 +62,29 @@ impl Nivel {
 /// Como salio la comprobacion de un recurso.
 #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
 pub enum Estado {
-    /// Falta algo obligatorio o necesario.
+    /// Falta algo obligatorio o necesario (en `doctor`, el codigo es 3).
     Falla,
-    /// Falta algo conveniente o hay algo que estorba.
+    /// Falta algo conveniente o hay algo que estorba: funciona, pero algo
+    /// esta degradado o falta.
     Aviso,
-    /// No se pudo decidir.
+    /// No se pudo decidir (sin red, sin token...): nunca se da por bueno.
     NoComprobado,
     /// Esta.
     Ok,
 }
 
+impl Estado {
+    /// Valor en la linea.
+    pub fn texto(self) -> &'static str {
+        match self {
+            Self::Falla => "falla",
+            Self::Aviso => "aviso",
+            Self::NoComprobado => "no-comprobado",
+            Self::Ok => "ok",
+        }
+    }
+}
+
 /// Que es un recurso recomendado.
 #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
 pub enum TipoRecurso {
````

## Excluido del diff (4 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-165/tarea.md                                                     |  48 ---------------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-165/planificacion/brainstorm/peticion-plan-1.md |   0
 tareas/{01-en-diseno => 02-en-curso}/TASK-165/planificacion/plan-final.md                 |   0
 tareas/02-en-curso/TASK-165/tarea.md                                                      | 150 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 4 files changed, 150 insertions(+), 48 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/init.rs"
````

````
crates/tc2/tests/init.rs | 46 ++++++++++++++++++++++++++++++++++++++++++++++
 1 file changed, 46 insertions(+)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `texto` (crates/tc2/src/desinstalar/mod.rs:129) ~ `texto` (crates/tc2/src/actualizar_cli.rs:444), `texto` (crates/tc2/src/config/claves.rs:99), `texto` (crates/tc2/src/config/claves.rs:180) y 32 mas
- `Extra` (crates/tc2/src/desinstalar/mod.rs:201) ~ `Extra` (crates/tc2/src/estado/prueba.rs:39)
- `avisos_de_hooks` (crates/tc2/src/desinstalar/mod.rs:305) ~ `aviso_de_hook` (crates/tc2/src/verificacion/ejecutar.rs:119)
- `texto` (crates/tc2/src/init/mod.rs:115) ~ `texto` (crates/tc2/src/actualizar_cli.rs:444), `texto` (crates/tc2/src/config/claves.rs:99), `texto` (crates/tc2/src/config/claves.rs:180) y 32 mas
- `Efecto` (crates/tc2/src/init/mod.rs:122) ~ `Efecto` (crates/tc2/src/desinstalar/mod.rs:127)
- `Extra` (crates/tc2/src/init/mod.rs:175) ~ `Extra` (crates/tc2/src/estado/prueba.rs:39)
- `texto` (crates/tc2/src/plan_dato.rs:32) ~ `texto` (crates/tc2/src/actualizar_cli.rs:444), `texto` (crates/tc2/src/config/claves.rs:99), `texto` (crates/tc2/src/config/claves.rs:180) y 33 mas
- `Accion` (crates/tc2/src/plan_dato.rs:38) ~ `Accion` (crates/tc2/src/desinstalar/mod.rs:191), `Accion` (crates/tc2/src/init/mod.rs:165)
- `nueva` (crates/tc2/src/plan_dato.rs:59) ~ `nueva` (crates/tc2/src/alta.rs:54), `nueva` (crates/tc2/src/alta.rs:322), `nueva` (crates/tc2/src/ciclo/liberar.rs:83) y 57 mas
- `con_efecto` (crates/tc2/src/plan_dato.rs:78) ~ `con_defecto` (crates/tc2/src/config/claves.rs:169)
- `motivo` (crates/tc2/src/plan_dato.rs:85) ~ `Motivo` (crates/tc2/src/config/mod.rs:347), `motivo` (crates/tc2/src/desinstalar/mod.rs:242), `motivo` (crates/tc2/src/desinstalar/texto.rs:40) y 12 mas
- `orden` (crates/tc2/src/plan_dato.rs:91) ~ `orden` (crates/tc2/src/actualizar_cli.rs:138), `orden` (crates/tc2/src/confianza/mod.rs:294), `orden` (crates/tc2/src/desinstalar/mod.rs:248) y 18 mas
- `comun` (crates/tc2/src/plan_dato.rs:100) ~ `comun` (crates/tc2/src/desinstalar/mod.rs:264), `comun` (crates/tc2/src/init/mod.rs:228)
- `aplicable` (crates/tc2/src/plan_dato.rs:124) ~ `aplicable` (crates/tc2/src/desinstalar/mod.rs:304), `aplicable` (crates/tc2/src/init/mod.rs:270)
- `aplazar` (crates/tc2/src/plan_dato.rs:127) ~ `aplazar` (crates/tc2/src/desinstalar/mod.rs:307), `aplazar` (crates/tc2/src/init/mod.rs:273)
- ... y 6 mas (tope 15)

### Posible duplicacion dentro de la tarea

Definiciones nuevas parecidas entre si: la misma tarea puede estar escribiendo dos veces lo mismo.

- `texto` (crates/tc2/src/desinstalar/mod.rs:129) ~ `texto` (crates/tc2/src/init/mod.rs:115)
- `texto` (crates/tc2/src/desinstalar/mod.rs:129) ~ `texto` (crates/tc2/src/plan_dato.rs:32)
- `texto` (crates/tc2/src/desinstalar/mod.rs:129) ~ `texto` (crates/tc2/src/recursos.rs:78)
- `Extra` (crates/tc2/src/desinstalar/mod.rs:201) ~ `Extra` (crates/tc2/src/init/mod.rs:175)
- `texto` (crates/tc2/src/init/mod.rs:115) ~ `texto` (crates/tc2/src/plan_dato.rs:32)
- `texto` (crates/tc2/src/init/mod.rs:115) ~ `texto` (crates/tc2/src/recursos.rs:78)
- `texto` (crates/tc2/src/plan_dato.rs:32) ~ `texto` (crates/tc2/src/recursos.rs:78)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `con_efecto` (crates/tc2/src/plan_dato.rs:78) ~ `borra` (crates/tc2/src/desinstalar/mod.rs:235): 100 %
- `con_efecto` (crates/tc2/src/plan_dato.rs:78) ~ `crea` (crates/tc2/src/init/mod.rs:210): 100 %
- `motivo` (crates/tc2/src/plan_dato.rs:85) ~ `motivo` (crates/tc2/src/desinstalar/mod.rs:242): 100 %
- `motivo` (crates/tc2/src/plan_dato.rs:85) ~ `orden` (crates/tc2/src/desinstalar/mod.rs:248): 100 %
- `motivo` (crates/tc2/src/plan_dato.rs:85) ~ `motivo` (crates/tc2/src/init/mod.rs:217): 100 %
- `motivo` (crates/tc2/src/plan_dato.rs:85) ~ `orden` (crates/tc2/src/init/mod.rs:223): 100 %
- `motivo` (crates/tc2/src/plan_dato.rs:85) ~ `orden` (crates/tc2/src/plan_dato.rs:91): 100 %
- `orden` (crates/tc2/src/plan_dato.rs:91) ~ `motivo` (crates/tc2/src/desinstalar/mod.rs:242): 100 %
- `orden` (crates/tc2/src/plan_dato.rs:91) ~ `orden` (crates/tc2/src/desinstalar/mod.rs:248): 100 %
- `orden` (crates/tc2/src/plan_dato.rs:91) ~ `motivo` (crates/tc2/src/init/mod.rs:217): 100 %
- ... y 25 mas

