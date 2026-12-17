# Peticion de revision — TASK-209c (ronda 1)

- Tarea: TASK-209c — finish con la rama ya mergeada (parte c de TASK-209)
- Rama revisada: feature/task-209-revision-local-y-cierre-sin-puertas
- Rama base: develop
- Commit revisado (HEAD): 344fce9b5229bca156aee36116738c767c2276e2
- Fecha: 2026-12-17
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-209c (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-209c/tarea.md
- tareas/03-en-revision/TASK-209c/planificacion/
- crates/tc2/src/ciclo/operacion.rs
- crates/tc2/src/hallazgos/mod.rs
- crates/tc2/src/hallazgos/orden.rs
- crates/tc2/src/i18n/catalogo/ciclo.rs
- crates/tc2/src/i18n/catalogo/terminar.rs
- crates/tc2/src/revision/guardar.rs
- crates/tc2/src/terminar/hotfix.rs
- crates/tc2/src/terminar/mod.rs
- crates/tc2/tests/comun/terminar.rs
- crates/tc2/tests/terminar.rs

## Commits a revisar (git log develop..HEAD)

````
344fce9b docs(TASK-209c): resultado y autorrevision
bbb25780 test(TASK-209c): finish y release con la base sin puertas
d7d6db1f feat(TASK-209c): finish sin puertas comprueba el merge de la persona
39a8eb4b chore(TASK-209c): tarea en curso
3d210ef3 merge(TASK-209c): develop en feature/task-209-revision-local-y-cierre-sin-puertas para seguir con la parte
````

## Diff de tu dominio (10 fichero(s) de 10; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/ciclo/operacion.rs b/crates/tc2/src/ciclo/operacion.rs
index c284a685..0d3e73c3 100644
--- a/crates/tc2/src/ciclo/operacion.rs
+++ b/crates/tc2/src/ciclo/operacion.rs
@@ -36,7 +36,12 @@
 //!   motivo=resultado-sin-rellenar`. Sin informe de la revision IA
 //!   guardado, `motivo=regla-4d-sin-informe`; con alguno de la ronda mas
 //!   alta sin la seccion `## Regla 4D` completa, `motivo=regla-4d-sin-seccion`
-//!   (TASK-055c, [`informes_de_ultima_ronda`]). Exige red.
+//!   (TASK-055c, [`informes_de_ultima_ronda`]). Exige red. TASK-209c: con
+//!   el modo de la base ([`Terminar::con_modo`]); en `Ci` no cuentan los
+//!   informes `origen: local` ([`crate::revision::guardar::admitido`]) y en
+//!   `Local`, con el commit que
+//!   se mergeo ([`Terminar::con_merge`]), solo cuenta el informe de ese
+//!   commit ([`md_del_commit`]).
 
 use std::cell::{Cell, RefCell};
 
@@ -52,7 +57,8 @@ use crate::i18n::catalogo::ciclo as txt;
 use crate::identidad::Quien;
 use crate::metricas::FASES_TOKENS;
 use crate::plan::operacion::modo_de_fila;
-use crate::revision::guardar::informes_de_ultima_ronda;
+use crate::revision::Modo;
+use crate::revision::guardar::{informes_de_ultima_ronda, md_del_commit};
 use crate::tarea::{
     ABIERTOS, Aplicado, Asignado, Coste, Cuerpo, DESCARTADA, EN_REVISION, PAUSA, REANUDAR,
     Retomada, TERMINADA, Tarea, Uso, anotar_operaciones_git,
@@ -252,6 +258,12 @@ pub struct Terminar {
     commits: Commits,
     /// La tarea escrita en el ultimo intento (para el resumen de `finish`).
     escrito: RefCell<Option<(Tarea, Cuerpo)>>,
+    /// El modo de revision de la base (TASK-209c); sin [`Terminar::con_modo`],
+    /// `Ci` sin origen: el suelo, que no admite informes `origen: local`.
+    modo: Modo,
+    /// En `Local`, el commit de la rama que se mergeo (TASK-209c): la Regla
+    /// 4D se exige en su informe y no en el de la ronda mas alta.
+    mergeado: Option<String>,
 }
 
 impl Terminar {
@@ -267,15 +279,35 @@ impl Terminar {
     }
 
     /// Sin commits leidos: el real sale de `tarea.md` y `## Duracion` lo
-    /// dice (`historia: sin-log`) hasta [`Terminar::con_commits`].
+    /// dice (`historia: sin-log`) hasta [`Terminar::con_commits`]. Sin modo
+    /// ni merge (la re-ejecucion desde la anotacion no los tiene; tampoco
+    /// queda pendiente: exige red), el suelo de [`Terminar::con_modo`].
     fn con_base(base: Lanzada) -> Self {
         Self {
             base,
             commits: Commits::sin_log(),
             escrito: RefCell::new(None),
+            modo: Modo::Ci { origen: None },
+            mergeado: None,
         }
     }
 
+    /// El modo de revision de la base, que decide que informes cuentan para
+    /// la Regla 4D (TASK-209c).
+    #[must_use]
+    pub fn con_modo(mut self, modo: Modo) -> Self {
+        self.modo = modo;
+        self
+    }
+
+    /// En `Local`, el commit de la rama que se mergeo (`sha` de 40 hex): la
+    /// Regla 4D se exige en el informe guardado de ese commit (TASK-209c).
+    #[must_use]
+    pub fn con_merge(mut self, sha: &str) -> Self {
+        self.mergeado = Some(sha.to_owned());
+        self
+    }
+
     /// Los commits de `develop` para medir el real (F8-7).
     #[must_use]
     pub fn con_commits(mut self, commits: Commits) -> Self {
@@ -325,24 +357,31 @@ impl Operacion for Terminar {
                 &self.base.id,
             ));
         }
-        // TASK-055c: la Regla 4D en el informe de la ronda mas alta.
-        let informes = informes_de_ultima_ronda(estado, &self.base.id)?;
+        // TASK-055c: la Regla 4D en el informe de la ronda mas alta, de los
+        // admitidos en el modo de la base; en `Local` con el merge ya visto,
+        // en el del commit que se mergeo (TASK-209c).
+        let id = &self.base.id;
+        let informes = match (self.modo, &self.mergeado) {
+            (Modo::Local, Some(sha)) => md_del_commit(estado, id, sha, self.modo)?
+                .into_iter()
+                .collect(),
+            (modo, _) => informes_de_ultima_ronda(estado, id, modo)?,
+        };
+        let sin_informe = match self.modo {
+            Modo::Local => &txt::REGLA_4D_SIN_INFORME_LOCAL,
+            Modo::Ci { .. } => &txt::REGLA_4D_SIN_INFORME,
+        };
         let falta = if informes.is_empty() {
-            Some((REGLA_4D_SIN_INFORME, &txt::REGLA_4D_SIN_INFORME))
+            Some((REGLA_4D_SIN_INFORME, sin_informe))
         } else if !informes.iter().all(|md| regla_4d_completa(md)) {
             Some((REGLA_4D_SIN_SECCION, &txt::REGLA_4D_SIN_SECCION))
         } else {
             None
         };
         if let Some((motivo, texto)) = falta {
-            return Err(Fallo::de_tarea(
-                motivo,
-                Mensaje::nuevo(texto),
-                &self.base.id,
-            ));
+            return Err(Fallo::de_tarea(motivo, Mensaje::nuevo(texto), id));
         }
         TERMINADA.clone_into(&mut t.estado);
-        let id = &self.base.id;
         let cambios = self.base.escribir_con(t, cuerpo, TERMINAR, |t, c| {
             let medida = error_de_tarea(t, c, self.commits.de_tarea(id));
             c.poner_seccion(
@@ -903,6 +942,113 @@ mod tests {
         }
     }
 
+    /// Un informe guardado como [`guardado`], de origen `local` si `local`
+    /// y sin la seccion de la Regla 4D en su `.md` si `!con_4d`.
+    fn guardado_de(c: char, ronda: u32, local: bool, con_4d: bool) -> [(String, String); 2] {
+        let mut i = crate::estado::prueba::informe("TASK-001", c, ronda);
+        if local {
+            i = i.local();
+        }
+        let [json, (ruta, md)] = crate::revision::GuardarRevision::nueva("TASK-001", &ana(), &i)
+            .ficheros()
+            .map(|(r, t)| (r, t.to_owned()));
+        let md = if con_4d {
+            md
+        } else {
+            md.replace("## Regla 4D", "")
+        };
+        [json, (ruta, md)]
+    }
+
+    /// TASK-001 en revision con `## Resultado` y esos informes guardados.
+    fn con_guardados(guardados: &[[(String, String); 2]]) -> EnMemoria {
+        let tarea = md("TASK-001", "en-revision", Some(ana().asignado())).replace(
+            "<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>",
+            "Hecho.",
+        );
+        let mut ficheros = vec![("TASK-001/tarea.md".to_owned(), tarea)];
+        ficheros.extend(guardados.iter().flatten().cloned());
+        EnMemoria(ficheros.into_iter().collect())
+    }
+
+    /// TASK-209c criterio 3 (unitario): con la base en `ci` no cuenta un
+    /// informe `origen: local`, y se quita antes de buscar la ronda mas
+    /// alta: solo el local, `regla-4d-sin-informe`; el local de ronda 5
+    /// completo y el de la CI de ronda 3 sin la seccion,
+    /// `regla-4d-sin-seccion` (manda el de la CI); el local de ronda 5 sin la
+    /// seccion y el de la CI completo, cierra. En `local` valen los dos y
+    /// manda la ronda 5.
+    #[test]
+    fn terminar_en_ci_no_admite_informes_locales() {
+        let op = |m: Modo| Terminar::nueva("TASK-001", &ana(), AHORA).con_modo(m);
+        let (ci, local) = (
+            Modo::Ci {
+                origen: Some(99001),
+            },
+            Modo::Local,
+        );
+        let casos = [
+            (
+                "solo local",
+                vec![guardado_de('a', 5, true, true)],
+                Some("regla-4d-sin-informe"),
+                None,
+            ),
+            (
+                "local alto completo, ci bajo sin seccion",
+                vec![
+                    guardado_de('a', 5, true, true),
+                    guardado_de('b', 3, false, false),
+                ],
+                Some("regla-4d-sin-seccion"),
+                None,
+            ),
+            (
+                "local alto sin seccion, ci bajo completo",
+                vec![
+                    guardado_de('a', 5, true, false),
+                    guardado_de('b', 3, false, true),
+                ],
+                None,
+                Some("regla-4d-sin-seccion"),
+            ),
+        ];
+        for (caso, guardados, en_ci, en_local) in casos {
+            let s = con_guardados(&guardados);
+            let r = op(ci).aplicar(&s);
+            assert_eq!(motivo(&r), en_ci, "{caso} en ci: {r:?}");
+            let r = op(local).aplicar(&s);
+            assert_eq!(motivo(&r), en_local, "{caso} en local: {r:?}");
+        }
+    }
+
+    /// TASK-209c criterio 1 (unitario): en `local`, con el commit que se
+    /// mergeo, solo cuenta el informe de ese commit (de cualquier origen):
+    /// el de otro commit de ronda mas alta no lo tapa y, sin el suyo,
+    /// `regla-4d-sin-informe` aunque haya otros.
+    #[test]
+    fn terminar_en_local_exige_el_informe_del_commit_mergeado() {
+        let s = con_guardados(&[
+            guardado_de('a', 2, true, true),
+            guardado_de('b', 1, false, false),
+            guardado_de('c', 1, false, true),
+        ]);
+        let op = |sha: char| {
+            Terminar::nueva("TASK-001", &ana(), AHORA)
+                .con_modo(Modo::Local)
+                .con_merge(&sha.to_string().repeat(40))
+        };
+        for (sha, esperado) in [
+            ('a', None),
+            ('b', Some("regla-4d-sin-seccion")),
+            ('c', None),
+            ('d', Some("regla-4d-sin-informe")),
+        ] {
+            let r = op(sha).aplicar(&s);
+            assert_eq!(motivo(&r), esperado, "{sha}: {r:?}");
+        }
+    }
+
     /// C9 y C10 (unitarios): la pausa anade su fila sin tocar estado,
     /// asignado ni rama; repetirla no escribe; reanudar anade la suya y
     /// reanudar sin pausa no escribe.
diff --git a/crates/tc2/src/hallazgos/mod.rs b/crates/tc2/src/hallazgos/mod.rs
index 736f2128..ebca7d49 100644
--- a/crates/tc2/src/hallazgos/mod.rs
+++ b/crates/tc2/src/hallazgos/mod.rs
@@ -3090,6 +3090,29 @@ mod tests {
         );
     }
 
+    /// TASK-209c criterio 3 (de la revision de TASK-209a): la lectura del
+    /// check rechaza un aceptado con la evidencia incompleta (un `mutante`
+    /// sin `test`) aunque el titulo case con el; completo, se lee.
+    #[test]
+    fn aceptados_de_check_rechaza_la_evidencia_incompleta() {
+        let ev = |test: &str| {
+            format!(r#"{{"tipo":"mutante","linea_original":"a","mutacion":"b"{test}}}"#)
+        };
+        let completo = abierto("I1", "IMPORTANTE", 12, &ev(r#","test":"t""#));
+        let sin_test = abierto("I1", "IMPORTANTE", 12, &ev(""));
+        let t = "revision-ia: rojo (ronda=1 criticos=0 importantes=1 menores=0)";
+        let crudo = |a: &AceptadoDe| serde_json::to_string(a).unwrap_or_default();
+        let (bien, mal) = (crudo(&completo), crudo(&sin_test));
+        assert_eq!(
+            aceptados_de_check(t, "failure", &[Some(&bien)]),
+            Ok(vec![completo])
+        );
+        assert_eq!(
+            aceptados_de_check(t, "failure", &[Some(&mal)]),
+            Err(CheckInvalido::Aceptado)
+        );
+    }
+
     /// El dictamen publicado solo se da si el titulo casa con la conclusion
     /// y los aceptados (MEN-1 de la ronda 1 de TASK-051).
     #[test]
diff --git a/crates/tc2/src/hallazgos/orden.rs b/crates/tc2/src/hallazgos/orden.rs
index 1a3e8cbd..3ba4fd23 100644
--- a/crates/tc2/src/hallazgos/orden.rs
+++ b/crates/tc2/src/hallazgos/orden.rs
@@ -1088,6 +1088,40 @@ mod tests {
         }
     }
 
+    /// TASK-209c criterio 3 (de la revision de TASK-209a): un `incompleta`
+    /// sin anotaciones casa con cualquier titulo de su dictamen
+    /// (`aceptados_de_check` lo da por bueno), pero con una ronda que no se
+    /// lee (`ronda=0`) no es salida de `veredicto`: `no-casa` por
+    /// `ronda_de_titulo`. Con una ronda valida, se lee.
+    #[test]
+    fn salida_sin_ronda_en_el_titulo_no_casa() -> R<()> {
+        let dir = carpeta("hallazgos-salida-sin-ronda")?;
+        let escribir = |titulo: &str| {
+            let check = serde_json::json!({
+                "conclusion": "failure",
+                "output": {"title": titulo, "summary": "s", "annotations": []}
+            });
+            std::fs::write(dir.join(super::CHECK_JSON), check.to_string())
+        };
+        let sin_ronda = "revision-ia: incompleta (ronda=0 criticos=0 importantes=0 menores=0)";
+        assert_eq!(
+            super::super::aceptados_de_check(sin_ronda, "failure", &[]),
+            Ok(Vec::new())
+        );
+        escribir(sin_ronda)?;
+        assert_eq!(
+            super::leer_salida_veredicto(&dir).map(|s| s.titulo),
+            Err("no-casa")
+        );
+        let con_ronda = "revision-ia: incompleta (ronda=2 criticos=0 importantes=0 menores=0)";
+        escribir(con_ronda)?;
+        assert_eq!(
+            super::leer_salida_veredicto(&dir).map(|s| s.titulo),
+            Ok(con_ronda.to_owned())
+        );
+        Ok(())
+    }
+
     /// Repo con `src/a.rs` y `scripts/b.sh` en `develop` y una rama `feat`
     /// que los copia en `src/c.rs` y `scripts/d.sh`; da la raiz y el repo.
     fn repo_con_copias(nombre: &str) -> R<(Carpeta, std::path::PathBuf)> {
diff --git a/crates/tc2/src/i18n/catalogo/ciclo.rs b/crates/tc2/src/i18n/catalogo/ciclo.rs
index 57d1c7ad..09449231 100644
--- a/crates/tc2/src/i18n/catalogo/ciclo.rs
+++ b/crates/tc2/src/i18n/catalogo/ciclo.rs
@@ -131,6 +131,10 @@ crate::i18n::textos! {
         es: "la tarea {id} no tiene guardado ningun informe de su revision IA en la rama de estado: vuelve a lanzar tc2 review {id} (lee el check revision-ia terminado y lo guarda) y despues tc2 finish",
         en: "task {id} has no AI review report saved on the state branch: run tc2 review {id} again (it reads the finished revision-ia check and saves it) and then tc2 finish",
     }
+    REGLA_4D_SIN_INFORME_LOCAL {
+        es: "la tarea {id} no tiene guardado en la rama de estado el informe de revision del commit de su rama que se integra (modo sin puertas): saca la revision con tc2 hallazgos veredicto --salida <dir>, guardala con tc2 review {id} --informe <dir> y despues tc2 finish",
+        en: "task {id} has no review report saved on the state branch for the commit of its branch being merged (no-gates mode): produce the review with tc2 hallazgos veredicto --salida <dir>, save it with tc2 review {id} --informe <dir> and then tc2 finish",
+    }
     REGLA_4D_SIN_SECCION {
         es: "el informe de la ultima ronda de la revision IA de la tarea {id} no trae la seccion ## Regla 4D con una linea por cada D: vuelve a lanzar tc2 review {id} para republicarlo y despues tc2 finish",
         en: "the report of the last AI review round of task {id} has no ## Regla 4D section with one line per D: run tc2 review {id} again to republish it and then tc2 finish",
diff --git a/crates/tc2/src/i18n/catalogo/terminar.rs b/crates/tc2/src/i18n/catalogo/terminar.rs
index 98009195..ee8299e6 100644
--- a/crates/tc2/src/i18n/catalogo/terminar.rs
+++ b/crates/tc2/src/i18n/catalogo/terminar.rs
@@ -33,6 +33,22 @@ crate::i18n::textos! {
         es: "el PR {pr} de la rama {rama} va contra {base-pr}, no contra {base}: {orden} no lo mergea; cambia su base en la plataforma o cierralo y abre otro con tc2 review",
         en: "PR {pr} of branch {rama} targets {base-pr}, not {base}: {orden} does not merge it; change its base on the platform or close it and open another with tc2 review",
     }
+    RAMA_SIN_ORIGEN {
+        es: "la rama {rama} de la tarea {id} no esta en origin (la plataforma la borro tras el merge?): en modo sin puertas finish no puede comprobar que commit se mergeo en {base}; vuelve a publicarla con git push origin {rama} y relanza tc2 finish {id}",
+        en: "branch {rama} of task {id} is not on origin (did the platform delete it after the merge?): in no-gates mode finish cannot check which commit was merged into {base}; publish it again with git push origin {rama} and run tc2 finish {id} again",
+    }
+    SIN_MERGE_DE_LA_RAMA {
+        es: "la punta de la rama {rama} de la tarea {id} ya esta en {base}, pero no por un merge suyo (la rama no tiene commits propios o entro sin merge commit): finish no la da por mergeada; haz el trabajo en la rama y mergeala en {base} con merge commit (sin fast-forward)",
+        en: "the tip of branch {rama} of task {id} is already in {base}, but not through a merge of its own (the branch has no commits of its own or was merged without a merge commit): finish does not take it as merged; do the work on the branch and merge it into {base} with a merge commit (no fast-forward)",
+    }
+    RAMA_SIN_MERGEAR {
+        es: "la rama {rama} de la tarea {id} no esta en {base} ni tiene PR abierto contra ella: en modo sin puertas la mergea la persona, con merge commit; si ya se mergeo con squash o rebase, finish no lo puede comprobar: mergea tambien la rama tal cual (git merge --no-ff origin/{rama}) y relanza tc2 finish {id}",
+        en: "branch {rama} of task {id} is not in {base} and has no open PR against it: in no-gates mode the person merges it, with a merge commit; if it was already merged with squash or rebase, finish cannot check it: also merge the branch as is (git merge --no-ff origin/{rama}) and run tc2 finish {id} again",
+    }
+    ESPERANDO_MERGE_SIN_PUERTAS {
+        es: "el PR {pr} de la rama {rama} de la tarea {id} sigue abierto: en modo sin puertas lo mergea la persona (con merge commit); relanza tc2 finish {id} despues",
+        en: "PR {pr} of branch {rama} of task {id} is still open: in no-gates mode the person merges it (with a merge commit); run tc2 finish {id} again afterwards",
+    }
     PUERTAS_SIN_ORIGEN {
         es: "la configuracion de la base no da el origen de los checks de la puerta de {base} (plataforma y revisor_id): {orden} no mergea sin poder evaluarlos",
         en: "the base configuration does not give the origin of the checks of the {base} gate (plataforma and revisor_id): {orden} does not merge without evaluating them",
diff --git a/crates/tc2/src/revision/guardar.rs b/crates/tc2/src/revision/guardar.rs
index 16f9c2da..7897cca6 100644
--- a/crates/tc2/src/revision/guardar.rs
+++ b/crates/tc2/src/revision/guardar.rs
@@ -16,17 +16,19 @@
 //! - Exige red: el contenido no cabe en la anotacion.
 //!
 //! `finish` lee aqui los informes de la ronda mas alta
-//! ([`informes_de_ultima_ronda`], TASK-055c) para exigir su Regla 4D.
+//! ([`informes_de_ultima_ronda`], TASK-055c) para exigir su Regla 4D; en
+//! modo sin puertas, el del commit que se mergeo ([`md_del_commit`],
+//! TASK-209c). Que informe cuenta en cada modo lo dice [`admitido`].
 
 use crate::estado::{
     AnotacionConDueno, Cambio, Dueno, Estado, Fallo, Operacion, por_estado, tarea_propia,
 };
-use crate::hallazgos::InformeTarea;
+use crate::hallazgos::{InformeTarea, Origen};
 use crate::i18n::catalogo::revision as txt;
 use crate::identidad::Quien;
 use crate::tarea::{Asignado, EN_REVISION};
 
-use super::NOMBRE;
+use super::{Modo, NOMBRE};
 
 /// Nombre de la operacion (en el commit y en la anotacion).
 pub const NOMBRE_OP: &str = "revision-guardar";
@@ -107,14 +109,49 @@ pub(crate) fn informe_del_commit(
         .map(|i| (r, i)))
 }
 
+/// Si un informe de origen `origen` vale para la puerta de la Regla 4D de
+/// `finish` con la base en `modo` (TASK-209c, criterio 3): en `Ci` solo el
+/// del check de la App revisora (un `origen: local` lo escribe quien lleva
+/// la tarea); en `Local`, los dos (uno de la CI del mismo commit es prueba
+/// mas fuerte). El origen sale siempre del JSON, nunca del `.md`.
+pub(crate) fn admitido(modo: Modo, origen: Origen) -> bool {
+    match (modo, origen) {
+        (Modo::Ci { .. }, Origen::Ci) | (Modo::Local, Origen::Ci | Origen::Local) => true,
+        (Modo::Ci { .. }, Origen::Local) => false,
+    }
+}
+
+/// El `.md` del informe guardado de la tarea `id` para el commit `sha`
+/// ([`informe_del_commit`]) si es [`admitido`] en `modo`; un `.md` ausente
+/// cuenta como `""`. Sin informe de ese commit, `None` (TASK-209c: la
+/// puerta 4D de `finish` sin puertas, atada al commit que se mergeo).
+pub(crate) fn md_del_commit(
+    estado: &dyn Estado,
+    id: &str,
+    sha: &str,
+    modo: Modo,
+) -> Result<Option<String>, Fallo> {
+    let Some((json, i)) = informe_del_commit(estado, id, sha)? else {
+        return Ok(None);
+    };
+    if !admitido(modo, i.origen) {
+        return Ok(None);
+    }
+    let md = format!("{}.md", json.trim_end_matches(".json"));
+    Ok(Some(estado.leer(&md)?.unwrap_or_default()))
+}
+
 /// Los `.md` de los informes guardados de la tarea `id` en su ronda mas alta
 /// (TASK-055c): todos los empatados en ella (una ronda `ligera` no sube la
 /// ronda), en el orden de sus rutas. La ronda sale del JSON, no del nombre:
 /// un JSON ilegible no cuenta y un `.md` ausente cuenta como `""`. Sin
-/// ninguno legible, vacio.
+/// ninguno legible, vacio. Solo cuentan los [`admitido`] en `modo`, y se
+/// filtran antes de buscar la ronda mas alta (TASK-209c): un `origen: local`
+/// de ronda mayor no tapa en `Ci` al de la CI.
 pub(crate) fn informes_de_ultima_ronda(
     estado: &dyn Estado,
     id: &str,
+    modo: Modo,
 ) -> Result<Vec<String>, Fallo> {
     // El molde sin sha ni extension: `{id}/revision/revision-ia-`.
     let molde = ruta(id, "", "");
@@ -129,7 +166,10 @@ pub(crate) fn informes_de_ultima_ronda(
         .leer_varios(&jsons)?
         .into_iter()
         .zip(&shas)
-        .filter_map(|(texto, sha)| Some((de_json(texto.as_deref()?)?.ronda, *sha)))
+        .filter_map(|(texto, sha)| {
+            let i = de_json(texto.as_deref()?)?;
+            admitido(modo, i.origen).then_some((i.ronda, *sha))
+        })
         .collect();
     let Some(alta) = rondas.iter().map(|(r, _)| *r).max() else {
         return Ok(Vec::new());
@@ -213,11 +253,12 @@ mod tests {
         }
         let s = EnMemoria(ficheros.into_iter().collect());
         assert!(md_a.contains("aaaaaaaaaaaa"), "{md_a}");
+        let ci = Modo::Ci { origen: None };
         assert_eq!(
-            informes_de_ultima_ronda(&s, "TASK-001"),
+            informes_de_ultima_ronda(&s, "TASK-001", ci),
             Ok(vec![md_a, String::new()])
         );
-        assert_eq!(informes_de_ultima_ronda(&s, "TASK-002"), Ok(Vec::new()));
+        assert_eq!(informes_de_ultima_ronda(&s, "TASK-002", ci), Ok(Vec::new()));
     }
 
     /// TASK-209b (unitario): el informe de un commit sale solo de la ruta de
diff --git a/crates/tc2/src/terminar/hotfix.rs b/crates/tc2/src/terminar/hotfix.rs
index c0dc6944..22015d7d 100644
--- a/crates/tc2/src/terminar/hotfix.rs
+++ b/crates/tc2/src/terminar/hotfix.rs
@@ -4,7 +4,7 @@
 //!
 //! a. La rama aun no esta en `origin/main`: sin ningun tag de release en
 //!    `origin/main`, `rechazada motivo=sin-release-previa` sin conectar; si
-//!    lo hay, el merge de su PR en `main` ([`super::integrar`]).
+//!    lo hay, el merge de su PR en `main` ([`super::integrar_con_puertas`]).
 //! b. El tag de parche ([`distribucion::siguiente_parche`] del ultimo tag de
 //!    antes del merge, el del primer padre del merge) sobre el merge de
 //!    `main` cuyo segundo padre es la rama, con su nota como mensaje, y su
@@ -59,7 +59,7 @@ pub(super) fn integrar(
         if git::ultimo_tag(g, principal, NOMBRE, &git::en_origin(MAIN))?.is_none() {
             return Err(sin_release());
         }
-        let pr = super::integrar(e, principal, id, (rama, MAIN))?;
+        let pr = super::integrar_con_puertas(e, principal, id, (rama, MAIN))?;
         git::traer(g, principal, NOMBRE)?;
         match pr {
             Some(pr) => {
diff --git a/crates/tc2/src/terminar/mod.rs b/crates/tc2/src/terminar/mod.rs
index 3b2654cc..2b7b5ba5 100644
--- a/crates/tc2/src/terminar/mod.rs
+++ b/crates/tc2/src/terminar/mod.rs
@@ -22,6 +22,15 @@
 //!    PR, [`Plataforma::estado_puertas`] con la persona: solo `ok` sigue
 //!    (`rechazada` y `esperando` salen tal cual, sin escribir); despues
 //!    [`Plataforma::merge_pr`] con el `sha` evaluado.
+//!
+//!    TASK-209c: el modo de revision de la base ([`revision::modo`]) se lee
+//!    una vez en el paso 1 y lo usan [`Terminar`] (que informes cuentan para
+//!    la Regla 4D, y el `arreglo=` de su rechazo, [`arreglo_4d`]) y
+//!    [`integrar`]. En `Local` (sin puertas) no hay modelo de puertas ni
+//!    merge de `tc2`: la persona mergea y `finish` lo comprueba
+//!    ([`mergeado_sin_puertas`]), y la Regla 4D se exige en el informe del
+//!    commit que se mergeo. `release` y la vuelta del hotfix siguen en
+//!    [`integrar_pr`], sin cambios.
 //! 4. `en-revision` -> `terminada` por el punto unico de escritura, con el
 //!    `ROADMAP.md` y el `## Duracion` de la tarea en el mismo commit (F8-7:
 //!    la estimacion guardada frente al real, con los commits de `develop`
@@ -52,7 +61,7 @@ use crate::i18n::catalogo::terminar as txt;
 use crate::metricas::fuente::fila_de_tarea;
 use crate::metricas::resumen::Resumen;
 use crate::plataforma::{Plataforma, PrAbierto, Rol, puertas};
-use crate::revision;
+use crate::revision::{self, Modo};
 
 /// Nombre de la orden y de la operacion de la rama de estado.
 pub const NOMBRE: &str = ciclo::TERMINAR;
@@ -100,26 +109,51 @@ fn resumen_de(vista: &dyn estado::Estado, op: &Terminar, id: &str) -> Option<Res
     Some(Resumen::de(&fila))
 }
 
-fn paso(e: &revision::Entorno<'_>, id: &str) -> Result<(Informe, Option<Resumen>), Informe> {
-    let (g, dir) = (e.base.git, e.base.dir);
-    // 1. Lo de ahora del remoto y el cierre en seco.
-    let principal = git::traer(g, dir, NOMBRE)?;
-    let vista = estado::leer(g, dir)?;
-    let quien = (e.base.quien)()?;
-    let op = Terminar::nueva(id, &quien, e.base.ahora);
-    let cambios = op.aplicar(&vista).map_err(|f| {
+/// Como arreglar un rechazo de la Regla 4D de `finish` con la base en
+/// `modo` (TASK-209c, criterio 2): en `Ci`, relanzar `review` lee el check y
+/// guarda su informe; en `Local` no hay check: se guarda la revision local
+/// con [`revision::OPCION_INFORME`].
+fn arreglo_4d(modo: Modo, id: &str) -> String {
+    match modo {
+        Modo::Local => format!("tc2 review {id} {} <dir>", revision::OPCION_INFORME),
+        Modo::Ci { .. } => format!("tc2 review {id}"),
+    }
+}
+
+/// [`Terminar`] en seco sobre `vista`: sus cambios o su rechazo como de
+/// `finish`, con quien lleva la tarea y, si es de la Regla 4D, el
+/// [`arreglo_4d`] de `modo`.
+fn en_seco(
+    op: &Terminar,
+    vista: &dyn estado::Estado,
+    id: &str,
+    modo: Modo,
+) -> Result<Vec<estado::Cambio>, Informe> {
+    op.aplicar(vista).map_err(|f| {
         let i = estado::con_dueno(f.informe(NOMBRE), op.dueno().login());
-        // Sin la Regla 4D en el ultimo informe, relanzar `review` lo guarda.
         let regla_4d = matches!(
             i.valor("motivo"),
             Some(ciclo::REGLA_4D_SIN_INFORME | ciclo::REGLA_4D_SIN_SECCION)
         );
         if regla_4d {
-            i.con("arreglo", format!("tc2 review {id}"))
+            i.con("arreglo", arreglo_4d(modo, id))
         } else {
             i
         }
-    })?;
+    })
+}
+
+fn paso(e: &revision::Entorno<'_>, id: &str) -> Result<(Informe, Option<Resumen>), Informe> {
+    let (g, dir) = (e.base.git, e.base.dir);
+    // 1. Lo de ahora del remoto, el modo de la base (una vez; si no se lee,
+    // el suelo `Ci`, que solo cambia el `arreglo=` y despues para en
+    // `puertas-sin-origen`) y el cierre en seco.
+    let principal = git::traer(g, dir, NOMBRE)?;
+    let modo = revision::modo(&config::de_base(g, &principal)).unwrap_or(Modo::Ci { origen: None });
+    let vista = estado::leer(g, dir)?;
+    let quien = (e.base.quien)()?;
+    let mut op = Terminar::nueva(id, &quien, e.base.ahora).con_modo(modo);
+    let cambios = en_seco(&op, &vista, id, modo)?;
     // 2 y 3. Si falta terminarla, el merge (o el que ya estaba hecho).
     let mut claves: Vec<(&str, String)> = Vec::new();
     if !cambios.is_empty() {
@@ -128,10 +162,20 @@ fn paso(e: &revision::Entorno<'_>, id: &str) -> Result<(Informe, Option<Resumen>
         let de_la_rama = if base == MAIN {
             hotfix::integrar(e, &principal, &t, &rama)?
         } else {
-            let pr = integrar(e, &principal, id, (&rama, &base))?;
-            pr.map(|p| ("pr", p.numero.to_string()))
-                .into_iter()
-                .collect()
+            match integrar(e, &principal, id, (&rama, &base), modo)? {
+                Integrado::Pr(pr) => pr
+                    .map(|p| ("pr", p.numero.to_string()))
+                    .into_iter()
+                    .collect(),
+                // TASK-209c: la Regla 4D, otra vez en seco, en el informe del
+                // commit que se mergeo.
+                Integrado::Commit(sha) => {
+                    op = op.con_merge(&sha);
+                    en_seco(&op, &vista, id, modo)
+                        .map_err(|i| i.con("rama", rama.as_str()).con("commit", sha.as_str()))?;
+                    Vec::new()
+                }
+            }
         };
         claves.push(("rama", rama));
         claves.extend(de_la_rama);
@@ -174,10 +218,114 @@ fn paso(e: &revision::Entorno<'_>, id: &str) -> Result<(Informe, Option<Resumen>
     Ok((i, resumen))
 }
 
+/// Lo que deja [`integrar`] segun el modo de la base.
+enum Integrado {
+    /// `Ci`: el PR mergeado, o `None` si el merge ya estaba hecho.
+    Pr(Option<PrAbierto>),
+    /// `Local`: el commit de la rama que la persona mergeo.
+    Commit(String),
+}
+
+/// La rama de la tarea `id` en su base segun `modo`: en `Ci`, el merge de
+/// [`integrar_con_puertas`]; en `Local`, el que ya hizo la persona
+/// ([`mergeado_sin_puertas`], TASK-209c).
+fn integrar(
+    e: &revision::Entorno<'_>,
+    principal: &Path,
+    id: &str,
+    ramas: (&str, &str),
+    modo: Modo,
+) -> Result<Integrado, Informe> {
+    match modo {
+        Modo::Ci { .. } => integrar_con_puertas(e, principal, id, ramas).map(Integrado::Pr),
+        Modo::Local => mergeado_sin_puertas(e, principal, id, ramas).map(Integrado::Commit),
+    }
+}
+
+/// Un rechazo de `finish` de la tarea `id` con su `motivo`, el diagnostico
+/// `texto` con `rama` y `base`, y `rama=` en la linea.
+fn rechazo_de_rama(
+    (motivo, texto): (&str, &'static crate::i18n::Texto),
+    id: &str,
+    (rama, base): (&str, &str),
+) -> Informe {
+    Fallo::de_tarea(
+        motivo,
+        Mensaje::nuevo(texto).con("rama", rama).con("base", base),
+        id,
+    )
+    .informe(NOMBRE)
+    .con("rama", rama)
+}
+
+/// En modo sin puertas (TASK-209c, criterio 1) la persona mergea y `finish`
+/// solo lo comprueba. Primero, sin conectar: el commit de `origin/<rama>`
+/// esta en `origin/<base>` por un merge suyo (el de primer padre cuyo
+/// segundo padre es el, [`git::merge_con_segundo_padre`]), y se devuelve.
+/// Si esta pero no por un merge suyo (la rama no tiene commits propios o
+/// entro sin merge commit), `rechazada motivo=sin-merge-de-la-rama
+/// commit=<sha>`; sin `origin/<rama>` (borrada tras el merge), `rechazada
+/// motivo=rama-sin-origen`. Sin mergear: con un PR de la rama contra `base`
+/// abierto, `esperando pr=<n>`; sin el (tampoco se ve un squash o un
+/// rebase), `rechazada motivo=rama-sin-mergear`. Nunca el modelo de puertas.
+fn mergeado_sin_puertas(
+    e: &revision::Entorno<'_>,
+    principal: &Path,
+    id: &str,
+    (rama, base): (&str, &str),
+) -> Result<String, Informe> {
+    let g = e.base.git;
+    let con_rama = |i: Informe| i.con("rama", rama);
+    let remota = format!("refs/remotes/{}", git::en_origin(rama));
+    let Some(head) = git::commit_de(g, principal, NOMBRE, &remota)? else {
+        return Err(
+            rechazo_de_rama(("rama-sin-origen", &txt::RAMA_SIN_ORIGEN), id, (rama, base))
+                .con("arreglo", format!("git push origin {rama}")),
+        );
+    };
+    let en_base = git::en_origin(base);
+    if git::es_ancestro(g, principal, NOMBRE, &head, &en_base)? {
+        if git::merge_con_segundo_padre(g, principal, NOMBRE, &en_base, &head)?.is_some() {
+            return Ok(head);
+        }
+        return Err(rechazo_de_rama(
+            ("sin-merge-de-la-rama", &txt::SIN_MERGE_DE_LA_RAMA),
+            id,
+            (rama, base),
+        )
+        .con("commit", head));
+    }
+    let p = (e.conectar)().map_err(con_rama)?;
+    let abierto = p
+        .prs_abiertos(Rol::Persona)
+        .map_err(con_rama)?
+        .into_iter()
+        .find(|x| x.rama == rama && x.base == base);
+    match abierto {
+        Some(pr) => {
+            let n = pr.numero.to_string();
+            Err(Informe::nuevo(NOMBRE, Resultado::Esperando)
+                .con("rama", rama)
+                .con("pr", n.as_str())
+                .diagnostico(
+                    Mensaje::nuevo(&txt::ESPERANDO_MERGE_SIN_PUERTAS)
+                        .con("id", id)
+                        .con("rama", rama)
+                        .con("pr", n.as_str()),
+                ))
+        }
+        None => Err(rechazo_de_rama(
+            ("rama-sin-mergear", &txt::RAMA_SIN_MERGEAR),
+            id,
+            (rama, base),
+        )),
+    }
+}
+
 /// El merge del PR de la tarea `id`: el de [`integrar_pr`] con la rama
 /// «sin PR» de `finish`: si la rama ya esta en `origin/<base>`, el merge ya
 /// esta hecho (`Ok(None)`); si no, `rechazada motivo=sin-pr`.
-fn integrar(
+fn integrar_con_puertas(
     e: &revision::Entorno<'_>,
     principal: &Path,
     id: &str,
````

## Excluido del diff (10 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-209c/tarea.md                                                                        | 47 -----------------------------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-209c/planificacion/brainstorm/peticion-brainstorm-arquitectura-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-209c/planificacion/brainstorm/peticion-brainstorm-riesgos-1.md      |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-209c/planificacion/brainstorm/peticion-brainstorm-testing-1.md      |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-209c/planificacion/brainstorm/peticion-unificador-1.md              |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-209c/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md   |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-209c/planificacion/brainstorm/salida-brainstorm-riesgos-1.md        |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-209c/planificacion/brainstorm/salida-brainstorm-testing-1.md        |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-209c/planificacion/plan-final.md                                    |  0
 tareas/02-en-curso/TASK-209c/tarea.md                                                                         | 69 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 10 files changed, 69 insertions(+), 47 deletions(-)
````

## Tests del diff (2 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/comun/terminar.rs" ":(literal)crates/tc2/tests/terminar.rs"
````

````
crates/tc2/tests/comun/terminar.rs |  16 +++++++++++++-
 crates/tc2/tests/terminar.rs       | 188 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++------------
 2 files changed, 189 insertions(+), 15 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `paso` (crates/tc2/src/terminar/mod.rs:146) ~ `paso` (.github/scripts/primera-tarea.sh:147), `Paso` (crates/tc2/src/auto/fase.rs:48), `paso` (crates/tc2/src/auto/mod.rs:173) y 13 mas
- `Integrado` (crates/tc2/src/terminar/mod.rs:222) ~ `integrada` (crates/tc2/src/lote/informe.rs:332)
- `integrar` (crates/tc2/src/terminar/mod.rs:232) ~ `integrar` (crates/tc2/src/lote/mod.rs:943), `integrar` (crates/tc2/src/terminar/hotfix.rs:36)
- `rechazo_de_rama` (crates/tc2/src/terminar/mod.rs:247) ~ `rechazo_de_toma` (crates/tc2/src/toma/mod.rs:103)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `integrar_con_puertas` (crates/tc2/src/terminar/mod.rs:328) ~ `integrar` (crates/tc2/src/terminar/mod.rs:180): 100 %

