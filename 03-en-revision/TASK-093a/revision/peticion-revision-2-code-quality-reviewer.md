# Peticion de revision — TASK-093a (ronda 2)

- Tarea: TASK-093a — proyecto, puerta y simular (parte a de TASK-093)
- Rama revisada: feature/task-093-f9-10-desinstalacion-limpia-de-taskcode
- Rama base: develop
- Commit revisado (HEAD): 484dfa9a4c4cd7b1176cf859727ebcfdd4675b29
- Fecha: 2026-12-18
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-093a (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde b3cb5637f08a96d68ec2f7dadd0f91086cc6a62b (el commit revisado en la ronda anterior)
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

- tareas/03-en-revision/TASK-093a/tarea.md
- tareas/03-en-revision/TASK-093a/planificacion/
- crates/tc2/src/desinstalar/mod.rs
- crates/tc2/src/desinstalar/taskcode.rs
- crates/tc2/src/i18n/catalogo/desinstalar.rs
- crates/tc2/tests/desinstalar.rs

## Hallazgos de la ronda 1 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

Tus 2 hallazgo(s) MENOR de la ronda 1 no estan en la tabla: los comprueba quien coordina. No los revises de nuevo, ni el resto de la rama.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| H1 | IMPORTANTE | corregido (197df07c) | crates/tc2/src/desinstalar/taskcode.rs:216 | informe-revision-1-code-quality-reviewer.md |

## Commits a revisar (git log b3cb5637f08a96d68ec2f7dadd0f91086cc6a62b..HEAD)

````
484dfa9a docs(TASK-093a): hallazgos de la ronda 1 corregidos
bd25cd32 fix(TASK-093a): motivo no-esta-en-el-legado para lo que nunca llego al legado
197df07c test(TASK-093a): versionado distinto del legado se conserva sin git rm
9db144d9 test(TASK-093a): despacho de FicheroSi al aplicar y comentario de modulo con --taskcode
f24f0154 chore(TASK-093a): peticion de revision ronda 1
````

## Diff desde la ronda anterior (git diff b3cb5637f08a96d68ec2f7dadd0f91086cc6a62b..HEAD)

````diff
diff --git a/crates/tc2/src/desinstalar/mod.rs b/crates/tc2/src/desinstalar/mod.rs
index b9b1145b..96f03908 100644
--- a/crates/tc2/src/desinstalar/mod.rs
+++ b/crates/tc2/src/desinstalar/mod.rs
@@ -14,6 +14,11 @@
 //! `--config` y la rama de estado local solo con `--borrar-tareas <rama>`;
 //! la remota nunca (D1, D2).
 //!
+//! Lo de TaskCode (0.16 a 0.2x) solo con `--taskcode --proyecto --desde
+//! <sha>` (TASK-093a): pasa por la puerta del informe sin perdida de la
+//! migracion de `<sha>` y borra `.git/taskcode/` comprobando los bytes de
+//! cada fichero contra su copia en el legado.
+//!
 //! Salida: una linea `accion ruta=... clase=... dueno=... decision=...` por
 //! accion y al final la linea de contrato `desinstalar <resultado> ...`.
 
@@ -393,15 +398,19 @@ pub fn plan(op: &Opciones, c: &Contexto<'_>) -> Result<Vec<Accion>, Informe> {
 
 /// `desinstalar` con las opciones ya leidas.
 pub fn desinstalar(op: &Opciones, c: &Contexto<'_>) -> Hecho {
+    match plan(op, c) {
+        Ok(v) => con_plan(op, c, v),
+        Err(i) => Hecho::solo(i),
+    }
+}
+
+/// La puerta, la aplicacion y la linea final de un plan ya hecho.
+fn con_plan(op: &Opciones, c: &Contexto<'_>, mut acciones: Vec<Accion>) -> Hecho {
     let ambito = match (op.proyecto, op.maquina) {
         (true, true) => "proyecto,maquina",
         (true, false) => "proyecto",
         _ => "maquina",
     };
-    let mut acciones = match plan(op, c) {
-        Ok(v) => v,
-        Err(i) => return Hecho::solo(i),
-    };
     let base = |r: Resultado, acciones: &[Accion]| {
         let n = |d: Decision| acciones.iter().filter(|a| a.decision == d).count();
         let mut i = Informe::nuevo(NOMBRE, r).con("ambito", ambito);
@@ -710,6 +719,54 @@ mod tests {
         Ok(())
     }
 
+    /// Ronda 1 de TASK-093a (H1): un plan con `FicheroSi` cuyo fichero
+    /// cambia antes de aplicarlo no lo borra; sale `error` con
+    /// `FALLO_AL_APLICAR` y la linea queda `pendiente motivo=error`.
+    #[test]
+    fn fichero_si_cambiado_al_aplicar_es_error() -> std::io::Result<()> {
+        let dir = crate::git::prueba::carpeta("desinstalar-fichero-si-aplicar")?;
+        let ruta = dir.join("puertas.log");
+        let mut a = Accion::nueva(t(&ruta), "git-taskcode", "taskcode-016", Decision::Borra);
+        a.efecto = Efecto::FicheroSi {
+            ruta: ruta.clone(),
+            hash: distribucion::sha256::hex(b"verde\n"),
+        };
+        std::fs::write(&ruta, "otra\n")?;
+        let entorno = Entorno {
+            sistema: Sistema::actual(),
+            home: Some(dir.to_path_buf()),
+            local_app_data: None,
+            xdg_cache_home: None,
+            install_dir: None,
+            claude_config_dir: None,
+            exe: dir.join("tc2"),
+            pid: 0,
+        };
+        let c = Contexto {
+            entorno: &entorno,
+            dir: &dir,
+            git: &Git::nuevo(),
+            maquina: &MaquinaEnMemoria::default(),
+        };
+        let op = Opciones {
+            maquina: true,
+            ..Opciones::default()
+        };
+        let h = con_plan(&op, &c, vec![a]);
+        assert_eq!(std::fs::read_to_string(&ruta)?, "otra\n");
+        assert_eq!(h.informe.resultado, Resultado::Error);
+        let r = t(&ruta);
+        assert_eq!(
+            h.informe.diagnostico_en(Idioma::Es),
+            Some(format!(
+                "no se pudo quitar {r}: {r} cambio despues de hacer el plan. Lo de las lineas anteriores ya se quito: arregla la causa y repite tc2 desinstalar"
+            ))
+        );
+        let motivos: Vec<_> = h.acciones.iter().map(|a| a.motivo.clone()).collect();
+        assert_eq!(motivos, [Some("error".to_owned())]);
+        Ok(())
+    }
+
     /// T8 de TASK-093a: `dato=` y `a=` salen en la linea y en el JSON.
     #[test]
     fn dato_y_a_en_linea_y_json() {
diff --git a/crates/tc2/src/desinstalar/taskcode.rs b/crates/tc2/src/desinstalar/taskcode.rs
index 3a32e886..854c1652 100644
--- a/crates/tc2/src/desinstalar/taskcode.rs
+++ b/crates/tc2/src/desinstalar/taskcode.rs
@@ -41,6 +41,9 @@ const CLASE_INFORME: &str = "informe";
 /// Motivo de un fichero de `.git/taskcode/` que no es el del legado.
 const CAMBIADO: &str = "cambiado-tras-migrar";
 
+/// Motivo de un fichero de `.git/taskcode/` sin copia en el legado.
+const SIN_COPIA: &str = "no-esta-en-el-legado";
+
 /// Las carpetas del proyecto que TaskCode usa y no son suyas (filas 78 y 79).
 const DEL_PROYECTO: [&str; 2] = ["logs", ".claude"];
 
@@ -80,6 +83,9 @@ pub(super) fn diagnostico(b: &Accion) -> Option<Mensaje> {
         (_, Some(CAMBIADO)) => {
             Some(Mensaje::nuevo(&txt::CAMBIADO_TRAS_MIGRAR).con("ruta", b.ruta.as_str()))
         }
+        (_, Some(SIN_COPIA)) => {
+            Some(Mensaje::nuevo(&txt::NO_ESTA_EN_EL_LEGADO).con("ruta", b.ruta.as_str()))
+        }
         _ => None,
     }
 }
@@ -156,15 +162,18 @@ pub(super) fn git_taskcode(
                     },
                 )
             }
-            // Lo nuevo no esta en el legado: borrarlo lo perderia.
+            // Lo que no es lo del legado: borrarlo lo perderia. Cambiado
+            // tras migrar, o que nunca llego al legado (con token, o
+            // aparecido entre el informe y el plan).
             (None, _) => {
+                let motivo = if local.is_some() { CAMBIADO } else { SIN_COPIA };
                 let mut a = Accion::nueva(
                     t(&f.path),
                     "git-taskcode",
                     DUENO_TASKCODE,
                     Decision::Conserva,
                 )
-                .motivo(CAMBIADO);
+                .motivo(motivo);
                 a.extra.bloquea = true;
                 a
             }
@@ -237,7 +246,8 @@ mod tests {
     /// veredicto da por cambiado tras migrar se conserva y bloquea, con su
     /// dato y donde esta su copia; el igual se borra comprobando sus bytes;
     /// `cadena.lock`, sin legado, es `regenerado`; uno que el informe no
-    /// comparo tambien bloquea; las carpetas, al final y de dentro afuera.
+    /// comparo (nunca llego al legado) tambien bloquea, con su propio motivo
+    /// (ronda 1); las carpetas, al final y de dentro afuera.
     #[test]
     fn cambiado_tras_migrar_bloquea() -> std::io::Result<()> {
         let comun = crate::git::prueba::carpeta("desinstalar-taskcode-cambiado")?;
@@ -271,7 +281,7 @@ mod tests {
                     p("cadena.lock")
                 ),
                 format!(
-                    "accion ruta={} clase=git-taskcode dueno=taskcode-016 decision=conserva motivo=cambiado-tras-migrar dato=legado",
+                    "accion ruta={} clase=git-taskcode dueno=taskcode-016 decision=conserva motivo=no-esta-en-el-legado dato=legado",
                     p("gitflow/x.log")
                 ),
                 format!(
@@ -307,6 +317,15 @@ mod tests {
                 t(&raiz.join("puertas.log"))
             ))
         );
+        assert_eq!(
+            v.get(1)
+                .and_then(diagnostico)
+                .map(|m| m.texto(crate::i18n::Idioma::Es)),
+            Some(format!(
+                "no se ha tocado nada: {} no tiene copia en el legado de la migracion. Copialo donde quieras conservarlo (o borralo tu) y repite",
+                t(&raiz.join("gitflow/x.log"))
+            ))
+        );
         Ok(())
     }
 }
diff --git a/crates/tc2/src/i18n/catalogo/desinstalar.rs b/crates/tc2/src/i18n/catalogo/desinstalar.rs
index bff3eeb5..0d38be70 100644
--- a/crates/tc2/src/i18n/catalogo/desinstalar.rs
+++ b/crates/tc2/src/i18n/catalogo/desinstalar.rs
@@ -9,6 +9,10 @@ crate::i18n::textos! {
         es: "no se ha tocado nada: el informe sin perdida de la migracion de {desde} no esta en verde ({motivo}). Miralo con tc2 actualizar --informe --desde {desde}, recupera lo que falte y repite",
         en: "nothing was touched: the no-loss report of the migration from {desde} is not green ({motivo}). Check it with tc2 actualizar --informe --desde {desde}, recover what is missing and try again",
     }
+    NO_ESTA_EN_EL_LEGADO {
+        es: "no se ha tocado nada: {ruta} no tiene copia en el legado de la migracion. Copialo donde quieras conservarlo (o borralo tu) y repite",
+        en: "nothing was touched: {ruta} has no copy in the migration's legacy. Copy it wherever you want to keep it (or delete it yourself) and try again",
+    }
     CAMBIADO_TRAS_MIGRAR {
         es: "no se ha tocado nada: {ruta} cambio despues de la migracion y lo nuevo no esta en el legado. Copialo donde quieras conservarlo (o borralo tu) y repite",
         en: "nothing was touched: {ruta} changed after the migration and the new content is not in the legacy copy. Copy it wherever you want to keep it (or delete it yourself) and try again",
````

## Excluido del diff (7 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff b3cb5637f08a96d68ec2f7dadd0f91086cc6a62b..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{02-en-curso => 03-en-revision}/TASK-093a/planificacion/brainstorm/peticion-plan-1.md |    0
 tareas/{02-en-curso => 03-en-revision}/TASK-093a/planificacion/plan-final.md                 |    0
 tareas/03-en-revision/TASK-093a/revision/informe-revision-1-code-quality-reviewer.md         |   49 +++++
 tareas/03-en-revision/TASK-093a/revision/informe-revision-1-rust-wasm-reviewer.md            |   43 ++++
 tareas/03-en-revision/TASK-093a/revision/peticion-revision-1-code-quality-reviewer.md        |  191 ++++++++++++++++++
 tareas/03-en-revision/TASK-093a/revision/peticion-revision-1-rust-wasm-reviewer.md           | 1083 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/{02-en-curso => 03-en-revision}/TASK-093a/tarea.md                                    |   14 +-
 7 files changed, 1377 insertions(+), 3 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff b3cb5637f08a96d68ec2f7dadd0f91086cc6a62b..HEAD -- ":(literal)crates/tc2/tests/desinstalar.rs"
````

````
crates/tc2/tests/desinstalar.rs | 38 ++++++++++++++++++++++++++++++++++++++
 1 file changed, 38 insertions(+)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `con_plan` (crates/tc2/src/desinstalar/mod.rs:408) ~ `con_plan` (crates/tc2/src/importar/mod.rs:436), `con_plan` (crates/tc2/src/lote/mod.rs:536)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `con_plan` (crates/tc2/src/desinstalar/mod.rs:408) ~ `desinstalar` (crates/tc2/src/desinstalar/mod.rs:337): 89 %

