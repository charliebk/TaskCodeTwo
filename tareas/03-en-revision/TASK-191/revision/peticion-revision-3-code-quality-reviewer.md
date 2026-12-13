# Peticion de revision — TASK-191 (ronda 3)

- Tarea: TASK-191 — plataforma.api solo hacia el host de origin o una lista local (F9-6 N2)
- Rama revisada: fix/task-191-plataforma-api-solo-hacia-el-host-de-ori
- Rama base: develop
- Commit revisado (HEAD): 040ed26a039cd7a88bf8b4b4aba4e6b005b64ebb
- Fecha: 2026-12-13
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-191 (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde ee77ebc5776563e452bd4d48d819e88f5c3226cc (el commit revisado en la ronda anterior)
- Alcance: verificacion acotada al diff de las correcciones (motivo: la ronda anterior pidio cambios (6 hallazgo(s)))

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
informe de esta ronda (informe-revision-3-code-quality-reviewer.md), sin borrar la peticion.

## Contexto permitido

Lee solo esto: el enunciado y el plan de la tarea, y los ficheros de tu parte del diff.
Si necesitas algo mas, leelo y anotalo con su motivo en `## Lecturas fuera del
contexto permitido` de tu informe.

- tareas/03-en-revision/TASK-191/tarea.md
- tareas/03-en-revision/TASK-191/planificacion/
- crates/tc2/src/doctor/mod.rs
- crates/tc2/src/espejo.rs
- crates/tc2/src/i18n/catalogo/tablero.rs
- crates/tc2/src/identidad.rs
- crates/tc2/tests/tablero.rs

## Hallazgos de la ronda 2 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | abierto (board corregido; espejo no) | crates/tc2/src/espejo.rs:83-86 (texto en crates/tc2/src/i18n/catalogo/tablero.rs:33) | informe-revision-2-code-quality-reviewer.md |

## Commits a revisar (git log ee77ebc5776563e452bd4d48d819e88f5c3226cc..HEAD)

````
040ed26a chore(TASK-191): veredictos de la ronda 2 y ronda extra
71279744 fix(TASK-191): ronda 2, espejo nombra TC2_API_HOSTS y la clave se compara exacta
d3a46b16 chore(TASK-191): peticion de revision ronda 2
````

## Diff desde la ronda anterior (git diff ee77ebc5776563e452bd4d48d819e88f5c3226cc..HEAD)

````diff
diff --git a/crates/tc2/src/doctor/mod.rs b/crates/tc2/src/doctor/mod.rs
index cbdcaa9b..47bbaf65 100644
--- a/crates/tc2/src/doctor/mod.rs
+++ b/crates/tc2/src/doctor/mod.rs
@@ -157,8 +157,8 @@ impl Hallazgo {
 /// Lo que va en la primera linea ademas de las cuentas.
 #[derive(Debug, Clone, Default, PartialEq, Eq)]
 pub struct Resumen {
-    /// Valor de `plataforma=`: `ok`, `no-configurada`, `sin-credenciales`,
-    /// `sin-red` o `error`.
+    /// Valor de `plataforma=`: `ok`, `no-configurada`, `api-otro-host`
+    /// (TASK-191), `sin-credenciales`, `sin-red` o `error`.
     pub plataforma: String,
     /// Plan observado y cuentas de `capacidades` (F1-13 decision 3): `None`
     /// si no se llego a la plataforma.
diff --git a/crates/tc2/src/espejo.rs b/crates/tc2/src/espejo.rs
index 5db87cf6..c4606999 100644
--- a/crates/tc2/src/espejo.rs
+++ b/crates/tc2/src/espejo.rs
@@ -80,11 +80,14 @@ fn escribir(e: &Entorno<'_>, idioma: Idioma) -> Result<Informe, Fallo> {
         return Err(Fallo::SinFrescura(l.frescura.anotar(i), aviso));
     }
     let c = (e.conectar)(&l.personas).map_err(|c| match c {
-        Consulta::NoConfigurada | Consulta::ApiOtroHost => {
-            Informe::nuevo(NOMBRE, Resultado::Rechazada)
-                .con("motivo", "plataforma")
-                .diagnostico(&txt::ESPEJO_SIN_PLATAFORMA)
-        }
+        Consulta::NoConfigurada => Informe::nuevo(NOMBRE, Resultado::Rechazada)
+            .con("motivo", "plataforma")
+            .diagnostico(&txt::ESPEJO_SIN_PLATAFORMA),
+        // TASK-191: la clave esta; lo que falta es declarar el host.
+        Consulta::ApiOtroHost => Informe::nuevo(NOMBRE, Resultado::Rechazada)
+            .con("motivo", "plataforma")
+            .con("causa", "api-otro-host")
+            .diagnostico(&txt::ESPEJO_API_OTRO_HOST),
         _ => sin_persona(),
     })?;
     // Solo la persona: el agente no escribe en la plataforma en su nombre.
diff --git a/crates/tc2/src/i18n/catalogo/tablero.rs b/crates/tc2/src/i18n/catalogo/tablero.rs
index 85e25108..78d9ca99 100644
--- a/crates/tc2/src/i18n/catalogo/tablero.rs
+++ b/crates/tc2/src/i18n/catalogo/tablero.rs
@@ -33,6 +33,10 @@ crate::i18n::textos! {
         es: "espejo necesita la plataforma de origin: configura la clave plataforma",
         en: "espejo needs the platform of origin: set the plataforma key",
     }
+    ESPEJO_API_OTRO_HOST {
+        es: "espejo no habla con la plataforma: la API de la clave plataforma no esta en el host de origin y los tokens irian a otro servidor; si es tuyo, declara su host (o host:puerto) en esta maquina con TC2_API_HOSTS",
+        en: "espejo does not talk to the platform: the API in the plataforma key is not on the origin host and tokens would go to another server; if it is yours, declare its host (or host:port) on this machine with TC2_API_HOSTS",
+    }
     ESPEJO_SIN_FRESCURA {
         es: "espejo no escribe sin traer antes la rama de estado de origin (el aviso de arriba dice por que no se pudo): el issue podria quedar con un tablero mas viejo que el que ya tiene; reintentalo cuando se pueda traer",
         en: "espejo does not write without fetching the state branch from origin first (the warning above says why it could not): the issue could end up with an older board than the one it has; try again once it can be fetched",
@@ -50,8 +54,8 @@ crate::i18n::textos! {
         en: "warning: pull requests were not read: the platform of origin is not recognised; set the plataforma key or use --sin-plataforma",
     }
     AVISO_PLATAFORMA_API_OTRO_HOST {
-        es: "aviso: no se consultaron los PR: la API de la clave plataforma no esta en el host de origin y los tokens irian a otro servidor; si es tuyo, declara su host en esta maquina con TC2_API_HOSTS",
-        en: "warning: pull requests were not read: the API in the plataforma key is not on the origin host and tokens would go to another server; if it is yours, declare its host on this machine with TC2_API_HOSTS",
+        es: "aviso: no se consultaron los PR: la API de la clave plataforma no esta en el host de origin y los tokens irian a otro servidor; si es tuyo, declara su host (o host:puerto) en esta maquina con TC2_API_HOSTS",
+        en: "warning: pull requests were not read: the API in the plataforma key is not on the origin host and tokens would go to another server; if it is yours, declare its host (or host:port) on this machine with TC2_API_HOSTS",
     }
     AVISO_PLATAFORMA_SIN_CREDENCIALES {
         es: "aviso: no se consultaron los PR: falta un token que valga (TC2_TOKEN_AGENTE, o TC2_TOKEN_PERSONA en un terminal)",
diff --git a/crates/tc2/src/identidad.rs b/crates/tc2/src/identidad.rs
index ad74ba57..faa8d488 100644
--- a/crates/tc2/src/identidad.rs
+++ b/crates/tc2/src/identidad.rs
@@ -576,7 +576,7 @@ fn consulta_de_deteccion(i: &Informe) -> Consulta {
     let otro_host = i
         .diagnostico
         .as_ref()
-        .is_some_and(|m| m.clave().ends_with("API_OTRO_HOST"));
+        .is_some_and(|m| m.clave() == crate::i18n::catalogo::plataforma::API_OTRO_HOST.clave);
     if otro_host {
         Consulta::ApiOtroHost
     } else {
````

## Excluido del diff (5 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff ee77ebc5776563e452bd4d48d819e88f5c3226cc..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/03-en-revision/TASK-191/revision/informe-revision-2-code-quality-reviewer.md  |  69 ++++++++++++++++++++++++++++++++++
 tareas/03-en-revision/TASK-191/revision/informe-revision-2-rust-wasm-reviewer.md     |  99 ++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/03-en-revision/TASK-191/revision/peticion-revision-2-code-quality-reviewer.md | 221 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/03-en-revision/TASK-191/revision/peticion-revision-2-rust-wasm-reviewer.md    | 219 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/03-en-revision/TASK-191/tarea.md                                              |  46 +++++++++++++++++++++--
 5 files changed, 650 insertions(+), 4 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff ee77ebc5776563e452bd4d48d819e88f5c3226cc..HEAD -- ":(literal)crates/tc2/tests/tablero.rs"
````

````
crates/tc2/tests/tablero.rs | 25 +++++++++++++++++++++++++
 1 file changed, 25 insertions(+)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

