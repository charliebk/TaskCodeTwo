# Peticion de revision — TASK-180a (ronda 1)

- Tarea: TASK-180a — tc2 carril y workflow que publica el check carril (parte a de TASK-180)
- Rama revisada: fix/task-180-publicar-el-check-carril-en-ci
- Rama base: develop
- Commit revisado (HEAD): 28aa5f5552f0c34327fc314f84f31ef2c268d8ca
- Fecha: 2026-12-09
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-180a (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-180a/tarea.md
- tareas/03-en-revision/TASK-180a/planificacion/
- crates/tc2/src/i18n/catalogo/seleccion.rs
- crates/tc2/src/lib.rs
- crates/tc2/src/seleccion/carril.rs
- crates/tc2/src/seleccion/mod.rs
- crates/tc2/src/seleccion/orden.rs
- crates/tc2/tests/carril.rs
- crates/tc2/tests/plataforma.rs
- xtask/src/workflows.rs

## Commits a revisar (git log develop..HEAD)

````
28aa5f55 chore(TASK-180a): autorrevision
b19216a4 test(TASK-180a): carril con rutas por encima de la tarea y sin nada
40797500 feat(TASK-180a): tc2 carril y workflow que publica el check carril
22fa57cb chore(TASK-180a): tarea en curso
````

## Diff de tu dominio (8 fichero(s) de 12; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/i18n/catalogo/seleccion.rs b/crates/tc2/src/i18n/catalogo/seleccion.rs
index dd63b137..461e9718 100644
--- a/crates/tc2/src/i18n/catalogo/seleccion.rs
+++ b/crates/tc2/src/i18n/catalogo/seleccion.rs
@@ -1,6 +1,19 @@
-//! Mensajes de `tc2 revisoras` (F6-3) y `tc2 seleccion` (F4-6).
+//! Mensajes de `tc2 revisoras` (F6-3), `tc2 seleccion` (F4-6) y `tc2 carril`
+//! (TASK-180a).
 
 crate::i18n::textos! {
+    USO_CARRIL {
+        es: "uso: carril [--json] --rutas <fichero|-> [--nul] [--tarea TASK-NNN]",
+        en: "usage: carril [--json] --rutas <file|-> [--nul] [--tarea TASK-NNN]",
+    }
+    QUE_CARRIL {
+        es: "Da el carril efectivo de un cambio (rutas y tarea) con la politica de la base; es lo que publica el check carril.",
+        en: "Gives the effective lane of a change (paths and task) with the base policy; it is what the carril check publishes.",
+    }
+    CARRIL_RUTA_INVALIDA {
+        es: "una ruta del cambio no vale (con `..` o vacia): no se calcula el carril",
+        en: "a path of the change is not valid (with `..` or empty): the lane is not computed",
+    }
     USO_REVISORAS {
         es: "uso: revisoras [--json] --rutas <fichero|-> [--nul] [--tarea TASK-NNN] [--carril <carril>] [--complejidad <nivel>] [--plugin <nombre>=<carpeta>]... [--informe <fichero> --seccion <salida> [--artefacto <nombre>]] [--ronda <n>] [--detalle <salida.json>]",
         en: "usage: revisoras [--json] --rutas <file|-> [--nul] [--tarea TASK-NNN] [--carril <lane>] [--complejidad <level>] [--plugin <name>=<folder>]... [--informe <file> --seccion <output> [--artefacto <name>]] [--ronda <n>] [--detalle <output.json>]",
diff --git a/crates/tc2/src/lib.rs b/crates/tc2/src/lib.rs
index 48414e24..e6b32011 100644
--- a/crates/tc2/src/lib.rs
+++ b/crates/tc2/src/lib.rs
@@ -236,6 +236,7 @@ where
         lote::NOMBRE => de_una_tarea(lote::NOMBRE, (json, idioma), |e| orden_lote(&resto, e)),
         release::NOMBRE => orden_release(&resto).salida_en(json, idioma),
         seleccion::orden::NOMBRE => orden_revisoras(&resto).salida_en(json, idioma),
+        seleccion::carril::NOMBRE => orden_carril(&resto).salida_en(json, idioma),
         seleccion::orden::SELECCION => orden_seleccion(&resto).salida_en(json, idioma),
         hallazgos::orden::NOMBRE => hallazgos::orden::orden(&resto, json, idioma),
         estimacion::NOMBRE => orden_estimar(&resto, json, idioma),
@@ -748,6 +749,25 @@ fn orden_revisoras(args: &[String]) -> Informe {
     )
 }
 
+/// `carril [--json] ...` (TASK-180a) en la carpeta actual, con la entrada
+/// estandar para `--rutas -` (con el mismo tope que `revisoras`).
+fn orden_carril(args: &[String]) -> Informe {
+    let dir = match tablero::carpeta_actual(seleccion::carril::NOMBRE) {
+        Ok(d) => d,
+        Err(i) => return i,
+    };
+    let g = git::Git::nuevo();
+    let stdin = || lectura::texto_acotado_lossy(std::io::stdin(), seleccion::orden::TOPE_RUTAS);
+    seleccion::carril::orden(
+        args,
+        &seleccion::carril::Entorno {
+            dir: &dir,
+            git: &g,
+            stdin: &stdin,
+        },
+    )
+}
+
 /// `seleccion [--json] ...` (F4-6) en la carpeta actual.
 fn orden_seleccion(args: &[String]) -> Informe {
     let dir = match tablero::carpeta_actual(seleccion::orden::SELECCION) {
diff --git a/crates/tc2/src/seleccion/carril.rs b/crates/tc2/src/seleccion/carril.rs
new file mode 100644
index 00000000..a69d16aa
--- /dev/null
+++ b/crates/tc2/src/seleccion/carril.rs
@@ -0,0 +1,125 @@
+//! `tc2 carril [--json] --rutas <fichero|-> [--nul] [--tarea TASK-NNN]`
+//! (TASK-180a): el carril efectivo de un cambio, lo que publica el check
+//! `carril` en CI (ADR F1-5 y F1-10, decision 1).
+//!
+//! Las rutas se leen como en `tc2 revisoras` ([`super::orden::rutas_de`]);
+//! en CI, del `git diff --name-only -z --no-renames base...head` sobre el
+//! checkout de la base. La politica (`rutas_carril`) es la de la base
+//! (`origin/develop`): sin base o sin configuracion, el suelo; una
+//! configuracion que no vale **falla cerrado** con su informe (F1-10,
+//! decision 2), y el check sale en rojo.
+//!
+//! El carril efectivo es el mayor entre el minimo por las rutas
+//! ([`crate::carril::minimo`]) y, con `--tarea`, el de la tarea en la rama de
+//! estado ([`super::orden::de_tarea`]: el declarado por el tipo y el
+//! congelado). Sin rutas ni tarea, funcionalidad. Una tarea que no se lee no
+//! para la orden: sale el aviso `tarea-no-leida:<motivo>`.
+//!
+//! Linea: `carril ok carril=<c> minimo=<c|ninguno> declarado=<c|ninguno>
+//! [ruta=<la que da el minimo>] avisos=<...>`. Imponer las puertas del carril
+//! es de TASK-180b.
+
+use std::path::Path;
+
+use crate::carril::{self, Carril};
+use crate::contrato::{Informe, Resultado, valor_de};
+use crate::git::Git;
+use crate::i18n::catalogo::seleccion as txt;
+
+/// Nombre de la orden.
+pub const NOMBRE: &str = "carril";
+
+/// Lo que no se sabe (sin minimo o sin tarea) en la linea.
+const NINGUNO: &str = "ninguno";
+
+/// Puertos de la orden.
+pub struct Entorno<'a> {
+    /// Carpeta del repo (el checkout de la base en CI).
+    pub dir: &'a Path,
+    /// Puerto Git.
+    pub git: &'a Git,
+    /// Lee la entrada estandar (para `--rutas -`) con tope.
+    pub stdin: &'a dyn Fn() -> std::io::Result<Option<String>>,
+}
+
+#[derive(Default)]
+struct Args {
+    rutas: Option<String>,
+    nul: bool,
+    tarea: Option<String>,
+}
+
+fn uso(motivo: &str) -> Informe {
+    Informe::nuevo(NOMBRE, Resultado::Uso)
+        .con("motivo", motivo)
+        .diagnostico(&txt::USO_CARRIL)
+}
+
+fn args(a: &[String]) -> Result<Args, Informe> {
+    let mut r = Args::default();
+    let mut it = a.iter();
+    while let Some(x) = it.next() {
+        match x.as_str() {
+            "--rutas" if r.rutas.is_none() => r.rutas = Some(valor_de(&mut it, uso)?),
+            "--nul" if !r.nul => r.nul = true,
+            "--tarea" if r.tarea.is_none() => {
+                let v = valor_de(&mut it, uso)?;
+                if !crate::tarea::id_valido(&v) {
+                    return Err(uso("id-invalido"));
+                }
+                r.tarea = Some(v);
+            }
+            _ => return Err(uso("argumento-desconocido")),
+        }
+    }
+    Ok(r)
+}
+
+/// `carril ...` (sin `--json`, que quita `lib.rs`).
+pub fn orden(a: &[String], e: &Entorno<'_>) -> Informe {
+    match paso(a, e) {
+        Ok(i) | Err(i) => i,
+    }
+}
+
+fn paso(a: &[String], e: &Entorno<'_>) -> Result<Informe, Informe> {
+    let a = args(a)?;
+    let Some(r) = a.rutas.as_deref() else {
+        return Err(uso("sin-rutas"));
+    };
+    let rutas = super::orden::rutas_de(NOMBRE, r, a.nul, e.stdin)?;
+    let config = crate::config::de_base_o_suelo(e.git, e.dir, NOMBRE)?;
+    let minimo = match carril::minimo(&rutas, &config) {
+        Ok(m) => Some(m),
+        Err("sin-ficheros") => None,
+        Err(motivo) => {
+            return Err(Informe::nuevo(NOMBRE, Resultado::Rechazada)
+                .con("motivo", motivo)
+                .diagnostico(&txt::CARRIL_RUTA_INVALIDA));
+        }
+    };
+    let mut avisos = Vec::new();
+    let declarado =
+        a.tarea
+            .as_deref()
+            .and_then(|id| match super::orden::tarea_de_estado(e.git, e.dir, id) {
+                Ok((t, c)) => Some(super::orden::de_tarea(&t, &c).0),
+                Err(m) => {
+                    avisos.push(format!("tarea-no-leida:{m}"));
+                    None
+                }
+            });
+    let efectivo = match (declarado, minimo.as_ref().map(|m| m.0)) {
+        (Some(d), Some(m)) => carril::efectivo(d, m),
+        (Some(c), None) | (None, Some(c)) => c,
+        (None, None) => Carril::Funcionalidad,
+    };
+    let mut i = Informe::nuevo(NOMBRE, Resultado::Ok)
+        .con("carril", efectivo.nombre())
+        .con("minimo", minimo.as_ref().map_or(NINGUNO, |m| m.0.nombre()))
+        .con("declarado", declarado.map_or(NINGUNO, Carril::nombre));
+    if let Some((_, ruta)) = &minimo {
+        i = i.con("ruta", ruta.as_str());
+    }
+    Ok(i.con_lista("avisos", avisos))
+}
diff --git a/crates/tc2/src/seleccion/mod.rs b/crates/tc2/src/seleccion/mod.rs
index 0cdec304..c3264478 100644
--- a/crates/tc2/src/seleccion/mod.rs
+++ b/crates/tc2/src/seleccion/mod.rs
@@ -13,6 +13,7 @@
 //! envoltura de F6-3 (sin dominios). La ronda (F6-6) la da `--ronda` de
 //! `tc2 revisoras` (en CI, la de `tc2 hallazgos ronda`); sin ella es 1.
 
+pub mod carril;
 pub mod catalogo;
 pub mod dominios;
 pub mod orden;
diff --git a/crates/tc2/src/seleccion/orden.rs b/crates/tc2/src/seleccion/orden.rs
index 9f6929ae..1e8672e0 100644
--- a/crates/tc2/src/seleccion/orden.rs
+++ b/crates/tc2/src/seleccion/orden.rs
@@ -439,14 +439,41 @@ pub fn orden(a: &[String], e: &Entorno<'_>) -> Informe {
     }
 }
 
+/// Las rutas de `--rutas <fichero|->` (con `nul`, separadas por NUL), con
+/// el tope de [`TOPE_RUTAS`]; un fallo de lectura es el informe de
+/// `comando`. Lo comparten `revisoras` y `carril` (TASK-180a).
+pub fn rutas_de(
+    comando: &str,
+    rutas: &str,
+    nul: bool,
+    stdin: &dyn Fn() -> std::io::Result<Option<String>>,
+) -> Result<Vec<String>, Informe> {
+    let texto = match rutas {
+        "-" => texto_o_informe(comando, Path::new("-"), stdin())?,
+        f => leer_con_tope(comando, f)?,
+    };
+    Ok(separar_rutas(&texto, nul))
+}
+
+/// La tarea `id` de la rama de estado, o el motivo de no leerla (para el
+/// aviso `tarea-no-leida:<motivo>`). Lo comparten `revisoras` y `carril`.
+pub fn tarea_de_estado(g: &Git, dir: &Path, id: &str) -> Result<(Tarea, Cuerpo), String> {
+    crate::estado::leer(g, dir)
+        .map_err(|i| i.valor("motivo").unwrap_or("estado").to_owned())
+        .and_then(|v| {
+            crate::estado::tarea_de(&v, id).map_err(|f| match f {
+                crate::estado::Fallo::Rechazada { motivo, .. } => motivo,
+                crate::estado::Fallo::Error(_) => "error".to_owned(),
+            })
+        })
+}
+
 fn paso(a: &[String], e: &Entorno<'_>) -> Result<Informe, Informe> {
     let a = args(a)?;
-    let texto = match a.rutas.as_deref() {
-        Some("-") => texto_o_informe(NOMBRE, Path::new("-"), (e.stdin)())?,
-        Some(f) => leer_con_tope(NOMBRE, f)?,
-        None => return Err(uso("sin-rutas")),
+    let Some(r) = a.rutas.as_deref() else {
+        return Err(uso("sin-rutas"));
     };
-    let rutas = separar_rutas(&texto, a.nul);
+    let rutas = rutas_de(NOMBRE, r, a.nul, e.stdin)?;
     let f = fuentes(e.git, e.dir, e.claude, &a.plugins);
     let mut avisos = f.avisos.clone();
     let mut carril = Carril::Funcionalidad;
@@ -454,15 +481,7 @@ fn paso(a: &[String], e: &Entorno<'_>) -> Result<Informe, Informe> {
     let config = crate::config::de_base_o_suelo_con_aviso(e.git, e.dir, &mut avisos);
     let mut doms = dominios_de(None, &rutas, &config).map_err(|x| tabla_ilegible(NOMBRE, x))?;
     if let Some(id) = &a.tarea {
-        let leida = crate::estado::leer(e.git, e.dir)
-            .map_err(|i| i.valor("motivo").unwrap_or("estado").to_owned())
-            .and_then(|v| {
-                crate::estado::tarea_de(&v, id).map_err(|f| match f {
-                    crate::estado::Fallo::Rechazada { motivo, .. } => motivo,
-                    crate::estado::Fallo::Error(_) => "error".to_owned(),
-                })
-            });
-        match leida {
+        match tarea_de_estado(e.git, e.dir, id) {
             Ok((t, c)) => {
                 let (k, r) = de_tarea(&t, &c);
                 carril = k;
diff --git a/xtask/src/workflows.rs b/xtask/src/workflows.rs
index 76c34bca..6213e3bf 100644
--- a/xtask/src/workflows.rs
+++ b/xtask/src/workflows.rs
@@ -467,6 +467,18 @@ const LLAMADOR_REVISION: Perfil = Perfil {
     herencia_admitida: Some("charliebk/TaskCodeTwo/.github/workflows/revision-ia.yml"),
 };
 
+/// `carril.yml` (TASK-180a): solo reutilizable, sin el head; `publicar`
+/// escribe el check con GITHUB_TOKEN (la App de Actions que espera
+/// `puertas.rs`), asi que la escritura se admite y el job queda en clase
+/// privilegio (sin checkout).
+const CARRIL: Perfil = Perfil {
+    eventos: &["workflow_call"],
+    entornos: &[],
+    sin_escritura: false,
+    sin_head: true,
+    herencia_admitida: None,
+};
+
 /// Ordenes de git que en `run:` cambiarian el arbol de trabajo a otro commit.
 const CAMBIAN_EL_ARBOL: [&str; 5] = ["checkout", "switch", "worktree", "restore", "reset"];
 
@@ -478,6 +490,11 @@ fn lint_revision(texto: &str) -> Vec<String> {
     lint_con(texto, &REVISION)
 }
 
+#[cfg(test)]
+fn lint_carril(texto: &str) -> Vec<String> {
+    lint_con(texto, &CARRIL)
+}
+
 #[cfg(test)]
 fn lint_llamador_revision(texto: &str) -> Vec<String> {
     lint_con(texto, &LLAMADOR_REVISION)
@@ -3212,3 +3229,64 @@ fn llamador_de_revision_ia_hereda_solo_hacia_revision_ia() {
         lint_llamador_revision(&con_escritura)
     );
 }
+
+// --- Check carril (TASK-180a) -----------------------------------------------
+
+/// `carril.yml` pasa el lint con su perfil: dos jobs; `calcular` sin
+/// escritura ni secretos, saca la base y tc2 (nunca el head) y corre `tc2
+/// carril`; `publicar` escribe solo `checks`, sin checkout, y publica el
+/// check-run `carril`. Sacar el head o hacer checkout en `publicar` lo pone
+/// rojo.
+#[test]
+fn el_workflow_del_carril_pasa_el_lint() {
+    let texto = leer(".github/workflows/carril.yml");
+    let raiz = yaml(&texto);
+    let jobs = raiz.get("jobs").map(Nodo::claves).unwrap_or_default();
+    assert_eq!(jobs, ["calcular", "publicar"]);
+    assert_eq!(lint_carril(&texto), Vec::<String>::new());
+    let job = |n: &str| raiz.get("jobs").and_then(|j| j.get(n));
+    let permisos = |n: &str| {
+        job(n)
+            .and_then(|j| j.get("permissions"))
+            .map(Nodo::claves)
+            .unwrap_or_default()
+    };
+    assert_eq!(permisos("calcular"), ["contents", "actions"]);
+    assert_eq!(permisos("publicar"), ["checks"]);
+    assert!(texto.contains("tc2 carril --json"), "no corre tc2 carril");
+    assert!(
+        texto.contains("-f name=carril"),
+        "no publica el check carril"
+    );
+    let malos = [
+        (
+            texto.replace("ref: ${{ inputs.base }}", "ref: ${{ inputs.head-sha }}"),
+            "checkout del head",
+        ),
+        (
+            texto.replace(
+                "    permissions:
+      checks: write
+    steps:
+",
+                "    permissions:
+      checks: write
+    steps:
+      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
+        with:
+          persist-credentials: false
+          ref: develop
+",
+            ),
+            "checkout en clase privilegio",
+        ),
+    ];
+    for (malo, error) in &malos {
+        assert_ne!(malo, &texto, "{error}");
+        let errores = lint_carril(malo);
+        assert!(
+            errores.iter().any(|e| e.contains(error)),
+            "{error}: {errores:?}"
+        );
+    }
+}
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-180a/planificacion/brainstorm/peticion-unificador-1.md | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-180a/planificacion/plan-final.md                       | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-180a/tarea.md                                          | 9 ++++++++-
 3 files changed, 8 insertions(+), 1 deletion(-)
````

## Tests del diff (2 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/carril.rs" ":(literal)crates/tc2/tests/plataforma.rs"
````

````
crates/tc2/tests/carril.rs     | 136 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 crates/tc2/tests/plataforma.rs |  43 +++++++++++++++++++++++++++++++++++++++++++
 2 files changed, 179 insertions(+)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `Entorno` (crates/tc2/src/seleccion/carril.rs:36) ~ `Entorno` (crates/tc2/src/doctor/mod.rs:340), `Entorno` (crates/tc2/src/estimacion/mod.rs:184), `entorno` (crates/tc2/src/git/prueba.rs:50) y 14 mas
- `Args` (crates/tc2/src/seleccion/carril.rs:46) ~ `args` (crates/tc2/src/alta.rs:932), `Args` (crates/tc2/src/hallazgos/orden.rs:100), `args` (crates/tc2/src/hallazgos/orden.rs:187) y 4 mas
- `uso` (crates/tc2/src/seleccion/carril.rs:52) ~ `uso` (crates/tc2/src/alta.rs:140), `uso` (crates/tc2/src/ciclo/mod.rs:96), `uso` (crates/tc2/src/git/guardar.rs:220) y 9 mas
- `args` (crates/tc2/src/seleccion/carril.rs:58) ~ `args` (crates/tc2/src/alta.rs:932), `Args` (crates/tc2/src/hallazgos/orden.rs:100), `args` (crates/tc2/src/hallazgos/orden.rs:187) y 4 mas
- `orden` (crates/tc2/src/seleccion/carril.rs:79) ~ `orden` (crates/tc2/src/actualizar_cli.rs:85), `orden` (crates/tc2/src/auto/mod.rs:73), `orden` (crates/tc2/src/confianza/mod.rs:294) y 24 mas
- `paso` (crates/tc2/src/seleccion/carril.rs:85) ~ `Paso` (crates/tc2/src/auto/fase.rs:44), `paso` (crates/tc2/src/auto/mod.rs:171), `paso` (crates/tc2/src/estado/montaje.rs:161) y 12 mas
- `rutas_de` (crates/tc2/src/seleccion/orden.rs:445) ~ `ruta_de` (crates/tc2/src/instalacion.rs:249), `ruta_de` (crates/tc2/src/plataforma/http.rs:232)

### Posible duplicacion dentro de la tarea

Definiciones nuevas parecidas entre si: la misma tarea puede estar escribiendo dos veces lo mismo.

- `Args` (crates/tc2/src/seleccion/carril.rs:46) ~ `args` (crates/tc2/src/seleccion/carril.rs:58)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `uso` (crates/tc2/src/seleccion/carril.rs:52) ~ `uso` (crates/tc2/src/hallazgos/orden.rs:111): 100 %
- `uso` (crates/tc2/src/seleccion/carril.rs:52) ~ `uso` (crates/tc2/src/importar/mod.rs:261): 100 %
- `uso` (crates/tc2/src/seleccion/carril.rs:52) ~ `uso` (crates/tc2/src/metricas/mod.rs:89): 100 %
- `uso` (crates/tc2/src/seleccion/carril.rs:52) ~ `uso` (crates/tc2/src/plan/mod.rs:76): 100 %
- `uso` (crates/tc2/src/seleccion/carril.rs:52) ~ `uso` (crates/tc2/src/seleccion/orden.rs:368): 100 %
- `uso` (crates/tc2/src/seleccion/carril.rs:52) ~ `uso_seleccion` (crates/tc2/src/seleccion/orden.rs:526): 100 %
- `orden` (crates/tc2/src/seleccion/carril.rs:79) ~ `orden` (crates/tc2/src/seleccion/orden.rs:436): 100 %
- `orden` (crates/tc2/src/seleccion/carril.rs:79) ~ `orden_seleccion` (crates/tc2/src/seleccion/orden.rs:558): 100 %
- `orden_carril` (crates/tc2/src/lib.rs:754) ~ `orden_revisoras` (crates/tc2/src/lib.rs:731): 92 %
- `uso` (crates/tc2/src/seleccion/carril.rs:52) ~ `uso_approve` (crates/tc2/src/plan/mod.rs:173): 86 %

