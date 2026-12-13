# Peticion de revision — TASK-191 (ronda 1)

- Tarea: TASK-191 — plataforma.api solo hacia el host de origin o una lista local (F9-6 N2)
- Rama revisada: fix/task-191-plataforma-api-solo-hacia-el-host-de-ori
- Rama base: develop
- Commit revisado (HEAD): d794be4415bcef3540e12a21dce220528b258058
- Fecha: 2026-12-13
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-191 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-191/tarea.md
- tareas/03-en-revision/TASK-191/planificacion/
- crates/tc2/src/i18n/catalogo/plataforma.rs
- crates/tc2/src/identidad.rs
- crates/tc2/src/init/inventario.rs
- crates/tc2/src/lib.rs
- crates/tc2/src/plataforma/credenciales.rs
- crates/tc2/src/plataforma/deteccion.rs
- crates/tc2/src/plataforma/http.rs
- crates/tc2/tests/comun/catalogo.rs
- crates/tc2/tests/identidad.rs
- crates/tc2/tests/init.rs
- crates/tc2/tests/tablero.rs

## Commits a revisar (git log develop..HEAD)

````
d794be44 chore(TASK-191): autorrevision
1cd761e1 fix(TASK-191): plataforma.api solo hacia el host de origin o TC2_API_HOSTS (N2)
d717ad34 chore(TASK-191): tarea en curso
````

## Diff de tu dominio (11 fichero(s) de 14; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/i18n/catalogo/plataforma.rs b/crates/tc2/src/i18n/catalogo/plataforma.rs
index 393141b2..1592da38 100644
--- a/crates/tc2/src/i18n/catalogo/plataforma.rs
+++ b/crates/tc2/src/i18n/catalogo/plataforma.rs
@@ -276,6 +276,10 @@ crate::i18n::textos! {
         es: "la clave plataforma dice {plataforma} y origin es de {host}",
         en: "the plataforma key says {plataforma} and origin is on {host}",
     }
