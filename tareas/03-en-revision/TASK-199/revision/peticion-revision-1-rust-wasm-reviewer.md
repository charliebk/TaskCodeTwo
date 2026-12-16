# Peticion de revision — TASK-199 (ronda 1)

- Tarea: TASK-199 — tc2 actualizar: push en verde y esperando motivo=pr (parte b de TASK-064c)
- Rama revisada: feature/task-199-tc2-actualizar-push-en-verde-y-esperando
- Rama base: develop
- Commit revisado (HEAD): 147bfdc9e9fa2c2808e4db65f6350fed85bf1797
- Fecha: 2026-12-16
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-199 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-199/tarea.md
- tareas/03-en-revision/TASK-199/planificacion/
- crates/tc2/src/i18n/catalogo/actualizar.rs
- crates/tc2/src/migrar.rs
- crates/tc2/src/migrar/aplicar.rs
- crates/tc2/tests/actualizar_proyecto.rs

## Commits a revisar (git log develop..HEAD)

````
147bfdc9 chore(TASK-199): resultado y autorrevision
f9eaa59f feat(TASK-199): fuera sin-aplicar y el ensayo en docs y ayuda
17ed2260 feat(TASK-199): migracion terminada reintenta el push que falta
19fc9891 feat(TASK-199): verde publica las dos ramas y sale esperando motivo=pr
c22c522b test(TASK-199): remoto bare en repo_aplicable y criterio rojo sin publicar
0037098b chore(TASK-199): tarea en curso
````

