# Peticion de revision — TASK-055b (ronda 1)

- Tarea: TASK-055b — Regla 4D en las instrucciones de la revisora y en el informe (parte b de TASK-055)
- Rama revisada: feature/task-055-f7-2-resultado-obligatorio-en-cada-tarea
- Rama base: develop
- Commit revisado (HEAD): dbb64dad3123895ef1a2f1f804de5b3a3c5db1d6
- Fecha: 2026-12-02
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-055b (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-055b/tarea.md
- tareas/03-en-revision/TASK-055b/planificacion/
- crates/tc2/src/hallazgos/mod.rs
- crates/tc2/tests/hallazgos.rs
- crates/tc2/tests/inyeccion.rs

## Commits a revisar (git log develop..HEAD)

````
dbb64dad docs(TASK-055b): autorrevision 4D
5f2fb162 feat(TASK-055b): sin serde(default) redundante en Cabecera
404001eb feat(TASK-055b): regla 4D en las instrucciones, el contrato y el informe
3ad9a03a chore(TASK-055b): tarea en curso
1ed2d7bc merge(TASK-055b): develop en feature/task-055-f7-2-resultado-obligatorio-en-cada-tarea para seguir con la parte
````

## Diff de tu dominio (3 fichero(s) de 6; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/hallazgos/mod.rs b/crates/tc2/src/hallazgos/mod.rs
index ebdb7cf4..a9584f1a 100644
--- a/crates/tc2/src/hallazgos/mod.rs
+++ b/crates/tc2/src/hallazgos/mod.rs
@@ -222,6 +222,83 @@ impl Clase {
     }
 }
 
+/// La D de la Regla 4D que incumple un hallazgo (TASK-055b): otro eje que
+/// [`Clase`], opcional en el hallazgo.
+#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
+#[serde(rename_all = "lowercase")]
+pub enum Regla4d {
+    Duplicacion,
+    Desviacion,
+    Diluvio,
+    Disfraz,
+}
+
+/// Lo que se dice de una D en el prompt y en el informe de la tarea.
+pub struct Ficha4d {
+    /// Como sale en la seccion `## Regla 4D` del informe.
+    pub nombre: &'static str,
+    pub definicion: &'static str,
+    pub ejemplo: &'static str,
+    /// Severidad que pide el prompt si la D es real (imponerla es TASK-170).
+    pub severidad_minima: Severidad,
+}
+
+impl Regla4d {
+    /// Todas, en el orden del informe.
+    pub const TODAS: [Regla4d; 4] = [
+        Regla4d::Duplicacion,
+        Regla4d::Desviacion,
+        Regla4d::Diluvio,
+        Regla4d::Disfraz,
+    ];
+
+    /// Como se escribe en el contrato.
+    pub fn texto(self) -> &'static str {
+        match self {
+            Regla4d::Duplicacion => "duplicacion",
+            Regla4d::Desviacion => "desviacion",
+            Regla4d::Diluvio => "diluvio",
+            Regla4d::Disfraz => "disfraz",
+        }
+    }
+
+    /// Nombre, definicion, ejemplo y severidad minima de la D.
+    pub fn ficha(self) -> Ficha4d {
+        let (nombre, definicion, ejemplo, severidad_minima) = match self {
+            Regla4d::Duplicacion => (
+                "Duplicacion",
+                "dos funciones o tipos que hacen lo mismo con pequenas diferencias; se reutiliza lo que hay y se generaliza",
+                "`media_ponderada` copia el bucle de `media` y solo cambia el divisor, en vez de que las dos usen una funcion comun",
+                Severidad::Importante,
+            ),
+            Regla4d::Desviacion => (
+                "Desviacion",
+                "el cambio sale del objetivo de la tarea; lo que sobra se bifurca en otra tarea o se propone sin salir del objetivo",
+                "una tarea que arregla el tope de `tope` tambien renombra el modulo y cambia el formato de los logs",
+                Severidad::Menor,
+            ),
+            Regla4d::Diluvio => (
+                "Diluvio",
+                "avalanchas de lineas y tipos donde bastan pocas lineas eficientes",
+                "un trait, una factoria y tres structs para leer una variable de entorno que cabe en un `std::env::var`",
+                Severidad::Menor,
+            ),
+            Regla4d::Disfraz => (
+                "Disfraz",
+                "premisas de caso resuelto que no hacen nada o no se comprueban: tests que no prueban, stubs que aparentan",
+                "un test que llama a `validar` y solo hace `assert!(true)`, o un `verificar_firma` que siempre devuelve `Ok(())`",
+                Severidad::Importante,
+            ),
+        };
+        Ficha4d {
+            nombre,
+            definicion,
+            ejemplo,
+            severidad_minima,
+        }
+    }
+}
+
 /// Tipo de evidencia (RR-03: reproduccion, mutantes y bordes).
 #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
 #[serde(rename_all = "lowercase")]
