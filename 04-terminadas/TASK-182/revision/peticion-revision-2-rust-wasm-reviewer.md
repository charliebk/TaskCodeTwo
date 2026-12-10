# Peticion de revision — TASK-182 (ronda 2)

- Tarea: TASK-182 — helper de test para convertir listas de str en Vec de String
- Rama revisada: fix/task-182-helper-de-test-para-convertir-listas-de
- Rama base: develop
- Commit revisado (HEAD): f826c5f90135ec5c2a2efb9013df28ac8c51fc5f
- Fecha: 2026-12-10
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-182 (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde 1d717ed09d44600057825a2cca2dcd725d8d2e43 (el commit revisado en la ronda anterior)
- Alcance: verificacion acotada al diff de las correcciones (motivo: la ronda anterior pidio cambios (4 hallazgo(s)))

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

- tareas/03-en-revision/TASK-182/tarea.md
- tareas/03-en-revision/TASK-182/planificacion/
- crates/tc2/src/doctor/mod.rs
- crates/tc2/src/doctor/recursos.rs
- crates/tc2/src/estado/tareas.rs
- crates/tc2/src/grafo.rs
- crates/tc2/src/lote/planificar.rs
- crates/tc2/src/metricas/acierto.rs
- crates/tc2/src/plan/heuristica.rs
- crates/tc2/src/plan/mod.rs
- crates/tc2/src/plan/operacion.rs
- crates/tc2/src/revision/operacion.rs
- crates/tc2/src/roadmap/mod.rs
- crates/tc2/src/seleccion/mod.rs
- crates/tc2/src/siguiente.rs
- crates/tc2/src/solape.rs
- crates/tc2/src/toma/operacion.rs

## Hallazgos de la ronda 1 pendientes de verificar

Tus 2 hallazgo(s) MENOR de la ronda 1 no se reverifican (los comprueba
quien coordina): recibes esta ronda porque la correccion
toca ficheros de tu dominio. Revisa en el diff de esta ronda lo que la correccion
cambia en tu terreno y si abre un fallo.

## Commits a revisar (git log 1d717ed09d44600057825a2cca2dcd725d8d2e43..HEAD)

````
f826c5f9 chore(TASK-182): ronda 1, correccion de menores a verificar
cdf2d6da fix(TASK-182): cadenas tambien en las conversiones en linea de los tests (MEN-1 y MEN-2)
e80c7735 chore(TASK-182): peticion de revision ronda 1
````

## Diff desde la ronda anterior (git diff 1d717ed09d44600057825a2cca2dcd725d8d2e43..HEAD)

````diff
diff --git a/crates/tc2/src/doctor/mod.rs b/crates/tc2/src/doctor/mod.rs
index 711becf8..cbdcaa9b 100644
--- a/crates/tc2/src/doctor/mod.rs
+++ b/crates/tc2/src/doctor/mod.rs
@@ -548,7 +548,7 @@ mod tests {
             vec!["--recursos", "--recursos"],
             vec!["x", "--recursos"],
         ] {
-            let args: Vec<String> = a.iter().map(|s| (*s).to_owned()).collect();
+            let args: Vec<String> = crate::prueba::cadenas(&a);
             let i = leer_opciones(&args).err();
             assert_eq!(
                 i.map(|i| i.linea()).as_deref(),
diff --git a/crates/tc2/src/doctor/recursos.rs b/crates/tc2/src/doctor/recursos.rs
index 5fae5a73..acb9c35c 100644
--- a/crates/tc2/src/doctor/recursos.rs
+++ b/crates/tc2/src/doctor/recursos.rs
@@ -311,8 +311,8 @@ mod tests {
     #[test]
     fn de_roles_ordena_skills_agentes_y_lanzador() {
         let rol = |skills: &[&str], agentes: &[&str]| Rol {
-            skills: skills.iter().map(|s| (*s).to_owned()).collect(),
-            agentes: agentes.iter().map(|s| (*s).to_owned()).collect(),
+            skills: crate::prueba::cadenas(skills),
+            agentes: crate::prueba::cadenas(agentes),
             ..Rol::default()
         };
         let r = Roles {
diff --git a/crates/tc2/src/estado/tareas.rs b/crates/tc2/src/estado/tareas.rs
index 47053264..8799d545 100644
--- a/crates/tc2/src/estado/tareas.rs
+++ b/crates/tc2/src/estado/tareas.rs
@@ -236,7 +236,7 @@ mod tests {
     fn con_blob_perdido() -> BlobPerdido {
         let md = |id: &str, deps: &[&str]| {
             let mut t = Tarea::nueva(id, "t", "2026-01-01");
-            t.dependencias = deps.iter().map(|d| (*d).to_owned()).collect();
+            t.dependencias = crate::prueba::cadenas(deps);
             t.escribir(&Cuerpo::leer(""))
         };
         BlobPerdido(crate::estado::prueba::estado(&[
diff --git a/crates/tc2/src/grafo.rs b/crates/tc2/src/grafo.rs
index 07ab3bde..e1a03216 100644
--- a/crates/tc2/src/grafo.rs
+++ b/crates/tc2/src/grafo.rs
@@ -371,7 +371,7 @@ mod tests {
             } else {
                 Fase::Viva(estado.to_owned())
             },
-            dependencias: deps.iter().map(|d| (*d).to_owned()).collect(),
+            dependencias: crate::prueba::cadenas(deps),
         }
     }
 
diff --git a/crates/tc2/src/lote/planificar.rs b/crates/tc2/src/lote/planificar.rs
index cc8d6d09..d2155346 100644
--- a/crates/tc2/src/lote/planificar.rs
+++ b/crates/tc2/src/lote/planificar.rs
@@ -143,7 +143,7 @@ mod tests {
     fn tarea(id: &str, tipo: &str, deps: &[&str]) -> Tarea {
         let mut t = Tarea::nueva(id, "x", "2026-11-30");
         t.tipo = tipo.to_owned();
-        t.dependencias = deps.iter().map(|d| (*d).to_owned()).collect();
+        t.dependencias = crate::prueba::cadenas(deps);
         t
     }
 
diff --git a/crates/tc2/src/metricas/acierto.rs b/crates/tc2/src/metricas/acierto.rs
index e2e6c3df..9724a3ed 100644
--- a/crates/tc2/src/metricas/acierto.rs
+++ b/crates/tc2/src/metricas/acierto.rs
@@ -635,8 +635,8 @@ mod tests {
 
     fn roles(diseno: &[&str], avisos: &[&str]) -> [Eleccion; 3] {
         let mut e: [Eleccion; 3] = Default::default();
-        e[0].agentes = diseno.iter().map(|s| (*s).to_owned()).collect();
-        e[2].avisos = avisos.iter().map(|s| (*s).to_owned()).collect();
+        e[0].agentes = crate::prueba::cadenas(diseno);
+        e[2].avisos = crate::prueba::cadenas(avisos);
         e
     }
 
diff --git a/crates/tc2/src/plan/heuristica.rs b/crates/tc2/src/plan/heuristica.rs
index 9c634c98..023c8e4f 100644
--- a/crates/tc2/src/plan/heuristica.rs
+++ b/crates/tc2/src/plan/heuristica.rs
@@ -328,7 +328,7 @@ mod tests {
     fn e(objetivo: &str, criterios: &[&str]) -> Enunciado {
         Enunciado {
             objetivo: objetivo.to_owned(),
-            criterios: criterios.iter().map(|c| (*c).to_owned()).collect(),
+            criterios: crate::prueba::cadenas(criterios),
         }
     }
 
diff --git a/crates/tc2/src/plan/mod.rs b/crates/tc2/src/plan/mod.rs
index bf9c1ce5..1bcda3ba 100644
--- a/crates/tc2/src/plan/mod.rs
+++ b/crates/tc2/src/plan/mod.rs
@@ -559,7 +559,7 @@ mod tests {
                 catalogo: &sin_catalogo,
                 ahora: 0,
             };
-            let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
+            let args: Vec<String> = crate::prueba::cadenas(args);
             let i = orden_approve(&args, &e);
             assert_eq!(i.linea(), esperado, "{args:?}");
             assert!(g.registro().is_empty(), "{:?}", g.registro());
diff --git a/crates/tc2/src/plan/operacion.rs b/crates/tc2/src/plan/operacion.rs
index 8a106452..5f28fa23 100644
--- a/crates/tc2/src/plan/operacion.rs
+++ b/crates/tc2/src/plan/operacion.rs
@@ -530,7 +530,7 @@ mod tests {
         let mut t = Tarea::nueva("TASK-001", "Uno", "2026-11-01");
         t.tipo = tipo.to_owned();
         t.estado = estado.to_owned();
-        let c: Vec<String> = criterios.iter().map(|x| (*x).to_owned()).collect();
+        let c: Vec<String> = crate::prueba::cadenas(criterios);
         t.escribir(&Cuerpo::con_enunciado("Que haga algo", &c))
     }
 
diff --git a/crates/tc2/src/revision/operacion.rs b/crates/tc2/src/revision/operacion.rs
index b2f1248c..6baaf8e6 100644
--- a/crates/tc2/src/revision/operacion.rs
+++ b/crates/tc2/src/revision/operacion.rs
@@ -312,7 +312,7 @@ mod tests {
         let sel = |skills: &[&str]| AnotacionRevision {
             agente: Some("general-purpose".to_owned()),
             modelo: "opus".to_owned(),
-            skills: skills.iter().map(|s| (*s).to_owned()).collect(),
+            skills: crate::prueba::cadenas(skills),
             reglas: Vec::new(),
             senales: Vec::new(),
             avisos: Vec::new(),
@@ -449,8 +449,8 @@ mod tests {
 
     /// El motivo de [`metodo_con_dato`] (`None` si pasa).
     fn motivo_metodo(rutas: Option<&[&str]>, globs: &[&str], c: &Cuerpo) -> Option<String> {
-        let rutas: Option<Vec<String>> = rutas.map(|r| r.iter().map(|x| (*x).to_owned()).collect());
-        let globs: Vec<String> = globs.iter().map(|x| (*x).to_owned()).collect();
+        let rutas: Option<Vec<String>> = rutas.map(crate::prueba::cadenas);
+        let globs: Vec<String> = crate::prueba::cadenas(globs);
         let r = metodo_con_dato("TASK-001", rutas.as_deref(), &globs, c).map(|()| Vec::new());
         motivo(&r).map(str::to_owned)
     }
diff --git a/crates/tc2/src/roadmap/mod.rs b/crates/tc2/src/roadmap/mod.rs
index e40639cf..9126f962 100644
--- a/crates/tc2/src/roadmap/mod.rs
+++ b/crates/tc2/src/roadmap/mod.rs
@@ -636,7 +636,7 @@ pub(crate) mod tests {
         if estado == "descartada" {
             t.motivo = Some("ya no hace falta".to_owned());
         }
-        t.dependencias = deps.iter().map(|d| (*d).to_owned()).collect();
+        t.dependencias = crate::prueba::cadenas(deps);
         if let Some(login) = asignado {
             t.asignado_a = Asignado::persona(7, login);
         }
diff --git a/crates/tc2/src/seleccion/mod.rs b/crates/tc2/src/seleccion/mod.rs
index c3264478..8fe5f961 100644
--- a/crates/tc2/src/seleccion/mod.rs
+++ b/crates/tc2/src/seleccion/mod.rs
@@ -715,7 +715,7 @@ mod tests {
             modelos_permitidos: &permitidos,
             ronda: 1,
         };
-        let rutas: Vec<String> = rutas.iter().map(|r| (*r).to_owned()).collect();
+        let rutas: Vec<String> = crate::prueba::cadenas(rutas);
         revision(&rutas, &c, &i, &ctx).unwrap_or_default()
     }
 
@@ -817,7 +817,7 @@ mod tests {
             ronda: 1,
         };
         let r = |v: &[&str]| {
-            let v: Vec<String> = v.iter().map(|x| (*x).to_owned()).collect();
+            let v: Vec<String> = crate::prueba::cadenas(v);
             revision(&v, &c, &i, &ctx).unwrap_or_default()
         };
         let s = r(&["a.rs", "b.vue"]);
@@ -1316,7 +1316,7 @@ mod tests {
         let (cat, inv) = (Catalogo::nuevo(rs), Inventario::nuevo(es, Vec::new()));
         let criterios = vec!["criterio".to_owned()];
         let con = |etq: &[&str]| {
-            let etq: Vec<String> = etq.iter().map(|e| (*e).to_owned()).collect();
+            let etq: Vec<String> = crate::prueba::cadenas(etq);
             let texto = dominios::Texto {
                 objetivo: "Cambio",
                 criterios: &criterios,
diff --git a/crates/tc2/src/siguiente.rs b/crates/tc2/src/siguiente.rs
index d450f55b..488ae444 100644
--- a/crates/tc2/src/siguiente.rs
+++ b/crates/tc2/src/siguiente.rs
@@ -132,7 +132,7 @@ mod tests {
         let mut t = crate::tarea::Tarea::nueva(id, "t", "2026-01-01");
         t.sprint = sprint;
         t.estado = estado.to_owned();
-        t.dependencias = deps.iter().map(|d| (*d).to_owned()).collect();
+        t.dependencias = crate::prueba::cadenas(deps);
         t.escribir(&crate::tarea::Cuerpo::leer(""))
     }
 
diff --git a/crates/tc2/src/solape.rs b/crates/tc2/src/solape.rs
index be65b129..49d24b58 100644
--- a/crates/tc2/src/solape.rs
+++ b/crates/tc2/src/solape.rs
@@ -531,8 +531,8 @@ mod tests {
         Cruce {
             id: id.to_owned(),
             quien: quien.to_owned(),
-            ficheros: ficheros.iter().map(|s| (*s).to_owned()).collect(),
-            modulos: modulos.iter().map(|s| (*s).to_owned()).collect(),
+            ficheros: crate::prueba::cadenas(ficheros),
+            modulos: crate::prueba::cadenas(modulos),
         }
     }
 
diff --git a/crates/tc2/src/toma/operacion.rs b/crates/tc2/src/toma/operacion.rs
index 0fdbc67a..e46db53b 100644
--- a/crates/tc2/src/toma/operacion.rs
+++ b/crates/tc2/src/toma/operacion.rs
@@ -279,7 +279,7 @@ mod tests {
         if estado == "descartada" {
             t.motivo = Some("no hace falta".to_owned());
         }
-        t.dependencias = deps.iter().map(|d| (*d).to_owned()).collect();
+        t.dependencias = crate::prueba::cadenas(deps);
         t.asignado_a = asignado;
         t.rama = Some(crate::alta::rama_de(id, &t.tipo, &t.titulo));
         t.escribir(&Cuerpo::plantilla())
````

## Excluido del diff (5 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff 1d717ed09d44600057825a2cca2dcd725d8d2e43..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{02-en-curso => 03-en-revision}/TASK-182/planificacion/brainstorm/peticion-unificador-1.md |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-182/planificacion/plan-final.md                       |   0
 tareas/03-en-revision/TASK-182/revision/informe-revision-1-rust-wasm-reviewer.md                  |  49 +++++++++++
 tareas/03-en-revision/TASK-182/revision/peticion-revision-1-rust-wasm-reviewer.md                 | 439 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/{02-en-curso => 03-en-revision}/TASK-182/tarea.md                                          |  15 +++-
 5 files changed, 500 insertions(+), 3 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

