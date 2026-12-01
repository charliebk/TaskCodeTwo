# Peticion de revision — TASK-087c (ronda 1)

- Tarea: TASK-087c — --reanudar y reconciliacion (parte c de TASK-087)
- Rama revisada: feature/task-087-f4-8-fallos-presupuesto-reanudacion-e-in
- Rama base: develop
- Commit revisado (HEAD): 8403615e8560f0dd5773e8b12a15a5b49fe772fe
- Fecha: 2026-12-01
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-087c (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-087c/tarea.md
- tareas/03-en-revision/TASK-087c/planificacion/
- crates/tc2/src/i18n/catalogo/lote.rs
- crates/tc2/src/lote/diario.rs
- crates/tc2/src/lote/mod.rs
- crates/tc2/src/lote/primer_padre.rs
- crates/tc2/tests/lote.rs

## Commits a revisar (git log develop..HEAD)

````
8403615e docs(TASK-087c): autorrevision
df49a35d feat(TASK-087c): el lote parado solo sigue con --reanudar y reconcilia merges sin anotar
16589a62 chore(TASK-087c): tarea en curso
7de29949 merge(TASK-087c): develop en feature/task-087-f4-8-fallos-presupuesto-reanudacion-e-in para seguir con la parte
````

## Diff de tu dominio (5 fichero(s) de 5; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/i18n/catalogo/lote.rs b/crates/tc2/src/i18n/catalogo/lote.rs
index 71d99a3f..6534e95f 100644
--- a/crates/tc2/src/i18n/catalogo/lote.rs
+++ b/crates/tc2/src/i18n/catalogo/lote.rs
@@ -2,8 +2,12 @@
 
 crate::i18n::textos! {
     USO_LOTE {
-        es: "uso: lote [--json] <TASK-a..TASK-b | TASK-a TASK-b ...> --nombre <nombre>",
-        en: "usage: lote [--json] <TASK-a..TASK-b | TASK-a TASK-b ...> --nombre <name>",
+        es: "uso: lote [--json] <TASK-a..TASK-b | TASK-a TASK-b ...> --nombre <nombre> [--reanudar]",
+        en: "usage: lote [--json] <TASK-a..TASK-b | TASK-a TASK-b ...> --nombre <name> [--reanudar]",
+    }
+    PARADO {
+        es: "el lote esta parado (parada=, en su diario) y no sigue solo: lo decide una persona; para seguir sin repetir lo integrado ni lo apartado, repite tc2 lote con --reanudar",
+        en: "the batch is stopped (parada=, in its log) and does not go on by itself: a person decides; to go on without repeating what was merged or set aside, run tc2 lote again with --reanudar",
     }
     NADA {
         es: "ninguna tarea pedida entra en el lote: mira fuera= (motivo de cada una), arreglalo y repite tc2 lote",
diff --git a/crates/tc2/src/lote/diario.rs b/crates/tc2/src/lote/diario.rs
index 5662b2cc..045b5990 100644
--- a/crates/tc2/src/lote/diario.rs
+++ b/crates/tc2/src/lote/diario.rs
@@ -1,6 +1,6 @@
 //! Diario `lotes/<nombre>.yml` de un lote en la rama de estado (ADR F1-16,
 //! decision 12; F4-7 escribe `lanzado`, `empezada`, `integrada`, `parada`
-//! y `pr-final`, y F4-8 `apartada`). Se escribe por el punto unico de escritura
+//! y `pr-final`, y F4-8 `apartada` y `reanudado`). Se escribe por el punto unico de escritura
 //! ([`crate::estado::transaccion`]) con su CAS: un segundo lanzamiento con
 //! el mismo nombre y otras tareas se rechaza.
 //!
@@ -29,7 +29,9 @@ pub fn ruta(nombre: &str) -> String {
 #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
 #[serde(deny_unknown_fields)]
 pub struct Evento {
-    /// `lanzado`, `empezada`, `integrada`, `parada`, `apartada` o `pr-final`.
+    /// `lanzado`, `empezada`, `integrada` (tambien la reconciliada, con
+    /// `motivo: reconciliada`), `parada`, `reanudado`, `apartada` o
+    /// `pr-final`.
     pub evento: String,
     /// Instante ISO.
     pub fecha: String,
@@ -42,7 +44,8 @@ pub struct Evento {
     /// El PR (`integrada`, `pr-final`).
     #[serde(default, skip_serializing_if = "Option::is_none")]
     pub pr: Option<u64>,
-    /// Por que paro (`parada`) o se aparto (`apartada`).
+    /// Por que paro (`parada`), se aparto (`apartada`) o se anoto sin
+    /// integrarla en esta llamada (`integrada` reconciliada).
     #[serde(default, skip_serializing_if = "Option::is_none")]
     pub motivo: Option<String>,
 }
@@ -161,6 +164,17 @@ impl Diario {
             .find(|e| e.evento == PR_FINAL)
             .and_then(|e| e.pr)
     }
+
+    /// El motivo de la ultima `parada` sin un `reanudado` detras: el lote
+    /// no sigue sin `--reanudar` (TASK-087c).
+    pub fn parada_pendiente(&self) -> Option<&str> {
+        self.eventos
+            .iter()
+            .rev()
+            .find(|e| de_parada(&e.evento))
+            .filter(|e| e.evento == PARADA)
+            .map(|e| e.motivo.as_deref().unwrap_or_default())
+    }
 }
 
 /// `v` en una linea JSON (que tambien es YAML). Cadenas, numeros, listas y
@@ -177,12 +191,20 @@ pub const EMPEZADA: &str = "empezada";
 pub const INTEGRADA: &str = "integrada";
 /// Evento de una parada del lote.
 pub const PARADA: &str = "parada";
+/// Evento de la persona que reanuda un lote parado (`--reanudar`).
+pub const REANUDADO: &str = "reanudado";
 /// Evento de una tarea apartada del lote (con `motivo`; sus dependientes,
 /// con `depende-de-apartada`).
 pub const APARTADA: &str = "apartada";
 /// Evento del PR final contra `develop`.
 pub const PR_FINAL: &str = "pr-final";
 
+/// Si `evento` es `parada` o `reanudado`: las dos clases que se comparan
+/// entre si (la ultima decide si el lote esta parado).
+fn de_parada(evento: &str) -> bool {
+    evento == PARADA || evento == REANUDADO
+}
+
 /// El diario del lote `nombre` de `estado`: `Ok(None)` si no existe; un
 /// texto que no se entiende es un rechazo (no se adivina).
 pub fn leer(estado: &dyn Estado, nombre: &str) -> Result<Option<Diario>, Fallo> {
@@ -309,12 +331,21 @@ impl Operacion for Anotar {
                 cambios.push(c);
             }
             // Un evento igual al ultimo de su clase no se repite (repetir la
-            // orden converge).
+            // orden converge). `parada` y `reanudado` se comparan con el
+            // ultimo de cualquiera de las dos: una `parada` igual a la de
+            // antes de un `reanudado` es otra parada.
+            let misma_clase = |e: &&Evento| {
+                if de_parada(&evento.evento) {
+                    de_parada(&e.evento)
+                } else {
+                    e.evento == evento.evento && e.id == evento.id
+                }
+            };
             let repetido = d
                 .eventos
                 .iter()
                 .rev()
-                .find(|e| e.evento == evento.evento && e.id == evento.id)
+                .find(misma_clase)
                 .is_some_and(|e| e.clave() == evento.clave());
             if !repetido {
                 d.eventos.push(evento.clone());
@@ -374,4 +405,56 @@ mod tests {
         assert_eq!(d.integradas(), [("TASK-001", "b".repeat(40).as_str())]);
         assert_eq!(Diario::de_texto("nombre: [\n"), None);
     }
+
+    fn parada(id: &str, motivo: &str) -> Evento {
+        let mut e = Evento::nuevo(PARADA, 60).de(id);
+        e.motivo = Some(motivo.to_owned());
+        e
+    }
+
+    /// C1 de TASK-087c: la parada pendiente es la ultima `parada` sin un
+    /// `reanudado` detras, con su motivo.
+    #[test]
+    fn parada_pendiente() {
+        let mut d = Lanzar::nuevo("noche", &"a".repeat(40), &["TASK-001".to_owned()], 0).diario;
+        assert_eq!(d.parada_pendiente(), None);
+        d.eventos.push(parada("TASK-001", "plataforma"));
+        d.eventos.push(Evento::nuevo(EMPEZADA, 61).de("TASK-001"));
+        assert_eq!(d.parada_pendiente(), Some("plataforma"));
+        d.eventos.push(Evento::nuevo(REANUDADO, 62));
+        assert_eq!(d.parada_pendiente(), None);
+        d.eventos.push(parada("TASK-001", "integrar-en-lote"));
+        assert_eq!(d.parada_pendiente(), Some("integrar-en-lote"));
+    }
+
+    /// C2 de TASK-087c (D-c3): `parada(X)`, `reanudado` y otra vez
+    /// `parada(X)` son tres eventos y el lote queda parado; repetir el
+    /// ultimo no anota nada.
+    #[test]
+    fn anotar_parada_tras_reanudado() -> Result<(), String> {
+        use crate::estado::prueba::EnMemoria;
+        let error = |f: Fallo| format!("{f:?}");
+        let d = Lanzar::nuevo("noche", &"a".repeat(40), &["TASK-001".to_owned()], 0).diario;
+        let mut s = EnMemoria::de_rutas(&[(ruta("noche").as_str(), d.texto())]);
+        for e in [
+            parada("TASK-001", "plataforma"),
+            Evento::nuevo(REANUDADO, 61),
+            parada("TASK-001", "plataforma"),
+        ] {
+            let op = Anotar {
+                nombre: "noche".to_owned(),
+                eventos: vec![e],
+            };
+            let cambios = op.aplicar(&s).map_err(error)?;
+            assert_eq!(cambios.len(), 1, "{cambios:?}");
+            s.0.insert(cambios[0].ruta.clone(), cambios[0].contenido.clone());
+            // Repetir el mismo converge: nada que escribir.
+            assert_eq!(op.aplicar(&s), Ok(Vec::new()));
+        }
+        let d = leer(&s, "noche").map_err(error)?.ok_or("sin diario")?;
+        let clases: Vec<&str> = d.eventos.iter().map(|e| e.evento.as_str()).collect();
+        assert_eq!(clases, [LANZADO, PARADA, REANUDADO, PARADA]);
+        assert_eq!(d.parada_pendiente(), Some("plataforma"));
+        Ok(())
+    }
 }
diff --git a/crates/tc2/src/lote/mod.rs b/crates/tc2/src/lote/mod.rs
index ca89dd94..8676b502 100644
--- a/crates/tc2/src/lote/mod.rs
+++ b/crates/tc2/src/lote/mod.rs
@@ -1,4 +1,5 @@
-//! `tc2 lote [--json] <TASK-a..TASK-b | TASK-a TASK-b ...> --nombre <n>`
+//! `tc2 lote [--json] <TASK-a..TASK-b | TASK-a TASK-b ...> --nombre <n>
+//! [--reanudar]`
 //! (F4-7; RF-27, RR-18; ADR F1-16): una secuencia de tareas sin preguntas,
 //! cada una integrada en `lote/<nombre>` (la siguiente ve el codigo de la
 //! anterior) y un unico PR del lote contra `develop` que mergea la persona.
@@ -20,26 +21,39 @@
 //!   revisado, tras comprobar que la rama en `origin` sigue en el); una
 //!   parada de la tarea ([`paso::efecto`], D6 de TASK-087) la aparta con sus
 //!   dependientes (`apartar`, una transaccion) y el lote sigue; cualquier
-//!   otra **para el lote** (presupuesto, `--reanudar` e informe son de otras
-//!   partes de TASK-087);
+//!   otra **para el lote** y anota `parada` (presupuesto e informe son de
+//!   otras partes de TASK-087);
 //! - `final`: con todas integradas o apartadas (y alguna integrada), el PR
 //!   de `lote/<nombre>` contra `develop` (`pr-final`); sin ninguna
 //!   integrada, para con `nada-que-integrar`; `fin`: ya abierto, lo mergea
 //!   la persona.
 //!
-//! Antes de cualquier paso, [`primer_padre::integradas`] (D3a de F1-16): un
-//! commit ajeno en `lote/<nombre>` para el lote y el PR final no se abre.
+//! Antes de cualquier paso, con el diario: si las tareas no son las del
+//! manifiesto, para (`manifiesto-cambiado`); si tiene una `parada` sin
+//! `reanudado` detras ([`Diario::parada_pendiente`], TASK-087c), para con
+//! `motivo=parado parada=<motivo>` sin tocar nada hasta que la persona
+//! repite con `--reanudar`, que anota `reanudado` y sigue en la misma
+//! llamada (`reanudado=si`) sin repetir integradas ni apartadas (las del
+//! primer padre y del diario); `--reanudar` sin parada da el paso normal.
+//! Solo anotan `parada` las paradas de la tarea que no la apartan (D-c1); las
+//! de esta comprobacion se vuelven a detectar en cada llamada. Despues,
+//! [`primer_padre::integradas`] (D3a de F1-16): un commit ajeno en
+//! `lote/<nombre>` para el lote y el PR final no se abre; un merge de una
+//! tarea del lote ausente del diario cuyo segundo padre es la punta de su
+//! rama en `origin` se anota `integrada` con `motivo: reconciliada`
+//! (`reconciliadas=`).
 //!
 //! Progreso (F4-9): tras `crear-rama-lote`, `reservar` e `integrar`
-//! correctos (cuando cambian los recuentos), o en cualquier paso `ok` si
-//! falta (reanudar tras parar), se escribe `progreso/lote-<nombre>.json`
-//! ([`crate::progreso::lote`]), que la status line y `status --seguir`
-//! pintan; en `final`, `fin` y cualquier `parar` se borra. Si no se puede, la linea lleva `progreso=no-escrito` y el paso
-//! sigue.
+//! correctos (cuando cambian los recuentos), en el paso en marcha que sigue
+//! a `--reanudar`, o en cualquier paso `ok` si falta, se escribe
+//! `progreso/lote-<nombre>.json` ([`crate::progreso::lote`]), que la status
+//! line y `status --seguir` pintan; en `final`, `fin` y cualquier `parar` se
+//! borra (tambien el huerfano de un lote parado). Si no se puede, la linea
+//! lleva `progreso=no-escrito` y el paso sigue.
 //!
 //! Linea: `lote <resultado> nombre= etapa= accion= [tarea=] [motivo=] [pr=]
-//! [orden=] [fuera=] [apartadas=] [progreso=]` y, en `etapa=tarea`, las
-//! claves de `auto`.
+//! [orden=] [fuera=] [apartadas=] [parada=] [reanudado=si] [reconciliadas=]
+//! [progreso=]` y, en `etapa=tarea`, las claves de `auto`.
 
 pub mod diario;
 pub mod paso;
@@ -75,18 +89,23 @@ pub struct Pedido {
     pub nombre: String,
     /// IDs, sin repetir.
     pub ids: Vec<String>,
+    /// `--reanudar`: seguir tras una `parada` del diario (TASK-087c).
+    pub reanudar: bool,
 }
 
-/// Lee los argumentos (sin `--json`): `--nombre <n>` y un rango
-/// `TASK-a..TASK-b` (mismas cifras, sin sufijo) o una lista de IDs. El
-/// error es el `motivo=` del uso.
+/// Lee los argumentos (sin `--json`): `--nombre <n>`, `--reanudar` y un
+/// rango `TASK-a..TASK-b` (mismas cifras, sin sufijo) o una lista de IDs.
+/// El error es el `motivo=` del uso.
 pub fn pedido_de(args: &[String]) -> Result<Pedido, &'static str> {
     let mut nombre = None;
+    let mut reanudar = false;
     let mut resto = Vec::new();
     let mut it = args.iter();
     while let Some(a) = it.next() {
         if a == "--nombre" {
             nombre = Some(it.next().ok_or("sin-nombre")?.clone());
+        } else if a == "--reanudar" {
+            reanudar = true;
         } else {
             resto.push(a.as_str());
         }
@@ -115,7 +134,11 @@ pub fn pedido_de(args: &[String]) -> Result<Pedido, &'static str> {
     if ids.len() > MAX_TAREAS {
         return Err("demasiadas-tareas");
     }
-    Ok(Pedido { nombre, ids })
+    Ok(Pedido {
+        nombre,
+        ids,
+        reanudar,
+    })
 }
 
 /// `TASK-a..TASK-b` con las mismas cifras y sin sufijo, `a <= b`; el error
@@ -201,12 +224,18 @@ enum QueProgreso {
 
 /// Que hacer con el progreso tras un paso de `etapa` con resultado `r`:
 /// borrarlo en `parar`, `final` y `fin`; escribirlo si el paso cambio los
-/// recuentos (`crear-rama-lote`, `reservar` o `integrar` con `ok`) o si
-/// cualquier otro paso que sigue en marcha (`ok`, `sin-cambios` o
-/// `esperando`: delegar en `auto` o esperar el check) no lo encuentra
-/// (`existe`, que solo se mira entonces: reanudar tras parar, o reintentar
-/// un `no-escrito`; el historico O(N) no se abre en cada paso).
-fn que_progreso(etapa: &str, r: Resultado, existe: impl FnOnce() -> bool) -> QueProgreso {
+/// recuentos (`crear-rama-lote`, `reservar` o `integrar` con `ok`), si es
+/// el paso en marcha (`ok`, `sin-cambios` o `esperando`: delegar en `auto`
+/// o esperar el check) que sigue a `--reanudar` (`reanudado`, TASK-087c), o
+/// si cualquier otro paso en marcha no lo encuentra (`existe`, que solo se
+/// mira entonces: reintentar un `no-escrito`; el historico O(N) no se abre
+/// en cada paso).
+fn que_progreso(
+    etapa: &str,
+    r: Resultado,
+    reanudado: bool,
+    existe: impl FnOnce() -> bool,
+) -> QueProgreso {
     let en_marcha = matches!(
         r,
         Resultado::Ok | Resultado::SinCambios | Resultado::Esperando
@@ -214,7 +243,7 @@ fn que_progreso(etapa: &str, r: Resultado, existe: impl FnOnce() -> bool) -> Que
     match etapa {
         "parar" | "final" | "fin" => QueProgreso::Borrar,
         "crear-rama-lote" | "reservar" | "integrar" if r == Resultado::Ok => QueProgreso::Escribir,
-        _ if !en_marcha || existe() => QueProgreso::Nada,
+        _ if !en_marcha || (!reanudado && existe()) => QueProgreso::Nada,
         _ => QueProgreso::Escribir,
     }
 }
@@ -349,19 +378,37 @@ impl<'a> Lote<'a> {
         if pr_final.is_none() && self.plan.orden.is_empty() {
             return Ok(self.con_plan(self.parar("nada-que-integrar", Mensaje::nuevo(&txt::NADA))));
         }
+        let abierto = self.diario.as_ref().filter(|_| pr_final.is_none());
+        // El manifiesto se fija al lanzar: si el plan cambio, para.
+        if abierto.is_some_and(|d| d.tareas != self.plan.orden) {
+            return Ok(
+                self.con_plan(self.parar("manifiesto-cambiado", Mensaje::nuevo(&txt::MANIFIESTO)))
+            );
+        }
+        // Parado: no sigue sin `--reanudar` (TASK-087c; D-c2: sin parada,
+        // `--reanudar` da el paso normal y no anota nada).
+        let mut reanudado = false;
+        if let Some(motivo) = abierto.and_then(Diario::parada_pendiente) {
+            if !self.p.reanudar {
+                return Ok(self
+                    .parar("parado", Mensaje::nuevo(&txt::PARADO))
+                    .con("parada", motivo));
+            }
+            self.anotar(vec![Evento::nuevo(diario::REANUDADO, self.e.base.ahora)])?;
+            reanudado = true;
+        }
         let punta = git::en_origin(&self.rama);
         let rama_creada = git::commit_de(g, &self.principal, NOMBRE, &punta)?.is_some();
+        let mut reconciliadas = Vec::new();
         let integradas = match &self.diario {
             Some(_) if pr_final.is_some() => Vec::new(),
-            // El manifiesto se fija al lanzar: si el plan cambio, para.
-            Some(d) if d.tareas != self.plan.orden => {
-                return Ok(self.con_plan(
-                    self.parar("manifiesto-cambiado", Mensaje::nuevo(&txt::MANIFIESTO)),
-                ));
-            }
             Some(d) if rama_creada => {
-                match primer_padre::integradas(g, &self.principal, NOMBRE, &punta, d)? {
-                    Ok(v) => v,
+                let punta_de = |id: &str| self.punta_de(id);
+                match primer_padre::integradas(g, &self.principal, NOMBRE, &punta, d, &punta_de)? {
+                    Ok((v, r)) => {
+                        reconciliadas = r;
+                        v
+                    }
                     Err(sha) => {
                         return Ok(self
                             .parar("lote-con-commits-ajenos", Mensaje::nuevo(&txt::AJENOS))
@@ -385,6 +432,19 @@ impl<'a> Lote<'a> {
             Some(d) if pr_final.is_none() => d.ids_apartadas(),
             _ => Vec::new(),
         };
+        if !reconciliadas.is_empty() {
+            self.anotar(
+                reconciliadas
+                    .iter()
+                    .map(|(id, sha)| {
+                        let mut e = Evento::nuevo(diario::INTEGRADA, self.e.base.ahora).de(id);
+                        e.sha = Some(sha.clone());
+                        e.motivo = Some("reconciliada".to_owned());
+                        e
+                    })
+                    .collect(),
+            )?;
+        }
         let h = Hechos {
             rama_creada,
             orden: &self.plan.orden,
@@ -393,7 +453,19 @@ impl<'a> Lote<'a> {
             reservadas: &reservadas,
             pr_final,
         };
-        match paso::siguiente_paso(&h) {
+        let marcar = |mut i: Informe| {
+            if reanudado {
+                i = i.con("reanudado", "si");
+            }
+            if !reconciliadas.is_empty() {
+                i = i.con_lista(
+                    "reconciliadas",
+                    reconciliadas.iter().map(|(id, _)| id.clone()).collect(),
+                );
+            }
+            i
+        };
+        let i = match paso::siguiente_paso(&h) {
             Paso::CrearRama => self.crear_rama(),
             Paso::Reservar(id) => {
                 self.anotar(vec![
@@ -409,7 +481,8 @@ impl<'a> Lote<'a> {
             Paso::Fin(pr) => Ok(linea(Resultado::Esperando, "fin", Accion::Detener)
                 .con("motivo", "merge-pr")
                 .con("pr", pr.to_string())),
-        }
+        };
+        i.map(marcar).map_err(marcar)
     }
 
     /// El progreso del lote tras la linea `i` de este paso (F4-9), segun
@@ -417,7 +490,8 @@ impl<'a> Lote<'a> {
     fn con_progreso(&self, i: Informe) -> Informe {
         let b = self.e.base;
         let etapa = i.valor("etapa").unwrap_or_default().to_owned();
-        let que = que_progreso(&etapa, i.resultado, || {
+        let reanudado = i.valor("reanudado") == Some("si");
+        let que = que_progreso(&etapa, i.resultado, reanudado, || {
             crate::progreso::hay_lote(b.git, b.dir, &self.p.nombre)
         });
         let hecho = match que {
@@ -619,14 +693,7 @@ impl<'a> Lote<'a> {
     /// procedencia acotada; el CAS lo hace la plataforma).
     fn integrar(&self, id: &str, pr: u64, sha: &str) -> Result<Informe, Informe> {
         let b = self.e.base;
-        let rama = self
-            .tareas
-            .iter()
-            .find(|(t, _)| t.id == id)
-            .and_then(|(t, _)| t.rama.clone())
-            .unwrap_or_default();
-        let remota = git::commit_de(b.git, &self.principal, NOMBRE, &git::en_origin(&rama))?;
-        if remota.as_deref() != Some(sha) {
+        if self.punta_de(id)?.as_deref() != Some(sha) {
             return Ok(self
                 .parar("interferida-rama", Mensaje::nuevo(&txt::INTERFERIDA))
                 .con("tarea", id)
@@ -660,6 +727,24 @@ impl<'a> Lote<'a> {
         Ok(i)
     }
 
+    /// La punta en `origin` de la rama de la tarea `id` del lote (`None` si
+    /// no esta): la guarda de `integrar` y la reconciliacion del primer
+    /// padre.
+    fn punta_de(&self, id: &str) -> Result<Option<String>, Informe> {
+        let rama = self
+            .tareas
+            .iter()
+            .find(|(t, _)| t.id == id)
+            .and_then(|(t, _)| t.rama.as_deref())
+            .unwrap_or_default();
+        git::commit_de(
+            self.e.base.git,
+            &self.principal,
+            NOMBRE,
+            &git::en_origin(rama),
+        )
+    }
+
     /// El PR de `lote/<nombre>` contra `develop` con el agente; lo mergea la
     /// persona (`merge-pr`, F1-6 decision 4). El cuerpo enumera solo las
     /// `integradas` (Dc3 de TASK-087b: las apartadas no van en el PR).
@@ -710,10 +795,18 @@ mod tests {
             Ok(Pedido {
                 nombre: "noche".to_owned(),
                 ids: args(&["TASK-008", "TASK-009", "TASK-010"]),
+                reanudar: false,
             })
         );
         let p = pedido_de(&args(&["--nombre", "n1", "TASK-002", "TASK-001"]));
         assert_eq!(p.map(|p| p.ids), Ok(args(&["TASK-002", "TASK-001"])));
+        // C2 de TASK-087c: `--reanudar` en cualquier sitio, sin tomarlo por
+        // una tarea.
+        let p = pedido_de(&args(&["TASK-001", "--reanudar", "--nombre", "n1"]));
+        assert_eq!(
+            p.map(|p| (p.ids, p.reanudar)),
+            Ok((args(&["TASK-001"]), true))
+        );
         for (a, m) in [
             (args(&["TASK-001"]), "sin-nombre"),
             (args(&["TASK-001", "--nombre", "Mal"]), "nombre-invalido"),
@@ -760,32 +853,44 @@ mod tests {
         use Resultado::{Error, Esperando, Ok as Hecho, Rechazada, SinCambios};
         for etapa in ["parar", "final", "fin"] {
             for r in [Hecho, Esperando, Error] {
-                assert_eq!(
-                    que_progreso(etapa, r, nunca),
-                    QueProgreso::Borrar,
-                    "{etapa}"
-                );
+                for reanudado in [false, true] {
+                    assert_eq!(
+                        que_progreso(etapa, r, reanudado, nunca),
+                        QueProgreso::Borrar,
+                        "{etapa}"
+                    );
+                }
             }
         }
         for etapa in ["crear-rama-lote", "reservar", "integrar"] {
             assert_eq!(
-                que_progreso(etapa, Hecho, nunca),
+                que_progreso(etapa, Hecho, false, nunca),
                 QueProgreso::Escribir,
                 "{etapa}"
             );
             assert_eq!(
-                que_progreso(etapa, Rechazada, nunca),
+                que_progreso(etapa, Rechazada, false, nunca),
                 QueProgreso::Nada,
                 "{etapa}"
             );
         }
-        // Reanudar: el paso `tarea` sigue en marcha (`ok`, `sin-cambios` o
-        // `esperando`, IMP-1 de la ronda 2) y reescribe si falta el fichero.
+        // El paso `tarea` sigue en marcha (`ok`, `sin-cambios` o
+        // `esperando`, IMP-1 de la ronda 2) y reescribe si falta el fichero;
+        // tras `--reanudar` (C2 de TASK-087c), aunque exista y sin mirarlo.
         for r in [Hecho, SinCambios, Esperando] {
-            assert_eq!(que_progreso("tarea", r, || false), QueProgreso::Escribir);
-            assert_eq!(que_progreso("tarea", r, || true), QueProgreso::Nada);
+            assert_eq!(
+                que_progreso("tarea", r, false, || false),
+                QueProgreso::Escribir
+            );
+            assert_eq!(que_progreso("tarea", r, false, || true), QueProgreso::Nada);
+            assert_eq!(que_progreso("tarea", r, true, nunca), QueProgreso::Escribir);
+        }
+        for reanudado in [false, true] {
+            assert_eq!(
+                que_progreso("tarea", Error, reanudado, nunca),
+                QueProgreso::Nada
+            );
         }
-        assert_eq!(que_progreso("tarea", Error, nunca), QueProgreso::Nada);
     }
 
     /// IMP-2 de la ronda 1 de TASK-088: las integradas son las del diario y
diff --git a/crates/tc2/src/lote/primer_padre.rs b/crates/tc2/src/lote/primer_padre.rs
index d4fe92b3..1e03e631 100644
--- a/crates/tc2/src/lote/primer_padre.rs
+++ b/crates/tc2/src/lote/primer_padre.rs
@@ -5,7 +5,12 @@
 //! de una tarea del lote (una sola vez), segundo padre el sha revisado que
 //! el diario anoto para ella y el arbol que da `git merge-tree` de sus dos
 //! padres. Lo demas para el lote (`lote-con-commits-ajenos`) y el PR final no
-//! se abre. Que el motor de merge de la plataforma de el mismo arbol que
+//! se abre.
+//!
+//! Reconciliacion (TASK-087c): un merge de una tarea del lote que el diario
+//! no anoto (un corte entre `integrar-en-lote` y la escritura del diario)
+//! vale si su segundo padre es la punta de la rama de la tarea en `origin`;
+//! sale aparte para que se anote `integrada` con `motivo: reconciliada`. Que el motor de merge de la plataforma de el mismo arbol que
 //! `git merge-tree` no esta verificado (F2-6): si no coincide, falla
 //! cerrado.
 
@@ -15,16 +20,24 @@ use super::diario::Diario;
 use crate::contrato::{Informe, corto};
 use crate::git::{Git, Subcomando, exigir};
 
+/// Las integradas de [`integradas`]: todas, en orden, y las reconciliadas
+/// (`(id, segundo padre)`, ausentes del diario).
+pub type Integradas = (Vec<String>, Vec<(String, String)>);
+
 /// Las tareas integradas en `punta` (la rama del lote en `origin`) desde
-/// `d.desde`, en orden. `Ok(Err(sha))`: el primer commit que no es un merge
-/// del lote con lo revisado. `Err`: git fallo.
+/// `d.desde`, en orden, y las reconciliadas: un merge de una tarea del lote,
+/// no integrada antes y sin `integrada` en el diario, cuyo segundo padre es
+/// `punta_de(id)` (la punta de su rama en `origin`, que solo se pide
+/// entonces). `Ok(Err(sha))`: el primer commit que no es un merge del lote
+/// con lo revisado. `Err`: git (o `punta_de`) fallo.
 pub fn integradas(
     g: &Git,
     dir: &Path,
     op: &str,
     punta: &str,
     d: &Diario,
-) -> Result<Result<Vec<String>, String>, Informe> {
+    punta_de: &dyn Fn(&str) -> Result<Option<String>, Informe>,
+) -> Result<Result<Integradas, String>, Informe> {
     let rango = format!("{}..{punta}", d.desde);
     let log = exigir(
         g,
@@ -42,6 +55,7 @@ pub fn integradas(
     let revisadas = d.integradas();
     let mut anterior = d.desde.clone();
     let mut hechas: Vec<String> = Vec::new();
+    let mut reconciliadas: Vec<(String, String)> = Vec::new();
     for registro in log.split('\x1e').map(str::trim).filter(|r| !r.is_empty()) {
         let campos: Vec<&str> = registro.split('\x1f').collect();
         let [sha, padres, arbol, tarea] = campos.as_slice() else {
@@ -53,11 +67,15 @@ pub fn integradas(
         let [primero, segundo] = padres.as_slice() else {
             return ajeno();
         };
-        let del_lote = *primero == anterior
+        let candidata = *primero == anterior
             && d.tareas.iter().any(|t| t == tarea)
-            && !hechas.iter().any(|h| h == tarea)
-            && revisadas.contains(&(tarea, *segundo));
-        if !del_lote {
+            && !hechas.iter().any(|h| h == tarea);
+        if !candidata {
+            return ajeno();
+        }
+        let anotada = revisadas.iter().any(|(t, _)| *t == tarea);
+        let reconciliada = !anotada && punta_de(tarea)?.as_deref() == Some(*segundo);
+        if !reconciliada && !revisadas.contains(&(tarea, *segundo)) {
             return ajeno();
         }
         let esperado = exigir(
@@ -71,9 +89,12 @@ pub fn integradas(
             return ajeno();
         }
         hechas.push(tarea.to_owned());
+        if reconciliada {
+            reconciliadas.push((tarea.to_owned(), (*segundo).to_owned()));
+        }
         (*sha).clone_into(&mut anterior);
     }
-    Ok(Ok(hechas))
+    Ok(Ok((hechas, reconciliadas)))
 }
 
 #[cfg(test)]
@@ -131,9 +152,70 @@ mod tests {
         d
     }
 
+    /// [`integradas`] con la punta en `origin` de cada tarea que da
+    /// `puntas` (sin ella, `None`).
+    fn integradas_con(
+        r: &Path,
+        d: &Diario,
+        puntas: &[(&str, &str)],
+    ) -> R<Result<Integradas, String>> {
+        let g = Git::nuevo().con_entorno(prueba::entorno(r));
+        let punta_de = |id: &str| {
+            Ok(puntas
+                .iter()
+                .find(|(t, _)| *t == id)
+                .map(|(_, sha)| (*sha).to_owned()))
+        };
+        integradas(&g, r, "lote", "lote/n", d, &punta_de).map_err(|i| i.linea().into())
+    }
+
+    /// Las integradas sin reconciliar ninguna (`punta_de` no se llama).
     fn integradas_de(r: &Path, d: &Diario) -> R<Result<Vec<String>, String>> {
         let g = Git::nuevo().con_entorno(prueba::entorno(r));
-        integradas(&g, r, "lote", "lote/n", d).map_err(|i| i.linea().into())
+        let nunca = |id: &str| -> Result<Option<String>, Informe> {
+            Err(Informe::nuevo("punta-de", crate::contrato::Resultado::Error).con("tarea", id))
+        };
+        let v = integradas(&g, r, "lote", "lote/n", d, &nunca).map_err(|i| i.linea())?;
+        Ok(v.map(|(hechas, reconciliadas)| {
+            assert!(reconciliadas.is_empty(), "{reconciliadas:?}");
+            hechas
+        }))
+    }
+
+    /// C3 de TASK-087c: un merge de TASK-002 que el diario no anoto (corte
+    /// tras `integrar-en-lote`) con segundo padre la punta de su rama en
+    /// `origin` se reconcilia; el de TASK-001, anotado, no pide su punta.
+    #[test]
+    fn merge_sin_diario_se_reconcilia() -> R<()> {
+        let (raiz, desde, t1, t2) = repo("primer-padre-reconcilia")?;
+        merge(&raiz, &t1, "TASK-001")?;
+        merge(&raiz, &t2, "TASK-002")?;
+        let d = diario(&desde, &[("TASK-001", &t1)]);
+        assert_eq!(
+            integradas_con(&raiz, &d, &[("TASK-002", &t2)])?,
+            Ok((
+                vec!["TASK-001".to_owned(), "TASK-002".to_owned()],
+                vec![("TASK-002".to_owned(), t2.clone())]
+            ))
+        );
+        Ok(())
+    }
+
+    /// C3 de TASK-087c: si la punta de la rama en `origin` no es el segundo
+    /// padre (alguien empujo tras el merge, o no hay rama), el merge sin
+    /// diario sigue siendo ajeno.
+    #[test]
+    fn segundo_padre_distinto_de_origin_sigue_ajeno() -> R<()> {
+        let (raiz, desde, t1, _) = repo("primer-padre-reconcilia-ajeno")?;
+        let m = merge(&raiz, &t1, "TASK-001")?;
+        let d = diario(&desde, &[]);
+        for puntas in [&[("TASK-001", desde.as_str())][..], &[]] {
+            assert_eq!(
+                integradas_con(&raiz, &d, puntas)?,
+                Err(corto(&m).to_owned())
+            );
+        }
+        Ok(())
     }
 
     /// El camino bueno: dos merges con su trailer y lo revisado.
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-087c/planificacion/brainstorm/peticion-plan-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-087c/planificacion/plan-final.md                 |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-087c/tarea.md                                    | 11 +++++++++--
 3 files changed, 9 insertions(+), 2 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/lote.rs"
````

````
crates/tc2/tests/lote.rs | 243 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++-
 1 file changed, 242 insertions(+), 1 deletion(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `que_progreso` (crates/tc2/src/lote/mod.rs:233) ~ `QueProgreso` (crates/tc2/src/lote/mod.rs:193)
- `integradas_con` (crates/tc2/src/lote/primer_padre.rs:157) ~ `integradas_en` (crates/tc2/src/lote/diario.rs:205), `integradas_con` (crates/tc2/src/lote/mod.rs:224)

