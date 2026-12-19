# Peticion de revision — TASK-170a (ronda 1)

- Tarea: TASK-170a — reutilizacion obligatoria en approve (parte a de TASK-170)
- Rama revisada: feature/task-170-f7-5-regla-4d-preventiva-en-todo-el-cicl
- Rama base: develop
- Commit revisado (HEAD): 7ffac94c809e847397a9aaf70dc7e3f65cf4f26a
- Fecha: 2026-12-02
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-170a (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-170a/tarea.md
- tareas/03-en-revision/TASK-170a/planificacion/
- crates/tc2/src/auto/mod.rs
- crates/tc2/src/i18n/catalogo/plan.rs
- crates/tc2/src/plan/aprobar.rs
- crates/tc2/src/plan/plantillas.rs
- crates/tc2/src/tarea/cuerpo.rs
- crates/tc2/tests/aprobar.rs

## Commits a revisar (git log develop..HEAD)

````
7ffac94c docs(TASK-170a): autorrevision 4D
e3a242bb feat(TASK-170a): approve exige la seccion Reutilizacion (Regla 4D)
6cbcf2ac chore(TASK-170a): tarea en curso
````

## Diff de tu dominio (6 fichero(s) de 7; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/auto/mod.rs b/crates/tc2/src/auto/mod.rs
index a725d6d4..72129d94 100644
--- a/crates/tc2/src/auto/mod.rs
+++ b/crates/tc2/src/auto/mod.rs
@@ -417,6 +417,8 @@ mod tests {
     /// TASK-055a: la vineta `delegar=implementacion|correccion` de la skill
     /// `auto` (quien lanza al implementador) exige, antes de la revision y
     /// anotado en `## Autorrevision`, las tres comprobaciones de la Regla 4D.
+    /// TASK-170a: y antes de crear, buscar todos los usos y el helper que ya
+    /// existe, sin copiarlo con pequenas diferencias.
     #[test]
     fn skill_auto_pide_la_autorrevision_al_implementador() {
         const SKILL: &str = include_str!("../../../../plugin/skills/auto/SKILL.md");
@@ -426,6 +428,9 @@ mod tests {
             .map(|v| v.split_whitespace().collect::<Vec<_>>().join(" "))
             .unwrap_or_default();
         for exigencia in [
+            "busca todos los usos de lo que vas a hacer y el helper existente",
+            "`## Reutilizacion (Regla 4D)` del plan",
+            "prohibido copiarlo con pequenas diferencias",
             "Antes de pedir la revision",
             "anotala en `## Autorrevision` de `tarea.md`",
             "busca el helper existente antes de crear uno",
diff --git a/crates/tc2/src/i18n/catalogo/plan.rs b/crates/tc2/src/i18n/catalogo/plan.rs
index a44acf35..aa30afec 100644
--- a/crates/tc2/src/i18n/catalogo/plan.rs
+++ b/crates/tc2/src/i18n/catalogo/plan.rs
@@ -102,6 +102,10 @@ crate::i18n::textos! {
         es: "el plan-final.md de la tarea {id} es el esqueleto sin rellenar: publica el plan con tc2 plan guardar antes de aprobarlo",
         en: "the plan-final.md of task {id} is the unfilled skeleton: publish the plan with tc2 plan guardar before approving it",
     }
+    PLAN_SIN_REUTILIZACION {
+        es: "el plan-final.md de la tarea {id} no trae ## Reutilizacion (Regla 4D) rellena: escribe que helper, funcion o script que ya existe se reutiliza (fichero:linea y sus usos) y, si algo se crea nuevo, por que no sirve lo que hay; publicalo con tc2 plan guardar y vuelve a aprobar",
+        en: "the plan-final.md of task {id} has no filled ## Reutilizacion (Regla 4D): write which existing helper, function or script is reused (file:line and its uses) and, if something new is created, why the existing one does not fit; publish it with tc2 plan guardar and approve again",
+    }
     SIN_RONDA {
         es: "la tarea {id} no tiene ninguna ronda de planificacion: lanza tc2 plan {id} antes de pedir cambios",
         en: "task {id} has no planning round: run tc2 plan {id} before requesting changes",
diff --git a/crates/tc2/src/plan/aprobar.rs b/crates/tc2/src/plan/aprobar.rs
index 03d50e3f..05d3adf5 100644
--- a/crates/tc2/src/plan/aprobar.rs
+++ b/crates/tc2/src/plan/aprobar.rs
@@ -100,7 +100,9 @@ impl Aprobar {
 /// Si `plan` es el esqueleto de `plan-final.md` que dejo `plan`: se compara
 /// con el de cada juego de roles posible (de 0 a 5 roles, con las etiquetas
 /// de la tarea y sin ellas) y con el de los roles de cada ronda con
-/// unificador, como `planEsPlantilla` de la 0.16.
+/// unificador, como `planEsPlantilla` de la 0.16. Vale el esqueleto de
+/// ahora y el de antes de TASK-170a (sin [`p::REUTILIZACION`]), que ya esta
+/// publicado en tareas abiertas.
 pub(crate) fn es_esqueleto(plan: &str, t: &Tarea, rutas: &[String]) -> bool {
     let plan = plan.replace("\r\n", "\n");
     let mut juegos: Vec<Vec<Rol>> = Vec::new();
@@ -109,9 +111,18 @@ pub(crate) fn es_esqueleto(plan: &str, t: &Tarea, rutas: &[String]) -> bool {
         juegos.push(roles::seleccionar(n, &[]));
     }
     juegos.extend(juegos_de_rondas(rutas, &t.id));
-    juegos
-        .iter()
-        .any(|r| p::plan_final(&t.id, &t.titulo, r) == plan)
+    let reutilizacion = p::seccion_reutilizacion();
+    juegos.iter().any(|r| {
+        let nuevo = p::plan_final(&t.id, &t.titulo, r);
+        nuevo == plan || nuevo.replacen(&reutilizacion, "", 1) == plan
+    })
+}
+
+/// Si `plan` trae [`p::REUTILIZACION`] rellena (TASK-170a, Regla 4D): con
+/// texto que no es el hueco del esqueleto. La regla es la de
+/// [`Cuerpo::seccion_rellena`].
+fn reutilizacion_rellena(plan: &str) -> bool {
+    Cuerpo::leer(plan).seccion_rellena(p::REUTILIZACION, p::HUECO_REUTILIZACION)
 }
 
 /// Los roles de cada ronda, por los nombres de sus peticiones
@@ -202,7 +213,8 @@ struct Aprobacion<'a> {
 /// (nada que escribir), `Ok(Some)` con el `tarea.md` aprobado, o el rechazo.
 /// Las comprobaciones y su orden son las de F4-2: otra persona (la hace
 /// antes quien llama: [`tarea_propia`] en una tarea, [`de_otra_persona`] en
-/// cada una del hito), ya aprobada, estado, pausa, sin plan y esqueleto.
+/// cada una del hito), ya aprobada, estado, pausa, sin plan, esqueleto y
+/// sin reutilizacion (TASK-170a).
 fn aprobable(
     id: &str,
     mut t: Tarea,
@@ -239,6 +251,13 @@ fn aprobable(
             id,
         ));
     }
+    if !reutilizacion_rellena(plan) {
+        return Err(Fallo::de_tarea(
+            "plan-sin-reutilizacion-4d",
+            Mensaje::nuevo(&txt::PLAN_SIN_REUTILIZACION),
+            id,
+        ));
+    }
     let modo = modo_congelado(&cuerpo).unwrap_or_else(|| a.modo.to_owned());
     t.plan_aprobado = true;
     Ok(Some(cambio_de_fase(
@@ -576,6 +595,14 @@ mod tests {
         t.escribir(&c)
     }
 
+    /// Un plan redactado con `titulo` y `## Reutilizacion (Regla 4D)`
+    /// rellena (TASK-170a).
+    fn plan_ok(titulo: &str) -> String {
+        format!(
+            "{titulo}\n\n## Reutilizacion (Regla 4D)\n\n- `Cuerpo::seccion` (tarea/cuerpo.rs)\n"
+        )
+    }
+
     /// Criterio 1: el agente no puede construir un `Aprobar` (RR-04).
     #[test]
     fn solo_una_persona_aprueba() {
@@ -595,16 +622,16 @@ mod tests {
             .replace("asignado_a: null", "asignado_a: {id: 9, login: \"beto\"}");
         let e = EnMemoria(BTreeMap::from([
             ("TASK-001/tarea.md".to_owned(), md("TASK-001", "en-diseno")),
-            (pf("TASK-001"), "# Mi plan\n".to_owned()),
+            (pf("TASK-001"), plan_ok("# Mi plan")),
             ("TASK-002/tarea.md".to_owned(), md("TASK-002", "en-diseno")),
             (pf("TASK-002"), esqueleto.replace('\n', "\r\n")),
             ("TASK-003/tarea.md".to_owned(), otra),
-            (pf("TASK-003"), "# Plan\n".to_owned()),
+            (pf("TASK-003"), plan_ok("# Plan")),
             (
                 "TASK-004/tarea.md".to_owned(),
                 md("TASK-004", "planificada"),
             ),
-            (pf("TASK-004"), "# Plan\n".to_owned()),
+            (pf("TASK-004"), plan_ok("# Plan")),
             (
                 "TASK-005/tarea.md".to_owned(),
                 md("TASK-005", "en-diseno").replace("plan_aprobado: false", "plan_aprobado: true"),
@@ -615,7 +642,7 @@ mod tests {
                 md("TASK-007", "en-diseno")
                     + "| 2026-11-18T10:00:00Z | pausa | manual | agente | 0.1 |\n",
             ),
-            (pf("TASK-007"), "# Plan\n".to_owned()),
+            (pf("TASK-007"), plan_ok("# Plan")),
         ]));
         let aplicar = |id: &str| {
             let op = Aprobar::nueva(id, &persona(), AHORA)
@@ -655,6 +682,78 @@ mod tests {
         assert_eq!(motivo(&aplicar("TASK-009").0), Some("no-existe"));
     }
 
+    /// TASK-170a: un plan sin `## Reutilizacion (Regla 4D)`, con ella vacia
+    /// o con solo el hueco del esqueleto da `plan-sin-reutilizacion-4d` y no
+    /// escribe nada; con contenido se aprueba. En el hito, la tarea sin ella
+    /// impide el lote con ese motivo.
+    #[test]
+    fn approve_exige_la_reutilizacion_4d() {
+        let pf = |id: &str| format!("{id}/planificacion/plan-final.md");
+        let hueco = format!(
+            "# Plan\n\n## Reutilizacion (Regla 4D)\n\n{}\n\n## Riesgos\n\nninguno\n",
+            p::HUECO_REUTILIZACION
+        );
+        let planes = [
+            (
+                "TASK-001",
+                "# Plan\n\n## Enfoque propuesto\n\nhecho\n".to_owned(),
+            ),
+            (
+                "TASK-002",
+                "# Plan\n\n## Reutilizacion (Regla 4D)\n\n \n\n## Riesgos\n\nninguno\n".to_owned(),
+            ),
+            ("TASK-003", hueco),
+            ("TASK-004", plan_ok("# Plan").replace('\n', "\r\n")),
+        ];
+        let mut m = BTreeMap::new();
+        for (id, plan) in &planes {
+            m.insert(format!("{id}/tarea.md"), md_sprint(id, "en-diseno", 4));
+            m.insert(pf(id), plan.clone());
+        }
+        let e = EnMemoria(m);
+        let aplicar = |id: &str| {
+            Aprobar::nueva(id, &persona(), AHORA)
+                .unwrap_or_else(|| unreachable!())
+                .aplicar(&e)
+        };
+        for id in ["TASK-001", "TASK-002", "TASK-003"] {
+            let r = aplicar(id);
+            assert!(matches!(r, Err(Fallo::Rechazada { .. })), "{id}: {r:?}");
+            assert_eq!(motivo(&r), Some("plan-sin-reutilizacion-4d"), "{id}");
+        }
+        let r = aplicar("TASK-004");
+        assert_eq!(
+            r.map(|c| c.iter().map(|x| x.ruta.clone()).collect::<Vec<_>>()),
+            Ok(vec!["TASK-004/tarea.md".to_owned()])
+        );
+        let op = hito(4);
+        assert_eq!(motivo(&op.aplicar(&e)), Some("no-listas"));
+        assert_eq!(
+            op.fallos(),
+            ["TASK-001", "TASK-002", "TASK-003"]
+                .map(|id| (id.to_owned(), "plan-sin-reutilizacion-4d".to_owned()))
+        );
+    }
+
+    /// TASK-170a: el esqueleto de antes (sin `## Reutilizacion (Regla 4D)`,
+    /// guardado aqui tal cual) y el de ahora son esqueleto: `approve` dice
+    /// `plan-esqueleto`, no `plan-sin-reutilizacion-4d`.
+    #[test]
+    fn esqueleto_viejo_y_nuevo() {
+        const VIEJO: &str = "# Plan — TASK-001: Uno\n\n(Sin brainstorm: el carril y la complejidad resuelven cero roles; el plan se redacta desde el enunciado.)\n\n## Enfoque propuesto\n\nDuracion estimada: N min\n\n\n## Riesgos aceptados y que los contiene\n\n\n## Plan de pruebas\n\nTests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):\n\n\n## Lo que necesita decision de una persona\n\n\n## Troceo\n\n";
+        let t = Tarea::nueva("TASK-001", "Uno", "2026-11-01");
+        let nuevo = p::plan_final("TASK-001", "Uno", &[]);
+        assert_ne!(nuevo, VIEJO);
+        assert!(es_esqueleto(VIEJO, &t, &[]));
+        assert!(es_esqueleto(&nuevo, &t, &[]));
+        let e = EnMemoria(BTreeMap::from([
+            ("TASK-001/tarea.md".to_owned(), md("TASK-001", "en-diseno")),
+            (p::ruta_plan_final("TASK-001"), VIEJO.replace('\n', "\r\n")),
+        ]));
+        let op = Aprobar::nueva("TASK-001", &persona(), AHORA).unwrap_or_else(|| unreachable!());
+        assert_eq!(motivo(&op.aplicar(&e)), Some("plan-esqueleto"));
+    }
+
     /// El esqueleto de una ronda con unificador (cuatro roles) tambien se
     /// reconoce; un plan redactado, no.
     #[test]
@@ -844,14 +943,14 @@ mod tests {
                 format!("{}/tarea.md", id(n)),
                 md_sprint(&id(n), "en-diseno", 4),
             );
-            m.insert(plan_de(n), format!("# Plan {n}\n"));
+            m.insert(plan_de(n), plan_ok(&format!("# Plan {n}")));
         }
         m.insert(
             "TASK-011/tarea.md".to_owned(),
             md_sprint("TASK-011", "en-diseno", 4)
                 .replace("plan_aprobado: false", "plan_aprobado: true"),
         );
-        m.insert(plan_de(11), "# Plan\n".to_owned());
+        m.insert(plan_de(11), plan_ok("# Plan"));
         m.insert(
             "TASK-012/tarea.md".to_owned(),
             md_sprint("TASK-012", "terminada", 4),
@@ -860,7 +959,7 @@ mod tests {
             "TASK-013/tarea.md".to_owned(),
             md_sprint("TASK-013", "en-diseno", 3),
         );
-        m.insert(plan_de(13), "# Plan\n".to_owned());
+        m.insert(plan_de(13), plan_ok("# Plan"));
         let e = EnMemoria(m);
         let op = hito(4);
         let cambios = op.aplicar(&e).unwrap_or_default();
@@ -904,7 +1003,7 @@ mod tests {
             "TASK-001/tarea.md".to_owned(),
             md_sprint("TASK-001", "en-diseno", 4),
         );
-        m.insert(plan_de(1), "# Plan\n".to_owned());
+        m.insert(plan_de(1), plan_ok("# Plan"));
         m.insert(
             "TASK-002/tarea.md".to_owned(),
             md_sprint("TASK-002", "planificada", 4),
@@ -914,7 +1013,7 @@ mod tests {
             md_sprint("TASK-003", "en-diseno", 4)
                 + "| 2026-11-18T10:00:00Z | pausa | manual | agente | 0.1 |\n",
         );
-        m.insert(plan_de(3), "# Plan\n".to_owned());
+        m.insert(plan_de(3), plan_ok("# Plan"));
         // Sprint 5: solo terminadas o descartadas.
         m.insert(
             "TASK-004/tarea.md".to_owned(),
@@ -936,14 +1035,14 @@ mod tests {
             md_sprint("TASK-007", "en-diseno", 8)
                 .replace("asignado_a: null", "asignado_a: {id: 9, login: \"beto\"}"),
         );
-        m.insert(plan_de(7), "# Plan\n".to_owned());
+        m.insert(plan_de(7), plan_ok("# Plan"));
         // Sprint 6: 21 por aprobar.
         for n in 100..121 {
             m.insert(
                 format!("{}/tarea.md", id(n)),
                 md_sprint(&id(n), "en-diseno", 6),
             );
-            m.insert(plan_de(n), "# Plan\n".to_owned());
+            m.insert(plan_de(n), plan_ok("# Plan"));
         }
         let e = EnMemoria(m);
 
@@ -1004,7 +1103,7 @@ mod tests {
                 "TASK-001/tarea.md".to_owned(),
                 md_sprint("TASK-001", "en-diseno", 4),
             ),
-            (plan_de(1), "# Plan\n".to_owned()),
+            (plan_de(1), plan_ok("# Plan")),
             (
                 "TASK-002/tarea.md".to_owned(),
                 "basura sin cabecera\n".to_owned(),
@@ -1041,7 +1140,7 @@ mod tests {
                 format!("{}/tarea.md", id(n)),
                 md_sprint(&id(n), "en-diseno", 4),
             );
-            m.insert(plan_de(n), "# Plan\n".to_owned());
+            m.insert(plan_de(n), plan_ok("# Plan"));
         }
         // D5a: una ya aprobada del mismo sprint no cuenta para el tope.
         m.insert(
@@ -1075,7 +1174,7 @@ mod tests {
                 "TASK-003/tarea.md".to_owned(),
                 md_sprint("TASK-003", "en-diseno", 4),
             ),
-            (plan_de(3), "# Plan\n".to_owned()),
+            (plan_de(3), plan_ok("# Plan")),
         ]));
         let op = Aprobar::nueva("TASK-001", &persona(), AHORA).unwrap_or_else(|| unreachable!());
         let i = match op.aplicar(&e) {
diff --git a/crates/tc2/src/plan/plantillas.rs b/crates/tc2/src/plan/plantillas.rs
index 58d63764..e29b7e33 100644
--- a/crates/tc2/src/plan/plantillas.rs
+++ b/crates/tc2/src/plan/plantillas.rs
@@ -288,7 +288,7 @@ pub fn peticion_rol(d: &Datos<'_>, rol: &Rol, otros: &[Rol]) -> String {
 /// Lo que tiene que traer el plan final.
 fn que_trae(seccion_roles: &str) -> String {
     format!(
-        "## Que tiene que traer el plan final\n\n- Enfoque propuesto, concreto: que se crea, que se extiende, en que orden.\n{seccion_roles}- Riesgos aceptados y que los contiene.\n- Plan de pruebas.\n- Lo que necesita decision de una persona antes de implementar. **El checkpoint humano es obligatorio**: este plan no vale hasta que alguien lo apruebe con `tc2 approve`.\n\n"
+        "## Que tiene que traer el plan final\n\n- Enfoque propuesto, concreto: que se crea, que se extiende, en que orden.\n- `## {REUTILIZACION}`: lo que ya existe y se reutiliza (fichero:linea y sus usos) y, si algo se crea nuevo, por que no sirve lo que hay. Busca todos los usos antes de proponer algo nuevo y no copies con pequenas diferencias. Sin esta seccion rellena, `tc2 approve` rechaza el plan.\n{seccion_roles}- Riesgos aceptados y que los contiene.\n- Plan de pruebas.\n- Lo que necesita decision de una persona antes de implementar. **El checkpoint humano es obligatorio**: este plan no vale hasta que alguien lo apruebe con `tc2 approve`.\n\n"
     )
 }
 
@@ -356,10 +356,25 @@ pub fn peticion_unificador(d: &Datos<'_>, roles: &[Rol]) -> String {
     )
 }
 
+/// Titulo de la seccion de reutilizacion del plan: el que ya escribe taskctl
+/// (TASK-170a). `tc2 approve` la exige rellena.
+pub const REUTILIZACION: &str = "Reutilizacion (Regla 4D)";
+
+/// Hueco de [`REUTILIZACION`] en el esqueleto: con el, la seccion esta sin
+/// rellenar.
+pub const HUECO_REUTILIZACION: &str = "<lo que ya existe y se reutiliza (fichero:linea y sus usos) y lo que se crea nuevo, con el motivo de no reutilizar lo que hay>";
+
+/// La seccion [`REUTILIZACION`] del esqueleto, con su hueco. Sin ella queda
+/// el esqueleto anterior a TASK-170a, que `es_esqueleto` sigue reconociendo.
+pub(crate) fn seccion_reutilizacion() -> String {
+    format!("## {REUTILIZACION}\n\n{HUECO_REUTILIZACION}\n\n")
+}
+
 /// El esqueleto de `plan-final.md` (F1-9, punto 7): los titulos de la 0.16
 /// en su orden, la cabecera de origen en una linea, `Duracion estimada: N
-/// min`, «Desacuerdos» con dos o mas roles o «Lo que el rol no cubrio» con
-/// uno (nunca las dos) y `## Troceo` opcional.
+/// min`, [`REUTILIZACION`] con su hueco, «Desacuerdos» con dos o mas roles o
+/// «Lo que el rol no cubrio» con uno (nunca las dos) y `## Troceo`
+/// opcional.
 pub fn plan_final(id: &str, titulo: &str, roles: &[Rol]) -> String {
     let titulos: Vec<&str> = roles.iter().map(|r| r.titulo).collect();
     let (origen, seccion) = match roles.len() {
@@ -383,7 +398,8 @@ pub fn plan_final(id: &str, titulo: &str, roles: &[Rol]) -> String {
         ),
     };
     format!(
-        "# Plan — {id}: {titulo}\n\n{origen}\n\n## Enfoque propuesto\n\nDuracion estimada: N min\n\n\n{seccion}## Riesgos aceptados y que los contiene\n\n\n## Plan de pruebas\n\nTests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):\n\n\n## Lo que necesita decision de una persona\n\n\n## Troceo\n\n"
+        "# Plan — {id}: {titulo}\n\n{origen}\n\n## Enfoque propuesto\n\nDuracion estimada: N min\n\n\n{reutilizacion}{seccion}## Riesgos aceptados y que los contiene\n\n\n## Plan de pruebas\n\nTests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):\n\n\n## Lo que necesita decision de una persona\n\n\n## Troceo\n\n",
+        reutilizacion = seccion_reutilizacion(),
     )
 }
 
@@ -470,6 +486,15 @@ mod tests {
         ));
         let u = peticion_unificador(&d, &roles);
         assert!(u.contains("`brainstorm-unificador`") && u.contains("tc2 approve"));
+        // TASK-170a: las dos peticiones que redactan el plan piden la
+        // seccion de reutilizacion.
+        let redaccion = peticion_redaccion(&d, &roles[0]);
+        for x in [&u, &redaccion] {
+            assert!(
+                x.contains("- `## Reutilizacion (Regla 4D)`: lo que ya existe y se reutiliza"),
+                "{x}"
+            );
+        }
         assert!(u.contains(
             "- `TASK-007/planificacion/brainstorm/salida-brainstorm-riesgos-1.md` — riesgos"
         ));
@@ -536,6 +561,14 @@ mod tests {
         assert!(!cero.contains("Desacuerdos") && !cero.contains("no cubrio"));
         for p in [&uno, &cuatro, &cero] {
             assert!(p.ends_with("## Troceo\n\n"), "{p}");
+            // TASK-170a: la seccion de reutilizacion con su hueco, detras
+            // del enfoque.
+            assert!(
+                p.contains(&format!(
+                    "N min\n\n\n## Reutilizacion (Regla 4D)\n\n{HUECO_REUTILIZACION}\n\n## "
+                )),
+                "{p}"
+            );
         }
     }
 }
diff --git a/crates/tc2/src/tarea/cuerpo.rs b/crates/tc2/src/tarea/cuerpo.rs
index bd2ffb33..5d1afb21 100644
--- a/crates/tc2/src/tarea/cuerpo.rs
+++ b/crates/tc2/src/tarea/cuerpo.rs
@@ -186,9 +186,16 @@ impl Cuerpo {
     /// Si `## Resultado` esta relleno (F7-2): la seccion existe, tiene texto
     /// detras del titulo y no conserva el hueco de la plantilla.
     pub fn resultado_relleno(&self) -> bool {
-        self.seccion("Resultado")
+        self.seccion_rellena("Resultado", RESULTADO_PLANTILLA)
+    }
+
+    /// Si la seccion `titulo` esta rellena: existe, tiene texto detras del
+    /// titulo y no conserva `hueco` (el de su plantilla). La misma regla para
+    /// `## Resultado` y para `## Reutilizacion (Regla 4D)` del plan.
+    pub fn seccion_rellena(&self, titulo: &str, hueco: &str) -> bool {
+        self.seccion(titulo)
             .and_then(|s| s.texto.split_once('\n'))
-            .is_some_and(|(_, t)| !t.trim().is_empty() && !t.contains(RESULTADO_PLANTILLA))
+            .is_some_and(|(_, t)| !t.trim().is_empty() && !t.contains(hueco))
     }
 
     /// Anade una fila a la tabla de `## Transiciones` (F1-9: la escribe el
````

## Excluido del diff (7 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-170a/planificacion/brainstorm/peticion-brainstorm-arquitectura-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-170a/planificacion/brainstorm/peticion-brainstorm-riesgos-1.md      |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-170a/planificacion/brainstorm/peticion-unificador-1.md              |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-170a/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md   |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-170a/planificacion/brainstorm/salida-brainstorm-riesgos-1.md        |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-170a/planificacion/plan-final.md                                    |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-170a/tarea.md                                                       | 10 +++++++++-
 7 files changed, 9 insertions(+), 1 deletion(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/aprobar.rs"
````

````
crates/tc2/tests/aprobar.rs | 37 ++++++++++++++++++++++++++++++++-----
 1 file changed, 32 insertions(+), 5 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `plan_ok` (crates/tc2/src/plan/aprobar.rs:600) ~ `plano` (crates/tc2/src/dato.rs:54)

