# Peticion de revision — TASK-124 (ronda 1)

- Tarea: TASK-124 — Seguimiento de F3-5: menores aceptados de tc2 board y status
- Rama revisada: fix/task-124-seguimiento-de-f3-5-menores-aceptados-de
- Rama base: develop
- Commit revisado (HEAD): 1453efdb564640bdbb12f4ffb8c0f0503aeaca2a
- Fecha: 2026-11-30
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-124 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-124/tarea.md
- tareas/03-en-revision/TASK-124/planificacion/
- crates/tc2/src/i18n/catalogo/plataforma.rs
- crates/tc2/src/i18n/catalogo/tablero.rs
- crates/tc2/src/plataforma/github.rs
- crates/tc2/src/plataforma/gitlab.rs
- crates/tc2/src/roadmap/mod.rs
- crates/tc2/src/tablero.rs
- crates/tc2/tests/prs_abiertos.rs
- crates/tc2/tests/tablero.rs

## Commits a revisar (git log develop..HEAD)

````
1453efdb chore(TASK-124): criterios, resultado y autorrevision
a2c12f71 fix(TASK-124): menores aceptados de F3-5 en board y status
e596537a chore(TASK-124): tarea en curso
````

## Diff de tu dominio (8 fichero(s) de 9; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/i18n/catalogo/plataforma.rs b/crates/tc2/src/i18n/catalogo/plataforma.rs
index be3307f2..4d4c4803 100644
--- a/crates/tc2/src/i18n/catalogo/plataforma.rs
+++ b/crates/tc2/src/i18n/catalogo/plataforma.rs
@@ -96,6 +96,14 @@ crate::i18n::textos! {
         es: "rama destino o sha del MR",
         en: "target branch or MR sha",
     }
+    SHA_DE_PR_ABIERTO {
+        es: "sha del head de un PR abierto",
+        en: "head sha of an open pull request",
+    }
+    SHA_DE_MR_ABIERTO {
+        es: "sha de un MR abierto",
+        en: "sha of an open MR",
+    }
 
     // --- Transporte comun (conexion.rs) ---
     FALTA_IDENTIDAD {
diff --git a/crates/tc2/src/i18n/catalogo/tablero.rs b/crates/tc2/src/i18n/catalogo/tablero.rs
index 401ee1cb..81fbafb6 100644
--- a/crates/tc2/src/i18n/catalogo/tablero.rs
+++ b/crates/tc2/src/i18n/catalogo/tablero.rs
@@ -49,4 +49,61 @@ crate::i18n::textos! {
         es: "aviso: con PR abierto listo y sin pasar a revision: {ids}",
         en: "warning: with an open ready pull request but not in review: {ids}",
     }
+    // TASK-124 (C4): etiquetas del texto de `board` y `status` sin `--json`.
+    GRUPO_EN_DISENO {
+        es: "En diseño",
+        en: "In design",
+    }
+    GRUPO_EN_CURSO {
+        es: "En curso",
+        en: "In progress",
+    }
+    GRUPO_EN_REVISION {
+        es: "En revisión",
+        en: "In review",
+    }
+    GRUPO_LISTAS {
+        es: "Listas para empezar",
+        en: "Ready to start",
+    }
+    CABECERA_BOARD {
+        es: "Tablero · commit {commit} · plataforma {plataforma}",
+        en: "Board · commit {commit} · platform {plataforma}",
+    }
+    SINCRONIZADO {
+        es: "sincronizado {hora}",
+        en: "synced {hora}",
+    }
+    GRUPO_VACIO {
+        es: "ninguna",
+        en: "none",
+    }
+    SIN_ACTIVIDAD_HACE {
+        es: "· sin actividad hace {dias} días",
+        en: "· no activity for {dias} days",
+    }
+    RECUENTO_CERRADAS {
+        es: "Terminadas: {terminadas} · Descartadas: {descartadas}",
+        en: "Done: {terminadas} · Discarded: {descartadas}",
+    }
+    ILEGIBLES {
+        es: "Ilegibles: {ids}",
+        en: "Unreadable: {ids}",
+    }
+    PR_BORRADOR {
+        es: "#{numero} (borrador)",
+        en: "#{numero} (draft)",
+    }
+    NADA_EN_MARCHA {
+        es: "nada en marcha ni listo para empezar",
+        en: "nothing in progress or ready to start",
+    }
+    PENDIENTES {
+        es: "pendientes {n}",
+        en: "pending {n}",
+    }
+    SIN_ACTIVIDAD {
+        es: "sin actividad {n}",
+        en: "inactive {n}",
+    }
 }
