# Peticion de revision — TASK-088 (ronda 2)

- Tarea: TASK-088 — F4-9 Progreso del lote en el terminal
- Rama revisada: feature/task-088-f4-9-progreso-del-lote-en-el-terminal
- Rama base: develop
- Commit revisado (HEAD): 9bdd437175750744be0cc51babb384474d948020
- Fecha: 2026-12-01
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-088 (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde 84e93d490ef3a6f0cf99f447ffbeb890ac9d22e0 (el commit revisado en la ronda anterior)
- Alcance: verificacion acotada al diff de las correcciones (motivo: la ronda anterior pidio cambios (7 hallazgo(s)))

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

- tareas/03-en-revision/TASK-088/tarea.md
- tareas/03-en-revision/TASK-088/planificacion/
- crates/tc2/src/estimacion/estimar.rs
- crates/tc2/src/lote/diario.rs
- crates/tc2/src/lote/mod.rs
- crates/tc2/src/progreso/fichero.rs
- crates/tc2/src/progreso/lote.rs
- crates/tc2/src/progreso/mod.rs
- docs/adr/F1-17-progreso-y-estimacion.md

## Hallazgos de la ronda 1 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

Tus 2 hallazgo(s) MENOR de la ronda 1 no estan en la tabla: los comprueba quien coordina. No los revises de nuevo, ni el resto de la rama.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/lote/mod.rs:343 | informe-revision-1-code-quality-reviewer.md |
| IMP-2 | IMPORTANTE | corregido | crates/tc2/src/lote/mod.rs:343 | informe-revision-1-code-quality-reviewer.md |

## Commits a revisar (git log 84e93d490ef3a6f0cf99f447ffbeb890ac9d22e0..HEAD)

````
9bdd4371 docs(TASK-088): ronda 1, estado de los hallazgos y autorrevision
0bc9aa51 fix(TASK-088): ronda 1, reescritura al reanudar, decision pura con tests y helpers comunes
0b1de747 chore(TASK-088): peticion de revision ronda 1
````

## Diff desde la ronda anterior (git diff 84e93d490ef3a6f0cf99f447ffbeb890ac9d22e0..HEAD)

````diff
diff --git a/crates/tc2/src/estimacion/estimar.rs b/crates/tc2/src/estimacion/estimar.rs
index e0b7defd..f290da46 100644
--- a/crates/tc2/src/estimacion/estimar.rs
+++ b/crates/tc2/src/estimacion/estimar.rs
@@ -552,11 +552,19 @@ mod tests {
     /// de 0 aunque la suma de medianas sea 0 (no es la suma de medianas).
     #[test]
     fn t2_suma_remuestreada_determinista_y_no_suma_de_medianas() {
-        let listas = vec![vec![10.0, 20.0, 30.0], vec![5.0, 50.0]];
-        assert_eq!(
-            suma_remuestreada(&listas, VUELTAS),
-            suma_remuestreada(&listas, VUELTAS)
-        );
+        // IMP-2 de la ronda 1: 20 listas de 10 valores distintos dan
+        // muchisimas sumas posibles; con otra semilla (p. ej. del reloj) la
+        // mediana y el p80 cambian, asi que solo una semilla fija da lo mismo.
+        let listas: Vec<Vec<f64>> = (0..20)
+            .map(|i| {
+                (0..10)
+                    .map(|j| f64::from(i * 17 + j * j * 11) + f64::from(j) * 0.37 + 1.0)
+                    .collect()
+            })
+            .collect();
+        let una = suma_remuestreada(&listas, VUELTAS);
+        assert!(una.is_some());
+        assert_eq!(una, suma_remuestreada(&listas, VUELTAS));
         let constantes = vec![vec![10.0; 3], vec![20.0], Vec::new(), vec![5.0; 2]];
         assert_eq!(
             suma_remuestreada(&constantes, 50),
diff --git a/crates/tc2/src/lote/diario.rs b/crates/tc2/src/lote/diario.rs
index 1b721ff5..6cb3088e 100644
--- a/crates/tc2/src/lote/diario.rs
+++ b/crates/tc2/src/lote/diario.rs
@@ -124,6 +124,14 @@ impl Diario {
             .collect()
     }
 
+    /// Los IDs de las integradas segun el diario, en orden.
+    pub fn ids_integradas(&self) -> Vec<String> {
+        self.integradas()
+            .iter()
+            .map(|(id, _)| (*id).to_owned())
+            .collect()
+    }
+
     /// El PR final, si se abrio.
     pub fn pr_final(&self) -> Option<u64> {
         self.eventos
@@ -175,12 +183,7 @@ pub fn integradas_en(estado: &dyn Estado, base: Option<&str>) -> Result<Vec<Stri
         return Ok(Vec::new());
     };
     Ok(leer(estado, nombre)?
-        .map(|d| {
-            d.integradas()
-                .iter()
-                .map(|(id, _)| (*id).to_owned())
-                .collect()
-        })
+        .map(|d| d.ids_integradas())
         .unwrap_or_default())
 }
 
diff --git a/crates/tc2/src/lote/mod.rs b/crates/tc2/src/lote/mod.rs
index 876d3545..1ca9522f 100644
--- a/crates/tc2/src/lote/mod.rs
+++ b/crates/tc2/src/lote/mod.rs
@@ -27,10 +27,10 @@
 //! commit ajeno en `lote/<nombre>` para el lote y el PR final no se abre.
 //!
 //! Progreso (F4-9): tras `crear-rama-lote`, `reservar` e `integrar`
-//! correctos (cuando cambian los recuentos) se escribe
-//! `progreso/lote-<nombre>.json` ([`crate::progreso::lote`]), que la status
-//! line y `status --seguir` pintan; en `final`, `fin` y cualquier `parar` se
-//! borra. Si no se puede, la linea lleva `progreso=no-escrito` y el paso
+//! correctos (cuando cambian los recuentos), o en cualquier paso `ok` si
+//! falta (reanudar tras parar), se escribe `progreso/lote-<nombre>.json`
+//! ([`crate::progreso::lote`]), que la status line y `status --seguir`
+//! pintan; en `final`, `fin` y cualquier `parar` se borra. Si no se puede, la linea lleva `progreso=no-escrito` y el paso
 //! sigue.
 //!
 //! Linea: `lote <resultado> nombre= etapa= accion= [tarea=] [motivo=] [pr=]
@@ -183,6 +183,53 @@ fn linea(r: Resultado, etapa: &str, accion: Accion) -> Informe {
         .con("accion", accion.nombre())
 }
 
+/// Que hacer con el progreso del lote tras un paso (F4-9).
+#[derive(Debug, Clone, Copy, PartialEq, Eq)]
+enum QueProgreso {
+    /// Calcularlo y escribirlo.
+    Escribir,
+    /// Borrarlo.
+    Borrar,
+    /// Dejarlo como esta.
+    Nada,
+}
+
+/// Que hacer con el progreso tras un paso de `etapa` (`ok` si su resultado
+/// es `ok`): borrarlo en `parar`, `final` y `fin`; escribirlo si el paso
+/// cambio los recuentos (`crear-rama-lote`, `reservar`, `integrar`) o si
+/// cualquier otro paso `ok` no lo encuentra (`existe`, que solo se mira
+/// entonces: reanudar tras parar, o reintentar un `no-escrito`; el
+/// historico O(N) no se abre en cada paso).
+fn que_progreso(etapa: &str, ok: bool, existe: impl FnOnce() -> bool) -> QueProgreso {
+    match etapa {
+        "parar" | "final" | "fin" => QueProgreso::Borrar,
+        _ if !ok => QueProgreso::Nada,
+        "crear-rama-lote" | "reservar" | "integrar" => QueProgreso::Escribir,
+        _ if existe() => QueProgreso::Nada,
+        _ => QueProgreso::Escribir,
+    }
+}
+
+/// Las integradas del progreso: las del diario y `recien` (la que se acaba
+/// de integrar, que el diario leido al empezar aun no tiene), sin repetir.
+fn integradas_con(diario: Option<&Diario>, recien: Option<&str>) -> Vec<String> {
+    let mut v = diario.map(Diario::ids_integradas).unwrap_or_default();
+    if let Some(id) = recien.filter(|id| !v.iter().any(|x| x == id)) {
+        v.push(id.to_owned());
+    }
+    v
+}
+
+/// `i` con `progreso=no-escrito` si el progreso no se pudo escribir ni
+/// borrar (`hecho` falso); el paso sigue igual.
+fn con_no_escrito(i: Informe, hecho: bool) -> Informe {
+    if hecho {
+        i
+    } else {
+        i.con(crate::progreso::CLAVE, crate::progreso::NO_ESCRITO)
+    }
+}
+
 /// Lo que comparte una llamada.
 struct Lote<'a> {
     e: &'a revision::Entorno<'a>,
@@ -331,48 +378,33 @@ impl<'a> Lote<'a> {
         }
     }
 
-    /// El progreso del lote tras la linea `i` de este paso (F4-9): se
-    /// escribe si el paso cambio los recuentos (`crear-rama-lote`,
-    /// `reservar` o `integrar` correctos) y se borra en `final`, `fin` y
-    /// cualquier `parar`; si no se puede, `progreso=no-escrito`.
+    /// El progreso del lote tras la linea `i` de este paso (F4-9), segun
+    /// [`que_progreso`]; si no se puede, `progreso=no-escrito`.
     fn con_progreso(&self, i: Informe) -> Informe {
         let b = self.e.base;
         let etapa = i.valor("etapa").unwrap_or_default().to_owned();
         let ok = i.resultado == Resultado::Ok;
-        let hecho = match etapa.as_str() {
-            "crear-rama-lote" | "reservar" | "integrar" if ok => {
+        let que = que_progreso(&etapa, ok, || {
+            crate::progreso::hay_lote(b.git, b.dir, &self.p.nombre)
+        });
+        let hecho = match que {
+            QueProgreso::Escribir => {
                 let recien = (etapa == "integrar").then(|| i.valor("tarea")).flatten();
                 self.escribir_progreso(recien)
             }
-            "parar" | "final" | "fin" => {
+            QueProgreso::Borrar => {
                 crate::progreso::quitar_lote(b.git, b.dir, &self.p.nombre).is_ok()
             }
-            _ => true,
+            QueProgreso::Nada => true,
         };
-        if hecho {
-            i
-        } else {
-            i.con(crate::progreso::CLAVE, crate::progreso::NO_ESCRITO)
-        }
+        con_no_escrito(i, hecho)
     }
 
     /// Calcula y escribe el progreso del lote con las integradas del diario
     /// y `recien` (la que se acaba de integrar). `false` si no se pudo.
     fn escribir_progreso(&self, recien: Option<&str>) -> bool {
         let b = self.e.base;
-        let mut integradas: Vec<String> = self
-            .diario
-            .as_ref()
-            .map(|d| {
-                d.integradas()
-                    .iter()
-                    .map(|(id, _)| (*id).to_owned())
-                    .collect()
-            })
-            .unwrap_or_default();
-        if let Some(id) = recien.filter(|id| !integradas.iter().any(|x| x == id)) {
-            integradas.push(id.to_owned());
-        }
+        let integradas = integradas_con(self.diario.as_ref(), recien);
         let Ok((h, _)) = crate::estimacion::historico_de(b.git, &self.principal, &self.vista)
         else {
             return false;
@@ -623,4 +655,76 @@ mod tests {
         ));
         assert!(!con_credencial_de_persona(|_| Some(" ".to_owned())));
     }
+
+    /// IMP-1 e IMP-2 de la ronda 1 de TASK-088: que se hace con el progreso
+    /// del lote tras cada paso. Parar, final y fin borran (aunque el
+    /// resultado no sea `ok`); crear la rama, reservar e integrar escriben;
+    /// cualquier otro paso `ok` escribe solo si falta el fichero (reanudar
+    /// tras parar) y sin mirarlo si no hace falta; un paso que no es `ok` no
+    /// escribe.
+    #[test]
+    fn que_progreso_tras_cada_paso() {
+        let nunca = || -> bool { unreachable!("no hace falta mirar el fichero") };
+        for etapa in ["parar", "final", "fin"] {
+            for ok in [true, false] {
+                assert_eq!(
+                    que_progreso(etapa, ok, nunca),
+                    QueProgreso::Borrar,
+                    "{etapa}"
+                );
+            }
+        }
+        for etapa in ["crear-rama-lote", "reservar", "integrar"] {
+            assert_eq!(
+                que_progreso(etapa, true, nunca),
+                QueProgreso::Escribir,
+                "{etapa}"
+            );
+            assert_eq!(
+                que_progreso(etapa, false, nunca),
+                QueProgreso::Nada,
+                "{etapa}"
+            );
+        }
+        assert_eq!(que_progreso("tarea", true, || false), QueProgreso::Escribir);
+        assert_eq!(que_progreso("tarea", true, || true), QueProgreso::Nada);
+        assert_eq!(que_progreso("tarea", false, nunca), QueProgreso::Nada);
+    }
+
+    /// IMP-2 de la ronda 1 de TASK-088: las integradas son las del diario y
+    /// la recien integrada (que el diario leido aun no tiene), sin repetir;
+    /// un fallo al escribir o borrar deja `progreso=no-escrito` en la linea.
+    #[test]
+    fn integradas_y_no_escrito() {
+        let mut d = Lanzar::nuevo(
+            "noche",
+            &"a".repeat(40),
+            &[
+                "TASK-001".to_owned(),
+                "TASK-002".to_owned(),
+                "TASK-003".to_owned(),
+            ],
+            0,
+        )
+        .diario;
+        let mut e = Evento::nuevo(diario::INTEGRADA, 60).de("TASK-001");
+        e.sha = Some("b".repeat(40));
+        d.eventos.push(e);
+        assert_eq!(integradas_con(Some(&d), None), ["TASK-001"]);
+        assert_eq!(
+            integradas_con(Some(&d), Some("TASK-002")),
+            ["TASK-001", "TASK-002"]
+        );
+        assert_eq!(integradas_con(Some(&d), Some("TASK-001")), ["TASK-001"]);
+        assert_eq!(integradas_con(None, Some("TASK-001")), ["TASK-001"]);
+        assert!(integradas_con(None, None).is_empty());
+        let i = linea(Resultado::Ok, "integrar", Accion::Continuar);
+        assert_eq!(con_no_escrito(i.clone(), true), i);
+        let mal = con_no_escrito(i, false);
+        assert_eq!(
+            mal.valor(crate::progreso::CLAVE),
+            Some(crate::progreso::NO_ESCRITO)
+        );
+        assert_eq!(mal.resultado, Resultado::Ok);
+    }
 }
diff --git a/crates/tc2/src/progreso/fichero.rs b/crates/tc2/src/progreso/fichero.rs
index afa851da..708f948d 100644
--- a/crates/tc2/src/progreso/fichero.rs
+++ b/crates/tc2/src/progreso/fichero.rs
@@ -100,9 +100,24 @@ impl Progreso {
 
     /// El JSON del fichero.
     pub fn json(&self) -> Vec<u8> {
-        let mut v = serde_json::to_vec(self).unwrap_or_default();
-        v.push(b'\n');
-        v
+        json_de(self)
+    }
+}
+
+/// El JSON de un fichero de progreso (el de una tarea o el de un lote):
+/// una linea con el salto final. Un valor que no se serializa da solo el
+/// salto, que la lectura rechaza.
+pub(crate) fn json_de<T: Serialize>(v: &T) -> Vec<u8> {
+    let mut b = serde_json::to_vec(v).unwrap_or_default();
+    b.push(b'\n');
+    b
+}
+
+/// Borra el fichero `r`. Que no exista no es un fallo.
+pub(crate) fn quitar_si_existe(r: &Path) -> std::io::Result<()> {
+    match std::fs::remove_file(r) {
+        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
+        _ => Ok(()),
     }
 }
 
@@ -212,13 +227,8 @@ pub fn escribir(carpeta: &Path, p: &Progreso) -> std::io::Result<Anterior> {
 
 /// Borra el progreso de `id` (y su anterior). Que no exista no es un fallo.
 pub fn borrar(carpeta: &Path, id: &str) -> std::io::Result<()> {
-    for r in [ruta(carpeta, id), ruta_anterior(carpeta, id)] {
-        match std::fs::remove_file(&r) {
-            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e),
-            _ => {}
-        }
-    }
-    Ok(())
+    quitar_si_existe(&ruta(carpeta, id))?;
+    quitar_si_existe(&ruta_anterior(carpeta, id))
 }
 
 /// IDs con fichero de progreso en `carpeta` (sin los anteriores), en orden.
diff --git a/crates/tc2/src/progreso/lote.rs b/crates/tc2/src/progreso/lote.rs
index 650bd75b..6d997fa1 100644
--- a/crates/tc2/src/progreso/lote.rs
+++ b/crates/tc2/src/progreso/lote.rs
@@ -22,7 +22,7 @@ use std::path::{Path, PathBuf};
 
 use serde::{Deserialize, Serialize};
 
-use super::fichero::LIMITE;
+use super::fichero::{LIMITE, json_de, quitar_si_existe};
 use super::linea::{SEP, con_antiguedad_de};
 use crate::estimacion::{
     self, Historico, P80_CORTO, Rango, UMBRAL_MIN, VUELTAS, minutos, parecidas, suma_remuestreada,
@@ -105,9 +105,7 @@ impl ProgresoLote {
 
     /// El JSON del fichero.
     pub fn json(&self) -> Vec<u8> {
-        let mut v = serde_json::to_vec(self).unwrap_or_default();
-        v.push(b'\n');
-        v
+        json_de(self)
     }
 }
 
@@ -217,7 +215,9 @@ fn fin(p: &ProgresoLote, actual: Option<(Rango, bool)>, ahora: u64) -> String {
 /// `tramo(progreso, restante_actual, ahora)` (puro): la parte del lote de
 /// la linea. `restante_actual` es lo que falta de la tarea en curso segun su
 /// fichero (y si es solo una cota); sin el se usa su total estimado. Pasados
-/// 45 min desde el calculo, con la antiguedad del dato.
+/// 45 min desde el calculo y sin restante en vivo, con la antiguedad del
+/// dato: con la tarea en curso viva, los recuentos valen hasta el siguiente
+/// limite de tarea (el fichero solo cambia ahi) y el aviso enganaria.
 pub fn tramo(p: &ProgresoLote, restante_actual: Option<(Rango, bool)>, ahora: u64) -> String {
     let nombre = sanear(&p.nombre, MAX_NOMBRE);
     let mut partes = Vec::new();
@@ -241,7 +241,7 @@ pub fn tramo(p: &ProgresoLote, restante_actual: Option<(Rango, bool)>, ahora: u6
         partes.push(fin(p, restante_actual, ahora));
     }
     let l = partes.join(SEP);
-    if ahora.saturating_sub(p.calculada) as f64 / 60.0 > UMBRAL_MIN {
+    if restante_actual.is_none() && ahora.saturating_sub(p.calculada) as f64 / 60.0 > UMBRAL_MIN {
         con_antiguedad_de(&l, p.calculada, ahora)
     } else {
         l
@@ -275,10 +275,7 @@ pub fn escribir(carpeta: &Path, p: &ProgresoLote) -> std::io::Result<()> {
 
 /// Borra el progreso del lote `nombre`. Que no exista no es un fallo.
 pub fn borrar(carpeta: &Path, nombre: &str) -> std::io::Result<()> {
-    match std::fs::remove_file(ruta(carpeta, nombre)) {
-        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
-        _ => Ok(()),
-    }
+    quitar_si_existe(&ruta(carpeta, nombre))
 }
 
 /// El progreso de lote valido de calculo mas reciente en `carpeta` (en la
@@ -412,6 +409,17 @@ pub(crate) mod tests {
             tramo(&t, None, T0 + 46 * 60),
             "lote noche: 5 de 5 integradas · (dato de hace 46 min)"
         );
+        // MEN-2 de la ronda 1: con la tarea en curso viva, los recuentos
+        // siguen valiendo y no hay aviso de antiguedad; sin ella, si.
+        assert_eq!(
+            tramo(&p, Some((vivo, false)), T0 + 46 * 60),
+            "lote noche: tarea 3 de 5 · faltan 3 · apartadas 1 · fin ≈12:36 UTC (p80 12:51, p80 corto)"
+        );
+        assert!(
+            tramo(&p, None, T0 + 46 * 60).ends_with(" · (dato de hace 46 min)"),
+            "{}",
+            tramo(&p, None, T0 + 46 * 60)
+        );
         // Al dia siguiente, con la fecha.
         let largo = ProgresoLote {
             pendientes: Some(Rango {
diff --git a/crates/tc2/src/progreso/mod.rs b/crates/tc2/src/progreso/mod.rs
index 3a90cc17..7a7ee26f 100644
--- a/crates/tc2/src/progreso/mod.rs
+++ b/crates/tc2/src/progreso/mod.rs
@@ -339,6 +339,12 @@ pub fn escribir_lote_en(g: &Git, dir: &Path, p: &lote::ProgresoLote) -> Result<(
     lote::escribir(&carpeta, p).map_err(|e| e.to_string())
 }
 
+/// Si el clon de `dir` tiene un progreso valido del lote `nombre` (sin
+/// recorrer el historico: un fichero con tope). Si no se sabe, `false`.
+pub fn hay_lote(g: &Git, dir: &Path, nombre: &str) -> bool {
+    carpeta_de(g, dir).is_ok_and(|(_, carpeta)| lote::leer(&carpeta, nombre).is_some())
+}
+
 /// Borra el progreso del lote `nombre` en el clon de `dir` (al abrir el PR
 /// final o al parar el lote).
 pub fn quitar_lote(g: &Git, dir: &Path, nombre: &str) -> Result<(), String> {
diff --git a/docs/adr/F1-17-progreso-y-estimacion.md b/docs/adr/F1-17-progreso-y-estimacion.md
index 00bcb3fa..3a62bbb7 100644
--- a/docs/adr/F1-17-progreso-y-estimacion.md
+++ b/docs/adr/F1-17-progreso-y-estimacion.md
@@ -35,8 +35,8 @@
   - **El anterior es el fichero que había, byte a byte (divergencia con el plan)**: la causa del `progreso::c3` intermitente no era un `rename` bloqueado, como suponía el plan, sino que la rotación escribía el progreso leído y vuelto a serializar. `serde_json` sin `float_roundtrip` no devuelve igual un `f64` en cerca del 13 % de los valores probados, así que `transcurrido` podía cambiar en la última cifra. Ahora se copian los bytes del fichero (si son un progreso válido). Con eso, `c3` pasó 10 de 10 bajo carga; antes, 9 de 10.
   - Los textos `AVISO_Y_MAS` y `NOTA_Y_MAS` del solape pasan al catálogo de `toma`.
 - Adenda (2026-11-30, TASK-088, F4-9; decisiones 1 a 5 de su plan, con la consigna de Carlos «la opción recomendada» para la cadena 088 → 058 → 087):
-  - **Fichero aparte para el lote (decisión 4, concreta el punto 8)**: el progreso del lote no va en `Progreso` (`TASK-NNN.json`, que es por tarea y escriben `refrescar` y `start`: con el lote dentro habría dos escritores, y entre dos tareas no hay fichero de tarea), sino en **`progreso/lote-<nombre>.json`** en la misma carpeta, con su propia `version`. Lo escribe `tc2 lote` solo cuando cambian los recuentos (tras `crear-rama-lote`, `reservar` e `integrar` correctos) y lo borra en `final`, `fin` y cualquier `parar`; si no puede, la línea del lote lleva `progreso=no-escrito` y el paso sigue. Tampoco va en el diario `lotes/<nombre>.yml`, que tiene `deny_unknown_fields`: un campo nuevo lo haría ilegible para binarios anteriores.
-  - **Qué guarda y qué pinta**: la tarea actual y su posición, el total, las que faltan (las no integradas, la actual incluida: decisión 5), las apartadas (hoy las de `plan.fuera`; TASK-087 añadirá las apartadas en rojo: decisión 2), el total estimado de la actual y la mediana y el p80 de la **suma remuestreada** de las siguientes (`estimacion::suma_remuestreada`, 4000 vueltas como la PoC, semilla fija). La línea añade ` · lote <nombre>: tarea P de T · faltan F · apartadas A · fin ≈HH:MM UTC (p80 HH:MM, p80 corto)` (decisión 1: UTC, sin zona horaria; si la hora cae otro día, `MM-DD HH:MM`); entre dos tareas sale solo ese tramo. La hora es ahora + lo que falta de la actual según su fichero, en vivo (o su total estimado si no lo hay) + la suma remuestreada del resto; con siguientes sin datos o la actual desbordada es una cota `fin ≥HH:MM UTC (k sin estimacion)`, y sin ningún dato `fin: sin estimacion`. Pasados 45 min desde el cálculo, `(dato de hace N min)`. Al parar se borra (decisión 3; el estado «parado» es de TASK-087).
+  - **Fichero aparte para el lote (decisión 4, concreta el punto 8)**: el progreso del lote no va en `Progreso` (`TASK-NNN.json`, que es por tarea y escriben `refrescar` y `start`: con el lote dentro habría dos escritores, y entre dos tareas no hay fichero de tarea), sino en **`progreso/lote-<nombre>.json`** en la misma carpeta, con su propia `version`. Lo escribe `tc2 lote` cuando cambian los recuentos (tras `crear-rama-lote`, `reservar` e `integrar` correctos) y, en cualquier otro paso `ok`, solo si falta (reanudar tras parar, o reintentar un `progreso=no-escrito`; ronda 1 de TASK-088) y lo borra en `final`, `fin` y cualquier `parar`; si no puede, la línea del lote lleva `progreso=no-escrito` y el paso sigue. Tampoco va en el diario `lotes/<nombre>.yml`, que tiene `deny_unknown_fields`: un campo nuevo lo haría ilegible para binarios anteriores.
+  - **Qué guarda y qué pinta**: la tarea actual y su posición, el total, las que faltan (las no integradas, la actual incluida: decisión 5), las apartadas (hoy las de `plan.fuera`; TASK-087 añadirá las apartadas en rojo: decisión 2), el total estimado de la actual y la mediana y el p80 de la **suma remuestreada** de las siguientes (`estimacion::suma_remuestreada`, 4000 vueltas como la PoC, semilla fija). La línea añade ` · lote <nombre>: tarea P de T · faltan F · apartadas A · fin ≈HH:MM UTC (p80 HH:MM, p80 corto)` (decisión 1: UTC, sin zona horaria; si la hora cae otro día, `MM-DD HH:MM`); entre dos tareas sale solo ese tramo. La hora es ahora + lo que falta de la actual según su fichero, en vivo (o su total estimado si no lo hay) + la suma remuestreada del resto; con siguientes sin datos o la actual desbordada es una cota `fin ≥HH:MM UTC (k sin estimacion)`, y sin ningún dato `fin: sin estimacion`. Pasados 45 min desde el cálculo y sin restante en vivo de la tarea en curso, `(dato de hace N min)` (con la tarea viva los recuentos valen hasta el siguiente límite de tarea). Al parar se borra (decisión 3; el estado «parado» es de TASK-087).
   - **Divergencia con «abre un fichero» (punto 8)**: la status line abre, además del de la tarea, el fichero del lote (en la práctica uno; con varios, todos los `lote-*.json` y gana el de cálculo más reciente: los lotes en paralelo son de F9-4), con el mismo tope de bytes y sin recorrer el histórico (L1). El histórico lo calcula `tc2 lote` (O(N), unas dos veces por tarea del lote), nunca la vista.
 
 Este ADR fija **qué estima la 2.0, con qué datos, cuándo lo recalcula y dónde
````

## Excluido del diff (7 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff 84e93d490ef3a6f0cf99f447ffbeb890ac9d22e0..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{02-en-curso => 03-en-revision}/TASK-088/planificacion/brainstorm/peticion-plan-1.md |    0
 tareas/{02-en-curso => 03-en-revision}/TASK-088/planificacion/plan-final.md                 |    0
 tareas/03-en-revision/TASK-088/revision/informe-revision-1-code-quality-reviewer.md         |  119 ++++++++++
 tareas/03-en-revision/TASK-088/revision/informe-revision-1-rust-wasm-reviewer.md            |   60 +++++
 tareas/03-en-revision/TASK-088/revision/peticion-revision-1-code-quality-reviewer.md        |  118 ++++++++++
 tareas/03-en-revision/TASK-088/revision/peticion-revision-1-rust-wasm-reviewer.md           | 1253 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/{02-en-curso => 03-en-revision}/TASK-088/tarea.md                                    |   15 +-
 7 files changed, 1561 insertions(+), 4 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `integradas_con` (crates/tc2/src/lote/mod.rs:215) ~ `integradas_en` (crates/tc2/src/lote/diario.rs:173)
- `json_de` (crates/tc2/src/progreso/fichero.rs:110) ~ `json_de` (crates/tc2/src/inventario.rs:299), `json_de` (crates/tc2/tests/progreso.rs:635)

### Posible duplicacion dentro de la tarea

Definiciones nuevas parecidas entre si: la misma tarea puede estar escribiendo dos veces lo mismo.

- `QueProgreso` (crates/tc2/src/lote/mod.rs:188) ~ `que_progreso` (crates/tc2/src/lote/mod.rs:203)

