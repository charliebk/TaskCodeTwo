# Peticion de revision — TASK-063a (ronda 1)

- Tarea: TASK-063a — planificar y --simular con movimientos, config, precondiciones y estado real (parte a de TASK-063)
- Rama revisada: feature/task-063-f9-1-taskctl-actualizar-simular
- Rama base: develop
- Commit revisado (HEAD): d06c568e95920c7e16f7facfe118e5c7b1e13b24
- Fecha: 2026-12-10
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-063a (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-063a/tarea.md
- tareas/03-en-revision/TASK-063a/planificacion/
- crates/tc2/src/i18n/catalogo/actualizar.rs
- crates/tc2/src/lib.rs
- crates/tc2/src/migrar.rs
- crates/tc2/tests/actualizar_cli.rs
- crates/tc2/tests/actualizar_proyecto.rs

## Commits a revisar (git log develop..HEAD)

````
d06c568e chore(TASK-063a): autorrevision
4a6f40d0 refactor(TASK-063a): status sin entorno propio, el puerto ya fija GIT_OPTIONAL_LOCKS
2bc93c2b refactor(TASK-063a): status sin entorno propio (el puerto ya fija GIT_OPTIONAL_LOCKS); test que no reescribe el indice
d553e6c8 test(TASK-063a): actualizar sin argumentos es uso sin-simular
5c7a6602 feat(TASK-063a): tc2 actualizar --simular con el plan de migracion como dato
adeb6c57 chore(TASK-063a): tarea en curso
````

## Diff de tu dominio (5 fichero(s) de 7; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/i18n/catalogo/actualizar.rs b/crates/tc2/src/i18n/catalogo/actualizar.rs
index e56913cc..39793013 100644
--- a/crates/tc2/src/i18n/catalogo/actualizar.rs
+++ b/crates/tc2/src/i18n/catalogo/actualizar.rs
@@ -39,8 +39,8 @@ crate::i18n::textos! {
         en: "this tc2 speaks protocol {protocolo} and {rango} is required; it was installed by {gestor}: motivo=protocolo-incompatible arreglo=\"update tc2 with {gestor}\"",
     }
     USO_ACTUALIZAR {
-        es: "uso: actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json] (actualizar un proyecto, sin --cli, llega con F9-2)",
-        en: "usage: actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json] (updating a project, without --cli, comes with F9-2)",
+        es: "uso: actualizar --simular [--json] (plan de migracion del proyecto de la 0.16 a la 2.0; aplicarlo llega con F9-2) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]",
+        en: "usage: actualizar --simular [--json] (migration plan of the project from 0.16 to 2.0; applying it comes with F9-2) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]",
     }
     QUE_ACTUALIZAR {
         es: "Actualiza el propio tc2 a la ultima version o a la indicada.",
diff --git a/crates/tc2/src/lib.rs b/crates/tc2/src/lib.rs
index ccfcba1a..2ec7915f 100644
--- a/crates/tc2/src/lib.rs
+++ b/crates/tc2/src/lib.rs
@@ -59,6 +59,7 @@ pub mod inventario;
 mod lectura;
 pub mod lote;
 pub mod metricas;
+pub mod migrar;
 pub mod plan;
 mod plan_dato;
 pub mod plataforma;
@@ -174,6 +175,12 @@ where
                 .map_or(instalacion::Modo::Instalador, |e| e.modo());
             version::compatible(&resto, modo).salida_en(json, idioma)
         }
+        actualizar_cli::NOMBRE if migrar::es_de_proyecto(&resto) => {
+            match tablero::carpeta_actual(migrar::NOMBRE) {
+                Ok(dir) => migrar::orden(&resto, &git::Git::nuevo(), &dir, json, idioma),
+                Err(i) => i.salida_en(json, idioma),
+            }
+        }
         actualizar_cli::NOMBRE => actualizar_cli::orden(&resto).salida_en(json, idioma),
         desinstalar::NOMBRE => desinstalar::orden(&resto, json, idioma),
         init::NOMBRE => init::orden(&resto, json, idioma),
diff --git a/crates/tc2/src/migrar.rs b/crates/tc2/src/migrar.rs
new file mode 100644
index 00000000..ce69e244
--- /dev/null
+++ b/crates/tc2/src/migrar.rs
@@ -0,0 +1,380 @@
+//! `tc2 actualizar --simular` (F9-1, TASK-063a; ADR F1-12 decision 1, PL1):
+//! el plan de migracion de un proyecto de la 0.16 a la 2.0 como dato.
+//!
+//! [`planificar`] lee el commit de `HEAD` (con un `ls-tree` y un `cat-file
+//! --batch`, por [`Vista`]), el estado de la rama de estado y del marcador,
+//! y el arbol (el puerto lanza `git` con `GIT_OPTIONAL_LOCKS=0`): no escribe
+//! nada, ni el indice.
+//! Devuelve las acciones en un orden fijo y su hash (sha256 de sus lineas
+//! JSON): dos llamadas seguidas dan el mismo, y F9-2 aplicara solo el plan
+//! que tenga ese hash.
+//!
+//! Bloques de esta parte: movimientos de tareas (cada `tareas/NN-estado/
+//! TASK-NNN` a `TASK-NNN`, las archivadas a `descartada` con el motivo de
+//! `## Descartada`), la config antes y despues, las precondiciones (tareas
+//! en diseno, en curso o en revision; arbol sucio) y el estado real. Con
+//! `formato: 2` el plan sale vacio. Los bloques de adopcion son de TASK-063b.
+//!
+//! La orden la despacha `actualizar` sin `--cli` (`--cli` es la
+//! autoactualizacion de F2-12, [`crate::actualizar_cli`]).
+
+use std::path::Path;
+
+use crate::Salida;
+use crate::contrato::{Informe, LineaAccion, Resultado};
+use crate::estado::{Estado, Fallo, Vista};
+use crate::git::{self, Git, Subcomando};
+use crate::i18n::Idioma;
+use crate::i18n::catalogo::actualizar as txt;
+use crate::tarea::{Documento, id_de_carpeta};
+
+/// Nombre de la orden (la de [`crate::actualizar_cli`]).
+pub const NOMBRE: &str = crate::actualizar_cli::NOMBRE;
+
+/// Las carpetas de estado de la 0.16 y el estado de la 2.0 que dan
+/// (ADR F1-12 decision 2; `05-archivadas` es `descartada`).
+const CARPETAS: [(&str, &str); 6] = [
+    ("00-planificadas", "planificada"),
+    ("01-en-diseno", "en-diseno"),
+    ("02-en-curso", "en-curso"),
+    ("03-en-revision", "en-revision"),
+    ("04-terminadas", "terminada"),
+    ("05-archivadas", "descartada"),
+];
+
+/// Estados de la 0.16 con trabajo a medias: bloquean la migracion.
+const A_MEDIAS: [&str; 3] = ["en-diseno", "en-curso", "en-revision"];
+
+/// Claves del frontmatter de la 0.16 que la 2.0 retira (F1-9).
+const RETIRADAS: [&str; 2] = ["revision_codex", "ultimo_commit_revisado"];
+
+/// Claves de la config de la 0.16 que cambian de nombre (ADR F1-12
+/// decision 2); las demas pasan tal cual.
+const CONFIG_RENOMBRADAS: [(&str, &str); 2] = [
+    ("comando_verificacion", "verificacion.comando"),
+    ("timeout_verificacion", "perfiles.completa.timeout"),
+];
+
+/// Ruta de la config.
+const CONFIG: &str = crate::config::RUTA;
+
+/// El marcador de una migracion a medias, bajo la carpeta comun de git.
+const MARCADOR: &str = "actualizar/previo.json";
+
+/// Dueno de lo que se migra.
+const DUENO: &str = "taskcode-0.16";
+
+/// Una accion del plan: una linea `accion ...` (la forma de `init` y
+/// `desinstalar`, [`LineaAccion`]).
+#[derive(Debug, Clone, PartialEq, Eq)]
+pub struct Accion {
+    pub ruta: String,
+    pub clase: &'static str,
+    pub decision: &'static str,
+    /// Claves opcionales, en orden.
+    pub extra: Vec<(&'static str, String)>,
+}
+
+impl Accion {
+    fn nueva(ruta: impl Into<String>, clase: &'static str, decision: &'static str) -> Self {
+        Self {
+            ruta: ruta.into(),
+            clase,
+            decision,
+            extra: Vec::new(),
+        }
+    }
+
+    fn con(mut self, clave: &'static str, valor: impl Into<String>) -> Self {
+        self.extra.push((clave, valor.into()));
+        self
+    }
+
+    /// La linea de la accion, en texto o en JSON.
+    pub fn escribir(&self, json: bool) -> String {
+        let extra: Vec<(&str, Option<&str>)> = self
+            .extra
+            .iter()
+            .map(|(k, v)| (*k, Some(v.as_str())))
+            .collect();
+        let l = LineaAccion {
+            ruta: &self.ruta,
+            clase: self.clase,
+            dueno: DUENO,
+            decision: self.decision,
+            extra: &extra,
+        };
+        if json { l.json() } else { l.texto() }
+    }
+}
+
+/// El plan y lo que resume la linea final.
+#[derive(Debug, Clone, PartialEq, Eq, Default)]
+pub struct Plan {
+    pub acciones: Vec<Accion>,
+    /// `formato: 2`: nada que migrar.
+    pub ya_migrado: bool,
+    pub tareas: usize,
+    pub descartadas: usize,
+    pub claves_retiradas: usize,
+    pub precondiciones: usize,
+}
+
+impl Plan {
+    /// sha256 de las lineas JSON de las acciones: el plan canonico.
+    pub fn hash(&self) -> String {
+        let lineas: Vec<String> = self.acciones.iter().map(|a| a.escribir(true)).collect();
+        distribucion::sha256::hex(lineas.join("\n").as_bytes())
+    }
+}
+
+fn error_de(f: Fallo) -> Informe {
+    let m = match f {
+        Fallo::Error(m) | Fallo::Rechazada { diagnostico: m, .. } => m,
+    };
+    Informe::nuevo(NOMBRE, Resultado::Error)
+        .con("motivo", "lectura")
+        .diagnostico(m)
+}
+
+/// El motivo de una tarea archivada: el primer parrafo de su seccion
+/// `## Descartada...` (ADR F1-12 decision 2); `None` si no lo hay.
+fn motivo(doc: &Documento) -> Option<String> {
+    let (Documento::Formato1(_, c) | Documento::Formato2(_, c)) = doc;
+    let s = c
+        .secciones
+        .iter()
+        .find(|s| s.titulo.starts_with("Descartada"))?;
+    let parrafo: Vec<&str> = s
+        .texto
+        .lines()
+        .skip(1)
+        .skip_while(|l| l.trim().is_empty())
+        .take_while(|l| !l.trim().is_empty())
+        .map(str::trim)
+        .collect();
+    (!parrafo.is_empty()).then(|| parrafo.join(" "))
+}
+
+/// Los movimientos de las tareas de la vista: una accion por tarea, en
+/// orden de carpeta e ID. Devuelve tambien las precondiciones (tareas a
+/// medias) y los totales.
+fn movimientos(vista: &Vista<'_>, plan: &mut Plan) -> Result<Vec<Accion>, Informe> {
+    let mut tareas: Vec<(String, &str, String)> = Vec::new();
+    for ruta in vista.rutas() {
+        let Some(resto) = ruta.strip_prefix("tareas/") else {
+            continue;
+        };
+        let partes: Vec<&str> = resto.split('/').collect();
+        if let [carpeta, id, "tarea.md"] = partes[..]
+            && let Some((_, estado)) = CARPETAS.iter().find(|(c, _)| *c == carpeta)
+            && id_de_carpeta(id).is_some()
+        {
+            tareas.push((ruta.clone(), estado, format!("tareas/{carpeta}/{id}")));
+        }
+    }
+    let rutas: Vec<String> = tareas.iter().map(|t| t.0.clone()).collect();
+    let textos = vista.leer_varios(&rutas).map_err(error_de)?;
+    let mut acciones = Vec::new();
+    for ((_, estado, carpeta), texto) in tareas.into_iter().zip(textos) {
+        let id = carpeta.rsplit('/').next().unwrap_or_default().to_owned();
+        let doc = texto.as_deref().map(crate::tarea::leer);
+        let retiradas = match &doc {
+            Some(Ok(Documento::Formato1(..))) => {
+                let fm = texto
+                    .as_deref()
+                    .and_then(|t| crate::tarea::yaml::partir(t).ok());
+                RETIRADAS
+                    .iter()
+                    .filter(|k| fm.as_ref().is_some_and(|p| p.tiene(k)))
+                    .count()
+            }
+            _ => 0,
+        };
+        plan.claves_retiradas += retiradas;
+        plan.tareas += 1;
+        let decision = if estado == "descartada" {
+            plan.descartadas += 1;
+            "descartar"
+        } else {
+            "mover"
+        };
+        let mut a = Accion::nueva(carpeta.clone(), "tarea", decision)
+            .con("a", id.clone())
+            .con("estado", estado)
+            .con("claves-retiradas", retiradas.to_string());
+        match &doc {
+            Some(Ok(d)) if estado == "descartada" => {
+                a = a.con("motivo", motivo(d).unwrap_or_else(|| "a-pedir".to_owned()));
+            }
+            Some(Ok(_)) => {}
+            // Una tarea que no se lee se mueve igual; el plan lo dice.
+            _ => a = a.con("aviso", "ilegible"),
+        }
+        acciones.push(a);
+        if A_MEDIAS.contains(&estado) {
+            plan.precondiciones += 1;
+            acciones.push(
+                Accion::nueva(carpeta, "precondicion", "bloquea")
+                    .con("motivo", "tarea-a-medias")
+                    .con("estado", estado),
+            );
+        }
+    }
+    Ok(acciones)
+}
+
+/// Las claves de primer nivel de la config plana de la 0.16, en orden.
+fn claves_016(texto: &str) -> Vec<String> {
+    texto
+        .lines()
+        .filter(|l| !l.starts_with([' ', '\t', '#', '-']))
+        .filter_map(|l| l.split_once(':').map(|(k, _)| k.trim().to_owned()))
+        .filter(|k| !k.is_empty())
+        .collect()
+}
+
+/// La config antes y despues: una accion por clave y la de `formato: 2`.
+fn config(texto: Option<&str>) -> Vec<Accion> {
+    let mut v: Vec<Accion> = claves_016(texto.unwrap_or_default())
+        .into_iter()
+        .map(|k| {
+            let ruta = format!("{CONFIG}#{k}");
+            match CONFIG_RENOMBRADAS.iter().find(|(de, _)| *de == k) {
+                Some((_, a)) => Accion::nueva(ruta, "config", "renombrar").con("a", *a),
+                None => Accion::nueva(ruta, "config", "conservar"),
+            }
+        })
+        .collect();
+    v.push(Accion::nueva(format!("{CONFIG}#formato"), "config", "anadir").con("valor", "2"));
+    v
+}
+
+/// La rama de estado y el marcador de una migracion a medias.
+fn estado_real(g: &Git, dir: &Path) -> Result<Vec<Accion>, Informe> {
+    let rama = crate::huella::RAMA_ESTADO;
+    let existe = git::commit_de(g, dir, NOMBRE, &format!("refs/heads/{rama}"))?.is_some();
+    let comun = git::exigir(g, dir, NOMBRE, Subcomando::RevParse, &["--git-common-dir"])?;
+    let marcador = dir
+        .join(comun.trim())
+        .join(crate::huella::CARPETA_COMUN)
+        .join(MARCADOR);
+    Ok(vec![
+        Accion::nueva(
+            rama,
+            "rama-de-estado",
+            if existe { "reutilizar" } else { "crear" },
+        ),
+        Accion::nueva(
+            format!(".git/{}/{MARCADOR}", crate::huella::CARPETA_COMUN),
+            "marcador",
+            if marcador.exists() {
+                "presente"
+            } else {
+                "ausente"
+            },
+        ),
+    ])
+}
+
+/// El arbol sucio, sin tocar el indice (el puerto ya lanza `git` con
+/// `GIT_OPTIONAL_LOCKS=0`, F1-4).
+fn arbol_sucio(g: &Git, dir: &Path) -> Result<usize, Informe> {
+    let s = git::exigir(g, dir, NOMBRE, Subcomando::Status, &["--porcelain"])?;
+    Ok(s.lines().filter(|l| !l.trim().is_empty()).count())
+}
+
+/// El plan de migracion del repo de `dir`, sin escribir nada.
+pub fn planificar(g: &Git, dir: &Path) -> Result<Plan, Informe> {
+    let principal = git::localizar_principal(g, dir).map_err(|i| i.renombrado(NOMBRE))?;
+    let Some(c) = git::commit_de(g, &principal, NOMBRE, "HEAD")? else {
+        return Err(Informe::nuevo(NOMBRE, Resultado::Rechazada).con("motivo", "sin-commit"));
+    };
+    let vista = Vista::nueva(g, &principal, Some(c)).map_err(|i| i.renombrado(NOMBRE))?;
+    let texto_config = vista
+        .leer_varios(&[CONFIG.to_owned()])
+        .map_err(error_de)?
+        .into_iter()
+        .next()
+        .flatten();
+    let mut plan = Plan::default();
+    if texto_config
+        .as_deref()
+        .is_some_and(|t| crate::config::leer(t).is_ok())
+    {
+        plan.ya_migrado = true;
+        return Ok(plan);
+    }
+    let mut acciones = movimientos(&vista, &mut plan)?;
+    acciones.extend(config(texto_config.as_deref()));
+    let sucio = arbol_sucio(g, &principal)?;
+    if sucio > 0 {
+        plan.precondiciones += 1;
+        acciones.push(
+            Accion::nueva(".", "precondicion", "bloquea")
+                .con("motivo", "arbol-sucio")
+                .con("ficheros", sucio.to_string()),
+        );
+    }
+    acciones.extend(estado_real(g, &principal)?);
+    plan.acciones = acciones;
+    Ok(plan)
+}
+
+/// Lee `--simular` (sin `--json`): actualizar de verdad es de F9-2.
+fn leer_opciones(args: &[String]) -> Result<(), Informe> {
+    match args {
+        [a] if a == "--simular" => Ok(()),
+        _ => Err(Informe::nuevo(NOMBRE, Resultado::Uso)
+            .con(
+                "motivo",
+                if args.is_empty() {
+                    "sin-simular"
+                } else {
+                    "argumentos"
+                },
+            )
+            .diagnostico(&txt::USO_ACTUALIZAR)),
+    }
+}
+
+/// La orden `actualizar --simular` en `dir`.
+pub fn orden(args: &[String], g: &Git, dir: &Path, json: bool, idioma: Idioma) -> Salida {
+    let plan = match leer_opciones(args).and_then(|()| planificar(g, dir)) {
+        Ok(p) => p,
+        Err(i) => return i.salida_en(json, idioma),
+    };
+    let hash = plan.hash();
+    let fin = if plan.ya_migrado {
+        Informe::nuevo(NOMBRE, Resultado::SinCambios)
+            .con("simulado", "si")
+            .con("formato", "2")
+            .con("plan", hash)
+    } else {
+        Informe::nuevo(NOMBRE, Resultado::Ok)
+            .con("simulado", "si")
+            .con("tareas", plan.tareas.to_string())
+            .con("descartadas", plan.descartadas.to_string())
+            .con("claves-retiradas", plan.claves_retiradas.to_string())
+            .con("precondiciones", plan.precondiciones.to_string())
+            .con("plan", hash)
+    }
+    .salida_en(json, idioma);
+    let mut stdout: String = plan
+        .acciones
+        .iter()
+        .map(|a| format!("{}\n", a.escribir(json)))
+        .collect();
+    stdout.push_str(&fin.stdout);
+    Salida {
+        codigo: fin.codigo,
+        stdout,
+        stderr: fin.stderr,
+    }
+}
+
+/// Lo que `actualizar` sin `--cli` hace: este modulo; con `--cli`, la
+/// autoactualizacion.
+pub fn es_de_proyecto(args: &[String]) -> bool {
+    !args.iter().any(|a| a == "--cli")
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
tareas/{01-en-diseno => 02-en-curso}/TASK-063a/planificacion/brainstorm/peticion-plan-1.md | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-063a/planificacion/plan-final.md                 | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-063a/tarea.md                                    | 9 ++++++++-
 3 files changed, 8 insertions(+), 1 deletion(-)
````

## Tests del diff (2 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/actualizar_cli.rs" ":(literal)crates/tc2/tests/actualizar_proyecto.rs"
````

````
crates/tc2/tests/actualizar_cli.rs      |   5 +++--
 crates/tc2/tests/actualizar_proyecto.rs | 182 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 2 files changed, 185 insertions(+), 2 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `Accion` (crates/tc2/src/migrar.rs:70) ~ `Accion` (crates/tc2/src/carril.rs:209), `accion` (crates/tc2/src/carril.rs:469), `Accion` (crates/tc2/src/plan_dato.rs:38)
- `nueva` (crates/tc2/src/migrar.rs:79) ~ `nueva` (crates/tc2/src/alta.rs:54), `nueva` (crates/tc2/src/alta.rs:323), `nueva` (crates/tc2/src/ciclo/autorrevision.rs:36) y 68 mas
- `con` (crates/tc2/src/migrar.rs:88) ~ `con` (crates/tc2/src/contrato.rs:115), `con` (crates/tc2/src/doctor/mod.rs:94), `con` (crates/tc2/src/estimacion/duracion.rs:144) y 7 mas
- `escribir` (crates/tc2/src/migrar.rs:94) ~ `escribir` (crates/tc2/src/ciclo/operacion.rs:141), `escribir` (crates/tc2/src/espejo.rs:71), `escribir` (crates/tc2/src/estado/dueno.rs:81) y 9 mas
- `Plan` (crates/tc2/src/migrar.rs:113) ~ `plan` (crates/tc2/src/desinstalar/maquina.rs:59), `plan` (crates/tc2/src/desinstalar/mod.rs:325), `plan` (crates/tc2/src/desinstalar/proyecto.rs:79) y 8 mas
- `motivo` (crates/tc2/src/migrar.rs:142) ~ `motivo` (crates/tc2/src/ciclo/resultado.rs:132), `Motivo` (crates/tc2/src/config/mod.rs:360), `motivo` (crates/tc2/src/desinstalar/texto.rs:40) y 14 mas
- `config` (crates/tc2/src/migrar.rs:238) ~ `Config` (crates/tc2/src/config/mod.rs:47), `Config` (crates/tc2/src/doctor/capacidades.rs:260), `config` (crates/tc2/src/doctor/capacidades.rs:271) y 3 mas
- `planificar` (crates/tc2/src/migrar.rs:288) ~ `planificar` (crates/tc2/src/lote/planificar.rs:98), `Planificar` (crates/tc2/src/plan/operacion.rs:109), `clasificar` (crates/tc2/src/plataforma/http.rs:350) y 1 mas
- `leer_opciones` (crates/tc2/src/migrar.rs:325) ~ `leer_opciones` (crates/tc2/src/actualizar_cli.rs:52), `leer_opciones` (crates/tc2/src/desinstalar/mod.rs:57), `leer_opciones` (crates/tc2/src/doctor/mod.rs:403) y 1 mas
- `orden` (crates/tc2/src/migrar.rs:342) ~ `orden` (crates/tc2/src/actualizar_cli.rs:85), `orden` (crates/tc2/src/auto/mod.rs:73), `orden` (crates/tc2/src/confianza/mod.rs:294) y 25 mas
- `es_de_proyecto` (crates/tc2/src/migrar.rs:378) ~ `ci_de_proyecto` (crates/tc2/src/metricas/mod.rs:532)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `con` (crates/tc2/src/migrar.rs:88) ~ `con` (crates/tc2/src/doctor/mod.rs:94): 98 %
- `Plan` (crates/tc2/src/migrar.rs:113) ~ `Pedido` (crates/tc2/src/lote/mod.rs:130): 90 %
- `Plan` (crates/tc2/src/migrar.rs:113) ~ `Eventos` (crates/tc2/src/estimacion/real.rs:39): 90 %

