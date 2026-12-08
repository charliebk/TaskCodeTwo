# Peticion de revision — TASK-061b (ronda 1)

- Tarea: TASK-061b — adaptador GitLab (parte b de TASK-061)
- Rama revisada: feature/task-061-f8-4-espejo-opcional-en-issues-de-github
- Rama base: develop
- Commit revisado (HEAD): 3eb42de1d0e4bb6afe163e07e2f9a5a156743d94
- Fecha: 2026-12-08
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-061b (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-061b/tarea.md
- tareas/03-en-revision/TASK-061b/planificacion/
- crates/tc2/src/plataforma/gitlab.rs
- crates/tc2/tests/plataforma_gitlab.rs

## Commits a revisar (git log develop..HEAD)

````
3eb42de1 chore(TASK-061b): criterios y autorrevision
817d013b feat(TASK-061b): espejo-tablero en el adaptador GitLab
867fbcc9 chore(TASK-061b): tarea en curso
c0ccb0bd merge(TASK-061b): develop en feature/task-061-f8-4-espejo-opcional-en-issues-de-github para seguir con la parte
````

## Diff de tu dominio (2 fichero(s) de 3; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/plataforma/gitlab.rs b/crates/tc2/src/plataforma/gitlab.rs
index ccff162b..acbd0906 100644
--- a/crates/tc2/src/plataforma/gitlab.rs
+++ b/crates/tc2/src/plataforma/gitlab.rs
@@ -17,10 +17,10 @@ use super::credenciales::{Credenciales, Rol};
 use super::errores;
 use super::http::{Base, Metodo, codificar};
 use super::operaciones::{
-    self, ABRIR_PR, AbrePr, Creado, EnLote, FIRMA_COMMIT, IDENTIDAD, INTEGRAR_EN_LOTE,
-    LEER_PERMISOS_CI, LEER_PLAN, LEER_PUERTAS, MERGE_PR, PRS_ABIERTOS, PrLeido, base_de_lote,
-    entrada_estado, entrada_integrar, entrada_merge, mensaje_integracion, merge_fallido,
-    mismo_head, segun_estado, sin_revisor,
+    self, ABRIR_PR, AbrePr, Creado, ESPEJO_TABLERO, EnLote, EscribeEspejo, FIRMA_COMMIT, IDENTIDAD,
+    INTEGRAR_EN_LOTE, IssueLeido, LEER_PERMISOS_CI, LEER_PLAN, LEER_PUERTAS, MERGE_PR,
+    PRS_ABIERTOS, PrLeido, base_de_lote, entrada_estado, entrada_integrar, entrada_merge,
+    mensaje_integracion, merge_fallido, mismo_head, segun_estado, sin_revisor,
 };
 use super::puertas::{self, EstadoCheck, Lecturas, Objetivo, Origenes, Puerta};
 use super::{
@@ -110,9 +110,15 @@ enum Endpoint<'a> {
     Usuario,
     Mr(u64),
     MrConDivergencia(u64),
-    MrsAbiertos { rama: &'a str, base: &'a str },
+    MrsAbiertos {
+        rama: &'a str,
+        base: &'a str,
+    },
     TodosLosMrsAbiertos,
-    CommitsEntre { base: &'a str, rama: &'a str },
+    CommitsEntre {
+        base: &'a str,
+        rama: &'a str,
+    },
     CrearMr,
     Merge(u64),
     ReglasAprobacion,
@@ -130,6 +136,10 @@ enum Endpoint<'a> {
     CrearTagProtegido,
     AjustesProyecto,
     CrearReglaAprobacion,
+    /// Issues abiertos del proyecto (espejo del tablero, F8-4).
+    IssuesAbiertos,
+    CrearIssue,
+    EditarIssue(u64),
 }
 
 impl Endpoint<'_> {
@@ -195,6 +205,10 @@ impl Endpoint<'_> {
             Self::CrearTagProtegido => (Metodo::Post, format!("{p}/protected_tags")),
             Self::AjustesProyecto => (Metodo::Put, p),
             Self::CrearReglaAprobacion => (Metodo::Post, format!("{p}/approval_rules")),
+            // Espejo del tablero (F8-4): GitLab edita el issue con `PUT`.
+            Self::IssuesAbiertos => (Metodo::Get, format!("{p}/issues?state=opened&per_page=100")),
+            Self::CrearIssue => (Metodo::Post, format!("{p}/issues")),
+            Self::EditarIssue(iid) => (Metodo::Put, format!("{p}/issues/{iid}")),
         }
     }
 }
@@ -218,6 +232,24 @@ impl From<UsuarioApi> for Usuario {
     }
 }
 
+/// Un issue de la lista (`GET /projects/:id/issues`,
+/// <https://docs.gitlab.com/api/issues/>, 2026-12-08): el numero por
+/// proyecto es `iid` (no el `id` global) y el cuerpo, `description`.
+#[derive(Deserialize)]
+struct IssueApi {
+    iid: u64,
+    #[serde(default)]
+    description: Option<String>,
+    #[serde(default)]
+    author: Option<UsuarioApi>,
+}
+
+/// La respuesta de crear un issue: solo el `iid`.
+#[derive(Deserialize)]
+struct IssueCreadoApi {
+    iid: u64,
+}
+
 #[derive(Deserialize)]
 struct MrApi {
     iid: u64,
@@ -648,6 +680,64 @@ impl GitLab {
     }
 }
 
