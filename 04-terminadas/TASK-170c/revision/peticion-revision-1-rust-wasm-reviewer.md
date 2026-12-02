# Peticion de revision — TASK-170c (ronda 1)

- Tarea: TASK-170c — candidatos de duplicacion deterministas en local (parte c de TASK-170)
- Rama revisada: feature/task-170-f7-5-regla-4d-preventiva-en-todo-el-cicl
- Rama base: develop
- Commit revisado (HEAD): fae8307bcbf2ad74a0b0c82d7a376b9ec7cc462f
- Fecha: 2026-12-02
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-170c (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-170c/tarea.md
- tareas/03-en-revision/TASK-170c/planificacion/
- crates/tc2/src/git/diff.rs
- crates/tc2/src/git/mod.rs
- crates/tc2/src/hallazgos/mod.rs
- crates/tc2/src/hallazgos/orden.rs
- crates/tc2/src/i18n/catalogo/hallazgos.rs
- crates/tc2/src/lib.rs
- crates/tc2/src/regla4d/duplicacion.rs
- crates/tc2/src/regla4d/mod.rs

## Commits a revisar (git log develop..HEAD)

````
fae8307b docs(TASK-170c): autorrevision 4D
0371fb4b feat(TASK-170c): candidatos de duplicacion deterministas con tc2 hallazgos candidatos
dedc410f chore(TASK-170c): tarea en curso
795e4631 merge(TASK-170c): develop en feature/task-170-f7-5-regla-4d-preventiva-en-todo-el-cicl para seguir con la parte
````

## Diff de tu dominio (8 fichero(s) de 8; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/git/diff.rs b/crates/tc2/src/git/diff.rs
index 5952d4dc..f6a2215a 100644
--- a/crates/tc2/src/git/diff.rs
+++ b/crates/tc2/src/git/diff.rs
@@ -44,6 +44,22 @@ pub fn ficheros_de_rama(
         .collect())
 }
 
