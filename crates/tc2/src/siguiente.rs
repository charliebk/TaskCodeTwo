//! `tc2 next [--json]` (F3-3): lo listo para empezar por dependencias y
//! prioridad.
//!
//! Trae antes la rama de estado ([`estado::leer_fresco`], F3-5b: solo
//! escribe `origin/taskcodetwo/tareas` y la marca de sincronizacion) y
//! calcula con [`crate::situacion`], lo mismo que `roadmap` (TASK-031 C4).
//! El orden de los hitos sale de los titulos `### Hn — titulo` de la zona
//! manual del `ROADMAP.md` de la rama de estado (D2 de TASK-030).
//!
//! Salida: `next ok listas=... en-marcha=... commit=<sha> [avisos]
//! remoto=... sincronizado=...`, con `commit=` la foto del estado usada; sin
//! red, lo ultimo traido con un aviso en stderr y codigo 0. Avisos, solo si
//! los hay:
//! `ilegibles=` (`tarea.md` que no se entienden: no se saltan en silencio),
//! `ciclos=` (las atascadas), `dependencias-inexistentes=`,
//! `depende-de-descartada=` (`A>B`), `hitos-sin-titulo=`, `duplicadas=`
//! (IDs repetidos: vale el primero) y `roadmap-roto=` (la zona manual del
//! ROADMAP, rota: D3 de TASK-031). Sin rama de estado, `rechazada`.
//!
//! Con `--personas N` (1 a [`MAX_PERSONAS`]; ADR F11-2 pieza 6, TASK-273),
//! detras de los avisos las claves del reparto en N cadenas
//! ([`crate::reparto::Reparto::con_claves`]) y, con `--json`, el objeto
//! hermano `reparto`, el mismo del contrato del panel
//! ([`situacion::reparto`]). Sin `--personas`, la salida no cambia.

use std::path::Path;

use crate::Salida;
use crate::contrato::{Informe, Resultado, corto};
use crate::estado::{self, Estado, Fallo};
use crate::git::Git;
use crate::i18n::catalogo::cli as txt_cli;
use crate::i18n::catalogo::siguiente as txt;
use crate::i18n::{Idioma, Mensaje};
use crate::reparto::Reparto;
use crate::situacion::{self, Situacion};

/// Nombre de la orden.
pub const NOMBRE: &str = "next";

/// Personas como mucho de `--personas N` (D6 del plan de TASK-273).
pub const MAX_PERSONAS: usize = 20;

/// Lee `[--personas N]`; lo demas es `uso` con su motivo.
fn personas(args: &[String]) -> Result<Option<usize>, &'static str> {
    match args {
        [] => Ok(None),
        [o, resto @ ..] if o == "--personas" => match resto {
            [] => Err("personas-sin-valor"),
            [n] => n
                .parse::<usize>()
                .ok()
                .filter(|n| (1..=MAX_PERSONAS).contains(n))
                .map(Some)
                .ok_or("personas-invalidas"),
            _ => Err("argumentos-de-mas"),
        },
        _ => Err("argumentos-de-mas"),
    }
}

/// `next [--json] [--personas N]` en la carpeta actual (sin `--json`, que
/// quita `lib.rs`). Si no se pudo traer la rama de estado, el aviso va tras
/// la linea (o en `avisos_persona`) con codigo 0, junto al de las tareas
/// sin zonas del reparto.
pub fn orden(args: &[String], json: bool, idioma: Idioma) -> Salida {
    let n = match personas(args) {
        Ok(n) => n,
        Err(motivo) => {
            return Informe::nuevo(NOMBRE, Resultado::Uso)
                .con("motivo", motivo)
                .diagnostico(&txt::USO_NEXT)
                .salida_en(json, idioma);
        }
    };
    match std::env::current_dir() {
        Ok(dir) => {
            let r = siguiente(&Git::nuevo(), &dir, crate::fecha::ahora(), n);
            let mut s = r.informe.salida_en(json, idioma);
            if s.codigo != 0 {
                return s;
            }
            let mut avisos: Vec<Mensaje> = r.aviso.into_iter().collect();
            if let Some(reparto) = r.reparto {
                if json {
                    s.con_hermano_json(
                        "reparto",
                        serde_json::to_value(&reparto).unwrap_or_default(),
                    );
                }
                avisos.extend(reparto.avisos());
            }
            let ia = crate::idioma_de_avisos(json, idioma);
            s.con_avisos(
                &avisos.iter().map(|a| a.texto(ia)).collect::<Vec<_>>(),
                json,
            )
        }
        Err(e) => Informe::nuevo(NOMBRE, Resultado::Error)
            .diagnostico(Mensaje::nuevo(&txt_cli::CARPETA_ACTUAL).con("error", e.to_string()))
            .salida_en(json, idioma),
    }
}

/// `next` sobre el estado recien traido al clon de `dir` (F3-5b).
pub fn siguiente_en(g: &Git, dir: &Path) -> Informe {
    siguiente(g, dir, crate::fecha::ahora(), None).informe
}

