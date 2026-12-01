# Peticion de revision — TASK-087b (ronda 1)

- Tarea: TASK-087b — Apartar en cascada (parte b de TASK-087)
- Rama revisada: feature/task-087-f4-8-fallos-presupuesto-reanudacion-e-in
- Rama base: develop
- Commit revisado (HEAD): 1df80cfaa5d50620f6e1cc841a95a20b2dffa5ac
- Fecha: 2026-12-01
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-087b (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-087b/tarea.md
- tareas/03-en-revision/TASK-087b/planificacion/
- crates/tc2/src/lote/diario.rs
- crates/tc2/src/lote/mod.rs
- crates/tc2/src/lote/paso.rs
- crates/tc2/src/lote/planificar.rs
- crates/tc2/src/progreso/lote.rs
- crates/tc2/tests/lote.rs

## Commits a revisar (git log develop..HEAD)

````
1df80cfa docs(TASK-087b): autorrevision
4c4a2d56 feat(TASK-087b): el lote aparta en cascada la tarea en rojo y sus dependientes y sigue
ce857eb1 chore(TASK-087b): tarea en curso
c2724e06 merge(TASK-087b): develop en feature/task-087-f4-8-fallos-presupuesto-reanudacion-e-in para seguir con la parte
````

## Diff de tu dominio (6 fichero(s) de 6; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/lote/diario.rs b/crates/tc2/src/lote/diario.rs
index 6cb3088e..5662b2cc 100644
--- a/crates/tc2/src/lote/diario.rs
+++ b/crates/tc2/src/lote/diario.rs
@@ -1,6 +1,6 @@
 //! Diario `lotes/<nombre>.yml` de un lote en la rama de estado (ADR F1-16,
-//! decision 12; F4-7 solo escribe `lanzado`, `empezada`, `integrada`,
-//! `parada` y `pr-final`). Se escribe por el punto unico de escritura
+//! decision 12; F4-7 escribe `lanzado`, `empezada`, `integrada`, `parada`
+//! y `pr-final`, y F4-8 `apartada`). Se escribe por el punto unico de escritura
 //! ([`crate::estado::transaccion`]) con su CAS: un segundo lanzamiento con
 //! el mismo nombre y otras tareas se rechaza.
 //!
@@ -29,7 +29,7 @@ pub fn ruta(nombre: &str) -> String {
 #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
 #[serde(deny_unknown_fields)]
 pub struct Evento {
-    /// `lanzado`, `empezada`, `integrada`, `parada` o `pr-final`.
+    /// `lanzado`, `empezada`, `integrada`, `parada`, `apartada` o `pr-final`.
     pub evento: String,
     /// Instante ISO.
     pub fecha: String,
@@ -42,7 +42,7 @@ pub struct Evento {
     /// El PR (`integrada`, `pr-final`).
     #[serde(default, skip_serializing_if = "Option::is_none")]
     pub pr: Option<u64>,
-    /// Por que paro (`parada`).
+    /// Por que paro (`parada`) o se aparto (`apartada`).
     #[serde(default, skip_serializing_if = "Option::is_none")]
     pub motivo: Option<String>,
 }
@@ -115,21 +115,42 @@ impl Diario {
         s
     }
 
-    /// Las tareas integradas segun el diario, con su sha, en orden.
-    pub fn integradas(&self) -> Vec<(&str, &str)> {
+    /// `(id, dato)` de los eventos `clase` que tienen ambos, en orden.
+    fn de_clase<'d>(
+        &'d self,
+        clase: &str,
+        dato: fn(&Evento) -> Option<&str>,
+    ) -> Vec<(&'d str, &'d str)> {
         self.eventos
             .iter()
-            .filter(|e| e.evento == INTEGRADA)
-            .filter_map(|e| Some((e.id.as_deref()?, e.sha.as_deref()?)))
+            .filter(|e| e.evento == clase)
+            .filter_map(|e| Some((e.id.as_deref()?, dato(e)?)))
             .collect()
     }
 
+    /// Los IDs de `pares`, en orden.
+    fn ids(pares: &[(&str, &str)]) -> Vec<String> {
+        pares.iter().map(|(id, _)| (*id).to_owned()).collect()
+    }
+
+    /// Las tareas integradas segun el diario, con su sha, en orden.
+    pub fn integradas(&self) -> Vec<(&str, &str)> {
+        self.de_clase(INTEGRADA, |e| e.sha.as_deref())
+    }
+
     /// Los IDs de las integradas segun el diario, en orden.
     pub fn ids_integradas(&self) -> Vec<String> {
-        self.integradas()
-            .iter()
-            .map(|(id, _)| (*id).to_owned())
-            .collect()
+        Self::ids(&self.integradas())
+    }
+
+    /// Las tareas apartadas segun el diario, con su motivo, en orden.
+    pub fn apartadas(&self) -> Vec<(&str, &str)> {
+        self.de_clase(APARTADA, |e| e.motivo.as_deref())
+    }
+
+    /// Los IDs de las apartadas segun el diario, en orden.
+    pub fn ids_apartadas(&self) -> Vec<String> {
+        Self::ids(&self.apartadas())
     }
 
     /// El PR final, si se abrio.
@@ -156,6 +177,9 @@ pub const EMPEZADA: &str = "empezada";
 pub const INTEGRADA: &str = "integrada";
 /// Evento de una parada del lote.
 pub const PARADA: &str = "parada";
+/// Evento de una tarea apartada del lote (con `motivo`; sus dependientes,
+/// con `depende-de-apartada`).
+pub const APARTADA: &str = "apartada";
 /// Evento del PR final contra `develop`.
 pub const PR_FINAL: &str = "pr-final";
 
@@ -239,15 +263,15 @@ impl Operacion for Lanzar {
     }
 }
 
-/// Anade un evento al diario del lote (sin repetir uno igual). Con
-/// `empezada`, reserva la tarea: `base: lote/<nombre>` en su `tarea.md`,
-/// solo si aun no tiene rama de trabajo (`planificada` o `en-diseno`) y no
-/// es de otro lote.
+/// Anade eventos al diario del lote en una sola transaccion (una cascada de
+/// `apartada` no queda a medias), sin repetir uno igual. Con `empezada`,
+/// reserva la tarea: `base: lote/<nombre>` en su `tarea.md`, solo si aun no
+/// tiene rama de trabajo (`planificada` o `en-diseno`) y no es de otro lote.
 pub struct Anotar {
     /// Nombre del lote.
     pub nombre: String,
-    /// El evento.
-    pub evento: Evento,
+    /// Los eventos, en el orden en que se anotan.
+    pub eventos: Vec<Evento>,
 }
 
 impl Operacion for Anotar {
@@ -256,12 +280,11 @@ impl Operacion for Anotar {
     }
 
     fn anotacion(&self) -> String {
-        format!(
-            "{OPERACION}|{}|{}|{}",
-            self.nombre,
-            self.evento.evento,
-            self.evento.id.as_deref().unwrap_or("-")
-        )
+        let mut s = format!("{OPERACION}|{}", self.nombre);
+        for e in &self.eventos {
+            s.push_str(&format!("|{}|{}", e.evento, e.id.as_deref().unwrap_or("-")));
+        }
+        s
     }
 
     fn exige_red(&self) -> bool {
@@ -276,22 +299,29 @@ impl Operacion for Anotar {
             ));
         };
         let mut cambios = Vec::new();
-        if self.evento.evento == EMPEZADA
-            && let Some(id) = self.evento.id.as_deref()
-            && let Some(c) = reservar(estado, id, &format!("{}{}", tarea::PREFIJO_LOTE, d.nombre))?
-        {
-            cambios.push(c);
+        let mut nuevos = false;
+        let rama = format!("{}{}", tarea::PREFIJO_LOTE, d.nombre);
+        for evento in &self.eventos {
+            if evento.evento == EMPEZADA
+                && let Some(id) = evento.id.as_deref()
+                && let Some(c) = reservar(estado, id, &rama)?
+            {
+                cambios.push(c);
+            }
+            // Un evento igual al ultimo de su clase no se repite (repetir la
+            // orden converge).
+            let repetido = d
+                .eventos
+                .iter()
+                .rev()
+                .find(|e| e.evento == evento.evento && e.id == evento.id)
+                .is_some_and(|e| e.clave() == evento.clave());
+            if !repetido {
+                d.eventos.push(evento.clone());
+                nuevos = true;
+            }
         }
-        // Un evento igual al ultimo de su clase no se repite (repetir la
-        // orden converge).
-        let repetido = d
-            .eventos
-            .iter()
-            .rev()
-            .find(|e| e.evento == self.evento.evento && e.id == self.evento.id)
-            .is_some_and(|e| e.clave() == self.evento.clave());
-        if !repetido {
-            d.eventos.push(self.evento.clone());
+        if nuevos {
             cambios.push(Cambio::nuevo(ruta(&d.nombre), d.texto()));
         }
         Ok(cambios)
diff --git a/crates/tc2/src/lote/mod.rs b/crates/tc2/src/lote/mod.rs
index d49f26b3..ca89dd94 100644
--- a/crates/tc2/src/lote/mod.rs
+++ b/crates/tc2/src/lote/mod.rs
@@ -17,11 +17,15 @@
 //! - `tarea`: un paso de [`auto::auto_con`] en modo `automatico` (D4a); lo
 //!   que siga (`accion=continuar`, con `delegar=`) pasa tal cual a quien
 //!   llama; `merge-pr` en verde se integra (`integrar-en-lote` con el sha
-//!   revisado, tras comprobar que la rama en `origin` sigue en el); cualquier
-//!   otra parada **para el lote** (D3a: apartar, presupuesto, `--reanudar` e
-//!   informe son de TASK-087);
-//! - `final`: con todas integradas, el PR de `lote/<nombre>` contra
-//!   `develop` (`pr-final`); `fin`: ya abierto, lo mergea la persona.
+//!   revisado, tras comprobar que la rama en `origin` sigue en el); una
+//!   parada de la tarea ([`paso::efecto`], D6 de TASK-087) la aparta con sus
+//!   dependientes (`apartar`, una transaccion) y el lote sigue; cualquier
+//!   otra **para el lote** (presupuesto, `--reanudar` e informe son de otras
+//!   partes de TASK-087);
+//! - `final`: con todas integradas o apartadas (y alguna integrada), el PR
+//!   de `lote/<nombre>` contra `develop` (`pr-final`); sin ninguna
+//!   integrada, para con `nada-que-integrar`; `fin`: ya abierto, lo mergea
+//!   la persona.
 //!
 //! Antes de cualquier paso, [`primer_padre::integradas`] (D3a de F1-16): un
 //! commit ajeno en `lote/<nombre>` para el lote y el PR final no se abre.
@@ -34,14 +38,15 @@
 //! sigue.
 //!
 //! Linea: `lote <resultado> nombre= etapa= accion= [tarea=] [motivo=] [pr=]
-//! [orden=] [fuera=] [progreso=]` y, en `etapa=tarea`, las claves de `auto`.
+//! [orden=] [fuera=] [apartadas=] [progreso=]` y, en `etapa=tarea`, las
+//! claves de `auto`.
 
 pub mod diario;
 pub mod paso;
 pub mod planificar;
 mod primer_padre;
 
-use std::collections::BTreeMap;
+use std::collections::{BTreeMap, BTreeSet};
 
 use crate::carril::Accion;
 use crate::contrato::{Informe, Resultado};
@@ -55,7 +60,7 @@ use crate::revision;
 use crate::tarea::{Cuerpo, PREFIJO_LOTE, Tarea};
 
 use diario::{Anotar, Diario, Evento, Lanzar};
-use paso::{Hechos, Paso, TrasAuto};
+use paso::{Efecto, Hechos, Paso, TrasAuto};
 
 /// Nombre de la orden.
 pub const NOMBRE: &str = "lote";
@@ -224,6 +229,21 @@ fn integradas_con(diario: Option<&Diario>, recien: Option<&str>) -> Vec<String>
     v
 }
 
+/// Las apartadas del progreso: lo que no entra (`fuera`, de `planificar`) y
+/// las apartadas del diario con su motivo, sin repetir una tarea.
+fn fuera_con_apartadas<'a>(
+    fuera: &'a [(String, &'static str)],
+    diario: Option<&'a Diario>,
+) -> Vec<(String, &'a str)> {
+    let mut v: Vec<(String, &str)> = fuera.iter().map(|(id, m)| (id.clone(), *m)).collect();
+    for (id, m) in diario.map(Diario::apartadas).unwrap_or_default() {
+        if !v.iter().any(|(x, _)| x == id) {
+            v.push((id.to_owned(), m));
+        }
+    }
+    v
+}
+
 /// `i` con `progreso=no-escrito` si el progreso no se pudo escribir ni
 /// borrar (`hecho` falso); el paso sigue igual.
 fn con_no_escrito(i: Informe, hecho: bool) -> Informe {
@@ -361,21 +381,31 @@ impl<'a> Lote<'a> {
             .filter(|(t, _)| t.base.as_deref() == Some(self.rama.as_str()))
             .map(|(t, _)| t.id.clone())
             .collect();
+        let apartadas = match &self.diario {
+            Some(d) if pr_final.is_none() => d.ids_apartadas(),
+            _ => Vec::new(),
+        };
         let h = Hechos {
             rama_creada,
             orden: &self.plan.orden,
             integradas: &integradas,
+            apartadas: &apartadas,
             reservadas: &reservadas,
             pr_final,
         };
         match paso::siguiente_paso(&h) {
             Paso::CrearRama => self.crear_rama(),
             Paso::Reservar(id) => {
-                self.anotar(Evento::nuevo(diario::EMPEZADA, self.e.base.ahora).de(&id))?;
+                self.anotar(vec![
+                    Evento::nuevo(diario::EMPEZADA, self.e.base.ahora).de(&id),
+                ])?;
                 Ok(linea(Resultado::Ok, "reservar", Accion::Continuar).con("tarea", id))
             }
-            Paso::Tarea(id) => self.tarea(&id),
-            Paso::Final => self.final_(),
+            Paso::Tarea(id) => self.tarea(&id).map(|i| self.apartar_o_parar(&id, i)),
+            Paso::Final => self.final_(&integradas),
+            Paso::NadaQueIntegrar => {
+                Ok(self.con_plan(self.parar("nada-que-integrar", Mensaje::nuevo(&txt::NADA))))
+            }
             Paso::Fin(pr) => Ok(linea(Resultado::Esperando, "fin", Accion::Detener)
                 .con("motivo", "merge-pr")
                 .con("pr", pr.to_string())),
@@ -412,17 +442,23 @@ impl<'a> Lote<'a> {
         else {
             return false;
         };
+        let apartadas = self
+            .diario
+            .as_ref()
+            .map(Diario::ids_apartadas)
+            .unwrap_or_default();
         let hechos = Hechos {
             rama_creada: true,
             orden: &self.plan.orden,
             integradas: &integradas,
+            apartadas: &apartadas,
             reservadas: &[],
             pr_final: None,
         };
         let p = crate::progreso::lote::calcular(
             &self.p.nombre,
             &hechos,
-            &self.plan.fuera,
+            &fuera_con_apartadas(&self.plan.fuera, self.diario.as_ref()),
             &self.tareas,
             &h,
             b.ahora,
@@ -440,13 +476,71 @@ impl<'a> Lote<'a> {
         }
     }
 
-    fn anotar(&self, evento: Evento) -> Result<(), Informe> {
+    /// Anota `eventos` en el diario, en una sola transaccion.
+    fn anotar(&self, eventos: Vec<Evento>) -> Result<(), Informe> {
         self.escribir(&Anotar {
             nombre: self.p.nombre.clone(),
-            evento,
+            eventos,
         })
     }
 
+    /// El punto unico de decision ante una parada de la tarea `id` (la
+    /// linea `i` de [`Self::tarea`] o de [`Self::integrar`]; las demas pasan
+    /// tal cual). Si su motivo es de la tarea ([`paso::efecto`]), la aparta
+    /// con sus dependientes del lote (`depende-de-apartada`) en una sola
+    /// transaccion y el lote sigue (`etapa=apartar accion=continuar`); si
+    /// no, para el lote y anota `parada`. Si el diario no se puede escribir,
+    /// la parada queda con `diario=no-escrito` (la llamada siguiente vuelve
+    /// a decidir).
+    fn apartar_o_parar(&self, id: &str, i: Informe) -> Informe {
+        if i.valor("etapa") != Some("parar") {
+            return i;
+        }
+        let ahora = self.e.base.ahora;
+        let motivo = i.valor("motivo").unwrap_or_default().to_owned();
+        let evento = |evento: &str, tarea: &str, motivo: &str| {
+            let mut e = Evento::nuevo(evento, ahora).de(tarea);
+            e.motivo = Some(motivo.to_owned());
+            e
+        };
+        match paso::efecto(&motivo) {
+            Efecto::Apartar(m) => {
+                let del_lote: Vec<&Tarea> = self
+                    .tareas
+                    .iter()
+                    .map(|(t, _)| t)
+                    .filter(|t| self.plan.orden.contains(&t.id))
+                    .collect();
+                let semilla = BTreeSet::from([id.to_owned()]);
+                let mut apartadas = vec![id.to_owned()];
+                apartadas.extend(planificar::arrastrar(&del_lote, &semilla));
+                let eventos = apartadas
+                    .iter()
+                    .map(|a| {
+                        let m = if a == id { m } else { "depende-de-apartada" };
+                        evento(diario::APARTADA, a, m)
+                    })
+                    .collect();
+                if self.anotar(eventos).is_err() {
+                    return i.con("diario", "no-escrito");
+                }
+                linea(Resultado::Ok, "apartar", Accion::Continuar)
+                    .con("tarea", id)
+                    .con("motivo", m)
+                    .con_lista("apartadas", apartadas)
+            }
+            Efecto::Parar => {
+                if self
+                    .anotar(vec![evento(diario::PARADA, id, &motivo)])
+                    .is_err()
+                {
+                    return i.con("diario", "no-escrito");
+                }
+                i
+            }
+        }
+    }
+
     /// El diario (`lanzado`) y `lote/<nombre>` en `origin` desde
     /// `origin/develop`, con el agente.
     fn crear_rama(&self) -> Result<Informe, Informe> {
@@ -514,11 +608,6 @@ impl<'a> Lote<'a> {
                         .filter(|(k, _)| !["id", "accion", "motivo"].contains(&k.as_str())),
                 );
                 i.diagnostico = a.diagnostico;
-                let mut e = Evento::nuevo(diario::PARADA, self.e.base.ahora).de(id);
-                e.motivo = Some(motivo);
-                if self.anotar(e).is_err() {
-                    i = i.con("diario", "no-escrito");
-                }
                 Ok(i)
             }
             TrasAuto::Integrar { pr, sha } => self.integrar(id, pr, &sha),
@@ -561,7 +650,7 @@ impl<'a> Lote<'a> {
         let mut e = Evento::nuevo(diario::INTEGRADA, b.ahora).de(id);
         e.sha = Some(sha.to_owned());
         e.pr = Some(pr);
-        self.anotar(e)?;
+        self.anotar(vec![e])?;
         let mut i = linea(Resultado::Ok, "integrar", Accion::Continuar)
             .con("tarea", id)
             .con("pr", pr.to_string());
@@ -572,16 +661,16 @@ impl<'a> Lote<'a> {
     }
 
     /// El PR de `lote/<nombre>` contra `develop` con el agente; lo mergea la
-    /// persona (`merge-pr`, F1-6 decision 4).
-    fn final_(&self) -> Result<Informe, Informe> {
+    /// persona (`merge-pr`, F1-6 decision 4). El cuerpo enumera solo las
+    /// `integradas` (Dc3 de TASK-087b: las apartadas no van en el PR).
+    fn final_(&self, integradas: &[String]) -> Result<Informe, Informe> {
         let p = (self.e.conectar)()?;
-        let titulo = format!("Lote {}: {} tareas", self.p.nombre, self.plan.orden.len());
+        let titulo = format!("Lote {}: {} tareas", self.p.nombre, integradas.len());
         let cuerpo = format!(
             "Lote `{}` ({}), abierto por `tc2 lote` (F4-7).\n\n{}\n",
             self.p.nombre,
             self.rama,
-            self.plan
-                .orden
+            integradas
                 .iter()
                 .map(|id| format!("- {id}"))
                 .collect::<Vec<_>>()
@@ -593,7 +682,7 @@ impl<'a> Lote<'a> {
         };
         let mut e = Evento::nuevo(diario::PR_FINAL, self.e.base.ahora);
         e.pr = Some(pr);
-        self.anotar(e)?;
+        self.anotar(vec![e])?;
         Ok(self.con_plan(
             linea(Resultado::Esperando, "final", Accion::Detener)
                 .con("motivo", "merge-pr")
@@ -735,4 +824,38 @@ mod tests {
         );
         assert_eq!(mal.resultado, Resultado::Ok);
     }
+
+    /// C4 de TASK-087b: el progreso lista las apartadas del diario, con su
+    /// motivo, junto a las de `fuera`, sin repetir.
+    #[test]
+    fn progreso_con_apartadas() {
+        let mut d = Lanzar::nuevo(
+            "noche",
+            &"a".repeat(40),
+            &["TASK-001".to_owned(), "TASK-002".to_owned()],
+            0,
+        )
+        .diario;
+        for (id, m) in [
+            ("TASK-001", "tope-con-bloqueantes"),
+            ("TASK-002", "depende-de-apartada"),
+            ("TASK-002", "depende-de-apartada"),
+        ] {
+            let mut e = Evento::nuevo(diario::APARTADA, 60).de(id);
+            e.motivo = Some(m.to_owned());
+            d.eventos.push(e);
+        }
+        let fuera = [("TASK-009".to_owned(), "plan-sin-firmar")];
+        let v = fuera_con_apartadas(&fuera, Some(&d));
+        let v: Vec<(&str, &str)> = v.iter().map(|(i, m)| (i.as_str(), *m)).collect();
+        assert_eq!(
+            v,
+            [
+                ("TASK-009", "plan-sin-firmar"),
+                ("TASK-001", "tope-con-bloqueantes"),
+                ("TASK-002", "depende-de-apartada"),
+            ]
+        );
+        assert_eq!(fuera_con_apartadas(&fuera, None).len(), 1);
+    }
 }
diff --git a/crates/tc2/src/lote/paso.rs b/crates/tc2/src/lote/paso.rs
index bdeabda4..0f0a88fd 100644
--- a/crates/tc2/src/lote/paso.rs
+++ b/crates/tc2/src/lote/paso.rs
@@ -6,8 +6,8 @@
 //! (divergencia 11 de F1-16): `merge-pr` con el PR en verde pasa a
 //! `integrar`; `continuar` sigue (delegar, esperar el check); cualquier otra
 //! parada (tope de rondas, subida de carril, vuelve a plan, un fallo del
-//! entorno, una guarda) **para el lote** (D3a de TASK-086: apartar en
-//! cascada es de TASK-087).
+//! entorno, una guarda) sale como `TrasAuto::Parar` y [`efecto`] decide si
+//! aparta la tarea (y sus dependientes) o para el lote (D6 de TASK-087).
 
 use crate::contrato::{Informe, Resultado};
 use crate::git::es_sha;
@@ -21,8 +21,11 @@ pub enum Paso {
     Reservar(String),
     /// Un paso de `auto` sobre la tarea.
     Tarea(String),
-    /// Todas integradas: abrir el PR del lote contra `develop`.
+    /// Todas integradas o apartadas, con al menos una integrada: abrir el PR
+    /// del lote contra `develop`.
     Final,
+    /// Todas apartadas, ninguna integrada: no hay PR que abrir.
+    NadaQueIntegrar,
     /// PR final abierto: lo mergea la persona.
     Fin(u64),
 }
@@ -36,13 +39,15 @@ pub struct Hechos<'a> {
     pub orden: &'a [String],
     /// Las integradas en el primer padre de `lote/<nombre>`.
     pub integradas: &'a [String],
+    /// Las apartadas segun el diario (con sus dependientes).
+    pub apartadas: &'a [String],
     /// Las que ya tienen `base: lote/<nombre>`.
     pub reservadas: &'a [String],
     /// El PR final, si el diario lo anota.
     pub pr_final: Option<u64>,
 }
 
-/// El paso que toca.
+/// El paso que toca: la primera del orden ni integrada ni apartada.
 pub fn siguiente_paso(h: &Hechos<'_>) -> Paso {
     if let Some(pr) = h.pr_final {
         return Paso::Fin(pr);
@@ -50,13 +55,42 @@ pub fn siguiente_paso(h: &Hechos<'_>) -> Paso {
     if !h.rama_creada {
         return Paso::CrearRama;
     }
-    match h.orden.iter().find(|id| !h.integradas.contains(id)) {
+    match h
+        .orden
+        .iter()
+        .find(|id| !h.integradas.contains(id) && !h.apartadas.contains(id))
+    {
         Some(id) if !h.reservadas.contains(id) => Paso::Reservar(id.clone()),
         Some(id) => Paso::Tarea(id.clone()),
+        None if h.integradas.is_empty() => Paso::NadaQueIntegrar,
         None => Paso::Final,
     }
 }
 
+/// Lo que hace una parada de una tarea del lote.
+#[derive(Debug, Clone, Copy, PartialEq, Eq)]
+pub enum Efecto {
+    /// Apartar la tarea (y sus dependientes) con ese motivo y seguir.
+    Apartar(&'static str),
+    /// Parar el lote.
+    Parar,
+}
+
+/// El efecto de la parada `motivo` de una tarea (D6 de TASK-087): lista
+/// cerrada de los motivos que son de la tarea y no del entorno ni del lote;
+/// cualquier otro, o uno desconocido, para el lote (lo seguro).
+pub fn efecto(motivo: &str) -> Efecto {
+    match motivo {
+        "sin-verde" => Efecto::Apartar("verificacion-en-rojo"),
+        "tope-de-rondas" => Efecto::Apartar("tope-con-bloqueantes"),
+        "subida-de-carril" => Efecto::Apartar("carril-subio"),
+        "vuelve-a-plan" => Efecto::Apartar("decide-durante-el-lote"),
+        "interferida-rama" => Efecto::Apartar("interferida-rama"),
+        "interferida-cas" => Efecto::Apartar("interferida-cas"),
+        _ => Efecto::Parar,
+    }
+}
+
 /// Lo que toca tras un paso de `auto` de la tarea en curso.
 #[derive(Debug, Clone, PartialEq, Eq)]
 pub enum TrasAuto {
@@ -165,6 +199,7 @@ mod tests {
                 rama_creada: creada,
                 orden: &orden,
                 integradas,
+                apartadas: &[],
                 reservadas,
                 pr_final: pr,
             })
@@ -190,4 +225,63 @@ mod tests {
         // Con el PR final abierto, fin aunque la rama ya no este.
         assert_eq!(h(false, &[], &[], Some(30)), Paso::Fin(30));
     }
+
+    /// C1 de TASK-087b: los seis motivos de tarea de la D6 apartan, cada uno
+    /// con su nombre.
+    #[test]
+    fn efecto_de_cada_motivo() {
+        for (motivo, apartada) in [
+            ("sin-verde", "verificacion-en-rojo"),
+            ("tope-de-rondas", "tope-con-bloqueantes"),
+            ("subida-de-carril", "carril-subio"),
+            ("vuelve-a-plan", "decide-durante-el-lote"),
+            ("interferida-rama", "interferida-rama"),
+            ("interferida-cas", "interferida-cas"),
+        ] {
+            assert_eq!(efecto(motivo), Efecto::Apartar(apartada), "{motivo}");
+        }
+    }
+
+    /// C2 de TASK-087b: lo del entorno, del lote o desconocido para el lote.
+    #[test]
+    fn lo_del_lote_para() {
+        for motivo in [
+            "entorno-no-responde",
+            "sin-sha-revisado",
+            "integrar-en-lote",
+            "lote-con-commits-ajenos",
+            "manifiesto-cambiado",
+            "plataforma",
+            "motivo-inventado",
+        ] {
+            assert_eq!(efecto(motivo), Efecto::Parar, "{motivo}");
+        }
+    }
+
+    /// C3 de TASK-087b: una apartada se salta; todas apartadas, nada que
+    /// integrar; una integrada y el resto apartado, el PR final.
+    #[test]
+    fn siguiente_paso_salta_apartadas() {
+        let ids = |v: &[&str]| v.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
+        let orden = ids(&["TASK-001", "TASK-002", "TASK-003"]);
+        let h = |integradas: &[String], apartadas: &[String]| {
+            siguiente_paso(&Hechos {
+                rama_creada: true,
+                orden: &orden,
+                integradas,
+                apartadas,
+                reservadas: &[],
+                pr_final: None,
+            })
+        };
+        assert_eq!(
+            h(&[], &ids(&["TASK-001"])),
+            Paso::Reservar("TASK-002".to_owned())
+        );
+        assert_eq!(h(&[], &orden), Paso::NadaQueIntegrar);
+        assert_eq!(
+            h(&ids(&["TASK-002"]), &ids(&["TASK-001", "TASK-003"])),
+            Paso::Final
+        );
+    }
 }
diff --git a/crates/tc2/src/lote/planificar.rs b/crates/tc2/src/lote/planificar.rs
index a8663a3f..cc8d6d09 100644
--- a/crates/tc2/src/lote/planificar.rs
+++ b/crates/tc2/src/lote/planificar.rs
@@ -65,6 +65,32 @@ fn motivo(
     externa_pendiente.then_some("dependencia-externa-sin-terminar")
 }
 
+/// Los dependientes transitivos de `semilla` entre `pedidas`, en el orden
+/// de `pedidas` y sin la semilla: lo que no entra en el lote
+/// (`planificar`) o se aparta durante el lote (`tc2 lote`) los arrastra.
+/// O(N²) con N <= [`super::MAX_TAREAS`].
+pub(crate) fn arrastrar(pedidas: &[&Tarea], semilla: &BTreeSet<String>) -> Vec<String> {
+    let mut fuera = semilla.clone();
+    loop {
+        let nuevas: Vec<String> = pedidas
+            .iter()
+            .filter(|t| !fuera.contains(&t.id))
+            .filter(|t| t.dependencias.iter().any(|d| fuera.contains(d)))
+            .map(|t| t.id.clone())
+            .collect();
+        if nuevas.is_empty() {
+            break;
+        }
+        fuera.extend(nuevas);
+    }
+    // En el orden de `pedidas`, no en el de las vueltas.
+    pedidas
+        .iter()
+        .filter(|t| fuera.contains(&t.id) && !semilla.contains(&t.id))
+        .map(|t| t.id.clone())
+        .collect()
+}
+
 /// El plan del lote de la rama `rama_lote` con las tareas `pedidas` (en el
 /// orden pedido), el estado de sus dependencias de fuera y la
 /// configuracion. El orden sale de [`grafo::orden_de_trabajo`] (empate por
@@ -81,19 +107,9 @@ pub fn planificar(
         .filter_map(|t| Some((t.id.clone(), motivo(t, rama_lote, &ids, externas, config)?)))
         .collect();
     // Lo que no entra arrastra a sus dependientes del lote.
-    loop {
-        let nuevas: Vec<String> = pedidas
-            .iter()
-            .filter(|t| !fuera.contains_key(&t.id))
-            .filter(|t| t.dependencias.iter().any(|d| fuera.contains_key(d)))
-            .map(|t| t.id.clone())
-            .collect();
-        if nuevas.is_empty() {
-            break;
-        }
-        for id in nuevas {
-            fuera.insert(id, "depende-de-fuera");
-        }
+    let semilla: BTreeSet<String> = fuera.keys().cloned().collect();
+    for id in arrastrar(pedidas, &semilla) {
+        fuera.insert(id, "depende-de-fuera");
     }
     let nodos: Vec<Nodo> = pedidas
         .iter()
diff --git a/crates/tc2/src/progreso/lote.rs b/crates/tc2/src/progreso/lote.rs
index 6d997fa1..a300c702 100644
--- a/crates/tc2/src/progreso/lote.rs
+++ b/crates/tc2/src/progreso/lote.rs
@@ -9,8 +9,8 @@
 //! escritores, y entre dos tareas no hay progreso de tarea.
 //!
 //! Lleva lo que la vista necesita sin recorrer el historico (L1): la tarea
-//! actual y su posicion, cuantas faltan (las no integradas, la actual
-//! incluida), las apartadas, el total estimado de la actual y la suma
+//! actual y su posicion, cuantas faltan (las ni integradas ni apartadas, la
+//! actual incluida), las apartadas, el total estimado de la actual y la suma
 //! remuestreada de las siguientes ([`crate::estimacion::suma_remuestreada`]).
 //! La hora de fin la pone la vista: ahora + lo que falta de la actual (de su
 //! propio fichero, en vivo) + la suma de las siguientes, con el aviso de que
@@ -49,15 +49,15 @@ pub struct ProgresoLote {
     pub version: u32,
     /// `<nombre>` de `lote/<nombre>`.
     pub nombre: String,
-    /// La primera no integrada del orden; `None` con todas integradas.
+    /// La primera ni integrada ni apartada del orden; `None` si no queda.
     pub actual: Option<String>,
     /// Posicion de la actual en el orden, desde 1 (0 sin actual).
     pub posicion: usize,
     /// Tareas que entran en el lote.
     pub total: usize,
-    /// Las no integradas, la actual incluida.
+    /// Las ni integradas ni apartadas, la actual incluida.
     pub faltan: usize,
-    /// `(id, motivo)` de las que no entran.
+    /// `(id, motivo)` de las que no entran y de las apartadas.
     pub apartadas: Vec<(String, String)>,
     /// Mediana y p80 de la suma remuestreada de las siguientes a la actual
     /// con estimacion; `None` si ninguna la tiene.
@@ -110,8 +110,9 @@ impl ProgresoLote {
 }
 
 /// `calcular(nombre, hechos, fuera, tareas, historico, ahora)` (puro): el
-/// progreso del lote `nombre` con el orden y las integradas de `hechos`, lo
-/// que no entra (`fuera`, el de `planificar`) y las tareas con su cuerpo.
+/// progreso del lote `nombre` con el orden, las integradas y las apartadas
+/// de `hechos`, lo que no entra (`fuera`: el de `planificar` mas las
+/// apartadas del diario) y las tareas con su cuerpo.
 /// La distribucion de cada siguiente son los totales reales de sus
 /// parecidas (la misma cascada de `estimar`).
 pub fn calcular(
@@ -125,7 +126,7 @@ pub fn calcular(
     let pendientes: Vec<&String> = hechos
         .orden
         .iter()
-        .filter(|id| !hechos.integradas.contains(id))
+        .filter(|id| !hechos.integradas.contains(id) && !hechos.apartadas.contains(id))
         .collect();
     let actual = pendientes.first().map(|id| (*id).clone());
     let posicion = actual
@@ -347,6 +348,7 @@ pub(crate) mod tests {
             rama_creada: true,
             orden: &orden,
             integradas: &integradas,
+            apartadas: &[],
             reservadas: &[],
             pr_final: None,
         };
@@ -435,6 +437,40 @@ pub(crate) mod tests {
         );
     }
 
+    /// C4 de TASK-087b: una apartada no cuenta en `faltan` ni es la actual;
+    /// sale entre las apartadas con su motivo.
+    #[test]
+    fn faltan_sin_apartadas() {
+        let tareas: Vec<(Tarea, Cuerpo)> = (101..=103)
+            .map(|n| {
+                let (mut t, c) = tarea(PLANIFICADA, &[]);
+                t.id = format!("TASK-{n}");
+                (t, c)
+            })
+            .collect();
+        let orden = ids(&["TASK-101", "TASK-102", "TASK-103"]);
+        let apartadas = ids(&["TASK-101"]);
+        let hechos = Hechos {
+            rama_creada: true,
+            orden: &orden,
+            integradas: &[],
+            apartadas: &apartadas,
+            reservadas: &[],
+            pr_final: None,
+        };
+        let fuera = [("TASK-101".to_owned(), "tope-con-bloqueantes")];
+        let p = calcular("noche", &hechos, &fuera, &tareas, &Historico::default(), T0);
+        assert!(p.valido(), "{p:?}");
+        assert_eq!(
+            (p.actual.as_deref(), p.posicion, p.total, p.faltan),
+            (Some("TASK-102"), 2, 3, 2)
+        );
+        assert_eq!(
+            p.apartadas,
+            [("TASK-101".to_owned(), "tope-con-bloqueantes".to_owned())]
+        );
+    }
+
     /// T6 de TASK-088: lo que no tiene la forma de este `tc2` no da tramo
     /// (otra version, a medias, un nombre que no es el del fichero o con
     /// control, enorme); el tramo sale saneado aunque el nombre traiga ANSI
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-087b/planificacion/brainstorm/peticion-plan-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-087b/planificacion/plan-final.md                 |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-087b/tarea.md                                    | 11 +++++++++--
 3 files changed, 9 insertions(+), 2 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/lote.rs"
````

````
crates/tc2/tests/lote.rs | 135 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++-----------------------
 1 file changed, 112 insertions(+), 23 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `de_clase` (crates/tc2/src/lote/diario.rs:119) ~ `de_clase` (crates/tc2/tests/init.rs:108)
- `ids` (crates/tc2/src/lote/diario.rs:132) ~ `ids` (crates/tc2/src/estimacion/mod.rs:143), `ids` (crates/tc2/src/grafo.rs:378), `ids` (crates/tc2/src/hallazgos/ronda.rs:415) y 5 mas
- `integradas` (crates/tc2/src/lote/diario.rs:137) ~ `integradas` (crates/tc2/src/lote/primer_padre.rs:21), `integradas_en` (crates/tc2/src/lote/diario.rs:181), `integradas_de` (crates/tc2/src/lote/primer_padre.rs:134)
- `anotar` (crates/tc2/src/lote/mod.rs:480) ~ `anotar` (crates/tc2/src/estado/frescura.rs:323), `Anotar` (crates/tc2/src/lote/diario.rs:246), `anotar` (crates/tc2/src/plan/operacion.rs:189) y 4 mas
- `Efecto` (crates/tc2/src/lote/paso.rs:72) ~ `Efecto` (crates/tc2/src/desinstalar/mod.rs:136), `Efecto` (crates/tc2/src/init/mod.rs:123)
- `efecto` (crates/tc2/src/lote/paso.rs:82) ~ `Efecto` (crates/tc2/src/desinstalar/mod.rs:136), `Efecto` (crates/tc2/src/init/mod.rs:123)

### Posible duplicacion dentro de la tarea

Definiciones nuevas parecidas entre si: la misma tarea puede estar escribiendo dos veces lo mismo.

- `Efecto` (crates/tc2/src/lote/paso.rs:72) ~ `efecto` (crates/tc2/src/lote/paso.rs:82)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `integradas` (crates/tc2/src/lote/diario.rs:137) ~ `apartadas` (crates/tc2/src/lote/diario.rs:147): 100 %

