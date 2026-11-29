# Peticion de revision — TASK-168 (ronda 1)

- Tarea: TASK-168 — Regla 4D: Menores de codigo
- Rama revisada: fix/task-168-regla-4d-menores-de-codigo
- Rama base: develop
- Commit revisado (HEAD): 36dfe528739c40e9155f124a46abb3f48b36693a
- Fecha: 2026-11-29
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-168 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-168/tarea.md
- tareas/03-en-revision/TASK-168/planificacion/
- crates/tc2/src/alta.rs
- crates/tc2/src/hallazgos/mod.rs
- crates/tc2/src/hallazgos/orden.rs
- crates/tc2/src/importar/mod.rs
- crates/tc2/src/inventario.rs
- crates/tc2/src/lib.rs
- crates/tc2/src/main.rs
- crates/tc2/src/recursos.rs
- crates/tc2/src/solape.rs
- crates/tc2/tests/cli.rs
- crates/tc2/tests/hallazgos.rs

## Commits a revisar (git log develop..HEAD)

````
36dfe52 chore(TASK-168): resultado y autorrevision
b78e5bb fix(TASK-168): 4D-97 y 4D-103 avisos de clippy de los tests nuevos
382edb2 fix(TASK-168): 4D-104 ExitCode desde Resultado::codigo en main.rs
66173e7 fix(TASK-168): 4D-103 --json en cualquier posicion en todas las ordenes
6787bbd fix(TASK-168): 4D-102 lib.rs usa tablero::carpeta_actual
c42b3f5 fix(TASK-168): 4D-96 y 4D-97 esquema de respuesta y tabla de subordenes
65a6dce fix(TASK-168): 4D-98 4D-100 y 4D-101 envoltorios y ayudante de tests
125cc25 fix(TASK-168): 4D-95 y 4D-99 cabeceras de hallazgos y recursos
b5978ee chore(TASK-168): tarea en curso
````

