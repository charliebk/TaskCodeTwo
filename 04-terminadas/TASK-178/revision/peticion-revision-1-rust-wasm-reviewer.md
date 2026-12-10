# Peticion de revision — TASK-178 (ronda 1)

- Tarea: TASK-178 — candidatos 4D en el prompt del revisor IA de CI
- Rama revisada: feature/task-178-candidatos-4d-en-el-prompt-del-revisor-i
- Rama base: develop
- Commit revisado (HEAD): 213478eeb4c2fab464d187e6075f86d680512dab
- Fecha: 2026-12-10
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-178 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-178/tarea.md
- tareas/03-en-revision/TASK-178/planificacion/
- crates/tc2/src/git/diff.rs
- crates/tc2/src/hallazgos/mod.rs
- crates/tc2/src/hallazgos/orden.rs
- crates/tc2/src/hallazgos/prompt.rs
- crates/tc2/src/i18n/catalogo/hallazgos.rs
- crates/tc2/tests/hallazgos.rs
- xtask/src/workflows.rs

## Commits a revisar (git log develop..HEAD)

````
213478ee chore(TASK-178): autorrevision
d83b47e9 test(TASK-178): merge-base del head y la opcion --head por la CLI
6e0791fa feat(TASK-178): candidatos 4D del head del PR en el prompt del revisor IA
286a5457 chore(TASK-178): tarea en curso
````

## Diff de tu dominio (7 fichero(s) de 10; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/git/diff.rs b/crates/tc2/src/git/diff.rs
index 7393de21..5662a31d 100644
--- a/crates/tc2/src/git/diff.rs
+++ b/crates/tc2/src/git/diff.rs
@@ -75,55 +75,57 @@ pub fn numstat(git: &Git, dir: &Path, op: &str, desde: &[&str]) -> Paso<Vec<(Str
     Ok(v)
 }
 
