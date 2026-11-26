//! Las operaciones con dueno de la rama de estado (grupo «operacion con
//! dueno» de la auditoria 4D): lo que comparten `review`, `plan`, `approve`,
//! `start`, `descartar`, `pausa`, `reanudar`, `liberar` y `reasignar` sobre
//! una tarea que lleva una persona.

use std::cell::RefCell;

use super::lectura::Estado;
use super::tareas::{de_otra_persona, tarea_de};
use super::transaccion::Fallo;
use crate::contrato::{Informe, Resultado};
use crate::i18n::Texto;
use crate::tarea::{Asignado, Cuerpo, Tarea};

/// El login de quien lleva la tarea si el ultimo intento de una operacion
/// con dueno la rechazo por ser de otra persona (4D-15): el unico estado
/// que comparten esas operaciones entre intentos.
#[derive(Debug, Default)]
pub struct Dueno(RefCell<Option<String>>);

impl Dueno {
    /// Sin dueno: al empezar cada intento.
    pub fn limpiar(&self) {
        self.guardar(None);
    }

    /// Guarda `login` (o ninguno).
    pub fn guardar(&self, login: Option<String>) {
        *self.0.borrow_mut() = login;
    }

    /// El login guardado en el ultimo intento.
    pub fn login(&self) -> Option<String> {
        self.0.borrow().clone()
    }
}

/// La tarea `id` de `estado`, si `quien` puede cambiarla con `orden` (A8-07,
/// D2 de TASK-034): la lleva el o nadie. El preambulo comun de
/// [`super::Operacion::aplicar`] en las operaciones con dueno: limpia
/// `dueno` (la operacion se re-ejecuta en cada intento), lee la tarea y, si
/// la lleva otra persona, guarda su login en `dueno` y la rechaza con `ajena`
/// (motivo y texto de la orden), o con `asignado-heredado` si es un texto de
/// la 0.16.
pub fn tarea_propia(
    estado: &dyn Estado,
    id: &str,
    quien: &Asignado,
    orden: &str,
    ajena: (&str, &'static Texto),
    dueno: &Dueno,
) -> Result<(Tarea, Cuerpo), Fallo> {
    dueno.limpiar();
    let (t, c) = tarea_de(estado, id)?;
    if let Some((fallo, login)) = de_otra_persona(id, t.asignado_a.as_ref(), quien, orden, ajena) {
        dueno.guardar(login);
        return Err(fallo);
    }
    Ok((t, c))
}

/// La anotacion de una operacion con dueno (A8-19):
/// `<orden>|<id>|<cuenta>|<login>[|<resto>]`. Se escribe y se lee solo
/// aqui; cada operacion interpreta su `resto` (el instante, el motivo, el
/// carril...), que puede llevar `|`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnotacionConDueno<'a> {
    /// Nombre de la operacion (`start`, `review`, `descartar`...).
    pub orden: &'a str,
    /// La tarea (en `approve-hito`, el numero del hito; [`Self::leer`] lo
    /// lee igual).
    pub id: &'a str,
    /// Quien la lanza.
    pub asignado: Asignado,
    /// Lo que anade la operacion, si anade algo.
    pub resto: Option<&'a str>,
}

impl<'a> AnotacionConDueno<'a> {
    /// La linea de la anotacion.
    pub fn escribir(&self) -> String {
        let mut s = format!(
            "{}|{}|{}|{}",
            self.orden,
            self.id,
            self.asignado.id().unwrap_or_default(),
            self.asignado.login().unwrap_or_default()
        );
        if let Some(r) = self.resto {
            s.push('|');
            s.push_str(r);
        }
        s
    }

    /// La anotacion de `a`, si tiene la forma: un ID de tarea (en
    /// `approve-hito`, el numero del hito tal como lo escribe
    /// [`crate::plan::AprobarHito`]), una cuenta numerica y un login que
    /// valen ([`Asignado::persona`]). `None` si no.
    pub fn leer(a: &'a str) -> Option<Self> {
        let mut partes = a.splitn(5, '|');
        let orden = partes.next()?;
        let id = partes.next()?;
        let cuenta: u64 = partes.next()?.parse().ok()?;
        let asignado = Asignado::persona(cuenta, partes.next()?)?;
        let id_vale = if orden == crate::plan::aprobar::NOMBRE_HITO {
            id.parse::<u32>().is_ok_and(|n| n.to_string() == id)
        } else {
            crate::tarea::id_valido(id)
        };
        id_vale.then_some(Self {
            orden,
            id,
            asignado,
            resto: partes.next(),
        })
    }
}

