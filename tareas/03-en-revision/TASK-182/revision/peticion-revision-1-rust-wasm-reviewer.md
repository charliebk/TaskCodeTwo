# Peticion de revision — TASK-182 (ronda 1)

- Tarea: TASK-182 — helper de test para convertir listas de str en Vec de String
- Rama revisada: fix/task-182-helper-de-test-para-convertir-listas-de
- Rama base: develop
- Commit revisado (HEAD): 1d717ed09d44600057825a2cca2dcd725d8d2e43
- Fecha: 2026-12-10
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-182 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-182/tarea.md
- tareas/03-en-revision/TASK-182/planificacion/
- crates/tc2/src/actualizar_cli.rs
- crates/tc2/src/alta.rs
- crates/tc2/src/desinstalar/mod.rs
- crates/tc2/src/doctor/plataforma.rs
- crates/tc2/src/grafo.rs
- crates/tc2/src/hallazgos/ronda.rs
- crates/tc2/src/importar/mod.rs
- crates/tc2/src/init/mod.rs
- crates/tc2/src/instalacion.rs
- crates/tc2/src/lib.rs
- crates/tc2/src/lote/mod.rs
- crates/tc2/src/lote/paso.rs
- crates/tc2/src/metricas/informe.rs
- crates/tc2/src/metricas/mod.rs
- crates/tc2/src/plan/heuristica.rs
- crates/tc2/src/plan/roles.rs
- crates/tc2/src/progreso/lote.rs
- crates/tc2/src/prueba.rs
- crates/tc2/src/regla4d/alcance.rs
- crates/tc2/src/release/changelog.rs
- crates/tc2/src/seleccion/dominios.rs
- crates/tc2/src/tarea/modelo.rs

## Commits a revisar (git log develop..HEAD)

````
1d717ed0 chore(TASK-182): autorrevision
4dedf9a7 fix(TASK-182): crate::prueba::cadenas sustituye el helper de test repetido
509ffb43 chore(TASK-182): tarea en curso
````

