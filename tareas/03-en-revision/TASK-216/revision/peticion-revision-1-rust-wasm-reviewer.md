# Peticion de revision — TASK-216 (ronda 1)

- Tarea: TASK-216 — actualizar --informe tiene en cuenta las recuperaciones del legado
- Rama revisada: feature/task-216-actualizar-informe-tiene-en-cuenta-las-r
- Rama base: develop
- Commit revisado (HEAD): 3547948055fcc67658ddfd0123f6414c0665fd18
- Fecha: 2026-12-18
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-216 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-216/tarea.md
- tareas/03-en-revision/TASK-216/planificacion/
- crates/tc2/src/estado/mod.rs
- crates/tc2/src/i18n/catalogo/actualizar.rs
- crates/tc2/src/migrar/historia.rs
- crates/tc2/src/migrar/informe.rs
- crates/tc2/src/migrar/recuperar.rs
- crates/tc2/tests/actualizar_proyecto.rs

## Commits a revisar (git log develop..HEAD)

````
35479480 docs(TASK-216): resultado y autorrevision
2cb4bd2e style(TASK-216): prestamo innecesario en un test de anadidas
1708e111 docs(TASK-216): uso y referencia de --informe con las recuperaciones
db406234 test(TASK-216): informe con y sin recuperacion en git real
394d427f feat(TASK-216): el informe cuenta el legado de las recuperaciones
20fc97dc chore(TASK-216): tarea en curso
````

## Diff de tu dominio (6 fichero(s) de 8; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/estado/mod.rs b/crates/tc2/src/estado/mod.rs
index 6c7c5e70..981151e0 100644
--- a/crates/tc2/src/estado/mod.rs
+++ b/crates/tc2/src/estado/mod.rs
@@ -42,6 +42,7 @@ pub use frescura::{Frescura, Marca, Remoto, hace, sincronizado_texto};
 pub(crate) use lectura::referencia_de_lectura;
 pub use lectura::{Estado, Local, Vista, leer, leer_fresco, local_de, sincronizado_en};
 pub use montaje::{Previsto, montar, montar_bajo, montar_con, previsto};
+pub(crate) use pendientes::anotacion_de;
 pub use tareas::{
     Leida, cambio_de_fase, de_otra_persona, es_tarea_md, leidas, por_estado, tarea_de, tareas,
 };
