# Peticion de revision — TASK-170c (ronda 2)

- Tarea: TASK-170c — candidatos de duplicacion deterministas en local (parte c de TASK-170)
- Rama revisada: feature/task-170-f7-5-regla-4d-preventiva-en-todo-el-cicl
- Rama base: develop
- Commit revisado (HEAD): 257eadb9e3c18de3300715be1507f3bfb49a15c1
- Fecha: 2026-12-02
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-170c (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde fae8307bcbf2ad74a0b0c82d7a376b9ec7cc462f (el commit revisado en la ronda anterior)
- Alcance: verificacion acotada al diff de las correcciones (motivo: la ronda anterior pidio cambios (6 hallazgo(s)))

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

- tareas/03-en-revision/TASK-170c/tarea.md
- tareas/03-en-revision/TASK-170c/planificacion/
- crates/tc2/src/git/diff.rs
- crates/tc2/src/git/estado.rs
- crates/tc2/src/hallazgos/mod.rs
- crates/tc2/src/hallazgos/orden.rs

## Hallazgos de la ronda 1 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

Tus 1 hallazgo(s) MENOR de la ronda 1 no estan en la tabla: los comprueba quien coordina. No los revises de nuevo, ni el resto de la rama.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/hallazgos/orden.rs:782 | informe-revision-1-rust-wasm-reviewer.md |
| IMP-2 | IMPORTANTE | corregido | crates/tc2/src/git/diff.rs:58 | informe-revision-1-rust-wasm-reviewer.md |

## Commits a revisar (git log fae8307bcbf2ad74a0b0c82d7a376b9ec7cc462f..HEAD)

````
257eadb9 docs(TASK-170c): autorrevision ronda 2
c43f745d fix(TASK-170c): tope de blob antes de leer, prefijos fijos del diff y ficheros movidos fuera del corpus
19a9cab4 chore(TASK-170c): peticion de revision ronda 1
````

## Diff desde la ronda anterior (git diff fae8307bcbf2ad74a0b0c82d7a376b9ec7cc462f..HEAD)

````diff
diff --git a/crates/tc2/src/git/diff.rs b/crates/tc2/src/git/diff.rs
index f6a2215a..0bbcc4c8 100644
--- a/crates/tc2/src/git/diff.rs
+++ b/crates/tc2/src/git/diff.rs
@@ -55,7 +55,17 @@ pub(crate) fn texto_de_rama(git: &Git, dir: &Path, op: &str, base: &str) -> Paso
         dir,
         op,
         Subcomando::Diff,
-        &["-U0", "--no-color", "--no-ext-diff", "--no-renames", &desde],
+        // Prefijos fijos: con `diff.mnemonicPrefix` o `diff.noprefix` la
+        // ruta saldria como `w/...` o sin quitar (IMP-2 de la ronda 1).
+        &[
+            "-U0",
+            "--no-color",
+            "--no-ext-diff",
+            "--no-renames",
+            "--src-prefix=a/",
+            "--dst-prefix=b/",
+            &desde,
+        ],
     )?;
     Ok((desde, diff))
 }
diff --git a/crates/tc2/src/git/estado.rs b/crates/tc2/src/git/estado.rs
index 007f5437..abdc2cc6 100644
--- a/crates/tc2/src/git/estado.rs
+++ b/crates/tc2/src/git/estado.rs
@@ -104,6 +104,41 @@ pub(crate) fn listar_arbol(git: &Git, dir: &Path, op: &str, commit: &str) -> Pas
     Ok(v)
 }
 
