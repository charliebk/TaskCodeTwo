//! El paso a revision de una tarea como operacion de la rama de estado
//! (F6-2; ADR F1-2). Como [`crate::toma::Tomar`] y
//! [`crate::ciclo::Pausar`], pasa por el punto unico de escritura y decide
//! solo con el estado que recibe; lee unicamente el `tarea.md` de su tarea.
//!
//! - Quien: quien la lleva o cualquiera si no la lleva nadie (la regla de
//!   `start`); la de otra persona, `rechazada motivo=de-otra-persona` (o
//!   `asignado-heredado` si es un texto de la 0.16).
//! - `en-curso` pasa a `en-revision`, con `actualizado` y una fila `review`
//!   en `## Transiciones`; el resto del `tarea.md`, byte a byte.
//! - Ya `en-revision`: nada que escribir (`sin-cambios`), salvo que la
//!   seleccion de revision haya cambiado (F6-3): entonces solo se reescribe
//!   `roles.revision`, sin fila nueva.
//! - Cualquier otro estado se rechaza con su motivo.
//!
//! F6-3 (F1-15 decision 10): con [`Revisar::con_seleccion`] la operacion
//! anota en `roles.revision` el lanzador (`agente`), el modelo y las
//! revisoras (`skills`). `regla` se deja como estaba: el modelo de tarea de
//! F2-5 la limita al vocabulario de la 0.16, asi que los ids de fila van en
//! la linea de `review` y en el check (divergencia de la adenda F6-3). La
//! anotacion de la rama de estado no lleva la seleccion: `review` exige red
//! y nunca queda pendiente.

use std::cmp::Ordering;

use crate::estado::{
    AnotacionConDueno, Cambio, Dueno, Estado, Fallo, Operacion, cambio_de_fase, por_estado,
    tarea_propia,
};
use crate::fecha::instante;
use crate::i18n::Mensaje;
use crate::i18n::catalogo::revision as txt;
use crate::identidad::Quien;
use crate::plan::operacion::modo_de_fila;
use crate::tarea::{Asignado, Cuerpo, EN_CURSO, EN_REVISION};

use super::NOMBRE;

/// Lo que la seleccion de revision anota en `roles.revision`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnotacionRevision {
    /// El lanzador (S12), si hay.
    pub agente: Option<String>,
    /// Modelo de la escala.
    pub modelo: String,
    /// Revisoras.
    pub skills: Vec<String>,
    /// Filas aplicadas, senales de dominio y avisos (F4-6).
    pub reglas: Vec<String>,
    /// Senales de dominio.
    pub senales: Vec<String>,
    /// Avisos.
    pub avisos: Vec<String>,
}

/// Pasar la tarea `id` a revision.
#[derive(Debug)]
pub struct Revisar {
    id: String,
    asignado: Asignado,
    decidido_por: &'static str,
    ahora: u64,
    pub(crate) dueno: Dueno,
    seleccion: Option<AnotacionRevision>,
}

impl Revisar {
    /// El paso a revision de `id` por `quien` en el instante `ahora`
    /// (segundos desde 1970, UTC).
    pub fn nueva(id: &str, quien: &Quien, ahora: u64) -> Self {
        Self::con(id, quien.asignado(), quien.decidido_por(), ahora)
    }

    fn con(id: &str, asignado: Asignado, decidido_por: &'static str, ahora: u64) -> Self {
        Self {
            id: id.to_owned(),
            asignado,
            decidido_por,
            ahora,
            dueno: Dueno::default(),
            seleccion: None,
        }
    }

    /// La misma operacion, anotando la seleccion en `roles.revision`.
    #[must_use]
    pub fn con_seleccion(mut self, s: AnotacionRevision) -> Self {
        self.seleccion = Some(s);
        self
    }

    /// `roles.revision` de `t` con la seleccion; `None` si no hay seleccion.
    fn anotar(&self, t: &crate::tarea::Tarea) -> Option<crate::tarea::Rol> {
        let s = self.seleccion.as_ref()?;
        let mut rv = t.roles.revision.clone();
        rv.agente.clone_from(&s.agente);
        rv.modelo = Some(s.modelo.clone());
        rv.skills.clone_from(&s.skills);
        rv.reglas.clone_from(&s.reglas);
        rv.senales.clone_from(&s.senales);
        rv.avisos.clone_from(&s.avisos);
        Some(rv)
    }
}

