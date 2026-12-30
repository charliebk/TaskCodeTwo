//! Esqueleto «plan como dato» (F1-12 PL1) comun a `tc2 init` y `tc2
//! desinstalar` (A7-01): un inventario de solo lectura calcula el plan y la
//! ejecucion aplica ese mismo plan. Aqui va lo que no depende de la orden:
//! el rechazo previo, que no aplica nada, y el bucle que aplica en orden y
//! corta en el primer fallo. Cada orden pone su [`Paso`] (que se aplica y
//! como se aplaza) y su efecto.

use std::path::Path;

use crate::contrato::{Informe, LineaAccion};
use crate::i18n::Mensaje;

/// Una linea del plan, vista desde el bucle de aplicacion.
pub(crate) trait Paso {
    /// Se aplica al ejecutar el plan (`crea` en init, `borra` en
    /// desinstalar).
    fn aplicable(&self) -> bool;
    /// Queda `pendiente` con ese motivo.
    fn aplazar(&mut self, motivo: &str);
    /// Ruta (o ref, o nombre) de la linea.
    fn ruta(&self) -> &str;
}

/// Las decisiones de una orden, vistas desde la [`Accion`] comun.
pub trait Decision: Copy + Eq {
    /// La que se aplica al ejecutar el plan (`crea` en init, `borra` en
    /// desinstalar).
    const APLICA: Self;
    /// La que queda tras aplazar una linea aplicable.
    const PENDIENTE: Self;
    /// Valor de `decision=`.
    fn texto(self) -> &'static str;
}

/// Una linea del plan, igual en `init` y `desinstalar` (A7-01): cada orden
/// pone su decision `D`, su efecto `E` y las claves propias `X`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Accion<D, E, X> {
    /// Ruta, ref o nombre.
    pub ruta: String,
    /// Que es: `config`, `binario`, `worktree-estado`...
    pub clase: &'static str,
    /// De quien es.
    pub dueno: &'static str,
    /// Que se hace.
    pub decision: D,
    /// Por que (si no es evidente).
    pub motivo: Option<String>,
    /// La orden de la persona.
    pub orden: Option<String>,
    /// Lo que se hace al aplicar.
    pub(crate) efecto: E,
    /// Lo propio de cada orden.
    pub(crate) extra: X,
}

impl<D: Decision, E: Default, X: Default> Accion<D, E, X> {
    /// Linea informativa sin efecto.
    pub(crate) fn nueva(
        ruta: impl Into<String>,
        clase: &'static str,
        dueno: &'static str,
        decision: D,
    ) -> Self {
        Self {
            ruta: ruta.into(),
            clase,
            dueno,
            decision,
            motivo: None,
            orden: None,
            efecto: E::default(),
            extra: X::default(),
        }
    }

    /// Accion de la 2.0 que se aplica, con su efecto.
    pub(crate) fn con_efecto(ruta: impl Into<String>, clase: &'static str, efecto: E) -> Self {
        let mut a = Self::nueva(ruta, clase, "taskcodetwo", D::APLICA);
        a.efecto = efecto;
        a
    }

    #[must_use]
    pub(crate) fn motivo(mut self, m: impl Into<String>) -> Self {
        self.motivo = Some(m.into());
        self
    }

    #[must_use]
    pub(crate) fn orden(mut self, o: impl Into<String>) -> Self {
        self.orden = Some(o.into());
        self
    }
}