+/// El `merge-base` de `HEAD` con `base` y el diff sin contexto desde el
+/// hasta el worktree (`-U0`, sin renombrados: un fichero movido sale entero
+/// nuevo), para los candidatos 4D de `tc2 hallazgos candidatos` (TASK-170c).
+pub(crate) fn texto_de_rama(git: &Git, dir: &Path, op: &str, base: &str) -> Paso<(String, String)> {
+    let desde = exigir(git, dir, op, Subcomando::MergeBase, &["HEAD", base])?;
+    let desde = desde.trim().to_owned();
+    let diff = exigir(
+        git,
+        dir,
+        op,
+        Subcomando::Diff,
+        &["-U0", "--no-color", "--no-ext-diff", "--no-renames", &desde],
+    )?;
+    Ok((desde, diff))
+}
+
 fn diff_paso(git: &Git, dir: &Path, base: &str) -> Paso<Informe> {
     const OP: &str = "diff-tarea";
     if rama_actual(git, dir, OP)?.is_none() {
diff --git a/crates/tc2/src/git/mod.rs b/crates/tc2/src/git/mod.rs
index 5a929629..27af690b 100644
--- a/crates/tc2/src/git/mod.rs
+++ b/crates/tc2/src/git/mod.rs
@@ -22,6 +22,7 @@ pub(crate) mod remoto;
 mod tag;
 mod worktree;
 
+pub(crate) use diff::texto_de_rama;
 pub use diff::{diff_tarea, ficheros_de_rama};
 pub use estado::{Cambio, Sello};
 pub use guardar::{
diff --git a/crates/tc2/src/hallazgos/mod.rs b/crates/tc2/src/hallazgos/mod.rs
index 2744a536..2e1183cb 100644
--- a/crates/tc2/src/hallazgos/mod.rs
+++ b/crates/tc2/src/hallazgos/mod.rs
@@ -587,6 +587,11 @@ impl Diff {
             .and_then(|m| m.get(&n))
             .map(String::as_str)
     }
+
+    /// Los ficheros del lado nuevo con sus lineas, en orden de ruta.
+    pub fn ficheros(&self) -> impl Iterator<Item = (&str, &BTreeMap<u32, String>)> {
+        self.lineas.iter().map(|(f, l)| (f.as_str(), l))
+    }
 }
 
 /// La ruta de una linea `+++ `: sin el tabulador final que git pone a las
diff --git a/crates/tc2/src/hallazgos/orden.rs b/crates/tc2/src/hallazgos/orden.rs
index ae3bc70e..6c85a53c 100644
--- a/crates/tc2/src/hallazgos/orden.rs
+++ b/crates/tc2/src/hallazgos/orden.rs
@@ -57,6 +57,14 @@
 //!   escribe el prompt de la revisora ([`super::prompt::componer`]); el
 //!   workflow ya no lo arma. Linea: `hallazgos ok revisora=<id> bytes=<n>
 //!   cortado=<si|no> abiertos=<si|no>`.
+//!
+//! TASK-170c (Candidatos 4D): `candidatos --base <ref>` compara el diff de
+//! la rama desde su `merge-base` con `<ref>` contra el arbol de ese
+//! `merge-base` ([`crate::regla4d::duplicacion`]). Sin `--json` escribe la
+//! seccion `## Candidatos 4D` en Markdown (o `hallazgos ok total=0 ...` si no
+//! hay); con `--json`, `total`, `mostrados` y la lista `candidatos`. Son
+//! pistas: un fallo de git sale `hallazgos ok candidatos=0 aviso=<motivo>`
+//! con codigo 0.
 
 use std::collections::BTreeMap;
 use std::path::{Path, PathBuf};
@@ -246,6 +254,7 @@ pub fn orden(a: &[String], json: bool, idioma: Idioma) -> Salida {
             }
         }
         [s, ..] if s == "instrucciones" => uso("argumentos-de-mas").salida_en(json, idioma),
+        [s, resto @ ..] if s == "candidatos" => candidatos(resto, json, idioma),
         [] => uso("sin-suborden").salida_en(json, idioma),
         [s, resto @ ..] => match SUBORDENES.iter().find(|(n, _)| n == s) {
             Some((_, f)) => match f(resto) {
@@ -703,6 +712,82 @@ fn desde(a: &[String]) -> Result<Informe, Informe> {
         .con("motivo", motivo))
 }
 
+// --- Candidatos 4D (TASK-170c) -------------------------------------------------
+
+/// `candidatos --base <ref>`: los candidatos de duplicacion de la rama
+/// frente a `base` ([`candidatos_en`]). Solo un error de argumentos da `uso`.
+fn candidatos(a: &[String], json: bool, idioma: Idioma) -> Salida {
+    let base = opciones(a, &["--base"], &[]).and_then(|o| match o.una("--base") {
+        None => Err(uso("sin-base")),
+        Some(b) if !es_ref(&b) => Err(uso("base-invalida")),
+        Some(b) => Ok(b),
+    });
+    let r = base.and_then(|b| Ok((b, carpeta_actual()?)));
+    match r {
+        Ok((base, dir)) => candidatos_en(&crate::git::Git::nuevo(), &dir, &base, json, idioma),
+        Err(i) => i.salida_en(json, idioma),
+    }
+}
+
+/// Los candidatos de `dir` frente a `base`: sin `--json`, la seccion
+/// Markdown (o la linea si no hay ninguno); con `--json`, `total`,
+/// `mostrados` y la lista `candidatos`. Un fallo de git no hace fallar la
+/// orden: `hallazgos ok candidatos=0 aviso=<motivo>`, codigo 0.
+fn candidatos_en(
+    g: &crate::git::Git,
+    dir: &Path,
+    base: &str,
+    json: bool,
+    idioma: Idioma,
+) -> Salida {
+    use crate::regla4d::duplicacion::{TOPE, markdown};
+    let lista = match leer_candidatos(g, dir, base) {
+        Ok(l) => l,
+        Err(aviso) => {
+            return Informe::nuevo(NOMBRE, Resultado::Ok)
+                .con("candidatos", "0")
+                .con("aviso", aviso)
+                .salida_en(json, idioma);
+        }
+    };
+    if !json && !lista.is_empty() {
+        return Salida {
+            codigo: 0,
+            stdout: markdown(&lista, TOPE),
+            stderr: String::new(),
+        };
+    }
+    let mostrados: Vec<String> = lista.iter().take(TOPE).map(|c| c.texto()).collect();
+    Informe::nuevo(NOMBRE, Resultado::Ok)
+        .con("total", lista.len().to_string())
+        .con("mostrados", mostrados.len().to_string())
+        .con_lista("candidatos", mostrados)
+        .salida_en(json, idioma)
+}
+
+/// El diff desde el `merge-base` con `base` frente al arbol de ese
+/// `merge-base` (sin `tareas/`), leido con un `ls-tree` y un `cat-file
+/// --batch`; el `Err` es el motivo del aviso.
+fn leer_candidatos(
+    g: &crate::git::Git,
+    dir: &Path,
+    base: &str,
+) -> Result<Vec<crate::regla4d::duplicacion::Candidato>, &'static str> {
+    use crate::git::estado::{leer_blobs, listar_arbol};
+    use crate::regla4d::duplicacion::{candidatos, fuera};
+    let (desde, texto) = crate::git::texto_de_rama(g, dir, NOMBRE, base).map_err(|_| "sin-diff")?;
+    let mut rutas = listar_arbol(g, dir, NOMBRE, &desde).map_err(|_| "sin-arbol")?;
+    rutas.retain(|r| !fuera(r));
+    let refs: Vec<&str> = rutas.iter().map(String::as_str).collect();
+    let blobs = leer_blobs(g, dir, NOMBRE, &desde, &refs).map_err(|_| "sin-blobs")?;
+    let corpus: Vec<(String, String)> = rutas
+        .into_iter()
+        .zip(blobs)
+        .filter_map(|(r, b)| b.map(|b| (r, b)))
+        .collect();
+    Ok(candidatos(super::Diff::leer(&texto).ficheros(), &corpus))
+}
+
 /// Una `ronda.json` del contrato vigente.
 fn leer_decision(p: &Path) -> Result<super::ronda::Decision, Informe> {
     let d: super::ronda::Decision = leer_json(p, "una ronda.json de tc2 hallazgos ronda")?;
@@ -828,6 +913,8 @@ fn prompt(a: &[String]) -> Result<Informe, Informe> {
 #[allow(clippy::panic, clippy::expect_used)]
 mod tests {
     use super::super::Dictamen;
+    use crate::git::Git;
+    use crate::git::prueba::{Carpeta, R, aislar, carpeta, entorno, sh};
     use crate::i18n::Idioma;
 
     /// 4D-97: cada suborden de la tabla despacha a la suya. Con unos
@@ -861,6 +948,66 @@ mod tests {
         }
     }
 
+    /// Repo con `src/a.rs` y `scripts/b.sh` en `develop` y una rama `feat`
+    /// que los copia en `src/c.rs` y `scripts/d.sh`; da la raiz y el repo.
+    fn repo_con_copias(nombre: &str) -> R<(Carpeta, std::path::PathBuf)> {
+        use crate::regla4d::duplicacion::ejemplo::{A_RS, B_SH, C_RS, D_SH};
+        let raiz = carpeta(nombre)?;
+        aislar(&raiz)?;
+        let r = raiz.join("repo");
+        std::fs::create_dir_all(r.join("src"))?;
+        std::fs::create_dir_all(r.join("scripts"))?;
+        sh(&raiz, &r, &["init", "-q"])?;
+        std::fs::write(r.join("src/a.rs"), A_RS)?;
+        std::fs::write(r.join("scripts/b.sh"), B_SH)?;
+        sh(&raiz, &r, &["add", "-A"])?;
+        sh(&raiz, &r, &["commit", "-q", "-m", "base"])?;
+        sh(&raiz, &r, &["checkout", "-q", "-b", "feat"])?;
+        std::fs::write(r.join("src/c.rs"), C_RS)?;
+        std::fs::write(r.join("scripts/d.sh"), D_SH)?;
+        sh(&raiz, &r, &["add", "-A"])?;
+        sh(&raiz, &r, &["commit", "-q", "-m", "copias"])?;
+        Ok((raiz, r))
+    }
+
+    /// C1: `candidatos --base develop` en un repo real sale con codigo 0, la
+    /// seccion Candidatos 4D y las dos copias con la linea del original.
+    #[test]
+    fn candidatos_de_la_rama_salen_en_markdown() -> R<()> {
+        let (raiz, r) = repo_con_copias("hallazgos-candidatos")?;
+        let g = Git::nuevo().con_entorno(entorno(&raiz));
+        let s = super::candidatos_en(&g, &r, "develop", false, Idioma::Es);
+        assert_eq!(s.codigo, 0, "{}", s.stderr);
+        assert!(s.stdout.starts_with("## Candidatos 4D\n"), "{}", s.stdout);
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
+    /// C4: con una `--base` que no existe, git falla y la orden sale `ok`
+    /// con codigo 0, `candidatos=0` y el aviso.
+    #[test]
+    fn candidatos_con_base_inexistente_no_falla() -> R<()> {
+        let (raiz, r) = repo_con_copias("hallazgos-candidatos-sin-base")?;
+        let g = Git::nuevo().con_entorno(entorno(&raiz));
+        let s = super::candidatos_en(&g, &r, "no-existe", false, Idioma::Es);
+        assert_eq!(
+            (s.codigo, s.stdout.as_str()),
+            (0, "hallazgos ok candidatos=0 aviso=sin-diff\n"),
+            "{}",
+            s.stderr
+        );
+        Ok(())
+    }
+
     /// 4D-95: la linea de `veredicto` de la cabecera nombra todos los
     /// dictamenes que puede escribir (sin lista de variantes, se enumeran).
     #[test]
diff --git a/crates/tc2/src/i18n/catalogo/hallazgos.rs b/crates/tc2/src/i18n/catalogo/hallazgos.rs
index b9ea804a..d4ecd2dd 100644
--- a/crates/tc2/src/i18n/catalogo/hallazgos.rs
+++ b/crates/tc2/src/i18n/catalogo/hallazgos.rs
@@ -2,8 +2,8 @@
 
 crate::i18n::textos! {
     USO_HALLAZGOS {
-        es: "uso: hallazgos [--json] validar --respuesta <fichero> --diff <fichero> --revisora <id> [--informe <informe.json>] [--abiertos <abiertos.json>] [--salida <salida.json>] [--resumen <salida.md>] [--prosa <salida.md>] | hallazgos [--json] veredicto --salida <carpeta> [--hallazgos <salida-de-validar.json>]... [--extra <lineas.txt>] [--ronda <ronda.json>] | hallazgos [--json] anterior --check-runs <json>... [--origen <app-id>] | hallazgos [--json] ronda --check-runs <json>... [--anotaciones <json>]... --rutas <fichero-nul> [--tarea TASK-NNN] [--origen <app-id>] --salida <carpeta> | hallazgos [--json] abiertos --ronda <ronda.json> --detalle <detalle.json> --salida <carpeta> | hallazgos [--json] desde --anterior <sha> --head <sha> --base <ref> | hallazgos [--json] prompt --revisora <id> --contexto <fichero> [--skill <SKILL.md>] [--seccion <seccion.md>] [--abiertos <abiertos.md>] --diff <fichero> --bytes <n> --tope <n> --salida <prompt.md> | hallazgos [--json] instrucciones",
-        en: "usage: hallazgos [--json] validar --respuesta <file> --diff <file> --revisora <id> [--informe <report.json>] [--abiertos <open.json>] [--salida <output.json>] [--resumen <output.md>] [--prosa <output.md>] | hallazgos [--json] veredicto --salida <folder> [--hallazgos <validar-output.json>]... [--extra <lines.txt>] [--ronda <ronda.json>] | hallazgos [--json] anterior --check-runs <json>... [--origen <app-id>] | hallazgos [--json] ronda --check-runs <json>... [--anotaciones <json>]... --rutas <nul-file> [--tarea TASK-NNN] [--origen <app-id>] --salida <folder> | hallazgos [--json] abiertos --ronda <ronda.json> --detalle <detail.json> --salida <folder> | hallazgos [--json] desde --anterior <sha> --head <sha> --base <ref> | hallazgos [--json] prompt --revisora <id> --contexto <file> [--skill <SKILL.md>] [--seccion <section.md>] [--abiertos <open.md>] --diff <file> --bytes <n> --tope <n> --salida <prompt.md> | hallazgos [--json] instrucciones",
+        es: "uso: hallazgos [--json] validar --respuesta <fichero> --diff <fichero> --revisora <id> [--informe <informe.json>] [--abiertos <abiertos.json>] [--salida <salida.json>] [--resumen <salida.md>] [--prosa <salida.md>] | hallazgos [--json] veredicto --salida <carpeta> [--hallazgos <salida-de-validar.json>]... [--extra <lineas.txt>] [--ronda <ronda.json>] | hallazgos [--json] anterior --check-runs <json>... [--origen <app-id>] | hallazgos [--json] ronda --check-runs <json>... [--anotaciones <json>]... --rutas <fichero-nul> [--tarea TASK-NNN] [--origen <app-id>] --salida <carpeta> | hallazgos [--json] abiertos --ronda <ronda.json> --detalle <detalle.json> --salida <carpeta> | hallazgos [--json] desde --anterior <sha> --head <sha> --base <ref> | hallazgos [--json] prompt --revisora <id> --contexto <fichero> [--skill <SKILL.md>] [--seccion <seccion.md>] [--abiertos <abiertos.md>] --diff <fichero> --bytes <n> --tope <n> --salida <prompt.md> | hallazgos [--json] candidatos --base <ref> | hallazgos [--json] instrucciones",
+        en: "usage: hallazgos [--json] validar --respuesta <file> --diff <file> --revisora <id> [--informe <report.json>] [--abiertos <open.json>] [--salida <output.json>] [--resumen <output.md>] [--prosa <output.md>] | hallazgos [--json] veredicto --salida <folder> [--hallazgos <validar-output.json>]... [--extra <lines.txt>] [--ronda <ronda.json>] | hallazgos [--json] anterior --check-runs <json>... [--origen <app-id>] | hallazgos [--json] ronda --check-runs <json>... [--anotaciones <json>]... --rutas <nul-file> [--tarea TASK-NNN] [--origen <app-id>] --salida <folder> | hallazgos [--json] abiertos --ronda <ronda.json> --detalle <detail.json> --salida <folder> | hallazgos [--json] desde --anterior <sha> --head <sha> --base <ref> | hallazgos [--json] prompt --revisora <id> --contexto <file> [--skill <SKILL.md>] [--seccion <section.md>] [--abiertos <open.md>] --diff <file> --bytes <n> --tope <n> --salida <prompt.md> | hallazgos [--json] candidatos --base <ref> | hallazgos [--json] instrucciones",
     }
     NO_SE_LEE {
         es: "no se puede leer ni escribir {ruta}: {error}; comprueba la ruta y los permisos y vuelve a lanzar la orden",
diff --git a/crates/tc2/src/lib.rs b/crates/tc2/src/lib.rs
index ee232e19..825e064a 100644
--- a/crates/tc2/src/lib.rs
+++ b/crates/tc2/src/lib.rs
@@ -24,7 +24,8 @@
 //! (`revisoras`, revisoras y modelo de F1-15, F6-3) y [`hallazgos`]
 //! (`hallazgos`, hallazgos con evidencia, F6-4) y [`auto`] (el orquestador
 //! del modo automatico, F4-4) y [`lote`] (`lote`, F4-7) y [`metricas`]
-//! (`metricas`, F8-1). Las capas
+//! (`metricas`, F8-1) y [`regla4d`] (pistas deterministas de la Regla 4D,
+//! F7-5). Las capas
 //! que vienen entran como modulos de esta biblioteca.
 
 pub mod actualizar_cli;
@@ -62,6 +63,7 @@ pub mod plataforma;
 pub mod proceso;
 pub mod progreso;
 pub mod recursos;
+pub mod regla4d;
 pub mod release;
 pub mod revision;
 pub mod roadmap;
diff --git a/crates/tc2/src/regla4d/duplicacion.rs b/crates/tc2/src/regla4d/duplicacion.rs
new file mode 100644
index 00000000..33162c70
--- /dev/null
+++ b/crates/tc2/src/regla4d/duplicacion.rs
@@ -0,0 +1,357 @@
+//! Candidatos de duplicacion (TASK-170c): bloques de [`LINEAS`] lineas
+//! significativas del lado nuevo del diff iguales, una vez normalizados, a
+//! otros de la rama base. Son pistas, no hallazgos: quien revisa decide.
+//!
+//! Puro: no conoce git ni el formato del diff. Independiente del lenguaje:
+//! compara texto normalizado (sin sangria, espacios seguidos a uno, sin
+//! lineas vacias, sin lineas sin letras ni digitos como `}` o `);` y sin
+//! pasos `uses:` de workflow). Un bloque con menos de [`FORMAS`] formas de
+//! linea distintas (un `match` de literales, una lista de claves) no cuenta.
+//! Quedan fuera las rutas de `tareas/`, los ficheros de la base grandes o
+//! binarios y las coincidencias con el mismo fichero (codigo movido).
+
+use std::collections::{BTreeMap, BTreeSet, HashMap};
+
+/// Lineas significativas seguidas que forman un bloque.
+pub const LINEAS: usize = 6;
+
+/// Formas de linea distintas que necesita un bloque para contar.
+pub const FORMAS: usize = 4;
+
+/// Candidatos que se muestran como mucho.
+pub const TOPE: usize = 20;
+
+/// Originales que se nombran por candidato.
+pub const ORIGINALES: usize = 3;
+
+/// Bytes a partir de los que un fichero de la base no se compara.
+pub const TOPE_BLOB: usize = 512 * 1024;
+
+/// Un bloque nuevo que ya estaba en la base.
+#[derive(Debug, Clone, PartialEq, Eq)]
+pub struct Candidato {
+    /// Fichero y primera linea del bloque nuevo.
+    pub nuevo: (String, u32),
+    /// Ficheros y lineas de la base con el mismo bloque, ordenados.
+    pub originales: Vec<(String, u32)>,
+}
+
+impl Candidato {
+    /// `` `nuevo:linea` ~ `original:linea`, ... y N mas ``, como las vinetas
+    /// de Candidatos 4D de taskctl.
+    pub fn texto(&self) -> String {
+        let (ruta, linea) = &self.nuevo;
+        let nombrados: Vec<String> = self
+            .originales
+            .iter()
+            .take(ORIGINALES)
+            .map(|(r, l)| format!("`{r}:{l}`"))
+            .collect();
+        let mut s = format!("`{ruta}:{linea}` ~ {}", nombrados.join(", "));
+        if self.originales.len() > ORIGINALES {
+            s.push_str(&format!(" y {} mas", self.originales.len() - ORIGINALES));
+        }
+        s
+    }
+}
+
+/// Si `ruta` queda fuera de la comparacion: las tareas son texto del
+/// proceso, no codigo.
+pub fn fuera(ruta: &str) -> bool {
+    ruta.starts_with("tareas/")
+}
+
+/// La linea normalizada, o `None` si no cuenta.
+fn normalizar(l: &str) -> Option<String> {
+    let n = l.split_whitespace().collect::<Vec<_>>().join(" ");
+    let cuenta = n.chars().any(char::is_alphanumeric)
+        && !n.starts_with("uses: ")
+        && !n.starts_with("- uses: ");
+    cuenta.then_some(n)
+}
+
+/// La forma de una linea: identificadores a `a`, numeros a `0` y el
+/// interior de los literales entre comillas dobles vacio.
+fn forma(l: &str) -> String {
+    let mut s = String::new();
+    let mut c = l.chars().peekable();
+    while let Some(x) = c.next() {
+        if x == '"' {
+            s.push('"');
+            while let Some(y) = c.next() {
+                if y == '\\' {
+                    c.next();
+                } else if y == '"' {
+                    s.push('"');
+                    break;
+                }
+            }
+        } else if x.is_alphabetic() || x == '_' {
+            s.push('a');
+            while c.next_if(|y| y.is_alphanumeric() || *y == '_').is_some() {}
+        } else if x.is_ascii_digit() {
+            s.push('0');
+            while c.next_if(char::is_ascii_digit).is_some() {}
+        } else {
+            s.push(x);
+        }
+    }
+    s
+}
+
+/// Si un bloque tiene menos de [`FORMAS`] formas de linea distintas.
+fn trivial(clave: &str) -> bool {
+    clave.split('\n').map(forma).collect::<BTreeSet<_>>().len() < FORMAS
+}
+
+/// Tramos de lineas significativas, con su numero: un hueco en la
+/// numeracion (lineas que el diff no trae) corta el tramo.
+fn tramos<'a>(lineas: impl Iterator<Item = (u32, &'a str)>) -> Vec<Vec<(u32, String)>> {
+    let mut v: Vec<Vec<(u32, String)>> = Vec::new();
+    let mut anterior: Option<u32> = None;
+    for (n, l) in lineas {
+        if anterior.is_none_or(|a| a.checked_add(1) != Some(n)) {
+            v.push(Vec::new());
+        }
+        anterior = Some(n);
+        if let (Some(t), Some(x)) = (v.last_mut(), normalizar(l)) {
+            t.push((n, x));
+        }
+    }
+    v
+}
+
+/// Los bloques de un tramo, en orden: primera linea y texto normalizado.
+fn bloques(t: &[(u32, String)]) -> impl Iterator<Item = (u32, String)> + '_ {
+    t.windows(LINEAS).filter_map(|w| {
+        let primera = w.first()?.0;
+        let clave: Vec<&str> = w.iter().map(|(_, x)| x.as_str()).collect();
+        Some((primera, clave.join("\n")))
+    })
+}
+
+/// Un bloque nuevo con lo que se encontro de el en la base.
+struct Nuevo<'a> {
+    ruta: &'a str,
+    tramo: usize,
+    pos: usize,
+    linea: u32,
+    originales: BTreeSet<(String, u32)>,
+}
+
+/// Los candidatos de duplicacion de las lineas `nuevas` del diff (por
+/// fichero, numero y texto) frente al `corpus` de la base (ruta y
+/// contenido), en el orden de `nuevas`. Los bloques que coinciden uno detras
+/// de otro dan un solo candidato, en la primera linea.
+pub fn candidatos<'a>(
+    nuevas: impl IntoIterator<Item = (&'a str, &'a BTreeMap<u32, String>)>,
+    corpus: &[(String, String)],
+) -> Vec<Candidato> {
+    // El indice va sobre el lado pequeno (el diff); la base se recorre una vez.
+    let mut nuevos: Vec<Nuevo<'a>> = Vec::new();
+    let mut indice: HashMap<String, Vec<usize>> = HashMap::new();
+    let mut tramo = 0;
+    for (ruta, lineas) in nuevas {
+        if fuera(ruta) {
+            continue;
+        }
+        for t in tramos(lineas.iter().map(|(n, l)| (*n, l.as_str()))) {
+            for (pos, (linea, clave)) in bloques(&t).enumerate() {
+                if !trivial(&clave) {
+                    indice.entry(clave).or_default().push(nuevos.len());
+                    nuevos.push(Nuevo {
+                        ruta,
+                        tramo,
+                        pos,
+                        linea,
+                        originales: BTreeSet::new(),
+                    });
+                }
+            }
+            tramo += 1;
+        }
+    }
+    for (ruta, texto) in corpus {
+        if fuera(ruta) || texto.len() > TOPE_BLOB || texto.contains('\0') {
+            continue;
+        }
+        for t in tramos(texto.lines().zip(1u32..).map(|(l, n)| (n, l))) {
+            for (linea, clave) in bloques(&t) {
+                for i in indice.get(&clave).into_iter().flatten() {
+                    if let Some(n) = nuevos.get_mut(*i)
+                        && n.ruta != ruta
+                    {
+                        n.originales.insert((ruta.clone(), linea));
+                    }
+                }
+            }
+        }
+    }
+    let mut v = Vec::new();
+    let mut previo: Option<(usize, usize)> = None;
+    for n in nuevos.into_iter().filter(|n| !n.originales.is_empty()) {
+        let seguido = previo == Some((n.tramo, n.pos.wrapping_sub(1)));
+        previo = Some((n.tramo, n.pos));
+        if !seguido {
+            v.push(Candidato {
+                nuevo: (n.ruta.to_owned(), n.linea),
+                originales: n.originales.into_iter().collect(),
+            });
+        }
+    }
+    v
+}
+
+/// La seccion Candidatos 4D en Markdown con los `tope` primeros y `- y N
+/// mas`; vacia si no hay candidatos.
+pub fn markdown(c: &[Candidato], tope: usize) -> String {
+    if c.is_empty() {
+        return String::new();
+    }
+    let mut s = String::from(
+        "## Candidatos 4D\n\n\
+         Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).\n\n\
+         ### Posible duplicacion con lo que ya existia\n\n\
+         Bloques nuevos de 6 lineas o mas iguales (sin contar sangria ni lineas vacias) a otros de la rama base. Mira si se podia reutilizar lo que ya habia (duplicacion real = IMPORTANTE).\n\n",
+    );
+    for x in c.iter().take(tope) {
+        s.push_str(&format!("- {}\n", x.texto()));
+    }
+    if c.len() > tope {
+        s.push_str(&format!("- y {} mas\n", c.len() - tope));
+    }
+    s
+}
+
+/// Ficheros de ejemplo con una copia real en `.rs` y otra en `.sh`, para los
+/// tests de este modulo y los de la orden.
+#[cfg(test)]
+pub(crate) mod ejemplo {
+    /// `src/a.rs` de la base: la funcion empieza en la linea 3.
+    pub(crate) const A_RS: &str = "use std::path::Path;\n\npub fn copiar(origen: &Path, destino: &Path) -> std::io::Result<u64> {\n    let datos  = std::fs::read(origen)?;\n    let total = datos.len() as u64;\n    std::fs::write(destino, &datos)?;\n    println!(\"copiados {total} bytes\");\n    Ok(total)\n}\n";
+
+    /// `src/c.rs` nuevo: la misma funcion, con otra sangria y otro espaciado,
+    /// desde la linea 3.
+    pub(crate) const C_RS: &str = "// copia\nmod x {\n        pub fn copiar(origen: &Path, destino: &Path) -> std::io::Result<u64> {\n            let datos = std::fs::read(origen)?;\n            let total = datos.len() as u64;\n\n            std::fs::write(destino, &datos)?;\n            println!(\"copiados {total} bytes\");\n            Ok(total)\n        }\n}\n";
+
+    /// `scripts/b.sh` de la base: lo copiado empieza en la linea 2.
+    pub(crate) const B_SH: &str = "#!/bin/sh\nset -eu\ndestino=\"${1:-dist}\"\nmkdir -p \"$destino\"\nfor f in src/*.txt; do\n  cp \"$f\" \"$destino/\"\ndone\necho \"copiados en $destino\"\n";
+
+    /// `scripts/d.sh` nuevo: lo mismo con sangria, desde la linea 2.
+    pub(crate) const D_SH: &str = "#!/usr/bin/env bash\n    set -eu\n    destino=\"${1:-dist}\"\n    mkdir -p \"$destino\"\n    for f in src/*.txt; do\n        cp \"$f\" \"$destino/\"\n    done\n    echo \"copiados en $destino\"\n";
+}
+
+#[cfg(test)]
+mod tests {
+    use super::ejemplo::{A_RS, B_SH, C_RS, D_SH};
+    use super::*;
+
+    /// Las lineas de un fichero nuevo entero, como las da el diff.
+    fn nuevo(texto: &str) -> BTreeMap<u32, String> {
+        texto
+            .lines()
+            .zip(1u32..)
+            .map(|(l, n)| (n, l.to_owned()))
+            .collect()
+    }
+
+    fn corpus(f: &[(&str, &str)]) -> Vec<(String, String)> {
+        f.iter()
+            .map(|(r, t)| ((*r).to_owned(), (*t).to_owned()))
+            .collect()
+    }
+
+    fn de(nuevos: &[(&str, &str)], base: &[(&str, &str)]) -> Vec<Candidato> {
+        let lineas: Vec<(&str, BTreeMap<u32, String>)> =
+            nuevos.iter().map(|(r, t)| (*r, nuevo(t))).collect();
+        candidatos(lineas.iter().map(|(r, l)| (*r, l)), &corpus(base))
+    }
+
+    fn c(nuevo: (&str, u32), originales: &[(&str, u32)]) -> Candidato {
+        Candidato {
+            nuevo: (nuevo.0.to_owned(), nuevo.1),
+            originales: originales
+                .iter()
+                .map(|(r, l)| ((*r).to_owned(), *l))
+                .collect(),
+        }
+    }
+
+    /// C1: una copia en `.rs` y otra en `.sh`, con otra sangria y otro
+    /// espaciado, dan exactamente dos candidatos con la linea del original.
+    #[test]
+    fn copias_en_rs_y_sh_dan_dos_candidatos_con_la_linea_del_original() {
+        let v = de(
+            &[("scripts/d.sh", D_SH), ("src/c.rs", C_RS)],
+            &[("src/a.rs", A_RS), ("scripts/b.sh", B_SH)],
+        );
+        assert_eq!(
+            v,
+            vec![
+                c(("scripts/d.sh", 2), &[("scripts/b.sh", 2)]),
+                c(("src/c.rs", 3), &[("src/a.rs", 3)]),
+            ]
+        );
+        assert_eq!(
+            markdown(&v, TOPE)
+                .lines()
+                .filter(|l| l.starts_with("- "))
+                .collect::<Vec<_>>(),
+            [
+                "- `scripts/d.sh:2` ~ `scripts/b.sh:2`",
+                "- `src/c.rs:3` ~ `src/a.rs:3`"
+            ]
+        );
+    }
+
+    /// C2: una funcion con un `match` de literales copiada tal cual no sale:
+    /// tiene menos de cuatro formas de linea.
+    #[test]
+    fn un_match_de_literales_no_sale() {
+        let f = "impl Estado {\n    pub fn texto(&self) -> &'static str {\n        match self {\n            Self::Nueva => \"nueva\",\n            Self::Abierta => \"abierta\",\n            Self::Cerrada => \"cerrada\",\n            Self::Pausada => \"pausada\",\n            Self::Descartada => \"descartada\",\n            Self::Terminada => \"terminada\",\n        }\n    }\n}\n";
+        assert_eq!(de(&[("src/otro.rs", f)], &[("src/estado.rs", f)]), []);
+    }
+
+    /// C2: los pasos `uses:` de un workflow no cuentan; lo que queda del
+    /// paso copiado no llega a un bloque.
+    #[test]
+    fn los_pasos_uses_de_un_workflow_no_salen() {
+        let pasos = "    steps:\n      - uses: actions/checkout@v4\n        with:\n          fetch-depth: 0\n      - uses: dtolnay/rust-toolchain@stable\n      - name: Prueba\n        run: cargo test\n";
+        let base = format!("jobs:\n  ci:\n    runs-on: ubuntu-latest\n{pasos}");
+        assert_eq!(
+            de(
+                &[(".github/workflows/otro.yml", pasos)],
+                &[(".github/workflows/ci.yml", &base)]
+            ),
+            []
+        );
+    }
+
+    /// C3: `tareas/` queda fuera en los dos lados; 25 copias dan 20 vinetas
+    /// y `- y 5 mas`, y cada una nombra tres originales y `y 2 mas`.
+    #[test]
+    fn tareas_queda_fuera_y_el_tope_corta() {
+        assert_eq!(de(&[("src/c.rs", C_RS)], &[("tareas/x/plan.md", A_RS)]), []);
+        assert_eq!(de(&[("tareas/x/plan.md", C_RS)], &[("src/a.rs", A_RS)]), []);
+        let rutas: Vec<String> = (0..25).map(|i| format!("src/copia{i:02}.rs")).collect();
+        let nuevos: Vec<(&str, &str)> = rutas.iter().map(|r| (r.as_str(), C_RS)).collect();
+        let base = [
+            "src/a0.rs",
+            "src/a1.rs",
+            "src/a2.rs",
+            "src/a3.rs",
+            "src/a4.rs",
+        ];
+        let base: Vec<(&str, &str)> = base.iter().map(|r| (*r, A_RS)).collect();
+        let v = de(&nuevos, &base);
+        assert_eq!(v.len(), 25);
+        let md = markdown(&v, TOPE);
+        let vinetas: Vec<&str> = md.lines().filter(|l| l.starts_with("- `")).collect();
+        assert_eq!(vinetas.len(), 20, "{md}");
+        assert_eq!(
+            vinetas.first().copied(),
+            Some("- `src/copia00.rs:3` ~ `src/a0.rs:3`, `src/a1.rs:3`, `src/a2.rs:3` y 2 mas")
+        );
+        assert_eq!(md.lines().last(), Some("- y 5 mas"), "{md}");
+    }
+}
diff --git a/crates/tc2/src/regla4d/mod.rs b/crates/tc2/src/regla4d/mod.rs
new file mode 100644
index 00000000..2530764a
--- /dev/null
+++ b/crates/tc2/src/regla4d/mod.rs
@@ -0,0 +1,6 @@
+//! Regla 4D (F7-5): pistas deterministas para quien revisa, sin modelo.
+//!
+//! [`duplicacion`]: bloques nuevos del diff que ya estaban en la rama base
+//! (TASK-170c), que `tc2 hallazgos candidatos` saca como Candidatos 4D.
+
+pub mod duplicacion;
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-170c/planificacion/brainstorm/peticion-plan-1.md | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-170c/planificacion/plan-final.md                 | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-170c/tarea.md                                    | 9 ++++++++-
 3 files changed, 8 insertions(+), 1 deletion(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `ficheros` (crates/tc2/src/hallazgos/mod.rs:592) ~ `fichero` (crates/distribucion/src/lib.rs:144), `Fichero` (crates/tc2/src/confianza/cierre.rs:34), `fichero` (crates/tc2/src/lectura.rs:149) y 3 mas
- `candidatos` (crates/tc2/src/hallazgos/orden.rs:719) ~ `candidatos` (crates/tc2/src/confianza/cierre.rs:175)
- `candidatos_en` (crates/tc2/src/hallazgos/orden.rs:736) ~ `candidatos` (crates/tc2/src/confianza/cierre.rs:175)
- `Candidato` (crates/tc2/src/regla4d/duplicacion.rs:32) ~ `candidatos` (crates/tc2/src/confianza/cierre.rs:175)
- `texto` (crates/tc2/src/regla4d/duplicacion.rs:42) ~ `texto` (crates/tc2/src/actualizar_cli.rs:391), `texto` (crates/tc2/src/config/claves.rs:99), `texto` (crates/tc2/src/config/claves.rs:180) y 39 mas
- `normalizar` (crates/tc2/src/regla4d/duplicacion.rs:65) ~ `normalizar` (crates/tc2/src/confianza/cierre.rs:129), `normalizar` (crates/tc2/src/git/mod.rs:250), `normalizar` (crates/tc2/src/seleccion/mod.rs:147) y 2 mas
- `forma` (crates/tc2/src/regla4d/duplicacion.rs:75) ~ `Forma` (crates/tc2/src/plan/operacion.rs:67), `Firma` (crates/tc2/src/plataforma/mod.rs:108)
- `tramos` (crates/tc2/src/regla4d/duplicacion.rs:109) ~ `tramo` (crates/tc2/src/estimacion/real.rs:200), `tramo` (crates/tc2/src/progreso/lote.rs:222)
- `bloques` (crates/tc2/src/regla4d/duplicacion.rs:125) ~ `bloque` (crates/tc2/src/dato.rs:36), `bloque` (crates/tc2/src/roadmap/mermaid.rs:78), `Bloque` (crates/tc2/src/seleccion/catalogo.rs:120) y 3 mas
- `Nuevo` (crates/tc2/src/regla4d/duplicacion.rs:134) ~ `nueva` (crates/tc2/src/alta.rs:54), `nueva` (crates/tc2/src/alta.rs:323), `nueva` (crates/tc2/src/ciclo/liberar.rs:83) y 62 mas
- `candidatos` (crates/tc2/src/regla4d/duplicacion.rs:146) ~ `candidatos` (crates/tc2/src/confianza/cierre.rs:175)
- `markdown` (crates/tc2/src/regla4d/duplicacion.rs:207) ~ `markdown` (crates/tc2/src/hallazgos/mod.rs:1996)
- `nuevo` (crates/tc2/src/regla4d/duplicacion.rs:250) ~ `nueva` (crates/tc2/src/alta.rs:54), `nueva` (crates/tc2/src/alta.rs:323), `nueva` (crates/tc2/src/ciclo/liberar.rs:83) y 62 mas
- `corpus` (crates/tc2/src/regla4d/duplicacion.rs:258) ~ `corpus` (crates/tc2/tests/tarea.rs:330)

### Posible duplicacion dentro de la tarea

Definiciones nuevas parecidas entre si: la misma tarea puede estar escribiendo dos veces lo mismo.

- `candidatos` (crates/tc2/src/hallazgos/orden.rs:719) ~ `Candidato` (crates/tc2/src/regla4d/duplicacion.rs:32)
- `candidatos` (crates/tc2/src/hallazgos/orden.rs:719) ~ `candidatos` (crates/tc2/src/regla4d/duplicacion.rs:146)
- `candidatos` (crates/tc2/src/hallazgos/orden.rs:719) ~ `candidatos_en` (crates/tc2/src/hallazgos/orden.rs:736)
- `candidatos_en` (crates/tc2/src/hallazgos/orden.rs:736) ~ `candidatos` (crates/tc2/src/regla4d/duplicacion.rs:146)
- `Candidato` (crates/tc2/src/regla4d/duplicacion.rs:32) ~ `candidatos` (crates/tc2/src/regla4d/duplicacion.rs:146)
- `Nuevo` (crates/tc2/src/regla4d/duplicacion.rs:134) ~ `nuevo` (crates/tc2/src/regla4d/duplicacion.rs:250)

