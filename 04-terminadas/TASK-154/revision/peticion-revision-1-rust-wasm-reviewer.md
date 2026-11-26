# Peticion de revision — TASK-154 (ronda 1)

- Tarea: TASK-154 — Regla 4D: Capa de ordenes de git y estado
- Rama revisada: fix/task-154-regla-4d-capa-de-ordenes-de-git-y-estado
- Rama base: develop
- Commit revisado (HEAD): 61390fa908859fac9bfb740a315595f45d59fc16
- Fecha: 2026-11-26
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-154 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-154/tarea.md
- tareas/03-en-revision/TASK-154/planificacion/
- crates/tc2/src/config/mod.rs
- crates/tc2/src/contrato.rs
- crates/tc2/src/desinstalar/proyecto.rs
- crates/tc2/src/doctor/entorno.rs
- crates/tc2/src/estado/frescura.rs
- crates/tc2/src/estado/montaje.rs
- crates/tc2/src/estado/transaccion.rs
- crates/tc2/src/estimacion/mod.rs
- crates/tc2/src/git/puerto.rs
- crates/tc2/src/git/rama.rs
- crates/tc2/src/git/remoto.rs
- crates/tc2/src/git/worktree.rs
- crates/tc2/src/identidad.rs
- crates/tc2/src/importar/mod.rs
- crates/tc2/src/init/inventario.rs
- crates/tc2/src/lib.rs
- crates/tc2/src/plan/mod.rs
- crates/tc2/src/plataforma/conexion.rs
- crates/tc2/src/plataforma/entorno_git.rs
- crates/tc2/src/plataforma/gitlab.rs
- crates/tc2/src/plataforma/mod.rs
- crates/tc2/src/roadmap/mod.rs
- crates/tc2/src/seleccion/orden.rs
- crates/tc2/src/siguiente.rs
- crates/tc2/src/tablero.rs
- crates/tc2/tests/identidades.rs

## Commits a revisar (git log develop..HEAD)

````
61390fa chore(TASK-154): autorrevision rust-wasm-reviewer
0cb5f5a chore(TASK-154): resultado y autorrevision
dc354e2 fix(TASK-154): tests de 4D-10 y 4D-11 sin unwrap, como pide clippy
7eb0717 fix(TASK-154): 4D-09 aplicar_en usa Fallo::sobre y Fallo::informe
c86d700 fix(TASK-154): 4D-10 un solo reparto de Traida con Traida::repartir
fbd5d86 fix(TASK-154): 4D-12 Informe::renombrado en vez de renombrar y los cierres clone_into
0ad717f fix(TASK-154): 4D-11 una sola conversion de Output a SalidaGit
75c3af0 fix(TASK-154): 4D-13 un solo Git::con_entorno, fuera con_entorno_extra
608e8c1 fix(TASK-154): 4D-14 git_sin_binario usa Git::con_binario
f636f2e chore(TASK-154): coste del diseno
67a2ad8 chore(TASK-154): adenda del plan con la salida de brainstorm-arquitectura
e7c5719 chore(TASK-154): tarea en curso
````

## Diff de tu dominio (26 fichero(s) de 26; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/config/mod.rs b/crates/tc2/src/config/mod.rs
index d6e1c18..332ce48 100644
--- a/crates/tc2/src/config/mod.rs
+++ b/crates/tc2/src/config/mod.rs
@@ -538,10 +538,7 @@ pub fn de_base_o_suelo(git: &Git, dir: &Path, orden: &str) -> Result<Config, Inf
         Err(i) if matches!(i.valor("motivo"), Some("sin-base" | "sin-config")) => {
             Ok(Config::suelo())
         }
-        Err(mut i) => {
-            orden.clone_into(&mut i.comando);
-            Err(i)
-        }
+        Err(i) => Err(i.renombrado(orden)),
     }
 }
 
diff --git a/crates/tc2/src/contrato.rs b/crates/tc2/src/contrato.rs
index 259ebc7..f98471e 100644
--- a/crates/tc2/src/contrato.rs
+++ b/crates/tc2/src/contrato.rs
@@ -132,6 +132,15 @@ impl Informe {
         self
     }
 