diff --git a/crates/tc2/src/plataforma/github.rs b/crates/tc2/src/plataforma/github.rs
index e9b15d02..3401d3a0 100644
--- a/crates/tc2/src/plataforma/github.rs
+++ b/crates/tc2/src/plataforma/github.rs
@@ -451,7 +451,7 @@ impl Plataforma for GitHub {
                 .collect())
         };
         operaciones::prs_abiertos(rol, leer, || {
-            self.con.invalida_por(PRS_ABIERTOS, &t::RAMA_BASE_O_SHA)
+            self.con.invalida_por(PRS_ABIERTOS, &t::SHA_DE_PR_ABIERTO)
         })
     }
 
diff --git a/crates/tc2/src/plataforma/gitlab.rs b/crates/tc2/src/plataforma/gitlab.rs
index 1a0bb97e..a8c409ba 100644
--- a/crates/tc2/src/plataforma/gitlab.rs
+++ b/crates/tc2/src/plataforma/gitlab.rs
@@ -584,7 +584,7 @@ impl Plataforma for GitLab {
                 .collect())
         };
         operaciones::prs_abiertos(rol, leer, || {
-            self.con.invalida_por(PRS_ABIERTOS, &t::RAMA_DESTINO_O_SHA)
+            self.con.invalida_por(PRS_ABIERTOS, &t::SHA_DE_MR_ABIERTO)
         })
     }
 
