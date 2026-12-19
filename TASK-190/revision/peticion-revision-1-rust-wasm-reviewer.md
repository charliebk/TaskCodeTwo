# Peticion de revision — TASK-190 (ronda 1)

- Tarea: TASK-190 — Confianza de verificar con cierre vacio: fallar cerrado (F9-6 N1)
- Rama revisada: fix/task-190-confianza-de-verificar-con-cierre-vacio
- Rama base: develop
- Commit revisado (HEAD): 3d8bdd748fa219587c7a5e5ee8795f17e967b19d
- Fecha: 2026-12-13
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-190 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-190/tarea.md
- tareas/03-en-revision/TASK-190/planificacion/
- crates/tc2/src/confianza/cierre.rs
- crates/tc2/src/confianza/mod.rs
- crates/tc2/src/i18n/catalogo/verificacion.rs
- crates/tc2/tests/seguridad.rs
- crates/tc2/tests/verificar.rs

## Commits a revisar (git log develop..HEAD)

````
3d8bdd74 chore(TASK-190): autorrevision
7141d9d9 fix(TASK-190): la confianza de verificar falla cerrada con el cierre vacio (N1)
3f13986b chore(TASK-190): tarea en curso
````

## Diff de tu dominio (5 fichero(s) de 6; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/confianza/cierre.rs b/crates/tc2/src/confianza/cierre.rs
index da90478e..109f1523 100644
--- a/crates/tc2/src/confianza/cierre.rs
+++ b/crates/tc2/src/confianza/cierre.rs
@@ -5,7 +5,9 @@
 //! Solo se siguen tokens con forma de ruta (llevan `.` o `/`), como el
 //! prototipo de la PoC A1 de F1-8 (`tareas/04-terminadas/TASK-009/poc/
 //! poc-f1-8.sh`): lo que se carga por nombre de modulo no entra, y se declara
-//! en `confianza_incluye`.
+//! en `confianza_incluye`. De la orden entra todo fichero versionado que
+//! nombre, sea cual sea su extension; de los scripts, solo otros scripts
+//! (TASK-190). Un cierre vacio no se confia (ver `super::confiar`).
 //!
 //! La cache de D2a: un fichero cuyo `(tamano, mtime)` coincide con el de la
 //! entrada confiada no se vuelve a leer; se reutilizan su `sha` y sus
@@ -110,8 +112,16 @@ impl Indice {
 
     /// La ruta versionada que es `candidato`, si se ejecuta como script.
     fn script(&self, candidato: &str) -> Option<&str> {
-        let real = self.rutas.get(&clave_busqueda(candidato))?;
-        es_script(real).then_some(real.as_str())
+        self.versionado(candidato).filter(|r| es_script(r))
+    }
+
+    /// La ruta versionada que es `candidato`, sea cual sea su extension
+    /// (TASK-190, N1 de la auditoria externa: un `.exe` versionado que nombra
+    /// la orden tambien se ejecuta).
+    fn versionado(&self, candidato: &str) -> Option<&str> {
+        self.rutas
+            .get(&clave_busqueda(candidato))
+            .map(String::as_str)
     }
 }
 