+    /// El mismo informe a nombre de otra operacion: cambia solo el comando y
+    /// conserva el resultado, las claves y el diagnostico (un fallo de una
+    /// operacion interna sale con el nombre de la que la llamo).
+    #[must_use]
+    pub fn renombrado(mut self, op: &str) -> Self {
+        op.clone_into(&mut self.comando);
+        self
+    }
+
     /// Valor de texto de una clave, si existe.
     pub fn valor(&self, clave: &str) -> Option<&str> {
         self.claves.iter().find_map(|(k, v)| match v {
@@ -434,6 +443,21 @@ mod tests {
         assert!(serde_json::from_str::<serde_json::Value>(&c.stdout).is_ok());
     }
 
+    /// 4D-12 (TASK-154): renombrar cambia solo el comando.
+    #[test]
+    fn renombrado_cambia_solo_el_comando() {
+        let base = Informe::nuevo("estado", Resultado::Error)
+            .con("motivo", "sin-remoto")
+            .con_lista("rutas", vec!["a".to_owned()])
+            .diagnostico(Mensaje::externo("revisa el remoto"));
+        let r = base.clone().renombrado("tablero");
+        assert_eq!(r.comando, "tablero");
+        assert_eq!(r.resultado, base.resultado);
+        assert_eq!(r.claves, base.claves);
+        assert_eq!(r.diagnostico, base.diagnostico);
+        assert_eq!(r.linea(), "tablero error motivo=sin-remoto rutas=a");
+    }
+
     #[test]
     fn el_diagnostico_va_a_stderr_solo_si_falla() {
         let s = Informe::nuevo("push", Resultado::Rechazada)
diff --git a/crates/tc2/src/desinstalar/proyecto.rs b/crates/tc2/src/desinstalar/proyecto.rs
index a68537b..330a3dd 100644
--- a/crates/tc2/src/desinstalar/proyecto.rs
+++ b/crates/tc2/src/desinstalar/proyecto.rs
@@ -11,7 +11,6 @@ use super::{Accion, Contexto, Decision, Efecto, NOMBRE, Opciones, t};
 use crate::contrato::{Informe, Resultado};
 use crate::estado::Cerrojo;
 use crate::git::estado::dir_comun;
-use crate::git::rama::renombrar;
 use crate::git::{
     CARPETA_WORKTREES, Git, REMOTO, Subcomando, Worktree, commit_de, es_ancestro, exigir,
     localizar_principal, misma_ruta, worktrees,
@@ -78,7 +77,7 @@ fn bloqueo(
 
 pub(super) fn plan(op: &Opciones, c: &Contexto<'_>, v: &mut Vec<Accion>) -> Result<(), Informe> {
     let g = c.git;
-    let principal = localizar_principal(g, c.dir).map_err(|i| renombrar(i, NOMBRE))?;
+    let principal = localizar_principal(g, c.dir).map_err(|i| i.renombrado(NOMBRE))?;
     let comun = dir_comun(g, &principal, NOMBRE)?;
     let carpeta_wt = principal.join(CARPETA_WORKTREES);
     let mut podar = false;
@@ -355,7 +354,7 @@ pub(super) fn plan(op: &Opciones, c: &Contexto<'_>, v: &mut Vec<Accion>) -> Resu
 /// mismo cerrojo que la transaccion). Solo si la carpeta propia existe: si
 /// no, nadie lo tiene y no se crea.
 pub(super) fn cerrojo_libre(c: &Contexto<'_>) -> Result<(), Informe> {
-    let principal = localizar_principal(c.git, c.dir).map_err(|i| renombrar(i, NOMBRE))?;
+    let principal = localizar_principal(c.git, c.dir).map_err(|i| i.renombrado(NOMBRE))?;
     let comun = dir_comun(c.git, &principal, NOMBRE)?;
     if !huella::en_comun(&comun)
         .join(huella::FICHERO_CERROJO)
diff --git a/crates/tc2/src/doctor/entorno.rs b/crates/tc2/src/doctor/entorno.rs
index 8b250ed..81da035 100644
--- a/crates/tc2/src/doctor/entorno.rs
+++ b/crates/tc2/src/doctor/entorno.rs
@@ -81,10 +81,9 @@ pub(super) fn tc2() -> Hallazgo {
 /// Fuera de un repo, `doctor rechazada motivo=no-es-repo` con el
 /// diagnostico de la capa git.
 pub(super) fn repo(g: &Git, dir: &Path) -> Result<(), Informe> {
-    localizar_principal(g, dir).map(|_| ()).map_err(|mut i| {
-        NOMBRE.clone_into(&mut i.comando);
-        i
-    })
+    localizar_principal(g, dir)
+        .map(|_| ())
+        .map_err(|i| i.renombrado(NOMBRE))
 }
 
 /// La configuracion de la base (`origin/develop`, F1-10 decision 3).
diff --git a/crates/tc2/src/estado/frescura.rs b/crates/tc2/src/estado/frescura.rs
index 35e170b..5036252 100644
--- a/crates/tc2/src/estado/frescura.rs
+++ b/crates/tc2/src/estado/frescura.rs
@@ -66,6 +66,57 @@ impl Traida {
             },
         }
     }
+
+    /// El reparto comun de una escritura (transaccion o `montar`) que
+    /// necesita la rama traida: la rama reescrita es [`rama_reescrita`] y la
+    /// ref bloqueada o un fallo del propio clon,
+    /// [`crate::git::remoto::error_local`], los dos a nombre de `op`; lo
+    /// demas lo decide quien llama.
+    pub(crate) fn repartir(self, op: &str) -> Result<Repartida, Informe> {
+        match self {
+            Self::Hecha => Ok(Repartida::Hecha),
+            Self::SinRama => Ok(Repartida::SinRama),
+            Self::Reescrita { detalle } => Err(rama_reescrita(op, &detalle)),
+            Self::Bloqueada { detalle } => Err(crate::git::remoto::error_local(op, &detalle)),
+            Self::Fallo {
+                fallo,
+                stderr,
+                primera,
+            } => match fallo {
+                FalloRemoto::SinRed => Ok(Repartida::SinRed { primera }),
+                FalloRemoto::Local => Err(crate::git::remoto::error_local(op, &primera)),
+                otro => Ok(Repartida::Denegada {
+                    fallo: otro,
+                    stderr,
+                    primera,
+                }),
+            },
+        }
+    }
+}
+
+/// Lo que queda de una [`Traida`] tras [`Traida::repartir`]: cada escritura
+/// da su propio informe de sin red y de denegada.
+#[derive(Debug, Clone, PartialEq, Eq)]
+pub(crate) enum Repartida {
+    /// Como [`Traida::Hecha`].
+    Hecha,
+    /// Como [`Traida::SinRama`].
+    SinRama,
+    /// Sin red: la primera linea de error.
+    SinRed {
+        /// Primera linea de error.
+        primera: String,
+    },
+    /// El remoto deniega (credenciales, hook, regla...).
+    Denegada {
+        /// Por que.
+        fallo: FalloRemoto,
+        /// stderr entero.
+        stderr: String,
+        /// Primera linea de error.
+        primera: String,
+    },
 }
 
 /// Trae solo la rama de estado (`fetch` de `refs/heads/taskcodetwo/tareas` a
@@ -335,6 +386,54 @@ mod tests {
         d
     }
 
+    /// 4D-10 (TASK-154): un solo reparto de la `Traida` para las escrituras.
+    #[test]
+    fn repartir_resuelve_reescrita_bloqueada_y_local_y_deja_el_resto() {
+        let fallo = |f: FalloRemoto| Traida::Fallo {
+            fallo: f,
+            stderr: "fatal: x\nmas".to_owned(),
+            primera: "fatal: x".to_owned(),
+        };
+        let motivo = |t: Traida| {
+            t.repartir("op").err().map(|i| {
+                let m = i.valor("motivo").map(str::to_owned);
+                (i.comando, i.resultado, m)
+            })
+        };
+        let error = |m: &str| Some(("op".to_owned(), Resultado::Error, Some(m.to_owned())));
+        assert_eq!(Traida::Hecha.repartir("op"), Ok(Repartida::Hecha));
+        assert_eq!(Traida::SinRama.repartir("op"), Ok(Repartida::SinRama));
+        let detalle = "d".to_owned();
+        assert_eq!(
+            motivo(Traida::Reescrita {
+                detalle: detalle.clone()
+            }),
+            error("rama-reescrita")
+        );
+        assert_eq!(
+            motivo(Traida::Bloqueada { detalle }),
+            error(FalloRemoto::Local.motivo())
+        );
+        assert_eq!(
+            motivo(fallo(FalloRemoto::Local)),
+            error(FalloRemoto::Local.motivo())
+        );
+        assert_eq!(
+            fallo(FalloRemoto::SinRed).repartir("op"),
+            Ok(Repartida::SinRed {
+                primera: "fatal: x".to_owned()
+            })
+        );
+        assert_eq!(
+            fallo(FalloRemoto::Credenciales).repartir("op"),
+            Ok(Repartida::Denegada {
+                fallo: FalloRemoto::Credenciales,
+                stderr: "fatal: x\nmas".to_owned(),
+                primera: "fatal: x".to_owned(),
+            })
+        );
+    }
+
     #[test]
     fn marca_ida_y_vuelta() -> std::io::Result<()> {
         let comun = carpeta("ida");
diff --git a/crates/tc2/src/estado/montaje.rs b/crates/tc2/src/estado/montaje.rs
index 66655e6..bad3e22 100644
--- a/crates/tc2/src/estado/montaje.rs
+++ b/crates/tc2/src/estado/montaje.rs
@@ -12,7 +12,7 @@
 use std::path::{Path, PathBuf};
 
 use super::cerrojo::{Cerrojo, ErrorCerrojo};
-use super::frescura::{Marca, Traida, rama_reescrita, traer_estado};
+use super::frescura::{Marca, Repartida, traer_estado};
 use super::lectura::Estado;
 use super::transaccion::{Contexto, Fallo, Operacion, Politica, transaccion};
 use super::{CARPETA, RAMA};
@@ -60,11 +60,6 @@ fn ninguna(_: &str) -> Option<Box<dyn Operacion>> {
     None
 }
 
-fn renombrado(mut i: Informe) -> Informe {
-    OP.clone_into(&mut i.comando);
-    i
-}
-
 /// Lo que haria [`montar`] ahora mismo.
 #[derive(Debug, Clone, PartialEq, Eq)]
 pub enum Previsto {
@@ -158,7 +153,7 @@ pub fn montar(git: &Git, dir: &Path) -> Informe {
 
 /// Como [`montar`], con otra politica de reintentos para crear la rama.
 pub fn montar_con(git: &Git, dir: &Path, politica: Politica) -> Informe {
-    paso(git, dir, politica, true).unwrap_or_else(renombrado)
+    paso(git, dir, politica, true).unwrap_or_else(|i| i.renombrado(OP))
 }
 
 /// `puede_crear`: si puede crear la rama con una transaccion; tras crearla
@@ -232,23 +227,14 @@ fn paso(git: &Git, dir: &Path, politica: Politica, puede_crear: bool) -> Result<
         // El mismo `fetch` que la transaccion y la lectura fresca: con
         // exito renueva la marca de la ultima sincronizacion.
         let marca = Marca::en(&comun);
-        match traer_estado(git, &principal, &marca, crate::identidad::ahora())? {
-            Traida::Hecha => {
+        match traer_estado(git, &principal, &marca, crate::identidad::ahora())?.repartir(OP)? {
+            Repartida::Hecha => {
                 exigir(git, &principal, OP, Subcomando::Branch, &[RAMA, &remota])?;
             }
             // Desaparecio del remoto entre la lectura y el fetch.
-            Traida::SinRama => crear = true,
-            Traida::Reescrita { detalle } => return Err(rama_reescrita(OP, &detalle)),
-            Traida::Bloqueada { detalle } => {
-                return Err(crate::git::remoto::error_local(OP, &detalle));
-            }
-            Traida::Fallo { fallo, primera, .. } => match fallo {
-                FalloRemoto::SinRed => return Ok(sin_red(&primera)),
-                FalloRemoto::Local => {
-                    return Err(crate::git::remoto::error_local(OP, &primera));
-                }
-                otro => return Ok(denegada(otro, &primera)),
-            },
+            Repartida::SinRama => crear = true,
+            Repartida::SinRed { primera } => return Ok(sin_red(&primera)),
+            Repartida::Denegada { fallo, primera, .. } => return Ok(denegada(fallo, &primera)),
         }
     }
     if crear {
@@ -265,7 +251,7 @@ fn paso(git: &Git, dir: &Path, politica: Politica, puede_crear: bool) -> Result<
         c.politica = politica;
         let i = transaccion(&c, &Inicializar);
         if !i.resultado.es_exito() {
-            return Ok(renombrado(i));
+            return Ok(i.renombrado(OP));
         }
         return paso(git, dir, politica, false);
     }
diff --git a/crates/tc2/src/estado/transaccion.rs b/crates/tc2/src/estado/transaccion.rs
index a192c49..56e9e28 100644
--- a/crates/tc2/src/estado/transaccion.rs
+++ b/crates/tc2/src/estado/transaccion.rs
@@ -13,7 +13,7 @@ use std::path::Path;
 use std::time::Duration;
 
 use super::cerrojo::{Cerrojo, ErrorCerrojo};
-use super::frescura::{Marca, Traida, rama_reescrita, traer_estado};
+use super::frescura::{Marca, Repartida, traer_estado};
 use super::lectura::{Estado, Vista};
 use super::pendientes::{self, ANOTACION, Destino};
 use super::{CARPETA, OP, RAMA};
@@ -23,8 +23,8 @@ use crate::git::estado::{
 };
 use crate::git::remoto::publicar;
 use crate::git::{
-    Cambio, FalloRemoto, Git, REMOTO, Subcomando, commit_de, correr, es_ancestro, exigir,
-    localizar_principal, worktrees,
+    Cambio, Git, REMOTO, Subcomando, commit_de, correr, es_ancestro, exigir, localizar_principal,
+    worktrees,
 };
 use crate::i18n::Mensaje;
 use crate::i18n::catalogo::estado as txt;
@@ -57,14 +57,28 @@ impl Fallo {
     /// diagnostico, o `error` con el diagnostico. Cada orden anade sus claves
     /// encima.
     pub fn informe(self, comando: &str) -> Informe {
+        self.sobre(Informe::nuevo(comando, Resultado::Error))
+    }
+
+    /// Como [`Fallo::informe`], encima de `base`: fija el resultado y anade
+    /// `motivo=` (si es un rechazo) y el diagnostico tras las claves que ya
+    /// tenga (el `operacion=` de la transaccion, 4D-09).
+    pub fn sobre(self, base: Informe) -> Informe {
         match self {
             Self::Rechazada {
                 motivo,
                 diagnostico,
-            } => Informe::nuevo(comando, Resultado::Rechazada)
-                .con("motivo", motivo)
-                .diagnostico(diagnostico),
-            Self::Error(d) => Informe::nuevo(comando, Resultado::Error).diagnostico(d),
+            } => Informe {
+                resultado: Resultado::Rechazada,
+                ..base
+            }
+            .con("motivo", motivo)
+            .diagnostico(diagnostico),
+            Self::Error(d) => Informe {
+                resultado: Resultado::Error,
+                ..base
+            }
+            .diagnostico(d),
         }
     }
 }
@@ -193,8 +207,8 @@ fn informe(r: Resultado, op: &dyn Operacion) -> Informe {
 /// `approve --hito`) y sin la clave `operacion` ni el `id=` de la
 /// transaccion. Un `sinred` sin `pendiente` dice `pendiente=no`: las ordenes
 /// que lo usan exigen red, o el `sinred` viene de su `fetch` previo.
-pub fn como_orden(mut i: Informe, nombre: &str, clave: &str, valor: &str) -> Informe {
-    nombre.clone_into(&mut i.comando);
+pub fn como_orden(i: Informe, nombre: &str, clave: &str, valor: &str) -> Informe {
+    let mut i = i.renombrado(nombre);
     i.claves
         .retain(|(k, _)| k != "operacion" && k != "id" && k != clave);
     i.claves
@@ -209,11 +223,6 @@ fn error(diagnostico: impl Into<Mensaje>) -> Informe {
     Informe::nuevo(OP, Resultado::Error).diagnostico(diagnostico)
 }
 
-fn renombrado(mut i: Informe) -> Informe {
-    OP.clone_into(&mut i.comando);
-    i
-}
-
 /// Ejecuta `op` sobre la rama de estado con el protocolo de F1-2.
 ///
 /// Resultados: `ok` (publicada; con `tareas=` dice si la carpeta montada se
@@ -221,7 +230,7 @@ fn renombrado(mut i: Informe) -> Informe {
 /// `sinred` (4, `pendiente=si|no`), `agotada` (5, nada escrito), `denegada`
 /// (8, credenciales, hook o regla del remoto) o `error`.
 pub fn transaccion(c: &Contexto<'_>, op: &dyn Operacion) -> Informe {
-    ejecutar(c, op).unwrap_or_else(renombrado)
+    ejecutar(c, op).unwrap_or_else(|i| i.renombrado(OP))
 }
 
 fn ejecutar(c: &Contexto<'_>, op: &dyn Operacion) -> Result<Informe, Informe> {
@@ -320,33 +329,22 @@ fn intento(
     let base = if remoto {
         // El mismo `fetch` que la lectura fresca (F3-5b): con exito, renueva
         // la marca de la ultima sincronizacion.
-        match traer_estado(git, principal, marca, crate::identidad::ahora())? {
-            Traida::Hecha => commit_de(git, principal, OP, &rama_remota())?,
+        // La rama reescrita y la ref bloqueada no son falta de red (revision
+        // 1 de TASK-079, H1): no se guardan como pendiente. La rama reescrita
+        // no la arregla reintentar; la ref bloqueada es un fallo de este
+        // clon, como `FalloRemoto::Local`.
+        match traer_estado(git, principal, marca, crate::identidad::ahora())?.repartir(OP)? {
+            Repartida::Hecha => commit_de(git, principal, OP, &rama_remota())?,
             // El remoto aun no tiene la rama. Si existe la local (un repo
             // que se monto sin remoto y al que luego se anadio `origin`),
             // se parte de ella para publicar su historia, no de cero.
-            Traida::SinRama => commit_de(git, principal, OP, &rama_local())?,
-            // Ni una ni otra es falta de red (revision 1 de TASK-079, H1):
-            // no se guarda como pendiente. La rama reescrita no la arregla
-            // reintentar; la ref bloqueada es un fallo de este clon, como
-            // `FalloRemoto::Local`.
-            Traida::Reescrita { detalle } => return Err(rama_reescrita(OP, &detalle)),
-            Traida::Bloqueada { detalle } => {
-                return Err(crate::git::remoto::error_local(OP, &detalle));
+            Repartida::SinRama => commit_de(git, principal, OP, &rama_local())?,
+            Repartida::SinRed { primera } => {
+                return sin_red(c, op, anotacion, principal, &primera);
+            }
+            Repartida::Denegada { fallo, stderr, .. } => {
+                return Ok(Intento::Hecho(denegada(op, fallo.motivo(), &stderr)));
             }
-            Traida::Fallo {
-                fallo,
-                stderr,
-                primera,
-            } => match fallo {
-                FalloRemoto::SinRed => {
-                    return sin_red(c, op, anotacion, principal, &primera);
-                }
-                FalloRemoto::Local => {
-                    return Err(crate::git::remoto::error_local(OP, &primera));
-                }
-                otro => return Ok(Intento::Hecho(denegada(op, otro.motivo(), &stderr))),
-            },
         }
     } else {
         commit_de(git, principal, OP, &rama_local())?
@@ -481,15 +479,10 @@ fn aplicar_en(vista: &mut Vista<'_>, op: &dyn Operacion) -> Result<Option<Intent
             vista.superponer(cambios);
             Ok(None)
         }
-        Err(Fallo::Rechazada {
-            motivo,
-            diagnostico,
-        }) => Ok(Some(Intento::Hecho(
-            informe(Resultado::Rechazada, op)
-                .con("motivo", motivo)
-                .diagnostico(diagnostico),
+        Err(f @ Fallo::Rechazada { .. }) => Ok(Some(Intento::Hecho(
+            f.sobre(informe(Resultado::Rechazada, op)),
         ))),
-        Err(Fallo::Error(d)) => Err(error(d)),
+        Err(f) => Err(f.informe(OP)),
     }
 }
 
@@ -740,6 +733,24 @@ mod tests {
         assert_eq!(e.diagnostico, Some(d));
     }
 
+    /// 4D-09 (TASK-154): el rechazo de una operacion dentro de la
+    /// transaccion sale encima de su informe: `operacion=` y luego
+    /// `motivo=`, con el diagnostico; el error, sin `motivo=`.
+    #[test]
+    fn fallo_sobre_el_informe_de_la_transaccion() {
+        let d = Mensaje::externo("haz esto");
+        let base = || Informe::nuevo("estado", Resultado::Ok).con("operacion", "anotar");
+        let r = Fallo::rechazada("ya-existe", d.clone()).sobre(base());
+        assert_eq!(
+            r.linea(),
+            "estado rechazada operacion=anotar motivo=ya-existe"
+        );
+        assert_eq!(r.diagnostico, Some(d.clone()));
+        let e = Fallo::Error(d.clone()).sobre(base());
+        assert_eq!(e.linea(), "estado error operacion=anotar");
+        assert_eq!(e.diagnostico, Some(d));
+    }
+
     #[test]
     fn espera_exponencial_con_jitter_entre_la_mitad_y_el_total() {
         let base = Duration::from_millis(100);
diff --git a/crates/tc2/src/estimacion/mod.rs b/crates/tc2/src/estimacion/mod.rs
index 5fc4d93..ed28ba4 100644
--- a/crates/tc2/src/estimacion/mod.rs
+++ b/crates/tc2/src/estimacion/mod.rs
@@ -208,17 +208,13 @@ pub fn orden(args: &[String], e: &Entorno<'_>) -> (Informe, Option<String>) {
     }
 }
 
-/// El informe de una transaccion como de `estimar`.
-fn de_estimar(mut i: Informe) -> Informe {
-    NOMBRE.clone_into(&mut i.comando);
-    i.claves.retain(|(k, _)| k != "operacion");
-    i
-}
-
 fn rellenar(e: &Entorno<'_>) -> Informe {
     let op = Rellenar::nuevo(commits_de(e.git, e.dir), e.ahora);
     let ctx = estado::Contexto::nuevo(e.git, e.dir, e.catalogo, None);
-    let mut i = con_historia(de_estimar(estado::transaccion(&ctx, &op)), &op.commits);
+    // El informe de la transaccion, como de `estimar` y sin `operacion=`.
+    let mut t = estado::transaccion(&ctx, &op).renombrado(NOMBRE);
+    t.claves.retain(|(k, _)| k != "operacion");
+    let mut i = con_historia(t, &op.commits);
     if i.resultado.es_exito() {
         let ids = if i.resultado == Resultado::Ok {
             op.ids()
@@ -251,7 +247,7 @@ fn con_id_si_rechazada(mut i: Informe, id: &str) -> Informe {
 /// La tarea `id` leida del estado conocido (sin `fetch`: solo lectura), con
 /// todos los `tarea.md` y los commits.
 fn leer(e: &Entorno<'_>, id: &str) -> Result<(Tarea, Cuerpo, Historico, Commits), Informe> {
-    let vista = estado::leer(e.git, e.dir).map_err(de_estimar)?;
+    let vista = estado::leer(e.git, e.dir).map_err(|i| i.renombrado(NOMBRE))?;
     let rechazo = |f: Fallo| con_id_si_rechazada(f.informe(NOMBRE), id);
     let (t, c) = estado::tarea_de(&vista, id).map_err(rechazo)?;
     let leidas = estado::tareas(&vista, &vista.rutas()).map_err(rechazo)?;
diff --git a/crates/tc2/src/git/puerto.rs b/crates/tc2/src/git/puerto.rs
index 06974fa..37fd4f8 100644
--- a/crates/tc2/src/git/puerto.rs
+++ b/crates/tc2/src/git/puerto.rs
@@ -293,24 +293,18 @@ impl Git {
         }
     }
 
-    /// Anade variables de entorno a cada llamada (los tests aislan asi la
-    /// configuracion del usuario sin tocar el entorno del proceso). Igual
-    /// que [`Git::con_entorno_extra`]: acumula, no sustituye, asi que el
-    /// orden de las dos no importa.
+    /// Anade variables de entorno a cada llamada, a las que ya tenga el
+    /// puerto, sin quitarlas (acumula, no sustituye, asi que el orden de
+    /// varias llamadas no importa): los tests aislan asi la configuracion
+    /// del usuario sin tocar el entorno del proceso, y el entorno del agente
+    /// de F6-1 (`plataforma::entorno_git`: cabecera de autenticacion por
+    /// `GIT_CONFIG_*` y autor) nunca pasa por la linea de ordenes ni por el
+    /// registro. Las entradas `GIT_CONFIG_COUNT`, `GIT_CONFIG_KEY_<n>` y
+    /// `GIT_CONFIG_VALUE_<n>` se acumulan: cada lote se numera a
+    /// continuacion de los anteriores y de las que ya traiga el proceso, sin
+    /// pisar ninguna.
     #[must_use]
-    pub fn con_entorno(self, vars: Vec<(OsString, OsString)>) -> Self {
-        self.con_entorno_extra(vars)
-    }
-
-    /// Anade variables a las que ya tenga el puerto, sin quitarlas: el
-    /// entorno del agente de F6-1 (`plataforma::entorno_git`: cabecera de
-    /// autenticacion por `GIT_CONFIG_*` y autor), que asi nunca pasa por la
-    /// linea de ordenes ni por el registro. Las entradas `GIT_CONFIG_COUNT`,
-    /// `GIT_CONFIG_KEY_<n>` y `GIT_CONFIG_VALUE_<n>` se acumulan: cada lote
-    /// se numera a continuacion de los anteriores y de las que ya traiga el
-    /// proceso, sin pisar ninguna.
-    #[must_use]
-    pub fn con_entorno_extra(mut self, vars: Vec<(OsString, OsString)>) -> Self {
+    pub fn con_entorno(mut self, vars: Vec<(OsString, OsString)>) -> Self {
         let (resto, config) = separar_config(vars);
         self.entorno_extra.extend(resto);
         self.config.extend(config);
@@ -318,7 +312,7 @@ impl Git {
     }
 
     /// Un puerto nuevo con el binario y el entorno de este mas `vars` (como
-    /// [`Git::con_entorno_extra`]) y el registro vacio: el entorno del agente
+    /// [`Git::con_entorno`]) y el registro vacio: el entorno del agente
     /// para una sola peticion (el `push` de `review`, F6-2) sin tocar el
     /// puerto con el que corre la transaccion.
     #[must_use]
@@ -329,7 +323,7 @@ impl Git {
             config: self.config.clone(),
             registro: RefCell::new(Vec::new()),
         }
-        .con_entorno_extra(vars)
+        .con_entorno(vars)
     }
 
     /// Copia del registro: una linea `git <subcomando> <args>` por llamada
@@ -444,15 +438,7 @@ impl Git {
         cmd.stdin(Stdio::inherit())
             .stdout(Stdio::piped())
             .stderr(Stdio::piped());
-        let salida = cmd
-            .spawn()
-            .and_then(std::process::Child::wait_with_output)
-            .map_err(|e| ErrorGit::Lanzar(e.to_string()))?;
-        Ok(SalidaGit {
-            codigo: salida.status.code().unwrap_or(-1),
-            stdout: String::from_utf8_lossy(&salida.stdout).into_owned(),
-            stderr: String::from_utf8_lossy(&salida.stderr).into_owned(),
-        })
+        salida(cmd.spawn().and_then(std::process::Child::wait_with_output))
     }
 
     fn lanzar_con_entrada(
@@ -484,8 +470,8 @@ impl Git {
         .map_err(|e| ErrorGit::Lanzar(e.to_string()))?;
         Ok(SalidaCruda {
             codigo: salida.status.code().unwrap_or(-1),
+            stderr: texto_de(&salida.stderr),
             stdout: salida.stdout,
-            stderr: String::from_utf8_lossy(&salida.stderr).into_owned(),
         })
     }
 
@@ -503,15 +489,10 @@ impl Git {
             ));
         }
         let r = format!("refs/heads/{}", crate::huella::RAMA_ESTADO);
-        let salida = self
-            .comando(dir, Subcomando::UpdateRef, &["-d", &r, viejo], None)
-            .output()
-            .map_err(|e| ErrorGit::Lanzar(e.to_string()))?;
-        Ok(SalidaGit {
-            codigo: salida.status.code().unwrap_or(-1),
-            stdout: String::from_utf8_lossy(&salida.stdout).into_owned(),
-            stderr: String::from_utf8_lossy(&salida.stderr).into_owned(),
-        })
+        salida(
+            self.comando(dir, Subcomando::UpdateRef, &["-d", &r, viejo], None)
+                .output(),
+        )
     }
 
     /// `git -c ... <sub> <args>` en `dir` con el entorno fijo, y su linea en
@@ -563,18 +544,27 @@ impl Git {
         indice: Option<&Path>,
     ) -> Result<SalidaGit, ErrorGit> {
         comprobar_argumentos(sub, args)?;
-        let salida = self
-            .comando(dir, sub, args, indice)
-            .output()
-            .map_err(|e| ErrorGit::Lanzar(e.to_string()))?;
-        Ok(SalidaGit {
-            codigo: salida.status.code().unwrap_or(-1),
-            stdout: String::from_utf8_lossy(&salida.stdout).into_owned(),
-            stderr: String::from_utf8_lossy(&salida.stderr).into_owned(),
-        })
+        salida(self.comando(dir, sub, args, indice).output())
     }
 }
 
+/// La [`SalidaGit`] de un proceso terminado: codigo (`-1` si lo mato una
+/// senal), stdout y stderr en UTF-8 con perdida. Si no llego a lanzarse,
+/// [`ErrorGit::Lanzar`].
+fn salida(r: std::io::Result<std::process::Output>) -> Result<SalidaGit, ErrorGit> {
+    let s = r.map_err(|e| ErrorGit::Lanzar(e.to_string()))?;
+    Ok(SalidaGit {
+        codigo: s.status.code().unwrap_or(-1),
+        stdout: texto_de(&s.stdout),
+        stderr: texto_de(&s.stderr),
+    })
+}
+
+/// Bytes de una tuberia de git como texto UTF-8 con perdida.
+fn texto_de(bytes: &[u8]) -> String {
+    String::from_utf8_lossy(bytes).into_owned()
+}
+
 /// Unica forma de `hash-object` con entrada por stdin: una ruta por linea.
 pub const HASH_OBJECT_STDIN: &[&str] = &["-w", "--no-filters", "--stdin-paths"];
 
@@ -754,25 +744,54 @@ mod tests {
     /// Puerto con un binario inexistente: si una llamada llegara a lanzarse,
     /// el error seria `Lanzar`, no `Prohibido`.
     fn git_sin_binario() -> Git {
-        Git {
-            binario: OsString::from("no-existe-este-git"),
-            entorno_extra: Vec::new(),
-            config: Vec::new(),
-            registro: RefCell::new(Vec::new()),
-        }
+        Git::con_binario("no-existe-este-git")
     }
 
     fn par(k: &str, v: &str) -> (OsString, OsString) {
         (OsString::from(k), OsString::from(v))
     }
 
+    /// 4D-11 (TASK-154): una sola conversion de `Output` a `SalidaGit`:
+    /// codigo, stdout y stderr lossy en su campo, `-1` si lo mato una senal
+    /// (solo observable en Unix) y `Lanzar` si no llego a lanzarse.
+    #[test]
+    fn salida_convierte_el_output_y_el_fallo_al_lanzar() -> Result<(), ErrorGit> {
+        #[cfg(unix)]
+        use std::os::unix::process::ExitStatusExt;
+        #[cfg(windows)]
+        use std::os::windows::process::ExitStatusExt;
+        let output = |status| std::process::Output {
+            status,
+            stdout: b"sha\xff".to_vec(),
+            stderr: b"fatal".to_vec(),
+        };
+        // Codigo 3: en Unix el estado crudo lleva el codigo en el segundo byte.
+        #[cfg(unix)]
+        let crudo = 3 << 8;
+        #[cfg(windows)]
+        let crudo = 3;
+        let s = salida(Ok(output(std::process::ExitStatus::from_raw(crudo))))?;
+        assert_eq!(s.codigo, 3);
+        assert_eq!(s.stdout, "sha\u{fffd}");
+        assert_eq!(s.stderr, "fatal");
+        #[cfg(unix)]
+        {
+            // Senal 9: sin codigo de salida.
+            let s = salida(Ok(output(std::process::ExitStatus::from_raw(9))))?;
+            assert_eq!(s.codigo, -1);
+        }
+        let e = salida(Err(std::io::Error::other("sin binario"))).err();
+        assert_eq!(e, Some(ErrorGit::Lanzar("sin binario".into())));
+        Ok(())
+    }
+
     /// MEN-4 / MENOR-5 de la ronda 1 de TASK-047: los lotes de
     /// `GIT_CONFIG_*` se acumulan en cualquier orden y se numeran tras los
     /// que ya trae el proceso, sin pisar ninguno.
     #[test]
     fn las_entradas_de_config_se_acumulan_y_se_numeran_tras_las_previas() {
         let g = Git::nuevo()
-            .con_entorno_extra(vec![
+            .con_entorno(vec![
                 par("GIT_CONFIG_COUNT", "1"),
                 par("GIT_CONFIG_KEY_0", "a.b"),
                 par("GIT_CONFIG_VALUE_0", "1"),
diff --git a/crates/tc2/src/git/rama.rs b/crates/tc2/src/git/rama.rs
index a706b01..389304c 100644
--- a/crates/tc2/src/git/rama.rs
+++ b/crates/tc2/src/git/rama.rs
@@ -298,7 +298,7 @@ impl DestinoWt {
     /// El worktree principal y la carpeta del worktree de la tarea `id`,
     /// con `rama` ya validada.
     fn preparar(git: &Git, dir: &Path, op: &'static str, id: &str, rama: String) -> Paso<Self> {
-        let principal = localizar_principal(git, dir).map_err(|i| renombrar(i, op))?;
+        let principal = localizar_principal(git, dir).map_err(|i| i.renombrado(op))?;
         Ok(Self {
             op,
             rama,
@@ -454,13 +454,6 @@ pub(crate) fn error_de_fichero(ruta: &Path, e: &std::io::Error) -> Mensaje {
         .con("error", e.to_string())
 }
 
-/// Un fallo de `localizar-principal` se informa con el nombre de la operacion
-/// que lo pidio.
-pub(crate) fn renombrar(mut i: Informe, op: &str) -> Informe {
-    op.clone_into(&mut i.comando);
-    i
-}
-
 #[cfg(test)]
 mod tests {
     use super::{fechas, id_de_rama, nombre_de_rama, nombres, partes_de_rama, ramas_ajenas};
diff --git a/crates/tc2/src/git/remoto.rs b/crates/tc2/src/git/remoto.rs
index 5362fd9..abd4421 100644
--- a/crates/tc2/src/git/remoto.rs
+++ b/crates/tc2/src/git/remoto.rs
@@ -4,7 +4,6 @@
 use std::path::Path;
 use std::time::Duration;
 
-use super::rama::renombrar;
 use super::{
     Git, Paso, REMOTO, SalidaGit, Subcomando, base_de_rama, commit_de, correr, entradas_status,
     es_ancestro, es_protegida, exigir, git_fallo, localizar_principal, rama_actual,
@@ -561,7 +560,7 @@ fn actualizar_principal_paso(git: &Git, dir: &Path, rama: &str) -> Paso<Informe>
     if !es_protegida(rama) {
         return Err(Informe::nuevo(OP, Resultado::Uso).con("motivo", "rama-invalida"));
     }
-    let principal = localizar_principal(git, dir).map_err(|i| renombrar(i, OP))?;
+    let principal = localizar_principal(git, dir).map_err(|i| i.renombrado(OP))?;
     let actual = rama_actual(git, &principal, OP)?;
     if actual.as_deref() != Some(rama) {
         return Ok(Informe::nuevo(OP, Resultado::Rechazada)
diff --git a/crates/tc2/src/git/worktree.rs b/crates/tc2/src/git/worktree.rs
index d8ee3c8..d5ebb41 100644
--- a/crates/tc2/src/git/worktree.rs
+++ b/crates/tc2/src/git/worktree.rs
@@ -3,7 +3,6 @@
 
 use std::path::Path;
 
-use super::rama::renombrar;
 use super::{
     CARPETA_WORKTREES, Git, Paso, REMOTO, Subcomando, commit_de, es_ancestro, exigir,
     localizar_principal, misma_ruta, worktree_relativo, worktrees,
@@ -67,7 +66,7 @@ fn revisar(git: &Git, principal: &Path, op: &str, id: &str) -> Paso<Revision> {
 /// comprobacion con la que [`quitar_worktree`] decide si lo quita. `op`
 /// nombra los fallos de git.
 pub fn worktree_publicado(git: &Git, dir: &Path, op: &str, id: &str) -> Paso<Option<&'static str>> {
-    let principal = localizar_principal(git, dir).map_err(|i| renombrar(i, op))?;
+    let principal = localizar_principal(git, dir).map_err(|i| i.renombrado(op))?;
     Ok(match revisar(git, &principal, op, id)? {
         Revision::Ninguno | Revision::Publicado { .. } => None,
         Revision::Pendiente(motivo, _) => Some(motivo),
@@ -85,7 +84,7 @@ fn quitar(git: &Git, dir: &Path, id: &str) -> Paso<Informe> {
     if !crate::tarea::id_valido(id) {
         return Err(Informe::nuevo(OP, Resultado::Uso).con("motivo", "id-invalido"));
     }
-    let principal = localizar_principal(git, dir).map_err(|i| renombrar(i, OP))?;
+    let principal = localizar_principal(git, dir).map_err(|i| i.renombrado(OP))?;
     let rama = match revisar(git, &principal, OP, id)? {
         Revision::Ninguno => return Ok(Informe::nuevo(OP, Resultado::SinCambios).con("id", id)),
         Revision::Pendiente(motivo, que_hacer) => {
diff --git a/crates/tc2/src/identidad.rs b/crates/tc2/src/identidad.rs
index 4b66b25..8add2d9 100644
--- a/crates/tc2/src/identidad.rs
+++ b/crates/tc2/src/identidad.rs
@@ -296,10 +296,9 @@ pub fn quien_ejecuta(
     ahora: u64,
 ) -> Paso<Quien> {
     if tty {
-        let u = plataforma.identidad(Rol::Persona).map_err(|mut i| {
-            NOMBRE.clone_into(&mut i.comando);
-            i
-        })?;
+        let u = plataforma
+            .identidad(Rol::Persona)
+            .map_err(|i| i.renombrado(NOMBRE))?;
         return asignable(&u, personas, proveedor)
             .map(Quien::Persona)
             .map_err(|n| n.informe(&u));
@@ -393,10 +392,7 @@ pub fn personas_de_base(g: &Git, dir: &Path) -> Paso<Personas> {
         return Err(falta());
     }
     let texto = git::estado::leer_blob(g, dir, NOMBRE, config::BASE, RUTA_PERSONAS)?;
-    Personas::leer(&texto).map_err(|mut i| {
-        NOMBRE.clone_into(&mut i.comando);
-        i
-    })
+    Personas::leer(&texto).map_err(|i| i.renombrado(NOMBRE))
 }
 
 /// La clave `plataforma` de la configuracion de la base, si la hay. Sin
@@ -406,10 +402,7 @@ pub(crate) fn clave_plataforma(g: &Git, dir: &Path) -> Paso<Option<(&'static str
     match config::de_base(g, dir) {
         Ok(c) => Ok(c.plataforma.map(|p| (p.proveedor.nombre(), p.api))),
         Err(i) if matches!(i.valor("motivo"), Some("sin-base" | "sin-config")) => Ok(None),
-        Err(mut i) => {
-            NOMBRE.clone_into(&mut i.comando);
-            Err(i)
-        }
+        Err(i) => Err(i.renombrado(NOMBRE)),
     }
 }
 
@@ -466,10 +459,7 @@ pub fn destino_de(g: &Git, dir: &Path) -> Paso<Destino> {
 
 fn destino_de_url(g: &Git, dir: &Path, url: &str) -> Paso<Destino> {
     let clave = clave_plataforma(g, dir)?;
-    detectar(url, clave.as_ref().map(|(p, a)| (*p, a.as_str()))).map_err(|mut i| {
-        NOMBRE.clone_into(&mut i.comando);
-        i
-    })
+    detectar(url, clave.as_ref().map(|(p, a)| (*p, a.as_str()))).map_err(|i| i.renombrado(NOMBRE))
 }
 
 /// El adaptador de `destino` con `credenciales` y la lista de `personas`.
diff --git a/crates/tc2/src/importar/mod.rs b/crates/tc2/src/importar/mod.rs
index 908ffa1..8756787 100644
--- a/crates/tc2/src/importar/mod.rs
+++ b/crates/tc2/src/importar/mod.rs
@@ -318,8 +318,8 @@ fn importar_en(
     // Las ramas `*/task-*` una vez, antes de la transaccion (F2-4b).
     let ocupados = match git::ids_con_rama(g, dir, NOMBRE) {
         Ok(x) => x,
-        Err(mut i) => {
-            NOMBRE.clone_into(&mut i.comando);
+        Err(i) => {
+            let mut i = i.renombrado(NOMBRE);
             if i.resultado == Resultado::Sinred {
                 i = i.con("pendiente", "no");
             }
@@ -336,8 +336,7 @@ fn importar_en(
     let personas = crate::roadmap::personas(g, dir);
     let generar = crate::roadmap::generador(&personas);
     let c = estado::Contexto::nuevo(g, dir, catalogo, Some(&generar));
-    let mut i = estado::transaccion(&c, &op);
-    NOMBRE.clone_into(&mut i.comando);
+    let mut i = estado::transaccion(&c, &op).renombrado(NOMBRE);
     alta::referencia_a_uso(&mut i);
     if i.resultado.es_exito()
         && let Some(p) = op.plan()
@@ -379,10 +378,7 @@ fn simular(g: &git::Git, dir: &Path, op: &Importar, parecidas: &mut Vec<Parecida
         // Sin rama de estado todavia: el estado vacio (el primer ID es el
         // siguiente a las ramas de tarea).
         Err(i) if i.valor("motivo") == Some("sin-rama-de-estado") => estado::Vista::vacia(g, dir),
-        Err(mut i) => {
-            NOMBRE.clone_into(&mut i.comando);
-            return i;
-        }
+        Err(i) => return i.renombrado(NOMBRE),
     };
     match op.aplicar(&vista) {
         Ok(cambios) => {
diff --git a/crates/tc2/src/init/inventario.rs b/crates/tc2/src/init/inventario.rs
index f219908..f6b77d5 100644
--- a/crates/tc2/src/init/inventario.rs
+++ b/crates/tc2/src/init/inventario.rs
@@ -8,7 +8,6 @@ use crate::config::{self, Motivo};
 use crate::contrato::{Informe, Resultado};
 use crate::estado::{self, CARPETA, Previsto};
 use crate::git::estado::{dir_comun, hay_remoto, url_origin};
-use crate::git::rama::renombrar;
 use crate::git::{
     FalloRemoto, REMOTO, Subcomando, clasificar_fallo_remoto, commit_de, correr, exigir,
     localizar_principal, worktrees,
@@ -64,7 +63,7 @@ fn denegada(f: FalloRemoto, detalle: &str) -> Informe {
 
 pub(super) fn plan(c: &Contexto<'_>, aplicar: bool) -> Result<(Vec<Accion>, Conexion), Informe> {
     let g = c.git;
-    let principal = localizar_principal(g, c.dir).map_err(|i| renombrar(i, NOMBRE))?;
+    let principal = localizar_principal(g, c.dir).map_err(|i| i.renombrado(NOMBRE))?;
     let mut v = Vec::new();
 
     // Configuracion: la 0.16 o una que no vale no se pisan (C4).
@@ -128,7 +127,7 @@ pub(super) fn plan(c: &Contexto<'_>, aplicar: bool) -> Result<(Vec<Accion>, Cone
     });
 
     // La rama de estado y el remoto: lo que se lee aqui decide si hay red.
-    let previsto = estado::previsto(g, &principal).map_err(|i| renombrar(i, NOMBRE))?;
+    let previsto = estado::previsto(g, &principal).map_err(|i| i.renombrado(NOMBRE))?;
     match &previsto {
         Previsto::SinRed(d) => return Err(sinred(d)),
         Previsto::Denegada(f, d) => return Err(denegada(*f, d)),
diff --git a/crates/tc2/src/lib.rs b/crates/tc2/src/lib.rs
index b7aee49..fd287f0 100644
--- a/crates/tc2/src/lib.rs
+++ b/crates/tc2/src/lib.rs
@@ -721,8 +721,8 @@ fn orden_new(args: &[String], parecidas: &mut Vec<alta::Parecida>) -> Informe {
     // nuevo queda por encima de todas (F2-4b). Sin red no se reserva nada.
     let ocupados = match git::ids_con_rama(&g, &dir, alta::NOMBRE) {
         Ok(o) => o,
-        Err(mut i) => {
-            alta::NOMBRE.clone_into(&mut i.comando);
+        Err(i) => {
+            let mut i = i.renombrado(alta::NOMBRE);
             if i.resultado == Resultado::Sinred {
                 i = i.con("pendiente", "no");
             }
@@ -736,8 +736,7 @@ fn orden_new(args: &[String], parecidas: &mut Vec<alta::Parecida>) -> Informe {
     let personas = roadmap::personas(&g, &dir);
     let generar = roadmap::generador(&personas);
     let c = estado::Contexto::nuevo(&g, &dir, &catalogo, Some(&generar));
-    let mut i = estado::transaccion(&c, &op);
-    alta::NOMBRE.clone_into(&mut i.comando);
+    let mut i = estado::transaccion(&c, &op).renombrado(alta::NOMBRE);
     alta::referencia_a_uso(&mut i);
     if i.resultado == Resultado::Ok
         && let (Some(id), Some(rama)) = (op.id(), op.rama())
diff --git a/crates/tc2/src/plan/mod.rs b/crates/tc2/src/plan/mod.rs
index 98304b1..cb8e3b2 100644
--- a/crates/tc2/src/plan/mod.rs
+++ b/crates/tc2/src/plan/mod.rs
@@ -203,10 +203,7 @@ pub fn orden_approve(args: &[String], e: &Entorno<'_>) -> Informe {
         None => aprobar_en(e, id),
         Some(f) => match leer_fichero(&e.dir.join(f)) {
             Ok(c) => pedir_cambios_en(e, id, &c),
-            Err(mut i) => {
-                aprobar::NOMBRE.clone_into(&mut i.comando);
-                i
-            }
+            Err(i) => i.renombrado(aprobar::NOMBRE),
         },
     }
 }
diff --git a/crates/tc2/src/plataforma/conexion.rs b/crates/tc2/src/plataforma/conexion.rs
index c64b2d9..2d5f315 100644
--- a/crates/tc2/src/plataforma/conexion.rs
+++ b/crates/tc2/src/plataforma/conexion.rs
@@ -234,10 +234,7 @@ impl Conexion {
 
     /// La identidad de persona (`persona`) tiene que estar en la lista.
     pub fn exigir_persona(&self, op: &str, persona: Paso<Usuario>) -> Paso<()> {
-        let u = persona.map_err(|mut i| {
-            op.clone_into(&mut i.comando);
-            i
-        })?;
+        let u = persona.map_err(|i| i.renombrado(op))?;
         if u.es_persona(&self.personas) {
             Ok(())
         } else {
diff --git a/crates/tc2/src/plataforma/entorno_git.rs b/crates/tc2/src/plataforma/entorno_git.rs
index 171a59a..a7fc826 100644
--- a/crates/tc2/src/plataforma/entorno_git.rs
+++ b/crates/tc2/src/plataforma/entorno_git.rs
@@ -10,7 +10,7 @@
 //! `GIT_AUTHOR_*`/`GIT_COMMITTER_*`. Ni el registro del puerto `Git` ni los
 //! argumentos de los hijos de git (`git-remote-https`) lo ven.
 //!
-//! Quien llama compone el puerto con [`crate::git::Git::con_entorno_extra`]
+//! Quien llama compone el puerto con [`crate::git::Git::con_entorno`]
 //! o [`crate::git::Git::derivado`]: la capa `git` no depende de
 //! `plataforma`. `review` (F6-2) lo pide al adaptador con
 //! [`super::Plataforma::entorno_push`], que lo arma con [`entorno_push`].
@@ -71,7 +71,7 @@ fn usuario(p: Proveedor) -> &'static str {
 /// con `token` y, si se da, firme como `autor` (`review` solo empuja: sin
 /// autor, los commits siguen con la identidad local). La cabecera es un
 /// lote de una entrada de `GIT_CONFIG_*` numerado desde 0:
-/// [`crate::git::Git::con_entorno_extra`] lo renumera tras las entradas que
+/// [`crate::git::Git::con_entorno`] lo renumera tras las entradas que
 /// ya tengan el puerto y el proceso, sin pisarlas. Pasadas a otro `Command`
 /// a mano, ocupan la entrada 0.
 pub fn entorno_git(
diff --git a/crates/tc2/src/plataforma/gitlab.rs b/crates/tc2/src/plataforma/gitlab.rs
index a3f35ab..7bbd2d6 100644
--- a/crates/tc2/src/plataforma/gitlab.rs
+++ b/crates/tc2/src/plataforma/gitlab.rs
@@ -1124,10 +1124,7 @@ impl GitLab {
         let ajustes_bien = proyecto.merge_method.as_deref() == Some("merge")
             && proyecto.only_allow_merge_if_pipeline_succeeds == Some(true);
         let premium = matches!(
-            self.leer_plan(rol).map_err(|mut i| {
-                op.clone_into(&mut i.comando);
-                i
-            })?,
+            self.leer_plan(rol).map_err(|i| i.renombrado(op))?,
             PlanObservado::GitLab(Some(t)) if t >= TierGitLab::Premium
         );
         let con_aprobacion = premium && {
diff --git a/crates/tc2/src/plataforma/mod.rs b/crates/tc2/src/plataforma/mod.rs
index 7c6d2c9..f962b56 100644
--- a/crates/tc2/src/plataforma/mod.rs
+++ b/crates/tc2/src/plataforma/mod.rs
@@ -383,8 +383,8 @@ pub(crate) fn aplicar_en_lote(
         match crear(p, &mut escrito) {
             Ok(Creada::Nueva) => aplicadas.push(p.nombre_completo()),
             Ok(Creada::YaExistia) => existentes.push(p.nombre_completo()),
-            Err(mut i) => {
-                puertas::APLICAR_PUERTAS.clone_into(&mut i.comando);
+            Err(i) => {
+                let mut i = i.renombrado(puertas::APLICAR_PUERTAS);
                 let resto = faltan[k..].iter().map(|p| p.nombre_completo()).collect();
                 i = i.con_lista("aplicadas", aplicadas);
                 if escrito {
diff --git a/crates/tc2/src/roadmap/mod.rs b/crates/tc2/src/roadmap/mod.rs
index adad6e8..4c2f7e7 100644
--- a/crates/tc2/src/roadmap/mod.rs
+++ b/crates/tc2/src/roadmap/mod.rs
@@ -295,14 +295,9 @@ pub fn orden(args: &[String], json: bool, idioma: Idioma, catalogo: Catalogo<'_>
     s
 }
 
-fn renombrado(mut i: Informe) -> Informe {
-    NOMBRE.clone_into(&mut i.comando);
-    i
-}
-
 /// La situacion del estado recien traido (F3-5b), su commit y su frescura.
 fn situacion_en(g: &Git, dir: &Path, ahora: u64) -> Result<(Situacion, String, Frescura), Informe> {
-    let (vista, frescura) = estado::leer_fresco(g, dir, ahora).map_err(renombrado)?;
+    let (vista, frescura) = estado::leer_fresco(g, dir, ahora).map_err(|i| i.renombrado(NOMBRE))?;
     let commit = vista.commit().map(corto).unwrap_or_default();
     let s = situacion::calcular(&vista).map_err(|f| f.informe(NOMBRE))?;
     Ok((s, commit, frescura))
@@ -384,7 +379,7 @@ fn comparar(g: &Git, dir: &Path, ahora: u64) -> (Informe, Option<Frescura>) {
 
 /// `tareas/` montada (la carpeta del worktree de la rama de estado).
 fn carpeta_montada(g: &Git, dir: &Path) -> Result<Option<PathBuf>, Informe> {
-    let principal = localizar_principal(g, dir).map_err(renombrado)?;
+    let principal = localizar_principal(g, dir).map_err(|i| i.renombrado(NOMBRE))?;
     Ok(worktrees(g, &principal, NOMBRE)?
         .into_iter()
         .find(|w| w.rama.as_deref() == Some(RAMA) && w.ruta.exists())
@@ -493,15 +488,15 @@ fn restaurar_indice(g: &Git, carpeta: &Path, p: &Preparado) -> Result<(), Inform
 pub fn escribir_en(g: &Git, dir: &Path, catalogo: Catalogo<'_>) -> Informe {
     let carpeta = match carpeta_montada(g, dir) {
         Ok(c) => c,
-        Err(i) => return renombrado(i),
+        Err(i) => return i.renombrado(NOMBRE),
     };
     let lectura = match carpeta.as_deref().map(|c| editado_en(g, c)).transpose() {
         Ok(l) => l.unwrap_or(Lectura::Limpia),
-        Err(i) => return renombrado(i),
+        Err(i) => return i.renombrado(NOMBRE),
     };
     let remoto = match crate::git::estado::hay_remoto(g, dir, NOMBRE) {
         Ok(r) => r,
-        Err(i) => return renombrado(i),
+        Err(i) => return i.renombrado(NOMBRE),
     };
     let (personas, mut avisos) = personas_con_avisos(g, dir);
     let mut preparado = None;
@@ -511,7 +506,7 @@ pub fn escribir_en(g: &Git, dir: &Path, catalogo: Catalogo<'_>) -> Informe {
             if !remoto {
                 match preparar(g, c) {
                     Ok(p) => preparado = Some(p),
-                    Err(i) => return renombrado(i),
+                    Err(i) => return i.renombrado(NOMBRE),
                 }
             }
             editada = true;
@@ -525,12 +520,12 @@ pub fn escribir_en(g: &Git, dir: &Path, catalogo: Catalogo<'_>) -> Informe {
     };
     let generar = generador(&personas);
     let c = estado::Contexto::nuevo(g, dir, catalogo, Some(&generar));
-    let mut i = renombrado(estado::transaccion(&c, &op));
+    let mut i = estado::transaccion(&c, &op).renombrado(NOMBRE);
     if let (Some(p), Some(carpeta)) = (&preparado, carpeta.as_deref())
         && i.resultado != Resultado::Ok
         && let Err(e) = restaurar_indice(g, carpeta, p)
     {
-        return renombrado(e);
+        return e.renombrado(NOMBRE);
     }
     if editada
         && i.resultado == Resultado::Ok
diff --git a/crates/tc2/src/seleccion/orden.rs b/crates/tc2/src/seleccion/orden.rs
index 9d1163d..17a5386 100644
--- a/crates/tc2/src/seleccion/orden.rs
+++ b/crates/tc2/src/seleccion/orden.rs
@@ -575,10 +575,7 @@ fn paso_seleccion(a: &[String], e: &Entorno<'_>) -> Result<Informe, Informe> {
             tarea_de_fichero(&texto).map_err(|x| error(f, x))?
         }
         (None, Some(id)) => {
-            let v = crate::estado::leer(e.git, e.dir).map_err(|mut i| {
-                SELECCION.clone_into(&mut i.comando);
-                i
-            })?;
+            let v = crate::estado::leer(e.git, e.dir).map_err(|i| i.renombrado(SELECCION))?;
             crate::estado::tarea_de(&v, id).map_err(|f| f.informe(SELECCION))?
         }
         (None, None) => return Err(uso_seleccion("sin-tarea")),
diff --git a/crates/tc2/src/siguiente.rs b/crates/tc2/src/siguiente.rs
index eeb0068..9ecd244 100644
--- a/crates/tc2/src/siguiente.rs
+++ b/crates/tc2/src/siguiente.rs
@@ -66,10 +66,7 @@ pub fn siguiente_en(g: &Git, dir: &Path) -> Informe {
 fn siguiente(g: &Git, dir: &Path, ahora: u64) -> (Informe, Option<Mensaje>) {
     let (vista, frescura) = match estado::leer_fresco(g, dir, ahora) {
         Ok(v) => v,
-        Err(mut i) => {
-            NOMBRE.clone_into(&mut i.comando);
-            return (i, None);
-        }
+        Err(i) => return (i.renombrado(NOMBRE), None),
     };
     let aviso = frescura.aviso(ahora);
     let commit = vista.commit().map(corto).unwrap_or_default();
diff --git a/crates/tc2/src/tablero.rs b/crates/tc2/src/tablero.rs
index f871030..7ef22ea 100644
--- a/crates/tc2/src/tablero.rs
+++ b/crates/tc2/src/tablero.rs
@@ -425,14 +425,11 @@ struct Leido {
 /// estado (F3-5b), con los avisos de personas. Sin rama de estado,
 /// `rechazada motivo=sin-rama-de-estado`.
 fn tablero_en(g: &Git, dir: &Path, op: &str, con_local: bool) -> Result<Leido, Informe> {
-    let renombrar = |mut i: Informe| {
-        op.clone_into(&mut i.comando);
-        i
-    };
     let ahora = crate::identidad::ahora();
-    let (vista, frescura) = estado::leer_fresco(g, dir, ahora).map_err(renombrar)?;
+    let (vista, frescura) =
+        estado::leer_fresco(g, dir, ahora).map_err(|i: Informe| i.renombrado(op))?;
     let local = if con_local {
-        Some(estado::local_de(g, &vista).map_err(renombrar)?)
+        Some(estado::local_de(g, &vista).map_err(|i: Informe| i.renombrado(op))?)
     } else {
         None
     };
````

## Excluido del diff (4 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-154/tarea.md                                                     | 42 ------------------------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-154/planificacion/brainstorm/peticion-plan-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-154/planificacion/plan-final.md                 | 20 ++++++++++++++++++--
 tareas/02-en-curso/TASK-154/tarea.md                                                      | 95 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 4 files changed, 113 insertions(+), 44 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/identidades.rs"
````

````
crates/tc2/tests/identidades.rs | 6 +++---
 1 file changed, 3 insertions(+), 3 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `renombrado` (crates/tc2/src/contrato.rs:139) ~ `renombrado` (crates/tc2/src/estado/montaje.rs:63), `renombrado` (crates/tc2/src/estado/transaccion.rs:212), `renombrado` (crates/tc2/src/roadmap/mod.rs:298)
- `repartir` (crates/tc2/src/estado/frescura.rs:75) ~ `repartir` (crates/tc2/src/git/guardar.rs:129), `repartir` (crates/tc2/src/hallazgos/ronda.rs:299)
- `salida` (crates/tc2/src/git/puerto.rs:554) ~ `salida` (crates/tc2/src/contrato.rs:224), `salida` (crates/tc2/src/doctor/entorno.rs:113), `salida` (crates/tc2/src/doctor/mod.rs:341) y 3 mas
- `texto_de` (crates/tc2/src/git/puerto.rs:564) ~ `texto_de` (crates/tc2/src/plataforma/personas.rs:267), `texto_de` (crates/tc2/tests/inyeccion.rs:58)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `con_entorno` (crates/tc2/src/git/puerto.rs:307) ~ `con_entorno_extra` (crates/tc2/src/git/puerto.rs:313): 100 %

