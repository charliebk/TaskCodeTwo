# Peticion de revision — TASK-207 (ronda 1)

- Tarea: TASK-207 — el lote no integra con la verificacion en rojo
- Rama revisada: fix/task-207-el-lote-no-integra-con-la-verificacion-e
- Rama base: develop
- Commit revisado (HEAD): 89230d36a11699cd265df1b176dfa4c6dcb0a67a
- Fecha: 2026-12-16
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-207 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-207/tarea.md
- tareas/03-en-revision/TASK-207/planificacion/
- crates/tc2/src/i18n/catalogo/lote.rs
- crates/tc2/src/lote/mod.rs
- crates/tc2/src/revision/mod.rs
- crates/tc2/tests/lote.rs

## Commits a revisar (git log develop..HEAD)

````
89230d36 chore(TASK-207): resultado y autorrevision
821b4ff1 fix(TASK-207): el lote no integra con la verificacion en rojo
cd6138a8 chore(TASK-207): tarea en curso
````

## Diff de tu dominio (4 fichero(s) de 5; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/i18n/catalogo/lote.rs b/crates/tc2/src/i18n/catalogo/lote.rs
index aafa0666..0d13be12 100644
--- a/crates/tc2/src/i18n/catalogo/lote.rs
+++ b/crates/tc2/src/i18n/catalogo/lote.rs
@@ -41,6 +41,22 @@ crate::i18n::textos! {
         es: "la rama de la tarea en origin ya no esta en el commit revisado: el lote para sin integrar",
         en: "the task branch on origin is no longer at the reviewed commit: the batch stops without merging",
     }
