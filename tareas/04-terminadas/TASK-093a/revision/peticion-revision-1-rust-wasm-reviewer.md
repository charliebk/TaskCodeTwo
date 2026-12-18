# Peticion de revision — TASK-093a (ronda 1)

- Tarea: TASK-093a — proyecto, puerta y simular (parte a de TASK-093)
- Rama revisada: feature/task-093-f9-10-desinstalacion-limpia-de-taskcode
- Rama base: develop
- Commit revisado (HEAD): b3cb5637f08a96d68ec2f7dadd0f91086cc6a62b
- Fecha: 2026-12-18
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-093a (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-093a/tarea.md
- tareas/03-en-revision/TASK-093a/planificacion/
- crates/tc2/src/desinstalar/maquina.rs
- crates/tc2/src/desinstalar/mod.rs
- crates/tc2/src/desinstalar/proyecto.rs
- crates/tc2/src/desinstalar/taskcode.rs
- crates/tc2/src/huella.rs
- crates/tc2/src/i18n/catalogo/desinstalar.rs
- crates/tc2/src/init/inventario.rs
- crates/tc2/src/migrar.rs
- crates/tc2/src/migrar/informe.rs
- crates/tc2/tests/actualizar_proyecto.rs
- crates/tc2/tests/comun/migrado.rs
- crates/tc2/tests/comun/mod.rs
- crates/tc2/tests/desinstalar.rs

## Commits a revisar (git log develop..HEAD)

````
b3cb5637 docs(TASK-093a): resultado y autorrevision
ebf1ef8d docs(TASK-093a): desinstalar --taskcode en instalar.md y el No verificado de F1-12
78c7a6d0 feat(TASK-093a): desinstalar --taskcode --proyecto --desde con la puerta del informe
16ae98d3 test(TASK-093a): mover las fixtures del proyecto migrado a tests/comun/migrado.rs
775411dd refactor(TASK-093a): unificar el dueno taskcode-016 en DUENO_TASKCODE
7f37ad8e refactor(TASK-093a): partir el informe sin perdida en calculo y presentacion
c8dc51a0 chore(TASK-093a): tarea en curso
````

## Diff de tu dominio (13 fichero(s) de 17; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/desinstalar/maquina.rs b/crates/tc2/src/desinstalar/maquina.rs
index c6ca766b..9d00d511 100644
--- a/crates/tc2/src/desinstalar/maquina.rs
+++ b/crates/tc2/src/desinstalar/maquina.rs
@@ -516,7 +516,7 @@ fn claude(
                         }
                     } else {
                         let dueno = if cmd.trim_start().starts_with("taskctl") {
-                            "taskcode-016"
+                            crate::huella::DUENO_TASKCODE
                         } else {
                             "ajeno"
                         };
@@ -557,8 +557,13 @@ fn claude(
             .filter(|k| k.split('@').next() == Some("taskcode-plugin"))
         {
             v.push(
-                Accion::nueva(clave.as_str(), "plugin", "taskcode-016", Decision::Conserva)
-                    .motivo("desinstalacion-f9-10"),
+                Accion::nueva(
+                    clave.as_str(),
+                    "plugin",
+                    crate::huella::DUENO_TASKCODE,
+                    Decision::Conserva,
+                )
+                .motivo("desinstalacion-f9-10"),
             );
         }
     }
diff --git a/crates/tc2/src/desinstalar/mod.rs b/crates/tc2/src/desinstalar/mod.rs
index 1f5491fe..b9b1145b 100644
--- a/crates/tc2/src/desinstalar/mod.rs
+++ b/crates/tc2/src/desinstalar/mod.rs
@@ -20,6 +20,7 @@
 mod maquina;
 mod proyecto;
 pub mod puertos;
+mod taskcode;
 pub mod texto;
 
 use std::path::{Path, PathBuf};
@@ -51,6 +52,11 @@ pub struct Opciones {
     /// Borrar la rama local de estado (y las refs pendientes): el nombre
     /// exacto de la rama, como confirmacion.
     pub borrar_tareas: Option<String>,
+    /// Quitar lo de TaskCode (0.16 a 0.2x) y no lo de la 2.0 (F9-10, TASK-093a).
+    pub taskcode: bool,
+    /// Con `--taskcode --proyecto`: la base de la migracion, la de `actualizar
+    /// --informe --desde <sha>`.
+    pub desde: Option<String>,
 }
 
 /// Lee las opciones (sin `--json`).
@@ -74,6 +80,13 @@ pub fn leer_opciones(args: &[String]) -> Result<Opciones, Informe> {
                 };
                 op.borrar_tareas = Some(r.clone());
             }
+            "--taskcode" if !op.taskcode => op.taskcode = true,
+            "--desde" if op.desde.is_none() => {
+                let Some(d) = i.next() else {
+                    return Err(uso("sin-desde"));
+                };
+                op.desde = Some(d.clone());
+            }
             _ => return Err(uso("argumentos")),
         }
     }