/// Lo que sale de `next`: el informe (con `remoto=` y `sincronizado=`), el
/// aviso de frescura si no se pudo traer, y el reparto si se pidio.
struct Siguiente {
    informe: Informe,
    aviso: Option<Mensaje>,
    reparto: Option<Reparto>,
}

/// `next` tras traer la rama de estado; con `personas`, tambien el reparto
/// en esas cadenas sobre la misma foto.
fn siguiente(g: &Git, dir: &Path, ahora: u64, personas: Option<usize>) -> Siguiente {
    let (vista, frescura) = match estado::leer_fresco(g, dir, ahora) {
        Ok(v) => v,
        Err(i) => {
            return Siguiente {
                informe: i.renombrado(NOMBRE),
                aviso: None,
                reparto: None,
            };
        }
    };
    let aviso = frescura.aviso(ahora);
    let commit = vista.commit().map(corto).unwrap_or_default();
    let (informe, reparto) = match calcular(&vista).and_then(|c| c.con_reparto(&vista, personas)) {
        Ok((c, r)) => (frescura.anotar(c.informe(&commit, r.as_ref())), r),
        Err(f) => (f.informe(NOMBRE), None),
    };
    Siguiente {
        informe,
        aviso,
        reparto,
    }
}

/// Lo que se calcula sobre el estado: la [`Situacion`] comun con `roadmap`.
#[derive(Debug, Default)]
struct Calculo(Situacion);

impl Calculo {
    /// El calculo y, con `personas`, su reparto ([`situacion::reparto`]).
    fn con_reparto(
        self,
        estado: &dyn Estado,
        personas: Option<usize>,
    ) -> Result<(Self, Option<Reparto>), Fallo> {
        let r = match personas {
            Some(n) => Some(situacion::reparto(estado, &self.0, n)?),
            None => None,
        };
        Ok((self, r))
    }

    /// La linea de `next`; con `reparto`, sus claves detras de los avisos.
    fn informe(self, commit: &str, reparto: Option<&Reparto>) -> Informe {
        let roto = self.0.roadmap_roto();
        let s = self.0;
        let a = s.orden.avisos;
        let mut i = Informe::nuevo(NOMBRE, Resultado::Ok)
            .con_lista("listas", s.listas)
            .con_lista("en-marcha", s.en_marcha)
            .con("commit", commit);
        let hitos: Vec<String> = a.hitos_sin_titulo.iter().map(|h| format!("H{h}")).collect();
        for (clave, v) in [
            ("ilegibles", s.ilegibles),
            ("ciclos", s.orden.atascadas),
            ("dependencias-inexistentes", a.dependencias_inexistentes),
            ("depende-de-descartada", a.depende_de_descartada),
            ("hitos-sin-titulo", hitos),
            ("duplicadas", a.duplicadas),
        ] {
            if !v.is_empty() {
                i = i.con_lista(clave, v);
            }
        }
        // D3 de TASK-031: la zona manual rota se avisa.
        if let Some(r) = roto {
            i = i.con("roadmap-roto", r.motivo());
        }
        match reparto {
            Some(r) => r.con_claves(i),
            None => i,
        }
    }
}

/// El informe de `next` sobre `estado` con la foto `commit` (para comparar
/// con `board` y `roadmap`, TASK-032 C3a).
pub fn informe_de(estado: &dyn Estado, commit: &str) -> Result<Informe, Fallo> {
    calcular(estado).map(|c| c.informe(commit, None))
}

