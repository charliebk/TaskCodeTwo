//! `tc2 dependencias TASK-NNN` como operacion de la rama de estado
//! (TASK-252, parte b de TASK-250): cambia las `dependencias` de una tarea
//! que aun no ha empezado sin tocar `tareas/` a mano.
//!
//! Todo se decide en [`Operacion::aplicar`] sobre el estado fresco (un
//! reintento del CAS las vuelve a comprobar):
//!
//! - La tarea, `planificada` o `en-diseno` (otro estado, `por_estado`) y sin
//!   `plan_aprobado` (aprobada, `rechazada motivo=plan-aprobado`: la
//!   aprobacion firma el plan y esta orden no la invalida por su cuenta).
//! - Cada `poner` con la forma `TASK-NNN[a-z]` y, si es nueva en la lista,
//!   existente (`referencia-inexistente`). Si algo se pone, la lista
//!   resultante no puede tener un ciclo que pase por la tarea
//!   ([`crate::grafo::ciclo_por`]; la autodependencia lo es): si la tarea ya
//!   estaba en un ciclo, cualquier `poner` se rechaza (falla cerrado) y se
//!   sale con un `quitar` puro. Un ciclo ajeno, que no pasa por la tarea, no
//!   bloquea; un `quitar` puro no se rechaza por ciclo.
//! - Poner una tarea descartada se avisa ([`CambiarDependencias::descartadas`]),
//!   no se rechaza, como `new` e `import`.
//! - Quitar lo ausente, poner lo presente y quitar y poner lo mismo a la vez
//!   no cambian nada: `sin-cambios`.
//! - Por `--confirmar so` (TASK-291), la version confirmada: la del
//!   `tarea.md` con [`pedido`] ([`super::operacion::exigir_version`]), tras
//!   `plan-aprobado` y antes de cualquier `sin-cambios`.
//!
//! Reescribe solo `dependencias` y `actualizado` ([`Lanzada::reescribir`]);
//! sin fila en `## Transiciones` (como `resultado`: la autoria queda en el
//! commit y la anotacion). Exige red. Quien puede lanzarla (la persona) lo
//! pide la orden, no la operacion.

use std::cell::RefCell;
use std::collections::BTreeMap;

use super::operacion::{Lanzada, exigir_version};
use crate::estado::{AnotacionConDueno, Cambio, Estado, Fallo, Operacion, por_estado, tarea_de};
use crate::grafo::{Fase, ciclo_por};
use crate::i18n::Mensaje;
use crate::i18n::catalogo::{ciclo as txt, plan};
use crate::identidad::Quien;
use crate::tarea::{EN_DISENO, PLANIFICADA, id_valido};

/// Nombre de la orden y de la operacion.
pub const NOMBRE: &str = "dependencias";

/// Motivo del rechazo de una dependencia con mala forma.
const DEPENDENCIA_INVALIDA: &str = "dependencia-invalida";

/// Quitar y poner dependencias de la tarea `id`.
#[derive(Debug)]
pub struct CambiarDependencias {
    base: Lanzada,
    quitar: Vec<String>,
    poner: Vec<String>,
    /// Las dependencias puestas que son tareas descartadas, vistas en el
    /// ultimo intento.
    descartadas: RefCell<Vec<String>>,
    /// Las dependencias que deja la tarea en el ultimo intento (con
    /// cambios o sin ellos), para la salida de la orden.
    resultantes: RefCell<Vec<String>>,
    /// La version que confirmo la persona (`--confirmar so`, TASK-291); por
    /// terminal, ninguna.
    version: Option<String>,
}

/// Lo que se confirma de `dependencias` junto con la version de la tarea
/// (TASK-291, D1 del plan): `quitar=<a,b>;poner=<c>`, en el orden pedido.
pub fn pedido(quitar: &[String], poner: &[String]) -> String {
    format!("quitar={};poner={}", quitar.join(","), poner.join(","))
}

impl CambiarDependencias {
    /// Cambio de las dependencias de `id` por `quien` en el instante `ahora`
    /// (segundos desde 1970, UTC).
    pub fn nueva(id: &str, quien: &Quien, quitar: &[String], poner: &[String], ahora: u64) -> Self {
        Self::con_base(
            Lanzada::nueva(id, quien.asignado(), quien.decidido_por(), ahora),
            quitar,
            poner,
        )
    }