@@ -83,6 +96,21 @@ pub fn leer_opciones(args: &[String]) -> Result<Opciones, Informe> {
     if (op.config || op.borrar_tareas.is_some()) && !op.proyecto {
         return Err(uso("opcion-de-proyecto"));
     }
+    if op.taskcode {
+        // Con --taskcode el plan solo tiene lo de TaskCode: las opciones de la
+        // 2.0 no caben. La maquina la hace TASK-093b.
+        if op.config || op.borrar_tareas.is_some() {
+            return Err(uso("opcion-de-la-2"));
+        }
+        if op.maquina {
+            return Err(uso("maquina-taskcode"));
+        }
+        if op.desde.is_none() {
+            return Err(uso("sin-desde"));
+        }
+    } else if op.desde.is_some() {
+        return Err(uso("desde-sin-taskcode"));
+    }
     if let Some(r) = &op.borrar_tareas
         && r != crate::huella::RAMA_ESTADO
     {
@@ -139,6 +167,14 @@ pub enum Efecto {
     Ninguno,
     /// Borrar un fichero.
     Fichero(PathBuf),
+    /// Borrar un fichero si sus bytes siguen siendo los del plan (sha256
+    /// `hash`); si cambiaron, no se toca (decision 10 de TASK-093).
+    FicheroSi {
+        /// El fichero.
+        ruta: PathBuf,
+        /// sha256 de los bytes al hacer el plan.
+        hash: String,
+    },
     /// Borrar una carpeta con todo lo de dentro.
     Carpeta(PathBuf),
     /// Borrar una carpeta si ha quedado vacia.
@@ -203,21 +239,36 @@ pub struct Extra {
     pub(crate) sha: Option<String>,
     /// Si impide aplicar el plan (`rechazada` sin tocar nada).
     pub(crate) bloquea: bool,
+    /// Con `--taskcode`, el tipo de su dato en el catalogo de F1-12
+    /// ([`crate::migrar::legado::Tipo::nombre`]): `dato=`.
+    pub(crate) dato: Option<&'static str>,
+    /// Con `--taskcode`, donde quedo su dato: `<commit de la migracion>:<ruta en
+    /// la rama de estado>` (`a=`, el nombre del plan de `actualizar`).
+    pub(crate) a: Option<String>,
 }
 
 /// Una linea del plan.
 pub type Accion = plan_dato::Accion<Decision, Efecto, Extra>;
 
 impl Accion {
+    /// Las claves propias de la linea, en orden.
+    fn mas(&self) -> [(&'static str, Option<&str>); 3] {
+        [
+            ("sha", self.extra.sha.as_deref()),
+            ("dato", self.extra.dato),
+            ("a", self.extra.a.as_deref()),
+        ]
+    }
+
     /// Linea `accion ruta=... clase=... dueno=... decision=...` (formato
     /// comun de [`LineaAccion`]).
     pub fn linea(&self) -> String {
-        self.comun(&[("sha", self.extra.sha.as_deref())], |l| l.texto())
+        self.comun(&self.mas(), |l| l.texto())
     }
 
     /// La misma linea en JSON.
     pub fn json(&self) -> String {
-        self.comun(&[("sha", self.extra.sha.as_deref())], |l| l.json())
+        self.comun(&self.mas(), |l| l.json())
     }
 
     /// Aviso para la persona por stderr (aunque la orden salga bien): la
@@ -324,6 +375,13 @@ pub(crate) fn avisos_de_hooks(settings: &Path, valor: &serde_json::Value) -> Vec
 /// recomendado).
 pub fn plan(op: &Opciones, c: &Contexto<'_>) -> Result<Vec<Accion>, Informe> {
     let mut v = Vec::new();
+    // Con --taskcode, solo lo de TaskCode (`leer_opciones` exige --desde).
+    if op.taskcode {
+        if let (true, Some(desde)) = (op.proyecto, op.desde.as_deref()) {
+            taskcode::plan_proyecto(desde, c, &mut v)?;
+        }
+        return Ok(v);
+    }
     if op.proyecto {
         proyecto::plan(op, c, &mut v)?;
     }
@@ -363,11 +421,11 @@ pub fn desinstalar(op: &Opciones, c: &Contexto<'_>) -> Hecho {
         let i = base(Resultado::Rechazada, &acciones)
             .con("motivo", motivo.clone())
             .con("ruta", b.ruta.clone())
-            .diagnostico(
+            .diagnostico(taskcode::diagnostico(&b).unwrap_or_else(|| {
                 Mensaje::nuevo(&txt::BLOQUEADA)
                     .con("ruta", b.ruta.clone())
-                    .con("motivo", motivo),
-            );
+                    .con("motivo", motivo)
+            }));
         return Hecho {
             acciones,
             informe: i,
@@ -421,13 +479,10 @@ pub fn desinstalar(op: &Opciones, c: &Contexto<'_>) -> Hecho {
 
 /// Aplica un efecto. `Err` con el texto del fallo.
 fn aplicar(e: &Efecto, c: &Contexto<'_>) -> Result<(), Mensaje> {
-    let no_existe = |r: std::io::Result<()>| match r {
-        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
-        otro => otro.map_err(externo),
-    };
     match e {
         Efecto::Ninguno => Ok(()),
         Efecto::Fichero(p) => no_existe(std::fs::remove_file(p)),
+        Efecto::FicheroSi { ruta, hash } => borrar_si(ruta, hash),
         Efecto::Carpeta(p) => no_existe(std::fs::remove_dir_all(p)),
         Efecto::CarpetaSiVacia(p) => match std::fs::read_dir(p).map(|mut d| d.next().is_none()) {
             Ok(true) => no_existe(std::fs::remove_dir(p)),
@@ -461,6 +516,26 @@ fn aplicar(e: &Efecto, c: &Contexto<'_>) -> Result<(), Mensaje> {
     }
 }
 
+/// Borra `ruta` si sus bytes tienen el sha256 `hash` (los del plan); si la
+/// persona lo cambio despues del plan, no se borra. Si ya no esta, nada.
+fn borrar_si(ruta: &Path, hash: &str) -> Result<(), Mensaje> {
+    match std::fs::read(ruta) {
+        Ok(b) if distribucion::sha256::hex(&b) != hash => {
+            Err(Mensaje::nuevo(&CAMBIO_DESDE_EL_PLAN).con("ruta", t(ruta)))
+        }
+        Ok(_) => no_existe(std::fs::remove_file(ruta)),
+        Err(e) => no_existe(Err(e)),
+    }
+}
+
+/// Un fallo de E/S para `{error}`; que ya no exista no es un fallo.
+fn no_existe(r: std::io::Result<()>) -> Result<(), Mensaje> {
+    match r {
+        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
+        otro => otro.map_err(externo),
+    }
+}
+
 /// Cambia `ruta` de `antes` a `despues`; si la persona lo cambio despues
 /// del plan, no se pisa.
 fn reescribir(ruta: &Path, antes: &[u8], despues: &[u8]) -> Result<(), Mensaje> {
@@ -529,6 +604,22 @@ mod tests {
     #[test]
     fn opciones() {
         let v = crate::prueba::cadenas;
+        assert_eq!(
+            leer_opciones(&v(&[
+                "--taskcode",
+                "--proyecto",
+                "--desde",
+                "abc",
+                "--simular"
+            ])),
+            Ok(Opciones {
+                proyecto: true,
+                simular: true,
+                taskcode: true,
+                desde: Some("abc".into()),
+                ..Opciones::default()
+            })
+        );
         assert_eq!(
             leer_opciones(&v(&["--proyecto", "--borrar-tareas", "taskcodetwo/tareas"])),
             Ok(Opciones {
@@ -548,6 +639,17 @@ mod tests {
                 "rama-no-coincide",
             ),
             (v(&["--proyecto", "x"]), "argumentos"),
+            // TASK-093a: --taskcode con --proyecto exige --desde; no se mezcla
+            // con las opciones de la 2.0 ni (hasta TASK-093b) con --maquina.
+            (v(&["--taskcode", "--proyecto"]), "sin-desde"),
+            (v(&["--taskcode", "--proyecto", "--desde"]), "sin-desde"),
+            (v(&["--proyecto", "--desde", "abc"]), "desde-sin-taskcode"),
+            (
+                v(&["--taskcode", "--proyecto", "--desde", "a", "--config"]),
+                "opcion-de-la-2",
+            ),
+            (v(&["--taskcode", "--maquina"]), "maquina-taskcode"),
+            (v(&["--taskcode", "--taskcode", "--proyecto"]), "argumentos"),
         ] {
             let i = leer_opciones(&args).err();
             assert_eq!(
@@ -585,6 +687,50 @@ mod tests {
         Ok(())
     }
 
+    /// Decision 10 de TASK-093: `FicheroSi` borra solo si los bytes siguen
+    /// siendo los del plan; si cambiaron no se toca y se dice; si ya no esta,
+    /// no es un fallo.
+    #[test]
+    fn fichero_si_no_borra_lo_cambiado() -> std::io::Result<()> {
+        let dir = crate::git::prueba::carpeta("desinstalar-fichero-si")?;
+        let ruta = dir.join("puertas.log");
+        std::fs::write(&ruta, "verde\n")?;
+        let hash = distribucion::sha256::hex(b"verde\n");
+        std::fs::write(&ruta, "otra\n")?;
+        let r = borrar_si(&ruta, &hash).map_err(|m| m.texto(Idioma::Es));
+        assert_eq!(
+            r,
+            Err(format!("{} cambio despues de hacer el plan", t(&ruta)))
+        );
+        assert_eq!(std::fs::read_to_string(&ruta)?, "otra\n");
+        std::fs::write(&ruta, "verde\n")?;
+        assert_eq!(borrar_si(&ruta, &hash), Ok(()));
+        assert!(!ruta.exists());
+        assert_eq!(borrar_si(&ruta, &hash), Ok(()));
+        Ok(())
+    }
+
+    /// T8 de TASK-093a: `dato=` y `a=` salen en la linea y en el JSON.
+    #[test]
+    fn dato_y_a_en_linea_y_json() {
+        let mut a = Accion::nueva(
+            "/r/.git/taskcode/puertas.log",
+            "git-taskcode",
+            "taskcode-016",
+            Decision::Borra,
+        );
+        a.extra.dato = Some("legado");
+        a.extra.a = Some("abc:legado/git-taskcode/puertas.log".to_owned());
+        assert_eq!(
+            a.linea(),
+            "accion ruta=/r/.git/taskcode/puertas.log clase=git-taskcode dueno=taskcode-016 decision=borra dato=legado a=abc:legado/git-taskcode/puertas.log"
+        );
+        assert_eq!(
+            a.json(),
+            "{\"accion\":{\"ruta\":\"/r/.git/taskcode/puertas.log\",\"clase\":\"git-taskcode\",\"dueno\":\"taskcode-016\",\"decision\":\"borra\",\"dato\":\"legado\",\"a\":\"abc:legado/git-taskcode/puertas.log\"}}"
+        );
+    }
+
     #[test]
     fn linea_y_json_de_una_accion() {
         let a = Accion::nueva("C:/a b", "plugin", "claude-code", Decision::Persona)
diff --git a/crates/tc2/src/desinstalar/proyecto.rs b/crates/tc2/src/desinstalar/proyecto.rs
index 4babdb68..987c3dcc 100644
--- a/crates/tc2/src/desinstalar/proyecto.rs
+++ b/crates/tc2/src/desinstalar/proyecto.rs
@@ -269,7 +269,12 @@ pub(super) fn plan(op: &Opciones, c: &Contexto<'_>, v: &mut Vec<Accion>) -> Resu
         );
         de_la_016 = !de_la_2;
         v.push(match (de_la_2, op.config) {
-            (false, _) => Accion::nueva(t(&config), "config", "taskcode-016", Decision::Conserva),
+            (false, _) => Accion::nueva(
+                t(&config),
+                "config",
+                huella::DUENO_TASKCODE,
+                Decision::Conserva,
+            ),
             // Con el esquema roto puede ser una config a medio editar: no se
             // borra sin que la persona lo vea; se le da la orden (TASK-117).
             (true, true) if motivo == Some(Motivo::ConfigInvalida) => {
@@ -287,7 +292,12 @@ pub(super) fn plan(op: &Opciones, c: &Contexto<'_>, v: &mut Vec<Accion>) -> Resu
     let personas = principal.join(crate::plataforma::personas::RUTA);
     if personas.is_file() {
         v.push(if de_la_016 {
-            Accion::nueva(t(&personas), "config", "taskcode-016", Decision::Conserva)
+            Accion::nueva(
+                t(&personas),
+                "config",
+                huella::DUENO_TASKCODE,
+                Decision::Conserva,
+            )
         } else if op.config {
             Accion::con_efecto(t(&personas), "config", Efecto::Fichero(personas.clone()))
         } else {
diff --git a/crates/tc2/src/desinstalar/taskcode.rs b/crates/tc2/src/desinstalar/taskcode.rs
new file mode 100644
index 00000000..3a32e886
--- /dev/null
+++ b/crates/tc2/src/desinstalar/taskcode.rs
@@ -0,0 +1,312 @@
+//! Plan de `desinstalar --taskcode --proyecto --desde <sha>` (F9-10, TASK-093a;
+//! ADR F1-12, adenda TASK-211): quita del proyecto lo que deja TaskCode (0.16 a 0.2x) sin
+//! perder ningun dato.
+//!
+//! Primero la puerta: el informe sin perdida de `actualizar --informe
+//! --desde <sha>` ([`crate::migrar::sin_perdida`]). Si no esta en verde
+//! (`perdidos`, `sin-migracion`, `sin-origen`...), una sola linea `clase=
+//! informe` que bloquea: `rechazada` sin tocar nada, tambien con
+//! `--simular`. En verde, cada linea dice el tipo de su dato (`dato=`) y,
+//! si esta en el legado, donde (`a=<migracion>:<ruta>`), sacados del
+//! veredicto y del catalogo ([`legado`]), sin recalcular:
+//!
+//! - cada fichero de `.git/taskcode/` igual en el legado se borra solo si
+//!   sus bytes siguen siendo los comparados ([`Efecto::FicheroSi`]);
+//!   `cadena.lock` (fila 77) es `regenerado`; uno cambiado tras migrar (o
+//!   que el informe no comparo) se conserva y bloquea (decision 6); luego
+//!   sus carpetas, si quedan vacias;
+//! - `logs/` y `.claude/` (filas 78 y 79) son del proyecto: se conservan;
+//! - lo versionado de tipo legado (filas 36, 69, 70, 83-85) lo quita la
+//!   persona con `git rm` (decision 5): `tc2` no escribe en `develop`.
+//!
+//! No toca la rama de estado, ni `develop`, ni la config de formato 2.
+
+use std::collections::BTreeMap;
+use std::path::Path;
+
+use super::{Accion, Contexto, Decision, Efecto, NOMBRE, t};
+use crate::contrato::{Informe, Resultado};
+use crate::git::estado::{dir_comun, entradas_de_arbol};
+use crate::git::localizar_principal;
+use crate::huella::DUENO_TASKCODE;
+use crate::i18n::Mensaje;
+use crate::i18n::catalogo::desinstalar as txt;
+use crate::instalacion::Shell;
+use crate::migrar::legado::{self, Tipo};
+use crate::migrar::{Veredicto, recorrer_git_taskcode};
+
+/// Clase de la linea de la puerta.
+const CLASE_INFORME: &str = "informe";
+
+/// Motivo de un fichero de `.git/taskcode/` que no es el del legado.
+const CAMBIADO: &str = "cambiado-tras-migrar";
+
+/// Las carpetas del proyecto que TaskCode usa y no son suyas (filas 78 y 79).
+const DEL_PROYECTO: [&str; 2] = ["logs", ".claude"];
+
+/// La linea que para el plan: el informe de `desde` no esta en verde.
+fn puerta(desde: &str, motivo: &str) -> Accion {
+    let mut a =
+        Accion::nueva(desde, CLASE_INFORME, DUENO_TASKCODE, Decision::Conserva).motivo(motivo);
+    a.extra.bloquea = true;
+    a
+}
+
+/// Una linea de TaskCode que se borra con `efecto`.
+fn borra(ruta: &Path, clase: &'static str, efecto: Efecto) -> Accion {
+    let mut a = Accion::nueva(t(ruta), clase, DUENO_TASKCODE, Decision::Borra);
+    a.efecto = efecto;
+    a
+}
+
+/// El tipo del dato de la ruta `ruta` en el catalogo: `legado` si va al
+/// legado ([`legado::al_legado`], tambien por la regla por defecto) y, si
+/// no, el de su fila ([`legado::fila_fichero`]).
+fn tipo_de(ruta: &str) -> Option<Tipo> {
+    if legado::al_legado(ruta).is_some() {
+        return Some(Tipo::Legado);
+    }
+    legado::fila_fichero(ruta).map(|x| x.tipo)
+}
+
+/// El diagnostico de la linea que bloquea, si es de este plan.
+pub(super) fn diagnostico(b: &Accion) -> Option<Mensaje> {
+    match (b.clase, b.motivo.as_deref()) {
+        (CLASE_INFORME, Some(m)) => Some(
+            Mensaje::nuevo(&txt::INFORME_NO_VERDE)
+                .con("desde", b.ruta.as_str())
+                .con("motivo", m),
+        ),
+        (_, Some(CAMBIADO)) => {
+            Some(Mensaje::nuevo(&txt::CAMBIADO_TRAS_MIGRAR).con("ruta", b.ruta.as_str()))
+        }
+        _ => None,
+    }
+}
+
+/// El plan de `--taskcode --proyecto --desde <desde>` en el proyecto de `c.dir`.
+pub(super) fn plan_proyecto(
+    desde: &str,
+    c: &Contexto<'_>,
+    v: &mut Vec<Accion>,
+) -> Result<(), Informe> {
+    let veredicto = match crate::migrar::sin_perdida(c.git, c.dir, desde) {
+        Ok(x) if x.perdidos.is_empty() => x,
+        Ok(_) => {
+            v.push(puerta(desde, "perdidos"));
+            return Ok(());
+        }
+        Err(i) if i.resultado == Resultado::Rechazada => {
+            v.push(puerta(desde, i.valor("motivo").unwrap_or("rechazada")));
+            return Ok(());
+        }
+        Err(i) => return Err(i.renombrado(NOMBRE)),
+    };
+    let principal = localizar_principal(c.git, c.dir).map_err(|i| i.renombrado(NOMBRE))?;
+    let comun = dir_comun(c.git, &principal, NOMBRE)?;
+    git_taskcode(&comun, &veredicto, v)?;
+    for carpeta in DEL_PROYECTO {
+        let p = principal.join(carpeta);
+        if p.exists() {
+            let mut a = Accion::nueva(t(&p), "carpeta", "proyecto", Decision::Conserva);
+            a.extra.dato = Some(Tipo::DelProyecto.nombre());
+            v.push(a);
+        }
+    }
+    versionados(c, &principal, &veredicto, v)
+}
+
+/// Las lineas de `.git/taskcode/` de la carpeta comun `comun` frente al
+/// veredicto `ver`: sus ficheros en orden de ruta y despues sus carpetas, de
+/// la mas honda a la raiz. Nada si no existe.
+pub(super) fn git_taskcode(
+    comun: &Path,
+    ver: &Veredicto,
+    v: &mut Vec<Accion>,
+) -> Result<(), Informe> {
+    let Some((ficheros, carpetas)) =
+        recorrer_git_taskcode(comun).map_err(|i| i.renombrado(NOMBRE))?
+    else {
+        return Ok(());
+    };
+    for f in &ficheros {
+        let tipo = tipo_de(&f.ruta);
+        let local = ver.locales.iter().find(|l| l.ruta == f.ruta);
+        let igual = local.filter(|_| !ver.cambiados.contains(&f.ruta));
+        let mut a = match (igual, tipo) {
+            (Some(l), _) => borra(
+                &f.path,
+                "git-taskcode",
+                Efecto::FicheroSi {
+                    ruta: f.path.clone(),
+                    hash: l.hash.clone(),
+                },
+            ),
+            // Sin dato propio (`cadena.lock`): se borra si no cambia.
+            (None, Some(Tipo::Regenerado)) => {
+                let Some(bytes) = crate::lectura::opcional(NOMBRE, &f.path)? else {
+                    continue;
+                };
+                borra(
+                    &f.path,
+                    "git-taskcode",
+                    Efecto::FicheroSi {
+                        ruta: f.path.clone(),
+                        hash: distribucion::sha256::hex(&bytes),
+                    },
+                )
+            }
+            // Lo nuevo no esta en el legado: borrarlo lo perderia.
+            (None, _) => {
+                let mut a = Accion::nueva(
+                    t(&f.path),
+                    "git-taskcode",
+                    DUENO_TASKCODE,
+                    Decision::Conserva,
+                )
+                .motivo(CAMBIADO);
+                a.extra.bloquea = true;
+                a
+            }
+        };
+        a.extra.dato = tipo.map(Tipo::nombre);
+        a.extra.a = local.map(|l| l.a.clone());
+        v.push(a);
+    }
+    for d in &carpetas {
+        v.push(borra(
+            &d.path,
+            "carpeta",
+            Efecto::CarpetaSiVacia(d.path.clone()),
+        ));
+    }
+    Ok(())
+}
+
+/// Lo versionado de tipo legado en el commit actual (filas 36, 69, 70 y
+/// 83-85; la config no, que tras migrar es la de formato 2): lo quita la
+/// persona con `git rm` si su copia del legado de la migracion es igual
+/// (decision 5); si no, se conserva y se dice.
+fn versionados(
+    c: &Contexto<'_>,
+    principal: &Path,
+    ver: &Veredicto,
+    v: &mut Vec<Accion>,
+) -> Result<(), Informe> {
+    let en_legado: BTreeMap<String, String> =
+        entradas_de_arbol(c.git, principal, NOMBRE, &ver.migracion)?
+            .into_iter()
+            .map(|e| (e.ruta, e.sha))
+            .collect();
+    let shell = Shell::de_sistema(c.entorno.sistema);
+    for e in entradas_de_arbol(c.git, principal, NOMBRE, "HEAD")? {
+        let de_tipo_legado = legado::fila_fichero(&e.ruta).is_some_and(|x| x.tipo == Tipo::Legado);
+        if !de_tipo_legado || e.ruta == crate::config::RUTA {
+            continue;
+        }
+        let Some(al) = legado::al_legado(&e.ruta) else {
+            continue;
+        };
+        let mut a = Accion::nueva(
+            t(&principal.join(&e.ruta)),
+            "versionado",
+            DUENO_TASKCODE,
+            Decision::Persona,
+        );
+        a = if en_legado.get(&al.destino) == Some(&e.sha) {
+            a.motivo("versionado")
+                .orden(format!("git rm -- {}", shell.comillas(&e.ruta)))
+        } else {
+            a.decision = Decision::Conserva;
+            a.motivo("distinto-del-legado")
+        };
+        a.extra.dato = Some(Tipo::Legado.nombre());
+        a.extra.a = Some(format!("{}:{}", ver.migracion, al.destino));
+        v.push(a);
+    }
+    Ok(())
+}
+
+#[cfg(test)]
+#[allow(clippy::unwrap_used)]
+mod tests {
+    use super::*;
+    use crate::migrar::LocalComparado;
+
+    /// T6 de TASK-093a (decision 6): un fichero de `.git/taskcode/` que el
+    /// veredicto da por cambiado tras migrar se conserva y bloquea, con su
+    /// dato y donde esta su copia; el igual se borra comprobando sus bytes;
+    /// `cadena.lock`, sin legado, es `regenerado`; uno que el informe no
+    /// comparo tambien bloquea; las carpetas, al final y de dentro afuera.
+    #[test]
+    fn cambiado_tras_migrar_bloquea() -> std::io::Result<()> {
+        let comun = crate::git::prueba::carpeta("desinstalar-taskcode-cambiado")?;
+        let raiz = comun.join("taskcode");
+        std::fs::create_dir_all(raiz.join("gitflow"))?;
+        std::fs::write(raiz.join("puertas.log"), "nuevo\n")?;
+        std::fs::write(raiz.join("progreso.json"), "{}\n")?;
+        std::fs::write(raiz.join("cadena.lock"), "")?;
+        std::fs::write(raiz.join("gitflow/x.log"), "x\n")?;
+        let local = |r: &str, hash: &str| LocalComparado {
+            ruta: format!(".git/taskcode/{r}"),
+            a: format!("m:legado/git-taskcode/{r}"),
+            hash: hash.to_owned(),
+        };
+        let ver = Veredicto {
+            migracion: "m".to_owned(),
+            locales: vec![local("progreso.json", "h1"), local("puertas.log", "h2")],
+            cambiados: vec![".git/taskcode/puertas.log".to_owned()],
+            ..Veredicto::default()
+        };
+        let mut v = Vec::new();
+        git_taskcode(&comun, &ver, &mut v).unwrap();
+        let p = |r: &str| crate::contrato::escapar_valor(&t(&raiz.join(r)), false);
+        let raiz_t = crate::contrato::escapar_valor(&t(&raiz), false);
+        let lineas: Vec<String> = v.iter().map(Accion::linea).collect();
+        assert_eq!(
+            lineas,
+            [
+                format!(
+                    "accion ruta={} clase=git-taskcode dueno=taskcode-016 decision=borra dato=regenerado",
+                    p("cadena.lock")
+                ),
+                format!(
+                    "accion ruta={} clase=git-taskcode dueno=taskcode-016 decision=conserva motivo=cambiado-tras-migrar dato=legado",
+                    p("gitflow/x.log")
+                ),
+                format!(
+                    "accion ruta={} clase=git-taskcode dueno=taskcode-016 decision=borra dato=legado a=m:legado/git-taskcode/progreso.json",
+                    p("progreso.json")
+                ),
+                format!(
+                    "accion ruta={} clase=git-taskcode dueno=taskcode-016 decision=conserva motivo=cambiado-tras-migrar dato=legado a=m:legado/git-taskcode/puertas.log",
+                    p("puertas.log")
+                ),
+                format!(
+                    "accion ruta={} clase=carpeta dueno=taskcode-016 decision=borra",
+                    p("gitflow")
+                ),
+                format!("accion ruta={raiz_t} clase=carpeta dueno=taskcode-016 decision=borra"),
+            ]
+        );
+        let bloquean: Vec<bool> = v.iter().map(|a| a.extra.bloquea).collect();
+        assert_eq!(bloquean, [false, true, false, true, false, false]);
+        assert_eq!(
+            v.get(2).map(|a| a.efecto.clone()),
+            Some(Efecto::FicheroSi {
+                ruta: raiz.join("progreso.json"),
+                hash: "h1".to_owned()
+            })
+        );
+        assert_eq!(
+            v.get(3)
+                .and_then(diagnostico)
+                .map(|m| m.texto(crate::i18n::Idioma::Es)),
+            Some(format!(
+                "no se ha tocado nada: {} cambio despues de la migracion y lo nuevo no esta en el legado. Copialo donde quieras conservarlo (o borralo tu) y repite",
+                t(&raiz.join("puertas.log"))
+            ))
+        );
+        Ok(())
+    }
+}
diff --git a/crates/tc2/src/huella.rs b/crates/tc2/src/huella.rs
index caf46144..ee3eaa18 100644
--- a/crates/tc2/src/huella.rs
+++ b/crates/tc2/src/huella.rs
@@ -95,6 +95,10 @@ pub const LINEAS_EXCLUDE: [&str; 2] = [concat!("/.", nombre!(), "/worktrees/"),
 /// llamaba `taskcode-*`).
 pub const PREFIJO_RULESETS: &str = concat!(nombre!(), "-");
 
+/// El dueno de lo de TaskCode (0.16 a 0.2x; el valor es contrato de F2-14) en las lineas `accion` de `init` y
+/// `desinstalar` (`dueno=`): el unico sitio que lo escribe (TASK-093a).
+pub const DUENO_TASKCODE: &str = "taskcode-016";
+
 /// Texto del `LEEME.md` del commit raiz de la rama de estado.
 pub(crate) const TEXTO_LEEME: &str = concat!(
     "# Rama de estado de TaskCodeTwo\n\nEsta rama (`",
@@ -128,6 +132,8 @@ mod tests {
         assert!(TEXTO_LEEME.contains(&format!("(`{RAMA_ESTADO}`)")));
         assert_eq!(RUTA_WORKFLOW, format!(".github/workflows/{NOMBRE}.yml"));
         assert_eq!(PREFIJO_RULESETS, format!("{NOMBRE}-"));
+        // El de TaskCode no sale de este nombre: no comparten nada.
+        assert_eq!(DUENO_TASKCODE, "taskcode-016");
         // Los ficheros de la carpeta comun no se pisan entre si.
         let ficheros = [
             FICHERO_CERROJO,
diff --git a/crates/tc2/src/i18n/catalogo/desinstalar.rs b/crates/tc2/src/i18n/catalogo/desinstalar.rs
index 2c02d85a..bff3eeb5 100644
--- a/crates/tc2/src/i18n/catalogo/desinstalar.rs
+++ b/crates/tc2/src/i18n/catalogo/desinstalar.rs
@@ -2,8 +2,16 @@
 
 crate::i18n::textos! {
     USO_DESINSTALAR {
-        es: "uso: desinstalar (--maquina | --proyecto) [--simular] [--config] [--borrar-tareas <rama>] [--json]; --config y --borrar-tareas solo con --proyecto",
-        en: "usage: desinstalar (--maquina | --proyecto) [--simular] [--config] [--borrar-tareas <branch>] [--json]; --config and --borrar-tareas only with --proyecto",
+        es: "uso: desinstalar (--maquina | --proyecto) [--simular] [--config] [--borrar-tareas <rama>] [--json]; --config y --borrar-tareas solo con --proyecto. Lo de TaskCode (0.16 a 0.2x): desinstalar --taskcode --proyecto --desde <sha> [--simular] [--json]",
+        en: "usage: desinstalar (--maquina | --proyecto) [--simular] [--config] [--borrar-tareas <branch>] [--json]; --config and --borrar-tareas only with --proyecto. What TaskCode (0.16 to 0.2x) left: desinstalar --taskcode --proyecto --desde <sha> [--simular] [--json]",
+    }
+    INFORME_NO_VERDE {
+        es: "no se ha tocado nada: el informe sin perdida de la migracion de {desde} no esta en verde ({motivo}). Miralo con tc2 actualizar --informe --desde {desde}, recupera lo que falte y repite",
+        en: "nothing was touched: the no-loss report of the migration from {desde} is not green ({motivo}). Check it with tc2 actualizar --informe --desde {desde}, recover what is missing and try again",
+    }
+    CAMBIADO_TRAS_MIGRAR {
+        es: "no se ha tocado nada: {ruta} cambio despues de la migracion y lo nuevo no esta en el legado. Copialo donde quieras conservarlo (o borralo tu) y repite",
+        en: "nothing was touched: {ruta} changed after the migration and the new content is not in the legacy copy. Copy it wherever you want to keep it (or delete it yourself) and try again",
     }
     QUE_DESINSTALAR {
         es: "Quita tc2 de la maquina o del proyecto; con --simular solo muestra el plan.",
diff --git a/crates/tc2/src/init/inventario.rs b/crates/tc2/src/init/inventario.rs
index e1869869..ae06e216 100644
--- a/crates/tc2/src/init/inventario.rs
+++ b/crates/tc2/src/init/inventario.rs
@@ -435,9 +435,14 @@ fn status_line(principal: &Path) -> Accion {
 
 /// Linea `rechaza motivo=proyecto-016` (C4).
 fn rechazo_016(ruta: String, clase: &'static str) -> Accion {
-    let mut a = Accion::nueva(ruta.clone(), clase, "taskcode-016", Decision::Rechaza)
-        .motivo("proyecto-016")
-        .orden(ARREGLO_016);
+    let mut a = Accion::nueva(
+        ruta.clone(),
+        clase,
+        crate::huella::DUENO_TASKCODE,
+        Decision::Rechaza,
+    )
+    .motivo("proyecto-016")
+    .orden(ARREGLO_016);
     a.extra.diagnostico = Some(
         Mensaje::nuevo(&txt::PROYECTO_016)
             .con("ruta", ruta)
diff --git a/crates/tc2/src/migrar.rs b/crates/tc2/src/migrar.rs
index 40dec975..9cc60fbc 100644
--- a/crates/tc2/src/migrar.rs
+++ b/crates/tc2/src/migrar.rs
@@ -352,6 +352,19 @@ pub(crate) fn origen(g: &Git, dir: &Path, desde: &str) -> Result<Origen, Informe
     })
 }
 
+/// Un fichero local de [`Veredicto::locales`] (para construirlo en tests).
+#[cfg(test)]
+pub(crate) use informe::Local as LocalComparado;
+pub(crate) use informe::Veredicto;
+
+/// El informe sin perdida de `actualizar --informe --desde <desde>`
+/// (TASK-212c, TASK-216) como dato, sin presentarlo: lo consume `desinstalar
+/// --taskcode` (TASK-093a). `Err` con la misma linea que daria el informe
+/// (`sin-origen`, `sin-migracion`, `desde`, `config-016` o un error).
+pub(crate) fn sin_perdida(g: &Git, dir: &Path, desde: &str) -> Result<Veredicto, Informe> {
+    informe::evaluar(g, dir, desde)
+}
+
 /// Los movimientos de las tareas de la vista: una accion por tarea, en
 /// orden de carpeta e ID. Devuelve tambien las precondiciones (tareas a
 /// medias) y los totales.
@@ -499,16 +512,29 @@ fn error_de_io(ruta: &Path, e: &std::io::Error) -> Informe {
     Informe::nuevo(NOMBRE, Resultado::Error).diagnostico(git::rama::error_de_fichero(ruta, e))
 }
 
-/// Los ficheros de `.git/taskcode/` de la carpeta comun `comun`, en orden de
-/// ruta, leidos una vez; `None` si la carpeta no existe (TASK-212b).
-fn leer_git_taskcode(comun: &Path) -> Result<Option<Vec<Local>>, Informe> {
+/// Una entrada de `.git/taskcode/` sin leer: su ruta (`.git/taskcode/<rel>`,
+/// con `/`), donde esta y si todo su nombre es UTF-8.
+pub(crate) struct EntradaLocal {
+    pub ruta: String,
+    pub path: PathBuf,
+    pub utf8: bool,
+}
+
+/// Los ficheros y las carpetas de `.git/taskcode/`, en ese orden.
+pub(crate) type Recorrido = (Vec<EntradaLocal>, Vec<EntradaLocal>);
+
+/// Lo que hay en `.git/taskcode/` de la carpeta comun `comun`: los ficheros,
+/// en orden de ruta, y las carpetas (la raiz incluida), de la mas honda a la
+/// menos; `None` si la carpeta no existe. El unico recorrido: lo usan el
+/// legado (TASK-212b) y `desinstalar --taskcode` (TASK-093a).
+pub(crate) fn recorrer_git_taskcode(comun: &Path) -> Result<Option<Recorrido>, Informe> {
     let raiz = comun.join(legado::GIT_TASKCODE.trim_start_matches(".git/"));
     match std::fs::symlink_metadata(&raiz) {
         Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
         Err(e) => return Err(error_de_io(&raiz, &e)),
         Ok(_) => {}
     }
-    let mut v = Vec::new();
+    let (mut ficheros, mut carpetas) = (Vec::new(), Vec::new());
     let mut pila = vec![(raiz, legado::GIT_TASKCODE.to_owned(), true)];
     while let Some((dir, rel, utf8)) = pila.pop() {
         for e in std::fs::read_dir(&dir).map_err(|e| error_de_io(&dir, &e))? {
@@ -518,18 +544,49 @@ fn leer_git_taskcode(comun: &Path) -> Result<Option<Vec<Local>>, Informe> {
             let utf8 = utf8 && nombre.to_str().is_some();
             if e.file_type().map_err(|e| error_de_io(&p, &e))?.is_dir() {
                 pila.push((p, ruta, utf8));
-            } else if legado::al_legado(&ruta).is_some() {
-                // Solo se lee lo que va al legado: un fichero que no va
-                // (`cadena.lock`, fila 77) y desaparece no rompe la orden.
-                match std::fs::read(&p) {
-                    Ok(bytes) => v.push(Local { ruta, bytes, utf8 }),
-                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
-                    Err(e) => return Err(error_de_io(&p, &e)),
-                }
+            } else {
+                ficheros.push(EntradaLocal {
+                    ruta,
+                    path: p,
+                    utf8,
+                });
             }
         }
+        carpetas.push(EntradaLocal {
+            ruta: rel,
+            path: dir,
+            utf8,
+        });
+    }
+    ficheros.sort_by(|a, b| a.ruta.cmp(&b.ruta));
+    // Las de dentro detras de su carpeta en orden de ruta: al reves, antes.
+    carpetas.sort_by(|a, b| b.ruta.cmp(&a.ruta));
+    Ok(Some((ficheros, carpetas)))
+}
+
+/// Los ficheros de `.git/taskcode/` de la carpeta comun `comun`, en orden de
+/// ruta, leidos una vez; `None` si la carpeta no existe (TASK-212b).
+fn leer_git_taskcode(comun: &Path) -> Result<Option<Vec<Local>>, Informe> {
+    let Some((ficheros, _)) = recorrer_git_taskcode(comun)? else {
+        return Ok(None);
+    };
+    let mut v = Vec::new();
+    // Solo se lee lo que va al legado: un fichero que no va (`cadena.lock`,
+    // fila 77) y desaparece no rompe la orden.
+    for e in ficheros
+        .into_iter()
+        .filter(|e| legado::al_legado(&e.ruta).is_some())
+    {
+        match std::fs::read(&e.path) {
+            Ok(bytes) => v.push(Local {
+                ruta: e.ruta,
+                bytes,
+                utf8: e.utf8,
+            }),
+            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
+            Err(err) => return Err(error_de_io(&e.path, &err)),
+        }
     }
-    v.sort_by(|a, b| a.ruta.cmp(&b.ruta));
     Ok(Some(v))
 }
 
diff --git a/crates/tc2/src/migrar/informe.rs b/crates/tc2/src/migrar/informe.rs
index b249463a..b2b1302b 100644
--- a/crates/tc2/src/migrar/informe.rs
+++ b/crates/tc2/src/migrar/informe.rs
@@ -324,17 +324,37 @@ fn recuperaciones(
     Ok(v)
 }
 
-/// Lo que cuenta el informe: los recuentos del origen y lo perdido.
-#[derive(Default)]
-struct Recuento {
-    recuperaciones: usize,
-    tareas: usize,
-    campos: usize,
-    config: usize,
-    ficheros: usize,
-    locales: usize,
-    cambiados: Vec<String>,
-    perdidos: Vec<String>,
+/// Un fichero de `.git/taskcode/` comparado con su copia en el legado de la
+/// migracion (TASK-093a: lo que `desinstalar --taskcode` puede borrar).
+#[derive(Debug, Clone, PartialEq, Eq)]
+pub(crate) struct Local {
+    /// `.git/taskcode/<rel>`.
+    pub ruta: String,
+    /// Donde quedo su dato: `<commit de la migracion>:<ruta en el legado>`.
+    pub a: String,
+    /// sha256 de los bytes que se compararon.
+    pub hash: String,
+}
+
+/// Lo que calcula el informe sin perdida (TASK-093a: la parte de calculo de
+/// [`evaluar`], que presenta [`informe`] y consume `desinstalar --taskcode`): los
+/// recuentos del origen, lo perdido y donde esta cada fichero local.
+#[derive(Debug, Clone, Default, PartialEq, Eq)]
+pub(crate) struct Veredicto {
+    /// `desde` resuelto a su SHA.
+    pub base: String,
+    /// El commit de formato 2 de la migracion ([`migracion`]).
+    pub migracion: String,
+    pub recuperaciones: usize,
+    pub tareas: usize,
+    pub campos: usize,
+    pub config: usize,
+    pub ficheros: usize,
+    /// Los ficheros de `.git/taskcode/` que van al legado, en orden de ruta.
+    pub locales: Vec<Local>,
+    /// Los de `locales` cuyos bytes ya no son los del legado.
+    pub cambiados: Vec<String>,
+    pub perdidos: Vec<String>,
 }
 
 /// La orden `actualizar --informe --desde <desde>` en `dir`: `ok ...
@@ -343,10 +363,12 @@ struct Recuento {
 /// ni config en `desde`, `rechazada motivo=sin-origen`; sin migracion de
 /// `desde` en la rama de estado, `rechazada motivo=sin-migracion`.
 pub(super) fn orden(g: &Git, dir: &Path, desde: &str) -> Informe {
-    evaluar(g, dir, desde).unwrap_or_else(|i| i)
+    evaluar(g, dir, desde).map_or_else(|i| i, |v| informe(&v))
 }
 
-fn evaluar(g: &Git, dir: &Path, desde: &str) -> Result<Informe, Informe> {
+/// El calculo del informe: el [`Veredicto`], o la linea que lo para
+/// (`sin-origen`, `sin-migracion`, `desde`, `config-016` o un error).
+pub(super) fn evaluar(g: &Git, dir: &Path, desde: &str) -> Result<Veredicto, Informe> {
     let super::Origen {
         principal,
         base,
@@ -363,11 +385,11 @@ fn evaluar(g: &Git, dir: &Path, desde: &str) -> Result<Informe, Informe> {
         .map_err(super::config_016)?;
     let (m, rama) = migracion(g, &principal, &base)?;
     let recs = recuperaciones(g, &principal, &base, &m, &rama)?;
-    let mut r = Recuento {
+    let mut r = Veredicto {
         recuperaciones: recs.len(),
         tareas: tareas.len(),
         config: plana.len(),
-        ..Recuento::default()
+        ..Veredicto::default()
     };
 
     let rutas: Vec<String> = tareas
@@ -417,17 +439,24 @@ fn evaluar(g: &Git, dir: &Path, desde: &str) -> Result<Informe, Informe> {
         .collect();
     let nombres: Vec<String> = locales.iter().map(|(_, _, n)| n.clone()).collect();
     let escritos = ge::leer_objetos(g, &principal, NOMBRE, &nombres)?;
-    r.locales = locales.len();
-    for ((ruta, bytes, _), escrito) in locales.into_iter().zip(escritos) {
+    for ((ruta, bytes, a), escrito) in locales.into_iter().zip(escritos) {
         if escrito.as_deref() != Some(bytes.as_slice()) {
-            r.cambiados.push(ruta);
+            r.cambiados.push(ruta.clone());
         }
+        r.locales.push(Local {
+            ruta,
+            a,
+            hash: distribucion::sha256::hex(&bytes),
+        });
     }
-    Ok(informe(&r, &base, &m))
+    r.base = base;
+    r.migracion = m;
+    Ok(r)
 }
 
-/// La linea final del informe.
-fn informe(r: &Recuento, base: &str, m: &str) -> Informe {
+/// La linea final del informe: la presentacion de [`Veredicto`].
+fn informe(r: &Veredicto) -> Informe {
+    let (base, m) = (r.base.as_str(), r.migracion.as_str());
     let mut i = if r.perdidos.is_empty() {
         Informe::nuevo(NOMBRE, Resultado::Ok)
     } else {
@@ -441,7 +470,7 @@ fn informe(r: &Recuento, base: &str, m: &str) -> Informe {
     .con("campos", r.campos.to_string())
     .con("config", r.config.to_string())
     .con("ficheros", r.ficheros.to_string())
-    .con("locales", r.locales.to_string())
+    .con("locales", r.locales.len().to_string())
     .con("cambiados", r.cambiados.len().to_string());
     if !r.cambiados.is_empty() {
         i = i.con_lista("cambiado", r.cambiados.clone());
````

## Excluido del diff (4 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-093a/tarea.md                                                     | 59 -----------------------------------------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-093a/planificacion/brainstorm/peticion-plan-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-093a/planificacion/plan-final.md                 |  0
 tareas/02-en-curso/TASK-093a/tarea.md                                                      | 84 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 4 files changed, 84 insertions(+), 59 deletions(-)
````

## Tests del diff (4 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/actualizar_proyecto.rs" ":(literal)crates/tc2/tests/comun/migrado.rs" ":(literal)crates/tc2/tests/comun/mod.rs" ":(literal)crates/tc2/tests/desinstalar.rs"
````

````
crates/tc2/tests/actualizar_proyecto.rs | 311 +++---------------------------------------------------------------------------------------------------------------------------------------------------
 crates/tc2/tests/comun/migrado.rs       | 315 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 crates/tc2/tests/comun/mod.rs           |   1 +
 crates/tc2/tests/desinstalar.rs         | 273 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 4 files changed, 594 insertions(+), 306 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `puerta` (crates/tc2/src/desinstalar/taskcode.rs:48) ~ `Puerta` (crates/tc2/src/plataforma/puertas.rs:177), `puertas` (crates/tc2/src/init/aplicar.rs:62), `puertas` (crates/tc2/src/init/inventario.rs:863) y 2 mas
- `borra` (crates/tc2/src/desinstalar/taskcode.rs:56) ~ `Borrar` (crates/tc2/src/actualizar_cli.rs:603), `borrar` (crates/tc2/src/progreso/fichero.rs:226), `borrar` (crates/tc2/src/progreso/lote.rs:278) y 2 mas
- `tipo_de` (crates/tc2/src/desinstalar/taskcode.rs:65) ~ `tipo_de` (crates/tc2/tests/hallazgos.rs:769)
- `diagnostico` (crates/tc2/src/desinstalar/taskcode.rs:73) ~ `diagnostico` (crates/tc2/src/contrato.rs:130), `diagnostico_en` (crates/tc2/src/contrato.rs:219)
- `git_taskcode` (crates/tc2/src/desinstalar/taskcode.rs:122) ~ `git_taskcode` (crates/tc2/tests/actualizar_proyecto.rs:1077)
- `versionados` (crates/tc2/src/desinstalar/taskcode.rs:190) ~ `versionado` (crates/tc2/src/confianza/cierre.rs:121)
- `Local` (crates/tc2/src/migrar/informe.rs:330) ~ `Local` (crates/tc2/src/estado/lectura.rs:239), `local` (crates/tc2/src/hallazgos/mod.rs:2068), `Local` (crates/tc2/src/migrar.rs:491)
- `Veredicto` (crates/tc2/src/migrar/informe.rs:343) ~ `Veredicto` (crates/tc2/src/desinstalar/maquina.rs:364), `Veredicto` (crates/tc2/src/hallazgos/mod.rs:1531), `veredicto` (crates/tc2/src/hallazgos/mod.rs:1676) y 4 mas
- `evaluar` (crates/tc2/src/migrar/informe.rs:371) ~ `evaluar` (crates/tc2/src/migrar/criterio.rs:248), `evaluar` (crates/tc2/src/migrar/recuperar.rs:314), `evaluar` (crates/tc2/src/plataforma/puertas.rs:71)
- `informe` (crates/tc2/src/migrar/informe.rs:458) ~ `informe` (crates/tc2/src/config/mod.rs:439), `Informe` (crates/tc2/src/contrato.rs:90), `informe` (crates/tc2/src/descarga.rs:157) y 11 mas

