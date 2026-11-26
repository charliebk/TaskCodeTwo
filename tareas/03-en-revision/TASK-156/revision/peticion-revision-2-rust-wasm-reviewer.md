# Peticion de revision — TASK-156 (ronda 2)

- Tarea: TASK-156 — Regla 4D: Alta, importar y regeneracion del ROADMAP
- Rama revisada: fix/task-156-regla-4d-alta-importar-y-regeneracion-de
- Rama base: develop
- Commit revisado (HEAD): df6d10dbd6212995a75bf2e87794c6f1b9283374
- Fecha: 2026-11-26
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-156 (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde a24574eaba8677be87a3238e91e05c0b02996949 (el commit revisado en la ronda anterior)
- Alcance: verificacion acotada al diff de las correcciones (motivo: la ronda anterior pidio cambios (5 hallazgo(s)))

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
informe de esta ronda (informe-revision-2-rust-wasm-reviewer.md), sin borrar la peticion.

## Contexto permitido

Lee solo esto: el enunciado y el plan de la tarea, y los ficheros de tu parte del diff.
Si necesitas algo mas, leelo y anotalo con su motivo en `## Lecturas fuera del
contexto permitido` de tu informe.

- tareas/03-en-revision/TASK-156/tarea.md
- tareas/03-en-revision/TASK-156/planificacion/
- crates/tc2/src/actualizar_cli.rs
- crates/tc2/src/config/mod.rs
- crates/tc2/src/desinstalar/maquina.rs
- crates/tc2/src/hallazgos/orden.rs
- crates/tc2/src/init/aplicar.rs
- crates/tc2/src/lectura.rs
- crates/tc2/src/lib.rs
- crates/tc2/src/roadmap/mod.rs
- crates/tc2/src/seleccion/orden.rs
- crates/tc2/src/version.rs
- crates/tc2/tests/revision.rs
- crates/tc2/tests/revisoras.rs
- crates/tc2/tests/seleccion.rs

## Hallazgos de la ronda 1 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

Tus 2 hallazgo(s) MENOR de la ronda 1 no estan en la tabla: los comprueba quien coordina. No los revises de nuevo, ni el resto de la rama.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/seleccion/orden.rs:243 | informe-revision-1-rust-wasm-reviewer.md |
| IMP-2 | IMPORTANTE | corregido | crates/tc2/src/revision/mod.rs:208 | informe-revision-1-rust-wasm-reviewer.md |

## Commits a revisar (git log a24574eaba8677be87a3238e91e05c0b02996949..HEAD)

````
df6d10d docs(TASK-156): MEN-2 acotar el comentario de transaccion_con_roadmap
96b94c4 test(TASK-156): MEN-1 tope de bytes de --rutas y --tarea-fichero
b85d207 test(TASK-156): IMP-2 review con asignado= y arreglo= de formato 1
5b0cbc8 fix(TASK-156): IMP-1 un solo no_se_lee en lectura
25a4e33 chore(TASK-156): peticion de revision ronda 1
````

## Diff desde la ronda anterior (git diff a24574eaba8677be87a3238e91e05c0b02996949..HEAD)

````diff
diff --git a/crates/tc2/src/actualizar_cli.rs b/crates/tc2/src/actualizar_cli.rs
index 88f98f5..336308f 100644
--- a/crates/tc2/src/actualizar_cli.rs
+++ b/crates/tc2/src/actualizar_cli.rs
@@ -151,10 +151,12 @@ pub fn orden(args: &[String]) -> Informe {
     let exe = match std::env::current_exe() {
         Ok(e) => e,
         Err(e) => {
-            return Informe::nuevo(NOMBRE, Resultado::Error).diagnostico(
-                Mensaje::nuevo(&txt::NO_SE_LEE_EL_EJECUTABLE)
-                    .con("ruta", "current_exe")
-                    .con("error", e.to_string()),
+            return crate::lectura::no_se_lee(
+                NOMBRE,
+                &txt::NO_SE_LEE_EL_EJECUTABLE,
+                Path::new("current_exe"),
+                e,
+                false,
             );
         }
     };
diff --git a/crates/tc2/src/config/mod.rs b/crates/tc2/src/config/mod.rs
index eb9459f..e36d5c8 100644
--- a/crates/tc2/src/config/mod.rs
+++ b/crates/tc2/src/config/mod.rs
@@ -567,7 +567,13 @@ pub fn del_arbol(raiz: &Path) -> Result<Config, Informe> {
             Mensaje::nuevo(&t::NO_HAY_CONFIG_EN_ARBOL).con("ruta", RUTA),
         )
         .informe()),
-        Err(e) => Err(crate::lectura::no_se_lee(NOMBRE, Path::new(RUTA), &e)),
+        Err(e) => Err(crate::lectura::no_se_lee(
+            NOMBRE,
+            &crate::i18n::catalogo::comun::NO_SE_LEE,
+            Path::new(RUTA),
+            e,
+            true,
+        )),
     }
 }
 
