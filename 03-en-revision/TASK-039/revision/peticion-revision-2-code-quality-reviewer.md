# Peticion de revision — TASK-039 (ronda 2)

- Tarea: TASK-039 — F4-4 Orquestador del modo automatico
- Rama revisada: feature/task-039-f4-4-orquestador-del-modo-automatico
- Rama base: develop
- Commit revisado (HEAD): 20ef02c15ac5d742dc7cb37e908e2d0098ed878c
- Fecha: 2026-11-30
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-039 (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde 40453e1d6cad54901001ab11c3ea60ae687dc4e7 (el commit revisado en la ronda anterior)
- Alcance: verificacion acotada al diff de las correcciones (motivo: la ronda anterior pidio cambios (10 hallazgo(s)))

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

- tareas/03-en-revision/TASK-039/tarea.md
- tareas/03-en-revision/TASK-039/planificacion/
- crates/tc2/src/auto/fase.rs
- crates/tc2/src/auto/mod.rs
- crates/tc2/src/hallazgos/orden.rs
- crates/tc2/src/hallazgos/ronda.rs
- crates/tc2/tests/auto.rs

## Hallazgos de la ronda 1 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

Tus 2 hallazgo(s) MENOR de la ronda 1 no estan en la tabla: los comprueba quien coordina. No los revises de nuevo, ni el resto de la rama.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/auto/mod.rs:332 | informe-revision-1-code-quality-reviewer.md |

## Commits a revisar (git log 40453e1d6cad54901001ab11c3ea60ae687dc4e7..HEAD)

````
20ef02c1 docs(TASK-039): estado de los hallazgos de la ronda 1
e4dd026f fix(TASK-039): correcciones de la ronda 1 de revision
88bde45f chore(TASK-039): peticion de revision ronda 1
````

## Diff desde la ronda anterior (git diff 40453e1d6cad54901001ab11c3ea60ae687dc4e7..HEAD)

````diff
diff --git a/crates/tc2/src/auto/fase.rs b/crates/tc2/src/auto/fase.rs
index 432f22d4..fcc31f1c 100644
--- a/crates/tc2/src/auto/fase.rs
+++ b/crates/tc2/src/auto/fase.rs
@@ -71,7 +71,8 @@ pub struct Observado<'a> {
     /// Lo que se perderia al dejarlo ([`crate::git::worktree_publicado`]):
     /// `cambios-sin-guardar`, `sin-rama` o `sin-publicar`.
     pub worktree: Option<&'static str>,
-    /// La rama cambia algun fichero frente a `develop`.
+    /// La rama cambia algun fichero frente a su base
+    /// ([`crate::git::base_de_rama`]).
     pub con_commits: bool,
 }
 
diff --git a/crates/tc2/src/auto/mod.rs b/crates/tc2/src/auto/mod.rs
index 2fa37eb0..7d9229e6 100644
--- a/crates/tc2/src/auto/mod.rs
+++ b/crates/tc2/src/auto/mod.rs
@@ -25,7 +25,8 @@
 //! Quien llama (la skill `auto` del plugin, o un doble en los tests) repite
 //! `tc2 auto` mientras la linea diga `accion=continuar`, lanzando el agente
 //! que diga `delegar=`. El fin del trabajo delegado se deduce de los hechos
-//! (D2): commits en la rama frente a `develop`; un worktree con cambios sin
+//! (D2): commits en la rama frente a su base ([`git::base_de_rama`]:
+//! `develop`, o `main` para `hotfix/*`); un worktree con cambios sin
 //! guardar para (`worktree-sucio`), nunca se hace `git add` (RF-23). Un
 //! fallo del entorno (git, red, plataforma) para con
 //! `motivo=entorno-no-responde` sin gastar ronda. El lote (F4-7) reutiliza
