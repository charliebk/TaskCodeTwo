# Peticion de revision — TASK-157 (ronda 1)

- Tarea: TASK-157 — Regla 4D: Adaptadores de plataforma
- Rama revisada: fix/task-157-regla-4d-adaptadores-de-plataforma
- Rama base: develop
- Commit revisado (HEAD): 12a96e5e3c52c43aa74c15374d5d697d793836ed
- Fecha: 2026-11-26
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-157 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-157/tarea.md
- tareas/03-en-revision/TASK-157/planificacion/
- crates/tc2/src/doctor/plataforma.rs
- crates/tc2/src/plataforma/conexion.rs
- crates/tc2/src/plataforma/github.rs
- crates/tc2/src/plataforma/gitlab.rs
- crates/tc2/src/plataforma/mod.rs
- crates/tc2/src/plataforma/operaciones.rs
- crates/tc2/src/plataforma/puertas.rs
- crates/tc2/tests/comun/adaptadores.rs
- crates/tc2/tests/plataforma.rs
- crates/tc2/tests/plataforma_gitlab.rs

## Commits a revisar (git log develop..HEAD)

````
12a96e5 chore(TASK-157): autorrevision rust-wasm-reviewer
e7d8971 fix(TASK-157): 4D-26 LEER_PUERTAS tambien en el hallazgo de permisos de doctor
805e496 chore(TASK-157): resultado y autorrevision
5992862 fix(TASK-157): MEN-2 mismo_head con comparacion exacta del sha
abf5ea6 fix(TASK-157): 4D-28 G01 de estado-puertas con solo_nivel
b9e5a1c fix(TASK-157): 4D-27 fuera puertas::mergeado y pr_cerrado sin llamador
009aa0e test(TASK-157): 4D-25 fixture y exigidas comunes en comun/adaptadores
edda41e test(TASK-157): 4D-24 validacion de entrada de abrir-pr y leer-puertas
3fe5c4c test(TASK-157): 4D-23 revisor en estado-puertas con su linea exacta
760793f fix(TASK-157): 4D-22 entrada neutral sin_revisor y entrada_estado
48b60da fix(TASK-157): 4D-26 constantes de operacion y head_cambiado en operaciones
3fbb198 chore(TASK-157): tarea en curso
````

## Diff de tu dominio (10 fichero(s) de 10; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/doctor/plataforma.rs b/crates/tc2/src/doctor/plataforma.rs
index 1203e70..7e962c6 100644
--- a/crates/tc2/src/doctor/plataforma.rs
+++ b/crates/tc2/src/doctor/plataforma.rs
@@ -9,6 +9,7 @@
 use super::{ARREGLO_INIT, Entorno, Estado, Hallazgo};
 use crate::contrato::{Informe, Resultado};
 use crate::identidad::Consulta;
+use crate::plataforma::operaciones::{LEER_PERMISOS_CI, LEER_PUERTAS};
 use crate::plataforma::puertas::{Objetivo, modelo};
 use crate::plataforma::{Paso, Plataforma, Proveedor, ReglasLeidas, github, gitlab};
 
