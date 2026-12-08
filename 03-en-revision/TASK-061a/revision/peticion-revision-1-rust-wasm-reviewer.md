# Peticion de revision — TASK-061a (ronda 1)

- Tarea: TASK-061a — operación espejo-tablero en el puerto y adaptador GitHub (parte a de TASK-061)
- Rama revisada: feature/task-061-f8-4-espejo-opcional-en-issues-de-github
- Rama base: develop
- Commit revisado (HEAD): 755991ab40c6ded3c2980dbe2a289655f08b8d9c
- Fecha: 2026-12-08
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-061a (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-061a/tarea.md
- tareas/03-en-revision/TASK-061a/planificacion/
- crates/tc2/src/i18n/catalogo/plataforma.rs
- crates/tc2/src/plataforma/github.rs
- crates/tc2/src/plataforma/http.rs
- crates/tc2/src/plataforma/mod.rs
- crates/tc2/src/plataforma/operaciones.rs
- crates/tc2/tests/comun/plataforma.rs
- crates/tc2/tests/plataforma.rs

## Commits a revisar (git log develop..HEAD)

````
755991ab chore(TASK-061a): criterios y autorrevision
aa081af3 fix(TASK-061a): el espejo compara el cuerpo sin finales de linea CRLF
48cff130 feat(TASK-061a): operacion espejo-tablero en el puerto y adaptador GitHub
94cbfcd4 chore(TASK-061a): tarea en curso
````

## Diff de tu dominio (7 fichero(s) de 8; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/i18n/catalogo/plataforma.rs b/crates/tc2/src/i18n/catalogo/plataforma.rs
index aceed903..26239e47 100644
--- a/crates/tc2/src/i18n/catalogo/plataforma.rs
+++ b/crates/tc2/src/i18n/catalogo/plataforma.rs
@@ -342,6 +342,14 @@ crate::i18n::textos! {
         es: "esta plataforma no publica el check revision-ia (la revision IA en CI solo existe en GitHub): no hay informe que leer",
         en: "this platform does not publish the revision-ia check (AI review in CI only exists on GitHub): there is no report to read",
     }
+    ESPEJO_NO_SOPORTADO {
+        es: "esta plataforma no tiene el espejo del tablero en issues (F8-4): el tablero sigue en tc2 board",
+        en: "this platform has no board mirror in issues (F8-4): the board is still in tc2 board",
+    }
+    ESPEJO_SIN_MARCA {
+        es: "el cuerpo del espejo tiene que llevar la marca <!-- tc2:espejo-tablero -->: sin ella, la siguiente vez no se encontraria el issue y se crearia otro",
+        en: "the mirror body must carry the marker <!-- tc2:espejo-tablero -->: without it, the next run would not find the issue and would create another",
+    }
     VERIFICACION_DE_RAMA_NO_SOPORTADA {
         es: "esta plataforma no publica la linea arbol= del check verificacion en la API (en GitLab vive en el artefacto y nadie la lee): no hay minutos de CI repetidos que medir",
         en: "this platform does not expose the arbol= line of the verificacion check via the API (on GitLab it lives in the artifact and nobody reads it): there are no repeated CI minutes to measure",
diff --git a/crates/tc2/src/plataforma/github.rs b/crates/tc2/src/plataforma/github.rs
index 0f68a892..2e85a2e5 100644
--- a/crates/tc2/src/plataforma/github.rs
+++ b/crates/tc2/src/plataforma/github.rs
@@ -16,10 +16,10 @@ use super::credenciales::{Credenciales, Rol};
 use super::errores::{self, es_aviso_de_plan};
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
 use super::puertas::{self, EstadoCheck, Lecturas, Origenes, Puerta};
 use super::{
@@ -81,6 +81,10 @@ enum Endpoint<'a> {
     CommitsDelPr(u64),
     PermisosWorkflow,
     Commit(&'a str),
+    /// Issues abiertos del repo (la API mezcla los PR: se quitan al leer).
+    IssuesAbiertos,
+    CrearIssue,
+    EditarIssue(u64),
 }
 
 impl Endpoint<'_> {
@@ -129,10 +133,34 @@ impl Endpoint<'_> {
             Self::CommitsDelPr(n) => (Metodo::Get, format!("{r}/pulls/{n}/commits?per_page=100")),
             Self::PermisosWorkflow => (Metodo::Get, format!("{r}/actions/permissions/workflow")),
             Self::Commit(sha) => (Metodo::Get, format!("{r}/commits/{sha}")),
+            Self::IssuesAbiertos => (Metodo::Get, format!("{r}/issues?state=open&per_page=100")),
+            Self::CrearIssue => (Metodo::Post, format!("{r}/issues")),
+            Self::EditarIssue(n) => (Metodo::Patch, format!("{r}/issues/{n}")),
         }
     }
 }
 