## Diff de tu dominio (11 fichero(s) de 13; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/alta.rs b/crates/tc2/src/alta.rs
index f1e6714..d998a8c 100644
--- a/crates/tc2/src/alta.rs
+++ b/crates/tc2/src/alta.rs
@@ -415,8 +415,9 @@ impl Operacion for Alta {
         self.id.set(ids.first().copied());
         // Sobre el mismo estado fresco del intento: dos altas a la vez se ven
         // (la segunda en publicar avisa de la primera, TASK-076 C1). Una sola
-        // lectura de los `tarea.md` para las parecidas y el historico.
-        let leidas = leidas(estado, &rutas)?;
+        // lectura de los `tarea.md` (los dos formatos, en orden de ruta, en un
+        // solo proceso, F2-4b) para las parecidas y el historico (F3-13).
+        let leidas = crate::estado::tareas(estado, &rutas)?;
         let h = historico(&leidas, &self.commits);
         let a = altas(
             &de_formato2(&leidas),
@@ -529,17 +530,9 @@ pub struct Parecida {
     pub parecido: Parecido,
 }
 
-/// Todos los `tarea.md` del estado, de los dos formatos, en orden de ruta y
-/// leidos en un solo proceso (F2-4b) con [`crate::estado::tareas`]: los
-/// mismos sirven para las parecidas ([`de_formato2`]) y para el historico de
-/// la estimacion (F3-13).
-pub(crate) fn leidas(estado: &dyn Estado, rutas: &[String]) -> Result<Vec<Leida>, Fallo> {
-    crate::estado::tareas(estado, rutas)
-}
-
-/// Las tareas de formato 2 de `leidas`. Los `tarea.md` que no se leen o son
-/// de formato 1 se saltan sin fallar, y las carpetas con sufijo no cuentan
-/// aqui (filtro de siempre del alta).
+/// Las tareas de formato 2 de lo que lee [`crate::estado::tareas`]. Los
+/// `tarea.md` que no se leen o son de formato 1 se saltan sin fallar, y las
+/// carpetas con sufijo no cuentan aqui (filtro de siempre del alta).
 pub(crate) fn de_formato2(leidas: &[Leida]) -> Vec<Tarea> {
     leidas
         .iter()
diff --git a/crates/tc2/src/hallazgos/mod.rs b/crates/tc2/src/hallazgos/mod.rs
index 630fbd9..ebdb7cf 100644
--- a/crates/tc2/src/hallazgos/mod.rs
+++ b/crates/tc2/src/hallazgos/mod.rs
@@ -8,15 +8,16 @@
 //! no llama a la red ni a un modelo: el modelo no decide, lo que devuelve es
 //! un dato que se valida.
 //!
-//! Contrato (`crates/tc2/esquemas/hallazgos.schema.json`, version 2): la
-//! respuesta trae exactamente un bloque `json` cercado con acentos graves con
-//! una lista de hallazgos (`$defs/respuesta` del esquema); cada hallazgo
-//! apunta a una linea del lado nuevo del diff, lleva su clase de la lista
-//! cerrada de F1-15 ([`Clase`], F6-5) y trae evidencia de su tipo
+//! Contrato (`crates/tc2/esquemas/hallazgos.schema.json`, version
+//! [`VERSION`]): la respuesta trae exactamente un bloque `json` cercado con
+//! acentos graves con una lista de hallazgos (`$defs/respuesta` del esquema);
+//! cada hallazgo apunta a una linea del lado nuevo del diff, lleva su clase de
+//! la lista cerrada de F1-15 ([`Clase`], F6-5) y trae evidencia de su tipo
 //! (`reproduccion`, `mutante` o `borde`), tambien los MENOR. La evidencia se
-//! declara y se ancla al diff, pero no se ejecuta: eso es de F6-6 (adenda
-//! F6-4 de F1-8). [`instrucciones`] es el texto que va al prompt, hecho con
-//! las mismas constantes que el validador para que no se separen.
+//! declara y se ancla al diff, pero no se ejecuta: no la ejecuta nadie (F1-8
+//! decision 3, revisada el 2026-11-22). [`instrucciones`] es el texto que va
+//! al prompt, hecho con las mismas constantes que el validador para que no se
+//! separen.
 //!
 //! F6-5: [`veredicto`] junta los [`Validados`] de todas las revisoras y saca
 //! la conclusion del check `revision-ia` (`failure` si queda abierto un
diff --git a/crates/tc2/src/hallazgos/orden.rs b/crates/tc2/src/hallazgos/orden.rs
index 778b90a..f12b586 100644
--- a/crates/tc2/src/hallazgos/orden.rs
+++ b/crates/tc2/src/hallazgos/orden.rs
@@ -24,7 +24,7 @@
 //! las primeras 50 anotaciones) y un `anotaciones-<k>.json` por cada lote
 //! siguiente. `--extra` son lineas que van al final del resumen (la
 //! seleccion y el estado de cada revisora). Linea: `hallazgos ok
-//! veredicto=<rojo|verde|incompleta> conclusion=<success|failure>
+//! veredicto=<rojo|verde|incompleta|tope> conclusion=<success|failure>
 //! criticos=N importantes=M menores=K revisoras=R incompletas=I lotes=L`.
 //! Un veredicto rojo no es un fallo de la orden: sale `ok`.
 //!
@@ -246,32 +246,31 @@ pub fn orden(a: &[String], json: bool, idioma: Idioma) -> Salida {
             }
         }
         [s, ..] if s == "instrucciones" => uso("argumentos-de-mas").salida_en(json, idioma),
-        [s, resto @ ..] if s == "validar" => match validar(resto) {
-            Ok(i) | Err(i) => i.salida_en(json, idioma),
-        },
-        [s, resto @ ..] if s == "veredicto" => match veredicto(resto) {
-            Ok(i) | Err(i) => i.salida_en(json, idioma),
-        },
-        [s, resto @ ..] if s == "anterior" => match anterior(resto) {
-            Ok(i) | Err(i) => i.salida_en(json, idioma),
-        },
-        [s, resto @ ..] if s == "ronda" => match ronda(resto) {
-            Ok(i) | Err(i) => i.salida_en(json, idioma),
-        },
-        [s, resto @ ..] if s == "abiertos" => match abiertos(resto) {
-            Ok(i) | Err(i) => i.salida_en(json, idioma),
-        },
-        [s, resto @ ..] if s == "desde" => match desde(resto) {
-            Ok(i) | Err(i) => i.salida_en(json, idioma),
-        },
-        [s, resto @ ..] if s == "prompt" => match prompt(resto) {
-            Ok(i) | Err(i) => i.salida_en(json, idioma),
-        },
         [] => uso("sin-suborden").salida_en(json, idioma),
-        _ => uso("suborden-desconocida").salida_en(json, idioma),
+        [s, resto @ ..] => match SUBORDENES.iter().find(|(n, _)| n == s) {
+            Some((_, f)) => match f(resto) {
+                Ok(i) | Err(i) => i.salida_en(json, idioma),
+            },
+            None => uso("suborden-desconocida").salida_en(json, idioma),
+        },
     }
 }
 