## Diff de tu dominio (22 fichero(s) de 22; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/actualizar_cli.rs b/crates/tc2/src/actualizar_cli.rs
index 1f35b282..16a149b6 100644
--- a/crates/tc2/src/actualizar_cli.rs
+++ b/crates/tc2/src/actualizar_cli.rs
@@ -826,7 +826,7 @@ mod tests {
 
     #[test]
     fn opciones_de_la_orden() {
-        let v = |a: &[&str]| a.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
+        let v = crate::prueba::cadenas;
         assert_eq!(leer_opciones(&v(&["--cli"])), Ok(Opciones::default()));
         assert_eq!(
             leer_opciones(&v(&["--comprobar", "--cli", "--version", "v2.0.0-rc.1"])),
diff --git a/crates/tc2/src/alta.rs b/crates/tc2/src/alta.rs
index b36d3c28..4c4282b5 100644
--- a/crates/tc2/src/alta.rs
+++ b/crates/tc2/src/alta.rs
@@ -754,9 +754,7 @@ fn tarea_y_cuerpo(id: &str, e: &Entrada, fecha: &str) -> (Tarea, Cuerpo) {
 mod tests {
     use super::*;
 
-    fn rutas(v: &[&str]) -> Vec<String> {
-        v.iter().map(|s| (*s).to_owned()).collect()
-    }
+    use crate::prueba::cadenas as rutas;
 
     #[test]
     fn de_formato2_salta_las_carpetas_con_sufijo() {
@@ -929,9 +927,7 @@ mod tests {
         }
     }
 
-    fn args(v: &[&str]) -> Vec<String> {
-        v.iter().map(|s| (*s).to_owned()).collect()
-    }
+    use crate::prueba::cadenas as args;
 
     /// C9 (unitario): `new` acepta los campos de RF-01 y rechaza con `uso`
     /// un valor fuera de su lista o un enunciado que no esta listo.
diff --git a/crates/tc2/src/desinstalar/mod.rs b/crates/tc2/src/desinstalar/mod.rs
index 5da0d50f..1f5491fe 100644
--- a/crates/tc2/src/desinstalar/mod.rs
+++ b/crates/tc2/src/desinstalar/mod.rs
@@ -528,7 +528,7 @@ mod tests {
 
     #[test]
     fn opciones() {
-        let v = |a: &[&str]| a.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
+        let v = crate::prueba::cadenas;
         assert_eq!(
             leer_opciones(&v(&["--proyecto", "--borrar-tareas", "taskcodetwo/tareas"])),
             Ok(Opciones {
diff --git a/crates/tc2/src/doctor/plataforma.rs b/crates/tc2/src/doctor/plataforma.rs
index f3a6ecd9..dea5f873 100644
--- a/crates/tc2/src/doctor/plataforma.rs
+++ b/crates/tc2/src/doctor/plataforma.rs
@@ -312,7 +312,7 @@ mod tests {
     use crate::plataforma::FalloLectura;
 
     fn leidas(requeridos: &[&str], publicados: Option<&[&str]>) -> ReglasLeidas {
-        let v = |x: &[&str]| x.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
+        let v = crate::prueba::cadenas;
         ReglasLeidas {
             plan_da_reglas: true,
             checks_requeridos: Some(v(requeridos)),
diff --git a/crates/tc2/src/grafo.rs b/crates/tc2/src/grafo.rs
index 84220575..07ab3bde 100644
--- a/crates/tc2/src/grafo.rs
+++ b/crates/tc2/src/grafo.rs
@@ -375,9 +375,7 @@ mod tests {
         }
     }
 
-    fn ids(v: &[&str]) -> Vec<String> {
-        v.iter().map(|s| (*s).to_owned()).collect()
-    }
+    use crate::prueba::cadenas as ids;
 
     /// El caso de las autopruebas del oraculo (`probar`, «Roadmap»): la
     /// dependencia manda sobre el numero; a igualdad, hito y numero menores.
diff --git a/crates/tc2/src/hallazgos/ronda.rs b/crates/tc2/src/hallazgos/ronda.rs
index 2e4f31a6..80f068f4 100644
--- a/crates/tc2/src/hallazgos/ronda.rs
+++ b/crates/tc2/src/hallazgos/ronda.rs
@@ -408,9 +408,7 @@ mod tests {
         }
     }
 
-    fn rutas(r: &[&str]) -> Vec<String> {
-        r.iter().map(|x| (*x).to_owned()).collect()
-    }
+    use crate::prueba::cadenas as rutas;
 
     fn ids(v: &[AceptadoDe]) -> Vec<&str> {
         v.iter().map(|x| x.hallazgo.id.as_str()).collect()
diff --git a/crates/tc2/src/importar/mod.rs b/crates/tc2/src/importar/mod.rs
index 18e1ea0e..d12468c9 100644
--- a/crates/tc2/src/importar/mod.rs
+++ b/crates/tc2/src/importar/mod.rs
@@ -498,9 +498,7 @@ fn simular(g: &git::Git, dir: &Path, op: &Importar, parecidas: &mut Vec<Parecida
 mod tests {
     use super::*;
 
-    fn args(v: &[&str]) -> Vec<String> {
-        v.iter().map(|s| (*s).to_owned()).collect()
-    }
+    use crate::prueba::cadenas as args;
 
     #[test]
     fn opciones_de_la_orden() {
diff --git a/crates/tc2/src/init/mod.rs b/crates/tc2/src/init/mod.rs
index 1e1c8f9d..8153e6dd 100644
--- a/crates/tc2/src/init/mod.rs
+++ b/crates/tc2/src/init/mod.rs
@@ -455,7 +455,7 @@ mod tests {
 
     #[test]
     fn opciones() {
-        let v = |a: &[&str]| a.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
+        let v = crate::prueba::cadenas;
         assert_eq!(leer_opciones(&v(&[])), Ok(Opciones::default()));
         assert_eq!(
             leer_opciones(&v(&["--simular"])),
diff --git a/crates/tc2/src/instalacion.rs b/crates/tc2/src/instalacion.rs
index a2b3bcee..061eb7e6 100644
--- a/crates/tc2/src/instalacion.rs
+++ b/crates/tc2/src/instalacion.rs
@@ -434,7 +434,7 @@ mod tests {
     /// se encadenan con `if ($?)`, que para en el primer fallo.
     #[test]
     fn encadenar_por_shell() {
-        let p = |v: &[&str]| v.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
+        let p = crate::prueba::cadenas;
         assert_eq!(Shell::Sh.encadenar(&p(&["a", "b", "c"])), "a && b && c");
         assert_eq!(
             Shell::PowerShell.encadenar(&p(&["a", "b", "c"])),
diff --git a/crates/tc2/src/lib.rs b/crates/tc2/src/lib.rs
index e6b32011..6b6dc462 100644
--- a/crates/tc2/src/lib.rs
+++ b/crates/tc2/src/lib.rs
@@ -63,6 +63,8 @@ mod plan_dato;
 pub mod plataforma;
 pub mod proceso;
 pub mod progreso;
+#[cfg(test)]
+mod prueba;
 pub mod recursos;
 pub mod referencia;
 pub mod regla4d;
diff --git a/crates/tc2/src/lote/mod.rs b/crates/tc2/src/lote/mod.rs
index 6c97ebfc..90b051bf 100644
--- a/crates/tc2/src/lote/mod.rs
+++ b/crates/tc2/src/lote/mod.rs
@@ -1076,9 +1076,7 @@ impl<'a> Lote<'a> {
 mod tests {
     use super::*;
 
-    fn args(v: &[&str]) -> Vec<String> {
-        v.iter().map(|s| (*s).to_owned()).collect()
-    }
+    use crate::prueba::cadenas as args;
 
     /// El uso de la orden: rango con las mismas cifras, lista sin repetir y
     /// `--nombre` valido; y la guarda D2a de F1-16 con la credencial de la
diff --git a/crates/tc2/src/lote/paso.rs b/crates/tc2/src/lote/paso.rs
index 4c0201ea..3f4de539 100644
--- a/crates/tc2/src/lote/paso.rs
+++ b/crates/tc2/src/lote/paso.rs
@@ -223,7 +223,7 @@ mod tests {
         let sigue = auto(Resultado::Esperando, "continuar", "revision-ia-pendiente");
         assert_eq!(tras_auto(&sigue), TrasAuto::Seguir);
 
-        let ids = |v: &[&str]| v.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
+        let ids = crate::prueba::cadenas;
         let orden = ids(&["TASK-001", "TASK-002"]);
         let h = |creada, integradas: &[String], reservadas: &[String], pr| {
             siguiente_paso(&Hechos {
@@ -356,7 +356,7 @@ mod tests {
     /// integrar; una integrada y el resto apartado, el PR final.
     #[test]
     fn siguiente_paso_salta_apartadas() {
-        let ids = |v: &[&str]| v.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
+        let ids = crate::prueba::cadenas;
         let orden = ids(&["TASK-001", "TASK-002", "TASK-003"]);
         let h = |integradas: &[String], apartadas: &[String]| {
             siguiente_paso(&Hechos {
diff --git a/crates/tc2/src/metricas/informe.rs b/crates/tc2/src/metricas/informe.rs
index 0f4dcd2f..e404d9c2 100644
--- a/crates/tc2/src/metricas/informe.rs
+++ b/crates/tc2/src/metricas/informe.rs
@@ -530,7 +530,7 @@ mod tests {
     /// componente.
     #[test]
     fn auditorias_por_nombre_y_version_mayor() {
-        let n = |v: &[&str]| v.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
+        let n = crate::prueba::cadenas;
         let hay = n(&[
             "AUDITORIA-EXTERNA-v2.0.0.md",
             "AUDITORIA-v2.0.0-2026-12-04.md",
diff --git a/crates/tc2/src/metricas/mod.rs b/crates/tc2/src/metricas/mod.rs
index 0d3f24a4..41641125 100644
--- a/crates/tc2/src/metricas/mod.rs
+++ b/crates/tc2/src/metricas/mod.rs
@@ -957,9 +957,7 @@ mod tests {
         assert_eq!(peor_de(&[falta, tibio, claro]), ["agente:x:y:diseno:M02"]);
     }
 
-    fn a(v: &[&str]) -> Vec<String> {
-        v.iter().map(|s| (*s).to_owned()).collect()
-    }
+    use crate::prueba::cadenas as a;
 
     /// Criterio 2: argumentos de mas o mal formados son `uso` (2), con el
     /// uso en los dos idiomas; `--repo` se repite y `--hasta` exige un dia.
diff --git a/crates/tc2/src/plan/heuristica.rs b/crates/tc2/src/plan/heuristica.rs
index 83daeb42..9c634c98 100644
--- a/crates/tc2/src/plan/heuristica.rs
+++ b/crates/tc2/src/plan/heuristica.rs
@@ -332,9 +332,7 @@ mod tests {
         }
     }
 
-    fn v(x: &[&str]) -> Vec<String> {
-        x.iter().map(|s| (*s).to_owned()).collect()
-    }
+    use crate::prueba::cadenas as v;
 
     #[test]
     fn niveles_por_cortes() {
diff --git a/crates/tc2/src/plan/roles.rs b/crates/tc2/src/plan/roles.rs
index d7a88899..86433b8c 100644
--- a/crates/tc2/src/plan/roles.rs
+++ b/crates/tc2/src/plan/roles.rs
@@ -220,9 +220,7 @@ mod tests {
         roles.iter().map(|r| r.id).collect()
     }
 
-    fn etiquetas(e: &[&str]) -> Vec<String> {
-        e.iter().map(|x| (*x).to_owned()).collect()
-    }
+    use crate::prueba::cadenas as etiquetas;
 
     /// Criterio 1 de TASK-036: los mismos roles que la 0.16.2, en el mismo
     /// orden, con sus preguntas literales, y el mismo unificador.
diff --git a/crates/tc2/src/progreso/lote.rs b/crates/tc2/src/progreso/lote.rs
index a300c702..8f6505b0 100644
--- a/crates/tc2/src/progreso/lote.rs
+++ b/crates/tc2/src/progreso/lote.rs
@@ -319,9 +319,7 @@ pub(crate) mod tests {
         }
     }
 
-    fn ids(v: &[&str]) -> Vec<String> {
-        v.iter().map(|s| (*s).to_owned()).collect()
-    }
+    use crate::prueba::cadenas as ids;
 
     /// T1 de TASK-088: un lote de 5 con 2 integradas, la 3.ª en curso y 1
     /// fuera, con un historico conocido (6 parecidas de 45 min en total) y
diff --git a/crates/tc2/src/prueba.rs b/crates/tc2/src/prueba.rs
new file mode 100644
index 00000000..4604973e
--- /dev/null
+++ b/crates/tc2/src/prueba.rs
@@ -0,0 +1,7 @@
+//! Soporte comun de los tests unitarios que no lanzan git (TASK-182: MEN-3
+//! de TASK-057a). El de git esta en `git::prueba`.
+
+/// La lista de `&str` de un test como `Vec<String>`.
+pub(crate) fn cadenas(v: &[&str]) -> Vec<String> {
+    v.iter().map(|s| (*s).to_owned()).collect()
+}
diff --git a/crates/tc2/src/regla4d/alcance.rs b/crates/tc2/src/regla4d/alcance.rs
index 93312cb9..1761eabd 100644
--- a/crates/tc2/src/regla4d/alcance.rs
+++ b/crates/tc2/src/regla4d/alcance.rs
@@ -148,9 +148,7 @@ pub fn avisos(plan: &str, diff: &[String], numstat: Option<&[(String, u64, u64)]
 mod tests {
     use super::*;
 
-    fn s(v: &[&str]) -> Vec<String> {
-        v.iter().map(|x| (*x).to_owned()).collect()
-    }
+    use crate::prueba::cadenas as s;
 
     #[test]
     fn rutas_del_plan_quita_linea_y_descarta_lo_que_no_es_ruta() {
diff --git a/crates/tc2/src/release/changelog.rs b/crates/tc2/src/release/changelog.rs
index 80e6f31d..c02dcd8a 100644
--- a/crates/tc2/src/release/changelog.rs
+++ b/crates/tc2/src/release/changelog.rs
@@ -151,9 +151,7 @@ pub(crate) fn publicar(
 mod tests {
     use super::*;
 
-    fn notas(n: &[&str]) -> Vec<String> {
-        n.iter().map(|x| (*x).to_owned()).collect()
-    }
+    use crate::prueba::cadenas as notas;
 
     /// Sin fichero: la cabecera fija y la seccion, byte a byte.
     #[test]
diff --git a/crates/tc2/src/seleccion/dominios.rs b/crates/tc2/src/seleccion/dominios.rs
index 9afd736c..bba147e8 100644
--- a/crates/tc2/src/seleccion/dominios.rs
+++ b/crates/tc2/src/seleccion/dominios.rs
@@ -133,9 +133,7 @@ mod tests {
         tabla::dominios(tabla::ADR).unwrap_or_default()
     }
 
-    fn v(xs: &[&str]) -> Vec<String> {
-        xs.iter().map(|x| (*x).to_owned()).collect()
-    }
+    use crate::prueba::cadenas as v;
 
     fn det(obj: &str, etq: &[&str], rutas: &[&str]) -> Dominios {
         let criterios = v(&["criterio"]);
diff --git a/crates/tc2/src/tarea/modelo.rs b/crates/tc2/src/tarea/modelo.rs
index 0103fdd0..c8f15515 100644
--- a/crates/tc2/src/tarea/modelo.rs
+++ b/crates/tc2/src/tarea/modelo.rs
@@ -1101,7 +1101,7 @@ mod tests {
     /// TASK-181: el `[id]` de las ordenes, con sus motivos de uso.
     #[test]
     fn id_primero_e_id_unico() {
-        let a = |v: &[&str]| v.iter().map(|x| (*x).to_owned()).collect::<Vec<String>>();
+        let a = crate::prueba::cadenas;
         assert_eq!(id_primero(&a(&[])), Err("sin-id"));
         assert_eq!(id_primero(&a(&["TASK-1", "x"])), Err("id-invalido"));
         let resto = a(&["x"]);
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-182/planificacion/brainstorm/peticion-unificador-1.md | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-182/planificacion/plan-final.md                       | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-182/tarea.md                                          | 8 +++++++-
 3 files changed, 7 insertions(+), 1 deletion(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `cadenas` (crates/tc2/src/prueba.rs:5) ~ `cadena` (crates/tc2/src/tarea/yaml.rs:161)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `cadenas` (crates/tc2/src/prueba.rs:5) ~ `rutas` (crates/tc2/src/alta.rs:757): 90 %
- `cadenas` (crates/tc2/src/prueba.rs:5) ~ `args` (crates/tc2/src/alta.rs:932): 90 %
- `cadenas` (crates/tc2/src/prueba.rs:5) ~ `ids` (crates/tc2/src/grafo.rs:378): 90 %
- `cadenas` (crates/tc2/src/prueba.rs:5) ~ `args` (crates/tc2/src/importar/mod.rs:501): 90 %
- `cadenas` (crates/tc2/src/prueba.rs:5) ~ `args` (crates/tc2/src/lote/mod.rs:1079): 90 %
- `cadenas` (crates/tc2/src/prueba.rs:5) ~ `ids` (crates/tc2/src/progreso/lote.rs:322): 90 %
- `cadenas` (crates/tc2/src/prueba.rs:5) ~ `conjunto` (crates/tc2/src/solape.rs:446): 90 %

