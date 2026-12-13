# Peticion de revision — TASK-190 (ronda 3)

- Tarea: TASK-190 — Confianza de verificar con cierre vacio: fallar cerrado (F9-6 N1)
- Rama revisada: fix/task-190-confianza-de-verificar-con-cierre-vacio
- Rama base: develop
- Commit revisado (HEAD): 75f01e840f196dca8e3ea77c2baa5c0de977d6ff
- Fecha: 2026-12-13
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-190 (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde a02a50260c17d2473f19a9968ba72c99ede09fbb (el commit revisado en la ronda anterior)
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
informe de esta ronda (informe-revision-3-code-quality-reviewer.md), sin borrar la peticion.

## Contexto permitido

Lee solo esto: el enunciado y el plan de la tarea, y los ficheros de tu parte del diff.
Si necesitas algo mas, leelo y anotalo con su motivo en `## Lecturas fuera del
contexto permitido` de tu informe.

- tareas/03-en-revision/TASK-190/tarea.md
- tareas/03-en-revision/TASK-190/planificacion/
- crates/tc2/src/confianza/cierre.rs
- crates/tc2/src/confianza/mod.rs
- crates/tc2/src/i18n/catalogo/verificacion.rs
- crates/tc2/tests/verificar.rs
- docs/adr/F1-8-seguridad-modelo-de-amenazas.md
- docs/ci/verificacion-reutilizable.md

## Hallazgos de la ronda 2 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

Tus 2 hallazgo(s) MENOR de la ronda 2 no estan en la tabla: los comprueba quien coordina. No los revises de nuevo, ni el resto de la rama.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/tests/verificar.rs:954-1012 (`una_confianza_antigua_con_cierre_vacio_ya_no_vale`) | informe-revision-2-code-quality-reviewer.md |

## Commits a revisar (git log a02a50260c17d2473f19a9968ba72c99ede09fbb..HEAD)

````
75f01e84 chore(TASK-190): veredictos de la ronda 2 y ronda extra
4002153d fix(TASK-190): ronda 2, el test de la confianza antigua prueba la regla tambien en sh
e62112af fix(TASK-190): ronda 2, vale cualquier fichero nombrado que no sea de datos
6ad1cfa8 chore(TASK-190): peticion de revision ronda 2
````

## Diff desde la ronda anterior (git diff a02a50260c17d2473f19a9968ba72c99ede09fbb..HEAD)

````diff
diff --git a/crates/tc2/src/confianza/cierre.rs b/crates/tc2/src/confianza/cierre.rs
index dcfe9ed2..fe5934d6 100644
--- a/crates/tc2/src/confianza/cierre.rs
+++ b/crates/tc2/src/confianza/cierre.rs
@@ -125,30 +125,41 @@ impl Indice {
     }
 }
 
-/// Si la orden nombra por ruta algun fichero versionado que se ejecuta: un
-/// script (`es_script`) o un binario `.exe`/`.com` (TASK-190, ronda 1 de
-/// revision: `sh chequeo README.md` nombra un fichero, pero no lo que
-/// ejecuta). Sin esto, y sin `confianza_incluye`, `confiar` se niega.
+/// Si la orden nombra por ruta algun fichero versionado que puede ser lo que
+/// ejecuta: cualquiera que no sea de datos (`es_datos`). TASK-190: `sh
+/// chequeo README.md` nombra un fichero, pero no lo que ejecuta (ronda 1);
+/// `ruby tasks/build.rb` o `java -jar tools/x.jar` si (ronda 2). Sin esto, y
+/// sin `confianza_incluye`, `confiar` se niega. Es una heuristica: una orden
+/// que nombra otro fichero ejecutable y no el que corre (`python -m x
+/// tools/otro.bat`) pasa; ese limite es el de F1-8 y queda documentado.
 pub fn nombra_ejecutable(indice: &Indice, orden: &str) -> bool {
     !indice.por_nombre(orden).is_empty()
         || candidatos(orden, "")
             .iter()
             .filter_map(|c| indice.versionado(c))
-            .any(|r| es_script(r) || es_binario(r))
+            .any(|r| !es_datos(r))
 }
 