/// Un rechazo con lo que sabe la operacion (A8-09): el login de quien lleva
/// la tarea (`asignado=`) o el arreglo de una tarea de la 0.16
/// ([`con_arreglo`]). Cualquier otro resultado queda como esta.
pub fn con_dueno(mut i: Informe, dueno: Option<String>) -> Informe {
    if i.resultado != Resultado::Rechazada {
        return i;
    }
    if let (Some("de-otra-persona"), Some(l)) = (i.valor("motivo"), dueno) {
        i = i.con("asignado", l);
    }
    con_arreglo(i)
}

/// Un rechazo `motivo=formato-1` (una tarea de la 0.16) con su arreglo,
/// `arreglo=tc2 actualizar`. Se decide solo aqui para todas las ordenes;
/// cualquier otro informe queda como esta.
pub fn con_arreglo(i: Informe) -> Informe {
    if i.resultado == Resultado::Rechazada && i.valor("motivo") == Some("formato-1") {
        i.con("arreglo", "tc2 actualizar")
    } else {
        i
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ciclo::prueba::{Extra, md};
    use crate::estado::prueba::estado;

    /// A8-19: ida y vuelta de la operacion entera, sin `resto`, con uno y con
    /// uno que lleva `|`; las anotaciones malas no se leen.
    #[test]
    fn anotacion_con_dueno_ida_y_vuelta() {
        let ana = Asignado::persona(7, "ana").unwrap_or_else(|| unreachable!());
        for resto in [None, Some("1794910830"), Some(""), Some("por | esto")] {
            let a = AnotacionConDueno {
                orden: "descartar",
                id: "TASK-001",
                asignado: ana.clone(),
                resto,
            };
            let texto = a.escribir();
            assert_eq!(AnotacionConDueno::leer(&texto), Some(a), "{texto}");
        }
        let a = AnotacionConDueno {
            orden: "start",
            id: "TASK-012",
            asignado: ana,
            resto: Some("x|y"),
        };
        assert_eq!(a.escribir(), "start|TASK-012|7|ana|x|y");
        for mala in [
            "start|TASK-1|7|ana",
            "start|TASK-001|x|ana",
            "start|TASK-001|0|ana",
            "start|TASK-001|7|",
            "start|TASK-001|7",
            "start",
        ] {
            assert_eq!(AnotacionConDueno::leer(mala), None, "{mala}");
        }
    }

    /// A8-07: la propia o sin dueno se lee; la ajena guarda el login y se
    /// rechaza con el motivo de la orden; la heredada y la inexistente no
    /// dejan dueno, tampoco el de un intento anterior.
    #[test]
    fn tarea_propia_ajena_heredada_e_inexistente() {
        let ana = Asignado::persona(7, "ana").unwrap_or_else(|| unreachable!());
        let beto = Asignado::persona(9, "beto");
        let heredado = md("TASK-003", "en-curso", None, Extra::default())
            .replace("asignado_a: null", "asignado_a: \"ana@x.com\"");
        let s = estado(&[
            (
                "TASK-001",
                md("TASK-001", "en-curso", Some(ana.clone()), Extra::default()),
            ),
            (
                "TASK-002",
                md("TASK-002", "en-curso", beto, Extra::default()),
            ),
            ("TASK-003", heredado),
            (
                "TASK-004",
                md("TASK-004", "en-curso", None, Extra::default()),
            ),
        ]);
        let ajena = ("de-otra", &crate::i18n::catalogo::plan::DE_OTRA_PERSONA);
        let dueno = Dueno::default();
        let leer = |id: &str| tarea_propia(&s, id, &ana, "plan", ajena, &dueno);
        let motivo = |r: Result<(Tarea, Cuerpo), Fallo>| match r {
            Err(Fallo::Rechazada { motivo, .. }) => motivo,
            otro => format!("{otro:?}"),
        };
        assert_eq!(
            leer("TASK-001").map(|(t, _)| t.id).ok().as_deref(),
            Some("TASK-001")
        );
        assert_eq!(dueno.login(), None);
        assert_eq!(motivo(leer("TASK-002")), "de-otra");
        assert_eq!(dueno.login().as_deref(), Some("beto"));
        assert_eq!(motivo(leer("TASK-003")), "asignado-heredado");
        assert_eq!(dueno.login(), None);
        dueno.guardar(Some("beto".to_owned()));
        assert_eq!(motivo(leer("TASK-009")), "no-existe");
        assert_eq!(dueno.login(), None);
        dueno.guardar(Some("beto".to_owned()));
        assert!(leer("TASK-004").is_ok());
        assert_eq!(dueno.login(), None);
    }

    /// TASK-155 (4D-15): `Dueno` empieza sin login, guarda el que le dan
    /// (tambien ninguno), lo devuelve las veces que se pida y se limpia.
    #[test]
    fn dueno_limpia_guarda_y_devuelve_el_login() {
        let d = Dueno::default();
        assert_eq!(d.login(), None);
        d.guardar(Some("beto".to_owned()));
        assert_eq!(d.login().as_deref(), Some("beto"));
        assert_eq!(d.login().as_deref(), Some("beto"));
        d.limpiar();
        assert_eq!(d.login(), None);
        d.guardar(Some("ana".to_owned()));
        d.guardar(None);
        assert_eq!(d.login(), None);
    }

    /// A8-09: `asignado=` solo en un rechazo `de-otra-persona` con dueno; el
    /// arreglo de `formato-1`; lo demas, sin tocar.
    #[test]
    fn rechazo_con_lo_que_sabe_la_operacion() {
        let rechazo = |m: &str| Informe::nuevo("plan", Resultado::Rechazada).con("motivo", m);
        let ana = || Some("ana".to_owned());
        assert_eq!(
            con_dueno(rechazo("de-otra-persona"), ana()).linea(),
            "plan rechazada motivo=de-otra-persona asignado=ana"
        );
        assert_eq!(
            con_dueno(rechazo("de-otra-persona"), None).linea(),
            "plan rechazada motivo=de-otra-persona"
        );
        assert_eq!(
            con_dueno(rechazo("formato-1"), ana()).linea(),
            "plan rechazada motivo=formato-1 arreglo=tc2%20actualizar"
        );
        assert_eq!(
            con_dueno(rechazo("no-existe"), ana()).linea(),
            "plan rechazada motivo=no-existe"
        );
        let error = Informe::nuevo("plan", Resultado::Error).con("motivo", "de-otra-persona");
        assert_eq!(
            con_dueno(error, ana()).linea(),
            "plan error motivo=de-otra-persona"
        );
    }

    /// TASK-151 (4D-03): en `approve-hito` el id es el numero del hito y se
    /// lee; en las demas ordenes un numero no es un ID de tarea.
    #[test]
    fn anotacion_de_approve_hito_ida_y_vuelta() {
        let ana = Asignado::persona(7, "ana").unwrap_or_else(|| unreachable!());
        let a = AnotacionConDueno {
            orden: "approve-hito",
            id: "4",
            asignado: ana,
            resto: None,
        };
        assert_eq!(a.escribir(), "approve-hito|4|7|ana");
        assert_eq!(AnotacionConDueno::leer("approve-hito|4|7|ana"), Some(a));
        for mala in [
            "start|4|7|ana",
            "approve|4|7|ana",
            "approve-hito|TASK-004|7|ana",
            "approve-hito|04|7|ana",
            "approve-hito|+4|7|ana",
            "approve-hito||7|ana",
        ] {
            assert_eq!(AnotacionConDueno::leer(mala), None, "{mala}");
        }
    }

    /// TASK-151 (4D-02): el arreglo de `formato-1` se decide en un solo
    /// sitio para todas las ordenes, y solo en un rechazo con ese motivo.
    #[test]
    fn el_arreglo_de_formato_1_es_el_mismo_en_todas_las_ordenes() {
        for orden in ["start", "liberar", "plan"] {
            let r = Informe::nuevo(orden, Resultado::Rechazada).con("motivo", "formato-1");
            assert_eq!(
                con_arreglo(r).linea(),
                format!("{orden} rechazada motivo=formato-1 arreglo=tc2%20actualizar")
            );
        }
        let otro = Informe::nuevo("start", Resultado::Rechazada).con("motivo", "tomada");
        assert_eq!(con_arreglo(otro).linea(), "start rechazada motivo=tomada");
        let error = Informe::nuevo("start", Resultado::Error).con("motivo", "formato-1");
        assert_eq!(con_arreglo(error).linea(), "start error motivo=formato-1");
    }
}
