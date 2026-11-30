# Peticion de revision — TASK-086 (ronda 1)

- Tarea: TASK-086 — F4-7 taskctl lote: secuencia de tareas sin preguntas
- Rama revisada: feature/task-086-f4-7-taskctl-lote-secuencia-de-tareas-si
- Rama base: develop
- Commit revisado (HEAD): c31ec7a2fcd1f00135adbbca9dbe8f78247e069d
- Fecha: 2026-11-30
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-086 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-086/tarea.md
- tareas/03-en-revision/TASK-086/planificacion/
- crates/tc2/src/auto/fase.rs
- crates/tc2/src/auto/mod.rs
- crates/tc2/src/carril.rs
- crates/tc2/src/git/diff.rs
- crates/tc2/src/git/mod.rs
- crates/tc2/src/git/remoto.rs
- crates/tc2/src/i18n/catalogo/lote.rs
- crates/tc2/src/i18n/catalogo/mod.rs
- crates/tc2/src/i18n/catalogo/plataforma.rs
- crates/tc2/src/lib.rs
- crates/tc2/src/lote/diario.rs
- crates/tc2/src/lote/mod.rs
- crates/tc2/src/lote/paso.rs
- crates/tc2/src/lote/planificar.rs
- crates/tc2/src/lote/primer_padre.rs
- crates/tc2/src/plataforma/github.rs
- crates/tc2/src/plataforma/gitlab.rs
- crates/tc2/src/plataforma/mod.rs
- crates/tc2/src/plataforma/operaciones.rs
- crates/tc2/src/revision/mod.rs
- crates/tc2/src/solape.rs
- crates/tc2/src/tarea/mod.rs
- crates/tc2/src/tarea/modelo.rs
- crates/tc2/src/toma/mod.rs
- crates/tc2/src/toma/operacion.rs
- crates/tc2/tests/comun/plataforma.rs
- crates/tc2/tests/git_casos_limite.rs
- crates/tc2/tests/git_ciclo.rs
- crates/tc2/tests/git_conflicto.rs
- crates/tc2/tests/lote.rs
- crates/tc2/tests/plataforma.rs
- crates/tc2/tests/plataforma_e2e.rs
- crates/tc2/tests/plataforma_gitlab.rs
- crates/tc2/tests/plataforma_gitlab_e2e.rs
- crates/tc2/tests/revision.rs
- crates/tc2/tests/solape.rs

## Commits a revisar (git log develop..HEAD)

````
c31ec7a2 docs(TASK-086): criterios, resultado y autorrevision
71893bc4 feat(TASK-086): tc2 lote, secuencia de tareas sin preguntas
afe07082 chore(TASK-086): tarea en curso
````

## Diff de tu dominio (36 fichero(s) de 38; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/auto/fase.rs b/crates/tc2/src/auto/fase.rs
index fcc31f1c..20c7b2ca 100644
--- a/crates/tc2/src/auto/fase.rs
+++ b/crates/tc2/src/auto/fase.rs
@@ -72,7 +72,7 @@ pub struct Observado<'a> {
     /// `cambios-sin-guardar`, `sin-rama` o `sin-publicar`.
     pub worktree: Option<&'static str>,
     /// La rama cambia algun fichero frente a su base
-    /// ([`crate::git::base_de_rama`]).
+    /// ([`crate::tarea::base_de`]).
     pub con_commits: bool,
 }
 
diff --git a/crates/tc2/src/auto/mod.rs b/crates/tc2/src/auto/mod.rs
index 7d9229e6..f5fbe423 100644
--- a/crates/tc2/src/auto/mod.rs
+++ b/crates/tc2/src/auto/mod.rs
@@ -25,8 +25,8 @@
 //! Quien llama (la skill `auto` del plugin, o un doble en los tests) repite
 //! `tc2 auto` mientras la linea diga `accion=continuar`, lanzando el agente
 //! que diga `delegar=`. El fin del trabajo delegado se deduce de los hechos
-//! (D2): commits en la rama frente a su base ([`git::base_de_rama`]:
-//! `develop`, o `main` para `hotfix/*`); un worktree con cambios sin
+//! (D2): commits en la rama frente a su base ([`crate::tarea::base_de`]:
+//! `develop`, `main` para `hotfix/*` o su lote); un worktree con cambios sin
 //! guardar para (`worktree-sucio`), nunca se hace `git add` (RF-23). Un
 //! fallo del entorno (git, red, plataforma) para con
 //! `motivo=entorno-no-responde` sin gastar ronda. El lote (F4-7) reutiliza
@@ -34,12 +34,12 @@
 //!
 //! Linea: `auto <resultado> id= fase= accion= [motivo=] [carril=
 //! carril-minimo= paradas=] [ejecutado=] [delegar= agente= modelo=
-//! peticion=|plan=|informe=] [pr= revision-ia= hallazgos= ronda=]`.
+//! peticion=|plan=|informe=] [pr= revision-ia= hallazgos= ronda= sha=]`.
 
 pub mod fase;
 
 use crate::carril::{self, Accion, Carril, Fase, Politica, Situacion};
-use crate::config;
+use crate::config::{self, ModoFlujo};
 use crate::contrato::{Informe, Resultado};
 use crate::estado::{self, Estado, como_orden};
 use crate::git;