/// Listas, en marcha e ilegibles de `estado`.
fn calcular(estado: &dyn Estado) -> Result<Calculo, Fallo> {
    situacion::calcular(estado).map(Calculo)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::estado::prueba::EnMemoria;
    use std::collections::BTreeMap;

    fn tarea(id: &str, sprint: u32, estado: &str, deps: &[&str]) -> String {
        let mut t = crate::tarea::Tarea::nueva(id, "t", "2026-01-01");
        t.sprint = sprint;
        t.estado = estado.to_owned();
        t.dependencias = crate::prueba::cadenas(deps);
        t.escribir(&crate::tarea::Cuerpo::leer(""))
    }

    /// C4: un `tarea.md` ilegible no se salta en silencio.
    #[test]
    fn ilegible_sale_en_ilegibles() {
        let mut m = BTreeMap::new();
        m.insert(
            "TASK-001/tarea.md".into(),
            tarea("TASK-001", 1, "planificada", &[]),
        );
        m.insert("TASK-002/tarea.md".into(), "---\nid: roto\n".into());
        m.insert("TASK-003/plan.md".into(), "no es un tarea.md".into());
        let c = calcular(&EnMemoria(m));
        assert!(c.is_ok(), "{c:?}");
        let Ok(c) = c else { return };
        assert_eq!(
            c.informe("0123456789ab", None).linea(),
            // Sin ROADMAP.md vale la zona por defecto, que solo declara H0:
            // H1 va por su numero y se avisa.
            "next ok listas=TASK-001 en-marcha= commit=0123456789ab ilegibles=TASK-002 hitos-sin-titulo=H1"
        );
    }

    /// El orden de los hitos sale de la zona manual del ROADMAP.md.
    #[test]
    fn hitos_del_roadmap_de_la_rama_de_estado() {
        let mut m = BTreeMap::new();
        m.insert(
            "TASK-001/tarea.md".into(),
            tarea("TASK-001", 1, "planificada", &[]),
        );
        m.insert(
            "TASK-002/tarea.md".into(),
            tarea("TASK-002", 2, "planificada", &[]),
        );
        m.insert(
            "TASK-003/tarea.md".into(),
            tarea("TASK-003", 3, "en-curso", &[]),
        );
        m.insert(
            situacion::ROADMAP.into(),
            "<!-- manual:inicio -->\n### H2 — Dos\n### H1 — Uno\n<!-- manual:fin -->\n".into(),
        );
        let c = calcular(&EnMemoria(m.clone()));
        let Ok(c) = c else { return };
        assert_eq!(
            c.informe("0123456789ab", None).linea(),
            "next ok listas=TASK-002,TASK-001 en-marcha=TASK-003 commit=0123456789ab hitos-sin-titulo=H3"
        );
        // D3 de TASK-031: sin la marca de fin, el orden sigue (lectura
        // tolerante) y se avisa.
        m.insert(
            situacion::ROADMAP.into(),
            "<!-- manual:inicio -->\n### H2 — Dos\n### H1 — Uno\n".into(),
        );
        let c = calcular(&EnMemoria(m));
        let Ok(c) = c else { return };
        assert_eq!(
            c.informe("0123456789ab", None).linea(),
            "next ok listas=TASK-002,TASK-001 en-marcha=TASK-003 commit=0123456789ab hitos-sin-titulo=H3 roadmap-roto=sin-fin"
        );
    }

    /// TASK-121 (C4): una tarea en curso dentro de un ciclo sale en
    /// `en-marcha=` y en `ciclos=`.
    #[test]
    fn en_curso_en_ciclo_sale_en_marcha_y_en_ciclos() {
        let mut m = BTreeMap::new();
        m.insert(
            "TASK-001/tarea.md".into(),
            tarea("TASK-001", 0, "en-curso", &["TASK-002"]),
        );
        m.insert(
            "TASK-002/tarea.md".into(),
            tarea("TASK-002", 0, "planificada", &["TASK-001"]),
        );
        let c = calcular(&EnMemoria(m));
        assert!(c.is_ok(), "{c:?}");
        let Ok(c) = c else { return };
        assert_eq!(
            c.informe("0123456789ab", None).linea(),
            "next ok listas= en-marcha=TASK-001 commit=0123456789ab ciclos=TASK-001,TASK-002"
        );
    }

    /// TASK-273 C2: sin `plan-final.md` (sin zonas) las tareas chocan con
    /// todas: van en serie, la linea lo dice en `choca-con-todas=` y el
    /// aviso, en es y en en, las nombra.
    #[test]
    fn personas_sin_zonas_avisa() {
        let mut m = BTreeMap::new();
        for id in ["TASK-001", "TASK-002"] {
            m.insert(format!("{id}/tarea.md"), tarea(id, 0, "planificada", &[]));
        }
        let e = EnMemoria(m);
        let r = calcular(&e).and_then(|c| c.con_reparto(&e, Some(2)));
        let Ok((c, Some(r))) = r else {
            unreachable!("{r:?}")
        };
        assert_eq!(
            c.informe("0123456789ab", Some(&r)).linea(),
            "next ok listas=TASK-001,TASK-002 en-marcha= commit=0123456789ab personas=2 cadena-1=TASK-001 cadena-2=TASK-002 total-min=110 camino-critico-min=55 choca-con-todas=TASK-001,TASK-002"
        );
        let avisos = r.avisos();
        assert_eq!(avisos.len(), 1);
        assert_eq!(
            avisos[0].texto(Idioma::Es),
            "aviso: TASK-001, TASK-002 sin zonas en su plan (seccion ## Zonas): chocan con todas y van en serie en el reparto"
        );
        assert_eq!(
            avisos[0].texto(Idioma::En),
            "warning: TASK-001, TASK-002 without zones in their plan (section ## Zonas): they clash with all and go in series in the split"
        );
    }

    #[test]
    fn argumentos_de_mas_es_uso() {
        for (args, motivo) in [
            (&["x"][..], "argumentos-de-mas"),
            (&["--personas"][..], "personas-sin-valor"),
            (&["--personas", "0"][..], "personas-invalidas"),
            (&["--personas", "21"][..], "personas-invalidas"),
            (&["--personas", "x"][..], "personas-invalidas"),
            (&["--personas", "2", "x"][..], "argumentos-de-mas"),
        ] {
            let s = orden(&crate::prueba::cadenas(args), false, Idioma::Es);
            assert_eq!(
                (s.codigo, s.stdout.as_str()),
                (2, format!("next uso motivo={motivo}\n").as_str())
            );
        }
    }
}