diff --git a/crates/tc2/src/i18n/catalogo/actualizar.rs b/crates/tc2/src/i18n/catalogo/actualizar.rs
index edb39230..abf12e70 100644
--- a/crates/tc2/src/i18n/catalogo/actualizar.rs
+++ b/crates/tc2/src/i18n/catalogo/actualizar.rs
@@ -39,8 +39,8 @@ crate::i18n::textos! {
         en: "this tc2 speaks protocol {protocolo} and {rango} is required; it was installed by {gestor}: motivo=protocolo-incompatible arreglo=\"update tc2 with {gestor}\"",
     }
     USO_ACTUALIZAR {
-        es: "uso: actualizar --simular [--inventario <fichero>] [--config <fichero>] [--json] (plan de migracion del proyecto de la 0.16 a la 2.0, sin tocar nada; --config da los valores de la config de la 2.0 que la 0.16 no tiene) | actualizar --plan <hash> [--inventario <fichero>] [--config <fichero>] [--json] (aplica el plan si sigue siendo el de --simular y nada lo bloquea, y publica sus ramas para abrir el PR) | actualizar --deshacer [--json] (tras el merge del PR de la migracion, deja su revert en actualizar/deshacer y la rama de estado congelada, las publica sin forzar ni borrar nada y pide el PR del revert) | actualizar --informe --desde <sha> [--json] (sin escribir nada, compara por tarea, campo y fichero el commit <sha> de la 0.16 con lo que su migracion escribio en la rama de estado; sale con perdidos=0 o con cada perdido) | actualizar --simular --desde <sha> [--json] y actualizar --plan <hash> --desde <sha> [--json] (en un proyecto ya migrado desde <sha>, anade bajo legado: de cada tarea de la rama de estado las claves de la 0.16 que le faltan, sin tocar nada mas, en un commit sin forzar; si la rama de estado ya no es la simulada, para) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]",
-        en: "usage: actualizar --simular [--inventario <file>] [--config <file>] [--json] (migration plan of the project from 0.16 to 2.0, without touching anything; --config gives the 2.0 config values that 0.16 lacks) | actualizar --plan <hash> [--inventario <file>] [--config <file>] [--json] (applies the plan if it is still the one from --simular and nothing blocks it, and publishes its branches to open the PR) | actualizar --deshacer [--json] (after the merge of the migration PR, leaves its revert on actualizar/deshacer and the state branch frozen, publishes both without forcing or deleting anything and asks for the revert PR) | actualizar --informe --desde <sha> [--json] (without writing anything, compares task by task, field by field and file by file the 0.16 commit <sha> with what its migration wrote on the state branch; ends with perdidos=0 or with each lost item) | actualizar --simular --desde <sha> [--json] and actualizar --plan <hash> --desde <sha> [--json] (in a project already migrated from <sha>, adds under legado: of each task on the state branch the 0.16 keys it lacks, touching nothing else, in one commit without forcing; if the state branch is no longer the simulated one, it stops) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]",
+        es: "uso: actualizar --simular [--inventario <fichero>] [--config <fichero>] [--json] (plan de migracion del proyecto de la 0.16 a la 2.0, sin tocar nada; --config da los valores de la config de la 2.0 que la 0.16 no tiene) | actualizar --plan <hash> [--inventario <fichero>] [--config <fichero>] [--json] (aplica el plan si sigue siendo el de --simular y nada lo bloquea, y publica sus ramas para abrir el PR) | actualizar --deshacer [--json] (tras el merge del PR de la migracion, deja su revert en actualizar/deshacer y la rama de estado congelada, las publica sin forzar ni borrar nada y pide el PR del revert) | actualizar --informe --desde <sha> [--json] (sin escribir nada, compara por tarea, campo y fichero el commit <sha> de la 0.16 con lo que su migracion escribio en la rama de estado, mas las claves de legado: que anadieron despues las recuperaciones de <sha> (recuperaciones=N); sale con perdidos=0 o con cada perdido) | actualizar --simular --desde <sha> [--json] y actualizar --plan <hash> --desde <sha> [--json] (en un proyecto ya migrado desde <sha>, anade bajo legado: de cada tarea de la rama de estado las claves de la 0.16 que le faltan, sin tocar nada mas, en un commit sin forzar; si la rama de estado ya no es la simulada, para) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]",
+        en: "usage: actualizar --simular [--inventario <file>] [--config <file>] [--json] (migration plan of the project from 0.16 to 2.0, without touching anything; --config gives the 2.0 config values that 0.16 lacks) | actualizar --plan <hash> [--inventario <file>] [--config <file>] [--json] (applies the plan if it is still the one from --simular and nothing blocks it, and publishes its branches to open the PR) | actualizar --deshacer [--json] (after the merge of the migration PR, leaves its revert on actualizar/deshacer and the state branch frozen, publishes both without forcing or deleting anything and asks for the revert PR) | actualizar --informe --desde <sha> [--json] (without writing anything, compares task by task, field by field and file by file the 0.16 commit <sha> with what its migration wrote on the state branch, plus the legado: keys that the recoveries of <sha> added later (recuperaciones=N); ends with perdidos=0 or with each lost item) | actualizar --simular --desde <sha> [--json] and actualizar --plan <hash> --desde <sha> [--json] (in a project already migrated from <sha>, adds under legado: of each task on the state branch the 0.16 keys it lacks, touching nothing else, in one commit without forcing; if the state branch is no longer the simulated one, it stops) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]",
     }
     DESDE_NO_ES_COMMIT {
         es: "--desde {desde} no es un commit de este repo: da el de la 0.16 del que salio la migracion",
diff --git a/crates/tc2/src/migrar/historia.rs b/crates/tc2/src/migrar/historia.rs
index d5c9ae4c..4d1559c1 100644
--- a/crates/tc2/src/migrar/historia.rs
+++ b/crates/tc2/src/migrar/historia.rs
@@ -339,6 +339,28 @@ pub(super) fn trailer(base: &str) -> String {
     format!("Migrado-desde: {base}")
 }
 
+/// Nombre de la operacion de la recuperacion del legado en la rama de
+/// estado (TASK-212d): asunto `estado: recuperar-legado` y anotacion
+/// [`anotacion_recuperacion`].
+pub(super) const RECUPERAR_LEGADO: &str = "recuperar-legado";
+
+/// La anotacion (`Operacion: ...`) del commit de la recuperacion del legado
+/// de `base` con el plan `hash`: `recuperar-legado|<base>|<hash>`. La
+/// escribe la recuperacion y la lee [`es_recuperacion`] (TASK-216).
+pub(super) fn anotacion_recuperacion(base: &str, hash: &str) -> String {
+    format!("{RECUPERAR_LEGADO}|{base}|{hash}")
+}
+
+/// Si la anotacion `a` (la ultima linea `Operacion:` de un commit, ya sin
+/// el prefijo) es la de una recuperacion del legado de `base`: partida por
+/// `|`, el nombre es exactamente [`RECUPERAR_LEGADO`] y la base es `base`
+/// entera (una abreviatura u otra base no valen; decision de Carlos en
+/// TASK-216). El hash del plan no se mira.
+pub(super) fn es_recuperacion(a: &str, base: &str) -> bool {
+    let mut partes = a.split('|');
+    partes.next() == Some(RECUPERAR_LEGADO) && partes.next() == Some(base)
+}
+
 /// Si el mensaje del commit `c` tiene una linea que es `trailer` entera
 /// (sin los espacios de los lados): `Migrado-desde:` en [`raiz`] y
 /// `Deshace:` y `Congelada-por:` en `--deshacer` (TASK-200).
@@ -916,6 +938,28 @@ pub(super) mod tests {
         }
     }
 
