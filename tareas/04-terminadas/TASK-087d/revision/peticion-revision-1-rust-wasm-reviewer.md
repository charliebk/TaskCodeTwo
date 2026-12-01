# Peticion de revision — TASK-087d (ronda 1)

- Tarea: TASK-087d — Presupuesto (parte d de TASK-087)
- Rama revisada: feature/task-087-f4-8-fallos-presupuesto-reanudacion-e-in
- Rama base: develop
- Commit revisado (HEAD): c03ea1dcd8772ad1de9596e410a3fa9f0b2598b4
- Fecha: 2026-12-01
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-087d (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-087d/tarea.md
- tareas/03-en-revision/TASK-087d/planificacion/
- crates/tc2/src/i18n/catalogo/lote.rs
- crates/tc2/src/lote/diario.rs
- crates/tc2/src/lote/mod.rs
- crates/tc2/src/lote/paso.rs
- crates/tc2/tests/lote.rs

## Commits a revisar (git log develop..HEAD)

````
c03ea1dc docs(TASK-087d): autorrevision
4227ef22 feat(TASK-087d): presupuesto de tokens y tiempo del lote, comprobado antes de reservar
0f143fc4 chore(TASK-087d): tarea en curso
a5dd2a25 merge(TASK-087d): develop en feature/task-087-f4-8-fallos-presupuesto-reanudacion-e-in para seguir con la parte
````

## Diff de tu dominio (5 fichero(s) de 5; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/i18n/catalogo/lote.rs b/crates/tc2/src/i18n/catalogo/lote.rs
index 6534e95f..98192346 100644
--- a/crates/tc2/src/i18n/catalogo/lote.rs
+++ b/crates/tc2/src/i18n/catalogo/lote.rs
@@ -2,8 +2,16 @@
 
 crate::i18n::textos! {
     USO_LOTE {
-        es: "uso: lote [--json] <TASK-a..TASK-b | TASK-a TASK-b ...> --nombre <nombre> [--reanudar]",
-        en: "usage: lote [--json] <TASK-a..TASK-b | TASK-a TASK-b ...> --nombre <name> [--reanudar]",
+        es: "uso: lote [--json] <TASK-a..TASK-b | TASK-a TASK-b ...> --nombre <nombre> [--reanudar] [--presupuesto-tokens <N>] [--presupuesto-tiempo <minutos>] (enteros mayores que 0)",
+        en: "usage: lote [--json] <TASK-a..TASK-b | TASK-a TASK-b ...> --nombre <name> [--reanudar] [--presupuesto-tokens <N>] [--presupuesto-tiempo <minutes>] (integers greater than 0)",
+    }
+    PRESUPUESTO {
+        es: "la siguiente tarea (tarea=) pasaria del presupuesto del lote: lo gastado (gastado=) mas una tarea tipica (tipica=) supera el tope (presupuesto=) en excede=; no se reserva ni se aparta nada. Para seguir, amplialo: repite tc2 lote con --reanudar y la cifra nueva",
+        en: "the next task (tarea=) would exceed the batch budget: what was spent (gastado=) plus a typical task (tipica=) goes over the limit (presupuesto=) in excede=; nothing is reserved or set aside. To go on, raise it: run tc2 lote again with --reanudar and the new figure",
+    }
+    PRESUPUESTO_SIN_REANUDAR {
+        es: "el presupuesto pedido no es el del diario del lote: solo se cambia con --reanudar, que lo anota; repite con --reanudar o sin las cifras",
+        en: "the requested budget is not the one in the batch log: it only changes with --reanudar, which records it; run again with --reanudar or without the figures",
     }
     PARADO {
         es: "el lote esta parado (parada=, en su diario) y no sigue solo: lo decide una persona; para seguir sin repetir lo integrado ni lo apartado, repite tc2 lote con --reanudar",
diff --git a/crates/tc2/src/lote/diario.rs b/crates/tc2/src/lote/diario.rs
index 045b5990..e643f614 100644
--- a/crates/tc2/src/lote/diario.rs
+++ b/crates/tc2/src/lote/diario.rs
@@ -1,6 +1,6 @@
 //! Diario `lotes/<nombre>.yml` de un lote en la rama de estado (ADR F1-16,
 //! decision 12; F4-7 escribe `lanzado`, `empezada`, `integrada`, `parada`
-//! y `pr-final`, y F4-8 `apartada` y `reanudado`). Se escribe por el punto unico de escritura
+//! y `pr-final`, y F4-8 `apartada`, `reanudado` y `presupuesto`). Se escribe por el punto unico de escritura
 //! ([`crate::estado::transaccion`]) con su CAS: un segundo lanzamiento con
 //! el mismo nombre y otras tareas se rechaza.
 //!
@@ -29,9 +29,10 @@ pub fn ruta(nombre: &str) -> String {
 #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
 #[serde(deny_unknown_fields)]
 pub struct Evento {
-    /// `lanzado`, `empezada`, `integrada` (tambien la reconciliada, con
-    /// `motivo: reconciliada`), `parada`, `reanudado`, `apartada` o
-    /// `pr-final`.
+    /// `lanzado` (con el presupuesto, si se pidio), `empezada`, `integrada`
+    /// (tambien la reconciliada, con `motivo: reconciliada`), `parada`,
+    /// `reanudado`, `apartada`, `presupuesto` (una ampliacion con
+    /// `--reanudar`, TASK-087d) o `pr-final`.
     pub evento: String,
     /// Instante ISO.
     pub fecha: String,
@@ -48,8 +49,26 @@ pub struct Evento {
     /// integrarla en esta llamada (`integrada` reconciliada).
     #[serde(default, skip_serializing_if = "Option::is_none")]
     pub motivo: Option<String>,
+    /// Tope de tokens del lote (`lanzado`, `presupuesto`). Dos campos
+    /// planos y no un `flatten`: serde no lo admite con `deny_unknown_fields`.
+    #[serde(default, skip_serializing_if = "Option::is_none")]
+    pub tokens: Option<u64>,
+    /// Tope de minutos del lote (`lanzado`, `presupuesto`).
+    #[serde(default, skip_serializing_if = "Option::is_none")]
+    pub minutos: Option<u64>,
 }
 
+/// Lo que identifica un evento sin la fecha ([`Evento::clave`]).
+type Clave<'e> = (
+    &'e str,
+    Option<&'e str>,
+    Option<&'e str>,
+    Option<u64>,
+    Option<&'e str>,
+    Option<u64>,
+    Option<u64>,
+);
+
 impl Evento {
     /// Evento `evento` en `ahora` (segundos desde 1970).
     pub fn nuevo(evento: &str, ahora: u64) -> Self {
@@ -60,6 +79,8 @@ impl Evento {
             sha: None,
             pr: None,
             motivo: None,
+            tokens: None,
+            minutos: None,
         }
     }
 
@@ -69,18 +90,38 @@ impl Evento {
         self
     }
 
-    /// Lo que lo identifica, sin la fecha: dos iguales no se repiten.
-    fn clave(&self) -> (&str, Option<&str>, Option<&str>, Option<u64>, Option<&str>) {
+    /// Con las cifras de `p` (las que tiene).
+    pub fn con_presupuesto(mut self, p: Presupuesto) -> Self {
+        self.tokens = p.tokens;
+        self.minutos = p.minutos;
+        self
+    }
+
+    /// Lo que lo identifica, sin la fecha: dos iguales no se repiten (con
+    /// las cifras: una ampliacion a otras no es un repetido).
+    fn clave(&self) -> Clave<'_> {
         (
             &self.evento,
             self.id.as_deref(),
             self.sha.as_deref(),
             self.pr,
             self.motivo.as_deref(),
+            self.tokens,
+            self.minutos,
         )
     }
 }
 
+/// El presupuesto de un lote (TASK-087d): tope de tokens y de minutos de
+/// calendario desde `lanzado`; `None`, sin tope en esa dimension.
+#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
+pub struct Presupuesto {
+    /// Tokens (`--presupuesto-tokens`).
+    pub tokens: Option<u64>,
+    /// Minutos (`--presupuesto-tiempo`).
+    pub minutos: Option<u64>,
+}
+
 /// El diario leido.
 #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
 #[serde(deny_unknown_fields)]
@@ -165,6 +206,30 @@ impl Diario {
             .and_then(|e| e.pr)
     }
 
+    /// El presupuesto vigente: por cada dimension, la ultima cifra anotada
+    /// en `lanzado` o en un `presupuesto` (TASK-087d).
+    pub fn presupuesto(&self) -> Presupuesto {
+        let ultima = |dato: fn(&Evento) -> Option<u64>| {
+            self.eventos
+                .iter()
+                .rev()
+                .filter(|e| e.evento == LANZADO || e.evento == PRESUPUESTO)
+                .find_map(dato)
+        };
+        Presupuesto {
+            tokens: ultima(|e| e.tokens),
+            minutos: ultima(|e| e.minutos),
+        }
+    }
+
+    /// El instante del `lanzado` (segundos desde 1970), si se entiende.
+    pub fn lanzado_en(&self) -> Option<i64> {
+        self.eventos
+            .iter()
+            .find(|e| e.evento == LANZADO)
+            .and_then(|e| crate::fecha::segundos_de(&e.fecha))
+    }
+
     /// El motivo de la ultima `parada` sin un `reanudado` detras: el lote
     /// no sigue sin `--reanudar` (TASK-087c).
     pub fn parada_pendiente(&self) -> Option<&str> {
@@ -198,6 +263,9 @@ pub const REANUDADO: &str = "reanudado";
 pub const APARTADA: &str = "apartada";
 /// Evento del PR final contra `develop`.
 pub const PR_FINAL: &str = "pr-final";
+/// Evento de un presupuesto cambiado al reanudar (`--reanudar` con
+/// `--presupuesto-*`, TASK-087d), con las cifras nuevas.
+pub const PRESUPUESTO: &str = "presupuesto";
 
 /// Si `evento` es `parada` o `reanudado`: las dos clases que se comparan
 /// entre si (la ultima decide si el lote esta parado).
@@ -256,6 +324,13 @@ impl Lanzar {
             },
         }
     }
+
+    /// Con el presupuesto `p` en el evento `lanzado` (TASK-087d).
+    pub fn con_presupuesto(mut self, p: Presupuesto) -> Self {
+        let eventos = std::mem::take(&mut self.diario.eventos);
+        self.diario.eventos = eventos.into_iter().map(|e| e.con_presupuesto(p)).collect();
+        self
+    }
 }
 
 impl Operacion for Lanzar {
@@ -406,6 +481,87 @@ mod tests {
         assert_eq!(Diario::de_texto("nombre: [\n"), None);
     }
 
+    fn presupuesto(tokens: Option<u64>, minutos: Option<u64>) -> Presupuesto {
+        Presupuesto { tokens, minutos }
+    }
+
+    /// C1 de TASK-087d: el presupuesto va en `lanzado` y se vuelve a leer
+    /// igual; sin presupuesto el diario no lleva `tokens` ni `minutos` y uno
+    /// de antes se sigue leyendo; el vigente es la ultima cifra de cada
+    /// dimension entre `lanzado` y los `presupuesto`.
+    #[test]
+    fn presupuesto_en_lanzado_y_compat() -> Result<(), String> {
+        let tareas = ["TASK-001".to_owned()];
+        let sin = Lanzar::nuevo("noche", &"a".repeat(40), &tareas, 0).diario;
+        let texto = sin.texto();
+        assert!(
+            !texto.contains("tokens") && !texto.contains("minutos"),
+            "{texto}"
+        );
+        assert_eq!(sin.presupuesto(), Presupuesto::default());
+        assert_eq!(sin.lanzado_en(), Some(0));
+        // Un diario escrito antes de TASK-087d.
+        let viejo = "nombre: \"noche\"\ndesde: \"aaaa\"\ntareas: [\"TASK-001\"]\neventos:\n  - {\"evento\":\"lanzado\",\"fecha\":\"2026-11-30T10:00:00Z\"}\n";
+        let viejo = Diario::de_texto(viejo).ok_or("diario viejo ilegible")?;
+        assert_eq!(viejo.presupuesto(), Presupuesto::default());
+        assert_eq!(
+            viejo.lanzado_en(),
+            crate::fecha::segundos_de("2026-11-30T10:00:00Z")
+        );
+
+        let mut d = Lanzar::nuevo("noche", &"a".repeat(40), &tareas, 0)
+            .con_presupuesto(presupuesto(Some(1500), Some(60)))
+            .diario;
+        let texto = d.texto();
+        assert!(
+            texto.contains("{\"evento\":\"lanzado\",\"fecha\":\"1970-01-01T00:00:00Z\",\"tokens\":1500,\"minutos\":60}"),
+            "{texto}"
+        );
+        assert_eq!(Diario::de_texto(&texto), Some(d.clone()));
+        assert_eq!(d.presupuesto(), presupuesto(Some(1500), Some(60)));
+        d.eventos
+            .push(Evento::nuevo(PRESUPUESTO, 60).con_presupuesto(presupuesto(Some(3000), None)));
+        // Una cifra en otro evento no cuenta.
+        let mut otro = Evento::nuevo(EMPEZADA, 61).de("TASK-001");
+        otro.tokens = Some(1);
+        d.eventos.push(otro);
+        assert_eq!(d.presupuesto(), presupuesto(Some(3000), Some(60)));
+        d.eventos
+            .push(Evento::nuevo(PRESUPUESTO, 62).con_presupuesto(presupuesto(None, Some(90))));
+        assert_eq!(d.presupuesto(), presupuesto(Some(3000), Some(90)));
+        assert_eq!(Diario::de_texto(&d.texto()), Some(d));
+        Ok(())
+    }
+
+    /// C1 de TASK-087d: dos ampliaciones con otras cifras son dos eventos;
+    /// repetir la ultima converge.
+    #[test]
+    fn anotar_presupuesto_ampliado() -> Result<(), String> {
+        use crate::estado::prueba::EnMemoria;
+        let error = |f: Fallo| format!("{f:?}");
+        let d = Lanzar::nuevo("noche", &"a".repeat(40), &["TASK-001".to_owned()], 0)
+            .con_presupuesto(presupuesto(Some(1500), None))
+            .diario;
+        let mut s = EnMemoria::de_rutas(&[(ruta("noche").as_str(), d.texto())]);
+        for n in [2000, 3000] {
+            let op = Anotar {
+                nombre: "noche".to_owned(),
+                eventos: vec![
+                    Evento::nuevo(PRESUPUESTO, n).con_presupuesto(presupuesto(Some(n), None)),
+                ],
+            };
+            let cambios = op.aplicar(&s).map_err(error)?;
+            assert_eq!(cambios.len(), 1, "{cambios:?}");
+            s.0.insert(cambios[0].ruta.clone(), cambios[0].contenido.clone());
+            assert_eq!(op.aplicar(&s), Ok(Vec::new()));
+        }
+        let d = leer(&s, "noche").map_err(error)?.ok_or("sin diario")?;
+        let clases: Vec<&str> = d.eventos.iter().map(|e| e.evento.as_str()).collect();
+        assert_eq!(clases, [LANZADO, PRESUPUESTO, PRESUPUESTO]);
+        assert_eq!(d.presupuesto(), presupuesto(Some(3000), None));
+        Ok(())
+    }
+
     fn parada(id: &str, motivo: &str) -> Evento {
         let mut e = Evento::nuevo(PARADA, 60).de(id);
         e.motivo = Some(motivo.to_owned());
diff --git a/crates/tc2/src/lote/mod.rs b/crates/tc2/src/lote/mod.rs
index 8676b502..fbb7152b 100644
--- a/crates/tc2/src/lote/mod.rs
+++ b/crates/tc2/src/lote/mod.rs
@@ -1,5 +1,5 @@
 //! `tc2 lote [--json] <TASK-a..TASK-b | TASK-a TASK-b ...> --nombre <n>
-//! [--reanudar]`
+//! [--reanudar] [--presupuesto-tokens <N>] [--presupuesto-tiempo <MIN>]`
 //! (F4-7; RF-27, RR-18; ADR F1-16): una secuencia de tareas sin preguntas,
 //! cada una integrada en `lote/<nombre>` (la siguiente ve el codigo de la
 //! anterior) y un unico PR del lote contra `develop` que mergea la persona.
@@ -14,15 +14,19 @@
 //!   `lote/<nombre>` en `origin` desde `origin/develop`, con el agente;
 //! - `reservar`: `base: lote/<nombre>` en el `tarea.md` de la siguiente
 //!   (`empezada`): desde ahi `start`, `review`, `auto` y `actualizar-rama`
-//!   usan esa base;
+//!   usan esa base. Antes, la puerta del presupuesto (TASK-087d): si lo
+//!   gastado mas una tarea tipica pasa del tope, para con
+//!   `presupuesto-de-lote` sin reservar, sin apartar y sin anotar `parada`
+//!   (D-d5: se vuelve a detectar en cada llamada); una tarea ya reservada
+//!   no se corta (D2);
 //! - `tarea`: un paso de [`auto::auto_con`] en modo `automatico` (D4a); lo
 //!   que siga (`accion=continuar`, con `delegar=`) pasa tal cual a quien
 //!   llama; `merge-pr` en verde se integra (`integrar-en-lote` con el sha
 //!   revisado, tras comprobar que la rama en `origin` sigue en el); una
 //!   parada de la tarea ([`paso::efecto`], D6 de TASK-087) la aparta con sus
 //!   dependientes (`apartar`, una transaccion) y el lote sigue; cualquier
-//!   otra **para el lote** y anota `parada` (presupuesto e informe son de
-//!   otras partes de TASK-087);
+//!   otra **para el lote** y anota `parada` (el informe es de otra parte de
+//!   TASK-087);
 //! - `final`: con todas integradas o apartadas (y alguna integrada), el PR
 //!   de `lote/<nombre>` contra `develop` (`pr-final`); sin ninguna
 //!   integrada, para con `nada-que-integrar`; `fin`: ya abierto, lo mergea
@@ -43,6 +47,22 @@
 //! rama en `origin` se anota `integrada` con `motivo: reconciliada`
 //! (`reconciliadas=`).
 //!
+//! Presupuesto (TASK-087d): `--presupuesto-tokens` y `--presupuesto-tiempo`
+//! se anotan en `lanzado`; el vigente es la ultima cifra de cada dimension
+//! ([`Diario::presupuesto`]). Otras cifras solo con `--reanudar`, que anota
+//! `presupuesto` (en la misma transaccion que `reanudado`, si lo hay) y ya
+//! cuentan en esa llamada; sin `--reanudar`, para con
+//! `presupuesto-sin-reanudar` (D-d1); las mismas, nada. Lo gastado
+//! ([`gasto_del_lote`]): los tokens del frontmatter de las tareas del lote
+//! (las 3 fases) y los minutos de calendario desde `lanzado` (sin descontar
+//! paradas); la tarea tipica, la mediana de las integradas (0 sin ninguna,
+//! D-d2). Divergencias con el ADR F1-16, anotadas sin editarlo (D-d4): los
+//! tokens salen del frontmatter de cada tarea y no de un contador del lote
+//! (D3; ningun codigo de `tc2` escribe aun `tokens_*`, asi que
+//! `--presupuesto-tokens` solo para con lo que alguien anoto, y el tope
+//! fiable es `--presupuesto-tiempo`), y el tiempo va en minutos y no en
+//! horas (D-d3).
+//!
 //! Progreso (F4-9): tras `crear-rama-lote`, `reservar` e `integrar`
 //! correctos (cuando cambian los recuentos), en el paso en marcha que sigue
 //! a `--reanudar`, o en cualquier paso `ok` si falta, se escribe
@@ -52,8 +72,9 @@
 //! lleva `progreso=no-escrito` y el paso sigue.
 //!
 //! Linea: `lote <resultado> nombre= etapa= accion= [tarea=] [motivo=] [pr=]
-//! [orden=] [fuera=] [apartadas=] [parada=] [reanudado=si] [reconciliadas=]
-//! [progreso=]` y, en `etapa=tarea`, las claves de `auto`.
+//! [orden=] [fuera=] [apartadas=] [parada=] [excede= gastado= tipica=
+//! presupuesto=] [reanudado=si] [reconciliadas=] [progreso=]` y, en
+//! `etapa=tarea`, las claves de `auto`.
 
 pub mod diario;
 pub mod paso;
@@ -71,10 +92,10 @@ use crate::i18n::Mensaje;
 use crate::i18n::catalogo::lote as txt;
 use crate::plataforma::Rol;
 use crate::revision;
-use crate::tarea::{Cuerpo, PREFIJO_LOTE, Tarea};
+use crate::tarea::{Cuerpo, Documento, PREFIJO_LOTE, Tarea};
 
-use diario::{Anotar, Diario, Evento, Lanzar};
-use paso::{Efecto, Hechos, Paso, TrasAuto};
+use diario::{Anotar, Diario, Evento, Lanzar, Presupuesto};
+use paso::{Efecto, Gasto, Hechos, Paso, TrasAuto};
 
 /// Nombre de la orden.
 pub const NOMBRE: &str = "lote";
@@ -91,21 +112,36 @@ pub struct Pedido {
     pub ids: Vec<String>,
     /// `--reanudar`: seguir tras una `parada` del diario (TASK-087c).
     pub reanudar: bool,
+    /// `--presupuesto-tokens` y `--presupuesto-tiempo` (TASK-087d).
+    pub presupuesto: Presupuesto,
 }
 
-/// Lee los argumentos (sin `--json`): `--nombre <n>`, `--reanudar` y un
-/// rango `TASK-a..TASK-b` (mismas cifras, sin sufijo) o una lista de IDs.
-/// El error es el `motivo=` del uso.
+/// Lee los argumentos (sin `--json`): `--nombre <n>`, `--reanudar`,
+/// `--presupuesto-tokens <N>` y `--presupuesto-tiempo <MIN>` (enteros
+/// mayores que 0) y un rango `TASK-a..TASK-b` (mismas cifras, sin sufijo) o
+/// una lista de IDs. El error es el `motivo=` del uso.
 pub fn pedido_de(args: &[String]) -> Result<Pedido, &'static str> {
     let mut nombre = None;
     let mut reanudar = false;
+    let mut presupuesto = Presupuesto::default();
     let mut resto = Vec::new();
     let mut it = args.iter();
+    let cifra = |it: &mut std::slice::Iter<'_, String>| {
+        it.next()
+            .and_then(|n| n.parse::<u64>().ok())
+            .filter(|n| *n > 0)
+            .ok_or("presupuesto-invalido")
+            .map(Some)
+    };
     while let Some(a) = it.next() {
         if a == "--nombre" {
             nombre = Some(it.next().ok_or("sin-nombre")?.clone());
         } else if a == "--reanudar" {
             reanudar = true;
+        } else if a == "--presupuesto-tokens" {
+            presupuesto.tokens = cifra(&mut it)?;
+        } else if a == "--presupuesto-tiempo" {
+            presupuesto.minutos = cifra(&mut it)?;
         } else {
             resto.push(a.as_str());
         }
@@ -138,6 +174,7 @@ pub fn pedido_de(args: &[String]) -> Result<Pedido, &'static str> {
         nombre,
         ids,
         reanudar,
+        presupuesto,
     })
 }
 
@@ -273,6 +310,81 @@ fn fuera_con_apartadas<'a>(
     v
 }
 
