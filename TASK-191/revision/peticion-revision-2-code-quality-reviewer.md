# Peticion de revision — TASK-191 (ronda 2)

- Tarea: TASK-191 — plataforma.api solo hacia el host de origin o una lista local (F9-6 N2)
- Rama revisada: fix/task-191-plataforma-api-solo-hacia-el-host-de-ori
- Rama base: develop
- Commit revisado (HEAD): ee77ebc5776563e452bd4d48d819e88f5c3226cc
- Fecha: 2026-12-13
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-191 (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde d794be4415bcef3540e12a21dce220528b258058 (el commit revisado en la ronda anterior)
- Alcance: verificacion acotada al diff de las correcciones (motivo: la ronda anterior pidio cambios (5 hallazgo(s)))

## Instrucciones para el agente revisor (verificacion acotada)

Eres un revisor INDEPENDIENTE del agente que implemento. La rama ya paso una
revision completa: esta ronda verifica las correcciones de la ronda anterior,
no vuelve a revisar la rama entera ni los MENORES de la ronda anterior (tu
tabla solo trae CRITICOS e IMPORTANTES). Haz esto, y nada mas:

1. Comprueba, uno por uno, que cada hallazgo pendiente de tu tabla de abajo
   queda resuelto por el diff de esta ronda (los marcados `corregido` tambien:
   verificalo, no lo des por bueno). Para un CRITICO o IMPORTANTE, reproduce el
   fallo original y comprueba que ya no ocurre; puedes leer el repo entero si la
   causa no esta en el diff.
2. Ejecuta la suite (o el comando de verificacion del proyecto) sobre el commit
   revisado y di el resultado: verificar sin ejecutar no vale. Si esta peticion
   ya trae la verificacion de la ronda en verde para ese mismo commit, no la
   repitas: cita ese resultado y corre solo los tests de lo que verificas.
3. Busca en el diff de esta ronda el fallo que la correccion abre: es justo
   donde se cuelan los fallos nuevos. Si encuentras uno, construye el caso que
   lo rompe antes de reportarlo.

Solo abre un hallazgo NUEVO si es CRITICO o si lo introduce la propia correccion
(algo que el diff de esta ronda rompe). Lo demas que veas fuera de eso va como
nota al final del informe, no en la tabla: no abre otra ronda.

Clasifica cada hallazgo como
CRITICO (perdida de datos, corrupcion de estado, el comando hace lo
contrario de lo que dice), IMPORTANTE (comportamiento incorrecto en un
caso real, no de borde) o MENOR (todo lo demas). Un "sin hallazgos"
explicito tambien vale; inventar hallazgos, no. En la tabla, cada hallazgo pendiente que ya este
resuelto va como `corregido`; el que no, `abierto`. Vuelca tu salida en el
informe de esta ronda (informe-revision-2-code-quality-reviewer.md), sin borrar la peticion.

## Contexto permitido

Lee solo esto: el enunciado y el plan de la tarea, y los ficheros de tu parte del diff.
Si necesitas algo mas, leelo y anotalo con su motivo en `## Lecturas fuera del
contexto permitido` de tu informe.

- tareas/03-en-revision/TASK-191/tarea.md
- tareas/03-en-revision/TASK-191/planificacion/
- crates/tc2/src/espejo.rs
- crates/tc2/src/i18n/catalogo/tablero.rs
- crates/tc2/src/identidad.rs
- crates/tc2/src/tablero.rs
- crates/tc2/tests/tablero.rs

## Hallazgos de la ronda 1 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/identidad.rs:554 (aviso en crates/tc2/src/tablero.rs:849 y catalogo/tablero.rs:48) | informe-revision-1-code-quality-reviewer.md |

## Commits a revisar (git log d794be4415bcef3540e12a21dce220528b258058..HEAD)

````
ee77ebc5 chore(TASK-191): veredictos y autorrevision de la ronda 1
2e009756 fix(TASK-191): ronda 1, board avisa de TC2_API_HOSTS con la api en otro host
41b61d1a chore(TASK-191): peticion de revision ronda 1
````

## Diff desde la ronda anterior (git diff d794be4415bcef3540e12a21dce220528b258058..HEAD)

````diff
diff --git a/crates/tc2/src/espejo.rs b/crates/tc2/src/espejo.rs
index ff20969c..5db87cf6 100644
--- a/crates/tc2/src/espejo.rs
+++ b/crates/tc2/src/espejo.rs
@@ -80,9 +80,11 @@ fn escribir(e: &Entorno<'_>, idioma: Idioma) -> Result<Informe, Fallo> {
         return Err(Fallo::SinFrescura(l.frescura.anotar(i), aviso));
     }
     let c = (e.conectar)(&l.personas).map_err(|c| match c {
-        Consulta::NoConfigurada => Informe::nuevo(NOMBRE, Resultado::Rechazada)
-            .con("motivo", "plataforma")
-            .diagnostico(&txt::ESPEJO_SIN_PLATAFORMA),
+        Consulta::NoConfigurada | Consulta::ApiOtroHost => {
+            Informe::nuevo(NOMBRE, Resultado::Rechazada)
+                .con("motivo", "plataforma")
+                .diagnostico(&txt::ESPEJO_SIN_PLATAFORMA)
+        }
         _ => sin_persona(),
     })?;
     // Solo la persona: el agente no escribe en la plataforma en su nombre.
diff --git a/crates/tc2/src/i18n/catalogo/tablero.rs b/crates/tc2/src/i18n/catalogo/tablero.rs
index 0c4d52a0..85e25108 100644
--- a/crates/tc2/src/i18n/catalogo/tablero.rs
+++ b/crates/tc2/src/i18n/catalogo/tablero.rs
@@ -49,6 +49,10 @@ crate::i18n::textos! {
         es: "aviso: no se consultaron los PR: no se reconoce la plataforma de origin; configura la clave plataforma o usa --sin-plataforma",
         en: "warning: pull requests were not read: the platform of origin is not recognised; set the plataforma key or use --sin-plataforma",
     }
+    AVISO_PLATAFORMA_API_OTRO_HOST {
+        es: "aviso: no se consultaron los PR: la API de la clave plataforma no esta en el host de origin y los tokens irian a otro servidor; si es tuyo, declara su host en esta maquina con TC2_API_HOSTS",
+        en: "warning: pull requests were not read: the API in the plataforma key is not on the origin host and tokens would go to another server; if it is yours, declare its host on this machine with TC2_API_HOSTS",
+    }
     AVISO_PLATAFORMA_SIN_CREDENCIALES {
         es: "aviso: no se consultaron los PR: falta un token que valga (TC2_TOKEN_AGENTE, o TC2_TOKEN_PERSONA en un terminal)",
         en: "warning: pull requests were not read: no valid token (TC2_TOKEN_AGENTE, or TC2_TOKEN_PERSONA in a terminal)",
diff --git a/crates/tc2/src/identidad.rs b/crates/tc2/src/identidad.rs
index de2803fe..ad74ba57 100644
--- a/crates/tc2/src/identidad.rs
+++ b/crates/tc2/src/identidad.rs
@@ -488,6 +488,9 @@ pub enum Consulta {
     NoConsultada,
     /// Sin `origin` o con una plataforma que no se reconoce.
     NoConfigurada,
+    /// La API de la configuracion no esta en el host de `origin` ni en la
+    /// lista local `TC2_API_HOSTS` (TASK-191, N2).
+    ApiOtroHost,
     /// Sin token del rol, o con uno que la plataforma no acepta.
     SinCredenciales,
     /// No se pudo hablar con la plataforma.
@@ -505,6 +508,7 @@ impl Consulta {
         match self {
             Self::NoConsultada => "no-consultada",
             Self::NoConfigurada => "no-configurada",
+            Self::ApiOtroHost => "api-otro-host",
             Self::SinCredenciales => "sin-credenciales",
             Self::SinRed => "sin-red",
             Self::Error => "error",
@@ -551,7 +555,7 @@ pub fn conectar_produccion<'a>(
         // identidad aunque su token se acune despues (F6-1).
         let credenciales = de_entorno();
         let destino =
-            destino_de(g, dir, &credenciales.hosts_api()).map_err(|_| Consulta::NoConfigurada)?;
+            destino_de(g, dir, &credenciales.hosts_api()).map_err(|i| consulta_de_deteccion(&i))?;
         let rol = if credenciales.tiene(Rol::Persona) {
             Rol::Persona
         } else if credenciales.tiene(Rol::Agente) {
@@ -565,6 +569,21 @@ pub fn conectar_produccion<'a>(
     }
 }
 
+/// [`Consulta`] de un rechazo de [`detectar`]: la API en otro host (N2) se
+/// distingue para que el aviso diga que declarar en `TC2_API_HOSTS`, no que
+/// configurar la clave `plataforma`, que ya esta.
+fn consulta_de_deteccion(i: &Informe) -> Consulta {
+    let otro_host = i
+        .diagnostico
+        .as_ref()
+        .is_some_and(|m| m.clave().ends_with("API_OTRO_HOST"));
+    if otro_host {
+        Consulta::ApiOtroHost
+    } else {
+        Consulta::NoConfigurada
+    }
+}
+
 /// Quien ejecuta en el repo de `e` (D6 de TASK-033): la plataforma de
 /// `origin`, la lista de personas de la base y [`quien_ejecuta`] con el
 /// terminal de `e`. Con terminal trae antes la rama base (hace falta red
diff --git a/crates/tc2/src/tablero.rs b/crates/tc2/src/tablero.rs
index 02ffe916..8108b8e0 100644
--- a/crates/tc2/src/tablero.rs
+++ b/crates/tc2/src/tablero.rs
@@ -847,6 +847,7 @@ fn texto_de_avisos(i: &Informe, idioma: Idioma) -> String {
     };
     let plataforma = match i.valor("plataforma") {
         Some("no-configurada") => Some(&txt::AVISO_PLATAFORMA_NO_CONFIGURADA),
+        Some("api-otro-host") => Some(&txt::AVISO_PLATAFORMA_API_OTRO_HOST),
         Some("sin-credenciales") => Some(&txt::AVISO_PLATAFORMA_SIN_CREDENCIALES),
         Some("sin-red") => Some(&txt::AVISO_PLATAFORMA_SIN_RED),
         Some("error") => Some(&txt::AVISO_PLATAFORMA_ERROR),
````

## Excluido del diff (7 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff d794be4415bcef3540e12a21dce220528b258058..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{02-en-curso => 03-en-revision}/TASK-191/planificacion/brainstorm/peticion-unificador-1.md |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-191/planificacion/plan-final.md                       |   0
 tareas/03-en-revision/TASK-191/revision/informe-revision-1-code-quality-reviewer.md               |  86 ++++++++++++++++++
 tareas/03-en-revision/TASK-191/revision/informe-revision-1-rust-wasm-reviewer.md                  |  79 ++++++++++++++++
 tareas/03-en-revision/TASK-191/revision/peticion-revision-1-code-quality-reviewer.md              | 132 +++++++++++++++++++++++++++
 tareas/03-en-revision/TASK-191/revision/peticion-revision-1-rust-wasm-reviewer.md                 | 462 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/{02-en-curso => 03-en-revision}/TASK-191/tarea.md                                          |  19 +++-
 7 files changed, 775 insertions(+), 3 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff d794be4415bcef3540e12a21dce220528b258058..HEAD -- ":(literal)crates/tc2/tests/tablero.rs"
````

````
crates/tc2/tests/tablero.rs | 9 ++++++---
 1 file changed, 6 insertions(+), 3 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

