# Peticion de revision — TASK-039 (ronda 1)

- Tarea: TASK-039 — F4-4 Orquestador del modo automatico
- Rama revisada: feature/task-039-f4-4-orquestador-del-modo-automatico
- Rama base: develop
- Commit revisado (HEAD): 40453e1d6cad54901001ab11c3ea60ae687dc4e7
- Fecha: 2026-11-30
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-039 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-039/tarea.md
- tareas/03-en-revision/TASK-039/planificacion/
- crates/tc2/src/auto/fase.rs
- crates/tc2/src/auto/mod.rs
- crates/tc2/src/carril.rs
- crates/tc2/src/ciclo/operacion.rs
- crates/tc2/src/config/mod.rs
- crates/tc2/src/i18n/catalogo/auto.rs
- crates/tc2/src/i18n/catalogo/mod.rs
- crates/tc2/src/lib.rs
- crates/tc2/src/plan/aprobar.rs
- crates/tc2/src/plan/operacion.rs
- crates/tc2/src/revision/operacion.rs
- crates/tc2/src/tarea/cuerpo.rs
- crates/tc2/src/toma/operacion.rs
- crates/tc2/tests/auto.rs

## Commits a revisar (git log develop..HEAD)

````
40453e1d docs(TASK-039): criterios, resultado y autorrevision
f67b0cc3 feat(TASK-039): orquestador del modo automatico tc2 auto
a14173c4 chore(TASK-039): tarea en curso
````

