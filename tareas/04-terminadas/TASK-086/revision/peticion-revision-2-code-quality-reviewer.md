# Peticion de revision — TASK-086 (ronda 2)

- Tarea: TASK-086 — F4-7 taskctl lote: secuencia de tareas sin preguntas
- Rama revisada: feature/task-086-f4-7-taskctl-lote-secuencia-de-tareas-si
- Rama base: develop
- Commit revisado (HEAD): 293ef754abad54cb3821124ec9803ba7c9be43a3
- Fecha: 2026-11-30
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-086 (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde c31ec7a2fcd1f00135adbbca9dbe8f78247e069d (el commit revisado en la ronda anterior)
- Alcance: verificacion acotada al diff de las correcciones (motivo: la ronda anterior pidio cambios (9 hallazgo(s)))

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
informe de esta ronda (informe-revision-2-code-quality-reviewer.md), sin borrar la peticion.

## Contexto permitido

Lee solo esto: el enunciado y el plan de la tarea, y los ficheros de tu parte del diff.
Si necesitas algo mas, leelo y anotalo con su motivo en `## Lecturas fuera del
contexto permitido` de tu informe.

- tareas/03-en-revision/TASK-086/tarea.md
- tareas/03-en-revision/TASK-086/planificacion/
- crates/tc2/src/i18n/catalogo/lote.rs
- crates/tc2/src/lib.rs
- crates/tc2/src/lote/mod.rs
- crates/tc2/src/lote/primer_padre.rs
- crates/tc2/src/solape.rs
- crates/tc2/src/tarea/modelo.rs
- crates/tc2/tests/lote.rs
- crates/tc2/tests/solape.rs

## Hallazgos de la ronda 1 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

Tus 3 hallazgo(s) MENOR de la ronda 1 no estan en la tabla: los comprueba quien coordina. No los revises de nuevo, ni el resto de la rama.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/lote/primer_padre.rs:58 y :70, crates/tc2/src/lote/mod.rs:262 y :417 | informe-revision-1-code-quality-reviewer.md |
| IMP-2 | IMPORTANTE | corregido | crates/tc2/src/lib.rs:371 (base_de_la_rama_actual) y crates/tc2/src/solape.rs:244 | informe-revision-1-code-quality-reviewer.md |

## Commits a revisar (git log c31ec7a2fcd1f00135adbbca9dbe8f78247e069d..HEAD)

````
293ef754 docs(TASK-086): ronda 1, estado de los hallazgos y resultado
f3674e72 fix(TASK-086): ronda 1, tests de las guardas de procedencia y de la base del lote
111c315c chore(TASK-086): peticion de revision ronda 1
````

## Diff desde la ronda anterior (git diff c31ec7a2fcd1f00135adbbca9dbe8f78247e069d..HEAD)

````diff
diff --git a/crates/tc2/src/i18n/catalogo/lote.rs b/crates/tc2/src/i18n/catalogo/lote.rs
index fef17068..71d99a3f 100644
--- a/crates/tc2/src/i18n/catalogo/lote.rs
+++ b/crates/tc2/src/i18n/catalogo/lote.rs
@@ -17,6 +17,10 @@ crate::i18n::textos! {
         es: "la rama del lote tiene un commit que no es un merge del lote con lo revisado (commit=): el lote para y no abre el PR final; lo decide una persona",
         en: "the batch branch has a commit that is not a batch merge of reviewed work (commit=): the batch stops and does not open the final PR; a person decides",
     }
+    RAMA_AJENA {
+        es: "la rama del lote ya existe en origin y el lote no tiene diario: no es de este lote; elige otro --nombre o lo decide una persona",
+        en: "the batch branch already exists on origin and the batch has no log: it is not this batch's; choose another --nombre or a person decides",
+    }
     INTERFERIDA {
         es: "la rama de la tarea en origin ya no esta en el commit revisado: el lote para sin integrar",
         en: "the task branch on origin is no longer at the reviewed commit: the batch stops without merging",
diff --git a/crates/tc2/src/lib.rs b/crates/tc2/src/lib.rs
index e93ed391..4613e23b 100644
--- a/crates/tc2/src/lib.rs
+++ b/crates/tc2/src/lib.rs
@@ -366,15 +366,45 @@ fn base_de_la_rama_actual(
     };
     let leidas =
         estado::tareas(&vista, &estado::Estado::rutas(&vista)).map_err(|f| f.informe(op))?;
-    let base = leidas.iter().find_map(|(_, d)| match d {
-        Ok(tarea::Documento::Formato2(t, _)) if t.rama.as_deref() == Some(rama.as_str()) => {
-            t.base.clone()
-        }
-        _ => None,
-    });
+    let base = base_de_leidas(&leidas, &rama).map_err(|(id, error)| {
+        Informe::nuevo(op, Resultado::Rechazada)
+            .con("motivo", "tarea-ilegible")
+            .con("id", id.as_str())
+            .diagnostico(
+                Mensaje::nuevo(&i18n::catalogo::comun::TAREA_ILEGIBLE)
+                    .con("id", id)
+                    .con("error", error),
+            )
+    })?;
     Ok(git::en_origin(tarea::base_de(base.as_deref(), &rama)))
 }
 
+/// La clave `base:` de la tarea de `leidas` cuya `rama:` es `rama`. Falla
+/// cerrado (MEN-1 de la ronda 1 de TASK-086): si el `tarea.md` de la tarea
+/// cuyo ID lleva la rama (`<tipo>/task-nnn-...`) no se entiende, `Err((id,
+/// error))` en vez de caer a la base del prefijo.
+fn base_de_leidas(
+    leidas: &[estado::Leida],
+    rama: &str,
+) -> Result<Option<String>, (String, String)> {
+    let nombre = rama.split_once('/').map_or("", |(_, n)| n);
+    for (ruta, d) in leidas {
+        match d {
+            Ok(tarea::Documento::Formato2(t, _)) if t.rama.as_deref() == Some(rama) => {
+                return Ok(t.base.clone());
+            }
+            Ok(_) => {}
+            Err(e) => {
+                let id = ruta.split('/').next().unwrap_or_default();
+                if nombre.starts_with(&format!("{}-", id.to_lowercase())) {
+                    return Err((id.to_owned(), e.to_string()));
+                }
+            }
+        }
+    }
+    Ok(None)
+}
+
 /// `identidad [--json]` (F2-13) en la carpeta actual, con el terminal y los
 /// tokens del proceso.
 fn orden_identidad(args: &[String]) -> Informe {
@@ -752,6 +782,31 @@ fn orden_new(
 mod tests {
     use super::*;
 
+    /// MEN-1 de la ronda 1 de TASK-086: la base de la rama actual es la
+    /// `base:` de la tarea con esa `rama:`; sin tarea, `None` (el prefijo);
+    /// con el `tarea.md` de la tarea de la rama ilegible, error (no se cae a
+    /// `develop`), y uno ilegible de otra tarea no molesta.
+    #[test]
+    fn base_de_leidas_falla_cerrado() {
+        let mut t = tarea::Tarea::nueva("TASK-002", "Dos", "2026-11-30");
+        t.rama = Some("fix/task-002-dos".to_owned());
+        t.base = Some("lote/noche".to_owned());
+        let bien = tarea::Documento::Formato2(t, tarea::Cuerpo::plantilla());
+        let roto = || tarea::leer("---\nroto\n");
+        assert!(roto().is_err());
+        let leidas: Vec<estado::Leida> = vec![
+            ("TASK-001/tarea.md".to_owned(), roto()),
+            ("TASK-002/tarea.md".to_owned(), Ok(bien)),
+        ];
+        assert_eq!(
+            base_de_leidas(&leidas, "fix/task-002-dos"),
+            Ok(Some("lote/noche".to_owned()))
+        );
+        assert_eq!(base_de_leidas(&leidas, "fix/task-009-x"), Ok(None));
+        let r = base_de_leidas(&leidas, "feature/task-001-uno");
+        assert_eq!(r.map_err(|(id, _)| id), Err("TASK-001".to_owned()));
+    }
+
     #[test]
     fn new_sin_titulo_o_con_salto_de_linea_es_uso() {
         for (args, motivo) in [
diff --git a/crates/tc2/src/lote/mod.rs b/crates/tc2/src/lote/mod.rs
index 23c7b1ce..613c8dde 100644
--- a/crates/tc2/src/lote/mod.rs
+++ b/crates/tc2/src/lote/mod.rs
@@ -85,7 +85,7 @@ pub fn pedido_de(args: &[String]) -> Result<Pedido, &'static str> {
     }
     let ids = match resto.as_slice() {
         [] => return Err("sin-tareas"),
-        [r] if r.contains("..") => rango(r).ok_or("rango-invalido")?,
+        [r] if r.contains("..") => rango(r)?,
         lista => {
             let mut v: Vec<String> = Vec::new();
             for id in lista {
@@ -106,24 +106,31 @@ pub fn pedido_de(args: &[String]) -> Result<Pedido, &'static str> {
     Ok(Pedido { nombre, ids })
 }
 
-/// `TASK-a..TASK-b` con las mismas cifras y sin sufijo, `a <= b`.
-fn rango(r: &str) -> Option<Vec<String>> {
-    let (a, b) = r.split_once("..")?;
+/// `TASK-a..TASK-b` con las mismas cifras y sin sufijo, `a <= b`; el error
+/// es el `motivo=`: `rango-invalido` o, si pasa de [`MAX_TAREAS`],
+/// `demasiadas-tareas` (sin crear la lista).
+fn rango(r: &str) -> Result<Vec<String>, &'static str> {
     let cifras = |id: &str| -> Option<(usize, u64)> {
         let n = id.strip_prefix("TASK-")?;
         (crate::tarea::id_valido(id) && n.bytes().all(|c| c.is_ascii_digit()))
             .then(|| Some((n.len(), n.parse().ok()?)))
             .flatten()
     };
-    let ((ancho, desde), (ancho_b, hasta)) = (cifras(a)?, cifras(b)?);
-    if ancho != ancho_b || desde > hasta || hasta - desde >= MAX_TAREAS as u64 {
-        return None;
+    let par = r
+        .split_once("..")
+        .and_then(|(a, b)| Some((cifras(a)?, cifras(b)?)));
+    let Some(((ancho, desde), (ancho_b, hasta))) = par else {
+        return Err("rango-invalido");
+    };
+    if ancho != ancho_b || desde > hasta {
+        return Err("rango-invalido");
+    }
+    if hasta - desde >= MAX_TAREAS as u64 {
+        return Err("demasiadas-tareas");
     }
-    Some(
-        (desde..=hasta)
-            .map(|n| format!("TASK-{n:0ancho$}"))
-            .collect(),
-    )
+    Ok((desde..=hasta)
+        .map(|n| format!("TASK-{n:0ancho$}"))
+        .collect())
 }
 
 /// D2a de F1-16, mientras F1-8 A5 siga abierto: el lote no se lanza en una
@@ -276,7 +283,7 @@ impl<'a> Lote<'a> {
             }
             Some(_) => Vec::new(),
             None if rama_creada => {
-                return Ok(self.parar("rama-de-lote-ajena", Mensaje::nuevo(&txt::AJENOS)));
+                return Ok(self.parar("rama-de-lote-ajena", Mensaje::nuevo(&txt::RAMA_AJENA)));
             }
             None => Vec::new(),
         };
@@ -519,6 +526,11 @@ mod tests {
                 "id-repetido",
             ),
             (args(&["task-1", "--nombre", "n"]), "id-invalido"),
+            (
+                args(&["TASK-001..TASK-300", "--nombre", "n"]),
+                "demasiadas-tareas",
+            ),
+            (args(&["TASK-001..", "--nombre", "n"]), "rango-invalido"),
         ] {
             assert_eq!(pedido_de(&a), Err(m), "{a:?}");
         }
diff --git a/crates/tc2/src/lote/primer_padre.rs b/crates/tc2/src/lote/primer_padre.rs
index 18550ef8..d4fe92b3 100644
--- a/crates/tc2/src/lote/primer_padre.rs
+++ b/crates/tc2/src/lote/primer_padre.rs
@@ -75,3 +75,118 @@ pub fn integradas(
     }
     Ok(Ok(hechas))
 }
+
+#[cfg(test)]
+mod tests {
+    //! IMP-1 de la ronda 1 de TASK-086: cada guarda de procedencia con un
+    //! caso que solo ella para, sobre un repo git real pequeno (sin remoto:
+    //! la punta es una rama local).
+
+    use super::*;
+    use crate::git::prueba::{self, R, sh};
+    use crate::lote::diario::{Evento, INTEGRADA, Lanzar};
+
+    /// Repo con `develop` (un commit) y dos ramas de tarea que salen de el,
+    /// cada una con su fichero: `(raiz, desde, sha de t1, sha de t2)`.
+    fn repo(nombre: &str) -> R<(prueba::Carpeta, String, String, String)> {
+        let raiz = prueba::carpeta(nombre)?;
+        prueba::aislar(&raiz)?;
+        let r: &Path = &raiz;
+        sh(r, r, &["init", "-q", "-b", "develop"])?;
+        std::fs::write(r.join("base.txt"), "base\n")?;
+        sh(r, r, &["add", "."])?;
+        sh(r, r, &["commit", "-q", "-m", "base"])?;
+        let desde = sh(r, r, &["rev-parse", "HEAD"])?;
+        let mut shas = Vec::new();
+        for t in ["t1", "t2"] {
+            sh(r, r, &["checkout", "-q", "-b", t, "develop"])?;
+            std::fs::write(r.join(format!("{t}.txt")), "x\n")?;
+            sh(r, r, &["add", "."])?;
+            sh(r, r, &["commit", "-q", "-m", t])?;
+            shas.push(sh(r, r, &["rev-parse", "HEAD"])?);
+        }
+        sh(r, r, &["checkout", "-q", "-b", "lote/n", "develop"])?;
+        let t2 = shas.pop().ok_or("t2")?;
+        let t1 = shas.pop().ok_or("t1")?;
+        Ok((raiz, desde, t1, t2))
+    }
+
+    /// Merge `--no-ff` de `sha` en la rama actual con el trailer de `tarea`.
+    fn merge(r: &Path, sha: &str, tarea: &str) -> R<String> {
+        let m = format!("Integra {tarea}\n\nTarea: {tarea}");
+        sh(r, r, &["merge", "-q", "--no-ff", "-m", &m, sha])?;
+        sh(r, r, &["rev-parse", "HEAD"])
+    }
+
+    /// El diario de un lote de TASK-001 y TASK-002 desde `desde` con las
+    /// integraciones `(tarea, sha)`.
+    fn diario(desde: &str, integradas: &[(&str, &str)]) -> Diario {
+        let tareas = ["TASK-001".to_owned(), "TASK-002".to_owned()];
+        let mut d = Lanzar::nuevo("n", desde, &tareas, 0).diario;
+        for (id, sha) in integradas {
+            let mut e = Evento::nuevo(INTEGRADA, 0).de(id);
+            e.sha = Some((*sha).to_owned());
+            d.eventos.push(e);
+        }
+        d
+    }
+
+    fn integradas_de(r: &Path, d: &Diario) -> R<Result<Vec<String>, String>> {
+        let g = Git::nuevo().con_entorno(prueba::entorno(r));
+        integradas(&g, r, "lote", "lote/n", d).map_err(|i| i.linea().into())
+    }
+
+    /// El camino bueno: dos merges con su trailer y lo revisado.
+    #[test]
+    fn dos_merges_del_lote() -> R<()> {
+        let (raiz, desde, t1, t2) = repo("primer-padre-ok")?;
+        merge(&raiz, &t1, "TASK-001")?;
+        merge(&raiz, &t2, "TASK-002")?;
+        let d = diario(&desde, &[("TASK-001", &t1), ("TASK-002", &t2)]);
+        assert_eq!(
+            integradas_de(&raiz, &d)?,
+            Ok(vec!["TASK-001".to_owned(), "TASK-002".to_owned()])
+        );
+        Ok(())
+    }
+
+    /// Segundo padre que no es el sha que el diario anoto para la tarea
+    /// (un merge de una rama no revisada con trailer, padres y arbol
+    /// correctos): ajeno.
+    #[test]
+    fn segundo_padre_no_revisado_es_ajeno() -> R<()> {
+        let (raiz, desde, t1, _) = repo("primer-padre-segundo")?;
+        let m = merge(&raiz, &t1, "TASK-001")?;
+        let d = diario(&desde, &[("TASK-001", &desde)]);
+        assert_eq!(integradas_de(&raiz, &d)?, Err(corto(&m).to_owned()));
+        Ok(())
+    }
+
+    /// El mismo trailer dos veces, las dos con lo revisado: el segundo es
+    /// ajeno (una tarea se integra una sola vez).
+    #[test]
+    fn trailer_repetido_es_ajeno() -> R<()> {
+        let (raiz, desde, t1, t2) = repo("primer-padre-repetido")?;
+        merge(&raiz, &t1, "TASK-001")?;
+        let m = merge(&raiz, &t2, "TASK-001")?;
+        let d = diario(&desde, &[("TASK-001", &t1), ("TASK-001", &t2)]);
+        assert_eq!(integradas_de(&raiz, &d)?, Err(corto(&m).to_owned()));
+        Ok(())
+    }
+
+    /// Un merge con trailer, padres y lo revisado, pero con un cambio de mas
+    /// en su arbol (no el de `git merge-tree`): ajeno.
+    #[test]
+    fn arbol_distinto_del_merge_es_ajeno() -> R<()> {
+        let (raiz, desde, t1, _) = repo("primer-padre-arbol")?;
+        let r: &Path = &raiz;
+        sh(r, r, &["merge", "-q", "--no-ff", "--no-commit", &t1])?;
+        std::fs::write(r.join("colado.txt"), "x\n")?;
+        sh(r, r, &["add", "colado.txt"])?;
+        sh(r, r, &["commit", "-q", "-m", "Integra\n\nTarea: TASK-001"])?;
+        let m = sh(r, r, &["rev-parse", "HEAD"])?;
+        let d = diario(&desde, &[("TASK-001", &t1)]);
+        assert_eq!(integradas_de(r, &d)?, Err(corto(&m).to_owned()));
+        Ok(())
+    }
+}
diff --git a/crates/tc2/src/solape.rs b/crates/tc2/src/solape.rs
index 1311ad15..be65b129 100644
--- a/crates/tc2/src/solape.rs
+++ b/crates/tc2/src/solape.rs
@@ -730,8 +730,14 @@ mod tests {
     /// las lleva como en las vistas y por ID.
     #[test]
     fn en_curso_filtra_por_estado() {
+        // IMP-2 de la ronda 1 de TASK-086: la `base:` de una tarea de lote
+        // pasa a la ficha del solape.
+        let mut de_lote = doc("TASK-003", "en-revision", None, Some("feature/task-003-x"));
+        if let Documento::Formato2(t, _) = &mut de_lote {
+            t.base = Some("lote/noche".to_owned());
+        }
         let docs = [
-            doc("TASK-003", "en-revision", None, Some("feature/task-003-x")),
+            de_lote,
             doc(
                 "TASK-001",
                 "en-curso",
@@ -763,7 +769,7 @@ mod tests {
                     id: "TASK-003".to_owned(),
                     quien: "—".to_owned(),
                     rama: Some("feature/task-003-x".to_owned()),
-                    base: None,
+                    base: Some("lote/noche".to_owned()),
                     asignado: None,
                 },
             ]
diff --git a/crates/tc2/src/tarea/modelo.rs b/crates/tc2/src/tarea/modelo.rs
index 28073d5b..198905e4 100644
--- a/crates/tc2/src/tarea/modelo.rs
+++ b/crates/tc2/src/tarea/modelo.rs
@@ -77,7 +77,9 @@ pub const PREFIJO_LOTE: &str = "lote/";
 
 /// `lote/<nombre>` con un nombre de letras minusculas ASCII, cifras, `-`,
 /// `_` o `.`, que empieza por letra o cifra y no pasa de 64 caracteres: la
-/// rama de un lote (F4-7). Es lo unico que admite la clave `base:`.
+/// rama de un lote (F4-7). Es lo unico que admite la clave `base:`. Lo que
+/// `git check-ref-format` rechaza con esos caracteres (`..`, acabar en `.`
+/// o en `.lock`) se rechaza aqui, antes de escribir el diario.
 pub fn rama_de_lote_valida(rama: &str) -> bool {
     rama.strip_prefix(PREFIJO_LOTE).is_some_and(|n| {
         n.len() <= 64
@@ -85,6 +87,8 @@ pub fn rama_de_lote_valida(rama: &str) -> bool {
             && n.chars()
                 .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || "-_.".contains(c))
             && !n.contains("..")
+            && !n.ends_with('.')
+            && !n.ends_with(".lock")
     })
 }
 
@@ -1083,6 +1087,12 @@ mod tests {
             ("lote/a..b", false),
             ("lote/a/b", false),
             ("develop", false),
+            // MEN-1 de la ronda 1: lo que `git check-ref-format` rechaza.
+            ("lote/a.", false),
+            ("lote/x.lock", false),
+            ("lote/x.locks", true),
+            ("lote/.a", false),
+            ("lote/a@{1", false),
         ] {
             assert_eq!(rama_de_lote_valida(rama), vale, "{rama}");
         }
````

## Excluido del diff (7 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff c31ec7a2fcd1f00135adbbca9dbe8f78247e069d..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{02-en-curso => 03-en-revision}/TASK-086/planificacion/brainstorm/peticion-plan-1.md |    0
 tareas/{02-en-curso => 03-en-revision}/TASK-086/planificacion/plan-final.md                 |    0
 tareas/03-en-revision/TASK-086/revision/informe-revision-1-code-quality-reviewer.md         |   85 +++
 tareas/03-en-revision/TASK-086/revision/informe-revision-1-rust-wasm-reviewer.md            |  129 +++++
 tareas/03-en-revision/TASK-086/revision/peticion-revision-1-code-quality-reviewer.md        |  241 ++++++++
 tareas/03-en-revision/TASK-086/revision/peticion-revision-1-rust-wasm-reviewer.md           | 3030 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/{02-en-curso => 03-en-revision}/TASK-086/tarea.md                                    |   10 +-
 7 files changed, 3493 insertions(+), 2 deletions(-)
````

## Tests del diff (2 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff c31ec7a2fcd1f00135adbbca9dbe8f78247e069d..HEAD -- ":(literal)crates/tc2/tests/lote.rs" ":(literal)crates/tc2/tests/solape.rs"
````

````
crates/tc2/tests/lote.rs   | 66 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++--------
 crates/tc2/tests/solape.rs | 49 +++++++++++++++++++++++++++++++++++++++++++++++++
 2 files changed, 107 insertions(+), 8 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `rango` (crates/tc2/src/lote/mod.rs:112) ~ `Rango` (crates/tc2/src/estimacion/estimar.rs:51), `rango` (crates/tc2/src/estimacion/estimar.rs:131), `rango` (crates/tc2/src/grafo.rs:152) y 1 mas
- `repo` (crates/tc2/src/lote/primer_padre.rs:91) ~ `Repo` (crates/tc2/src/ciclo/mod.rs:384), `Repo` (crates/tc2/src/confianza/mod.rs:87), `repo` (crates/tc2/src/doctor/entorno.rs:83) y 5 mas