    fn con_base(base: Lanzada, quitar: &[String], poner: &[String]) -> Self {
        Self {
            base,
            quitar: quitar.to_vec(),
            poner: poner.to_vec(),
            descartadas: RefCell::new(Vec::new()),
            resultantes: RefCell::new(Vec::new()),
            version: None,
        }
    }

    /// Solo se escribe si la version de la tarea con [`pedido`] es
    /// `version`, la que confirmo la persona (TASK-291).
    #[must_use]
    pub fn con_version(mut self, version: Option<&str>) -> Self {
        self.version = version.map(str::to_owned);
        self
    }

    /// Las dependencias puestas en el ultimo intento que estan descartadas
    /// (para el aviso de [`crate::alta::aviso_descartadas`]).
    pub fn descartadas(&self) -> Vec<String> {
        self.descartadas.borrow().clone()
    }

    /// Las dependencias que deja la tarea en el ultimo intento que llego a
    /// calcularlas (las de ahora si no cambia nada).
    pub fn resultantes(&self) -> Vec<String> {
        self.resultantes.borrow().clone()
    }
}

/// Lo que cabe en un campo de la anotacion: sin `|`, `,` ni control.
fn cabe_en_anotacion(d: &str) -> bool {
    !d.is_empty() && !d.contains(['|', ',']) && !d.chars().any(char::is_control)
}

fn invalida(id: &str, d: &str) -> Fallo {
    Fallo::de_tarea(
        DEPENDENCIA_INVALIDA,
        Mensaje::nuevo(&txt::DEPENDENCIA_INVALIDA).con("dependencia", d),
        id,
    )
}

impl Operacion for CambiarDependencias {
    fn nombre(&self) -> &str {
        NOMBRE
    }

    fn anotacion(&self) -> String {
        AnotacionConDueno {
            orden: NOMBRE,
            id: &self.base.id,
            asignado: self.base.asignado.clone(),
            resto: Some(&format!(
                "{}|{}|{}",
                self.base.ahora,
                self.quitar.join(","),
                self.poner.join(",")
            )),
        }
        .escribir()
    }

    fn exige_red(&self) -> bool {
        // Cambia lo que `start` y `next` ven de todos: sin red falla, nunca
        // queda pendiente (como `descartar`).
        true
    }

    fn aplicar(&self, estado: &dyn Estado) -> Result<Vec<Cambio>, Fallo> {
        let id = self.base.id.as_str();
        self.descartadas.borrow_mut().clear();
        self.resultantes.borrow_mut().clear();
        let (mut t, cuerpo) = tarea_de(estado, id)?;
        let admitidos = [PLANIFICADA, EN_DISENO];
        if !admitidos.contains(&t.estado.as_str()) {
            return Err(por_estado(id, &t.estado, NOMBRE, &admitidos));
        }
        if t.plan_aprobado {
            return Err(Fallo::de_tarea(
                "plan-aprobado",
                Mensaje::nuevo(&plan::PLAN_APROBADO),
                id,
            ));
        }
        exigir_version(
            estado,
            (id, NOMBRE),
            self.version.as_deref(),
            &pedido(&self.quitar, &self.poner),
        )?;
        if let Some(d) = self.quitar.iter().find(|d| !cabe_en_anotacion(d)) {
            return Err(invalida(id, d));
        }
        if let Some(d) = self
            .poner
            .iter()
            .find(|d| !id_valido(d) || !cabe_en_anotacion(d))
        {
            return Err(invalida(id, d));
        }

        let mut nuevas: Vec<String> = t
            .dependencias
            .iter()
            // Lo que se quita y se pone a la vez se queda donde esta.
            .filter(|d| !self.quitar.contains(d) || self.poner.contains(d))
            .cloned()
            .collect();
        let mut puestas: Vec<&String> = Vec::new();
        for d in &self.poner {
            if !nuevas.contains(d) {
                nuevas.push(d.clone());
                if !t.dependencias.contains(d) {
                    puestas.push(d);
                }
            }
        }
        if nuevas == t.dependencias {
            *self.resultantes.borrow_mut() = nuevas;
            return Ok(Vec::new());
        }

        if !puestas.is_empty() {
            let rutas = estado.rutas();
            crate::alta::exigir_existentes(
                &rutas,
                puestas.iter().copied(),
                &txt::DEPENDENCIA_INEXISTENTE,
            )?;
            let mut nodos = crate::situacion::calcular(estado)?.nodos;
            if let Some(n) = nodos.iter_mut().find(|n| n.id == id) {
                n.dependencias.clone_from(&nuevas);
            }
            let mut indice: BTreeMap<&str, usize> = BTreeMap::new();
            for (i, n) in nodos.iter().enumerate() {
                indice.entry(n.id.as_str()).or_insert(i);
            }
            let aristas: Vec<Vec<usize>> = nodos
                .iter()
                .map(|n| {
                    n.dependencias
                        .iter()
                        .filter_map(|d| indice.get(d.as_str()).copied())
                        .collect()
                })
                .collect();
            if let Some(c) = indice.get(id).and_then(|r| ciclo_por(&aristas, *r)) {
                let nombres: Vec<&str> = c
                    .iter()
                    .filter_map(|i| nodos.get(*i).map(|n| n.id.as_str()))
                    .collect();
                return Err(Fallo::rechazada(
                    "ciclo",
                    Mensaje::nuevo(&txt::DEPENDENCIAS_CICLO).con("ciclo", nombres.join(" -> ")),
                ));
            }
            *self.descartadas.borrow_mut() = puestas
                .iter()
                .filter(|d| {
                    indice
                        .get(d.as_str())
                        .and_then(|i| nodos.get(*i))
                        .is_some_and(|n| n.fase == Fase::Descartada)
                })
                .map(|d| (*d).clone())
                .collect();
        }

        self.resultantes.borrow_mut().clone_from(&nuevas);
        t.dependencias = nuevas;
        Ok(self.base.reescribir(t, &cuerpo))
    }
}