+/// El presupuesto de esta llamada y lo que hay que anotar (TASK-087d): las
+/// cifras `pedido` que difieren de las del `vigente` son la ampliacion
+/// (`None` si no hay ninguna), y el limite es el vigente con ellas.
+fn ampliar(vigente: Presupuesto, pedido: Presupuesto) -> (Presupuesto, Option<Presupuesto>) {
+    let nueva = |v: Option<u64>, p: Option<u64>| p.filter(|p| v != Some(*p));
+    let a = Presupuesto {
+        tokens: nueva(vigente.tokens, pedido.tokens),
+        minutos: nueva(vigente.minutos, pedido.minutos),
+    };
+    let limite = Presupuesto {
+        tokens: a.tokens.or(vigente.tokens),
+        minutos: a.minutos.or(vigente.minutos),
+    };
+    (limite, (a != Presupuesto::default()).then_some(a))
+}
+
+/// Lo gastado por el lote y lo que gasta una tarea tipica (TASK-087d), sin
+/// E/S. Tokens: los del frontmatter de las tareas del diario, las 3 fases
+/// ([`crate::metricas::fila`]; sin registrar, 0). Minutos: de calendario
+/// desde `lanzado` hasta `ahora`. La tipica: la mediana de los tokens de las
+/// `integradas` que los tienen y de sus minutos de `empezada` a `integrada`
+/// en el diario; sin ninguna, 0 (D-d2).
+fn gasto_del_lote(
+    tareas: &[(Tarea, Cuerpo)],
+    diario: &Diario,
+    integradas: &[String],
+    ahora: u64,
+) -> (Gasto, Gasto) {
+    let tokens_de = |id: &String| -> Option<u64> {
+        let (t, c) = tareas.iter().find(|(t, _)| t.id == *id)?;
+        let doc = Documento::Formato2(t.clone(), c.clone());
+        crate::metricas::fila("", &doc, &[])
+            .tokens
+            .into_iter()
+            .flatten()
+            .reduce(u64::saturating_add)
+    };
+    let tokens = diario
+        .tareas
+        .iter()
+        .filter_map(tokens_de)
+        .fold(0, u64::saturating_add);
+    let minutos = diario
+        .lanzado_en()
+        .and_then(|l| u64::try_from(l).ok())
+        .map_or(0, |l| ahora.saturating_sub(l) / 60);
+    let instante = |clase: &str, id: &str| {
+        diario
+            .eventos
+            .iter()
+            .find(|e| e.evento == clase && e.id.as_deref() == Some(id))
+            .and_then(|e| crate::fecha::segundos_de(&e.fecha))
+    };
+    let mediana = |xs: Vec<f64>| crate::estimacion::mediana(&xs).map_or(0, |m| m.round() as u64);
+    let tipica = Gasto {
+        tokens: mediana(
+            integradas
+                .iter()
+                .filter_map(tokens_de)
+                .map(|n| n as f64)
+                .collect(),
+        ),
+        minutos: mediana(
+            integradas
+                .iter()
+                .filter_map(|id| {
+                    let s = instante(diario::INTEGRADA, id)? - instante(diario::EMPEZADA, id)?;
+                    Some(s as f64 / 60.0)
+                })
+                .collect(),
+        ),
+    };
+    (Gasto { tokens, minutos }, tipica)
+}
+
 /// `i` con `progreso=no-escrito` si el progreso no se pudo escribir ni
 /// borrar (`hecho` falso); el paso sigue igual.
 fn con_no_escrito(i: Informe, hecho: bool) -> Informe {
@@ -387,16 +499,36 @@ impl<'a> Lote<'a> {
         }
         // Parado: no sigue sin `--reanudar` (TASK-087c; D-c2: sin parada,
         // `--reanudar` da el paso normal y no anota nada).
-        let mut reanudado = false;
-        if let Some(motivo) = abierto.and_then(Diario::parada_pendiente) {
+        let parada = abierto.and_then(Diario::parada_pendiente);
+        if let Some(motivo) = parada.filter(|_| !self.p.reanudar) {
+            return Ok(self
+                .parar("parado", Mensaje::nuevo(&txt::PARADO))
+                .con("parada", motivo));
+        }
+        // Un presupuesto con otras cifras que el vigente solo cambia con
+        // `--reanudar` (D-d1 de TASK-087d), en la misma transaccion que el
+        // `reanudado`; el limite de esta llamada ya cuenta con el.
+        let (limite, ampliacion) = match abierto {
+            Some(d) => ampliar(d.presupuesto(), self.p.presupuesto),
+            None => (self.p.presupuesto, None),
+        };
+        let mut eventos = Vec::new();
+        if parada.is_some() {
+            eventos.push(Evento::nuevo(diario::REANUDADO, self.e.base.ahora));
+        }
+        if let Some(a) = ampliacion {
             if !self.p.reanudar {
-                return Ok(self
-                    .parar("parado", Mensaje::nuevo(&txt::PARADO))
-                    .con("parada", motivo));
+                return Ok(self.parar(
+                    "presupuesto-sin-reanudar",
+                    Mensaje::nuevo(&txt::PRESUPUESTO_SIN_REANUDAR),
+                ));
             }
-            self.anotar(vec![Evento::nuevo(diario::REANUDADO, self.e.base.ahora)])?;
-            reanudado = true;
+            eventos.push(Evento::nuevo(diario::PRESUPUESTO, self.e.base.ahora).con_presupuesto(a));
         }
+        if !eventos.is_empty() {
+            self.anotar(eventos)?;
+        }
+        let reanudado = parada.is_some();
         let punta = git::en_origin(&self.rama);
         let rama_creada = git::commit_de(g, &self.principal, NOMBRE, &punta)?.is_some();
         let mut reconciliadas = Vec::new();
@@ -467,12 +599,17 @@ impl<'a> Lote<'a> {
         };
         let i = match paso::siguiente_paso(&h) {
             Paso::CrearRama => self.crear_rama(),
-            Paso::Reservar(id) => {
-                self.anotar(vec![
-                    Evento::nuevo(diario::EMPEZADA, self.e.base.ahora).de(&id),
-                ])?;
-                Ok(linea(Resultado::Ok, "reservar", Accion::Continuar).con("tarea", id))
-            }
+            // La puerta del presupuesto (TASK-087d) solo antes de reservar:
+            // una tarea reservada no se corta (D2).
+            Paso::Reservar(id) => match self.sobre_presupuesto(&id, limite, &integradas) {
+                Some(i) => Ok(i),
+                None => {
+                    self.anotar(vec![
+                        Evento::nuevo(diario::EMPEZADA, self.e.base.ahora).de(&id),
+                    ])?;
+                    Ok(linea(Resultado::Ok, "reservar", Accion::Continuar).con("tarea", id))
+                }
+            },
             Paso::Tarea(id) => self.tarea(&id).map(|i| self.apartar_o_parar(&id, i)),
             Paso::Final => self.final_(&integradas),
             Paso::NadaQueIntegrar => {
@@ -485,6 +622,36 @@ impl<'a> Lote<'a> {
         i.map(marcar).map_err(marcar)
     }
 
+    /// La parada `presupuesto-de-lote` si reservar `id` pasaria del
+    /// presupuesto `limite` (TASK-087d): lo gastado ([`gasto_del_lote`]) mas
+    /// una tarea tipica. Ni aparta ni anota `parada` (D-d5): se vuelve a
+    /// detectar en cada llamada hasta que la persona amplia con `--reanudar`.
+    fn sobre_presupuesto(
+        &self,
+        id: &str,
+        limite: Presupuesto,
+        integradas: &[String],
+    ) -> Option<Informe> {
+        if limite == Presupuesto::default() {
+            return None;
+        }
+        let diario = self.diario.as_ref()?;
+        let (gastado, tipica) = gasto_del_lote(&self.tareas, diario, integradas, self.e.base.ahora);
+        let excede = paso::sobre_presupuesto(limite, gastado, tipica)?;
+        let (g, t, tope) = match excede {
+            "tokens" => (gastado.tokens, tipica.tokens, limite.tokens),
+            _ => (gastado.minutos, tipica.minutos, limite.minutos),
+        };
+        Some(
+            self.parar("presupuesto-de-lote", Mensaje::nuevo(&txt::PRESUPUESTO))
+                .con("tarea", id)
+                .con("excede", excede)
+                .con("gastado", g.to_string())
+                .con("tipica", t.to_string())
+                .con("presupuesto", tope.unwrap_or_default().to_string()),
+        )
+    }
+
     /// El progreso del lote tras la linea `i` de este paso (F4-9), segun
     /// [`que_progreso`]; si no se puede, `progreso=no-escrito`.
     fn con_progreso(&self, i: Informe) -> Informe {
@@ -624,12 +791,10 @@ impl<'a> Lote<'a> {
             None => git::commit_de(b.git, &self.principal, NOMBRE, &git::en_origin("develop"))?
                 .ok_or_else(|| self.parar("sin-develop", Mensaje::nuevo(&txt::SIN_DEVELOP)))?,
         };
-        self.escribir(&Lanzar::nuevo(
-            &self.p.nombre,
-            &desde,
-            &self.plan.orden,
-            b.ahora,
-        ))?;
+        self.escribir(
+            &Lanzar::nuevo(&self.p.nombre, &desde, &self.plan.orden, b.ahora)
+                .con_presupuesto(self.p.presupuesto),
+        )?;
         let Some(url) = git::estado::url_origin(b.git, &self.principal, NOMBRE)? else {
             return Err(self.parar("plataforma", Mensaje::nuevo(&txt::SIN_ORIGIN)));
         };
@@ -796,6 +961,41 @@ mod tests {
                 nombre: "noche".to_owned(),
                 ids: args(&["TASK-008", "TASK-009", "TASK-010"]),
                 reanudar: false,
+                presupuesto: Presupuesto::default(),
+            })
+        );
+        // C1 de TASK-087d: cada flag en su dimension, en cualquier sitio.
+        let p = pedido_de(&args(&[
+            "--presupuesto-tiempo",
+            "90",
+            "TASK-001",
+            "--nombre",
+            "n1",
+            "--presupuesto-tokens",
+            "2000",
+        ]));
+        assert_eq!(
+            p.map(|p| (p.ids, p.presupuesto)),
+            Ok((
+                args(&["TASK-001"]),
+                Presupuesto {
+                    tokens: Some(2000),
+                    minutos: Some(90)
+                }
+            ))
+        );
+        let p = pedido_de(&args(&[
+            "TASK-001",
+            "--nombre",
+            "n1",
+            "--presupuesto-tokens",
+            "7",
+        ]));
+        assert_eq!(
+            p.map(|p| p.presupuesto),
+            Ok(Presupuesto {
+                tokens: Some(7),
+                minutos: None
             })
         );
         let p = pedido_de(&args(&["--nombre", "n1", "TASK-002", "TASK-001"]));
@@ -829,6 +1029,22 @@ mod tests {
                 "demasiadas-tareas",
             ),
             (args(&["TASK-001..", "--nombre", "n"]), "rango-invalido"),
+            (
+                args(&["TASK-001", "--nombre", "n", "--presupuesto-tokens", "0"]),
+                "presupuesto-invalido",
+            ),
+            (
+                args(&["TASK-001", "--nombre", "n", "--presupuesto-tiempo", "1h"]),
+                "presupuesto-invalido",
+            ),
+            (
+                args(&["TASK-001", "--nombre", "n", "--presupuesto-tiempo", "-5"]),
+                "presupuesto-invalido",
+            ),
+            (
+                args(&["TASK-001", "--nombre", "n", "--presupuesto-tokens"]),
+                "presupuesto-invalido",
+            ),
         ] {
             assert_eq!(pedido_de(&a), Err(m), "{a:?}");
         }
@@ -930,6 +1146,80 @@ mod tests {
         assert_eq!(mal.resultado, Resultado::Ok);
     }
 
+    /// C3 de TASK-087d: lo gastado suma las 3 fases de tokens de las tareas
+    /// del diario (no la que no entro) y los minutos desde `lanzado`; la
+    /// tipica es la mediana de las integradas (tokens y de `empezada` a
+    /// `integrada`), y 0 sin integradas (D-d2).
+    #[test]
+    fn gasto_del_lote() {
+        let t0 = 1_800_000_000;
+        let tarea = |id: &str, tokens: [Option<u64>; 3]| {
+            let mut t = Tarea::nueva(id, "x", "2026-12-01");
+            [t.tokens_diseno, t.tokens_implementacion, t.tokens_revision] = tokens;
+            (t, Cuerpo::default())
+        };
+        let tareas = [
+            tarea("TASK-001", [Some(100), Some(1000), Some(200)]),
+            tarea("TASK-002", [None, Some(500), None]),
+            tarea("TASK-003", [None, None, None]),
+            tarea("TASK-009", [Some(9999), Some(9999), Some(9999)]),
+        ];
+        let mut d = Lanzar::nuevo(
+            "noche",
+            &"a".repeat(40),
+            &args(&["TASK-001", "TASK-002", "TASK-003"]),
+            t0,
+        )
+        .diario;
+        for (evento, id, s) in [
+            (diario::EMPEZADA, "TASK-001", 60),
+            (diario::INTEGRADA, "TASK-001", 180),
+            (diario::EMPEZADA, "TASK-002", 200),
+            (diario::INTEGRADA, "TASK-002", 440),
+            (diario::EMPEZADA, "TASK-003", 450),
+        ] {
+            d.eventos.push(Evento::nuevo(evento, t0 + s).de(id));
+        }
+        let integradas = args(&["TASK-001", "TASK-002"]);
+        let (gastado, tipica) = super::gasto_del_lote(&tareas, &d, &integradas, t0 + 600);
+        assert_eq!(
+            gastado,
+            Gasto {
+                tokens: 1800,
+                minutos: 10
+            }
+        );
+        // Mediana de 1300 y 500 tokens, y de 2 y 4 minutos.
+        assert_eq!(
+            tipica,
+            Gasto {
+                tokens: 900,
+                minutos: 3
+            }
+        );
+        let (gastado, tipica) = super::gasto_del_lote(&tareas, &d, &[], t0 + 600);
+        assert_eq!(gastado.tokens, 1800);
+        assert_eq!(tipica, Gasto::default());
+    }
+
+    /// C1 de TASK-087d: solo las cifras distintas de las vigentes se anotan,
+    /// y el limite de la llamada ya cuenta con ellas.
+    #[test]
+    fn ampliar_presupuesto() {
+        let p = |tokens, minutos| Presupuesto { tokens, minutos };
+        let vigente = p(Some(1500), Some(60));
+        assert_eq!(ampliar(vigente, p(None, None)), (vigente, None));
+        assert_eq!(ampliar(vigente, p(Some(1500), None)), (vigente, None));
+        assert_eq!(
+            ampliar(vigente, p(Some(3000), Some(60))),
+            (p(Some(3000), Some(60)), Some(p(Some(3000), None)))
+        );
+        assert_eq!(
+            ampliar(p(None, None), p(None, Some(30))),
+            (p(None, Some(30)), Some(p(None, Some(30))))
+        );
+    }
+
     /// C4 de TASK-087b: el progreso lista las apartadas del diario, con su
     /// motivo, junto a las de `fuera`, sin repetir.
     #[test]
diff --git a/crates/tc2/src/lote/paso.rs b/crates/tc2/src/lote/paso.rs
index 0f0a88fd..4c0201ea 100644
--- a/crates/tc2/src/lote/paso.rs
+++ b/crates/tc2/src/lote/paso.rs
@@ -12,6 +12,8 @@
 use crate::contrato::{Informe, Resultado};
 use crate::git::es_sha;
 
+use super::diario::Presupuesto;
+
 /// Lo que toca en el lote.
 #[derive(Debug, Clone, PartialEq, Eq)]
 pub enum Paso {
@@ -91,6 +93,35 @@ pub fn efecto(motivo: &str) -> Efecto {
     }
 }
 
+/// Lo gastado por el lote, o lo que gasta una tarea tipica (TASK-087d).
+#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
+pub struct Gasto {
+    /// Tokens.
+    pub tokens: u64,
+    /// Minutos.
+    pub minutos: u64,
+}
+
+/// Si reservar otra tarea pasaria del presupuesto `limite` (TASK-087d): la
+/// dimension (`tokens` o `tiempo`) en la que lo `gastado` mas una tarea
+/// `tipica` supera el tope; igualarlo no lo supera. Sin tope, nunca.
+pub fn sobre_presupuesto(
+    limite: Presupuesto,
+    gastado: Gasto,
+    tipica: Gasto,
+) -> Option<&'static str> {
+    let pasa = |tope: Option<u64>, gastado: u64, tipica: u64| {
+        tope.is_some_and(|t| gastado.saturating_add(tipica) > t)
+    };
+    if pasa(limite.tokens, gastado.tokens, tipica.tokens) {
+        Some("tokens")
+    } else if pasa(limite.minutos, gastado.minutos, tipica.minutos) {
+        Some("tiempo")
+    } else {
+        None
+    }
+}
+
 /// Lo que toca tras un paso de `auto` de la tarea en curso.
 #[derive(Debug, Clone, PartialEq, Eq)]
 pub enum TrasAuto {
@@ -258,6 +289,69 @@ mod tests {
         }
     }
 
+    /// C2 de TASK-087d: reservar otra para si lo gastado mas una tarea
+    /// tipica pasa del tope (igualarlo no), en la dimension que pasa; sin
+    /// tope no para nunca.
+    #[test]
+    fn sobre_presupuesto() {
+        let g = |tokens, minutos| Gasto { tokens, minutos };
+        let tokens = Presupuesto {
+            tokens: Some(1500),
+            minutos: None,
+        };
+        assert_eq!(
+            super::sobre_presupuesto(tokens, g(1000, 0), g(501, 0)),
+            Some("tokens")
+        );
+        assert_eq!(
+            super::sobre_presupuesto(tokens, g(1000, 0), g(500, 0)),
+            None
+        );
+        // La tipica cuenta: sin ella no pasaria.
+        assert_eq!(
+            super::sobre_presupuesto(tokens, g(1000, 0), g(1000, 0)),
+            Some("tokens")
+        );
+        // Sin tope de minutos, los minutos no paran.
+        assert_eq!(
+            super::sobre_presupuesto(tokens, g(0, u64::MAX), g(0, 9)),
+            None
+        );
+        let tiempo = Presupuesto {
+            tokens: None,
+            minutos: Some(60),
+        };
+        assert_eq!(
+            super::sobre_presupuesto(tiempo, g(50, 40), g(9, 21)),
+            Some("tiempo")
+        );
+        assert_eq!(
+            super::sobre_presupuesto(tiempo, g(u64::MAX, 40), g(9, 20)),
+            None
+        );
+        // Cifras enormes no desbordan.
+        assert_eq!(
+            super::sobre_presupuesto(tiempo, g(0, u64::MAX), g(0, u64::MAX)),
+            Some("tiempo")
+        );
+        let ambos = Presupuesto {
+            tokens: Some(10),
+            minutos: Some(10),
+        };
+        assert_eq!(
+            super::sobre_presupuesto(ambos, g(5, 20), g(0, 0)),
+            Some("tiempo")
+        );
+        assert_eq!(
+            super::sobre_presupuesto(ambos, g(20, 20), g(0, 0)),
+            Some("tokens")
+        );
+        assert_eq!(
+            super::sobre_presupuesto(Presupuesto::default(), g(u64::MAX, u64::MAX), g(1, 1)),
+            None
+        );
+    }
+
     /// C3 de TASK-087b: una apartada se salta; todas apartadas, nada que
     /// integrar; una integrada y el resto apartado, el PR final.
     #[test]
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-087d/planificacion/brainstorm/peticion-plan-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-087d/planificacion/plan-final.md                 |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-087d/tarea.md                                    | 11 +++++++++--
 3 files changed, 9 insertions(+), 2 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/lote.rs"
````

````
crates/tc2/tests/lote.rs | 126 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 1 file changed, 126 insertions(+)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `clave` (crates/tc2/src/lote/diario.rs:102) ~ `Clase` (crates/distribucion/src/lib.rs:269), `Clase` (crates/tc2/src/hallazgos/mod.rs:180), `clave` (crates/tc2/src/i18n/mod.rs:142) y 7 mas

### Posible duplicacion dentro de la tarea

Definiciones nuevas parecidas entre si: la misma tarea puede estar escribiendo dos veces lo mismo.

- `Presupuesto` (crates/tc2/src/lote/diario.rs:118) ~ `presupuesto` (crates/tc2/src/lote/diario.rs:211)
- `sobre_presupuesto` (crates/tc2/src/lote/mod.rs:629) ~ `sobre_presupuesto` (crates/tc2/src/lote/paso.rs:108)