@@ -296,10 +373,12 @@ struct Cabecera {
     fichero: String,
     linea: u32,
     descripcion: String,
+    regla_4d: Option<Regla4d>,
 }
 
 /// Un hallazgo que cumple el contrato. Se lee de vuelta (F6-5) del
-/// `raw_details` de su anotacion, sin claves de mas.
+/// `raw_details` de su anotacion, sin claves de mas; sin `regla_4d` (un
+/// `raw_details` anterior a TASK-055b) se lee sin D.
 #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
 #[serde(deny_unknown_fields)]
 pub struct Aceptado {
@@ -310,6 +389,8 @@ pub struct Aceptado {
     pub linea: u32,
     pub descripcion: String,
     pub evidencia: Evidencia,
+    #[serde(default, skip_serializing_if = "Option::is_none")]
+    pub regla_4d: Option<Regla4d>,
 }
 
 /// Un cierre de un abierto (F6-6), tal como lo da la revisora: el id del
@@ -825,6 +906,7 @@ fn validar_uno(
         linea: c.linea,
         descripcion: c.descripcion,
         evidencia: e,
+        regla_4d: c.regla_4d,
     })
 }
 
@@ -1038,6 +1120,20 @@ const EJEMPLO: &str = r#"[
       "mutacion": "x.min(101)",
       "test": "tope_corta_en_100"
     }
+  },
+  {
+    "id": "H3",
+    "severidad": "IMPORTANTE",
+    "clase": "correccion",
+    "fichero": "src/promedio.rs",
+    "linea": 1,
+    "descripcion": "promedio repite la cuenta de media y ya diverge: con la lista vacia una da NaN y la otra None.",
+    "evidencia": {
+      "tipo": "reproduccion",
+      "pasos": ["llamar a promedio(&[])", "llamar a media(&[])"],
+      "fallo_esperado": "promedio devuelve NaN y media devuelve None para la misma entrada"
+    },
+    "regla_4d": "duplicacion"
   }
 ]"#;
 
@@ -1068,6 +1164,20 @@ El check `revision-ia` lista los aceptados y los rechazados con su motivo.\n\n",
         "- `linea`: numero de linea del lado nuevo del diff. Se cuenta desde el `+c` de la cabecera `@@ -a,b +c,d @@`, sumando las lineas que empiezan por espacio o por `+` y saltando las que empiezan por `-`. Tiene que ser una linea del diff que ves.\n",
     );
     s.push_str("- `descripcion`: que falla y por que, en una o dos frases.\n");
+    s.push_str(
+        "- `regla_4d` (opcional): la D de la Regla 4D que incumple, si incumple alguna; el informe de la tarea las resume en `## Regla 4D`:\n",
+    );
+    for d in Regla4d::TODAS {
+        let f = d.ficha();
+        s.push_str(&format!(
+            "  - `{}` ({}): {}. Ejemplo: {}. Si es real, severidad minima `{}`.\n",
+            d.texto(),
+            f.nombre,
+            f.definicion,
+            f.ejemplo,
+            f.severidad_minima.texto()
+        ));
+    }
     s.push_str(
         "- `evidencia`: obligatoria en todos. Un objeto con `tipo` y los campos de ese tipo, llenos, y ninguno de otro tipo:\n",
     );