impl Operacion for Revisar {
    fn nombre(&self) -> &str {
        NOMBRE
    }

    fn anotacion(&self) -> String {
        AnotacionConDueno {
            orden: NOMBRE,
            id: &self.id,
            asignado: self.asignado.clone(),
            resto: Some(&self.ahora.to_string()),
        }
        .escribir()
    }

    fn exige_red(&self) -> bool {
        // `review` ya empujo la rama y abrio el PR: sin red no hay nada.
        true
    }

    fn aplicar(&self, estado: &dyn Estado) -> Result<Vec<Cambio>, Fallo> {
        let (mut t, mut cuerpo) = tarea_propia(
            estado,
            &self.id,
            &self.asignado,
            NOMBRE,
            ("de-otra-persona", &txt::DE_OTRA_PERSONA),
            &self.dueno,
        )?;
        // TASK-170b: la autorrevision 4D, antes de mirar el estado, en las
        // tareas aprobadas desde AUTORREVISION_4D_DESDE.
        if matches!(t.estado.as_str(), EN_CURSO | EN_REVISION)
            && aprobada_desde(&cuerpo, AUTORREVISION_4D_DESDE)
            && !matches!(cuerpo.autorrevision_4d(), Ok(Some(_)))
        {
            return Err(Fallo::de_tarea(
                "sin-autorrevision-4d",
                Mensaje::nuevo(&txt::SIN_AUTORREVISION_4D),
                &self.id,
            ));
        }
        let anotada = self.anotar(&t);
        match t.estado.as_str() {
            EN_REVISION => {
                return Ok(match anotada {
                    Some(rv) if rv != t.roles.revision => {
                        t.roles.revision = rv;
                        vec![Cambio::nuevo(
                            format!("{}/tarea.md", self.id),
                            t.escribir(&cuerpo),
                        )]
                    }
                    _ => Vec::new(),
                });
            }
            EN_CURSO => {}
            otro => return Err(por_estado(&self.id, otro, NOMBRE, &[EN_CURSO])),
        }
        if let Some(rv) = anotada {
            t.roles.revision = rv;
        }
        EN_REVISION.clone_into(&mut t.estado);
        let modo = modo_de_fila(&cuerpo);
        Ok(vec![cambio_de_fase(
            &self.id,
            &mut t,
            &mut cuerpo,
            &instante(self.ahora),
            NOMBRE,
            &modo,
            self.decidido_por,
        )])
    }
}

/// Version de tc2 desde la que `review` exige la linea 4D de
/// `## Autorrevision` (TASK-170b, adenda a F1-9). La columna `version` de
/// `## Transiciones` mezcla la de taskctl (0.16.x, 0.20.x) y la de tc2: con
/// un umbral 0.x se bloquearian las tareas de taskctl.
pub const AUTORREVISION_4D_DESDE: &str = "2.0.0";

/// Version de tc2 desde la que `review` exige `## Dato que lo motiva` a un
/// cambio del metodo (F8-3, TASK-060b). El mismo motivo que
/// [`AUTORREVISION_4D_DESDE`]; es otra regla y puede moverse sola.
pub const METODO_CON_DATO_DESDE: &str = "2.0.0";

/// Si la tarea se aprobo con `umbral` o despues: la ultima fila `approve` de
/// `## Transiciones` es de esa version o posterior. Sin fila `approve` o con
/// una version que no es semver, no. La puerta de las reglas de `review`
/// que nacen con una version ([`AUTORREVISION_4D_DESDE`],
/// [`METODO_CON_DATO_DESDE`]).
pub(super) fn aprobada_desde(cuerpo: &Cuerpo, umbral: &str) -> bool {
    cuerpo
        .transiciones()
        .iter()
        .rev()
        .find(|f| f.fase == crate::plan::aprobar::NOMBRE)
        .and_then(|f| distribucion::comparar(f.version, umbral))
        .is_some_and(|o| o != Ordering::Less)
}