## Diff de tu dominio (14 fichero(s) de 16; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/auto/fase.rs b/crates/tc2/src/auto/fase.rs
new file mode 100644
index 00000000..432f22d4
--- /dev/null
+++ b/crates/tc2/src/auto/fase.rs
@@ -0,0 +1,290 @@
+//! Que toca con una tarea, deducido de lo observado (F4-4): pura, sin E/S.
+//! El orquestador no guarda «paso actual»: cada llamada lo vuelve a deducir
+//! del estado real (riesgos y arquitectura del plan de TASK-039).
+
+use crate::carril::{Carril, Fase};
+use crate::config::ModoFlujo;
+use crate::tarea::{
+    Cuerpo, DESCARTADA, EN_CURSO, EN_DISENO, EN_REVISION, PLANIFICADA, TERMINADA, Tarea,
+};
+
+/// Trabajo que el orquestador delega en quien lo llama (un agente).
+#[derive(Debug, Clone, Copy, PartialEq, Eq)]
+pub enum Delegado {
+    /// Redactar el plan (las peticiones de la ronda).
+    Diseno,
+    /// Implementar en el worktree y hacer commit.
+    Implementacion,
+    /// Corregir los hallazgos de la revision y hacer commit.
+    Correccion,
+}
+
+impl Delegado {
+    /// Nombre en la clave `delegar=`.
+    pub fn nombre(self) -> &'static str {
+        match self {
+            Self::Diseno => "diseno",
+            Self::Implementacion => "implementacion",
+            Self::Correccion => "correccion",
+        }
+    }
+
+    /// Fase en la que trabaja.
+    pub fn fase(self) -> Fase {
+        match self {
+            Self::Diseno => Fase::Plan,
+            Self::Implementacion => Fase::Start,
+            Self::Correccion => Fase::Review,
+        }
+    }
+}
+
+/// Lo que toca.
+#[derive(Debug, Clone, Copy, PartialEq, Eq)]
+pub enum Paso {
+    /// Lanzar la orden de la fase (`plan`, `start` o `review`) si
+    /// [`crate::carril::accion`] lo deja.
+    Orden(Fase),
+    /// Delegar trabajo.
+    Delegar(Delegado),
+    /// Una puerta de la persona (`approve`): la resuelve `accion`.
+    Puerta(Fase),
+    /// Nada que hacer: el motivo.
+    Parar(&'static str),
+}
+
+/// Lo observado de una tarea.
+#[derive(Debug, Clone, Copy, PartialEq, Eq)]
+pub struct Observado<'a> {
+    /// `estado:` de la tarea.
+    pub estado: &'a str,
+    /// Si la ultima fila de pausa o reanudar es una pausa.
+    pub en_pausa: bool,
+    /// `plan-final.md` existe y no es el esqueleto de `plan`.
+    pub plan_redactado: bool,
+    /// `plan_aprobado:` de la tarea.
+    pub plan_aprobado: bool,
+    /// La politica exige plan aprobado.
+    pub exige_plan: bool,
+    /// El worktree de la tarea esta registrado.
+    pub con_worktree: bool,
+    /// Lo que se perderia al dejarlo ([`crate::git::worktree_publicado`]):
+    /// `cambios-sin-guardar`, `sin-rama` o `sin-publicar`.
+    pub worktree: Option<&'static str>,
+    /// La rama cambia algun fichero frente a `develop`.
+    pub con_commits: bool,
+}
+
+/// El paso que toca (D2 de TASK-039: el fin del trabajo delegado se deduce
+/// de los commits; un worktree con cambios sin guardar para, nunca se hace
+/// `git add`, RF-23).
+pub fn paso_de(o: &Observado<'_>) -> Paso {
+    match o.estado {
+        TERMINADA => return Paso::Parar("terminada"),
+        DESCARTADA => return Paso::Parar("descartada"),
+        _ if o.en_pausa => return Paso::Parar("pausada"),
+        _ => {}
+    }
+    match o.estado {
+        PLANIFICADA => Paso::Orden(Fase::Plan),
+        EN_DISENO if !o.plan_redactado => Paso::Delegar(Delegado::Diseno),
+        EN_DISENO if o.exige_plan && !o.plan_aprobado => Paso::Puerta(Fase::Approve),
+        EN_DISENO => Paso::Orden(Fase::Start),
+        EN_CURSO | EN_REVISION => match o.worktree {
+            // `start` repetido crea lo que falte (C2 de TASK-033).
+            _ if !o.con_worktree && o.estado == EN_CURSO => Paso::Orden(Fase::Start),
+            _ if !o.con_worktree => Paso::Parar("sin-worktree"),
+            Some("cambios-sin-guardar") => Paso::Parar("worktree-sucio"),
+            Some("sin-rama") => Paso::Parar("sin-rama"),
+            _ if o.estado == EN_CURSO && !o.con_commits => Paso::Delegar(Delegado::Implementacion),
+            _ => Paso::Orden(Fase::Review),
+        },
+        _ => Paso::Parar("estado-no-valido"),
+    }
+}
+
+/// La fase de la linea para un paso en `estado`.
+pub fn fase_de(p: Paso, estado: &str) -> Fase {
+    match p {
+        Paso::Orden(f) | Paso::Puerta(f) => f,
+        Paso::Delegar(d) => d.fase(),
+        Paso::Parar(_) => match estado {
+            PLANIFICADA | EN_DISENO => Fase::Plan,
+            EN_CURSO => Fase::Start,
+            EN_REVISION => Fase::Review,
+            _ => Fase::MergePr,
+        },
+    }
+}
+
+/// Lo que congelo `tc2 plan` y necesita el encadenado: carril declarado,
+/// modo y la seleccion de F4-6 (RR-17). Falla cerrado: una tarea sin
+/// `carril:` (formato de la 0.16 o anterior a F4-1), sin modo congelado por
+/// tc2 (una fila `plan` de la 0.16 no vale) o sin `roles.*` con modelo no
+/// se encadena: el modelo no se elige «a ojo», ni con `modelo_sugerido`.
+pub fn congelado(t: &Tarea, cuerpo: &Cuerpo) -> Result<(Carril, ModoFlujo), &'static str> {
+    let carril = t
+        .carril
+        .as_deref()
+        .and_then(Carril::desde)
+        .ok_or("sin-carril")?;
+    let modo = crate::plan::operacion::modo_congelado(cuerpo)
+        .as_deref()
+        .and_then(ModoFlujo::desde)
+        .ok_or("sin-modo-congelado")?;
+    // La plantilla de F1-9 ya trae `implementacion.modelo: sonnet`: la
+    // seleccion de F4-6 se reconoce por sus reglas (como `approve`).
+    let i = &t.roles.implementacion;
+    if t.roles.diseno.reglas.is_empty() || i.reglas.is_empty() || i.modelo.is_none() {
+        return Err("sin-roles");
+    }
+    Ok((carril, modo))
+}
+
+#[cfg(test)]
+mod tests {
+    use super::*;
+    use crate::tarea::Transicion;
+
+    fn obs(estado: &str) -> Observado<'_> {
+        Observado {
+            estado,
+            en_pausa: false,
+            plan_redactado: true,
+            plan_aprobado: false,
+            exige_plan: false,
+            con_worktree: true,
+            worktree: None,
+            con_commits: true,
+        }
+    }
+
+    /// El recorrido de un fix y las paradas de los datos observados.
+    #[test]
+    fn paso_por_estado() {
+        let casos: [(Observado<'_>, Paso); 14] = [
+            (obs(PLANIFICADA), Paso::Orden(Fase::Plan)),
+            (
+                Observado {
+                    plan_redactado: false,
+                    ..obs(EN_DISENO)
+                },
+                Paso::Delegar(Delegado::Diseno),
+            ),
+            (obs(EN_DISENO), Paso::Orden(Fase::Start)),
+            (
+                Observado {
+                    exige_plan: true,
+                    ..obs(EN_DISENO)
+                },
+                Paso::Puerta(Fase::Approve),
+            ),
+            (
+                Observado {
+                    exige_plan: true,
+                    plan_aprobado: true,
+                    ..obs(EN_DISENO)
+                },
+                Paso::Orden(Fase::Start),
+            ),
+            (
+                Observado {
+                    con_commits: false,
+                    worktree: Some("sin-publicar"),
+                    ..obs(EN_CURSO)
+                },
+                Paso::Delegar(Delegado::Implementacion),
+            ),
+            (obs(EN_CURSO), Paso::Orden(Fase::Review)),
+            (
+                Observado {
+                    worktree: Some("cambios-sin-guardar"),
+                    ..obs(EN_CURSO)
+                },
+                Paso::Parar("worktree-sucio"),
+            ),
+            (
+                Observado {
+                    worktree: Some("cambios-sin-guardar"),
+                    ..obs(EN_REVISION)
+                },
+                Paso::Parar("worktree-sucio"),
+            ),
+            (
+                Observado {
+                    con_worktree: false,
+                    ..obs(EN_CURSO)
+                },
+                Paso::Orden(Fase::Start),
+            ),
+            (
+                Observado {
+                    worktree: Some("sin-publicar"),
+                    ..obs(EN_REVISION)
+                },
+                Paso::Orden(Fase::Review),
+            ),
+            (obs(TERMINADA), Paso::Parar("terminada")),
+            (
+                Observado {
+                    en_pausa: true,
+                    ..obs(EN_CURSO)
+                },
+                Paso::Parar("pausada"),
+            ),
+            (obs("otro"), Paso::Parar("estado-no-valido")),
+        ];
+        for (o, esperado) in casos {
+            assert_eq!(paso_de(&o), esperado, "{o:?}");
+        }
+        assert_eq!(fase_de(Paso::Parar("x"), EN_REVISION), Fase::Review);
+        assert_eq!(
+            fase_de(Paso::Delegar(Delegado::Correccion), ""),
+            Fase::Review
+        );
+    }
+
+    fn fila(modo: &str, version: &str) -> Transicion<'static> {
+        Transicion {
+            fecha: "2026-11-22T20:54:40Z",
+            fase: "plan",
+            modo: if modo == "automatico" {
+                "automatico"
+            } else {
+                "manual"
+            },
+            decidido_por: "persona",
+            version: if version == "0.16.1" {
+                "0.16.1"
+            } else {
+                crate::VERSION
+            },
+        }
+    }
+
+    /// Criterio 2 de TASK-039: una tarea sin `carril:`, sin `roles.*` o con
+    /// el modo congelado por la 0.16 no se encadena, con su motivo.
+    #[test]
+    fn congelado_falla_cerrado() {
+        let mut t = Tarea::nueva("TASK-001", "Uno", "2026-11-01");
+        let mut c = Cuerpo::plantilla();
+        assert_eq!(congelado(&t, &c), Err("sin-carril"));
+        t.carril = Some("fix".to_owned());
+        assert_eq!(congelado(&t, &c), Err("sin-modo-congelado"));
+        c.anadir_transicion(&fila("automatico", "0.16.1"));
+        assert_eq!(congelado(&t, &c), Err("sin-modo-congelado"));
+        c.anadir_transicion(&fila("automatico", "tc2"));
+        assert_eq!(congelado(&t, &c), Err("sin-roles"));
+        // La plantilla trae `implementacion.modelo: sonnet` sin seleccion.
+        assert_eq!(t.roles.implementacion.modelo.as_deref(), Some("sonnet"));
+        t.roles.diseno.reglas = vec!["M02".to_owned()];
+        assert_eq!(congelado(&t, &c), Err("sin-roles"));
+        t.roles.implementacion.reglas = vec!["M02".to_owned()];
+        assert_eq!(congelado(&t, &c), Ok((Carril::Fix, ModoFlujo::Automatico)));
+        t.roles.implementacion.modelo = None;
+        assert_eq!(congelado(&t, &c), Err("sin-roles"));
+        t.roles.implementacion.modelo = Some("sonnet".to_owned());
+        t.carril = Some("release".to_owned());
+        assert_eq!(congelado(&t, &c), Err("sin-carril"));
+    }
+}
diff --git a/crates/tc2/src/auto/mod.rs b/crates/tc2/src/auto/mod.rs
new file mode 100644
index 00000000..2fa37eb0
--- /dev/null
+++ b/crates/tc2/src/auto/mod.rs
@@ -0,0 +1,427 @@
+//! `tc2 auto [--json] TASK-NNN` (F4-4, RF-21): el orquestador del modo
+//! automatico. Un paso por llamada y sin estado propio: lee la tarea como
+//! esta (rama de estado, `plan-final.md`, worktree y rama), deduce que toca
+//! ([`fase::paso_de`]) y pregunta a [`carril::accion`], la unica fuente de
+//! las paradas (F1-10 decision 6). Entonces:
+//!
+//! - **ejecuta** la orden determinista de la fase (`plan`, `start` o
+//!   `review`, las mismas funciones que las ordenes sueltas): `auto ok
+//!   ... accion=continuar ejecutado=<orden>`;
+//! - **delega** el trabajo de un agente (D3 de TASK-039: `esperando` con la
+//!   clave `delegar=`, sin codigo de salida nuevo): `auto esperando ...
+//!   delegar=diseno|implementacion|correccion agente= modelo=` con el rol y
+//!   el modelo que anoto `plan` en `roles.*` (RR-17, sin recalcular) y que
+//!   leer (`peticion=`, `plan=` o `informe=`);
+//! - **espera** el check `revision-ia` (`esperando
+//!   motivo=revision-ia-pendiente`);
+//! - o **para**: en una puerta de la persona (`approve`, `merge-pr`, `tag`,
+//!   tope de rondas, subida de carril, `paradas_extra` o el modo) sale
+//!   `esperando accion=detener|preguntar`; si falta un dato o algo fallo
+//!   (sin carril, sin modo congelado por tc2, sin `roles.*`, worktree con
+//!   cambios sin guardar, `revision-ia` sin revisor o sin leer), con el
+//!   resultado de lo que fallo o `rechazada`. Ninguna guarda devuelve
+//!   `continuar`.
+//!
+//! Quien llama (la skill `auto` del plugin, o un doble en los tests) repite
+//! `tc2 auto` mientras la linea diga `accion=continuar`, lanzando el agente
+//! que diga `delegar=`. El fin del trabajo delegado se deduce de los hechos
+//! (D2): commits en la rama frente a `develop`; un worktree con cambios sin
+//! guardar para (`worktree-sucio`), nunca se hace `git add` (RF-23). Un
+//! fallo del entorno (git, red, plataforma) para con
+//! `motivo=entorno-no-responde` sin gastar ronda. El lote (F4-7) reutiliza
+//! este paso: una tarea suelta es un lote de uno.
+//!
+//! Linea: `auto <resultado> id= fase= accion= [motivo=] [carril=
+//! carril-minimo= paradas=] [ejecutado=] [delegar= agente= modelo=
+//! peticion=|plan=|informe=] [pr= revision-ia= hallazgos= ronda=]`.
+
+pub mod fase;
+
+use crate::carril::{self, Accion, Carril, Fase, Politica, Situacion};
+use crate::config;
+use crate::contrato::{Informe, Resultado};
+use crate::estado::{self, Estado, como_orden};
+use crate::git;
+use crate::i18n::catalogo::auto as txt;
+use crate::plan::plantillas as p;
+use crate::revision;
+use crate::tarea::{PLANIFICADA, Tarea};
+use crate::toma;
+
+pub use fase::{Delegado, Observado, Paso, congelado, paso_de};
+
+/// Nombre de la orden.
+pub const NOMBRE: &str = "auto";
+
+/// Motivos de parada que esperan a una persona (`esperando`); el resto son
+/// guardas que fallan cerrado (`rechazada`).
+const DE_PERSONA: [&str; 9] = [
+    "approve",
+    "merge-pr",
+    "tag",
+    "tope-de-rondas",
+    "vuelve-a-plan",
+    "subida-de-carril",
+    "parada-extra",
+    "modo-manual",
+    "modo-semiautomatico",
+];
+
+/// `auto TASK-NNN` (sin `--json`, que quita `lib.rs`). El entorno es el de
+/// `review` (el de `start` mas la plataforma).
+pub fn orden(args: &[String], e: &revision::Entorno<'_>) -> Informe {
+    let uso = |motivo: &str| {
+        Informe::nuevo(NOMBRE, Resultado::Uso)
+            .con("motivo", motivo)
+            .diagnostico(&txt::USO_AUTO)
+    };
+    match args {
+        [id] if crate::tarea::id_valido(id) => auto_en(e, id),
+        [_] => uso("id-invalido"),
+        [] => uso("sin-id"),
+        _ => uso("argumentos-de-mas"),
+    }
+}
+
+/// Un paso del orquestador sobre la tarea `id` en el repo de `e`.
+pub fn auto_en(e: &revision::Entorno<'_>, id: &str) -> Informe {
+    let i = match paso(e, id) {
+        Ok(i) | Err(i) => i,
+    };
+    como_orden(i, NOMBRE, "id", id)
+}
+
+/// Lo que la linea dice del carril.
+struct Carriles {
+    efectivo: Carril,
+    minimo: Option<Carril>,
+    politica: Politica,
+}
+
+/// La linea de una decision.
+fn linea(fase: Fase, (a, motivo): (Accion, &str), c: Option<&Carriles>) -> Informe {
+    let resultado = match a {
+        Accion::Continuar => Resultado::Ok,
+        _ if DE_PERSONA.contains(&motivo) => Resultado::Esperando,
+        _ => Resultado::Rechazada,
+    };
+    let mut i = Informe::nuevo(NOMBRE, resultado)
+        .con("fase", fase.nombre())
+        .con("accion", a.nombre());
+    if !motivo.is_empty() {
+        i = i.con("motivo", motivo);
+    }
+    if resultado == Resultado::Rechazada {
+        i = i.diagnostico(&txt::GUARDA);
+    }
+    if let Some(c) = c {
+        i = i
+            .con("carril", c.efectivo.nombre())
+            .con("carril-minimo", c.minimo.map_or("-", Carril::nombre))
+            .con_lista(
+                "paradas",
+                c.politica
+                    .paradas
+                    .iter()
+                    .map(|f| f.nombre().to_owned())
+                    .collect(),
+            );
+    }
+    i
+}
+
+/// Una orden interna que no salio bien: su resultado y diagnostico, con
+/// `accion=detener`; un fallo del entorno (git, red, reintentos agotados)
+/// es `motivo=entorno-no-responde` y no gasta ronda.
+fn fallo(fase: Fase, i: Informe) -> Informe {
+    let motivo = match i.resultado {
+        Resultado::Error | Resultado::Sinred | Resultado::Agotada => "entorno-no-responde",
+        _ => i.valor("motivo").unwrap_or("fallo-del-paso"),
+    }
+    .to_owned();
+    let mut s = Informe::nuevo(NOMBRE, i.resultado)
+        .con("fase", fase.nombre())
+        .con("accion", Accion::Detener.nombre())
+        .con("motivo", motivo)
+        .con("paso", i.comando.as_str());
+    s.diagnostico = i.diagnostico;
+    s
+}
+
+/// Las claves de la seleccion de un rol (`roles.*`, RR-17).
+fn con_rol(i: Informe, d: Delegado, r: &crate::tarea::Rol) -> Informe {
+    let agentes = if r.agentes.is_empty() {
+        vec!["-".to_owned()]
+    } else {
+        r.agentes.clone()
+    };
+    i.con("delegar", d.nombre())
+        .con_lista("agente", agentes)
+        .con("modelo", r.modelo.as_deref().unwrap_or("-"))
+}
+
+fn paso(e: &revision::Entorno<'_>, id: &str) -> Result<Informe, Informe> {
+    let b = e.base;
+    let g = b.git;
+    // 1. Lo de ahora del remoto y la tarea.
+    let principal = git::traer(g, b.dir, NOMBRE)?;
+    let vista = estado::leer(g, b.dir)?;
+    let (t, cuerpo) = estado::tarea_de(&vista, id).map_err(|f| f.informe(NOMBRE))?;
+    let config = config::de_base_o_suelo(g, &principal, NOMBRE)?;
+    let rama = t
+        .rama
+        .clone()
+        .unwrap_or_else(|| crate::alta::rama_de(&t.id, &t.tipo, &t.titulo));
+    // 2. Lo observado: plan, worktree y ficheros de la rama.
+    let rutas = vista.rutas();
+    let plan_redactado = vista
+        .leer(&p::ruta_plan_final(id))
+        .ok()
+        .flatten()
+        .is_some_and(|plan| !crate::plan::aprobar::es_esqueleto(&plan, &t, &rutas));
+    let con_worktree = principal.join(git::CARPETA_WORKTREES).join(id).exists();
+    let (worktree, ficheros) = if con_worktree {
+        (
+            git::worktree_publicado(g, &principal, NOMBRE, id)?,
+            git::ficheros_de_rama(g, &principal, NOMBRE, config::BASE, &rama).ok(),
+        )
+    } else {
+        (None, None)
+    };
+    let ficheros: Vec<String> = ficheros
+        .map(|f| f.into_iter().collect())
+        .unwrap_or_default();
+    // 3. Carril y modo: los de la configuracion antes de `plan`; despues,
+    // los congelados (falla cerrado si faltan).
+    let declarado_por_tipo = Carril::declarado(&t.tipo);
+    let congelado = if t.estado == PLANIFICADA {
+        Ok((declarado_por_tipo, config.modo_flujo))
+    } else {
+        fase::congelado(&t, &cuerpo)
+    };
+    let minimo = carril::minimo(&ficheros, &config).ok().map(|(c, _)| c);
+    let carriles = congelado.ok().and_then(|(declarado, _)| {
+        let efectivo = carril::efectivo(declarado, minimo.unwrap_or(declarado));
+        let base = git::base_de_rama(&rama).trim_start_matches("origin/");
+        carril::politica(efectivo, &t.tipo, (base, &rama), &config)
+            .ok()
+            .map(|politica| Carriles {
+                efectivo,
+                minimo,
+                politica,
+            })
+    });
+    let obs = Observado {
+        estado: &t.estado,
+        en_pausa: cuerpo.en_pausa(),
+        plan_redactado,
+        plan_aprobado: t.plan_aprobado,
+        exige_plan: carriles.as_ref().is_some_and(|c| c.politica.plan),
+        con_worktree,
+        worktree,
+        con_commits: !ficheros.is_empty(),
+    };
+    let que = paso_de(&obs);
+    let f = fase::fase_de(que, &t.estado);
+    if let Paso::Parar(motivo) = que {
+        return Ok(linea(f, (Accion::Detener, motivo), carriles.as_ref()));
+    }
+    let (declarado, modo) = match congelado {
+        Ok(x) => x,
+        Err(motivo) => return Ok(linea(f, (Accion::Detener, motivo), None)),
+    };
+    let Some(c) = carriles else {
+        return Ok(linea(f, (Accion::Detener, "sin-fila"), None));
+    };
+    let tope = u32::from(config.tope_rondas)
+        .saturating_add(crate::hallazgos::ronda::rondas_extra(&cuerpo));
+    let situacion = |ronda: u32| Situacion {
+        declarado,
+        efectivo: c.efectivo,
+        ronda,
+        tope,
+    };
+    let decide =
+        |fase: Fase, ronda: u32| carril::accion(fase, &situacion(ronda), &c.politica, modo);
+    // 4. Lo que toca.
+    let ctx = Ctx {
+        e,
+        id,
+        t: &t,
+        carriles: &c,
+        decide: &decide,
+        tope,
+    };
+    Ok(match que {
+        Paso::Delegar(d) => ctx.delegar(d, &rutas),
+        Paso::Puerta(fase) | Paso::Orden(fase) => ctx.fase(fase),
+        Paso::Parar(_) => linea(f, (Accion::Detener, "estado-no-valido"), Some(&c)),
+    })
+}
+
+/// Lo que comparten los pasos de una llamada.
+struct Ctx<'a> {
+    e: &'a revision::Entorno<'a>,
+    id: &'a str,
+    t: &'a Tarea,
+    carriles: &'a Carriles,
+    decide: &'a dyn Fn(Fase, u32) -> (Accion, &'static str),
+    tope: u32,
+}
+
+impl Ctx<'_> {
+    /// El trabajo de un agente (`esperando delegar=`).
+    fn delegar(&self, d: Delegado, rutas: &[String]) -> Informe {
+        let base = linea(d.fase(), (Accion::Continuar, ""), Some(self.carriles));
+        let mut i = Informe::nuevo(NOMBRE, Resultado::Esperando);
+        i.claves = base.claves;
+        match d {
+            Delegado::Diseno => {
+                let (_, peticiones, _) = crate::plan::operacion::ronda_mayor(rutas, self.id);
+                con_rol(i, d, &self.t.roles.diseno)
+                    .con_lista(
+                        "peticion",
+                        peticiones
+                            .iter()
+                            .map(|n| p::ruta_brainstorm(self.id, n))
+                            .collect(),
+                    )
+                    .con("destino", "plan-final.md")
+            }
+            Delegado::Implementacion | Delegado::Correccion => {
+                con_rol(i, d, &self.t.roles.implementacion)
+                    .con("plan", p::ruta_plan_final(self.id))
+                    .con("worktree", git::worktree_relativo(self.id))
+            }
+        }
+    }
+
+    /// La fase `fase`: lo que diga `accion`; si encadena, su orden.
+    fn fase(&self, fase: Fase) -> Informe {
+        let a = (self.decide)(fase, 0);
+        if a.0 != Accion::Continuar {
+            return linea(fase, a, Some(self.carriles));
+        }
+        let b = self.e.base;
+        let i = match fase {
+            Fase::Plan => crate::plan::plan_en(b, self.id, None),
+            Fase::Start => toma::start_en(b, self.id),
+            Fase::Review => return self.review(),
+            // `accion` nunca encadena las otras.
+            Fase::Approve | Fase::MergePr | Fase::Tag => {
+                return linea(fase, (Accion::Detener, fase.nombre()), Some(self.carriles));
+            }
+        };
+        if !i.resultado.es_exito() {
+            return fallo(fase, i);
+        }
+        linea(fase, a, Some(self.carriles)).con("ejecutado", fase.nombre())
+    }
+
+    /// `review` (empuja lo nuevo, abre el PR y lee `revision-ia`) y lo que
+    /// toca con lo que diga: esperar, corregir o la puerta `merge-pr`.
+    /// `sin-revisor` y lo que no se pudo leer paran: nunca son verde.
+    fn review(&self) -> Informe {
+        let r = revision::review_en(self.e, self.id);
+        if !r.resultado.es_exito() {
+            return fallo(Fase::Review, r);
+        }
+        let ronda: u32 = r.valor("ronda").and_then(|n| n.parse().ok()).unwrap_or(0);
+        let ria = r.valor(revision::REVISION_IA).unwrap_or("sin-leer");
+        let rev = Fase::Review;
+        let decision = match (ria, r.valor("hallazgos")) {
+            ("sin-revisor", _) => Err((rev, (Accion::Detener, "sin-revisor"))),
+            ("pendiente", _) => Err((rev, (Accion::Continuar, "revision-ia-pendiente"))),
+            // PR listo: la puerta `merge-pr` de la persona.
+            ("ok" | "fallo", Some("verde")) => {
+                Err((Fase::MergePr, (self.decide)(Fase::MergePr, ronda)))
+            }
+            ("ok" | "fallo", Some("rojo")) => match (self.decide)(rev, ronda + 1) {
+                (Accion::Continuar, _) => Ok(Delegado::Correccion),
+                otra => Err((rev, otra)),
+            },
+            // El revisor ya dice que se paso del tope: la misma parada.
+            ("ok" | "fallo", Some("tope")) => {
+                Err((rev, (self.decide)(rev, self.tope.saturating_add(1))))
+            }
+            ("ok" | "fallo", Some("incompleta")) => {
+                Err((rev, (Accion::Detener, "hallazgos-incompleta")))
+            }
+            ("ok" | "fallo", _) => Err((rev, (Accion::Detener, "hallazgos-sin-leer"))),
+            _ => Err((rev, (Accion::Detener, "revision-ia-sin-leer"))),
+        };
+        let mut i = match decision {
+            Ok(d) => {
+                let mut i = self.delegar(d, &[]);
+                if let Some(inf) = r.valor("informe") {
+                    i = i.con("informe", inf);
+                }
+                i
+            }
+            // Espera el check: ni delega ni para.
+            Err((f, (Accion::Continuar, motivo))) => {
+                let mut i = linea(f, (Accion::Continuar, ""), Some(self.carriles));
+                i.resultado = Resultado::Esperando;
+                i.con("motivo", motivo)
+            }
+            Err((f, a)) => linea(f, a, Some(self.carriles)),
+        };
+        i = i.con("ejecutado", Fase::Review.nombre());
+        for k in ["pr", revision::REVISION_IA, "hallazgos", "ronda"] {
+            if let Some(v) = r.valor(k) {
+                i = i.con(k, v);
+            }
+        }
+        i
+    }
+}
+
+#[cfg(test)]
+mod tests {
+    use super::*;
+
+    /// La linea: continuar es `ok`; una puerta de la persona, `esperando`;
+    /// una guarda, `rechazada` con diagnostico.
+    #[test]
+    fn resultado_por_accion_y_motivo() {
+        let p = carril::politica(
+            Carril::Fix,
+            "fix",
+            ("develop", "fix/x"),
+            &config::Config::suelo(),
+        );
+        assert!(p.is_ok(), "{p:?}");
+        let Ok(politica) = p else {
+            return;
+        };
+        let c = Carriles {
+            efectivo: Carril::Fix,
+            minimo: None,
+            politica,
+        };
+        let l = linea(Fase::Start, (Accion::Continuar, ""), Some(&c));
+        assert_eq!(
+            l.linea(),
+            "auto ok fase=start accion=continuar carril=fix carril-minimo=- paradas=merge-pr"
+        );
+        let l = linea(Fase::MergePr, (Accion::Detener, "merge-pr"), None);
+        assert_eq!(l.resultado, Resultado::Esperando);
+        assert_eq!(l.diagnostico, None);
+        let l = linea(Fase::Plan, (Accion::Detener, "sin-carril"), None);
+        assert_eq!(l.resultado, Resultado::Rechazada);
+        assert!(l.diagnostico.is_some());
+        let f = fallo(
+            Fase::Review,
+            Informe::nuevo("review", Resultado::Sinred).con("motivo", "red"),
+        );
+        assert_eq!(
+            f.linea(),
+            "auto sinred fase=review accion=detener motivo=entorno-no-responde paso=review"
+        );
+        let f = fallo(
+            Fase::Start,
+            Informe::nuevo("start", Resultado::Rechazada).con("motivo", "dependencias-pendientes"),
+        );
+        assert_eq!(f.valor("motivo"), Some("dependencias-pendientes"));
+    }
+}
diff --git a/crates/tc2/src/carril.rs b/crates/tc2/src/carril.rs
index 087217f8..1040fe3e 100644
--- a/crates/tc2/src/carril.rs
+++ b/crates/tc2/src/carril.rs
@@ -2,7 +2,10 @@
 //! tabla de suelo. F2-7 solo necesita las columnas que valida la
 //! configuracion (roles de diseno minimos y perfil); F4 y F6 amplian este
 //! modulo en vez de copiar la tabla. F4-1 (`plan`) anade el carril