-fn es_binario(ruta: &str) -> bool {
-    let nombre = ruta.rsplit('/').next().unwrap_or(ruta).to_ascii_lowercase();
-    nombre.ends_with(".exe") || nombre.ends_with(".com")
+/// Extensiones de ficheros que una orden lee pero no ejecuta.
+const DATOS: &[&str] = &[
+    "md", "txt", "rst", "adoc", "json", "yml", "yaml", "toml", "lock", "csv", "tsv", "xml", "html",
+    "ini", "cfg", "conf", "log", "png", "jpg", "jpeg", "gif", "svg", "pdf",
+];
+
+fn es_datos(ruta: &str) -> bool {
+    DATOS.contains(&extension(ruta).as_str())
 }
 
-fn es_script(ruta: &str) -> bool {
+fn extension(ruta: &str) -> String {
     let nombre = ruta.rsplit('/').next().unwrap_or(ruta);
-    let ext = match nombre.rfind('.') {
+    match nombre.rfind('.') {
         Some(i) if i > 0 => nombre[i + 1..].to_ascii_lowercase(),
         _ => String::new(),
-    };
-    SCRIPT.contains(&ext.as_str())
+    }
+}
+
+fn es_script(ruta: &str) -> bool {
+    SCRIPT.contains(&extension(ruta).as_str())
 }
 
 /// Une `base` y `rel` y quita `.` y `..`. `None` si sale del arbol o es
diff --git a/crates/tc2/src/confianza/mod.rs b/crates/tc2/src/confianza/mod.rs
index 1f9f8df6..feff1efa 100644
--- a/crates/tc2/src/confianza/mod.rs
+++ b/crates/tc2/src/confianza/mod.rs
@@ -250,7 +250,7 @@ pub fn confiar(
 
 /// Por que el cierre de `orden` no cubre lo que ejecuta (TASK-190, N1):
 /// `sin-ejecutable` si no hay `confianza_incluye` y la orden no nombra por
-/// ruta ningun script ni binario versionado; `cierre-vacio` si, con
+/// ruta ningun fichero versionado que no sea de datos; `cierre-vacio` si, con
 /// `confianza_incluye`, no entra ningun fichero. `None` si lo cubre (con el
 /// limite de F1-8: lo que se llega por herramientas se declara aparte).
 fn insuficiente(
diff --git a/crates/tc2/src/i18n/catalogo/verificacion.rs b/crates/tc2/src/i18n/catalogo/verificacion.rs
index f3bab5a1..5c4a45f3 100644
--- a/crates/tc2/src/i18n/catalogo/verificacion.rs
+++ b/crates/tc2/src/i18n/catalogo/verificacion.rs
@@ -35,8 +35,8 @@ crate::i18n::textos! {
         en: "could not read a file of what the command runs: {error}",
     }
     CIERRE_VACIO {
-        es: "lo confiado no cubriria lo que ejecuta la orden de {clave}: no nombra por ruta ningun script ni binario versionado (p. ej. cargo xtask, python -m x, npm test) o confianza_incluye no casa con ningun fichero, y un cambio de ese codigo seguiria confiado. Declara en confianza_incluye de {ruta} los ficheros que ejecuta (p. ej. «xtask/**» y «Cargo.lock») y vuelve a confiar",
-        en: "what is trusted would not cover what the {clave} command runs: it names no tracked script or binary by path (e.g. cargo xtask, python -m x, npm test) or confianza_incluye matches no file, and a change to that code would stay trusted. List in confianza_incluye of {ruta} the files it runs (e.g. «xtask/**» and «Cargo.lock») and trust it again",
+        es: "lo confiado no cubriria lo que ejecuta la orden de {clave}: no nombra por ruta ningun fichero versionado que se ejecute (solo datos como .md o .json, o nada) (p. ej. cargo xtask, python -m x, npm test) o confianza_incluye no casa con ningun fichero, y un cambio de ese codigo seguiria confiado. Declara en confianza_incluye de {ruta} los ficheros que ejecuta (p. ej. «xtask/**» y «Cargo.lock») y vuelve a confiar",
+        en: "what is trusted would not cover what the {clave} command runs: it names no tracked runnable file by path (only data such as .md or .json, or nothing) (e.g. cargo xtask, python -m x, npm test) or confianza_incluye matches no file, and a change to that code would stay trusted. List in confianza_incluye of {ruta} the files it runs (e.g. «xtask/**» and «Cargo.lock») and trust it again",
     }
     GLOB_INVALIDO {
         es: "el glob «{glob}» de confianza_incluye no es valido ({error}) y no se confia ni se ejecuta nada: corrigelo en {ruta}",
diff --git a/docs/adr/F1-8-seguridad-modelo-de-amenazas.md b/docs/adr/F1-8-seguridad-modelo-de-amenazas.md
index aca228b0..14476933 100644
--- a/docs/adr/F1-8-seguridad-modelo-de-amenazas.md
+++ b/docs/adr/F1-8-seguridad-modelo-de-amenazas.md
@@ -950,3 +950,17 @@ Lo que no se ha comprobado:
 - **`tope_rondas` y `modo_flujo` del PR** solo se observan a través de `plan` (`modo`); `tope_rondas` lo leen `hallazgos`, que SEG-08 no ejecuta.
 - **SEG-09 no prueba que `finish` ignore la rama de estado**: el doble de la plataforma da las puertas ya evaluadas. Lo que prueba es que sin aprobación de persona `evaluar` espera y `finish` no mergea. Si `finish` leyera algún día `plan_aprobado`, este test no lo vería.
 - **La firma de `approve` no tiene consumidor en producción:** la aprobación del plan no es una puerta de la plataforma. La puerta es la aprobación del PR por una persona (`puertas::evaluar`, `aprobaciones >= 1`), que es lo que prueba SEG-09.
+
+## Adenda (TASK-190) — la confianza falla cerrada sin cierre
+
+La decisión 5 se endurece tras el hallazgo N1 de la auditoría externa
+(`docs/auditoria/AUDITORIA-EXTERNA-2026-12-13.md`): `tc2 confiar` se niega si
+la orden no nombra por ruta ningún fichero versionado que no sea de datos y
+no hay `confianza_incluye` (`motivo=sin-ejecutable`), o si
+`confianza_incluye` no casa con ningún fichero (`motivo=cierre-vacio`). Una
+confianza guardada antes en ese caso da `cambiado`. Riesgo residual aceptado:
+es una heurística sobre el texto de la orden; una orden que nombra otro
+fichero ejecutable y no el que corre (`python -m x tools/otro.bat`) se confía
+sin el código de `x`. Lo decide el valor por defecto de `confianza_incluye`,
+que queda para una tarea aparte. Detalle en
+`docs/ci/verificacion-reutilizable.md`.
diff --git a/docs/ci/verificacion-reutilizable.md b/docs/ci/verificacion-reutilizable.md
index 0918ac1e..a662413c 100644
--- a/docs/ci/verificacion-reutilizable.md
+++ b/docs/ci/verificacion-reutilizable.md
@@ -452,13 +452,13 @@ tc2 verificar --perfil rapida --hook    # lo mismo, devuelto como lo espera el e
 [F1-8](../adr/F1-8-seguridad-modelo-de-amenazas.md), decisión 5).
 `tc2 verificar` lee `verificacion` de `.taskcode/config.yml` **del árbol de
 trabajo** (D3a), calcula la huella de la orden (con la shell) y de lo que
-ejecuta (los scripts versionados que nombra y, a su vez, los que nombran
+ejecuta (los ficheros versionados que nombra y, a su vez, los que nombran
 estos, con `%~dp0` resuelto, más los globs de `confianza_incluye`) y la
 compara con la confiada.
 
 **Lo confiado tiene que cubrir lo que se ejecuta** (TASK-190, N1 de la
 auditoría externa): `tc2 confiar` se niega, sin guardar nada, si la orden no
-nombra por ruta ningún script ni binario versionado y no hay
+nombra por ruta ningún fichero versionado que se ejecute (solo datos como `.md` o `.json`, o nada) y no hay
 `confianza_incluye` (`motivo=sin-ejecutable`: `cargo xtask`, `python -m x`,
 `npm test` o `sh chequeo README.md`), o si `confianza_incluye` no casa con
 ningún fichero (`motivo=cierre-vacio`, con `globs-sin-ficheros=`). Una
@@ -588,8 +588,10 @@ que no casa con ningún fichero versionado se avisa en `tc2 confiar`
 - No entra en el cierre el código al que se llega por herramientas
   (`build.rs`, tests, dependencias) ni lo que se carga por nombre de módulo y
   no por ruta; eso se declara en `confianza_incluye`. Si la orden no nombra
-  ningún script ni binario, `confiar` exige declararlo (arriba); si nombra
-  uno, lo demás que ejecute sigue siendo responsabilidad de quien confía.
+  ningún fichero ejecutable, `confiar` exige declararlo (arriba); si nombra
+  uno, lo demás que ejecute sigue siendo responsabilidad de quien confía:
+  `python -m chequeo tools/otro.bat` se confía con `tools/otro.bat` en el
+  cierre y sin `chequeo.py` (heurística, no análisis de la orden).
 - Solo cuentan los ficheros **versionados**: un script sin versionar o
   ignorado que la orden llame se ejecuta sin entrar en la huella.
 - Un enlace simbólico a fichero se hashea por su destino; un enlace a
````

## Excluido del diff (5 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff a02a50260c17d2473f19a9968ba72c99ede09fbb..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/03-en-revision/TASK-190/revision/informe-revision-2-code-quality-reviewer.md  |  76 +++++++++++++++++++++++++++++
 tareas/03-en-revision/TASK-190/revision/informe-revision-2-rust-wasm-reviewer.md     |  94 ++++++++++++++++++++++++++++++++++++
 tareas/03-en-revision/TASK-190/revision/peticion-revision-2-code-quality-reviewer.md | 282 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/03-en-revision/TASK-190/revision/peticion-revision-2-rust-wasm-reviewer.md    | 282 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/03-en-revision/TASK-190/tarea.md                                              |  53 ++++++++++++++++++--
 5 files changed, 783 insertions(+), 4 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff a02a50260c17d2473f19a9968ba72c99ede09fbb..HEAD -- ":(literal)crates/tc2/tests/verificar.rs"
````

````
crates/tc2/tests/verificar.rs | 51 +++++++++++++++++++++++++++++++++------------------
 1 file changed, 33 insertions(+), 18 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `extension` (crates/tc2/src/confianza/cierre.rs:153) ~ `extension` (crates/distribucion/src/lib.rs:157)