## Diff de tu dominio (4 fichero(s) de 6; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/i18n/catalogo/actualizar.rs b/crates/tc2/src/i18n/catalogo/actualizar.rs
index 09f7ccd1..510ab978 100644
--- a/crates/tc2/src/i18n/catalogo/actualizar.rs
+++ b/crates/tc2/src/i18n/catalogo/actualizar.rs
@@ -39,8 +39,8 @@ crate::i18n::textos! {
         en: "this tc2 speaks protocol {protocolo} and {rango} is required; it was installed by {gestor}: motivo=protocolo-incompatible arreglo=\"update tc2 with {gestor}\"",
     }
     USO_ACTUALIZAR {
-        es: "uso: actualizar --simular [--inventario <fichero>] [--config <fichero>] [--json] (plan de migracion del proyecto de la 0.16 a la 2.0, sin tocar nada; --config da los valores de la config de la 2.0 que la 0.16 no tiene) | actualizar --plan <hash> [--inventario <fichero>] [--config <fichero>] [--json] (comprueba que el plan sigue siendo el de --simular y que nada lo bloquea; todavia no lo aplica) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]",
-        en: "usage: actualizar --simular [--inventario <file>] [--config <file>] [--json] (migration plan of the project from 0.16 to 2.0, without touching anything; --config gives the 2.0 config values that 0.16 lacks) | actualizar --plan <hash> [--inventario <file>] [--config <file>] [--json] (checks that the plan is still the one from --simular and that nothing blocks it; it does not apply it yet) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]",
+        es: "uso: actualizar --simular [--inventario <fichero>] [--config <fichero>] [--json] (plan de migracion del proyecto de la 0.16 a la 2.0, sin tocar nada; --config da los valores de la config de la 2.0 que la 0.16 no tiene) | actualizar --plan <hash> [--inventario <fichero>] [--config <fichero>] [--json] (aplica el plan si sigue siendo el de --simular y nada lo bloquea, y publica sus ramas para abrir el PR) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]",
+        en: "usage: actualizar --simular [--inventario <file>] [--config <file>] [--json] (migration plan of the project from 0.16 to 2.0, without touching anything; --config gives the 2.0 config values that 0.16 lacks) | actualizar --plan <hash> [--inventario <file>] [--config <file>] [--json] (applies the plan if it is still the one from --simular and nothing blocks it, and publishes its branches to open the PR) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]",
     }
     INVENTARIO_INVALIDO {
         es: "el inventario de lo hecho a mano no vale: {error}",
@@ -126,9 +126,17 @@ crate::i18n::textos! {
         es: "{n} practicas hechas a mano no tienen sitio en la 2.0 (las lineas de arriba); resuelvelas y vuelve a simular",
         en: "{n} hand-made practices have no place in 2.0 (the lines above); resolve them and simulate again",
     }
-    SIN_APLICAR {
-        es: "el plan es valido, pero esta version todavia no aplica la migracion; no se ha cambiado nada",
-        en: "the plan is valid, but this version does not apply the migration yet; nothing was changed",
+    ESPERANDO_PR {
+        es: "la migracion esta puesta y publicada en {estado} y {rama}; falta abrir el PR de {rama} a {base} y mergearlo: gh pr create --base {base} --head {rama} (GitHub) o glab mr create --target-branch {base} --source-branch {rama} (GitLab)",
+        en: "the migration is in place and published on {estado} and {rama}; the PR from {rama} to {base} still has to be opened and merged: gh pr create --base {base} --head {rama} (GitHub) or glab mr create --target-branch {base} --source-branch {rama} (GitLab)",
+    }
+    PUBLICACION_A_MEDIAS {
+        es: "push: {ultimo}; {que_hacer}. La migracion queda puesta (el marcador dice completa): repite --plan para reintentar el push",
+        en: "push failed: {ultimo}; {que_hacer}. The migration stays in place (the marker says complete): run --plan again to retry the push",
+    }
+    SIN_REMOTO {
+        es: "el repo no tiene remoto origin: la migracion publica sus ramas para abrir el PR; anade origin y repite --plan (no se ha cambiado nada)",
+        en: "the repo has no origin remote: the migration publishes its branches to open the PR; add origin and run --plan again (nothing was changed)",
     }
     CRITERIO_ROJO {
         es: "la migracion no pasa el criterio de salida (ADR F1-12 punto 4): {problemas}. Se ha deshecho entera y no se ha publicado nada",
@@ -195,8 +203,8 @@ crate::i18n::textos! {
         en: "{fichero}:{desde}-{hasta} does not contain \"{texto}\"",
     }
     QUE_ACTUALIZAR {
-        es: "Con --simular, dice que cambiaria al pasar el proyecto de la 0.16 a la 2.0; con --plan, comprueba que ese plan se puede aplicar; con --cli, actualiza el propio tc2 a la ultima version o a la indicada.",
-        en: "With --simular, tells what would change when moving the project from 0.16 to 2.0; with --plan, checks that the plan can be applied; with --cli, updates tc2 itself to the latest or to the given version.",
+        es: "Con --simular, dice que cambiaria al pasar el proyecto de la 0.16 a la 2.0; con --plan, aplica ese plan y publica sus ramas para abrir el PR; con --cli, actualiza el propio tc2 a la ultima version o a la indicada.",
+        en: "With --simular, tells what would change when moving the project from 0.16 to 2.0; with --plan, applies that plan and publishes its branches to open the PR; with --cli, updates tc2 itself to the latest or to the given version.",
     }
     GESTIONADO_POR_PLUGIN {
         es: "este tc2 es el del plugin ({ruta}) y lo actualiza el plugin: motivo=gestionado-por-plugin arreglo=\"actualiza el plugin taskcodetwo con /plugin en Claude Code\"",
diff --git a/crates/tc2/src/migrar.rs b/crates/tc2/src/migrar.rs
index a8a62699..10f0df7f 100644
--- a/crates/tc2/src/migrar.rs
+++ b/crates/tc2/src/migrar.rs
@@ -837,8 +837,9 @@ struct Aplicacion {
 /// taparia, MEN-4 de F9-1); el cerrojo del clon, sin esperar (`cerrojo`); y
 /// el marcador, leido ya con el cerrojo tomado y [`aplicar::clasificar`]
 /// (TASK-187e): uno reanudable viaja en la [`Aplicacion`]; uno de una
-/// migracion terminada sale `sin-cambios motivo=terminada` sin tocar nada;
-/// otro se deshace y sale `rechazada motivo=no-reanudable` (el `Err` es la
+/// migracion terminada solo reintenta el push ([`aplicar::reintentar`],
+/// TASK-199) y sale `sin-cambios motivo=terminada` si no queda nada que
+/// publicar; otro se deshace y sale `rechazada motivo=no-reanudable` (el `Err` es la
 /// salida de la orden).
 fn preparar_aplicacion(g: &Git, dir: &Path) -> Result<Aplicacion, Informe> {
     let principal = git::localizar_principal(g, dir).map_err(|i| i.renombrado(NOMBRE))?;
@@ -865,11 +866,8 @@ fn preparar_aplicacion(g: &Git, dir: &Path) -> Result<Aplicacion, Informe> {
         None => None,
         Some(m) => match aplicar::clasificar(g, &principal, m)? {
             aplicar::Previo::Reanudable(m, h) => Some((m, h)),
-            aplicar::Previo::Terminada => {
-                let ruta = marcador::ruta(&comun).display().to_string();
-                return Err(Informe::nuevo(NOMBRE, Resultado::SinCambios)
-                    .con("motivo", "terminada")
-                    .diagnostico(crate::i18n::Mensaje::nuevo(&txt::TERMINADA).con("ruta", ruta)));
+            aplicar::Previo::Terminada(m) => {
+                return Err(aplicar::reintentar(g, &principal, &comun, &m));
             }
             aplicar::Previo::NoReanudable(m) => {
                 return Err(aplicar::deshacer_no_reanudable(g, &principal, &comun, &m));
@@ -886,11 +884,11 @@ fn preparar_aplicacion(g: &Git, dir: &Path) -> Result<Aplicacion, Informe> {
 
 /// `--plan <hash>` con el plan ya calculado y el cerrojo tomado. Un rechazo
 /// de [`aplicar::validar`] lleva delante las lineas de sus causas y no
-/// escribe nada; si nada lo impide, [`aplicar::ejecutar`] escribe hasta
-/// `fijar`, cambia y monta, y lo deshace (el ensayo de TASK-187c y 187d),
-/// y sale `rechazada motivo=sin-aplicar` (3), porque esta version aun no
-/// aplica (decision de Carlos: que un script no lo tome por un exito). Con
-/// una migracion a medias, el hash tiene que ser el del marcador y
+/// escribe nada; sin `origin`, `rechazada motivo=sin-remoto` (3), tampoco
+/// sin escribir nada (decision de Carlos en TASK-199). Si nada lo impide,
+/// [`aplicar::ejecutar`] escribe hasta `fijar`, cambia y monta, evalua el
+/// criterio y publica las dos ramas: `esperando motivo=pr` (7). Con una
+/// migracion a medias, el hash tiene que ser el del marcador y
 /// [`aplicar::reanudar`] sigue desde `fijar`, con `reanudada=si`
 /// (TASK-187e). Ya en formato 2 no hay nada que aplicar.
 fn orden_plan(
@@ -909,35 +907,43 @@ fn orden_plan(
                 .con("plan", plan.hash()),
         )
     } else {
-        let aplicado = aplicar::validar(plan, esperado).and_then(|()| match &a.reanudable {
-            None => aplicar::ejecutar(g, &a.principal, &a.comun, &a.cerrojo, plan),
-            Some((m, _)) if m.plan != esperado => Err(Informe::nuevo(NOMBRE, Resultado::Rechazada)
-                .con("motivo", "plan-distinto")
-                .con("plan", m.plan.as_str())
-                .con("esperado", esperado)
-                .diagnostico(
-                    crate::i18n::Mensaje::nuevo(&txt::PLAN_DISTINTO).con("esperado", esperado),
-                )),
-            Some((m, h)) => aplicar::reanudar(g, &a.principal, &a.comun, &a.cerrojo, m, h),
-        });
+        let aplicado = aplicar::validar(plan, esperado)
+            .and_then(|()| con_remoto(g, &a.principal))
+            .and_then(|()| match &a.reanudable {
+                None => aplicar::ejecutar(g, &a.principal, &a.comun, &a.cerrojo, plan),
+                Some((m, _)) if m.plan != esperado => {
+                    Err(Informe::nuevo(NOMBRE, Resultado::Rechazada)
+                        .con("motivo", "plan-distinto")
+                        .con("plan", m.plan.as_str())
+                        .con("esperado", esperado)
+                        .diagnostico(
+                            crate::i18n::Mensaje::nuevo(&txt::PLAN_DISTINTO)
+                                .con("esperado", esperado),
+                        ))
+                }
+                Some((m, h)) => aplicar::reanudar(g, &a.principal, &a.comun, &a.cerrojo, m, h),
+            });
         match aplicado {
             Err(i) => (aplicar::causas(plan, &i), i),
-            Ok(()) => {
-                let i = Informe::nuevo(NOMBRE, Resultado::Rechazada)
-                    .con("motivo", "sin-aplicar")
-                    .con("plan", plan.hash());
-                let i = if a.reanudable.is_some() {
-                    i.con("reanudada", "si")
-                } else {
-                    i
-                };
-                (Vec::new(), i.diagnostico(&txt::SIN_APLICAR))
-            }
+            Ok(i) if a.reanudable.is_some() => (Vec::new(), i.con("reanudada", "si")),
+            Ok(i) => (Vec::new(), i),
         }
     };
     con_acciones(&causas, fin.salida_en(json, idioma), json)
 }
 
+/// `rechazada motivo=sin-remoto` si el clon no tiene `origin` (sin hablar
+/// con el remoto): la migracion publica sus ramas.
+fn con_remoto(g: &Git, principal: &Path) -> Result<(), Informe> {
+    if git::estado::hay_remoto(g, principal, NOMBRE)? {
+        Ok(())
+    } else {
+        Err(Informe::nuevo(NOMBRE, Resultado::Rechazada)
+            .con("motivo", "sin-remoto")
+            .diagnostico(&txt::SIN_REMOTO))
+    }
+}
+
 /// Lo que `actualizar` sin `--cli` hace: este modulo; con `--cli`, la
 /// autoactualizacion.
 pub fn es_de_proyecto(args: &[String]) -> bool {
diff --git a/crates/tc2/src/migrar/aplicar.rs b/crates/tc2/src/migrar/aplicar.rs
index b5261f02..f25275de 100644
--- a/crates/tc2/src/migrar/aplicar.rs
+++ b/crates/tc2/src/migrar/aplicar.rs
@@ -1,12 +1,13 @@
 //! `tc2 actualizar --plan <hash>` (F9-2, TASK-187b y TASK-187c; ADR F1-12
 //! punto 4): aplica solo el plan que la persona simulo. [`validar`] dice si
 //! se puede; [`ejecutar`] escribe el marcador, la historia y las ramas hasta
-//! `fijar`, cambia a `actualizar/formato-2` y monta `tareas/` (TASK-187d) y,
-//! mientras no haya criterio de salida, lo deshace entero con
-//! [`vuelta_atras`]: un ensayo que deja el repo como estaba (decisiones de
-//! Carlos en TASK-187c, 187d y 187e). Un marcador previo se [`clasificar`]:
-//! una migracion a medias que cuadra se [`reanudar`] desde `fijar`, sin
-//! volver a construir la historia (TASK-187e).
+//! `fijar`, cambia a `actualizar/formato-2` y monta `tareas/` (TASK-187d) y
+//! la cierra con el criterio de salida (TASK-064c): en rojo lo deshace
+//! entero con [`vuelta_atras`]; en verde marca el marcador `completa` y
+//! publica las dos ramas con [`publicar_ramas`] (TASK-199), y queda
+//! esperando el PR. Un marcador previo se [`clasificar`]: una migracion a
+//! medias que cuadra se [`reanudar`] desde `fijar`, sin volver a construir
+//! la historia (TASK-187e); una terminada solo [`reintentar`] el push.
 
 use std::path::Path;
 
@@ -16,7 +17,8 @@ use super::marcador::{self, Marcador};
 use super::{Accion, NOMBRE, Plan};
 use crate::contrato::{Informe, Resultado};
 use crate::estado::Cerrojo;
-use crate::git::{self, Git, RamaPropia, Subcomando};
+use crate::git::remoto::{informe_publicacion, publicar};
+use crate::git::{self, ESPERAS_PUSH, Git, RamaPropia, Subcomando};
 use crate::i18n::Mensaje;
 use crate::i18n::catalogo::actualizar as txt;
 
@@ -74,18 +76,19 @@ fn config_a_declarar(hash: String) -> Informe {
 /// Aplica `plan`, ya validado, con el `cerrojo` del clon tomado: marcador,
 /// historia ([`historia::construir`]), segunda escritura del marcador con
 /// los SHA de las ramas, [`historia::fijar`], el switch y el montaje
-/// ([`cambiar_y_montar`]) y, de momento, la vuelta atras entera. La cache
-/// de `git subtree` se borra tras `construir`, salga bien o mal (MEN-3 de
-/// TASK-186). Un fallo lanza la vuelta atras y sale con su
-/// informe y `vuelta-atras=hecha`, o `vuelta-atras=parada paso=<paso>` si la
-/// vuelta atras no pudo acabar (el marcador se queda).
+/// ([`cambiar_y_montar`]) y el [`cierre`]. La cache de `git subtree` se
+/// borra tras `construir`, salga bien o mal (MEN-3 de TASK-186). `Ok` es
+/// `esperando motivo=pr` (7); un fallo antes de publicar lanza la vuelta
+/// atras y sale con su informe y `vuelta-atras=hecha`, o
+/// `vuelta-atras=parada paso=<paso>` si la vuelta atras no pudo acabar (el
+/// marcador se queda).
 pub(super) fn ejecutar(
     g: &Git,
     principal: &Path,
     comun: &Path,
     cerrojo: &Cerrojo,
     plan: &Plan,
-) -> Result<(), Informe> {
+) -> Result<Informe, Informe> {
     // `validar` ya descarto los dos casos: sin commit no hay plan.
     let Some(config_2) = plan.config_2.as_deref() else {
         return Err(config_a_declarar(plan.hash()));
@@ -108,7 +111,7 @@ pub(super) fn ejecutar(
     };
     let hecho = hasta_fijar(g, principal, comun, plan, base, config_2, &mut m)
         .and_then(|()| cambiar_y_montar(g, principal, cerrojo, &m));
-    ensayo(g, principal, comun, &m, hecho)
+    cierre(g, principal, comun, &m, hecho)
 }
 
 /// Lo que dice un marcador previo, leido con el cerrojo tomado (TASK-187e).
@@ -117,20 +120,21 @@ pub(super) enum Previo {
     /// Una migracion a medias que cuadra con el repo: se sigue desde `fijar`
     /// con su historia.
     Reanudable(Marcador, Historia),
-    /// Una migracion que termino: nunca se deshace.
-    Terminada,
+    /// Una migracion que termino: nunca se deshace; solo se [`reintentar`]
+    /// el push.
+    Terminada(Marcador),
     /// Lo demas: se deshace al entrar.
     NoReanudable(Marcador),
 }
 
-/// Clasifica `m`: `Terminada` si el marcador lo dice (`completa`, decision
+/// Clasifica `m`: `Terminada` (con el marcador) si el marcador lo dice (`completa`, decision
 /// de Carlos en TASK-187e); `Reanudable` si tiene los dos SHA, cada rama
 /// propia falta o esta en el suyo y la historia releida con
 /// [`historia::raiz`] cuadra con su base (la raiz, no la punta); si no,
 /// `NoReanudable`.
 pub(super) fn clasificar(g: &Git, principal: &Path, m: Marcador) -> Result<Previo, Informe> {
     if m.completa {
-        return Ok(Previo::Terminada);
+        return Ok(Previo::Terminada(m));
     }
     let (Some(estado), Some(formato2)) = (m.estado.clone(), m.formato2.clone()) else {
         return Ok(Previo::NoReanudable(m));
@@ -163,10 +167,30 @@ pub(super) fn reanudar(
     cerrojo: &Cerrojo,
     m: &Marcador,
     h: &Historia,
-) -> Result<(), Informe> {
+) -> Result<Informe, Informe> {
     let hecho =
         historia::fijar(g, principal, h).and_then(|()| cambiar_y_montar(g, principal, cerrojo, m));
-    ensayo(g, principal, comun, m, hecho)
+    cierre(g, principal, comun, m, hecho)
+}
+
+/// Una migracion terminada (`m.completa`) en cada `--plan`: vuelve a
+/// publicar sus dos ramas con [`publicar_ramas`], que con la ref ya al dia
+/// no publica nada (corte entre los dos push, ADR F1-12). Las dos al dia, o
+/// sin SHA en el marcador: `sin-cambios motivo=terminada`; alguna publicada:
+/// [`esperando_pr`] con `reintento=si` (decision de Carlos en TASK-199); un
+/// push que falla: su informe con el marcador. Nunca deshace ni toca refs
+/// locales ni el marcador.
+pub(super) fn reintentar(g: &Git, principal: &Path, comun: &Path, m: &Marcador) -> Informe {
+    match publicar_marcador(g, principal, comun, m) {
+        Ok(true) => esperando_pr(m).con("reintento", "si"),
+        Ok(false) => Informe::nuevo(NOMBRE, Resultado::SinCambios)
+            .con("motivo", "terminada")
+            .diagnostico(
+                Mensaje::nuevo(&txt::TERMINADA)
+                    .con("ruta", marcador::ruta(comun).display().to_string()),
+            ),
+        Err(i) => i,
+    }
 }
 
 /// Un marcador que no se puede reanudar se deshace al entrar y la orden
@@ -183,30 +207,118 @@ pub(super) fn deshacer_no_reanudable(
         .diagnostico(&txt::NO_REANUDABLE);
     match vuelta_atras(g, principal, comun, m) {
         Ok(()) => i.con("vuelta-atras", "hecha"),
-        Err((paso, v)) => parada(Some(i), paso, v, comun),
+        Err((paso, v)) => parada(i, paso, v, comun),
     }
 }
 
-/// El final del ensayo: tras `hecho`, el criterio de salida ([`criterio`],
-/// TASK-064c) sobre la base y la rama de estado del marcador; en rojo es
-/// un fallo, `rechazada motivo=criterio` con sus claves. Despues, la vuelta
-/// atras entera, salga bien o mal (en verde, de momento, tambien: el push
-/// es de TASK-199); el fallo lleva `vuelta-atras=hecha` o la parada.
-fn ensayo(
+/// El final de la migracion: tras `hecho`, el criterio de salida
+/// ([`criterio`], TASK-064c) sobre la base y la rama de estado del
+/// marcador; en rojo es un fallo, `rechazada motivo=criterio` con sus
+/// claves. En verde, el marcador pasa a `completa` antes del primer push
+/// (ADR F1-12, corte entre los dos push: una migracion completa nunca se
+/// deshace) y se publican las dos ramas ([`publicar_ramas`]): `Ok` es
+/// [`esperando_pr`], con el clon en `actualizar/formato-2` y `tareas/`
+/// montada. Un fallo hasta escribir `completa` lanza la vuelta atras (lleva
+/// `vuelta-atras=hecha` o la parada); un push que falla, no: sale el
+/// informe de la publicacion con `marcador=<ruta>` y el siguiente `--plan`
+/// lo reintenta ([`reintentar`]).
+fn cierre(
     g: &Git,
     principal: &Path,
     comun: &Path,
     m: &Marcador,
     hecho: Result<(), Informe>,
-) -> Result<(), Informe> {
-    let hecho = hecho.and_then(|()| criterio(g, principal, m));
-    match (hecho, vuelta_atras(g, principal, comun, m)) {
-        (Ok(()), Ok(())) => Ok(()),
-        (Err(i), Ok(())) => Err(i.con("vuelta-atras", "hecha")),
-        (fallo, Err((paso, v))) => Err(parada(fallo.err(), paso, v, comun)),
+) -> Result<Informe, Informe> {
+    let terminado = hecho
+        .and_then(|()| criterio(g, principal, m))
+        .and_then(|()| {
+            let t = Marcador {
+                completa: true,
+                ..m.clone()
+            };
+            t.escribir(comun).map(|()| t)
+        });
+    match terminado {
+        Ok(t) => publicar_marcador(g, principal, comun, &t).map(|_| esperando_pr(&t)),
+        Err(i) => Err(match vuelta_atras(g, principal, comun, m) {
+            Ok(()) => i.con("vuelta-atras", "hecha"),
+            Err((paso, v)) => parada(i, paso, v, comun),
+        }),
     }
 }
 
+/// Las dos ramas de `m` con sus SHA, la de estado primero; sin los dos SHA
+/// (una migracion que no llego a `fijar`), ninguna.
+fn ramas_de(m: &Marcador) -> Option<[(&'static str, &str); 2]> {
+    Some([
+        (RamaPropia::Estado.nombre(), m.estado.as_deref()?),
+        (RamaPropia::Formato2.nombre(), m.formato2.as_deref()?),
+    ])
+}
+
+/// [`publicar_ramas`] con las ramas de `m`; el fallo lleva la ruta del
+/// marcador, que se queda. `true` si se publico algo nuevo.
+fn publicar_marcador(
+    g: &Git,
+    principal: &Path,
+    comun: &Path,
+    m: &Marcador,
+) -> Result<bool, Informe> {
+    let Some(ramas) = ramas_de(m) else {
+        return Ok(false);
+    };
+    publicar_ramas(g, principal, &ramas)
+        .map_err(|i| i.con("marcador", marcador::ruta(comun).display().to_string()))
+}
+
+/// Publica en `origin` cada `(rama, sha)` de `ramas`, en orden, como
+/// `<sha>:refs/heads/<rama>` (el SHA, no la punta local: se publica lo que
+/// evaluo el criterio), sin force y con [`ESPERAS_PUSH`]; para en la
+/// primera que no sale, con [`informe_publicacion`]. `true` si alguna se
+/// publico (`false`: todas estaban ya al dia).
+pub(super) fn publicar_ramas(
+    g: &Git,
+    principal: &Path,
+    ramas: &[(&str, &str)],
+) -> Result<bool, Informe> {
+    let mut nuevo = false;
+    for (rama, sha) in ramas {
+        let refspec = format!("{sha}:refs/heads/{rama}");
+        let p = publicar(g, principal, NOMBRE, &refspec, &ESPERAS_PUSH)?;
+        match p.resultado {
+            Resultado::Ok => nuevo = true,
+            Resultado::SinCambios => {}
+            _ => {
+                return Err(informe_publicacion(
+                    NOMBRE,
+                    p,
+                    ("rama", *rama),
+                    &txt::PUBLICACION_A_MEDIAS,
+                ));
+            }
+        }
+    }
+    Ok(nuevo)
+}
+
+/// `esperando motivo=pr` (7) con el hash del plan, `rama` y `base` del PR
+/// (la rama previa del marcador) y, en el diagnostico, las ordenes para
+/// abrirlo con `gh` y `glab` (decisiones de Carlos en TASK-199).
+fn esperando_pr(m: &Marcador) -> Informe {
+    let rama = RamaPropia::Formato2.nombre();
+    Informe::nuevo(NOMBRE, Resultado::Esperando)
+        .con("motivo", "pr")
+        .con("plan", m.plan.as_str())
+        .con("rama", rama)
+        .con("base", m.rama.as_str())
+        .diagnostico(
+            Mensaje::nuevo(&txt::ESPERANDO_PR)
+                .con("rama", rama)
+                .con("base", m.rama.as_str())
+                .con("estado", RamaPropia::Estado.nombre()),
+        )
+}
+
 /// [`criterio::evaluar`] sobre la base (`m.sha`) y la rama de estado del
 /// marcador, y su [`criterio::Criterio::exigir`]. Tras `fijar` el
 /// marcador siempre la tiene; sin ella, `error motivo=sin-rama-de-estado`
@@ -218,12 +330,11 @@ fn criterio(g: &Git, principal: &Path, m: &Marcador) -> Result<(), Informe> {
     criterio::evaluar(g, principal, &m.sha, estado)?.exigir()
 }
 
-/// La vuelta atras se paro en `paso` con `v`, tras el fallo `fallo` (o tras
-/// el ensayo, sin fallo): el informe del fallo, o el de `v`, con
-/// `vuelta-atras=parada`, el paso, la causa de la parada (su `motivo` o el
+/// La vuelta atras se paro en `paso` con `v`, tras el fallo `i`: el informe
+/// del fallo con `vuelta-atras=parada`, el paso, la causa de la parada (su `motivo` o el
 /// subcomando de git) y la ruta del marcador que queda; el diagnostico dice
 /// los dos errores y que deshacer a mano (IMP-2 y MEN-1 de la ronda 1).
-fn parada(fallo: Option<Informe>, paso: &str, v: Informe, comun: &Path) -> Informe {
+fn parada(i: Informe, paso: &str, v: Informe, comun: &Path) -> Informe {
     let ruta = marcador::ruta(comun).display().to_string();
     let causa = v
         .valor("motivo")
@@ -236,17 +347,11 @@ fn parada(fallo: Option<Informe>, paso: &str, v: Informe, comun: &Path) -> Infor
         Some(d) => diag.con_mensaje("parada", d.clone()),
         None => diag.con("parada", v.linea()),
     };
-    let (i, diag) = match fallo {
-        Some(i) => {
-            let d = match &i.diagnostico {
-                Some(d) => Mensaje::nuevo(&txt::TRAS_EL_FALLO)
-                    .con_mensaje("fallo", d.clone())
-                    .con_mensaje("resto", diag),
-                None => diag,
-            };
-            (i, d)
-        }
-        None => (v, diag),
+    let diag = match &i.diagnostico {
+        Some(d) => Mensaje::nuevo(&txt::TRAS_EL_FALLO)
+            .con_mensaje("fallo", d.clone())
+            .con_mensaje("resto", diag),
+        None => diag,
     };
     let i = i.con("vuelta-atras", "parada").con("paso", paso);
     let i = match causa {
@@ -563,8 +668,8 @@ mod tests {
 
     /// IMP-2 y MEN-1 de la ronda 1: con un fallo y la vuelta atras parada,
     /// el informe es el del fallo con el paso, la causa de la parada y el
-    /// marcador, y el diagnostico dice los dos errores y que deshacer; tras
-    /// el ensayo, el de la parada.
+    /// marcador, y el diagnostico dice los dos errores y que deshacer; sin
+    /// `motivo` en la parada, la causa es su subcomando de git.
     #[test]
     fn parada_con_su_causa() {
         let comun = Path::new("c");
@@ -582,7 +687,7 @@ mod tests {
         let v = Informe::nuevo(NOMBRE, Resultado::Rechazada)
             .con("motivo", "rama-movida")
             .diagnostico(movida.clone());
-        let i = parada(Some(fallo), "ramas", v.clone(), comun);
+        let i = parada(fallo.clone(), "ramas", v, comun);
         assert_eq!(i.resultado, Resultado::Error);
         assert_eq!(i.valor("vuelta-atras"), Some("parada"));
         assert_eq!(i.valor("paso"), Some("ramas"));
@@ -593,11 +698,8 @@ mod tests {
         for trozo in [texto(&original), texto(&movida), texto(&a_mano(&ruta))] {
             assert!(d.contains(&trozo), "{trozo}: {d}");
         }
-        let i = parada(None, "exclude", v, comun);
-        assert_eq!(i.resultado, Resultado::Rechazada);
-        assert_eq!(i.valor("causa"), Some("rama-movida"));
         let sin_motivo = Informe::nuevo(NOMBRE, Resultado::Error).con("git", "update-ref");
-        let i = parada(None, "ramas", sin_motivo, comun);
+        let i = parada(fallo, "ramas", sin_motivo, comun);
         assert_eq!(i.valor("causa"), Some("update-ref"));
     }
 
@@ -735,18 +837,43 @@ mod tests {
         }
     }
 
+    /// Un remoto bare vacio `<d>/remoto.git` como `origin` de `r`.
+    fn con_bare(d: &Path, r: &Path) -> std::path::PathBuf {
+        let bare = d.join("remoto.git");
+        sh(
+            d,
+            d,
+            &["init", "-q", "--bare", "-b", "develop", "remoto.git"],
+        )
+        .unwrap();
+        sh(d, r, &["remote", "add", "origin", bare.to_str().unwrap()]).unwrap();
+        bare
+    }
+
+    /// Las refs `refs/heads/...` de `bare` con su SHA.
+    fn refs_de(d: &Path, bare: &Path) -> String {
+        sh(
+            d,
+            bare,
+            &["for-each-ref", "--format=%(refname) %(objectname)"],
+        )
+        .unwrap()
+    }
+
     /// C1: una migracion cortada tras `fijar` (HEAD aun en `develop`) o
     /// tras el switch y el montaje es reanudable; reanudar no llama a
     /// `git subtree` (no vuelve a construir), no crea otra historia (las
-    /// ramas siguen en los SHA del marcador hasta el ensayo) y deja el repo
-    /// como estaba.
+    /// ramas siguen en los SHA del marcador) y publica esas dos (TASK-199):
+    /// `esperando motivo=pr`, HEAD en `actualizar/formato-2` y el marcador
+    /// `completa`.
     #[test]
     fn reanuda_sin_construir_ni_duplicar() {
         for (nombre, montada) in [
             ("aplicar-reanuda", false),
             ("aplicar-reanuda-montada", true),
         ] {
-            let (d, g, r, m, c, antes) = fijado(nombre);
+            let (d, g, r, m, c, _) = fijado(nombre);
+            let bare = con_bare(&d, &r);
             if montada {
                 cambiar_y_montar(&g, &r, &c, &m).unwrap();
             }
@@ -760,16 +887,23 @@ mod tests {
                 sh(&d, &r, &["rev-parse", "refs/heads/taskcodetwo/tareas"]).unwrap(),
                 h.formato2
             );
-            reanudar(&g2, &r, &comun, &c, &m, &h).unwrap();
+            let i = reanudar(&g2, &r, &comun, &c, &m, &h).unwrap();
+            assert_eq!(i.resultado, Resultado::Esperando, "{}", i.linea());
+            assert_eq!(i.valor("motivo"), Some("pr"));
             assert!(
                 g2.registro().iter().all(|l| !l.contains("subtree")),
                 "{:?}",
                 g2.registro()
             );
-            assert_eq!(rama(&d, &r), "develop");
-            assert_eq!(sh(&d, &r, &["for-each-ref"]).unwrap(), antes);
-            assert_eq!(sh(&d, &r, &["status", "--porcelain"]).unwrap(), "");
-            assert_eq!(marcador::leer(&comun).unwrap(), None);
+            assert_eq!(rama(&d, &r), RamaPropia::Formato2.nombre());
+            assert_eq!(
+                refs_de(&d, &bare),
+                format!(
+                    "refs/heads/actualizar/formato-2 {}\nrefs/heads/taskcodetwo/tareas {}",
+                    h.rama_formato2, h.formato2
+                )
+            );
+            assert!(marcador::leer(&comun).unwrap().unwrap().completa);
         }
     }
 
@@ -828,7 +962,65 @@ mod tests {
         let mut m = marcador(None, None, false);
         m.completa = true;
         let r = d.join("repo");
-        assert!(matches!(clasificar(&g, &r, m).unwrap(), Previo::Terminada));
+        assert!(matches!(
+            clasificar(&g, &r, m).unwrap(),
+            Previo::Terminada(_)
+        ));
+    }
+
+    /// C2 de TASK-199: una migracion terminada con solo la rama de estado
+    /// publicada (corte entre los dos push) publica `actualizar/formato-2`
+    /// con el SHA del marcador, aunque la rama local se haya movido, sin
+    /// tocar refs locales ni el marcador: `esperando motivo=pr reintento=si`.
+    /// La siguiente llamada ya no publica nada: `sin-cambios
+    /// motivo=terminada`.
+    #[test]
+    fn terminada_reintenta_el_push_que_falta() {
+        let (d, g, r, mut m, _c, _) = fijado("aplicar-reintenta");
+        let comun = r.join(".git");
+        let bare = con_bare(&d, &r);
+        m.completa = true;
+        m.escribir(&comun).unwrap();
+        let estado = m.estado.clone().unwrap();
+        let formato2 = m.formato2.clone().unwrap();
+        sh(
+            &d,
+            &r,
+            &[
+                "push",
+                "-q",
+                "origin",
+                &format!("{estado}:refs/heads/taskcodetwo/tareas"),
+            ],
+        )
+        .unwrap();
+        sh(&d, &r, &["branch", "-f", "actualizar/formato-2", &m.sha]).unwrap();
+        let locales = sh(&d, &r, &["for-each-ref", "refs/heads"]).unwrap();
+        let previo = std::fs::read_to_string(marcador::ruta(&comun)).unwrap();
+
+        let i = reintentar(&g, &r, &comun, &m);
+        assert_eq!(i.resultado, Resultado::Esperando, "{}", i.linea());
+        assert_eq!(i.valor("motivo"), Some("pr"));
+        assert_eq!(i.valor("reintento"), Some("si"));
+        assert_eq!(
+            refs_de(&d, &bare),
+            format!(
+                "refs/heads/actualizar/formato-2 {formato2}\nrefs/heads/taskcodetwo/tareas {estado}"
+            )
+        );
+        assert_eq!(
+            sh(&d, &r, &["for-each-ref", "refs/heads"]).unwrap(),
+            locales
+        );
+        assert_eq!(
+            std::fs::read_to_string(marcador::ruta(&comun)).unwrap(),
+            previo
+        );
+
+        let i = reintentar(&g, &r, &comun, &m);
+        assert_eq!(i.resultado, Resultado::SinCambios, "{}", i.linea());
+        assert_eq!(i.valor("motivo"), Some("terminada"));
+        assert_eq!(i.valor("reintento"), None);
     }
 
     /// C2: una base con un submodulo llega al montaje con el gitlink en
````

## Excluido del diff (4 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-199/tarea.md                                                     | 45 ---------------------------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-199/planificacion/brainstorm/peticion-plan-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-199/planificacion/plan-final.md                 |  0
 tareas/02-en-curso/TASK-199/tarea.md                                                      | 72 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 4 files changed, 72 insertions(+), 45 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/actualizar_proyecto.rs"
````

````
crates/tc2/tests/actualizar_proyecto.rs | 270 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++---------------------------------------
 1 file changed, 202 insertions(+), 68 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `cierre` (crates/tc2/src/migrar/aplicar.rs:225) ~ `Cierre` (crates/tc2/src/confianza/cierre.rs:257), `Cierre` (crates/tc2/src/hallazgos/mod.rs:417), `cierre` (crates/tc2/src/migrar/formato2.rs:141) y 1 mas
- `ramas_de` (crates/tc2/src/migrar/aplicar.rs:252) ~ `rama_de` (crates/tc2/src/alta.rs:707), `rama_de` (crates/tc2/src/metricas/fuente.rs:138), `ramas_de` (crates/tc2/tests/init.rs:686)
- `publicar_ramas` (crates/tc2/src/migrar/aplicar.rs:279) ~ `publicar_rama` (crates/tc2/tests/agente_git/mod.rs:139)
- `parada` (crates/tc2/src/migrar/aplicar.rs:337) ~ `parada` (crates/tc2/src/lote/diario.rs:571)
- `con_bare` (crates/tc2/src/migrar/aplicar.rs:841) ~ `con_base` (crates/tc2/src/ciclo/operacion.rs:271)