+/// Rutas de los ficheros de `commit` de `tope` bytes o menos, ordenadas, por
+/// el tamano que da `ls-tree -l` (sin leer el contenido: un binario de
+/// cientos de MB no llega a memoria; IMP-1 de TASK-170c). Los submodulos y
+/// las entradas sin tamano no cuentan.
+pub(crate) fn listar_arbol_hasta(
+    git: &Git,
+    dir: &Path,
+    op: &str,
+    commit: &str,
+    tope: u64,
+) -> Paso<Vec<String>> {
+    let s = exigir(
+        git,
+        dir,
+        op,
+        Subcomando::LsTree,
+        &["-r", "-z", "-l", "--end-of-options", commit],
+    )?;
+    // Cada entrada: `<modo> <tipo> <objeto> <tamano>\t<ruta>`, con el
+    // tamano alineado con espacios.
+    let mut v: Vec<String> = s
+        .split('\0')
+        .filter_map(|e| {
+            let (cabeza, ruta) = e.split_once('\t')?;
+            let mut c = cabeza.split_whitespace();
+            let tamano: u64 = (c.nth(1) == Some("blob"))
+                .then(|| c.nth(1)?.parse().ok())
+                .flatten()?;
+            (tamano <= tope).then(|| ruta.to_owned())
+        })
+        .collect();
+    v.sort();
+    Ok(v)
+}
+
 /// Contenido de `ruta` en `commit`.
 pub(crate) fn leer_blob(git: &Git, dir: &Path, op: &str, commit: &str, ruta: &str) -> Paso<String> {
     exigir(
@@ -537,6 +572,23 @@ mod tests_stdin {
         }
     }
 
+    /// IMP-1 de TASK-170c: `listar_arbol_hasta` deja fuera, por el tamano
+    /// del arbol, el fichero que pasa del tope (incluido el de justo un byte
+    /// mas) y conserva el del tope exacto, tambien en subcarpetas.
+    #[test]
+    fn listar_arbol_hasta_filtra_por_tamano_sin_leer() {
+        let d = repo("arbol-hasta");
+        let git = Git::nuevo().con_entorno(entorno(&d));
+        std::fs::create_dir_all(d.join("sub")).unwrap();
+        std::fs::write(d.join("justo.txt"), "1234").unwrap();
+        std::fs::write(d.join("sub").join("chico.rs"), "12").unwrap();
+        std::fs::write(d.join("grande.bin"), "12345").unwrap();
+        sh(&d, &d, &["add", "."]).unwrap();
+        sh(&d, &d, &["commit", "-q", "-m", "uno"]).unwrap();
+        let v = listar_arbol_hasta(&git, &d, "prueba", "HEAD", 4).expect("ls-tree");
+        assert_eq!(v, vec!["justo.txt".to_owned(), "sub/chico.rs".to_owned()]);
+    }
+
     /// Git falso que delega en el real salvo lo que intercepte su guion:
     /// `cmd` en Windows, `sh` en el resto, que van antes de la llamada al
     /// git real. El subcomando es el quinto argumento (`-c color.ui=never -c
diff --git a/crates/tc2/src/hallazgos/mod.rs b/crates/tc2/src/hallazgos/mod.rs
index 2e1183cb..6aa1163b 100644
--- a/crates/tc2/src/hallazgos/mod.rs
+++ b/crates/tc2/src/hallazgos/mod.rs
@@ -515,6 +515,8 @@ impl Validados {
 #[derive(Debug, Clone, Default, PartialEq, Eq)]
 pub struct Diff {
     lineas: BTreeMap<String, BTreeMap<u32, String>>,
+    /// Los ficheros que el diff borra (`+++ /dev/null`), por su ruta vieja.
+    borrados: BTreeSet<String>,
 }
 
 impl Diff {
@@ -523,6 +525,7 @@ impl Diff {
     pub fn leer(texto: &str) -> Self {
         let mut d = Diff::default();
         let mut fichero: Option<String> = None;
+        let mut viejo: Option<String> = None;
         let mut nuevo: u32 = 0;
         let mut quedan_nuevo: u32 = 0;
         let mut quedan_viejo: u32 = 0;
@@ -566,8 +569,16 @@ impl Diff {
             }
             if l.starts_with("diff --git ") {
                 fichero = None;
+                viejo = None;
+            } else if let Some(r) = l.strip_prefix("--- ") {
+                viejo = ruta_de(r, "a/");
             } else if let Some(r) = l.strip_prefix("+++ ") {
-                fichero = ruta_nueva(r);
+                fichero = ruta_de(r, "b/");
+                if fichero.is_none()
+                    && let Some(v) = viejo.take()
+                {
+                    d.borrados.insert(v);
+                }
             } else if let Some(r) = l.strip_prefix("@@ ")
                 && let Some((viejo, (inicio, largo))) = cabecera_de_trozo(r)
             {
@@ -592,12 +603,17 @@ impl Diff {
     pub fn ficheros(&self) -> impl Iterator<Item = (&str, &BTreeMap<u32, String>)> {
         self.lineas.iter().map(|(f, l)| (f.as_str(), l))
     }
+
+    /// Si el diff borra `fichero` (ruta del lado viejo).
+    pub fn borra(&self, fichero: &str) -> bool {
+        self.borrados.contains(fichero)
+    }
 }
 
-/// La ruta de una linea `+++ `: sin el tabulador final que git pone a las
-/// rutas con espacios, sin comillas (decodificando los escapes de git) y sin
-/// `b/`; `None` si es `/dev/null`.
-fn ruta_nueva(r: &str) -> Option<String> {
+/// La ruta de una linea `+++ ` o `--- `: sin el tabulador final que git
+/// pone a las rutas con espacios, sin comillas (decodificando los escapes de
+/// git) y sin `prefijo` (`b/` o `a/`); `None` si es `/dev/null`.
+fn ruta_de(r: &str, prefijo: &str) -> Option<String> {
     let r = r.trim_end_matches('\t');
     if r == "/dev/null" {
         return None;
@@ -606,7 +622,7 @@ fn ruta_nueva(r: &str) -> Option<String> {
         Some(x) => sin_escapes_de_git(x),
         None => r.to_owned(),
     };
-    Some(r.strip_prefix("b/").unwrap_or(&r).to_owned())
+    Some(r.strip_prefix(prefijo).unwrap_or(&r).to_owned())
 }
 
 /// El interior de una ruta entrecomillada por git (`core.quotePath`): los
diff --git a/crates/tc2/src/hallazgos/orden.rs b/crates/tc2/src/hallazgos/orden.rs
index 6c85a53c..ac5b8513 100644
--- a/crates/tc2/src/hallazgos/orden.rs
+++ b/crates/tc2/src/hallazgos/orden.rs
@@ -773,11 +773,17 @@ fn leer_candidatos(
     dir: &Path,
     base: &str,
 ) -> Result<Vec<crate::regla4d::duplicacion::Candidato>, &'static str> {
-    use crate::git::estado::{leer_blobs, listar_arbol};
-    use crate::regla4d::duplicacion::{candidatos, fuera};
+    use crate::git::estado::{leer_blobs, listar_arbol_hasta};
+    use crate::regla4d::duplicacion::{TOPE_BLOB, candidatos, fuera};
     let (desde, texto) = crate::git::texto_de_rama(g, dir, NOMBRE, base).map_err(|_| "sin-diff")?;
-    let mut rutas = listar_arbol(g, dir, NOMBRE, &desde).map_err(|_| "sin-arbol")?;
-    rutas.retain(|r| !fuera(r));
+    // El tope se mira en el arbol, antes de leer: un binario grande de la
+    // base no llega a memoria (IMP-1 de la ronda 1).
+    let mut rutas =
+        listar_arbol_hasta(g, dir, NOMBRE, &desde, TOPE_BLOB as u64).map_err(|_| "sin-arbol")?;
+    let diff = super::Diff::leer(&texto);
+    // Un fichero que el diff borra no es original de nada: si se movio, su
+    // copia nueva no es una duplicacion (MEN-1 de la ronda 1).
+    rutas.retain(|r| !fuera(r) && !diff.borra(r));
     let refs: Vec<&str> = rutas.iter().map(String::as_str).collect();
     let blobs = leer_blobs(g, dir, NOMBRE, &desde, &refs).map_err(|_| "sin-blobs")?;
     let corpus: Vec<(String, String)> = rutas
@@ -785,7 +791,7 @@ fn leer_candidatos(
         .zip(blobs)
         .filter_map(|(r, b)| b.map(|b| (r, b)))
         .collect();
-    Ok(candidatos(super::Diff::leer(&texto).ficheros(), &corpus))
+    Ok(candidatos(diff.ficheros(), &corpus))
 }
 
 /// Una `ronda.json` del contrato vigente.
@@ -992,6 +998,28 @@ mod tests {
         Ok(())
     }
 
+    /// IMP-2 y MEN-1 de la ronda 1: con `diff.mnemonicPrefix` (el diff contra
+    /// el worktree usaria `w/`) las rutas salen sin prefijo, y un fichero
+    /// movido sin commitear no sale como copia de su ruta vieja.
+    #[test]
+    fn candidatos_con_prefijos_mnemonicos_y_fichero_movido() -> R<()> {
+        let (raiz, r) = repo_con_copias("hallazgos-candidatos-movido")?;
+        sh(&raiz, &r, &["config", "diff.mnemonicPrefix", "true"])?;
+        std::fs::create_dir_all(r.join("src/nuevo"))?;
+        sh(&raiz, &r, &["mv", "src/a.rs", "src/nuevo/a.rs"])?;
+        let g = Git::nuevo().con_entorno(entorno(&raiz));
+        let s = super::candidatos_en(&g, &r, "develop", false, Idioma::Es);
+        assert_eq!(s.codigo, 0, "{}", s.stderr);
+        let vinetas: Vec<&str> = s.stdout.lines().filter(|l| l.starts_with("- ")).collect();
+        assert_eq!(
+            vinetas,
+            ["- `scripts/d.sh:2` ~ `scripts/b.sh:2`"],
+            "{}",
+            s.stdout
+        );
+        Ok(())
+    }
+
     /// C4: con una `--base` que no existe, git falla y la orden sale `ok`
     /// con codigo 0, `candidatos=0` y el aviso.
     #[test]
````

## Excluido del diff (5 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff fae8307bcbf2ad74a0b0c82d7a376b9ec7cc462f..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{02-en-curso => 03-en-revision}/TASK-170c/planificacion/brainstorm/peticion-plan-1.md |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-170c/planificacion/plan-final.md                 |   0
 tareas/03-en-revision/TASK-170c/revision/informe-revision-1-rust-wasm-reviewer.md            |  28 ++++
 tareas/03-en-revision/TASK-170c/revision/peticion-revision-1-rust-wasm-reviewer.md           | 761 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/{02-en-curso => 03-en-revision}/TASK-170c/tarea.md                                    |  12 +-
 5 files changed, 798 insertions(+), 3 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `borra` (crates/tc2/src/hallazgos/mod.rs:608) ~ `Borrar` (crates/tc2/src/actualizar_cli.rs:603), `borrar` (crates/tc2/src/progreso/fichero.rs:229), `borrar` (crates/tc2/src/progreso/lote.rs:278) y 2 mas
- `ruta_de` (crates/tc2/src/hallazgos/mod.rs:616) ~ `ruta_de` (crates/tc2/src/instalacion.rs:249), `ruta_de` (crates/tc2/src/plataforma/http.rs:229)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `ruta_de` (crates/tc2/src/hallazgos/mod.rs:616) ~ `ruta_nueva` (crates/tc2/src/hallazgos/mod.rs:595): 93 %