@@ -1850,8 +1960,8 @@ impl InformeTarea {
         }
     }
 
-    /// El mismo informe en Markdown: veredicto y tabla de aceptados por
-    /// [`plano`].
+    /// El mismo informe en Markdown: veredicto, tabla de aceptados por
+    /// [`plano`] y la seccion de la Regla 4D.
     pub fn markdown(&self) -> String {
         let mut s = format!(
             "# Revision IA de {} (PR {}, commit {})\n\n\
@@ -1893,10 +2003,49 @@ impl InformeTarea {
                 ]));
             }
         }
+        // TASK-055b: una linea por D con los ids de sus abiertos, o `cumple`.
+        s.push_str(&format!("\n{TITULO_4D}\n\n"));
+        for d in Regla4d::TODAS {
+            let ids: Vec<String> = self
+                .aceptados
+                .iter()
+                .filter(|a| a.abierto() && a.hallazgo.regla_4d == Some(d))
+                .map(|a| plano(&a.hallazgo.id, 64))
+                .collect();
+            let valor = if ids.is_empty() {
+                "cumple".to_owned()
+            } else {
+                ids.join(", ")
+            };
+            s.push_str(&format!("- {}: {valor}\n", d.ficha().nombre));
+        }
         s
     }
 }
 
+/// Titulo de la seccion de la Regla 4D del informe de la tarea.
+const TITULO_4D: &str = "## Regla 4D";
+
+/// Si `seccion` trae `## Regla 4D` con una linea no vacia por cada D (la
+/// escribe [`InformeTarea::markdown`]).
+pub fn regla_4d_completa(seccion: &str) -> bool {
+    let Some((_, resto)) = seccion.split_once(TITULO_4D) else {
+        return false;
+    };
+    let lineas: Vec<&str> = resto
+        .lines()
+        .skip(1)
+        .take_while(|l| !l.starts_with("## "))
+        .collect();
+    Regla4d::TODAS.iter().all(|d| {
+        let prefijo = format!("- {}: ", d.ficha().nombre);
+        lineas.iter().any(|l| {
+            l.strip_prefix(&prefijo)
+                .is_some_and(|v| !v.trim().is_empty())
+        })
+    })
+}
+
 #[cfg(test)]
 #[allow(clippy::panic)]
 mod tests {
@@ -2095,7 +2244,10 @@ mod tests {
             assert!(t.contains(&format!("`{}`", c.texto())), "falta {c:?}");
         }
         let v = validar("r", &t, &diff(), None);
-        assert_eq!((v.aceptados.len(), v.rechazados.len()), (2, 0), "{v:?}");
+        assert_eq!((v.aceptados.len(), v.rechazados.len()), (3, 0), "{v:?}");
+        // TASK-055b: el H3 del ejemplo lleva su D hasta el aceptado.
+        let d4: Vec<Option<Regla4d>> = v.aceptados.iter().map(|a| a.regla_4d).collect();
+        assert_eq!(d4, [None, None, Some(Regla4d::Duplicacion)]);
         // F6-6: el ejemplo incremental cierra el abierto I1.
         for x in ["«Hallazgos abiertos de la ronda anterior»", "`cierres`"] {
             assert!(t.contains(x), "falta {x}");
@@ -2141,6 +2293,11 @@ mod tests {
             textos(&e["$defs"]["hallazgo"]["properties"]["clase"]["enum"]),
             clases
         );
+        let ds: Vec<&str> = Regla4d::TODAS.iter().map(|d| d.texto()).collect();
+        assert_eq!(
+            textos(&e["$defs"]["hallazgo"]["properties"]["regla_4d"]["enum"]),
+            ds
+        );
         assert_eq!(e["properties"]["version"]["const"], VERSION);
         let v = validar("r", MIXTA, &diff(), None);
         let salida = serde_json::to_value(&v).unwrap_or_else(|x| panic!("{x}"));
@@ -2157,8 +2314,11 @@ mod tests {
             claves(&salida["rechazados"][0]),
             claves(&e["$defs"]["rechazo"]["properties"])
         );
+        // Con todas las claves opcionales: el H3 del ejemplo (con `regla_4d`).
+        let ejemplo = validar("r", &instrucciones(), &diff(), None);
+        let ejemplo = serde_json::to_value(&ejemplo).unwrap_or_else(|x| panic!("{x}"));
         assert_eq!(
-            claves(&salida["aceptados"][0]),
+            claves(&ejemplo["aceptados"][2]),
             claves(&e["$defs"]["hallazgo"]["properties"])
         );
         for (tipo, campos) in [
@@ -2174,6 +2334,103 @@ mod tests {
         }
     }
 
+    /// TASK-055b, criterio 1: cada D sale en las instrucciones (y en el
+    /// prompt) con su nombre, definicion, ejemplo y severidad minima;
+    /// IMPORTANTE en duplicacion y disfraz.
+    #[test]
+    fn las_instrucciones_describen_la_regla_4d() {
+        let t = instrucciones();
+        assert!(t.contains("- `regla_4d` (opcional)"), "{t}");
+        let mut importantes = Vec::new();
+        for d in Regla4d::TODAS {
+            let f = d.ficha();
+            assert!(!f.definicion.is_empty() && !f.ejemplo.is_empty(), "{d:?}");
+            let linea = t
+                .lines()
+                .find(|l| l.starts_with(&format!("  - `{}` ", d.texto())))
+                .unwrap_or_else(|| panic!("falta {d:?}"));
+            for x in [
+                f.nombre,
+                f.definicion,
+                f.ejemplo,
+                &format!("severidad minima `{}`", f.severidad_minima.texto()),
+            ] {
+                assert!(linea.contains(x), "{d:?} sin {x}: {linea}");
+            }
+            if f.severidad_minima == Severidad::Importante {
+                importantes.push(d);
+            }
+        }
+        assert_eq!(importantes, [Regla4d::Duplicacion, Regla4d::Disfraz]);
+        let p = prompt::componer(&prompt::Partes {
+            revisora: "r",
+            contexto: "c",
+            skill: None,
+            seccion: None,
+            abiertos: None,
+            diff: "d",
+            bytes: 1,
+            tope: 1,
+        });
+        assert!(p.contains(&t), "{p}");
+    }
+
+    /// TASK-055b, criterio 2: un valor fuera de la lista es
+    /// `hallazgo-invalido`; sin la clave, el hallazgo sigue aceptado.
+    #[test]
+    fn regla_4d_desconocida_se_rechaza() {
+        let con = |valor: &str| {
+            una(&BORDE.replace("\"linea\":5", &format!("\"linea\":5,\"regla_4d\":{valor}")))
+        };
+        for malo in ["\"otra\"", "\"Disfraz\"", "\"\"", "null", "1"] {
+            let v = validar("r", &con(malo), &diff(), None);
+            if malo == "null" {
+                // `null` es como no traerla.
+                assert_eq!((v.aceptados.len(), v.rechazados.len()), (1, 0), "{v:?}");
+            } else {
+                assert_eq!(v.motivos(), ["B:hallazgo-invalido"], "{malo}");
+            }
+        }
+        let v = validar("r", &una(BORDE), &diff(), None);
+        assert_eq!((v.aceptados.len(), v.rechazados.len()), (1, 0), "{v:?}");
+        assert_eq!(v.aceptados[0].regla_4d, None);
+        let v = validar("r", &con("\"disfraz\""), &diff(), None);
+        assert_eq!(v.aceptados[0].regla_4d, Some(Regla4d::Disfraz), "{v:?}");
+    }
+
+    /// TASK-055b, criterio 3: la seccion `## Regla 4D` lista los abiertos de
+    /// cada D (un cerrado cuenta como `cumple`) y `regla_4d_completa` la
+    /// valida.
+    #[test]
+    fn el_informe_escribe_la_regla_4d() {
+        let mut d1 = abierto("D1", "IMPORTANTE", 12, EV_BORDE);
+        d1.hallazgo.regla_4d = Some(Regla4d::Duplicacion);
+        let mut d2 = abierto("D2", "IMPORTANTE", 5, EV_BORDE);
+        d2.hallazgo.regla_4d = Some(Regla4d::Disfraz);
+        d2.estado = Estado::Cerrado;
+        let md = InformeTarea::nuevo(
+            "TASK-001",
+            (1, &"a".repeat(40), 1),
+            ("failure", Dictamen::Rojo),
+            "r",
+            vec![d1, d2, abierto("S1", "MENOR", 8, EV_BORDE)],
+        )
+        .markdown();
+        assert!(
+            md.ends_with(
+                "\n## Regla 4D\n\n- Duplicacion: D1\n- Desviacion: cumple\n- Diluvio: cumple\n- Disfraz: cumple\n"
+            ),
+            "{md}"
+        );
+        assert!(regla_4d_completa(&md));
+        let sin_diluvio = md.replace("- Diluvio: cumple\n", "");
+        assert!(!regla_4d_completa(&sin_diluvio));
+        assert!(!regla_4d_completa(
+            &md.replace("- Diluvio: cumple", "- Diluvio: ")
+        ));
+        assert!(!regla_4d_completa(&md.replace("## Regla 4D", "## Otra")));
+    }
+
     #[test]
     fn el_resumen_no_deja_pasar_markdown_del_modelo() {
         let malo = BORDE.replace(
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-055b/planificacion/brainstorm/peticion-plan-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-055b/planificacion/plan-final.md                 |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-055b/tarea.md                                    | 10 +++++++++-
 3 files changed, 9 insertions(+), 1 deletion(-)
````

## Tests del diff (2 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/hallazgos.rs" ":(literal)crates/tc2/tests/inyeccion.rs"
````

````
crates/tc2/tests/hallazgos.rs | 2 +-
 crates/tc2/tests/inyeccion.rs | 4 +++-
 2 files changed, 4 insertions(+), 2 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `texto` (crates/tc2/src/hallazgos/mod.rs:256) ~ `texto` (crates/tc2/src/actualizar_cli.rs:444), `texto` (crates/tc2/src/config/claves.rs:99), `texto` (crates/tc2/src/config/claves.rs:180) y 33 mas
- `ficha` (crates/tc2/src/hallazgos/mod.rs:266) ~ `Ficha` (crates/tc2/src/situacion.rs:20), `ficha` (crates/tc2/src/situacion.rs:210), `fecha` (crates/tc2/src/tarea/modelo.rs:511)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `texto` (crates/tc2/src/hallazgos/mod.rs:256) ~ `nombre` (crates/tc2/src/carril.rs:39): 100 %
- `texto` (crates/tc2/src/hallazgos/mod.rs:256) ~ `nombre` (crates/tc2/src/config/mod.rs:369): 100 %
- `texto` (crates/tc2/src/hallazgos/mod.rs:256) ~ `texto` (crates/tc2/src/desinstalar/mod.rs:115): 100 %
- `texto` (crates/tc2/src/hallazgos/mod.rs:256) ~ `texto` (crates/tc2/src/doctor/capacidades.rs:144): 100 %
- `texto` (crates/tc2/src/hallazgos/mod.rs:256) ~ `motivo` (crates/tc2/src/estimacion/real.rs:112): 100 %
- `texto` (crates/tc2/src/hallazgos/mod.rs:256) ~ `motivo` (crates/tc2/src/git/remoto.rs:64): 100 %
- `texto` (crates/tc2/src/hallazgos/mod.rs:256) ~ `texto` (crates/tc2/src/hallazgos/ronda.rs:32): 100 %
- `texto` (crates/tc2/src/hallazgos/mod.rs:256) ~ `nombre` (crates/tc2/src/identidad.rs:115): 100 %
- `texto` (crates/tc2/src/hallazgos/mod.rs:256) ~ `texto` (crates/tc2/src/init/mod.rs:101): 100 %
- `texto` (crates/tc2/src/hallazgos/mod.rs:256) ~ `texto` (crates/tc2/src/recursos.rs:56): 100 %
- ... y 4 mas