+    /// TASK-216, decision 1 de Carlos: la anotacion de la recuperacion se
+    /// reconoce por su nombre exacto y la base entera, de ida y vuelta con
+    /// la que se escribe; otra base, una abreviatura, otro nombre o un
+    /// prefijo del nombre no.
+    #[test]
+    fn anotacion_de_recuperacion_ida_y_vuelta() {
+        let base = "0123456789abcdef0123456789abcdef01234567";
+        let a = anotacion_recuperacion(base, "h");
+        assert_eq!(a, format!("recuperar-legado|{base}|h"));
+        assert!(es_recuperacion(&a, base));
+        assert!(es_recuperacion(&format!("recuperar-legado|{base}"), base));
+        for no in [
+            format!("recuperar-legado|{}|h", &base[..12]),
+            format!("recuperar-legado|{base}0|h"),
+            format!("recuperar-legadox|{base}|h"),
+            format!("x-recuperar-legado|{base}|h"),
+            format!("anotar|{base}|h"),
+        ] {
+            assert!(!es_recuperacion(&no, base), "{no}");
+        }
+    }
+
     /// Un plan cuyo `hash` ya no es el del `tarea.md` sale `rechazada
     /// motivo=plan-distinto`; y si la rama de estado aparece entre
     /// `construir` y `fijar` sin ser antepasada (`adelantar` da `diverge`),
diff --git a/crates/tc2/src/migrar/informe.rs b/crates/tc2/src/migrar/informe.rs
index 8afd52ea..b249463a 100644
--- a/crates/tc2/src/migrar/informe.rs
+++ b/crates/tc2/src/migrar/informe.rs
@@ -13,6 +13,18 @@
 //! compara de lo leido, por su valor YAML (comillas, `null`/`~` y `\r\n` no
 //! son perdidas; un `"10"` que pasa a `10`, si).
 //!
+//! Las recuperaciones del legado de `<sha>` (TASK-212d) son una fuente mas,
+//! solo para `legado.<k>` de `TASK-NNN#k` (TASK-216, decisiones de Carlos):
+//! los commits de la misma ref que la migracion, por `--ancestry-path`
+//! detras de ella, cuya ultima linea `Operacion:` es la de la recuperacion
+//! de `<sha>` entero ([`historia::es_recuperacion`]); de cada uno, solo las
+//! claves de `legado:` que anade a cada `tarea.md` frente a su padre
+//! ([`anadidas`]), comparadas por su valor YAML como las demas. Varias se
+//! unen por tarea y clave; la linea dice cuantas con `recuperaciones=`.
+//! Cuerpo, config y ficheros se siguen comparando solo con la migracion.
+//! Fuera de alcance: los proyectos migrados sin trailer `Migrado-desde`
+//! (solo por la rama de formato 2), que ya salen `sin-migracion`.
+//!
 //! Capas puras: [`campos`] (cada clave del frontmatter y el cuerpo de una
 //! tarea, `TASK-NNN#clave`), [`config`] (cada clave de la config plana,
 //! `config#clave`, contra su copia en el legado) y [`ficheros`] (cada fichero
