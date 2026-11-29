# Peticion de revision — TASK-120 (ronda 1)

- Tarea: TASK-120 — Seguimiento de F3-2: menores aceptados de tc2 import
- Rama revisada: fix/task-120-seguimiento-de-f3-2-menores-aceptados-de
- Rama base: develop
- Commit revisado (HEAD): 0a9fde1b47e49f84ba2ba8a5039bcf0c1ce3bdbb
- Fecha: 2026-11-29
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-120 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-120/tarea.md
- tareas/03-en-revision/TASK-120/planificacion/
- crates/tc2/src/alta.rs
- crates/tc2/src/estado/tareas.rs
- crates/tc2/src/i18n/catalogo/importar.rs
- crates/tc2/src/importar/fichero.rs
- crates/tc2/src/importar/mod.rs
- crates/tc2/src/lib.rs
- crates/tc2/tests/importar.rs

## Commits a revisar (git log develop..HEAD)

````
0a9fde1 fix(TASK-120): resultado y autorrevision
56820e2 fix(TASK-120): menores aceptados de tc2 import
a429f62 chore(TASK-120): tarea en curso
````

## Diff de tu dominio (7 fichero(s) de 8; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/alta.rs b/crates/tc2/src/alta.rs
index d998a8c..b1347c2 100644
--- a/crates/tc2/src/alta.rs
+++ b/crates/tc2/src/alta.rs
@@ -315,6 +315,7 @@ pub struct Alta {
     ahora: u64,
     commits: Commits,
     estimacion: RefCell<Option<Estimacion>>,
+    descartadas: RefCell<Vec<String>>,
 }
 
 impl Alta {
@@ -343,6 +344,7 @@ impl Alta {
             ahora: crate::fecha::ahora(),
             commits: Commits::vacios(),
             estimacion: RefCell::new(None),
+            descartadas: RefCell::new(Vec::new()),
         }
     }
 
