# Peticion de revision — TASK-200b (ronda 3)

- Tarea: TASK-200b — revert, congelacion y publicacion (parte b de TASK-200)
- Rama revisada: feature/task-200-tc2-actualizar-deshacer-revert-por-pr-y
- Rama base: develop
- Commit revisado (HEAD): f1dff3497dade23c658e1155f37a75bfde8f8dc2
- Fecha: 2026-12-16
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-200b (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde 4181107af720c77424a5b63ed63b0d32e93c3b85 (el commit revisado en la ronda anterior)
- Alcance: verificacion acotada al diff de las correcciones (motivo: la ronda anterior pidio cambios (7 hallazgo(s)))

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

- tareas/03-en-revision/TASK-200b/tarea.md
- tareas/03-en-revision/TASK-200b/planificacion/
- crates/tc2/src/i18n/catalogo/actualizar.rs
- crates/tc2/src/migrar/aplicar.rs
- crates/tc2/src/migrar/deshacer.rs
- crates/tc2/tests/actualizar_proyecto.rs

## Hallazgos de la ronda 2 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

Tus 2 hallazgo(s) MENOR de la ronda 2 no estan en la tabla: los comprueba quien coordina. No los revises de nuevo, ni el resto de la rama.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/migrar/deshacer.rs | informe-revision-2-code-quality-reviewer.md |
| IMP-2 | IMPORTANTE | corregido | crates/tc2/src/migrar/aplicar.rs | informe-revision-2-code-quality-reviewer.md |
| IMP-4 | IMPORTANTE | corregido | crates/tc2/src/i18n/catalogo/actualizar.rs | informe-revision-2-code-quality-reviewer.md |

## Commits a revisar (git log 4181107af720c77424a5b63ed63b0d32e93c3b85..HEAD)

````
f1dff349 chore(TASK-200b): ronda extra decidida por Carlos
3138c309 test(TASK-200b): estado reescrito sin fetch, texto de --plan y asertos sin borrar
c5dc5a71 fix(TASK-200b): al dia por la punta real de origin y texto propio en --plan
839bc861 chore(TASK-200b): peticion de revision ronda 2
````

## Diff desde la ronda anterior (git diff 4181107af720c77424a5b63ed63b0d32e93c3b85..HEAD)

````diff
diff --git a/crates/tc2/src/i18n/catalogo/actualizar.rs b/crates/tc2/src/i18n/catalogo/actualizar.rs
index ec9ccf3e..f1788f3c 100644
--- a/crates/tc2/src/i18n/catalogo/actualizar.rs
+++ b/crates/tc2/src/i18n/catalogo/actualizar.rs
@@ -180,6 +180,10 @@ crate::i18n::textos! {
         es: "origin/{rama} ya apunta a otro commit que no contiene {sha}, el que se publica (otro clon publico estado entre medias): no se fuerza y la rama de estado nunca se borra. Haz git fetch origin; integra origin/{rama} en la local (o hablalo con quien la publico) y repite {orden}",
         en: "origin/{rama} already points to another commit that does not contain {sha}, the one being published (another clone published state in the meantime): it is not forced and the state branch is never deleted. Run git fetch origin; integrate origin/{rama} into the local one (or talk it over with whoever published it) and run {orden} again",
     }
+    ESTADO_PUBLICADO_DISTINTO {
+        es: "origin/{rama} ya apunta a otro commit que no contiene {sha}, la rama de estado de esta migracion (otra migracion u otro clon publico una rama de estado distinta): no se fuerza ni se borra, y tc2 no puede resolverlo solo; repetir --plan no lo arregla. Compara origin/{rama} con {sha} (git fetch origin y git log origin/{rama}) y decidelo con quien la publico",
+        en: "origin/{rama} already points to another commit that does not contain {sha}, the state branch of this migration (another migration or another clone published a different state branch): it is neither forced nor deleted, and tc2 cannot sort it out on its own; running --plan again does not fix it. Compare origin/{rama} with {sha} (git fetch origin and git log origin/{rama}) and decide it with whoever published it",
+    }
     DESHACER_EXISTENTE {
         es: "ya hay una rama {rama} que no es el revert del merge {merge} (no lleva la linea Deshace: {merge}): no se ha tocado nada. Mirala; si sobra, borrala a mano y repite --deshacer",
         en: "there is already a branch {rama} that is not the revert of the merge {merge} (it lacks the line Deshace: {merge}): nothing was touched. Look at it; if it is not needed, delete it by hand and run --deshacer again",
diff --git a/crates/tc2/src/migrar/aplicar.rs b/crates/tc2/src/migrar/aplicar.rs
index d42ccd90..a7dd1ffd 100644
--- a/crates/tc2/src/migrar/aplicar.rs
+++ b/crates/tc2/src/migrar/aplicar.rs
@@ -17,7 +17,7 @@ use super::marcador::{self, Marcador};
 use super::{Accion, NOMBRE, Plan};
 use crate::contrato::{Informe, Resultado};
 use crate::estado::Cerrojo;
-use crate::git::remoto::{informe_publicacion, publicar};
+use crate::git::remoto::{consultar_remoto, informe_publicacion, publicar};
 use crate::git::{self, ESPERAS_PUSH, Git, RamaPropia, Subcomando};
 use crate::i18n::catalogo::actualizar as txt;
 use crate::i18n::{Mensaje, Texto};
@@ -267,7 +267,7 @@ fn publicar_marcador(
     let Some(ramas) = ramas_de(m) else {
         return Ok(false);
     };
-    publicar_ramas(g, principal, &ramas, "--plan")
+    publicar_ramas(g, principal, &ramas, Repetir::Plan)
         .map_err(|i| i.con("marcador", marcador::ruta(comun).display().to_string()))
 }
 
@@ -278,16 +278,17 @@ fn publicar_marcador(
 /// motivo=no-fast-forward` (la rama remota diverge, no se reintenta), salvo
 /// que fuera contencion en el remoto (`rechazada motivo=ref-ocupada`:
 /// repetir lo arregla); el resto, con [`informe_publicacion`]. Los
-/// diagnosticos nombran `orden`, la que hay que repetir (`--plan` o
-/// `--deshacer`, TASK-200). Un `sha` rechazado que `origin/<rama>` ya
-/// contiene cuenta como al dia. `true` si alguna se publico (`false`: todas
-/// estaban ya al dia).
+/// diagnosticos nombran la orden que hay que repetir (`repetir`, TASK-200).
+/// Un `sha` rechazado que la punta real de `origin/<rama>` ya contiene
+/// cuenta como al dia ([`contenido_en_origin`]). `true` si alguna se
+/// publico (`false`: todas estaban ya al dia).
 pub(super) fn publicar_ramas(
     g: &Git,
     principal: &Path,
     ramas: &[(&str, &str)],
-    orden: &str,
+    repetir: Repetir,
 ) -> Result<bool, Informe> {
+    let orden = repetir.orden();
     let mut nuevo = false;
     for (rama, sha) in ramas {
         let refspec = format!("{sha}:refs/heads/{rama}");
@@ -295,18 +296,6 @@ pub(super) fn publicar_ramas(
         match p.resultado {
             Resultado::Ok => nuevo = true,
             Resultado::SinCambios => {}
-            // `origin/<rama>` ya contiene `sha` (p. ej. la rama de estado
-            // congelada por `--deshacer` sobre la punta del marcador): no
-            // hay nada que publicar (IMP-2 de la revision de TASK-200b).
-            Resultado::Rechazada
-                if !p.contencion
-                    && git::contiene(
-                        g,
-                        principal,
-                        NOMBRE,
-                        sha,
-                        &format!("refs/remotes/origin/{rama}"),
-                    )? => {}
             // Otro push tenia la ref del remoto: repetir lo arregla.
             Resultado::Rechazada if p.contencion => {
                 return Err(Informe::nuevo(NOMBRE, Resultado::Rechazada)
@@ -318,14 +307,20 @@ pub(super) fn publicar_ramas(
                             .con("orden", orden),
                     ));
             }
+            // `origin/<rama>` ya contiene `sha` (p. ej. la rama de estado
+            // congelada por `--deshacer` sobre la punta del marcador): no
+            // hay nada que publicar (IMP-2 de la revision de TASK-200b).
+            Resultado::Rechazada if contenido_en_origin(g, principal, rama, sha)? => {}
             // La rama remota ya apunta a otro commit (otro clon, una
             // migracion anterior): reintentar no lo arregla. La rama de
-            // estado nunca se borra: su texto no lo propone.
+            // estado nunca se borra: su texto no lo propone; en `--deshacer`
+            // integrarla y repetir converge (congela sobre ella), en
+            // `--plan` no (publica el SHA del marcador, IMP-4).
             Resultado::Rechazada => {
-                let texto = if *rama == RamaPropia::Estado.nombre() {
-                    &txt::ESTADO_REMOTO_DIVERGE
-                } else {
-                    &txt::RAMA_REMOTA_DIVERGE
+                let texto = match (*rama == RamaPropia::Estado.nombre(), repetir) {
+                    (true, Repetir::Deshacer) => &txt::ESTADO_REMOTO_DIVERGE,
+                    (true, Repetir::Plan) => &txt::ESTADO_PUBLICADO_DISTINTO,
+                    (false, _) => &txt::RAMA_REMOTA_DIVERGE,
                 };
                 return Err(Informe::nuevo(NOMBRE, Resultado::Rechazada)
                     .con("motivo", "no-fast-forward")
@@ -348,6 +343,41 @@ pub(super) fn publicar_ramas(
     Ok(nuevo)
 }
 
+/// La orden que [`publicar_ramas`] pide repetir.
+#[derive(Debug, Clone, Copy, PartialEq, Eq)]
+pub(super) enum Repetir {
+    /// `--plan`: publica las ramas del marcador.
+    Plan,
+    /// `--deshacer`: publica el revert y la rama de estado congelada.
+    Deshacer,
+}
+
+impl Repetir {
+    fn orden(self) -> &'static str {
+        match self {
+            Self::Plan => "--plan",
+            Self::Deshacer => "--deshacer",
+        }
+    }
+}
+
+/// Si la punta real de `origin/<rama>` contiene `sha`: la de `ls-remote`,
+/// no la de `refs/remotes/origin/` (`tc2` no hace `fetch` y otro clon pudo
+/// reescribirla, IMP-3 de la revision de TASK-200b), y solo si ese commit
+/// ya esta en el clon. Sin la rama en el remoto, `false`.
+fn contenido_en_origin(g: &Git, principal: &Path, rama: &str, sha: &str) -> Result<bool, Informe> {
+    let salida = consultar_remoto(
+        g,
+        principal,
+        NOMBRE,
+        &["origin", &format!("refs/heads/{rama}")],
+    )?;
+    match salida.split_whitespace().next() {
+        Some(punta) => git::contiene(g, principal, NOMBRE, sha, punta),
+        None => Ok(false),
+    }
+}
+
 /// El PR de la migracion de `m`: [`pr_pendiente`] con el hash del plan,
 /// `actualizar/formato-2` y la rama previa del marcador como base.
 fn migracion_pr(m: &Marcador) -> Informe {
diff --git a/crates/tc2/src/migrar/deshacer.rs b/crates/tc2/src/migrar/deshacer.rs
index 79abde15..11983b48 100644
--- a/crates/tc2/src/migrar/deshacer.rs
+++ b/crates/tc2/src/migrar/deshacer.rs
@@ -73,7 +73,7 @@ fn ejecutar(g: &Git, dir: &Path) -> Result<Informe, Informe> {
         g,
         &principal,
         &[(RAMA_ESTADO, &congelada), (RAMA_DESHACER, &revert)],
-        "--deshacer",
+        aplicar::Repetir::Deshacer,
     )?;
     Ok(aplicar::pr_pendiente(
         None,
@@ -550,7 +550,9 @@ mod tests {
         let diag = i
             .diagnostico_en(crate::i18n::Idioma::Es)
             .unwrap_or_default();
-        assert!(!diag.contains("borra esa rama"), "{diag}");
+        let sin_negaciones = diag.replace("nunca se borra", "");
+        assert!(!sin_negaciones.contains("borra"), "{diag}");
+        assert!(diag.contains("integra origin/taskcodetwo/tareas"), "{diag}");
         assert!(diag.contains("repite --deshacer"), "{diag}");
         let vieja = sh(&d, &r, &["rev-parse", "refs/heads/taskcodetwo/tareas"]).unwrap();
         assert_eq!(
````

## Excluido del diff (7 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff 4181107af720c77424a5b63ed63b0d32e93c3b85..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/03-en-revision/TASK-200b/revision/informe-revision-1-code-quality-reviewer.md  |  38 ++++++----
 tareas/03-en-revision/TASK-200b/revision/informe-revision-1-rust-wasm-reviewer.md     |  32 ++++----
 tareas/03-en-revision/TASK-200b/revision/informe-revision-2-code-quality-reviewer.md  |  35 +++++++++
 tareas/03-en-revision/TASK-200b/revision/informe-revision-2-rust-wasm-reviewer.md     |  31 ++++++++
 tareas/03-en-revision/TASK-200b/revision/peticion-revision-2-code-quality-reviewer.md | 425 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/03-en-revision/TASK-200b/revision/peticion-revision-2-rust-wasm-reviewer.md    | 422 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/03-en-revision/TASK-200b/tarea.md                                              |  32 +++++++-
 7 files changed, 988 insertions(+), 27 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff 4181107af720c77424a5b63ed63b0d32e93c3b85..HEAD -- ":(literal)crates/tc2/tests/actualizar_proyecto.rs"
````

````
crates/tc2/tests/actualizar_proyecto.rs | 63 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++--
 1 file changed, 61 insertions(+), 2 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `orden` (crates/tc2/src/migrar/aplicar.rs:356) ~ `orden` (crates/tc2/src/actualizar_cli.rs:85), `orden` (crates/tc2/src/auto/mod.rs:73), `orden` (crates/tc2/src/confianza/mod.rs:338) y 27 mas

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `orden` (crates/tc2/src/migrar/aplicar.rs:356) ~ `texto` (crates/tc2/src/verificacion/informe.rs:30): 100 %
- `orden` (crates/tc2/src/migrar/aplicar.rs:356) ~ `nombre` (crates/tc2/tests/identidad.rs:40): 100 %
- `orden` (crates/tc2/src/migrar/aplicar.rs:356) ~ `origin` (crates/tc2/tests/identidad.rs:69): 100 %
- `orden` (crates/tc2/src/migrar/aplicar.rs:356) ~ `nombre` (xtask/src/main.rs:362): 100 %
- `orden` (crates/tc2/src/migrar/aplicar.rs:356) ~ `motivo` (crates/tc2/src/desinstalar/texto.rs:40): 96 %
- `orden` (crates/tc2/src/migrar/aplicar.rs:356) ~ `texto` (crates/tc2/src/hallazgos/mod.rs:1464): 96 %
- `orden` (crates/tc2/src/migrar/aplicar.rs:356) ~ `texto` (crates/tc2/src/inventario.rs:65): 96 %
- `orden` (crates/tc2/src/migrar/aplicar.rs:356) ~ `nombre` (crates/tc2/src/plan/operacion.rs:76): 96 %
- `orden` (crates/tc2/src/migrar/aplicar.rs:356) ~ `nombre` (crates/tc2/src/plataforma/mod.rs:60): 96 %
- `orden` (crates/tc2/src/migrar/aplicar.rs:356) ~ `titulo` (crates/tc2/src/plataforma/mod.rs:68): 96 %