diff --git a/crates/tc2/src/roadmap/mod.rs b/crates/tc2/src/roadmap/mod.rs
index 844e5bd9..e40639cf 100644
--- a/crates/tc2/src/roadmap/mod.rs
+++ b/crates/tc2/src/roadmap/mod.rs
@@ -622,7 +622,7 @@ pub(crate) mod tests {
 
     use crate::tarea::{Asignado, Cuerpo, Tarea};
 
-    fn v2(
+    pub(crate) fn v2(
         id: &str,
         titulo: &str,
         sprint: u32,
diff --git a/crates/tc2/src/tablero.rs b/crates/tc2/src/tablero.rs
index 94ebf8e5..928c14ff 100644
--- a/crates/tc2/src/tablero.rs
+++ b/crates/tc2/src/tablero.rs
@@ -44,7 +44,7 @@ use crate::grafo::Fase;
 use crate::i18n::catalogo::cli as txt_cli;
 use crate::i18n::catalogo::roadmap as txt_roadmap;
 use crate::i18n::catalogo::tablero as txt;
-use crate::i18n::{Idioma, Mensaje};
+use crate::i18n::{Idioma, Mensaje, Texto};
 use crate::plataforma::{Personas, PrAbierto};
 use crate::situacion::{self, Ficha, Quien, Situacion};
 use crate::tarea::{ABIERTOS, EN_CURSO, EN_DISENO, EN_REVISION, TERMINADA};
@@ -105,13 +105,14 @@ pub struct Tablero {
 }
 
 impl Tablero {
-    /// Los cuatro grupos con su clave de contrato y su titulo.
-    pub fn grupos(&self) -> [(&'static str, &'static str, &[Fila]); 4] {
+    /// Los cuatro grupos con su clave de contrato y su titulo (del
+    /// catalogo: el texto sin `--json` va en el idioma de la persona).
+    pub fn grupos(&self) -> [(&'static str, &'static Texto, &[Fila]); 4] {
         [
-            (EN_DISENO, "En diseño", &self.en_diseno),
-            (EN_CURSO, "En curso", &self.en_curso),
-            (EN_REVISION, "En revisión", &self.en_revision),
-            ("listas", "Listas para empezar", &self.listas),
+            (EN_DISENO, &txt::GRUPO_EN_DISENO, &self.en_diseno),
+            (EN_CURSO, &txt::GRUPO_EN_CURSO, &self.en_curso),
+            (EN_REVISION, &txt::GRUPO_EN_REVISION, &self.en_revision),
+            ("listas", &txt::GRUPO_LISTAS, &self.listas),
         ]
     }
 
@@ -298,9 +299,9 @@ fn ids(v: &[Fila]) -> Vec<String> {
     v.iter().map(|f| f.id.clone()).collect()
 }
 
-/// La linea de `status` sin `--json`: los grupos con tareas, `K_STATUS`
-/// por grupo como mucho y `+N` con las demas, y el commit.
-pub fn linea_status(t: &Tablero) -> String {
+/// La linea de `status` sin `--json`, en `idioma`: los grupos con tareas,
+/// `K_STATUS` por grupo como mucho y `+N` con las demas, y el commit.
+pub fn linea_status(t: &Tablero, idioma: Idioma) -> String {
     let mut partes = Vec::new();
     for (_, titulo, filas) in t.grupos() {
         if filas.is_empty() {
@@ -317,31 +318,49 @@ pub fn linea_status(t: &Tablero) -> String {
         if filas.len() > K_STATUS {
             v.push(format!("+{}", filas.len() - K_STATUS));
         }
-        partes.push(format!("{}: {}", titulo.to_lowercase(), v.join(", ")));
+        partes.push(format!(
+            "{}: {}",
+            titulo.en_idioma(idioma).to_lowercase(),
+            v.join(", ")
+        ));
     }
     if partes.is_empty() {
-        partes.push("nada en marcha ni listo para empezar".to_owned());
+        partes.push(txt::NADA_EN_MARCHA.en_idioma(idioma).to_owned());
     }
+    // `commit` es el nombre de la clave del contrato: igual en los dos.
     partes.push(format!("commit {}", t.commit));
     if let Some(s) = &t.sincronizado {
-        partes.push(format!("sincronizado {s}"));
+        partes.push(
+            Mensaje::nuevo(&txt::SINCRONIZADO)
+                .con("hora", s.as_str())
+                .texto(idioma),
+        );
     }
     partes.join(" · ")
 }
 
-/// El texto de `board`: un apartado por grupo con ID, titulo, quien y PR, y
-/// el recuento de terminadas y descartadas. `pr` da la celda del PR de cada
-/// fila (`None`: sin columna).
-pub fn texto_board(t: &Tablero, plataforma: &str, pr: Option<&dyn Fn(&Fila) -> String>) -> String {
-    let mut o = format!("Tablero · commit {} · plataforma {plataforma}", t.commit);
+/// El texto de `board` en `idioma`: un apartado por grupo con ID, titulo,
+/// quien y PR, y el recuento de terminadas y descartadas. `pr` da la celda
+/// del PR de cada fila (`None`: sin columna).
+pub fn texto_board(
+    t: &Tablero,
+    plataforma: &str,
+    pr: Option<&dyn Fn(&Fila) -> String>,
+    idioma: Idioma,
+) -> String {
+    let mut o = Mensaje::nuevo(&txt::CABECERA_BOARD)
+        .con("commit", t.commit.as_str())
+        .con("plataforma", plataforma)
+        .texto(idioma);
     if let Some(s) = &t.sincronizado {
-        let _ = write!(o, " · sincronizado {s}");
+        let m = Mensaje::nuevo(&txt::SINCRONIZADO).con("hora", s.as_str());
+        let _ = write!(o, " · {}", m.texto(idioma));
     }
     o.push('\n');
     for (_, titulo, filas) in t.grupos() {
-        let _ = writeln!(o, "\n{titulo} ({})", filas.len());
+        let _ = writeln!(o, "\n{} ({})", titulo.en_idioma(idioma), filas.len());
         if filas.is_empty() {
-            o.push_str("  ninguna\n");
+            let _ = writeln!(o, "  {}", txt::GRUPO_VACIO.en_idioma(idioma));
             continue;
         }
         let celdas: Vec<[String; 4]> = filas
@@ -375,19 +394,22 @@ pub fn texto_board(t: &Tablero, plataforma: &str, pr: Option<&dyn Fn(&Fila) -> S
                 l.push_str(&c[3]);
             }
             if let Some(d) = t.inactivas.get(&c[0]) {
-                let _ = write!(l, "  · sin actividad hace {d} días");
+                let m = Mensaje::nuevo(&txt::SIN_ACTIVIDAD_HACE).con("dias", d.to_string());
+                let _ = write!(l, "  {}", m.texto(idioma));
             }
             o.push_str(l.trim_end());
             o.push('\n');
         }
     }
-    let _ = writeln!(
-        o,
-        "\nTerminadas: {} · Descartadas: {}",
-        t.terminadas, t.descartadas
-    );
+    let recuento = Mensaje::nuevo(&txt::RECUENTO_CERRADAS)
+        .con("terminadas", t.terminadas.to_string())
+        .con("descartadas", t.descartadas.to_string());
+    let _ = writeln!(o, "\n{}", recuento.texto(idioma));
     if !t.ilegibles.is_empty() {
-        let _ = writeln!(o, "Ilegibles: {}", t.ilegibles.join(", "));
+        // Son nombres de carpeta ajenos: se sanean como el resto (TASK-124).
+        let v: Vec<String> = t.ilegibles.iter().map(|x| sanear(x, MAX_QUIEN)).collect();
+        let m = Mensaje::nuevo(&txt::ILEGIBLES).con("ids", v.join(", "));
+        let _ = writeln!(o, "{}", m.texto(idioma));
     }
     o
 }
@@ -485,14 +507,16 @@ pub struct Cruce {
 }
 
 /// Casa cada fila con el PR abierto de su rama (`head.ref == rama`; con
-/// varios, el de numero menor). Una tarea sin rama no casa.
+/// varios, el que no es borrador y, entre esos, el de numero menor;
+/// TASK-124). Una tarea sin rama no casa.
 pub fn cruzar(t: &Tablero, prs: &[PrAbierto]) -> Cruce {
     let mut c = Cruce::default();
     for f in t.filas() {
-        let pr = f
-            .rama
-            .as_deref()
-            .and_then(|r| prs.iter().filter(|p| p.rama == r).min_by_key(|p| p.numero));
+        let pr = f.rama.as_deref().and_then(|r| {
+            prs.iter()
+                .filter(|p| p.rama == r)
+                .min_by_key(|p| (p.borrador, p.numero))
+        });
         if let Some(p) = pr {
             c.pr.insert(f.id.clone(), (p.numero, p.borrador));
         }
@@ -537,7 +561,7 @@ pub fn orden_status(args: &[String], json: bool, idioma: Idioma, e: &Entorno<'_>
             .diagnostico(&txt::USO_STATUS)
             .salida_en(json, idioma);
     }
-    match status_en(e) {
+    match status_en(e, idioma) {
         Ok((linea, i, avisos)) => {
             let mut s = if json {
                 i.salida_en(true, idioma)
@@ -563,9 +587,13 @@ pub fn lineas(avisos: &[Mensaje], idioma: Idioma) -> String {
         .collect()
 }
 
-/// `status` sobre el estado recien traido: la linea de texto, el informe y
-/// los avisos para stderr (la frescura si no se pudo traer y `tareas/`).
-pub fn status_en(e: &Entorno<'_>) -> Result<(String, Informe, Vec<Mensaje>), Informe> {
+/// `status` sobre el estado recien traido: la linea de texto (en
+/// `idioma`), el informe y los avisos para stderr (la frescura si no se pudo
+/// traer y `tareas/`).
+pub fn status_en(
+    e: &Entorno<'_>,
+    idioma: Idioma,
+) -> Result<(String, Informe, Vec<Mensaje>), Informe> {
     let l = tablero_en(e.git, e.dir, STATUS, true)?;
     let t = &l.tablero;
     let mut i = Informe::nuevo(STATUS, Resultado::Ok);
@@ -578,12 +606,13 @@ pub fn status_en(e: &Entorno<'_>) -> Result<(String, Informe, Vec<Mensaje>), Inf
     }
     i = l.frescura.anotar(i);
     let mut avisos: Vec<Mensaje> = l.frescura.aviso(l.ahora).into_iter().collect();
-    let mut linea = linea_status(t);
+    let mut linea = linea_status(t, idioma);
     if let Some(local) = l.local {
         i = i.con("pendientes", local.pendientes.to_string());
         // En texto solo si hay alguna: es lo que falta por publicar.
         if local.pendientes > 0 {
-            let _ = write!(linea, " · pendientes {}", local.pendientes);
+            let m = Mensaje::nuevo(&txt::PENDIENTES).con("n", local.pendientes.to_string());
+            let _ = write!(linea, " · {}", m.texto(idioma));
         }
         if let Some(tareas) = local.tareas {
             i = i.con("tareas", tareas);
@@ -599,7 +628,8 @@ pub fn status_en(e: &Entorno<'_>) -> Result<(String, Informe, Vec<Mensaje>), Inf
     // alguna) y las que ya no son de quien usa este clon.
     i = i.con("inactivas", t.inactivas.len().to_string());
     if !t.inactivas.is_empty() {
-        let _ = write!(linea, " · sin actividad {}", t.inactivas.len());
+        let m = Mensaje::nuevo(&txt::SIN_ACTIVIDAD).con("n", t.inactivas.len().to_string());
+        let _ = write!(linea, " · {}", m.texto(idioma));
     }
     if !l.ya_no_tuyas.is_empty() {
         i = i.con_lista(
@@ -633,7 +663,10 @@ pub fn orden_board(args: &[String], json: bool, idioma: Idioma, e: &Entorno<'_>)
                 .salida_en(json, idioma);
         }
     };
-    match board_en(e, modo) {
+    // El `texto=` del `--json` sigue en espanol fijo (C1 de TASK-032: el
+    // JSON es el mismo en todos los idiomas); sin `--json`, el de la persona.
+    let idioma_texto = if json { Idioma::Es } else { idioma };
+    match board_en(e, modo, idioma_texto) {
         Ok((texto, i, de_frescura)) => {
             let mut avisos = texto_de_avisos(&i, idioma);
             avisos.push_str(&lineas(&de_frescura, idioma));
@@ -653,10 +686,14 @@ pub fn orden_board(args: &[String], json: bool, idioma: Idioma, e: &Entorno<'_>)
     }
 }
 
-/// `board` sobre el estado recien traido: el texto, el informe (sin
-/// `texto=`, con `remoto=` y `sincronizado=`) y el aviso de frescura para
-/// stderr, si lo hay.
-pub fn board_en(e: &Entorno<'_>, modo: Modo) -> Result<(String, Informe, Vec<Mensaje>), Informe> {
+/// `board` sobre el estado recien traido: el texto (en `idioma`), el
+/// informe (sin `texto=`, con `remoto=` y `sincronizado=`) y el aviso de
+/// frescura para stderr, si lo hay.
+pub fn board_en(
+    e: &Entorno<'_>,
+    modo: Modo,
+    idioma: Idioma,
+) -> Result<(String, Informe, Vec<Mensaje>), Informe> {
     // El estado primero: si no hay rama de estado, no se habla con nadie.
     let l = tablero_en(e.git, e.dir, BOARD, false)?;
     let consulta = match modo {
@@ -669,7 +706,7 @@ pub fn board_en(e: &Entorno<'_>, modo: Modo) -> Result<(String, Informe, Vec<Men
             Err(c) => c,
         },
     };
-    let (texto, mut i) = board_de(&l.tablero, &consulta, &l.avisos);
+    let (texto, mut i) = board_de(&l.tablero, &consulta, &l.avisos, idioma);
     let mut avisos: Vec<Mensaje> = l.frescura.aviso(l.ahora).into_iter().collect();
     if !l.ya_no_tuyas.is_empty() {
         i = i.con_lista(
@@ -681,16 +718,23 @@ pub fn board_en(e: &Entorno<'_>, modo: Modo) -> Result<(String, Informe, Vec<Men
     Ok((texto, l.frescura.anotar(i), avisos))
 }
 
-/// Texto e informe de `board` para un tablero y lo que se supo de la
-/// plataforma (funcion pura, C3b y C3c).
-pub fn board_de(t: &Tablero, consulta: &Consulta, avisos: &[&str]) -> (String, Informe) {
+/// Texto (en `idioma`) e informe de `board` para un tablero y lo que se
+/// supo de la plataforma (funcion pura, C3b y C3c).
+pub fn board_de(
+    t: &Tablero,
+    consulta: &Consulta,
+    avisos: &[&str],
+    idioma: Idioma,
+) -> (String, Informe) {
     let cruce = match consulta {
         Consulta::Hecha(prs) => Some(cruzar(t, prs)),
         _ => None,
     };
     let celda = |f: &Fila| -> String {
         match cruce.as_ref().and_then(|c| c.pr.get(&f.id)) {
-            Some((n, true)) => format!("#{n} (borrador)"),
+            Some((n, true)) => Mensaje::nuevo(&txt::PR_BORRADOR)
+                .con("numero", n.to_string())
+                .texto(idioma),
             Some((n, false)) => format!("#{n}"),
             None => "—".to_owned(),
         }
@@ -699,6 +743,7 @@ pub fn board_de(t: &Tablero, consulta: &Consulta, avisos: &[&str]) -> (String, I
         t,
         consulta.nombre(),
         cruce.as_ref().map(|_| &celda as &dyn Fn(&Fila) -> String),
+        idioma,
     );
     (
         texto,
@@ -811,7 +856,7 @@ mod tests {
     use super::*;
     use crate::plataforma::prueba::{Doble, Parcial};
     use crate::plataforma::{Paso, Plataforma, Rol};
-    use crate::roadmap::tests::{estado_de_referencia, personas};
+    use crate::roadmap::tests::{estado_de_referencia, personas, v2};
 
     const COMMIT: &str = "0123456789ab";
 
@@ -845,7 +890,13 @@ mod tests {
     /// mismo.
     #[test]
     fn board_next_y_roadmap_dicen_lo_mismo() {
-        let e = estado_de_referencia();
+        // TASK-124 (C3): una segunda lista, para que el orden de `listas`
+        // se distinga.
+        let mut e = estado_de_referencia();
+        e.0.insert(
+            "TASK-013/tarea.md".to_owned(),
+            v2("TASK-013", "Otra lista", 2, "planificada", &[], None),
+        );
         let s = situacion::calcular(&e);
         assert!(s.is_ok(), "{s:?}");
         let Ok(s) = s else { return };
@@ -853,7 +904,9 @@ mod tests {
         let next = crate::siguiente::informe_de(&e, COMMIT).map(|i| i.linea());
         assert!(next.is_ok(), "{next:?}");
         let Ok(next) = next else { return };
-        let board = board_de(&t, &Consulta::NoConsultada, &[]).1.linea();
+        let board = board_de(&t, &Consulta::NoConsultada, &[], Idioma::Es)
+            .1
+            .linea();
         let mut en_marcha: Vec<(usize, String)> = Vec::new();
         for g in ["en-diseno", "en-curso", "en-revision"] {
             for id in lista(&board, g) {
@@ -875,7 +928,7 @@ mod tests {
         let ids: Vec<String> = en_marcha.into_iter().map(|(_, id)| id).collect();
         assert_eq!(ids, lista(&next, "en-marcha"));
         assert_eq!(lista(&board, "listas"), lista(&next, "listas"));
-        assert!(!lista(&board, "listas").is_empty());
+        assert!(lista(&board, "listas").len() >= 2, "{board}");
         assert_eq!(lista(&board, "commit"), lista(&next, "commit"));
         // El «quien»: el texto de la tabla del ROADMAP.
         let roadmap = crate::roadmap::de_estado(&e, &personas()).unwrap_or_default();
@@ -905,7 +958,7 @@ mod tests {
             (2, 1, vec!["TASK-010".to_owned()])
         );
         // `status` da las mismas listas.
-        assert!(linea_status(&t).ends_with(&format!("commit {COMMIT}")));
+        assert!(linea_status(&t, Idioma::Es).ends_with(&format!("commit {COMMIT}")));
     }
 
     /// Titulos y logins ajenos se sanean al imprimir.
@@ -924,13 +977,17 @@ mod tests {
                 &format!("rojo \u{1b}[31m{}", "x".repeat(100)),
                 Quien::Heredado("ana\u{202E}\nluis".to_owned()),
             )],
+            // TASK-124 (C1): la linea `Ilegibles:` tambien se sanea.
+            ilegibles: vec!["TASK-0\u{1b}[31m1\u{2060}0".into()],
             ..Tablero::default()
         };
-        let texto = texto_board(&t, "no-consultada", None);
+        let texto = texto_board(&t, "no-consultada", None, Idioma::Es);
         assert!(!texto.contains('\u{1b}') && !texto.contains('\u{202E}'));
+        assert!(!texto.contains('\u{2060}'), "{texto}");
+        assert!(texto.contains("Ilegibles: TASK-0 [31m10\n"), "{texto}");
         assert!(texto.contains("ana luis"), "{texto}");
         assert!(texto.lines().all(|l| l.chars().count() < 120), "{texto}");
-        let s = linea_status(&t);
+        let s = linea_status(&t, Idioma::Es);
         assert!(!s.contains('\u{1b}') && !s.contains('\n'), "{s}");
     }
 
@@ -951,14 +1008,17 @@ mod tests {
             ..Tablero::default()
         };
         assert_eq!(
-            linea_status(&t),
+            linea_status(&t, Idioma::Es),
             format!("listas para empezar: TASK-001, TASK-002, TASK-003, +2 · commit {COMMIT}")
         );
         assert_eq!(
-            linea_status(&Tablero {
-                commit: COMMIT.to_owned(),
-                ..Tablero::default()
-            }),
+            linea_status(
+                &Tablero {
+                    commit: COMMIT.to_owned(),
+                    ..Tablero::default()
+                },
+                Idioma::Es
+            ),
             format!("nada en marcha ni listo para empezar · commit {COMMIT}")
         );
     }
@@ -1086,7 +1146,7 @@ mod tests {
             inactivas: [("TASK-002".to_owned(), 16)].into(),
             ..de_prueba()
         };
-        let texto = texto_board(&t, "no-consultada", None);
+        let texto = texto_board(&t, "no-consultada", None, Idioma::Es);
         assert!(
             texto.contains("  TASK-002  Titulo de TASK-002  @ana  · sin actividad hace 16 días\n"),
             "{texto}"
@@ -1095,7 +1155,9 @@ mod tests {
             !texto.contains("TASK-003  Titulo de TASK-003  @luis  ·"),
             "{texto}"
         );
-        let linea = board_de(&t, &Consulta::NoConsultada, &[]).1.linea();
+        let linea = board_de(&t, &Consulta::NoConsultada, &[], Idioma::Es)
+            .1
+            .linea();
         assert!(linea.contains(" inactivas=TASK-002 "), "{linea}");
     }
 
@@ -1108,17 +1170,17 @@ mod tests {
             ..de_prueba()
         };
         assert!(
-            linea_status(&t).ends_with(&format!(
+            linea_status(&t, Idioma::Es).ends_with(&format!(
                 "commit {COMMIT} · sincronizado 2026-11-17T16:04:12Z"
             )),
             "{}",
-            linea_status(&t)
+            linea_status(&t, Idioma::Es)
         );
-        assert!(texto_board(&t, "ok", None).starts_with(
+        assert!(texto_board(&t, "ok", None, Idioma::Es).starts_with(
             "Tablero · commit 0123456789ab · plataforma ok · sincronizado 2026-11-17T16:04:12Z\n"
         ));
-        assert!(!linea_status(&de_prueba()).contains("sincronizado"));
-        assert!(!texto_board(&de_prueba(), "ok", None).contains("sincronizado"));
+        assert!(!linea_status(&de_prueba(), Idioma::Es).contains("sincronizado"));
+        assert!(!texto_board(&de_prueba(), "ok", None, Idioma::Es).contains("sincronizado"));
     }
 
     /// C3b: `board` lista los cuatro grupos con ID, titulo, quien y PR, y
@@ -1139,7 +1201,7 @@ mod tests {
             Err(i) => Consulta::de_fallo(&i),
         };
         let t = de_prueba();
-        let (texto, i) = board_de(&t, &consulta, &[]);
+        let (texto, i) = board_de(&t, &consulta, &[], Idioma::Es);
         assert_eq!(
             i.linea(),
             "board ok commit=0123456789ab plataforma=ok en-diseno=TASK-001 en-curso=TASK-002 \
@@ -1175,7 +1237,7 @@ mod tests {
     #[test]
     fn plataforma_que_falla_deja_el_estado_entero() {
         let t = de_prueba();
-        let (base, _) = board_de(&t, &Consulta::NoConsultada, &[]);
+        let (base, _) = board_de(&t, &Consulta::NoConsultada, &[], Idioma::Es);
         for (fallo, nombre) in [
             (Informe::nuevo("prs-abiertos", Resultado::Sinred), "sin-red"),
             (
@@ -1201,7 +1263,7 @@ mod tests {
                 Ok(v) => Consulta::Hecha(v),
                 Err(i) => Consulta::de_fallo(&i),
             };
-            let (texto, i) = board_de(&t, &consulta, &[]);
+            let (texto, i) = board_de(&t, &consulta, &[], Idioma::Es);
             assert_eq!(i.resultado, Resultado::Ok);
             assert_eq!(i.valor("plataforma"), Some(nombre));
             let linea = i.linea();
@@ -1226,4 +1288,79 @@ mod tests {
             assert!(avisos.starts_with("aviso: no se"), "{avisos}");
         }
     }
+
+    /// TASK-124 (C2, MEN-2 de TASK-032): con varios PR en la misma rama
+    /// gana el que no es borrador y, entre iguales, el de numero menor.
+    #[test]
+    fn cruzar_prefiere_el_pr_que_no_es_borrador() {
+        let t = de_prueba();
+        let c = cruzar(&t, &[pr(3, "feature/c", true), pr(8, "feature/c", false)]);
+        assert_eq!(c.pr.get("TASK-003"), Some(&(8, false)));
+        assert!(!c.revision_sin_pr.contains(&"TASK-003".to_owned()));
+        let c = cruzar(&t, &[pr(11, "feature/c", false), pr(3, "feature/c", false)]);
+        assert_eq!(c.pr.get("TASK-003"), Some(&(3, false)));
+        let c = cruzar(&t, &[pr(11, "feature/c", true), pr(3, "feature/c", true)]);
+        assert_eq!(c.pr.get("TASK-003"), Some(&(3, true)));
+    }
+
+    /// TASK-124 (C4): las etiquetas del texto de `board` y de `status` van
+    /// en el idioma que se pide; el informe no cambia.
+    #[test]
+    fn texto_en_el_idioma_de_la_persona() {
+        let t = Tablero {
+            sincronizado: Some("2026-11-17T16:04:12Z".to_owned()),
+            en_diseno: Vec::new(),
+            ilegibles: vec!["TASK-010".to_owned()],
+            inactivas: [("TASK-002".to_owned(), 16)].into(),
+            ..de_prueba()
+        };
+        let consulta = Consulta::Hecha(vec![pr(5, "feature/b", true)]);
+        let (en, i_en) = board_de(&t, &consulta, &[], Idioma::En);
+        let (es, i_es) = board_de(&t, &consulta, &[], Idioma::Es);
+        assert_eq!(i_en.linea(), i_es.linea());
+        for esperado in [
+            "Board · commit 0123456789ab · platform ok · synced 2026-11-17T16:04:12Z\n",
+            "\nIn design (0)\n  none\n",
+            "\nIn progress (1)\n  TASK-002  Titulo de TASK-002  @ana  #5 (draft)  · no activity for 16 days\n",
+            "\nIn review (3)\n",
+            "\nReady to start (1)\n",
+            "\nDone: 4 · Discarded: 1\nUnreadable: TASK-010\n",
+        ] {
+            assert!(en.contains(esperado), "falta {esperado:?} en:\n{en}");
+        }
+        for ajeno in [
+            "En diseño",
+            "ninguna",
+            "borrador",
+            "Tablero",
+            "sincronizado",
+        ] {
+            assert!(!en.contains(ajeno), "{ajeno:?} en:\n{en}");
+        }
+        for esperado in [
+            "Tablero · commit 0123456789ab · plataforma ok · sincronizado 2026-11-17T16:04:12Z\n",
+            "\nEn diseño (0)\n  ninguna\n",
+            "  TASK-002  Titulo de TASK-002  @ana  #5 (borrador)  · sin actividad hace 16 días\n",
+            "\nTerminadas: 4 · Descartadas: 1\nIlegibles: TASK-010\n",
+        ] {
+            assert!(es.contains(esperado), "falta {esperado:?} en:\n{es}");
+        }
+        assert_eq!(
+            linea_status(&t, Idioma::En),
+            format!(
+                "in progress: TASK-002 @ana · in review: TASK-003 @luis, TASK-004, TASK-005 · \
+                 ready to start: TASK-006 · commit {COMMIT} · synced 2026-11-17T16:04:12Z"
+            )
+        );
+        assert_eq!(
+            linea_status(
+                &Tablero {
+                    commit: COMMIT.to_owned(),
+                    ..Tablero::default()
+                },
+                Idioma::En
+            ),
+            format!("nothing in progress or ready to start · commit {COMMIT}")
+        );
+    }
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
tareas/01-en-diseno/TASK-124/tarea.md                                                     |  47 -----------------------------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-124/planificacion/brainstorm/peticion-plan-1.md |   0
 tareas/{01-en-diseno => 02-en-curso}/TASK-124/planificacion/plan-final.md                 |   0
 tareas/02-en-curso/TASK-124/tarea.md                                                      | 101 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 4 files changed, 101 insertions(+), 47 deletions(-)
````

## Tests del diff (2 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/prs_abiertos.rs" ":(literal)crates/tc2/tests/tablero.rs"
````

````
crates/tc2/tests/prs_abiertos.rs | 19 +++++++++++++++++--
 crates/tc2/tests/tablero.rs      | 25 +++++++++++++++++++++++++
 2 files changed, 42 insertions(+), 2 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