+    API_OTRO_HOST {
+        es: "la API de la configuracion ({api}) no esta en el host de origin ({host}): los tokens irian a otro servidor. Si es tuyo, declaralo en esta maquina con la variable {variable} (p. ej. {variable}={api}); la configuracion del repo no puede hacerlo",
+        en: "the configured API ({api}) is not on the origin host ({host}): tokens would go to another server. If it is yours, declare it on this machine with the {variable} variable (e.g. {variable}={api}); the repository configuration cannot",
+    }
     API_NO_CAMBIABLE {
         es: "origin es de {host} y su API es {api}: la clave de la configuracion no puede cambiarla",
         en: "origin is on {host} and its API is {api}: the configuration key cannot change it",
diff --git a/crates/tc2/src/identidad.rs b/crates/tc2/src/identidad.rs
index 7980b863..de2803fe 100644
--- a/crates/tc2/src/identidad.rs
+++ b/crates/tc2/src/identidad.rs
@@ -439,18 +439,23 @@ fn orden_paso(e: Entorno<'_>) -> Paso<Informe> {
 /// de la configuracion de la base (F1-13, decision 7). Sin `origin` o con
 /// una plataforma que no se reconoce, `rechazada motivo=plataforma`. La
 /// comparten `identidad`, `start` y `board`.
-pub fn destino_de(g: &Git, dir: &Path) -> Paso<Destino> {
+pub fn destino_de(g: &Git, dir: &Path, hosts_api: &[String]) -> Paso<Destino> {
     let Some(url) = git::estado::url_origin(g, dir, NOMBRE)? else {
         return Err(Informe::nuevo(NOMBRE, Resultado::Rechazada)
             .con("motivo", "plataforma")
             .diagnostico(&t::SIN_ORIGIN));
     };
-    destino_de_url(g, dir, &url)
+    destino_de_url(g, dir, &url, hosts_api)
 }
 
-fn destino_de_url(g: &Git, dir: &Path, url: &str) -> Paso<Destino> {
+fn destino_de_url(g: &Git, dir: &Path, url: &str, hosts_api: &[String]) -> Paso<Destino> {
     let clave = clave_plataforma(g, dir)?;
-    detectar(url, clave.as_ref().map(|(p, a)| (*p, a.as_str()))).map_err(|i| i.renombrado(NOMBRE))
+    detectar(
+        url,
+        clave.as_ref().map(|(p, a)| (*p, a.as_str())),
+        hosts_api,
+    )
+    .map_err(|i| i.renombrado(NOMBRE))
 }
 
 /// El adaptador de `destino` con `credenciales` y la lista de `personas`.
@@ -542,10 +547,11 @@ pub fn conectar_produccion<'a>(
 ) -> impl Fn(&Personas) -> Result<Conectada, Consulta> + 'a {
     move |personas: &Personas| {
         // La misma deteccion que `identidad` y `start` (D6 de TASK-033).
-        let destino = destino_de(g, dir).map_err(|_| Consulta::NoConfigurada)?;
         // `tiene` no habla con la red: una App del agente cuenta como
         // identidad aunque su token se acune despues (F6-1).
         let credenciales = de_entorno();
+        let destino =
+            destino_de(g, dir, &credenciales.hosts_api()).map_err(|_| Consulta::NoConfigurada)?;
         let rol = if credenciales.tiene(Rol::Persona) {
             Rol::Persona
         } else if credenciales.tiene(Rol::Agente) {
@@ -579,7 +585,7 @@ pub fn resolver(e: Entorno<'_>) -> Paso<Quien> {
         let rama_base = config::BASE.strip_prefix("origin/").unwrap_or(config::BASE);
         git::remoto::traer_rama(e.git, e.dir, NOMBRE, rama_base)?;
     }
-    let destino = destino_de_url(e.git, e.dir, &url)?;
+    let destino = destino_de_url(e.git, e.dir, &url, &e.credenciales.hosts_api())?;
     let proveedor = destino.proveedor;
     let personas = personas_de_base(e.git, e.dir)?;
     let plataforma = adaptador(destino, e.credenciales, personas.clone())?;
diff --git a/crates/tc2/src/init/inventario.rs b/crates/tc2/src/init/inventario.rs
index f86337bf..e1869869 100644
--- a/crates/tc2/src/init/inventario.rs
+++ b/crates/tc2/src/init/inventario.rs
@@ -769,11 +769,15 @@ fn plataforma(
     let Some(url) = url_origin(c.git, principal, NOMBRE)? else {
         return Ok(Err("sin-remoto".to_owned()));
     };
-    let destino = match detectar(&url, clave.map(|(p, a)| (*p, a.as_str()))) {
+    let credenciales = (c.credenciales)();
+    let destino = match detectar(
+        &url,
+        clave.map(|(p, a)| (*p, a.as_str())),
+        &credenciales.hosts_api(),
+    ) {
         Ok(d) => d,
         Err(i) => return Ok(Err(motivo_de_deteccion(&i))),
     };
-    let credenciales = (c.credenciales)();
     if !credenciales.tiene(Rol::Persona) {
         return Ok(Err("sin-token".to_owned()));
     }
diff --git a/crates/tc2/src/lib.rs b/crates/tc2/src/lib.rs
index 2ec7915f..f8c2b87f 100644
--- a/crates/tc2/src/lib.rs
+++ b/crates/tc2/src/lib.rs
@@ -718,9 +718,10 @@ fn con_plataforma(
     orden: impl FnOnce(&revision::Entorno<'_>) -> Informe,
 ) -> Informe {
     let conectar = || -> plataforma::Paso<Box<dyn plataforma::Plataforma>> {
-        let destino = identidad::destino_de(e.git, e.dir)?;
+        let credenciales = plataforma::de_entorno();
+        let destino = identidad::destino_de(e.git, e.dir, &credenciales.hosts_api())?;
         let personas = identidad::personas_de_base(e.git, e.dir)?;
-        identidad::adaptador(destino, plataforma::de_entorno(), personas)
+        identidad::adaptador(destino, credenciales, personas)
     };
     let claude = dir_claude();
     orden(&revision::Entorno {
diff --git a/crates/tc2/src/plataforma/credenciales.rs b/crates/tc2/src/plataforma/credenciales.rs
index 3c439fab..041b98e3 100644
--- a/crates/tc2/src/plataforma/credenciales.rs
+++ b/crates/tc2/src/plataforma/credenciales.rs
@@ -140,6 +140,13 @@ pub trait Credenciales {
     /// necesita saber que instalacion pedir. Lo llama el adaptador de
     /// GitHub al crearse; por defecto no hace nada.
     fn atar_github(&mut self, _base: &Base, _repo: &str) {}
+
+    /// Lista local de hosts de API admitidos fuera del host de `origin`
+    /// (`TC2_API_HOSTS`, TASK-191): vive con los tokens porque es la
+    /// maquina, no el repo, quien decide a donde van.
+    fn hosts_api(&self) -> Vec<String> {
+        Vec::new()
+    }
 }
 
 /// Configuracion de una App leida del entorno.
@@ -164,6 +171,7 @@ enum EstadoApp {
 pub struct CredencialesDeEntorno {
     tokens: BTreeMap<Rol, Secreto>,
     apps: BTreeMap<Rol, EstadoApp>,
+    hosts_api: Vec<String>,
 }
 
 impl std::fmt::Debug for CredencialesDeEntorno {
@@ -223,7 +231,12 @@ pub fn de_entorno_con(leer: impl Fn(&str) -> Option<String>, tty: bool) -> Crede
             tokens.insert(rol, Secreto::nuevo(t));
         }
     }
-    CredencialesDeEntorno { tokens, apps }
+    let hosts_api = super::deteccion::hosts_de(leer(super::deteccion::VARIABLE_HOSTS).as_deref());
+    CredencialesDeEntorno {
+        tokens,
+        apps,
+        hosts_api,
+    }
 }
 
 /// Id de App (numerico, un entero sin ceros a la izquierda: va sin comillas
@@ -248,6 +261,10 @@ impl Credenciales for CredencialesDeEntorno {
         self.obtener(rol).ok()
     }
 
+    fn hosts_api(&self) -> Vec<String> {
+        self.hosts_api.clone()
+    }
+
     fn obtener(&self, rol: Rol) -> Result<Secreto, FalloCredencial> {
         match self.apps.get(&rol) {
             Some(EstadoApp::Atada(app)) => app.obtener(rol),
@@ -285,7 +302,7 @@ impl Credenciales for CredencialesDeEntorno {
 
 /// Tokens fijos (tests y arneses E2E).
 #[derive(Debug, Clone, Default)]
-pub struct CredencialesFijas(BTreeMap<Rol, Secreto>);
+pub struct CredencialesFijas(BTreeMap<Rol, Secreto>, Vec<String>);
 
 impl CredencialesFijas {
     /// Sin ningun token.
@@ -299,12 +316,23 @@ impl CredencialesFijas {
         self.0.insert(rol, token);
         self
     }
+
+    /// Anade hosts a la lista local de API (`TC2_API_HOSTS`).
+    #[must_use]
+    pub fn con_hosts_api(mut self, hosts: &str) -> Self {
+        self.1.extend(super::deteccion::hosts_de(Some(hosts)));
+        self
+    }
 }
 
 impl Credenciales for CredencialesFijas {
     fn token(&self, rol: Rol) -> Option<Secreto> {
         self.0.get(&rol).cloned()
     }
+
+    fn hosts_api(&self) -> Vec<String> {
+        self.1.clone()
+    }
 }
 
 #[cfg(test)]
diff --git a/crates/tc2/src/plataforma/deteccion.rs b/crates/tc2/src/plataforma/deteccion.rs
index 1d14863b..a623fb5b 100644
--- a/crates/tc2/src/plataforma/deteccion.rs
+++ b/crates/tc2/src/plataforma/deteccion.rs
@@ -5,6 +5,10 @@
 //!
 //! Quien llama obtiene la URL con `git ls-remote --get-url origin` y la clave
 //! de `.taskcode/config.yml` (F3-1); aqui llegan como parametros.
+//!
+//! TASK-191 (N2 de la auditoria externa): en un host propio la API tiene que
+//! estar en el host de `origin` o en la lista local `TC2_API_HOSTS`; si no,
+//! quien escribe en `develop` desviaria los tokens a su servidor.
 
 use super::http::Base;
 use crate::contrato::{Informe, Resultado};
@@ -27,9 +31,27 @@ pub struct Destino {
     pub api: Base,
 }
 
+/// Variable con la lista local de hosts de API admitidos (TASK-191).
+pub const VARIABLE_HOSTS: &str = "TC2_API_HOSTS";
+
+/// `host` o `host:puerto` separados por comas, en minusculas y sin vacios.
+pub fn hosts_de(valor: Option<&str>) -> Vec<String> {
+    valor
+        .unwrap_or("")
+        .split(',')
+        .map(|h| h.trim().to_ascii_lowercase())
+        .filter(|h| !h.is_empty())
+        .collect()
+}
+
 /// Detecta la plataforma. `clave` es `(plataforma, url_api)` de la
-/// configuracion, si esta.
-pub fn detectar(url_origin: &str, clave: Option<(&str, &str)>) -> Result<Destino, Informe> {
+/// configuracion, si esta; `permitidos`, la lista local de hosts de API
+/// (`Credenciales::hosts_api`).
+pub fn detectar(
+    url_origin: &str,
+    clave: Option<(&str, &str)>,
+    permitidos: &[String],
+) -> Result<Destino, Informe> {
     let (host, proyecto) = partir_url(url_origin).ok_or_else(|| {
         Informe::nuevo(OP, Resultado::Rechazada)
             .con("motivo", "origin")
@@ -77,7 +99,20 @@ pub fn detectar(url_origin: &str, clave: Option<(&str, &str)>) -> Result<Destino
             (h, base)
         }
         (Some(h), None) => (h, api_oficial(h).map_err(rechazo)?),
-        (None, Some((d, base))) => (d, base),
+        // Host propio: la API en el host de origin o en la lista local, o
+        // los tokens irian a quien escribio la configuracion (N2).
+        (None, Some((d, base))) => {
+            let (host_api, autoridad) = base.autoridad();
+            if host_api != host && !permitidos.iter().any(|p| *p == host_api || *p == autoridad) {
+                return Err(rechazo(
+                    Mensaje::nuevo(&t::API_OTRO_HOST)
+                        .con("api", autoridad)
+                        .con("host", host)
+                        .con("variable", VARIABLE_HOSTS),
+                ));
+            }
+            (d, base)
+        }
         (None, None) => {
             return Err(rechazo(
                 Mensaje::nuevo(&t::DECLARA_PLATAFORMA).con("host", host),
@@ -157,7 +192,7 @@ mod tests {
             "git@github.com:charliebk/TaskCodeTwo.git",
             "ssh://git@github.com/charliebk/TaskCodeTwo",
         ] {
-            let d = detectar(url, None).ok();
+            let d = detectar(url, None, &[]).ok();
             assert_eq!(
                 d.map(|d| (d.proveedor, d.proyecto, d.api.texto().to_owned())),
                 Some((
@@ -168,11 +203,12 @@ mod tests {
                 "{url}"
             );
         }
-        let d = detectar("git@gitlab.com:g/sub/p.git", None).ok();
+        let d = detectar("git@gitlab.com:g/sub/p.git", None, &[]).ok();
         assert_eq!(d.map(|d| d.proveedor), Some(Proveedor::GitLab));
         let d = detectar(
             "https://git.empresa.com/o/r.git",
             Some(("github", "https://git.empresa.com/api/v3")),
+            &[],
         )
         .ok();
         assert_eq!(
@@ -206,8 +242,17 @@ mod tests {
             ("https://github.com/o", None),
             ("file:///c/repo", None),
             ("https://github.com/o/..", None),
+            // N2: host propio con la API en otro host y sin lista local.
+            (
+                "https://git.empresa.com/o/r.git",
+                Some(("github", "http://127.0.0.1:18765")),
+            ),
+            (
+                "https://git.empresa.com/o/r.git",
+                Some(("gitlab", "https://evil.example/api/v4")),
+            ),
         ] {
-            let r = detectar(url, clave);
+            let r = detectar(url, clave, &[]);
             assert!(
                 r.as_ref()
                     .is_err_and(|i| i.resultado == Resultado::Rechazada),
@@ -215,4 +260,33 @@ mod tests {
             );
         }
     }
+
+    /// TASK-191: la lista local admite el host o el host con puerto; otro
+    /// puerto del mismo host de la lista no.
+    #[test]
+    fn la_lista_local_admite_otro_host() {
+        let origin = "https://git.empresa.com/o/r.git";
+        let clave = Some(("github", "http://127.0.0.1:18765"));
+        for lista in ["127.0.0.1:18765", " Otro.Host , 127.0.0.1 "] {
+            assert!(
+                detectar(origin, clave, &hosts_de(Some(lista))).is_ok(),
+                "{lista}"
+            );
+        }
+        for lista in ["127.0.0.1:1", "git.empresa.com", ""] {
+            assert!(
+                detectar(origin, clave, &hosts_de(Some(lista))).is_err(),
+                "{lista}"
+            );
+        }
+        // Mismo host que origin, cualquier puerto: sin lista.
+        assert!(
+            detectar(
+                origin,
+                Some(("gitlab", "https://GIT.empresa.com:8443/api/v4")),
+                &[]
+            )
+            .is_ok()
+        );
+    }
 }
diff --git a/crates/tc2/src/plataforma/http.rs b/crates/tc2/src/plataforma/http.rs
index 64677291..af08f7f7 100644
--- a/crates/tc2/src/plataforma/http.rs
+++ b/crates/tc2/src/plataforma/http.rs
@@ -118,6 +118,19 @@ impl Base {
     pub fn texto(&self) -> &str {
         &self.0
     }
+
+    /// `host` y `host:puerto` de la base, en minusculas (TASK-191: se
+    /// compara con el host de `origin` y con `TC2_API_HOSTS`).
+    pub fn autoridad(&self) -> (String, String) {
+        let resto = self.0.split_once("://").map_or(self.0.as_str(), |(_, r)| r);
+        let autoridad = resto
+            .split('/')
+            .next()
+            .unwrap_or(resto)
+            .to_ascii_lowercase();
+        let host = autoridad.split(':').next().unwrap_or(&autoridad).to_owned();
+        (host, autoridad)
+    }
 }
 
 /// Puerto decimal entre 1 y 65535.
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-191/planificacion/brainstorm/peticion-unificador-1.md | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-191/planificacion/plan-final.md                       | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-191/tarea.md                                          | 8 +++++++-
 3 files changed, 7 insertions(+), 1 deletion(-)
````

## Tests del diff (4 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/comun/catalogo.rs" ":(literal)crates/tc2/tests/identidad.rs" ":(literal)crates/tc2/tests/init.rs" ":(literal)crates/tc2/tests/tablero.rs"
````

````
crates/tc2/tests/comun/catalogo.rs | 10 ++++++----
 crates/tc2/tests/identidad.rs      | 46 +++++++++++++++++++++++++++++++++++++++++++++-
 crates/tc2/tests/init.rs           | 13 +++++++++++--
 crates/tc2/tests/tablero.rs        | 23 ++++++++++++++++++++++-
 4 files changed, 84 insertions(+), 8 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `destino_de` (crates/tc2/src/identidad.rs:442) ~ `destino_de` (crates/tc2/src/ciclo/mod.rs:325)

