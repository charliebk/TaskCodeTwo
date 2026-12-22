//! Que toca con una tarea, deducido de lo observado (F4-4): pura, sin E/S.
//! El orquestador no guarda «paso actual»: cada llamada lo vuelve a deducir
//! del estado real (riesgos y arquitectura del plan de TASK-039).

use crate::carril::{Carril, Fase};
use crate::config::ModoFlujo;
use crate::tarea::{
    Cuerpo, DESCARTADA, EN_CURSO, EN_DISENO, EN_REVISION, PLANIFICADA, TERMINADA, Tarea,
};

/// Trabajo que el orquestador delega en quien lo llama (un agente).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Delegado {
    /// Redactar el plan (las peticiones de la ronda).
    Diseno,
    /// Implementar en el worktree y hacer commit.
    Implementacion,
    /// Corregir los hallazgos de la revision y hacer commit.
    Correccion,
    /// Revisar el head en local y guardarlo con `review --informe`
    /// (TASK-209b, modo sin puertas): no hay check que esperar.
    Local,
}

impl Delegado {
    /// Nombre en la clave `delegar=`.
    pub fn nombre(self) -> &'static str {
        match self {
            Self::Diseno => "diseno",
            Self::Implementacion => "implementacion",
            Self::Correccion => "correccion",
            Self::Local => "local",
        }
    }

    /// Fase en la que trabaja.
    pub fn fase(self) -> Fase {
        match self {
            Self::Diseno => Fase::Plan,
            Self::Implementacion => Fase::Start,
            Self::Correccion | Self::Local => Fase::Review,
        }
    }
}

/// Lo que toca.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Paso {
    /// Lanzar la orden de la fase (`plan`, `start` o `review`) si
    /// [`crate::carril::accion`] lo deja.
    Orden(Fase),
    /// Delegar trabajo.
    Delegar(Delegado),
    /// Una puerta de la persona (`approve`): la resuelve `accion`.
    Puerta(Fase),
    /// Nada que hacer: el motivo.
    Parar(&'static str),
}

/// Lo observado de una tarea.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Observado<'a> {
    /// `estado:` de la tarea.
    pub estado: &'a str,
    /// Si la ultima fila de pausa o reanudar es una pausa.
    pub en_pausa: bool,
    /// `plan-final.md` existe y no es el esqueleto de `plan`.
    pub plan_redactado: bool,
    /// `plan_aprobado:` de la tarea.
    pub plan_aprobado: bool,
    /// La politica exige plan aprobado.
    pub exige_plan: bool,
    /// El worktree de la tarea esta registrado.
    pub con_worktree: bool,
    /// Lo que se perderia al dejarlo ([`crate::git::worktree_publicado`]):
    /// `cambios-sin-guardar`, `sin-rama` o `sin-publicar`.
    pub worktree: Option<&'static str>,
    /// La rama cambia algun fichero frente a su base
    /// ([`crate::tarea::base_de`]).
    pub con_commits: bool,
}

/// El paso que toca (D2 de TASK-039: el fin del trabajo delegado se deduce
/// de los commits; un worktree con cambios sin guardar para, nunca se hace
/// `git add`, RF-23).
pub fn paso_de(o: &Observado<'_>) -> Paso {
    match o.estado {
        TERMINADA => return Paso::Parar("terminada"),
        DESCARTADA => return Paso::Parar("descartada"),
        _ if o.en_pausa => return Paso::Parar("pausada"),
        _ => {}
    }
    match o.estado {
        PLANIFICADA => Paso::Orden(Fase::Plan),
        EN_DISENO if !o.plan_redactado => Paso::Delegar(Delegado::Diseno),
        EN_DISENO if o.exige_plan && !o.plan_aprobado => Paso::Puerta(Fase::Approve),
        EN_DISENO => Paso::Orden(Fase::Start),
        EN_CURSO | EN_REVISION => match o.worktree {
            // `start` repetido crea lo que falte (C2 de TASK-033).
            _ if !o.con_worktree && o.estado == EN_CURSO => Paso::Orden(Fase::Start),
            _ if !o.con_worktree => Paso::Parar("sin-worktree"),
            Some("cambios-sin-guardar") => Paso::Parar("worktree-sucio"),
            Some("sin-rama") => Paso::Parar("sin-rama"),
            _ if o.estado == EN_CURSO && !o.con_commits => Paso::Delegar(Delegado::Implementacion),
            _ => Paso::Orden(Fase::Review),
        },
        _ => Paso::Parar("estado-no-valido"),
    }
}