/// Ningun cambio del metodo sin dato (F8-3, TASK-060b): si la tarea se
/// aprobo desde [`METODO_CON_DATO_DESDE`] y alguna de `rutas` (las del diff
/// de la rama) casa con un glob de `globs` (`rutas_metodo`), `tarea.md`
/// tiene que traer `## Dato que lo motiva` ([`Cuerpo::dato_que_lo_motiva`]);
/// si no, `rechazada motivo=metodo-sin-dato`. Con `globs` vacia no se
/// comprueba nada. Sin diff (`rutas` `None`) no se sabe si se toca el
/// metodo: `metodo-sin-diff` (falla cerrado). Un glob que no compila cuenta
/// como si casara, como en [`crate::carril::minimo`].
pub(super) fn metodo_con_dato(
    id: &str,
    rutas: Option<&[String]>,
    globs: &[String],
    cuerpo: &Cuerpo,
) -> Result<(), Fallo> {
    if globs.is_empty() || !aprobada_desde(cuerpo, METODO_CON_DATO_DESDE) {
        return Ok(());
    }
    let Some(rutas) = rutas else {
        return Err(Fallo::de_tarea(
            "metodo-sin-diff",
            Mensaje::nuevo(&txt::METODO_SIN_DIFF),
            id,
        ));
    };
    let globs: Vec<_> = globs
        .iter()
        .map(|g| crate::confianza::cierre::compilar_glob(g).ok())
        .collect();
    let toca = rutas.iter().any(|r| {
        globs
            .iter()
            .any(|g| g.as_ref().is_none_or(|g| g.is_match(r)))
    });
    if !toca || cuerpo.dato_que_lo_motiva() {
        return Ok(());
    }
    Err(Fallo::de_tarea(
        "metodo-sin-dato",
        Mensaje::nuevo(&txt::METODO_SIN_DATO),
        id,
    ))
}

