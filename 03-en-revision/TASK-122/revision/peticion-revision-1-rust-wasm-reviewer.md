# Peticion de revision — TASK-122 (ronda 1)

- Tarea: TASK-122 — tc2 roadmap --grafo: grafo completo de tareas (RF-04)
- Rama revisada: feature/task-122-tc2-roadmap-grafo-grafo-completo-de-tare
- Rama base: develop
- Commit revisado (HEAD): 61817ff53104dc1934c4913bb975c1d5de3d2772
- Fecha: 2026-11-30
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-122 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-122/tarea.md
- tareas/03-en-revision/TASK-122/planificacion/
- crates/tc2/src/i18n/catalogo/roadmap.rs
- crates/tc2/src/roadmap/generar.rs
- crates/tc2/src/roadmap/mermaid.rs
- crates/tc2/src/roadmap/mod.rs
- crates/tc2/tests/roadmap.rs

## Commits a revisar (git log develop..HEAD)

````
61817ff chore(TASK-122): criterios, resultado y autorrevision
6c0f79e feat(TASK-122): tc2 roadmap --grafo imprime el grafo completo en Mermaid
5ec29c7 chore(TASK-122): tarea en curso
````

## Diff de tu dominio (5 fichero(s) de 5; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/i18n/catalogo/roadmap.rs b/crates/tc2/src/i18n/catalogo/roadmap.rs
index 2355473..685676c 100644
--- a/crates/tc2/src/i18n/catalogo/roadmap.rs
+++ b/crates/tc2/src/i18n/catalogo/roadmap.rs
@@ -2,8 +2,8 @@
 
 crate::i18n::textos! {
     USO_ROADMAP {
-        es: "uso: roadmap [--comparar | --escribir] [--json]",
-        en: "usage: roadmap [--comparar | --escribir] [--json]",
+        es: "uso: roadmap [--comparar | --escribir | --grafo] [--json]",
+        en: "usage: roadmap [--comparar | --escribir | --grafo] [--json]",
     }
     DESFASADO {
         es: "el ROADMAP.md publicado no esta al dia: ejecuta tc2 roadmap --escribir",
@@ -25,6 +25,10 @@ crate::i18n::textos! {
         es: "aviso: no se pudo leer la lista de personas de la base; los asignados heredados se muestran tal cual",
         en: "warning: the list of people in the base could not be read; inherited assignees are shown as they are",
     }
+    AVISO_GRAFO_GRANDE {
+        es: "aviso: el grafo ({nodos} nodos, {aristas} aristas) pasa de lo que GitHub y GitLab dibujan; sale entero, pero pegado en un .md no se vera",
+        en: "warning: the graph ({nodos} nodes, {aristas} edges) is larger than GitHub and GitLab draw; it is printed whole, but pasted into a .md it will not render",
+    }
     ZONA_ROTA {
         es: "la zona manual de {donde} esta rota ({motivo}): deja una sola zona que abra con «<!-- manual:inicio -->» y cierre con «<!-- manual:fin -->», y publicala con tc2 roadmap --escribir",
         en: "the manual zone in {donde} is broken ({motivo}): keep a single zone that opens with «<!-- manual:inicio -->» and closes with «<!-- manual:fin -->», and publish it with tc2 roadmap --escribir",
diff --git a/crates/tc2/src/roadmap/generar.rs b/crates/tc2/src/roadmap/generar.rs
index 92929b9..d3888a8 100644
--- a/crates/tc2/src/roadmap/generar.rs
+++ b/crates/tc2/src/roadmap/generar.rs
@@ -64,8 +64,7 @@ impl<'a> Datos<'a> {
             .fichas
             .values()
             .copied()
-            .filter(|f| matches!(f.nodo.estado(), Some(e) if e != TERMINADA))
-            .filter(|f| filtro(f))
+            .filter(|f| abierta(f) && filtro(f))
             .collect();
         v.sort_by_key(|f| {
             (
@@ -143,6 +142,11 @@ impl<'a> Datos<'a> {
     }
 }
 
+/// Viva y no terminada.
+fn abierta(f: &Ficha) -> bool {
+    matches!(f.nodo.estado(), Some(e) if e != TERMINADA)
+}
+
 /// Dependencias sin repetir, en su orden.
 fn deps(f: &Ficha) -> Vec<&str> {
     let mut vistas = BTreeSet::new();
@@ -332,17 +336,9 @@ fn grafo_del_hito(d: &Datos<'_>, abiertas: &[&Ficha]) -> String {
                     Some(g) => mermaid::Nodo {
                         id: dep.to_owned(),
                         titulo: String::new(),
-                        clase: match &g.nodo.fase {
-                            Fase::Descartada => "descartada",
-                            Fase::Viva(e) if e == TERMINADA => "terminada",
-                            _ => "borde",
-                        },
-                    },
-                    None if d.ilegibles.contains(dep) => mermaid::Nodo {
-                        id: dep.to_owned(),
-                        titulo: "(ilegible)".to_owned(),
-                        clase: "borde",
+                        clase: clase(g),
                     },
+                    None if d.ilegibles.contains(dep) => ilegible(dep),
                     // Inexistente: ya se avisa arriba; no se dibuja.
                     None => continue,
                 };
@@ -355,6 +351,73 @@ fn grafo_del_hito(d: &Datos<'_>, abiertas: &[&Ficha]) -> String {
     mermaid::bloque(&nodos, &aristas)
 }
 
+/// Clase Mermaid de una tarea que no esta abierta (o que se dibuja fuera de
+/// su hito): descartada, terminada o, si no, de borde.
+fn clase(f: &Ficha) -> &'static str {
+    match &f.nodo.fase {
+        Fase::Descartada => "descartada",
+        Fase::Viva(e) if e == TERMINADA => "terminada",
+        _ => "borde",
+    }
+}
+
+/// Nodo de una tarea ilegible, que solo se conoce por su ID.
+fn ilegible(id: &str) -> mermaid::Nodo {
+    mermaid::Nodo {
+        id: id.to_owned(),
+        titulo: "(ilegible)".to_owned(),
+        clase: "borde",
+    }
+}
+
+/// El grafo completo de `roadmap --grafo` (RF-04, TASK-122).
+pub struct Grafo {
+    /// El bloque ```` ```mermaid ```` entero, sin el corte de
+    /// [`mermaid::bloque`].
+    pub texto: String,
+    /// Nodos dibujados.
+    pub nodos: usize,
+    /// Aristas dibujadas.
+    pub aristas: usize,
+}
+
+/// Todas las tareas de `s` y sus dependencias: primero las abiertas en el
+/// orden de trabajo de `next` (las atascadas detras, por numero), luego las
+/// terminadas y descartadas por numero y al final las ilegibles. Una
+/// dependencia inexistente no se dibuja (como en [`grafo_del_hito`]).
+pub fn grafo(s: &Situacion) -> Grafo {
+    let personas = Personas::default();
+    let d = Datos::nuevos(s, &personas);
+    let abiertas = d.abiertas(|_| true);
+    let mut cerradas: Vec<&Ficha> = d.fichas.values().copied().filter(|f| !abierta(f)).collect();
+    cerradas.sort_by_key(|f| grafo::numero_y_sufijo(&f.nodo.id));
+    let mut nodos: Vec<mermaid::Nodo> = Vec::new();
+    let mut aristas = Vec::new();
+    for f in abiertas.iter().chain(&cerradas) {
+        nodos.push(mermaid::Nodo {
+            id: f.nodo.id.clone(),
+            titulo: f.titulo.clone(),
+            clase: if abierta(f) { d.estado(f).1 } else { clase(f) },
+        });
+        for dep in deps(f) {
+            if d.fichas.contains_key(dep) || d.ilegibles.contains(dep) {
+                aristas.push((dep.to_owned(), f.nodo.id.clone()));
+            }
+        }
+    }
+    nodos.extend(
+        d.ilegibles
+            .iter()
+            .filter(|id| !d.fichas.contains_key(*id))
+            .map(|id| ilegible(id)),
+    );
+    Grafo {
+        texto: mermaid::dibujo(&nodos, &aristas),
+        nodos: nodos.len(),
+        aristas: aristas.len(),
+    }
+}
+
 /// Las terminadas o las descartadas, plegadas; con `motivo`, cada linea
 /// lleva el de su descarte (`sin motivo` en una de formato 1, que no lo
 /// guarda: lo trae la migracion de F1-12).
diff --git a/crates/tc2/src/roadmap/mermaid.rs b/crates/tc2/src/roadmap/mermaid.rs
index b261956..8be014a 100644
--- a/crates/tc2/src/roadmap/mermaid.rs
+++ b/crates/tc2/src/roadmap/mermaid.rs
@@ -1,7 +1,8 @@
 //! Bloque Mermaid de un hito (ADR F1-1, decision 3: un grafo por hito no
 //! cerrado). Acotado a lo que GitHub y GitLab pintan: menos de
 //! [`MAX_ARISTAS`] aristas y de [`MAX_CARACTERES`] caracteres (C6 de
-//! TASK-031); si no cabe, una nota en su lugar.
+//! TASK-031); si no cabe, una nota en su lugar. El grafo completo de
+//! `roadmap --grafo` (TASK-122) es el mismo [`dibujo`], sin ese corte.
 //!
 //! Hoja pura.
 
@@ -75,6 +76,25 @@ pub fn escapar(texto: &str) -> String {
 /// El bloque ```` ```mermaid ```` con `nodos` y `aristas` (`(de, a)`: `a`
 /// depende de `de`), o una nota si pasa de los limites.
 pub fn bloque(nodos: &[Nodo], aristas: &[(String, String)]) -> String {
+    let s = dibujo(nodos, aristas);
+    if demasiado_grande(aristas.len(), &s) {
+        return format!(
+            "_Grafo de este hito demasiado grande para dibujarlo ({} nodos, {} aristas)._\n",
+            nodos.len(),
+            aristas.len()
+        );
+    }
+    s
+}
+
+/// Si un dibujo con `aristas` aristas y texto `dibujo` pasa de lo que GitHub
+/// y GitLab pintan.
+pub fn demasiado_grande(aristas: usize, dibujo: &str) -> bool {
+    aristas >= MAX_ARISTAS || dibujo.chars().count() >= MAX_CARACTERES
+}
+
+/// El bloque ```` ```mermaid ```` con `nodos` y `aristas`, sin limite.
+pub fn dibujo(nodos: &[Nodo], aristas: &[(String, String)]) -> String {
     let mut s = String::from("```mermaid\nflowchart TD\n");
     for n in nodos {
         let _ = if n.titulo.is_empty() {
@@ -99,13 +119,6 @@ pub fn bloque(nodos: &[Nodo], aristas: &[(String, String)]) -> String {
         }
     }
     s.push_str("```\n");
-    if aristas.len() >= MAX_ARISTAS || s.chars().count() >= MAX_CARACTERES {
-        return format!(
-            "_Grafo de este hito demasiado grande para dibujarlo ({} nodos, {} aristas)._\n",
-            nodos.len(),
-            aristas.len()
-        );
-    }
     s
 }
 
diff --git a/crates/tc2/src/roadmap/mod.rs b/crates/tc2/src/roadmap/mod.rs
index 440ceb8..844e5bd 100644
--- a/crates/tc2/src/roadmap/mod.rs
+++ b/crates/tc2/src/roadmap/mod.rs
@@ -7,13 +7,16 @@
 //!   operacion; `next` y `--comparar` lo avisan). Es el generador que recibe
 //!   cada transaccion de estado ([`crate::estado::Contexto::nuevo`]): se
 //!   regenera, nunca se mergea (ADR F1-2, D2.4).
-//! - La orden `roadmap [--comparar | --escribir] [--json]` (D2): sin
+//! - La orden `roadmap [--comparar | --escribir | --grafo] [--json]` (D2): sin
 //!   opciones imprime el ROADMAP que toca sobre el estado recien traido
 //!   (F3-5b: trae la rama de estado y solo escribe
 //!   `origin/taskcodetwo/tareas` y la marca de sincronizacion); `--comparar`
 //!   dice si lo publicado esta al dia (`ok`) o no (`rechazada
 //!   motivo=desfasado|roadmap-roto`), sin escribir; `--escribir` lo publica
-//!   como una transaccion mas ([`Regenerar`]). La hora de la ultima
+//!   como una transaccion mas ([`Regenerar`]); `--grafo` (TASK-122, RF-04)
+//!   imprime el grafo completo en Mermaid con la misma lectura que sin
+//!   opciones, sin commitearlo (ADR F1-1) y sin el corte de lo que pinta
+//!   GitHub, que solo se avisa. La hora de la ultima
 //!   sincronizacion va en `remoto=` y `sincronizado=` y, en el texto, a
 //!   stderr: el stdout sigue siendo el ROADMAP byte a byte.
 //! - La zona manual se edita en `tareas/ROADMAP.md` y se publica con
@@ -65,6 +68,8 @@ pub fn personas_y_aviso(g: &Git, dir: &Path) -> (Personas, bool) {
 const FUERA_DE_ZONA: &str = "fuera-de-zona";
 /// Aviso: la lista de personas existe y no se pudo leer.
 const PERSONAS_ILEGIBLES: &str = "personas-ilegibles";
+/// Aviso: el grafo de `--grafo` pasa de lo que GitHub y GitLab pintan.
+const GRAFO_GRANDE: &str = "grafo-grande";
 
 /// `avisos=` con los avisos que haya (ninguno: sin la clave).
 fn con_avisos(i: Informe, avisos: &[&str]) -> Informe {
@@ -85,6 +90,9 @@ fn texto_de_avisos(i: &Informe, idioma: Idioma) -> String {
         let m = match a.as_str() {
             FUERA_DE_ZONA => Mensaje::nuevo(&txt::AVISO_FUERA_DE_ZONA).con("donde", donde()),
             PERSONAS_ILEGIBLES => Mensaje::nuevo(&txt::AVISO_PERSONAS_ILEGIBLES),
+            GRAFO_GRANDE => Mensaje::nuevo(&txt::AVISO_GRAFO_GRANDE)
+                .con("nodos", i.valor("nodos").unwrap_or_default())
+                .con("aristas", i.valor("aristas").unwrap_or_default()),
             _ => continue,
         };
         s.push_str(&m.texto(idioma));
@@ -251,15 +259,19 @@ pub enum Modo {
     Comparar,
     /// Publicarlo.
     Escribir,
+    /// Imprimir el grafo completo (solo lee, TASK-122).
+    Grafo,
 }
 
-/// `roadmap [--comparar | --escribir]` (sin `--json`, que quita `lib.rs`)
+/// `roadmap [--comparar | --escribir | --grafo]` (sin `--json`, que quita
+/// `lib.rs`)
 /// en la carpeta actual; `catalogo` re-ejecuta las pendientes.
 pub fn orden(args: &[String], json: bool, idioma: Idioma, catalogo: Catalogo<'_>) -> Salida {
     let modo = match args {
         [] => Modo::Imprimir,
         [a] if a == "--comparar" => Modo::Comparar,
         [a] if a == "--escribir" => Modo::Escribir,
+        [a] if a == "--grafo" => Modo::Grafo,
         _ => {
             return Informe::nuevo(NOMBRE, Resultado::Uso)
                 .con("motivo", "argumentos")
@@ -277,11 +289,13 @@ pub fn orden(args: &[String], json: bool, idioma: Idioma, catalogo: Catalogo<'_>
     };
     let g = Git::nuevo();
     let ahora = crate::fecha::ahora();
-    // La frescura de las dos que leen (F3-5b): en el texto de `roadmap`, la
-    // hora va a stderr (el stdout es el ROADMAP byte a byte, C9).
+    // La frescura de las que leen (F3-5b): en el texto de `roadmap` y de
+    // `--grafo`, la hora va a stderr (el stdout es el ROADMAP o el grafo
+    // byte a byte, C9).
     let mut frescura = None;
+    let leer = if modo == Modo::Grafo { grafo } else { imprimir };
     let i = match modo {
-        Modo::Imprimir => match imprimir(&g, &dir, ahora) {
+        Modo::Imprimir | Modo::Grafo => match leer(&g, &dir, ahora) {
             Ok((texto, i, f)) if !json => {
                 let mut stderr = texto_de_avisos(&i, idioma);
                 if let Some(m) = f.linea(ahora) {
@@ -365,6 +379,33 @@ fn imprimir(g: &Git, dir: &Path, ahora: u64) -> Result<(String, Informe, Frescur
     }
 }
 
+/// `--grafo`: el grafo completo sobre el estado recien traido, con la misma
+/// lectura que [`imprimir`] y sin escribir nada mas; el informe `ok` lleva
+/// `commit=`, `nodos=`, `aristas=` y, si pasa de lo que pinta GitHub,
+/// `avisos=grafo-grande`. No necesita la zona manual: rota, sale igual.
+fn grafo(g: &Git, dir: &Path, ahora: u64) -> Result<(String, Informe, Frescura), Informe> {
+    let (s, commit, frescura) = situacion_en(g, dir, ahora)?;
+    let grafo = generar::grafo(&s);
+    let i = informe_del_grafo(&grafo, commit);
+    Ok((grafo.texto, frescura.anotar(i), frescura))
+}
+
+/// El informe `ok` de `--grafo` (sin la frescura).
+fn informe_del_grafo(grafo: &generar::Grafo, commit: String) -> Informe {
+    let avisos = if mermaid::demasiado_grande(grafo.aristas, &grafo.texto) {
+        vec![GRAFO_GRANDE]
+    } else {
+        Vec::new()
+    };
+    con_avisos(
+        Informe::nuevo(NOMBRE, Resultado::Ok)
+            .con("commit", commit)
+            .con("nodos", grafo.nodos.to_string())
+            .con("aristas", grafo.aristas.to_string()),
+        &avisos,
+    )
+}
+
 fn zona_rota(s: &Situacion, commit: &str) -> Informe {
     let motivo = s.roadmap_roto().map_or("", zona::Rota::motivo);
     informe_roto(ROADMAP, motivo).con("commit", commit)
@@ -808,6 +849,59 @@ pub(crate) mod tests {
         assert_eq!(de_estado(&e, &personas()).ok(), Some(referencia));
     }
 
+    /// TASK-122 (C1): por encima de lo que pinta GitHub, `--grafo` saca el
+    /// grafo entero (no la nota de [`mermaid::bloque`]) y lo avisa por
+    /// stderr; por debajo, sin aviso.
+    #[test]
+    fn grafo_grande_sale_entero_y_se_avisa() {
+        let mut m = BTreeMap::new();
+        for n in 0..=mermaid::MAX_ARISTAS {
+            let id = format!("TASK-{n:03}");
+            let deps = if n == 0 {
+                Vec::new()
+            } else {
+                vec![format!("TASK-{:03}", n - 1)]
+            };
+            let deps: Vec<&str> = deps.iter().map(String::as_str).collect();
+            m.insert(
+                format!("{id}/tarea.md"),
+                v2(&id, "t", 1, "planificada", &deps, None),
+            );
+        }
+        let s = situacion::calcular(&EnMemoria(m)).unwrap_or_default();
+        let grafo = generar::grafo(&s);
+        assert_eq!(
+            (grafo.nodos, grafo.aristas),
+            (mermaid::MAX_ARISTAS + 1, mermaid::MAX_ARISTAS)
+        );
+        assert!(
+            grafo.texto.starts_with(
+                "```mermaid
+"
+            ),
+            "{}",
+            grafo.texto
+        );
+        assert!(grafo.texto.contains(
+            "  T499 --> T500
+"
+        ));
+        let i = informe_del_grafo(&grafo, "c".to_owned());
+        assert_eq!(
+            texto_de_avisos(&i, Idioma::Es),
+            "aviso: el grafo (501 nodos, 500 aristas) pasa de lo que GitHub y GitLab dibujan; sale entero, pero pegado en un .md no se vera
+"
+        );
+        let pequeno =
+            generar::grafo(&situacion::calcular(&estado_de_referencia()).unwrap_or_default());
+        let i = informe_del_grafo(&pequeno, "c".to_owned());
+        assert_eq!(texto_de_avisos(&i, Idioma::Es), "");
+        assert_eq!(
+            i.valor("aristas"),
+            Some(pequeno.aristas.to_string().as_str())
+        );
+    }
+
     /// D3: con la zona rota se devuelve el anterior tal cual.
     #[test]
     fn zona_rota_deja_el_anterior() {
````

## Excluido del diff (8 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-122/tarea.md                                                                        |  46 -------------------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-122/planificacion/brainstorm/peticion-brainstorm-arquitectura-1.md |   0
 tareas/{01-en-diseno => 02-en-curso}/TASK-122/planificacion/brainstorm/peticion-brainstorm-riesgos-1.md      |   0
 tareas/{01-en-diseno => 02-en-curso}/TASK-122/planificacion/brainstorm/peticion-unificador-1.md              |   0
 tareas/{01-en-diseno => 02-en-curso}/TASK-122/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md   |   0
 tareas/{01-en-diseno => 02-en-curso}/TASK-122/planificacion/brainstorm/salida-brainstorm-riesgos-1.md        |   0
 tareas/{01-en-diseno => 02-en-curso}/TASK-122/planificacion/plan-final.md                                    |   0
 tareas/02-en-curso/TASK-122/tarea.md                                                                         | 103 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 8 files changed, 103 insertions(+), 46 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/roadmap.rs"
````

````
crates/tc2/tests/roadmap.rs | 119 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++-------------
 1 file changed, 106 insertions(+), 13 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `abierta` (crates/tc2/src/roadmap/generar.rs:146) ~ `abierto` (crates/tc2/src/hallazgos/mod.rs:1347), `abierto` (crates/tc2/src/hallazgos/mod.rs:2355), `abierto` (crates/tc2/src/plataforma/github.rs:382) y 3 mas
- `clase` (crates/tc2/src/roadmap/generar.rs:356) ~ `Clase` (crates/distribucion/src/lib.rs:269), `Clase` (crates/tc2/src/hallazgos/mod.rs:180), `clave` (crates/tc2/src/i18n/mod.rs:142) y 2 mas
- `ilegible` (crates/tc2/src/roadmap/generar.rs:365) ~ `ilegible` (crates/tc2/src/grafo.rs:87), `ilegible` (crates/tc2/src/progreso/linea.rs:132), `ilegible` (crates/tc2/src/version.rs:71)

### Posible duplicacion dentro de la tarea

Definiciones nuevas parecidas entre si: la misma tarea puede estar escribiendo dos veces lo mismo.

- `Grafo` (crates/tc2/src/roadmap/generar.rs:374) ~ `grafo` (crates/tc2/src/roadmap/generar.rs:388)
- `Grafo` (crates/tc2/src/roadmap/generar.rs:374) ~ `grafo` (crates/tc2/src/roadmap/mod.rs:386)
- `grafo` (crates/tc2/src/roadmap/generar.rs:388) ~ `grafo` (crates/tc2/src/roadmap/mod.rs:386)