@@ -180,17 +181,21 @@ fn paso(e: &revision::Entorno<'_>, id: &str) -> Result<Informe, Informe> {
         .flatten()
         .is_some_and(|plan| !crate::plan::aprobar::es_esqueleto(&plan, &t, &rutas));
     let con_worktree = principal.join(git::CARPETA_WORKTREES).join(id).exists();
-    let (worktree, ficheros) = if con_worktree {
+    // Sin los ficheros de la rama no se sabe si hay commits ni el carril
+    // minimo: un fallo de git para (falla cerrado), no se lee como «sin
+    // cambios».
+    let de_estado = fase::fase_de(Paso::Parar(""), &t.estado);
+    let (worktree, ficheros): (_, Vec<String>) = if con_worktree {
         (
             git::worktree_publicado(g, &principal, NOMBRE, id)?,
-            git::ficheros_de_rama(g, &principal, NOMBRE, config::BASE, &rama).ok(),
+            git::ficheros_de_rama(g, &principal, NOMBRE, git::base_de_rama(&rama), &rama)
+                .map_err(|i| fallo(de_estado, i))?
+                .into_iter()
+                .collect(),
         )
     } else {
-        (None, None)
+        (None, Vec::new())
     };
-    let ficheros: Vec<String> = ficheros
-        .map(|f| f.into_iter().collect())
-        .unwrap_or_default();
     // 3. Carril y modo: los de la configuracion antes de `plan`; despues,
     // los congelados (falla cerrado si faltan).
     let declarado_por_tipo = Carril::declarado(&t.tipo);
@@ -199,7 +204,12 @@ fn paso(e: &revision::Entorno<'_>, id: &str) -> Result<Informe, Informe> {
     } else {
         fase::congelado(&t, &cuerpo)
     };
-    let minimo = carril::minimo(&ficheros, &config).ok().map(|(c, _)| c);
+    // Sin ficheros no hay minimo; otro error (una ruta con `..`) para.
+    let minimo = match carril::minimo(&ficheros, &config) {
+        Ok((c, _)) => Some(c),
+        Err("sin-ficheros") => None,
+        Err(motivo) => return Ok(linea(de_estado, (Accion::Detener, motivo), None)),
+    };
     let carriles = congelado.ok().and_then(|(declarado, _)| {
         let efectivo = carril::efectivo(declarado, minimo.unwrap_or(declarado));
         let base = git::base_de_rama(&rama).trim_start_matches("origin/");
@@ -233,8 +243,7 @@ fn paso(e: &revision::Entorno<'_>, id: &str) -> Result<Informe, Informe> {
     let Some(c) = carriles else {
         return Ok(linea(f, (Accion::Detener, "sin-fila"), None));
     };
-    let tope = u32::from(config.tope_rondas)
-        .saturating_add(crate::hallazgos::ronda::rondas_extra(&cuerpo));
+    let tope = crate::hallazgos::ronda::tope_efectivo(&config, Some(&cuerpo));
     let situacion = |ronda: u32| Situacion {
         declarado,
         efectivo: c.efectivo,
@@ -328,28 +337,7 @@ impl Ctx<'_> {
         }
         let ronda: u32 = r.valor("ronda").and_then(|n| n.parse().ok()).unwrap_or(0);
         let ria = r.valor(revision::REVISION_IA).unwrap_or("sin-leer");
-        let rev = Fase::Review;
-        let decision = match (ria, r.valor("hallazgos")) {
-            ("sin-revisor", _) => Err((rev, (Accion::Detener, "sin-revisor"))),
-            ("pendiente", _) => Err((rev, (Accion::Continuar, "revision-ia-pendiente"))),
-            // PR listo: la puerta `merge-pr` de la persona.
-            ("ok" | "fallo", Some("verde")) => {
-                Err((Fase::MergePr, (self.decide)(Fase::MergePr, ronda)))
-            }
-            ("ok" | "fallo", Some("rojo")) => match (self.decide)(rev, ronda + 1) {
-                (Accion::Continuar, _) => Ok(Delegado::Correccion),
-                otra => Err((rev, otra)),
-            },
-            // El revisor ya dice que se paso del tope: la misma parada.
-            ("ok" | "fallo", Some("tope")) => {
-                Err((rev, (self.decide)(rev, self.tope.saturating_add(1))))
-            }
-            ("ok" | "fallo", Some("incompleta")) => {
-                Err((rev, (Accion::Detener, "hallazgos-incompleta")))
-            }
-            ("ok" | "fallo", _) => Err((rev, (Accion::Detener, "hallazgos-sin-leer"))),
-            _ => Err((rev, (Accion::Detener, "revision-ia-sin-leer"))),
-        };
+        let decision = tras_review((ria, r.valor("hallazgos")), ronda, self.tope, self.decide);
         let mut i = match decision {
             Ok(d) => {
                 let mut i = self.delegar(d, &[]);
@@ -376,6 +364,41 @@ impl Ctx<'_> {
     }
 }
 
+/// Lo que sale de [`tras_review`]: la correccion que se delega, o la fase y
+/// la decision de la parada (o de la espera, con `continuar`).
+type TrasReview = Result<Delegado, (Fase, (Accion, &'static str))>;
+
+/// Lo que toca tras `review` con `revision-ia` (`ria`) y el dictamen de
+/// los hallazgos de la ronda `ronda` (pura). `decide` es [`carril::accion`]
+/// con la situacion de la tarea en la ronda dada; `tope`, el de la tarea.
+/// `sin-revisor` y lo que no se pudo leer paran: nunca son verde.
+fn tras_review(
+    (ria, hallazgos): (&str, Option<&str>),
+    ronda: u32,
+    tope: u32,
+    decide: &dyn Fn(Fase, u32) -> (Accion, &'static str),
+) -> TrasReview {
+    let rev = Fase::Review;
+    match (ria, hallazgos) {
+        ("sin-revisor", _) => Err((rev, (Accion::Detener, "sin-revisor"))),
+        ("pendiente", _) => Err((rev, (Accion::Continuar, "revision-ia-pendiente"))),
+        // PR listo: la puerta `merge-pr` de la persona.
+        ("ok" | "fallo", Some("verde")) => Err((Fase::MergePr, decide(Fase::MergePr, ronda))),
+        // La correccion entra en la ronda siguiente: `accion` mira su tope.
+        ("ok" | "fallo", Some("rojo")) => match decide(rev, ronda.saturating_add(1)) {
+            (Accion::Continuar, _) => Ok(Delegado::Correccion),
+            otra => Err((rev, otra)),
+        },
+        // El revisor ya dice que se paso del tope: la misma parada.
+        ("ok" | "fallo", Some("tope")) => Err((rev, decide(rev, tope.saturating_add(1)))),
+        ("ok" | "fallo", Some("incompleta")) => {
+            Err((rev, (Accion::Detener, "hallazgos-incompleta")))
+        }
+        ("ok" | "fallo", _) => Err((rev, (Accion::Detener, "hallazgos-sin-leer"))),
+        _ => Err((rev, (Accion::Detener, "revision-ia-sin-leer"))),
+    }
+}
+
 #[cfg(test)]
 mod tests {
     use super::*;
@@ -424,4 +447,94 @@ mod tests {
         );
         assert_eq!(f.valor("motivo"), Some("dependencias-pendientes"));
     }
+
+    /// IMP-1 (calidad), MEN-1 y MEN-2 (rust) de la ronda 1: la tabla de
+    /// [`tras_review`], `revision-ia` x hallazgos x ronda x tope. El rojo
+    /// entra en la ronda siguiente (frontera `ronda + 1` frente al tope) y
+    /// consulta `accion`; `incompleta`, `sin-revisor` y lo que no se pudo
+    /// leer paran, nunca son verde.
+    #[test]
+    fn tabla_tras_review() {
+        use crate::config::ModoFlujo;
+        let p = carril::politica(
+            Carril::Fix,
+            "fix",
+            ("develop", "fix/x"),
+            &config::Config::suelo(),
+        );
+        assert!(p.is_ok(), "{p:?}");
+        let Ok(politica) = p else {
+            return;
+        };
+        let politica = &politica;
+        let tope = 2;
+        let con_modo = |modo: ModoFlujo| {
+            move |fase: Fase, ronda: u32| {
+                let s = Situacion {
+                    declarado: Carril::Fix,
+                    efectivo: Carril::Fix,
+                    ronda,
+                    tope,
+                };
+                carril::accion(fase, &s, politica, modo)
+            }
+        };
+        let auto = con_modo(ModoFlujo::Automatico);
+        let t = |ria: &str, h: Option<&str>, ronda: u32| tras_review((ria, h), ronda, tope, &auto);
+        let rev = Fase::Review;
+        let para = |f: Fase, a: Accion, m: &'static str| -> TrasReview { Err((f, (a, m))) };
+        // Espera del check y guardas de `revision-ia`.
+        assert_eq!(
+            t("pendiente", None, 0),
+            para(rev, Accion::Continuar, "revision-ia-pendiente")
+        );
+        assert_eq!(
+            t("sin-revisor", Some("verde"), 1),
+            para(rev, Accion::Detener, "sin-revisor")
+        );
+        for ria in ["sin-leer", "otro"] {
+            assert_eq!(
+                t(ria, Some("verde"), 1),
+                para(rev, Accion::Detener, "revision-ia-sin-leer")
+            );
+        }
+        for ria in ["ok", "fallo"] {
+            assert_eq!(
+                t(ria, Some("verde"), 1),
+                para(Fase::MergePr, Accion::Detener, "merge-pr")
+            );
+            // Rojo en la ronda 1 de 2: la correccion (ronda 2) cabe.
+            assert_eq!(t(ria, Some("rojo"), 1), Ok(Delegado::Correccion));
+            // Rojo en la ronda 2 de 2: la correccion seria la 3, sobre el tope.
+            assert_eq!(
+                t(ria, Some("rojo"), tope),
+                para(rev, Accion::Preguntar, "tope-de-rondas")
+            );
+            assert_eq!(
+                t(ria, Some("tope"), 1),
+                para(rev, Accion::Preguntar, "tope-de-rondas")
+            );
+            assert_eq!(
+                t(ria, Some("incompleta"), 1),
+                para(rev, Accion::Detener, "hallazgos-incompleta")
+            );
+            for h in [None, Some("raro")] {
+                assert_eq!(
+                    t(ria, h, 1),
+                    para(rev, Accion::Detener, "hallazgos-sin-leer")
+                );
+            }
+        }
+        // El rojo consulta `accion`: fuera de `automatico` no delega.
+        let manual = con_modo(ModoFlujo::Manual);
+        assert_eq!(
+            tras_review(("fallo", Some("rojo")), 1, tope, &manual),
+            para(rev, Accion::Detener, "modo-manual")
+        );
+        let semi = con_modo(ModoFlujo::Semiautomatico);
+        assert_eq!(
+            tras_review(("fallo", Some("rojo")), 1, tope, &semi),
+            para(rev, Accion::Preguntar, "modo-semiautomatico")
+        );
+    }
 }
diff --git a/crates/tc2/src/hallazgos/orden.rs b/crates/tc2/src/hallazgos/orden.rs
index f12b586e..ae3bc70e 100644
--- a/crates/tc2/src/hallazgos/orden.rs
+++ b/crates/tc2/src/hallazgos/orden.rs
@@ -500,15 +500,19 @@ fn rutas_nul(p: &Path) -> Result<Vec<String>, Informe> {
         .collect())
 }
 
-/// Las rondas extra de la tarea `id` en la rama de estado, o el aviso.
-fn extra_de_tarea(g: &crate::git::Git, dir: &Path, id: &str) -> Result<u32, String> {
+/// El cuerpo de la tarea `id` en la rama de estado, o el aviso.
+fn cuerpo_de_tarea(
+    g: &crate::git::Git,
+    dir: &Path,
+    id: &str,
+) -> Result<crate::tarea::Cuerpo, String> {
     let v = crate::estado::leer(g, dir)
         .map_err(|i| format!("tarea-no-leida:{}", i.valor("motivo").unwrap_or("estado")))?;
     let (_, cuerpo) = crate::estado::tarea_de(&v, id).map_err(|f| match f {
         crate::estado::Fallo::Rechazada { motivo, .. } => format!("tarea-no-leida:{motivo}"),
         crate::estado::Fallo::Error(_) => "tarea-no-leida:error".to_owned(),
     })?;
-    Ok(super::ronda::rondas_extra(&cuerpo))
+    Ok(cuerpo)
 }
 
 /// `ronda --check-runs <json>... [--anotaciones <json>]... --rutas <nul>
@@ -540,13 +544,13 @@ fn ronda(a: &[String]) -> Result<Informe, Informe> {
     let dir = carpeta_actual()?;
     let g = crate::git::Git::nuevo();
     let (origen, config, mut avisos) = origen_y_config(origen, &g, &dir);
-    let mut tope = u32::from(config.tope_rondas);
-    if let Some(id) = &tarea {
-        match extra_de_tarea(&g, &dir, id) {
-            Ok(n) => tope = tope.saturating_add(n),
-            Err(aviso) => avisos.push(aviso),
-        }
-    }
+    let cuerpo = match &tarea {
+        Some(id) => cuerpo_de_tarea(&g, &dir, id)
+            .map_err(|aviso| avisos.push(aviso))
+            .ok(),
+        None => None,
+    };
+    let tope = super::ronda::tope_efectivo(&config, cuerpo.as_ref());
     let commits = leer_checks(&checks)?;
     let eleccion = origen
         .map(|o| super::ronda::elegir(commits, o))
diff --git a/crates/tc2/src/hallazgos/ronda.rs b/crates/tc2/src/hallazgos/ronda.rs
index ee6af385..2e4f31a6 100644
--- a/crates/tc2/src/hallazgos/ronda.rs
+++ b/crates/tc2/src/hallazgos/ronda.rs
@@ -352,6 +352,12 @@ pub fn rondas_extra(cuerpo: &crate::tarea::Cuerpo) -> u32 {
     u32::try_from(n).unwrap_or(u32::MAX)
 }
 
+/// El tope de rondas de una tarea: `tope_rondas` de la configuracion mas
+/// sus [`rondas_extra`] (sin tarea, el de la configuracion).
+pub fn tope_efectivo(config: &crate::config::Config, cuerpo: Option<&crate::tarea::Cuerpo>) -> u32 {
+    u32::from(config.tope_rondas).saturating_add(cuerpo.map_or(0, rondas_extra))
+}
+
 /// Elementos de lista de primer nivel con texto, fuera de los bloques de
 /// codigo.
 fn elementos_de_lista(texto: &str) -> usize {
````

## Excluido del diff (11 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff 40453e1d6cad54901001ab11c3ea60ae687dc4e7..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{02-en-curso => 03-en-revision}/TASK-039/planificacion/brainstorm/peticion-brainstorm-arquitectura-1.md |    0
 tareas/{02-en-curso => 03-en-revision}/TASK-039/planificacion/brainstorm/peticion-brainstorm-riesgos-1.md      |    0
 tareas/{02-en-curso => 03-en-revision}/TASK-039/planificacion/brainstorm/peticion-unificador-1.md              |    0
 tareas/{02-en-curso => 03-en-revision}/TASK-039/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md   |    0
 tareas/{02-en-curso => 03-en-revision}/TASK-039/planificacion/brainstorm/salida-brainstorm-riesgos-1.md        |    0
 tareas/{02-en-curso => 03-en-revision}/TASK-039/planificacion/plan-final.md                                    |    0
 tareas/03-en-revision/TASK-039/revision/informe-revision-1-code-quality-reviewer.md                            |   55 +++
 tareas/03-en-revision/TASK-039/revision/informe-revision-1-rust-wasm-reviewer.md                               |   67 +++
 tareas/03-en-revision/TASK-039/revision/peticion-revision-1-code-quality-reviewer.md                           |  224 +++++++++
 tareas/03-en-revision/TASK-039/revision/peticion-revision-1-rust-wasm-reviewer.md                              | 1984 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/{02-en-curso => 03-en-revision}/TASK-039/tarea.md                                                       |   15 +-
 11 files changed, 2343 insertions(+), 2 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff 40453e1d6cad54901001ab11c3ea60ae687dc4e7..HEAD -- ":(literal)crates/tc2/tests/auto.rs"
````

````
crates/tc2/tests/auto.rs | 57 +++++++++++++++++++++++++++++++++++++++++++++++++++++++--
 1 file changed, 55 insertions(+), 2 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