@@ -62,12 +74,15 @@ fn en<'a>(v: &'a Value, ruta: &[&str]) -> Option<&'a Value> {
 /// cuantas claves se compararon y las perdidas (`id#clave`, `id#cuerpo`).
 /// Cada clave vale si su valor esta, igual, donde la deja el catalogo
 /// ([`legado::en_tarea_2`]) o bajo `legado:` (el `estado` que no casa con
-/// la carpeta, fila 18). Un origen que no se lee se compara entero
-/// (`id#tarea.md`); un destino que no se lee lo pierde todo.
+/// la carpeta, fila 18), o entre las claves de legado que anadieron las
+/// recuperaciones (`recuperadas`, de [`anadidas`]), con el mismo valor. Un
+/// origen que no se lee se compara entero (`id#tarea.md`); un destino que
+/// no se lee lo pierde todo salvo lo recuperado.
 pub(super) fn campos(
     id: &str,
     origen: Option<&str>,
     destino: Option<&str>,
+    recuperadas: &[(String, Value)],
 ) -> (usize, Vec<String>) {
     let perdido = |c: &str| format!("{id}#{c}");
     let Some((claves, vo, cuerpo)) = origen.and_then(frontmatter) else {
@@ -84,15 +99,17 @@ pub(super) fn campos(
     let d = destino.and_then(frontmatter);
     let mut perdidos = Vec::new();
     for k in &claves {
-        let esta = match (vo.get(k), &d) {
-            (Some(valor), Some((_, vd, _))) => [
-                legado::en_tarea_2(k),
-                vec![crate::tarea::LEGADO, k.as_str()],
-            ]
-            .iter()
-            .any(|r| en(vd, r) == Some(valor)),
-            _ => false,
-        };
+        let esta = vo.get(k).is_some_and(|valor| {
+            let migrada = d.as_ref().is_some_and(|(_, vd, _)| {
+                [
+                    legado::en_tarea_2(k),
+                    vec![crate::tarea::LEGADO, k.as_str()],
+                ]
+                .iter()
+                .any(|r| en(vd, r) == Some(valor))
+            });
+            migrada || recuperadas.iter().any(|(rk, rv)| rk == k && rv == valor)
+        });
         if !esta {
             perdidos.push(perdido(k));
         }
@@ -103,6 +120,24 @@ pub(super) fn campos(
     (claves.len(), perdidos)
 }
 
+/// Las claves de `legado:` (con su valor YAML) que estan en el `tarea.md`
+/// `despues` (el del commit de una recuperacion) y no en `antes` (el de su
+/// padre): lo que anadio la recuperacion (decision 2 de Carlos en
+/// TASK-216). Una clave que ya estaba, aunque cambie de valor, no cuenta;
+/// un texto que no se lee no tiene legado.
+pub(super) fn anadidas(antes: Option<&str>, despues: Option<&str>) -> Vec<(String, Value)> {
+    let legado = |t: Option<&str>| {
+        t.and_then(frontmatter)
+            .and_then(|(_, v, _)| v.get(crate::tarea::LEGADO)?.as_object().cloned())
+            .unwrap_or_default()
+    };
+    let previo = legado(antes);
+    legado(despues)
+        .into_iter()
+        .filter(|(k, _)| !previo.contains_key(k))
+        .collect()
+}
+
 /// Las claves de la config plana de la 0.16 (`origen`, de
 /// [`formato2::plana_016`]) comparadas con su copia en el legado de la rama
 /// de estado (`destino`, el texto de `legado/.taskcode/config.yml`): las que
@@ -183,9 +218,15 @@ pub(super) fn ficheros(origen: &[Entrada], destino: &[Entrada]) -> (usize, Vec<S
 /// trailer de `base` ([`historia::trailer`]) con el asunto de
 /// [`historia::ASUNTO_FORMATO_2`], o el propio aplanado si la migracion no
 /// escribio ese commit. No mira la punta: lo de despues no es la migracion.
-/// Sin el, `rechazada motivo=sin-migracion`: `base` no es la base de ninguna
-/// migracion (la recuperacion lo exige antes de escribir, TASK-212d).
-pub(super) fn migracion(g: &Git, principal: &Path, base: &str) -> Result<String, Informe> {
+/// Devuelve el commit y la ref donde se encontro (TASK-216: en ella se
+/// buscan las recuperaciones). Sin el, `rechazada motivo=sin-migracion`:
+/// `base` no es la base de ninguna migracion (la recuperacion lo exige
+/// antes de escribir, TASK-212d).
+pub(super) fn migracion(
+    g: &Git,
+    principal: &Path,
+    base: &str,
+) -> Result<(String, String), Informe> {
     let rama = crate::huella::RAMA_ESTADO;
     let trailer = historia::trailer(base);
     for r in [
@@ -234,7 +275,7 @@ pub(super) fn migracion(g: &Git, principal: &Path, base: &str) -> Result<String,
                     *padres == aplanado && *asunto == historia::ASUNTO_FORMATO_2
                 })
                 .map_or(aplanado, |(h, _, _)| h);
-            return Ok(formato2.to_owned());
+            return Ok((formato2.to_owned(), r));
         }
     }
     Err(rechazada(
@@ -245,9 +286,48 @@ pub(super) fn migracion(g: &Git, principal: &Path, base: &str) -> Result<String,
     ))
 }
 
+/// Los commits de recuperacion del legado de `base` en la ref `rama`
+/// detras de la migracion `m` (`--ancestry-path m..rama`, la misma ref
+/// donde se encontro `m`): los que tienen `recuperar-legado` en el mensaje
+/// y cuya ultima linea `Operacion:` ([`crate::estado::anotacion_de`]) es la
+/// de la recuperacion de `base` entero ([`historia::es_recuperacion`]).
+fn recuperaciones(
+    g: &Git,
+    principal: &Path,
+    base: &str,
+    m: &str,
+    rama: &str,
+) -> Result<Vec<String>, Informe> {
+    let candidatos = git::exigir(
+        g,
+        principal,
+        NOMBRE,
+        Subcomando::Log,
+        &[
+            "--ancestry-path",
+            "--format=%H",
+            "--fixed-strings",
+            &format!("--grep={}", historia::RECUPERAR_LEGADO),
+            "--end-of-options",
+            &format!("{m}..{rama}"),
+        ],
+    )?;
+    let mut v = Vec::new();
+    for c in candidatos.lines().map(str::trim).filter(|l| !l.is_empty()) {
+        let mensaje = ge::mensaje_de(g, principal, NOMBRE, c)?;
+        if crate::estado::anotacion_de(&mensaje)
+            .is_some_and(|a| historia::es_recuperacion(&a, base))
+        {
+            v.push(c.to_owned());
+        }
+    }
+    Ok(v)
+}
+
 /// Lo que cuenta el informe: los recuentos del origen y lo perdido.
 #[derive(Default)]
 struct Recuento {
+    recuperaciones: usize,
     tareas: usize,
     campos: usize,
     config: usize,
@@ -281,8 +361,10 @@ fn evaluar(g: &Git, dir: &Path, desde: &str) -> Result<Informe, Informe> {
     }
     let plana = formato2::plana_016(texto_config.as_deref().unwrap_or_default())
         .map_err(super::config_016)?;
-    let m = migracion(g, &principal, &base)?;
+    let (m, rama) = migracion(g, &principal, &base)?;
+    let recs = recuperaciones(g, &principal, &base, &m, &rama)?;
     let mut r = Recuento {
+        recuperaciones: recs.len(),
         tareas: tareas.len(),
         config: plana.len(),
         ..Recuento::default()
@@ -293,9 +375,18 @@ fn evaluar(g: &Git, dir: &Path, desde: &str) -> Result<Informe, Informe> {
         .map(|t| format!("{}/{TAREA_MD}", t.id))
         .collect();
     let refs: Vec<&str> = rutas.iter().map(String::as_str).collect();
+    // Lo que anadio cada recuperacion, unido por tarea (y clave en `campos`).
+    let mut recuperadas: Vec<Vec<(String, Value)>> = vec![Vec::new(); tareas.len()];
+    for c in &recs {
+        let antes = ge::leer_blobs(g, &principal, NOMBRE, &format!("{c}^"), &refs)?;
+        let despues = ge::leer_blobs(g, &principal, NOMBRE, c, &refs)?;
+        for ((de_tarea, a), d) in recuperadas.iter_mut().zip(antes).zip(despues) {
+            de_tarea.extend(anadidas(a.as_deref(), d.as_deref()));
+        }
+    }
     let escritas = ge::leer_blobs(g, &principal, NOMBRE, &m, &refs)?;
-    for (t, escrita) in tareas.iter().zip(escritas) {
-        let (n, perdidos) = campos(&t.id, t.texto.as_deref(), escrita.as_deref());
+    for ((t, escrita), recuperada) in tareas.iter().zip(escritas).zip(&recuperadas) {
+        let (n, perdidos) = campos(&t.id, t.texto.as_deref(), escrita.as_deref(), recuperada);
         r.campos += n;
         r.perdidos.extend(perdidos);
     }
@@ -345,6 +436,7 @@ fn informe(r: &Recuento, base: &str, m: &str) -> Informe {
     .con("informe", "si")
     .con("desde", base)
     .con("migracion", m)
+    .con("recuperaciones", r.recuperaciones.to_string())
     .con("tareas", r.tareas.to_string())
     .con("campos", r.campos.to_string())
     .con("config", r.config.to_string())
@@ -383,7 +475,10 @@ mod tests {
     /// cuerpo cambiado si, cada una con su nombre; sin destino, todo.
     #[test]
     fn campos_por_valor() {
-        assert_eq!(campos("TASK-010", Some(ORIGEN), Some(DESTINO)), (8, vec![]));
+        assert_eq!(
+            campos("TASK-010", Some(ORIGEN), Some(DESTINO), &[]),
+            (8, vec![])
+        );
         for (de, a, perdido) in [
             ("sprint: 4\n", "", "sprint"),
             ("titulo: \"Diez\"", "titulo: \"Once\"", "titulo"),
@@ -396,25 +491,110 @@ mod tests {
             let d = DESTINO.replacen(de, a, 1);
             assert_ne!(d, DESTINO, "{de}");
             assert_eq!(
-                campos("TASK-010", Some(ORIGEN), Some(&d)),
+                campos("TASK-010", Some(ORIGEN), Some(&d), &[]),
                 (8, vec![format!("TASK-010#{perdido}")]),
                 "{de}"
             );
         }
-        let (n, todo) = campos("TASK-010", Some(ORIGEN), None);
+        let (n, todo) = campos("TASK-010", Some(ORIGEN), None, &[]);
         assert_eq!((n, todo.len()), (8, 9), "{todo:?}");
         // Un origen que no se lee se compara entero.
-        assert_eq!(campos("TASK-011", Some("x\n"), Some("x\n")), (0, vec![]));
         assert_eq!(
-            campos("TASK-011", Some("x\n"), Some("y\n")),
+            campos("TASK-011", Some("x\n"), Some("x\n"), &[]),
+            (0, vec![])
+        );
+        assert_eq!(
+            campos("TASK-011", Some("x\n"), Some("y\n"), &[]),
             (0, vec!["TASK-011#tarea.md".to_owned()])
         );
         assert_eq!(
-            campos("TASK-011", None, None),
+            campos("TASK-011", None, None, &[]),
             (0, vec!["TASK-011#tarea.md".to_owned()])
         );
     }
 
+    /// TASK-216, decisiones 2 y 3 de Carlos, capa `campos`: lo recuperado
+    /// salva una clave que la migracion no escribio solo con el mismo valor
+    /// YAML (`"1"` frente a `1` sigue siendo perdida) y solo esa clave: no
+    /// el cuerpo ni otra clave.
+    #[test]
+    fn campos_con_lo_recuperado() {
+        let sin = DESTINO
+            .replacen("  revision_codex: true\n", "", 1)
+            .replacen("  zonas: \"1\"\n", "", 1)
+            .replacen("Diez.\r\n", "Diez.\n", 1);
+        assert_eq!(
+            campos("TASK-010", Some(ORIGEN), Some(&sin), &[]),
+            (
+                8,
+                vec![
+                    "TASK-010#revision_codex".to_owned(),
+                    "TASK-010#zonas".to_owned(),
+                    "TASK-010#cuerpo".to_owned(),
+                ]
+            )
+        );
+        let rec = |pares: &[(&str, Value)]| -> Vec<(String, Value)> {
+            pares
+                .iter()
+                .map(|(k, v)| ((*k).to_owned(), v.clone()))
+                .collect()
+        };
+        let buenas = rec(&[
+            ("revision_codex", Value::Bool(true)),
+            ("zonas", Value::String("1".to_owned())),
+        ]);
+        assert_eq!(
+            campos("TASK-010", Some(ORIGEN), Some(&sin), &buenas),
+            (8, vec!["TASK-010#cuerpo".to_owned()])
+        );
+        let otro_valor = rec(&[
+            ("revision_codex", Value::Bool(false)),
+            ("zonas", Value::from(1)),
+        ]);
+        assert_eq!(
+            campos("TASK-010", Some(ORIGEN), Some(&sin), &otro_valor),
+            (
+                8,
+                vec![
+                    "TASK-010#revision_codex".to_owned(),
+                    "TASK-010#zonas".to_owned(),
+                    "TASK-010#cuerpo".to_owned(),
+                ]
+            )
+        );
+    }
+
+    /// TASK-216, decision 2 de Carlos: de una recuperacion solo cuentan las
+    /// claves de `legado:` que no estaban en el padre, con su valor; las que
+    /// ya estaban (aunque cambien) no, y sin `legado:` o sin texto, nada.
+    #[test]
+    fn anadidas_solo_lo_nuevo_del_legado() {
+        let antes = DESTINO.replacen("  zonas: \"1\"\n", "", 1);
+        let despues = antes.replacen(
+            "  revision_codex: true\n",
+            "  revision_codex: false\n  zonas: \"1\"\n  nueva: 10\n",
+            1,
+        );
+        assert_eq!(
+            anadidas(Some(&antes), Some(&despues)),
+            [
+                ("nueva".to_owned(), Value::from(10)),
+                ("zonas".to_owned(), Value::String("1".to_owned())),
+            ]
+        );
+        assert!(anadidas(Some(&antes), Some(&antes)).is_empty());
+        assert_eq!(anadidas(None, Some(DESTINO)).len(), 3);
+        assert!(anadidas(Some(DESTINO), None).is_empty());
+        let sin_legado = DESTINO.replacen(
+            "legado:\n  estado: planificada\n  revision_codex: true\n  zonas: \"1\"\n",
+            "",
+            1,
+        );
+        assert_ne!(sin_legado, DESTINO);
+        assert!(anadidas(None, Some(&sin_legado)).is_empty());
+    }
+
     /// C2 de TASK-212c, capa `config`: cada clave contra la copia del
     /// legado, con su valor; las perdidas como `config#clave` (decision de
     /// Carlos), todas si no hay copia o la 0.16 no la leeria.
diff --git a/crates/tc2/src/migrar/recuperar.rs b/crates/tc2/src/migrar/recuperar.rs
index a8de1e44..7b0855db 100644
--- a/crates/tc2/src/migrar/recuperar.rs
+++ b/crates/tc2/src/migrar/recuperar.rs
@@ -39,9 +39,6 @@ use crate::i18n::catalogo::actualizar as txt;
 use crate::i18n::{Idioma, Mensaje};
 use crate::tarea::{Documento, LEGADO};
 
-/// Nombre de la operacion en la rama de estado (commit y anotacion).
-const OPERACION: &str = "recuperar-legado";
-
 /// Clase de las lineas `accion` de la recuperacion.
 const CLASE: &str = "legado-tarea";
 
@@ -239,11 +236,11 @@ struct RecuperarLegado {
 
 impl Operacion for RecuperarLegado {
     fn nombre(&self) -> &str {
-        OPERACION
+        historia::RECUPERAR_LEGADO
     }
 
     fn anotacion(&self) -> String {
-        format!("{OPERACION}|{}|{}", self.base, self.hash)
+        historia::anotacion_recuperacion(&self.base, &self.hash)
     }
 
     fn exige_red(&self) -> bool {
````

## Excluido del diff (8 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-216/tarea.md                                                                        | 43 -------------------------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-216/planificacion/brainstorm/peticion-brainstorm-arquitectura-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-216/planificacion/brainstorm/peticion-brainstorm-riesgos-1.md      |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-216/planificacion/brainstorm/peticion-unificador-1.md              |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-216/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md   |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-216/planificacion/brainstorm/salida-brainstorm-riesgos-1.md        |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-216/planificacion/plan-final.md                                    |  0
 tareas/02-en-curso/TASK-216/tarea.md                                                                         | 65 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 8 files changed, 65 insertions(+), 43 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/actualizar_proyecto.rs"
````

````
crates/tc2/tests/actualizar_proyecto.rs | 141 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++-
 1 file changed, 140 insertions(+), 1 deletion(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `es_recuperacion` (crates/tc2/src/migrar/historia.rs:359) ~ `Recuperacion` (crates/tc2/src/migrar/recuperar.rs:61)
- `recuperaciones` (crates/tc2/src/migrar/informe.rs:294) ~ `Recuperacion` (crates/tc2/src/migrar/recuperar.rs:61)

