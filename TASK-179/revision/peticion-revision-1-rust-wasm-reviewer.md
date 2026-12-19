# Peticion de revision — TASK-179 (ronda 1)

- Tarea: TASK-179 — descartar el codigo movido en los candidatos 4D
- Rama revisada: fix/task-179-descartar-el-codigo-movido-en-los-candid
- Rama base: develop
- Commit revisado (HEAD): ae440236403bd00b35e30c956a3be82c20efb0ae
- Fecha: 2026-12-10
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-179 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-179/tarea.md
- tareas/03-en-revision/TASK-179/planificacion/
- crates/tc2/src/git/diff.rs
- crates/tc2/src/git/mod.rs
- crates/tc2/src/hallazgos/orden.rs
- crates/tc2/src/regla4d/duplicacion.rs

## Commits a revisar (git log develop..HEAD)

````
ae440236 chore(TASK-179): autorrevision
3ae7e004 test(TASK-179): empate por ruta y fichero modificado que no es borrado
32635758 fix(TASK-179): el destino de lo movido sale de los borrados, no del -M de git
0978c05f chore(TASK-179): tarea en curso
````

## Diff de tu dominio (4 fichero(s) de 4; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/git/diff.rs b/crates/tc2/src/git/diff.rs
index 5662a31d..c68bb55b 100644
--- a/crates/tc2/src/git/diff.rs
+++ b/crates/tc2/src/git/diff.rs
@@ -106,42 +106,33 @@ pub(crate) fn texto_de_rama(
     Ok((desde, diff))
 }
 