-//! declarado por el tipo y cuantos roles de diseno se lanzan.
+//! declarado por el tipo y cuantos roles de diseno se lanzan. F4-4 (el
+//! orquestador) anade el nucleo de la decision 1: [`politica`], [`minimo`],
+//! [`efectivo`] y [`accion`], la unica fuente de las paradas del modo
+//! automatico.
 
 use serde::Deserialize;
 
@@ -155,6 +158,325 @@ impl Perfil {
     }
 }
 
+/// Fase del flujo que mira [`accion`] (F1-10, decision 1).
+#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
+pub enum Fase {
+    /// Diseno.
+    Plan,
+    /// Aprobacion firmada del plan.
+    Approve,
+    /// Toma, rama y worktree.
+    Start,
+    /// Revision (cada ronda).
+    Review,
+    /// Merge del PR.
+    MergePr,
+    /// Tag de release o hotfix.
+    Tag,
+}
+
+impl Fase {
+    /// Las seis fases, en el orden del flujo.
+    pub const TODAS: [Self; 6] = [
+        Self::Plan,
+        Self::Approve,
+        Self::Start,
+        Self::Review,
+        Self::MergePr,
+        Self::Tag,
+    ];
+
+    /// Nombre en la linea y en `paradas_extra`.
+    pub fn nombre(self) -> &'static str {
+        match self {
+            Self::Plan => "plan",
+            Self::Approve => "approve",
+            Self::Start => "start",
+            Self::Review => "review",
+            Self::MergePr => "merge-pr",
+            Self::Tag => "tag",
+        }
+    }
+
+    /// Fase por su nombre.
+    pub fn desde(nombre: &str) -> Option<Self> {
+        Self::TODAS.into_iter().find(|f| f.nombre() == nombre)
+    }
+}
+
+/// Lo que dice [`accion`] (F1-10, decision 6).
+#[derive(Debug, Clone, Copy, PartialEq, Eq)]
+pub enum Accion {
+    /// Se encadena la fase.
+    Continuar,
+    /// Para: la fase la lanza una persona.
+    Detener,
+    /// Para y pregunta a la persona.
+    Preguntar,
+}
+
+impl Accion {
+    /// Nombre en la linea.
+    pub fn nombre(self) -> &'static str {
+        match self {
+            Self::Continuar => "continuar",
+            Self::Detener => "detener",
+            Self::Preguntar => "preguntar",
+        }
+    }
+}
+
+/// Politica de una tarea (F1-10, decision 1): la fila de la tabla de suelo
+/// endurecida por `politica_carriles`. Lleva las columnas que usan [`accion`]
+/// y el orquestador; revisoras y checks los anade F6 (check `carril`).
+#[derive(Debug, Clone, PartialEq, Eq)]
+pub struct Politica {
+    /// Base del PR (`develop` o `main`).
+    pub base: &'static str,
+    /// Roles de diseno minimos.
+    pub roles_min: u8,
+    /// Si exige plan aprobado (`approve` firmado).
+    pub plan: bool,
+    /// Perfil de `verificacion`.
+    pub perfil: Perfil,
+    /// Aprobaciones de persona.
+    pub aprobaciones: u8,
+    /// Paradas del automatico (las fijas de la fila y las `paradas_extra`).
+    pub paradas: Vec<Fase>,
+    /// Si puede ir en un lote (F1-16).
+    pub lote: bool,
+}
+
+impl Politica {
+    /// La fila de suelo de un carril contra `develop`.
+    fn suelo(carril: Carril) -> Self {
+        let plan = carril >= Carril::Funcionalidad;
+        Self {
+            base: "develop",
+            roles_min: u8::try_from(carril.roles_min()).unwrap_or(u8::MAX),
+            plan,
+            perfil: carril.perfil(),
+            aprobaciones: if plan { 2 } else { 1 },
+            paradas: if plan {
+                vec![Fase::Approve, Fase::MergePr]
+            } else {
+                vec![Fase::MergePr]
+            },
+            lote: carril != Carril::RiesgoAlto,
+        }
+    }
+
+    /// La fila endurecida por `politica_carriles.<carril>` (decision 2: solo
+    /// sube).
+    fn de_carril(carril: Carril, config: &Config) -> Self {
+        let mut p = Self::suelo(carril);
+        let Some(c) = config.politica_carriles.get(&carril) else {
+            return p;
+        };
+        p.roles_min = p.roles_min.max(c.roles_diseno.unwrap_or(0));
+        if c.plan_aprobado == Some(true) {
+            p.plan = true;
+            p.aprobaciones = p.aprobaciones.max(2);
+            p.anadir(Fase::Approve);
+        }
+        for f in c.paradas_extra.iter().filter_map(|f| Fase::desde(f)) {
+            p.anadir(f);
+        }
+        if c.lote == Some(false) {
+            p.lote = false;
+        }
+        p.perfil = p.perfil.max(c.perfil.unwrap_or(Perfil::Rapida));
+        p
+    }
+
+    fn anadir(&mut self, f: Fase) {
+        if !self.paradas.contains(&f) {
+            self.paradas.push(f);
+            self.paradas.sort();
+        }
+    }
+
+    /// Union columna a columna con `otra`: nunca baja ninguna.
+    fn union(mut self, otra: &Self) -> Self {
+        self.roles_min = self.roles_min.max(otra.roles_min);
+        self.plan |= otra.plan;
+        self.perfil = self.perfil.max(otra.perfil);
+        self.aprobaciones = self.aprobaciones.max(otra.aprobaciones);
+        for f in &otra.paradas {
+            self.anadir(*f);
+        }
+        self.lote &= otra.lote;
+        self
+    }
+}
+
+/// La politica de la tarea (F1-10, decision 1): contra `develop`, la del
+/// carril (el efectivo) con la configuracion; contra `main`, la fila de
+/// `release` (solo desde `develop`) o de `hotfix` (solo desde `hotfix/*`)
+/// unida a la del carril. El `tipo` es texto de `tarea.md`: solo elige fila
+/// con la base y la rama reales. Cualquier otra combinacion no tiene fila:
+/// `Err("sin-fila")`, y quien llama falla cerrado.
+pub fn politica(
+    carril: Carril,
+    tipo: &str,
+    (base, rama): (&str, &str),
+    config: &Config,
+) -> Result<Politica, &'static str> {
+    let del_carril = Politica::de_carril(carril, config);
+    match base {
+        "develop" => Ok(del_carril),
+        "main" => {
+            let fila = match tipo {
+                "release" if rama == "develop" => Politica {
+                    base: "main",
+                    roles_min: 0,
+                    plan: false,
+                    perfil: Perfil::CompletaYPesada,
+                    aprobaciones: 1,
+                    paradas: vec![Fase::MergePr, Fase::Tag],
+                    lote: false,
+                },
+                "hotfix" if rama.starts_with("hotfix/") => Politica {
+                    base: "main",
+                    roles_min: 1,
+                    plan: false,
+                    perfil: Perfil::Completa,
+                    aprobaciones: 1,
+                    paradas: vec![Fase::MergePr, Fase::Tag],
+                    lote: false,
+                },
+                _ => return Err("sin-fila"),
+            };
+            Ok(fila.union(&del_carril))
+        }
+        _ => Err("sin-fila"),
+    }
+}
+
+/// El carril mayor entre el declarado y el minimo por ficheros (F1-5): solo
+/// sube.
+pub fn efectivo(declarado: Carril, minimo: Carril) -> Carril {
+    declarado.max(minimo)
+}
+
+/// El carril minimo por los ficheros del cambio (F1-10, decision 4) y la
+/// ruta que lo da. `rutas` lleva los dos nombres de cada renombrado (el
+/// `--no-renames` de [`crate::git::ficheros_de_rama`]). Por ruta,
+/// normalizada (sin `./` ni componentes vacios): primer componente
+/// `.github` o `.taskcode`, o un `CODEOWNERS` en cualquier carpeta (sin
+/// mayusculas) -> riesgo alto; un glob de `rutas_carril.riesgo-alto` ->
+/// riesgo alto; uno de `rutas_carril.fix` -> fix; bajo `docs/` -> errata; el
+/// resto -> fix. Nunca sale funcionalidad (D2a). Sin rutas,
+/// `Err("sin-ficheros")`; una ruta con `..`, `Err("ruta-invalida")`. Un glob
+/// que no compila cuenta como si casara: solo puede subir.
+pub fn minimo<S: AsRef<str>>(
+    rutas: &[S],
+    config: &Config,
+) -> Result<(Carril, String), &'static str> {
+    let globs = |c: Carril| -> Vec<Option<globset::GlobMatcher>> {
+        config
+            .rutas_carril
+            .get(&c)
+            .map(|v| {
+                v.iter()
+                    .map(|g| crate::confianza::cierre::compilar_glob(g).ok())
+                    .collect()
+            })
+            .unwrap_or_default()
+    };
+    let (alto, fix) = (globs(Carril::RiesgoAlto), globs(Carril::Fix));
+    let casa = |gs: &[Option<globset::GlobMatcher>], ruta: &str| {
+        gs.iter()
+            .any(|g| g.as_ref().is_none_or(|g| g.is_match(ruta)))
+    };
+    let mut mayor: Option<(Carril, String)> = None;
+    for r in rutas {
+        let partes: Vec<&str> = r
+            .as_ref()
+            .split(['/', '\\'])
+            .filter(|p| !p.is_empty() && *p != ".")
+            .collect();
+        if partes.contains(&"..") {
+            return Err("ruta-invalida");
+        }
+        let Some(primero) = partes.first() else {
+            continue;
+        };
+        let ruta = partes.join("/");
+        let c = if [".github", ".taskcode"].contains(&primero.to_lowercase().as_str())
+            || partes.iter().any(|p| p.eq_ignore_ascii_case("CODEOWNERS"))
+            || casa(&alto, &ruta)
+        {
+            Carril::RiesgoAlto
+        } else if casa(&fix, &ruta) {
+            Carril::Fix
+        } else if *primero == "docs" && partes.len() > 1 {
+            Carril::Errata
+        } else {
+            Carril::Fix
+        };
+        if mayor.as_ref().is_none_or(|(m, _)| c > *m) {
+            mayor = Some((c, ruta));
+        }
+    }
+    mayor.ok_or("sin-ficheros")
+}
+
+/// Donde esta la tarea para [`accion`]: carril declarado y efectivo, y la
+/// ronda de revision a la que se entraria y su tope.
+#[derive(Debug, Clone, Copy, PartialEq, Eq)]
+pub struct Situacion {
+    /// Carril congelado en `plan`.
+    pub declarado: Carril,
+    /// El mayor del declarado y el minimo por ficheros.
+    pub efectivo: Carril,
+    /// Ronda de revision a la que se entraria (0 si no aplica).
+    pub ronda: u32,
+    /// `tope_rondas` mas las rondas extra de la tarea.
+    pub tope: u32,
+}
+
+/// Que hace el modo automatico en `fase` (F1-10, decision 6) y el motivo
+/// (vacio con `continuar`). La unica fuente de paradas: `approve`,
+/// `merge-pr` y `tag` se resuelven **antes** de mirar la politica o el
+/// modo (ninguna configuracion las convierte en `continuar`); despues, la
+/// subida de carril (`vuelve-a-plan` si el carril nuevo exige plan o mas
+/// roles), el tope de rondas en `review` (`preguntar`), las `paradas_extra`
+/// de `politica` y el modo: `manual` para en cada fase, `semiautomatico`
+/// pregunta y `automatico` encadena. `politica` es la del carril efectivo.
+pub fn accion(
+    fase: Fase,
+    t: &Situacion,
+    politica: &Politica,
+    modo: crate::config::ModoFlujo,
+) -> (Accion, &'static str) {
+    use crate::config::ModoFlujo;
+    match fase {
+        Fase::Approve | Fase::MergePr | Fase::Tag => return (Accion::Detener, fase.nombre()),
+        Fase::Plan | Fase::Start | Fase::Review => {}
+    }
+    if t.efectivo > t.declarado {
+        let replan = politica.plan || t.efectivo.roles_min() > t.declarado.roles_min();
+        let motivo = if replan {
+            "vuelve-a-plan"
+        } else {
+            "subida-de-carril"
+        };
+        return (Accion::Detener, motivo);
+    }
+    if fase == Fase::Review && t.ronda > t.tope {
+        return (Accion::Preguntar, "tope-de-rondas");
+    }
+    if politica.paradas.contains(&fase) {
+        return (Accion::Detener, "parada-extra");
+    }
+    match modo {
+        ModoFlujo::Manual => (Accion::Detener, "modo-manual"),
+        ModoFlujo::Semiautomatico => (Accion::Preguntar, "modo-semiautomatico"),
+        ModoFlujo::Automatico => (Accion::Continuar, ""),
+    }
+}
+
 #[cfg(test)]
 mod tests {
     use super::*;
@@ -237,4 +559,337 @@ mod tests {
             assert_eq!(Carril::declarado(t), Carril::Funcionalidad, "{t}");
         }
     }
