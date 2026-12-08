# Peticion de revision — TASK-060b (ronda 1)

- Tarea: TASK-060b — ningún cambio del método sin dato (parte b de TASK-060)
- Rama revisada: feature/task-060-f8-3-ciclo-de-iteracion
- Rama base: develop
- Commit revisado (HEAD): 799fd6ae5279fcb38018ea9b5dc5562cfaea3207
- Fecha: 2026-12-08
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-060b (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-060b/tarea.md
- tareas/03-en-revision/TASK-060b/planificacion/
- crates/tc2/src/config/claves.rs
- crates/tc2/src/config/mod.rs
- crates/tc2/src/i18n/catalogo/revision.rs
- crates/tc2/src/revision/mod.rs
- crates/tc2/src/revision/operacion.rs
- crates/tc2/src/tarea/cuerpo.rs
- crates/tc2/tests/config.rs

## Commits a revisar (git log develop..HEAD)

````
799fd6ae docs(TASK-060b): constancia de la autorrevision por revisora
97d244fd docs(TASK-060b): autorrevision 4D
caaeec3c feat(TASK-060b): ningun cambio del metodo sin dato (rutas_metodo)
d81f185b chore(TASK-060b): tarea en curso
5a6ef5f1 merge(TASK-060b): develop en feature/task-060-f8-3-ciclo-de-iteracion para seguir con la parte
````

## Diff de tu dominio (7 fichero(s) de 9; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/config/claves.rs b/crates/tc2/src/config/claves.rs
index cc1d3a90..327ad897 100644
--- a/crates/tc2/src/config/claves.rs
+++ b/crates/tc2/src/config/claves.rs
@@ -10,8 +10,9 @@ use crate::i18n::catalogo::config as t;
 use crate::i18n::{Idioma, Texto};
 
 /// Tope de claves de primer nivel (plan, F2-7; F1-11, decision 1). 13 desde
-/// la adenda de TASK-081 en F1-11 (`dias_sin_actividad`, F3-10 D1a).
-pub const TOPE_CLAVES: usize = 13;
+/// la adenda de TASK-081 en F1-11 (`dias_sin_actividad`, F3-10 D1a); 14
+/// desde la de TASK-060b (`rutas_metodo`, F8-3).
+pub const TOPE_CLAVES: usize = 14;
 
 /// Fases de `tc2` en las que puede correr un derivado (F1-11 se lo pide a
 /// F2-7): las ordenes que escriben en la rama de estado.
@@ -417,6 +418,13 @@ pub(crate) fn tabla() -> Vec<Campo> {
         )
         .con_defecto(json!({}))
         .de("F1-10 decision 2"),
+        Campo::opcional(
+            "rutas_metodo",
+            lista(texto(Regla::Glob), 0),
+            "rutas del metodo: review exige en tarea.md la seccion ## Dato que lo motiva si el diff toca alguna",
+        )
+        .con_defecto(json!([]))
+        .de("F1-11 adenda de TASK-060b; F8-3"),
         Campo::opcional(
             "verificacion",
             verificacion(),
@@ -664,8 +672,8 @@ mod tests {
     fn claves_de_primer_nivel_no_pasan_del_tope_y_cada_una_cita_su_adr() {
         let t = tabla();
         assert_eq!(
-            TOPE_CLAVES, 13,
-            "el tope lo fija el plan (F2-7) y la adenda de TASK-081 en F1-11"
+            TOPE_CLAVES, 14,
+            "el tope lo fija el plan (F2-7) y las adendas de TASK-081 y TASK-060b en F1-11"
         );
         assert!(t.len() <= TOPE_CLAVES, "{} claves", t.len());
         for c in &t {
diff --git a/crates/tc2/src/config/mod.rs b/crates/tc2/src/config/mod.rs
index 9be02537..57591a8e 100644
--- a/crates/tc2/src/config/mod.rs
+++ b/crates/tc2/src/config/mod.rs
@@ -51,6 +51,9 @@ pub struct Config {
     pub politica_carriles: BTreeMap<Carril, PoliticaCarril>,
     /// Globs que suben el carril minimo (solo `fix` y `riesgo-alto`).
     pub rutas_carril: BTreeMap<Carril, Vec<String>>,
+    /// Globs del metodo: si el diff toca alguno, `review` exige el dato que
+    /// motiva el cambio (F8-3, adenda de TASK-060b en F1-11).
+    pub rutas_metodo: Vec<String>,
     /// Contrato de verificacion (F1-11, F1-7); `None` si no se declara.
     pub verificacion: Option<Verificacion>,
     /// Derivados de las transiciones (F1-11).
@@ -334,6 +337,7 @@ impl Config {
             formato: 2,
             politica_carriles: BTreeMap::new(),
             rutas_carril: BTreeMap::new(),
+            rutas_metodo: Vec::new(),
             verificacion: None,
             derivados: Vec::new(),
             confianza_incluye: Vec::new(),
diff --git a/crates/tc2/src/i18n/catalogo/revision.rs b/crates/tc2/src/i18n/catalogo/revision.rs
index f5d7da9a..1247f5c9 100644
--- a/crates/tc2/src/i18n/catalogo/revision.rs
+++ b/crates/tc2/src/i18n/catalogo/revision.rs
@@ -25,6 +25,14 @@ crate::i18n::textos! {
         es: "la tarea {id} no tiene en ## Autorrevision la linea `- 4D — <sha>: ... N tests mutados` (o `- 4D ronda K — ...`): anotala tras la autorrevision 4D y repite",
         en: "task {id} has no `- 4D — <sha>: ... N tests mutados` line (or `- 4D ronda K — ...`) in ## Autorrevision: add it after the 4D self-review and try again",
     }
+    METODO_SIN_DATO {
+        es: "la tarea {id} toca rutas del metodo (rutas_metodo) y su tarea.md no trae ## Dato que lo motiva con una linea que cite la version (vX.Y.Z) y una cifra: saca el dato con tc2 metricas --informe vX.Y.Z, anotalo y repite",
+        en: "task {id} touches method paths (rutas_metodo) and its tarea.md has no ## Dato que lo motiva with a line citing the version (vX.Y.Z) and a figure: get the figure with tc2 metricas --informe vX.Y.Z, add it and try again",
+    }
+    METODO_SIN_DIFF {
+        es: "no se pudo leer el diff de la rama de la tarea {id} y el proyecto declara rutas_metodo: sin diff no se sabe si toca el metodo; trae la base y repite",
+        en: "could not read the diff of the branch of task {id} and the project declares rutas_metodo: without the diff it is unknown whether it touches the method; fetch the base and try again",
+    }
     AUTORREVISION_4D_FUERA_DE_RAMA {
         es: "el commit {commit} de la linea 4D de la tarea {id} no esta en la rama {rama} o ya esta en {base}: cita un commit de la rama de la tarea",
         en: "commit {commit} in the 4D line of task {id} is not on branch {rama} or is already on {base}: cite a commit of the task branch",
diff --git a/crates/tc2/src/revision/mod.rs b/crates/tc2/src/revision/mod.rs
index 6d309260..16ecd3ea 100644
--- a/crates/tc2/src/revision/mod.rs
+++ b/crates/tc2/src/revision/mod.rs
@@ -292,16 +292,34 @@ fn paso(e: &Entorno<'_>, id: &str) -> Result<Informe, Informe> {
             Fallo::rechazada("plataforma", Mensaje::nuevo(&txt::SIN_ORIGIN)).informe(NOMBRE),
         );
     };
+    // TASK-060b: la configuracion de la base y el diff de la rama, una sola
+    // vez: los usan la regla del metodo, la seleccion y `revisor_id`.
+    let mut avisos_cfg = Vec::new();
+    let cfg = config::de_base_o_suelo_con_aviso(g, &principal, &mut avisos_cfg);
+    let rutas: Option<Vec<String>> =
+        git::ficheros_de_rama(g, &principal, NOMBRE, &git::en_origin(&base), &rama)
+            .ok()
+            .map(|r| r.into_iter().collect());
     // TASK-170b: el sha de la linea 4D (la puerta de `Revisar` ya exigio que
     // se lea), de la rama y no de la base, antes de empujar.
-    if operacion::exige_autorrevision_4d(&cuerpo)
+    if operacion::aprobada_desde(&cuerpo, operacion::AUTORREVISION_4D_DESDE)
         && let Ok(Some(a)) = cuerpo.autorrevision_4d()
     {
         autorrevision_en_rama(g, &principal, id, (&rama, &base), &a.sha)?;
     }
+    // TASK-060b (F8-3): ningun cambio del metodo sin dato, antes de empujar.
+    operacion::metodo_con_dato(id, rutas.as_deref(), &cfg.rutas_metodo, &cuerpo)
+        .map_err(|f| f.informe(NOMBRE))?;
     // 4. La seleccion de revision (F6-3), con el diff de la rama y lo de la
     // base; no cambia nada si falla: lo dice en `avisos`.
-    let sel = seleccion_de(g, &principal, (&rama, &base), (&t, &cuerpo), e.claude);
+    let sel = seleccion_de(
+        g,
+        &principal,
+        (&t, &cuerpo),
+        rutas.as_deref(),
+        (&cfg, avisos_cfg),
+        e.claude,
+    );
     // 5. Push y PR con el agente. F6-6: antes de empujar, si el PR de la rama
     // ya existe y su check `revision-ia` termino, el informe de ese head (la
     // ronda anterior): despues del push el PR apunta al commit nuevo y ese
@@ -310,10 +328,7 @@ fn paso(e: &Entorno<'_>, id: &str) -> Result<Informe, Informe> {
     let escribir = |op: &dyn estado::Operacion| {
         crate::roadmap::transaccion_con_roadmap(g, dir, e.base.catalogo, op)
     };
-    let revisor = config::de_base(g, &principal)
-        .ok()
-        .and_then(|c| c.plataforma)
-        .and_then(|p| p.revisor_id);
+    let revisor = cfg.plataforma.as_ref().and_then(|p| p.revisor_id);
     let origen = revisor.filter(|id| *id != 0);
     let con_pr = |i: Informe, pr: u64| i.con("rama", rama.as_str()).con("pr", pr.to_string());
     let mut previo: Option<Guardado> = None;
@@ -482,31 +497,30 @@ fn guardar_informe(
     }))
 }
 
-/// La seleccion de revision de la tarea `t` en la rama `rama` con su base
-/// `base` (F6-3): rutas de `git diff --no-renames origin/<base>...<rama>`,
-/// inventario y catalogo de [`seleccion::orden::fuentes`], carril y
-/// complejidad de [`seleccion::orden::de_tarea`] y `modelos_permitidos` de
-/// la base. Lo que no se puede leer sale en `avisos` (`sin-diff`,
-/// `sin-base`...).
+/// La seleccion de revision de la tarea `t` (F6-3) con `rutas`, las de
+/// `git diff --no-renames origin/<base>...<rama>` (`None` si no se pudo
+/// leer: aviso `sin-diff`), inventario y catalogo de
+/// [`seleccion::orden::fuentes`], carril y complejidad de
+/// [`seleccion::orden::de_tarea`] y `modelos_permitidos` de `cfg`, la
+/// configuracion de la base que ya leyo `paso` con sus avisos (`sin-base`...).
+/// Lo que no se puede leer sale en `avisos`.
 pub fn seleccion_de(
     g: &Git,
     principal: &Path,
-    (rama, base): (&str, &str),
     (t, cuerpo): (&Tarea, &crate::tarea::Cuerpo),
+    rutas: Option<&[String]>,
+    (cfg, mut avisos_cfg): (&config::Config, Vec<String>),
     claude: Option<&Path>,
 ) -> seleccion::Seleccion {
     let mut avisos = Vec::new();
-    let rutas: Vec<String> =
-        git::ficheros_de_rama(g, principal, NOMBRE, &git::en_origin(base), rama)
-            .map(|r| r.into_iter().collect())
-            .unwrap_or_else(|_| {
-                avisos.push("sin-diff".to_owned());
-                Vec::new()
-            });
+    let rutas: &[String] = rutas.unwrap_or_else(|| {
+        avisos.push("sin-diff".to_owned());
+        &[]
+    });
     let f = seleccion::orden::fuentes(g, principal, claude, &[]);
     avisos.extend(f.avisos.iter().cloned());
     let (carril, r) = seleccion::orden::de_tarea(t, cuerpo);
-    let cfg = config::de_base_o_suelo_con_aviso(g, principal, &mut avisos);
+    avisos.append(&mut avisos_cfg);
     let ctx = seleccion::Contexto {
         carril,
         complejidad: Some(seleccion::orden::complejidad(&r)),
@@ -514,9 +528,9 @@ pub fn seleccion_de(
         ronda: 1,
     };
     // F4-6: con los dominios (texto vivo, rutas del diff y lo congelado).
-    let doms = seleccion::orden::dominios_de(Some((t, cuerpo)), &rutas, &cfg).unwrap_or_default();
+    let doms = seleccion::orden::dominios_de(Some((t, cuerpo)), rutas, cfg).unwrap_or_default();
     let entrada = seleccion::Entrada {
-        rutas: &rutas,
+        rutas,
         dominios: &doms,
         etiquetas: &t.etiquetas,
         roles_base: 0,
diff --git a/crates/tc2/src/revision/operacion.rs b/crates/tc2/src/revision/operacion.rs
index bd214f87..4aaa1901 100644
--- a/crates/tc2/src/revision/operacion.rs
+++ b/crates/tc2/src/revision/operacion.rs
@@ -135,7 +135,7 @@ impl Operacion for Revisar {
         // TASK-170b: la autorrevision 4D, antes de mirar el estado, en las
         // tareas aprobadas desde AUTORREVISION_4D_DESDE.
         if matches!(t.estado.as_str(), EN_CURSO | EN_REVISION)
-            && exige_autorrevision_4d(&cuerpo)
+            && aprobada_desde(&cuerpo, AUTORREVISION_4D_DESDE)
             && !matches!(cuerpo.autorrevision_4d(), Ok(Some(_)))
         {
             return Err(Fallo::de_tarea(
@@ -184,19 +184,69 @@ impl Operacion for Revisar {
 /// un umbral 0.x se bloquearian las tareas de taskctl.
 pub const AUTORREVISION_4D_DESDE: &str = "2.0.0";
 
-/// Si `review` exige la autorrevision 4D: la ultima fila `approve` de
-/// `## Transiciones` es de [`AUTORREVISION_4D_DESDE`] o posterior. Sin fila
-/// `approve` o con una version que no es semver, no.
-pub(super) fn exige_autorrevision_4d(cuerpo: &Cuerpo) -> bool {
+/// Version de tc2 desde la que `review` exige `## Dato que lo motiva` a un
+/// cambio del metodo (F8-3, TASK-060b). El mismo motivo que
+/// [`AUTORREVISION_4D_DESDE`]; es otra regla y puede moverse sola.
+pub const METODO_CON_DATO_DESDE: &str = "2.0.0";
+
+/// Si la tarea se aprobo con `umbral` o despues: la ultima fila `approve` de
+/// `## Transiciones` es de esa version o posterior. Sin fila `approve` o con
+/// una version que no es semver, no. La puerta de las reglas de `review`
+/// que nacen con una version ([`AUTORREVISION_4D_DESDE`],
+/// [`METODO_CON_DATO_DESDE`]).
+pub(super) fn aprobada_desde(cuerpo: &Cuerpo, umbral: &str) -> bool {
     cuerpo
         .transiciones()
         .iter()
         .rev()
         .find(|f| f.fase == crate::plan::aprobar::NOMBRE)
-        .and_then(|f| distribucion::comparar(f.version, AUTORREVISION_4D_DESDE))
+        .and_then(|f| distribucion::comparar(f.version, umbral))
         .is_some_and(|o| o != Ordering::Less)
 }
 
+/// Ningun cambio del metodo sin dato (F8-3, TASK-060b): si la tarea se
+/// aprobo desde [`METODO_CON_DATO_DESDE`] y alguna de `rutas` (las del diff
+/// de la rama) casa con un glob de `globs` (`rutas_metodo`), `tarea.md`
+/// tiene que traer `## Dato que lo motiva` ([`Cuerpo::dato_que_lo_motiva`]);
+/// si no, `rechazada motivo=metodo-sin-dato`. Con `globs` vacia no se
+/// comprueba nada. Sin diff (`rutas` `None`) no se sabe si se toca el
+/// metodo: `metodo-sin-diff` (falla cerrado). Un glob que no compila cuenta
+/// como si casara, como en [`crate::carril::minimo`].
+pub(super) fn metodo_con_dato(
+    id: &str,
+    rutas: Option<&[String]>,
+    globs: &[String],
+    cuerpo: &Cuerpo,
+) -> Result<(), Fallo> {
+    if globs.is_empty() || !aprobada_desde(cuerpo, METODO_CON_DATO_DESDE) {
+        return Ok(());
+    }
+    let Some(rutas) = rutas else {
+        return Err(Fallo::de_tarea(
+            "metodo-sin-diff",
+            Mensaje::nuevo(&txt::METODO_SIN_DIFF),
+            id,
+        ));
+    };
+    let globs: Vec<_> = globs
+        .iter()
+        .map(|g| crate::confianza::cierre::compilar_glob(g).ok())
+        .collect();
+    let toca = rutas.iter().any(|r| {
+        globs
+            .iter()
+            .any(|g| g.as_ref().is_none_or(|g| g.is_match(r)))
+    });
+    if !toca || cuerpo.dato_que_lo_motiva() {
+        return Ok(());
+    }
+    Err(Fallo::de_tarea(
+        "metodo-sin-dato",
+        Mensaje::nuevo(&txt::METODO_SIN_DATO),
+        id,
+    ))
+}
+
 /// Reconstruye un [`Revisar`] desde su anotacion
 /// `review|TASK-NNN|<id>|<login>|<instante>` (para el catalogo). Exige red y
 /// nunca queda pendiente; si se re-ejecutara, sin persona delante:
@@ -352,6 +402,95 @@ mod tests {
         assert_eq!(motivo(&r), Some("sin-autorrevision-4d"));
     }
 
+    /// Cuerpo con la fila `approve` de `version` (si hay) y `dato` como
+    /// `## Dato que lo motiva` (si hay).
+    fn con_dato(version: Option<&str>, dato: Option<&str>) -> Cuerpo {
+        let mut s = String::from("## Objetivo\n\nx\n\n");
+        if let Some(d) = dato {
+            s.push_str(&format!("## Dato que lo motiva\n\n{d}\n\n"));
+        }
+        s.push_str("## Transiciones\n\n| fecha | fase | modo | decidido_por | version |\n|---|---|---|---|---|\n");
+        if let Some(v) = version {
+            s.push_str(&format!(
+                "| 2026-11-01T00:00:00Z | approve | manual | persona | {v} |\n"
+            ));
+        }
+        Cuerpo::leer(&s)
+    }
+
+    /// El motivo de [`metodo_con_dato`] (`None` si pasa).
+    fn motivo_metodo(rutas: Option<&[&str]>, globs: &[&str], c: &Cuerpo) -> Option<String> {
+        let rutas: Option<Vec<String>> = rutas.map(|r| r.iter().map(|x| (*x).to_owned()).collect());
+        let globs: Vec<String> = globs.iter().map(|x| (*x).to_owned()).collect();
+        let r = metodo_con_dato("TASK-001", rutas.as_deref(), &globs, c).map(|()| Vec::new());
+        motivo(&r).map(str::to_owned)
+    }
+
+    const SKILL: &[&str] = &["plugin/skills/plan/SKILL.md"];
+    const METODO: &[&str] = &["plugin/skills/**", "crates/tc2/src/plan/roles.rs"];
+
+    /// TASK-060b (C1): aprobada con 2.0.0 y un diff que toca el metodo, sin
+    /// la seccion, con la seccion vacia, con solo la version o con una cifra
+    /// sin `vX.Y.Z`, `metodo-sin-dato`; sin diff, `metodo-sin-diff`.
+    #[test]
+    fn metodo_sin_dato_se_rechaza() {
+        for (caso, dato) in [
+            ("sin seccion", None),
+            ("vacia", Some("")),
+            ("solo la version", Some("- v2.0.0")),
+            ("sin v", Some("- 0.20.0: rondas medias 2,4")),
+            ("sin version", Some("- rondas medias 2,4 -> 1,6")),
+        ] {
+            let c = con_dato(Some("2.0.0"), dato);
+            assert_eq!(
+                motivo_metodo(Some(SKILL), METODO, &c).as_deref(),
+                Some("metodo-sin-dato"),
+                "{caso}"
+            );
+        }
+        let c = con_dato(Some("2.1.0"), None);
+        assert_eq!(
+            motivo_metodo(None, METODO, &c).as_deref(),
+            Some("metodo-sin-diff")
+        );
+    }
+
+    /// TASK-060b (C1): con una linea que cita la version y una cifra, pasa,
+    /// tambien con la puntuacion de markdown alrededor.
+    #[test]
+    fn metodo_con_dato_pasa() {
+        for dato in [
+            "- v2.0.0: rondas medias 2,4 -> 1,6",
+            "Antes de nada.\n- `v0.22.0-rc.1`: 3 de 5 a la primera (60 %)",
+        ] {
+            let c = con_dato(Some("2.0.0"), Some(dato));
+            assert_eq!(motivo_metodo(Some(SKILL), METODO, &c), None, "{dato}");
+        }
+    }
+
+    /// TASK-060b (C2): sin `rutas_metodo`, con rutas que no casan, aprobada
+    /// antes de METODO_CON_DATO_DESDE (taskctl 0.22.0, prerelease de la 2.0.0
+    /// o sin fila `approve`) no se exige nada, ni el diff.
+    #[test]
+    fn metodo_no_se_exige_fuera_de_la_regla() {
+        let sin = con_dato(Some("2.0.0"), None);
+        assert_eq!(motivo_metodo(Some(SKILL), &[], &sin), None, "sin globs");
+        assert_eq!(motivo_metodo(None, &[], &sin), None, "sin globs ni diff");
+        let otras: &[&str] = &["crates/tc2/src/plan/aprobar.rs", "README.md"];
+        assert_eq!(motivo_metodo(Some(otras), METODO, &sin), None, "no casa");
+        assert_eq!(motivo_metodo(Some(&[]), METODO, &sin), None, "diff vacio");
+        for v in [Some("0.22.0"), Some("2.0.0-rc.1"), None] {
+            let c = con_dato(v, None);
+            assert_eq!(motivo_metodo(Some(SKILL), METODO, &c), None, "{v:?}");
+            assert_eq!(motivo_metodo(None, METODO, &c), None, "{v:?} sin diff");
+        }
+        // Un glob que no compila casa: solo puede exigir de mas.
+        assert_eq!(
+            motivo_metodo(Some(otras), &["plugin/[skills"], &sin).as_deref(),
+            Some("metodo-sin-dato")
+        );
+    }
+
     #[test]
     fn anotacion_ida_y_vuelta() {
         let op = Revisar::nueva("TASK-001", &ana(), AHORA);
diff --git a/crates/tc2/src/tarea/cuerpo.rs b/crates/tc2/src/tarea/cuerpo.rs
index e96e2a86..d593b0c9 100644
--- a/crates/tc2/src/tarea/cuerpo.rs
+++ b/crates/tc2/src/tarea/cuerpo.rs
@@ -321,6 +321,16 @@ impl Cuerpo {
             .ok_or_else(|| linea.trim().to_owned())
     }
 
+    /// Si `## Dato que lo motiva` trae el dato de un cambio del metodo
+    /// (F8-3, TASK-060b): alguna linea con un token `vX.Y.Z[-pre]` (una
+    /// version de [`distribucion::version_valida`] con `v` delante) y otro
+    /// token con alguna cifra. Sin seccion, `false`. Solo la forma: la cifra
+    /// la comprueba la revision por pares.
+    pub fn dato_que_lo_motiva(&self) -> bool {
+        self.seccion(DATO_QUE_LO_MOTIVA)
+            .is_some_and(|s| s.texto.lines().skip(1).any(linea_con_dato))
+    }
+
     /// Escribe `## Retomada` con `r` (la reescribe si ya estaba; si no, va
     /// justo antes de `## Transiciones`, o al final sin ella); con `r` vacia,
     /// la quita. El resto del cuerpo queda byte a byte, salvo la linea en
@@ -430,6 +440,26 @@ impl Retomada {
 
 /// Titulo de la seccion de la autorrevision (TASK-170b).
 const AUTORREVISION: &str = "Autorrevision";
+/// Titulo de la seccion con el dato de un cambio del metodo (TASK-060b).
+const DATO_QUE_LO_MOTIVA: &str = "Dato que lo motiva";
+
+/// Si la linea `l` cita una version `vX.Y.Z[-pre]` y, en otro token, una
+/// cifra ([`Cuerpo::dato_que_lo_motiva`]). Los tokens van sin la
+/// puntuacion de los bordes (`` `v0.20.0`: ``, `(2,4)`).
+fn linea_con_dato(l: &str) -> bool {
+    let tokens: Vec<&str> = l
+        .split_whitespace()
+        .map(|t| t.trim_matches(|c: char| !c.is_ascii_alphanumeric()))
+        .collect();
+    let es_version = |t: &str| {
+        t.strip_prefix('v')
+            .is_some_and(distribucion::version_valida)
+    };
+    tokens.iter().any(|t| es_version(t))
+        && tokens
+            .iter()
+            .any(|t| !es_version(t) && t.bytes().any(|b| b.is_ascii_digit()))
+}
 /// Comienzo de la linea 4D en `## Autorrevision`.
 const LINEA_4D: &str = "- 4D";
 /// Separador entre la cabecera de la linea 4D y su sha.
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-060b/planificacion/brainstorm/peticion-plan-1.md | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-060b/planificacion/plan-final.md                 | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-060b/tarea.md                                    | 9 ++++++++-
 3 files changed, 8 insertions(+), 1 deletion(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/config.rs"
````

````
crates/tc2/tests/config.rs | 3 +++
 1 file changed, 3 insertions(+)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `con_dato` (crates/tc2/src/revision/operacion.rs:407) ~ `con_datos` (crates/tc2/src/estimacion/forma.rs:148)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `aprobada_desde` (crates/tc2/src/revision/operacion.rs:197) ~ `exige_autorrevision_4d` (crates/tc2/src/revision/operacion.rs:190): 93 %

