# Peticion de revision — TASK-177 (ronda 2)

- Tarea: TASK-177 — medicion de la Regla 4D entre auditorias
- Rama revisada: feature/task-177-medicion-de-la-regla-4d-entre-auditorias
- Rama base: develop
- Commit revisado (HEAD): aea55fd1ca8835635da2cce19dd0cb61fd569961
- Fecha: 2026-12-10
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-177 (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde 57021fdaf24ad7362655526b944d564df34d0b69 (el commit revisado en la ronda anterior)
- Alcance: verificacion acotada al diff de las correcciones (motivo: la ronda anterior pidio cambios (10 hallazgo(s)))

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

- tareas/03-en-revision/TASK-177/tarea.md
- tareas/03-en-revision/TASK-177/planificacion/
- crates/tc2/src/regla4d/auditoria.rs
- crates/tc2/tests/hallazgos.rs

## Hallazgos de la ronda 1 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

Tus 1 hallazgo(s) MENOR de la ronda 1 no estan en la tabla: los comprueba quien coordina. No los revises de nuevo, ni el resto de la rama.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/regla4d/auditoria.rs:122 | informe-revision-1-code-quality-reviewer.md |

## Commits a revisar (git log 57021fdaf24ad7362655526b944d564df34d0b69..HEAD)

````
aea55fd1 chore(TASK-177): informes de la ronda 1 y autorrevision de las correcciones
13355c93 test(TASK-177): ronda 1, ruta con dos puntos y sin linea
127b4929 fix(TASK-177): ronda 1, el ID propio no cuenta como cita, BOM, rutas sin linea y tests de uno a uno
3927b9b3 fix(TASK-177): ronda 1, una fila que cita varios IDs anteriores los deja todos abiertos
6ae5164a chore(TASK-177): peticion de revision ronda 1
````

## Diff desde la ronda anterior (git diff 57021fdaf24ad7362655526b944d564df34d0b69..HEAD)

````diff
diff --git a/crates/tc2/src/regla4d/auditoria.rs b/crates/tc2/src/regla4d/auditoria.rs
index 6e78a67f..9c9b1847 100644
--- a/crates/tc2/src/regla4d/auditoria.rs
+++ b/crates/tc2/src/regla4d/auditoria.rs
@@ -34,11 +34,7 @@ pub struct Comparacion {
 
 /// La D de una celda: `D1`..`D4` o el nombre, con o sin tilde.
 fn d_de(celda: &str) -> Option<usize> {
-    let c = celda
-        .trim()
-        .to_lowercase()
-        .replace('ó', "o")
-        .replace('í', "i");
+    let c = celda.trim().to_lowercase().replace('ó', "o");
     match c.as_str() {
         "d1" => Some(0),
         "d2" => Some(1),
@@ -48,7 +44,23 @@ fn d_de(celda: &str) -> Option<usize> {
     }
 }
 
-/// Las celdas de una fila `| a | b |`, recortadas.
+/// La ruta de una celda sin `./` delante ni el `:linea` (o `:a-b`) del
+/// final; un `:` que no va seguido de cifras se queda (`C:\x`).
+fn ruta_sin_linea(celda: &str) -> &str {
+    let r = celda.trim_start_matches("./");
+    match r.rsplit_once(':') {
+        Some((ruta, linea))
+            if !linea.is_empty() && linea.chars().all(|c| c.is_ascii_digit() || c == '-') =>
+        {
+            ruta
+        }
+        _ => r,
+    }
+}
+
+/// Las celdas de una fila `| a | b |`, recortadas. Una `|` dentro de una
+/// celda (escapada o entre comillas invertidas) la parte: las auditorias no
+/// la usan en las columnas de ID, D y fichero (MEN-3 aceptado).
 fn celdas(linea: &str) -> Vec<&str> {
     let l = linea.trim();
     let l = l.strip_prefix('|').unwrap_or(l);
@@ -68,7 +80,7 @@ fn columnas(cabecera: &[&str]) -> Option<(usize, usize, usize)> {
 /// Los hallazgos de la primera tabla de `md` con columnas de ID, D y
 /// fichero; vacio si no hay ninguna. Las filas sin D reconocible no cuentan.
 pub fn leer(md: &str) -> Vec<Hallazgo> {
-    let mut lineas = md.lines();
+    let mut lineas = md.trim_start_matches('\u{feff}').lines();
     let cols = loop {
         let Some(l) = lineas.next() else {
             return Vec::new();
@@ -96,13 +108,20 @@ pub fn leer(md: &str) -> Vec<Hallazgo> {
             .strip_prefix('[')
             .and_then(|r| r.split_once(']'))
             .map_or(*id, |(i, _)| i);
-        let fichero = f.trim_matches('`');
-        let fichero = fichero.split_once(':').map_or(fichero, |(r, _)| r);
+        // La fila sin su celda ID, para que el ID propio no cuente como cita
+        // de uno anterior con el mismo numero (IMP-1 de rust en la ronda 1).
+        let texto = c
+            .iter()
+            .enumerate()
+            .filter(|(k, _)| *k != ci)
+            .map(|(_, x)| *x)
+            .collect::<Vec<_>>()
+            .join(" | ");
         v.push(Hallazgo {
             id: id.to_owned(),
             d,
-            fichero: fichero.to_owned(),
-            texto: l.to_owned(),
+            fichero: ruta_sin_linea(f.trim_matches('`')).to_owned(),
+            texto,
         });
     }
     v
@@ -117,40 +136,50 @@ fn cita(texto: &str, id: &str) -> bool {
     })
 }
 
-/// La comparacion de `anterior` con `nueva`: primero las citas de ID, despues
-/// D y fichero, cada anterior con una sola nueva.
+/// La comparacion de `anterior` con `nueva`: primero las citas de ID (una
+/// fila nueva que cita varios IDs anteriores los deja todos abiertos: IMP-1
+/// de la ronda 1), despues D y fichero, uno a uno.
+///
+/// - `abiertos`: los anteriores que siguen, en la D de la fila nueva que los
+///   recoge;
+/// - `cerrados`: los anteriores sin pareja, en su D;
+/// - `nuevos`: las filas nuevas sin pareja, en su D.
+///
+/// Asi `cerrados + abiertos` es el total de la anterior. Por D solo cuadra si
+/// ningun hallazgo cambia de D, porque `abiertos` va en la D nueva.
 pub fn comparar(anterior: &[Hallazgo], nueva: &[Hallazgo]) -> Comparacion {
-    let mut usado = vec![false; anterior.len()];
+    // Para cada anterior, la D de la fila nueva que lo recoge.
+    let mut sigue: Vec<Option<usize>> = vec![None; anterior.len()];
     let mut pareja = vec![false; nueva.len()];
     for (j, n) in nueva.iter().enumerate() {
-        if let Some(i) = (0..anterior.len()).find(|&i| !usado[i] && cita(&n.texto, &anterior[i].id))
-        {
-            usado[i] = true;
-            pareja[j] = true;
+        for (i, a) in anterior.iter().enumerate() {
+            if sigue[i].is_none() && cita(&n.texto, &a.id) {
+                sigue[i] = Some(n.d);
+                pareja[j] = true;
+            }
         }
     }
     for (j, n) in nueva.iter().enumerate() {
         if pareja[j] {
             continue;
         }
-        if let Some(i) = (0..anterior.len())
-            .find(|&i| !usado[i] && anterior[i].d == n.d && anterior[i].fichero == n.fichero)
-        {
-            usado[i] = true;
+        if let Some(i) = (0..anterior.len()).find(|&i| {
+            sigue[i].is_none() && anterior[i].d == n.d && anterior[i].fichero == n.fichero
+        }) {
+            sigue[i] = Some(n.d);
             pareja[j] = true;
         }
     }
     let mut c = Comparacion::default();
     for (n, p) in nueva.iter().zip(&pareja) {
-        if *p {
-            c.abiertos[n.d] += 1;
-        } else {
+        if !p {
             c.nuevos[n.d] += 1;
         }
     }
-    for (a, u) in anterior.iter().zip(&usado) {
-        if !u {
-            c.cerrados[a.d] += 1;
+    for (a, s) in anterior.iter().zip(&sigue) {
+        match s {
+            Some(d) => c.abiertos[*d] += 1,
+            None => c.cerrados[a.d] += 1,
         }
     }
     c
@@ -216,8 +245,81 @@ mod tests {
         assert_eq!((c.abiertos[2], c.nuevos[2], c.cerrados[2]), (0, 1, 2));
     }
 
+    /// IMP-1 de la ronda 1: `4D-80` de la segunda auditoria cita A5-11 y
+    /// A5-12; los dos siguen abiertos, y en la D de la fila nueva.
+    #[test]
+    fn una_fila_que_cita_dos_ids_los_deja_abiertos() {
+        let anterior = "| ID | Regla | fichero:línea |
+|---|---|---|
+            | [A5-11](#a5-11) | D3 | `x.rs:1` |
+            | [A5-12](#a5-12) | D1 | `y.rs:2` |
+";
+        let nueva = "| ID | D | Fichero | Hallazgo |
+|---|---|---|---|
+            | 4D-80 | Diluvio | z.rs:3 | Casos A5-11 y A5-12, abiertos |
+";
+        let c = comparar(&leer(anterior), &leer(nueva));
+        assert_eq!(c.abiertos, [0, 0, 2, 0]);
+        assert_eq!(c.cerrados, [0; 4]);
+        assert_eq!(c.nuevos, [0; 4]);
+    }
+
+    fn tabla(filas: &str) -> String {
+        format!("| ID | D | Fichero | Hallazgo |\n|---|---|---|---|\n{filas}")
+    }
+
+    /// IMP-1 de rust: con la numeracion `4D-NN` en las dos, el ID propio de
+    /// la fila nueva no es una cita del anterior con el mismo numero.
+    #[test]
+    fn el_id_propio_no_es_una_cita() {
+        let a = leer(&tabla(
+            "| 4D-01 | Duplicacion | a.rs:1 | x |\n| 4D-02 | Diluvio | b.rs:1 | y |\n",
+        ));
+        let n = leer(&tabla(
+            "| 4D-01 | Disfraz | z.rs:1 | x |\n| 4D-02 | Desviacion | y.rs:1 | y |\n",
+        ));
+        let c = comparar(&a, &n);
+        assert_eq!(c.nuevos, [0, 1, 0, 1]);
+        assert_eq!(c.cerrados, [1, 0, 1, 0]);
+        assert_eq!(c.abiertos, [0; 4]);
+    }
+
+    /// MEN-5 de rust: uno a uno por cita, la D en el emparejamiento por
+    /// fichero y la tabla que acaba en la primera linea que no es fila.
+    #[test]
+    fn uno_a_uno_por_cita_d_por_fichero_y_fin_de_tabla() {
+        let a = leer(&tabla(
+            "| A1 | Diluvio | a.rs:1 | x |\n| A2 | Diluvio | m.rs:1 | x |\n",
+        ));
+        // Dos filas citan A1: solo la primera lo recoge; la segunda es nueva.
+        // m.rs con otra D no empareja con A2. B4 es de despues de la tabla.
+        let n = leer(&tabla(
+            "| B1 | Diluvio | q.rs:1 | Caso A1 |\n| B2 | Diluvio | r.rs:1 | Caso A1 |\n\
+             | B3 | Disfraz | m.rs:9 | otro |\n\nTexto\n| B4 | Diluvio | s.rs:1 | fuera |\n",
+        ));
+        assert_eq!(n.len(), 3);
+        let c = comparar(&a, &n);
+        assert_eq!(c.nuevos, [0, 0, 1, 1]);
+        assert_eq!(c.cerrados, [0, 0, 1, 0]);
+        assert_eq!(c.abiertos, [0, 0, 1, 0]);
+    }
+
+    /// MEN-2 y MEN-4 de rust: BOM al principio, `./` y rutas de Windows.
+    #[test]
+    fn bom_y_rutas() {
+        let md = "\u{feff}| ID | D | Fichero |\n|---|---|---|\n\
+                  | A | D1 | ./crates/a.rs:3 |\n| B | D1 | C:\\x\\a.rs:10-12 |\n\
+                  | C | D1 | sin/linea.rs |\n| E | D1 | C:\\x\\b.rs |\n";
+        let f: Vec<String> = leer(md).into_iter().map(|x| x.fichero).collect();
+        assert_eq!(
+            f,
+            ["crates/a.rs", "C:\\x\\a.rs", "sin/linea.rs", "C:\\x\\b.rs"]
+        );
+    }
+
     #[test]
     fn la_cita_es_palabra_entera() {
+        assert!(!cita("A4-12-b", "A4-12"));
         assert!(cita("Caso A4-12, sigue", "A4-12"));
         assert!(!cita("Caso A4-12, sigue", "A4-1"));
         assert!(!cita("XA4-12", "A4-12"));
````

## Excluido del diff (7 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff 57021fdaf24ad7362655526b944d564df34d0b69..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{02-en-curso => 03-en-revision}/TASK-177/planificacion/brainstorm/peticion-unificador-1.md |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-177/planificacion/plan-final.md                       |   0
 tareas/03-en-revision/TASK-177/revision/informe-revision-1-code-quality-reviewer.md               |  45 ++++++++++
 tareas/03-en-revision/TASK-177/revision/informe-revision-1-rust-wasm-reviewer.md                  |  62 +++++++++++++
 tareas/03-en-revision/TASK-177/revision/peticion-revision-1-code-quality-reviewer.md              | 117 ++++++++++++++++++++++++
 tareas/03-en-revision/TASK-177/revision/peticion-revision-1-rust-wasm-reviewer.md                 | 464 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/{02-en-curso => 03-en-revision}/TASK-177/tarea.md                                          |  18 +++-
 7 files changed, 703 insertions(+), 3 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff 57021fdaf24ad7362655526b944d564df34d0b69..HEAD -- ":(literal)crates/tc2/tests/hallazgos.rs"
````

````
crates/tc2/tests/hallazgos.rs | 7 ++++---
 1 file changed, 4 insertions(+), 3 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `tabla` (crates/tc2/src/regla4d/auditoria.rs:267) ~ `tabla` (crates/tc2/src/config/claves.rs:388), `tabla` (crates/tc2/src/lote/informe.rs:299), `tabla` (crates/tc2/src/tabla_md.rs:15)