+    VERIFICACION_ROJA {
+        es: "el check verificacion del PR de la tarea (pr=) esta en rojo: el lote no la integra y la aparta, con sus dependientes",
+        en: "the verificacion check of the task PR (pr=) is red: the batch does not merge it and sets it aside, with its dependents",
+    }
+    VERIFICACION_PENDIENTE {
+        es: "el check verificacion del PR de la tarea (pr=) aun no esta en verde (en curso o sin publicar): el lote no la integra todavia; espera y repite tc2 lote",
+        en: "the verificacion check of the task PR (pr=) is not green yet (running or not published): the batch does not merge it yet; wait and run tc2 lote again",
+    }
+    VERIFICACION_SIN_LEER {
+        es: "no se pudo leer el check verificacion del PR de la tarea (pr=): el lote para sin integrar",
+        en: "the verificacion check of the task PR (pr=) could not be read: the batch stops without merging",
+    }
+    VERIFICACION_SIN_ORIGEN {
+        es: "la configuracion no da un origen fijo al check verificacion (plataforma.proveedor y plataforma.revisor_id): el lote no integra sin comprobarlo y para",
+        en: "the configuration gives no fixed origin to the verificacion check (plataforma.proveedor and plataforma.revisor_id): the batch does not merge without checking it and stops",
+    }
     SIN_DEVELOP {
         es: "no hay origin/develop de donde sacar la rama del lote",
         en: "there is no origin/develop to branch the batch from",
diff --git a/crates/tc2/src/lote/mod.rs b/crates/tc2/src/lote/mod.rs
index 90b051bf..220bee45 100644
--- a/crates/tc2/src/lote/mod.rs
+++ b/crates/tc2/src/lote/mod.rs
@@ -464,6 +464,9 @@ struct Lote<'a> {
     diario: Option<Diario>,
     /// El estado leido al empezar (el historico del progreso).
     vista: estado::Vista<'a>,
+    /// El origen del check `verificacion` (TASK-207): `None` si la
+    /// configuracion no da uno fijo (GitLab, o sin plataforma).
+    verificacion: Option<u64>,
 }
 
 impl<'a> Lote<'a> {
@@ -503,6 +506,11 @@ impl<'a> Lote<'a> {
         let refs: Vec<&Tarea> = tareas.iter().map(|(t, _)| t).collect();
         let plan = planificar::planificar(&rama, &refs, &externas, &config);
         let diario = diario::leer(&vista, &p.nombre).map_err(|f| f.informe(NOMBRE))?;
+        let verificacion = config
+            .plataforma
+            .as_ref()
+            .and_then(|c| crate::plataforma::puertas::origenes(c.proveedor, c.revisor_id).ok())
+            .and_then(|o| o.de("verificacion"));
         Ok(Self {
             e,
             p,
@@ -512,6 +520,7 @@ impl<'a> Lote<'a> {
             plan,
             diario,
             vista,
+            verificacion,
         })
     }
 
@@ -912,7 +921,11 @@ impl<'a> Lote<'a> {
 
     /// `integrar-en-lote` del PR `pr` de `id` en `sha` (el revisado), si la
     /// rama de la tarea en `origin` sigue en el (D5a: la guarda de
-    /// procedencia acotada; el CAS lo hace la plataforma).
+    /// procedencia acotada; el CAS lo hace la plataforma) y su check
+    /// `verificacion` esta en verde (TASK-207: la revision IA en verde no
+    /// basta; `lote/*` no tiene puerta que lo exija). En rojo, `sin-verde`
+    /// (la aparta con `verificacion-en-rojo`); en curso o sin publicar,
+    /// espera (`verificacion-pendiente`); sin origen o sin leer, para.
     fn integrar(&self, id: &str, pr: u64, sha: &str) -> Result<Informe, Informe> {
         let b = self.e.base;
         if self.punta_de(id)?.as_deref() != Some(sha) {
@@ -922,6 +935,38 @@ impl<'a> Lote<'a> {
                 .con("pr", pr.to_string()));
         }
         let p = (self.e.conectar)()?;
+        let verificacion = match self.verificacion {
+            Some(origen) => revision::estado_de_check(&*p, pr, "verificacion", origen),
+            None => "sin-origen",
+        };
+        let detenida = |motivo: &str, m: &'static crate::i18n::Texto| {
+            self.parar(motivo, Mensaje::nuevo(m))
+                .con("tarea", id)
+                .con("pr", pr.to_string())
+        };
+        match verificacion {
+            "ok" => {}
+            "fallo" => return Ok(detenida("sin-verde", &txt::VERIFICACION_ROJA)),
+            "pendiente" => {
+                return Ok(linea(Resultado::Esperando, "integrar", Accion::Continuar)
+                    .con("tarea", id)
+                    .con("pr", pr.to_string())
+                    .con("motivo", "verificacion-pendiente")
+                    .diagnostico(Mensaje::nuevo(&txt::VERIFICACION_PENDIENTE)));
+            }
+            "sin-origen" => {
+                return Ok(detenida(
+                    "verificacion-sin-origen",
+                    &txt::VERIFICACION_SIN_ORIGEN,
+                ));
+            }
+            _ => {
+                return Ok(detenida(
+                    "verificacion-sin-leer",
+                    &txt::VERIFICACION_SIN_LEER,
+                ));
+            }
+        }
         let r = p.integrar_en_lote(pr, sha, id, &self.rama);
         if r.resultado != Resultado::Ok {
             let motivo = match r.valor("motivo") {
diff --git a/crates/tc2/src/revision/mod.rs b/crates/tc2/src/revision/mod.rs
index e1693119..c13ea413 100644
--- a/crates/tc2/src/revision/mod.rs
+++ b/crates/tc2/src/revision/mod.rs
@@ -175,14 +175,23 @@ pub fn revision_ia(p: &dyn Plataforma, pr: u64, revisor_id: Option<u64>) -> &'st
     let Some(id) = revisor_id.filter(|id| *id != 0) else {
         return "sin-revisor";
     };
+    estado_de_check(p, pr, REVISION_IA, id)
+}
+
+/// Como esta el check `nombre` publicado por `origen` en el PR `pr`, leido
+/// con el agente: `ok`, `pendiente` (en curso o sin publicar) o `fallo`
+/// segun `estado-puertas` con solo ese check en el modelo; `sin-leer` si la
+/// lectura falla. Lo usan [`revision_ia`] y la puerta de `verificacion` del
+/// lote (TASK-207).
+pub fn estado_de_check(p: &dyn Plataforma, pr: u64, nombre: &str, origen: u64) -> &'static str {
     let modelo = ModeloPuertas {
-        checks: vec![(REVISION_IA.to_owned(), id)],
+        checks: vec![(nombre.to_owned(), origen)],
         exigir_impuestas: Vec::new(),
     };
     let i = p.estado_puertas(Rol::Agente, pr, &modelo);
     let en = |clave: &str| {
         i.claves.iter().any(|(k, v)| {
-            k == clave && matches!(v, Valor::Lista(l) if l.iter().any(|c| c == REVISION_IA))
+            k == clave && matches!(v, Valor::Lista(l) if l.iter().any(|c| c == nombre))
         })
     };
     match i.resultado {
@@ -640,6 +649,24 @@ mod tests {
         assert_eq!(revision_ia(&p, 7, Some(99)), "sin-leer");
     }
 
+    /// TASK-207: `estado_de_check` pide el check y el origen que se le dan
+    /// (la puerta de `verificacion` del lote), no `revision-ia`.
+    #[test]
+    fn estado_de_check_con_nombre_y_origen() {
+        let rojo = Informe::nuevo("estado-puertas", Resultado::Rechazada)
+            .con("motivo", "check-rojo")
+            .con_lista("checks", vec!["verificacion".to_owned()]);
+        let p = con(rojo);
+        assert_eq!(estado_de_check(&p, 7, "verificacion", 15368), "fallo");
+        assert_eq!(
+            p.0.modelo.borrow().as_ref().map(|m| m.checks.clone()),
+            Some(vec![("verificacion".to_owned(), 15368)])
+        );
+        let p = con(Informe::nuevo("estado-puertas", Resultado::Esperando)
+            .con_lista("falta", vec!["verificacion".to_owned()]));
+        assert_eq!(estado_de_check(&p, 7, "verificacion", 15368), "pendiente");
+    }
+
     /// Criterio «PR enlazado» (unitario): titulo con el ID y cuerpo con las
     /// rutas de la tarea y del plan en la rama de estado.
     #[test]
````

## Excluido del diff (4 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-207/tarea.md                                                     | 44 --------------------------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-207/planificacion/brainstorm/peticion-plan-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-207/planificacion/plan-final.md                 |  0
 tareas/02-en-curso/TASK-207/tarea.md                                                      | 65 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 4 files changed, 65 insertions(+), 44 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/lote.rs"
````

````
crates/tc2/tests/lote.rs | 108 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++-
 1 file changed, 107 insertions(+), 1 deletion(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `estado_de_check` (crates/tc2/src/revision/mod.rs:186) ~ `estado_check` (crates/tc2/src/plataforma/gitlab.rs:591), `EstadoCheck` (crates/tc2/src/plataforma/puertas.rs:43)