+/// Un issue de la lista (`GET /repos/{o}/{r}/issues`,
+/// <https://docs.github.com/en/rest/issues/issues>, 2026-12-08): la lista
+/// trae tambien los PR, con la clave `pull_request`.
+#[derive(Deserialize)]
+struct IssueApi {
+    number: u64,
+    #[serde(default)]
+    body: Option<String>,
+    /// `null` si la cuenta se borro.
+    #[serde(default)]
+    user: Option<UsuarioApi>,
+    #[serde(default)]
+    pull_request: Option<serde::de::IgnoredAny>,
+}
+
+/// La respuesta de crear un issue: solo el numero.
+#[derive(Deserialize)]
+struct IssueCreadoApi {
+    number: u64,
+}
+
 #[derive(Deserialize)]
 struct CommitDePrApi {
     #[serde(default)]
@@ -453,6 +481,75 @@ impl AbrePr for GitHub {
     }
 }
 
+/// Permisos de `espejo-tablero` (token de persona de grano fino:
+/// «Issues» read y write).
+const PERMISO_LEER_ISSUES: &str = "issues:read";
+const PERMISO_ESCRIBIR_ISSUES: &str = "issues:write";
+
+impl EscribeEspejo for GitHub {
+    fn persona(&self) -> Paso<()> {
+        self.exigir_persona(ESPEJO_TABLERO)
+    }
+
+    fn abiertos(&self) -> Paso<Vec<IssueLeido>> {
+        let (_, ruta) = self.ep(&Endpoint::IssuesAbiertos);
+        let v: Vec<IssueApi> = self.con.leer_paginas(
+            ESPEJO_TABLERO,
+            Rol::Persona,
+            PERMISO_LEER_ISSUES,
+            ruta,
+            |c| self.con.parsear(ESPEJO_TABLERO, c),
+        )?;
+        Ok(v.into_iter()
+            .filter(|i| i.pull_request.is_none())
+            .map(|i| IssueLeido {
+                numero: i.number,
+                autor: i.user.map(Usuario::from),
+                cuerpo: i.body.unwrap_or_default(),
+            })
+            .collect())
+    }
+
+    fn crear(&self, titulo: &str, cuerpo: &str) -> Paso<u64> {
+        let datos = serde_json::json!({ "title": titulo, "body": cuerpo }).to_string();
+        let r = self.con.pedir(
+            ESPEJO_TABLERO,
+            Rol::Persona,
+            self.ep(&Endpoint::CrearIssue),
+            Some(&datos),
+        )?;
+        if !r.exito() {
+            return Err(self.con.traducir(
+                ESPEJO_TABLERO,
+                Rol::Persona,
+                PERMISO_ESCRIBIR_ISSUES,
+                &r,
+            ));
+        }
+        Ok(self
+            .con
+            .parsear::<IssueCreadoApi>(ESPEJO_TABLERO, &r.cuerpo)?
+            .number)
+    }
+
+    fn actualizar(&self, n: u64, cuerpo: &str) -> Paso<()> {
+        let datos = serde_json::json!({ "body": cuerpo }).to_string();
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
+                .traducir(ESPEJO_TABLERO, Rol::Persona, PERMISO_ESCRIBIR_ISSUES, &r))
+        }
+    }
+}
+
 impl GitHub {
     /// El merge commit por API del PR `pr` si su head sigue siendo `sha`
     /// (CAS), con el rol `rol`: el cuerpo comun de `merge-pr` (persona) y de
@@ -776,6 +873,10 @@ impl Plataforma for GitHub {
         Ok(Some((pr.number, resumenes)))
     }
 
+    fn espejo_tablero(&self, titulo: &str, cuerpo: &str) -> Informe {
+        operaciones::espejo(self, self.con.personas(), titulo, cuerpo)
+    }
+
     fn merge_pr(&self, pr: u64, sha: &str) -> Informe {
         if let Err(i) = entrada_merge(sha, || self.exigir_persona(MERGE_PR)) {
             return i;
diff --git a/crates/tc2/src/plataforma/http.rs b/crates/tc2/src/plataforma/http.rs
index 0b2b56e1..64677291 100644
--- a/crates/tc2/src/plataforma/http.rs
+++ b/crates/tc2/src/plataforma/http.rs
@@ -47,6 +47,8 @@ pub enum Metodo {
     Post,
     /// Mergear un PR.
     Put,
+    /// Editar en parte (el cuerpo del issue del espejo, F8-4).
+    Patch,
 }
 
 impl Metodo {
@@ -56,6 +58,7 @@ impl Metodo {
             Self::Get => "GET",
             Self::Post => "POST",
             Self::Put => "PUT",
+            Self::Patch => "PATCH",
         }
     }
 }
@@ -257,6 +260,10 @@ impl Cliente {
                 .cabeceras(self.agente.put(&url), token)
                 .header("Content-Type", "application/json")
                 .send(cuerpo.unwrap_or("{}")),
+            Metodo::Patch => self
+                .cabeceras(self.agente.patch(&url), token)
+                .header("Content-Type", "application/json")
+                .send(cuerpo.unwrap_or("{}")),
         };
         let mut r = resultado.map_err(clasificar)?;
         let estado = r.status().as_u16();
diff --git a/crates/tc2/src/plataforma/mod.rs b/crates/tc2/src/plataforma/mod.rs
index 4eef3265..2186e451 100644
--- a/crates/tc2/src/plataforma/mod.rs
+++ b/crates/tc2/src/plataforma/mod.rs
@@ -36,6 +36,7 @@ pub use deteccion::{Destino, detectar};
 pub use entorno_git::{AutorGit, entorno_git};
 pub use github::GitHub;
 pub use gitlab::GitLab;
+pub use operaciones::{ESPEJO_TABLERO, MARCA_ESPEJO};
 pub use personas::{Clave, Persona, Personas};
 pub use puertas::{EstadoCheck, Lecturas, evaluar};
 
@@ -474,6 +475,22 @@ pub trait Plataforma {
         )
     }
 
+    /// `espejo-tablero` (persona; F8-4, adenda de TASK-061 a F1-13): un
+    /// unico issue con `titulo` y `cuerpo` (que lleva
+    /// [`operaciones::MARCA_ESPEJO`]), creado o reescrito con el token de la
+    /// persona de la lista. Nada de lo leido del issue vuelve al estado
+    /// (RR-10, F1-1 alternativa C). Por defecto, `rechazada
+    /// motivo=no-soportada`.
+    fn espejo_tablero(&self, titulo: &str, cuerpo: &str) -> Informe {
+        let _ = (titulo, cuerpo);
+        Informe::nuevo(
+            operaciones::ESPEJO_TABLERO,
+            crate::contrato::Resultado::Rechazada,
+        )
+        .con("motivo", "no-soportada")
+        .diagnostico(&crate::i18n::catalogo::plataforma::ESPEJO_NO_SOPORTADO)
+    }
+
     /// `estado-puertas` (agente o persona): checks con su origen,
     /// aprobaciones de personas y rama al dia.
     fn estado_puertas(&self, rol: Rol, pr: u64, modelo: &ModeloPuertas) -> Informe;
diff --git a/crates/tc2/src/plataforma/operaciones.rs b/crates/tc2/src/plataforma/operaciones.rs
index a5aaed4e..79fe750e 100644
--- a/crates/tc2/src/plataforma/operaciones.rs
+++ b/crates/tc2/src/plataforma/operaciones.rs
@@ -10,7 +10,7 @@ use std::cell::OnceCell;
 
 use super::conexion::{rama_valida, rol_no_valido, uso};
 use super::credenciales::Rol;
-use super::{Paso, PrAbierto, ReglasLeidas, puertas};
+use super::{Paso, Personas, PrAbierto, ReglasLeidas, Usuario, puertas};
 use crate::contrato::{Informe, Resultado, Valor};
 use crate::git::es_sha;
 use crate::i18n::catalogo::plataforma as t;
@@ -43,6 +43,13 @@ pub(crate) const IDENTIDAD: &str = "identidad";
 /// Nombre de la operacion `leer-plan`.
 pub(crate) const LEER_PLAN: &str = "leer-plan";
 
+/// Nombre de la operacion `espejo-tablero` (F8-4, adenda de TASK-061 a F1-13).
+pub const ESPEJO_TABLERO: &str = "espejo-tablero";
+
+/// Marca que identifica el issue del espejo del tablero: lo que se busca al
+/// releer y lo que el cuerpo tiene que llevar.
+pub const MARCA_ESPEJO: &str = "<!-- tc2:espejo-tablero -->";
+
 /// Lo que dio la escritura que crea el PR.
 pub(crate) enum Creado {
     /// Creado, con su numero.
@@ -112,6 +119,100 @@ pub(crate) fn abrir_pr(
     }
 }
 
+/// Un issue abierto tal como lo lee un adaptador: numero, autor (`None` si
+/// la cuenta se borro) y cuerpo.
+pub(crate) struct IssueLeido {
+    pub numero: u64,
+    pub autor: Option<Usuario>,
+    pub cuerpo: String,
+}
+
+/// Las lecturas y escrituras de `espejo-tablero` de un adaptador. Todas con
+/// el token de la persona.
+pub(crate) trait EscribeEspejo {
+    /// La identidad de persona, que tiene que estar en la lista.
+    fn persona(&self) -> Paso<()>;
+
+    /// Los issues abiertos del repo (sin PR), todos los que de la lista
+    /// paginada.
+    fn abiertos(&self) -> Paso<Vec<IssueLeido>>;
+
+    /// Crea el issue y da su numero.
+    fn crear(&self, titulo: &str, cuerpo: &str) -> Paso<u64>;
+
+    /// Reescribe el cuerpo del issue `n`.
+    fn actualizar(&self, n: u64, cuerpo: &str) -> Paso<()>;
+}
+
+/// `espejo-tablero` (persona; F8-4): un unico issue con `cuerpo`, que tiene
+/// que llevar [`MARCA_ESPEJO`]. Valida sin llamar, exige la persona y busca
+/// los abiertos con la marca y autor de la lista de personas (otro autor no
+/// cuenta: nadie suplanta el espejo creando un issue con la marca). Sin
+/// ninguno, lo crea (`ok issue=N`); con el mismo cuerpo, `sin-cambios`; si
+/// no, reescribe el de numero menor (`ok issue=N actualizado=si`). Si hay
+/// mas de uno (dos personas a la vez: los issues no dan «ya existe»),
+/// `duplicados=M` dice cuantos sobran. Nada de lo leido sale en la linea.
+pub(crate) fn espejo(
+    a: &impl EscribeEspejo,
+    personas: &Personas,
+    titulo: &str,
+    cuerpo: &str,
+) -> Informe {
+    if titulo.trim().is_empty() || titulo.chars().any(char::is_control) {
+        return uso(ESPEJO_TABLERO, "titulo-invalido", &t::TITULO_NO_VALIDO);
+    }
+    if !cuerpo.contains(MARCA_ESPEJO) {
+        return uso(ESPEJO_TABLERO, "cuerpo-sin-marca", &t::ESPEJO_SIN_MARCA);
+    }
+    if let Err(i) = a.persona() {
+        return i;
+    }
+    let mut suyos: Vec<IssueLeido> = match a.abiertos() {
+        Ok(v) => v
+            .into_iter()
+            .filter(|i| i.cuerpo.contains(MARCA_ESPEJO))
+            .filter(|i| i.autor.as_ref().is_some_and(|u| u.es_persona(personas)))
+            .collect(),
+        Err(i) => return i,
+    };
+    suyos.sort_by_key(|i| i.numero);
+    let sobran = suyos.len().saturating_sub(1);
+    let con_duplicados = |i: Informe| {
+        if sobran > 0 {
+            i.con("duplicados", sobran.to_string())
+        } else {
+            i
+        }
+    };
+    let Some(viejo) = suyos.first() else {
+        return match a.crear(titulo, cuerpo) {
+            Ok(n) => Informe::nuevo(ESPEJO_TABLERO, Resultado::Ok).con("issue", n.to_string()),
+            Err(i) => i,
+        };
+    };
+    let n = viejo.numero.to_string();
+    if mismo_cuerpo(&viejo.cuerpo, cuerpo) {
+        return con_duplicados(
+            Informe::nuevo(ESPEJO_TABLERO, Resultado::SinCambios).con("issue", n),
+        );
+    }
+    match a.actualizar(viejo.numero, cuerpo) {
+        Ok(()) => con_duplicados(
+            Informe::nuevo(ESPEJO_TABLERO, Resultado::Ok)
+                .con("issue", n)
+                .con("actualizado", "si"),
+        ),
+        Err(i) => i,
+    }
+}
+
+/// El mismo cuerpo salvo finales de linea y blancos al final: una edicion
+/// desde la web de la plataforma guarda `\r\n`, y sin esto cada ejecucion
+/// reescribiria el issue.
+fn mismo_cuerpo(a: &str, b: &str) -> bool {
+    a.replace("\r\n", "\n").trim_end() == b.replace("\r\n", "\n").trim_end()
+}
+
 /// Entrada de `merge-pr`: el sha completo (sin llamar si no vale) y despues
 /// la persona de la lista.
 pub(crate) fn entrada_merge(sha: &str, exigir_persona: impl FnOnce() -> Paso<()>) -> Paso<()> {
@@ -342,7 +443,152 @@ pub(crate) fn merge_fallido(pr: u64, mut i: Informe) -> Informe {
 
 #[cfg(test)]
 mod tests {
-    use super::{MERGE_PR, mismo_head};
+    use std::cell::RefCell;
+
+    use super::{
+        ESPEJO_TABLERO, EscribeEspejo, IssueLeido, MARCA_ESPEJO, MERGE_PR, Paso, espejo, mismo_head,
+    };
+    use crate::contrato::{Informe, Resultado};
+    use crate::plataforma::{Personas, Usuario};
+
+    const PERSONA: u64 = 1001;
+
+    /// Plataforma en memoria: issues `(numero, autor, cuerpo)` y lo escrito.
+    #[derive(Default)]
+    struct Issues {
+        hay: RefCell<Vec<(u64, u64, String)>>,
+        escrito: RefCell<Vec<String>>,
+        sin_persona: bool,
+    }
+
+    impl EscribeEspejo for Issues {
+        fn persona(&self) -> Paso<()> {
+            if self.sin_persona {
+                return Err(
+                    Informe::nuevo(ESPEJO_TABLERO, Resultado::Rechazada).con("motivo", "identidad")
+                );
+            }
+            Ok(())
+        }
+        fn abiertos(&self) -> Paso<Vec<IssueLeido>> {
+            self.escrito.borrow_mut().push("leer".into());
+            Ok(self
+                .hay
+                .borrow()
+                .iter()
+                .map(|(n, autor, c)| IssueLeido {
+                    numero: *n,
+                    autor: Some(Usuario {
+                        login: "x".into(),
+                        id: *autor,
+                        tipo: "User".into(),
+                    }),
+                    cuerpo: c.clone(),
+                })
+                .collect())
+        }
+        fn crear(&self, _titulo: &str, cuerpo: &str) -> Paso<u64> {
+            let n = 40 + self.hay.borrow().len() as u64;
+            self.hay.borrow_mut().push((n, PERSONA, cuerpo.into()));
+            self.escrito.borrow_mut().push(format!("crear {n}"));
+            Ok(n)
+        }
+        fn actualizar(&self, n: u64, cuerpo: &str) -> Paso<()> {
+            for i in self.hay.borrow_mut().iter_mut().filter(|i| i.0 == n) {
+                i.2 = cuerpo.into();
+            }
+            self.escrito.borrow_mut().push(format!("actualizar {n}"));
+            Ok(())
+        }
+    }
+
+    fn cuerpo(texto: &str) -> String {
+        format!("{MARCA_ESPEJO}\n{texto}")
+    }
+
+    fn lanzar(a: &Issues, c: &str) -> String {
+        espejo(a, &Personas::nuevas([PERSONA]), "Tablero de TaskCode", c).linea()
+    }
+
+    /// F8-4, criterio 1 de TASK-061a: crea si no hay, `sin-cambios` con el
+    /// mismo cuerpo, `actualizado=si` sobre el mismo issue si cambia, y
+    /// nunca un segundo `crear`.
+    #[test]
+    fn espejo_idempotente() {
+        let a = Issues::default();
+        assert_eq!(lanzar(&a, &cuerpo("v1")), "espejo-tablero ok issue=40");
+        assert_eq!(
+            lanzar(&a, &cuerpo("v1")),
+            "espejo-tablero sin-cambios issue=40"
+        );
+        assert_eq!(
+            lanzar(&a, &cuerpo("v2")),
+            "espejo-tablero ok issue=40 actualizado=si"
+        );
+        assert_eq!(
+            lanzar(&a, &cuerpo("v2")),
+            "espejo-tablero sin-cambios issue=40"
+        );
+        // Guardado con CRLF (edicion web) y blancos al final: el mismo.
+        a.hay.borrow_mut()[0].2 = cuerpo("v2\r\nfin\r\n");
+        assert_eq!(
+            lanzar(&a, &cuerpo("v2\nfin")),
+            "espejo-tablero sin-cambios issue=40"
+        );
+        assert_eq!(
+            *a.escrito.borrow(),
+            [
+                "leer",
+                "crear 40",
+                "leer",
+                "leer",
+                "actualizar 40",
+                "leer",
+                "leer"
+            ]
+        );
+    }
+
+    /// El issue con la marca de alguien de fuera de la lista no cuenta (se
+    /// crea el propio); con dos propios se actualiza el de numero menor y se
+    /// avisa de los que sobran.
+    #[test]
+    fn espejo_ignora_autores_de_fuera_y_avisa_duplicados() {
+        let a = Issues::default();
+        a.hay.borrow_mut().push((7, 4242, cuerpo("falso")));
+        a.hay.borrow_mut().push((8, PERSONA, "sin marca".into()));
+        assert_eq!(lanzar(&a, &cuerpo("v1")), "espejo-tablero ok issue=42");
+        a.hay.borrow_mut().push((30, PERSONA, cuerpo("otro")));
+        assert_eq!(
+            lanzar(&a, &cuerpo("v1")),
+            "espejo-tablero ok issue=30 actualizado=si duplicados=1"
+        );
+        assert_eq!(
+            lanzar(&a, &cuerpo("v1")),
+            "espejo-tablero sin-cambios issue=30 duplicados=1"
+        );
+    }
+
+    /// Entrada mala o persona que no vale: sin leer ni escribir.
+    #[test]
+    fn espejo_valida_antes_de_llamar() {
+        let a = Issues::default();
+        assert_eq!(
+            lanzar(&a, "sin la marca"),
+            "espejo-tablero uso motivo=cuerpo-sin-marca"
+        );
+        let r = espejo(&a, &Personas::nuevas([PERSONA]), " ", &cuerpo("v1"));
+        assert_eq!(r.linea(), "espejo-tablero uso motivo=titulo-invalido");
+        let a = Issues {
+            sin_persona: true,
+            ..Issues::default()
+        };
+        assert_eq!(
+            lanzar(&a, &cuerpo("v1")),
+            "espejo-tablero rechazada motivo=identidad"
+        );
+        assert!(a.escrito.borrow().is_empty());
+    }
 
     /// TASK-157 (MEN-1 de la revision 1): sin head leido (un MR de GitLab
     /// sin `sha`) tambien es `head-cambiado`; solo el mismo sha pasa.
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-061a/planificacion/brainstorm/peticion-plan-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-061a/planificacion/plan-final.md                 |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-061a/tarea.md                                    | 14 ++++++++++----
 3 files changed, 10 insertions(+), 4 deletions(-)
````

## Tests del diff (2 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/comun/plataforma.rs" ":(literal)crates/tc2/tests/plataforma.rs"
````

````
crates/tc2/tests/comun/plataforma.rs |   6 ++++++
 crates/tc2/tests/plataforma.rs       | 135 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 2 files changed, 141 insertions(+)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `persona` (crates/tc2/src/plataforma/github.rs:490) ~ `persona` (crates/tc2/src/ciclo/liberar.rs:394), `persona` (crates/tc2/src/ciclo/mod.rs:798), `persona` (crates/tc2/src/init/inventario.rs:757) y 9 mas
- `abiertos` (crates/tc2/src/plataforma/github.rs:494) ~ `abierto` (crates/tc2/src/hallazgos/mod.rs:1493), `abierto` (crates/tc2/src/hallazgos/mod.rs:2693), `Abierto` (crates/tc2/src/metricas/fuente.rs:109) y 5 mas
- `crear` (crates/tc2/src/plataforma/github.rs:513) ~ `crear` (crates/tc2/src/git/rama.rs:347), `crear` (crates/tc2/src/plataforma/gitlab.rs:501), `crear` (crates/tc2/src/plataforma/operaciones.rs:71) y 1 mas
- `actualizar` (crates/tc2/src/plataforma/github.rs:535) ~ `actualizar` (crates/tc2/src/actualizar_cli.rs:162), `actualizar` (crates/tc2/src/git/remoto.rs:449)
- `persona` (crates/tc2/src/plataforma/operaciones.rs:134) ~ `persona` (crates/tc2/src/ciclo/liberar.rs:394), `persona` (crates/tc2/src/ciclo/mod.rs:798), `persona` (crates/tc2/src/init/inventario.rs:757) y 9 mas
- `abiertos` (crates/tc2/src/plataforma/operaciones.rs:138) ~ `abierto` (crates/tc2/src/hallazgos/mod.rs:1493), `abierto` (crates/tc2/src/hallazgos/mod.rs:2693), `Abierto` (crates/tc2/src/metricas/fuente.rs:109) y 5 mas
- `crear` (crates/tc2/src/plataforma/operaciones.rs:141) ~ `crear` (crates/tc2/src/git/rama.rs:347), `crear` (crates/tc2/src/plataforma/github.rs:422), `crear` (crates/tc2/src/plataforma/gitlab.rs:501) y 1 mas
- `actualizar` (crates/tc2/src/plataforma/operaciones.rs:144) ~ `actualizar` (crates/tc2/src/actualizar_cli.rs:162), `actualizar` (crates/tc2/src/git/remoto.rs:449)
- `cuerpo` (crates/tc2/src/plataforma/operaciones.rs:505) ~ `Cuerpo` (crates/tc2/src/tarea/cuerpo.rs:61), `cuerpo` (crates/tc2/src/transcripcion.rs:263)
- `lanzar` (crates/tc2/src/plataforma/operaciones.rs:509) ~ `lanzar` (.github/scripts/probar-lanzador.sh:52), `lanzar` (crates/tc2/src/git/puerto.rs:539), `Lanzar` (crates/tc2/src/lote/diario.rs:316) y 8 mas

### Posible duplicacion dentro de la tarea

Definiciones nuevas parecidas entre si: la misma tarea puede estar escribiendo dos veces lo mismo.

- `persona` (crates/tc2/src/plataforma/github.rs:490) ~ `persona` (crates/tc2/src/plataforma/operaciones.rs:134)
- `abiertos` (crates/tc2/src/plataforma/github.rs:494) ~ `abiertos` (crates/tc2/src/plataforma/operaciones.rs:138)
- `crear` (crates/tc2/src/plataforma/github.rs:513) ~ `crear` (crates/tc2/src/plataforma/operaciones.rs:141)
- `actualizar` (crates/tc2/src/plataforma/github.rs:535) ~ `actualizar` (crates/tc2/src/plataforma/operaciones.rs:144)
- `espejo_tablero` (crates/tc2/src/plataforma/github.rs:876) ~ `espejo_tablero` (crates/tc2/src/plataforma/mod.rs:484)

