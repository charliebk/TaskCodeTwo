# Peticion de revision — TASK-208 (ronda 1)

- Tarea: TASK-208 — el lote se repite sin fin si una correccion no deja commit
- Rama revisada: fix/task-208-el-lote-se-repite-sin-fin-si-una-correcc
- Rama base: develop
- Commit revisado (HEAD): 84bbc8c34f4a07c81037c2905e6eb569ca15fc86
- Fecha: 2026-12-17
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-208 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-208/tarea.md
- tareas/03-en-revision/TASK-208/planificacion/
- crates/tc2/src/lote/diario.rs
- crates/tc2/src/lote/mod.rs
- crates/tc2/src/lote/paso.rs
- crates/tc2/tests/lote.rs

## Commits a revisar (git log develop..HEAD)

````
84bbc8c3 docs(TASK-208): resultado y autorrevision
8d187ca1 test(TASK-208): correccion sin commit aparta y sigue; con commit no aparta
2158dd19 fix(TASK-208): el lote aparta la tarea si una correccion no deja commit
f632d746 chore(TASK-208): tarea en curso
````

## Diff de tu dominio (4 fichero(s) de 4; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/lote/diario.rs b/crates/tc2/src/lote/diario.rs
index 5a9967bf..fa155707 100644
--- a/crates/tc2/src/lote/diario.rs
+++ b/crates/tc2/src/lote/diario.rs
@@ -1,6 +1,7 @@
 //! Diario `lotes/<nombre>.yml` de un lote en la rama de estado (ADR F1-16,
 //! decision 12; F4-7 escribe `lanzado`, `empezada`, `integrada`, `parada`
-//! y `pr-final`, y F4-8 `apartada`, `reanudado` y `presupuesto`). Se escribe por el punto unico de escritura
+//! y `pr-final`, F4-8 `apartada`, `reanudado` y `presupuesto`, y TASK-208
+//! `correccion`). Se escribe por el punto unico de escritura
 //! ([`crate::estado::transaccion`]) con su CAS: un segundo lanzamiento con
 //! el mismo nombre y otras tareas se rechaza.
 //!
@@ -32,14 +33,16 @@ pub struct Evento {
     /// `lanzado` (con el presupuesto, si se pidio), `empezada`, `integrada`
     /// (tambien la reconciliada, con `motivo: reconciliada`), `parada`,
     /// `reanudado`, `apartada`, `presupuesto` (una ampliacion con
-    /// `--reanudar`, TASK-087d) o `pr-final`.
+    /// `--reanudar`, TASK-087d), `pr-final` o `correccion` (una correccion
+    /// delegada, TASK-208).
     pub evento: String,
     /// Instante ISO.
     pub fecha: String,
     /// La tarea, si es de una.
     #[serde(default, skip_serializing_if = "Option::is_none")]
     pub id: Option<String>,
-    /// El head revisado que se integro (`integrada`).
+    /// El head revisado que se integro (`integrada`) o sobre el que se
+    /// delego la correccion (`correccion`).
     #[serde(default, skip_serializing_if = "Option::is_none")]
     pub sha: Option<String>,
     /// El PR (`integrada`, `pr-final`).
@@ -197,6 +200,12 @@ impl Diario {
         Self::ids(&self.apartadas())
     }
 
+    /// Las correcciones delegadas segun el diario, con el sha revisado, en
+    /// orden (TASK-208).
+    pub fn correcciones(&self) -> Vec<(&str, &str)> {
+        self.de_clase(CORRECCION, |e| e.sha.as_deref())
+    }
+
     /// El PR final, si se abrio.
     pub fn pr_final(&self) -> Option<u64> {
         self.eventos
@@ -272,6 +281,10 @@ pub const PR_FINAL: &str = "pr-final";
 /// Evento de un presupuesto cambiado al reanudar (`--reanudar` con
 /// `--presupuesto-*`, TASK-087d), con las cifras nuevas.
 pub const PRESUPUESTO: &str = "presupuesto";
+/// Evento de una correccion delegada sobre el head revisado `sha`
+/// (TASK-208): si `auto` vuelve a pedirla sobre ese mismo sha, el agente no
+/// dejo commit y la tarea se aparta con `correccion-sin-commit`.
+pub const CORRECCION: &str = "correccion";
 
 /// Si `evento` es `parada` o `reanudado`: las dos clases que se comparan
 /// entre si (la ultima decide si el lote esta parado).
@@ -480,10 +493,16 @@ mod tests {
         e.sha = Some("b".repeat(40));
         e.pr = Some(12);
         d.eventos.push(e);
+        // TASK-208: una `correccion` con su sha va y vuelve, y no es una
+        // integrada.
+        let mut c = Evento::nuevo(CORRECCION, 30).de("TASK-001");
+        c.sha = Some("c".repeat(40));
+        d.eventos.insert(1, c);
         let texto = d.texto();
         assert!(texto.contains("\n  - {\"evento\":\"integrada\""), "{texto}");
         assert_eq!(Diario::de_texto(&texto), Some(d.clone()));
         assert_eq!(d.integradas(), [("TASK-001", "b".repeat(40).as_str())]);
+        assert_eq!(d.correcciones(), [("TASK-001", "c".repeat(40).as_str())]);
         assert_eq!(Diario::de_texto("nombre: [\n"), None);
     }
 
diff --git a/crates/tc2/src/lote/mod.rs b/crates/tc2/src/lote/mod.rs
index ad79ee4a..2ed1fa63 100644
--- a/crates/tc2/src/lote/mod.rs
+++ b/crates/tc2/src/lote/mod.rs
@@ -26,7 +26,10 @@
 //!   revisado, tras comprobar que la rama en `origin` sigue en el); una
 //!   parada de la tarea ([`paso::efecto`], D6 de TASK-087) la aparta con sus
 //!   dependientes (`apartar`, una transaccion) y el lote sigue; cualquier
-//!   otra **para el lote** y anota `parada`;
+//!   otra **para el lote** y anota `parada`. Cada `delegar=correccion` se
+//!   anota en el diario (`correccion`, con el sha revisado); si `auto` la
+//!   vuelve a pedir sobre ese sha (o sin sha), el agente no dejo commit y
+//!   la tarea se aparta con `correccion-sin-commit` (TASK-208);
 //! - `final`: con todas integradas o apartadas (y alguna integrada), el PR
 //!   de `lote/<nombre>` contra `develop` (`pr-final`), con el informe del
 //!   lote ([`informe::informe`], TASK-087e) como cuerpo; sin ninguna
@@ -902,10 +905,36 @@ impl<'a> Lote<'a> {
         ))
     }
 