+impl EscribeEspejo for GitLab {
+    fn persona(&self) -> Paso<()> {
+        self.exigir_persona(ESPEJO_TABLERO)
+    }
+
+    fn abiertos(&self) -> Paso<Vec<IssueLeido>> {
+        let (_, ruta) = self.ep(&Endpoint::IssuesAbiertos);
+        let v: Vec<IssueApi> =
+            self.con
+                .leer_paginas(ESPEJO_TABLERO, Rol::Persona, PERMISO_LECTURA, ruta, |c| {
+                    self.con.parsear(ESPEJO_TABLERO, c)
+                })?;
+        Ok(v.into_iter()
+            .map(|i| IssueLeido {
+                numero: i.iid,
+                autor: i.author.map(Usuario::from),
+                cuerpo: i.description.unwrap_or_default(),
+            })
+            .collect())
+    }
+
+    fn crear(&self, titulo: &str, cuerpo: &str) -> Paso<u64> {
+        let datos = serde_json::json!({ "title": titulo, "description": cuerpo }).to_string();
+        let r = self.con.pedir(
+            ESPEJO_TABLERO,
+            Rol::Persona,
+            self.ep(&Endpoint::CrearIssue),
+            Some(&datos),
+        )?;
+        if !r.exito() {
+            return Err(self
+                .con
+                .traducir(ESPEJO_TABLERO, Rol::Persona, PERMISO_ESCRITURA, &r));
+        }
+        Ok(self
+            .con
+            .parsear::<IssueCreadoApi>(ESPEJO_TABLERO, &r.cuerpo)?
+            .iid)
+    }
+
+    fn actualizar(&self, n: u64, cuerpo: &str) -> Paso<()> {
+        let datos = serde_json::json!({ "description": cuerpo }).to_string();
+        let r = self.con.pedir(
+            ESPEJO_TABLERO,
+            Rol::Persona,
+            self.ep(&Endpoint::EditarIssue(n)),
+            Some(&datos),
+        )?;
+        if r.exito() {
+            Ok(())
+        } else {
+            Err(self
+                .con
+                .traducir(ESPEJO_TABLERO, Rol::Persona, PERMISO_ESCRITURA, &r))
+        }
+    }
+}
+
 impl Plataforma for GitLab {
     fn prs_abiertos(&self, rol: Rol) -> Paso<Vec<PrAbierto>> {
         let leer = || {
@@ -823,6 +913,10 @@ impl Plataforma for GitLab {
         })
     }
 
+    fn espejo_tablero(&self, titulo: &str, cuerpo: &str) -> Informe {
+        operaciones::espejo(self, self.con.personas(), titulo, cuerpo)
+    }
+
     fn merge_pr(&self, pr: u64, sha: &str) -> Informe {
         if let Err(i) = entrada_merge(sha, || self.exigir_persona(MERGE_PR)) {
             return i;
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-061b/planificacion/brainstorm/peticion-plan-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-061b/planificacion/plan-final.md                 |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-061b/tarea.md                                    | 12 +++++++++---
 3 files changed, 9 insertions(+), 3 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/plataforma_gitlab.rs"
````

````
crates/tc2/tests/plataforma_gitlab.rs | 220 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 1 file changed, 220 insertions(+)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `IssueApi` (crates/tc2/src/plataforma/gitlab.rs:239) ~ `IssueApi` (crates/tc2/src/plataforma/github.rs:147)
- `IssueCreadoApi` (crates/tc2/src/plataforma/gitlab.rs:249) ~ `IssueCreadoApi` (crates/tc2/src/plataforma/github.rs:160)
- `persona` (crates/tc2/src/plataforma/gitlab.rs:684) ~ `persona` (crates/tc2/src/ciclo/liberar.rs:394), `persona` (crates/tc2/src/ciclo/mod.rs:798), `persona` (crates/tc2/src/init/inventario.rs:757) y 12 mas
- `abiertos` (crates/tc2/src/plataforma/gitlab.rs:688) ~ `abierto` (crates/tc2/src/hallazgos/mod.rs:1493), `abierto` (crates/tc2/src/hallazgos/mod.rs:2693), `Abierto` (crates/tc2/src/metricas/fuente.rs:109) y 8 mas
- `crear` (crates/tc2/src/plataforma/gitlab.rs:704) ~ `crear` (crates/tc2/src/git/rama.rs:347), `crear` (crates/tc2/src/plataforma/github.rs:450), `crear` (crates/tc2/src/plataforma/github.rs:513) y 4 mas
- `actualizar` (crates/tc2/src/plataforma/gitlab.rs:723) ~ `actualizar` (crates/tc2/src/actualizar_cli.rs:162), `actualizar` (crates/tc2/src/git/remoto.rs:449), `actualizar` (crates/tc2/src/plataforma/github.rs:535) y 2 mas
- `espejo_tablero` (crates/tc2/src/plataforma/gitlab.rs:916) ~ `espejo_tablero` (crates/tc2/src/plataforma/github.rs:876), `espejo_tablero` (crates/tc2/src/plataforma/mod.rs:484), `espejo_tablero` (crates/tc2/tests/comun/plataforma.rs:40) y 1 mas

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `IssueApi` (crates/tc2/src/plataforma/gitlab.rs:239) ~ `NivelApi` (crates/tc2/src/plataforma/gitlab.rs:260): 100 %
- `actualizar` (crates/tc2/src/plataforma/gitlab.rs:723) ~ `actualizar` (crates/tc2/src/plataforma/github.rs:535): 100 %
- `espejo_tablero` (crates/tc2/src/plataforma/gitlab.rs:916) ~ `espejo_tablero` (crates/tc2/src/plataforma/github.rs:876): 100 %
- `crear` (crates/tc2/src/plataforma/gitlab.rs:704) ~ `crear` (crates/tc2/src/plataforma/github.rs:513): 94 %
- `IssueApi` (crates/tc2/src/plataforma/gitlab.rs:239) ~ `CheckRunApi` (crates/tc2/src/plataforma/github.rs:249): 88 %

