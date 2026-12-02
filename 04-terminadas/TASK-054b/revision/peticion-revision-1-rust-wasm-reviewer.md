# Peticion de revision — TASK-054b (ronda 1)

- Tarea: TASK-054b — orden finish (parte b de TASK-054)
- Rama revisada: feature/task-054-f7-1-finish-merge-en-develop-por-la-cola
- Rama base: develop
- Commit revisado (HEAD): 55e47d61e08c9e77fa9e514ea4be9d6ad3a78f8d
- Fecha: 2026-12-02
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-054b (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-054b/tarea.md
- tareas/03-en-revision/TASK-054b/planificacion/
- crates/tc2/src/ciclo/mod.rs
- crates/tc2/src/ciclo/operacion.rs
- crates/tc2/src/i18n/catalogo/mod.rs
- crates/tc2/src/i18n/catalogo/terminar.rs
- crates/tc2/src/lib.rs
- crates/tc2/src/plataforma/puertas.rs
- crates/tc2/src/revision/mod.rs
- crates/tc2/src/terminar/mod.rs
- crates/tc2/tests/comun/mod.rs
- crates/tc2/tests/revision.rs
- crates/tc2/tests/terminar.rs

## Commits a revisar (git log develop..HEAD)

````
55e47d61 docs(TASK-054b): autorrevision 4D
c584b799 test(TASK-054b): tests de integracion de finish y CONFIG_REVISOR en comun
8d1a171e feat(TASK-054b): orden finish con merge por puertas, estado, worktree y develop
596ccb47 chore(TASK-054b): tarea en curso
7825e9db merge(TASK-054b): develop en feature/task-054-f7-1-finish-merge-en-develop-por-la-cola para seguir con la parte
````

## Diff de tu dominio (11 fichero(s) de 11; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/ciclo/mod.rs b/crates/tc2/src/ciclo/mod.rs
index 25bca187..ffc2f20d 100644
--- a/crates/tc2/src/ciclo/mod.rs
+++ b/crates/tc2/src/ciclo/mod.rs
@@ -741,7 +741,7 @@ fn paso_descartar(e: &Entorno<'_>, id: &str, motivo: &str) -> Result<Informe, In
 /// `ninguno` (no habia) o `conservado` con `worktree-motivo=` (cambios sin
 /// guardar, commits sin publicar, HEAD suelto, lanzado desde dentro o un
 /// fallo de git). La rama, local y remota, sigue.
-fn con_worktree(i: Informe, g: &Git, principal: &Path, dir: &Path, id: &str) -> Informe {
+pub(crate) fn con_worktree(i: Informe, g: &Git, principal: &Path, dir: &Path, id: &str) -> Informe {
     let wt = principal.join(git::CARPETA_WORKTREES).join(id);
     if dentro_de(dir, &wt) {
         return i
diff --git a/crates/tc2/src/ciclo/operacion.rs b/crates/tc2/src/ciclo/operacion.rs
index 52a7b933..e5b3c6dd 100644
--- a/crates/tc2/src/ciclo/operacion.rs
+++ b/crates/tc2/src/ciclo/operacion.rs
@@ -221,6 +221,12 @@ impl Terminar {
             base: Lanzada::nueva(id, quien.asignado(), quien.decidido_por(), ahora),
         }
     }
+
+    /// Quien lleva la tarea si la rechazo por ser de otra persona (para
+    /// [`crate::estado::con_dueno`] desde `finish`).
+    pub(crate) fn dueno(&self) -> &Dueno {
+        &self.base.dueno
+    }
 }
 
 impl Operacion for Terminar {
diff --git a/crates/tc2/src/i18n/catalogo/mod.rs b/crates/tc2/src/i18n/catalogo/mod.rs
index a904ea3c..b408c415 100644
--- a/crates/tc2/src/i18n/catalogo/mod.rs
+++ b/crates/tc2/src/i18n/catalogo/mod.rs
@@ -52,6 +52,7 @@ modulos!(
     seleccion,
     siguiente,
     tablero,
+    terminar,
     toma,
     verificacion,
 );
diff --git a/crates/tc2/src/i18n/catalogo/terminar.rs b/crates/tc2/src/i18n/catalogo/terminar.rs
new file mode 100644
index 00000000..c6c88118
--- /dev/null
+++ b/crates/tc2/src/i18n/catalogo/terminar.rs
@@ -0,0 +1,20 @@
+//! Mensajes de `tc2 finish` (F7-1).
+
+crate::i18n::textos! {
+    USO_FINISH {
+        es: "uso: finish [--json] TASK-NNN",
+        en: "usage: finish [--json] TASK-NNN",
+    }
+    CARRIL_NO_SOPORTADO {
+        es: "la rama {rama} de la tarea {id} no va contra develop: finish solo integra en develop por ahora (los lotes los integra lote y los hotfix llegan con F7)",
+        en: "branch {rama} of task {id} does not target develop: finish only merges into develop for now (batches are merged by lote and hotfixes come with F7)",
+    }
+    SIN_PR {
+        es: "la rama {rama} de la tarea {id} no tiene PR abierto ni esta integrada en develop: abrelo con tc2 review {id}",
+        en: "branch {rama} of task {id} has no open PR and is not merged into develop: open it with tc2 review {id}",
+    }
+    PUERTAS_SIN_ORIGEN {
+        es: "la configuracion de la base no da el origen de los checks de la puerta de {base} (plataforma y revisor_id): finish no mergea sin poder evaluarlos",
+        en: "the base configuration does not give the origin of the checks of the {base} gate (plataforma and revisor_id): finish does not merge without evaluating them",
+    }
+}
diff --git a/crates/tc2/src/lib.rs b/crates/tc2/src/lib.rs
index 229da702..da4ca203 100644
--- a/crates/tc2/src/lib.rs
+++ b/crates/tc2/src/lib.rs
@@ -71,6 +71,7 @@ pub mod solape;
 mod tabla_md;
 pub mod tablero;
 pub mod tarea;
+pub mod terminar;
 pub mod toma;
 pub mod transcripcion;
 pub mod verificacion;
@@ -199,6 +200,9 @@ where
         revision::NOMBRE => de_una_tarea(revision::NOMBRE, (json, idioma), |e| {
             orden_review(&resto, e)
         }),
+        terminar::NOMBRE => de_una_tarea(terminar::NOMBRE, (json, idioma), |e| {
+            con_plataforma(e, |r| terminar::orden(&resto, r))
+        }),
         auto::NOMBRE => de_una_tarea(auto::NOMBRE, (json, idioma), |e| orden_auto(&resto, e)),
         lote::NOMBRE if resto.iter().any(|a| a == lote::INFORME) => {
             orden_lote_informe(&resto, json, idioma)
diff --git a/crates/tc2/src/plataforma/puertas.rs b/crates/tc2/src/plataforma/puertas.rs
index 5fdf6fa5..c63a84f0 100644
--- a/crates/tc2/src/plataforma/puertas.rs
+++ b/crates/tc2/src/plataforma/puertas.rs
@@ -326,7 +326,10 @@ fn origenes_de(
 /// `base` (F7-1, TASK-054): los checks de la puerta de `base` en
 /// [`modelo`] con su origen fijo de [`origenes`]. Los de GitLab sin origen
 /// fijo (los del pipeline) no entran: los impone «Pipelines must succeed».
-/// Una base sin puerta en el modelo exige todos sus checks (falla cerrado).
+/// La puerta se busca por su objetivo (`refs/heads/<base>`), no por su
+/// nombre: una base sin puerta en el modelo (`release/1.0`, o una rama que
+/// se llame como una puerta sin checks, `tareas`) exige todos sus checks
+/// (falla cerrado).
 /// `exigir_impuestas` va vacio: lo impone la plataforma y lo comprueba
 /// `doctor`. Pura. `Err` con los checks que se quedan sin origen.
 pub fn modelo_de_base(
@@ -334,9 +337,10 @@ pub fn modelo_de_base(
     revisor_id: Option<u64>,
     base: &str,
 ) -> Result<super::ModeloPuertas, Vec<&'static str>> {
+    let objetivo = format!("refs/heads/{base}");
     let checks = modelo()
         .into_iter()
-        .find(|p| p.nombre == base)
+        .find(|p| matches!(&p.objetivo, Objetivo::Ramas(r) if r.contains(&objetivo)))
         .map_or_else(checks_del_modelo, |p| p.checks);
     let o = origenes_de(proveedor, revisor_id, &checks)?;
     Ok(super::ModeloPuertas {
@@ -545,6 +549,23 @@ mod tests {
         assert_eq!(otra, Ok(esperado.to_vec()));
     }
 
+    /// TASK-054b T7 (MEN-1 de 054a): la puerta se busca por su objetivo y
+    /// no por su nombre; una base que se llama como una puerta sin checks
+    /// exige los tres de `develop` (falla cerrado).
+    #[test]
+    fn modelo_de_base_por_objetivo_y_no_por_nombre() {
+        use super::super::Proveedor;
+        let esperado = vec![
+            ("verificacion".to_owned(), ID_ACTIONS),
+            ("revision-ia".to_owned(), 99),
+            ("carril".to_owned(), ID_ACTIONS),
+        ];
+        for base in ["develop", "tareas", "ramas-de-tarea", "tags-version"] {
+            let m = modelo_de_base(Proveedor::GitHub, Some(99), base).map(|m| m.checks);
+            assert_eq!(m, Ok(esperado.clone()), "base {base}");
+        }
+    }
+
     /// Con origenes, el ruleset lleva el `integration_id` de cada check y no
     /// la `_nota`: es el cuerpo que se envia.
     #[test]
diff --git a/crates/tc2/src/revision/mod.rs b/crates/tc2/src/revision/mod.rs
index d31df3f8..2e6f6f86 100644
--- a/crates/tc2/src/revision/mod.rs
+++ b/crates/tc2/src/revision/mod.rs
@@ -194,6 +194,35 @@ pub fn revision_ia(p: &dyn Plataforma, pr: u64, revisor_id: Option<u64>) -> &'st
     }
 }
 
+/// La rama de la tarea `t` y su base, si la orden `nombre` la admite: sin
+/// rama, `sin-rama`; base `main` (y `lote/*` si no `con_lote`),
+/// `carril-no-soportado` con `rama=` y el texto `carril` de la orden. Lo
+/// usan `review` y `finish`.
+pub(crate) fn rama_y_base(
+    t: &Tarea,
+    nombre: &str,
+    carril: &'static crate::i18n::Texto,
+    con_lote: bool,
+) -> Result<(String, String), Informe> {
+    let id = t.id.as_str();
+    let Some(rama) = t.rama.clone() else {
+        return Err(
+            Fallo::de_tarea("sin-rama", Mensaje::nuevo(&txt::SIN_RAMA), id).informe(nombre),
+        );
+    };
+    let base = t.base_en(&rama).to_owned();
+    if base == "main" || (!con_lote && base.starts_with(crate::tarea::PREFIJO_LOTE)) {
+        return Err(Fallo::de_tarea(
+            "carril-no-soportado",
+            Mensaje::nuevo(carril).con("rama", rama.as_str()),
+            id,
+        )
+        .informe(nombre)
+        .con("rama", rama.as_str()));
+    }
+    Ok((rama, base))
+}
+
 fn paso(e: &Entorno<'_>, id: &str) -> Result<Informe, Informe> {
     let (g, dir, ahora) = (e.base.git, e.base.dir, e.base.ahora);
     // 1. Lo de ahora del remoto: el estado y la rama.
@@ -208,21 +237,7 @@ fn paso(e: &Entorno<'_>, id: &str) -> Result<Informe, Informe> {
     }
     let (t, cuerpo) = estado::tarea_de(&vista, id).map_err(|f| f.informe(NOMBRE))?;
     // 3. La rama, contra `develop` (D3) o su lote (F4-7) y con su worktree.
-    let Some(rama) = t.rama.clone() else {
-        return Err(
-            Fallo::de_tarea("sin-rama", Mensaje::nuevo(&txt::SIN_RAMA), id).informe(NOMBRE),
-        );
-    };
-    let base = t.base_en(&rama).to_owned();
-    if base == "main" {
-        return Err(Fallo::de_tarea(
-            "carril-no-soportado",
-            Mensaje::nuevo(&txt::CARRIL_NO_SOPORTADO).con("rama", rama.as_str()),
-            id,
-        )
-        .informe(NOMBRE)
-        .con("rama", rama.as_str()));
-    }
+    let (rama, base) = rama_y_base(&t, NOMBRE, &txt::CARRIL_NO_SOPORTADO, true)?;
     let wt = principal.join(git::CARPETA_WORKTREES).join(id);
     let registrado = wt.exists()
         && git::worktrees(g, &principal, NOMBRE)?
@@ -552,4 +567,45 @@ mod tests {
              Abierto por `tc2 review TASK-048` con la identidad del agente (F6-2).\n"
         );
     }
+
+    /// TASK-054b T8: la guarda de rama y base de `review` y `finish`: sin
+    /// rama, `sin-rama`; `main`, `carril-no-soportado` con `rama=`; un lote
+    /// solo si la orden lo admite; `develop`, la rama y su base.
+    #[test]
+    fn rama_y_base_de_la_tarea() {
+        let txt = &txt::CARRIL_NO_SOPORTADO;
+        let mut t = Tarea::nueva("TASK-001", "Uno", "2026-12-01");
+        let motivo = |r: Result<(String, String), Informe>| {
+            r.err().and_then(|i| i.valor("motivo").map(str::to_owned))
+        };
+        assert_eq!(
+            motivo(rama_y_base(&t, NOMBRE, txt, true)).as_deref(),
+            Some("sin-rama")
+        );
+        t.rama = Some("hotfix/task-001-uno".to_owned());
+        let main = rama_y_base(&t, NOMBRE, txt, true).err();
+        assert_eq!(
+            main.as_ref().and_then(|i| i.valor("motivo")),
+            Some("carril-no-soportado")
+        );
+        assert_eq!(
+            main.as_ref().and_then(|i| i.valor("rama")),
+            Some("hotfix/task-001-uno")
+        );
+        t.rama = Some("feature/task-001-uno".to_owned());
+        t.base = Some("lote/uno".to_owned());
+        assert_eq!(
+            rama_y_base(&t, NOMBRE, txt, true),
+            Ok(("feature/task-001-uno".to_owned(), "lote/uno".to_owned()))
+        );
+        assert_eq!(
+            motivo(rama_y_base(&t, NOMBRE, txt, false)).as_deref(),
+            Some("carril-no-soportado")
+        );
+        t.base = None;
+        assert_eq!(
+            rama_y_base(&t, NOMBRE, txt, false),
+            Ok(("feature/task-001-uno".to_owned(), "develop".to_owned()))
+        );
+    }
 }
diff --git a/crates/tc2/src/terminar/mod.rs b/crates/tc2/src/terminar/mod.rs
new file mode 100644
index 00000000..32492a78
--- /dev/null
+++ b/crates/tc2/src/terminar/mod.rs
@@ -0,0 +1,167 @@
+//! `tc2 finish [--json] TASK-NNN` (F7-1, TASK-054): mergea en `develop` el
+//! PR de la rama de la tarea si sus puertas estan en verde, la pasa a
+//! `terminada`, quita su worktree y pone `develop` al dia.
+//!
+//! Une piezas que ya existen (las de `review` y `descartar`):
+//!
+//! 1. `fetch`, el estado y quien la lanza; [`Terminar`] en seco: sus
+//!    rechazos (de otra persona, no `en-revision`) salen sin conectar. Ya
+//!    `terminada`, salta al paso 5 (repetir converge a `sin-cambios`).
+//! 2. La rama y su base con la guarda de `review`
+//!    ([`revision::rama_y_base`]); `main` y `lote/*`,
+//!    `carril-no-soportado`. El modelo de la puerta de la base con su origen
+//!    de la configuracion ([`puertas::modelo_de_base`]); sin el,
+//!    `rechazada motivo=puertas-sin-origen` antes de conectar.
+//! 3. El PR abierto de la rama ([`Plataforma::prs_abiertos`] con la
+//!    persona). Sin PR y con la rama ya en `origin/<base>`, el merge ya esta
+//!    hecho (se sigue en el paso 4); si no, `rechazada motivo=sin-pr`. Con
+//!    PR, [`Plataforma::estado_puertas`] con la persona: solo `ok` sigue
+//!    (`rechazada` y `esperando` salen tal cual, sin escribir); despues
+//!    [`Plataforma::merge_pr`] con el `sha` evaluado.
+//! 4. `en-revision` -> `terminada` por el punto unico de escritura, con el
+//!    `ROADMAP.md` en el mismo commit.
+//! 5. El worktree de la tarea como en `descartar` (la rama se conserva) y
+//!    `develop` del principal al dia (`develop=`).
+//!
+//! Linea: `finish ok id=TASK-NNN rama=<r> [pr=<n>] worktree=<...>
+//! develop=<actualizado|al-dia|no-actualizado develop-motivo=<m>>`.
+
+use crate::ciclo::{self, Terminar};
+use crate::config;
+use crate::contrato::{Informe, Resultado};
+use crate::estado::{self, Fallo, Operacion, como_orden};
+use crate::git;
+use crate::i18n::Mensaje;
+use crate::i18n::catalogo::terminar as txt;
+use crate::plataforma::{Rol, puertas};
+use crate::revision;
+
+/// Nombre de la orden y de la operacion de la rama de estado.
+pub const NOMBRE: &str = ciclo::TERMINAR;
+
+/// Rama del principal que se pone al dia tras el merge.
+const DEVELOP: &str = "develop";
+
+/// `finish TASK-NNN` (sin `--json`, que quita `lib.rs`).
+pub fn orden(args: &[String], e: &revision::Entorno<'_>) -> Informe {
+    let uso = |motivo: &str| {
+        Informe::nuevo(NOMBRE, Resultado::Uso)
+            .con("motivo", motivo)
+            .diagnostico(&txt::USO_FINISH)
+    };
+    match args {
+        [id] if crate::tarea::id_valido(id) => terminar_en(e, id),
+        [_] => uso("id-invalido"),
+        [] => uso("sin-id"),
+        _ => uso("argumentos-de-mas"),
+    }
+}
+
+/// `finish` de la tarea `id` en el repo de `e`.
+pub fn terminar_en(e: &revision::Entorno<'_>, id: &str) -> Informe {
+    let i = match paso(e, id) {
+        Ok(i) | Err(i) => i,
+    };
+    como_orden(i, NOMBRE, "id", id)
+}
+
+fn paso(e: &revision::Entorno<'_>, id: &str) -> Result<Informe, Informe> {
+    let (g, dir) = (e.base.git, e.base.dir);
+    // 1. Lo de ahora del remoto y el cierre en seco.
+    let principal = git::traer(g, dir, NOMBRE)?;
+    let vista = estado::leer(g, dir)?;
+    let quien = (e.base.quien)()?;
+    let op = Terminar::nueva(id, &quien, e.base.ahora);
+    let cambios = op
+        .aplicar(&vista)
+        .map_err(|f| estado::con_dueno(f.informe(NOMBRE), op.dueno().login()))?;
+    // 2 y 3. Si falta terminarla, el merge (o el que ya estaba hecho).
+    let mut claves: Vec<(&str, String)> = Vec::new();
+    if !cambios.is_empty() {
+        let (t, _) = estado::tarea_de(&vista, id).map_err(|f| f.informe(NOMBRE))?;
+        let (rama, base) = revision::rama_y_base(&t, NOMBRE, &txt::CARRIL_NO_SOPORTADO, false)?;
+        let pr = integrar(e, &principal, id, (&rama, &base))?;
+        claves.push(("rama", rama));
+        if let Some(n) = pr {
+            claves.push(("pr", n.to_string()));
+        }
+    }
+    let con_claves = |mut i: Informe| {
+        for (k, v) in &claves {
+            i = i.con(k, v.as_str());
+        }
+        i
+    };
+    // 4. El estado, despues del merge.
+    let tr = crate::roadmap::transaccion_con_roadmap(g, dir, e.base.catalogo, &op);
+    if !matches!(tr.resultado, Resultado::Ok | Resultado::SinCambios) {
+        return Err(estado::con_dueno(con_claves(tr), op.dueno().login()));
+    }
+    // 5. El worktree (la rama sigue) y `develop` al dia.
+    let i = ciclo::con_worktree(con_claves(tr), g, &principal, dir, id);
+    let d = git::actualizar_principal(g, dir, DEVELOP);
+    Ok(match d.resultado {
+        Resultado::Ok => i.con("develop", "actualizado"),
+        Resultado::SinCambios => i.con("develop", "al-dia"),
+        _ => {
+            let motivo = d.valor("motivo").unwrap_or("error").to_owned();
+            i.con("develop", "no-actualizado")
+                .con("develop-motivo", motivo)
+        }
+    })
+}
+
+/// El merge del PR de `rama` contra `base` si sus puertas estan en verde:
+/// `Ok(Some(pr))` mergeado, `Ok(None)` si ya estaba en `origin/<base>` sin
+/// PR abierto; `Err` con el rechazo, la espera o el fallo, sin escribir.
+fn integrar(
+    e: &revision::Entorno<'_>,
+    principal: &std::path::Path,
+    id: &str,
+    (rama, base): (&str, &str),
+) -> Result<Option<u64>, Informe> {
+    let g = e.base.git;
+    let con_rama = |i: Informe| i.con("rama", rama);
+    let modelo = config::de_base(g, principal)
+        .ok()
+        .and_then(|c| c.plataforma)
+        .and_then(|p| puertas::modelo_de_base(p.proveedor, p.revisor_id, base).ok());
+    let Some(modelo) = modelo else {
+        return Err(con_rama(
+            Fallo::rechazada(
+                "puertas-sin-origen",
+                Mensaje::nuevo(&txt::PUERTAS_SIN_ORIGEN).con("base", base),
+            )
+            .informe(NOMBRE),
+        ));
+    };
+    let p = (e.conectar)().map_err(con_rama)?;
+    let abierto = p
+        .prs_abiertos(Rol::Persona)
+        .map_err(con_rama)?
+        .into_iter()
+        .find(|x| x.rama == rama);
+    let Some(abierto) = abierto else {
+        let (r, b) = (
+            format!("{}/{rama}", git::REMOTO),
+            format!("{}/{base}", git::REMOTO),
+        );
+        if git::es_ancestro(g, principal, NOMBRE, &r, &b).map_err(con_rama)? {
+            return Ok(None);
+        }
+        return Err(con_rama(
+            Fallo::de_tarea("sin-pr", Mensaje::nuevo(&txt::SIN_PR).con("rama", rama), id)
+                .informe(NOMBRE),
+        ));
+    };
+    let con_pr = |i: Informe| con_rama(i).con("pr", abierto.numero.to_string());
+    let puertas = p.estado_puertas(Rol::Persona, abierto.numero, &modelo);
+    if puertas.resultado != Resultado::Ok {
+        return Err(con_pr(puertas));
+    }
+    let m = p.merge_pr(abierto.numero, &abierto.sha);
+    if m.resultado != Resultado::Ok {
+        return Err(con_pr(m));
+    }
+    Ok(Some(abierto.numero))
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
tareas/{01-en-diseno => 02-en-curso}/TASK-054b/planificacion/brainstorm/peticion-plan-1.md | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-054b/planificacion/plan-final.md                 | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-054b/tarea.md                                    | 9 ++++++++-
 3 files changed, 8 insertions(+), 1 deletion(-)
````

## Tests del diff (3 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/comun/mod.rs" ":(literal)crates/tc2/tests/revision.rs" ":(literal)crates/tc2/tests/terminar.rs"
````

````
crates/tc2/tests/comun/mod.rs |   4 ++
 crates/tc2/tests/revision.rs  |   6 +--
 crates/tc2/tests/terminar.rs  | 323 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 3 files changed, 328 insertions(+), 5 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `dueno` (crates/tc2/src/ciclo/operacion.rs:227) ~ `Dueno` (crates/tc2/src/estado/dueno.rs:19), `dueno` (crates/tc2/src/plataforma/github.rs:377)
- `orden` (crates/tc2/src/terminar/mod.rs:46) ~ `orden` (crates/tc2/src/actualizar_cli.rs:138), `orden` (crates/tc2/src/auto/mod.rs:73), `orden` (crates/tc2/src/confianza/mod.rs:294) y 20 mas
- `paso` (crates/tc2/src/terminar/mod.rs:68) ~ `Paso` (crates/tc2/src/auto/fase.rs:44), `paso` (crates/tc2/src/auto/mod.rs:171), `paso` (crates/tc2/src/estado/montaje.rs:161) y 10 mas
- `integrar` (crates/tc2/src/terminar/mod.rs:117) ~ `integrar` (crates/tc2/src/lote/mod.rs:909)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `orden` (crates/tc2/src/terminar/mod.rs:46) ~ `orden` (crates/tc2/src/auto/mod.rs:73): 100 %
- `orden` (crates/tc2/src/terminar/mod.rs:46) ~ `orden` (crates/tc2/src/revision/mod.rs:88): 95 %
- `terminar_en` (crates/tc2/src/terminar/mod.rs:61) ~ `review_en` (crates/tc2/src/revision/mod.rs:103): 88 %