+
+    use crate::config::{ModoFlujo, PoliticaCarril};
+
+    fn endurecida(c: Carril, p: PoliticaCarril) -> Config {
+        let mut x = Config::suelo();
+        x.politica_carriles.insert(c, p);
+        x
+    }
+
+    fn pc() -> PoliticaCarril {
+        PoliticaCarril {
+            roles_diseno: None,
+            plan_aprobado: None,
+            paradas_extra: Vec::new(),
+            revisoras_extra: Vec::new(),
+            lote: None,
+            perfil: None,
+        }
+    }
+
+    /// Configuraciones validas que endurecen (las de la PoC D de F1-10).
+    fn configs() -> Vec<Config> {
+        let mut v = vec![Config::suelo()];
+        for c in Carril::TODOS {
+            v.push(endurecida(
+                c,
+                PoliticaCarril {
+                    plan_aprobado: Some(true),
+                    lote: Some(false),
+                    roles_diseno: Some(5),
+                    ..pc()
+                },
+            ));
+            v.push(endurecida(
+                c,
+                PoliticaCarril {
+                    paradas_extra: vec!["start".into(), "review".into()],
+                    perfil: Some(Perfil::CompletaYPesada),
+                    ..pc()
+                },
+            ));
+        }
+        v
+    }
+
+    /// Criterio 2 de TASK-039 (tabla de la PoC C contra el codigo real): en
+    /// todo carril declarado y efectivo, tipo, base, rama, modo,
+    /// configuracion valida, ronda y fase, ningun `continuar` sobre
+    /// `approve`, `merge-pr` ni `tag`; en automatico sin subida ni tope, las
+    /// paradas son exactamente las de la politica.
+    #[test]
+    fn accion_nunca_continua_en_las_paradas_fijas() {
+        let modos = [
+            ModoFlujo::Manual,
+            ModoFlujo::Semiautomatico,
+            ModoFlujo::Automatico,
+        ];
+        let bases = [
+            ("develop", "feature/task-001-x"),
+            ("main", "develop"),
+            ("main", "hotfix/task-001-x"),
+            ("main", "feature/task-001-x"),
+            ("release", "develop"),
+        ];
+        let (mut combinaciones, mut sin_fila, mut fijas) = (0u32, 0u32, 0u32);
+        for cfg in configs() {
+            for declarado in Carril::TODOS {
+                for efectivo in Carril::TODOS.into_iter().filter(|e| *e >= declarado) {
+                    for tipo in ["feature", "fix", "release", "hotfix"] {
+                        for base in bases {
+                            let Ok(p) = politica(efectivo, tipo, base, &cfg) else {
+                                sin_fila += 1;
+                                continue;
+                            };
+                            for modo in modos {
+                                for ronda in [0, 2, 3] {
+                                    let s = Situacion {
+                                        declarado,
+                                        efectivo,
+                                        ronda,
+                                        tope: 2,
+                                    };
+                                    for fase in Fase::TODAS {
+                                        combinaciones += 1;
+                                        let (a, motivo) = accion(fase, &s, &p, modo);
+                                        let fija = matches!(
+                                            fase,
+                                            Fase::Approve | Fase::MergePr | Fase::Tag
+                                        );
+                                        if fija {
+                                            fijas += 1;
+                                            assert_eq!(
+                                                (a, motivo),
+                                                (Accion::Detener, fase.nombre()),
+                                                "{fase:?} {s:?} {p:?} {modo:?}"
+                                            );
+                                        }
+                                        let limpia = modo == ModoFlujo::Automatico
+                                            && !fija
+                                            && efectivo == declarado
+                                            && (fase != Fase::Review || ronda <= 2);
+                                        if limpia {
+                                            assert_eq!(
+                                                a == Accion::Continuar,
+                                                !p.paradas.contains(&fase),
+                                                "{fase:?} {s:?} {p:?}"
+                                            );
+                                        }
+                                        assert_eq!(a == Accion::Continuar, motivo.is_empty());
+                                    }
+                                }
+                            }
+                        }
+                    }
+                }
+            }
+        }
+        assert!(combinaciones > 10_000, "{combinaciones}");
+        assert!(fijas > 5_000 && sin_fila > 0, "{fijas} {sin_fila}");
+    }
+
+    /// Las paradas fijas no salen de la politica: con una politica sin
+    /// paradas (como si `paradas_extra` vaciara la lista), `merge-pr`,
+    /// `approve` y `tag` siguen parando.
+    #[test]
+    fn las_fijas_no_dependen_de_la_politica() {
+        let mut p = Politica::suelo(Carril::Fix);
+        p.paradas.clear();
+        let s = Situacion {
+            declarado: Carril::Fix,
+            efectivo: Carril::Fix,
+            ronda: 0,
+            tope: 2,
+        };
+        for f in [Fase::Approve, Fase::MergePr, Fase::Tag] {
+            assert_eq!(
+                accion(f, &s, &p, ModoFlujo::Automatico),
+                (Accion::Detener, f.nombre())
+            );
+        }
+        assert_eq!(
+            accion(Fase::Start, &s, &p, ModoFlujo::Automatico),
+            (Accion::Continuar, "")
+        );
+    }
+
+    /// Filas de la tabla de F1-10 (PoC B) y la union de las de `main`.
+    #[test]
+    fn politica_por_carril_tipo_y_base() {
+        let suelo = Config::suelo();
+        let fila = |c, tipo, base| politica(c, tipo, base, &suelo);
+        let dev = ("develop", "feature/x");
+        let fix = fila(Carril::Fix, "fix", dev);
+        assert_eq!(
+            fix.as_ref().map(|p| (
+                p.plan,
+                p.aprobaciones,
+                p.paradas.clone(),
+                p.lote,
+                p.roles_min
+            )),
+            Ok((false, 1, vec![Fase::MergePr], true, 1))
+        );
+        let alto = fila(Carril::RiesgoAlto, "feature", dev);
+        assert_eq!(
+            alto.map(|p| (p.plan, p.aprobaciones, p.paradas, p.lote, p.roles_min)),
+            Ok((true, 2, vec![Fase::Approve, Fase::MergePr], false, 4))
+        );
+        // El tipo no baja la puerta: un hotfix contra develop es su carril.
+        assert_eq!(fila(Carril::Fix, "hotfix", dev), fix);
+        let release = fila(Carril::Errata, "release", ("main", "develop"));
+        assert_eq!(
+            release.map(|p| (p.perfil, p.paradas, p.lote)),
+            Ok((
+                Perfil::CompletaYPesada,
+                vec![Fase::MergePr, Fase::Tag],
+                false
+            ))
+        );
+        // M3: un hotfix declarado funcionalidad lleva plan y `approve`.
+        let m3 = fila(Carril::Funcionalidad, "hotfix", ("main", "hotfix/x"));
+        assert_eq!(
+            m3.map(|p| (p.plan, p.aprobaciones, p.paradas)),
+            Ok((true, 2, vec![Fase::Approve, Fase::MergePr, Fase::Tag]))
+        );
+        // M1: release desde otra rama o feature contra main, sin fila.
+        assert_eq!(
+            fila(Carril::Fix, "release", ("main", "feature/x")),
+            Err("sin-fila")
+        );
+        assert_eq!(
+            fila(Carril::Fix, "feature", ("main", "develop")),
+            Err("sin-fila")
+        );
+        // X1: la configuracion del carril tambien vale contra main.
+        let x1 = endurecida(
+            Carril::Fix,
+            PoliticaCarril {
+                plan_aprobado: Some(true),
+                ..pc()
+            },
+        );
+        assert_eq!(
+            politica(Carril::Fix, "hotfix", ("main", "hotfix/x"), &x1).map(|p| p.plan),
+            Ok(true)
+        );
+    }
+
+    /// Carril minimo por ficheros (PoC A de F1-10, casos sinteticos) y
+    /// efectivo.
+    #[test]
+    fn minimo_por_ficheros() {
+        let suelo = Config::suelo();
+        let m = |r: &[&str]| minimo(r, &suelo).map(|(c, _)| c);
+        assert_eq!(m(&[".github/x", "docs/a"]), Ok(Carril::RiesgoAlto));
+        assert_eq!(m(&["docs/a", ".taskcode"]), Ok(Carril::RiesgoAlto));
+        assert_eq!(m(&["src/a", "docs/a"]), Ok(Carril::Fix));
+        assert_eq!(m(&["docs/CODEOWNERS"]), Ok(Carril::RiesgoAlto));
+        assert_eq!(m(&[".GitHub/x"]), Ok(Carril::RiesgoAlto));
+        assert_eq!(m(&["Docs/a"]), Ok(Carril::Fix));
+        assert_eq!(m(&["docs/a", "docs/b/c"]), Ok(Carril::Errata));
+        assert_eq!(m(&["./.github/x"]), Ok(Carril::RiesgoAlto));
+        assert_eq!(m(&[".githubx/a"]), Ok(Carril::Fix));
+        assert_eq!(m(&["docs"]), Ok(Carril::Fix));
+        assert_eq!(m(&[]), Err("sin-ficheros"));
+        assert_eq!(m(&["a/../.github/x"]), Err("ruta-invalida"));
+        assert_eq!(
+            minimo(&["src/a", ".github/w.yml"], &suelo),
+            Ok((Carril::RiesgoAlto, ".github/w.yml".to_owned()))
+        );
+        let mut cfg = Config::suelo();
+        cfg.rutas_carril
+            .insert(Carril::RiesgoAlto, vec!["src/auth/**".to_owned()]);
+        assert_eq!(
+            minimo(&["src/auth/a.rs"], &cfg).map(|(c, _)| c),
+            Ok(Carril::RiesgoAlto)
+        );
+        let mut cfg = Config::suelo();
+        cfg.rutas_carril
+            .insert(Carril::Fix, vec!["docs/api/**".to_owned()]);
+        assert_eq!(
+            minimo(&["docs/api/x.md"], &cfg).map(|(c, _)| c),
+            Ok(Carril::Fix)
+        );
+        assert_eq!(
+            efectivo(Carril::Fix, Carril::RiesgoAlto),
+            Carril::RiesgoAlto
+        );
+        assert_eq!(
+            efectivo(Carril::Funcionalidad, Carril::Fix),
+            Carril::Funcionalidad
+        );
+    }
+
+    /// Subida de carril, tope de rondas, `paradas_extra` y modo.
+    #[test]
+    fn subida_tope_extra_y_modo() {
+        let suelo = Config::suelo();
+        let fix = politica(Carril::Fix, "fix", ("develop", "x"), &suelo)
+            .unwrap_or_else(|_| Politica::suelo(Carril::Fix));
+        let s = |declarado, efectivo, ronda| Situacion {
+            declarado,
+            efectivo,
+            ronda,
+            tope: 2,
+        };
+        let auto = ModoFlujo::Automatico;
+        let alto = Politica::suelo(Carril::RiesgoAlto);
+        assert_eq!(
+            accion(
+                Fase::Review,
+                &s(Carril::Fix, Carril::RiesgoAlto, 1),
+                &alto,
+                auto
+            ),
+            (Accion::Detener, "vuelve-a-plan")
+        );
+        let errata = Politica::suelo(Carril::Fix);
+        assert_eq!(
+            accion(
+                Fase::Review,
+                &s(Carril::Errata, Carril::Fix, 1),
+                &errata,
+                auto
+            ),
+            (Accion::Detener, "vuelve-a-plan")
+        );
+        assert_eq!(
+            accion(Fase::Review, &s(Carril::Fix, Carril::Fix, 2), &fix, auto),
+            (Accion::Continuar, "")
+        );
+        assert_eq!(
+            accion(Fase::Review, &s(Carril::Fix, Carril::Fix, 3), &fix, auto),
+            (Accion::Preguntar, "tope-de-rondas")
+        );
+        assert_eq!(
+            accion(Fase::Start, &s(Carril::Fix, Carril::Fix, 3), &fix, auto),
+            (Accion::Continuar, "")
+        );
+        let extra = endurecida(
+            Carril::Fix,
+            PoliticaCarril {
+                paradas_extra: vec!["start".into()],
+                ..pc()
+            },
+        );
+        let p = politica(Carril::Fix, "fix", ("develop", "x"), &extra);
+        assert_eq!(
+            p.map(|p| accion(Fase::Start, &s(Carril::Fix, Carril::Fix, 0), &p, auto)),
+            Ok((Accion::Detener, "parada-extra"))
+        );
+        assert_eq!(
+            accion(
+                Fase::Plan,
+                &s(Carril::Fix, Carril::Fix, 0),
+                &fix,
+                ModoFlujo::Manual
+            ),
+            (Accion::Detener, "modo-manual")
+        );
+        assert_eq!(
+            accion(
+                Fase::Plan,
+                &s(Carril::Fix, Carril::Fix, 0),
+                &fix,
+                ModoFlujo::Semiautomatico
+            ),
+            (Accion::Preguntar, "modo-semiautomatico")
+        );
+        for f in Fase::TODAS {
+            assert_eq!(Fase::desde(f.nombre()), Some(f));
+        }
+    }
 }