/// La puerta de la persona en la que espera una tarea (TASK-244, bandeja
/// `pendiente_de_ti` del panel), sin red: `approve` es el [`Paso::Puerta`] de
/// [`paso_de`]; `merge-pr` es la que `tras_review` da con la revision en
/// verde, que aqui se sabe por el informe guardado del head
/// (`revision_verde`) en una tarea en revision y sin pausa.
pub fn puerta_de(o: &Observado<'_>, revision_verde: bool) -> Option<Fase> {
    if let Paso::Puerta(f) = paso_de(o) {
        return Some(f);
    }
    (o.estado == EN_REVISION && !o.en_pausa && revision_verde).then_some(Fase::MergePr)
}

/// La fase de la linea para un paso en `estado`.
pub fn fase_de(p: Paso, estado: &str) -> Fase {
    match p {
        Paso::Orden(f) | Paso::Puerta(f) => f,
        Paso::Delegar(d) => d.fase(),
        Paso::Parar(_) => match estado {
            PLANIFICADA | EN_DISENO => Fase::Plan,
            EN_CURSO => Fase::Start,
            EN_REVISION => Fase::Review,
            _ => Fase::MergePr,
        },
    }
}

/// Lo que congelo `tc2 plan` y necesita el encadenado: carril declarado,
/// modo y la seleccion de F4-6 (RR-17). Falla cerrado: una tarea sin
/// `carril:` (formato de la 0.16 o anterior a F4-1), sin modo congelado por
/// tc2 (una fila `plan` de la 0.16 no vale) o sin `roles.*` con modelo no
/// se encadena: el modelo no se elige «a ojo», ni con `modelo_sugerido`.
pub fn congelado(t: &Tarea, cuerpo: &Cuerpo) -> Result<(Carril, ModoFlujo), &'static str> {
    let carril = t
        .carril
        .as_deref()
        .and_then(Carril::desde)
        .ok_or("sin-carril")?;
    let modo = crate::plan::operacion::modo_congelado(cuerpo)
        .as_deref()
        .and_then(ModoFlujo::desde)
        .ok_or("sin-modo-congelado")?;
    // La plantilla de F1-9 ya trae `implementacion.modelo: sonnet`: la
    // seleccion de F4-6 se reconoce por sus reglas (como `approve`).
    let i = &t.roles.implementacion;
    if t.roles.diseno.reglas.is_empty() || i.reglas.is_empty() || i.modelo.is_none() {
        return Err("sin-roles");
    }
    Ok((carril, modo))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tarea::Transicion;

    fn obs(estado: &str) -> Observado<'_> {
        Observado {
            estado,
            en_pausa: false,
            plan_redactado: true,
            plan_aprobado: false,
            exige_plan: false,
            con_worktree: true,
            worktree: None,
            con_commits: true,
        }
    }

    /// El recorrido de un fix y las paradas de los datos observados.
    #[test]
    fn paso_por_estado() {
        let casos: [(Observado<'_>, Paso); 14] = [
            (obs(PLANIFICADA), Paso::Orden(Fase::Plan)),
            (
                Observado {
                    plan_redactado: false,
                    ..obs(EN_DISENO)
                },
                Paso::Delegar(Delegado::Diseno),
            ),
            (obs(EN_DISENO), Paso::Orden(Fase::Start)),
            (
                Observado {
                    exige_plan: true,
                    ..obs(EN_DISENO)
                },
                Paso::Puerta(Fase::Approve),
            ),
            (
                Observado {
                    exige_plan: true,
                    plan_aprobado: true,
                    ..obs(EN_DISENO)
                },
                Paso::Orden(Fase::Start),
            ),
            (
                Observado {
                    con_commits: false,
                    worktree: Some("sin-publicar"),
                    ..obs(EN_CURSO)
                },
                Paso::Delegar(Delegado::Implementacion),
            ),
            (obs(EN_CURSO), Paso::Orden(Fase::Review)),
            (
                Observado {
                    worktree: Some("cambios-sin-guardar"),
                    ..obs(EN_CURSO)
                },
                Paso::Parar("worktree-sucio"),
            ),
            (
                Observado {
                    worktree: Some("cambios-sin-guardar"),
                    ..obs(EN_REVISION)
                },
                Paso::Parar("worktree-sucio"),
            ),
            (
                Observado {
                    con_worktree: false,
                    ..obs(EN_CURSO)
                },
                Paso::Orden(Fase::Start),
            ),
            (
                Observado {
                    worktree: Some("sin-publicar"),
                    ..obs(EN_REVISION)
                },
                Paso::Orden(Fase::Review),
            ),
            (obs(TERMINADA), Paso::Parar("terminada")),
            (
                Observado {
                    en_pausa: true,
                    ..obs(EN_CURSO)
                },
                Paso::Parar("pausada"),
            ),
            (obs("otro"), Paso::Parar("estado-no-valido")),
        ];
        for (o, esperado) in casos {
            assert_eq!(paso_de(&o), esperado, "{o:?}");
        }
        assert_eq!(fase_de(Paso::Parar("x"), EN_REVISION), Fase::Review);
        assert_eq!(
            fase_de(Paso::Delegar(Delegado::Correccion), ""),
            Fase::Review
        );
        // TASK-209b: la revision local se delega en la fase de revision.
        assert_eq!(Delegado::Local.nombre(), "local");
        assert_eq!(fase_de(Paso::Delegar(Delegado::Local), ""), Fase::Review);
    }

    /// TASK-244: las puertas de la persona sin red. `approve` es el
    /// `Paso::Puerta` de `paso_de`; `merge-pr`, una tarea en revision sin
    /// pausa con el informe verde del head; nada mas es puerta.
    #[test]
    fn puerta_de_es_approve_o_merge_pr() {
        let aprobar = Observado {
            exige_plan: true,
            ..obs(EN_DISENO)
        };
        assert_eq!(puerta_de(&aprobar, false), Some(Fase::Approve));
        assert_eq!(
            puerta_de(&obs(EN_DISENO), false),
            None,
            "sin plan exigido no hay puerta"
        );
        assert_eq!(puerta_de(&obs(EN_REVISION), true), Some(Fase::MergePr));
        assert_eq!(puerta_de(&obs(EN_REVISION), false), None);
        let pausada = Observado {
            en_pausa: true,
            ..obs(EN_REVISION)
        };
        assert_eq!(puerta_de(&pausada, true), None);
        for estado in [PLANIFICADA, EN_CURSO, TERMINADA, DESCARTADA] {
            assert_eq!(puerta_de(&obs(estado), true), None, "{estado}");
        }
    }

    fn fila(modo: &str, version: &str) -> Transicion<'static> {
        Transicion {
            fecha: "2026-11-22T20:54:40Z",
            fase: "plan",
            modo: if modo == "automatico" {
                "automatico"
            } else {
                "manual"
            },
            decidido_por: "persona",
            version: if version == "0.16.1" {
                "0.16.1"
            } else {
                crate::VERSION
            },
        }
    }

    /// Criterio 2 de TASK-039: una tarea sin `carril:`, sin `roles.*` o con
    /// el modo congelado por la 0.16 no se encadena, con su motivo.
    #[test]
    fn congelado_falla_cerrado() {
        let mut t = Tarea::nueva("TASK-001", "Uno", "2026-11-01");
        let mut c = Cuerpo::plantilla();
        assert_eq!(congelado(&t, &c), Err("sin-carril"));
        t.carril = Some("fix".to_owned());
        assert_eq!(congelado(&t, &c), Err("sin-modo-congelado"));
        c.anadir_transicion(&fila("automatico", "0.16.1"));
        assert_eq!(congelado(&t, &c), Err("sin-modo-congelado"));
        c.anadir_transicion(&fila("automatico", "tc2"));
        assert_eq!(congelado(&t, &c), Err("sin-roles"));
        // La plantilla trae `implementacion.modelo: sonnet` sin seleccion.
        assert_eq!(t.roles.implementacion.modelo.as_deref(), Some("sonnet"));
        t.roles.diseno.reglas = vec!["M02".to_owned()];
        assert_eq!(congelado(&t, &c), Err("sin-roles"));
        t.roles.implementacion.reglas = vec!["M02".to_owned()];
        assert_eq!(congelado(&t, &c), Ok((Carril::Fix, ModoFlujo::Automatico)));
        t.roles.implementacion.modelo = None;
        assert_eq!(congelado(&t, &c), Err("sin-roles"));
        t.roles.implementacion.modelo = Some("sonnet".to_owned());
        t.carril = Some("release".to_owned());
        assert_eq!(congelado(&t, &c), Err("sin-carril"));
    }
}
