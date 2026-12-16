# Peticion de revision — TASK-199 (ronda 3)

- Tarea: TASK-199 — tc2 actualizar: push en verde y esperando motivo=pr (parte b de TASK-064c)
- Rama revisada: feature/task-199-tc2-actualizar-push-en-verde-y-esperando
- Rama base: develop
- Commit revisado (HEAD): 20e80627c0606956a689c362b5679dccd553b515
- Fecha: 2026-12-16
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-199 (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde ee3165109b076fb3182d0a8911658b236fd8f441 (el commit revisado en la ronda anterior)
- Alcance: verificacion acotada al diff de las correcciones (motivo: la ronda anterior pidio cambios (3 hallazgo(s)))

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
informe de esta ronda (informe-revision-3-rust-wasm-reviewer.md), sin borrar la peticion.

## Contexto permitido

Lee solo esto: el enunciado y el plan de la tarea, y los ficheros de tu parte del diff.
Si necesitas algo mas, leelo y anotalo con su motivo en `## Lecturas fuera del
contexto permitido` de tu informe.

- tareas/03-en-revision/TASK-199/tarea.md
- tareas/03-en-revision/TASK-199/planificacion/
- crates/tc2/src/git/remoto.rs
- crates/tc2/src/i18n/catalogo/actualizar.rs
- crates/tc2/src/migrar/aplicar.rs
- crates/tc2/tests/actualizar_proyecto.rs

## Hallazgos de la ronda 2 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/migrar/aplicar.rs | informe-revision-2-rust-wasm-reviewer.md |
| IMP-2 | IMPORTANTE | corregido | crates/tc2/src/migrar/aplicar.rs | informe-revision-2-rust-wasm-reviewer.md |

## Commits a revisar (git log ee3165109b076fb3182d0a8911658b236fd8f441..HEAD)

````
20e80627 chore(TASK-199): ronda extra decidida por Carlos
bd04d520 test(TASK-199): ref remota ocupada y divergencia de la rama de estado
0b5fad0c fix(TASK-199): contencion en el remoto sale motivo=ref-ocupada
a7fd6de3 chore(TASK-199): peticion de revision ronda 2
````

## Diff desde la ronda anterior (git diff ee3165109b076fb3182d0a8911658b236fd8f441..HEAD)

````diff
diff --git a/crates/tc2/src/git/remoto.rs b/crates/tc2/src/git/remoto.rs
index 7de1ec9e..f8d32e65 100644
--- a/crates/tc2/src/git/remoto.rs
+++ b/crates/tc2/src/git/remoto.rs
@@ -256,7 +256,11 @@ pub(crate) const MOTIVO_HOOK_LOCAL: &str = "hook-local";
 enum Intento {
     Publicado,
     AlDia,
-    NoFastForward,
+    /// La ref remota no admite el push sin force; `contencion` si fue un
+    /// `[remote rejected]` por [`es_contencion`] (otro push tenia la ref).
+    NoFastForward {
+        contencion: bool,
+    },
     /// Fallo con su resumen y, si el remoto respondio denegandolo
     /// (`[remote rejected]` por un hook o una regla, credenciales, remoto
     /// inexistente), el motivo: eso no se arregla reintentando.
@@ -287,9 +291,11 @@ fn intento_push(git: &Git, dir: &Path, op: &str, refspec: &str) -> Paso<Intento>
         // reintenta (correria el hook otra vez). Un push que salio bien
         // manda sobre la traza (arriba).
         _ if hook.is_some() => Intento::Fallo(s.primera_linea_error(), Some(MOTIVO_HOOK_LOCAL)),
-        Some('!') if resumen.starts_with("[rejected]") => Intento::NoFastForward,
+        Some('!') if resumen.starts_with("[rejected]") => {
+            Intento::NoFastForward { contencion: false }
+        }
         _ if resumen.starts_with("[remote rejected]") && es_contencion(resumen) => {
-            Intento::NoFastForward
+            Intento::NoFastForward { contencion: true }
         }
         _ if resumen.starts_with("[remote rejected]") => {
             Intento::Fallo(resumen.to_owned(), Some("remoto-rechaza"))
@@ -341,6 +347,10 @@ pub(crate) struct Publicacion {
     pub ultimo: String,
     /// Motivo de una `Denegada` o un `Error` local.
     pub motivo: &'static str,
+    /// Una `Rechazada` por contencion en el remoto ([`es_contencion`]: otro
+    /// push tenia la ref), no por divergencia: repetir la arregla. Solo lo
+    /// mira quien necesita distinguirlas (`actualizar`, TASK-199).
+    pub contencion: bool,
 }
 
 /// Publica `refspec` con reintentos ante fallos transitorios (sin red). Un
@@ -359,14 +369,18 @@ pub(crate) fn publicar(
         intentos,
         ultimo,
         motivo,
+        contencion: false,
     };
     let mut ultimo = String::new();
     for intento in 0..=esperas.len() {
         match intento_push(git, dir, op, refspec)? {
             Intento::AlDia => return Ok(fin(Resultado::SinCambios, intento + 1, ultimo, "")),
             Intento::Publicado => return Ok(fin(Resultado::Ok, intento + 1, ultimo, "")),
-            Intento::NoFastForward => {
-                return Ok(fin(Resultado::Rechazada, intento + 1, ultimo, ""));
+            Intento::NoFastForward { contencion } => {
+                return Ok(Publicacion {
+                    contencion,
+                    ..fin(Resultado::Rechazada, intento + 1, ultimo, "")
+                });
             }
             Intento::Fallo(m, Some(motivo)) => {
                 return Ok(fin(Resultado::Denegada, intento + 1, m, motivo));
diff --git a/crates/tc2/src/i18n/catalogo/actualizar.rs b/crates/tc2/src/i18n/catalogo/actualizar.rs
index 34d28325..eb19d944 100644
--- a/crates/tc2/src/i18n/catalogo/actualizar.rs
+++ b/crates/tc2/src/i18n/catalogo/actualizar.rs
@@ -138,6 +138,10 @@ crate::i18n::textos! {
         es: "origin/{rama} ya apunta a otro commit, no a {sha}, el de la migracion (otro clon o una migracion anterior la publico): no se fuerza y repetir --plan no lo arregla. Compara origin/{rama} con {sha} (git fetch origin y git log origin/{rama}); si lo de origin sobra, borra esa rama remota a mano y repite --plan; si no, resuelvelo con quien la publico",
         en: "origin/{rama} already points to another commit, not to {sha}, the migration's one (another clone or an earlier migration published it): it is not forced and running --plan again does not fix it. Compare origin/{rama} with {sha} (git fetch origin and git log origin/{rama}); if what is on origin is not needed, delete that remote branch by hand and run --plan again; if not, sort it out with whoever published it",
     }
+    REF_OCUPADA {
+        es: "el remoto tenia origin/{rama} bloqueada por otro push en curso y no la actualizo; no es una divergencia. La migracion queda puesta (el marcador dice completa): repite --plan para reintentar el push",
+        en: "the remote had origin/{rama} locked by another push in progress and did not update it; it is not a divergence. The migration stays in place (the marker says complete): run --plan again to retry the push",
+    }
     SIN_REMOTO {
         es: "el repo no tiene remoto origin: la migracion publica sus ramas para abrir el PR; anade origin y repite --plan (no se ha cambiado nada)",
         en: "the repo has no origin remote: the migration publishes its branches to open the PR; add origin and run --plan again (nothing was changed)",
diff --git a/crates/tc2/src/migrar/aplicar.rs b/crates/tc2/src/migrar/aplicar.rs
index fe000b2f..74416706 100644
--- a/crates/tc2/src/migrar/aplicar.rs
+++ b/crates/tc2/src/migrar/aplicar.rs
@@ -275,8 +275,9 @@ fn publicar_marcador(
 /// `<sha>:refs/heads/<rama>` (el SHA, no la punta local: se publica lo que
 /// evaluo el criterio), sin force y con [`ESPERAS_PUSH`]; para en la
 /// primera que no sale: un non-fast-forward es `rechazada
-/// motivo=no-fast-forward` (la rama remota diverge, no se reintenta); el
-/// resto, con [`informe_publicacion`]. `true` si alguna se
+/// motivo=no-fast-forward` (la rama remota diverge, no se reintenta), salvo
+/// que fuera contencion en el remoto (`rechazada motivo=ref-ocupada`:
+/// repetir `--plan` lo arregla); el resto, con [`informe_publicacion`]. `true` si alguna se
 /// publico (`false`: todas estaban ya al dia).
 pub(super) fn publicar_ramas(
     g: &Git,
@@ -290,6 +291,13 @@ pub(super) fn publicar_ramas(
         match p.resultado {
             Resultado::Ok => nuevo = true,
             Resultado::SinCambios => {}
+            // Otro push tenia la ref del remoto: repetir lo arregla.
+            Resultado::Rechazada if p.contencion => {
+                return Err(Informe::nuevo(NOMBRE, Resultado::Rechazada)
+                    .con("motivo", "ref-ocupada")
+                    .con("rama", *rama)
+                    .diagnostico(Mensaje::nuevo(&txt::REF_OCUPADA).con("rama", *rama)));
+            }
             // La rama remota ya apunta a otro commit (otro clon, una
             // migracion anterior): reintentar no lo arregla.
             Resultado::Rechazada => {
````

## Excluido del diff (7 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff ee3165109b076fb3182d0a8911658b236fd8f441..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/03-en-revision/TASK-199/revision/informe-revision-1-code-quality-reviewer.md  |  34 +++++++++++++---------
 tareas/03-en-revision/TASK-199/revision/informe-revision-1-rust-wasm-reviewer.md     |  28 +++++++++---------
 tareas/03-en-revision/TASK-199/revision/informe-revision-2-code-quality-reviewer.md  |  29 ++++++++++++++++++
 tareas/03-en-revision/TASK-199/revision/informe-revision-2-rust-wasm-reviewer.md     |  31 ++++++++++++++++++++
 tareas/03-en-revision/TASK-199/revision/peticion-revision-2-code-quality-reviewer.md | 171 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/03-en-revision/TASK-199/revision/peticion-revision-2-rust-wasm-reviewer.md    | 169 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/03-en-revision/TASK-199/tarea.md                                              |  27 ++++++++++++++++-
 7 files changed, 462 insertions(+), 27 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff ee3165109b076fb3182d0a8911658b236fd8f441..HEAD -- ":(literal)crates/tc2/tests/actualizar_proyecto.rs"
````

````
crates/tc2/tests/actualizar_proyecto.rs | 155 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++------------------------------------------------------
 1 file changed, 100 insertions(+), 55 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