/// Reconstruye la operacion desde su anotacion (para el catalogo):
/// `dependencias|TASK-NNN|<id>|<login>|<instante>|<quitar,..>|<poner,..>`.
pub fn desde_anotacion(a: &str) -> Option<Box<dyn Operacion>> {
    let AnotacionConDueno {
        orden,
        id,
        asignado,
        resto,
    } = AnotacionConDueno::leer(a)?;
    if orden != NOMBRE {
        return None;
    }
    let [ahora, quitar, poner] = resto?.split('|').collect::<Vec<_>>()[..] else {
        return None;
    };
    let lista = |s: &str| -> Option<Vec<String>> {
        s.split(',')
            .filter(|d| !d.is_empty())
            .map(|d| cabe_en_anotacion(d).then(|| d.to_owned()))
            .collect()
    };
    Some(Box::new(CambiarDependencias::con_base(
        Lanzada::nueva(id, asignado, "agente", ahora.parse().ok()?),
        &lista(quitar)?,
        &lista(poner)?,
    )))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::estado::prueba::{EnMemoria, ana, estado};
    use crate::tarea::{Cuerpo, Documento, Tarea};

    const T0: u64 = 1_800_000_000;

    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|d| (*d).to_owned()).collect()
    }

    /// El `tarea.md` de `id` en `est`, con esas dependencias.
    fn md(id: &str, est: &str, deps: &[&str], aprobado: bool) -> String {
        let mut t = Tarea::nueva(id, "Uno", "2026-11-01");
        t.estado = est.to_owned();
        if est == "descartada" {
            t.motivo = Some("el de entonces".to_owned());
        }
        t.plan_aprobado = aprobado;
        t.dependencias = s(deps);
        t.escribir(&Cuerpo::plantilla())
    }

    fn aplicar(
        e: &EnMemoria,
        id: &str,
        quitar: &[&str],
        poner: &[&str],
    ) -> Result<Vec<Cambio>, Fallo> {
        CambiarDependencias::nueva(id, &ana(), &s(quitar), &s(poner), T0).aplicar(e)
    }

    fn motivo(r: Result<Vec<Cambio>, Fallo>) -> String {
        match r {
            Err(Fallo::Rechazada { motivo, .. }) => motivo,
            otro => format!("{otro:?}"),
        }
    }

    fn dependencias_de(c: &Cambio) -> Result<Vec<String>, String> {
        match crate::tarea::leer(&c.contenido) {
            Ok(Documento::Formato2(t, _)) => Ok(t.dependencias),
            otro => Err(format!("{otro:?}")),
        }
    }

    /// Las tareas de partida: A y B dependencias de la 010 (planificada),
    /// C libre, D descartada.
    fn base() -> EnMemoria {
        estado(&[
            ("TASK-001", md("TASK-001", "terminada", &[], false)),
            ("TASK-002", md("TASK-002", "terminada", &[], false)),
            ("TASK-003", md("TASK-003", "planificada", &[], false)),
            ("TASK-004", md("TASK-004", "descartada", &[], false)),
            (
                "TASK-010",
                md("TASK-010", "planificada", &["TASK-001", "TASK-002"], false),
            ),
        ])
    }

    /// C1 de TASK-252: quitar dos y poner una deja `dependencias` exacta y
    /// cambia solo esa linea y `actualizado`; un `en-diseno` tambien vale.
    #[test]
    fn quita_y_pone_cambiando_solo_dependencias_y_actualizado() -> Result<(), String> {
        let e = base();
        let antes = e.0["TASK-010/tarea.md"].clone();
        let cambios = aplicar(&e, "TASK-010", &["TASK-001", "TASK-002"], &["TASK-003"])
            .map_err(|f| format!("{f:?}"))?;
        assert_eq!(cambios.len(), 1);
        assert_eq!(cambios[0].ruta, "TASK-010/tarea.md");
        assert_eq!(dependencias_de(&cambios[0])?, s(&["TASK-003"]));
        let distintas: Vec<(&str, &str)> = antes
            .lines()
            .zip(cambios[0].contenido.lines())
            .filter(|(a, b)| a != b)
            .collect();
        assert_eq!(antes.lines().count(), cambios[0].contenido.lines().count());
        assert_eq!(distintas.len(), 2, "{distintas:?}");
        assert!(distintas[0].1.starts_with("actualizado: "), "{distintas:?}");
        assert!(
            distintas[1].1.starts_with("dependencias: "),
            "{distintas:?}"
        );

        let diseno = estado(&[
            ("TASK-003", md("TASK-003", "planificada", &[], false)),
            ("TASK-010", md("TASK-010", "en-diseno", &[], false)),
        ]);
        assert!(aplicar(&diseno, "TASK-010", &[], &["TASK-003"]).is_ok_and(|c| c.len() == 1));
        Ok(())
    }

    /// C1 de TASK-252: repetir la orden (quitar lo ausente, poner lo
    /// presente) no cambia nada.
    #[test]
    fn repetirla_es_sin_cambios() {
        let e = base();
        assert_eq!(aplicar(&e, "TASK-010", &["TASK-003"], &[]), Ok(Vec::new()));
        assert_eq!(aplicar(&e, "TASK-010", &[], &["TASK-001"]), Ok(Vec::new()));
        assert_eq!(aplicar(&e, "TASK-010", &[], &[]), Ok(Vec::new()));
    }

    /// C2 de TASK-252: se rechazan un estado que no es `planificada` ni
    /// `en-diseno`, el plan aprobado, la forma mala y la inexistente.
    #[test]
    fn rechaza_estado_plan_aprobado_forma_e_inexistente() {
        let e = estado(&[
            ("TASK-003", md("TASK-003", "planificada", &[], false)),
            ("TASK-010", md("TASK-010", "en-curso", &[], false)),
            ("TASK-011", md("TASK-011", "terminada", &[], false)),
            ("TASK-012", md("TASK-012", "planificada", &[], true)),
            ("TASK-013", md("TASK-013", "planificada", &[], false)),
        ]);
        assert_eq!(
            motivo(aplicar(&e, "TASK-010", &[], &["TASK-003"])),
            "estado-no-valido"
        );
        assert_eq!(
            motivo(aplicar(&e, "TASK-011", &[], &["TASK-003"])),
            "terminada"
        );
        assert_eq!(
            motivo(aplicar(&e, "TASK-012", &[], &["TASK-003"])),
            "plan-aprobado"
        );
        assert_eq!(
            motivo(aplicar(&e, "TASK-013", &[], &["task-3"])),
            DEPENDENCIA_INVALIDA
        );
        assert_eq!(
            motivo(aplicar(&e, "TASK-013", &[], &["TASK-099"])),
            "referencia-inexistente"
        );
        assert_eq!(
            motivo(aplicar(&e, "TASK-099", &[], &["TASK-003"])),
            "no-existe"
        );
    }

    /// C2 de TASK-252: un ciclo nuevo y la autodependencia se rechazan; un
    /// ciclo ajeno no bloquea ni un `quitar` ni un `poner` que no pasa por la
    /// tarea.
    #[test]
    fn rechaza_ciclos_de_la_tarea_pero_no_los_ajenos() {
        // 020 -> 021 -> 022 -> 021 es ajeno a la 010; 011 depende de 010.
        let e = estado(&[
            (
                "TASK-010",
                md("TASK-010", "planificada", &["TASK-020"], false),
            ),
            (
                "TASK-011",
                md("TASK-011", "planificada", &["TASK-010"], false),
            ),
            (
                "TASK-020",
                md("TASK-020", "planificada", &["TASK-021"], false),
            ),
            (
                "TASK-021",
                md("TASK-021", "planificada", &["TASK-022"], false),
            ),
            (
                "TASK-022",
                md("TASK-022", "planificada", &["TASK-021"], false),
            ),
            ("TASK-030", md("TASK-030", "planificada", &[], false)),
        ]);
        assert_eq!(motivo(aplicar(&e, "TASK-010", &[], &["TASK-011"])), "ciclo");
        assert_eq!(motivo(aplicar(&e, "TASK-010", &[], &["TASK-010"])), "ciclo");
        // Poner una libre con el ciclo ajeno alcanzable desde la 010, vale.
        assert!(aplicar(&e, "TASK-010", &[], &["TASK-030"]).is_ok_and(|c| c.len() == 1));
        // Quitar solo, con el ciclo ajeno alcanzable, vale.
        assert!(aplicar(&e, "TASK-010", &["TASK-020"], &[]).is_ok_and(|c| c.len() == 1));
    }

    /// C2 de TASK-252: un `quitar` puro nunca se rechaza por ciclo, ni
    /// aunque la tarea ya este en uno.
    #[test]
    fn quitar_puro_no_se_rechaza_por_un_ciclo_de_la_tarea() {
        let e = estado(&[
            (
                "TASK-040",
                md("TASK-040", "planificada", &["TASK-041", "TASK-042"], false),
            ),
            (
                "TASK-041",
                md("TASK-041", "planificada", &["TASK-040"], false),
            ),
            ("TASK-042", md("TASK-042", "planificada", &[], false)),
        ]);
        assert!(aplicar(&e, "TASK-040", &["TASK-042"], &[]).is_ok_and(|c| c.len() == 1));
    }

    /// Poner una que no esta descartada no avisa de nada; y la operacion
    /// exige red (sin red falla, nunca queda pendiente).
    #[test]
    fn poner_viva_no_avisa_y_exige_red() -> Result<(), String> {
        let e = base();
        let op = CambiarDependencias::nueva("TASK-010", &ana(), &[], &s(&["TASK-003"]), T0);
        op.aplicar(&e).map_err(|f| format!("{f:?}"))?;
        assert!(op.descartadas().is_empty(), "{:?}", op.descartadas());
        assert!(op.exige_red());
        Ok(())
    }

    /// La forma de lo que se quita: con `|` o `,` (que romperian la
    /// anotacion) o vacio, `dependencia-invalida`.
    #[test]
    fn rechaza_un_quitar_que_no_cabe_en_la_anotacion() {
        let e = base();
        for malo in ["TASK-001,TASK-002", "a|b", ""] {
            assert_eq!(
                motivo(aplicar(&e, "TASK-010", &[malo], &[])),
                DEPENDENCIA_INVALIDA,
                "{malo:?}"
            );
        }
    }

    /// Quitar y poner la misma dependencia a la vez es `sin-cambios`: no
    /// la mueve al final.
    #[test]
    fn quitar_y_poner_lo_mismo_es_sin_cambios() {
        let e = estado(&[
            ("TASK-001", md("TASK-001", "terminada", &[], false)),
            ("TASK-002", md("TASK-002", "terminada", &[], false)),
            ("TASK-003", md("TASK-003", "terminada", &[], false)),
            (
                "TASK-010",
                md(
                    "TASK-010",
                    "planificada",
                    &["TASK-001", "TASK-002", "TASK-003"],
                    false,
                ),
            ),
        ]);
        assert_eq!(
            aplicar(&e, "TASK-010", &["TASK-002"], &["TASK-002"]),
            Ok(Vec::new())
        );
    }

    /// Poner una descartada vale y se avisa; la anotacion se reconstruye.
    #[test]
    fn poner_descartada_avisa_y_la_anotacion_vuelve() -> Result<(), String> {
        let e = base();
        let op = CambiarDependencias::nueva(
            "TASK-010",
            &ana(),
            &s(&["TASK-001"]),
            &s(&["TASK-004"]),
            T0,
        );
        let c = op.aplicar(&e).map_err(|f| format!("{f:?}"))?;
        assert_eq!(dependencias_de(&c[0])?, s(&["TASK-002", "TASK-004"]));
        assert_eq!(op.descartadas(), s(&["TASK-004"]));

        let a = op.anotacion();
        let Some(otra) = desde_anotacion(&a) else {
            return Err(format!("no se reconstruye: {a}"));
        };
        assert_eq!(otra.anotacion(), a);
        assert_eq!(
            crate::ciclo::desde_anotacion(&a).map(|o| o.nombre().to_owned()),
            Some(NOMBRE.to_owned())
        );
        Ok(())
    }

    /// TASK-291, criterio 2 (unitario): con `--confirmar so` solo se escribe
    /// con la version de la tarea de ahora y lo pedido (`quitar` y `poner`);
    /// sin version, como siempre; con otra tarea, otro `poner` u otro
    /// `quitar`, `version-cambiada`, tambien donde daria `sin-cambios`.
    #[test]
    fn con_version_solo_escribe_lo_confirmado() {
        use super::super::operacion::version_de_tarea;
        let e = base();
        let md = e.0["TASK-010/tarea.md"].clone();
        let op = |quitar: &[&str], poner: &[&str], v: Option<&str>| {
            CambiarDependencias::nueva("TASK-010", &ana(), &s(quitar), &s(poner), T0)
                .con_version(v)
                .aplicar(&e)
        };
        let v = |quitar: &[&str], poner: &[&str]| {
            version_de_tarea(Some(&md), &pedido(&s(quitar), &s(poner)))
        };
        assert_eq!(
            pedido(&s(&["TASK-001", "TASK-002"]), &s(&["TASK-003"])),
            "quitar=TASK-001,TASK-002;poner=TASK-003"
        );
        let buena = v(&["TASK-001"], &["TASK-003"]);
        assert!(op(&["TASK-001"], &["TASK-003"], Some(&buena)).is_ok_and(|c| c.len() == 1));
        assert!(op(&["TASK-001"], &["TASK-003"], None).is_ok_and(|c| c.len() == 1));
        let otra_tarea =
            version_de_tarea(Some("otra"), &pedido(&s(&["TASK-001"]), &s(&["TASK-003"])));
        for mala in [otra_tarea, v(&["TASK-001"], &[]), v(&[], &["TASK-003"])] {
            assert_eq!(
                motivo(op(&["TASK-001"], &["TASK-003"], Some(&mala))),
                "version-cambiada"
            );
        }
        // Lo que daria `sin-cambios` con una version mala tampoco pasa.
        assert_eq!(
            motivo(op(&["TASK-003"], &[], Some(&buena))),
            "version-cambiada"
        );
    }

    /// Los rechazos de esta orden dicen lo que ella no ha hecho (no «No se ha
    /// importado nada» ni «No se ha creado nada», que son de `import` y `new`),
    /// y `resultantes` da la lista que deja, con o sin cambios.
    #[test]
    fn los_rechazos_hablan_de_dependencias_y_resultantes_da_la_lista() -> Result<(), String> {
        use crate::i18n::Idioma;
        let e = estado(&[
            (
                "TASK-010",
                md("TASK-010", "planificada", &["TASK-011"], false),
            ),
            ("TASK-011", md("TASK-011", "planificada", &[], false)),
        ]);
        for (quitar, poner) in [(&[][..], &["TASK-099"][..]), (&[][..], &["TASK-010"][..])] {
            let op = CambiarDependencias::nueva("TASK-010", &ana(), &s(quitar), &s(poner), T0);
            let Err(Fallo::Rechazada { diagnostico, .. }) = op.aplicar(&e) else {
                return Err(format!("no se rechaza {poner:?}"));
            };
            for idioma in [Idioma::Es, Idioma::En] {
                let texto = diagnostico.texto(idioma);
                assert!(
                    !texto.contains("mport")
                        && !texto.contains("reate")
                        && !texto.contains("creado"),
                    "{texto}"
                );
                assert!(
                    texto.contains("cambiado") || texto.contains("changed"),
                    "{texto}"
                );
            }
        }
        let op = CambiarDependencias::nueva("TASK-010", &ana(), &[], &s(&["TASK-011"]), T0);
        assert_eq!(op.aplicar(&e), Ok(Vec::new()));
        assert_eq!(op.resultantes(), s(&["TASK-011"]));
        let op = CambiarDependencias::nueva("TASK-010", &ana(), &s(&["TASK-011"]), &[], T0);
        op.aplicar(&e).map_err(|f| format!("{f:?}"))?;
        assert!(op.resultantes().is_empty());
        Ok(())
    }
}
