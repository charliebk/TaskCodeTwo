# Peticion de revision — TASK-059 (ronda 3)

- Tarea: TASK-059 — F8-2 Presupuesto de tokens por carril con desglose
- Rama revisada: feature/task-059-f8-2-presupuesto-de-tokens-por-carril-co
- Rama base: develop
- Commit revisado (HEAD): 7dcfa6a6353e0b177253144348556b30b3062db6
- Fecha: 2026-12-06
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-059 (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde 2f49dff19593ce35e748ecbe9a59e122f1b5ed88 (el commit revisado en la ronda anterior)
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

- tareas/03-en-revision/TASK-059/tarea.md
- tareas/03-en-revision/TASK-059/planificacion/
- crates/tc2/src/ciclo/operacion.rs
- crates/tc2/src/metricas/presupuesto.rs
- crates/tc2/tests/ciclo.rs

## Hallazgos de la ronda 2 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/ciclo/mod.rs:547 | informe-revision-2-rust-wasm-reviewer.md |
| IMP-2 | IMPORTANTE | corregido | crates/tc2/src/ciclo/operacion.rs:429 | informe-revision-2-rust-wasm-reviewer.md |
| IMP-3 | IMPORTANTE | corregido | crates/tc2/src/ciclo/operacion.rs:495 | informe-revision-2-rust-wasm-reviewer.md |

## Commits a revisar (git log 2f49dff19593ce35e748ecbe9a59e122f1b5ed88..HEAD)

````
7dcfa6a6 fix(TASK-059): ajusta test de pendiente con coste+ops
2929f25c docs(TASK-059): cita commit clippy en autorrevision ronda 3
b5e54e9a fix(TASK-059): test de ops sin expect/panic (clippy)
27be572c docs(TASK-059): rondas extra e informe ronda 2 corregido
da91d036 fix(TASK-059): sin-fuente en motivos reales y ops en anotacion
1ef16067 chore(TASK-059): peticion de revision ronda 2
````

## Diff desde la ronda anterior (git diff 2f49dff19593ce35e748ecbe9a59e122f1b5ed88..HEAD)

````diff
diff --git a/crates/tc2/src/ciclo/operacion.rs b/crates/tc2/src/ciclo/operacion.rs
index d1138ad0..32bd2914 100644
--- a/crates/tc2/src/ciclo/operacion.rs
+++ b/crates/tc2/src/ciclo/operacion.rs
@@ -387,7 +387,8 @@ impl Operacion for Pausar {
         // de la pausa y no la de su publicacion (F1-17 mide las pausas).
         let instante = self.base.ahora.to_string();
         let r = &self.retomada;
-        let mut resto = if r.vacia() && self.coste.is_none() {
+        let ops = self.operaciones_git.filter(|b| *b > 0);
+        let mut resto = if r.vacia() && self.coste.is_none() && ops.is_none() {
             instante
         } else {
             format!(
@@ -400,6 +401,10 @@ impl Operacion for Pausar {
             let [e, cw, cr, s] = c.uso.campos();
             resto.push_str(&format!("|{}|{}|{e}|{cw}|{cr}|{s}", c.sesion, c.fase));
         }
+        // Bytes de operaciones Git: viajan con la pendiente (F8-2 / IMP-3).
+        if let Some(n) = ops {
+            resto.push_str(&format!("|{n}"));
+        }
         self.base.anotacion(self.fase(), &resto)
     }
 
@@ -452,7 +457,7 @@ impl Operacion for Pausar {
 
 /// Reconstruye una operacion de este modulo desde su anotacion (para el
 /// catalogo): `descartar|TASK-NNN|<id>|<login>|<motivo>`,
-/// `pausa|TASK-NNN|<id>|<login>|<instante>[|<commit>|<nota>[|<sesion>|<fase>|<e>|<cw>|<cr>|<s>]]` o
+/// `pausa|TASK-NNN|<id>|<login>|<instante>[|<commit>|<nota>[|<sesion>|<fase>|<e>|<cw>|<cr>|<s>][|<ops>]]` o
 /// `reanudar|TASK-NNN|<id>|<login>|<instante>` o
 /// `finish|TASK-NNN|<id>|<login>|<instante>`. Se re-ejecuta
 /// sin persona delante: `decidido_por: agente`, como en
@@ -476,23 +481,40 @@ pub fn desde_anotacion(a: &str) -> Option<Box<dyn Operacion>> {
         PAUSA | REANUDAR => {
             let campos: Vec<&str> = resto.split('|').collect();
             let ahora: u64 = campos.first()?.parse().ok()?;
-            let (retomada, coste) = match (nombre, campos.get(1..).unwrap_or_default()) {
-                (_, []) => (Retomada::default(), None),
-                (PAUSA, [commit, nota, medido @ ..]) if matches!(medido.len(), 0 | 6) => (
-                    Retomada {
-                        commit: campo(commit, crate::git::es_sha)?,
-                        nota: campo(nota, nota_valida)?,
-                    },
-                    coste_de(medido),
-                ),
-                _ => return None,
-            };
+            let (retomada, coste, operaciones_git) =
+                match (nombre, campos.get(1..).unwrap_or_default()) {
+                    (_, []) => (Retomada::default(), None, None),
+                    (PAUSA, [commit, nota, cola @ ..]) => {
+                        let retomada = Retomada {
+                            commit: campo(commit, crate::git::es_sha)?,
+                            nota: campo(nota, nota_valida)?,
+                        };
+                        let (coste, operaciones_git) = match cola {
+                            [] => (None, None),
+                            // Solo bytes de operaciones Git (sin coste de sesion).
+                            [ops] => (None, Some(ops_de(ops)?)),
+                            // Coste (6) o coste + ops (7).
+                            [sesion, fase, e, cw, cr, s, resto @ ..] => {
+                                let coste = coste_de(&[*sesion, *fase, *e, *cw, *cr, *s]);
+                                let operaciones_git = match resto {
+                                    [] => None,
+                                    [ops] => Some(ops_de(ops)?),
+                                    _ => return None,
+                                };
+                                (coste, operaciones_git)
+                            }
+                            _ => return None,
+                        };
+                        (retomada, coste, operaciones_git)
+                    }
+                    _ => return None,
+                };
             Some(Box::new(Pausar {
                 base: Lanzada::nueva(id, asignado, "agente", ahora),
                 reanudar: nombre == REANUDAR,
                 retomada,
                 coste,
-                operaciones_git: None,
+                operaciones_git,
                 aplicado: Cell::new(None),
             }))
         }
@@ -500,6 +522,14 @@ pub fn desde_anotacion(a: &str) -> Option<Box<dyn Operacion>> {
     }
 }
 
+/// Bytes de `tokens_operaciones_git` en la anotacion; vacio o no digitos, `None`.
+fn ops_de(s: &str) -> Option<u64> {
+    (!s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
+        .then(|| s.parse().ok())
+        .flatten()
+        .filter(|n| *n > 0)
+}
+
 /// El coste de la anotacion de una pausa (`<sesion>|<fase>|<e>|<cw>|<cr>|<s>`);
 /// sin esos campos o con alguno ilegible, `None`: la pausa se re-ejecuta
 /// sin coste (nunca vuelve a medir) en vez de perderse.
@@ -889,6 +919,33 @@ mod tests {
         assert_eq!(ops(&texto(&cero.aplicar(&s))).0, None);
     }
 
+    /// F8-2 / IMP-3: los bytes viajan en la anotacion; al reconstruir y
+    /// aplicar, el frontmatter sigue en 42 (re-ejecucion de pendiente).
+    #[test]
+    fn anotacion_conserva_operaciones_git() {
+        let ops = |md: &str| match crate::tarea::leer(md) {
+            Ok(crate::tarea::Documento::Formato2(t, _)) => t.tokens_operaciones_git,
+            _ => Some(u64::MAX),
+        };
+        let op = Pausar::nueva("TASK-001", &ana(), false, AHORA).con_operaciones_git(42);
+        let a = op.anotacion();
+        assert!(a.ends_with("|42"), "{a}");
+        let vuelta = desde_anotacion(&a).map(|x| x.anotacion());
+        assert_eq!(vuelta.as_deref(), Some(a.as_str()));
+        let s = estado(&[(
+            "TASK-001",
+            md("TASK-001", "en-curso", Some(ana().asignado())),
+        )]);
+        let aplicada = desde_anotacion(&a).and_then(|x| match x.aplicar(&s) {
+            Ok(c) => Some(ops(&texto(&Ok(c)))),
+            Err(_) => None,
+        });
+        assert_eq!(aplicada, Some(Some(42)));
+        // 0 no entra en la anotacion (sigue siendo solo el instante).
+        let cero = Pausar::nueva("TASK-001", &ana(), false, AHORA).con_operaciones_git(0);
+        assert_eq!(cero.anotacion(), "pausa|TASK-001|7|ana|1794910830");
+    }
+
     /// TASK-172b C1 y C2 (unitario): la pausa con coste escribe la fila de
     /// `## Coste` y `tokens_implementacion` en el mismo `tarea.md` que su
     /// fila `pausa`; repetida con la misma cifra no escribe nada; con una
@@ -975,12 +1032,20 @@ mod tests {
         }
         for mala in [
             "pausa|TASK-001|7|ana|1|||s-1|implementacion|1|2|3",
-            "pausa|TASK-001|7|ana|1|||s-1|implementacion|1|2|3|4|5",
+            // 7 campos de cola con ops no digitos, o 8 campos: ilegible.
+            "pausa|TASK-001|7|ana|1|||s-1|implementacion|1|2|3|4|x",
+            "pausa|TASK-001|7|ana|1|||s-1|implementacion|1|2|3|4|5|6",
             "pausa|TASK-001|7|ana|1|xyz||s-1|implementacion|1|2|3|4",
             "reanudar|TASK-001|7|ana|1|||s-1|implementacion|1|2|3|4",
         ] {
             assert!(desde_anotacion(mala).is_none(), "{mala}");
         }
+        // Coste + ops (7 campos de cola) va y vuelta.
+        let con_ops = "pausa|TASK-001|7|ana|1|||s-1|implementacion|1|2|3|4|5";
+        assert_eq!(
+            desde_anotacion(con_ops).map(|x| x.anotacion()).as_deref(),
+            Some(con_ops)
+        );
         let sha = "a".repeat(40);
         let con = op.con_retomada(Retomada {
             commit: Some(sha.clone()),
diff --git a/crates/tc2/src/metricas/presupuesto.rs b/crates/tc2/src/metricas/presupuesto.rs
index 712ade81..90f38fb6 100644
--- a/crates/tc2/src/metricas/presupuesto.rs
+++ b/crates/tc2/src/metricas/presupuesto.rs
@@ -59,11 +59,11 @@ pub fn dictamen(gasto: Option<u64>, tope: Option<u64>) -> Dictamen {
 pub const SIN_FUENTE: &str = "sin-fuente";
 
 /// Motivos de [`crate::transcripcion::medir`] que equivalen a host sin
-/// usage (p. ej. Grok Build): la linea de coste lleva [`SIN_FUENTE`].
-/// `sin-transcripcion` (sesion pedida pero fichero ausente) no: es otro
-/// fallo, no «host sin fuente».
+/// usage o sin JSONL (p. ej. Grok Build): la linea de coste lleva
+/// [`SIN_FUENTE`]. `sesion-ambigua` / `sesion-invalida` / `ilegible` no:
+/// son fallos de la peticion, no «sin fuente».
 pub fn motivo_sin_fuente(motivo: &str) -> bool {
-    motivo == "sin-config"
+    matches!(motivo, "sin-config" | "sin-transcripcion" | "sin-uso")
 }
 
 #[cfg(test)]
@@ -110,8 +110,11 @@ mod tests {
     #[test]
     fn motivo_sin_fuente_mapea_host_sin_usage() {
         assert!(motivo_sin_fuente("sin-config"));
-        assert!(!motivo_sin_fuente("sin-transcripcion"));
+        assert!(motivo_sin_fuente("sin-transcripcion"));
+        assert!(motivo_sin_fuente("sin-uso"));
         assert!(!motivo_sin_fuente("sesion-invalida"));
+        assert!(!motivo_sin_fuente("sesion-ambigua"));
+        assert!(!motivo_sin_fuente("ilegible"));
         assert_eq!(SIN_FUENTE, "sin-fuente");
     }
 }
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff 2f49dff19593ce35e748ecbe9a59e122f1b5ed88..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/03-en-revision/TASK-059/revision/informe-revision-2-rust-wasm-reviewer.md  |  73 +++++++++++++++
 tareas/03-en-revision/TASK-059/revision/peticion-revision-2-rust-wasm-reviewer.md | 551 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/03-en-revision/TASK-059/tarea.md                                           |  21 ++++-
 3 files changed, 643 insertions(+), 2 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff 2f49dff19593ce35e748ecbe9a59e122f1b5ed88..HEAD -- ":(literal)crates/tc2/tests/ciclo.rs"
````

````
crates/tc2/tests/ciclo.rs | 6 +-----
 1 file changed, 1 insertion(+), 5 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