+/// Una suborden: lee sus opciones y devuelve el informe (o el de uso).
+type Suborden = fn(&[String]) -> Result<Informe, Informe>;
+
+/// Las subordenes que leen sus opciones y devuelven un [`Informe`] (todas
+/// menos `instrucciones`, que escribe texto plano sin `--json`).
+const SUBORDENES: [(&str, Suborden); 7] = [
+    ("validar", validar),
+    ("veredicto", veredicto),
+    ("anterior", anterior),
+    ("ronda", ronda),
+    ("abiertos", abiertos),
+    ("desde", desde),
+    ("prompt", prompt),
+];
+
 fn validar(a: &[String]) -> Result<Informe, Informe> {
     let a = args(a)?;
     let (Some(pr), Some(pd), Some(revisora)) = (&a.respuesta, &a.diff, &a.revisora) else {
@@ -820,3 +819,64 @@ fn prompt(a: &[String]) -> Result<Informe, Informe> {
         .con("cortado", si(partes.cortado()))
         .con("abiertos", si(partes.abiertos.is_some())))
 }
+
+#[cfg(test)]
+#[allow(clippy::panic, clippy::expect_used)]
+mod tests {
+    use super::super::Dictamen;
+    use crate::i18n::Idioma;
+
+    /// 4D-97: cada suborden de la tabla despacha a la suya. Con unos
+    /// argumentos que cada una rechaza con un motivo propio, sale ese motivo
+    /// y nunca `suborden-desconocida`.
+    #[test]
+    fn cada_suborden_despacha_a_la_suya() {
+        let casos: [(&str, &[&str], &str); 7] = [
+            ("validar", &[], "sin-respuesta"),
+            ("veredicto", &[], "sin-salida"),
+            ("anterior", &["--origen", "x"], "origen-invalido"),
+            ("ronda", &[], "sin-rutas"),
+            ("abiertos", &[], "faltan-argumentos"),
+            (
+                "desde",
+                &["--anterior", "x", "--head", "y", "--base", "z"],
+                "sha-invalido",
+            ),
+            ("prompt", &["--bytes", "x"], "numero-invalido"),
+        ];
+        assert_eq!(casos.len(), super::SUBORDENES.len());
+        for (s, resto, motivo) in casos {
+            let a: Vec<String> = std::iter::once(s)
+                .chain(resto.iter().copied())
+                .map(String::from)
+                .collect();
+            let salida = super::orden(&a, true, Idioma::Es);
+            let v: serde_json::Value = serde_json::from_str(&salida.stdout)
+                .unwrap_or_else(|e| panic!("{s}: {e}: {}", salida.stdout));
+            assert_eq!(v["claves"]["motivo"], motivo, "{s}: {}", salida.stdout);
+        }
+    }
+
+    /// 4D-95: la linea de `veredicto` de la cabecera nombra todos los
+    /// dictamenes que puede escribir (sin lista de variantes, se enumeran).
+    #[test]
+    fn cabecera_nombra_todos_los_dictamenes() {
+        let fuente = include_str!("orden.rs");
+        let inicio = fuente.find("veredicto=<").expect("linea de veredicto") + "veredicto=<".len();
+        let fin = inicio + fuente[inicio..].find('>').expect("cierre de veredicto");
+        let nombrados: Vec<&str> = fuente[inicio..fin].split('|').collect();
+        for d in [
+            Dictamen::Rojo,
+            Dictamen::Verde,
+            Dictamen::Incompleta,
+            Dictamen::Tope,
+        ] {
+            assert!(
+                nombrados.contains(&d.texto()),
+                "falta {} en veredicto=<{}>",
+                d.texto(),
+                nombrados.join("|")
+            );
+        }
+    }
+}
diff --git a/crates/tc2/src/importar/mod.rs b/crates/tc2/src/importar/mod.rs
index 9ecf31d..c182105 100644
--- a/crates/tc2/src/importar/mod.rs
+++ b/crates/tc2/src/importar/mod.rs
@@ -120,7 +120,7 @@ impl Operacion for Importar {
         let rutas = estado.rutas();
         // Una sola lectura de los `tarea.md` y un solo historico para todo
         // el lote (F3-13).
-        let leidas = alta::leidas(estado, &rutas)?;
+        let leidas = crate::estado::tareas(estado, &rutas)?;
         let historico = crate::estimacion::historico(&leidas, &self.commits);
         let tareas = alta::de_formato2(&leidas);
         let prefijo = format!("{}/", self.lote);
diff --git a/crates/tc2/src/inventario.rs b/crates/tc2/src/inventario.rs
index f5c4cc1..60487e7 100644
--- a/crates/tc2/src/inventario.rs
+++ b/crates/tc2/src/inventario.rs
@@ -1089,13 +1089,7 @@ mod tests {
             ]
         );
         assert_eq!(l.ilegibles, []);
-        assert_eq!(
-            l.avisos
-                .iter()
-                .map(|i| format!("{} {}", i.id, i.motivo))
-                .collect::<Vec<_>>(),
-            ["otro-nombre nombre-distinto"]
-        );
+        assert_eq!(incidencias(&l.avisos), ["otro-nombre nombre-distinto"]);
         assert_eq!(
             l.inventario.plugins(),
             [Plugin {
@@ -1126,13 +1120,7 @@ mod tests {
         let claude = m.0.join("claude");
         m.escribir("claude/plugins/installed_plugins.json", "{ no es json");
         let l = leer(Some(&claude), &m.0);
-        assert_eq!(
-            l.ilegibles
-                .iter()
-                .map(|i| format!("{} {}", i.id, i.motivo))
-                .collect::<Vec<_>>(),
-            ["plugins json-invalido"]
-        );
+        assert_eq!(incidencias(&l.ilegibles), ["plugins json-invalido"]);
         let instalados = serde_json::json!({"version": 2, "plugins": {
             "taskcodetwo@mk": [{"scope": "user", "installPath": m.0.join("no-existe")}],
             "sin@mk": [{"scope": "user"}]
@@ -1143,10 +1131,7 @@ mod tests {
         );
         let l = leer(Some(&claude), &m.0);
         assert_eq!(
-            l.ilegibles
-                .iter()
-                .map(|i| format!("{} {}", i.id, i.motivo))
-                .collect::<Vec<_>>(),
+            incidencias(&l.ilegibles),
             [
                 "sin@mk sin-install-path",
                 "taskcodetwo@mk install-path-inexistente"
@@ -1253,10 +1238,7 @@ mod tests {
             ["bueno bueno@mk None", "data datos@synced Some(\"1.0.0\")"]
         );
         assert_eq!(
-            l.ilegibles
-                .iter()
-                .map(|i| format!("{} {}", i.id, i.motivo))
-                .collect::<Vec<_>>(),
+            incidencias(&l.ilegibles),
             [
                 "falta@synced sin-carpeta",
                 "synced/cuenta-rota json-invalido"
diff --git a/crates/tc2/src/lib.rs b/crates/tc2/src/lib.rs
index 6318a10..6d8822e 100644
--- a/crates/tc2/src/lib.rs
+++ b/crates/tc2/src/lib.rs
@@ -118,75 +118,43 @@ where
     let args: Vec<String> = args.into_iter().map(|a| a.as_ref().to_owned()).collect();
     match args.as_slice() {
         // F3-12: la status line, lo primero y sin identidad, catalogo ni git.
-        [a, b] if a == progreso::ESTADO && b == "--stdin" => progreso::estado_del_proceso(),
-        [a] if a == "--version" || a == "-V" => Salida {
-            codigo: 0,
-            stdout: format!(
-                "tc2 {VERSION}
-"
-            ),
-            stderr: String::new(),
-        },
-        [orden, resto @ ..] if orden == "guardar" || orden == "actualizar-rama" => {
-            let (json, resto) = match resto {
-                [j, r @ ..] if j == "--json" => (true, r),
-                r => (false, r),
+        [a, b] if a == progreso::ESTADO && b == "--stdin" => return progreso::estado_del_proceso(),
+        [a] if a == "--version" || a == "-V" => {
+            return Salida {
+                codigo: 0,
+                stdout: format!("tc2 {VERSION}\n"),
+                stderr: String::new(),
             };
-            orden_git(orden, resto).salida_en(json, idioma)
         }
-        [orden, resto @ ..] if orden == alta::NOMBRE => {
-            let (json, resto) = match resto {
-                [j, r @ ..] if j == "--json" => (true, r),
-                r => (false, r),
-            };
+        _ => {}
+    }
+    let Some((orden, resto)) = args.split_first() else {
+        return uso_de_tc2(Mensaje::nuevo(&txt::FALTA_LA_ORDEN), idioma);
+    };
+    // `--json` en cualquier posicion tras la orden, en todas (4D-103).
+    let (json, resto) = con_json(resto);
+    match orden.as_str() {
+        "guardar" | "actualizar-rama" => orden_git(orden, &resto).salida_en(json, idioma),
+        alta::NOMBRE => {
             let mut parecidas = Vec::new();
-            let s = orden_new(resto, &mut parecidas).salida_en(json, idioma);
+            let s = orden_new(&resto, &mut parecidas).salida_en(json, idioma);
             con_aviso(s, &parecidas, idioma)
         }
-        [orden, resto @ ..] if orden == importar::NOMBRE => {
-            let (json, resto) = con_json(resto);
+        importar::NOMBRE => {
             let mut parecidas = Vec::new();
             let s = importar::orden(&resto, &catalogo, &mut parecidas).salida_en(json, idioma);
             con_aviso(s, &parecidas, idioma)
         }
-        [orden, resto @ ..] if orden == siguiente::NOMBRE => {
-            let (json, resto) = con_json(resto);
-            siguiente::orden(&resto, json, idioma)
-        }
-        [orden, resto @ ..] if orden == roadmap::NOMBRE => {
-            let (json, resto) = con_json(resto);
-            roadmap::orden(&resto, json, idioma, &catalogo)
-        }
-        [orden, resto @ ..] if orden == tablero::STATUS || orden == tablero::BOARD => {
-            let (json, resto) = con_json(resto);
-            orden_tablero(orden, &resto, json, idioma)
-        }
-        [orden, resto @ ..] if orden == version::VERSION => {
-            let (json, resto) = con_json(resto);
-            orden_version(json, &resto, idioma)
-        }
-        [orden, resto @ ..] if orden == version::COMPATIBLE => {
-            let (json, resto) = con_json(resto);
-            version::compatible(&resto).salida_en(json, idioma)
-        }
-        [orden, resto @ ..] if orden == actualizar_cli::NOMBRE => {
-            let (json, resto) = con_json(resto);
-            actualizar_cli::orden(&resto).salida_en(json, idioma)
-        }
-        [orden, resto @ ..] if orden == desinstalar::NOMBRE => {
-            let (json, resto) = con_json(resto);
-            desinstalar::orden(&resto, json, idioma)
-        }
-        [orden, resto @ ..] if orden == init::NOMBRE => {
-            let (json, resto) = con_json(resto);
-            init::orden(&resto, json, idioma)
-        }
-        [orden, resto @ ..] if orden == doctor::NOMBRE => {
-            let (json, resto) = con_json(resto);
-            orden_doctor(&resto, json, idioma)
-        }
-        [orden, resto @ ..] if orden == toma::NOMBRE => {
-            let (json, resto) = con_json(resto);
+        siguiente::NOMBRE => siguiente::orden(&resto, json, idioma),
+        roadmap::NOMBRE => roadmap::orden(&resto, json, idioma, &catalogo),
+        tablero::STATUS | tablero::BOARD => orden_tablero(orden, &resto, json, idioma),
+        version::VERSION => orden_version(json, &resto, idioma),
+        version::COMPATIBLE => version::compatible(&resto).salida_en(json, idioma),
+        actualizar_cli::NOMBRE => actualizar_cli::orden(&resto).salida_en(json, idioma),
+        desinstalar::NOMBRE => desinstalar::orden(&resto, json, idioma),
+        init::NOMBRE => init::orden(&resto, json, idioma),
+        doctor::NOMBRE => orden_doctor(&resto, json, idioma),
+        toma::NOMBRE => {
             let mut solape = None;
             let s = de_una_tarea(toma::NOMBRE, (json, idioma), |e| {
                 let (i, s) = toma::orden_con_solape(&resto, e);
@@ -195,69 +163,34 @@ where
             });
             con_aviso_de_solape(s, solape.as_ref(), idioma)
         }
-        [orden, resto @ ..] if orden == ciclo::DESCARTAR => {
-            let (json, resto) = con_json(resto);
-            de_una_tarea(ciclo::DESCARTAR, (json, idioma), |e| {
-                ciclo::orden_descartar(&resto, e)
-            })
-        }
-        [orden, resto @ ..] if orden == ciclo::PAUSA || orden == ciclo::REANUDAR => {
-            let (json, resto) = con_json(resto);
+        ciclo::DESCARTAR => de_una_tarea(ciclo::DESCARTAR, (json, idioma), |e| {
+            ciclo::orden_descartar(&resto, e)
+        }),
+        ciclo::PAUSA | ciclo::REANUDAR => {
             let reanudar = orden == ciclo::REANUDAR;
             de_una_tarea(orden, (json, idioma), |e| {
                 ciclo::orden_pausa(&resto, reanudar, e)
             })
         }
-        [orden, resto @ ..] if orden == ciclo::LIBERAR => {
-            let (json, resto) = con_json(resto);
-            de_una_tarea(ciclo::LIBERAR, (json, idioma), |e| {
-                ciclo::orden_liberar(&resto, e)
-            })
-        }
-        [orden, resto @ ..] if orden == ciclo::REASIGNAR => {
-            let (json, resto) = con_json(resto);
-            de_una_tarea(ciclo::REASIGNAR, (json, idioma), |e| {
-                ciclo::orden_reasignar(&resto, e)
-            })
-        }
-        [orden, resto @ ..] if orden == plan::NOMBRE => {
-            let (json, resto) = con_json(resto);
-            de_una_tarea(plan::NOMBRE, (json, idioma), |e| plan::orden(&resto, e))
-        }
-        [orden, resto @ ..] if orden == plan::aprobar::NOMBRE => {
-            let (json, resto) = con_json(resto);
-            de_una_tarea(plan::aprobar::NOMBRE, (json, idioma), |e| {
-                plan::orden_approve(&resto, e)
-            })
-        }
-        [orden, resto @ ..] if orden == revision::NOMBRE => {
-            let (json, resto) = con_json(resto);
-            de_una_tarea(revision::NOMBRE, (json, idioma), |e| {
-                orden_review(&resto, e)
-            })
-        }
-        [orden, resto @ ..] if orden == seleccion::orden::NOMBRE => {
-            let (json, resto) = con_json(resto);
-            orden_revisoras(&resto).salida_en(json, idioma)
-        }
-        [orden, resto @ ..] if orden == seleccion::orden::SELECCION => {
-            let (json, resto) = con_json(resto);
-            orden_seleccion(&resto).salida_en(json, idioma)
-        }
-        [orden, resto @ ..] if orden == hallazgos::orden::NOMBRE => {
-            let (json, resto) = con_json(resto);
-            hallazgos::orden::orden(&resto, json, idioma)
-        }
-        [orden, resto @ ..] if orden == estimacion::NOMBRE => {
-            let (json, resto) = con_json(resto);
-            orden_estimar(&resto, json, idioma)
-        }
-        [orden, resto @ ..] if orden == verificacion::ejecutar::NOMBRE => {
-            let (json, resto) = con_json(resto);
-            verificacion::ejecutar::orden(&resto, json, idioma)
-        }
-        [orden, resto @ ..] if orden == confianza::NOMBRE => {
-            let (json, resto) = con_json(resto);
+        ciclo::LIBERAR => de_una_tarea(ciclo::LIBERAR, (json, idioma), |e| {
+            ciclo::orden_liberar(&resto, e)
+        }),
+        ciclo::REASIGNAR => de_una_tarea(ciclo::REASIGNAR, (json, idioma), |e| {
+            ciclo::orden_reasignar(&resto, e)
+        }),
+        plan::NOMBRE => de_una_tarea(plan::NOMBRE, (json, idioma), |e| plan::orden(&resto, e)),
+        plan::aprobar::NOMBRE => de_una_tarea(plan::aprobar::NOMBRE, (json, idioma), |e| {
+            plan::orden_approve(&resto, e)
+        }),
+        revision::NOMBRE => de_una_tarea(revision::NOMBRE, (json, idioma), |e| {
+            orden_review(&resto, e)
+        }),
+        seleccion::orden::NOMBRE => orden_revisoras(&resto).salida_en(json, idioma),
+        seleccion::orden::SELECCION => orden_seleccion(&resto).salida_en(json, idioma),
+        hallazgos::orden::NOMBRE => hallazgos::orden::orden(&resto, json, idioma),
+        estimacion::NOMBRE => orden_estimar(&resto, json, idioma),
+        verificacion::ejecutar::NOMBRE => verificacion::ejecutar::orden(&resto, json, idioma),
+        confianza::NOMBRE => {
             let i = confianza::orden(&resto);
             let mut s = i.salida_en(json, idioma);
             if s.codigo == 0
@@ -268,33 +201,21 @@ where
             }
             s
         }
-        [orden, resto @ ..] if orden == identidad::NOMBRE => {
-            let (json, resto) = con_json(resto);
-            orden_identidad(&resto).salida_en(json, idioma)
-        }
-        [] => Salida {
-            codigo: 2,
-            stdout: String::new(),
-            stderr: format!(
-                "{}
-",
-                Mensaje::nuevo(&txt::FALTA_LA_ORDEN)
-                    .con("uso", uso_global(idioma))
-                    .texto(idioma)
-            ),
-        },
-        [otro, ..] => Salida {
-            codigo: 2,
-            stdout: String::new(),
-            stderr: format!(
-                "{}
-",
-                Mensaje::nuevo(&txt::ORDEN_DESCONOCIDA)
-                    .con("orden", otro.as_str())
-                    .con("uso", uso_global(idioma))
-                    .texto(idioma)
-            ),
-        },
+        identidad::NOMBRE => orden_identidad(&resto).salida_en(json, idioma),
+        otro => uso_de_tc2(
+            Mensaje::nuevo(&txt::ORDEN_DESCONOCIDA).con("orden", otro),
+            idioma,
+        ),
+    }
+}
+
+/// Sin orden o con una que no existe: el mensaje con el uso global en stderr
+/// y el codigo de `uso` (2, `contrato.rs`).
+fn uso_de_tc2(m: Mensaje, idioma: Idioma) -> Salida {
+    Salida {
+        codigo: Resultado::Uso.codigo(),
+        stdout: String::new(),
+        stderr: format!("{}\n", m.con("uso", uso_global(idioma)).texto(idioma)),
     }
 }
 
@@ -340,7 +261,10 @@ fn con_aviso_de_solape(mut s: Salida, solape: Option<&solape::Solape>, idioma: I
     s
 }
 
-/// Quita `--json` de donde este y dice si estaba.
+/// Quita `--json` de donde este y dice si estaba. Contrato de todas las
+/// ordenes (ADR F1-4 decision 4, adenda de TASK-168): `--json` vale en
+/// cualquier posicion tras la orden y un valor literal `--json` (un titulo,
+/// un mensaje, una ruta) no se puede pasar; una ruta asi va como `./--json`.
 fn con_json(args: &[String]) -> (bool, Vec<String>) {
     let json = args.iter().any(|a| a == "--json");
     (
@@ -372,12 +296,9 @@ fn orden_version(json: bool, args: &[String], idioma: Idioma) -> Salida {
 
 /// Las dos operaciones Git publicas (ADR F1-4 D1a), en la carpeta actual.
 fn orden_git(orden: &str, args: &[String]) -> Informe {
-    let dir = match std::env::current_dir() {
+    let dir = match tablero::carpeta_actual(orden) {
         Ok(d) => d,
-        Err(e) => {
-            return Informe::nuevo(orden, Resultado::Error)
-                .diagnostico(Mensaje::nuevo(&txt::CARPETA_ACTUAL).con("error", e.to_string()));
-        }
+        Err(i) => return i,
     };
     let g = git::Git::nuevo();
     if orden == "guardar" {
@@ -401,12 +322,9 @@ fn orden_git(orden: &str, args: &[String]) -> Informe {
 /// tokens del proceso.
 fn orden_identidad(args: &[String]) -> Informe {
     use std::io::IsTerminal;
-    let dir = match std::env::current_dir() {
+    let dir = match tablero::carpeta_actual(identidad::NOMBRE) {
         Ok(d) => d,
-        Err(e) => {
-            return Informe::nuevo(identidad::NOMBRE, Resultado::Error)
-                .diagnostico(Mensaje::nuevo(&txt::CARPETA_ACTUAL).con("error", e.to_string()));
-        }
+        Err(i) => return i,
     };
     let g = git::Git::nuevo();
     identidad::orden(
@@ -437,13 +355,9 @@ fn de_una_tarea(
     (json, idioma): (bool, Idioma),
     orden: impl FnOnce(&toma::Entorno<'_>) -> Informe,
 ) -> Salida {
-    let dir = match std::env::current_dir() {
+    let dir = match tablero::carpeta_actual(nombre) {
         Ok(d) => d,
-        Err(e) => {
-            return Informe::nuevo(nombre, Resultado::Error)
-                .diagnostico(Mensaje::nuevo(&txt::CARPETA_ACTUAL).con("error", e.to_string()))
-                .salida_en(json, idioma);
-        }
+        Err(i) => return i.salida_en(json, idioma),
     };
     let g = git::Git::nuevo();
     let ahora = fecha::ahora();
@@ -592,12 +506,9 @@ pub(crate) fn dir_claude() -> Option<std::path::PathBuf> {
 /// `revisoras [--json] ...` (F6-3) en la carpeta actual: la entrada
 /// estandar para `--rutas -`.
 fn orden_revisoras(args: &[String]) -> Informe {
-    let dir = match std::env::current_dir() {
+    let dir = match tablero::carpeta_actual(seleccion::orden::NOMBRE) {
         Ok(d) => d,
-        Err(e) => {
-            return Informe::nuevo(seleccion::orden::NOMBRE, Resultado::Error)
-                .diagnostico(Mensaje::nuevo(&txt::CARPETA_ACTUAL).con("error", e.to_string()));
-        }
+        Err(i) => return i,
     };
     let g = git::Git::nuevo();
     let claude = dir_claude();
@@ -616,12 +527,9 @@ fn orden_revisoras(args: &[String]) -> Informe {
 
 /// `seleccion [--json] ...` (F4-6) en la carpeta actual.
 fn orden_seleccion(args: &[String]) -> Informe {
-    let dir = match std::env::current_dir() {
+    let dir = match tablero::carpeta_actual(seleccion::orden::SELECCION) {
         Ok(d) => d,
-        Err(e) => {
-            return Informe::nuevo(seleccion::orden::SELECCION, Resultado::Error)
-                .diagnostico(Mensaje::nuevo(&txt::CARPETA_ACTUAL).con("error", e.to_string()));
-        }
+        Err(i) => return i,
     };
     let g = git::Git::nuevo();
     let claude = dir_claude();
@@ -641,13 +549,9 @@ fn orden_seleccion(args: &[String]) -> Informe {
 /// actual. Sin `--json` y con exito, la linea para la persona va detras de
 /// la de contrato (como mucho 5 lineas, F1-4 decision 4).
 fn orden_estimar(args: &[String], json: bool, idioma: Idioma) -> Salida {
-    let dir = match std::env::current_dir() {
+    let dir = match tablero::carpeta_actual(estimacion::NOMBRE) {
         Ok(d) => d,
-        Err(e) => {
-            return Informe::nuevo(estimacion::NOMBRE, Resultado::Error)
-                .diagnostico(Mensaje::nuevo(&txt::CARPETA_ACTUAL).con("error", e.to_string()))
-                .salida_en(json, idioma);
-        }
+        Err(i) => return i.salida_en(json, idioma),
     };
     let g = git::Git::nuevo();
     let e = estimacion::Entorno {
@@ -724,12 +628,9 @@ fn orden_new(args: &[String], parecidas: &mut Vec<alta::Parecida>) -> Informe {
         Ok(e) => e,
         Err(i) => return i,
     };
-    let dir = match std::env::current_dir() {
+    let dir = match tablero::carpeta_actual(alta::NOMBRE) {
         Ok(d) => d,
-        Err(e) => {
-            return Informe::nuevo(alta::NOMBRE, Resultado::Error)
-                .diagnostico(Mensaje::nuevo(&txt::CARPETA_ACTUAL).con("error", e.to_string()));
-        }
+        Err(i) => return i,
     };
     let g = git::Git::nuevo();
     let ocupados = match alta::ocupados_de(&g, &dir, alta::NOMBRE) {
@@ -1194,9 +1095,61 @@ mod tests {
         assert!(s.stderr.contains("decision 6"), "{}", s.stderr);
     }
 
+    /// 4D-103 (3): sin orden o con una que no existe sigue siendo `uso`, con
+    /// su mensaje y el uso global en stderr.
     #[test]
-    fn sin_orden_falla() {
-        assert_eq!(ejecutar(Vec::<String>::new()).codigo, 2);
+    fn sin_orden_o_desconocida_es_uso_con_su_mensaje() {
+        let global = uso_global(Idioma::Es);
+        for (args, mensaje) in [
+            (vec![], "tc2: falta la orden. ".to_owned()),
+            (vec!["nada"], "tc2: orden desconocida «nada». ".to_owned()),
+            (
+                vec!["--json"],
+                "tc2: orden desconocida «--json». ".to_owned(),
+            ),
+        ] {
+            let s = ejecutar(&args);
+            assert_eq!(s.codigo, Resultado::Uso.codigo(), "{args:?}");
+            assert_eq!(s.stdout, "", "{args:?}");
+            assert_eq!(s.stderr, format!("{mensaje}{global}\n"), "{args:?}");
+        }
+    }
+
+    /// 4D-103 (1): `guardar`, `actualizar-rama` y `new` aceptan `--json` en
+    /// cualquier posicion, como las demas ordenes.
+    #[test]
+    fn json_detras_en_guardar_actualizar_rama_y_new() {
+        for (args, motivo) in [
+            (vec!["guardar", "mensaje", "--json"], "sin-rutas"),
+            (
+                vec!["actualizar-rama", "de-mas", "--json"],
+                "argumentos-de-mas",
+            ),
+            (vec!["new", "--json"], "sin-titulo"),
+            (vec!["new", "x", "y", "--json"], "argumentos-de-mas"),
+        ] {
+            let s = ejecutar(&args);
+            assert_eq!(s.codigo, Resultado::Uso.codigo(), "{args:?}");
+            let v: serde_json::Value = serde_json::from_str(&s.stdout).unwrap_or_default();
+            assert_eq!(v["comando"], args[0], "{args:?}: {}", s.stdout);
+            assert_eq!(v["claves"]["motivo"], motivo, "{args:?}: {}", s.stdout);
+        }
+    }
+
+    /// 4D-103 (2): `--json` se quita de cualquier posicion; lo que queda son
+    /// los argumentos de la orden (aqui, uno de mas en `version`).
+    #[test]
+    fn json_en_cualquier_posicion_se_quita_de_los_argumentos() {
+        for args in [["version", "x", "--json"], ["version", "--json", "x"]] {
+            let s = ejecutar(args);
+            assert_eq!(s.codigo, Resultado::Uso.codigo(), "{args:?}");
+            let v: serde_json::Value = serde_json::from_str(&s.stdout).unwrap_or_default();
+            assert_eq!(
+                v["claves"]["motivo"], "argumentos-de-mas",
+                "{args:?}: {}",
+                s.stdout
+            );
+        }
     }
 
     #[test]
diff --git a/crates/tc2/src/main.rs b/crates/tc2/src/main.rs
index b7aa00f..fc2bf22 100644
--- a/crates/tc2/src/main.rs
+++ b/crates/tc2/src/main.rs
@@ -6,6 +6,7 @@
 use std::io::Write;
 use std::process::ExitCode;
 
+use tc2::contrato::Resultado;
 use tc2::i18n::catalogo::cli as txt;
 use tc2::i18n::{Idioma, Mensaje};
 
@@ -31,7 +32,7 @@ fn main() -> ExitCode {
             Err(_) => {
                 let m = Mensaje::nuevo(&txt::ARGUMENTO_NO_UTF8);
                 let _ = writeln!(std::io::stderr(), "{}", m.texto(idioma));
-                return ExitCode::from(2);
+                return ExitCode::from(Resultado::Uso.codigo());
             }
         }
     }
@@ -72,7 +73,7 @@ fn main() -> ExitCode {
     if let Err(e) = escrito {
         let m = Mensaje::nuevo(&txt::NO_SE_PUDO_ESCRIBIR).con("error", e.to_string());
         let _ = writeln!(std::io::stderr(), "{}", m.texto(idioma));
-        return ExitCode::from(1);
+        return ExitCode::from(Resultado::Error.codigo());
     }
     // Un fallo al escribir en stderr no tiene a donde avisarse.
     let _ = std::io::stderr().write_all(salida.stderr.as_bytes());
diff --git a/crates/tc2/src/recursos.rs b/crates/tc2/src/recursos.rs
index 8b20b83..43b5218 100644
--- a/crates/tc2/src/recursos.rs
+++ b/crates/tc2/src/recursos.rs
@@ -10,9 +10,12 @@
 //! | conveniente | engram, context7 y rtk: avisa y sigue |
 //! | estorba | la 0.16 (`taskcode-plugin`) habilitada a la vez: avisa |
 //!
-//! No depende de `doctor`: `init`, `start` y `seleccionar` lo usan con su
-//! propio adaptador. Sin E/S: lo que hay en la maquina entra ya leido
-//! (inventario, servidores MCP y ejecutables encontrados en el PATH).
+//! No depende de `doctor`, pero hoy solo lo llama `doctor --recursos`
+//! ([`Momento::Doctor`]). [`Momento::Init`] y [`Momento::Start`] son los
+//! momentos de F1-14 punto 8 aun sin conectar: `start` que para por recursos
+//! queda fuera (adenda F4-6 de F1-15, punto 7). Sin E/S: lo que hay en la
+//! maquina entra ya leido (inventario, servidores MCP y ejecutables
+//! encontrados en el PATH).
 
 use std::collections::BTreeSet;
 
@@ -37,7 +40,8 @@ pub const INCOMPLETO: &str = "inventario-incompleto";
 /// Nivel de un recurso (F1-14, punto 8).
 #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
 pub enum Nivel {
-    /// Para con el arreglo en `init`, `doctor` y `start`.
+    /// Para con el arreglo en `doctor --recursos` (en `init` y `start`
+    /// cuando se conecten, F1-14 punto 8).
     Obligatorio,
     /// Lo declara el proyecto o la tarea.
     Necesario,
diff --git a/crates/tc2/src/solape.rs b/crates/tc2/src/solape.rs
index 08cd0a1..29f565a 100644
--- a/crates/tc2/src/solape.rs
+++ b/crates/tc2/src/solape.rs
@@ -26,6 +26,7 @@ use crate::i18n::Mensaje;
 use crate::i18n::catalogo::toma as txt;
 use crate::plataforma::Personas;
 use crate::situacion::{self, Ficha};
+use crate::tablero::sanear;
 use crate::tarea::{Asignado, Documento, EN_CURSO, EN_REVISION};
 
 /// Estados que cuentan para el solape (D2a de TASK-082): las tareas que
@@ -402,10 +403,6 @@ const MAX_RUTA: usize = 120;
 /// Elementos como mucho de una lista en el aviso; el resto, `+N`.
 const MAX_EN_AVISO: usize = 5;
 
-fn sanear(t: &str, max: usize) -> String {
-    crate::tablero::sanear(t, max)
-}
-
 /// Las rutas de un aviso: saneadas, separadas por comas y, pasadas
 /// [`MAX_EN_AVISO`], `+N`.
 fn resumen<'a>(v: impl Iterator<Item = &'a str>) -> String {
````

## Excluido del diff (4 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-168/tarea.md                                                     |  52 -----------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-168/planificacion/brainstorm/peticion-plan-1.md |   0
 tareas/{01-en-diseno => 02-en-curso}/TASK-168/planificacion/plan-final.md                 |   0
 tareas/02-en-curso/TASK-168/tarea.md                                                      | 234 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 4 files changed, 234 insertions(+), 52 deletions(-)
````

## Tests del diff (2 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/cli.rs" ":(literal)crates/tc2/tests/hallazgos.rs"
````

````
crates/tc2/tests/cli.rs       | 35 +++++++++++++++++++++++++++++++++++
 crates/tc2/tests/hallazgos.rs | 28 ++++++++++++++++++++++++++++
 2 files changed, 63 insertions(+)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

