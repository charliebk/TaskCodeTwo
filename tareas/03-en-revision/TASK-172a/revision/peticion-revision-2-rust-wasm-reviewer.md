# Peticion de revision — TASK-172a (ronda 2)

- Tarea: TASK-172a — pausa con worktree, push, nota y reanudar (parte a de TASK-172)
- Rama revisada: feature/task-172-f3-14-parar-una-tarea-guardando-todos-su
- Rama base: develop
- Commit revisado (HEAD): 49b987ac0a6fd668e7187850ab4f375618306dcd
- Fecha: 2026-12-01
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-172a (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde 074f8730530895893cf61d1d42011803605a013c (el commit revisado en la ronda anterior)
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

- tareas/03-en-revision/TASK-172a/tarea.md
- tareas/03-en-revision/TASK-172a/planificacion/
- crates/tc2/src/ciclo/mod.rs
- crates/tc2/src/ciclo/operacion.rs
- crates/tc2/src/git/guardar.rs
- crates/tc2/src/git/mod.rs
- crates/tc2/src/i18n/catalogo/ciclo.rs
- crates/tc2/src/tarea/cuerpo.rs
- crates/tc2/tests/ciclo.rs

## Hallazgos de la ronda 1 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

Tus 1 hallazgo(s) MENOR de la ronda 1 no estan en la tabla: los comprueba quien coordina. No los revises de nuevo, ni el resto de la rama.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/git/guardar.rs:33 | informe-revision-1-rust-wasm-reviewer.md |
| IMP-2 | IMPORTANTE | corregido | crates/tc2/src/ciclo/mod.rs:411 | informe-revision-1-rust-wasm-reviewer.md |
| IMP-3 | IMPORTANTE | corregido | crates/tc2/tests/ciclo.rs:698 | informe-revision-1-rust-wasm-reviewer.md |

## Commits a revisar (git log 074f8730530895893cf61d1d42011803605a013c..HEAD)

````
49b987ac docs(TASK-172a): ronda 1, estado de los hallazgos
da1fb49e fix(TASK-172a): ronda 1, mas patrones de secreto, push fallido no sale ok, tests de renombrado, rama atrasada, revision y dueno, retomada con SHA valido
cb5861f6 chore(TASK-172a): peticion de revision ronda 1
````

## Diff desde la ronda anterior (git diff 074f8730530895893cf61d1d42011803605a013c..HEAD)

````diff
diff --git a/crates/tc2/src/ciclo/mod.rs b/crates/tc2/src/ciclo/mod.rs
index 2b7e7d9a..0a6ea94f 100644
--- a/crates/tc2/src/ciclo/mod.rs
+++ b/crates/tc2/src/ciclo/mod.rs
@@ -360,18 +360,18 @@ struct Trabajo {
     /// Punta antes de guardar: la que vio la revision, si estaba en ella.
     antes: String,
     /// Como acabo el push de la rama.
-    push: Resultado,
+    push: Informe,
 }
 
 impl Trabajo {
     /// La linea de la pausa con `trabajo=guardado|limpio`, `trabajo-commit=`
-    /// y `push=`; en revision y con commit nuevo, `revision=desfasada` y el
-    /// commit revisado (`revisado=`).
+    /// y el push ([`con_push`]); en revision y con commit nuevo,
+    /// `revision=desfasada` y el commit revisado (`revisado=`).
     fn en(&self, i: Informe, en_revision: bool) -> Informe {
-        let mut i = i
+        let i = i
             .con("trabajo", if self.guardado { "guardado" } else { "limpio" })
-            .con("trabajo-commit", corto(&self.commit))
-            .con("push", valor_push(self.push));
+            .con("trabajo-commit", corto(&self.commit));
+        let mut i = con_push(i, &self.push, &self.commit);
         if self.guardado && en_revision {
             i = i
                 .con("revision", "desfasada")
@@ -381,6 +381,33 @@ impl Trabajo {
     }
 }
 
+/// El push de la rama de la tarea en la linea de `pausa` o `reanudar`:
+/// `push=` ([`valor_push`]), `publicado=si|no` y, si fallo con motivo,
+/// `push-motivo=`. Un push rechazado, denegado o con error no lo arregla un
+/// reintento (sin force): si la orden habia salido bien, toma el resultado
+/// del push (con su codigo de salida) y un diagnostico que dice que el
+/// trabajo (`commit`) queda solo en este clon, con lo que diria `tc2 push`
+/// (IMP-2 de la ronda 1). Sin red no cambia el resultado: lo publica la
+/// siguiente `pausa` o `reanudar` con red.
+fn con_push(i: Informe, push: &Informe, commit: &str) -> Informe {
+    let publicado = push.resultado.es_exito();
+    let mut i = i
+        .con("push", valor_push(push.resultado))
+        .con("publicado", if publicado { "si" } else { "no" });
+    if let (false, Some(m)) = (publicado, push.valor("motivo")) {
+        i = i.con("push-motivo", m);
+    }
+    if !publicado && push.resultado != Resultado::Sinred && i.resultado.es_exito() {
+        i.resultado = push.resultado;
+        i = i.diagnostico(
+            Mensaje::nuevo(&txt::TRABAJO_SIN_PUBLICAR)
+                .con("commit", corto(commit))
+                .con_mensaje("causa", push.mensaje()),
+        );
+    }
+    i
+}
+
 /// `push=` de la linea: `ok`, `al-dia`, `pendiente` (sin red: lo publica la
 /// siguiente `pausa` o `reanudar` con red) o el resultado del fallo
 /// (`rechazada`, `denegada`, `error`).
@@ -396,7 +423,9 @@ fn valor_push(r: Resultado) -> &'static str {
 /// Guarda todo el trabajo del worktree `wt` en un commit de su rama
 /// ([`git::guardar_todo`]) y la publica sin force ([`git::push`]). Un
 /// rechazo de `guardar_todo` corta sin escribir nada; un push que falla no:
-/// el commit queda en local y se dice en `push=`.
+/// el commit queda en local y la fila se escribe igual (el plan ordena
+/// commit, push y fila; quien reanude en otra copia falla cerrado sin el
+/// commit, [`commit_disponible`]), pero la linea lo dice ([`con_push`]).
 fn guardar_trabajo(g: &Git, wt: &Path, id: &str) -> Result<Trabajo, Informe> {
     let antes = git::commit_de(g, wt, PAUSA, "HEAD")?.unwrap_or_default();
     let guardado = git::guardar_todo(g, wt, &mensaje_de_trabajo(id));
@@ -406,7 +435,7 @@ fn guardar_trabajo(g: &Git, wt: &Path, id: &str) -> Result<Trabajo, Informe> {
         _ => return Err(guardado.renombrado(PAUSA)),
     };
     let commit = git::commit_de(g, wt, PAUSA, "HEAD")?.unwrap_or_default();
-    let push = git::push(g, wt, &git::ESPERAS_PUSH).resultado;
+    let push = git::push(g, wt, &git::ESPERAS_PUSH);
     Ok(Trabajo {
         commit,
         guardado,
@@ -462,10 +491,18 @@ fn paso_reanudar(e: &Entorno<'_>, id: &str) -> Result<Informe, Informe> {
     let previa = estado::tarea_de(&vista, id)
         .ok()
         .filter(|(_, c)| c.en_pausa());
-    let retomada = previa
-        .as_ref()
-        .and_then(|(_, c)| c.retomada())
-        .unwrap_or_default();
+    let retomada = match previa.as_ref().map(|(_, c)| c.retomada()) {
+        Some(Err(malo)) => {
+            // MEN-1 de la ronda 1: sin un SHA no hay nada que comprobar en
+            // origin; reanudar no sigue a ciegas.
+            let malo: String = malo.chars().take(40).collect();
+            return Err(Informe::nuevo(REANUDAR, Resultado::Rechazada)
+                .con("motivo", "retomada-ilegible")
+                .diagnostico(Mensaje::nuevo(&txt::RETOMADA_ILEGIBLE).con("commit", malo)));
+        }
+        Some(Ok(r)) => r.unwrap_or_default(),
+        None => Retomada::default(),
+    };
     let rama = previa.as_ref().and_then(|(t, _)| t.rama.clone());
     if let (Some(sha), Some(rama)) = (&retomada.commit, &rama) {
         commit_disponible(g, e.dir, rama, sha)?;
@@ -487,14 +524,14 @@ fn paso_reanudar(e: &Entorno<'_>, id: &str) -> Result<Informe, Informe> {
     let Some((t, c)) = levantada else {
         return Ok(i);
     };
-    let retomada = c.retomada().unwrap_or_default();
+    let retomada = c.retomada().ok().flatten().unwrap_or_default();
     let rama = t.rama.clone();
     i = i.con("fase", t.estado.as_str());
     if let Some(n) = &retomada.nota {
         i = i.con("nota", n.as_str());
     }
     Ok(match (&retomada.commit, &rama) {
-        (Some(_), Some(rama)) => con_rama_recuperada(i, g, e.dir, id, rama),
+        (Some(sha), Some(rama)) => con_rama_recuperada(i, g, e.dir, id, (rama, sha)),
         _ => i,
     })
 }
@@ -539,8 +576,15 @@ fn commit_disponible(g: &Git, dir: &Path, rama: &str, sha: &str) -> Result<(), I
 /// Tras reanudar una pausa con commit de trabajo: la rama y el worktree de
 /// la tarea en este clon ([`git::reanudar`] crea lo que falte:
 /// `worktree=recuperado`; si no puede, `worktree=no-recuperado` con
-/// `worktree-motivo=`) y el push de la rama que quedo pendiente (`push=`).
-fn con_rama_recuperada(i: Informe, g: &Git, dir: &Path, id: &str, rama: &str) -> Informe {
+/// `worktree-motivo=`) y el push de la rama que quedo pendiente
+/// ([`con_push`], con el commit de trabajo `sha`).
+fn con_rama_recuperada(
+    i: Informe,
+    g: &Git,
+    dir: &Path,
+    id: &str,
+    (rama, sha): (&str, &str),
+) -> Informe {
     let no_recuperado = |i: Informe, motivo: &str| {
         i.con("worktree", "no-recuperado")
             .con("worktree-motivo", motivo)
@@ -560,10 +604,7 @@ fn con_rama_recuperada(i: Informe, g: &Git, dir: &Path, id: &str, rama: &str) ->
     match git::localizar_principal(g, dir) {
         Ok(p) => {
             let wt = p.join(git::CARPETA_WORKTREES).join(id);
-            i.con(
-                "push",
-                valor_push(git::push(g, &wt, &git::ESPERAS_PUSH).resultado),
-            )
+            con_push(i, &git::push(g, &wt, &git::ESPERAS_PUSH), sha)
         }
         Err(_) => i,
     }
diff --git a/crates/tc2/src/ciclo/operacion.rs b/crates/tc2/src/ciclo/operacion.rs
index c373e207..8a59b7cd 100644
--- a/crates/tc2/src/ciclo/operacion.rs
+++ b/crates/tc2/src/ciclo/operacion.rs
@@ -260,8 +260,8 @@ impl Operacion for Pausar {
             return Ok(self.base.escribir(t, cuerpo, PAUSA));
         }
         // Ya en pausa: sin fila nueva; solo lo nuevo de la retomada (otro
-        // commit de trabajo u otra nota).
-        let antes = cuerpo.retomada().unwrap_or_default();
+        // commit de trabajo u otra nota). Una ilegible se reescribe entera.
+        let antes = cuerpo.retomada().ok().flatten().unwrap_or_default();
         let nueva = Retomada {
             commit: self
                 .retomada
@@ -446,7 +446,7 @@ mod tests {
         let pausada = texto(&pausa.aplicar(&s));
         let c = Cuerpo::leer(&pausada);
         assert!(c.en_pausa());
-        assert_eq!(c.retomada(), Some(r(&c1, Some("seguir por C3"))));
+        assert_eq!(c.retomada(), Ok(Some(r(&c1, Some("seguir por C3")))));
         assert!(pausada.ends_with(&fila("pausa")), "{pausada}");
         let s = estado(&[("TASK-001", pausada.clone())]);
         let otra = Pausar::nueva("TASK-001", &ana(), false, AHORA).con_retomada(r(&c2, None));
@@ -461,7 +461,7 @@ mod tests {
         assert_eq!(vuelta, repetida.clone() + &fila("reanudar"));
         let s = estado(&[("TASK-001", vuelta)]);
         let sin = texto(&Pausar::nueva("TASK-001", &ana(), false, AHORA).aplicar(&s));
-        assert_eq!(Cuerpo::leer(&sin).retomada(), None);
+        assert_eq!(Cuerpo::leer(&sin).retomada(), Ok(None));
         assert!(nota_valida("seguir por C3") && !nota_valida("a | b") && !nota_valida("a\nb"));
     }
 
diff --git a/crates/tc2/src/git/guardar.rs b/crates/tc2/src/git/guardar.rs
index d1a325a3..f0979e7c 100644
--- a/crates/tc2/src/git/guardar.rs
+++ b/crates/tc2/src/git/guardar.rs
@@ -28,11 +28,14 @@ pub fn guardar(git: &Git, dir: &Path, mensaje: &str, rutas: &[&str]) -> Informe
 
 /// Nombres de fichero que [`guardar_todo`] no publica nunca (TASK-172a): se
 /// comparan con el ultimo componente de la ruta, sin distinguir mayusculas.
-/// `*.x` casa con lo que acaba en `.x`; `x.*`, con lo que empieza por `x.`;
-/// el resto, con el nombre exacto. Salvo [`EXCEPCIONES_SECRETO`].
+/// Cada `*` casa con cualquier texto (tambien vacio): `*.x` con lo que
+/// acaba en `.x`, `x*` con lo que empieza por `x`, `a*b` con lo que empieza
+/// por `a` y acaba en `b`; sin `*`, el nombre exacto. Salvo
+/// [`EXCEPCIONES_SECRETO`].
 pub const PATRONES_SECRETO: &[&str] = &[
     ".env",
     ".env.*",
+    ".envrc",
     "*.pem",
     "*.key",
     "*.p12",
@@ -41,44 +44,76 @@ pub const PATRONES_SECRETO: &[&str] = &[
     "*.keystore",
     "*.kdbx",
     "*.ppk",
-    "id_rsa",
-    "id_dsa",
-    "id_ecdsa",
-    "id_ed25519",
+    "*.gpg",
+    "*.tfvars",
+    "*.tfstate",
+    "*.tfstate.*",
+    "id_rsa*",
+    "id_dsa*",
+    "id_ecdsa*",
+    "id_ed25519*",
     ".netrc",
     "_netrc",
     ".npmrc",
     ".pypirc",
     ".git-credentials",
+    ".htpasswd",
+    "credentials",
     "credentials.json",
+    "service-account*.json",
     "secrets.json",
     "secrets.yaml",
     "secrets.yml",
 ];
 
-/// Plantillas sin secretos que casan con [`PATRONES_SECRETO`] y si se
-/// guardan.
-pub const EXCEPCIONES_SECRETO: &[&str] = &[".env.example", ".env.sample", ".env.template"];
+/// Carpetas cuyo contenido [`guardar_todo`] no publica nunca: casan con
+/// cualquier componente de directorio de la ruta (no con el nombre del
+/// fichero), sin distinguir mayusculas. Las excepciones no valen dentro.
+pub const DIRECTORIOS_SECRETO: &[&str] = &[".env", ".aws", ".ssh", ".gnupg", "secrets"];
+
+/// Nombres sin secretos que casan con [`PATRONES_SECRETO`] y si se guardan:
+/// plantillas de `.env` y claves publicas (`*.pub`). Misma forma que los
+/// patrones.
+pub const EXCEPCIONES_SECRETO: &[&str] = &[".env.example", ".env.sample", ".env.template", "*.pub"];
 
 /// Tamano maximo de un fichero que guarda [`guardar_todo`], en bytes (5 MiB):
 /// lo que pasa de ahi es un binario o un volcado que no va en la rama.
 pub const TAMANO_MAX: u64 = 5 * 1024 * 1024;
 
-/// Si el nombre de `ruta` casa con [`PATRONES_SECRETO`].
-fn es_secreto(ruta: &str) -> bool {
-    let nombre = ruta.rsplit('/').next().unwrap_or(ruta).to_lowercase();
-    if EXCEPCIONES_SECRETO.contains(&nombre.as_str()) {
+/// Si `nombre` (en minusculas) casa con `patron` (forma de
+/// [`PATRONES_SECRETO`]).
+fn casa(patron: &str, nombre: &str) -> bool {
+    let mut partes = patron.split('*');
+    let primera = partes.next().unwrap_or_default();
+    let Some(mut resto) = nombre.strip_prefix(primera) else {
         return false;
-    }
-    PATRONES_SECRETO.iter().any(|p| {
-        if let Some(fin) = p.strip_prefix('*') {
-            nombre.ends_with(fin)
-        } else if let Some(inicio) = p.strip_suffix('*') {
-            nombre.starts_with(inicio)
-        } else {
-            nombre == *p
+    };
+    let siguientes: Vec<&str> = partes.collect();
+    let Some((ultima, medias)) = siguientes.split_last() else {
+        // Sin `*`: el nombre exacto.
+        return resto.is_empty();
+    };
+    for m in medias {
+        match resto.find(m) {
+            Some(i) => resto = &resto[i + m.len()..],
+            None => return false,
         }
-    })
+    }
+    resto.ends_with(ultima)
+}
+
+/// Si `ruta` (relativa, con `/`) esta en una carpeta de
+/// [`DIRECTORIOS_SECRETO`] o su nombre casa con [`PATRONES_SECRETO`] sin
+/// casar con [`EXCEPCIONES_SECRETO`].
+fn es_secreto(ruta: &str) -> bool {
+    let ruta = ruta.to_lowercase();
+    let mut partes: Vec<&str> = ruta.split('/').collect();
+    let nombre = partes.pop().unwrap_or_default();
+    if partes.iter().any(|d| DIRECTORIOS_SECRETO.contains(d)) {
+        return true;
+    }
+    !EXCEPCIONES_SECRETO.iter().any(|p| casa(p, nombre))
+        && PATRONES_SECRETO.iter().any(|p| casa(p, nombre))
 }
 
 /// Guarda en un commit todo el trabajo del worktree de `dir` con `mensaje`
@@ -370,30 +405,94 @@ fn relativa_a_la_raiz(prefijo: &str, ruta: &str) -> Option<String> {
 
 #[cfg(test)]
 mod tests {
-    use super::{entradas_con_origen, es_secreto, relativa_a_la_raiz};
+    use super::{
+        DIRECTORIOS_SECRETO, EXCEPCIONES_SECRETO, PATRONES_SECRETO, casa, entradas_con_origen,
+        es_secreto, relativa_a_la_raiz,
+    };
+
+    /// Un nombre de ejemplo que casa con `patron`: cada `*` por `x` (y, si
+    /// el patron empieza o acaba en `*`, tambien con texto delante o detras).
+    fn ejemplos(patron: &str) -> Vec<String> {
+        let base = patron.replace('*', "x");
+        let mut v = vec![base.clone(), patron.replace('*', "")];
+        if patron.contains('*') {
+            v.push(patron.replacen('*', "algo.largo", 1).replace('*', ""));
+        }
+        v.retain(|e| !e.is_empty());
+        v
+    }
 
-    /// TASK-172a: los patrones de secreto por el nombre del fichero, sin
-    /// distinguir mayusculas, con las plantillas de `.env` fuera.
+    /// TASK-172a (IMP-1 de la ronda 1): cada patron para (con mayusculas y en
+    /// una subcarpeta), cada carpeta de secretos para lo que haya dentro,
+    /// cada excepcion pasa, y los casos que publico la sonda del revisor se
+    /// paran.
     #[test]
     fn patrones_de_secreto() {
+        for p in PATRONES_SECRETO {
+            for e in ejemplos(p) {
+                // `*.pub` es excepcion: un ejemplo que acabe asi no cuenta.
+                if casa("*.pub", &e) {
+                    continue;
+                }
+                assert!(es_secreto(&e), "{p}: {e}");
+                assert!(es_secreto(&format!("a/b/{}", e.to_uppercase())), "{p}: {e}");
+            }
+        }
+        for d in DIRECTORIOS_SECRETO {
+            for dentro in [
+                format!("{d}/x.txt"),
+                format!("a/{d}/b/README.md"),
+                format!("{}/config", d.to_uppercase()),
+                format!("{d}/id_rsa.pub"),
+            ] {
+                assert!(es_secreto(&dentro), "{d}: {dentro}");
+            }
+        }
+        for p in EXCEPCIONES_SECRETO {
+            for e in ejemplos(p) {
+                assert!(!es_secreto(&e), "{p}: {e}");
+            }
+        }
+        // La sonda de la ronda 1 (todos se publicaban) y otros obvios.
         for s in [
-            ".env",
+            ".envrc",
+            ".aws/credentials",
+            "terraform.tfvars",
+            "a.tfstate",
+            "a.tfstate.backup",
+            ".env/x",
+            "secrets/db.txt",
+            "service-account.json",
+            "service-account-prod.json",
+            "claves.gpg",
+            ".htpasswd",
+            "id_rsa.bak",
+            "id_ed25519.old",
+            "credentials",
+            ".ssh/config",
+            ".gnupg/pubring.kbx",
             "conf/.ENV.local",
-            "a/b/servidor.pem",
-            "clave.KEY",
-            "id_ed25519",
-            ".git-credentials",
-            "infra/secrets.yaml",
+            "cert.P12",
+            "cert.pfx",
+            ".netrc",
+            ".npmrc",
+            ".pypirc",
         ] {
             assert!(es_secreto(s), "{s}");
         }
         for no in [
             ".env.example",
-            "src/env.rs",
+            "conf/.env.sample",
+            "id_rsa.pub",
             "id_ed25519.pub",
+            "src/env.rs",
             "keys.rs",
             "README.md",
             "secretos.md",
+            "docs/secrets.md",
+            "credentials.md",
+            "environment/x.txt",
+            "a.tf",
         ] {
             assert!(!es_secreto(no), "{no}");
         }
diff --git a/crates/tc2/src/git/mod.rs b/crates/tc2/src/git/mod.rs
index 125c2131..74567a46 100644
--- a/crates/tc2/src/git/mod.rs
+++ b/crates/tc2/src/git/mod.rs
@@ -23,7 +23,9 @@ mod worktree;
 
 pub use diff::{diff_tarea, ficheros_de_rama};
 pub use estado::{Cambio, Sello};
-pub use guardar::{EXCEPCIONES_SECRETO, PATRONES_SECRETO, TAMANO_MAX, guardar, guardar_todo};
+pub use guardar::{
+    DIRECTORIOS_SECRETO, EXCEPCIONES_SECRETO, PATRONES_SECRETO, TAMANO_MAX, guardar, guardar_todo,
+};
 pub use puerto::{ErrorGit, Git, PREFIJO_REFS_PROPIAS, SalidaCruda, SalidaGit, Subcomando};
 pub use rama::{
     comprobar_id, comprobar_id_salvo, crear_rama_y_worktree, fechas_de_ramas, ids_con_rama,
diff --git a/crates/tc2/src/i18n/catalogo/ciclo.rs b/crates/tc2/src/i18n/catalogo/ciclo.rs
index ea4b26b9..d5a820e5 100644
--- a/crates/tc2/src/i18n/catalogo/ciclo.rs
+++ b/crates/tc2/src/i18n/catalogo/ciclo.rs
@@ -38,6 +38,14 @@ crate::i18n::textos! {
         es: "la nota de retomada no puede estar vacia ni llevar saltos de linea, caracteres de control o |, y tiene como mucho {max} caracteres",
         en: "the resume note cannot be empty or contain line breaks, control characters or |, and has at most {max} characters",
     }
+    TRABAJO_SIN_PUBLICAR {
+        es: "el trabajo de la pausa queda en el commit {commit} solo en este clon, sin publicar: {causa}",
+        en: "the work saved by the pause stays in commit {commit} only in this clone, not published: {causa}",
+    }
+    RETOMADA_ILEGIBLE {
+        es: "la seccion ## Retomada no tiene un SHA de commit completo ({commit}): reanudar no puede comprobar que el trabajo de la pausa esta publicado; vuelve a pausar desde el clon que lo tiene",
+        en: "the ## Retomada section does not hold a full commit SHA ({commit}): resuming cannot check that the work saved by the pause is published; pause again from the clone that has it",
+    }
     COMMIT_NO_PUBLICADO {
         es: "el trabajo de la pausa (commit {commit}) no esta en origin/{rama} ni en este clon: publicalo con tc2 pausa o tc2 reanudar desde el clon que lo tiene antes de reanudar aqui",
         en: "the work saved by the pause (commit {commit}) is neither on origin/{rama} nor in this clone: publish it with tc2 pausa or tc2 reanudar from the clone that has it before resuming here",
diff --git a/crates/tc2/src/tarea/cuerpo.rs b/crates/tc2/src/tarea/cuerpo.rs
index 2c21c3b7..9456b010 100644
--- a/crates/tc2/src/tarea/cuerpo.rs
+++ b/crates/tc2/src/tarea/cuerpo.rs
@@ -252,18 +252,27 @@ impl Cuerpo {
     }
 
     /// Lo que dejo la ultima `tc2 pausa` para retomar la tarea (TASK-172a),
-    /// leido de `## Retomada`; sin esa seccion, `None`.
-    pub fn retomada(&self) -> Option<Retomada> {
-        let s = self.seccion(RETOMADA)?;
+    /// leido de `## Retomada`; sin esa seccion, `Ok(None)`. Un commit que no
+    /// es un SHA completo ([`crate::git::es_sha`]; p. ej. `develop`, editado a
+    /// mano) no es una retomada valida: `Err` con ese texto, y quien reanuda
+    /// falla cerrado (MEN-1 de la ronda 1).
+    pub fn retomada(&self) -> Result<Option<Retomada>, String> {
+        let Some(s) = self.seccion(RETOMADA) else {
+            return Ok(None);
+        };
         let mut r = Retomada::default();
         for l in s.texto.lines() {
             if let Some(c) = l.strip_prefix(COMMIT_RETOMADA) {
-                r.commit = Some(c.trim().to_owned());
+                let c = c.trim();
+                if !crate::git::es_sha(c) {
+                    return Err(c.to_owned());
+                }
+                r.commit = Some(c.to_owned());
             } else if let Some(n) = l.strip_prefix(NOTA_RETOMADA) {
                 r.nota = Some(n.to_owned());
             }
         }
-        Some(r)
+        Ok(Some(r))
     }
 
     /// Escribe `## Retomada` con `r` (la reescribe si ya estaba; si no, va
@@ -564,7 +573,7 @@ mod tests {
     fn retomada_antes_de_transiciones_ida_y_vuelta() {
         let mut c = Cuerpo::plantilla();
         c.anadir_transicion(&T);
-        assert_eq!(c.retomada(), None);
+        assert_eq!(c.retomada(), Ok(None));
         let r = Retomada {
             commit: Some("a".repeat(40)),
             nota: Some("seguir por el test | de C3".to_owned()),
@@ -579,19 +588,19 @@ mod tests {
             "{t}"
         );
         assert!(t.ends_with(FILA), "{t}");
-        assert_eq!(Cuerpo::leer(&t).retomada(), Some(r));
+        assert_eq!(Cuerpo::leer(&t).retomada(), Ok(Some(r)));
         let solo_nota = Retomada {
             commit: None,
             nota: Some("otra".to_owned()),
         };
         c.poner_retomada(&solo_nota);
-        assert_eq!(c.retomada(), Some(solo_nota));
+        assert_eq!(c.retomada(), Ok(Some(solo_nota)));
         assert_eq!(
             c.secciones.iter().filter(|s| s.titulo == RETOMADA).count(),
             1
         );
         c.poner_retomada(&Retomada::default());
-        assert_eq!(c.retomada(), None);
+        assert_eq!(c.retomada(), Ok(None));
         assert_eq!(c.escribir(), format!("{PLANTILLA}{FILA}"));
         // Sin `## Transiciones`, al final.
         let mut c = Cuerpo::leer("## Objetivo\nx");
@@ -605,6 +614,24 @@ mod tests {
         );
     }
 
+    /// MEN-1 de la ronda 1: un commit de `## Retomada` que no es un SHA
+    /// completo (editado a mano: una rama, uno corto, uno en mayusculas) no
+    /// es una retomada valida.
+    #[test]
+    fn retomada_con_commit_que_no_es_sha_no_vale() {
+        for malo in ["develop", "abc1234", &"A".repeat(40), ""] {
+            let c = Cuerpo::leer(&format!(
+                "## Retomada\n\n- commit: {malo}\n- nota: n\n\n## Transiciones\n"
+            ));
+            assert_eq!(c.retomada(), Err(malo.to_owned()), "{malo}");
+        }
+        let c = Cuerpo::leer(&format!("## Retomada\n\n- commit: {}\n", "b".repeat(40)));
+        assert_eq!(
+            c.retomada().map(|r| r.and_then(|r| r.commit)),
+            Ok(Some("b".repeat(40)))
+        );
+    }
+
     /// TASK-081 (D2a): la ultima fila fechada de `## Transiciones`, tambien
     /// una `pausa`; sin filas, ni cabecera ni separador cuentan; una fila de
     /// otra seccion, tampoco.
````

## Excluido del diff (9 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff 074f8730530895893cf61d1d42011803605a013c..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{02-en-curso => 03-en-revision}/TASK-172a/planificacion/brainstorm/peticion-brainstorm-arquitectura-1.md |    0
 tareas/{02-en-curso => 03-en-revision}/TASK-172a/planificacion/brainstorm/peticion-brainstorm-riesgos-1.md      |    0
 tareas/{02-en-curso => 03-en-revision}/TASK-172a/planificacion/brainstorm/peticion-unificador-1.md              |    0
 tareas/{02-en-curso => 03-en-revision}/TASK-172a/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md   |    0
 tareas/{02-en-curso => 03-en-revision}/TASK-172a/planificacion/brainstorm/salida-brainstorm-riesgos-1.md        |    0
 tareas/{02-en-curso => 03-en-revision}/TASK-172a/planificacion/plan-final.md                                    |    0
 tareas/03-en-revision/TASK-172a/revision/informe-revision-1-rust-wasm-reviewer.md                               |  119 ++++++++
 tareas/03-en-revision/TASK-172a/revision/peticion-revision-1-rust-wasm-reviewer.md                              | 1193 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/{02-en-curso => 03-en-revision}/TASK-172a/tarea.md                                                       |   11 +-
 9 files changed, 1320 insertions(+), 3 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff 074f8730530895893cf61d1d42011803605a013c..HEAD -- ":(literal)crates/tc2/tests/ciclo.rs"
````

````
crates/tc2/tests/ciclo.rs | 172 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 1 file changed, 172 insertions(+)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `ejemplos` (crates/tc2/src/git/guardar.rs:415) ~ `ejemplo` (crates/tc2/src/progreso/fichero.rs:256), `ejemplo` (crates/tc2/src/progreso/lote.rs:306), `ejemplo` (crates/tc2/tests/actualizar_cli.rs:46) y 1 mas