-/// Los renombrados `(vieja, nueva)` desde `desde` hasta el worktree (o
-/// hasta el commit `hasta`), con la deteccion de renombrados de git (`-M`),
-/// para no tomar un fichero movido por copia de su ruta vieja (TASK-170c).
-pub(crate) fn renombres(
+/// Los ficheros de `desde` que ya no estan en el worktree (o en el commit
+/// `hasta`): las rutas viejas de lo movido o borrado, para no tomar un
+/// fichero movido por copia de su ruta vieja (TASK-179; sin la deteccion de
+/// renombrados de git, que empareja mal con copias exactas o con lo muy
+/// reescrito).
+pub(crate) fn borrados(
     git: &Git,
     dir: &Path,
     op: &str,
     desde: &str,
     hasta: Option<&str>,
-) -> Paso<BTreeSet<(String, String)>> {
+) -> Paso<BTreeSet<String>> {
     let mut args = vec![
-        "--name-status",
+        "--name-only",
         "-z",
-        "-M",
+        "--no-renames",
+        "--diff-filter=D",
         "--no-color",
         "--no-ext-diff",
         desde,
     ];
     args.extend(hasta);
     let s = exigir(git, dir, op, Subcomando::Diff, &args)?;
-    // Con -z: `<estado>\0<ruta>\0`, y en un renombrado `R<n>\0<vieja>\0<nueva>\0`.
-    let mut v = BTreeSet::new();
-    let mut campos = s.split('\0');
-    while let Some(estado) = campos.next() {
-        if estado.starts_with('R') {
-            if let (Some(a), Some(b)) = (campos.next(), campos.next()) {
-                v.insert((a.to_owned(), b.to_owned()));
-            }
-        } else if estado.starts_with('C') {
-            campos.next();
-            campos.next();
-        } else if !estado.is_empty() {
-            campos.next();
-        }
-    }
-    Ok(v)
+    Ok(s.split('\0')
+        .filter(|r| !r.is_empty())
+        .map(str::to_owned)
+        .collect())
 }
 
 fn diff_paso(git: &Git, dir: &Path, base: &str) -> Paso<Informe> {
diff --git a/crates/tc2/src/git/mod.rs b/crates/tc2/src/git/mod.rs
index 5f892a6f..2718690e 100644
--- a/crates/tc2/src/git/mod.rs
+++ b/crates/tc2/src/git/mod.rs
@@ -22,8 +22,8 @@ pub(crate) mod remoto;
 mod tag;
 mod worktree;
 
+pub(crate) use diff::{borrados, texto_de_rama};
 pub use diff::{diff_tarea, ficheros_de_rama, numstat};
-pub(crate) use diff::{renombres, texto_de_rama};
 pub use estado::{Cambio, Sello};
 pub use guardar::{
     DIRECTORIOS_SECRETO, DIRECTORIOS_SECRETO_RAIZ, EXCEPCIONES_SECRETO, PATRONES_SECRETO,
diff --git a/crates/tc2/src/hallazgos/orden.rs b/crates/tc2/src/hallazgos/orden.rs
index 289bebe5..6a87d99c 100644
--- a/crates/tc2/src/hallazgos/orden.rs
+++ b/crates/tc2/src/hallazgos/orden.rs
@@ -851,16 +851,10 @@ fn leer_candidatos(
     let lista = candidatos(super::Diff::leer(&texto).ficheros(), &corpus);
     // Un fichero movido no es copia de su ruta vieja: se descarta solo ese
     // par (MEN-1 de la ronda 1); la ruta vieja sigue en el corpus para las
-    // copias reales de lo movido (IMP-3 de la ronda 2).
-    let movidos = crate::git::renombres(g, dir, NOMBRE, &desde, head).map_err(|_| "sin-diff")?;
-    Ok(lista
-        .into_iter()
-        .filter_map(|mut c| {
-            c.originales
-                .retain(|(o, _)| !movidos.contains(&(o.clone(), c.nuevo.0.clone())));
-            (!c.originales.is_empty()).then_some(c)
-        })
-        .collect())
+    // copias reales de lo movido (IMP-3 de la ronda 2). El destino lo elige
+    // `sin_movidos` entre las rutas borradas, no el `-M` de git (TASK-179).
+    let borrados = crate::git::borrados(g, dir, NOMBRE, &desde, head).map_err(|_| "sin-diff")?;
+    Ok(crate::regla4d::duplicacion::sin_movidos(lista, &borrados))
 }
 
 /// Una `ronda.json` del contrato vigente.
@@ -1136,6 +1130,44 @@ mod tests {
         Ok(())
     }
 
+    /// TASK-179 en un repo real: `scripts/b.sh` se mueve a `src/nuevo/b.sh`
+    /// y se reescribe mas de la mitad (git no lo da por renombrado), y hay
+    /// una copia exacta `a/copia.sh` que ordena antes. Salen la copia y las
+    /// de siempre, no el movido.
+    #[test]
+    fn movido_reescrito_con_copia_exacta_que_ordena_antes() -> R<()> {
+        use crate::regla4d::duplicacion::ejemplo::B_SH;
+        let (raiz, r) = repo_con_copias("hallazgos-candidatos-179")?;
+        std::fs::create_dir_all(r.join("src/nuevo"))?;
+        std::fs::create_dir_all(r.join("a"))?;
+        sh(&raiz, &r, &["mv", "scripts/b.sh", "src/nuevo/b.sh"])?;
+        let extra: String = (1..=30)
+            .map(|n| format!("echo paso {n} de la copia\n"))
+            .collect();
+        std::fs::write(r.join("src/nuevo/b.sh"), format!("{B_SH}{extra}"))?;
+        std::fs::write(r.join("a/copia.sh"), B_SH)?;
+        // Un fichero modificado no es un borrado: su copia sigue saliendo.
+        let a_rs = std::fs::read_to_string(r.join("src/a.rs"))?;
+        std::fs::write(r.join("src/a.rs"), format!("{a_rs}// cambio\n"))?;
+        sh(&raiz, &r, &["add", "-A"])?;
+        sh(&raiz, &r, &["commit", "-q", "-m", "mueve y copia"])?;
+        let g = Git::nuevo().con_entorno(entorno(&raiz));
+        let s = super::candidatos_en(&g, &r, "develop", Some("HEAD"), false, Idioma::Es);
+        assert_eq!(s.codigo, 0, "{}", s.stderr);
+        let vinetas: Vec<&str> = s.stdout.lines().filter(|l| l.starts_with("- ")).collect();
+        assert_eq!(
+            vinetas,
+            [
+                "- `a/copia.sh:1` ~ `scripts/b.sh:1`",
+                "- `scripts/d.sh:2` ~ `scripts/b.sh:2`",
+                "- `src/c.rs:3` ~ `src/a.rs:3`"
+            ],
+            "{}",
+            s.stdout
+        );
+        Ok(())
+    }
+
     /// TASK-178: `prompt --candidatos` pone la seccion y `candidatos=si`;
     /// sin la opcion, o con un fichero vacio (sin candidatos o con fallo de
     /// git en el workflow), el prompt sale igual con `candidatos=no`.
diff --git a/crates/tc2/src/regla4d/duplicacion.rs b/crates/tc2/src/regla4d/duplicacion.rs
index 33162c70..062eb083 100644
--- a/crates/tc2/src/regla4d/duplicacion.rs
+++ b/crates/tc2/src/regla4d/duplicacion.rs
@@ -202,6 +202,44 @@ pub fn candidatos<'a>(
     v
 }
 
+/// `lista` sin el codigo movido (TASK-179). Para cada ruta de `borrados`
+/// que sale como original, la ruta nueva a la que se movio es una sola:
+/// la de su mismo nombre de fichero, si no la que mas candidatos comparte
+/// con ella, y si no la primera. Solo se quita ese par; las demas copias de
+/// la ruta borrada siguen siendo candidatos, y un candidato sin originales
+/// desaparece.
+pub fn sin_movidos(lista: Vec<Candidato>, borrados: &BTreeSet<String>) -> Vec<Candidato> {
+    let nombre = |r: &str| r.rsplit('/').next().unwrap_or(r).to_owned();
+    // (borrada, nueva) -> cuantos candidatos los unen.
+    let mut pares: BTreeMap<(&str, &str), usize> = BTreeMap::new();
+    for c in &lista {
+        for (o, _) in c.originales.iter().filter(|(o, _)| borrados.contains(o)) {
+            *pares.entry((o.as_str(), c.nuevo.0.as_str())).or_default() += 1;
+        }
+    }
+    // Los pares van por orden de ruta: con un empate se queda el primero.
+    let clave = |o: &str, n: &str, veces: usize| (nombre(n) == nombre(o), veces);
+    let mut destino: BTreeMap<&str, (&str, (bool, usize))> = BTreeMap::new();
+    for (&(o, n), &veces) in &pares {
+        let k = clave(o, n, veces);
+        if destino.get(o).is_none_or(|(_, actual)| k > *actual) {
+            destino.insert(o, (n, k));
+        }
+    }
+    let destino: BTreeMap<String, String> = destino
+        .into_iter()
+        .map(|(o, (n, _))| (o.to_owned(), n.to_owned()))
+        .collect();
+    lista
+        .into_iter()
+        .filter_map(|mut c| {
+            c.originales
+                .retain(|(o, _)| destino.get(o).is_none_or(|d| *d != c.nuevo.0));
+            (!c.originales.is_empty()).then_some(c)
+        })
+        .collect()
+}
+
 /// La seccion Candidatos 4D en Markdown con los `tope` primeros y `- y N
 /// mas`; vacia si no hay candidatos.
 pub fn markdown(c: &[Candidato], tope: usize) -> String {
@@ -277,6 +315,66 @@ mod tests {
         }
     }
 
+    fn borrados(r: &[&str]) -> BTreeSet<String> {
+        r.iter().map(|x| (*x).to_owned()).collect()
+    }
+
+    /// TASK-179, criterio 1: `s/b.sh` movido a `z/b.sh` con una copia
+    /// exacta `a/copia.sh` que ordena antes: sale la copia, no el movido.
+    #[test]
+    fn el_movido_gana_a_la_copia_exacta_que_ordena_antes() {
+        let lista = vec![
+            c(("a/copia.sh", 2), &[("s/b.sh", 2)]),
+            c(("z/b.sh", 2), &[("s/b.sh", 2)]),
+        ];
+        assert_eq!(
+            sin_movidos(lista, &borrados(&["s/b.sh"])),
+            vec![c(("a/copia.sh", 2), &[("s/b.sh", 2)])]
+        );
+    }
+
+    /// TASK-179, criterio 2: movido y reescrito mas de la mitad (comparte un
+    /// solo bloque y con otro nombre): no sale como copia de su ruta vieja;
+    /// el original que sigue en la base, si.
+    #[test]
+    fn el_movido_reescrito_no_sale() {
+        let lista = vec![c(
+            ("nuevo/otro.rs", 40),
+            &[("src/a.rs", 3), ("viejo.rs", 7)],
+        )];
+        assert_eq!(
+            sin_movidos(lista, &borrados(&["viejo.rs"])),
+            vec![c(("nuevo/otro.rs", 40), &[("src/a.rs", 3)])]
+        );
+    }
+
+    /// TASK-179, criterio 3: la copia real de lo movido sigue saliendo; el
+    /// destino con otro nombre se elige por mas candidatos compartidos.
+    #[test]
+    fn la_copia_real_de_lo_movido_sigue() {
+        let lista = vec![
+            c(("m/destino.sh", 2), &[("s/b.sh", 2)]),
+            c(("m/destino.sh", 20), &[("s/b.sh", 20)]),
+            c(("d.sh", 2), &[("s/b.sh", 2)]),
+        ];
+        assert_eq!(
+            sin_movidos(lista, &borrados(&["s/b.sh"])),
+            vec![c(("d.sh", 2), &[("s/b.sh", 2)])]
+        );
+        // Empate sin nombre ni mas candidatos: el destino es la primera ruta.
+        let lista = vec![
+            c(("m/uno.sh", 2), &[("s/b.sh", 2)]),
+            c(("n/dos.sh", 2), &[("s/b.sh", 2)]),
+        ];
+        assert_eq!(
+            sin_movidos(lista, &borrados(&["s/b.sh"])),
+            vec![c(("n/dos.sh", 2), &[("s/b.sh", 2)])]
+        );
+        // Sin borrados no se quita nada.
+        let lista = vec![c(("d.sh", 2), &[("s/b.sh", 2)])];
+        assert_eq!(sin_movidos(lista.clone(), &borrados(&[])), lista);
+    }
+
     /// C1: una copia en `.rs` y otra en `.sh`, con otra sangria y otro
     /// espaciado, dan exactamente dos candidatos con la linea del original.
     #[test]
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-179/planificacion/brainstorm/peticion-unificador-1.md | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-179/planificacion/plan-final.md                       | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-179/tarea.md                                          | 9 ++++++++-
 3 files changed, 8 insertions(+), 1 deletion(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `borrados` (crates/tc2/src/git/diff.rs:114) ~ `Borrado` (crates/tc2/src/desinstalar/puertos.rs:31)
- `borrados` (crates/tc2/src/regla4d/duplicacion.rs:318) ~ `Borrado` (crates/tc2/src/desinstalar/puertos.rs:31)

### Posible duplicacion dentro de la tarea

Definiciones nuevas parecidas entre si: la misma tarea puede estar escribiendo dos veces lo mismo.

- `borrados` (crates/tc2/src/git/diff.rs:114) ~ `borrados` (crates/tc2/src/regla4d/duplicacion.rs:318)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `borrados` (crates/tc2/src/regla4d/duplicacion.rs:318) ~ `rutas` (crates/tc2/src/hallazgos/ronda.rs:411): 100 %
- `borrados` (crates/tc2/src/regla4d/duplicacion.rs:318) ~ `etiquetas` (crates/tc2/src/plan/roles.rs:223): 100 %
- `borrados` (crates/tc2/src/regla4d/duplicacion.rs:318) ~ `notas` (crates/tc2/src/release/changelog.rs:154): 100 %