@@ -383,6 +385,11 @@ impl Alta {
     pub fn parecidas(&self) -> Vec<Parecida> {
         self.parecidas.borrow().clone()
     }
+
+    /// Dependencias descartadas vistas en el ultimo intento (TASK-120).
+    pub fn descartadas(&self) -> Vec<String> {
+        self.descartadas.borrow().clone()
+    }
 }
 
 impl Operacion for Alta {
@@ -419,8 +426,10 @@ impl Operacion for Alta {
         // solo proceso, F2-4b) para las parecidas y el historico (F3-13).
         let leidas = crate::estado::tareas(estado, &rutas)?;
         let h = historico(&leidas, &self.commits);
+        let tareas = de_formato2(&leidas);
+        *self.descartadas.borrow_mut() = descartadas(&tareas, &self.entrada.dependencias);
         let a = altas(
-            &de_formato2(&leidas),
+            &tareas,
             &ids,
             std::slice::from_ref(&self.entrada),
             &self.fecha,
@@ -544,6 +553,35 @@ pub(crate) fn de_formato2(leidas: &[Leida]) -> Vec<Tarea> {
         .collect()
 }
 
+/// Las `dependencias` que son tareas descartadas de `tareas`, sin repetir y
+/// en su orden (TASK-120): depender de una descartada se avisa, no se
+/// rechaza (`new` e `import`).
+pub(crate) fn descartadas<'a>(
+    tareas: &[Tarea],
+    dependencias: impl IntoIterator<Item = &'a String>,
+) -> Vec<String> {
+    let mut v: Vec<String> = Vec::new();
+    for d in dependencias {
+        if !v.contains(d)
+            && tareas
+                .iter()
+                .any(|t| t.id == *d && t.estado == crate::tarea::DESCARTADA)
+        {
+            v.push(d.clone());
+        }
+    }
+    v
+}
+
+/// El aviso de dependencias descartadas (stderr con codigo 0, como el de
+/// parecidas); `None` si no hay.
+pub(crate) fn aviso_descartadas(ids: &[String]) -> Option<Mensaje> {
+    (!ids.is_empty()).then(|| {
+        Mensaje::nuevo(&crate::i18n::catalogo::importar::DEPENDENCIA_DESCARTADA)
+            .con("ids", ids.join(", "))
+    })
+}
+
 /// Tareas abiertas de `tareas` cuyo titulo se parece a `titulo`.
 fn parecidas_a(tareas: &[Tarea], titulo: &str) -> Vec<Parecida> {
     tareas
@@ -616,7 +654,7 @@ pub fn formato_id(n: u32) -> String {
 /// primer componente de `ruta`: una `task-013/` puesta a mano tambien ocupa
 /// el 13. Las carpetas con sufijo de troceo no dan numero (su parte con
 /// letra no se lee como cifras): no cuentan para el siguiente ID.
-fn numero(ruta: &str) -> Option<u32> {
+pub(crate) fn numero(ruta: &str) -> Option<u32> {
     let id = crate::tarea::id_de_carpeta(ruta.split('/').next()?)?;
     id.get(PREFIJO.len()..)?.parse().ok()
 }
@@ -1104,4 +1142,32 @@ mod tests {
         assert!(!titulo_valido("   "));
         assert!(titulo_valido("Título con ñ"));
     }
+
+    /// TASK-120 (D5): `new --dependencia` a una descartada se da de alta y
+    /// queda para el aviso, como en `import`; a una abierta, no.
+    #[test]
+    fn new_con_dependencia_descartada_avisa() {
+        use crate::estado::prueba::{self, Extra};
+        let e = prueba::estado(&[
+            (
+                "TASK-001",
+                prueba::md("TASK-001", crate::tarea::DESCARTADA, None, Extra::default()),
+            ),
+            (
+                "TASK-002",
+                prueba::md("TASK-002", crate::tarea::EN_CURSO, None, Extra::default()),
+            ),
+        ]);
+        for (deps, esperadas) in [
+            (vec!["TASK-002", "TASK-001"], vec!["TASK-001"]),
+            (vec!["TASK-002"], vec![]),
+        ] {
+            let mut entrada = Entrada::nueva("Nueva");
+            entrada.dependencias = rutas(&deps);
+            let a = Alta::con_entrada(entrada);
+            let r = a.aplicar(&e);
+            assert!(r.is_ok(), "{r:?}");
+            assert_eq!(a.descartadas(), rutas(&esperadas), "{deps:?}");
+        }
+    }
 }
diff --git a/crates/tc2/src/estado/tareas.rs b/crates/tc2/src/estado/tareas.rs
index 36111e3..b392bc2 100644
--- a/crates/tc2/src/estado/tareas.rs
+++ b/crates/tc2/src/estado/tareas.rs
@@ -1,6 +1,7 @@
 //! Los `tarea.md` de la rama de estado, de los dos formatos, leidos en un
 //! solo proceso (F2-4b). Quien los usa decide que hacer con los que no se
-//! leen: `next` los cuenta en `ilegibles=` (TASK-030 C4), el alta los salta.
+//! leen: `next` los cuenta en `ilegibles=` (TASK-030 C4), `new` los salta e
+//! `import` se rechaza con `tarea-ilegible` (TASK-120).
 
 use super::lectura::Estado;
 use super::transaccion::Fallo;
diff --git a/crates/tc2/src/i18n/catalogo/importar.rs b/crates/tc2/src/i18n/catalogo/importar.rs
index 43e0004..31c028f 100644
--- a/crates/tc2/src/i18n/catalogo/importar.rs
+++ b/crates/tc2/src/i18n/catalogo/importar.rs
@@ -30,8 +30,8 @@ crate::i18n::textos! {
         en: "the file has no «### <title>» entry. Nothing was imported",
     }
     CABECERA_SIN_CERRAR {
-        es: "la cabecera que abre «---» en la linea 1 no se cierra con otra linea «---». No se ha importado nada",
-        en: "the header opened by «---» on line 1 is not closed by another «---» line. Nothing was imported",
+        es: "la cabecera que abre «---» en la linea {linea} no se cierra con otra linea «---». No se ha importado nada",
+        en: "the header opened by «---» on line {linea} is not closed by another «---» line. Nothing was imported",
     }
     CABECERA_INVALIDA {
         es: "linea {linea} de la cabecera: solo valen «lote: <nombre>» y «sprint: <numero>», una vez cada una. No se ha importado nada",
@@ -98,8 +98,20 @@ crate::i18n::textos! {
         en: "line {linea}: the dependency «{referencia}» is neither a key of this file nor a TASK-NNN. Nothing was imported",
     }
     EXTERNA_INEXISTENTE {
-        es: "la dependencia {referencia} de «{clave}» no existe en la rama de estado. No se ha importado nada",
-        en: "the dependency {referencia} of «{clave}» does not exist in the state branch. Nothing was imported",
+        es: "linea {linea}: la dependencia {referencia} de «{clave}» no existe en la rama de estado. No se ha importado nada",
+        en: "line {linea}: the dependency {referencia} of «{clave}» does not exist in the state branch. Nothing was imported",
+    }
+    DEPENDENCIA_DESCARTADA {
+        es: "aviso: se depende de tareas descartadas: {ids}",
+        en: "warning: depending on discarded tasks: {ids}",
+    }
+    SPRINT_CERO {
+        es: "aviso: sin «sprint:» en la cabecera ni --sprint, las tareas quedan en el sprint 0",
+        en: "warning: without «sprint:» in the header or --sprint, the tasks go to sprint 0",
+    }
+    TAREA_ILEGIBLE {
+        es: "{ruta} no se puede leer (tc2 doctor lo senala): arreglalo antes de importar. No se ha importado nada",
+        en: "{ruta} cannot be read (tc2 doctor reports it): fix it before importing. Nothing was imported",
     }
     DEPENDENCIA_INEXISTENTE {
         es: "la dependencia {referencia} no existe en la rama de estado. No se ha creado nada",
diff --git a/crates/tc2/src/importar/fichero.rs b/crates/tc2/src/importar/fichero.rs
index 41bebf4..3250f95 100644
--- a/crates/tc2/src/importar/fichero.rs
+++ b/crates/tc2/src/importar/fichero.rs
@@ -21,6 +21,11 @@
 //! otro nivel cierra la entrada y sin cabecera el sprint llega por
 //! `--sprint`. A diferencia de la 0.16, una entrada mala no se salta: el
 //! lote entero se rechaza (todo o nada, F1-2).
+//!
+//! La cabecera puede llevar lineas en blanco delante y espacios tras cada
+//! `---`. Se recomienda poner `lote:`: sin el, el lote es el slug del
+//! nombre del fichero y un fichero renombrado solo reconoce lo ya importado
+//! por la clave y el titulo identico (TASK-120).
 
 use std::collections::{BTreeMap, BTreeSet};
 
@@ -178,26 +183,37 @@ pub fn grande(limites: Limites) -> ErrorLote {
     .con("limite", limites.bytes.to_string())
 }
 
-/// Cabecera `---` opcional: (lote, sprint, primera linea tras ella).
+/// Una linea `---` de la cabecera (con espacios al final tambien).
+fn es_raya(l: &str) -> bool {
+    l.trim_end() == "---"
+}
+
+/// Cabecera `---` opcional: (lote, sprint, primera linea tras ella). Puede
+/// llevar lineas en blanco delante; los numeros de linea son los del
+/// fichero (TASK-120).
 fn cabecera(lineas: &[&str]) -> Result<(Option<String>, Option<u32>, usize), ErrorLote> {
-    if lineas.first() != Some(&"---") {
+    let inicio = lineas
+        .iter()
+        .position(|l| !l.trim().is_empty())
+        .unwrap_or(lineas.len());
+    if !lineas.get(inicio).is_some_and(|l| es_raya(l)) {
         return Ok((None, None, 0));
     }
     let Some(fin) = lineas
         .iter()
-        .skip(1)
-        .position(|l| *l == "---")
-        .map(|p| p + 1)
+        .skip(inicio + 1)
+        .position(|l| es_raya(l))
+        .map(|p| p + inicio + 1)
     else {
         return Err(ErrorLote::en(
             "cabecera-sin-cerrar",
-            1,
+            inicio + 1,
             Mensaje::nuevo(&txt::CABECERA_SIN_CERRAR),
         ));
     };
     let mut nombre = None;
     let mut sprint = None;
-    for (i, l) in lineas.iter().enumerate().take(fin).skip(1) {
+    for (i, l) in lineas.iter().enumerate().take(fin).skip(inicio + 1) {
         let l = l.trim();
         if l.is_empty() || l.starts_with('#') {
             continue;
@@ -560,6 +576,40 @@ mod tests {
         }
     }
 
+    /// TASK-120 C1: `--- ` con espacio final o con lineas en blanco delante
+    /// es la cabecera; `linea=` sigue contando desde la primera del fichero.
+    #[test]
+    fn cabecera_tolerante_a_espacio_final_y_blancos_previos() {
+        for (t, linea) in [
+            ("--- \nlote: x\nsprint: 3\n--- \n### A1 a\n> o\n- c\n", 5),
+            ("\n\n---\nlote: x\n---\n### A1 a\n> o\n- c\n", 6),
+            (
+                "  \r\n---\t\r\nlote: x\r\n---\r\n### A1 a\r\n> o\r\n- c\r\n",
+                5,
+            ),
+        ] {
+            let l = ok(t);
+            assert_eq!(l.nombre.as_deref(), Some("x"), "{t:?}");
+            assert_eq!(l.entradas[0].linea, linea, "{t:?}");
+        }
+        // Una cabecera mala tras blancos da la linea del fichero.
+        for (t, m, linea) in [
+            (
+                "\n\n---\nhito: 3\n---\n### A1 a\n> o\n- c\n",
+                "cabecera-invalida",
+                "4",
+            ),
+            ("\n---\nlote: x\n", "cabecera-sin-cerrar", "2"),
+        ] {
+            let e = leer(t, Limites::default()).err();
+            assert_eq!(
+                e.map(|e| (e.motivo, e.claves)),
+                Some((m, vec![("linea", linea.to_owned())])),
+                "{t:?}"
+            );
+        }
+    }
+
     #[test]
     fn entradas_malas_rechazan_el_lote_entero() {
         for (t, m) in [
diff --git a/crates/tc2/src/importar/mod.rs b/crates/tc2/src/importar/mod.rs
index c182105..2674427 100644
--- a/crates/tc2/src/importar/mod.rs
+++ b/crates/tc2/src/importar/mod.rs
@@ -36,6 +36,7 @@ use crate::i18n::Mensaje;
 use crate::i18n::catalogo::cli as txt_cli;
 use crate::i18n::catalogo::importar as txt;
 use crate::lectura::{TextosDeFichero, fichero_o_uso};
+use crate::tarea::texto::{Parecido, parecido};
 use fichero::{EntradaLote, ErrorLote, Limites};
 
 /// Nombre de la operacion y de la orden.
@@ -51,6 +52,8 @@ pub struct Plan {
     pub existentes: Vec<String>,
     /// Tareas abiertas (de fuera del lote) con un titulo parecido.
     pub parecidas: Vec<Parecida>,
+    /// Tareas descartadas de las que depende alguna creada (TASK-120).
+    pub descartadas: Vec<String>,
 }
 
 /// Alta en bloque de las entradas de un lote.
@@ -62,8 +65,12 @@ pub struct Importar {
     fecha: String,
     ocupados: BTreeSet<u32>,
     plan: RefCell<Option<Plan>>,
+    /// (referencia, linea) de la dependencia externa que no existe en el
+    /// ultimo intento: `Fallo` no lleva claves (TASK-120).
+    rechazo: RefCell<Option<(String, usize)>>,
     ahora: u64,
     commits: crate::estimacion::Commits,
+    sin_cabecera: bool,
 }
 
 impl Importar {
@@ -76,8 +83,10 @@ impl Importar {
             fecha: crate::fecha::hoy(),
             ocupados: BTreeSet::new(),
             plan: RefCell::new(None),
+            rechazo: RefCell::new(None),
             ahora: crate::fecha::ahora(),
             commits: crate::estimacion::Commits::vacios(),
+            sin_cabecera: false,
         }
     }
 
@@ -95,6 +104,16 @@ impl Importar {
         self
     }
 
+    /// El lote sale del nombre del fichero (sin `lote:` en la cabecera):
+    /// una tarea de otro lote con la misma clave y el titulo identico
+    /// tambien cuenta como importada, y renombrar el fichero no duplica
+    /// (TASK-120, D2).
+    #[must_use]
+    pub fn sin_cabecera(mut self) -> Self {
+        self.sin_cabecera = true;
+        self
+    }
+
     /// El plan del ultimo intento.
     pub fn plan(&self) -> Option<Plan> {
         self.plan.borrow().clone()
@@ -121,6 +140,18 @@ impl Operacion for Importar {
         // Una sola lectura de los `tarea.md` y un solo historico para todo
         // el lote (F3-13).
         let leidas = crate::estado::tareas(estado, &rutas)?;
+        *self.rechazo.borrow_mut() = None;
+        // Un `tarea.md` de tarea que no se lee podria ser una ya importada:
+        // sin el, se volveria a crear (TASK-120, D3). Todo o nada.
+        if let Some((r, _)) = leidas
+            .iter()
+            .find(|(r, d)| d.is_err() && alta::numero(r).is_some())
+        {
+            return Err(Fallo::rechazada(
+                "tarea-ilegible",
+                Mensaje::nuevo(&txt::TAREA_ILEGIBLE).con("ruta", r.as_str()),
+            ));
+        }
         let historico = crate::estimacion::historico(&leidas, &self.commits);
         let tareas = alta::de_formato2(&leidas);
         let prefijo = format!("{}/", self.lote);
@@ -138,6 +169,24 @@ impl Operacion for Importar {
                 mapa.entry(c).or_insert_with(|| t.id.clone());
             }
         }
+        // Sin cabecera, la segunda via: misma clave en cualquier lote y
+        // titulo duplicado exacto (TASK-120, D2).
+        let mut renombradas: BTreeSet<String> = BTreeSet::new();
+        if self.sin_cabecera {
+            for e in &self.entradas {
+                if mapa.contains_key(&e.clave) {
+                    continue;
+                }
+                let fin = format!("/{}", e.clave);
+                if let Some(t) = tareas.iter().find(|t| {
+                    t.lote.as_deref().is_some_and(|l| l.ends_with(&fin))
+                        && parecido(&e.titulo, &t.titulo) == Some(Parecido::Duplicado)
+                }) {
+                    mapa.insert(e.clave.clone(), t.id.clone());
+                    renombradas.insert(t.id.clone());
+                }
+            }
+        }
         let (existentes, faltan): (Vec<&EntradaLote>, Vec<&EntradaLote>) = self
             .entradas
             .iter()
@@ -159,9 +208,11 @@ impl Operacion for Importar {
                     Some(id) => id.clone(),
                     None if rutas.iter().any(|r| *r == format!("{d}/tarea.md")) => d.clone(),
                     None => {
+                        *self.rechazo.borrow_mut() = Some((d.clone(), e.linea));
                         return Err(Fallo::rechazada(
                             alta::REFERENCIA_INEXISTENTE,
                             Mensaje::nuevo(&txt::EXTERNA_INEXISTENTE)
+                                .con("linea", e.linea.to_string())
                                 .con("referencia", d.as_str())
                                 .con("clave", e.clave.as_str()),
                         ));
@@ -171,10 +222,11 @@ impl Operacion for Importar {
             }
             entradas.push(en);
         }
+        let descartadas = alta::descartadas(&tareas, entradas.iter().flat_map(|e| &e.dependencias));
         // Las del propio lote no cuentan como parecidas: son el mismo plan.
         let fuera: Vec<crate::tarea::Tarea> = tareas
             .into_iter()
-            .filter(|t| del_lote(t).is_none())
+            .filter(|t| del_lote(t).is_none() && !renombradas.contains(&t.id))
             .collect();
         let a = alta::altas(
             &fuera,
@@ -190,6 +242,7 @@ impl Operacion for Importar {
             creadas: ids.iter().map(|n| alta::formato_id(*n)).collect(),
             existentes,
             parecidas: a.parecidas,
+            descartadas,
         });
         Ok(a.cambios)
     }
@@ -252,8 +305,15 @@ const TEXTOS: TextosDeFichero = TextosDeFichero {
 };
 
 /// `import [--simular] [--sprint N] <fichero>` en la carpeta actual. Las
-/// tareas abiertas parecidas quedan en `parecidas` para el aviso.
-pub fn orden(args: &[String], catalogo: Catalogo<'_>, parecidas: &mut Vec<Parecida>) -> Informe {
+/// tareas abiertas parecidas quedan en `parecidas` para el aviso, y los
+/// demas avisos de un import que sale bien (dependencias descartadas,
+/// sprint 0 sin pedirlo; TASK-120) en `avisos`.
+pub fn orden(
+    args: &[String],
+    catalogo: Catalogo<'_>,
+    parecidas: &mut Vec<Parecida>,
+    avisos: &mut Vec<Mensaje>,
+) -> Informe {
     let o = match opciones(args) {
         Ok(o) => o,
         Err(i) => return i,
@@ -266,7 +326,7 @@ pub fn orden(args: &[String], catalogo: Catalogo<'_>, parecidas: &mut Vec<Pareci
         }
     };
     let g = git::Git::nuevo();
-    importar_en(&g, &dir, &o, catalogo, parecidas)
+    importar_en(&g, &dir, &o, catalogo, parecidas, avisos)
 }
 
 fn importar_en(
@@ -275,6 +335,7 @@ fn importar_en(
     o: &Opciones,
     catalogo: Catalogo<'_>,
     parecidas: &mut Vec<Parecida>,
+    avisos: &mut Vec<Mensaje>,
 ) -> Informe {
     let limites = Limites::default();
     let ruta = dir.join(&o.fichero);
@@ -313,22 +374,60 @@ fn importar_en(
         Err(i) => return i,
     };
     // La historia de `develop` para la estimacion (F3-13), una vez.
-    let op = Importar::nuevo(&nombre, sprint, lote.entradas)
+    let mut op = Importar::nuevo(&nombre, sprint, lote.entradas)
         .con_ocupados(ocupados)
         .con_commits(crate::estimacion::commits_de(g, dir));
-    if o.simular {
-        return simular(g, dir, &op, parecidas);
+    if lote.nombre.is_none() {
+        op = op.sin_cabecera();
     }
-    let mut i = crate::roadmap::transaccion_con_roadmap(g, dir, catalogo, &op).renombrado(NOMBRE);
-    alta::referencia_a_uso(&mut i);
+    let mut i = if o.simular {
+        simular(g, dir, &op, parecidas)
+    } else {
+        let mut i =
+            crate::roadmap::transaccion_con_roadmap(g, dir, catalogo, &op).renombrado(NOMBRE);
+        alta::referencia_a_uso(&mut i);
+        if i.resultado.es_exito()
+            && let Some(p) = op.plan()
+        {
+            i = con_plan(i, &p, parecidas);
+        }
+        i
+    };
+    con_rechazo(&mut i, &op);
     if i.resultado.es_exito()
         && let Some(p) = op.plan()
     {
-        i = con_plan(i, &p, parecidas);
+        avisos.extend(alta::aviso_descartadas(&p.descartadas));
+        avisos.extend(aviso_sprint_cero(lote.sprint, o.sprint, p.creadas.len()));
     }
     i
 }
 
+/// Una dependencia externa que no existe lleva `linea=` (la de su `###`) y
+/// `referencia=`, como el mismo error contra una clave del fichero
+/// (TASK-120).
+fn con_rechazo(i: &mut Informe, op: &Importar) {
+    if i.valor("motivo") == Some(alta::REFERENCIA_INEXISTENTE)
+        && let Some((referencia, linea)) = op.rechazo.borrow().clone()
+    {
+        i.claves
+            .push(("linea".to_owned(), Valor::Texto(linea.to_string())));
+        i.claves
+            .push(("referencia".to_owned(), Valor::Texto(referencia)));
+    }
+}
+
+/// Sin `sprint:` en la cabecera ni `--sprint`, lo creado queda en el sprint
+/// 0: se avisa (TASK-120).
+fn aviso_sprint_cero(
+    cabecera: Option<u32>,
+    opcion: Option<u32>,
+    creadas: usize,
+) -> Option<Mensaje> {
+    (cabecera.is_none() && opcion.is_none() && creadas > 0)
+        .then(|| Mensaje::nuevo(&txt::SPRINT_CERO))
+}
+
 /// Pone `creadas=`, `existentes=`, `ids=` (y `parecidas=`) al principio.
 fn con_plan(mut i: Informe, p: &Plan, parecidas: &mut Vec<Parecida>) -> Informe {
     let mut delante = vec![
@@ -460,4 +559,177 @@ mod tests {
         assert_eq!(op.anotacion(), "import|fase-3|0");
         assert!(op.exige_red());
     }
+
+    use crate::estado::prueba::{self, EnMemoria, Extra};
+    use crate::tarea::{Cuerpo, DESCARTADA, PLANIFICADA, Tarea};
+
+    /// Las entradas de `texto` (un fichero de import valido).
+    fn entradas(texto: &str) -> Vec<EntradaLote> {
+        fichero::leer(texto, Limites::default())
+            .map(|l| l.entradas)
+            .unwrap_or_default()
+    }
+
+    /// Un `tarea.md` de `id` con ese titulo y ese `lote`.
+    fn importada(id: &str, titulo: &str, lote: &str) -> String {
+        let mut t = Tarea::nueva(id, titulo, "2026-11-01");
+        t.lote = Some(lote.to_owned());
+        t.escribir(&Cuerpo::plantilla())
+    }
+
+    /// (creadas, existentes) del plan tras aplicar `op` sobre `e`.
+    fn plan_de(op: &Importar, e: &EnMemoria) -> (usize, Vec<String>) {
+        let r = op.aplicar(e);
+        assert!(r.is_ok(), "{r:?}");
+        let p = op.plan().unwrap_or_default();
+        (p.creadas.len(), p.existentes)
+    }
+
+    /// TASK-120 C2: sin cabecera, el mismo fichero renombrado reconoce lo
+    /// que ya importo (misma clave y titulo identico) y no lo duplica.
+    #[test]
+    fn renombrar_sin_cabecera_no_duplica() {
+        let e = prueba::estado(&[("TASK-001", importada("TASK-001", "A1 Uno", "lote/A1"))]);
+        let op =
+            Importar::nuevo("lote-copia", 0, entradas("### A1 Uno\n> o\n- c\n")).sin_cabecera();
+        assert_eq!(plan_de(&op, &e), (0, vec!["TASK-001".to_owned()]));
+    }
+
+    /// TASK-120 C2: la segunda via exige el titulo identico y solo vale sin
+    /// cabecera; una dependencia a la reconocida apunta a ella.
+    #[test]
+    fn la_segunda_via_exige_titulo_y_solo_sin_cabecera() {
+        let e = prueba::estado(&[("TASK-001", importada("TASK-001", "A1 Uno", "lote/A1"))]);
+        let texto = "### A1 Uno editado\n> o\n- c\n";
+        let op = Importar::nuevo("lote-copia", 0, entradas(texto)).sin_cabecera();
+        assert_eq!(plan_de(&op, &e), (1, Vec::new()));
+        // Con `lote:` en la cabecera, el lote manda: nada cambia.
+        let op = Importar::nuevo("lote-copia", 0, entradas("### A1 Uno\n> o\n- c\n"));
+        assert_eq!(plan_de(&op, &e), (1, Vec::new()));
+        // Otra clave con el mismo titulo tampoco cuenta.
+        let e = prueba::estado(&[("TASK-001", importada("TASK-001", "A1 Uno", "lote/A2"))]);
+        let op = Importar::nuevo("x", 0, entradas("### A1 Uno\n> o\n- c\n")).sin_cabecera();
+        assert_eq!(plan_de(&op, &e), (1, Vec::new()));
+        // Reconocida, una entrada nueva que depende de ella la resuelve.
+        let e = prueba::estado(&[("TASK-001", importada("TASK-001", "A1 Uno", "lote/A1"))]);
+        let op = Importar::nuevo(
+            "x",
+            0,
+            entradas("### A1 Uno\n> o\n- c\n### A2 Dos\n> o\n- c\nDependencias: A1\n"),
+        )
+        .sin_cabecera();
+        let r = op.aplicar(&e);
+        assert!(
+            prueba::texto(&r).contains("\ndependencias: [\"TASK-001\"]\n"),
+            "{r:?}"
+        );
+    }
+
+    /// TASK-120 C3: un `tarea.md` de tarea que no se lee rechaza el import
+    /// (podria ser una ya importada); formato 1 o carpeta con sufijo no.
+    #[test]
+    fn tarea_ilegible_rechaza_el_import() {
+        let op = Importar::nuevo("x", 0, entradas("### A1 Uno\n> o\n- c\n"));
+        let e = EnMemoria::de_rutas(&[("TASK-001/tarea.md", "---\nroto\n".to_owned())]);
+        let r = op.aplicar(&e);
+        assert_eq!(prueba::motivo(&r), Some("tarea-ilegible"), "{r:?}");
+        let d = match r {
+            Err(Fallo::Rechazada { diagnostico, .. }) => diagnostico.texto(crate::i18n::Idioma::Es),
+            otro => format!("{otro:?}"),
+        };
+        assert!(d.starts_with("TASK-001/tarea.md no se puede leer"), "{d}");
+        // Un `tarea.md` real de la 0.16 (formato 1).
+        let v1 = include_str!("../../tests/fixtures/seleccion-taskcodetwo/TASK-077/tarea.md");
+        for (ruta, texto) in [
+            ("TASK-001/tarea.md", v1.to_owned()),
+            ("TASK-001a/tarea.md", "---\nroto\n".to_owned()),
+        ] {
+            let e = EnMemoria::de_rutas(&[(ruta, texto)]);
+            let r = op.aplicar(&e);
+            assert!(r.is_ok(), "{ruta}: {r:?}");
+        }
+    }
+
+    /// TASK-120 C4a: depender de una descartada (externa o ya importada)
+    /// sale en el plan para el aviso; de una abierta, no.
+    #[test]
+    fn dependencia_descartada_avisa() {
+        let e = prueba::estado(&[
+            (
+                "TASK-001",
+                prueba::md("TASK-001", DESCARTADA, None, Extra::default()),
+            ),
+            (
+                "TASK-002",
+                prueba::md("TASK-002", PLANIFICADA, None, Extra::default()),
+            ),
+        ]);
+        let op = Importar::nuevo(
+            "x",
+            0,
+            entradas(
+                "### A1 Uno\n> o\n- c\nDependencias: TASK-001, TASK-002\n### A2 Dos\n> o\n- c\nDependencias: TASK-001\n",
+            ),
+        );
+        assert!(op.aplicar(&e).is_ok());
+        let p = op.plan().unwrap_or_default();
+        assert_eq!(p.descartadas, ["TASK-001"]);
+        assert_eq!(
+            alta::aviso_descartadas(&p.descartadas).map(|m| m.texto(crate::i18n::Idioma::Es)),
+            Some("aviso: se depende de tareas descartadas: TASK-001".to_owned())
+        );
+        let op = Importar::nuevo(
+            "x",
+            0,
+            entradas("### A1 Uno\n> o\n- c\nDependencias: TASK-002\n"),
+        );
+        assert!(op.aplicar(&e).is_ok());
+        assert_eq!(
+            op.plan().unwrap_or_default().descartadas,
+            Vec::<String>::new()
+        );
+    }
+
+    /// TASK-120 C4b: una externa que no existe da `linea=` y `referencia=`,
+    /// en el orden del mismo error contra una clave del fichero.
+    #[test]
+    fn externa_inexistente_lleva_referencia_y_linea() {
+        let e = prueba::estado(&[]);
+        let op = Importar::nuevo(
+            "x",
+            0,
+            entradas("### A1 Uno\n> o\n- c\n\n### A2 Dos\n> o\n- c\nDependencias: TASK-099\n"),
+        );
+        let mut i = op.aplicar(&e).err().map_or_else(
+            || Informe::nuevo(NOMBRE, Resultado::Ok),
+            |f| f.informe(NOMBRE),
+        );
+        alta::referencia_a_uso(&mut i);
+        con_rechazo(&mut i, &op);
+        assert_eq!(
+            i.linea(),
+            "import uso motivo=referencia-inexistente linea=5 referencia=TASK-099"
+        );
+        let d = i
+            .diagnostico
+            .map(|m| m.texto(crate::i18n::Idioma::Es))
+            .unwrap_or_default();
+        assert!(
+            d.starts_with("linea 5: la dependencia TASK-099 de «A2»"),
+            "{d}"
+        );
+        // Otro motivo no gana claves.
+        let mut i = Informe::nuevo(NOMBRE, Resultado::Rechazada).con("motivo", "otro");
+        con_rechazo(&mut i, &op);
+        assert_eq!(i.claves.len(), 1);
+    }
+
+    /// TASK-120 C4c: sin `sprint:` ni `--sprint` y con algo creado, aviso.
+    #[test]
+    fn sprint_cero_sin_cabecera_ni_opcion_avisa() {
+        assert!(aviso_sprint_cero(None, None, 1).is_some());
+        for (c, o, n) in [(Some(0), None, 1), (None, Some(0), 1), (None, None, 0)] {
+            assert!(aviso_sprint_cero(c, o, n).is_none(), "{c:?} {o:?} {n}");
+        }
+    }
 }
diff --git a/crates/tc2/src/lib.rs b/crates/tc2/src/lib.rs
index 1f8a9df..9e596a7 100644
--- a/crates/tc2/src/lib.rs
+++ b/crates/tc2/src/lib.rs
@@ -136,14 +136,15 @@ where
     match orden.as_str() {
         "guardar" | "actualizar-rama" => orden_git(orden, &resto).salida_en(json, idioma),
         alta::NOMBRE => {
-            let mut parecidas = Vec::new();
-            let s = orden_new(&resto, &mut parecidas).salida_en(json, idioma);
-            con_aviso(s, &parecidas, idioma)
+            let (mut parecidas, mut avisos) = (Vec::new(), Vec::new());
+            let s = orden_new(&resto, &mut parecidas, &mut avisos).salida_en(json, idioma);
+            con_aviso(s, &parecidas, &avisos, idioma)
         }
         importar::NOMBRE => {
-            let mut parecidas = Vec::new();
-            let s = importar::orden(&resto, &catalogo, &mut parecidas).salida_en(json, idioma);
-            con_aviso(s, &parecidas, idioma)
+            let (mut parecidas, mut avisos) = (Vec::new(), Vec::new());
+            let s = importar::orden(&resto, &catalogo, &mut parecidas, &mut avisos)
+                .salida_en(json, idioma);
+            con_aviso(s, &parecidas, &avisos, idioma)
         }
         siguiente::NOMBRE => siguiente::orden(&resto, json, idioma),
         roadmap::NOMBRE => roadmap::orden(&resto, json, idioma, &catalogo),
@@ -242,11 +243,22 @@ fn uso_global(idioma: Idioma) -> String {
 }
 
 /// El aviso de titulos parecidos va a stderr con codigo 0: es la unica
-/// excepcion a «diagnostico solo si falla» (F2-4b, D1).
-fn con_aviso(mut s: Salida, parecidas: &[alta::Parecida], idioma: Idioma) -> Salida {
-    if s.codigo == 0
-        && let Some(a) = alta::aviso_parecidas(parecidas, idioma)
-    {
+/// excepcion a «diagnostico solo si falla» (F2-4b, D1). Por el mismo canal
+/// van los `avisos` de `new` e `import` (dependencias descartadas, sprint 0;
+/// TASK-120): solo para la persona, sin claves en el contrato.
+fn con_aviso(
+    mut s: Salida,
+    parecidas: &[alta::Parecida],
+    avisos: &[Mensaje],
+    idioma: Idioma,
+) -> Salida {
+    if s.codigo != 0 {
+        return s;
+    }
+    let textos = alta::aviso_parecidas(parecidas, idioma)
+        .into_iter()
+        .chain(avisos.iter().map(|m| m.texto(idioma)));
+    for a in textos {
         s.stderr.push_str(&a);
         s.stderr.push('\n');
     }
@@ -629,7 +641,11 @@ fn catalogo(anotacion: &str) -> Option<Box<dyn estado::Operacion>> {
 /// rama=... [parecidas=...]`; las tareas abiertas parecidas quedan ademas en
 /// `parecidas` para el aviso. Un enunciado que no esta listo o una
 /// dependencia que no existe es `uso` sin escribir nada (TASK-029).
-fn orden_new(args: &[String], parecidas: &mut Vec<alta::Parecida>) -> Informe {
+fn orden_new(
+    args: &[String],
+    parecidas: &mut Vec<alta::Parecida>,
+    avisos: &mut Vec<Mensaje>,
+) -> Informe {
     let entrada = match alta::entrada_de_args(args) {
         Ok(e) => e,
         Err(i) => return i,
@@ -663,6 +679,7 @@ fn orden_new(args: &[String], parecidas: &mut Vec<alta::Parecida>) -> Informe {
                 .insert(2, ("parecidas".to_owned(), contrato::Valor::Lista(ids)));
         }
         i = estimacion::con_claves(i, op.estimacion().as_ref());
+        avisos.extend(alta::aviso_descartadas(&op.descartadas()));
     }
     i
 }
````

## Excluido del diff (4 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-120/tarea.md                                                     |  46 ------------------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-120/planificacion/brainstorm/peticion-plan-1.md |   0
 tareas/{01-en-diseno => 02-en-curso}/TASK-120/planificacion/plan-final.md                 |   0
 tareas/02-en-curso/TASK-120/tarea.md                                                      | 132 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 4 files changed, 132 insertions(+), 46 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/importar.rs"
````

````
crates/tc2/tests/importar.rs | 12 ++++++++++++
 1 file changed, 12 insertions(+)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `descartadas` (crates/tc2/src/alta.rs:390) ~ `descartadas` (crates/tc2/src/estimacion/historico.rs:297)
- `numero` (crates/tc2/src/alta.rs:657) ~ `numero` (crates/tc2/src/estado/pendientes.rs:89), `numero` (crates/tc2/src/seleccion/tabla.rs:156), `numero` (crates/tc2/src/tarea/yaml.rs:197)
- `orden` (crates/tc2/src/importar/mod.rs:311) ~ `orden` (crates/tc2/src/actualizar_cli.rs:138), `orden` (crates/tc2/src/confianza/mod.rs:294), `orden` (crates/tc2/src/desinstalar/mod.rs:478) y 16 mas
- `con_rechazo` (crates/tc2/src/importar/mod.rs:409) ~ `con_rechazo` (crates/tc2/src/ciclo/mod.rs:278)
- `entradas` (crates/tc2/src/importar/mod.rs:567) ~ `Entrada` (crates/tc2/src/alta.rs:31), `Entrada` (crates/tc2/src/confianza/mod.rs:142), `Entrada` (crates/tc2/src/estimacion/forma.rs:86) y 7 mas
- `plan_de` (crates/tc2/src/importar/mod.rs:581) ~ `plan_de` (crates/tc2/src/doctor/capacidades.rs:197), `plan_de` (crates/tc2/src/plan/aprobar.rs:815)
- `con_aviso` (crates/tc2/src/lib.rs:249) ~ `con_avisos` (crates/tc2/src/roadmap/mod.rs:70)