-    /// Un paso de `auto` sobre `id` y lo que toca con su linea.
+    /// Un paso de `auto` sobre `id` y lo que toca con su linea. TASK-208:
+    /// una correccion que `auto` vuelve a pedir sobre el sha de la ultima
+    /// delegada (o sin sha) es una parada `correccion-sin-commit`, que
+    /// [`Self::apartar_o_parar`] aparta; si no, la correccion se anota en el
+    /// diario (`correccion`, con el sha) antes de pasar la linea.
     fn tarea(&self, id: &str) -> Result<Informe, Informe> {
         let a = crate::auto::auto_con(self.e, id, true);
-        match paso::tras_auto(&a) {
+        let correcciones = self
+            .diario
+            .as_ref()
+            .map(Diario::correcciones)
+            .unwrap_or_default();
+        let previa = correcciones
+            .iter()
+            .rev()
+            .find(|(t, _)| *t == id)
+            .map(|(_, sha)| *sha);
+        let tras = if paso::correccion_sin_commit(&a, previa) {
+            TrasAuto::Parar(paso::CORRECCION_SIN_COMMIT.to_owned())
+        } else {
+            if a.valor("delegar") == Some("correccion")
+                && let Some(sha) = a.valor("sha")
+            {
+                let mut e = Evento::nuevo(diario::CORRECCION, self.e.base.ahora).de(id);
+                e.sha = Some(sha.to_owned());
+                self.anotar(vec![e])?;
+            }
+            paso::tras_auto(&a)
+        };
+        match tras {
             TrasAuto::Seguir => {
                 let mut i = Informe::nuevo(NOMBRE, a.resultado)
                     .con("etapa", "tarea")
@@ -924,7 +953,10 @@ impl<'a> Lote<'a> {
                 i.claves.extend(
                     a.claves
                         .into_iter()
-                        .filter(|(k, _)| !["id", "accion", "motivo"].contains(&k.as_str())),
+                        // Sin `delegar`: una parada no delega (TASK-208).
+                        .filter(|(k, _)| {
+                            !["id", "accion", "motivo", "delegar"].contains(&k.as_str())
+                        }),
                 );
                 i.diagnostico = a.diagnostico;
                 Ok(i)
diff --git a/crates/tc2/src/lote/paso.rs b/crates/tc2/src/lote/paso.rs
index 3f4de539..79431e27 100644
--- a/crates/tc2/src/lote/paso.rs
+++ b/crates/tc2/src/lote/paso.rs
@@ -89,6 +89,7 @@ pub fn efecto(motivo: &str) -> Efecto {
         "vuelve-a-plan" => Efecto::Apartar("decide-durante-el-lote"),
         "interferida-rama" => Efecto::Apartar("interferida-rama"),
         "interferida-cas" => Efecto::Apartar("interferida-cas"),
+        CORRECCION_SIN_COMMIT => Efecto::Apartar(CORRECCION_SIN_COMMIT),
         _ => Efecto::Parar,
     }
 }
@@ -162,6 +163,25 @@ pub fn tras_auto(i: &Informe) -> TrasAuto {
     TrasAuto::Parar(motivo.to_owned())
 }
 
+/// Motivo de la parada de una tarea cuya correccion no dejo commit
+/// (TASK-208); [`efecto`] la aparta.
+pub const CORRECCION_SIN_COMMIT: &str = "correccion-sin-commit";
+
+/// Si la linea `i` de `tc2 auto` vuelve a delegar una correccion sobre el
+/// sha de la ultima correccion delegada de la tarea, `previa` (TASK-208): el
+/// agente no dejo commit y repetirla seria un bucle sin fin. Una
+/// `delegar=correccion` sin `sha` (o con uno que no es un sha) tambien lo
+/// es: sin el no se sabe si hubo commit y se cierra en fallo.
+pub fn correccion_sin_commit(i: &Informe, previa: Option<&str>) -> bool {
+    if i.valor("delegar") != Some("correccion") {
+        return false;
+    }
+    match i.valor("sha").filter(|s| es_sha(s)) {
+        Some(sha) => previa == Some(sha),
+        None => true,
+    }
+}
+
 #[cfg(test)]
 mod tests {
     use super::*;
@@ -273,6 +293,66 @@ mod tests {
         }
     }
 
+    /// Una linea de `auto` que delega `delegar`, con `sha` si lo hay.
+    fn delega(delegar: &str, sha: Option<&str>) -> Informe {
+        let i = auto(Resultado::Ok, "continuar", "").con("delegar", delegar);
+        match sha {
+            Some(sha) => i.con("sha", sha),
+            None => i,
+        }
+    }
+
+    /// TASK-208: una correccion delegada otra vez sobre el mismo sha es una
+    /// correccion sin commit, y aparta la tarea; con otro sha, sin una
+    /// previa o con otra delegacion, no.
+    #[test]
+    fn correccion_sin_commit_y_su_efecto() {
+        let s = "c".repeat(40);
+        let otro = "d".repeat(40);
+        let corr = delega("correccion", Some(s.as_str()));
+        assert!(
+            correccion_sin_commit(&corr, Some(s.as_str())),
+            "mismo sha: sin commit"
+        );
+        assert!(
+            !correccion_sin_commit(&corr, Some(otro.as_str())),
+            "otro sha: hubo commit"
+        );
+        assert!(
+            !correccion_sin_commit(&corr, None),
+            "sin previa: primera correccion"
+        );
+        let imp = delega("implementacion", Some(s.as_str()));
+        assert!(
+            !correccion_sin_commit(&imp, Some(s.as_str())),
+            "implementacion no es correccion"
+        );
+        assert_eq!(
+            efecto(CORRECCION_SIN_COMMIT),
+            Efecto::Apartar("correccion-sin-commit")
+        );
+    }
+
+    /// TASK-208 (decidido por la persona): una `delegar=correccion` sin sha,
+    /// o con uno que no lo es, se cierra en fallo (correccion sin commit,
+    /// aunque no haya previa); sin sha, otra delegacion no.
+    #[test]
+    fn correccion_sin_sha_cierra_en_fallo() {
+        let s = "c".repeat(40);
+        for sha in [None, Some("abc")] {
+            for previa in [None, Some(s.as_str())] {
+                assert!(
+                    correccion_sin_commit(&delega("correccion", sha), previa),
+                    "sin sha {sha:?}, previa {previa:?}: cierra en fallo"
+                );
+            }
+        }
+        assert!(
+            !correccion_sin_commit(&delega("implementacion", None), None),
+            "implementacion sin sha no es correccion"
+        );
+    }
+
     /// C2 de TASK-087b: lo del entorno, del lote o desconocido para el lote.
     #[test]
     fn lo_del_lote_para() {
````

## Excluido del diff (4 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-208/tarea.md                                                     | 43 -------------------------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-208/planificacion/brainstorm/peticion-plan-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-208/planificacion/plan-final.md                 |  0
 tareas/02-en-curso/TASK-208/tarea.md                                                      | 63 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 4 files changed, 63 insertions(+), 43 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/lote.rs"
````

````
crates/tc2/tests/lote.rs | 158 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++--
 1 file changed, 156 insertions(+), 2 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `delega` (crates/tc2/src/lote/paso.rs:297) ~ `delegar` (crates/tc2/src/auto/mod.rs:306)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `correcciones` (crates/tc2/src/lote/diario.rs:205) ~ `integradas` (crates/tc2/src/lote/diario.rs:181): 100 %
- `correcciones` (crates/tc2/src/lote/diario.rs:205) ~ `apartadas` (crates/tc2/src/lote/diario.rs:191): 100 %