@@ -268,9 +278,12 @@ pub fn calcular(
         .iter()
         .map(|f| (f.ruta.as_str(), f))
         .collect();
+    // La orden nombra lo que ejecuta: entra todo fichero versionado que
+    // nombre, no solo los scripts (TASK-190). Lo que nombran los scripts por
+    // dentro sigue limitado a scripts.
     let mut pendientes: Vec<String> = candidatos(orden, "")
         .iter()
-        .filter_map(|c| indice.script(c).map(str::to_owned))
+        .filter_map(|c| indice.versionado(c).map(str::to_owned))
         .collect();
     pendientes.extend(indice.por_nombre(orden));
     let mut globs_vacios = Vec::new();
diff --git a/crates/tc2/src/confianza/mod.rs b/crates/tc2/src/confianza/mod.rs
index 1c321c8b..6c226f5d 100644
--- a/crates/tc2/src/confianza/mod.rs
+++ b/crates/tc2/src/confianza/mod.rs
@@ -198,6 +198,9 @@ pub fn estado(
     let mut c = Calculo::nuevo(repo, almacen, clave, orden, incluye, op, true)?;
     let estado = match &c.anterior {
         None => Estado::Nunca,
+        // Un cierre vacio no protege nada (TASK-190, N1): una entrada que
+        // guardo una version anterior asi ya no vale aunque la huella case.
+        Some(_) if c.cierre.ficheros.is_empty() => Estado::Cambiado,
         Some(e) if e.huella == c.huella => Estado::Confiado,
         Some(_) => Estado::Cambiado,
     };
@@ -220,6 +223,20 @@ pub fn confiar(
     op: &str,
 ) -> Result<Evaluacion, Informe> {
     let mut c = Calculo::nuevo(repo, almacen, clave, orden, incluye, op, false)?;
+    // Falla cerrado (TASK-190, N1 de la auditoria externa): sin ningun
+    // fichero en el cierre, la huella solo cubre el texto de la orden y un
+    // cambio del codigo que ejecuta (`python -m x`, `cargo xtask`, `npm
+    // test`) seguiria confiado. No se guarda nada.
+    if c.cierre.ficheros.is_empty() {
+        return Err(Informe::nuevo(op, Resultado::Rechazada)
+            .con("motivo", "cierre-vacio")
+            .con("clave", clave)
+            .diagnostico(
+                Mensaje::nuevo(&t::CIERRE_VACIO)
+                    .con("clave", clave)
+                    .con("ruta", crate::config::RUTA),
+            ));
+    }
     c.guardar(clave, op)?;
     Ok(c.evaluacion(Estado::Confiado))
 }
diff --git a/crates/tc2/src/i18n/catalogo/verificacion.rs b/crates/tc2/src/i18n/catalogo/verificacion.rs
index 5010b6b0..4f79c3d0 100644
--- a/crates/tc2/src/i18n/catalogo/verificacion.rs
+++ b/crates/tc2/src/i18n/catalogo/verificacion.rs
@@ -34,6 +34,10 @@ crate::i18n::textos! {
         es: "no se pudo leer un fichero de lo que ejecuta la orden: {error}",
         en: "could not read a file of what the command runs: {error}",
     }
+    CIERRE_VACIO {
+        es: "la orden de {clave} no nombra ningun fichero versionado que se pueda hashear (p. ej. cargo xtask, python -m x, npm test) y confiar solo en su texto dejaria ejecutar codigo cambiado: declara en confianza_incluye de {ruta} los ficheros que ejecuta (p. ej. «xtask/**» y «Cargo.lock») y vuelve a confiar",
+        en: "the {clave} command names no tracked file that can be hashed (e.g. cargo xtask, python -m x, npm test) and trusting only its text would let changed code run: list in confianza_incluye of {ruta} the files it runs (e.g. «xtask/**» and «Cargo.lock») and trust it again",
+    }
     GLOB_INVALIDO {
         es: "el glob «{glob}» de confianza_incluye no es valido ({error}) y no se confia ni se ejecuta nada: corrigelo en {ruta}",
         en: "the glob «{glob}» in confianza_incluye is not valid ({error}) and nothing is trusted or run: fix it in {ruta}",
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-190/planificacion/brainstorm/peticion-unificador-1.md | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-190/planificacion/plan-final.md                       | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-190/tarea.md                                          | 8 +++++++-
 3 files changed, 7 insertions(+), 1 deletion(-)
````

## Tests del diff (2 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/seguridad.rs" ":(literal)crates/tc2/tests/verificar.rs"
````

````
crates/tc2/tests/seguridad.rs |  60 +++++++++++++++++++++++++++++++++++++++++++++++++-
 crates/tc2/tests/verificar.rs | 196 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 2 files changed, 255 insertions(+), 1 deletion(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