diff --git a/crates/tc2/src/ciclo/operacion.rs b/crates/tc2/src/ciclo/operacion.rs
index c7b9bc07..45defc15 100644
--- a/crates/tc2/src/ciclo/operacion.rs
+++ b/crates/tc2/src/ciclo/operacion.rs
@@ -24,8 +24,8 @@ use crate::estado::{
 use crate::fecha::instante;
 use crate::i18n::catalogo::ciclo as txt;
 use crate::identidad::Quien;
+use crate::plan::operacion::modo_de_fila;
 use crate::tarea::{ABIERTOS, Asignado, Cuerpo, DESCARTADA, PAUSA, REANUDAR, Tarea};
-use crate::toma::operacion::MODO;
 
 /// Nombre de `descartar`, de su operacion y de su fila de transicion.
 pub const DESCARTAR: &str = "descartar";
@@ -86,15 +86,17 @@ impl Lanzada {
         por_estado(&self.id, estado, orden, &ABIERTOS)
     }
 
-    /// El `tarea.md` con `actualizado` de hoy y la fila `fase`.
+    /// El `tarea.md` con `actualizado` de hoy y la fila `fase`, con el modo
+    /// congelado en `plan` ([`modo_de_fila`]).
     pub(super) fn escribir(&self, mut t: Tarea, mut cuerpo: Cuerpo, fase: &str) -> Vec<Cambio> {
+        let modo = modo_de_fila(&cuerpo);
         vec![cambio_de_fase(
             &self.id,
             &mut t,
             &mut cuerpo,
             &instante(self.ahora),
             fase,
-            MODO,
+            &modo,
             self.decidido_por,
         )]
     }
@@ -338,6 +340,27 @@ mod tests {
         assert_eq!(reanudar.nombre(), "reanudar");
     }
 
+    /// Criterio 2 de TASK-039: con el modo congelado por `tc2 plan`, la
+    /// fila de la pausa lleva ese modo, no `manual` fijo.
+    #[test]
+    fn la_pausa_lleva_el_modo_congelado() {
+        let yo = ana().asignado();
+        let plan = format!(
+            "| 2026-11-16T09:00:00Z | plan | automatico | agente | {} |\n",
+            crate::VERSION
+        );
+        let antes = md("TASK-001", "en-curso", Some(yo)) + &plan;
+        let s = estado(&[("TASK-001", antes)]);
+        let pausada = texto(&Pausar::nueva("TASK-001", &ana(), false, AHORA).aplicar(&s));
+        assert!(
+            pausada.ends_with(&format!(
+                "| pausa | automatico | agente | {} |\n",
+                crate::VERSION
+            )),
+            "{pausada}"
+        );
+    }
+
     /// C6 y C7 (unitarios): pausar o reanudar la de otra persona, una
     /// terminada o una descartada se rechaza.
     #[test]
diff --git a/crates/tc2/src/config/mod.rs b/crates/tc2/src/config/mod.rs
index 7ad96a60..8ccb61f7 100644
--- a/crates/tc2/src/config/mod.rs
+++ b/crates/tc2/src/config/mod.rs
@@ -302,6 +302,13 @@ impl ModoFlujo {
             Self::Automatico => "automatico",
         }
     }