-/// El `merge-base` de `HEAD` con `base` y el diff sin contexto desde el
-/// hasta el worktree (`-U0`, sin renombrados: un fichero movido sale entero
-/// nuevo), para los candidatos 4D de `tc2 hallazgos candidatos` (TASK-170c).
-pub(crate) fn texto_de_rama(git: &Git, dir: &Path, op: &str, base: &str) -> Paso<(String, String)> {
-    let desde = exigir(git, dir, op, Subcomando::MergeBase, &["HEAD", base])?;
+/// El `merge-base` de `HEAD` (o de `hasta`) con `base` y el diff sin
+/// contexto desde el hasta el worktree, o hasta el commit `hasta` sin
+/// checkout (`-U0`, sin renombrados: un fichero movido sale entero nuevo),
+/// para los candidatos 4D de `tc2 hallazgos candidatos` (TASK-170c; el
+/// `hasta` es el head del PR en el revisor IA de CI, TASK-178).
+pub(crate) fn texto_de_rama(
+    git: &Git,
+    dir: &Path,
+    op: &str,
+    base: &str,
+    hasta: Option<&str>,
+) -> Paso<(String, String)> {
+    let cabeza = hasta.unwrap_or("HEAD");
+    let desde = exigir(git, dir, op, Subcomando::MergeBase, &[cabeza, base])?;
     let desde = desde.trim().to_owned();
-    let diff = exigir(
-        git,
-        dir,
-        op,
-        Subcomando::Diff,
-        // Prefijos fijos: con `diff.mnemonicPrefix` o `diff.noprefix` la
-        // ruta saldria como `w/...` o sin quitar (IMP-2 de la ronda 1).
-        &[
-            "-U0",
-            "--no-color",
-            "--no-ext-diff",
-            "--no-renames",
-            "--src-prefix=a/",
-            "--dst-prefix=b/",
-            &desde,
-        ],
-    )?;
+    // Prefijos fijos: con `diff.mnemonicPrefix` o `diff.noprefix` la ruta
+    // saldria como `w/...` o sin quitar (IMP-2 de la ronda 1).
+    let mut args = vec![
+        "-U0",
+        "--no-color",
+        "--no-ext-diff",
+        "--no-renames",
+        "--src-prefix=a/",
+        "--dst-prefix=b/",
+        &desde,
+    ];
+    args.extend(hasta);
+    let diff = exigir(git, dir, op, Subcomando::Diff, &args)?;
     Ok((desde, diff))
 }
 
-/// Los renombrados `(vieja, nueva)` desde `desde` hasta el worktree, con la
-/// deteccion de renombrados de git (`-M`), para no tomar un fichero movido
-/// por copia de su ruta vieja (TASK-170c).
+/// Los renombrados `(vieja, nueva)` desde `desde` hasta el worktree (o
+/// hasta el commit `hasta`), con la deteccion de renombrados de git (`-M`),
+/// para no tomar un fichero movido por copia de su ruta vieja (TASK-170c).
 pub(crate) fn renombres(
     git: &Git,
     dir: &Path,
     op: &str,
     desde: &str,
+    hasta: Option<&str>,
 ) -> Paso<BTreeSet<(String, String)>> {
-    let s = exigir(
-        git,
-        dir,
-        op,
-        Subcomando::Diff,
-        &[
-            "--name-status",
-            "-z",
-            "-M",
-            "--no-color",
-            "--no-ext-diff",
-            desde,
-        ],
-    )?;
+    let mut args = vec![
+        "--name-status",
+        "-z",
+        "-M",
+        "--no-color",
+        "--no-ext-diff",
+        desde,
+    ];
+    args.extend(hasta);
+    let s = exigir(git, dir, op, Subcomando::Diff, &args)?;
     // Con -z: `<estado>\0<ruta>\0`, y en un renombrado `R<n>\0<vieja>\0<nueva>\0`.
     let mut v = BTreeSet::new();
     let mut campos = s.split('\0');
diff --git a/crates/tc2/src/hallazgos/mod.rs b/crates/tc2/src/hallazgos/mod.rs
index 2e1183cb..7339fc0d 100644
--- a/crates/tc2/src/hallazgos/mod.rs
+++ b/crates/tc2/src/hallazgos/mod.rs
@@ -2421,6 +2421,7 @@ mod tests {
             skill: None,
             seccion: None,
             abiertos: None,
+            candidatos: None,
             diff: "d",
             bytes: 1,
             tope: 1,
diff --git a/crates/tc2/src/hallazgos/orden.rs b/crates/tc2/src/hallazgos/orden.rs
index 20400354..f9e136a8 100644
--- a/crates/tc2/src/hallazgos/orden.rs
+++ b/crates/tc2/src/hallazgos/orden.rs
@@ -756,17 +756,32 @@ fn auditorias(a: &[String]) -> Result<Informe, Informe> {
 
 // --- Candidatos 4D (TASK-170c) -------------------------------------------------
 
-/// `candidatos --base <ref>`: los candidatos de duplicacion de la rama
-/// frente a `base` ([`candidatos_en`]). Solo un error de argumentos da `uso`.
+/// `candidatos --base <ref> [--head <ref>]`: los candidatos de duplicacion
+/// de la rama (del worktree, o del commit `--head` sin checkout: el head del
+/// PR en el revisor IA de CI, TASK-178) frente a `base` ([`candidatos_en`]).
+/// Solo un error de argumentos da `uso`.
 fn candidatos(a: &[String], json: bool, idioma: Idioma) -> Salida {
-    let base = opciones(a, &["--base"], &[]).and_then(|o| match o.una("--base") {
-        None => Err(uso("sin-base")),
-        Some(b) if !es_ref(&b) => Err(uso("base-invalida")),
-        Some(b) => Ok(b),
+    let refs = opciones(a, &["--base", "--head"], &[]).and_then(|o| {
+        let base = match o.una("--base") {
+            None => return Err(uso("sin-base")),
+            Some(b) if !es_ref(&b) => return Err(uso("base-invalida")),
+            Some(b) => b,
+        };
+        match o.una("--head") {
+            Some(h) if !es_ref(&h) => Err(uso("head-invalida")),
+            h => Ok((base, h)),
+        }
     });
-    let r = base.and_then(|b| Ok((b, carpeta_actual()?)));
+    let r = refs.and_then(|(b, h)| Ok((b, h, carpeta_actual()?)));
     match r {
-        Ok((base, dir)) => candidatos_en(&crate::git::Git::nuevo(), &dir, &base, json, idioma),
+        Ok((base, head, dir)) => candidatos_en(
+            &crate::git::Git::nuevo(),
+            &dir,
+            &base,
+            head.as_deref(),
+            json,
+            idioma,
+        ),
         Err(i) => i.salida_en(json, idioma),
     }
 }
@@ -779,11 +794,12 @@ fn candidatos_en(
     g: &crate::git::Git,
     dir: &Path,
     base: &str,
+    head: Option<&str>,
     json: bool,
     idioma: Idioma,
 ) -> Salida {
     use crate::regla4d::duplicacion::{TOPE, markdown};
-    let lista = match leer_candidatos(g, dir, base) {
+    let lista = match leer_candidatos(g, dir, base, head) {
         Ok(l) => l,
         Err(aviso) => {
             return Informe::nuevo(NOMBRE, Resultado::Ok)
@@ -814,10 +830,12 @@ fn leer_candidatos(
     g: &crate::git::Git,
     dir: &Path,
     base: &str,
+    head: Option<&str>,
 ) -> Result<Vec<crate::regla4d::duplicacion::Candidato>, &'static str> {
     use crate::git::estado::{leer_blobs, listar_arbol_hasta};
     use crate::regla4d::duplicacion::{TOPE_BLOB, candidatos, fuera};
-    let (desde, texto) = crate::git::texto_de_rama(g, dir, NOMBRE, base).map_err(|_| "sin-diff")?;
+    let (desde, texto) =
+        crate::git::texto_de_rama(g, dir, NOMBRE, base, head).map_err(|_| "sin-diff")?;
     // El tope se mira en el arbol, antes de leer: un binario grande de la
     // base no llega a memoria (IMP-1 de la ronda 1).
     let mut rutas =
@@ -834,7 +852,7 @@ fn leer_candidatos(
     // Un fichero movido no es copia de su ruta vieja: se descarta solo ese
     // par (MEN-1 de la ronda 1); la ruta vieja sigue en el corpus para las
     // copias reales de lo movido (IMP-3 de la ronda 2).
-    let movidos = crate::git::renombres(g, dir, NOMBRE, &desde).map_err(|_| "sin-diff")?;
+    let movidos = crate::git::renombres(g, dir, NOMBRE, &desde, head).map_err(|_| "sin-diff")?;
     Ok(lista
         .into_iter()
         .filter_map(|mut c| {
@@ -912,6 +930,7 @@ fn prompt(a: &[String]) -> Result<Informe, Informe> {
             "--skill",
             "--seccion",
             "--abiertos",
+            "--candidatos",
             "--diff",
             "--salida",
             "--revisora",
@@ -928,6 +947,7 @@ fn prompt(a: &[String]) -> Result<Informe, Informe> {
     };
     let (bytes, tope) = (numero("--bytes")?, numero("--tope")?);
     let (skill, seccion, abiertos) = (o.ruta("--skill"), o.ruta("--seccion"), o.ruta("--abiertos"));
+    let candidatos = o.ruta("--candidatos");
     let (Some(revisora), Some(contexto), Some(diff), Some(bytes), Some(tope), Some(salida)) = (
         o.una("--revisora"),
         o.ruta("--contexto"),
@@ -944,6 +964,7 @@ fn prompt(a: &[String]) -> Result<Informe, Informe> {
     let skill = opcional(&skill, TOPE_SKILL)?;
     let seccion = opcional(&seccion, TOPE_JSON)?;
     let abiertos = opcional(&abiertos, TOPE_JSON)?;
+    let candidatos = opcional(&candidatos, TOPE_JSON)?;
     let diff = leer_entrada(&diff, TOPE_DIFF)?;
     let partes = super::prompt::Partes {
         revisora: &revisora,
@@ -951,6 +972,7 @@ fn prompt(a: &[String]) -> Result<Informe, Informe> {
         skill: skill.as_deref(),
         seccion: seccion.as_deref(),
         abiertos: abiertos.as_deref(),
+        candidatos: candidatos.as_deref(),
         diff: &diff,
         bytes,
         tope,
@@ -963,7 +985,11 @@ fn prompt(a: &[String]) -> Result<Informe, Informe> {
         .con("revisora", revisora.as_str())
         .con("bytes", texto.len().to_string())
         .con("cortado", si(partes.cortado()))
-        .con("abiertos", si(partes.abiertos.is_some())))
+        .con("abiertos", si(partes.abiertos.is_some()))
+        .con(
+            "candidatos",
+            si(texto.contains("\n## Candidatos 4D de la rama\n")),
+        ))
 }
 
 #[cfg(test)]
@@ -1034,7 +1060,7 @@ mod tests {
     fn candidatos_de_la_rama_salen_en_markdown() -> R<()> {
         let (raiz, r) = repo_con_copias("hallazgos-candidatos")?;
         let g = Git::nuevo().con_entorno(entorno(&raiz));
-        let s = super::candidatos_en(&g, &r, "develop", false, Idioma::Es);
+        let s = super::candidatos_en(&g, &r, "develop", None, false, Idioma::Es);
         assert_eq!(s.codigo, 0, "{}", s.stderr);
         assert!(s.stdout.starts_with("## Candidatos 4D\n"), "{}", s.stdout);
         let vinetas: Vec<&str> = s.stdout.lines().filter(|l| l.starts_with("- ")).collect();
@@ -1061,7 +1087,7 @@ mod tests {
         std::fs::create_dir_all(r.join("src/nuevo"))?;
         sh(&raiz, &r, &["mv", "scripts/b.sh", "src/nuevo/b.sh"])?;
         let g = Git::nuevo().con_entorno(entorno(&raiz));
-        let s = super::candidatos_en(&g, &r, "develop", false, Idioma::Es);
+        let s = super::candidatos_en(&g, &r, "develop", None, false, Idioma::Es);
         assert_eq!(s.codigo, 0, "{}", s.stderr);
         let vinetas: Vec<&str> = s.stdout.lines().filter(|l| l.starts_with("- ")).collect();
         assert_eq!(
@@ -1076,13 +1102,92 @@ mod tests {
         Ok(())
     }
 
+    /// TASK-178: con `--head`, los candidatos son los de ese commit y no los
+    /// del worktree (el revisor IA de CI no hace checkout del PR). El
+    /// fichero movido en ese commit tampoco sale como copia de su ruta vieja.
+    #[test]
+    fn candidatos_del_head_sin_checkout() -> R<()> {
+        let (raiz, r) = repo_con_copias("hallazgos-candidatos-head")?;
+        std::fs::create_dir_all(r.join("src/nuevo"))?;
+        sh(&raiz, &r, &["mv", "scripts/b.sh", "src/nuevo/b.sh"])?;
+        sh(&raiz, &r, &["commit", "-q", "-m", "mueve"])?;
+        let head = sh(&raiz, &r, &["rev-parse", "HEAD"])?;
+        // El worktree, en una rama sin historia comun con `develop`: el
+        // merge-base sale de `--head`, no de `HEAD`.
+        sh(&raiz, &r, &["checkout", "-q", "--orphan", "suelta"])?;
+        sh(&raiz, &r, &["rm", "-rq", "--cached", "."])?;
+        sh(
+            &raiz,
+            &r,
+            &["commit", "-q", "--allow-empty", "-m", "suelta"],
+        )?;
+        let g = Git::nuevo().con_entorno(entorno(&raiz));
+        let s = super::candidatos_en(&g, &r, "develop", None, false, Idioma::Es);
+        assert!(!s.stdout.contains("## Candidatos 4D"), "{}", s.stdout);
+        let s = super::candidatos_en(&g, &r, "develop", Some(head.trim()), false, Idioma::Es);
+        assert_eq!(s.codigo, 0, "{}", s.stderr);
+        let vinetas: Vec<&str> = s.stdout.lines().filter(|l| l.starts_with("- ")).collect();
+        assert_eq!(
+            vinetas,
+            [
+                "- `scripts/d.sh:2` ~ `scripts/b.sh:2`",
+                "- `src/c.rs:3` ~ `src/a.rs:3`"
+            ],
+            "{}",
+            s.stdout
+        );
+        Ok(())
+    }
+
+    /// TASK-178: `prompt --candidatos` pone la seccion y `candidatos=si`;
+    /// sin la opcion, o con un fichero vacio (sin candidatos o con fallo de
+    /// git en el workflow), el prompt sale igual con `candidatos=no`.
+    #[test]
+    fn prompt_con_y_sin_candidatos() -> R<()> {
+        let d = carpeta("hallazgos-prompt-candidatos")?;
+        let f = |n: &str, t: &str| -> R<String> {
+            let p = d.join(n);
+            std::fs::write(&p, t)?;
+            Ok(p.to_str().ok_or("ruta no UTF-8")?.to_owned())
+        };
+        let (ctx, diff, vacio) = (f("ctx.txt", "c")?, f("diff.txt", "d")?, f("vacio.md", "")?);
+        let cand = f("cand.md", "## Candidatos 4D\n\n- `a.rs:1` ~ `b.rs:1`\n")?;
+        let salida = d.join("p.md").to_str().ok_or("ruta no UTF-8")?.to_owned();
+        for (extra, si) in [(Some(&cand), "si"), (Some(&vacio), "no"), (None, "no")] {
+            let mut a: Vec<String> = [
+                "--revisora",
+                "r",
+                "--contexto",
+                &ctx,
+                "--diff",
+                &diff,
+                "--bytes",
+                "1",
+                "--tope",
+                "9",
+                "--salida",
+                &salida,
+            ]
+            .map(String::from)
+            .to_vec();
+            if let Some(c) = extra {
+                a.extend(["--candidatos".to_owned(), c.clone()]);
+            }
+            let i = super::prompt(&a).map_err(|i| format!("{i:?}"))?;
+            assert_eq!(i.valor("candidatos"), Some(si), "{extra:?}");
+            let p = std::fs::read_to_string(&salida)?;
+            assert_eq!(p.contains("`a.rs:1` ~ `b.rs:1`"), si == "si", "{p}");
+        }
+        Ok(())
+    }
+
     /// C4: con una `--base` que no existe, git falla y la orden sale `ok`
     /// con codigo 0, `candidatos=0` y el aviso.
     #[test]
     fn candidatos_con_base_inexistente_no_falla() -> R<()> {
         let (raiz, r) = repo_con_copias("hallazgos-candidatos-sin-base")?;
         let g = Git::nuevo().con_entorno(entorno(&raiz));
-        let s = super::candidatos_en(&g, &r, "no-existe", false, Idioma::Es);
+        let s = super::candidatos_en(&g, &r, "no-existe", None, false, Idioma::Es);
         assert_eq!(
             (s.codigo, s.stdout.as_str()),
             (0, "hallazgos ok candidatos=0 aviso=sin-diff\n"),
diff --git a/crates/tc2/src/hallazgos/prompt.rs b/crates/tc2/src/hallazgos/prompt.rs
index daba712b..0fd59e2d 100644
--- a/crates/tc2/src/hallazgos/prompt.rs
+++ b/crates/tc2/src/hallazgos/prompt.rs
@@ -32,6 +32,9 @@ pub struct Partes<'a> {
     /// Abiertos de la ronda anterior (`tc2 hallazgos abiertos`), en una
     /// ronda incremental.
     pub abiertos: Option<&'a str>,
+    /// Seccion Candidatos 4D de la rama (`tc2 hallazgos candidatos --head`),
+    /// si hay candidatos (TASK-178).
+    pub candidatos: Option<&'a str>,
     /// El diff de sus rutas, ya cortado al tope.
     pub diff: &'a str,
     /// Bytes del diff entero, antes de cortarlo.
@@ -107,6 +110,17 @@ Estos hallazgos siguen abiertos; cierra solo los que el diff arregla (ver «Lo q
             abiertos,
         ));
     }
+    if let Some(candidatos) = p.candidatos.filter(|c| !c.trim().is_empty()) {
+        s.push_str("\n## Candidatos 4D de la rama\n\n");
+        s.push_str(
+            "Posibles duplicaciones del PR que encontro `tc2 hallazgos candidatos` (Regla 4D): lineas nuevas que ya estaban en otro fichero de la base. \
+Comprueba en el diff si son duplicacion real antes de anotarlas.\n\n",
+        );
+        s.push_str(&dato::bloque(
+            "Candidatos 4D (rutas y lineas del PR)",
+            candidatos,
+        ));
+    }
     s.push_str("\n## Diff de las rutas de esta revisora\n\n");
     s.push_str(&dato::bloque("Diff del PR", p.diff));
     if p.cortado() {
@@ -133,11 +147,15 @@ mod tests {
             skill: Some(hostil),
             seccion: Some(hostil),
             abiertos: Some(hostil),
+            candidatos: Some(hostil),
             diff: hostil,
             bytes: 10,
             tope: 5,
         };
         let s = componer(&p);
+        // TASK-178: los candidatos, cercados, antes del diff.
+        let c = s.find("## Candidatos 4D de la rama").unwrap_or(usize::MAX);
+        assert!(c < s.find("## Diff de las rutas").unwrap_or(0), "{s}");
         assert!(s.starts_with("Eres la revisora taskcode-plugin:rust-wasm-reviewer de TaskCode"));
         assert!(s.contains("AVISO: el diff ocupa 10 bytes y se ha cortado en 5"));
         assert!(s.ends_with(&format!(
@@ -149,6 +167,7 @@ mod tests {
             skill: None,
             seccion: None,
             abiertos: None,
+            candidatos: Some("  \n"),
             bytes: 1,
             tope: 5,
             ..p
@@ -156,6 +175,12 @@ mod tests {
         assert!(s.contains("(SKILL.md no disponible"));
         assert!(s.contains("No hay informe legible"));
         assert!(!s.contains("## Hallazgos abiertos") && !s.contains("AVISO"));
+        assert!(!s.contains("## Candidatos 4D"));
+        let sin = componer(&Partes {
+            candidatos: None,
+            ..p
+        });
+        assert!(!sin.contains("## Candidatos 4D"));
         // El SKILL.md se corta sin partir un caracter.
         assert_eq!(cortar("añb", 2), "a");
         assert_eq!(cortar("abc", 9), "abc");
diff --git a/crates/tc2/src/i18n/catalogo/hallazgos.rs b/crates/tc2/src/i18n/catalogo/hallazgos.rs
index bd0668a7..e064c8c0 100644
--- a/crates/tc2/src/i18n/catalogo/hallazgos.rs
+++ b/crates/tc2/src/i18n/catalogo/hallazgos.rs
@@ -2,8 +2,8 @@
 
 crate::i18n::textos! {
     USO_HALLAZGOS {
-        es: "uso: hallazgos [--json] validar --respuesta <fichero> --diff <fichero> --revisora <id> [--informe <informe.json>] [--abiertos <abiertos.json>] [--salida <salida.json>] [--resumen <salida.md>] [--prosa <salida.md>] | hallazgos [--json] veredicto --salida <carpeta> [--hallazgos <salida-de-validar.json>]... [--extra <lineas.txt>] [--ronda <ronda.json>] | hallazgos [--json] anterior --check-runs <json>... [--origen <app-id>] | hallazgos [--json] ronda --check-runs <json>... [--anotaciones <json>]... --rutas <fichero-nul> [--tarea TASK-NNN] [--origen <app-id>] --salida <carpeta> | hallazgos [--json] abiertos --ronda <ronda.json> --detalle <detalle.json> --salida <carpeta> | hallazgos [--json] desde --anterior <sha> --head <sha> --base <ref> | hallazgos [--json] prompt --revisora <id> --contexto <fichero> [--skill <SKILL.md>] [--seccion <seccion.md>] [--abiertos <abiertos.md>] --diff <fichero> --bytes <n> --tope <n> --salida <prompt.md> | hallazgos [--json] candidatos --base <ref> | hallazgos [--json] auditorias --anterior <auditoria.md> --nueva <auditoria.md> | hallazgos [--json] instrucciones",
-        en: "usage: hallazgos [--json] validar --respuesta <file> --diff <file> --revisora <id> [--informe <report.json>] [--abiertos <open.json>] [--salida <output.json>] [--resumen <output.md>] [--prosa <output.md>] | hallazgos [--json] veredicto --salida <folder> [--hallazgos <validar-output.json>]... [--extra <lines.txt>] [--ronda <ronda.json>] | hallazgos [--json] anterior --check-runs <json>... [--origen <app-id>] | hallazgos [--json] ronda --check-runs <json>... [--anotaciones <json>]... --rutas <nul-file> [--tarea TASK-NNN] [--origen <app-id>] --salida <folder> | hallazgos [--json] abiertos --ronda <ronda.json> --detalle <detail.json> --salida <folder> | hallazgos [--json] desde --anterior <sha> --head <sha> --base <ref> | hallazgos [--json] prompt --revisora <id> --contexto <file> [--skill <SKILL.md>] [--seccion <section.md>] [--abiertos <open.md>] --diff <file> --bytes <n> --tope <n> --salida <prompt.md> | hallazgos [--json] candidatos --base <ref> | hallazgos [--json] auditorias --anterior <audit.md> --nueva <audit.md> | hallazgos [--json] instrucciones",
+        es: "uso: hallazgos [--json] validar --respuesta <fichero> --diff <fichero> --revisora <id> [--informe <informe.json>] [--abiertos <abiertos.json>] [--salida <salida.json>] [--resumen <salida.md>] [--prosa <salida.md>] | hallazgos [--json] veredicto --salida <carpeta> [--hallazgos <salida-de-validar.json>]... [--extra <lineas.txt>] [--ronda <ronda.json>] | hallazgos [--json] anterior --check-runs <json>... [--origen <app-id>] | hallazgos [--json] ronda --check-runs <json>... [--anotaciones <json>]... --rutas <fichero-nul> [--tarea TASK-NNN] [--origen <app-id>] --salida <carpeta> | hallazgos [--json] abiertos --ronda <ronda.json> --detalle <detalle.json> --salida <carpeta> | hallazgos [--json] desde --anterior <sha> --head <sha> --base <ref> | hallazgos [--json] prompt --revisora <id> --contexto <fichero> [--skill <SKILL.md>] [--seccion <seccion.md>] [--abiertos <abiertos.md>] [--candidatos <candidatos.md>] --diff <fichero> --bytes <n> --tope <n> --salida <prompt.md> | hallazgos [--json] candidatos --base <ref> [--head <ref>] | hallazgos [--json] auditorias --anterior <auditoria.md> --nueva <auditoria.md> | hallazgos [--json] instrucciones",
+        en: "usage: hallazgos [--json] validar --respuesta <file> --diff <file> --revisora <id> [--informe <report.json>] [--abiertos <open.json>] [--salida <output.json>] [--resumen <output.md>] [--prosa <output.md>] | hallazgos [--json] veredicto --salida <folder> [--hallazgos <validar-output.json>]... [--extra <lines.txt>] [--ronda <ronda.json>] | hallazgos [--json] anterior --check-runs <json>... [--origen <app-id>] | hallazgos [--json] ronda --check-runs <json>... [--anotaciones <json>]... --rutas <nul-file> [--tarea TASK-NNN] [--origen <app-id>] --salida <folder> | hallazgos [--json] abiertos --ronda <ronda.json> --detalle <detail.json> --salida <folder> | hallazgos [--json] desde --anterior <sha> --head <sha> --base <ref> | hallazgos [--json] prompt --revisora <id> --contexto <file> [--skill <SKILL.md>] [--seccion <section.md>] [--abiertos <open.md>] [--candidatos <candidates.md>] --diff <file> --bytes <n> --tope <n> --salida <prompt.md> | hallazgos [--json] candidatos --base <ref> [--head <ref>] | hallazgos [--json] auditorias --anterior <audit.md> --nueva <audit.md> | hallazgos [--json] instrucciones",
     }
     QUE_HALLAZGOS {
         es: "Herramientas de la revision por pares: valida, agrupa y resume hallazgos.",
diff --git a/xtask/src/workflows.rs b/xtask/src/workflows.rs
index 5e3929be..85019387 100644
--- a/xtask/src/workflows.rs
+++ b/xtask/src/workflows.rs
@@ -2370,6 +2370,16 @@ fn rondas_en_el_workflow(texto: &str) -> Result<(), String> {
             "-f check_name=revision-ia -f filter=all ",
             "preparar no pide filter=all",
         ),
+        // TASK-178: los candidatos 4D del head del PR, sin checkout, y al
+        // prompt de cada revisora.
+        (
+            "tc2 hallazgos candidatos --base \"origin/$BASE\" --head \"$HEAD_SHA\"",
+            "preparar no saca los candidatos 4D del head",
+        ),
+        (
+            "\"${partes[@]}\" \"${candidatos[@]}\"",
+            "el prompt no recibe los candidatos 4D",
+        ),
     ] {
         if !preparar.contains(pieza) {
             return Err(error.to_owned());
@@ -3019,7 +3029,17 @@ fn cada_mutacion_del_revisor_da_su_error() {
             .collect()
     });
     // F6-6: una mutacion por regla de las rondas da rojo.
-    let rondas: [(&str, &str, &str); 9] = [
+    let rondas: [(&str, &str, &str); 11] = [
+        (
+            " --base \"origin/$BASE\" --head \"$HEAD_SHA\")",
+            " --base \"origin/$BASE\")",
+            "preparar no saca los candidatos 4D del head",
+        ),
+        (
+            "\"${partes[@]}\" \"${candidatos[@]}\"",
+            "\"${partes[@]}\"",
+            "el prompt no recibe los candidatos 4D",
+        ),
         (
             "linea=$(cd base && tc2 hallazgos desde ",
             "linea=$(cd base && tc2 hallazgos base ",
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-178/planificacion/brainstorm/peticion-unificador-1.md | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-178/planificacion/plan-final.md                       | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-178/tarea.md                                          | 9 ++++++++-
 3 files changed, 8 insertions(+), 1 deletion(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/hallazgos.rs"
````

````
crates/tc2/tests/hallazgos.rs | 33 +++++++++++++++++++++++++++++++++
 1 file changed, 33 insertions(+)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

