# Peticion de revision — TASK-121 (ronda 1)

- Tarea: TASK-121 — Seguimiento de F3-3: menores aceptados de tc2 next
- Rama revisada: fix/task-121-seguimiento-de-f3-3-menores-aceptados-de
- Rama base: develop
- Commit revisado (HEAD): efbc7f8e977df0adb9066295d37fe0eca23a63bd
- Fecha: 2026-11-30
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-121 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-121/tarea.md
- tareas/03-en-revision/TASK-121/planificacion/
- crates/tc2/src/estado/mod.rs
- crates/tc2/src/estado/tareas.rs
- crates/tc2/src/grafo.rs
- crates/tc2/src/roadmap/zona.rs
- crates/tc2/src/siguiente.rs
- crates/tc2/src/situacion.rs

## Commits a revisar (git log develop..HEAD)

````
efbc7f8 docs(TASK-121): criterios, resultado y autorrevision
dc791ac fix(TASK-121): menores aceptados de F3-3 en next
7eec4ad chore(TASK-121): tarea en curso
````

## Diff de tu dominio (6 fichero(s) de 6; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/estado/mod.rs b/crates/tc2/src/estado/mod.rs
index 48a43b1..37e139b 100644
--- a/crates/tc2/src/estado/mod.rs
+++ b/crates/tc2/src/estado/mod.rs
@@ -43,7 +43,7 @@ pub(crate) use lectura::referencia_de_lectura;
 pub use lectura::{Estado, Local, Vista, leer, leer_fresco, local_de, sincronizado_en};
 pub use montaje::{Previsto, montar, montar_con, previsto};
 pub use tareas::{
-    Leida, cambio_de_fase, de_otra_persona, es_tarea_md, por_estado, tarea_de, tareas,
+    Leida, cambio_de_fase, de_otra_persona, es_tarea_md, leidas, por_estado, tarea_de, tareas,
 };
 pub use transaccion::{
     Catalogo, Contexto, Fallo, Operacion, Politica, Roadmap, como_orden, transaccion,
diff --git a/crates/tc2/src/estado/tareas.rs b/crates/tc2/src/estado/tareas.rs
index b392bc2..5f7517a 100644
--- a/crates/tc2/src/estado/tareas.rs
+++ b/crates/tc2/src/estado/tareas.rs
@@ -27,11 +27,24 @@ pub type Leida = (String, Result<Documento, ErrorTarea>);
 pub fn tareas(estado: &dyn Estado, rutas: &[String]) -> Result<Vec<Leida>, Fallo> {
     let mds: Vec<String> = rutas.iter().filter(|r| es_tarea_md(r)).cloned().collect();
     let textos = estado.leer_varios(&mds)?;
-    Ok(mds
+    Ok(leidas(mds, textos))
+}
+
+/// Cada ruta con la lectura de su texto (en el mismo orden). Una ruta
+/// listada cuyo blob no se pudo leer (`None`) va con su error, no se salta
+/// en silencio (TASK-121): quien la usa la trata como ilegible.
+pub fn leidas(rutas: Vec<String>, textos: Vec<Option<String>>) -> Vec<Leida> {
+    rutas
         .into_iter()
         .zip(textos)
-        .filter_map(|(r, t)| t.map(|t| (r, crate::tarea::leer(&t))))
-        .collect())
+        .map(|(r, t)| {
+            let leida = t.map_or_else(
+                || Err(ErrorTarea::general("no se pudo leer el fichero")),
+                |t| crate::tarea::leer(&t),
+            );
+            (r, leida)
+        })
+        .collect()
 }
 
 /// El `tarea.md` de `id` en formato 2, para cambiarlo: la lectura comun de
@@ -202,6 +215,68 @@ mod tests {
         );
     }
 
