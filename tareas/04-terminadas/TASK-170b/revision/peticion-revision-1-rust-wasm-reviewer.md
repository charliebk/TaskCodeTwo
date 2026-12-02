# Peticion de revision — TASK-170b (ronda 1)

- Tarea: TASK-170b — autorrevision 4D exigida en review y Disfraz mas estricto (parte b de TASK-170)
- Rama revisada: feature/task-170-f7-5-regla-4d-preventiva-en-todo-el-cicl
- Rama base: develop
- Commit revisado (HEAD): f3cb0d2c15da377c95af335e1f74f7f14afacfc1
- Fecha: 2026-12-02
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-170b (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-170b/tarea.md
- tareas/03-en-revision/TASK-170b/planificacion/
- crates/distribucion/src/lib.rs
- crates/tc2/src/ciclo/mod.rs
- crates/tc2/src/git/mod.rs
- crates/tc2/src/hallazgos/mod.rs
- crates/tc2/src/i18n/catalogo/revision.rs
- crates/tc2/src/revision/mod.rs
- crates/tc2/src/revision/operacion.rs
- crates/tc2/src/tarea/cuerpo.rs
- crates/tc2/src/tarea/mod.rs

## Commits a revisar (git log develop..HEAD)

````
f3cb0d2c docs(TASK-170b): autorrevision 4D
5f2e4ad0 docs(TASK-170b): adenda a F1-9 con la autorrevision 4D exigida en review
5576942e feat(TASK-170b): Disfraz mas estricto y severidad minima de la regla 4D
b9daecf7 feat(TASK-170b): el sha de la autorrevision 4D es de la rama y no de la base
6e9f5b83 feat(TASK-170b): review exige la autorrevision 4D desde la 2.0.0
af28a6e0 feat(TASK-170b): lector de la linea 4D de la autorrevision
654d3f0a refactor(TASK-170b): sacar git::contiene de commit_disponible
b07f9803 chore(TASK-170b): tarea en curso
e48f9c42 merge(TASK-170b): develop en feature/task-170-f7-5-regla-4d-preventiva-en-todo-el-cicl para seguir con la parte
````

## Diff de tu dominio (9 fichero(s) de 12; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/distribucion/src/lib.rs b/crates/distribucion/src/lib.rs
index 5ab04bf7..59e88256 100644
--- a/crates/distribucion/src/lib.rs
+++ b/crates/distribucion/src/lib.rs
@@ -293,8 +293,9 @@ pub fn es_sha(t: &str) -> bool {
     matches!(t.len(), 40 | 64) && hex_minuscula(t)
 }
 
-/// Solo cifras hexadecimales en minusculas (MEN-1 de TASK-161).
-fn hex_minuscula(t: &str) -> bool {
+/// Solo cifras hexadecimales en minusculas (MEN-1 de TASK-161); tambien
+/// valida el sha corto de la linea 4D de `## Autorrevision` (TASK-170b).
+pub fn hex_minuscula(t: &str) -> bool {
     t.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
 }
 
diff --git a/crates/tc2/src/ciclo/mod.rs b/crates/tc2/src/ciclo/mod.rs
index 2846f46b..023ee46f 100644
--- a/crates/tc2/src/ciclo/mod.rs
+++ b/crates/tc2/src/ciclo/mod.rs
@@ -657,11 +657,7 @@ fn paso_reanudar(e: &Entorno<'_>, id: &str) -> Result<Informe, Informe> {
 /// `fetch`. Nada se escribe.
 fn commit_disponible(g: &Git, dir: &Path, rama: &str, sha: &str) -> Result<(), Informe> {
     let principal = git::localizar_principal(g, dir)?;
-    let contiene = |referencia: &str| -> Result<bool, Informe> {
-        Ok(git::commit_de(g, &principal, REANUDAR, sha)?.is_some()
-            && git::commit_de(g, &principal, REANUDAR, referencia)?.is_some()
-            && git::es_ancestro(g, &principal, REANUDAR, sha, referencia)?)
-    };
+    let contiene = |referencia: &str| git::contiene(g, &principal, REANUDAR, sha, referencia);
     let local = format!("refs/heads/{rama}");
     if contiene(&local)? {
         return Ok(());
diff --git a/crates/tc2/src/git/mod.rs b/crates/tc2/src/git/mod.rs
index 012e6fa8..5a929629 100644
--- a/crates/tc2/src/git/mod.rs
+++ b/crates/tc2/src/git/mod.rs
@@ -157,6 +157,15 @@ pub(crate) fn es_ancestro(git: &Git, dir: &Path, op: &str, a: &str, b: &str) ->
     }
 }
 
+/// Si el commit `sha`, que viene de texto, existe y esta contenido en
+/// `referencia` (que tambien tiene que existir). Unico sitio que combina
+/// [`commit_de`] con [`es_ancestro`] para validar un sha leido de una tarea.
+pub(crate) fn contiene(git: &Git, dir: &Path, op: &str, sha: &str, referencia: &str) -> Paso<bool> {
+    Ok(commit_de(git, dir, op, sha)?.is_some()
+        && commit_de(git, dir, op, referencia)?.is_some()
+        && es_ancestro(git, dir, op, sha, referencia)?)
+}
+
 /// Rama local en la que esta `dir`, o `None` si HEAD esta suelto.
 pub(crate) fn rama_actual(git: &Git, dir: &Path, op: &str) -> Paso<Option<String>> {
     let s = exigir(
diff --git a/crates/tc2/src/hallazgos/mod.rs b/crates/tc2/src/hallazgos/mod.rs
index d85b1475..2744a536 100644
--- a/crates/tc2/src/hallazgos/mod.rs
+++ b/crates/tc2/src/hallazgos/mod.rs
@@ -67,6 +67,8 @@ pub mod motivo {
     pub const HALLAZGO_INVALIDO: &str = "hallazgo-invalido";
     /// Otro hallazgo anterior usa el mismo id.
     pub const ID_REPETIDO: &str = "id-repetido";
+    /// La `regla_4d` pide una severidad mayor que la declarada (TASK-170b).
+    pub const SEVERIDAD_BAJO_MINIMO_4D: &str = "severidad-bajo-minimo-4d";
     /// Sin evidencia.
     pub const SIN_EVIDENCIA: &str = "sin-evidencia";
     /// La evidencia no tiene los campos de su tipo.
@@ -92,7 +94,7 @@ pub mod motivo {
 
 /// Los motivos de rechazo con su explicacion, en el orden en que se
 /// comprueban. Van tal cual al prompt ([`instrucciones`]) y al esquema.
-pub const MOTIVOS: [(&str, &str); 16] = [
+pub const MOTIVOS: [(&str, &str); 17] = [
     (
         motivo::SIN_BLOQUE,
         "la respuesta no trae ningun bloque json",
@@ -114,6 +116,10 @@ pub const MOTIVOS: [(&str, &str); 16] = [
         "no es un objeto, le falta una clave, trae una desconocida o un valor fuera de forma (id, severidad, linea, texto vacio)",
     ),
     (motivo::ID_REPETIDO, "un hallazgo anterior ya usa ese id"),
+    (
+        motivo::SEVERIDAD_BAJO_MINIMO_4D,
+        "trae regla_4d y su severidad es menor que la minima de esa D",
+    ),
     (motivo::SIN_EVIDENCIA, "no trae evidencia"),
     (
         motivo::EVIDENCIA_INCOMPLETA,
@@ -171,6 +177,16 @@ impl Severidad {
             Severidad::Menor => "MENOR",
         }
     }
+
+    /// Si es al menos tan grave como `minima` (TASK-170b).
+    fn al_menos(self, minima: Severidad) -> bool {
+        let peso = |s: Severidad| match s {
+            Severidad::Critico => 3,
+            Severidad::Importante => 2,
+            Severidad::Menor => 1,
+        };
+        peso(self) >= peso(minima)
+    }
 }
 
 /// Clase de un hallazgo: la lista cerrada de F1-15 (decision 12 y D7a), con
@@ -239,7 +255,8 @@ pub struct Ficha4d {
     pub nombre: &'static str,
     pub definicion: &'static str,
     pub ejemplo: &'static str,
-    /// Severidad que pide el prompt si la D es real (imponerla es TASK-170).
+    /// Severidad que pide el prompt si la D es real; por debajo, el
+    /// validador rechaza con `severidad-bajo-minimo-4d` (TASK-170b).
     pub severidad_minima: Severidad,
 }
 
@@ -285,7 +302,7 @@ impl Regla4d {
             ),
             Regla4d::Disfraz => (
                 "Disfraz",
-                "premisas de caso resuelto que no hacen nada o no se comprueban: tests que no prueban, stubs que aparentan",
+                "premisas de caso resuelto que no hacen nada o no se comprueban: tests que no comprueban lo que dicen (siguen en verde si se rompe lo que prueban), comentarios que prometen lo que el codigo no hace y stubs que aparentan",
                 "un test que llama a `validar` y solo hace `assert!(true)`, o un `verificar_firma` que siempre devuelve `Ok(())`",
                 Severidad::Importante,
             ),
@@ -850,6 +867,20 @@ fn validar_uno(
             ),
         ));
     }
+    if let Some(d) = c.regla_4d {
+        let minima = d.ficha().severidad_minima;
+        if !c.severidad.al_menos(minima) {
+            return Err(fallo(
+                motivo::SEVERIDAD_BAJO_MINIMO_4D,
+                format!(
+                    "un hallazgo de {} es como poco {}, no {}",
+                    d.texto(),
+                    minima.texto(),
+                    c.severidad.texto()
+                ),
+            ));
+        }
+    }
     let e: Evidencia = serde_json::from_value(evidencia.clone())
         .map_err(|x| fallo(motivo::EVIDENCIA_INCOMPLETA, x.to_string()))?;
     evidencia_completa(&e).map_err(|x| fallo(motivo::EVIDENCIA_INCOMPLETA, x))?;
@@ -2369,6 +2400,16 @@ mod tests {
             }
         }
         assert_eq!(importantes, [Regla4d::Duplicacion, Regla4d::Disfraz]);
+        // TASK-170b: Disfraz nombra los tests que no comprueban, los
+        // comentarios que prometen y los stubs.
+        let disfraz = Regla4d::Disfraz.ficha().definicion;
+        for x in [
+            "tests que no comprueban",
+            "comentarios que prometen",
+            "stubs",
+        ] {
+            assert!(disfraz.contains(x), "Disfraz sin {x}: {disfraz}");
+        }
         let p = prompt::componer(&prompt::Partes {
             revisora: "r",
             contexto: "c",
@@ -2401,8 +2442,34 @@ mod tests {
         let v = validar("r", &una(BORDE), &diff(), None);
         assert_eq!((v.aceptados.len(), v.rechazados.len()), (1, 0), "{v:?}");
         assert_eq!(v.aceptados[0].regla_4d, None);
-        let v = validar("r", &con("\"disfraz\""), &diff(), None);
-        assert_eq!(v.aceptados[0].regla_4d, Some(Regla4d::Disfraz), "{v:?}");
+        let v = validar("r", &con("\"desviacion\""), &diff(), None);
+        assert_eq!(v.aceptados[0].regla_4d, Some(Regla4d::Desviacion), "{v:?}");
+    }
+
+    /// TASK-170b (C3): con `regla_4d`, la severidad no baja de la minima de
+    /// su ficha: duplicacion MENOR, `severidad-bajo-minimo-4d`; duplicacion
+    /// IMPORTANTE, disfraz CRITICO y desviacion MENOR, aceptados.
+    #[test]
+    fn severidad_bajo_minimo_4d_se_rechaza() {
+        let con = |severidad: &str, d: &str| {
+            una(&BORDE
+                .replace("\"MENOR\"", &format!("\"{severidad}\""))
+                .replace("\"linea\":5", &format!("\"linea\":5,\"regla_4d\":\"{d}\"")))
+        };
+        let v = validar("r", &con("MENOR", "duplicacion"), &diff(), None);
+        assert_eq!(v.motivos(), ["B:severidad-bajo-minimo-4d"]);
+        for (s, d) in [
+            ("IMPORTANTE", "duplicacion"),
+            ("CRITICO", "disfraz"),
+            ("MENOR", "desviacion"),
+        ] {
+            let v = validar("r", &con(s, d), &diff(), None);
+            assert_eq!(
+                (v.aceptados.len(), v.rechazados.len()),
+                (1, 0),
+                "{s} {d}: {v:?}"
+            );
+        }
     }
 
     /// TASK-055b, criterio 3: la seccion `## Regla 4D` lista los abiertos de
diff --git a/crates/tc2/src/i18n/catalogo/revision.rs b/crates/tc2/src/i18n/catalogo/revision.rs
index 73a38bdf..f5d7da9a 100644
--- a/crates/tc2/src/i18n/catalogo/revision.rs
+++ b/crates/tc2/src/i18n/catalogo/revision.rs
@@ -21,6 +21,14 @@ crate::i18n::textos! {
         es: "la tarea {id} no tiene su worktree en {ruta} con la rama {rama}: lanza tc2 start {id} para recrearlo y repite",
         en: "task {id} has no worktree at {ruta} on branch {rama}: run tc2 start {id} to recreate it and try again",
     }
+    SIN_AUTORREVISION_4D {
+        es: "la tarea {id} no tiene en ## Autorrevision la linea `- 4D — <sha>: ... N tests mutados` (o `- 4D ronda K — ...`): anotala tras la autorrevision 4D y repite",
+        en: "task {id} has no `- 4D — <sha>: ... N tests mutados` line (or `- 4D ronda K — ...`) in ## Autorrevision: add it after the 4D self-review and try again",
+    }
+    AUTORREVISION_4D_FUERA_DE_RAMA {
+        es: "el commit {commit} de la linea 4D de la tarea {id} no esta en la rama {rama} o ya esta en {base}: cita un commit de la rama de la tarea",
+        en: "commit {commit} in the 4D line of task {id} is not on branch {rama} or is already on {base}: cite a commit of the task branch",
+    }
     SIN_ORIGIN {
         es: "el repo no tiene remoto origin: review empuja la rama y abre el PR en la plataforma de origin",
         en: "the repo has no origin remote: review pushes the branch and opens the PR on the origin platform",
diff --git a/crates/tc2/src/revision/mod.rs b/crates/tc2/src/revision/mod.rs
index 347e99e7..6d309260 100644
--- a/crates/tc2/src/revision/mod.rs
+++ b/crates/tc2/src/revision/mod.rs
@@ -225,6 +225,35 @@ pub(crate) fn rama_y_base(
     Ok((rama, base))
 }
 
+/// TASK-170b: el commit `sha` de la linea 4D de `## Autorrevision` tiene que
+/// estar en la rama local `rama` (ancestro: anotar la linea crea commits
+/// detras) y no en `origin/<base>` (ya traido). Si no, `rechazada
+/// motivo=autorrevision-4d-fuera-de-rama` con `commit=` y `rama=`.
+fn autorrevision_en_rama(
+    g: &Git,
+    principal: &Path,
+    id: &str,
+    (rama, base): (&str, &str),
+    sha: &str,
+) -> Result<(), Informe> {
+    let en_rama = git::contiene(g, principal, NOMBRE, sha, &format!("refs/heads/{rama}"))?;
+    let base_remota = format!("refs/remotes/{}", git::en_origin(base));
+    if en_rama && !git::contiene(g, principal, NOMBRE, sha, &base_remota)? {
+        return Ok(());
+    }
+    Err(Fallo::de_tarea(
+        "autorrevision-4d-fuera-de-rama",
+        Mensaje::nuevo(&txt::AUTORREVISION_4D_FUERA_DE_RAMA)
+            .con("commit", sha)
+            .con("rama", rama)
+            .con("base", base),
+        id,
+    )
+    .informe(NOMBRE)
+    .con("commit", sha)
+    .con("rama", rama))
+}
+
 fn paso(e: &Entorno<'_>, id: &str) -> Result<Informe, Informe> {
     let (g, dir, ahora) = (e.base.git, e.base.dir, e.base.ahora);
     // 1. Lo de ahora del remoto: el estado y la rama.
@@ -263,6 +292,13 @@ fn paso(e: &Entorno<'_>, id: &str) -> Result<Informe, Informe> {
             Fallo::rechazada("plataforma", Mensaje::nuevo(&txt::SIN_ORIGIN)).informe(NOMBRE),
         );
     };
+    // TASK-170b: el sha de la linea 4D (la puerta de `Revisar` ya exigio que
+    // se lea), de la rama y no de la base, antes de empujar.
+    if operacion::exige_autorrevision_4d(&cuerpo)
+        && let Ok(Some(a)) = cuerpo.autorrevision_4d()
+    {
+        autorrevision_en_rama(g, &principal, id, (&rama, &base), &a.sha)?;
+    }
     // 4. La seleccion de revision (F6-3), con el diff de la rama y lo de la
     // base; no cambia nada si falla: lo dice en `avisos`.
     let sel = seleccion_de(g, &principal, (&rama, &base), (&t, &cuerpo), e.claude);
@@ -571,6 +607,60 @@ mod tests {
         );
     }
 
+    /// TASK-170b (C1): el sha de la linea 4D vale si es un commit de la rama
+    /// que no esta en `origin/<base>`; el de la base o uno que no existe dan
+    /// `autorrevision-4d-fuera-de-rama` con `commit=` y `rama=`.
+    #[test]
+    fn contiene_el_sha_de_la_rama_y_no_el_de_la_base() -> crate::git::prueba::R<()> {
+        use crate::git::prueba::{aislar, carpeta, entorno, sh};
+        let raiz = carpeta("revision-autorrevision-4d")?;
+        aislar(&raiz)?;
+        sh(&raiz, &raiz, &["init", "-q", "-b", "develop", "repo"])?;
+        let repo = raiz.join("repo");
+        let commit = |m: &str| -> crate::git::prueba::R<String> {
+            sh(&raiz, &repo, &["commit", "-q", "--allow-empty", "-m", m])?;
+            sh(&raiz, &repo, &["rev-parse", "HEAD"])
+        };
+        let de_base = commit("base")?;
+        sh(
+            &raiz,
+            &repo,
+            &["update-ref", "refs/remotes/origin/develop", &de_base],
+        )?;
+        sh(
+            &raiz,
+            &repo,
+            &["switch", "-q", "-c", "feature/task-001-uno"],
+        )?;
+        let de_rama = commit("trabajo")?;
+        commit("anota la autorrevision")?;
+        let g = Git::nuevo().con_entorno(entorno(&raiz));
+        let comprobar = |sha: &str| {
+            autorrevision_en_rama(
+                &g,
+                &repo,
+                "TASK-001",
+                ("feature/task-001-uno", "develop"),
+                sha,
+            )
+        };
+        comprobar(&de_rama[..8]).map_err(|i| i.linea())?;
+        for sha in [&de_base[..8], "deadbeef"] {
+            let i = comprobar(sha)
+                .err()
+                .ok_or(format!("{sha} tenia que fallar"))?;
+            assert_eq!(
+                i.valor("motivo"),
+                Some("autorrevision-4d-fuera-de-rama"),
+                "{}",
+                i.linea()
+            );
+            assert_eq!(i.valor("commit"), Some(sha), "{}", i.linea());
+            assert_eq!(i.valor("rama"), Some("feature/task-001-uno"));
+        }
+        Ok(())
+    }
+
     /// TASK-054b T8 y TASK-056c T8: la guarda de rama y base de `review` y
     /// `finish`: sin rama, `sin-rama`; `hotfix/*` contra `main`, la rama y
     /// `main` (con lote o sin el); otra rama contra `main`,
diff --git a/crates/tc2/src/revision/operacion.rs b/crates/tc2/src/revision/operacion.rs
index a43bd743..bd214f87 100644
--- a/crates/tc2/src/revision/operacion.rs
+++ b/crates/tc2/src/revision/operacion.rs
@@ -21,15 +21,18 @@
 //! anotacion de la rama de estado no lleva la seleccion: `review` exige red
 //! y nunca queda pendiente.
 
+use std::cmp::Ordering;
+
 use crate::estado::{
     AnotacionConDueno, Cambio, Dueno, Estado, Fallo, Operacion, cambio_de_fase, por_estado,
     tarea_propia,
 };
 use crate::fecha::instante;
+use crate::i18n::Mensaje;
 use crate::i18n::catalogo::revision as txt;
 use crate::identidad::Quien;
 use crate::plan::operacion::modo_de_fila;
-use crate::tarea::{Asignado, EN_CURSO, EN_REVISION};
+use crate::tarea::{Asignado, Cuerpo, EN_CURSO, EN_REVISION};
 
 use super::NOMBRE;
 
@@ -129,6 +132,18 @@ impl Operacion for Revisar {
             ("de-otra-persona", &txt::DE_OTRA_PERSONA),
             &self.dueno,
         )?;
+        // TASK-170b: la autorrevision 4D, antes de mirar el estado, en las
+        // tareas aprobadas desde AUTORREVISION_4D_DESDE.
+        if matches!(t.estado.as_str(), EN_CURSO | EN_REVISION)
+            && exige_autorrevision_4d(&cuerpo)
+            && !matches!(cuerpo.autorrevision_4d(), Ok(Some(_)))
+        {
+            return Err(Fallo::de_tarea(
+                "sin-autorrevision-4d",
+                Mensaje::nuevo(&txt::SIN_AUTORREVISION_4D),
+                &self.id,
+            ));
+        }
         let anotada = self.anotar(&t);
         match t.estado.as_str() {
             EN_REVISION => {
@@ -163,6 +178,25 @@ impl Operacion for Revisar {
     }
 }
 
+/// Version de tc2 desde la que `review` exige la linea 4D de
+/// `## Autorrevision` (TASK-170b, adenda a F1-9). La columna `version` de
+/// `## Transiciones` mezcla la de taskctl (0.16.x, 0.20.x) y la de tc2: con
+/// un umbral 0.x se bloquearian las tareas de taskctl.
+pub const AUTORREVISION_4D_DESDE: &str = "2.0.0";
+
+/// Si `review` exige la autorrevision 4D: la ultima fila `approve` de
+/// `## Transiciones` es de [`AUTORREVISION_4D_DESDE`] o posterior. Sin fila
+/// `approve` o con una version que no es semver, no.
+pub(super) fn exige_autorrevision_4d(cuerpo: &Cuerpo) -> bool {
+    cuerpo
+        .transiciones()
+        .iter()
+        .rev()
+        .find(|f| f.fase == crate::plan::aprobar::NOMBRE)
+        .and_then(|f| distribucion::comparar(f.version, AUTORREVISION_4D_DESDE))
+        .is_some_and(|o| o != Ordering::Less)
+}
+
 /// Reconstruye un [`Revisar`] desde su anotacion
 /// `review|TASK-NNN|<id>|<login>|<instante>` (para el catalogo). Exige red y
 /// nunca queda pendiente; si se re-ejecutara, sin persona delante:
@@ -257,6 +291,67 @@ mod tests {
         assert_eq!(nuevo, ya.replace("[\"p:rust\"]", "[\"p:vue\"]"));
     }
 
+    /// Una tarea `en-curso` de ana con la fila `approve` de `version` (si
+    /// hay) y `autorrevision` como `## Autorrevision` (si hay).
+    fn aprobada(version: Option<&str>, autorrevision: Option<&str>) -> String {
+        let mut t = md("en-curso", ana().asignado().into());
+        if let Some(a) = autorrevision {
+            t = t.replace(
+                "## Transiciones",
+                &format!("## Autorrevision\n\n{a}\n\n## Transiciones"),
+            );
+        }
+        if let Some(v) = version {
+            t.push_str(&format!(
+                "| 2026-11-01T00:00:00Z | approve | manual | persona | {v} |\n"
+            ));
+        }
+        t
+    }
+
+    /// TASK-170b (C1): aprobada con 2.0.0, sin la linea 4D o sin `N tests
+    /// mutados`, `sin-autorrevision-4d` (tambien ya en revision); con `0
+    /// tests mutados` pasa.
+    #[test]
+    fn review_exige_la_autorrevision_4d() {
+        let op = Revisar::nueva("TASK-001", &ana(), AHORA);
+        let aplicar = |md: String| op.aplicar(&estado(&[("TASK-001", md)]));
+        for (caso, a) in [
+            ("sin linea", None),
+            ("sin N", Some("- 4D — e4dd026f: helper buscado")),
+        ] {
+            let r = aplicar(aprobada(Some("2.0.0"), a));
+            assert_eq!(motivo(&r), Some("sin-autorrevision-4d"), "{caso}: {r:?}");
+        }
+        let en_revision = aprobada(Some("2.0.0"), None).replace("en-curso", "en-revision");
+        assert_eq!(motivo(&aplicar(en_revision)), Some("sin-autorrevision-4d"));
+        let r = aplicar(aprobada(
+            Some("2.0.0"),
+            Some("- 4D — e4dd026f: usos buscados; 0 tests mutados"),
+        ));
+        assert!(r.as_ref().is_ok_and(|c| c.len() == 1), "{r:?}");
+    }
+
+    /// TASK-170b (C2): aprobada con 0.20.0 (taskctl), 0.0.0, una prerelease
+    /// de la 2.0.0, una version que no es semver o sin fila `approve`, no se
+    /// exige la linea 4D.
+    #[test]
+    fn aprobada_antes_del_umbral_no_se_bloquea() {
+        let op = Revisar::nueva("TASK-001", &ana(), AHORA);
+        for v in [
+            Some("0.20.0"),
+            Some("0.0.0"),
+            Some("2.0.0-rc.1"),
+            Some("dos"),
+            None,
+        ] {
+            let r = op.aplicar(&estado(&[("TASK-001", aprobada(v, None))]));
+            assert!(r.as_ref().is_ok_and(|c| c.len() == 1), "{v:?}: {r:?}");
+        }
+        let r = op.aplicar(&estado(&[("TASK-001", aprobada(Some("2.1.0"), None))]));
+        assert_eq!(motivo(&r), Some("sin-autorrevision-4d"));
+    }
+
     #[test]
     fn anotacion_ida_y_vuelta() {
         let op = Revisar::nueva("TASK-001", &ana(), AHORA);
diff --git a/crates/tc2/src/tarea/cuerpo.rs b/crates/tc2/src/tarea/cuerpo.rs
index 5d1afb21..a82821e8 100644
--- a/crates/tc2/src/tarea/cuerpo.rs
+++ b/crates/tc2/src/tarea/cuerpo.rs
@@ -303,6 +303,23 @@ impl Cuerpo {
         Ok(Some(r))
     }
 
+    /// La ultima linea 4D de `## Autorrevision` (TASK-170b, adenda a F1-9):
+    /// `- 4D — <sha>: ... N tests mutados` o `- 4D ronda K — <sha>: ...`,
+    /// con el sha en hex minusculas (7 a 64) y N >= 0. Sin seccion o sin
+    /// ninguna linea `- 4D`, `Ok(None)`; si la ultima esta mal formada,
+    /// `Err` con esa linea (quien la exige falla cerrado).
+    pub fn autorrevision_4d(&self) -> Result<Option<Autorrevision4d>, String> {
+        let Some(s) = self.seccion(AUTORREVISION) else {
+            return Ok(None);
+        };
+        let Some(linea) = s.texto.lines().rev().find(|l| es_linea_4d(l)) else {
+            return Ok(None);
+        };
+        leer_linea_4d(linea.trim())
+            .map(Some)
+            .ok_or_else(|| linea.trim().to_owned())
+    }
+
     /// Escribe `## Retomada` con `r` (la reescribe si ya estaba; si no, va
     /// justo antes de `## Transiciones`, o al final sin ella); con `r` vacia,
     /// la quita. El resto del cuerpo queda byte a byte, salvo la linea en
@@ -410,6 +427,73 @@ impl Retomada {
     }
 }
 
+/// Titulo de la seccion de la autorrevision (TASK-170b).
+const AUTORREVISION: &str = "Autorrevision";
+/// Comienzo de la linea 4D en `## Autorrevision`.
+const LINEA_4D: &str = "- 4D";
+/// Separador entre la cabecera de la linea 4D y su sha.
+const GUION_4D: &str = " — ";
+/// Lo que sigue al numero de tests mutados en la linea 4D.
+const TESTS_MUTADOS: &str = " tests mutados";
+
+/// La autorrevision 4D anotada en `## Autorrevision` (TASK-170b): el sha de
+/// la rama que se reviso, cuantos tests se mutaron y la ronda, si la hay.
+#[derive(Debug, Clone, PartialEq, Eq)]
+pub struct Autorrevision4d {
+    /// Sha (corto o completo) en hex minusculas.
+    pub sha: String,
+    /// N de `N tests mutados` (0 vale: tarea sin tests nuevos).
+    pub mutados: u32,
+    /// K de `- 4D ronda K`; `None` en la primera.
+    pub ronda: Option<u32>,
+}
+
+/// Si `linea` es una linea 4D (`- 4D` y fin o espacio detras), bien o mal
+/// formada.
+fn es_linea_4d(linea: &str) -> bool {
+    linea
+        .trim()
+        .strip_prefix(LINEA_4D)
+        .is_some_and(|r| r.is_empty() || r.starts_with(' '))
+}
+
+/// Lee una linea 4D ya recortada; `None` si no tiene la forma de la adenda.
+fn leer_linea_4d(linea: &str) -> Option<Autorrevision4d> {
+    let (cabecera, resto) = linea.strip_prefix(LINEA_4D)?.split_once(GUION_4D)?;
+    let ronda = match cabecera.strip_prefix(" ronda ") {
+        Some(k) => Some(numero(k)?),
+        None if cabecera.is_empty() => None,
+        None => return None,
+    };
+    let (sha, detalle) = resto.split_once(':')?;
+    if !(7..=64).contains(&sha.len()) || !distribucion::hex_minuscula(sha) {
+        return None;
+    }
+    let antes = &detalle[..detalle.find(TESTS_MUTADOS)?];
+    let cifras = antes.len() - antes.trim_end_matches(|c: char| c.is_ascii_digit()).len();
+    let (previo, n) = antes.split_at(antes.len() - cifras);
+    if previo
+        .chars()
+        .next_back()
+        .is_some_and(char::is_alphanumeric)
+    {
+        return None;
+    }
+    Some(Autorrevision4d {
+        sha: sha.to_owned(),
+        mutados: numero(n)?,
+        ronda,
+    })
+}
+
+/// Un numero decimal sin signo ni espacios.
+fn numero(t: &str) -> Option<u32> {
+    if t.is_empty() || !t.bytes().all(|b| b.is_ascii_digit()) {
+        return None;
+    }
+    t.parse().ok()
+}
+
 /// Cabecera de la tabla de transiciones (plantilla de F1-9, punto 6).
 const CABECERA_TRANSICIONES: &str =
     "| fecha | fase | modo | decidido_por | version |\n|---|---|---|---|---|\n";
@@ -757,4 +841,36 @@ mod tests {
             ["A", "C"]
         );
     }
+
+    /// TASK-170b: la ultima linea 4D de `## Autorrevision` manda (ronda 2
+    /// sobre ronda 1), N=0 vale; un sha que no es hex (`develop`) o sin
+    /// `N tests mutados` da `Err` con la linea; sin linea, `None`.
+    #[test]
+    fn autorrevision_4d_toma_la_ultima_linea() {
+        let leer = |t: &str| Cuerpo::leer(&format!("## Autorrevision\n\n{t}\n## Transiciones\n"));
+        let c = leer(
+            "- 4D — f67b0cc3: helper buscado; 6 tests mutados\n- 4D ronda 2 — e4dd026f: 0 tests mutados",
+        );
+        assert_eq!(
+            c.autorrevision_4d(),
+            Ok(Some(Autorrevision4d {
+                sha: "e4dd026f".to_owned(),
+                mutados: 0,
+                ronda: Some(2),
+            }))
+        );
+        let primera = leer("- 4D — f67b0cc3: criterios citados; 13 tests mutados, los 13 en rojo");
+        assert_eq!(
+            primera
+                .autorrevision_4d()
+                .map(|a| a.map(|a| (a.mutados, a.ronda))),
+            Ok(Some((13, None)))
+        );
+        let rama = "- 4D — develop: 3 tests mutados";
+        assert_eq!(leer(rama).autorrevision_4d(), Err(rama.to_owned()));
+        let sin_n = "- 4D — e4dd026f: helper buscado";
+        assert_eq!(leer(sin_n).autorrevision_4d(), Err(sin_n.to_owned()));
+        assert_eq!(leer("- otra cosa").autorrevision_4d(), Ok(None));
+        assert_eq!(Cuerpo::plantilla().autorrevision_4d(), Ok(None));
+    }
 }
diff --git a/crates/tc2/src/tarea/mod.rs b/crates/tc2/src/tarea/mod.rs
index 0544d8b3..e218a38a 100644
--- a/crates/tc2/src/tarea/mod.rs
+++ b/crates/tc2/src/tarea/mod.rs
@@ -19,7 +19,9 @@ pub(crate) mod yaml;
 use std::fmt;
 
 pub use coste::{Aplicado, Coste, FASE_PAUSA, FilaCoste, Uso};
-pub use cuerpo::{Cuerpo, FilaTransicion, PAUSA, REANUDAR, Retomada, Seccion, Transicion};
+pub use cuerpo::{
+    Autorrevision4d, Cuerpo, FilaTransicion, PAUSA, REANUDAR, Retomada, Seccion, Transicion,
+};
 pub use modelo::{
     ABIERTOS, Asignado, CERRADOS, COMPLEJIDADES, DESCARTADA, EN_CURSO, EN_DISENO, EN_REVISION,
     ESTADOS, Heredado, LOGIN_MAX, PLANIFICADA, PREFIJO_HOTFIX, PREFIJO_LOTE, REGLAS, Rol, Roles,
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-170b/planificacion/brainstorm/peticion-plan-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-170b/planificacion/plan-final.md                 |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-170b/tarea.md                                    | 10 +++++++++-
 3 files changed, 9 insertions(+), 1 deletion(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `contiene` (crates/tc2/src/git/mod.rs:163) ~ `contiene` (crates/tc2/src/inventario.rs:189), `contiene` (crates/tc2/src/plataforma/personas.rs:224)
- `aprobada` (crates/tc2/src/revision/operacion.rs:296) ~ `aprobadas` (crates/tc2/src/plan/aprobar.rs:322)
- `numero` (crates/tc2/src/tarea/cuerpo.rs:490) ~ `numero` (crates/tc2/src/alta.rs:663), `numero` (crates/tc2/src/estado/pendientes.rs:89), `numero` (crates/tc2/src/seleccion/tabla.rs:156) y 3 mas

### Posible duplicacion dentro de la tarea

Definiciones nuevas parecidas entre si: la misma tarea puede estar escribiendo dos veces lo mismo.

- `Autorrevision4d` (crates/tc2/src/tarea/cuerpo.rs:442) ~ `autorrevision_4d` (crates/tc2/src/tarea/cuerpo.rs:311)

