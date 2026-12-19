# Peticion de revision — TASK-190 (ronda 2)

- Tarea: TASK-190 — Confianza de verificar con cierre vacio: fallar cerrado (F9-6 N1)
- Rama revisada: fix/task-190-confianza-de-verificar-con-cierre-vacio
- Rama base: develop
- Commit revisado (HEAD): a02a50260c17d2473f19a9968ba72c99ede09fbb
- Fecha: 2026-12-13
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-190 (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde 3d8bdd748fa219587c7a5e5ee8795f17e967b19d (el commit revisado en la ronda anterior)
- Alcance: verificacion acotada al diff de las correcciones (motivo: la ronda anterior pidio cambios (5 hallazgo(s)))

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

- tareas/03-en-revision/TASK-190/tarea.md
- tareas/03-en-revision/TASK-190/planificacion/
- crates/tc2/src/confianza/cierre.rs
- crates/tc2/src/confianza/mod.rs
- crates/tc2/src/i18n/catalogo/verificacion.rs
- crates/tc2/tests/fixtures/inyeccion/casos.json
- crates/tc2/tests/seguridad.rs
- crates/tc2/tests/verificar.rs
- docs/ci/verificacion-reutilizable.md

## Hallazgos de la ronda 1 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

Tus 2 hallazgo(s) MENOR de la ronda 1 no estan en la tabla: los comprueba quien coordina. No los revises de nuevo, ni el resto de la rama.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/tests/verificar.rs:956-958 (`una_confianza_antigua_con_cierre_vacio_ya_no_vale`) | informe-revision-1-code-quality-reviewer.md |

## Commits a revisar (git log 3d8bdd748fa219587c7a5e5ee8795f17e967b19d..HEAD)

````
a02a5026 chore(TASK-190): estado de los hallazgos y autorrevision de la ronda 1
139a1dec fix(TASK-190): ronda 1, la orden tiene que nombrar lo que ejecuta
71139aef chore(TASK-190): peticion de revision ronda 1
````

## Diff desde la ronda anterior (git diff 3d8bdd748fa219587c7a5e5ee8795f17e967b19d..HEAD)

````diff
diff --git a/crates/tc2/src/confianza/cierre.rs b/crates/tc2/src/confianza/cierre.rs
index 109f1523..dcfe9ed2 100644
--- a/crates/tc2/src/confianza/cierre.rs
+++ b/crates/tc2/src/confianza/cierre.rs
@@ -125,6 +125,23 @@ impl Indice {
     }
 }
 