@@ -86,7 +86,14 @@ pub fn orden(args: &[String], e: &revision::Entorno<'_>) -> Informe {
 
 /// Un paso del orquestador sobre la tarea `id` en el repo de `e`.
 pub fn auto_en(e: &revision::Entorno<'_>, id: &str) -> Informe {
-    let i = match paso(e, id) {
+    auto_con(e, id, false)
+}
+
+/// Como [`auto_en`], y con `en_lote` el paso de una tarea de un lote
+/// (F4-7): el modo es `automatico` aunque la tarea congelara otro (D4a de
+/// TASK-086). Las paradas son las mismas: las traduce `tc2 lote`.
+pub fn auto_con(e: &revision::Entorno<'_>, id: &str, en_lote: bool) -> Informe {
+    let i = match paso(e, id, en_lote) {
         Ok(i) | Err(i) => i,
     };
     como_orden(i, NOMBRE, "id", id)
@@ -161,7 +168,7 @@ fn con_rol(i: Informe, d: Delegado, r: &crate::tarea::Rol) -> Informe {
         .con("modelo", r.modelo.as_deref().unwrap_or("-"))
 }
 
-fn paso(e: &revision::Entorno<'_>, id: &str) -> Result<Informe, Informe> {
+fn paso(e: &revision::Entorno<'_>, id: &str, en_lote: bool) -> Result<Informe, Informe> {
     let b = e.base;
     let g = b.git;
     // 1. Lo de ahora del remoto y la tarea.
@@ -185,10 +192,12 @@ fn paso(e: &revision::Entorno<'_>, id: &str) -> Result<Informe, Informe> {
     // minimo: un fallo de git para (falla cerrado), no se lee como «sin
     // cambios».
     let de_estado = fase::fase_de(Paso::Parar(""), &t.estado);
+    // La base de la tarea: `develop`, `main` o su lote (F4-7).
+    let base = t.base_en(&rama);
     let (worktree, ficheros): (_, Vec<String>) = if con_worktree {
         (
             git::worktree_publicado(g, &principal, NOMBRE, id)?,
-            git::ficheros_de_rama(g, &principal, NOMBRE, git::base_de_rama(&rama), &rama)
+            git::ficheros_de_rama(g, &principal, NOMBRE, &git::en_origin(base), &rama)
                 .map_err(|i| fallo(de_estado, i))?
                 .into_iter()
                 .collect(),
@@ -204,29 +213,30 @@ fn paso(e: &revision::Entorno<'_>, id: &str) -> Result<Informe, Informe> {
     } else {
         fase::congelado(&t, &cuerpo)
     };
+    // En un lote se aceptan las recomendaciones: el modo es `automatico`
+    // (D4a de TASK-086, RR-18).
+    let congelado = congelado.map(|(c, m)| (c, if en_lote { ModoFlujo::Automatico } else { m }));
     // Sin ficheros no hay minimo; otro error (una ruta con `..`) para.
     let minimo = match carril::minimo(&ficheros, &config) {
         Ok((c, _)) => Some(c),
         Err("sin-ficheros") => None,
         Err(motivo) => return Ok(linea(de_estado, (Accion::Detener, motivo), None)),
     };
-    let carriles = congelado.ok().and_then(|(declarado, _)| {
+    // Sin fila (o un carril que no admite su lote, F4-7), el motivo.
+    let carriles = congelado.and_then(|(declarado, _)| {
         let efectivo = carril::efectivo(declarado, minimo.unwrap_or(declarado));
-        let base = git::base_de_rama(&rama).trim_start_matches("origin/");
-        carril::politica(efectivo, &t.tipo, (base, &rama), &config)
-            .ok()
-            .map(|politica| Carriles {
-                efectivo,
-                minimo,
-                politica,
-            })
+        carril::politica(efectivo, &t.tipo, (base, &rama), &config).map(|politica| Carriles {
+            efectivo,
+            minimo,
+            politica,
+        })
     });
     let obs = Observado {
         estado: &t.estado,
         en_pausa: cuerpo.en_pausa(),
         plan_redactado,
         plan_aprobado: t.plan_aprobado,
-        exige_plan: carriles.as_ref().is_some_and(|c| c.politica.plan),
+        exige_plan: carriles.as_ref().is_ok_and(|c| c.politica.plan),
         con_worktree,
         worktree,
         con_commits: !ficheros.is_empty(),
@@ -234,14 +244,15 @@ fn paso(e: &revision::Entorno<'_>, id: &str) -> Result<Informe, Informe> {
     let que = paso_de(&obs);
     let f = fase::fase_de(que, &t.estado);
     if let Paso::Parar(motivo) = que {
-        return Ok(linea(f, (Accion::Detener, motivo), carriles.as_ref()));
+        return Ok(linea(f, (Accion::Detener, motivo), carriles.as_ref().ok()));
     }
     let (declarado, modo) = match congelado {
         Ok(x) => x,
         Err(motivo) => return Ok(linea(f, (Accion::Detener, motivo), None)),
     };
-    let Some(c) = carriles else {
-        return Ok(linea(f, (Accion::Detener, "sin-fila"), None));
+    let c = match carriles {
+        Ok(c) => c,
+        Err(motivo) => return Ok(linea(f, (Accion::Detener, motivo), None)),
     };
     let tope = crate::hallazgos::ronda::tope_efectivo(&config, Some(&cuerpo));
     let situacion = |ronda: u32| Situacion {
@@ -355,7 +366,7 @@ impl Ctx<'_> {
             Err((f, a)) => linea(f, a, Some(self.carriles)),
         };
         i = i.con("ejecutado", Fase::Review.nombre());
-        for k in ["pr", revision::REVISION_IA, "hallazgos", "ronda"] {
+        for k in ["pr", revision::REVISION_IA, "hallazgos", "ronda", "sha"] {
             if let Some(v) = r.valor(k) {
                 i = i.con(k, v);
             }
diff --git a/crates/tc2/src/carril.rs b/crates/tc2/src/carril.rs
index 1040fe3e..56f32f40 100644
--- a/crates/tc2/src/carril.rs
+++ b/crates/tc2/src/carril.rs
@@ -313,9 +313,11 @@ impl Politica {
 /// La politica de la tarea (F1-10, decision 1): contra `develop`, la del
 /// carril (el efectivo) con la configuracion; contra `main`, la fila de
 /// `release` (solo desde `develop`) o de `hotfix` (solo desde `hotfix/*`)
-/// unida a la del carril. El `tipo` es texto de `tarea.md`: solo elige fila
-/// con la base y la rama reales. Cualquier otra combinacion no tiene fila:
-/// `Err("sin-fila")`, y quien llama falla cerrado.
+/// unida a la del carril. Contra `lote/<nombre>` (F4-7), la del carril si
+/// su columna «Lote» lo admite y, si no, `Err("carril-no-admitido")`. El
+/// `tipo` es texto de `tarea.md`: solo elige fila con la base y la rama
+/// reales. Cualquier otra combinacion no tiene fila: `Err("sin-fila")`, y
+/// quien llama falla cerrado.
 pub fn politica(
     carril: Carril,
     tipo: &str,
@@ -325,6 +327,13 @@ pub fn politica(
     let del_carril = Politica::de_carril(carril, config);
     match base {
         "develop" => Ok(del_carril),
+        b if crate::tarea::rama_de_lote_valida(b) => {
+            if del_carril.lote && !["release", "hotfix"].contains(&tipo) {
+                Ok(del_carril)
+            } else {
+                Err("carril-no-admitido")
+            }
+        }
         "main" => {
             let fila = match tipo {
                 "release" if rama == "develop" => Politica {
diff --git a/crates/tc2/src/git/diff.rs b/crates/tc2/src/git/diff.rs
index ff05e5fb..5952d4dc 100644
--- a/crates/tc2/src/git/diff.rs
+++ b/crates/tc2/src/git/diff.rs
@@ -6,14 +6,15 @@
 use std::collections::BTreeSet;
 use std::path::Path;
 
-use super::{Git, Paso, Subcomando, base_de_rama, commit_de, exigir, rama_actual};
+use super::{Git, Paso, Subcomando, commit_de, exigir, rama_actual};
 use crate::contrato::{Informe, Resultado, corto};
 use crate::i18n::catalogo::git as txt;
 
-/// Ficheros y lineas que cambian desde el `merge-base` con la base de la rama
-/// (incluye lo no guardado del worktree; no los ficheros sin seguimiento).
-pub fn diff_tarea(git: &Git, dir: &Path) -> Informe {
-    diff_paso(git, dir).unwrap_or_else(|i| i)
+/// Ficheros y lineas que cambian desde el `merge-base` con `base`, la base
+/// de la tarea en `origin` ([`crate::tarea::base_de`]; incluye lo no
+/// guardado del worktree, no los ficheros sin seguimiento).
+pub fn diff_tarea(git: &Git, dir: &Path, base: &str) -> Informe {
+    diff_paso(git, dir, base).unwrap_or_else(|i| i)
 }
 
 /// Los ficheros que cambia `rama` desde su `merge-base` con `base` (F3-11):
@@ -43,14 +44,13 @@ pub fn ficheros_de_rama(
         .collect())
 }
 
-fn diff_paso(git: &Git, dir: &Path) -> Paso<Informe> {
+fn diff_paso(git: &Git, dir: &Path, base: &str) -> Paso<Informe> {
     const OP: &str = "diff-tarea";
-    let Some(rama) = rama_actual(git, dir, OP)? else {
+    if rama_actual(git, dir, OP)?.is_none() {
         return Ok(Informe::nuevo(OP, Resultado::Rechazada)
             .con("motivo", "sin-rama")
             .diagnostico(&txt::LANZALO_EN_EL_WORKTREE));
-    };
-    let base = base_de_rama(&rama);
+    }
     if commit_de(git, dir, OP, base)?.is_none() {
         return Ok(Informe::nuevo(OP, Resultado::Rechazada)
             .con("base", base)
diff --git a/crates/tc2/src/git/mod.rs b/crates/tc2/src/git/mod.rs
index c6371636..43a2d8d1 100644
--- a/crates/tc2/src/git/mod.rs
+++ b/crates/tc2/src/git/mod.rs
@@ -6,8 +6,9 @@
 //! de fase (F2-3, F3-6, F7-3); en el binario solo se ven `guardar` y
 //! `actualizar-rama` (D1a).
 //!
-//! El remoto es siempre `origin` y las bases, `origin/develop` u
-//! `origin/main` (ADR F1-3).
+//! El remoto es siempre `origin` y las bases, `origin/develop`,
+//! `origin/main` (ADR F1-3) u `origin/lote/<nombre>` (F4-7); la de cada
+//! tarea la da [`crate::tarea::base_de`] y quien llama la pasa.
 
 mod diff;
 pub(crate) mod estado;
@@ -189,14 +190,10 @@ pub(crate) fn es_protegida(rama: &str) -> bool {
 /// tambien usa `xtask`.
 pub(crate) use distribucion::es_sha;
 
-/// Base de una rama de tarea segun su prefijo (ADR F1-3): `hotfix/` sale de
-/// `main`; el resto, de `develop`.
-pub fn base_de_rama(rama: &str) -> &'static str {
-    if rama.starts_with("hotfix/") {
-        "origin/main"
-    } else {
-        "origin/develop"
-    }
+/// La rama `rama` de `origin` (`origin/<rama>`): la forma en que se compara
+/// con la base de una tarea ([`crate::tarea::base_de`]).
+pub fn en_origin(rama: &str) -> String {
+    format!("{REMOTO}/{rama}")
 }
 
 /// Un worktree de `git worktree list --porcelain`.
@@ -349,7 +346,6 @@ mod tests {
             nombre_de_rama("TASK-007", "feature", "login"),
             "feature/task-007-login"
         );
-        assert_eq!(base_de_rama("hotfix/task-009-x"), "origin/main");
-        assert_eq!(base_de_rama("feature/task-007-login"), "origin/develop");
+        assert_eq!(en_origin("lote/noche"), "origin/lote/noche");
     }
 }
diff --git a/crates/tc2/src/git/remoto.rs b/crates/tc2/src/git/remoto.rs
index abd4421f..f43d9cf7 100644
--- a/crates/tc2/src/git/remoto.rs
+++ b/crates/tc2/src/git/remoto.rs
@@ -5,8 +5,8 @@ use std::path::Path;
 use std::time::Duration;
 
 use super::{
-    Git, Paso, REMOTO, SalidaGit, Subcomando, base_de_rama, commit_de, correr, entradas_status,
-    es_ancestro, es_protegida, exigir, git_fallo, localizar_principal, rama_actual,
+    Git, Paso, REMOTO, SalidaGit, Subcomando, commit_de, correr, entradas_status, es_ancestro,
+    es_protegida, exigir, git_fallo, localizar_principal, rama_actual,
 };
 use crate::contrato::{Informe, Resultado, corto};
 use crate::i18n::catalogo::git as txt;
@@ -437,18 +437,18 @@ pub(crate) fn merge_abierto(git: &Git, dir: &Path, op: &str) -> Paso<bool> {
     Ok(commit_de(git, dir, op, "MERGE_HEAD")?.is_some())
 }
 
-/// Lleva a la rama de la tarea lo nuevo de su base (y lo que otra persona
-/// haya publicado en la misma rama) con merge, **sin rebase**, y publica.
+/// Lleva a la rama de la tarea lo nuevo de su base `base` (la de la tarea en
+/// `origin`, [`crate::tarea::base_de`]) y lo que otra persona haya
+/// publicado en la misma rama, con merge, **sin rebase**, y publica.
 /// Conflicto → `conflicto` (6) con los ficheros; repetirlo no vuelve a
 /// mergear. Se resuelve y se lanza `guardar`.
-pub fn actualizar_rama(git: &Git, dir: &Path, esperas: &[Duration]) -> Informe {
-    actualizar(git, dir, esperas).unwrap_or_else(|i| i)
+pub fn actualizar_rama(git: &Git, dir: &Path, base: &str, esperas: &[Duration]) -> Informe {
+    actualizar(git, dir, base, esperas).unwrap_or_else(|i| i)
 }
 
-fn actualizar(git: &Git, dir: &Path, esperas: &[Duration]) -> Paso<Informe> {
+fn actualizar(git: &Git, dir: &Path, base: &str, esperas: &[Duration]) -> Paso<Informe> {
     const OP: &str = "actualizar-rama";
     let rama = rama_de_tarea(git, dir, OP)?;
-    let base = base_de_rama(&rama);
     let conflicto = |ficheros: Vec<String>| {
         let diag = if ficheros.is_empty() {
             Mensaje::nuevo(&txt::LANZA_GUARDAR_CON_RESUELTOS)
diff --git a/crates/tc2/src/i18n/catalogo/lote.rs b/crates/tc2/src/i18n/catalogo/lote.rs
new file mode 100644
index 00000000..fef17068
--- /dev/null
+++ b/crates/tc2/src/i18n/catalogo/lote.rs
@@ -0,0 +1,56 @@
+//! Mensajes de `tc2 lote` (F4-7).
+
+crate::i18n::textos! {
+    USO_LOTE {
+        es: "uso: lote [--json] <TASK-a..TASK-b | TASK-a TASK-b ...> --nombre <nombre>",
+        en: "usage: lote [--json] <TASK-a..TASK-b | TASK-a TASK-b ...> --nombre <name>",
+    }
+    NADA {
+        es: "ninguna tarea pedida entra en el lote: mira fuera= (motivo de cada una), arreglalo y repite tc2 lote",
+        en: "none of the requested tasks can go in the batch: see fuera= (the reason for each), fix it and run tc2 lote again",
+    }
+    MANIFIESTO {
+        es: "las tareas del lote ya no son las que se lanzaron (orden= frente al diario): el lote para; lanza otro con otro --nombre",
+        en: "the batch tasks are no longer the ones it was launched with (orden= against the log): the batch stops; launch another one with another --nombre",
+    }
+    AJENOS {
+        es: "la rama del lote tiene un commit que no es un merge del lote con lo revisado (commit=): el lote para y no abre el PR final; lo decide una persona",
+        en: "the batch branch has a commit that is not a batch merge of reviewed work (commit=): the batch stops and does not open the final PR; a person decides",
+    }
+    INTERFERIDA {
+        es: "la rama de la tarea en origin ya no esta en el commit revisado: el lote para sin integrar",
+        en: "the task branch on origin is no longer at the reviewed commit: the batch stops without merging",
+    }
+    SIN_DEVELOP {
+        es: "no hay origin/develop de donde sacar la rama del lote",
+        en: "there is no origin/develop to branch the batch from",
+    }
+    SIN_ORIGIN {
+        es: "el repo no tiene remoto origin: el lote necesita la plataforma",
+        en: "the repo has no origin remote: the batch needs the platform",
+    }
+    CREDENCIAL_DE_PERSONA {
+        es: "el lote no se lanza con la credencial de la persona en el entorno (TC2_TOKEN_PERSONA o su App; ADR F1-16 D2a, mientras A5 siga abierto): lanzalo en una sesion sin ella",
+        en: "the batch is not run with the person's credential in the environment (TC2_TOKEN_PERSONA or their App; ADR F1-16 D2a, while A5 is open): run it in a session without it",
+    }
+    DIARIO_ILEGIBLE {
+        es: "el diario {ruta} de la rama de estado no se entiende: no se adivina, el lote para",
+        en: "the log {ruta} in the state branch cannot be read: nothing is guessed, the batch stops",
+    }
+    LOTE_YA_EXISTE {
+        es: "ya hay un lote {nombre} con otras tareas: elige otro --nombre",
+        en: "there is already a batch {nombre} with other tasks: choose another --nombre",
+    }
+    SIN_DIARIO {
+        es: "el lote {nombre} no tiene diario: lanzalo con tc2 lote",
+        en: "batch {nombre} has no log: launch it with tc2 lote",
+    }
+    DE_OTRO_LOTE {
+        es: "la tarea {id} ya es de otro lote (base:)",
+        en: "task {id} already belongs to another batch (base:)",
+    }
+    EMPEZADA_FUERA {
+        es: "la tarea {id} ya tiene rama de trabajo fuera del lote: no se le cambia la base",
+        en: "task {id} already has a work branch outside the batch: its base is not changed",
+    }
+}
diff --git a/crates/tc2/src/i18n/catalogo/mod.rs b/crates/tc2/src/i18n/catalogo/mod.rs
index 2c291227..7ee32af5 100644
--- a/crates/tc2/src/i18n/catalogo/mod.rs
+++ b/crates/tc2/src/i18n/catalogo/mod.rs
@@ -42,6 +42,7 @@ modulos!(
     identidad,
     importar,
     init,
+    lote,
     plan,
     plataforma,
     progreso,
diff --git a/crates/tc2/src/i18n/catalogo/plataforma.rs b/crates/tc2/src/i18n/catalogo/plataforma.rs
index 4d4c4803..f3bb7727 100644
--- a/crates/tc2/src/i18n/catalogo/plataforma.rs
+++ b/crates/tc2/src/i18n/catalogo/plataforma.rs
@@ -156,6 +156,14 @@ crate::i18n::textos! {
         es: "el titulo no puede estar vacio ni llevar controles",
         en: "the title cannot be empty or contain control characters",
     }
+    INTEGRAR_SIN_TAREA {
+        es: "integrar-en-lote necesita el ID TASK-NNN de la tarea para el trailer Tarea: del merge",
+        en: "integrar-en-lote needs the task ID TASK-NNN for the Tarea: trailer of the merge",
+    }
+    BASE_NO_ES_LOTE {
+        es: "integrar-en-lote solo mergea un PR contra una rama lote/<nombre>, y este va contra {base}: el merge en develop o main es de la persona",
+        en: "integrar-en-lote only merges a PR into a lote/<name> branch, and this one targets {base}: merging into develop or main is up to the person",
+    }
     SHA_ESPERADO_COMPLETO {
         es: "el sha esperado tiene que ser completo (40 o 64 hex en minusculas)",
         en: "the expected sha must be complete (40 or 64 lowercase hex)",
diff --git a/crates/tc2/src/lib.rs b/crates/tc2/src/lib.rs
index 7311bd8c..e93ed391 100644
--- a/crates/tc2/src/lib.rs
+++ b/crates/tc2/src/lib.rs
@@ -23,7 +23,7 @@
 //! `approve`, F4-2) y [`revision`] (`review`, F6-2) y [`seleccion`]
 //! (`revisoras`, revisoras y modelo de F1-15, F6-3) y [`hallazgos`]
 //! (`hallazgos`, hallazgos con evidencia, F6-4) y [`auto`] (el orquestador
-//! del modo automatico, F4-4). Las capas
+//! del modo automatico, F4-4) y [`lote`] (`lote`, F4-7). Las capas
 //! que vienen entran como modulos de esta biblioteca.
 
 pub mod actualizar_cli;
@@ -53,6 +53,7 @@ pub mod init;
 pub mod instalacion;
 pub mod inventario;
 mod lectura;
+pub mod lote;
 pub mod plan;
 mod plan_dato;
 pub mod plataforma;
@@ -195,6 +196,7 @@ where
             orden_review(&resto, e)
         }),
         auto::NOMBRE => de_una_tarea(auto::NOMBRE, (json, idioma), |e| orden_auto(&resto, e)),
+        lote::NOMBRE => de_una_tarea(lote::NOMBRE, (json, idioma), |e| orden_lote(&resto, e)),
         seleccion::orden::NOMBRE => orden_revisoras(&resto).salida_en(json, idioma),
         seleccion::orden::SELECCION => orden_seleccion(&resto).salida_en(json, idioma),
         hallazgos::orden::NOMBRE => hallazgos::orden::orden(&resto, json, idioma),
@@ -331,7 +333,10 @@ fn orden_git(orden: &str, args: &[String]) -> Informe {
         let rutas: Vec<&str> = rutas.iter().map(String::as_str).collect();
         git::guardar(&g, &dir, mensaje, &rutas)
     } else if args.is_empty() {
-        git::actualizar_rama(&g, &dir, &git::ESPERAS_PUSH)
+        match base_de_la_rama_actual(&g, &dir, orden) {
+            Ok(base) => git::actualizar_rama(&g, &dir, &base, &git::ESPERAS_PUSH),
+            Err(i) => i,
+        }
     } else {
         Informe::nuevo(orden, Resultado::Uso)
             .con("motivo", "argumentos-de-mas")
@@ -339,6 +344,37 @@ fn orden_git(orden: &str, args: &[String]) -> Informe {
     }
 }
 
+/// La base en `origin` de la rama actual de `dir` (F4-7): la de la tarea
+/// de la rama de estado que tiene esa `rama:` ([`tarea::base_de`], la de su
+/// lote si va en uno) y, sin rama de estado o sin tarea con esa rama, la del
+/// prefijo. Un fallo al leer el estado falla cerrado: no se adivina la base.
+fn base_de_la_rama_actual(
+    g: &git::Git,
+    dir: &std::path::Path,
+    op: &str,
+) -> Result<String, Informe> {
+    let Some(rama) = git::rama_actual(g, dir, op)? else {
+        // Sin rama, `actualizar-rama` lo rechaza con su motivo.
+        return Ok(git::en_origin(tarea::base_de(None, "")));
+    };
+    let vista = match estado::leer(g, dir) {
+        Ok(v) => v,
+        Err(i) if i.valor("motivo") == Some("sin-rama-de-estado") => {
+            return Ok(git::en_origin(tarea::base_de(None, &rama)));
+        }
+        Err(i) => return Err(i.renombrado(op)),
+    };
+    let leidas =
+        estado::tareas(&vista, &estado::Estado::rutas(&vista)).map_err(|f| f.informe(op))?;
+    let base = leidas.iter().find_map(|(_, d)| match d {
+        Ok(tarea::Documento::Formato2(t, _)) if t.rama.as_deref() == Some(rama.as_str()) => {
+            t.base.clone()
+        }
+        _ => None,
+    });
+    Ok(git::en_origin(tarea::base_de(base.as_deref(), &rama)))
+}
+
 /// `identidad [--json]` (F2-13) en la carpeta actual, con el terminal y los
 /// tokens del proceso.
 fn orden_identidad(args: &[String]) -> Informe {
@@ -503,6 +539,18 @@ fn orden_auto(args: &[String], e: &toma::Entorno<'_>) -> Informe {
     con_plataforma(e, |r| auto::orden(args, r))
 }
 
+/// `lote [--json] ... --nombre <n>` (F4-7): con el entorno de `review`, como
+/// `auto`, y nunca con la credencial de la persona en el entorno (D2a de
+/// F1-16, mientras A5 siga abierto).
+fn orden_lote(args: &[String], e: &toma::Entorno<'_>) -> Informe {
+    if lote::con_credencial_de_persona(|v| std::env::var(v).ok()) {
+        return Informe::nuevo(lote::NOMBRE, Resultado::Rechazada)
+            .con("motivo", "credencial-de-persona")
+            .diagnostico(&i18n::catalogo::lote::CREDENCIAL_DE_PERSONA);
+    }
+    con_plataforma(e, |r| lote::orden(args, r))
+}
+
 /// El entorno de `review` sobre el de `e`, con el adaptador de la
 /// plataforma de `origin`.
 fn con_plataforma(
diff --git a/crates/tc2/src/lote/diario.rs b/crates/tc2/src/lote/diario.rs
new file mode 100644
index 00000000..1b721ff5
--- /dev/null
+++ b/crates/tc2/src/lote/diario.rs
@@ -0,0 +1,344 @@
+//! Diario `lotes/<nombre>.yml` de un lote en la rama de estado (ADR F1-16,
+//! decision 12; F4-7 solo escribe `lanzado`, `empezada`, `integrada`,
+//! `parada` y `pr-final`). Se escribe por el punto unico de escritura
+//! ([`crate::estado::transaccion`]) con su CAS: un segundo lanzamiento con
+//! el mismo nombre y otras tareas se rechaza.
+//!
+//! Forma: `nombre`, `desde` (el commit de `develop` del que salio la rama del
+//! lote), `tareas` (el orden de `planificar`) y `eventos`, una lista de
+//! mapas en flujo (JSON, que tambien es YAML). Se lee con el YAML estricto
+//! del proyecto; un diario que no se entiende falla cerrado.
+//!
+//! [`Anotar`] con `empezada` reserva ademas la tarea para el lote: escribe
+//! `base: lote/<nombre>` en su `tarea.md` (D2a de TASK-086), de donde la
+//! leen `start`, `review`, `auto` y `actualizar-rama`.
+
+use serde::{Deserialize, Serialize};
+
+use crate::estado::{Cambio, Estado, Fallo, Operacion};
+use crate::i18n::Mensaje;
+use crate::i18n::catalogo::lote as txt;
+use crate::tarea::{self, EN_DISENO, PLANIFICADA};
+
+/// Ruta del diario del lote `nombre` en la rama de estado.
+pub fn ruta(nombre: &str) -> String {
+    format!("lotes/{nombre}.yml")
+}
+
+/// Un evento del diario.
+#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
+#[serde(deny_unknown_fields)]
+pub struct Evento {
+    /// `lanzado`, `empezada`, `integrada`, `parada` o `pr-final`.
+    pub evento: String,
+    /// Instante ISO.
+    pub fecha: String,
+    /// La tarea, si es de una.
+    #[serde(default, skip_serializing_if = "Option::is_none")]
+    pub id: Option<String>,
+    /// El head revisado que se integro (`integrada`).
+    #[serde(default, skip_serializing_if = "Option::is_none")]
+    pub sha: Option<String>,
+    /// El PR (`integrada`, `pr-final`).
+    #[serde(default, skip_serializing_if = "Option::is_none")]
+    pub pr: Option<u64>,
+    /// Por que paro (`parada`).
+    #[serde(default, skip_serializing_if = "Option::is_none")]
+    pub motivo: Option<String>,
+}
+
+impl Evento {
+    /// Evento `evento` en `ahora` (segundos desde 1970).
+    pub fn nuevo(evento: &str, ahora: u64) -> Self {
+        Self {
+            evento: evento.to_owned(),
+            fecha: crate::fecha::instante(ahora),
+            id: None,
+            sha: None,
+            pr: None,
+            motivo: None,
+        }
+    }
+
+    /// Con la tarea `id`.
+    pub fn de(mut self, id: &str) -> Self {
+        self.id = Some(id.to_owned());
+        self
+    }
+
+    /// Lo que lo identifica, sin la fecha: dos iguales no se repiten.
+    fn clave(&self) -> (&str, Option<&str>, Option<&str>, Option<u64>, Option<&str>) {
+        (
+            &self.evento,
+            self.id.as_deref(),
+            self.sha.as_deref(),
+            self.pr,
+            self.motivo.as_deref(),
+        )
+    }
+}
+
+/// El diario leido.
+#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
+#[serde(deny_unknown_fields)]
+pub struct Diario {
+    /// Nombre del lote.
+    pub nombre: String,
+    /// Commit de `origin/develop` del que salio `lote/<nombre>`.
+    pub desde: String,
+    /// Las tareas del lote en su orden.
+    pub tareas: Vec<String>,
+    /// Los eventos, del mas antiguo al mas nuevo.
+    pub eventos: Vec<Evento>,
+}
+
+impl Diario {
+    /// Lee el diario de su texto; `None` si no se entiende (falla cerrado).
+    pub fn de_texto(texto: &str) -> Option<Self> {
+        serde_saphyr::from_str_with_options(texto, crate::yaml::opciones()).ok()
+    }
+
+    /// El texto del diario (una linea por evento).
+    pub fn texto(&self) -> String {
+        let mut s = format!(
+            "# Diario del lote {} (tc2 lote, F4-7)\nnombre: {}\ndesde: {}\ntareas: {}\neventos:\n",
+            self.nombre,
+            json(&self.nombre),
+            json(&self.desde),
+            json(&self.tareas),
+        );
+        for e in &self.eventos {
+            s.push_str("  - ");
+            s.push_str(&json(e));
+            s.push('\n');
+        }
+        s
+    }
+
+    /// Las tareas integradas segun el diario, con su sha, en orden.
+    pub fn integradas(&self) -> Vec<(&str, &str)> {
+        self.eventos
+            .iter()
+            .filter(|e| e.evento == INTEGRADA)
+            .filter_map(|e| Some((e.id.as_deref()?, e.sha.as_deref()?)))
+            .collect()
+    }
+
+    /// El PR final, si se abrio.
+    pub fn pr_final(&self) -> Option<u64> {
+        self.eventos
+            .iter()
+            .rev()
+            .find(|e| e.evento == PR_FINAL)
+            .and_then(|e| e.pr)
+    }
+}
+
+/// `v` en una linea JSON (que tambien es YAML). Cadenas, numeros, listas y
+/// mapas de cadena: no falla; si fallara, `null` y la lectura lo rechaza.
+fn json<T: Serialize>(v: &T) -> String {
+    serde_json::to_string(v).unwrap_or_else(|_| "null".to_owned())
+}
+
+/// Evento del lanzamiento.
+pub const LANZADO: &str = "lanzado";
+/// Evento de la reserva de una tarea para el lote.
+pub const EMPEZADA: &str = "empezada";
+/// Evento del merge de una tarea en `lote/<nombre>`.
+pub const INTEGRADA: &str = "integrada";
+/// Evento de una parada del lote.
+pub const PARADA: &str = "parada";
+/// Evento del PR final contra `develop`.
+pub const PR_FINAL: &str = "pr-final";
+
+/// El diario del lote `nombre` de `estado`: `Ok(None)` si no existe; un
+/// texto que no se entiende es un rechazo (no se adivina).
+pub fn leer(estado: &dyn Estado, nombre: &str) -> Result<Option<Diario>, Fallo> {
+    let Some(texto) = estado.leer(&ruta(nombre))? else {
+        return Ok(None);
+    };
+    match Diario::de_texto(&texto) {
+        Some(d) if d.nombre == nombre => Ok(Some(d)),
+        _ => Err(Fallo::rechazada(
+            "diario-ilegible",
+            Mensaje::nuevo(&txt::DIARIO_ILEGIBLE).con("ruta", ruta(nombre)),
+        )),
+    }
+}
+
+/// Las tareas que el diario de `base` (una rama `lote/<nombre>`) da por
+/// integradas: para `start` (F3-6), una dependencia integrada en el lote de
+/// la tarea esta cumplida, como si estuviera terminada (la tarea sale de la
+/// rama del lote, que ya la tiene). Sin lote, ninguna.
+pub fn integradas_en(estado: &dyn Estado, base: Option<&str>) -> Result<Vec<String>, Fallo> {
+    let Some(nombre) = base.and_then(|b| b.strip_prefix(tarea::PREFIJO_LOTE)) else {
+        return Ok(Vec::new());
+    };
+    Ok(leer(estado, nombre)?
+        .map(|d| {
+            d.integradas()
+                .iter()
+                .map(|(id, _)| (*id).to_owned())
+                .collect()
+        })
+        .unwrap_or_default())
+}
+
+/// Nombre de las operaciones del diario en la rama de estado.
+pub const OPERACION: &str = "lote";
+
+/// Lanza el lote: crea su diario con el evento `lanzado`. Si ya existe con
+/// las mismas tareas y `desde`, nada que hacer (repetir converge); con
+/// otras, `rechazada motivo=lote-ya-existe` (la reserva del nombre, CAS).
+pub struct Lanzar {
+    /// El diario nuevo.
+    pub diario: Diario,
+}
+
+impl Lanzar {
+    /// El lanzamiento de `nombre` desde `desde` con `tareas`, en `ahora`.
+    pub fn nuevo(nombre: &str, desde: &str, tareas: &[String], ahora: u64) -> Self {
+        Self {
+            diario: Diario {
+                nombre: nombre.to_owned(),
+                desde: desde.to_owned(),
+                tareas: tareas.to_vec(),
+                eventos: vec![Evento::nuevo(LANZADO, ahora)],
+            },
+        }
+    }
+}
+
+impl Operacion for Lanzar {
+    fn nombre(&self) -> &str {
+        OPERACION
+    }
+
+    fn anotacion(&self) -> String {
+        format!("{OPERACION}|{}|{LANZADO}", self.diario.nombre)
+    }
+
+    fn exige_red(&self) -> bool {
+        // Reserva el nombre del lote: sin red falla (D2b de F1-2).
+        true
+    }
+
+    fn aplicar(&self, estado: &dyn Estado) -> Result<Vec<Cambio>, Fallo> {
+        let d = &self.diario;
+        match leer(estado, &d.nombre)? {
+            Some(previo) if previo.tareas == d.tareas && previo.desde == d.desde => Ok(Vec::new()),
+            Some(_) => Err(Fallo::rechazada(
+                "lote-ya-existe",
+                Mensaje::nuevo(&txt::LOTE_YA_EXISTE).con("nombre", d.nombre.as_str()),
+            )),
+            None => Ok(vec![Cambio::nuevo(ruta(&d.nombre), d.texto())]),
+        }
+    }
+}
+
+/// Anade un evento al diario del lote (sin repetir uno igual). Con
+/// `empezada`, reserva la tarea: `base: lote/<nombre>` en su `tarea.md`,
+/// solo si aun no tiene rama de trabajo (`planificada` o `en-diseno`) y no
+/// es de otro lote.
+pub struct Anotar {
+    /// Nombre del lote.
+    pub nombre: String,
+    /// El evento.
+    pub evento: Evento,
+}
+
+impl Operacion for Anotar {
+    fn nombre(&self) -> &str {
+        OPERACION
+    }
+
+    fn anotacion(&self) -> String {
+        format!(
+            "{OPERACION}|{}|{}|{}",
+            self.nombre,
+            self.evento.evento,
+            self.evento.id.as_deref().unwrap_or("-")
+        )
+    }
+
+    fn exige_red(&self) -> bool {
+        true
+    }
+
+    fn aplicar(&self, estado: &dyn Estado) -> Result<Vec<Cambio>, Fallo> {
+        let Some(mut d) = leer(estado, &self.nombre)? else {
+            return Err(Fallo::rechazada(
+                "sin-diario",
+                Mensaje::nuevo(&txt::SIN_DIARIO).con("nombre", self.nombre.as_str()),
+            ));
+        };
+        let mut cambios = Vec::new();
+        if self.evento.evento == EMPEZADA
+            && let Some(id) = self.evento.id.as_deref()
+            && let Some(c) = reservar(estado, id, &format!("{}{}", tarea::PREFIJO_LOTE, d.nombre))?
+        {
+            cambios.push(c);
+        }
+        // Un evento igual al ultimo de su clase no se repite (repetir la
+        // orden converge).
+        let repetido = d
+            .eventos
+            .iter()
+            .rev()
+            .find(|e| e.evento == self.evento.evento && e.id == self.evento.id)
+            .is_some_and(|e| e.clave() == self.evento.clave());
+        if !repetido {
+            d.eventos.push(self.evento.clone());
+            cambios.push(Cambio::nuevo(ruta(&d.nombre), d.texto()));
+        }
+        Ok(cambios)
+    }
+}
+
+/// `base: <rama>` en el `tarea.md` de `id`, o nada si ya la tiene.
+fn reservar(estado: &dyn Estado, id: &str, rama: &str) -> Result<Option<Cambio>, Fallo> {
+    let (mut t, cuerpo) = crate::estado::tarea_de(estado, id)?;
+    match t.base.as_deref() {
+        Some(b) if b == rama => return Ok(None),
+        Some(_) => {
+            return Err(Fallo::de_tarea(
+                "de-otro-lote",
+                Mensaje::nuevo(&txt::DE_OTRO_LOTE),
+                id,
+            ));
+        }
+        None => {}
+    }
+    if ![PLANIFICADA, EN_DISENO].contains(&t.estado.as_str()) {
+        return Err(Fallo::de_tarea(
+            "empezada-fuera",
+            Mensaje::nuevo(&txt::EMPEZADA_FUERA),
+            id,
+        ));
+    }
+    t.base = Some(rama.to_owned());
+    Ok(Some(Cambio::nuevo(
+        format!("{id}/tarea.md"),
+        t.escribir(&cuerpo),
+    )))
+}
+
+#[cfg(test)]
+mod tests {
+    use super::*;
+
+    /// El diario se escribe en una linea por evento y se vuelve a leer igual.
+    #[test]
+    fn ida_y_vuelta() {
+        let mut d = Lanzar::nuevo("noche", &"a".repeat(40), &["TASK-001".to_owned()], 0).diario;
+        let mut e = Evento::nuevo(INTEGRADA, 60).de("TASK-001");
+        e.sha = Some("b".repeat(40));
+        e.pr = Some(12);
+        d.eventos.push(e);
+        let texto = d.texto();
+        assert!(texto.contains("\n  - {\"evento\":\"integrada\""), "{texto}");
+        assert_eq!(Diario::de_texto(&texto), Some(d.clone()));
+        assert_eq!(d.integradas(), [("TASK-001", "b".repeat(40).as_str())]);
+        assert_eq!(Diario::de_texto("nombre: [\n"), None);
+    }
+}
diff --git a/crates/tc2/src/lote/mod.rs b/crates/tc2/src/lote/mod.rs
new file mode 100644
index 00000000..23c7b1ce
--- /dev/null
+++ b/crates/tc2/src/lote/mod.rs
@@ -0,0 +1,533 @@
+//! `tc2 lote [--json] <TASK-a..TASK-b | TASK-a TASK-b ...> --nombre <n>`
+//! (F4-7; RF-27, RR-18; ADR F1-16): una secuencia de tareas sin preguntas,
+//! cada una integrada en `lote/<nombre>` (la siguiente ve el codigo de la
+//! anterior) y un unico PR del lote contra `develop` que mergea la persona.
+//!
+//! Es un adaptador sobre el paso de `tc2 auto` (F4-4), no un segundo
+//! orquestador: un paso por llamada y sin estado propio (D1a de TASK-086).
+//! Cada llamada lee los hechos (la rama de estado, el diario
+//! `lotes/<nombre>.yml` y el primer padre de `lote/<nombre>`), deduce lo que
+//! toca ([`paso::siguiente_paso`]) y hace una cosa:
+//!
+//! - `crear-rama-lote`: reserva el diario (`lanzado`, CAS del nombre) y crea
+//!   `lote/<nombre>` en `origin` desde `origin/develop`, con el agente;
+//! - `reservar`: `base: lote/<nombre>` en el `tarea.md` de la siguiente
+//!   (`empezada`): desde ahi `start`, `review`, `auto` y `actualizar-rama`
+//!   usan esa base;
+//! - `tarea`: un paso de [`auto::auto_con`] en modo `automatico` (D4a); lo
+//!   que siga (`accion=continuar`, con `delegar=`) pasa tal cual a quien
+//!   llama; `merge-pr` en verde se integra (`integrar-en-lote` con el sha
+//!   revisado, tras comprobar que la rama en `origin` sigue en el); cualquier
+//!   otra parada **para el lote** (D3a: apartar, presupuesto, `--reanudar` e
+//!   informe son de TASK-087);
+//! - `final`: con todas integradas, el PR de `lote/<nombre>` contra
+//!   `develop` (`pr-final`); `fin`: ya abierto, lo mergea la persona.
+//!
+//! Antes de cualquier paso, [`primer_padre::integradas`] (D3a de F1-16): un
+//! commit ajeno en `lote/<nombre>` para el lote y el PR final no se abre.
+//!
+//! Linea: `lote <resultado> nombre= etapa= accion= [tarea=] [motivo=] [pr=]
+//! [orden=] [fuera=]` y, en `etapa=tarea`, las claves de `auto`.
+
+pub mod diario;
+pub mod paso;
+pub mod planificar;
+mod primer_padre;
+
+use std::collections::BTreeMap;
+
+use crate::carril::Accion;
+use crate::contrato::{Informe, Resultado};
+use crate::estado::{self, Estado, Fallo, como_orden};
+use crate::git;
+use crate::grafo::Nodo;
+use crate::i18n::Mensaje;
+use crate::i18n::catalogo::lote as txt;
+use crate::plataforma::Rol;
+use crate::revision;
+use crate::tarea::{PREFIJO_LOTE, Tarea};
+
+use diario::{Anotar, Diario, Evento, Lanzar};
+use paso::{Hechos, Paso, TrasAuto};
+
+/// Nombre de la orden.
+pub const NOMBRE: &str = "lote";
+
+/// Tareas de un lote como mucho.
+const MAX_TAREAS: usize = 100;
+
+/// Lo que pide la orden: el nombre del lote y sus tareas, en el orden dado.
+#[derive(Debug, Clone, PartialEq, Eq)]
+pub struct Pedido {
+    /// `<nombre>` de `lote/<nombre>`.
+    pub nombre: String,
+    /// IDs, sin repetir.
+    pub ids: Vec<String>,
+}
+
+/// Lee los argumentos (sin `--json`): `--nombre <n>` y un rango
+/// `TASK-a..TASK-b` (mismas cifras, sin sufijo) o una lista de IDs. El
+/// error es el `motivo=` del uso.
+pub fn pedido_de(args: &[String]) -> Result<Pedido, &'static str> {
+    let mut nombre = None;
+    let mut resto = Vec::new();
+    let mut it = args.iter();
+    while let Some(a) = it.next() {
+        if a == "--nombre" {
+            nombre = Some(it.next().ok_or("sin-nombre")?.clone());
+        } else {
+            resto.push(a.as_str());
+        }
+    }
+    let nombre = nombre.ok_or("sin-nombre")?;
+    if !crate::tarea::rama_de_lote_valida(&format!("{PREFIJO_LOTE}{nombre}")) {
+        return Err("nombre-invalido");
+    }
+    let ids = match resto.as_slice() {
+        [] => return Err("sin-tareas"),
+        [r] if r.contains("..") => rango(r).ok_or("rango-invalido")?,
+        lista => {
+            let mut v: Vec<String> = Vec::new();
+            for id in lista {
+                if !crate::tarea::id_valido(id) {
+                    return Err("id-invalido");
+                }
+                if v.iter().any(|x| x == id) {
+                    return Err("id-repetido");
+                }
+                v.push((*id).to_owned());
+            }
+            v
+        }
+    };
+    if ids.len() > MAX_TAREAS {
+        return Err("demasiadas-tareas");
+    }
+    Ok(Pedido { nombre, ids })
+}
+
+/// `TASK-a..TASK-b` con las mismas cifras y sin sufijo, `a <= b`.
+fn rango(r: &str) -> Option<Vec<String>> {
+    let (a, b) = r.split_once("..")?;
+    let cifras = |id: &str| -> Option<(usize, u64)> {
+        let n = id.strip_prefix("TASK-")?;
+        (crate::tarea::id_valido(id) && n.bytes().all(|c| c.is_ascii_digit()))
+            .then(|| Some((n.len(), n.parse().ok()?)))
+            .flatten()
+    };
+    let ((ancho, desde), (ancho_b, hasta)) = (cifras(a)?, cifras(b)?);
+    if ancho != ancho_b || desde > hasta || hasta - desde >= MAX_TAREAS as u64 {
+        return None;
+    }
+    Some(
+        (desde..=hasta)
+            .map(|n| format!("TASK-{n:0ancho$}"))
+            .collect(),
+    )
+}
+
+/// D2a de F1-16, mientras F1-8 A5 siga abierto: el lote no se lanza en una
+/// sesion con la credencial de la persona (su token o su App) en el entorno
+/// que da `leer`, con o sin terminal.
+pub fn con_credencial_de_persona(leer: impl Fn(&str) -> Option<String>) -> bool {
+    let hay = |v: &str| leer(v).is_some_and(|x| !x.trim().is_empty());
+    hay(Rol::Persona.variable())
+        || Rol::Persona
+            .variables_app()
+            .is_some_and(|(a, b)| hay(a) || hay(b))
+}
+
+/// `lote ...` (sin `--json`, que quita `lib.rs`). El entorno es el de
+/// `review`, como `auto`.
+pub fn orden(args: &[String], e: &revision::Entorno<'_>) -> Informe {
+    match pedido_de(args) {
+        Ok(p) => lote_en(e, &p),
+        Err(motivo) => Informe::nuevo(NOMBRE, Resultado::Uso)
+            .con("motivo", motivo)
+            .diagnostico(&txt::USO_LOTE),
+    }
+}
+
+/// Un paso del lote `p` en el repo de `e`.
+pub fn lote_en(e: &revision::Entorno<'_>, p: &Pedido) -> Informe {
+    let i = match Lote::nuevo(e, p).and_then(|l| l.paso()) {
+        Ok(i) | Err(i) => i,
+    };
+    como_orden(i, NOMBRE, "nombre", &p.nombre)
+}
+
+/// Una linea del lote.
+fn linea(r: Resultado, etapa: &str, accion: Accion) -> Informe {
+    Informe::nuevo(NOMBRE, r)
+        .con("etapa", etapa)
+        .con("accion", accion.nombre())
+}
+
+/// Lo que comparte una llamada.
+struct Lote<'a> {
+    e: &'a revision::Entorno<'a>,
+    p: &'a Pedido,
+    principal: std::path::PathBuf,
+    /// `lote/<nombre>`.
+    rama: String,
+    tareas: Vec<Tarea>,
+    plan: planificar::Plan,
+    diario: Option<Diario>,
+}
+
+impl<'a> Lote<'a> {
+    /// Lee los hechos: el remoto, las tareas, sus dependencias de fuera, la
+    /// configuracion, el plan y el diario.
+    fn nuevo(e: &'a revision::Entorno<'a>, p: &'a Pedido) -> Result<Self, Informe> {
+        let b = e.base;
+        let principal = git::traer(b.git, b.dir, NOMBRE)?;
+        let vista = estado::leer(b.git, b.dir)?;
+        let config = crate::config::de_base_o_suelo(b.git, &principal, NOMBRE)?;
+        let tareas = p
+            .ids
+            .iter()
+            .map(|id| estado::tarea_de(&vista, id).map(|(t, _)| t))
+            .collect::<Result<Vec<_>, Fallo>>()
+            .map_err(|f| f.informe(NOMBRE))?;
+        let mut externas: BTreeMap<String, Option<String>> = BTreeMap::new();
+        for d in tareas.iter().flat_map(|t| &t.dependencias) {
+            if p.ids.contains(d) || externas.contains_key(d) {
+                continue;
+            }
+            let texto = vista
+                .leer(&format!("{d}/tarea.md"))
+                .map_err(|f| f.informe(NOMBRE))?;
+            // La regla de `start`: una que no existe no bloquea; una
+            // ilegible o descartada, si.
+            let e = texto.map(|x| match crate::tarea::leer(&x) {
+                Ok(doc) => match Nodo::de(&doc).estado() {
+                    Some(s) => s.to_owned(),
+                    None => crate::tarea::DESCARTADA.to_owned(),
+                },
+                Err(_) => "ilegible".to_owned(),
+            });
+            externas.insert(d.clone(), e);
+        }
+        let rama = format!("{PREFIJO_LOTE}{}", p.nombre);
+        let refs: Vec<&Tarea> = tareas.iter().collect();
+        let plan = planificar::planificar(&rama, &refs, &externas, &config);
+        let diario = diario::leer(&vista, &p.nombre).map_err(|f| f.informe(NOMBRE))?;
+        Ok(Self {
+            e,
+            p,
+            principal,
+            rama,
+            tareas,
+            plan,
+            diario,
+        })
+    }
+
+    /// Las claves del plan: el orden y lo que no entra.
+    fn con_plan(&self, i: Informe) -> Informe {
+        let i = i.con_lista("orden", self.plan.orden.clone());
+        if self.plan.fuera.is_empty() {
+            return i;
+        }
+        i.con_lista(
+            "fuera",
+            self.plan
+                .fuera
+                .iter()
+                .map(|(id, m)| format!("{id}:{m}"))
+                .collect(),
+        )
+    }
+
+    /// Una parada del lote que no viene de `auto`: `rechazada` con motivo.
+    fn parar(&self, motivo: &str, m: Mensaje) -> Informe {
+        linea(Resultado::Rechazada, "parar", Accion::Detener)
+            .con("motivo", motivo)
+            .diagnostico(m)
+    }
+
+    fn paso(&self) -> Result<Informe, Informe> {
+        let g = self.e.base.git;
+        // Con el PR final abierto el lote ya acabo: las tareas pueden estar
+        // terminadas y la rama borrada, y no se mira nada mas.
+        let pr_final = self.diario.as_ref().and_then(Diario::pr_final);
+        if pr_final.is_none() && self.plan.orden.is_empty() {
+            return Ok(self.con_plan(self.parar("nada-que-integrar", Mensaje::nuevo(&txt::NADA))));
+        }
+        let punta = git::en_origin(&self.rama);
+        let rama_creada = git::commit_de(g, &self.principal, NOMBRE, &punta)?.is_some();
+        let integradas = match &self.diario {
+            Some(_) if pr_final.is_some() => Vec::new(),
+            // El manifiesto se fija al lanzar: si el plan cambio, para.
+            Some(d) if d.tareas != self.plan.orden => {
+                return Ok(self.con_plan(
+                    self.parar("manifiesto-cambiado", Mensaje::nuevo(&txt::MANIFIESTO)),
+                ));
+            }
+            Some(d) if rama_creada => {
+                match primer_padre::integradas(g, &self.principal, NOMBRE, &punta, d)? {
+                    Ok(v) => v,
+                    Err(sha) => {
+                        return Ok(self
+                            .parar("lote-con-commits-ajenos", Mensaje::nuevo(&txt::AJENOS))
+                            .con("commit", sha));
+                    }
+                }
+            }
+            Some(_) => Vec::new(),
+            None if rama_creada => {
+                return Ok(self.parar("rama-de-lote-ajena", Mensaje::nuevo(&txt::AJENOS)));
+            }
+            None => Vec::new(),
+        };
+        let reservadas: Vec<String> = self
+            .tareas
+            .iter()
+            .filter(|t| t.base.as_deref() == Some(self.rama.as_str()))
+            .map(|t| t.id.clone())
+            .collect();
+        let h = Hechos {
+            rama_creada,
+            orden: &self.plan.orden,
+            integradas: &integradas,
+            reservadas: &reservadas,
+            pr_final,
+        };
+        match paso::siguiente_paso(&h) {
+            Paso::CrearRama => self.crear_rama(),
+            Paso::Reservar(id) => {
+                self.anotar(Evento::nuevo(diario::EMPEZADA, self.e.base.ahora).de(&id))?;
+                Ok(linea(Resultado::Ok, "reservar", Accion::Continuar).con("tarea", id))
+            }
+            Paso::Tarea(id) => self.tarea(&id),
+            Paso::Final => self.final_(),
+            Paso::Fin(pr) => Ok(linea(Resultado::Esperando, "fin", Accion::Detener)
+                .con("motivo", "merge-pr")
+                .con("pr", pr.to_string())),
+        }
+    }
+
+    /// Escribe `op` por el punto unico de escritura; `ok` o `sin-cambios`.
+    fn escribir(&self, op: &dyn estado::Operacion) -> Result<(), Informe> {
+        let b = self.e.base;
+        let t = crate::roadmap::transaccion_con_roadmap(b.git, b.dir, b.catalogo, op);
+        match t.resultado {
+            Resultado::Ok | Resultado::SinCambios => Ok(()),
+            _ => Err(t),
+        }
+    }
+
+    fn anotar(&self, evento: Evento) -> Result<(), Informe> {
+        self.escribir(&Anotar {
+            nombre: self.p.nombre.clone(),
+            evento,
+        })
+    }
+
+    /// El diario (`lanzado`) y `lote/<nombre>` en `origin` desde
+    /// `origin/develop`, con el agente.
+    fn crear_rama(&self) -> Result<Informe, Informe> {
+        let b = self.e.base;
+        let desde = match &self.diario {
+            Some(d) => d.desde.clone(),
+            None => git::commit_de(b.git, &self.principal, NOMBRE, &git::en_origin("develop"))?
+                .ok_or_else(|| self.parar("sin-develop", Mensaje::nuevo(&txt::SIN_DEVELOP)))?,
+        };
+        self.escribir(&Lanzar::nuevo(
+            &self.p.nombre,
+            &desde,
+            &self.plan.orden,
+            b.ahora,
+        ))?;
+        let Some(url) = git::estado::url_origin(b.git, &self.principal, NOMBRE)? else {
+            return Err(self.parar("plataforma", Mensaje::nuevo(&txt::SIN_ORIGIN)));
+        };
+        let p = (self.e.conectar)()?;
+        let agente = b.git.derivado(p.entorno_push(&url)?);
+        let refspec = format!("{desde}:refs/heads/{}", self.rama);
+        let pub_ =
+            git::remoto::publicar(&agente, &self.principal, NOMBRE, &refspec, self.e.esperas)?;
+        if !matches!(pub_.resultado, Resultado::Ok | Resultado::SinCambios) {
+            return Err(Informe::nuevo(NOMBRE, pub_.resultado)
+                .con("etapa", "crear-rama-lote")
+                .con(
+                    "motivo",
+                    if pub_.motivo.is_empty() {
+                        "push"
+                    } else {
+                        pub_.motivo
+                    },
+                ));
+        }
+        Ok(self.con_plan(
+            linea(Resultado::Ok, "crear-rama-lote", Accion::Continuar)
+                .con("rama", self.rama.as_str())
+                .con("desde", crate::contrato::corto(&desde)),
+        ))
+    }
+
+    /// Un paso de `auto` sobre `id` y lo que toca con su linea.
+    fn tarea(&self, id: &str) -> Result<Informe, Informe> {
+        let a = crate::auto::auto_con(self.e, id, true);
+        match paso::tras_auto(&a) {
+            TrasAuto::Seguir => {
+                let mut i = Informe::nuevo(NOMBRE, a.resultado)
+                    .con("etapa", "tarea")
+                    .con("tarea", id);
+                i.claves
+                    .extend(a.claves.into_iter().filter(|(k, _)| k != "id"));
+                i.diagnostico = a.diagnostico;
+                Ok(i)
+            }
+            TrasAuto::Parar(motivo) => {
+                let mut i = Informe::nuevo(NOMBRE, a.resultado)
+                    .con("etapa", "parar")
+                    .con("accion", Accion::Detener.nombre())
+                    .con("tarea", id)
+                    .con("motivo", motivo.as_str());
+                i.claves.extend(
+                    a.claves
+                        .into_iter()
+                        .filter(|(k, _)| !["id", "accion", "motivo"].contains(&k.as_str())),
+                );
+                i.diagnostico = a.diagnostico;
+                let mut e = Evento::nuevo(diario::PARADA, self.e.base.ahora).de(id);
+                e.motivo = Some(motivo);
+                if self.anotar(e).is_err() {
+                    i = i.con("diario", "no-escrito");
+                }
+                Ok(i)
+            }
+            TrasAuto::Integrar { pr, sha } => self.integrar(id, pr, &sha),
+        }
+    }
+
+    /// `integrar-en-lote` del PR `pr` de `id` en `sha` (el revisado), si la
+    /// rama de la tarea en `origin` sigue en el (D5a: la guarda de
+    /// procedencia acotada; el CAS lo hace la plataforma).
+    fn integrar(&self, id: &str, pr: u64, sha: &str) -> Result<Informe, Informe> {
+        let b = self.e.base;
+        let rama = self
+            .tareas
+            .iter()
+            .find(|t| t.id == id)
+            .and_then(|t| t.rama.clone())
+            .unwrap_or_default();
+        let remota = git::commit_de(b.git, &self.principal, NOMBRE, &git::en_origin(&rama))?;
+        if remota.as_deref() != Some(sha) {
+            return Ok(self
+                .parar("interferida-rama", Mensaje::nuevo(&txt::INTERFERIDA))
+                .con("tarea", id)
+                .con("pr", pr.to_string()));
+        }
+        let p = (self.e.conectar)()?;
+        let r = p.integrar_en_lote(pr, sha, id);
+        if r.resultado != Resultado::Ok {
+            let motivo = match r.valor("motivo") {
+                Some("head-cambiado") => "interferida-cas",
+                Some(m) => m,
+                None => "integrar-en-lote",
+            };
+            let mut i = linea(r.resultado, "parar", Accion::Detener)
+                .con("tarea", id)
+                .con("pr", pr.to_string())
+                .con("motivo", motivo);
+            i.diagnostico = r.diagnostico;
+            return Ok(i);
+        }
+        let mut e = Evento::nuevo(diario::INTEGRADA, b.ahora).de(id);
+        e.sha = Some(sha.to_owned());
+        e.pr = Some(pr);
+        self.anotar(e)?;
+        let mut i = linea(Resultado::Ok, "integrar", Accion::Continuar)
+            .con("tarea", id)
+            .con("pr", pr.to_string());
+        if let Some(c) = r.valor("commit") {
+            i = i.con("commit", c);
+        }
+        Ok(i)
+    }
+
+    /// El PR de `lote/<nombre>` contra `develop` con el agente; lo mergea la
+    /// persona (`merge-pr`, F1-6 decision 4).
+    fn final_(&self) -> Result<Informe, Informe> {
+        let p = (self.e.conectar)()?;
+        let titulo = format!("Lote {}: {} tareas", self.p.nombre, self.plan.orden.len());
+        let cuerpo = format!(
+            "Lote `{}` ({}), abierto por `tc2 lote` (F4-7).\n\n{}\n",
+            self.p.nombre,
+            self.rama,
+            self.plan
+                .orden
+                .iter()
+                .map(|id| format!("- {id}"))
+                .collect::<Vec<_>>()
+                .join("\n")
+        );
+        let r = p.abrir_pr(&self.rama, "develop", &titulo, &cuerpo);
+        let Some(pr) = r.valor("pr").and_then(|n| n.parse::<u64>().ok()) else {
+            return Err(r);
+        };
+        let mut e = Evento::nuevo(diario::PR_FINAL, self.e.base.ahora);
+        e.pr = Some(pr);
+        self.anotar(e)?;
+        Ok(self.con_plan(
+            linea(Resultado::Esperando, "final", Accion::Detener)
+                .con("motivo", "merge-pr")
+                .con("pr", pr.to_string()),
+        ))
+    }
+}
+
+#[cfg(test)]
+mod tests {
+    use super::*;
+
+    fn args(v: &[&str]) -> Vec<String> {
+        v.iter().map(|s| (*s).to_owned()).collect()
+    }
+
+    /// El uso de la orden: rango con las mismas cifras, lista sin repetir y
+    /// `--nombre` valido; y la guarda D2a de F1-16 con la credencial de la
+    /// persona en el entorno.
+    #[test]
+    fn pedido_y_guarda_de_persona() {
+        let p = pedido_de(&args(&["TASK-008..TASK-010", "--nombre", "noche"]));
+        assert_eq!(
+            p,
+            Ok(Pedido {
+                nombre: "noche".to_owned(),
+                ids: args(&["TASK-008", "TASK-009", "TASK-010"]),
+            })
+        );
+        let p = pedido_de(&args(&["--nombre", "n1", "TASK-002", "TASK-001"]));
+        assert_eq!(p.map(|p| p.ids), Ok(args(&["TASK-002", "TASK-001"])));
+        for (a, m) in [
+            (args(&["TASK-001"]), "sin-nombre"),
+            (args(&["TASK-001", "--nombre", "Mal"]), "nombre-invalido"),
+            (args(&["--nombre", "n"]), "sin-tareas"),
+            (
+                args(&["TASK-010..TASK-008", "--nombre", "n"]),
+                "rango-invalido",
+            ),
+            (
+                args(&["TASK-010..TASK-0100", "--nombre", "n"]),
+                "rango-invalido",
+            ),
+            (
+                args(&["TASK-001", "TASK-001", "--nombre", "n"]),
+                "id-repetido",
+            ),
+            (args(&["task-1", "--nombre", "n"]), "id-invalido"),
+        ] {
+            assert_eq!(pedido_de(&a), Err(m), "{a:?}");
+        }
+        assert!(con_credencial_de_persona(
+            |v| (v == "TC2_TOKEN_PERSONA").then(|| "t".to_owned())
+        ));
+        assert!(!con_credencial_de_persona(
+            |v| (v == "TC2_TOKEN_AGENTE").then(|| "t".to_owned())
+        ));
+        assert!(!con_credencial_de_persona(|_| Some(" ".to_owned())));
+    }
+}
diff --git a/crates/tc2/src/lote/paso.rs b/crates/tc2/src/lote/paso.rs
new file mode 100644
index 00000000..bdeabda4
--- /dev/null
+++ b/crates/tc2/src/lote/paso.rs
@@ -0,0 +1,193 @@
+//! Que toca en un lote, deducido de los hechos (ADR F1-16, decision 3,
+//! `siguiente_paso`): puro, sin E/S. Ningun paso se guarda como «actual»:
+//! cada llamada lo vuelve a deducir de Git y del diario.
+//!
+//! [`tras_auto`] traduce la linea de `tc2 auto` de la tarea en curso
+//! (divergencia 11 de F1-16): `merge-pr` con el PR en verde pasa a
+//! `integrar`; `continuar` sigue (delegar, esperar el check); cualquier otra
+//! parada (tope de rondas, subida de carril, vuelve a plan, un fallo del
+//! entorno, una guarda) **para el lote** (D3a de TASK-086: apartar en
+//! cascada es de TASK-087).
+
+use crate::contrato::{Informe, Resultado};
+use crate::git::es_sha;
+
+/// Lo que toca en el lote.
+#[derive(Debug, Clone, PartialEq, Eq)]
+pub enum Paso {
+    /// Crear `lote/<nombre>` desde `develop` y el diario (`lanzado`).
+    CrearRama,
+    /// Reservar la tarea para el lote (`base:` y `empezada`).
+    Reservar(String),
+    /// Un paso de `auto` sobre la tarea.
+    Tarea(String),
+    /// Todas integradas: abrir el PR del lote contra `develop`.
+    Final,
+    /// PR final abierto: lo mergea la persona.
+    Fin(u64),
+}
+
+/// Los hechos de una llamada.
+#[derive(Debug, Clone, Copy, PartialEq, Eq)]
+pub struct Hechos<'a> {
+    /// Si `lote/<nombre>` existe en `origin`.
+    pub rama_creada: bool,
+    /// El orden de `planificar`.
+    pub orden: &'a [String],
+    /// Las integradas en el primer padre de `lote/<nombre>`.
+    pub integradas: &'a [String],
+    /// Las que ya tienen `base: lote/<nombre>`.
+    pub reservadas: &'a [String],
+    /// El PR final, si el diario lo anota.
+    pub pr_final: Option<u64>,
+}
+
+/// El paso que toca.
+pub fn siguiente_paso(h: &Hechos<'_>) -> Paso {
+    if let Some(pr) = h.pr_final {
+        return Paso::Fin(pr);
+    }
+    if !h.rama_creada {
+        return Paso::CrearRama;
+    }
+    match h.orden.iter().find(|id| !h.integradas.contains(id)) {
+        Some(id) if !h.reservadas.contains(id) => Paso::Reservar(id.clone()),
+        Some(id) => Paso::Tarea(id.clone()),
+        None => Paso::Final,
+    }
+}
+
+/// Lo que toca tras un paso de `auto` de la tarea en curso.
+#[derive(Debug, Clone, PartialEq, Eq)]
+pub enum TrasAuto {
+    /// PR en verde: `integrar-en-lote` del PR `pr` en el head revisado `sha`.
+    Integrar {
+        /// Numero del PR.
+        pr: u64,
+        /// Head revisado (40 hex).
+        sha: String,
+    },
+    /// `auto` sigue (delega, ejecuta o espera el check): la linea pasa tal
+    /// cual a quien llama.
+    Seguir,
+    /// Para el lote, con el motivo.
+    Parar(String),
+}
+
+/// Traduce la linea `i` de `tc2 auto`. `merge-pr` solo integra con
+/// `hallazgos=verde`, el PR y el sha completo: nunca se integra en rojo ni
+/// sin saber que se reviso.
+pub fn tras_auto(i: &Informe) -> TrasAuto {
+    let motivo = i.valor("motivo").unwrap_or("fallo-del-paso");
+    if i.valor("accion") == Some("continuar") {
+        return TrasAuto::Seguir;
+    }
+    if i.resultado == Resultado::Esperando && motivo == "merge-pr" {
+        let pr = i.valor("pr").and_then(|n| n.parse::<u64>().ok());
+        let sha = i.valor("sha").filter(|s| es_sha(s));
+        return match (i.valor("hallazgos"), pr, sha) {
+            (Some("verde"), Some(pr), Some(sha)) => TrasAuto::Integrar {
+                pr,
+                sha: sha.to_owned(),
+            },
+            (Some("verde"), _, _) => TrasAuto::Parar("sin-sha-revisado".to_owned()),
+            _ => TrasAuto::Parar("sin-verde".to_owned()),
+        };
+    }
+    TrasAuto::Parar(motivo.to_owned())
+}
+
+#[cfg(test)]
+mod tests {
+    use super::*;
+
+    fn auto(resultado: Resultado, accion: &str, motivo: &str) -> Informe {
+        Informe::nuevo("auto", resultado)
+            .con("id", "TASK-001")
+            .con("accion", accion)
+            .con("motivo", motivo)
+    }
+
+    /// Criterio 1 de TASK-086 (unitario): `merge-pr` en verde -> integrar;
+    /// tope de rondas, subida de carril, vuelve a plan y un fallo del
+    /// entorno -> parar; lo que sigue pasa; todas integradas -> final; con
+    /// el PR final abierto -> fin.
+    #[test]
+    fn tabla_siguiente_paso() {
+        let sha = "c".repeat(40);
+        let verde = auto(Resultado::Esperando, "detener", "merge-pr")
+            .con("pr", "12")
+            .con("hallazgos", "verde")
+            .con("sha", sha.as_str());
+        assert_eq!(
+            tras_auto(&verde),
+            TrasAuto::Integrar {
+                pr: 12,
+                sha: sha.clone()
+            }
+        );
+        let sin_sha = auto(Resultado::Esperando, "detener", "merge-pr")
+            .con("pr", "12")
+            .con("hallazgos", "verde");
+        assert_eq!(
+            tras_auto(&sin_sha),
+            TrasAuto::Parar("sin-sha-revisado".to_owned())
+        );
+        let rojo = auto(Resultado::Esperando, "detener", "merge-pr")
+            .con("pr", "12")
+            .con("hallazgos", "rojo")
+            .con("sha", sha.as_str());
+        assert_eq!(tras_auto(&rojo), TrasAuto::Parar("sin-verde".to_owned()));
+        for (r, accion, motivo) in [
+            (Resultado::Esperando, "preguntar", "tope-de-rondas"),
+            (Resultado::Esperando, "preguntar", "subida-de-carril"),
+            (Resultado::Esperando, "detener", "vuelve-a-plan"),
+            (Resultado::Sinred, "detener", "entorno-no-responde"),
+            (Resultado::Rechazada, "detener", "sin-revisor"),
+        ] {
+            let i = auto(r, accion, motivo)
+                .con("pr", "12")
+                .con("hallazgos", "verde")
+                .con("sha", sha.as_str());
+            assert_eq!(
+                tras_auto(&i),
+                TrasAuto::Parar(motivo.to_owned()),
+                "{motivo}"
+            );
+        }
+        let sigue = auto(Resultado::Esperando, "continuar", "revision-ia-pendiente");
+        assert_eq!(tras_auto(&sigue), TrasAuto::Seguir);
+
+        let ids = |v: &[&str]| v.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
+        let orden = ids(&["TASK-001", "TASK-002"]);
+        let h = |creada, integradas: &[String], reservadas: &[String], pr| {
+            siguiente_paso(&Hechos {
+                rama_creada: creada,
+                orden: &orden,
+                integradas,
+                reservadas,
+                pr_final: pr,
+            })
+        };
+        assert_eq!(h(false, &[], &[], None), Paso::CrearRama);
+        let una = ids(&["TASK-001"]);
+        let dos = ids(&["TASK-001", "TASK-002"]);
+        assert_eq!(
+            h(true, &[], &[], None),
+            Paso::Reservar("TASK-001".to_owned())
+        );
+        assert_eq!(h(true, &[], &una, None), Paso::Tarea("TASK-001".to_owned()));
+        assert_eq!(
+            h(true, &una, &una, None),
+            Paso::Reservar("TASK-002".to_owned())
+        );
+        assert_eq!(
+            h(true, &una, &dos, None),
+            Paso::Tarea("TASK-002".to_owned())
+        );
+        assert_eq!(h(true, &dos, &dos, None), Paso::Final);
+        assert_eq!(h(true, &dos, &dos, Some(30)), Paso::Fin(30));
+        // Con el PR final abierto, fin aunque la rama ya no este.
+        assert_eq!(h(false, &[], &[], Some(30)), Paso::Fin(30));
+    }
+}
diff --git a/crates/tc2/src/lote/planificar.rs b/crates/tc2/src/lote/planificar.rs
new file mode 100644
index 00000000..a8663a3f
--- /dev/null
+++ b/crates/tc2/src/lote/planificar.rs
@@ -0,0 +1,190 @@
+//! Que tareas entran en un lote y en que orden (ADR F1-16, decision 1,
+//! `planificar`): pura, sin E/S. Lo que no entra se dice con su motivo y el
+//! resto sigue; lo que no entra arrastra a sus dependientes del lote.
+
+use std::collections::{BTreeMap, BTreeSet};
+
+use crate::carril::{self, Carril};
+use crate::config::Config;
+use crate::grafo::{self, Fase, Hitos, Nodo};
+use crate::tarea::{EN_DISENO, PLANIFICADA, TERMINADA, Tarea};
+
+/// El orden del lote y lo que no entra.
+#[derive(Debug, Clone, Default, PartialEq, Eq)]
+pub struct Plan {
+    /// Las tareas que entran, en el orden en que se hacen.
+    pub orden: Vec<String>,
+    /// `(id, motivo)` de las que no entran (tabla de paradas de F1-16).
+    pub fuera: Vec<(String, &'static str)>,
+}
+
+/// Por que no entra `t` en el lote de la rama `rama_lote` (o `None` si
+/// entra por si misma; las dependencias se miran despues). `externas` es el
+/// estado de las dependencias que no estan en el lote (`None`: no existe).
+fn motivo(
+    t: &Tarea,
+    rama_lote: &str,
+    pedidas: &BTreeSet<&str>,
+    externas: &BTreeMap<String, Option<String>>,
+    config: &Config,
+) -> Option<&'static str> {
+    if !crate::tarea::ABIERTOS.contains(&t.estado.as_str()) {
+        return Some("cerrada");
+    }
+    match t.base.as_deref() {
+        Some(b) if b != rama_lote => return Some("de-otro-lote"),
+        // Sin `base:` y ya empezada: su rama salio de otra base.
+        None if ![PLANIFICADA, EN_DISENO].contains(&t.estado.as_str()) => {
+            return Some("empezada-fuera");
+        }
+        _ => {}
+    }
+    let carril = t
+        .carril
+        .as_deref()
+        .and_then(Carril::desde)
+        .unwrap_or_else(|| Carril::declarado(&t.tipo));
+    let rama = t.rama.as_deref().unwrap_or("");
+    let politica = match carril::politica(carril, &t.tipo, (rama_lote, rama), config) {
+        Ok(p) => p,
+        Err(m) => return Some(m),
+    };
+    // D7a de F1-16: lo que exige plan entra solo con el `approve` firmado.
+    if politica.plan && !t.plan_aprobado {
+        return Some("plan-sin-firmar");
+    }
+    // La regla de `start` (`grafo::dependencia_cumplida`): una que no existe
+    // no bloquea; una descartada, si.
+    let externa_pendiente = t.dependencias.iter().any(|d| {
+        !pedidas.contains(d.as_str())
+            && externas
+                .get(d)
+                .and_then(Option::as_deref)
+                .is_some_and(|e| e != TERMINADA)
+    });
+    externa_pendiente.then_some("dependencia-externa-sin-terminar")
+}
+
+/// El plan del lote de la rama `rama_lote` con las tareas `pedidas` (en el
+/// orden pedido), el estado de sus dependencias de fuera y la
+/// configuracion. El orden sale de [`grafo::orden_de_trabajo`] (empate por
+/// ID: todas en el mismo hito); un ciclo no entra.
+pub fn planificar(
+    rama_lote: &str,
+    pedidas: &[&Tarea],
+    externas: &BTreeMap<String, Option<String>>,
+    config: &Config,
+) -> Plan {
+    let ids: BTreeSet<&str> = pedidas.iter().map(|t| t.id.as_str()).collect();
+    let mut fuera: BTreeMap<String, &'static str> = pedidas
+        .iter()
+        .filter_map(|t| Some((t.id.clone(), motivo(t, rama_lote, &ids, externas, config)?)))
+        .collect();
+    // Lo que no entra arrastra a sus dependientes del lote.
+    loop {
+        let nuevas: Vec<String> = pedidas
+            .iter()
+            .filter(|t| !fuera.contains_key(&t.id))
+            .filter(|t| t.dependencias.iter().any(|d| fuera.contains_key(d)))
+            .map(|t| t.id.clone())
+            .collect();
+        if nuevas.is_empty() {
+            break;
+        }
+        for id in nuevas {
+            fuera.insert(id, "depende-de-fuera");
+        }
+    }
+    let nodos: Vec<Nodo> = pedidas
+        .iter()
+        .filter(|t| !fuera.contains_key(&t.id))
+        .map(|t| Nodo {
+            id: t.id.clone(),
+            sprint: 0,
+            fase: Fase::Viva(t.estado.clone()),
+            dependencias: t
+                .dependencias
+                .iter()
+                .filter(|d| ids.contains(d.as_str()))
+                .cloned()
+                .collect(),
+        })
+        .collect();
+    let o = grafo::orden_de_trabajo(&nodos, &Hitos::default());
+    for id in o.atascadas {
+        fuera.insert(id, "ciclo");
+    }
+    Plan {
+        orden: o.orden,
+        fuera: fuera.into_iter().collect(),
+    }
+}
+
+#[cfg(test)]
+mod tests {
+    use super::*;
+
+    fn tarea(id: &str, tipo: &str, deps: &[&str]) -> Tarea {
+        let mut t = Tarea::nueva(id, "x", "2026-11-30");
+        t.tipo = tipo.to_owned();
+        t.dependencias = deps.iter().map(|d| (*d).to_owned()).collect();
+        t
+    }
+
+    /// Criterio 2 de TASK-086 (`planificar`, F1-16 decision 1): no entran
+    /// una de riesgo alto (columna «Lote»), una funcionalidad sin firmar
+    /// (D7a), un ciclo ni una con una dependencia de fuera sin terminar, y
+    /// arrastran a sus dependientes; el orden respeta las dependencias y
+    /// empata por ID.
+    #[test]
+    fn solo_entra_lo_admitido() {
+        let config = Config::suelo();
+        let mut alto = tarea("TASK-010", "fix", &[]);
+        alto.carril = Some("riesgo-alto".to_owned());
+        let sin_firmar = tarea("TASK-011", "feature", &[]);
+        let mut firmada = tarea("TASK-012", "feature", &["TASK-014"]);
+        firmada.plan_aprobado = true;
+        let externa = tarea("TASK-013", "fix", &["TASK-900"]);
+        let base = tarea("TASK-014", "fix", &[]);
+        let ciclo_a = tarea("TASK-015", "fix", &["TASK-016"]);
+        let ciclo_b = tarea("TASK-016", "fix", &["TASK-015"]);
+        let arrastrada = tarea("TASK-017", "fix", &["TASK-010"]);
+        let mut empezada = tarea("TASK-018", "fix", &[]);
+        empezada.estado = "en-curso".to_owned();
+        let mut otro = tarea("TASK-019", "fix", &[]);
+        otro.base = Some("lote/otro".to_owned());
+        let pedidas = [
+            &alto,
+            &sin_firmar,
+            &firmada,
+            &externa,
+            &base,
+            &ciclo_a,
+            &ciclo_b,
+            &arrastrada,
+            &empezada,
+            &otro,
+        ];
+        let externas = BTreeMap::from([("TASK-900".to_owned(), Some("en-curso".to_owned()))]);
+        let p = planificar("lote/noche", &pedidas, &externas, &config);
+        assert_eq!(p.orden, ["TASK-014", "TASK-012"]);
+        let fuera: Vec<(&str, &str)> = p.fuera.iter().map(|(i, m)| (i.as_str(), *m)).collect();
+        assert_eq!(
+            fuera,
+            [
+                ("TASK-010", "carril-no-admitido"),
+                ("TASK-011", "plan-sin-firmar"),
+                ("TASK-013", "dependencia-externa-sin-terminar"),
+                ("TASK-015", "ciclo"),
+                ("TASK-016", "ciclo"),
+                ("TASK-017", "depende-de-fuera"),
+                ("TASK-018", "empezada-fuera"),
+                ("TASK-019", "de-otro-lote"),
+            ]
+        );
+        // Con la dependencia de fuera terminada, entra.
+        let externas = BTreeMap::from([("TASK-900".to_owned(), Some(TERMINADA.to_owned()))]);
+        let p = planificar("lote/noche", &[&externa], &externas, &config);
+        assert_eq!(p.orden, ["TASK-013"]);
+    }
+}
diff --git a/crates/tc2/src/lote/primer_padre.rs b/crates/tc2/src/lote/primer_padre.rs
new file mode 100644
index 00000000..18550ef8
--- /dev/null
+++ b/crates/tc2/src/lote/primer_padre.rs
@@ -0,0 +1,77 @@
+//! Nunca rojo ni ajeno en `lote/*` (ADR F1-16, decision 6, D3a): en cada
+//! llamada y antes del PR final, el CLI recorre el primer padre de
+//! `lote/<nombre>` desde el commit de `develop` del que salio. Cada commit
+//! tiene que ser un merge con primer padre el anterior, el trailer `Tarea:`
+//! de una tarea del lote (una sola vez), segundo padre el sha revisado que
+//! el diario anoto para ella y el arbol que da `git merge-tree` de sus dos
+//! padres. Lo demas para el lote (`lote-con-commits-ajenos`) y el PR final no
+//! se abre. Que el motor de merge de la plataforma de el mismo arbol que
+//! `git merge-tree` no esta verificado (F2-6): si no coincide, falla
+//! cerrado.
+
+use std::path::Path;
+
+use super::diario::Diario;
+use crate::contrato::{Informe, corto};
+use crate::git::{Git, Subcomando, exigir};
+
+/// Las tareas integradas en `punta` (la rama del lote en `origin`) desde
+/// `d.desde`, en orden. `Ok(Err(sha))`: el primer commit que no es un merge
+/// del lote con lo revisado. `Err`: git fallo.
+pub fn integradas(
+    g: &Git,
+    dir: &Path,
+    op: &str,
+    punta: &str,
+    d: &Diario,
+) -> Result<Result<Vec<String>, String>, Informe> {
+    let rango = format!("{}..{punta}", d.desde);
+    let log = exigir(
+        g,
+        dir,
+        op,
+        Subcomando::Log,
+        &[
+            "--first-parent",
+            "--reverse",
+            "--format=%H%x1f%P%x1f%T%x1f%(trailers:key=Tarea,valueonly,separator=%x2C)%x1e",
+            &rango,
+            "--",
+        ],
+    )?;
+    let revisadas = d.integradas();
+    let mut anterior = d.desde.clone();
+    let mut hechas: Vec<String> = Vec::new();
+    for registro in log.split('\x1e').map(str::trim).filter(|r| !r.is_empty()) {
+        let campos: Vec<&str> = registro.split('\x1f').collect();
+        let [sha, padres, arbol, tarea] = campos.as_slice() else {
+            return Ok(Err(registro.chars().take(12).collect()));
+        };
+        let padres: Vec<&str> = padres.split_whitespace().collect();
+        let tarea = tarea.trim();
+        let ajeno = || Ok(Err(corto(sha).to_owned()));
+        let [primero, segundo] = padres.as_slice() else {
+            return ajeno();
+        };
+        let del_lote = *primero == anterior
+            && d.tareas.iter().any(|t| t == tarea)
+            && !hechas.iter().any(|h| h == tarea)
+            && revisadas.contains(&(tarea, *segundo));
+        if !del_lote {
+            return ajeno();
+        }
+        let esperado = exigir(
+            g,
+            dir,
+            op,
+            Subcomando::MergeTree,
+            &["--write-tree", "--no-messages", primero, segundo],
+        )?;
+        if esperado.lines().next().map(str::trim) != Some(*arbol) {
+            return ajeno();
+        }
+        hechas.push(tarea.to_owned());
+        (*sha).clone_into(&mut anterior);
+    }
+    Ok(Ok(hechas))
+}
diff --git a/crates/tc2/src/plataforma/github.rs b/crates/tc2/src/plataforma/github.rs
index 3401d3a0..ecfe0ee3 100644
--- a/crates/tc2/src/plataforma/github.rs
+++ b/crates/tc2/src/plataforma/github.rs
@@ -16,9 +16,10 @@ use super::credenciales::{Credenciales, Rol};
 use super::errores::{self, es_aviso_de_plan};
 use super::http::{Base, Metodo, codificar};
 use super::operaciones::{
-    self, ABRIR_PR, AbrePr, Creado, FIRMA_COMMIT, IDENTIDAD, LEER_PERMISOS_CI, LEER_PLAN,
-    LEER_PUERTAS, MERGE_PR, PRS_ABIERTOS, PrLeido, entrada_estado, entrada_merge, merge_fallido,
-    mismo_head, segun_estado, sin_revisor,
+    self, ABRIR_PR, AbrePr, Creado, FIRMA_COMMIT, IDENTIDAD, INTEGRAR_EN_LOTE, LEER_PERMISOS_CI,
+    LEER_PLAN, LEER_PUERTAS, MERGE_PR, PRS_ABIERTOS, PrLeido, base_de_lote, entrada_estado,
+    entrada_integrar, entrada_merge, mensaje_integracion, merge_fallido, mismo_head, segun_estado,
+    sin_revisor,
 };
 use super::puertas::{self, EstadoCheck, Lecturas, Origenes, Puerta};
 use super::{
@@ -430,6 +431,61 @@ impl AbrePr for GitHub {
     }
 }
 
+impl GitHub {
+    /// El merge commit por API del PR `pr` si su head sigue siendo `sha`
+    /// (CAS), con el rol `rol`: el cuerpo comun de `merge-pr` (persona) y de
+    /// `integrar-en-lote` (agente, con `tarea`: solo contra `lote/*` y con
+    /// el trailer `Tarea:` en el mensaje). La entrada ya esta validada.
+    fn merge_con(&self, op: &str, rol: Rol, pr: u64, sha: &str, tarea: Option<&str>) -> Informe {
+        let permiso = "contents:write";
+        let p: PrApi = match self.con.leer(op, rol, permiso, self.ep(&Endpoint::Pr(pr))) {
+            Ok(p) => p,
+            Err(i) => return i,
+        };
+        if let Err(i) = segun_estado(op, pr, p.merged, p.state == "open", &t::PR_CERRADO) {
+            return i;
+        }
+        if tarea.is_some()
+            && let Err(i) = base_de_lote(pr, &p.base.nombre)
+        {
+            return i;
+        }
+        if let Err(i) = mismo_head(op, pr, Some(&p.head.sha), sha) {
+            return i;
+        }
+        let mut datos = serde_json::json!({ "merge_method": "merge", "sha": sha });
+        if let Some(id) = tarea {
+            let (titulo, cuerpo) = mensaje_integracion(id, pr);
+            datos["commit_title"] = titulo.into();
+            datos["commit_message"] = cuerpo.into();
+        }
+        let datos = datos.to_string();
+        let r = match self
+            .con
+            .pedir(op, rol, self.ep(&Endpoint::Merge(pr)), Some(&datos))
+        {
+            Ok(r) => r,
+            Err(i) => return i,
+        };
+        if !r.exito() {
+            return merge_fallido(pr, self.con.traducir(op, rol, permiso, &r));
+        }
+        match self.con.parsear::<MergeApi>(op, &r.cuerpo) {
+            Ok(MergeApi {
+                merged: true,
+                sha: Some(s),
+            }) if es_sha(&s) => Informe::nuevo(op, Resultado::Ok)
+                .con("pr", pr.to_string())
+                .con("commit", corto(&s)),
+            // Mergeado aunque la respuesta no traiga un sha legible: se dice
+            // que esta hecho, sin inventar el commit.
+            Ok(m) if m.merged => Informe::nuevo(op, Resultado::Ok).con("pr", pr.to_string()),
+            Ok(_) => self.con.invalida(op, "merged"),
+            Err(i) => i,
+        }
+    }
+}
+
 impl Plataforma for GitHub {
     fn prs_abiertos(&self, rol: Rol) -> Paso<Vec<PrAbierto>> {
         let leer = || {
@@ -643,47 +699,14 @@ impl Plataforma for GitHub {
         if let Err(i) = entrada_merge(sha, || self.exigir_persona(MERGE_PR)) {
             return i;
         }
-        let permiso = "contents:write";
-        let p: PrApi =
-            match self
-                .con
-                .leer(MERGE_PR, Rol::Persona, permiso, self.ep(&Endpoint::Pr(pr)))
-            {
-                Ok(p) => p,
-                Err(i) => return i,
-            };
-        if let Err(i) = segun_estado(MERGE_PR, pr, p.merged, p.state == "open", &t::PR_CERRADO) {
-            return i;
-        }
-        if let Err(i) = mismo_head(pr, Some(&p.head.sha), sha) {
+        self.merge_con(MERGE_PR, Rol::Persona, pr, sha, None)
+    }
+
+    fn integrar_en_lote(&self, pr: u64, sha: &str, tarea: &str) -> Informe {
+        if let Err(i) = entrada_integrar(sha, tarea) {
             return i;
         }
-        let datos = serde_json::json!({ "merge_method": "merge", "sha": sha }).to_string();
-        let r = match self.con.pedir(
-            MERGE_PR,
-            Rol::Persona,
-            self.ep(&Endpoint::Merge(pr)),
-            Some(&datos),
-        ) {
-            Ok(r) => r,
-            Err(i) => return i,
-        };
-        if !r.exito() {
-            return merge_fallido(pr, self.con.traducir(MERGE_PR, Rol::Persona, permiso, &r));
-        }
-        match self.con.parsear::<MergeApi>(MERGE_PR, &r.cuerpo) {
-            Ok(MergeApi {
-                merged: true,
-                sha: Some(s),
-            }) if es_sha(&s) => Informe::nuevo(MERGE_PR, Resultado::Ok)
-                .con("pr", pr.to_string())
-                .con("commit", corto(&s)),
-            // Mergeado aunque la respuesta no traiga un sha legible: se dice
-            // que esta hecho, sin inventar el commit.
-            Ok(m) if m.merged => Informe::nuevo(MERGE_PR, Resultado::Ok).con("pr", pr.to_string()),
-            Ok(_) => self.con.invalida(MERGE_PR, "merged"),
-            Err(i) => i,
-        }
+        self.merge_con(INTEGRAR_EN_LOTE, Rol::Agente, pr, sha, Some(tarea))
     }
 
     fn leer_puertas(&self, rol: Rol, rama: &str) -> Paso<ReglasLeidas> {
diff --git a/crates/tc2/src/plataforma/gitlab.rs b/crates/tc2/src/plataforma/gitlab.rs
index a8c409ba..636807df 100644
--- a/crates/tc2/src/plataforma/gitlab.rs
+++ b/crates/tc2/src/plataforma/gitlab.rs
@@ -17,9 +17,10 @@ use super::credenciales::{Credenciales, Rol};
 use super::errores;
 use super::http::{Base, Metodo, codificar};
 use super::operaciones::{
-    self, ABRIR_PR, AbrePr, Creado, FIRMA_COMMIT, IDENTIDAD, LEER_PERMISOS_CI, LEER_PLAN,
-    LEER_PUERTAS, MERGE_PR, PRS_ABIERTOS, PrLeido, entrada_estado, entrada_merge, merge_fallido,
-    mismo_head, segun_estado, sin_revisor,
+    self, ABRIR_PR, AbrePr, Creado, FIRMA_COMMIT, IDENTIDAD, INTEGRAR_EN_LOTE, LEER_PERMISOS_CI,
+    LEER_PLAN, LEER_PUERTAS, MERGE_PR, PRS_ABIERTOS, PrLeido, base_de_lote, entrada_estado,
+    entrada_integrar, entrada_merge, mensaje_integracion, merge_fallido, mismo_head, segun_estado,
+    sin_revisor,
 };
 use super::puertas::{self, EstadoCheck, Lecturas, Objetivo, Origenes, Puerta};
 use super::{
@@ -562,6 +563,84 @@ fn estado_check(s: &str) -> EstadoCheck {
     }
 }
 
+impl GitLab {
+    /// El merge commit por API del MR `pr` si su head sigue siendo `sha`
+    /// (CAS), con el rol `rol`: el cuerpo comun de `merge-pr` (persona) y de
+    /// `integrar-en-lote` (agente, con `tarea`: solo contra `lote/*` y con
+    /// el trailer `Tarea:` en el mensaje). La entrada ya esta validada.
+    fn merge_con(&self, op: &str, rol: Rol, pr: u64, sha: &str, tarea: Option<&str>) -> Informe {
+        let m: MrApi = match self
+            .con
+            .leer(op, rol, PERMISO_MERGE, self.ep(&Endpoint::Mr(pr)))
+        {
+            Ok(m) => m,
+            Err(i) => return i,
+        };
+        if let Err(i) = segun_estado(
+            op,
+            pr,
+            m.state == "merged",
+            m.state == "opened",
+            &t::MR_CERRADO,
+        ) {
+            return i;
+        }
+        if tarea.is_some()
+            && let Err(i) = base_de_lote(pr, &m.target_branch)
+        {
+            return i;
+        }
+        if let Err(i) = mismo_head(op, pr, m.sha.as_deref(), sha) {
+            return i;
+        }
+        let mut datos = serde_json::json!({
+            "sha": sha, "squash": false, "should_remove_source_branch": false,
+        });
+        if let Some(id) = tarea {
+            let (titulo, cuerpo) = mensaje_integracion(id, pr);
+            datos["merge_commit_message"] = format!("{titulo}\n\n{cuerpo}").into();
+        }
+        let datos = datos.to_string();
+        let r = match self
+            .con
+            .pedir(op, rol, self.ep(&Endpoint::Merge(pr)), Some(&datos))
+        {
+            Ok(r) => r,
+            Err(i) => return i,
+        };
+        if r.estado == 401 {
+            // El token ya se valido con `GET /user`: GitLab da 401 en el
+            // merge cuando la cuenta no puede mergear.
+            return Informe::nuevo(op, Resultado::Denegada)
+                .con("pr", pr.to_string())
+                .con("motivo", "permisos")
+                .con("rol", rol.nombre())
+                .diagnostico(
+                    Mensaje::nuevo(&t::MERGE_NO_PERMITIDO_GITLAB)
+                        .con_mensaje("permiso", PERMISO_MERGE)
+                        .con("api", errores::mensaje_api(&r)),
+                );
+        }
+        if !r.exito() {
+            return merge_fallido(pr, self.con.traducir(op, rol, PERMISO_MERGE, &r));
+        }
+        match self.con.parsear::<MergeApi>(op, &r.cuerpo) {
+            Ok(MergeApi {
+                state,
+                merge_commit_sha: Some(s),
+            }) if state == "merged" && es_sha(&s) => Informe::nuevo(op, Resultado::Ok)
+                .con("pr", pr.to_string())
+                .con("commit", corto(&s)),
+            // Mergeado aunque la respuesta no traiga un sha legible.
+            Ok(m) if m.state == "merged" => {
+                Informe::nuevo(op, Resultado::Ok).con("pr", pr.to_string())
+            }
+            Ok(_) => self.con.invalida(op, "state"),
+            Err(i) => i,
+        }
+    }
+}
+
 impl Plataforma for GitLab {
     fn prs_abiertos(&self, rol: Rol) -> Paso<Vec<PrAbierto>> {
         let leer = || {
@@ -741,73 +820,14 @@ impl Plataforma for GitLab {
         if let Err(i) = entrada_merge(sha, || self.exigir_persona(MERGE_PR)) {
             return i;
         }
-        let m: MrApi = match self.con.leer(
-            MERGE_PR,
-            Rol::Persona,
-            PERMISO_MERGE,
-            self.ep(&Endpoint::Mr(pr)),
-        ) {
-            Ok(m) => m,
-            Err(i) => return i,
-        };
-        if let Err(i) = segun_estado(
-            MERGE_PR,
-            pr,
-            m.state == "merged",
-            m.state == "opened",
-            &t::MR_CERRADO,
-        ) {
-            return i;
-        }
-        if let Err(i) = mismo_head(pr, m.sha.as_deref(), sha) {
+        self.merge_con(MERGE_PR, Rol::Persona, pr, sha, None)
+    }
+
+    fn integrar_en_lote(&self, pr: u64, sha: &str, tarea: &str) -> Informe {
+        if let Err(i) = entrada_integrar(sha, tarea) {
             return i;
         }
-        let datos = serde_json::json!({
-            "sha": sha, "squash": false, "should_remove_source_branch": false,
-        })
-        .to_string();
-        let r = match self.con.pedir(
-            MERGE_PR,
-            Rol::Persona,
-            self.ep(&Endpoint::Merge(pr)),
-            Some(&datos),
-        ) {
-            Ok(r) => r,
-            Err(i) => return i,
-        };
-        if r.estado == 401 {
-            // El token de persona ya se valido con `GET /user`: GitLab da
-            // 401 en el merge cuando la cuenta no puede mergear.
-            return Informe::nuevo(MERGE_PR, Resultado::Denegada)
-                .con("pr", pr.to_string())
-                .con("motivo", "permisos")
-                .con("rol", Rol::Persona.nombre())
-                .diagnostico(
-                    Mensaje::nuevo(&t::MERGE_NO_PERMITIDO_GITLAB)
-                        .con_mensaje("permiso", PERMISO_MERGE)
-                        .con("api", errores::mensaje_api(&r)),
-                );
-        }
-        if !r.exito() {
-            return merge_fallido(
-                pr,
-                self.con.traducir(MERGE_PR, Rol::Persona, PERMISO_MERGE, &r),
-            );
-        }
-        match self.con.parsear::<MergeApi>(MERGE_PR, &r.cuerpo) {
-            Ok(MergeApi {
-                state,
-                merge_commit_sha: Some(s),
-            }) if state == "merged" && es_sha(&s) => Informe::nuevo(MERGE_PR, Resultado::Ok)
-                .con("pr", pr.to_string())
-                .con("commit", corto(&s)),
-            // Mergeado aunque la respuesta no traiga un sha legible.
-            Ok(m) if m.state == "merged" => {
-                Informe::nuevo(MERGE_PR, Resultado::Ok).con("pr", pr.to_string())
-            }
-            Ok(_) => self.con.invalida(MERGE_PR, "state"),
-            Err(i) => i,
-        }
+        self.merge_con(INTEGRAR_EN_LOTE, Rol::Agente, pr, sha, Some(tarea))
     }
 
     fn leer_puertas(&self, rol: Rol, rama: &str) -> Paso<ReglasLeidas> {
diff --git a/crates/tc2/src/plataforma/mod.rs b/crates/tc2/src/plataforma/mod.rs
index ea38ab72..8526a120 100644
--- a/crates/tc2/src/plataforma/mod.rs
+++ b/crates/tc2/src/plataforma/mod.rs
@@ -465,6 +465,21 @@ pub trait Plataforma {
     /// `sha` (el evaluado).
     fn merge_pr(&self, pr: u64, sha: &str) -> Informe;
 
+    /// `integrar-en-lote` (agente; F4-7, ADR F1-16 decision 5): merge commit
+    /// del PR `pr` de la tarea `tarea` en su rama de lote si su head sigue
+    /// siendo `sha` (el revisado, CAS). Solo si la base del PR es
+    /// `lote/<nombre>` (se lee antes de escribir); el mensaje lleva el
+    /// trailer `Tarea: <tarea>`. Por defecto, `rechazada
+    /// motivo=no-soportada`.
+    fn integrar_en_lote(&self, pr: u64, sha: &str, tarea: &str) -> Informe {
+        let _ = (pr, sha, tarea);
+        Informe::nuevo(
+            operaciones::INTEGRAR_EN_LOTE,
+            crate::contrato::Resultado::Rechazada,
+        )
+        .con("motivo", "no-soportada")
+    }
+
     /// `leer-puertas` (agente o persona).
     fn leer_puertas(&self, rol: Rol, rama: &str) -> Paso<ReglasLeidas>;
 
diff --git a/crates/tc2/src/plataforma/operaciones.rs b/crates/tc2/src/plataforma/operaciones.rs
index 787ad627..e2ceeabb 100644
--- a/crates/tc2/src/plataforma/operaciones.rs
+++ b/crates/tc2/src/plataforma/operaciones.rs
@@ -22,6 +22,9 @@ pub(crate) const ABRIR_PR: &str = "abrir-pr";
 /// Nombre de la operacion `merge-pr`.
 pub(crate) const MERGE_PR: &str = "merge-pr";
 
+/// Nombre de la operacion `integrar-en-lote` (F4-7; ADR F1-16, decision 5).
+pub(crate) const INTEGRAR_EN_LOTE: &str = "integrar-en-lote";
+
 /// Nombre de la operacion `prs-abiertos`.
 pub(crate) const PRS_ABIERTOS: &str = "prs-abiertos";
 
@@ -118,6 +121,47 @@ pub(crate) fn entrada_merge(sha: &str, exigir_persona: impl FnOnce() -> Paso<()>
     exigir_persona()
 }
 
+/// Entrada de `integrar-en-lote` (agente): el sha completo y el ID de la
+/// tarea del trailer, sin llamar si no valen.
+pub(crate) fn entrada_integrar(sha: &str, tarea: &str) -> Paso<()> {
+    if !es_sha(sha) {
+        return Err(uso(
+            INTEGRAR_EN_LOTE,
+            "sha-invalido",
+            &t::SHA_ESPERADO_COMPLETO,
+        ));
+    }
+    if !crate::tarea::id_valido(tarea) {
+        return Err(uso(INTEGRAR_EN_LOTE, "id-invalido", &t::INTEGRAR_SIN_TAREA));
+    }
+    Ok(())
+}
+
+/// `integrar-en-lote` solo mergea un PR cuya base es una rama de lote
+/// (`lote/<nombre>`): contra `develop`, `main` u otra, `rechazada
+/// motivo=base-no-es-lote` antes de escribir nada (el merge en `develop` es
+/// de la persona, F1-6 decision 4).
+pub(crate) fn base_de_lote(pr: u64, base: &str) -> Paso<()> {
+    if crate::tarea::rama_de_lote_valida(base) {
+        return Ok(());
+    }
+    Err(Informe::nuevo(INTEGRAR_EN_LOTE, Resultado::Rechazada)
+        .con("pr", pr.to_string())
+        .con("base", base)
+        .con("motivo", "base-no-es-lote")
+        .diagnostico(Mensaje::nuevo(&t::BASE_NO_ES_LOTE).con("base", base)))
+}
+
+/// Titulo y cuerpo del merge de `integrar-en-lote` del PR `pr` de la tarea
+/// `tarea`: el cuerpo es el trailer `Tarea:` que busca la comprobacion del
+/// primer padre del lote (ADR F1-16, decision 6).
+pub(crate) fn mensaje_integracion(tarea: &str, pr: u64) -> (String, String) {
+    (
+        format!("Integra {tarea} en el lote (#{pr})"),
+        format!("Tarea: {tarea}"),
+    )
+}
+
 /// Las lecturas que el revisor no hace (F1-6 decision 1): `rechazada
 /// motivo=identidad rol=revisor` sin llamar a la plataforma.
 pub(crate) fn sin_revisor(op: &str, rol: Rol) -> Paso<()> {
@@ -138,13 +182,13 @@ pub(crate) fn entrada_estado(rol: Rol, exigir_persona: impl FnOnce() -> Paso<()>
 }
 
 /// El head `leido` del PR tiene que ser el `sha` evaluado (los dos ya en
-/// minusculas: `es_sha` no admite otra forma); si no, `merge-pr` se rechaza
-/// con `head-cambiado`.
-pub(crate) fn mismo_head(pr: u64, leido: Option<&str>, sha: &str) -> Paso<()> {
+/// minusculas: `es_sha` no admite otra forma); si no, el merge `op`
+/// (`merge-pr` o `integrar-en-lote`) se rechaza con `head-cambiado`.
+pub(crate) fn mismo_head(op: &str, pr: u64, leido: Option<&str>, sha: &str) -> Paso<()> {
     if leido == Some(sha) {
         return Ok(());
     }
-    Err(Informe::nuevo(MERGE_PR, Resultado::Rechazada)
+    Err(Informe::nuevo(op, Resultado::Rechazada)
         .con("pr", pr.to_string())
         .con("motivo", "head-cambiado")
         .diagnostico(Mensaje::nuevo(&t::HEAD_CAMBIADO).con("cita", "")))
@@ -277,16 +321,16 @@ pub(crate) fn merge_fallido(pr: u64, mut i: Informe) -> Informe {
 
 #[cfg(test)]
 mod tests {
-    use super::mismo_head;
+    use super::{MERGE_PR, mismo_head};
 
     /// TASK-157 (MEN-1 de la revision 1): sin head leido (un MR de GitLab
     /// sin `sha`) tambien es `head-cambiado`; solo el mismo sha pasa.
     #[test]
     fn mismo_head_sin_head_leido_es_head_cambiado() {
         let sha = "a".repeat(40);
-        assert!(mismo_head(12, Some(&sha), &sha).is_ok());
+        assert!(mismo_head(MERGE_PR, 12, Some(&sha), &sha).is_ok());
         for leido in [None, Some("b".repeat(40))] {
-            let r = mismo_head(12, leido.as_deref(), &sha);
+            let r = mismo_head(MERGE_PR, 12, leido.as_deref(), &sha);
             let linea = r.err().map(|i| i.linea()).unwrap_or_default();
             assert_eq!(
                 linea, "merge-pr rechazada pr=12 motivo=head-cambiado",
diff --git a/crates/tc2/src/revision/mod.rs b/crates/tc2/src/revision/mod.rs
index 4924c3fb..d31df3f8 100644
--- a/crates/tc2/src/revision/mod.rs
+++ b/crates/tc2/src/revision/mod.rs
@@ -1,5 +1,6 @@
 //! `tc2 review [--json] TASK-NNN` (F6-2): empuja la rama de la tarea y abre
-//! su PR contra `develop` con la identidad del agente (ADR F1-6, decision 1;
+//! su PR contra su base (`develop`, o su lote con `base:`, F4-7) con la
+//! identidad del agente (ADR F1-6, decision 1;
 //! adenda F6-2), pasa la tarea a `en-revision` y dice como esta el check
 //! `revision-ia`.
 //!
@@ -33,7 +34,7 @@
 //! Linea: `review ok id=TASK-NNN rama=<r> pr=<n> estado=en-revision
 //! revision-ia=<ok|pendiente|fallo|sin-revisor|sin-leer>
 //! [hallazgos=<rojo|verde|incompleta|tope|sin-leer> [informe=<ruta> ronda=R
-//! nuevos=N cerrados=C]] revisoras=<ids>
+//! nuevos=N cerrados=C sha=<head revisado>]] revisoras=<ids>
 //! modelo=<m> reglas=<ids> avisos=<...>` (la seleccion de F6-3, anotada en
 //! `roles.revision`). Repetirla sin
 //! nada nuevo sale `sin-cambios`.
@@ -61,9 +62,6 @@ pub use operacion::{AnotacionRevision, Revisar, desde_anotacion};
 /// Nombre de la orden y de la operacion de la rama de estado.
 pub const NOMBRE: &str = "review";
 
-/// Rama contra la que se abre el PR (D3: los `hotfix` llegan con F7).
-pub const BASE: &str = "develop";
-
 /// Nombre del check del revisor IA.
 pub const REVISION_IA: &str = "revision-ia";
 
@@ -140,15 +138,16 @@ pub struct Publicado {
 }
 
 /// Empuja la rama actual del worktree `wt` a `url_remoto` (la de `origin`)
-/// con el entorno del agente que da `p` y abre su PR contra [`BASE`] con
-/// `titulo` y `cuerpo`. El puerto `g` no cambia: el push corre con un
+/// con el entorno del agente que da `p` y abre su PR de `rama` contra
+/// `base` (la de la tarea, [`crate::tarea::base_de`]: `develop` o su lote)
+/// con `titulo` y `cuerpo`. El puerto `g` no cambia: el push corre con un
 /// [`Git::derivado`]. Lo usan `review` y su E2E.
 pub fn publicar(
     p: &dyn Plataforma,
     g: &Git,
     wt: &Path,
     url_remoto: &str,
-    (rama, titulo, cuerpo): (&str, &str, &str),
+    (rama, base, titulo, cuerpo): (&str, &str, &str, &str),
     esperas: &[Duration],
 ) -> Result<Publicado, Informe> {
     let agente = g.derivado(p.entorno_push(url_remoto)?);
@@ -156,7 +155,7 @@ pub fn publicar(
     if !push.resultado.es_exito() {
         return Err(push);
     }
-    let pr = p.abrir_pr(rama, BASE, titulo, cuerpo);
+    let pr = p.abrir_pr(rama, base, titulo, cuerpo);
     let numero = pr.valor("pr").and_then(|n| n.parse::<u64>().ok());
     match (pr.resultado, numero) {
         (Resultado::Ok | Resultado::SinCambios, Some(n)) => Ok(Publicado {
@@ -208,13 +207,14 @@ fn paso(e: &Entorno<'_>, id: &str) -> Result<Informe, Informe> {
         return Err(estado::con_dueno(i, sondeo.dueno.login()));
     }
     let (t, cuerpo) = estado::tarea_de(&vista, id).map_err(|f| f.informe(NOMBRE))?;
-    // 3. La rama, contra `develop` (D3) y con su worktree.
+    // 3. La rama, contra `develop` (D3) o su lote (F4-7) y con su worktree.
     let Some(rama) = t.rama.clone() else {
         return Err(
             Fallo::de_tarea("sin-rama", Mensaje::nuevo(&txt::SIN_RAMA), id).informe(NOMBRE),
         );
     };
-    if git::base_de_rama(&rama) != config::BASE {
+    let base = t.base_en(&rama).to_owned();
+    if base == "main" {
         return Err(Fallo::de_tarea(
             "carril-no-soportado",
             Mensaje::nuevo(&txt::CARRIL_NO_SOPORTADO).con("rama", rama.as_str()),
@@ -247,7 +247,7 @@ fn paso(e: &Entorno<'_>, id: &str) -> Result<Informe, Informe> {
     };
     // 4. La seleccion de revision (F6-3), con el diff de la rama y lo de la
     // base; no cambia nada si falla: lo dice en `avisos`.
-    let sel = seleccion_de(g, &principal, &rama, (&t, &cuerpo), e.claude);
+    let sel = seleccion_de(g, &principal, (&rama, &base), (&t, &cuerpo), e.claude);
     // 5. Push y PR con el agente. F6-6: antes de empujar, si el PR de la rama
     // ya existe y su check `revision-ia` termino, el informe de ese head (la
     // ronda anterior): despues del push el PR apunta al commit nuevo y ese
@@ -281,7 +281,7 @@ fn paso(e: &Entorno<'_>, id: &str) -> Result<Informe, Informe> {
         g,
         &wt,
         &url,
-        (&rama, &titulo_pr(&t), &cuerpo_pr(&t)),
+        (&rama, &base, &titulo_pr(&t), &cuerpo_pr(&t)),
         e.esperas,
     )?;
     let pr = publicado.pr.to_string();
@@ -350,6 +350,9 @@ fn paso(e: &Entorno<'_>, id: &str) -> Result<Informe, Informe> {
                 .con("nuevos", nuevos.to_string())
                 .con("cerrados", cerrados.to_string());
         }
+        if let Some(sha) = g.sha {
+            i = i.con("sha", sha);
+        }
     }
     Ok(i.con_lista("revisoras", sel.revisoras)
         .con("modelo", sel.modelo)
@@ -363,6 +366,9 @@ struct Guardado {
     veredicto: &'static str,
     /// Ruta del JSON en la rama de estado, ronda, nuevos y cerrados.
     informe: Option<(String, u32, usize, usize)>,
+    /// El head del PR en que se leyo el check (40 hex): lo que se revisa,
+    /// el `sha` del CAS de `integrar-en-lote` (F4-7).
+    sha: Option<String>,
     /// Si se escribio algo en la rama de estado.
     escrito: bool,
 }
@@ -372,6 +378,7 @@ impl Guardado {
         Self {
             veredicto: "sin-leer",
             informe: None,
+            sha: None,
             escrito: false,
         }
     }
@@ -416,29 +423,32 @@ fn guardar_informe(
             informe.nuevos,
             informe.cerrados,
         )),
+        sha: Some(informe.sha.clone()),
         escrito,
     }))
 }
 
-/// La seleccion de revision de la tarea `t` en la rama `rama` (F6-3): rutas
-/// de `git diff --no-renames origin/develop...<rama>`, inventario y catalogo
-/// de [`seleccion::orden::fuentes`], carril y complejidad de
-/// [`seleccion::orden::de_tarea`] y `modelos_permitidos` de la base. Lo que
-/// no se puede leer sale en `avisos` (`sin-diff`, `sin-base`...).
+/// La seleccion de revision de la tarea `t` en la rama `rama` con su base
+/// `base` (F6-3): rutas de `git diff --no-renames origin/<base>...<rama>`,
+/// inventario y catalogo de [`seleccion::orden::fuentes`], carril y
+/// complejidad de [`seleccion::orden::de_tarea`] y `modelos_permitidos` de
+/// la base. Lo que no se puede leer sale en `avisos` (`sin-diff`,
+/// `sin-base`...).
 pub fn seleccion_de(
     g: &Git,
     principal: &Path,
-    rama: &str,
+    (rama, base): (&str, &str),
     (t, cuerpo): (&Tarea, &crate::tarea::Cuerpo),
     claude: Option<&Path>,
 ) -> seleccion::Seleccion {
     let mut avisos = Vec::new();
-    let rutas: Vec<String> = git::ficheros_de_rama(g, principal, NOMBRE, config::BASE, rama)
-        .map(|r| r.into_iter().collect())
-        .unwrap_or_else(|_| {
-            avisos.push("sin-diff".to_owned());
-            Vec::new()
-        });
+    let rutas: Vec<String> =
+        git::ficheros_de_rama(g, principal, NOMBRE, &git::en_origin(base), rama)
+            .map(|r| r.into_iter().collect())
+            .unwrap_or_else(|_| {
+                avisos.push("sin-diff".to_owned());
+                Vec::new()
+            });
     let f = seleccion::orden::fuentes(g, principal, claude, &[]);
     avisos.extend(f.avisos.iter().cloned());
     let (carril, r) = seleccion::orden::de_tarea(t, cuerpo);
diff --git a/crates/tc2/src/solape.rs b/crates/tc2/src/solape.rs
index 29f565a8..1311ad15 100644
--- a/crates/tc2/src/solape.rs
+++ b/crates/tc2/src/solape.rs
@@ -44,6 +44,9 @@ pub struct EnCurso {
     pub quien: String,
     /// Su rama, si la tiene.
     pub rama: Option<String>,
+    /// Su clave `base:` (la rama de su lote, F4-7); `None`, la del prefijo
+    /// de la rama ([`crate::tarea::base_de`]).
+    pub base: Option<String>,
     /// Quien la lleva, para no avisar a una persona contra si misma
     /// (TASK-128); `None` sin asignar.
     pub asignado: Option<Asignado>,
@@ -55,12 +58,16 @@ pub fn en_curso<'a>(docs: impl IntoIterator<Item = &'a Documento>) -> Vec<EnCurs
     let sin_lista = Personas::default();
     let mut v: Vec<EnCurso> = docs
         .into_iter()
-        .map(Ficha::de)
-        .filter(|f| f.nodo.estado().is_some_and(|e| ESTADOS.contains(&e)))
-        .map(|f| EnCurso {
+        .map(|d| (Ficha::de(d), d))
+        .filter(|(f, _)| f.nodo.estado().is_some_and(|e| ESTADOS.contains(&e)))
+        .map(|(f, d)| EnCurso {
             quien: situacion::quien(f.asignado.as_ref(), &sin_lista).texto(),
             id: f.nodo.id,
             rama: f.rama,
+            base: match d {
+                Documento::Formato2(t, _) => t.base.clone(),
+                Documento::Formato1(..) => None,
+            },
             asignado: f.asignado,
         })
         .collect();
@@ -188,7 +195,8 @@ fn otras<'a>(en_curso: &'a [EnCurso], id: &str, propio: &Asignado) -> Vec<&'a En
         .collect()
 }
 
-/// El solape de la tarea `id` (rama `rama`, ya creada en local) con las
+/// El solape de la tarea `id` (rama `rama`, ya creada en local, con su base
+/// en `origin` `base`) con las
 /// tareas `en_curso`, desde la carpeta `dir` del repo. Las de la persona
 /// `propio` no cuentan. Sin red: lo que
 /// sabe el clon tras el `fetch` de `start`.
@@ -200,7 +208,7 @@ pub fn calcular(
     g: &Git,
     dir: &Path,
     id: &str,
-    rama: &str,
+    (rama, base): (&str, &str),
     propio: &Asignado,
     en_curso: &[EnCurso],
 ) -> Option<Solape> {
@@ -217,14 +225,7 @@ pub fn calcular(
             return Some(s);
         }
     };
-    let propia = git::ficheros_de_rama(
-        g,
-        dir,
-        OP,
-        git::base_de_rama(rama),
-        &format!("refs/heads/{rama}"),
-    )
-    .ok();
+    let propia = git::ficheros_de_rama(g, dir, OP, base, &format!("refs/heads/{rama}")).ok();
     if propia.is_none() {
         s.incompletas.push(id.to_owned());
     }
@@ -240,7 +241,8 @@ pub fn calcular(
         }
         diffs += 1;
         let remota = format!("refs/remotes/{}/{r}", git::REMOTO);
-        match git::ficheros_de_rama(g, dir, OP, git::base_de_rama(r), &remota) {
+        let suya = git::en_origin(crate::tarea::base_de(t.base.as_deref(), r));
+        match git::ficheros_de_rama(g, dir, OP, &suya, &remota) {
             Ok(ficheros) => s.publicadas.push(Toca {
                 id: t.id.clone(),
                 quien: t.quien.clone(),
@@ -754,12 +756,14 @@ mod tests {
                     id: "TASK-001".to_owned(),
                     quien: "@ana".to_owned(),
                     rama: Some("feature/task-001-x".to_owned()),
+                    base: None,
                     asignado: Asignado::persona(7, "ana"),
                 },
                 EnCurso {
                     id: "TASK-003".to_owned(),
                     quien: "—".to_owned(),
                     rama: Some("feature/task-003-x".to_owned()),
+                    base: None,
                     asignado: None,
                 },
             ]
@@ -776,6 +780,7 @@ mod tests {
             id: id.to_owned(),
             quien: String::new(),
             rama: None,
+            base: None,
             asignado,
         };
         let lista = [
diff --git a/crates/tc2/src/tarea/mod.rs b/crates/tc2/src/tarea/mod.rs
index 2ec85d12..17c317fa 100644
--- a/crates/tc2/src/tarea/mod.rs
+++ b/crates/tc2/src/tarea/mod.rs
@@ -20,8 +20,9 @@ use std::fmt;
 pub use cuerpo::{Cuerpo, FilaTransicion, PAUSA, REANUDAR, Seccion, Transicion};
 pub use modelo::{
     ABIERTOS, Asignado, CERRADOS, COMPLEJIDADES, DESCARTADA, EN_CURSO, EN_DISENO, EN_REVISION,
-    ESTADOS, Heredado, LOGIN_MAX, PLANIFICADA, REGLAS, Rol, Roles, TERMINADA, TIPOS, Tarea,
-    TareaV1, id_de_carpeta, id_valido, login_valido, titulo_valido,
+    ESTADOS, Heredado, LOGIN_MAX, PLANIFICADA, PREFIJO_LOTE, REGLAS, Rol, Roles, TERMINADA, TIPOS,
+    Tarea, TareaV1, base_de, id_de_carpeta, id_valido, login_valido, rama_de_lote_valida,
+    titulo_valido,
 };
 
 /// Un `tarea.md` leido.
diff --git a/crates/tc2/src/tarea/modelo.rs b/crates/tc2/src/tarea/modelo.rs
index 0773f0f6..28073d5b 100644
--- a/crates/tc2/src/tarea/modelo.rs
+++ b/crates/tc2/src/tarea/modelo.rs
@@ -70,7 +70,35 @@ pub(crate) const CLAVES: [&str; 21] = [
 /// Claves opcionales del formato 2: si faltan valen `null` y solo se
 /// escriben con valor, despues de `dependencias` (adenda de TASK-029 a F1-9:
 /// una tarea de antes se lee y se reescribe byte a byte igual).
-pub(crate) const OPCIONALES: [&str; 1] = ["lote"];
+pub(crate) const OPCIONALES: [&str; 2] = ["lote", "base"];
+
+/// Prefijo de la rama de un lote (ADR F1-3, prefijo reservado; F1-16).
+pub const PREFIJO_LOTE: &str = "lote/";
+
+/// `lote/<nombre>` con un nombre de letras minusculas ASCII, cifras, `-`,
+/// `_` o `.`, que empieza por letra o cifra y no pasa de 64 caracteres: la
+/// rama de un lote (F4-7). Es lo unico que admite la clave `base:`.
+pub fn rama_de_lote_valida(rama: &str) -> bool {
+    rama.strip_prefix(PREFIJO_LOTE).is_some_and(|n| {
+        n.len() <= 64
+            && n.starts_with(|c: char| c.is_ascii_lowercase() || c.is_ascii_digit())
+            && n.chars()
+                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || "-_.".contains(c))
+            && !n.contains("..")
+    })
+}
+
+/// La rama base de una tarea (ADR F1-3; F4-7): la de su clave `base:` si la
+/// tiene (la rama de su lote) y, si no, por el prefijo de su rama: `main`
+/// para `hotfix/` y `develop` para el resto. El sitio unico de la base: lo
+/// usan `start`, `review`, `auto`, el solape y `actualizar-rama`.
+pub fn base_de<'a>(base: Option<&'a str>, rama: &str) -> &'a str {
+    match base {
+        Some(b) => b,
+        None if rama.starts_with("hotfix/") => "main",
+        None => "develop",
+    }
+}
 
 // Sin `zonas` (F1-17) ni `hito` (F1-18): se conservan como claves
 // desconocidas.
@@ -362,6 +390,10 @@ pub struct Tarea {
     /// `lote/clave` de la tarea importada que la creo (F3-2, D1 de TASK-029):
     /// por ella un import repetido la reconoce. Opcional.
     pub lote: Option<String>,
+    /// `lote/<nombre>` de la tarea que va en un lote (F4-7): su rama sale de
+    /// ahi y su PR va contra ahi. La escribe `tc2 lote`; sin ella, la base
+    /// sale del prefijo de la rama ([`base_de`]). Opcional.
+    pub base: Option<String>,
     /// Claves desconocidas con su texto crudo, en su orden (F1-9 D4a: se
     /// conservan en la ida y vuelta; `doctor` avisa). Privadas: solo llegan
     /// de una lectura, que las ha validado y comprobado sin duplicadas.
@@ -392,6 +424,7 @@ struct CrudoV2 {
     actualizado: Option<String>,
     dependencias: Option<Vec<String>>,
     lote: Option<String>,
+    base: Option<String>,
 }
 
 /// Valor obligatorio (presente y no `null`).
@@ -462,6 +495,15 @@ fn lote(s: Option<String>) -> Result<Option<String>, ErrorTarea> {
     }
 }
 
+/// `base`: `lote/<nombre>` ([`rama_de_lote_valida`]), o ausente/`null`.
+fn base(s: Option<String>) -> Result<Option<String>, ErrorTarea> {
+    match s {
+        None => Ok(None),
+        Some(s) if rama_de_lote_valida(&s) => Ok(Some(s)),
+        Some(s) => Err(ErrorTarea::en("base", format!("«{s}» no es lote/<nombre>"))),
+    }
+}
+
 fn fecha(clave: &str, s: String) -> Result<String, ErrorTarea> {
     if fecha_valida(&s) {
         Ok(s)
@@ -571,10 +613,16 @@ impl Tarea {
             actualizado: fecha.to_owned(),
             dependencias: Vec::new(),
             lote: None,
+            base: None,
             desconocidas: Vec::new(),
         }
     }
 
+    /// La rama base de la tarea con la rama `rama` ([`base_de`]).
+    pub fn base_en<'a>(&'a self, rama: &str) -> &'a str {
+        base_de(self.base.as_deref(), rama)
+    }
+
     /// Claves desconocidas conservadas (para el aviso de `doctor`).
     pub fn claves_desconocidas(&self) -> &[(String, String)] {
         &self.desconocidas
@@ -668,6 +716,7 @@ impl Tarea {
                 .map(|d| id("dependencias", d))
                 .collect::<Result<_, _>>()?,
             lote: lote(c.lote)?,
+            base: base(c.base)?,
             desconocidas: desconocidas(partes, &[&CLAVES[..], &OPCIONALES[..]].concat()),
         })
     }
@@ -757,6 +806,9 @@ impl Tarea {
         if let Some(l) = &self.lote {
             linea(&mut s, "lote", &yaml::cadena(l));
         }
+        if let Some(b) = &self.base {
+            linea(&mut s, "base", &yaml::cadena(b));
+        }
         for (_, crudo) in &self.desconocidas {
             s.push_str(crudo);
         }
@@ -1012,4 +1064,39 @@ mod tests {
             assert_eq!(id_de_carpeta(carpeta), None, "{carpeta}");
         }
     }
+
+    /// F4-7 (D2a de TASK-086): la base de una tarea es su `base:` (solo
+    /// `lote/<nombre>`) y, sin ella, la del prefijo; `base:` se escribe tras
+    /// `dependencias` solo con valor y se vuelve a leer igual.
+    #[test]
+    fn base_de_la_tarea() {
+        use super::{Tarea, base_de, rama_de_lote_valida};
+        use crate::tarea::{Cuerpo, Documento, leer};
+        assert_eq!(base_de(None, "hotfix/task-009-x"), "main");
+        assert_eq!(base_de(None, "fix/task-009-x"), "develop");
+        assert_eq!(base_de(Some("lote/noche"), "fix/task-009-x"), "lote/noche");
+        for (rama, vale) in [
+            ("lote/noche", true),
+            ("lote/n-1_2.x", true),
+            ("lote/", false),
+            ("lote/Noche", false),
+            ("lote/a..b", false),
+            ("lote/a/b", false),
+            ("develop", false),
+        ] {
+            assert_eq!(rama_de_lote_valida(rama), vale, "{rama}");
+        }
+        let mut t = Tarea::nueva("TASK-001", "Uno", "2026-11-30");
+        let sin = t.escribir(&Cuerpo::plantilla());
+        assert!(!sin.contains("\nbase:"), "{sin}");
+        t.base = Some("lote/noche".to_owned());
+        let con = t.escribir(&Cuerpo::plantilla());
+        assert!(
+            con.contains("dependencias: []\nbase: \"lote/noche\"\n---"),
+            "{con}"
+        );
+        assert!(matches!(leer(&con), Ok(Documento::Formato2(l, _)) if l == t));
+        let mala = con.replace("lote/noche", "develop");
+        assert!(leer(&mala).is_err());
+    }
 }
diff --git a/crates/tc2/src/toma/mod.rs b/crates/tc2/src/toma/mod.rs
index cabb9d9d..4ef79de9 100644
--- a/crates/tc2/src/toma/mod.rs
+++ b/crates/tc2/src/toma/mod.rs
@@ -141,8 +141,9 @@ fn paso(e: &Entorno<'_>, id: &str, s: &mut Option<Solape>) -> Result<Informe, In
         .informe(NOMBRE)
         .con("rama", rama.as_str()));
     };
-    // 4. La base, valida antes de escribir nada (F1-3).
-    let base = base_de(g, &principal, id, &rama)?;
+    // 4. La base, valida antes de escribir nada (F1-3; la del lote, F4-7).
+    let (t, _) = estado::tarea_de(&vista, id).map_err(|f| f.informe(NOMBRE))?;
+    let base = base_de(g, &principal, (id, t.base.as_deref()), &rama)?;
     let v = git::validar_base(g, &principal, &base);
     if !v.resultado.es_exito() {
         return Err(v);
@@ -241,17 +242,24 @@ fn en_curso_de(e: &dyn Estado) -> Option<Vec<EnCurso>> {
     ))
 }
 
-/// Base de la rama (ADR F1-3, decision 1; D4 de TASK-033): `origin/develop`;
-/// para `hotfix/`, el ultimo tag (por version) contenido en `origin/main` o,
-/// sin tags, su punta; `release/` no se empieza con `start`.
-fn base_de(g: &Git, principal: &Path, id: &str, rama: &str) -> Result<String, Informe> {
+/// Base de la rama (ADR F1-3, decision 1; D4 de TASK-033): la de la tarea
+/// en `origin` ([`crate::tarea::base_de`]: su lote con `base:`, F4-7, o
+/// `develop`); para `hotfix/`, el ultimo tag (por version) contenido en
+/// `origin/main` o, sin tags, su punta; `release/` no se empieza con `start`.
+fn base_de(
+    g: &Git,
+    principal: &Path,
+    (id, de_la_tarea): (&str, Option<&str>),
+    rama: &str,
+) -> Result<String, Informe> {
     if rama.starts_with("release/") {
         return Err(
             Fallo::de_tarea("tipo-release", Mensaje::nuevo(&txt::TIPO_RELEASE), id).informe(NOMBRE),
         );
     }
-    if !rama.starts_with("hotfix/") {
-        return Ok(git::base_de_rama(rama).to_owned());
+    let base = crate::tarea::base_de(de_la_tarea, rama);
+    if base != "main" {
+        return Ok(git::en_origin(base));
     }
     if git::commit_de(g, principal, NOMBRE, MAIN)?.is_none() {
         // `validar-base` lo rechaza con su motivo.
@@ -355,8 +363,14 @@ impl Destino<'_> {
             return i;
         };
         let propio = quien.asignado();
-        let Some(s) = solape::calcular(self.g, self.principal, self.id, self.rama, &propio, &lista)
-        else {
+        let Some(s) = solape::calcular(
+            self.g,
+            self.principal,
+            self.id,
+            (self.rama, self.base),
+            &propio,
+            &lista,
+        ) else {
             return i;
         };
         let i = s.con_claves(i);
diff --git a/crates/tc2/src/toma/operacion.rs b/crates/tc2/src/toma/operacion.rs
index e68e92ab..0fdbc67a 100644
--- a/crates/tc2/src/toma/operacion.rs
+++ b/crates/tc2/src/toma/operacion.rs
@@ -13,7 +13,9 @@
 //! - Estado de origen (D1 de TASK-033): `planificada` o `en-diseno`; una
 //!   terminada, descartada o en otro estado se rechaza con su motivo.
 //! - Dependencias (D3): con la regla de [`crate::grafo::dependencia_cumplida`];
-//!   alguna sin cumplir, `rechazada motivo=dependencias-pendientes`.
+//!   alguna sin cumplir, `rechazada motivo=dependencias-pendientes`. En una
+//!   tarea de un lote (F4-7, `base: lote/<nombre>`) cuenta tambien como
+//!   cumplida la que su diario da por integrada en la rama del lote.
 //! - Si procede escribe `estado: en-curso`, `asignado_a`, `actualizado`,
 //!   `rama` si faltaba, la `estimacion` recalculada (F3-13: lee entonces
 //!   todos los `tarea.md` para el historico) y una fila nueva en
@@ -195,10 +197,14 @@ impl Operacion for Tomar {
             .map(|d| format!("{d}/tarea.md"))
             .collect();
         let textos = estado.leer_varios(&rutas)?;
+        // F4-7: en un lote, una dependencia ya integrada en su rama esta
+        // cumplida (la tarea sale de esa rama, que ya la tiene).
+        let en_el_lote = crate::lote::diario::integradas_en(estado, t.base.as_deref())?;
         let pendientes: Vec<String> = t
             .dependencias
             .iter()
             .zip(textos)
+            .filter(|(d, _)| !en_el_lote.contains(d))
             .filter(|(d, texto)| {
                 let nodo = texto.as_ref().map(|x| match crate::tarea::leer(x) {
                     Ok(doc) => Nodo::de(&doc),
````

## Excluido del diff (4 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-086/tarea.md                                                     | 48 ------------------------------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-086/planificacion/brainstorm/peticion-plan-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-086/planificacion/plan-final.md                 |  0
 tareas/02-en-curso/TASK-086/tarea.md                                                      | 83 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 4 files changed, 83 insertions(+), 48 deletions(-)
````

## Tests del diff (11 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/comun/plataforma.rs" ":(literal)crates/tc2/tests/git_casos_limite.rs" ":(literal)crates/tc2/tests/git_ciclo.rs" ":(literal)crates/tc2/tests/git_conflicto.rs" ":(literal)crates/tc2/tests/lote.rs" ":(literal)crates/tc2/tests/plataforma.rs" ":(literal)crates/tc2/tests/plataforma_e2e.rs" ":(literal)crates/tc2/tests/plataforma_gitlab.rs" ":(literal)crates/tc2/tests/plataforma_gitlab_e2e.rs" ":(literal)crates/tc2/tests/revision.rs" ":(literal)crates/tc2/tests/solape.rs"
````

````
crates/tc2/tests/comun/plataforma.rs      |   6 ++
 crates/tc2/tests/git_casos_limite.rs      |   4 +-
 crates/tc2/tests/git_ciclo.rs             |   4 +-
 crates/tc2/tests/git_conflicto.rs         |  10 +++-
 crates/tc2/tests/lote.rs                  | 456 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 crates/tc2/tests/plataforma.rs            |  64 +++++++++++++++++++++
 crates/tc2/tests/plataforma_e2e.rs        |   2 +-
 crates/tc2/tests/plataforma_gitlab.rs     |  67 ++++++++++++++++++++++
 crates/tc2/tests/plataforma_gitlab_e2e.rs |   2 +-
 crates/tc2/tests/revision.rs              |   6 +-
 crates/tc2/tests/solape.rs                |  30 +++++++++-
 11 files changed, 637 insertions(+), 14 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `paso` (crates/tc2/src/auto/mod.rs:171) ~ `Paso` (crates/tc2/src/auto/fase.rs:44), `paso` (crates/tc2/src/estado/montaje.rs:161), `Paso` (crates/tc2/src/estimacion/real.rs:32) y 7 mas
- `actualizar` (crates/tc2/src/git/remoto.rs:449) ~ `actualizar` (crates/tc2/src/actualizar_cli.rs:215)
- `ruta` (crates/tc2/src/lote/diario.rs:24) ~ `ruta` (crates/tc2/src/estado/frescura.rs:205), `ruta` (crates/tc2/src/hallazgos/orden.rs:128), `ruta` (crates/tc2/src/identidad.rs:221) y 6 mas
- `Evento` (crates/tc2/src/lote/diario.rs:31) ~ `Eventos` (crates/tc2/src/estimacion/real.rs:41), `eventos` (crates/tc2/src/estimacion/real.rs:126), `eventos` (xtask/src/workflows.rs:385)
- `nuevo` (crates/tc2/src/lote/diario.rs:52) ~ `nueva` (crates/tc2/src/alta.rs:54), `nueva` (crates/tc2/src/alta.rs:323), `nueva` (crates/tc2/src/ciclo/liberar.rs:83) y 55 mas
- `clave` (crates/tc2/src/lote/diario.rs:70) ~ `Clase` (crates/distribucion/src/lib.rs:269), `Clase` (crates/tc2/src/hallazgos/mod.rs:180), `clave` (crates/tc2/src/i18n/mod.rs:142) y 7 mas
- `de_texto` (crates/tc2/src/lote/diario.rs:97) ~ `de_texto` (crates/tc2/src/recursos.rs:114)
- `texto` (crates/tc2/src/lote/diario.rs:102) ~ `texto` (crates/tc2/src/actualizar_cli.rs:444), `texto` (crates/tc2/src/config/claves.rs:99), `texto` (crates/tc2/src/config/claves.rs:180) y 37 mas
- `json` (crates/tc2/src/lote/diario.rs:139) ~ `json` (crates/tc2/src/contrato.rs:172), `json` (crates/tc2/src/contrato.rs:300), `json` (crates/tc2/src/desinstalar/mod.rs:219) y 10 mas
- `leer` (crates/tc2/src/lote/diario.rs:156) ~ `leer` (crates/tc2/src/config/mod.rs:470), `leer` (crates/tc2/src/estado/dueno.rs:100), `leer` (crates/tc2/src/estado/frescura.rs:211) y 26 mas
- `Lanzar` (crates/tc2/src/lote/diario.rs:193) ~ `lanzar` (.github/scripts/probar-lanzador.sh:52), `lanzar` (crates/tc2/src/git/puerto.rs:539), `lanzar` (crates/tc2/src/plan/plantillas.rs:62) y 6 mas
- `nombre` (crates/tc2/src/lote/diario.rs:213) ~ `nombre` (crates/tc2/src/alta.rs:402), `nombre` (crates/tc2/src/auto/fase.rs:24), `nombre` (crates/tc2/src/carril.rs:39) y 48 mas
- `anotacion` (crates/tc2/src/lote/diario.rs:217) ~ `anotacion` (crates/tc2/src/alta.rs:405), `anotacion` (crates/tc2/src/ciclo/liberar.rs:225), `anotacion` (crates/tc2/src/ciclo/liberar.rs:302) y 28 mas
- `exige_red` (crates/tc2/src/lote/diario.rs:221) ~ `exige_red` (crates/tc2/src/alta.rs:408), `exige_red` (crates/tc2/src/ciclo/liberar.rs:229), `exige_red` (crates/tc2/src/ciclo/liberar.rs:312) y 25 mas
- `aplicar` (crates/tc2/src/lote/diario.rs:226) ~ `aplica` (crates/tc2/src/inventario.rs:779), `aplicar` (crates/tc2/src/alta.rs:412), `aplicar` (crates/tc2/src/ciclo/liberar.rs:234) y 30 mas
- ... y 22 mas (tope 15)

### Posible duplicacion dentro de la tarea

Definiciones nuevas parecidas entre si: la misma tarea puede estar escribiendo dos veces lo mismo.

- `paso` (crates/tc2/src/auto/mod.rs:171) ~ `paso` (crates/tc2/src/lote/mod.rs:249)
- `paso` (crates/tc2/src/auto/mod.rs:171) ~ `Paso` (crates/tc2/src/lote/paso.rs:17)
- `nuevo` (crates/tc2/src/lote/diario.rs:52) ~ `nuevo` (crates/tc2/src/lote/mod.rs:181)
- `integradas` (crates/tc2/src/lote/diario.rs:119) ~ `integradas` (crates/tc2/src/lote/primer_padre.rs:21)
- `integradas` (crates/tc2/src/lote/diario.rs:119) ~ `integradas_en` (crates/tc2/src/lote/diario.rs:173)
- `integradas_en` (crates/tc2/src/lote/diario.rs:173) ~ `integradas` (crates/tc2/src/lote/primer_padre.rs:21)
- `Anotar` (crates/tc2/src/lote/diario.rs:243) ~ `anotar` (crates/tc2/src/lote/mod.rs:320)
- `paso` (crates/tc2/src/lote/mod.rs:249) ~ `Paso` (crates/tc2/src/lote/paso.rs:17)
- `tarea` (crates/tc2/src/lote/mod.rs:370) ~ `tarea` (crates/tc2/src/lote/planificar.rs:127)
- `TrasAuto` (crates/tc2/src/lote/paso.rs:62) ~ `tras_auto` (crates/tc2/src/lote/paso.rs:80)
- `merge_con` (crates/tc2/src/plataforma/github.rs:439) ~ `merge_con` (crates/tc2/src/plataforma/gitlab.rs:571)
- `integrar_en_lote` (crates/tc2/src/plataforma/github.rs:705) ~ `integrar_en_lote` (crates/tc2/src/plataforma/gitlab.rs:826)
- `integrar_en_lote` (crates/tc2/src/plataforma/github.rs:705) ~ `integrar_en_lote` (crates/tc2/src/plataforma/mod.rs:474)
- `integrar_en_lote` (crates/tc2/src/plataforma/gitlab.rs:826) ~ `integrar_en_lote` (crates/tc2/src/plataforma/mod.rs:474)
- `base_de` (crates/tc2/src/tarea/modelo.rs:95) ~ `base_de` (crates/tc2/src/toma/mod.rs:249)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `diff_tarea` (crates/tc2/src/git/diff.rs:16) ~ `actualizar_principal` (crates/tc2/src/git/remoto.rs:554): 100 %
- `diff_tarea` (crates/tc2/src/git/diff.rs:16) ~ `quitar_worktree` (crates/tc2/src/git/worktree.rs:78): 100 %
- `Diario` (crates/tc2/src/lote/diario.rs:84) ~ `Perfiles` (crates/tc2/src/config/mod.rs:116): 100 %
- `Diario` (crates/tc2/src/lote/diario.rs:84) ~ `Plugin` (crates/tc2/src/inventario.rs:136): 100 %
- `Diario` (crates/tc2/src/lote/diario.rs:84) ~ `Lectura` (crates/tc2/src/inventario.rs:254): 100 %
- `Diario` (crates/tc2/src/lote/diario.rs:84) ~ `Persona` (crates/tc2/src/plataforma/personas.rs:38): 100 %
- `Diario` (crates/tc2/src/lote/diario.rs:84) ~ `FilaSeleccion` (crates/tc2/src/seleccion/tabla.rs:58): 100 %
- `Diario` (crates/tc2/src/lote/diario.rs:84) ~ `EnCurso` (crates/tc2/src/solape.rs:39): 100 %
- `Diario` (crates/tc2/src/lote/diario.rs:84) ~ `Cruce` (crates/tc2/src/solape.rs:97): 100 %
- `args` (crates/tc2/src/lote/mod.rs:486) ~ `rutas` (crates/tc2/src/alta.rs:757): 100 %
- ... y 8 mas

