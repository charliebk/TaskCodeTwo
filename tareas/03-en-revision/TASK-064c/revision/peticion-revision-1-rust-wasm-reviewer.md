# Peticion de revision — TASK-064c (ronda 1)

- Tarea: TASK-064c — tc2 actualizar: criterio de salida y vuelta atras en rojo (parte c de TASK-064)
- Rama revisada: feature/task-064-f9-2-taskctl-actualizar
- Rama base: develop
- Commit revisado (HEAD): 48d4df4c26955022f61ab7e158efb289f37c7a09
- Fecha: 2026-12-16
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-064c (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-064c/tarea.md
- tareas/03-en-revision/TASK-064c/planificacion/
- crates/tc2/src/i18n/catalogo/actualizar.rs
- crates/tc2/src/metricas/fuente.rs
- crates/tc2/src/migrar.rs
- crates/tc2/src/migrar/aplicar.rs
- crates/tc2/src/migrar/criterio.rs
- crates/tc2/src/migrar/historia.rs
- crates/tc2/tests/actualizar_proyecto.rs

## Commits a revisar (git log develop..HEAD)

````
48d4df4c chore(TASK-064c): resultado y autorrevision
88fec0eb test(TASK-064c): criterio_rojo_vuelve_atras y ROADMAP en repo_aplicable
0d90d9de feat(TASK-064c): criterio de salida de actualizar --plan y rojo con vuelta atras
14101566 feat(TASK-064c): tareas_016 y ruta_016, unico analizador de las carpetas 0.16
7fa7dbef chore(TASK-064c): tarea en curso
3202a29a merge(TASK-064c): develop en feature/task-064-f9-2-taskctl-actualizar para seguir con la parte
````

## Diff de tu dominio (7 fichero(s) de 7; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/i18n/catalogo/actualizar.rs b/crates/tc2/src/i18n/catalogo/actualizar.rs
index 203aef0f..09f7ccd1 100644
--- a/crates/tc2/src/i18n/catalogo/actualizar.rs
+++ b/crates/tc2/src/i18n/catalogo/actualizar.rs
@@ -130,6 +130,10 @@ crate::i18n::textos! {
         es: "el plan es valido, pero esta version todavia no aplica la migracion; no se ha cambiado nada",
         en: "the plan is valid, but this version does not apply the migration yet; nothing was changed",
     }
+    CRITERIO_ROJO {
+        es: "la migracion no pasa el criterio de salida (ADR F1-12 punto 4): {problemas}. Se ha deshecho entera y no se ha publicado nada",
+        en: "the migration does not pass the exit criterion (ADR F1-12 point 4): {problemas}. It has been fully undone and nothing was published",
+    }
     WORKTREE_ENLAZADO {
         es: "la migracion se aplica desde la carpeta principal del repo, no desde un worktree enlazado",
         en: "the migration is applied from the main folder of the repo, not from a linked worktree",
diff --git a/crates/tc2/src/metricas/fuente.rs b/crates/tc2/src/metricas/fuente.rs
index ae817d47..e13a11f3 100644
--- a/crates/tc2/src/metricas/fuente.rs
+++ b/crates/tc2/src/metricas/fuente.rs
@@ -21,37 +21,23 @@ use crate::estado::{self, Estado, Fallo, Vista};
 use crate::git::{self, Git};
 use crate::i18n::Mensaje;
 use crate::i18n::catalogo::metricas as txt;
-
-/// Las carpetas de estado de la 0.16 (`STATE_FOLDER` de taskctl), en el
-/// orden en que se buscan.
-pub const CARPETAS_016: [&str; 5] = [
-    "00-planificadas",
-    "01-en-diseno",
-    "02-en-curso",
-    "03-en-revision",
-    "04-terminadas",
-];
+use crate::tarea::DESCARTADA;
 
 /// `TASK-NNN/...` → `tareas/0N-x/TASK-NNN/...` de las `rutas` de un commit
-/// (ordenadas): solo las de [`CARPETAS_016`], y de cada ID solo la primera
+/// (ordenadas): solo las de las carpetas de la 0.16 que no son
+/// `05-archivadas` (las partes con [`crate::migrar::ruta_016`], el unico
+/// analizador de esas rutas, TASK-064c), y de cada ID solo la primera
 /// carpeta en que aparece.
 pub fn mapear(rutas: &[String]) -> BTreeMap<String, String> {
     let mut carpeta_de: BTreeMap<String, &str> = BTreeMap::new();
     let mut mapa = BTreeMap::new();
     for ruta in rutas {
-        let Some((carpeta, resto)) = ruta.strip_prefix("tareas/").and_then(|r| r.split_once('/'))
-        else {
-            continue;
-        };
-        let Some(id) = resto.split_once('/').map(|(id, _)| id) else {
+        let Some(r) = crate::migrar::ruta_016(ruta).filter(|r| r.estado != DESCARTADA) else {
             continue;
         };
-        if !CARPETAS_016.contains(&carpeta) || crate::tarea::id_de_carpeta(id).is_none() {
-            continue;
-        }
-        let primera = *carpeta_de.entry(id.to_owned()).or_insert(carpeta);
-        if primera == carpeta {
-            mapa.insert(resto.to_owned(), ruta.clone());
+        let primera = *carpeta_de.entry(r.tarea.to_owned()).or_insert(r.carpeta);
+        if primera == r.carpeta {
+            mapa.insert(format!("{}/{}", r.tarea, r.resto), ruta.clone());
         }
     }
     mapa
diff --git a/crates/tc2/src/migrar.rs b/crates/tc2/src/migrar.rs
index e94415a5..a8a62699 100644
--- a/crates/tc2/src/migrar.rs
+++ b/crates/tc2/src/migrar.rs
@@ -26,6 +26,7 @@
 
 pub mod adopcion;
 mod aplicar;
+mod criterio;
 pub mod formato2;
 pub mod historia;
 mod marcador;
@@ -220,33 +221,88 @@ pub(crate) fn tarea_2(texto: &str, estado: &str) -> Option<Result<String, &'stat
     convertida(&doc, &partes, estado, m)
 }
 
+/// Una ruta `tareas/<carpeta de estado>/<carpeta de tarea>/<resto>` de la
+/// 0.16, partida: el unico analizador de esas rutas (TASK-064c), que usan
+/// [`tareas_016`] y las metricas de un repo de la 0.16
+/// ([`crate::metricas::fuente::mapear`]).
+#[derive(Debug, Clone, PartialEq, Eq)]
+pub(crate) struct Ruta016<'a> {
+    /// La carpeta de estado (`04-terminadas`).
+    pub carpeta: &'a str,
+    /// El estado de la 2.0 que da ([`CARPETAS`]).
+    pub estado: &'static str,
+    /// La carpeta de la tarea, tal cual (`TASK-001-slug`).
+    pub tarea: &'a str,
+    /// Su ID canonico ([`id_de_carpeta`]).
+    pub id: String,
+    /// Lo que va tras la carpeta de la tarea (`tarea.md`, `revision/x.md`).
+    pub resto: &'a str,
+}
+
+/// [`Ruta016`] de `ruta`, o `None` si no es de una carpeta de tarea de una
+/// carpeta de estado de la 0.16.
+pub(crate) fn ruta_016(ruta: &str) -> Option<Ruta016<'_>> {
+    let mut partes = ruta.strip_prefix("tareas/")?.splitn(3, '/');
+    let (carpeta, tarea, resto) = (partes.next()?, partes.next()?, partes.next()?);
+    let (_, estado) = CARPETAS.iter().find(|(c, _)| *c == carpeta)?;
+    let id = id_de_carpeta(tarea)?;
+    (!resto.is_empty()).then_some(Ruta016 {
+        carpeta,
+        estado,
+        tarea,
+        id,
+        resto,
+    })
+}
+
+/// Una tarea de la 0.16 de una vista: su `tarea.md`, el estado de su
+/// carpeta, su ID canonico y su texto (`None` si no se pudo leer).
+#[derive(Debug, Clone)]
+pub(crate) struct Tarea016 {
+    /// `tareas/<carpeta>/<tarea>/tarea.md`.
+    pub ruta: String,
+    /// `tareas/<carpeta>/<tarea>`, la ruta de la accion del plan.
+    pub dir: String,
+    pub estado: &'static str,
+    pub id: String,
+    pub texto: Option<String>,
+}
+
+/// Las tareas de las carpetas de la 0.16 de `vista`, en orden de ruta y
+/// leidas en un solo proceso ([`Vista::leer_varios`]): la lectura que
+/// comparten [`movimientos`] y el criterio de salida
+/// ([`criterio::evaluar`], TASK-064c).
+pub(crate) fn tareas_016(vista: &Vista<'_>) -> Result<Vec<Tarea016>, Informe> {
+    let mut tareas: Vec<Tarea016> = vista
+        .rutas()
+        .iter()
+        .filter_map(|ruta| {
+            let r = ruta_016(ruta).filter(|r| r.resto == "tarea.md")?;
+            Some(Tarea016 {
+                ruta: ruta.clone(),
+                dir: format!("tareas/{}/{}", r.carpeta, r.tarea),
+                estado: r.estado,
+                id: r.id,
+                texto: None,
+            })
+        })
+        .collect();
+    let rutas: Vec<String> = tareas.iter().map(|t| t.ruta.clone()).collect();
+    let textos = vista.leer_varios(&rutas).map_err(error_de)?;
+    for (t, texto) in tareas.iter_mut().zip(textos) {
+        t.texto = texto;
+    }
+    Ok(tareas)
+}
+
 /// Los movimientos de las tareas de la vista: una accion por tarea, en
 /// orden de carpeta e ID. Devuelve tambien las precondiciones (tareas a
 /// medias) y los totales.
 fn movimientos(vista: &Vista<'_>, plan: &mut Plan) -> Result<Vec<Accion>, Informe> {
-    let mut tareas: Vec<(String, &str, String, String)> = Vec::new();
-    for ruta in vista.rutas() {
-        let Some(resto) = ruta.strip_prefix("tareas/") else {
-            continue;
-        };
-        let partes: Vec<&str> = resto.split('/').collect();
-        if let [carpeta, id, "tarea.md"] = partes[..]
-            && let Some((_, estado)) = CARPETAS.iter().find(|(c, _)| *c == carpeta)
-            && let Some(canonico) = id_de_carpeta(id)
-        {
-            tareas.push((
-                ruta.clone(),
-                estado,
-                format!("tareas/{carpeta}/{id}"),
-                canonico,
-            ));
-        }
-    }
-    let rutas: Vec<String> = tareas.iter().map(|t| t.0.clone()).collect();
-    let textos = vista.leer_varios(&rutas).map_err(error_de)?;
     let mut acciones = Vec::new();
     let mut vistos = std::collections::BTreeSet::new();
-    for ((_, estado, carpeta, id), texto) in tareas.into_iter().zip(textos) {
+    for t in tareas_016(vista)? {
+        let (estado, carpeta, id, texto) = (t.estado, t.dir, t.id, t.texto);
         // MEN-3 de la ronda 1: el mismo ID en dos carpetas chocaria en el
         // destino; el plan lo dice (F9-2 no podra aplicarlo asi).
         let repetido = !vistos.insert(id.clone());
diff --git a/crates/tc2/src/migrar/aplicar.rs b/crates/tc2/src/migrar/aplicar.rs
index 23ccb09e..b5261f02 100644
--- a/crates/tc2/src/migrar/aplicar.rs
+++ b/crates/tc2/src/migrar/aplicar.rs
@@ -10,6 +10,7 @@
 
 use std::path::Path;
 
+use super::criterio;
 use super::historia::{self, Historia};
 use super::marcador::{self, Marcador};
 use super::{Accion, NOMBRE, Plan};
@@ -186,8 +187,11 @@ pub(super) fn deshacer_no_reanudable(
     }
 }
 
-/// El final del ensayo: la vuelta atras entera tras `hecho`, salga bien o
-/// mal; el fallo lleva `vuelta-atras=hecha` o la parada.
+/// El final del ensayo: tras `hecho`, el criterio de salida ([`criterio`],
+/// TASK-064c) sobre la base y la rama de estado del marcador; en rojo es
+/// un fallo, `rechazada motivo=criterio` con sus claves. Despues, la vuelta
+/// atras entera, salga bien o mal (en verde, de momento, tambien: el push
+/// es de TASK-199); el fallo lleva `vuelta-atras=hecha` o la parada.
 fn ensayo(
     g: &Git,
     principal: &Path,
@@ -195,6 +199,7 @@ fn ensayo(
     m: &Marcador,
     hecho: Result<(), Informe>,
 ) -> Result<(), Informe> {
+    let hecho = hecho.and_then(|()| criterio(g, principal, m));
     match (hecho, vuelta_atras(g, principal, comun, m)) {
         (Ok(()), Ok(())) => Ok(()),
         (Err(i), Ok(())) => Err(i.con("vuelta-atras", "hecha")),
@@ -202,6 +207,17 @@ fn ensayo(
     }
 }
 
+/// [`criterio::evaluar`] sobre la base (`m.sha`) y la rama de estado del
+/// marcador, y su [`criterio::Criterio::exigir`]. Tras `fijar` el
+/// marcador siempre la tiene; sin ella, `error motivo=sin-rama-de-estado`
+/// (nunca un verde sin evaluar).
+fn criterio(g: &Git, principal: &Path, m: &Marcador) -> Result<(), Informe> {
+    let Some(estado) = m.estado.as_deref() else {
+        return Err(Informe::nuevo(NOMBRE, Resultado::Error).con("motivo", "sin-rama-de-estado"));
+    };
+    criterio::evaluar(g, principal, &m.sha, estado)?.exigir()
+}
+
 /// La vuelta atras se paro en `paso` con `v`, tras el fallo `fallo` (o tras
 /// el ensayo, sin fallo): el informe del fallo, o el de `v`, con
 /// `vuelta-atras=parada`, el paso, la causa de la parada (su `motivo` o el
diff --git a/crates/tc2/src/migrar/criterio.rs b/crates/tc2/src/migrar/criterio.rs
new file mode 100644
index 00000000..9cc1ff58
--- /dev/null
+++ b/crates/tc2/src/migrar/criterio.rs
@@ -0,0 +1,504 @@
+//! El criterio de salida de `tc2 actualizar --plan` (TASK-064c; ADR F1-12
+//! punto 4): con la base y la rama de estado ya fijadas, ¿la migracion
+//! conserva lo que tenia la 0.16? Es la `criterio()` de la PoC
+//! (`tareas/04-terminadas/TASK-013/poc/poc-f1-12.py`) en Rust:
+//!
+//! - la instantanea `{id -> titulo, estado, dependencias, sprint,
+//!   etiquetas}` de la base (las carpetas de la 0.16, [`super::tareas_016`])
+//!   es la de la rama de estado, y cada `tarea.md` de esta es de formato 2;
+//! - el `ROADMAP.md` de la rama de estado casa por estructura con sus
+//!   tareas: las mismas filas, con las mismas dependencias y terminada si o
+//!   no; las descartadas no cuentan ([`roadmap`]);
+//! - la base y la rama de estado no tienen `merge-base`;
+//! - cada tarea tiene en la rama de estado al menos tantos commits por ruta
+//!   (un `git log --name-only` por lado: 2 procesos) y tantos por
+//!   `git log --follow` (uno por tarea y lado) como en la base.
+//!
+//! Solo lee: ni refs, ni indice, ni arbol de trabajo.
+
+use std::collections::{BTreeMap, BTreeSet};
+use std::path::Path;
+
+use super::{NOMBRE, error_de, ruta_016, tareas_016};
+use crate::contrato::{Informe, Resultado};
+use crate::estado::{Estado, Vista};
+use crate::estado::{es_tarea_md, tareas};
+use crate::git::{self, Git, Subcomando};
+use crate::i18n::Mensaje;
+use crate::i18n::catalogo::actualizar as txt;
+use crate::tarea::{DESCARTADA, Documento, TERMINADA, id_de_carpeta};
+
+/// El `ROADMAP.md` de la rama de estado (el de `tareas/`, en la raiz).
+const ROADMAP: &str = "ROADMAP.md";
+
+/// Cuantos problemas nombra el diagnostico, como mucho.
+const NOMBRADOS: usize = 5;
+
+/// Lo que la instantanea compara de cada tarea.
+#[derive(Debug, Clone, PartialEq, Eq)]
+pub(super) struct Foto {
+    pub titulo: String,
+    pub estado: String,
+    pub dependencias: Vec<String>,
+    pub sprint: u32,
+    pub etiquetas: Vec<String>,
+}
+
+impl Foto {
+    /// La foto de un `tarea.md` ya leido. En la 0.16 el estado es el de la
+    /// carpeta (`estado_016`); en formato 2, el del frontmatter.
+    fn de(doc: &Documento, estado_016: Option<&str>) -> Self {
+        match doc {
+            Documento::Formato1(t, _) => Self {
+                titulo: t.titulo.clone(),
+                estado: estado_016.unwrap_or(&t.estado).to_owned(),
+                dependencias: t.dependencias.clone(),
+                sprint: t.sprint,
+                etiquetas: t.etiquetas.clone(),
+            },
+            Documento::Formato2(t, _) => Self {
+                titulo: t.titulo.clone(),
+                estado: t.estado.clone(),
+                dependencias: t.dependencias.clone(),
+                sprint: t.sprint,
+                etiquetas: t.etiquetas.clone(),
+            },
+        }
+    }
+}
+
+/// Una instantanea: la foto de cada ID (`None` si su `tarea.md` no se lee).
+pub(super) type Instantanea = BTreeMap<String, Option<Foto>>;
+
+/// `id: campo` por cada campo que difiere entre `antes` y `despues`
+/// (tambien una tarea que falta en un lado o no se lee), ordenado.
+pub(super) fn diferencias(antes: &Instantanea, despues: &Instantanea) -> Vec<String> {
+    let ids: BTreeSet<&String> = antes.keys().chain(despues.keys()).collect();
+    let mut v = Vec::new();
+    for id in ids {
+        let (a, d) = (
+            antes.get(id).cloned().flatten(),
+            despues.get(id).cloned().flatten(),
+        );
+        let (Some(a), Some(d)) = (a, d) else {
+            v.push(format!("{id}: tarea"));
+            continue;
+        };
+        let campos = [
+            ("titulo", a.titulo != d.titulo),
+            ("estado", a.estado != d.estado),
+            ("dependencias", a.dependencias != d.dependencias),
+            ("sprint", a.sprint != d.sprint),
+            ("etiquetas", a.etiquetas != d.etiquetas),
+        ];
+        v.extend(
+            campos
+                .iter()
+                .filter(|(_, distinto)| *distinto)
+                .map(|(c, _)| format!("{id}: {c}")),
+        );
+    }
+    v
+}
+
+/// Una fila del ROADMAP por estructura: dependencias ordenadas y si esta
+/// terminada.
+type Fila = (Vec<String>, bool);
+
+/// `{id -> (dependencias, terminada)}` de las tablas del `ROADMAP.md` de la
+/// 0.16 (`roadmap_estructura()` de la PoC): cada bloque de lineas `|` es
+/// una tabla ([`crate::tabla_md::tabla`]) con las columnas `Tarea`,
+/// `Depende de` y `Estado`. `—`, `-` o nada son ninguna dependencia; la
+/// columna `Estado` es derivada («✅ terminada», «lista para empezar»...):
+/// solo cuenta si dice `terminada`.
+pub(super) fn roadmap(texto: &str) -> BTreeMap<String, Fila> {
+    let mut filas = BTreeMap::new();
+    let mut bloque = String::new();
+    for l in texto.lines().chain(std::iter::once("")) {
+        if l.trim_start().starts_with('|') {
+            bloque.push_str(l);
+            bloque.push('\n');
+            continue;
+        }
+        for f in crate::tabla_md::tabla(&bloque) {
+            let celda = |c: &str| crate::tabla_md::celda(&f, c).unwrap_or_default();
+            let Some(id) = id_de_carpeta(celda("Tarea")) else {
+                continue;
+            };
+            let mut deps: Vec<String> = match celda("Depende de") {
+                "" | "-" | "—" => Vec::new(),
+                d => d.split(',').map(|x| x.trim().to_owned()).collect(),
+            };
+            deps.sort();
+            filas.insert(id, (deps, celda("Estado").contains(TERMINADA)));
+        }
+        bloque.clear();
+    }
+    filas
+}
+
+/// Las filas que el ROADMAP deberia tener segun `despues`: las tareas que
+/// no estan descartadas.
+pub(super) fn vivas(despues: &Instantanea) -> BTreeMap<String, Fila> {
+    despues
+        .iter()
+        .filter_map(|(id, f)| {
+            let f = f.as_ref()?;
+            (f.estado != DESCARTADA).then(|| {
+                let mut deps = f.dependencias.clone();
+                deps.sort();
+                (id.clone(), (deps, f.estado == TERMINADA))
+            })
+        })
+        .collect()
+}
+
+/// Los IDs cuya fila difiere entre `roadmap` y `vivas` (o falta en uno).
+fn filas_distintas(
+    roadmap: &BTreeMap<String, Fila>,
+    vivas: &BTreeMap<String, Fila>,
+) -> Vec<String> {
+    let ids: BTreeSet<&String> = roadmap.keys().chain(vivas.keys()).collect();
+    ids.into_iter()
+        .filter(|id| roadmap.get(*id) != vivas.get(*id))
+        .cloned()
+        .collect()
+}
+
+/// Lo que mide el criterio.
+#[derive(Debug, Clone, PartialEq, Eq)]
+pub(super) struct Criterio {
+    /// Tareas en la base y en la rama de estado.
+    pub antes: usize,
+    pub despues: usize,
+    /// `tarea.md` de la rama de estado en formato 2.
+    pub formato2: usize,
+    /// [`diferencias`] de las instantaneas.
+    pub diferencias: Vec<String>,
+    /// IDs cuya fila del ROADMAP no casa ([`filas_distintas`]).
+    pub roadmap: Vec<String>,
+    /// El `merge-base` de la base y la rama de estado, si lo hay.
+    pub merge_base: Option<String>,
+    /// Tareas de la base con al menos tantos commits por ruta, y por
+    /// `--follow`, en la rama de estado.
+    pub historia: usize,
+    pub follow: usize,
+    /// Las tareas con menos historia: `id ruta e/b follow e/b`.
+    pub cortas: Vec<String>,
+}
+
+impl Criterio {
+    /// Todo se conserva.
+    pub fn verde(&self) -> bool {
+        self.diferencias.is_empty()
+            && self.despues == self.antes
+            && self.formato2 == self.antes
+            && self.roadmap.is_empty()
+            && self.merge_base.is_none()
+            && self.historia == self.antes
+            && self.follow == self.antes
+    }
+
+    /// `informe` con las claves del criterio.
+    pub fn claves(&self, informe: Informe) -> Informe {
+        let de = |n: usize| format!("{n}/{}", self.antes);
+        informe
+            .con("tareas", format!("{}/{}", self.despues, self.antes))
+            .con("formato2", de(self.formato2))
+            .con("diferencias", self.diferencias.len().to_string())
+            .con(
+                "roadmap",
+                if self.roadmap.is_empty() {
+                    "iguales"
+                } else {
+                    "distinto"
+                },
+            )
+            .con(
+                "merge-base",
+                self.merge_base.clone().unwrap_or_else(|| "ninguna".into()),
+            )
+            .con("historia", de(self.historia))
+            .con("follow", de(self.follow))
+    }
+
+    /// En rojo, `rechazada motivo=criterio` con sus claves y un diagnostico
+    /// que nombra los primeros problemas; en verde, `Ok`.
+    pub fn exigir(&self) -> Result<(), Informe> {
+        if self.verde() {
+            return Ok(());
+        }
+        let problemas: Vec<String> = self
+            .diferencias
+            .iter()
+            .cloned()
+            .chain(self.roadmap.iter().map(|id| format!("{id}: {ROADMAP}")))
+            .chain(self.cortas.iter().cloned())
+            .take(NOMBRADOS)
+            .collect();
+        let i = Informe::nuevo(NOMBRE, Resultado::Rechazada).con("motivo", "criterio");
+        Err(self.claves(i).diagnostico(
+            Mensaje::nuevo(&txt::CRITERIO_ROJO).con("problemas", problemas.join("; ")),
+        ))
+    }
+}
+
+/// El criterio de la migracion de `base` (el commit de la 0.16) a la rama
+/// de estado en `estado` (su SHA), leyendo desde `principal`.
+pub(super) fn evaluar(
+    g: &Git,
+    principal: &Path,
+    base: &str,
+    estado: &str,
+) -> Result<Criterio, Informe> {
+    let vista_base =
+        Vista::nueva(g, principal, Some(base.to_owned())).map_err(|i| i.renombrado(NOMBRE))?;
+    let de_la_base = tareas_016(&vista_base)?;
+    let antes: Instantanea = de_la_base
+        .iter()
+        .map(|t| {
+            let foto = t
+                .texto
+                .as_deref()
+                .and_then(|x| crate::tarea::leer(x).ok())
+                .map(|d| Foto::de(&d, Some(t.estado)));
+            (t.id.clone(), foto)
+        })
+        .collect();
+
+    let vista_estado =
+        Vista::nueva(g, principal, Some(estado.to_owned())).map_err(|i| i.renombrado(NOMBRE))?;
+    let leidas = tareas(&vista_estado, &vista_estado.rutas()).map_err(error_de)?;
+    let mut despues = Instantanea::new();
+    let mut formato2 = 0;
+    for (ruta, leida) in &leidas {
+        let Some(id) = ruta.split_once('/').and_then(|(c, _)| id_de_carpeta(c)) else {
+            continue;
+        };
+        formato2 += usize::from(matches!(leida, Ok(Documento::Formato2(..))));
+        despues.insert(id, leida.as_ref().ok().map(|d| Foto::de(d, None)));
+    }
+    let texto_roadmap = vista_estado
+        .leer(ROADMAP)
+        .map_err(error_de)?
+        .unwrap_or_default();
+
+    let merge_base = git::correr(g, principal, NOMBRE, Subcomando::MergeBase, &[base, estado])?;
+    let merge_base = match merge_base.codigo {
+        0 => Some(merge_base.stdout.trim().to_owned()),
+        1 if merge_base.stdout.trim().is_empty() => None,
+        _ => {
+            return Err(Informe::nuevo(NOMBRE, Resultado::Error)
+                .diagnostico(git::git_fallo(Subcomando::MergeBase, &merge_base)));
+        }
+    };
+
+    let por_ruta_base = commits_por_tarea(g, principal, base, &["tareas/"], |f| {
+        ruta_016(f).filter(|r| r.resto == "tarea.md").map(|r| r.id)
+    })?;
+    let por_ruta_estado = commits_por_tarea(g, principal, estado, &[], id_en_la_rama_de_estado)?;
+    let (mut historia, mut follow, mut cortas) = (0, 0, Vec::new());
+    for t in &de_la_base {
+        let (n_base, n_estado) = (
+            por_ruta_base.get(&t.id).copied().unwrap_or(0),
+            por_ruta_estado.get(&t.id).copied().unwrap_or(0),
+        );
+        let f_base = seguidos(g, principal, base, &t.ruta)?;
+        let f_estado = seguidos(g, principal, estado, &format!("{}/tarea.md", t.id))?;
+        historia += usize::from(n_estado >= n_base);
+        follow += usize::from(f_estado >= f_base);
+        if n_estado < n_base || f_estado < f_base {
+            cortas.push(format!(
+                "{}: ruta {n_estado}/{n_base} follow {f_estado}/{f_base}",
+                t.id
+            ));
+        }
+    }
+
+    let vivas = vivas(&despues);
+    Ok(Criterio {
+        antes: antes.len(),
+        despues: despues.len(),
+        formato2,
+        diferencias: diferencias(&antes, &despues),
+        roadmap: filas_distintas(&roadmap(&texto_roadmap), &vivas),
+        merge_base,
+        historia,
+        follow,
+        cortas,
+    })
+}
+
+/// El ID de un `tarea.md` de la historia de la rama de estado: en la raiz
+/// (`TASK-001/tarea.md`, tras el aplanado) o en su carpeta de la 0.16
+/// (`04-terminadas/TASK-001/tarea.md`, los commits del split).
+fn id_en_la_rama_de_estado(ruta: &str) -> Option<String> {
+    if es_tarea_md(ruta) {
+        return ruta.split_once('/').and_then(|(c, _)| id_de_carpeta(c));
+    }
+    ruta_016(&format!("tareas/{ruta}"))
+        .filter(|r| r.resto == "tarea.md")
+        .map(|r| r.id)
+}
+
+/// Cuantos commits de `desde` tocan el `tarea.md` de cada tarea, con un
+/// solo `git log --name-only` (limitado a `rutas`): `id_de` da la tarea de
+/// cada fichero. Un commit de merge no lista ficheros sin `-m`, asi que no
+/// cuenta en ningun lado.
+fn commits_por_tarea(
+    g: &Git,
+    principal: &Path,
+    desde: &str,
+    rutas: &[&str],
+    id_de: impl Fn(&str) -> Option<String>,
+) -> Result<BTreeMap<String, usize>, Informe> {
+    let mut args = vec!["--format=%x00%H", "--name-only", desde, "--"];
+    args.extend_from_slice(rutas);
+    let log = git::exigir(g, principal, NOMBRE, Subcomando::Log, &args)?;
+    let mut cuenta = BTreeMap::new();
+    for commit in log.split('\0').filter(|c| !c.trim().is_empty()) {
+        let ids: BTreeSet<String> = commit.lines().skip(1).filter_map(&id_de).collect();
+        for id in ids {
+            *cuenta.entry(id).or_insert(0) += 1;
+        }
+    }
+    Ok(cuenta)
+}
+
+/// Cuantos commits de `desde` da `git log --follow` sobre `ruta`.
+fn seguidos(g: &Git, principal: &Path, desde: &str, ruta: &str) -> Result<usize, Informe> {
+    let log = git::exigir(
+        g,
+        principal,
+        NOMBRE,
+        Subcomando::Log,
+        &["--follow", "--format=%H", desde, "--", ruta],
+    )?;
+    Ok(log.lines().filter(|l| !l.trim().is_empty()).count())
+}
+
+#[cfg(test)]
+#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
+mod tests {
+    use super::*;
+    use crate::git::prueba::sh;
+    use crate::migrar::historia::{
+        self,
+        tests::{preparar, repo_016},
+    };
+
+    /// Un `tarea.md` de la 0.16 con `dependencias`.
+    fn tarea_016(id: &str, dependencias: &str) -> String {
+        format!(
+            "---\nid: {id}\ntitulo: \"Uno\"\ntipo: feature\nsprint: 2\netiquetas: [web]\ncomplejidad: media\nmodelo_sugerido: sonnet\nestado: planificada\nplan_aprobado: false\nrama: feature/x\nasignado_a: ana\nagente_revisor: general-purpose\nskills_recomendados: []\nregla_seleccion_skill: null\nultimo_commit_revisado: null\nrevision_codex: false\ntokens_diseno: null\ntokens_implementacion: null\ntokens_revision: null\ncreado: 2026-11-01\nactualizado: 2026-11-01\ndependencias: {dependencias}\n---\n## Objetivo\n\nUno.\n"
+        )
+    }
+
+    fn foto(texto: &str, estado_016: Option<&str>) -> Option<Foto> {
+        Some(Foto::de(&crate::tarea::leer(texto).unwrap(), estado_016))
+    }
+
+    /// C1: la tarea convertida a formato 2 tiene la misma foto que la de la
+    /// 0.16; si en la rama de estado le falta una dependencia, la
+    /// instantanea lo dice (y solo eso). Mutacion: comparar solo titulo y
+    /// estado.
+    #[test]
+    fn instantanea_detecta_una_dependencia_borrada() {
+        let v1 = tarea_016("TASK-002", "[TASK-001]");
+        let v2 = crate::migrar::tarea_2(&v1, "planificada").unwrap().unwrap();
+        assert!(v2.contains("TASK-001"), "{v2}");
+        let antes = Instantanea::from([("TASK-002".to_owned(), foto(&v1, Some("planificada")))]);
+        let igual = Instantanea::from([("TASK-002".to_owned(), foto(&v2, None))]);
+        assert_eq!(diferencias(&antes, &igual), Vec::<String>::new());
+
+        let sin_dep = v2.replace("dependencias: [\"TASK-001\"]", "dependencias: []");
+        assert_ne!(sin_dep, v2, "el formato 2 escribe las dependencias asi");
+        let borrada = Instantanea::from([("TASK-002".to_owned(), foto(&sin_dep, None))]);
+        assert_eq!(diferencias(&antes, &borrada), ["TASK-002: dependencias"]);
+
+        // Una tarea que falta o no se lee tambien es una diferencia.
+        let falta = Instantanea::from([("TASK-003".to_owned(), None)]);
+        assert_eq!(
+            diferencias(&antes, &falta),
+            ["TASK-002: tarea", "TASK-003: tarea"]
+        );
+    }
+
+    /// C1: el ROADMAP casa por estructura (tablas por hito, columnas con
+    /// otros espacios, dependencias en otro orden) y las descartadas no
+    /// cuentan; una dependencia o un estado distintos, o una fila de mas,
+    /// no casan. Mutaciones: contar descartadas, comparar byte a byte.
+    #[test]
+    fn roadmap_por_estructura_sin_descartadas() {
+        let texto = "# Roadmap\n\n## H1\n\n| Paso | Tarea | Título | Complejidad | Depende de | Estado |\n|---|---|---|---|---|---|\n| — | TASK-001 | Uno | — | — | ✅ terminada |\n| 1 |TASK-003| Tres | — | TASK-002 ,  TASK-001 | espera a TASK-002 |\n\n- **En marcha:** TASK-002\n\n## H2\n\n| Paso | Tarea | Título | Complejidad | Depende de | Estado |\n|---|---|---|---|---|---|\n| 1 | TASK-002 | Dos | — | TASK-001 | lista para empezar |\n";
+        let f = |estado: &str, deps: &[&str]| {
+            Some(Foto {
+                titulo: "x".into(),
+                estado: estado.into(),
+                dependencias: deps.iter().map(|d| (*d).to_owned()).collect(),
+                sprint: 1,
+                etiquetas: Vec::new(),
+            })
+        };
+        let despues = Instantanea::from([
+            ("TASK-001".to_owned(), f("terminada", &[])),
+            ("TASK-002".to_owned(), f("planificada", &["TASK-001"])),
+            (
+                "TASK-003".to_owned(),
+                f("planificada", &["TASK-001", "TASK-002"]),
+            ),
+            ("TASK-004".to_owned(), f("descartada", &[])),
+        ]);
+        let rm = roadmap(texto);
+        assert_eq!(rm.len(), 3, "{rm:?}");
+        assert_eq!(filas_distintas(&rm, &vivas(&despues)), Vec::<String>::new());
+
+        let mut otra = despues.clone();
+        otra.insert("TASK-003".into(), f("planificada", &["TASK-001"]));
+        otra.insert("TASK-001".into(), f("en-curso", &[]));
+        assert_eq!(
+            filas_distintas(&rm, &vivas(&otra)),
+            ["TASK-001", "TASK-003"]
+        );
+        let con_fila_de_mas = texto.replace(
+            "| 1 | TASK-002 |",
+            "| 2 | TASK-004 | Cuatro | — | — | descartada |\n| 1 | TASK-002 |",
+        );
+        assert_eq!(
+            filas_distintas(&roadmap(&con_fila_de_mas), &vivas(&despues)),
+            ["TASK-004"]
+        );
+    }
+
+    /// C1 y C4: sobre una migracion real (`repo_016`), el criterio esta en
+    /// verde con todas sus claves; una rama de estado con el mismo arbol
+    /// pero colgada de la base tiene `merge-base` y lo pone en rojo, sin
+    /// mover ninguna ref. Mutacion: aceptar `merge-base` no vacio.
+    #[test]
+    fn evaluar_en_un_repo_real() {
+        let (d, g) = repo_016("criterio-real");
+        let (r, base, plan, config_2) = preparar(&d, &g);
+        let h = historia::construir(&g, &r, &base, &plan, &config_2).unwrap();
+        let refs = sh(&d, &r, &["for-each-ref"]).unwrap();
+        let c = evaluar(&g, &r, &base, &h.formato2).unwrap();
+        assert!(c.verde(), "{c:?}");
+        assert_eq!((c.antes, c.historia, c.follow), (2, 2, 2), "{c:?}");
+        assert!(c.exigir().is_ok());
+        let i = c.claves(Informe::nuevo(NOMBRE, Resultado::Ok));
+        assert_eq!(
+            i.linea(),
+            "actualizar ok tareas=2/2 formato2=2/2 diferencias=0 roadmap=iguales merge-base=ninguna historia=2/2 follow=2/2"
+        );
+
+        let arbol = format!("{}^{{tree}}", h.formato2);
+        let colgada = sh(&d, &r, &["commit-tree", &arbol, "-p", &base, "-m", "x"]).unwrap();
+        let c = evaluar(&g, &r, &base, &colgada).unwrap();
+        assert_eq!(c.merge_base.as_deref(), Some(base.as_str()), "{c:?}");
+        assert!(c.diferencias.is_empty() && c.roadmap.is_empty(), "{c:?}");
+        assert!(!c.verde());
+        let e = c.exigir().unwrap_err();
+        assert_eq!(e.valor("motivo"), Some("criterio"));
+        assert_eq!(e.valor("merge-base"), Some(base.as_str()));
+        assert_eq!(sh(&d, &r, &["for-each-ref"]).unwrap(), refs);
+    }
+}
diff --git a/crates/tc2/src/migrar/historia.rs b/crates/tc2/src/migrar/historia.rs
index 79ebe0cf..4bb19af1 100644
--- a/crates/tc2/src/migrar/historia.rs
+++ b/crates/tc2/src/migrar/historia.rs
@@ -352,6 +352,8 @@ pub(super) mod tests {
     const DECLARADA: &str = "verificacion:\n  shell: 'bash'\n  perfiles:\n    completa:\n      runner: {github: 'linux'}\n";
     const CONFIG_016: &str = "rama_base: develop\nmodo_flujo: automatico\ncomando_verificacion: cargo test\ntimeout_verificacion: 60\n";
 
+    const ROADMAP_016: &str = "# Roadmap\n\n| Paso | Tarea | T\u{ed}tulo | Complejidad | Depende de | Estado |\n|---|---|---|---|---|---|\n| 1 | TASK-001 | Uno | media | \u{2014} | lista para empezar |\n| \u{2014} | TASK-002 | Uno | media | \u{2014} | \u{2705} terminada |\n";
+
     fn tarea_016(id: &str, cuerpo: &str) -> String {
         format!(
             "---\nid: {id}\ntitulo: \"Uno\"\ntipo: feature\nsprint: 1\netiquetas: []\ncomplejidad: media\nmodelo_sugerido: sonnet\nestado: planificada\nplan_aprobado: false\nrama: feature/x\nasignado_a: ana\nagente_revisor: general-purpose\nskills_recomendados: []\nregla_seleccion_skill: null\nultimo_commit_revisado: null\nrevision_codex: false\ntokens_diseno: null\ntokens_implementacion: null\ntokens_revision: null\ncreado: 2026-11-01\nactualizado: 2026-11-01\ndependencias: []\n---\n## Objetivo\n\nUno.\n{cuerpo}"
@@ -467,7 +469,9 @@ pub(super) mod tests {
         sh(&d, &r, &["commit", "-q", "-m", "0.16"]).unwrap();
         // Un segundo commit sobre `tareas/`: la historia tiene que llegar
         // entera a la rama de estado (IMP-1 de la ronda 1).
-        escribir("tareas/ROADMAP.md", b"# Roadmap\n\n- TASK-001\n");
+        // El ROADMAP de la 0.16, que casa con las tareas (el criterio de
+        // salida lo compara por estructura, TASK-064c).
+        escribir("tareas/ROADMAP.md", ROADMAP_016.as_bytes());
         sh(&d, &r, &["commit", "-q", "-am", "roadmap"]).unwrap();
         let g = Git::nuevo().con_entorno(entorno(&d));
         (d, g)
````

## Excluido del diff (4 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-064c/tarea.md                                                     | 56 --------------------------------------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-064c/planificacion/brainstorm/peticion-plan-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-064c/planificacion/plan-final.md                 |  0
 tareas/02-en-curso/TASK-064c/tarea.md                                                      | 84 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 4 files changed, 84 insertions(+), 56 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/actualizar_proyecto.rs"
````

````
crates/tc2/tests/actualizar_proyecto.rs | 90 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 1 file changed, 90 insertions(+)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `Tarea016` (crates/tc2/src/migrar.rs:261) ~ `tarea_016` (crates/tc2/src/migrar/historia.rs:355), `tarea_016` (crates/tc2/tests/actualizar_proyecto.rs:18)
- `tareas_016` (crates/tc2/src/migrar.rs:275) ~ `tarea_016` (crates/tc2/src/migrar/historia.rs:355), `tarea_016` (crates/tc2/tests/actualizar_proyecto.rs:18)
- `criterio` (crates/tc2/src/migrar/aplicar.rs:214) ~ `criterio` (crates/tc2/src/importar/fichero.rs:371), `criterios` (crates/tc2/src/estimacion/historico.rs:304)
- `Foto` (crates/tc2/src/migrar/criterio.rs:39) ~ `foto` (crates/tc2/tests/doctor.rs:957), `foto` (crates/tc2/tests/frescura.rs:229), `foto` (crates/tc2/tests/tablero.rs:255)
- `diferencias` (crates/tc2/src/migrar/criterio.rs:75) ~ `referencias` (crates/tc2/src/importar/fichero.rs:441)
- `roadmap` (crates/tc2/src/migrar/criterio.rs:114) ~ `roadmap` (crates/tc2/tests/comun/ops.rs:198)
- `Criterio` (crates/tc2/src/migrar/criterio.rs:170) ~ `criterio` (crates/tc2/src/importar/fichero.rs:371), `criterios` (crates/tc2/src/estimacion/historico.rs:304)
- `claves` (crates/tc2/src/migrar/criterio.rs:203) ~ `clave` (crates/tc2/src/i18n/mod.rs:142), `clave` (crates/tc2/src/lote/diario.rs:102), `clave` (crates/tc2/src/metricas/informe.rs:58) y 5 mas
- `exigir` (crates/tc2/src/migrar/criterio.rs:227) ~ `exigir` (crates/tc2/src/git/mod.rs:122), `exigir` (crates/tc2/src/tarea/modelo.rs:486)
- `evaluar` (crates/tc2/src/migrar/criterio.rs:248) ~ `evaluar` (crates/tc2/src/plataforma/puertas.rs:71)
- `tarea_016` (crates/tc2/src/migrar/criterio.rs:391) ~ `tarea_016` (crates/tc2/src/migrar/historia.rs:355), `tarea_016` (crates/tc2/tests/actualizar_proyecto.rs:18)
- `foto` (crates/tc2/src/migrar/criterio.rs:397) ~ `foto` (crates/tc2/tests/doctor.rs:957), `foto` (crates/tc2/tests/frescura.rs:229), `foto` (crates/tc2/tests/tablero.rs:255)

### Posible duplicacion dentro de la tarea

Definiciones nuevas parecidas entre si: la misma tarea puede estar escribiendo dos veces lo mismo.

- `Ruta016` (crates/tc2/src/migrar.rs:229) ~ `ruta_016` (crates/tc2/src/migrar.rs:244)
- `Tarea016` (crates/tc2/src/migrar.rs:261) ~ `tarea_016` (crates/tc2/src/migrar/criterio.rs:391)
- `Tarea016` (crates/tc2/src/migrar.rs:261) ~ `tareas_016` (crates/tc2/src/migrar.rs:275)
- `tareas_016` (crates/tc2/src/migrar.rs:275) ~ `tarea_016` (crates/tc2/src/migrar/criterio.rs:391)
- `criterio` (crates/tc2/src/migrar/aplicar.rs:214) ~ `Criterio` (crates/tc2/src/migrar/criterio.rs:170)
- `Foto` (crates/tc2/src/migrar/criterio.rs:39) ~ `foto` (crates/tc2/src/migrar/criterio.rs:397)