+/// Si la orden nombra por ruta algun fichero versionado que se ejecuta: un
+/// script (`es_script`) o un binario `.exe`/`.com` (TASK-190, ronda 1 de
+/// revision: `sh chequeo README.md` nombra un fichero, pero no lo que
+/// ejecuta). Sin esto, y sin `confianza_incluye`, `confiar` se niega.
+pub fn nombra_ejecutable(indice: &Indice, orden: &str) -> bool {
+    !indice.por_nombre(orden).is_empty()
+        || candidatos(orden, "")
+            .iter()
+            .filter_map(|c| indice.versionado(c))
+            .any(|r| es_script(r) || es_binario(r))
+}
+
+fn es_binario(ruta: &str) -> bool {
+    let nombre = ruta.rsplit('/').next().unwrap_or(ruta).to_ascii_lowercase();
+    nombre.ends_with(".exe") || nombre.ends_with(".com")
+}
+
 fn es_script(ruta: &str) -> bool {
     let nombre = ruta.rsplit('/').next().unwrap_or(ruta);
     let ext = match nombre.rfind('.') {
diff --git a/crates/tc2/src/confianza/mod.rs b/crates/tc2/src/confianza/mod.rs
index 6c226f5d..1f9f8df6 100644
--- a/crates/tc2/src/confianza/mod.rs
+++ b/crates/tc2/src/confianza/mod.rs
@@ -198,9 +198,10 @@ pub fn estado(
     let mut c = Calculo::nuevo(repo, almacen, clave, orden, incluye, op, true)?;
     let estado = match &c.anterior {
         None => Estado::Nunca,
-        // Un cierre vacio no protege nada (TASK-190, N1): una entrada que
-        // guardo una version anterior asi ya no vale aunque la huella case.
-        Some(_) if c.cierre.ficheros.is_empty() => Estado::Cambiado,
+        // Un cierre que no cubre lo que se ejecuta no protege nada
+        // (TASK-190, N1): una entrada que guardo una version anterior asi ya
+        // no vale aunque la huella case.
+        Some(_) if insuficiente(repo, orden, incluye, &c.cierre).is_some() => Estado::Cambiado,
         Some(e) if e.huella == c.huella => Estado::Confiado,
         Some(_) => Estado::Cambiado,
     };
@@ -223,24 +224,50 @@ pub fn confiar(
     op: &str,
 ) -> Result<Evaluacion, Informe> {
     let mut c = Calculo::nuevo(repo, almacen, clave, orden, incluye, op, false)?;
-    // Falla cerrado (TASK-190, N1 de la auditoria externa): sin ningun
-    // fichero en el cierre, la huella solo cubre el texto de la orden y un
-    // cambio del codigo que ejecuta (`python -m x`, `cargo xtask`, `npm
-    // test`) seguiria confiado. No se guarda nada.
-    if c.cierre.ficheros.is_empty() {
-        return Err(Informe::nuevo(op, Resultado::Rechazada)
-            .con("motivo", "cierre-vacio")
+    // Falla cerrado (TASK-190, N1 de la auditoria externa): si el cierre no
+    // cubre lo que ejecuta la orden, la huella solo cubre su texto y un
+    // cambio de ese codigo (`python -m x`, `cargo xtask`, `npm test`)
+    // seguiria confiado. No se guarda nada.
+    if let Some(motivo) = insuficiente(repo, orden, incluye, &c.cierre) {
+        let i = Informe::nuevo(op, Resultado::Rechazada)
+            .con("motivo", motivo)
             .con("clave", clave)
             .diagnostico(
                 Mensaje::nuevo(&t::CIERRE_VACIO)
                     .con("clave", clave)
                     .con("ruta", crate::config::RUTA),
-            ));
+            );
+        let vacios = &c.cierre.globs_vacios;
+        return Err(if vacios.is_empty() {
+            i
+        } else {
+            i.con_lista("globs-sin-ficheros", vacios.clone())
+        });
     }
     c.guardar(clave, op)?;
     Ok(c.evaluacion(Estado::Confiado))
 }
 
+/// Por que el cierre de `orden` no cubre lo que ejecuta (TASK-190, N1):
+/// `sin-ejecutable` si no hay `confianza_incluye` y la orden no nombra por
+/// ruta ningun script ni binario versionado; `cierre-vacio` si, con
+/// `confianza_incluye`, no entra ningun fichero. `None` si lo cubre (con el
+/// limite de F1-8: lo que se llega por herramientas se declara aparte).
+fn insuficiente(
+    repo: &Repo,
+    orden: &str,
+    incluye: &[String],
+    cierre: &cierre::Cierre,
+) -> Option<&'static str> {
+    if incluye.is_empty() && !cierre::nombra_ejecutable(&repo.indice, orden) {
+        Some("sin-ejecutable")
+    } else if cierre.ficheros.is_empty() {
+        Some("cierre-vacio")
+    } else {
+        None
+    }
+}
+
 /// Lo que comparten [`estado`] y [`confiar`]: el almacen leido, la entrada
 /// anterior de la clave, el cierre calculado y su huella.
 struct Calculo {
diff --git a/crates/tc2/src/i18n/catalogo/verificacion.rs b/crates/tc2/src/i18n/catalogo/verificacion.rs
index 4f79c3d0..f3bab5a1 100644
--- a/crates/tc2/src/i18n/catalogo/verificacion.rs
+++ b/crates/tc2/src/i18n/catalogo/verificacion.rs
@@ -35,8 +35,8 @@ crate::i18n::textos! {
         en: "could not read a file of what the command runs: {error}",
     }
     CIERRE_VACIO {
-        es: "la orden de {clave} no nombra ningun fichero versionado que se pueda hashear (p. ej. cargo xtask, python -m x, npm test) y confiar solo en su texto dejaria ejecutar codigo cambiado: declara en confianza_incluye de {ruta} los ficheros que ejecuta (p. ej. «xtask/**» y «Cargo.lock») y vuelve a confiar",
-        en: "the {clave} command names no tracked file that can be hashed (e.g. cargo xtask, python -m x, npm test) and trusting only its text would let changed code run: list in confianza_incluye of {ruta} the files it runs (e.g. «xtask/**» and «Cargo.lock») and trust it again",
+        es: "lo confiado no cubriria lo que ejecuta la orden de {clave}: no nombra por ruta ningun script ni binario versionado (p. ej. cargo xtask, python -m x, npm test) o confianza_incluye no casa con ningun fichero, y un cambio de ese codigo seguiria confiado. Declara en confianza_incluye de {ruta} los ficheros que ejecuta (p. ej. «xtask/**» y «Cargo.lock») y vuelve a confiar",
+        en: "what is trusted would not cover what the {clave} command runs: it names no tracked script or binary by path (e.g. cargo xtask, python -m x, npm test) or confianza_incluye matches no file, and a change to that code would stay trusted. List in confianza_incluye of {ruta} the files it runs (e.g. «xtask/**» and «Cargo.lock») and trust it again",
     }
     GLOB_INVALIDO {
         es: "el glob «{glob}» de confianza_incluye no es valido ({error}) y no se confia ni se ejecuta nada: corrigelo en {ruta}",
diff --git a/docs/ci/verificacion-reutilizable.md b/docs/ci/verificacion-reutilizable.md
index fc0eda11..0918ac1e 100644
--- a/docs/ci/verificacion-reutilizable.md
+++ b/docs/ci/verificacion-reutilizable.md
@@ -454,7 +454,17 @@ tc2 verificar --perfil rapida --hook    # lo mismo, devuelto como lo espera el e
 trabajo** (D3a), calcula la huella de la orden (con la shell) y de lo que
 ejecuta (los scripts versionados que nombra y, a su vez, los que nombran
 estos, con `%~dp0` resuelto, más los globs de `confianza_incluye`) y la
-compara con la confiada:
+compara con la confiada.
+
+**Lo confiado tiene que cubrir lo que se ejecuta** (TASK-190, N1 de la
+auditoría externa): `tc2 confiar` se niega, sin guardar nada, si la orden no
+nombra por ruta ningún script ni binario versionado y no hay
+`confianza_incluye` (`motivo=sin-ejecutable`: `cargo xtask`, `python -m x`,
+`npm test` o `sh chequeo README.md`), o si `confianza_incluye` no casa con
+ningún fichero (`motivo=cierre-vacio`, con `globs-sin-ficheros=`). Una
+confianza que guardó una versión anterior en ese caso deja de valer
+(`confianza=cambiado`). Para esas órdenes se declaran en `confianza_incluye`
+los ficheros que ejecutan (p. ej. `xtask/**` y `Cargo.lock`).
 
 | Estado | Qué hace `tc2 verificar` |
 |---|---|
@@ -577,7 +587,9 @@ que no casa con ningún fichero versionado se avisa en `tc2 confiar`
 
 - No entra en el cierre el código al que se llega por herramientas
   (`build.rs`, tests, dependencias) ni lo que se carga por nombre de módulo y
-  no por ruta; eso se declara en `confianza_incluye`.
+  no por ruta; eso se declara en `confianza_incluye`. Si la orden no nombra
+  ningún script ni binario, `confiar` exige declararlo (arriba); si nombra
+  uno, lo demás que ejecute sigue siendo responsabilidad de quien confía.
 - Solo cuentan los ficheros **versionados**: un script sin versionar o
   ignorado que la orden llame se ejecuta sin entrar en la huella.
 - Un enlace simbólico a fichero se hashea por su destino; un enlace a
````

## Excluido del diff (7 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff 3d8bdd748fa219587c7a5e5ee8795f17e967b19d..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{02-en-curso => 03-en-revision}/TASK-190/planificacion/brainstorm/peticion-unificador-1.md |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-190/planificacion/plan-final.md                       |   0
 tareas/03-en-revision/TASK-190/revision/informe-revision-1-code-quality-reviewer.md               | 101 ++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/03-en-revision/TASK-190/revision/informe-revision-1-rust-wasm-reviewer.md                  |  56 ++++++++++++++++++++++++++++
 tareas/03-en-revision/TASK-190/revision/peticion-revision-1-code-quality-reviewer.md              |  87 +++++++++++++++++++++++++++++++++++++++++++
 tareas/03-en-revision/TASK-190/revision/peticion-revision-1-rust-wasm-reviewer.md                 | 189 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/{02-en-curso => 03-en-revision}/TASK-190/tarea.md                                          |  18 +++++++--
 7 files changed, 448 insertions(+), 3 deletions(-)
````

## Tests del diff (3 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff 3d8bdd748fa219587c7a5e5ee8795f17e967b19d..HEAD -- ":(literal)crates/tc2/tests/fixtures/inyeccion/casos.json" ":(literal)crates/tc2/tests/seguridad.rs" ":(literal)crates/tc2/tests/verificar.rs"
````

````
crates/tc2/tests/fixtures/inyeccion/casos.json |  2 +-
 crates/tc2/tests/seguridad.rs                  |  2 +-
 crates/tc2/tests/verificar.rs                  | 89 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++-----------------------------
 3 files changed, 62 insertions(+), 31 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