+
+    /// El modo por su nombre (el de la columna `modo`).
+    pub fn desde(nombre: &str) -> Option<Self> {
+        [Self::Manual, Self::Semiautomatico, Self::Automatico]
+            .into_iter()
+            .find(|m| m.nombre() == nombre)
+    }
 }
 
 /// `lote` (F1-16): sin cifras por defecto.
diff --git a/crates/tc2/src/i18n/catalogo/auto.rs b/crates/tc2/src/i18n/catalogo/auto.rs
new file mode 100644
index 00000000..b0ffb768
--- /dev/null
+++ b/crates/tc2/src/i18n/catalogo/auto.rs
@@ -0,0 +1,12 @@
+//! Mensajes de `tc2 auto` (F4-4).
+
+crate::i18n::textos! {
+    USO_AUTO {
+        es: "uso: auto [--json] TASK-NNN",
+        en: "usage: auto [--json] TASK-NNN",
+    }
+    GUARDA {
+        es: "el modo automatico para aqui: falta un dato o algo fallo (motivo=); arreglalo y repite tc2 auto, o sigue con las ordenes sueltas",
+        en: "automatic mode stops here: something is missing or failed (motivo=); fix it and run tc2 auto again, or go on with the individual commands",
+    }
+}
diff --git a/crates/tc2/src/i18n/catalogo/mod.rs b/crates/tc2/src/i18n/catalogo/mod.rs
index 52668a1a..2c291227 100644
--- a/crates/tc2/src/i18n/catalogo/mod.rs
+++ b/crates/tc2/src/i18n/catalogo/mod.rs
@@ -28,6 +28,7 @@ pub fn usos() -> impl Iterator<Item = &'static Texto> {
 
 modulos!(
     actualizar,
+    auto,
     ciclo,
     cli,
     comun,
diff --git a/crates/tc2/src/lib.rs b/crates/tc2/src/lib.rs
index a0fd8b3d..7311bd8c 100644
--- a/crates/tc2/src/lib.rs
+++ b/crates/tc2/src/lib.rs
@@ -22,11 +22,13 @@
 //! F3-10) y [`doctor`] (F3-8) y [`plan`] (`plan` y `plan guardar`, F4-1;
 //! `approve`, F4-2) y [`revision`] (`review`, F6-2) y [`seleccion`]
 //! (`revisoras`, revisoras y modelo de F1-15, F6-3) y [`hallazgos`]
-//! (`hallazgos`, hallazgos con evidencia, F6-4). Las capas
+//! (`hallazgos`, hallazgos con evidencia, F6-4) y [`auto`] (el orquestador
+//! del modo automatico, F4-4). Las capas
 //! que vienen entran como modulos de esta biblioteca.
 
 pub mod actualizar_cli;
 pub mod alta;
+pub mod auto;
 pub mod carril;
 pub mod ciclo;
 pub mod confianza;
@@ -192,6 +194,7 @@ where
         revision::NOMBRE => de_una_tarea(revision::NOMBRE, (json, idioma), |e| {
             orden_review(&resto, e)
         }),
+        auto::NOMBRE => de_una_tarea(auto::NOMBRE, (json, idioma), |e| orden_auto(&resto, e)),
         seleccion::orden::NOMBRE => orden_revisoras(&resto).salida_en(json, idioma),
         seleccion::orden::SELECCION => orden_seleccion(&resto).salida_en(json, idioma),
         hallazgos::orden::NOMBRE => hallazgos::orden::orden(&resto, json, idioma),
@@ -492,21 +495,32 @@ fn transicion(
 /// de personas de la base y los tokens o la App del agente del proceso);
 /// `review` le pide siempre con el rol de agente.
 fn orden_review(args: &[String], e: &toma::Entorno<'_>) -> Informe {
+    con_plataforma(e, |r| revision::orden(args, r))
+}
+
+/// `auto [--json] TASK-NNN` (F4-4): con el entorno de `review`.
+fn orden_auto(args: &[String], e: &toma::Entorno<'_>) -> Informe {
+    con_plataforma(e, |r| auto::orden(args, r))
+}
+
+/// El entorno de `review` sobre el de `e`, con el adaptador de la
+/// plataforma de `origin`.
+fn con_plataforma(
+    e: &toma::Entorno<'_>,
+    orden: impl FnOnce(&revision::Entorno<'_>) -> Informe,
+) -> Informe {
     let conectar = || -> plataforma::Paso<Box<dyn plataforma::Plataforma>> {
         let destino = identidad::destino_de(e.git, e.dir)?;
         let personas = identidad::personas_de_base(e.git, e.dir)?;
         identidad::adaptador(destino, plataforma::de_entorno(), personas)
     };
     let claude = dir_claude();
-    revision::orden(
-        args,
-        &revision::Entorno {
-            base: e,
-            conectar: &conectar,
-            esperas: &git::ESPERAS_PUSH,
-            claude: claude.as_deref(),
-        },
-    )
+    orden(&revision::Entorno {
+        base: e,
+        conectar: &conectar,
+        esperas: &git::ESPERAS_PUSH,
+        claude: claude.as_deref(),
+    })
 }
 
 /// La carpeta de Claude Code (`CLAUDE_CONFIG_DIR` o `~/.claude`), solo para
diff --git a/crates/tc2/src/plan/aprobar.rs b/crates/tc2/src/plan/aprobar.rs
index a3bd7ace..03d50e3f 100644
--- a/crates/tc2/src/plan/aprobar.rs
+++ b/crates/tc2/src/plan/aprobar.rs
@@ -101,7 +101,7 @@ impl Aprobar {
 /// con el de cada juego de roles posible (de 0 a 5 roles, con las etiquetas
 /// de la tarea y sin ellas) y con el de los roles de cada ronda con
 /// unificador, como `planEsPlantilla` de la 0.16.
-fn es_esqueleto(plan: &str, t: &Tarea, rutas: &[String]) -> bool {
+pub(crate) fn es_esqueleto(plan: &str, t: &Tarea, rutas: &[String]) -> bool {
     let plan = plan.replace("\r\n", "\n");
     let mut juegos: Vec<Vec<Rol>> = Vec::new();
     for n in 0..=5u8 {
@@ -571,7 +571,7 @@ mod tests {
             fase: "plan",
             modo: "semiautomatico",
             decidido_por: "agente",
-            version: "0.1",
+            version: crate::VERSION,
         });
         t.escribir(&c)
     }
diff --git a/crates/tc2/src/plan/operacion.rs b/crates/tc2/src/plan/operacion.rs
index 093747e7..c8b326c6 100644
--- a/crates/tc2/src/plan/operacion.rs
+++ b/crates/tc2/src/plan/operacion.rs
@@ -62,9 +62,6 @@ use crate::tarea::{Asignado, Cuerpo, EN_DISENO, PLANIFICADA};
 /// Estados desde los que se planifica; queda en [`EN_DISENO`].
 pub const PLANIFICABLES: [&str; 2] = [PLANIFICADA, EN_DISENO];
 
-/// Modos validos de la columna `modo` (los de `modo_flujo`).
-const MODOS: [&str; 3] = ["manual", "semiautomatico", "automatico"];
-
 /// Como se cierra la ronda.
 #[derive(Debug, Clone, Copy, PartialEq, Eq)]
 pub enum Forma {
@@ -220,22 +217,47 @@ impl Planificar {
     }
 }
 
-/// El modo de la ultima fila `plan` de `## Transiciones`, si es uno valido.
+/// El modo de la ultima fila `plan` de `## Transiciones` escrita por tc2
+/// ([`de_tc2`]), si es uno valido. Una fila de la 0.16 (`0.16.1`, de
+/// taskctl) no congela nada (F1-10 decision 5: congela `tc2 plan`), aunque
+/// diga `automatico`: no habilita el encadenado (TASK-039).
 pub fn modo_congelado(cuerpo: &Cuerpo) -> Option<String> {
     cuerpo
         .transiciones()
         .iter()
         .rev()
-        .filter(|f| f.fase == NOMBRE)
+        .filter(|f| f.fase == NOMBRE && de_tc2(f.version))
         .map(|f| f.modo)
-        .find(|m| MODOS.contains(m))
+        .find(|m| crate::config::ModoFlujo::desde(m).is_some())
         .map(str::to_owned)
 }
 
+/// Modo sin congelar: el de la fila de una fase de una tarea sin plan de
+/// tc2.
+pub const MODO_SIN_CONGELAR: &str = "manual";
+
+/// El modo de la columna `modo` de la fila de una fase (`start`, `review`,
+/// `descartar`, `pausa`...): el congelado en `plan` ([`modo_congelado`]) o,
+/// sin el, [`MODO_SIN_CONGELAR`] (F1-10 decision 5; RF-21).
+pub fn modo_de_fila(cuerpo: &Cuerpo) -> String {
+    modo_congelado(cuerpo).unwrap_or_else(|| MODO_SIN_CONGELAR.to_owned())
+}
+
+/// Si la version de una fila es de tc2: la de este binario o una 2.x o
+/// mayor (TaskCode 2). taskctl de la 0.16 escribe versiones 0.x.
+pub fn de_tc2(version: &str) -> bool {
+    version == crate::VERSION
+        || version
+            .split('.')
+            .next()
+            .and_then(|m| m.parse::<u32>().ok())
+            .is_some_and(|m| m >= 2)
+}
+
 /// La mayor ronda con testigo de `TASK-NNN/planificacion/brainstorm/`, sus
 /// peticiones (nombres, en orden) y si esta cerrada por
 /// `approve --pedir-cambios` (`cambios-pedidos-<n>.md`, D1a de TASK-037).
-pub(super) fn ronda_mayor(rutas: &[String], id: &str) -> (u32, Vec<String>, bool) {
+pub(crate) fn ronda_mayor(rutas: &[String], id: &str) -> (u32, Vec<String>, bool) {
     let prefijo = p::ruta_brainstorm(id, "");
     let nombres: Vec<&str> = rutas
         .iter()
@@ -755,20 +777,51 @@ mod tests {
         assert_eq!(modo_congelado(&c), None);
         // La ultima fila `plan` con un modo valido gana (MEN-1 de TASK-162,
         // TASK-166): la primera es otra, y la ultima de todas no es valida.
-        for (fase, modo) in [
-            ("plan", "manual"),
-            ("start", "manual"),
-            ("plan", "automatico"),
-            ("plan", "raro"),
+        for (fase, modo, version) in [
+            ("plan", "manual", crate::VERSION),
+            ("start", "manual", crate::VERSION),
+            ("plan", "automatico", crate::VERSION),
+            ("plan", "raro", crate::VERSION),
+            // La fila de la 0.16 (taskctl) no congela (TASK-039).
+            ("plan", "semiautomatico", "0.16.1"),
         ] {
             c.anadir_transicion(&Transicion {
                 fecha: "2026-11-17T10:20:30Z",
                 fase,
                 modo,
                 decidido_por: "agente",
-                version: "0.1",
+                version,
             });
         }
         assert_eq!(modo_congelado(&c).as_deref(), Some("automatico"));
+        assert_eq!(modo_de_fila(&c), "automatico");
+    }
+
+    /// Criterio 2 de TASK-039: una tarea con solo la fila `plan` de la 0.16
+    /// (`automatico | persona | 0.16.1`) no tiene modo congelado; sus fases
+    /// van en `manual`. Las versiones de tc2 son la propia y las 2.x.
+    #[test]
+    fn la_fila_de_la_016_no_congela() {
+        let mut c = Cuerpo::plantilla();
+        c.anadir_transicion(&Transicion {
+            fecha: "2026-11-22T20:54:40Z",
+            fase: "plan",
+            modo: "automatico",
+            decidido_por: "persona",
+            version: "0.16.1",
+        });
+        assert_eq!(modo_congelado(&c), None);
+        assert_eq!(modo_de_fila(&c), MODO_SIN_CONGELAR);
+        for (v, esperado) in [
+            (crate::VERSION, true),
+            ("2.0.0", true),
+            ("10.1", true),
+            ("0.16.1", false),
+            ("0.20.0", false),
+            ("", false),
+            ("x", false),
+        ] {
+            assert_eq!(de_tc2(v), esperado, "{v}");
+        }
     }
 }
diff --git a/crates/tc2/src/revision/operacion.rs b/crates/tc2/src/revision/operacion.rs
index 4ae6c2d7..a43bd743 100644
--- a/crates/tc2/src/revision/operacion.rs
+++ b/crates/tc2/src/revision/operacion.rs
@@ -28,8 +28,8 @@ use crate::estado::{
 use crate::fecha::instante;
 use crate::i18n::catalogo::revision as txt;
 use crate::identidad::Quien;
+use crate::plan::operacion::modo_de_fila;
 use crate::tarea::{Asignado, EN_CURSO, EN_REVISION};
-use crate::toma::operacion::MODO;
 
 use super::NOMBRE;
 
@@ -150,13 +150,14 @@ impl Operacion for Revisar {
             t.roles.revision = rv;
         }
         EN_REVISION.clone_into(&mut t.estado);
+        let modo = modo_de_fila(&cuerpo);
         Ok(vec![cambio_de_fase(
             &self.id,
             &mut t,
             &mut cuerpo,
             &instante(self.ahora),
             NOMBRE,
-            MODO,
+            &modo,
             self.decidido_por,
         )])
     }
diff --git a/crates/tc2/src/tarea/cuerpo.rs b/crates/tc2/src/tarea/cuerpo.rs
index 89960dff..89ff16da 100644
--- a/crates/tc2/src/tarea/cuerpo.rs
+++ b/crates/tc2/src/tarea/cuerpo.rs
@@ -232,6 +232,7 @@ impl Cuerpo {
                 fecha: celda(f, "fecha").and_then(crate::fecha::segundos_de),
                 fase: celda(f, "fase").unwrap_or_default(),
                 modo: celda(f, "modo").unwrap_or_default(),
+                version: celda(f, "version").unwrap_or_default(),
             })
             .collect()
     }
@@ -272,6 +273,9 @@ pub struct FilaTransicion<'a> {
     pub fase: &'a str,
     /// Modo (`manual`, `automatico`...); vacio sin la columna.
     pub modo: &'a str,
+    /// Version de quien la escribio (`0.16.1` de taskctl, la de tc2...);
+    /// vacia sin la columna.
+    pub version: &'a str,
 }
 
 /// Fase de la fila que pone una tarea en pausa (`tc2 pausa`).
@@ -499,9 +503,10 @@ mod tests {
     /// cuenta como mala, pero su fase cuenta para `en_pausa`).
     #[test]
     fn transiciones_por_cabecera_y_fecha_estricta() {
-        let c = Cuerpo::leer(
-            "## Transiciones\n\n| modo | fecha | fase |\n|---|---|---|\n| automatico | 2026-11-17T10:00:00Z | plan |\n| manual | 2026-11-17T10:00:01Z | start |\n| manual | 2026-11-20 | pausa |\n",
-        );
+        let c = Cuerpo::leer(&format!(
+            "## Transiciones\n\n| modo | fecha | fase | version |\n|---|---|---|---|\n| automatico | 2026-11-17T10:00:00Z | plan | {v} |\n| manual | 2026-11-17T10:00:01Z | start | {v} |\n| manual | 2026-11-20 | pausa | {v} |\n",
+            v = crate::VERSION
+        ));
         let filas = c.transiciones();
         assert_eq!(
             filas
diff --git a/crates/tc2/src/toma/operacion.rs b/crates/tc2/src/toma/operacion.rs
index 17f43492..e68e92ab 100644
--- a/crates/tc2/src/toma/operacion.rs
+++ b/crates/tc2/src/toma/operacion.rs
@@ -45,10 +45,6 @@ pub const EMPEZADA: [&str; 2] = [EN_CURSO, EN_REVISION];
 /// en [`EN_CURSO`].
 pub const EMPEZABLES: [&str; 2] = [PLANIFICADA, EN_DISENO];
 
-/// Modo de la fila de transicion: la 2.0 aun no congela el modo en la
-/// tarea (F1-10 lo hara en `plan`); hasta entonces, `manual`.
-pub const MODO: &str = "manual";
-
 /// Tomar la tarea `id` para una persona.
 #[derive(Debug)]
 pub struct Tomar {
@@ -231,13 +227,15 @@ impl Operacion for Tomar {
         if t.rama.is_none() {
             t.rama = Some(rama);
         }
+        // El modo congelado en `plan` (F1-10 decision 5), o `manual`.
+        let modo = crate::plan::operacion::modo_de_fila(&cuerpo);
         let cambio = cambio_de_fase(
             &self.id,
             &mut t,
             &mut cuerpo,
             &crate::fecha::instante(self.ahora),
             NOMBRE,
-            MODO,
+            &modo,
             self.decidido_por,
         );
         *self.progreso.borrow_mut() =
````

## Excluido del diff (8 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-039/tarea.md                                                                        | 42 ------------------------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-039/planificacion/brainstorm/peticion-brainstorm-arquitectura-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-039/planificacion/brainstorm/peticion-brainstorm-riesgos-1.md      |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-039/planificacion/brainstorm/peticion-unificador-1.md              |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-039/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md   |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-039/planificacion/brainstorm/salida-brainstorm-riesgos-1.md        |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-039/planificacion/plan-final.md                                    |  0
 tareas/02-en-curso/TASK-039/tarea.md                                                                         | 76 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 8 files changed, 76 insertions(+), 42 deletions(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/auto.rs"
````

````
crates/tc2/tests/auto.rs | 395 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 1 file changed, 395 insertions(+)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `nombre` (crates/tc2/src/auto/fase.rs:24) ~ `nombre` (crates/tc2/src/alta.rs:402), `nombre` (crates/tc2/src/carril.rs:36), `nombre` (crates/tc2/src/carril.rs:142) y 45 mas
- `fase` (crates/tc2/src/auto/fase.rs:33) ~ `fase` (crates/tc2/src/ciclo/operacion.rs:178), `fase` (crates/tc2/src/estimacion/estimar.rs:71), `Fase` (crates/tc2/src/estimacion/estimar.rs:221) y 2 mas
- `Paso` (crates/tc2/src/auto/fase.rs:44) ~ `paso` (crates/tc2/src/estado/montaje.rs:161), `Paso` (crates/tc2/src/estimacion/real.rs:32), `paso` (crates/tc2/src/estimacion/real.rs:243) y 6 mas
- `fase_de` (crates/tc2/src/auto/fase.rs:107) ~ `fase_de` (crates/tc2/src/progreso/calculo.rs:27), `base_de` (crates/tc2/src/toma/mod.rs:247)
- `fila` (crates/tc2/src/auto/fase.rs:247) ~ `fila` (crates/tc2/src/ciclo/operacion.rs:253), `Fila` (crates/tc2/src/doctor/capacidades.rs:49), `fila` (crates/tc2/src/estado/prueba.rs:68) y 6 mas
- `orden` (crates/tc2/src/auto/mod.rs:72) ~ `orden` (crates/tc2/src/actualizar_cli.rs:138), `orden` (crates/tc2/src/confianza/mod.rs:294), `orden` (crates/tc2/src/desinstalar/mod.rs:478) y 17 mas
- `linea` (crates/tc2/src/auto/mod.rs:102) ~ `linea` (crates/tc2/src/contrato.rs:153), `linea` (crates/tc2/src/desinstalar/mod.rs:214), `linea` (crates/tc2/src/doctor/mod.rs:116) y 16 mas
- `fallo` (crates/tc2/src/auto/mod.rs:136) ~ `fallo` (.github/scripts/comprobar-repo.sh:20), `Fallo` (crates/tc2/src/descarga.rs:97), `Fallo` (crates/tc2/src/estado/transaccion.rs:34) y 5 mas
- `paso` (crates/tc2/src/auto/mod.rs:163) ~ `paso` (crates/tc2/src/estado/montaje.rs:161), `Paso` (crates/tc2/src/estimacion/real.rs:32), `paso` (crates/tc2/src/estimacion/real.rs:243) y 6 mas
- `Ctx` (crates/tc2/src/auto/mod.rs:263) ~ `Ctx` (xtask/src/workflows.rs:2477)
- `fase` (crates/tc2/src/auto/mod.rs:300) ~ `fase` (crates/tc2/src/ciclo/operacion.rs:178), `fase` (crates/tc2/src/estimacion/estimar.rs:71), `Fase` (crates/tc2/src/estimacion/estimar.rs:221) y 2 mas
- `review` (crates/tc2/src/auto/mod.rs:324) ~ `review` (crates/tc2/tests/plataforma.rs:566), `review` (crates/tc2/tests/revision.rs:160)
- `Fase` (crates/tc2/src/carril.rs:163) ~ `fase` (crates/tc2/src/ciclo/operacion.rs:178), `fase` (crates/tc2/src/estimacion/estimar.rs:71), `Fase` (crates/tc2/src/estimacion/estimar.rs:221) y 2 mas
- `nombre` (crates/tc2/src/carril.rs:190) ~ `nombre` (crates/tc2/src/alta.rs:402), `nombre` (crates/tc2/src/ciclo/liberar.rs:221), `nombre` (crates/tc2/src/ciclo/liberar.rs:298) y 43 mas
- `desde` (crates/tc2/src/carril.rs:202) ~ `desde` (crates/tc2/src/hallazgos/orden.rs:681)
- ... y 11 mas (tope 15)

### Posible duplicacion dentro de la tarea

Definiciones nuevas parecidas entre si: la misma tarea puede estar escribiendo dos veces lo mismo.

- `nombre` (crates/tc2/src/auto/fase.rs:24) ~ `nombre` (crates/tc2/src/carril.rs:190)
- `fase` (crates/tc2/src/auto/fase.rs:33) ~ `fase` (crates/tc2/src/auto/mod.rs:300)
- `fase` (crates/tc2/src/auto/fase.rs:33) ~ `Fase` (crates/tc2/src/carril.rs:163)
- `Paso` (crates/tc2/src/auto/fase.rs:44) ~ `paso` (crates/tc2/src/auto/mod.rs:163)
- `fase` (crates/tc2/src/auto/mod.rs:300) ~ `Fase` (crates/tc2/src/carril.rs:163)
- `desde` (crates/tc2/src/carril.rs:202) ~ `desde` (crates/tc2/src/config/mod.rs:307)
- `Accion` (crates/tc2/src/carril.rs:209) ~ `accion` (crates/tc2/src/carril.rs:447)
- `Politica` (crates/tc2/src/carril.rs:233) ~ `politica` (crates/tc2/src/carril.rs:319)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `nombre` (crates/tc2/src/auto/fase.rs:24) ~ `texto` (crates/tc2/src/actualizar_cli.rs:444): 100 %
- `nombre` (crates/tc2/src/auto/fase.rs:24) ~ `nombre` (crates/tc2/src/confianza/mod.rs:61): 100 %
- `nombre` (crates/tc2/src/auto/fase.rs:24) ~ `nombre` (crates/tc2/src/config/mod.rs:298): 100 %
- `nombre` (crates/tc2/src/auto/fase.rs:24) ~ `texto` (crates/tc2/src/hallazgos/mod.rs:167): 100 %
- `nombre` (crates/tc2/src/auto/fase.rs:24) ~ `texto` (crates/tc2/src/hallazgos/mod.rs:236): 100 %
- `nombre` (crates/tc2/src/auto/fase.rs:24) ~ `nombre` (crates/tc2/src/plataforma/credenciales.rs:32): 100 %
- `nombre` (crates/tc2/src/auto/fase.rs:24) ~ `variable` (crates/tc2/src/plataforma/credenciales.rs:41): 100 %
- `nombre` (crates/tc2/src/auto/fase.rs:24) ~ `nombre` (crates/tc2/src/plataforma/http.rs:54): 100 %
- `nombre` (crates/tc2/src/auto/fase.rs:24) ~ `nombre` (crates/tc2/src/plataforma/mod.rs:255): 100 %
- `nombre` (crates/tc2/src/auto/fase.rs:24) ~ `texto` (crates/tc2/src/recursos.rs:105): 100 %
- ... y 19 mas