@@ -54,7 +55,7 @@ pub fn solo_pr(p: Proveedor, r: &ReglasLeidas) -> bool {
 /// El permiso de una lectura, para `permiso=`.
 fn permiso(p: Option<Proveedor>, op: &str) -> &'static str {
     match (p, op) {
-        (Some(Proveedor::GitHub), "leer-permisos-ci") => github::PERMISO_PERMISOS_CI,
+        (Some(Proveedor::GitHub), LEER_PERMISOS_CI) => github::PERMISO_PERMISOS_CI,
         (Some(Proveedor::GitHub), _) => github::PERMISO_LEER_PUERTAS,
         _ => gitlab::PERMISO_LECTURA_CORTO,
     }
@@ -228,7 +229,7 @@ pub fn permisos_ci(p: Option<Proveedor>, i: &Informe) -> Hallazgo {
             .arreglo(crate::plataforma::personas::RUTA),
         _ if es_de_permisos(i) => h(Estado::Falla)
             .motivo("permiso-insuficiente")
-            .con("permiso", permiso(p, "leer-permisos-ci"))
+            .con("permiso", permiso(p, LEER_PERMISOS_CI))
             .con("rol", "persona"),
         (Resultado::Sinred, _) => h(Estado::NoComprobado).motivo("sin-red"),
         (Resultado::Denegada, Some("credenciales")) => h(Estado::Falla)
@@ -286,9 +287,9 @@ pub(super) fn comprobar(
     if let Some(i) = leidas.iter().filter_map(|r| r.as_ref().err()).next() {
         if es_de_permisos(i) {
             hs.push(
-                Hallazgo::nuevo("permisos", "leer-puertas", Estado::Falla)
+                Hallazgo::nuevo("permisos", LEER_PUERTAS, Estado::Falla)
                     .motivo("permiso-insuficiente")
-                    .con("permiso", permiso(prov, "leer-puertas"))
+                    .con("permiso", permiso(prov, LEER_PUERTAS))
                     .con("rol", c.rol.nombre()),
             );
         } else {
diff --git a/crates/tc2/src/plataforma/conexion.rs b/crates/tc2/src/plataforma/conexion.rs
index 2d5f315..4df1d15 100644
--- a/crates/tc2/src/plataforma/conexion.rs
+++ b/crates/tc2/src/plataforma/conexion.rs
@@ -270,14 +270,6 @@ pub fn uso(op: &str, motivo: &str, diag: &'static Texto) -> Informe {
         .diagnostico(diag)
 }
 
-/// `merge-pr` rechazado porque el head no es el evaluado.
-pub fn head_cambiado(pr: u64) -> Informe {
-    Informe::nuevo("merge-pr", Resultado::Rechazada)
-        .con("pr", pr.to_string())
-        .con("motivo", "head-cambiado")
-        .diagnostico(Mensaje::nuevo(&t::HEAD_CAMBIADO).con("cita", ""))
-}
-
 /// Rechazo de un rol que no corresponde a la operacion.
 pub fn rol_no_valido(op: &str, rol: Rol) -> Informe {
     Informe::nuevo(op, Resultado::Rechazada)
diff --git a/crates/tc2/src/plataforma/github.rs b/crates/tc2/src/plataforma/github.rs
index d158394..4d46052 100644
--- a/crates/tc2/src/plataforma/github.rs
+++ b/crates/tc2/src/plataforma/github.rs
@@ -11,13 +11,14 @@ use std::collections::BTreeMap;
 
 use serde::Deserialize;
 
-use super::conexion::{Conexion, head_cambiado, rama_valida, rol_no_valido, uso};
+use super::conexion::{Conexion, rama_valida, uso};
 use super::credenciales::{Credenciales, Rol};
 use super::errores::{self, es_aviso_de_plan};
 use super::http::{Base, Metodo, codificar};
 use super::operaciones::{
-    self, ABRIR_PR, AbrePr, Creado, LEER_PUERTAS, MERGE_PR, PRS_ABIERTOS, PrLeido, entrada_merge,
-    merge_fallido, segun_estado,
+    self, ABRIR_PR, AbrePr, Creado, FIRMA_COMMIT, IDENTIDAD, LEER_PERMISOS_CI, LEER_PLAN,
+    LEER_PUERTAS, MERGE_PR, PRS_ABIERTOS, PrLeido, entrada_estado, entrada_merge, merge_fallido,
+    mismo_head, segun_estado, sin_revisor,
 };
 use super::puertas::{self, EstadoCheck, Lecturas, Origenes, Puerta};
 use super::{
@@ -31,11 +32,6 @@ use crate::hallazgos::ronda;
 use crate::i18n::Mensaje;
 use crate::i18n::catalogo::plataforma as t;
 
-const LEER_PERMISOS_CI: &str = "leer-permisos-ci";
-const FIRMA_COMMIT: &str = "firma-commit";
-const IDENTIDAD: &str = "identidad";
-const LEER_PLAN: &str = "leer-plan";
-
 /// Permiso de `leer-puertas` (lo nombra `doctor` en `permiso=`).
 pub const PERMISO_LEER_PUERTAS: &str = "metadata:read";
 
@@ -465,12 +461,7 @@ impl Plataforma for GitHub {
 
     fn estado_puertas(&self, rol: Rol, pr: u64, modelo: &ModeloPuertas) -> Informe {
         let op = puertas::ESTADO_PUERTAS;
-        if rol == Rol::Revisor {
-            return rol_no_valido(op, rol);
-        }
-        if rol == Rol::Persona
-            && let Err(i) = self.exigir_persona(op)
-        {
+        if let Err(i) = entrada_estado(rol, || self.exigir_persona(op)) {
             return i;
         }
         // Dos alcances unidos por una conjuncion: se traduce (IMP-1 de F2-8).
@@ -586,9 +577,7 @@ impl Plataforma for GitHub {
 
     fn leer_revision(&self, rol: Rol, pr: u64, origen: u64) -> Paso<RevisionPublicada> {
         let op = LEER_REVISION;
-        if rol == Rol::Revisor {
-            return Err(rol_no_valido(op, rol));
-        }
+        sin_revisor(op, rol)?;
         let permiso = &t::PERMISO_PR_Y_CHECKS;
         let p: PrApi = self
             .con
@@ -666,8 +655,8 @@ impl Plataforma for GitHub {
         if let Err(i) = segun_estado(MERGE_PR, pr, p.merged, p.state == "open", &t::PR_CERRADO) {
             return i;
         }
-        if !p.head.sha.eq_ignore_ascii_case(sha) {
-            return head_cambiado(pr);
+        if let Err(i) = mismo_head(pr, Some(&p.head.sha), sha) {
+            return i;
         }
         let datos = serde_json::json!({ "merge_method": "merge", "sha": sha }).to_string();
         let r = match self.con.pedir(
@@ -791,9 +780,7 @@ impl Plataforma for GitHub {
     }
 
     fn leer_plan(&self, rol: Rol) -> Paso<PlanObservado> {
-        if rol == Rol::Revisor {
-            return Err(rol_no_valido(LEER_PLAN, rol));
-        }
+        sin_revisor(LEER_PLAN, rol)?;
         let r: RepoPlanApi = self.con.leer(
             LEER_PLAN,
             rol,
diff --git a/crates/tc2/src/plataforma/gitlab.rs b/crates/tc2/src/plataforma/gitlab.rs
index 7bbd2d6..1a0bb97 100644
--- a/crates/tc2/src/plataforma/gitlab.rs
+++ b/crates/tc2/src/plataforma/gitlab.rs
@@ -12,13 +12,14 @@ use std::collections::BTreeMap;
 
 use serde::Deserialize;
 
-use super::conexion::{Conexion, head_cambiado, rama_valida, rol_no_valido, uso};
+use super::conexion::{Conexion, rama_valida, uso};
 use super::credenciales::{Credenciales, Rol};
 use super::errores;
 use super::http::{Base, Metodo, codificar};
 use super::operaciones::{
-    self, ABRIR_PR, AbrePr, Creado, LEER_PUERTAS, MERGE_PR, PRS_ABIERTOS, PrLeido, entrada_merge,
-    merge_fallido, segun_estado,
+    self, ABRIR_PR, AbrePr, Creado, FIRMA_COMMIT, IDENTIDAD, LEER_PERMISOS_CI, LEER_PLAN,
+    LEER_PUERTAS, MERGE_PR, PRS_ABIERTOS, PrLeido, entrada_estado, entrada_merge, merge_fallido,
+    mismo_head, segun_estado, sin_revisor,
 };
 use super::puertas::{self, EstadoCheck, Lecturas, Objetivo, Origenes, Puerta};
 use super::{
@@ -31,11 +32,6 @@ use crate::git::es_sha;
 use crate::i18n::catalogo::plataforma as t;
 use crate::i18n::{Mensaje, Texto};
 
-const LEER_PERMISOS_CI: &str = "leer-permisos-ci";
-const FIRMA_COMMIT: &str = "firma-commit";
-const IDENTIDAD: &str = "identidad";
-const LEER_PLAN: &str = "leer-plan";
-
 /// El scope de lectura en una clave (`doctor`, `permiso=`); el texto
 /// completo, con el rol, es [`PERMISO_LECTURA`].
 pub const PERMISO_LECTURA_CORTO: &str = "read_api";
@@ -598,12 +594,7 @@ impl Plataforma for GitLab {
 
     fn estado_puertas(&self, rol: Rol, pr: u64, modelo: &ModeloPuertas) -> Informe {
         let op = puertas::ESTADO_PUERTAS;
-        if rol == Rol::Revisor {
-            return rol_no_valido(op, rol);
-        }
-        if rol == Rol::Persona
-            && let Err(i) = self.exigir_persona(op)
-        {
+        if let Err(i) = entrada_estado(rol, || self.exigir_persona(op)) {
             return i;
         }
         let m: MrPuertasApi = match self.con.leer(
@@ -679,13 +670,8 @@ impl Plataforma for GitLab {
             },
             _ => return self.con.traducir(op, rol, PERMISO_LECTURA, &r),
         };
-        let g01 = protegida.is_some_and(|p| {
-            !p.allow_force_push
-                && p.merge_access_levels.len() == 1
-                && p.merge_access_levels.iter().all(|n| {
-                    n.access_level == MAINTAINER && n.user_id.is_none() && n.group_id.is_none()
-                })
-        });
+        let g01 = protegida
+            .is_some_and(|p| !p.allow_force_push && solo_nivel(&p.merge_access_levels, MAINTAINER));
         if !g01 {
             return puertas::rechazada_por_config(pr, "G01", &t::ARREGLO_RAMA_PROTEGIDA_GITLAB);
         }
@@ -773,12 +759,8 @@ impl Plataforma for GitLab {
         ) {
             return i;
         }
-        if !m
-            .sha
-            .as_deref()
-            .is_some_and(|s| s.eq_ignore_ascii_case(sha))
-        {
-            return head_cambiado(pr);
+        if let Err(i) = mismo_head(pr, m.sha.as_deref(), sha) {
+            return i;
         }
         let datos = serde_json::json!({
             "sha": sha, "squash": false, "should_remove_source_branch": false,
@@ -930,9 +912,7 @@ impl Plataforma for GitLab {
     }
 
     fn leer_plan(&self, rol: Rol) -> Paso<PlanObservado> {
-        if rol == Rol::Revisor {
-            return Err(rol_no_valido(LEER_PLAN, rol));
-        }
+        sin_revisor(LEER_PLAN, rol)?;
         let p: ProyectoApi = self.con.leer(
             LEER_PLAN,
             rol,
diff --git a/crates/tc2/src/plataforma/mod.rs b/crates/tc2/src/plataforma/mod.rs
index f962b56..ea38ab7 100644
--- a/crates/tc2/src/plataforma/mod.rs
+++ b/crates/tc2/src/plataforma/mod.rs
@@ -501,7 +501,7 @@ pub trait Plataforma {
     /// para `capacidades`. Por defecto no se sabe (adaptadores de prueba).
     fn leer_plan(&self, _rol: Rol) -> Paso<PlanObservado> {
         Err(
-            Informe::nuevo("leer-plan", crate::contrato::Resultado::Error)
+            Informe::nuevo(operaciones::LEER_PLAN, crate::contrato::Resultado::Error)
                 .con("motivo", "no-soportada"),
         )
     }
diff --git a/crates/tc2/src/plataforma/operaciones.rs b/crates/tc2/src/plataforma/operaciones.rs
index 3234203..1c03435 100644
--- a/crates/tc2/src/plataforma/operaciones.rs
+++ b/crates/tc2/src/plataforma/operaciones.rs
@@ -28,6 +28,18 @@ pub(crate) const PRS_ABIERTOS: &str = "prs-abiertos";
 /// Nombre de la operacion `leer-puertas`.
 pub(crate) const LEER_PUERTAS: &str = "leer-puertas";
 
+/// Nombre de la operacion `leer-permisos-ci`.
+pub(crate) const LEER_PERMISOS_CI: &str = "leer-permisos-ci";
+
+/// Nombre de la operacion `firma-commit`.
+pub(crate) const FIRMA_COMMIT: &str = "firma-commit";
+
+/// Nombre de la operacion `identidad`.
+pub(crate) const IDENTIDAD: &str = "identidad";
+
+/// Nombre de la operacion `leer-plan`.
+pub(crate) const LEER_PLAN: &str = "leer-plan";
+
 /// Lo que dio la escritura que crea el PR.
 pub(crate) enum Creado {
     /// Creado, con su numero.
@@ -106,6 +118,38 @@ pub(crate) fn entrada_merge(sha: &str, exigir_persona: impl FnOnce() -> Paso<()>
     exigir_persona()
 }
 
+/// Las lecturas que el revisor no hace (F1-6 decision 1): `rechazada
+/// motivo=identidad rol=revisor` sin llamar a la plataforma.
+pub(crate) fn sin_revisor(op: &str, rol: Rol) -> Paso<()> {
+    if rol == Rol::Revisor {
+        return Err(rol_no_valido(op, rol));
+    }
+    Ok(())
+}
+
+/// Entrada de `estado-puertas`: el revisor no la lee y la persona tiene
+/// que estar en la lista.
+pub(crate) fn entrada_estado(rol: Rol, exigir_persona: impl FnOnce() -> Paso<()>) -> Paso<()> {
+    sin_revisor(puertas::ESTADO_PUERTAS, rol)?;
+    if rol == Rol::Persona {
+        exigir_persona()?;
+    }
+    Ok(())
+}
+
+/// El head `leido` del PR tiene que ser el `sha` evaluado (los dos ya en
+/// minusculas: `es_sha` no admite otra forma); si no, `merge-pr` se rechaza
+/// con `head-cambiado`.
+pub(crate) fn mismo_head(pr: u64, leido: Option<&str>, sha: &str) -> Paso<()> {
+    if leido == Some(sha) {
+        return Ok(());
+    }
+    Err(Informe::nuevo(MERGE_PR, Resultado::Rechazada)
+        .con("pr", pr.to_string())
+        .con("motivo", "head-cambiado")
+        .diagnostico(Mensaje::nuevo(&t::HEAD_CAMBIADO).con("cita", "")))
+}
+
 /// El estado del PR leido antes de evaluarlo (`estado-puertas`) o
 /// mergearlo (`merge-pr`): mergeado es `sin-cambios estado=mergeado`, y
 /// cerrado sin mergear, `rechazada motivo=pr-cerrado` con el diagnostico
@@ -150,9 +194,7 @@ pub(crate) fn prs_abiertos(
     leer: impl FnOnce() -> Paso<Vec<PrLeido>>,
     invalida: impl Fn() -> Informe,
 ) -> Paso<Vec<PrAbierto>> {
-    if rol == Rol::Revisor {
-        return Err(rol_no_valido(PRS_ABIERTOS, rol));
-    }
+    sin_revisor(PRS_ABIERTOS, rol)?;
     let mut v = Vec::new();
     for p in leer()? {
         if !p.propio || !rama_valida(&p.rama) {
@@ -223,10 +265,7 @@ fn validar_puertas(rol: Rol, rama: &str) -> Paso<()> {
     if !rama_valida(rama) {
         return Err(uso(LEER_PUERTAS, "rama-invalida", &t::RAMA_NO_VALIDA));
     }
-    if rol == Rol::Revisor {
-        return Err(rol_no_valido(LEER_PUERTAS, rol));
-    }
-    Ok(())
+    sin_revisor(LEER_PUERTAS, rol)
 }
 
 /// Un fallo de la escritura del merge, con `pr=` delante.
diff --git a/crates/tc2/src/plataforma/puertas.rs b/crates/tc2/src/plataforma/puertas.rs
index 93f6af4..7055df9 100644
--- a/crates/tc2/src/plataforma/puertas.rs
+++ b/crates/tc2/src/plataforma/puertas.rs
@@ -117,16 +117,6 @@ pub fn evaluar(l: &Lecturas) -> Informe {
     }
 }
 
-/// PR ya mergeado: nada que evaluar.
-pub fn mergeado(pr: u64) -> Informe {
-    mergeado_en(ESTADO_PUERTAS, pr)
-}
-
-/// PR cerrado sin mergear.
-pub fn pr_cerrado(pr: u64) -> Informe {
-    pr_cerrado_en(ESTADO_PUERTAS, pr, &t::PR_CERRADO_REABRE)
-}
-
 /// `op sin-cambios pr=N estado=mergeado` (`estado-puertas` y `merge-pr`).
 pub(crate) fn mergeado_en(op: &str, pr: u64) -> Informe {
     Informe::nuevo(op, Resultado::SinCambios)
````

## Excluido del diff (4 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-157/tarea.md                                                     |  49 ------------------------------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-157/planificacion/brainstorm/peticion-plan-1.md |   0
 tareas/{01-en-diseno => 02-en-curso}/TASK-157/planificacion/plan-final.md                 |   0
 tareas/02-en-curso/TASK-157/tarea.md                                                      | 105 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 4 files changed, 105 insertions(+), 49 deletions(-)
````

## Tests del diff (3 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/comun/adaptadores.rs" ":(literal)crates/tc2/tests/plataforma.rs" ":(literal)crates/tc2/tests/plataforma_gitlab.rs"
````

````
crates/tc2/tests/comun/adaptadores.rs | 19 +++++++++++++++++++
 crates/tc2/tests/plataforma.rs        | 64 ++++++++++++++++++++++++++++++++++++++++++++--------------------
 crates/tc2/tests/plataforma_gitlab.rs | 37 +++++++++++++++++++------------------
 3 files changed, 82 insertions(+), 38 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