impl<D: Decision, E, X> Accion<D, E, X> {
    /// Formato comun de [`LineaAccion`]: `motivo` y `orden`, y detras las
    /// claves `mas` de la orden.
    pub(crate) fn comun<R>(
        &self,
        mas: &[(&str, Option<&str>)],
        f: impl Fn(&LineaAccion<'_>) -> R,
    ) -> R {
        let extra = [
            &[
                ("motivo", self.motivo.as_deref()),
                ("orden", self.orden.as_deref()),
            ][..],
            mas,
        ]
        .concat();
        f(&LineaAccion {
            ruta: &self.ruta,
            clase: self.clase,
            dueno: self.dueno,
            decision: self.decision.texto(),
            extra: &extra,
        })
    }
}

impl<D: Decision, E, X> Paso for Accion<D, E, X> {
    fn aplicable(&self) -> bool {
        self.decision == D::APLICA
    }
    fn aplazar(&mut self, motivo: &str) {
        self.decision = D::PENDIENTE;
        self.motivo = Some(motivo.to_owned());
    }
    fn ruta(&self) -> &str {
        &self.ruta
    }
}

/// Resultado de una orden: las acciones (ya aplicadas, salvo con
/// `--simular`) y la linea final.
#[derive(Debug, Clone)]
pub struct Hecho<A> {
    /// Una por artefacto.
    pub acciones: Vec<A>,
    /// La linea de contrato final.
    pub informe: Informe,
}

impl<A> Hecho<A> {
    pub(crate) fn solo(informe: Informe) -> Self {
        Self {
            acciones: Vec::new(),
            informe,
        }
    }
}

/// El plan no se aplica: lo que se habria hecho queda `pendiente
/// motivo=no-aplicada`, y el resumen no cuenta lo que no se hizo.
pub(crate) fn rechazar<P: Paso>(acciones: &mut [P]) {
    for a in acciones.iter_mut().filter(|a| a.aplicable()) {
        a.aplazar("no-aplicada");
    }
}

/// Aplica en orden las lineas aplicables con `aplicar`. En el primer fallo
/// esa linea queda `pendiente motivo=error` y las de detras `pendiente
/// motivo=no-aplicada`, sin intentarlas. Devuelve la ruta y el error del
/// fallo, si lo hubo.
pub(crate) fn aplicar_en_orden<P: Paso, E>(
    acciones: &mut [P],
    mut aplicar: impl FnMut(&P) -> Result<(), E>,
) -> Option<(String, E)> {
    let mut fallo = None;
    for a in acciones.iter_mut().filter(|a| a.aplicable()) {
        if fallo.is_some() {
            a.aplazar("no-aplicada");
            continue;
        }
        if let Err(e) = aplicar(a) {
            a.aplazar("error");
            fallo = Some((a.ruta().to_owned(), e));
        }
    }
    fallo
}

/// El hash de un plan como dato: sha256, en hexadecimal, de sus lineas
/// (las JSON de sus acciones) unidas por `\n`. El de `actualizar` (sin las
/// lineas del estado real), el de su recuperacion del legado y el de `init`
/// (TASK-292): lo que pinta
/// `--simular` y lo que `--plan <hash>` exige.
pub(crate) fn hash_de_lineas(lineas: &[String]) -> String {
    distribucion::sha256::hex(lineas.join("\n").as_bytes())
}

/// `rechazada motivo=plan-distinto plan=<plan> esperado=<esperado>` de `op`:
/// el plan recalculado (`plan`) ya no es el de `--simular` (`esperado`). El
/// de `actualizar --plan` y el de `init --plan --confirmar so` (TASK-292).
pub(crate) fn plan_distinto(op: &str, plan: &str, esperado: &str) -> Informe {
    Informe::nuevo(op, crate::contrato::Resultado::Rechazada)
        .con("motivo", "plan-distinto")
        .con("plan", plan)
        .con("esperado", esperado)
        .diagnostico(
            Mensaje::nuevo(&crate::i18n::catalogo::actualizar::PLAN_DISTINTO)
                .con("esperado", esperado),
        )
}

/// Error de fuera de `tc2` (el sistema de ficheros, git) para el hueco
/// `{error}` de `FALLO_AL_APLICAR`: se muestra tal cual, sin nada que
/// traducir alrededor (A7-07).
pub(crate) fn externo(e: impl std::fmt::Display) -> Mensaje {
    Mensaje::externo(e.to_string())
}

/// Ruta como texto para la linea, con un solo separador: el del sistema en
/// que corre `tc2` ([`Sistema::ruta`]).
pub(crate) fn t(p: &Path) -> String {
    crate::instalacion::Sistema::actual().ruta(p)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Decision de prueba: aplica `Hacer`, aplaza a `Luego`.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum D {
        Hacer,
        Nada,
        Luego,
    }

    impl Decision for D {
        const APLICA: Self = Self::Hacer;
        const PENDIENTE: Self = Self::Luego;
        fn texto(self) -> &'static str {
            match self {
                Self::Hacer => "hacer",
                Self::Nada => "nada",
                Self::Luego => "luego",
            }
        }
    }

    type A = Accion<D, (), ()>;

    fn linea(ruta: &'static str, d: D) -> A {
        A::nueva(ruta, "prueba", "taskcodetwo", d)
    }

    fn plan() -> Vec<A> {
        vec![
            linea("a", D::Hacer),
            linea("b", D::Nada),
            linea("c", D::Hacer),
            linea("d", D::Hacer),
        ]
    }

    /// Tras el primer fallo, la que falla queda `error` y lo de detras
    /// `no-aplicada` sin intentarse; lo no aplicable no se toca.
    #[test]
    fn corta_en_el_primer_fallo() {
        let mut v = plan();
        let mut intentadas = Vec::new();
        let fallo = aplicar_en_orden(&mut v, |l| {
            intentadas.push(l.ruta.clone());
            if l.ruta == "c" { Err("roto") } else { Ok(()) }
        });
        assert_eq!(fallo, Some(("c".to_owned(), "roto")));
        assert_eq!(intentadas, ["a", "c"]);
        assert_eq!(
            v,
            [
                linea("a", D::Hacer),
                linea("b", D::Nada),
                linea("c", D::Luego).motivo("error"),
                linea("d", D::Luego).motivo("no-aplicada"),
            ]
        );
        let mut v = plan();
        assert_eq!(aplicar_en_orden(&mut v, |_| Ok::<(), ()>(())), None);
        assert_eq!(v, plan());
    }

    /// `rechazar` aplaza solo las aplicables, sin aplicar nada.
    #[test]
    fn rechazar_aplaza_las_aplicables() {
        let mut v = plan();
        rechazar(&mut v);
        let no = |r| linea(r, D::Luego).motivo("no-aplicada");
        assert_eq!(v, [no("a"), linea("b", D::Nada), no("c"), no("d")]);
    }

    /// TASK-292 (R10, dorado): el hash de un plan es el sha256 de sus lineas
    /// unidas por `\n`, el valor de siempre de `actualizar`.
    #[test]
    fn hash_de_lineas_dorado() {
        assert_eq!(
            hash_de_lineas(&["a".to_owned(), "b".to_owned()]),
            "7e18f737311b2dc3b2f269dd78396b0351f14fb66efa879f768cb23181883c78"
        );
        assert_eq!(
            hash_de_lineas(&[]),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        let i = plan_distinto("init", "p", "e");
        assert_eq!(
            i.linea(),
            "init rechazada motivo=plan-distinto plan=p esperado=e"
        );
    }

    /// `comun` pone `motivo` y `orden` y detras las claves de la orden.
    #[test]
    fn comun_lleva_motivo_orden_y_las_claves_de_la_orden() {
        let a = linea("x", D::Hacer).motivo("m").orden("o");
        assert_eq!(
            a.comun(&[("sha", Some("abc"))], |l| l.texto()),
            "accion ruta=x clase=prueba dueno=taskcodetwo decision=hacer motivo=m orden=o sha=abc"
        );
    }
}