/// Reconstruye un [`Revisar`] desde su anotacion
/// `review|TASK-NNN|<id>|<login>|<instante>` (para el catalogo). Exige red y
/// nunca queda pendiente; si se re-ejecutara, sin persona delante:
/// `decidido_por: agente`.
pub fn desde_anotacion(a: &str) -> Option<Box<dyn Operacion>> {
    let a = AnotacionConDueno::leer(a).filter(|a| a.orden == NOMBRE)?;
    let ahora: u64 = a.resto?.parse().ok()?;
    Some(Box::new(Revisar::con(a.id, a.asignado, "agente", ahora)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::estado::prueba::{AHORA, ana, estado, motivo};
    use crate::tarea::{Cuerpo, Tarea};

    fn md(estado: &str, asignado: Option<Asignado>) -> String {
        let mut t = Tarea::nueva("TASK-001", "Uno", "2026-11-01");
        t.estado = estado.to_owned();
        t.asignado_a = asignado;
        t.rama = Some("feature/task-001-uno".to_owned());
        t.escribir(&Cuerpo::plantilla())
    }

    /// `en-curso` pasa a `en-revision` con su fila; ya en revision, nada;
    /// otro estado o de otra persona, rechazada.
    #[test]
    fn de_en_curso_a_en_revision() {
        let antes = md("en-curso", ana().asignado().into());
        let op = Revisar::nueva("TASK-001", &ana(), AHORA);
        let r = op.aplicar(&estado(&[("TASK-001", antes.clone())]));
        let texto = r
            .as_ref()
            .ok()
            .and_then(|c| c.first())
            .map(|c| c.contenido.clone())
            .unwrap_or_default();
        let esperado = antes
            .replace("estado: \"en-curso\"", "estado: \"en-revision\"")
            .replace("actualizado: \"2026-11-01\"", "actualizado: \"2026-11-17\"")
            + &format!(
                "| 2026-11-17T10:20:30Z | review | manual | agente | {} |\n",
                crate::VERSION
            );
        assert_eq!(texto, esperado, "{r:?}");
        let ya = md("en-revision", ana().asignado().into());
        assert_eq!(op.aplicar(&estado(&[("TASK-001", ya)])), Ok(Vec::new()));
        let r = op.aplicar(&estado(&[("TASK-001", md("planificada", None))]));
        assert_eq!(motivo(&r), Some("estado-no-valido"));
        let r = op.aplicar(&estado(&[(
            "TASK-001",
            md("en-curso", Asignado::persona(9, "beto")),
        )]));
        assert_eq!(motivo(&r), Some("de-otra-persona"));
        assert_eq!(op.dueno.login().as_deref(), Some("beto"));
        assert!(op.exige_red());
    }

    /// F6-3: la seleccion va a `roles.revision` (con `regla` intacta); ya en
    /// revision, solo se reescribe si cambia, sin fila nueva.
    #[test]
    fn la_seleccion_se_anota_en_roles_revision() {
        let sel = |skills: &[&str]| AnotacionRevision {
            agente: Some("general-purpose".to_owned()),
            modelo: "opus".to_owned(),
            skills: skills.iter().map(|s| (*s).to_owned()).collect(),
            reglas: Vec::new(),
            senales: Vec::new(),
            avisos: Vec::new(),
        };
        let antes = md("en-curso", ana().asignado().into());
        let op = Revisar::nueva("TASK-001", &ana(), AHORA).con_seleccion(sel(&["p:rust"]));
        let texto = match op.aplicar(&estado(&[("TASK-001", antes)])) {
            Ok(c) => c.first().map(|c| c.contenido.clone()).unwrap_or_default(),
            Err(_) => String::new(),
        };
        assert!(
            texto.contains("revision: {agente: \"general-purpose\", modelo: \"opus\", skills: [\"p:rust\"], regla: null}"),
            "{texto}"
        );
        let ya = texto.replace("estado: \"en-curso\"", "estado: \"en-revision\"");
        assert_eq!(
            op.aplicar(&estado(&[("TASK-001", ya.clone())])),
            Ok(Vec::new())
        );
        let otra = Revisar::nueva("TASK-001", &ana(), AHORA).con_seleccion(sel(&["p:vue"]));
        let r = otra.aplicar(&estado(&[("TASK-001", ya.clone())]));
        let nuevo = r
            .ok()
            .and_then(|c| c.first().map(|c| c.contenido.clone()))
            .unwrap_or_default();
        assert_eq!(nuevo, ya.replace("[\"p:rust\"]", "[\"p:vue\"]"));
    }

    /// Una tarea `en-curso` de ana con la fila `approve` de `version` (si
    /// hay) y `autorrevision` como `## Autorrevision` (si hay).
    fn aprobada(version: Option<&str>, autorrevision: Option<&str>) -> String {
        let mut t = md("en-curso", ana().asignado().into());
        if let Some(a) = autorrevision {
            t = t.replace(
                "## Transiciones",
                &format!("## Autorrevision\n\n{a}\n\n## Transiciones"),
            );
        }
        if let Some(v) = version {
            t.push_str(&format!(
                "| 2026-11-01T00:00:00Z | approve | manual | persona | {v} |\n"
            ));
        }
        t
    }

    /// TASK-170b (C1): aprobada con 2.0.0, sin la linea 4D o sin `N tests
    /// mutados`, `sin-autorrevision-4d` (tambien ya en revision); con `0
    /// tests mutados` pasa.
    #[test]
    fn review_exige_la_autorrevision_4d() {
        let op = Revisar::nueva("TASK-001", &ana(), AHORA);
        let aplicar = |md: String| op.aplicar(&estado(&[("TASK-001", md)]));
        for (caso, a) in [
            ("sin linea", None),
            ("sin N", Some("- 4D — e4dd026f: helper buscado")),
        ] {
            let r = aplicar(aprobada(Some("2.0.0"), a));
            assert_eq!(motivo(&r), Some("sin-autorrevision-4d"), "{caso}: {r:?}");
        }
        let en_revision = aprobada(Some("2.0.0"), None).replace("en-curso", "en-revision");
        assert_eq!(motivo(&aplicar(en_revision)), Some("sin-autorrevision-4d"));
        let r = aplicar(aprobada(
            Some("2.0.0"),
            Some("- 4D — e4dd026f: usos buscados; 0 tests mutados"),
        ));
        assert!(r.as_ref().is_ok_and(|c| c.len() == 1), "{r:?}");
    }

    /// C2 de TASK-175: aprobada con 2.0.0 y sin linea 4D, `review` rechaza
    /// `sin-autorrevision-4d`; tras `tc2 autorrevision` sobre el mismo
    /// estado, el mismo `review` pasa a revision.
    #[test]
    fn tras_tc2_autorrevision_review_no_rechaza() {
        let op = Revisar::nueva("TASK-001", &ana(), AHORA);
        let sin = aprobada(Some("2.0.0"), None);
        let r = op.aplicar(&estado(&[("TASK-001", sin.clone())]));
        assert_eq!(motivo(&r), Some("sin-autorrevision-4d"));
        let anotar = crate::ciclo::autorrevision::AnotarAutorrevision::nueva(
            "TASK-001",
            &ana(),
            "- 4D — e4dd026f: helper buscado, 1 test mutado",
            AHORA,
        );
        let con = anotar
            .aplicar(&estado(&[("TASK-001", sin)]))
            .ok()
            .and_then(|c| c.first().map(|c| c.contenido.clone()))
            .unwrap_or_default();
        let r = op.aplicar(&estado(&[("TASK-001", con)]));
        let nuevo = r
            .as_ref()
            .ok()
            .and_then(|c| c.first().map(|c| c.contenido.clone()))
            .unwrap_or_default();
        assert!(nuevo.contains("estado: \"en-revision\""), "{r:?}");
    }

    /// TASK-170b (C2): aprobada con 0.20.0 (taskctl), 0.0.0, una prerelease
    /// de la 2.0.0, una version que no es semver o sin fila `approve`, no se
    /// exige la linea 4D.
    #[test]
    fn aprobada_antes_del_umbral_no_se_bloquea() {
        let op = Revisar::nueva("TASK-001", &ana(), AHORA);
        for v in [
            Some("0.20.0"),
            Some("0.0.0"),
            Some("2.0.0-rc.1"),
            Some("dos"),
            None,
        ] {
            let r = op.aplicar(&estado(&[("TASK-001", aprobada(v, None))]));
            assert!(r.as_ref().is_ok_and(|c| c.len() == 1), "{v:?}: {r:?}");
        }
        let r = op.aplicar(&estado(&[("TASK-001", aprobada(Some("2.1.0"), None))]));
        assert_eq!(motivo(&r), Some("sin-autorrevision-4d"));
    }

    /// Cuerpo con la fila `approve` de `version` (si hay) y `dato` como
    /// `## Dato que lo motiva` (si hay).
    fn con_dato(version: Option<&str>, dato: Option<&str>) -> Cuerpo {
        let mut s = String::from("## Objetivo\n\nx\n\n");
        if let Some(d) = dato {
            s.push_str(&format!("## Dato que lo motiva\n\n{d}\n\n"));
        }
        s.push_str("## Transiciones\n\n| fecha | fase | modo | decidido_por | version |\n|---|---|---|---|---|\n");
        if let Some(v) = version {
            s.push_str(&format!(
                "| 2026-11-01T00:00:00Z | approve | manual | persona | {v} |\n"
            ));
        }
        Cuerpo::leer(&s)
    }

    /// El motivo de [`metodo_con_dato`] (`None` si pasa).
    fn motivo_metodo(rutas: Option<&[&str]>, globs: &[&str], c: &Cuerpo) -> Option<String> {
        let rutas: Option<Vec<String>> = rutas.map(|r| r.iter().map(|x| (*x).to_owned()).collect());
        let globs: Vec<String> = globs.iter().map(|x| (*x).to_owned()).collect();
        let r = metodo_con_dato("TASK-001", rutas.as_deref(), &globs, c).map(|()| Vec::new());
        motivo(&r).map(str::to_owned)
    }

    const SKILL: &[&str] = &["plugin/skills/plan/SKILL.md"];
    const METODO: &[&str] = &["plugin/skills/**", "crates/tc2/src/plan/roles.rs"];

    /// TASK-060b (C1): aprobada con 2.0.0 y un diff que toca el metodo, sin
    /// la seccion, con la seccion vacia, con solo la version o con una cifra
    /// sin `vX.Y.Z`, `metodo-sin-dato`; sin diff, `metodo-sin-diff`.
    #[test]
    fn metodo_sin_dato_se_rechaza() {
        for (caso, dato) in [
            ("sin seccion", None),
            ("vacia", Some("")),
            ("solo la version", Some("- v2.0.0")),
            ("sin v", Some("- 0.20.0: rondas medias 2,4")),
            ("sin version", Some("- rondas medias 2,4 -> 1,6")),
        ] {
            let c = con_dato(Some("2.0.0"), dato);
            assert_eq!(
                motivo_metodo(Some(SKILL), METODO, &c).as_deref(),
                Some("metodo-sin-dato"),
                "{caso}"
            );
        }
        let c = con_dato(Some("2.1.0"), None);
        assert_eq!(
            motivo_metodo(None, METODO, &c).as_deref(),
            Some("metodo-sin-diff")
        );
    }

    /// TASK-060b (C1): con una linea que cita la version y una cifra, pasa,
    /// tambien con la puntuacion de markdown alrededor.
    #[test]
    fn metodo_con_dato_pasa() {
        for dato in [
            "- v2.0.0: rondas medias 2,4 -> 1,6",
            "Antes de nada.\n- `v0.22.0-rc.1`: 3 de 5 a la primera (60 %)",
        ] {
            let c = con_dato(Some("2.0.0"), Some(dato));
            assert_eq!(motivo_metodo(Some(SKILL), METODO, &c), None, "{dato}");
        }
    }

    /// TASK-060b (C2): sin `rutas_metodo`, con rutas que no casan, aprobada
    /// antes de METODO_CON_DATO_DESDE (taskctl 0.22.0, prerelease de la 2.0.0
    /// o sin fila `approve`) no se exige nada, ni el diff.
    #[test]
    fn metodo_no_se_exige_fuera_de_la_regla() {
        let sin = con_dato(Some("2.0.0"), None);
        assert_eq!(motivo_metodo(Some(SKILL), &[], &sin), None, "sin globs");
        assert_eq!(motivo_metodo(None, &[], &sin), None, "sin globs ni diff");
        let otras: &[&str] = &["crates/tc2/src/plan/aprobar.rs", "README.md"];
        assert_eq!(motivo_metodo(Some(otras), METODO, &sin), None, "no casa");
        assert_eq!(motivo_metodo(Some(&[]), METODO, &sin), None, "diff vacio");
        for v in [Some("0.22.0"), Some("2.0.0-rc.1"), None] {
            let c = con_dato(v, None);
            assert_eq!(motivo_metodo(Some(SKILL), METODO, &c), None, "{v:?}");
            assert_eq!(motivo_metodo(None, METODO, &c), None, "{v:?} sin diff");
        }
        // Un glob que no compila casa: solo puede exigir de mas.
        assert_eq!(
            motivo_metodo(Some(otras), &["plugin/[skills"], &sin).as_deref(),
            Some("metodo-sin-dato")
        );
    }

    /// MEN-1 de la ronda 1 (rust-wasm): con varias filas `approve` manda la
    /// ultima (una tarea re-aprobada con otra version).
    #[test]
    fn aprobada_desde_mira_la_ultima_approve() {
        let filas = |a: &str, b: &str| {
            Cuerpo::leer(&format!(
                "## Transiciones\n\n| fecha | fase | modo | decidido_por | version |\n|---|---|---|---|---|\n\
                 | 2026-11-01T00:00:00Z | approve | manual | persona | {a} |\n\
                 | 2026-11-02T00:00:00Z | approve | manual | persona | {b} |\n"
            ))
        };
        assert!(aprobada_desde(
            &filas("0.22.0", "2.0.0"),
            METODO_CON_DATO_DESDE
        ));
        assert!(!aprobada_desde(
            &filas("2.0.0", "0.22.0"),
            METODO_CON_DATO_DESDE
        ));
    }
    #[test]
    fn anotacion_ida_y_vuelta() {
        let op = Revisar::nueva("TASK-001", &ana(), AHORA);
        assert_eq!(op.anotacion(), format!("review|TASK-001|7|ana|{AHORA}"));
        let r = desde_anotacion(&op.anotacion());
        assert_eq!(r.map(|o| o.anotacion()), Some(op.anotacion()));
        for mala in [
            "review|TASK-1|7|ana|1",
            "review|TASK-001|x|ana|1",
            "review|TASK-001|7|ana|x",
            "review|TASK-001|7|ana",
            "start|TASK-001|7|ana|1",
        ] {
            assert!(desde_anotacion(mala).is_none(), "{mala}");
        }
    }
}