diff --git a/crates/tc2/src/desinstalar/maquina.rs b/crates/tc2/src/desinstalar/maquina.rs
index 4d07e35..b3d6512 100644
--- a/crates/tc2/src/desinstalar/maquina.rs
+++ b/crates/tc2/src/desinstalar/maquina.rs
@@ -12,6 +12,7 @@ use super::texto::{hooks_con_tc2, quitar_bloque, quitar_del_path, quitar_miembro
 use super::{Accion, Contexto, Decision, Efecto, NOMBRE, orden_borrar, t};
 use crate::contrato::Informe;
 use crate::git::misma_ruta;
+use crate::i18n::catalogo::comun::NO_SE_LEE;
 use crate::instalacion::{Modo, Sistema, orden_del_gestor, ruta_old};
 use crate::lectura::{no_se_lee, opcional};
 
@@ -61,9 +62,15 @@ pub(super) fn plan(c: &Contexto<'_>, v: &mut Vec<Accion>) -> Result<(), Informe>
     // Lo que se va a quitar entero: para saber si una carpeta queda vacia.
     let mut quitados: BTreeSet<PathBuf> = BTreeSet::new();
     let mut path = if windows {
-        c.maquina
-            .leer_path_usuario()
-            .map_err(|er| no_se_lee(NOMBRE, Path::new("HKCU\\Environment\\Path"), &er))?
+        c.maquina.leer_path_usuario().map_err(|er| {
+            no_se_lee(
+                NOMBRE,
+                &NO_SE_LEE,
+                Path::new("HKCU\\Environment\\Path"),
+                er,
+                true,
+            )
+        })?
     } else {
         None
     };
@@ -92,7 +99,7 @@ pub(super) fn plan(c: &Contexto<'_>, v: &mut Vec<Accion>) -> Result<(), Informe>
             && windows
             && c.maquina
                 .en_uso_por_otro(&bin, e.pid)
-                .map_err(|er| no_se_lee(NOMBRE, &bin, &er))?;
+                .map_err(|er| no_se_lee(NOMBRE, &NO_SE_LEE, &bin, er, true))?;
         let mut grupo: Vec<Accion> = Vec::new();
         let path_antes = path.clone();
         // Lo que este grupo quita: solo cuenta para las carpetas si se aplica.
@@ -371,8 +378,10 @@ fn instalados(c: &Contexto<'_>) -> Result<Option<serde_json::Value>, Informe> {
         Ok(v) => Ok(v.and_then(Result::ok)),
         Err(e) => Err(no_se_lee(
             NOMBRE,
+            &NO_SE_LEE,
             &crate::inventario::ruta_instalados(&dir),
-            &e,
+            e,
+            true,
         )),
     }
 }
diff --git a/crates/tc2/src/hallazgos/orden.rs b/crates/tc2/src/hallazgos/orden.rs
index 7cd1c9c..778b90a 100644
--- a/crates/tc2/src/hallazgos/orden.rs
+++ b/crates/tc2/src/hallazgos/orden.rs
@@ -66,6 +66,7 @@ use crate::contrato::{Informe, Resultado, valor_de};
 use crate::git::es_sha;
 use crate::i18n::catalogo::hallazgos as txt;
 use crate::i18n::{Idioma, Mensaje};
+use crate::lectura::no_se_lee;
 use crate::verificacion::informe;
 
 /// Nombre de la orden.
@@ -213,19 +214,11 @@ fn args(a: &[String]) -> Result<Args, Informe> {
     Ok(r)
 }
 
-fn fallo_io(p: &Path, error: String) -> Informe {
-    Informe::nuevo(NOMBRE, Resultado::Error).diagnostico(
-        Mensaje::nuevo(&txt::NO_SE_LEE)
-            .con("ruta", p.display().to_string())
-            .con("error", error),
-    )
-}
-
 /// Una entrada que no es el informe (respuesta, diff, contexto, JSON,
 /// rutas): con tope y `U+FFFD`, como antes de TASK-150 (IMP-1).
 fn leer_entrada(p: &Path, tope: u64) -> Result<String, Informe> {
     crate::lectura::texto_con_tope_lossy(p, tope)
-        .map_err(|e| fallo_io(p, e.to_string()))?
+        .map_err(|e| no_se_lee(NOMBRE, &txt::NO_SE_LEE, p, e, false))?
         .ok_or_else(|| {
             Informe::nuevo(NOMBRE, Resultado::Error).diagnostico(
                 Mensaje::nuevo(&txt::DEMASIADO_GRANDE)
@@ -304,15 +297,18 @@ fn validar(a: &[String]) -> Result<Informe, Informe> {
     };
     let v = super::validar_con(revisora, &respuesta, &diff, inf.as_ref(), &abiertos);
     if let Some(p) = &a.salida {
-        let texto = serde_json::to_string_pretty(&v).map_err(|e| fallo_io(p, e.to_string()))?;
-        std::fs::write(p, texto + "\n").map_err(|e| fallo_io(p, e.to_string()))?;
+        let texto = serde_json::to_string_pretty(&v)
+            .map_err(|e| no_se_lee(NOMBRE, &txt::NO_SE_LEE, p, e, false))?;
+        std::fs::write(p, texto + "\n")
+            .map_err(|e| no_se_lee(NOMBRE, &txt::NO_SE_LEE, p, e, false))?;
     }
     if let Some(p) = &a.resumen {
-        std::fs::write(p, super::resumen_markdown(&v)).map_err(|e| fallo_io(p, e.to_string()))?;
+        std::fs::write(p, super::resumen_markdown(&v))
+            .map_err(|e| no_se_lee(NOMBRE, &txt::NO_SE_LEE, p, e, false))?;
     }
     if let Some(p) = &a.prosa {
         std::fs::write(p, super::prosa(revisora, &respuesta))
-            .map_err(|e| fallo_io(p, e.to_string()))?;
+            .map_err(|e| no_se_lee(NOMBRE, &txt::NO_SE_LEE, p, e, false))?;
     }
     let mut i = Informe::nuevo(NOMBRE, Resultado::Ok)
         .con("revisora", revisora.as_str())
@@ -337,8 +333,9 @@ fn leer_validados(p: &Path) -> Option<super::Validados> {
 }
 
 fn escribir_json(p: &Path, v: &serde_json::Value) -> Result<(), Informe> {
-    let texto = serde_json::to_string_pretty(v).map_err(|e| fallo_io(p, e.to_string()))?;
-    std::fs::write(p, texto + "\n").map_err(|e| fallo_io(p, e.to_string()))
+    let texto = serde_json::to_string_pretty(v)
+        .map_err(|e| no_se_lee(NOMBRE, &txt::NO_SE_LEE, p, e, false))?;
+    std::fs::write(p, texto + "\n").map_err(|e| no_se_lee(NOMBRE, &txt::NO_SE_LEE, p, e, false))
 }
 
 fn veredicto(a: &[String]) -> Result<Informe, Informe> {
@@ -358,7 +355,8 @@ fn veredicto(a: &[String]) -> Result<Informe, Informe> {
     let v = super::veredicto_ronda(&revisoras, decision.as_ref());
     let lotes = super::anotaciones(&v);
     let (titulo, resumen) = (v.titulo(), super::resumen_veredicto(&v, &extra));
-    std::fs::create_dir_all(&dir).map_err(|e| fallo_io(&dir, e.to_string()))?;
+    std::fs::create_dir_all(&dir)
+        .map_err(|e| no_se_lee(NOMBRE, &txt::NO_SE_LEE, &dir, e, false))?;
     let salida_de = |anotaciones: &[super::Anotacion]| {
         serde_json::json!({
             "title": titulo,
@@ -450,7 +448,8 @@ fn origen_y_config(
 }
 
 fn carpeta_actual() -> Result<PathBuf, Informe> {
-    std::env::current_dir().map_err(|e| fallo_io(Path::new("."), e.to_string()))
+    std::env::current_dir()
+        .map_err(|e| no_se_lee(NOMBRE, &txt::NO_SE_LEE, Path::new("."), e, false))
 }
 
 fn id_de_app(v: &str) -> Result<u64, Informe> {
@@ -586,8 +585,10 @@ fn ronda(a: &[String]) -> Result<Informe, Informe> {
         }
     };
     let d = super::ronda::decidir(previa.as_ref(), &cambiados, tope, eleccion.ligera_pendiente);
-    std::fs::create_dir_all(&dir_salida).map_err(|e| fallo_io(&dir_salida, e.to_string()))?;
-    let v = serde_json::to_value(&d).map_err(|e| fallo_io(&dir_salida, e.to_string()))?;
+    std::fs::create_dir_all(&dir_salida)
+        .map_err(|e| no_se_lee(NOMBRE, &txt::NO_SE_LEE, &dir_salida, e, false))?;
+    let v = serde_json::to_value(&d)
+        .map_err(|e| no_se_lee(NOMBRE, &txt::NO_SE_LEE, &dir_salida, e, false))?;
     escribir_json(&dir_salida.join("ronda.json"), &v)?;
     Ok(Informe::nuevo(NOMBRE, Resultado::Ok)
         .con("ronda", d.ronda.to_string())
@@ -732,15 +733,17 @@ fn abiertos(a: &[String]) -> Result<Informe, Informe> {
     let d = leer_decision(&r)?;
     let det: Detalle = leer_json(&detalle, "un detalle de tc2 revisoras")?;
     let reparto = super::ronda::repartir(&d.abiertos, &det.revisoras);
-    std::fs::create_dir_all(&dir).map_err(|e| fallo_io(&dir, e.to_string()))?;
+    std::fs::create_dir_all(&dir)
+        .map_err(|e| no_se_lee(NOMBRE, &txt::NO_SE_LEE, &dir, e, false))?;
     let mut dados = 0;
     for (i, lista) in reparto.iter().enumerate() {
         dados += lista.len();
-        let v = serde_json::to_value(lista).map_err(|e| fallo_io(&dir, e.to_string()))?;
+        let v = serde_json::to_value(lista)
+            .map_err(|e| no_se_lee(NOMBRE, &txt::NO_SE_LEE, &dir, e, false))?;
         escribir_json(&dir.join(format!("abiertos-{i}.json")), &v)?;
         let md = dir.join(format!("abiertos-{i}.md"));
         std::fs::write(&md, super::ronda::abiertos_markdown(lista))
-            .map_err(|e| fallo_io(&md, e.to_string()))?;
+            .map_err(|e| no_se_lee(NOMBRE, &txt::NO_SE_LEE, &md, e, false))?;
     }
     let graves = d.abiertos.iter().filter(|a| a.grave()).count();
     Ok(Informe::nuevo(NOMBRE, Resultado::Ok)
@@ -808,7 +811,8 @@ fn prompt(a: &[String]) -> Result<Informe, Informe> {
         tope,
     };
     let texto = super::prompt::componer(&partes);
-    std::fs::write(&salida, &texto).map_err(|e| fallo_io(&salida, e.to_string()))?;
+    std::fs::write(&salida, &texto)
+        .map_err(|e| no_se_lee(NOMBRE, &txt::NO_SE_LEE, &salida, e, false))?;
     let si = |b: bool| if b { "si" } else { "no" };
     Ok(Informe::nuevo(NOMBRE, Resultado::Ok)
         .con("revisora", revisora.as_str())
diff --git a/crates/tc2/src/init/aplicar.rs b/crates/tc2/src/init/aplicar.rs
index 075ff25..25144a4 100644
--- a/crates/tc2/src/init/aplicar.rs
+++ b/crates/tc2/src/init/aplicar.rs
@@ -131,8 +131,15 @@ fn ramas_raiz(
     let mut cambios = Vec::with_capacity(ficheros.len());
     for f in ficheros {
         let ruta = principal.join(f);
-        let bytes =
-            std::fs::read(&ruta).map_err(|e| crate::lectura::no_se_lee(NOMBRE, &ruta, &e))?;
+        let bytes = std::fs::read(&ruta).map_err(|e| {
+            crate::lectura::no_se_lee(
+                NOMBRE,
+                &crate::i18n::catalogo::comun::NO_SE_LEE,
+                &ruta,
+                e,
+                true,
+            )
+        })?;
         cambios.push(Cambio::nuevo(
             f.as_str(),
             String::from_utf8_lossy(&bytes).into_owned(),
diff --git a/crates/tc2/src/lectura.rs b/crates/tc2/src/lectura.rs
index 6078b8d..51aa4d2 100644
--- a/crates/tc2/src/lectura.rs
+++ b/crates/tc2/src/lectura.rs
@@ -24,28 +24,44 @@ use std::io::{self, Read as _};
 use std::path::Path;
 
 use crate::contrato::{Informe, Resultado};
-use crate::i18n::Mensaje;
 use crate::i18n::catalogo::comun::NO_SE_LEE;
+use crate::i18n::{Mensaje, Texto};
 use crate::plataforma::errores::sanear;
 
-/// Informe `{op} error ruta=...` de un fichero que existe y no se lee.
-pub(crate) fn no_se_lee(op: &str, ruta: &Path, e: &io::Error) -> Informe {
+/// Informe `{op} error` de un fichero que no se lee (o no se escribe), el
+/// unico de todas las ordenes (IMP-1 de TASK-156): el diagnostico es
+/// `texto` (el `NO_SE_LEE` del catalogo de la orden) con `{ruta}` y
+/// `{error}`. Con `ruta_en_linea`, la linea lleva ademas `ruta=` (la
+/// lectura de un fichero propio: `init`, `desinstalar`, la configuracion);
+/// `seleccion`, `revisoras` y `hallazgos` no la ponen.
+pub(crate) fn no_se_lee(
+    op: &str,
+    texto: &'static Texto,
+    ruta: &Path,
+    error: impl std::fmt::Display,
+    ruta_en_linea: bool,
+) -> Informe {
     let r = ruta.display().to_string();
-    Informe::nuevo(op, Resultado::Error)
-        .con("ruta", r.clone())
-        .diagnostico(
-            Mensaje::nuevo(&NO_SE_LEE)
-                .con("ruta", r)
-                .con("error", e.to_string()),
-        )
+    let i = Informe::nuevo(op, Resultado::Error);
+    let i = if ruta_en_linea {
+        i.con("ruta", r.clone())
+    } else {
+        i
+    };
+    i.diagnostico(
+        Mensaje::nuevo(texto)
+            .con("ruta", r)
+            .con("error", error.to_string()),
+    )
 }
 
-/// Lee un fichero; `None` si no existe y [`no_se_lee`] si no se lee.
+/// Lee un fichero; `None` si no existe y [`no_se_lee`] (con `ruta=`) si
+/// no se lee.
 pub(crate) fn opcional(op: &str, ruta: &Path) -> Result<Option<Vec<u8>>, Informe> {
     match std::fs::read(ruta) {
         Ok(b) => Ok(Some(b)),
         Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
-        Err(e) => Err(no_se_lee(op, ruta, &e)),
+        Err(e) => Err(no_se_lee(op, &NO_SE_LEE, ruta, e, true)),
     }
 }
 
diff --git a/crates/tc2/src/lib.rs b/crates/tc2/src/lib.rs
index 9c07e54..7778cfa 100644
--- a/crates/tc2/src/lib.rs
+++ b/crates/tc2/src/lib.rs
@@ -337,10 +337,12 @@ fn orden_version(json: bool, args: &[String], idioma: Idioma) -> Salida {
     }
     let datos = std::env::current_exe()
         .map_err(|e| {
-            Informe::nuevo(version::VERSION, Resultado::Error).diagnostico(
-                Mensaje::nuevo(&i18n::catalogo::actualizar::NO_SE_LEE_EL_EJECUTABLE)
-                    .con("ruta", "current_exe")
-                    .con("error", e.to_string()),
+            lectura::no_se_lee(
+                version::VERSION,
+                &i18n::catalogo::actualizar::NO_SE_LEE_EL_EJECUTABLE,
+                std::path::Path::new("current_exe"),
+                e,
+                false,
             )
         })
         .and_then(|exe| version::datos(&exe));
diff --git a/crates/tc2/src/roadmap/mod.rs b/crates/tc2/src/roadmap/mod.rs
index 5bba398..f6253a0 100644
--- a/crates/tc2/src/roadmap/mod.rs
+++ b/crates/tc2/src/roadmap/mod.rs
@@ -105,7 +105,10 @@ pub fn generador(personas: &Personas) -> impl Fn(&dyn Estado) -> Result<String,
 
 /// `op` por el punto unico de escritura con el `ROADMAP.md` regenerado en
 /// el mismo commit (4D-19): las personas de la base y su [`generador`]. Lo
-/// usan todas las ordenes que escriben la rama de estado.
+/// usan las ordenes del ciclo (`ciclo`, `plan`, `toma`), `new`, `import`,
+/// `review` y `roadmap --escribir`; `estimacion::rellenar` escribe la rama
+/// de estado sin el: el `ROADMAP.md` no muestra estimaciones y no queda
+/// desfasado.
 pub fn transaccion_con_roadmap(
     g: &Git,
     dir: &Path,
diff --git a/crates/tc2/src/seleccion/orden.rs b/crates/tc2/src/seleccion/orden.rs
index 0fa0fd0..dff102d 100644
--- a/crates/tc2/src/seleccion/orden.rs
+++ b/crates/tc2/src/seleccion/orden.rs
@@ -55,6 +55,7 @@ use crate::git::Git;
 use crate::i18n::Mensaje;
 use crate::i18n::catalogo::seleccion as txt;
 use crate::inventario::{self, Inventario, Origen};
+use crate::lectura::no_se_lee;
 use crate::plan::heuristica;
 use crate::tarea::{Cuerpo, Tarea};
 use crate::verificacion::informe::{self, seccion_revisor};
@@ -239,21 +240,17 @@ fn tabla_ilegible(comando: &str, error: String) -> Informe {
         .diagnostico(Mensaje::nuevo(&txt::TABLA_ILEGIBLE).con("error", error))
 }
 
-/// El informe de error de `comando` si `ruta` no se lee (o no se escribe).
-fn no_se_lee(comando: &str, ruta: &str, error: String) -> Informe {
-    Informe::nuevo(comando, Resultado::Error).diagnostico(
-        Mensaje::nuevo(&txt::NO_SE_LEE)
-            .con("ruta", ruta)
-            .con("error", error),
-    )
-}
-
 /// El texto de `ruta` hasta [`TOPE_RUTAS`] bytes (con `U+FFFD`), o el
-/// informe [`no_se_lee`] de `comando` si no se lee o pasa del tope.
+/// informe [`no_se_lee`] de `comando` (sin `ruta=` en la linea) si no se
+/// lee o pasa del tope.
 fn leer_con_tope(comando: &str, ruta: &str) -> Result<String, Informe> {
-    crate::lectura::texto_con_tope_lossy(Path::new(ruta), TOPE_RUTAS)
-        .map_err(|x| no_se_lee(comando, ruta, x.to_string()))?
-        .ok_or_else(|| no_se_lee(comando, ruta, format!("mas de {TOPE_RUTAS} bytes")))
+    let p = Path::new(ruta);
+    crate::lectura::texto_con_tope_lossy(p, TOPE_RUTAS)
+        .map_err(|x| no_se_lee(comando, &txt::NO_SE_LEE, p, x, false))?
+        .ok_or_else(|| {
+            let e = format!("mas de {TOPE_RUTAS} bytes");
+            no_se_lee(comando, &txt::NO_SE_LEE, p, e, false)
+        })
 }
 
 /// La complejidad de la seleccion: la mayor entre la declarada y la
@@ -427,10 +424,11 @@ fn paso(a: &[String], e: &Entorno<'_>) -> Result<Informe, Informe> {
     let a = args(a)?;
     let texto = match a.rutas.as_deref() {
         Some("-") => {
+            let ilegible = |x: String| no_se_lee(NOMBRE, &txt::NO_SE_LEE, Path::new("-"), x, false);
             let b = (e.stdin)()
-                .map_err(|x| no_se_lee(NOMBRE, "-", x.to_string()))?
-                .ok_or_else(|| no_se_lee(NOMBRE, "-", format!("mas de {TOPE_RUTAS} bytes")))?;
-            String::from_utf8(b).map_err(|x| no_se_lee(NOMBRE, "-", x.to_string()))?
+                .map_err(|x| ilegible(x.to_string()))?
+                .ok_or_else(|| ilegible(format!("mas de {TOPE_RUTAS} bytes")))?;
+            String::from_utf8(b).map_err(|x| ilegible(x.to_string()))?
         }
         Some(f) => leer_con_tope(NOMBRE, f)?,
         None => return Err(uso("sin-rutas")),
@@ -498,13 +496,13 @@ fn paso(a: &[String], e: &Entorno<'_>) -> Result<Informe, Informe> {
         let (estado, seccion) = informe_revisor(inf, artefacto);
         if let Some(texto) = seccion {
             std::fs::write(sec, texto)
-                .map_err(|x| no_se_lee(NOMBRE, &sec.display().to_string(), x.to_string()))?;
+                .map_err(|x| no_se_lee(NOMBRE, &txt::NO_SE_LEE, sec, x, false))?;
         }
         i = i.con("informe", estado);
     }
     if let Some(d) = &a.detalle {
         std::fs::write(d, detalle(&s, &f.catalogo))
-            .map_err(|x| no_se_lee(NOMBRE, &d.display().to_string(), x.to_string()))?;
+            .map_err(|x| no_se_lee(NOMBRE, &txt::NO_SE_LEE, d, x, false))?;
     }
     Ok(i)
 }
@@ -564,7 +562,7 @@ fn paso_seleccion(a: &[String], e: &Entorno<'_>) -> Result<Informe, Informe> {
     }
     let (t, c) = match (&fichero, &id) {
         (Some(f), _) => tarea_de_fichero(&leer_con_tope(SELECCION, f)?)
-            .map_err(|x| no_se_lee(SELECCION, f, x))?,
+            .map_err(|x| no_se_lee(SELECCION, &txt::NO_SE_LEE, Path::new(f), x, false))?,
         (None, Some(id)) => {
             let v = crate::estado::leer(e.git, e.dir).map_err(|i| i.renombrado(SELECCION))?;
             crate::estado::tarea_de(&v, id).map_err(|f| f.informe(SELECCION))?
diff --git a/crates/tc2/src/version.rs b/crates/tc2/src/version.rs
index f94321f..4b4215e 100644
--- a/crates/tc2/src/version.rs
+++ b/crates/tc2/src/version.rs
@@ -62,11 +62,7 @@ pub fn target_actual() -> String {
 /// Datos de `version` para el ejecutable de `ruta`.
 pub fn datos(ruta: &Path) -> Result<DatosVersion, Informe> {
     let bytes = std::fs::read(ruta).map_err(|e| {
-        Informe::nuevo(VERSION, Resultado::Error).diagnostico(
-            Mensaje::nuevo(&txt::NO_SE_LEE_EL_EJECUTABLE)
-                .con("ruta", ruta.display().to_string())
-                .con("error", e.to_string()),
-        )
+        crate::lectura::no_se_lee(VERSION, &txt::NO_SE_LEE_EL_EJECUTABLE, ruta, e, false)
     })?;
     Ok(DatosVersion {
         version: crate::VERSION.to_owned(),
````

## Excluido del diff (5 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff a24574eaba8677be87a3238e91e05c0b02996949..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{02-en-curso => 03-en-revision}/TASK-156/planificacion/brainstorm/peticion-unificador-1.md |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-156/planificacion/plan-final.md                       |   0
 tareas/03-en-revision/TASK-156/revision/informe-revision-1-rust-wasm-reviewer.md                  |  28 ++++
 tareas/03-en-revision/TASK-156/revision/peticion-revision-1-rust-wasm-reviewer.md                 | 656 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/{02-en-curso => 03-en-revision}/TASK-156/tarea.md                                          |  12 +-
 5 files changed, 694 insertions(+), 2 deletions(-)
````

## Tests del diff (3 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff a24574eaba8677be87a3238e91e05c0b02996949..HEAD -- ":(literal)crates/tc2/tests/revision.rs" ":(literal)crates/tc2/tests/revisoras.rs" ":(literal)crates/tc2/tests/seleccion.rs"
````

````
crates/tc2/tests/revision.rs  | 67 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++-
 crates/tc2/tests/revisoras.rs | 27 +++++++++++++++++++++++++++
 crates/tc2/tests/seleccion.rs | 30 ++++++++++++++++++++++++++++++
 3 files changed, 123 insertions(+), 1 deletion(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

