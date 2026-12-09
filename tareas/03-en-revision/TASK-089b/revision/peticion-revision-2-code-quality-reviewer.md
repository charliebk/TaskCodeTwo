# Peticion de revision — TASK-089b (ronda 2)

- Tarea: TASK-089b — formula pura y `tc2 metricas --acierto` (parte b de TASK-089)
- Rama revisada: feature/task-089-f8-6-medicion-del-acierto-de-skills-agen
- Rama base: develop
- Commit revisado (HEAD): ca10f02b49e958f698bb517863b637f9c00d303a
- Fecha: 2026-12-09
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-089b (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde 3fa980d9d577661f2c95d03ff62bdbb2ba81dd50 (el commit revisado en la ronda anterior)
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

- tareas/03-en-revision/TASK-089b/tarea.md
- tareas/03-en-revision/TASK-089b/planificacion/
- crates/tc2/src/i18n/catalogo/metricas.rs
- crates/tc2/src/metricas/acierto.rs
- crates/tc2/src/metricas/mod.rs

## Hallazgos de la ronda 1 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

Tus 2 hallazgo(s) MENOR de la ronda 1 no estan en la tabla: los comprueba quien coordina. No los revises de nuevo, ni el resto de la rama.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido en 8cc91e43 (`medir` y `escapados_de` solo con terminadas, la nota lo dice; IMP1 mutado en rojo) |  | informe-revision-1-code-quality-reviewer.md |
| IMP-2 | IMPORTANTE | corregido en 8cc91e43 (tests de agente, skill, revisora y `peor_de_nombra_solo_diferencias_claras`; M1, M3, M4 y M5 en rojo) |  | informe-revision-1-code-quality-reviewer.md |

## Commits a revisar (git log 3fa980d9d577661f2c95d03ff62bdbb2ba81dd50..HEAD)

````
ca10f02b chore(TASK-089b): estado de los hallazgos de la ronda 1 y autorrevision
8cc91e43 fix(TASK-089b): acierto solo con terminadas, tests de agente skill revisora y peor_de
712de6e9 chore(TASK-089b): peticion de revision ronda 1
````

## Diff desde la ronda anterior (git diff 3fa980d9d577661f2c95d03ff62bdbb2ba81dd50..HEAD)

````diff
diff --git a/crates/tc2/src/i18n/catalogo/metricas.rs b/crates/tc2/src/i18n/catalogo/metricas.rs
index 388e5613..ec293522 100644
--- a/crates/tc2/src/i18n/catalogo/metricas.rs
+++ b/crates/tc2/src/i18n/catalogo/metricas.rs
@@ -62,8 +62,8 @@ crate::i18n::textos! {
         en: "| project | task | escaped |",
     }
     NOTA_ACIERTO {
-        es: "Acierto de la eleccion (F8-6): por (dimension, valor, rol, estrato), tokens y puntos medios de las tareas con dato (hallazgos CRITICO 5, IMPORTANTE 3, MENOR 1; en diseno e implementacion solo los que llegaron a la ronda 1). Indice: tokens / (1 + puntos) en revision, tokens x (1 + puntos) en diseno e implementacion; mayor, peor. Peor con diferencia clara si su indice es al menos 1,5 veces el del mejor, entre grupos con 3 tareas o mas. El modelo es el anotado en la tarea, no el usado (## Coste no lo guarda). Los tokens de una fase cuentan enteros para cada agente o skill del rol: se comparan tareas con X frente a tareas con Y, no un coste marginal. Escapados: IMPORTANTES o CRITICOS de puerta-seguridad sin el rol de riesgos en el diseno o sin revisora del dominio (solo tareas 2.0).",
-        en: "Choice accuracy (F8-6): per (dimension, value, role, stratum), mean tokens and points of the tasks with data (findings CRITICAL 5, IMPORTANT 3, MINOR 1; in design and implementation only those that reached round 1). Index: tokens / (1 + points) in review, tokens x (1 + points) in design and implementation; higher is worse. Worst with a clear difference if its index is at least 1.5 times the best one, among groups with 3 tasks or more. The model is the one written in the task, not the one used (## Coste does not record it). A phase's tokens count in full for each agent or skill of the role: tasks with X are compared with tasks with Y, not a marginal cost. Escaped: IMPORTANT or CRITICAL puerta-seguridad findings without the risk role in design or without a domain reviewer (2.0 tasks only).",
+        es: "Acierto de la eleccion (F8-6), solo tareas terminadas: por (dimension, valor, rol, estrato), tokens y puntos medios de las tareas con dato (hallazgos CRITICO 5, IMPORTANTE 3, MENOR 1; en diseno e implementacion solo los que llegaron a la ronda 1). Indice (en M, como los tokens): tokens / (1 + puntos) en revision, tokens x (1 + puntos) en diseno e implementacion; mayor, peor. Peor con diferencia clara si su indice es al menos 1,5 veces el del mejor, entre grupos con 3 tareas o mas. El modelo es el anotado en la tarea, no el usado (## Coste no lo guarda). Los tokens de una fase cuentan enteros para cada agente o skill del rol: se comparan tareas con X frente a tareas con Y, no un coste marginal. Escapados: IMPORTANTES o CRITICOS de puerta-seguridad sin el rol de riesgos en el diseno o sin revisora del dominio (solo tareas 2.0).",
+        en: "Choice accuracy (F8-6), finished tasks only: per (dimension, value, role, stratum), mean tokens and points of the tasks with data (findings CRITICAL 5, IMPORTANT 3, MINOR 1; in design and implementation only those that reached round 1). Index (in M, like the tokens): tokens / (1 + points) in review, tokens x (1 + points) in design and implementation; higher is worse. Worst with a clear difference if its index is at least 1.5 times the best one, among groups with 3 tasks or more. The model is the one written in the task, not the one used (## Coste does not record it). A phase's tokens count in full for each agent or skill of the role: tasks with X are compared with tasks with Y, not a marginal cost. Escaped: IMPORTANT or CRITICAL puerta-seguridad findings without the risk role in design or without a domain reviewer (2.0 tasks only).",
     }
     VERSION_SIN_TAREAS {
         es: "ningun proyecto tiene tareas terminadas con la version de cierre {version}: mira las versiones con --por-version",
diff --git a/crates/tc2/src/metricas/acierto.rs b/crates/tc2/src/metricas/acierto.rs
index a308b793..3e95c7dc 100644
--- a/crates/tc2/src/metricas/acierto.rs
+++ b/crates/tc2/src/metricas/acierto.rs
@@ -322,11 +322,17 @@ fn veredicto(grupos: &[Grupo]) -> Veredicto {
     }
 }
 
-/// Los conjuntos comparables de `filas`, en orden de dimension, rol,
-/// estrato y valor (no depende del orden de las filas).
+/// Solo cuentan las terminadas: una tarea a medias tiene la revision
+/// incompleta y contaria como «sin defectos» (IMP-1 de la ronda 1).
+fn terminadas(filas: &[Fila]) -> impl Iterator<Item = &Fila> {
+    filas.iter().filter(|f| f.estado == crate::tarea::TERMINADA)
+}
+
+/// Los conjuntos comparables de las tareas terminadas de `filas`, en orden
+/// de dimension, rol, estrato y valor (no depende del orden de las filas).
 pub fn medir(filas: &[Fila]) -> Vec<Conjunto> {
     let mut m = Muestras::new();
-    for f in filas {
+    for f in terminadas(filas) {
         muestras_de(f, &mut m);
     }
     let mut conjuntos: BTreeMap<(usize, usize, String), Vec<Grupo>> = BTreeMap::new();
@@ -359,10 +365,10 @@ pub fn medir(filas: &[Fila]) -> Vec<Conjunto> {
         .collect()
 }
 
-/// Los escapados de `filas`: el total y las tareas con alguno.
+/// Los escapados de las tareas terminadas de `filas`: el total y las
+/// tareas con alguno.
 pub fn escapados_de(filas: &[Fila]) -> (u32, Vec<(&str, &str, u32)>) {
-    let tareas: Vec<(&str, &str, u32)> = filas
-        .iter()
+    let tareas: Vec<(&str, &str, u32)> = terminadas(filas)
         .filter_map(|f| {
             f.acierto
                 .escapados
@@ -455,6 +461,110 @@ mod tests {
         );
     }
 
+    /// TASK-089b, criterio 1 (IMP-2 y H1 a H4 de la ronda 1): las
+    /// dimensiones agente y skill del rol, y revisora con sus propios tokens
+    /// y solo sus hallazgos; sin estrato, `-`; severidad desconocida pesa 0;
+    /// una revisora sin nombre no entra; las no terminadas no cuentan.
+    #[test]
+    fn dimensiones_agente_skill_y_revisora() {
+        let hallazgo = |rev: &str, sev: Option<usize>| HallazgoUnico {
+            revisora: rev.to_owned(),
+            id: format!("{rev}-1"),
+            severidad: sev,
+            clase: None,
+            primera_ronda: 1,
+        };
+        let una = |id: &str, estado: &str| {
+            let mut f = fila_vacia("p", id, estado, [None, Some(50), None, None, None]);
+            f.acierto.eleccion[1].agentes = vec!["ag".to_owned()];
+            f.acierto.eleccion[1].skills = vec!["sk".to_owned()];
+            f.acierto.tokens_revisora = [("ra", 300), ("rb", 100), ("", 7)]
+                .into_iter()
+                .map(|(k, v)| (k.to_owned(), v))
+                .collect();
+            f.acierto.hallazgos = Some(vec![hallazgo("ra", Some(1)), hallazgo("rb", None)]);
+            f
+        };
+        let mut filas: Vec<Fila> = (0..3).map(|k| una(&format!("T{k}"), "terminada")).collect();
+        filas.push(una("C", "en-revision"));
+        let c = medir(&filas);
+        let grupo = |d: &str, rol: &str, v: &str| {
+            c.iter()
+                .filter(|c| c.dimension == d && c.rol == rol && c.estrato == "-")
+                .flat_map(|c| c.grupos.iter())
+                .find(|g| g.valor == v)
+                .map(|g| (g.n, g.tokens_medios, g.puntos_medios))
+        };
+        // Implementacion: un IMPORTANTE de ronda 1 (3) y uno sin severidad (0).
+        assert_eq!(
+            grupo("agente", "implementacion", "ag"),
+            Some((3, 50.0, 3.0))
+        );
+        assert_eq!(grupo("skill", "implementacion", "sk"), Some((3, 50.0, 3.0)));
+        // Revisora: sus tokens y solo sus hallazgos.
+        assert_eq!(grupo("revisora", "revision", "ra"), Some((3, 300.0, 3.0)));
+        assert_eq!(grupo("revisora", "revision", "rb"), Some((3, 100.0, 0.0)));
+        assert_eq!(grupo("revisora", "revision", ""), None);
+        let revisoras = c.iter().find(|c| c.dimension == "revisora");
+        // ra: 300 / 4 = 75; rb: 100 / 1 = 100, el peor, sin llegar a 1,5x.
+        assert_eq!(
+            revisoras.map(|c| &c.veredicto),
+            Some(&Veredicto::SinDiferenciaClara("rb".to_owned()))
+        );
+    }
+
+    /// H2 y H3 de la ronda 1: con indices empatados no hay diferencia clara,
+    /// y el peor es el de menos tareas y, a igual `n`, el primero por nombre.
+    #[test]
+    fn empates_sin_diferencia_y_con_desempate() {
+        let iguales = |nombres: &[(&str, usize)]| {
+            let filas: Vec<Fila> = nombres
+                .iter()
+                .flat_map(|(m, n)| (0..*n).map(move |k| tarea(&format!("{m}{k}"), m, 100, None)))
+                .collect();
+            revision_de_modelos(&medir(&filas)).veredicto.clone()
+        };
+        assert_eq!(
+            iguales(&[("opus", 3), ("sonnet", 4)]),
+            Veredicto::SinDiferenciaClara("opus".to_owned())
+        );
+        assert_eq!(
+            iguales(&[("sonnet", 4), ("opus", 5)]),
+            Veredicto::SinDiferenciaClara("sonnet".to_owned())
+        );
+        assert_eq!(
+            iguales(&[("opus", 3), ("haiku", 3)]),
+            Veredicto::SinDiferenciaClara("haiku".to_owned())
+        );
+        // Todos a indice 0 (cero tokens): 0 >= 1,5 x 0, pero no hay peor.
+        let ceros: Vec<Fila> = ["opus", "haiku"]
+            .iter()
+            .flat_map(|m| (0..3).map(move |k| tarea(&format!("{m}{k}"), m, 0, None)))
+            .collect();
+        assert_eq!(
+            revision_de_modelos(&medir(&ceros)).veredicto,
+            Veredicto::SinDiferenciaClara("haiku".to_owned())
+        );
+    }
+
+    /// H4 de la ronda 1: una tarea con un escapado cuenta; con cero, no; una
+    /// no terminada, tampoco.
+    #[test]
+    fn escapados_de_cuenta_desde_uno() {
+        let con = |id: &str, estado: &str, n: Option<u32>| {
+            let mut f = fila_vacia("p", id, estado, [None; 5]);
+            f.acierto.escapados = n;
+            f
+        };
+        let filas = [
+            con("A", "terminada", Some(1)),
+            con("B", "terminada", Some(0)),
+            con("C", "terminada", None),
+            con("D", "en-revision", Some(4)),
+        ];
+        assert_eq!(escapados_de(&filas), (1, vec![("p", "A", 1)]));
+    }
+
     /// TASK-089b, criterio 2: pesos 5/3/1/0, `N_MIN = 3`, `UMBRAL_CLARO = 1.5`
     /// e indice exacto; la banda clara empieza justo en 1,5.
     #[test]
diff --git a/crates/tc2/src/metricas/mod.rs b/crates/tc2/src/metricas/mod.rs
index 119dea0c..33013fce 100644
--- a/crates/tc2/src/metricas/mod.rs
+++ b/crates/tc2/src/metricas/mod.rs
@@ -644,8 +644,8 @@ fn salida_acierto(
                 g.valor,
                 g.n,
                 millones(g.tokens_medios),
-                decimal((g.puntos_medios * 100.0).round() / 100.0),
-                decimal(g.indice.round()),
+                decimal(agregado::redondeo(g.puntos_medios, 2)),
+                millones(g.indice),
             ));
         }
     }
@@ -900,6 +900,32 @@ fn tabla_versiones(grupos: &[(String, Vec<GrupoVersion>)], idioma: Idioma) -> St
 mod tests {
     use super::*;
 
+    /// IMP-2 de la ronda 1 de TASK-089b: `peor=` nombra los culpables con
+    /// diferencia clara; si no hay, `sin-diferencia-clara` cuando algo se
+    /// comparo y `sin-datos-suficientes` si nada.
+    #[test]
+    fn peor_de_nombra_solo_diferencias_claras() {
+        let conjunto = |v: acierto::Veredicto| acierto::Conjunto {
+            dimension: "agente",
+            rol: "diseno",
+            estrato: "M02".to_owned(),
+            grupos: Vec::new(),
+            veredicto: v,
+        };
+        let falta = conjunto(acierto::Veredicto::SinDatosSuficientes);
+        let tibio = conjunto(acierto::Veredicto::SinDiferenciaClara("a".to_owned()));
+        let claro = conjunto(acierto::Veredicto::Clara("x:y".to_owned()));
+        assert_eq!(
+            peor_de(std::slice::from_ref(&falta)),
+            ["sin-datos-suficientes"]
+        );
+        assert_eq!(
+            peor_de(&[falta.clone(), tibio.clone()]),
+            ["sin-diferencia-clara"]
+        );
+        assert_eq!(peor_de(&[falta, tibio, claro]), ["agente:x:y:diseno:M02"]);
+    }
+
     fn a(v: &[&str]) -> Vec<String> {
         v.iter().map(|s| (*s).to_owned()).collect()
     }
````

## Excluido del diff (7 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff 3fa980d9d577661f2c95d03ff62bdbb2ba81dd50..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{02-en-curso => 03-en-revision}/TASK-089b/planificacion/brainstorm/peticion-plan-1.md |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-089b/planificacion/plan-final.md                 |   0
 tareas/03-en-revision/TASK-089b/revision/informe-revision-1-code-quality-reviewer.md         |  44 ++++++
 tareas/03-en-revision/TASK-089b/revision/informe-revision-1-rust-wasm-reviewer.md            |  43 ++++++
 tareas/03-en-revision/TASK-089b/revision/peticion-revision-1-code-quality-reviewer.md        | 127 ++++++++++++++++++
 tareas/03-en-revision/TASK-089b/revision/peticion-revision-1-rust-wasm-reviewer.md           | 724 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/{02-en-curso => 03-en-revision}/TASK-089b/tarea.md                                    |  20 ++-
 7 files changed, 954 insertions(+), 4 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `terminadas` (crates/tc2/src/metricas/acierto.rs:327) ~ `terminada` (crates/tc2/tests/comun/tareas.rs:26), `terminada` (crates/tc2/tests/estimacion.rs:200)