+    /// Estado que lista `TASK-002/tarea.md` pero no puede leer su blob
+    /// (`EnMemoria` nunca da `None` para una ruta que lista).
+    struct BlobPerdido(crate::estado::prueba::EnMemoria);
+
+    impl Estado for BlobPerdido {
+        fn rutas(&self) -> Vec<String> {
+            let mut r = self.0.rutas();
+            r.push("TASK-002/tarea.md".to_owned());
+            r.sort();
+            r
+        }
+        fn leer(&self, ruta: &str) -> Result<Option<String>, Fallo> {
+            self.0.leer(ruta)
+        }
+    }
+
+    /// `TASK-001` planificada y `TASK-003` que depende de `TASK-002`, cuyo
+    /// blob no se lee.
+    fn con_blob_perdido() -> BlobPerdido {
+        let md = |id: &str, deps: &[&str]| {
+            let mut t = Tarea::nueva(id, "t", "2026-01-01");
+            t.dependencias = deps.iter().map(|d| (*d).to_owned()).collect();
+            t.escribir(&Cuerpo::leer(""))
+        };
+        BlobPerdido(crate::estado::prueba::estado(&[
+            ("TASK-001", md("TASK-001", &[])),
+            ("TASK-003", md("TASK-003", &["TASK-002"])),
+        ]))
+    }
+
+    /// TASK-121 (C2): un `tarea.md` listado cuyo blob no se lee sale con su
+    /// error, no desaparece.
+    #[test]
+    fn blob_ilegible_es_error() {
+        let l = tareas(&con_blob_perdido(), &con_blob_perdido().rutas());
+        let Ok(l) = l else {
+            unreachable!("{l:?}");
+        };
+        let rutas: Vec<&str> = l.iter().map(|(r, _)| r.as_str()).collect();
+        assert_eq!(
+            rutas,
+            [
+                "TASK-001/tarea.md",
+                "TASK-002/tarea.md",
+                "TASK-003/tarea.md"
+            ]
+        );
+        assert!(l[0].1.is_ok() && l[1].1.is_err() && l[2].1.is_ok(), "{l:?}");
+    }
+
+    /// TASK-121 (C2): `next` (la situacion comun) cuenta ese blob en
+    /// `ilegibles=` y bloquea a quien depende de el.
+    #[test]
+    fn blob_ilegible_sale_en_ilegibles_de_la_situacion() {
+        let s = crate::situacion::calcular(&con_blob_perdido());
+        let Ok(s) = s else {
+            unreachable!("{s:?}");
+        };
+        assert_eq!(s.ilegibles, ["TASK-002"]);
+        assert_eq!(s.listas, ["TASK-001"]);
+    }
+
     #[test]
     fn rutas_de_tarea_md() {
         for r in [
diff --git a/crates/tc2/src/grafo.rs b/crates/tc2/src/grafo.rs
index 10ea66d..8422057 100644
--- a/crates/tc2/src/grafo.rs
+++ b/crates/tc2/src/grafo.rs
@@ -125,7 +125,9 @@ impl Hitos {
 
     /// Hitos de la zona manual (`<!-- manual:inicio ... -->` hasta
     /// `<!-- manual:fin -->`) de un `ROADMAP.md`, con la lectura tolerante de
-    /// [`zona::interior_tolerante`]. Sin zona, ninguno.
+    /// [`zona::interior_tolerante`]: un fin suelto no corta y una segunda
+    /// zona se suma (un hito repetido vale por su primera posicion). Sin
+    /// zona, ninguno.
     pub fn del_roadmap(texto: &str) -> Self {
         Self::de_titulos(&zona::interior_tolerante(texto))
     }
@@ -329,11 +331,14 @@ pub fn listas(o: &Orden, nodos: &[Nodo]) -> Vec<String> {
         .collect()
 }
 
-/// Las que estan en diseno, en curso o en revision, en el orden de trabajo.
+/// Las que estan en diseno, en curso o en revision: primero las del orden
+/// de trabajo y luego las que un ciclo deja atascadas (TASK-121), que alguien
+/// lleva entre manos aunque no tengan orden.
 pub fn en_marcha(o: &Orden, nodos: &[Nodo]) -> Vec<String> {
     let idx = indice(nodos);
     o.orden
         .iter()
+        .chain(&o.atascadas)
         .filter(|id| {
             idx.get(id.as_str())
                 .and_then(|n| n.estado())
@@ -582,6 +587,57 @@ mod tests {
         );
     }
 
+    /// TASK-121 (C1): un fin de zona suelto no corta la lectura y una
+    /// segunda zona manual se suma a la primera.
+    #[test]
+    fn del_roadmap_tolera_fin_suelto_y_suma_zonas() {
+        let r = "<!-- manual:fin -->\n<!-- manual:inicio -->\n### H1 — Uno\n<!-- manual:fin -->\n\
+                 ### H7 — Fuera\n<!-- manual:inicio -->\n### H2 — Dos\n### H1 — Otra vez\n\
+                 <!-- manual:fin -->\n";
+        let h = Hitos::del_roadmap(r);
+        assert_eq!([h.rango(1), h.rango(2)], [0, 1]);
+        assert!(!h.tiene(7));
+        assert_eq!(h.titulo(1), Some("Uno"));
+    }
+
+    /// TASK-121 (C4): una tarea en curso dentro de un ciclo sigue en marcha,
+    /// detras de las del orden.
+    #[test]
+    fn en_curso_en_ciclo_sale_en_marcha() {
+        let nodos = [
+            n("TASK-001", 0, "en-curso", &["TASK-002"]),
+            n("TASK-002", 0, "planificada", &["TASK-001"]),
+            n("TASK-003", 0, "en-revision", &[]),
+        ];
+        let o = orden_de_trabajo(&nodos, &Hitos::default());
+        assert_eq!(o.atascadas, ids(&["TASK-001", "TASK-002"]));
+        assert_eq!(en_marcha(&o, &nodos), ids(&["TASK-003", "TASK-001"]));
+    }
+
+    /// TASK-121 (C5): en formato 1, la etiqueta `descartada` manda sobre
+    /// `estado: terminada`: sale del orden y bloquea a quien dependa de ella,
+    /// con aviso. Diferencia conocida con el oraculo, donde no bloquea
+    /// (TASK-030).
+    #[test]
+    fn descartada_por_etiqueta_y_terminada_bloquea() {
+        let v1 = "---\nid: TASK-001\ntitulo: \"t\"\ntipo: feature\nsprint: 0\netiquetas: [descartada]\n\
+                  complejidad: null\nmodelo_sugerido: sonnet\nestado: terminada\nplan_aprobado: true\n\
+                  rama: feature/task-001-t\nasignado_a: null\nagente_revisor: general-purpose\n\
+                  skills_recomendados: []\nregla_seleccion_skill: null\nultimo_commit_revisado: null\n\
+                  revision_codex: false\ntokens_diseno: null\ntokens_implementacion: null\n\
+                  tokens_revision: null\ncreado: 2026-01-01\nactualizado: 2026-01-01\n\
+                  dependencias: []\n---\n";
+        let d = crate::tarea::leer(v1);
+        assert!(d.is_ok(), "{d:?}");
+        let Ok(d) = d else { return };
+        let nodos = [Nodo::de(&d), n("TASK-002", 0, "planificada", &["TASK-001"])];
+        assert_eq!(nodos[0].fase, Fase::Descartada);
+        let o = orden_de_trabajo(&nodos, &Hitos::default());
+        assert_eq!(o.orden, ids(&["TASK-002"]));
+        assert!(listas(&o, &nodos).is_empty());
+        assert_eq!(o.avisos.depende_de_descartada, ids(&["TASK-002>TASK-001"]));
+    }
+
     #[test]
     fn nodo_de_los_dos_formatos() {
         let v1 = "---\nid: TASK-005\ntitulo: \"t\"\ntipo: feature\nsprint: 2\netiquetas: [x, descartada]\n\
diff --git a/crates/tc2/src/roadmap/zona.rs b/crates/tc2/src/roadmap/zona.rs
index 7460975..b600e25 100644
--- a/crates/tc2/src/roadmap/zona.rs
+++ b/crates/tc2/src/roadmap/zona.rs
@@ -93,8 +93,9 @@ pub fn extraer(texto: &str) -> Result<Option<&str>, Rota> {
 }
 
 /// Las lineas de dentro de la zona (sin las marcas), con LF. Tolerante: un
-/// inicio sin fin llega hasta el final y una segunda marca de inicio se
-/// salta; sin inicio, nada.
+/// inicio sin fin llega hasta el final, una segunda marca de inicio se
+/// salta, un fin suelto no corta y una segunda zona se suma a la primera
+/// (TASK-121; [`extraer`] la avisa como rota); sin inicio, nada.
 pub fn interior_tolerante(texto: &str) -> String {
     let mut dentro = false;
     let mut zona = String::new();
@@ -102,7 +103,7 @@ pub fn interior_tolerante(texto: &str) -> String {
         if es_inicio(l) {
             dentro = true;
         } else if es_fin(l) {
-            break;
+            dentro = false;
         } else if dentro {
             zona.push_str(l);
             zona.push('\n');
diff --git a/crates/tc2/src/siguiente.rs b/crates/tc2/src/siguiente.rs
index 8065eeb..d450f55 100644
--- a/crates/tc2/src/siguiente.rs
+++ b/crates/tc2/src/siguiente.rs
@@ -197,6 +197,28 @@ mod tests {
         );
     }
 
+    /// TASK-121 (C4): una tarea en curso dentro de un ciclo sale en
+    /// `en-marcha=` y en `ciclos=`.
+    #[test]
+    fn en_curso_en_ciclo_sale_en_marcha_y_en_ciclos() {
+        let mut m = BTreeMap::new();
+        m.insert(
+            "TASK-001/tarea.md".into(),
+            tarea("TASK-001", 0, "en-curso", &["TASK-002"]),
+        );
+        m.insert(
+            "TASK-002/tarea.md".into(),
+            tarea("TASK-002", 0, "planificada", &["TASK-001"]),
+        );
+        let c = calcular(&EnMemoria(m));
+        assert!(c.is_ok(), "{c:?}");
+        let Ok(c) = c else { return };
+        assert_eq!(
+            c.informe("0123456789ab").linea(),
+            "next ok listas= en-marcha=TASK-001 commit=0123456789ab ciclos=TASK-001,TASK-002"
+        );
+    }
+
     #[test]
     fn argumentos_de_mas_es_uso() {
         let s = orden(&["x".to_owned()], false, Idioma::Es);
diff --git a/crates/tc2/src/situacion.rs b/crates/tc2/src/situacion.rs
index 5c5e2e4..bf9f4a5 100644
--- a/crates/tc2/src/situacion.rs
+++ b/crates/tc2/src/situacion.rs
@@ -6,7 +6,7 @@
 //! solo [`Estado::leer_varios`] (un `git cat-file --batch` sobre una
 //! [`crate::estado::Vista`]) y calcula el orden con [`grafo`].
 
-use crate::estado::{Estado, Fallo, es_tarea_md};
+use crate::estado::{Estado, Fallo, es_tarea_md, leidas};
 use crate::grafo::{self, Hitos, Nodo};
 use crate::identidad::convertir_heredado;
 use crate::plataforma::Personas;
@@ -156,11 +156,17 @@ pub fn calcular(estado: &dyn Estado) -> Result<Situacion, Fallo> {
     rutas.pop();
     let mut fichas = Vec::new();
     let mut ilegibles = Vec::new();
-    for (ruta, texto) in rutas.iter().zip(textos) {
-        let Some(texto) = texto else { continue };
-        match crate::tarea::leer(&texto) {
+    for (ruta, leida) in leidas(rutas, textos) {
+        match leida {
             Ok(d) => fichas.push(Ficha::de(&d)),
-            Err(_) => ilegibles.push(ruta.split('/').next().unwrap_or(ruta).to_owned()),
+            // Con el ID de la carpeta (`task-013/` es la `TASK-013`), para
+            // que case con quien dependa de ella (TASK-121).
+            Err(_) => ilegibles.push(
+                ruta.split('/')
+                    .next()
+                    .and_then(crate::tarea::id_de_carpeta)
+                    .unwrap_or(ruta),
+            ),
         }
     }
     let mut nodos: Vec<Nodo> = fichas.iter().map(|f| f.nodo.clone()).collect();
@@ -206,6 +212,26 @@ mod tests {
         Ficha::de(&Documento::Formato2(t, Cuerpo::leer(cuerpo)))
     }
 
+    /// TASK-121 (C3): una carpeta ilegible en minusculas (`task-013/`) es la
+    /// `TASK-013`: casa con quien depende de ella, que queda bloqueada, y no
+    /// es una dependencia inexistente.
+    #[test]
+    fn ilegible_en_minusculas_casa_con_su_dependiente() {
+        let mut t = Tarea::nueva("TASK-014", "t", "2026-01-01");
+        t.dependencias = vec!["TASK-013".to_owned()];
+        let e = crate::estado::prueba::EnMemoria::de_rutas(&[
+            ("task-013/tarea.md", "---\nid: roto\n".to_owned()),
+            ("TASK-014/tarea.md", t.escribir(&Cuerpo::leer(""))),
+        ]);
+        let s = calcular(&e);
+        let Ok(s) = s else {
+            unreachable!("{s:?}");
+        };
+        assert_eq!(s.ilegibles, ["TASK-013"]);
+        assert!(s.listas.is_empty(), "{:?}", s.listas);
+        assert!(s.orden.avisos.dependencias_inexistentes.is_empty());
+    }
+
     /// TASK-081 (D2a): la ultima fila cuenta tambien si es `pausa`. Los dias
     /// son completos; la regla de la actividad (y su margen para un reloj
     /// adelantado) vive en `ciclo::liberar::actividad_conocida` (TASK-125).
````

## Excluido del diff (4 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-121/tarea.md                                                     |  47 ----------------------------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-121/planificacion/brainstorm/peticion-plan-1.md |   0
 tareas/{01-en-diseno => 02-en-curso}/TASK-121/planificacion/plan-final.md                 |   0
 tareas/02-en-curso/TASK-121/tarea.md                                                      | 104 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 4 files changed, 104 insertions(+), 47 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `leidas` (crates/tc2/src/estado/tareas.rs:36) ~ `Leida` (crates/tc2/src/inventario.rs:434), `leidas` (crates/tc2/src/doctor/plataforma.rs:314), `Leida1` (crates/tc2/src/estimacion/historico.rs:418)
- `rutas` (crates/tc2/src/estado/tareas.rs:223) ~ `rutas` (crates/tc2/src/alta.rs:751), `rutas` (crates/tc2/src/estado/lectura.rs:19), `rutas` (crates/tc2/src/estado/lectura.rs:101) y 6 mas
- `leer` (crates/tc2/src/estado/tareas.rs:229) ~ `leer` (crates/tc2/src/config/mod.rs:463), `leer` (crates/tc2/src/estado/dueno.rs:100), `leer` (crates/tc2/src/estado/frescura.rs:211) y 25 mas

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `leer` (crates/tc2/src/estado/tareas.rs:229) ~ `leer` (crates/tc2/src/toma/mod.rs:229): 100 %
- `en_curso_en_ciclo_sale_en_marcha` (crates/tc2/src/grafo.rs:606) ~ `dependencia_descartada_bloquea_y_avisa` (crates/tc2/src/grafo.rs:415): 97 %
- `en_curso_en_ciclo_sale_en_marcha` (crates/tc2/src/grafo.rs:606) ~ `id_repetido_avisa` (crates/tc2/src/grafo.rs:455): 92 %

