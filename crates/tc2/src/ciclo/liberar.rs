//! Liberar y reasignar una tarea como operaciones de la rama de estado
//! (F3-10, RR-12; ADR F1-2 D2b: exigen red). Como [`super::Descartar`],
//! pasan por el punto unico de escritura, deciden solo con el estado que
//! reciben y reescriben unicamente el `tarea.md` de su tarea: frontmatter,
//! una fila nueva en `## Transiciones` y el resto byte a byte.
//!
//! - Quien (D3 de TASK-081): el dueno siempre (tambien su agente); una
//!   tarea sin dueno, cualquiera. La de otra persona de la lista, solo con
//!   [`Dejar::umbral`] dias o mas sin actividad (si no, `rechazada
//!   motivo=activa`) y lanzada por una persona en un terminal (el agente no
//!   quita a nadie una tarea: `requiere-persona`). Un `asignado_a` heredado
//!   de la 0.16 no espera los dias, pero tambien lo decide una persona.
//!   [`Reasignar`] ademas solo lo lanza una persona (TASK-286, N20 y
//!   decision 6 del ADR F11-2: el agente nunca asigna): el agente se rechaza
//!   con `requiere-persona` tambien sobre su propia tarea y sobre una libre.
//! - Actividad (D2a): la mas reciente de la ultima fila de `## Transiciones`
//!   (la pausa no exime) y del ultimo commit de `origin/<rama>`, que llega
//!   de fuera ya traido (la rama no esta en la rama de estado). Sin ninguna
//!   de las dos no se sabe y no frena. Es [`actividad_conocida`], la misma
//!   regla con la que `status` y `board` marcan las inactivas.
//! - Una fecha de mas de [`MARGEN_FUTURO`] por delante de `ahora` (un reloj
//!   adelantado) no se sabe: no cuenta, para que no bloquee la tarea hasta
//!   esa fecha mas el umbral (H2 de la ronda 1). Dentro del margen cuenta
//!   como de hoy.
//! - [`Liberar`] (D6a): `en-curso` pasa a `planificada`; `en-diseno` y
//!   `planificada` se quedan; `asignado_a: null`; `rama` y `plan_aprobado`,
//!   igual. `en-revision` se rechaza (tiene PR: se reasigna). Una ya libre,
//!   `sin-cambios`.
//! - [`Reasignar`]: solo `asignado_a`, a la persona de la lista que llega
//!   ya validada; conserva el estado. Ya suya, `sin-cambios` (tambien si la
//!   lanza el agente: no asigna ni escribe).
//! - Por `--confirmar so` (TASK-291), la version confirmada: la del
//!   `tarea.md` con [`PEDIDO_LIBERAR`] o [`pedido_reasignar`]
//!   ([`super::operacion::exigir_version`]), tras el rechazo por estado y
//!   antes de cualquier `sin-cambios`.

use std::cell::RefCell;

use super::operacion::{Lanzada, exigir_version};
use crate::estado::{AnotacionConDueno, Cambio, Estado, Fallo, Operacion, por_estado, tarea_de};
use crate::i18n::Mensaje;
use crate::i18n::catalogo::ciclo as txt;
use crate::identidad::Quien;
use crate::situacion::dias_sin_actividad;
use crate::tarea::{ABIERTOS, Asignado, Cuerpo, EN_CURSO, EN_DISENO, PLANIFICADA, Tarea};

/// Nombre de `liberar`, de su operacion y de su fila de transicion.
pub const LIBERAR: &str = "liberar";

/// Nombre de `reasignar`, de su operacion y de su fila de transicion.
pub const REASIGNAR: &str = "reasignar";

/// Nombre de `replanificar`, de su operacion y de su fila de transicion.
pub const REPLANIFICAR: &str = "replanificar";

/// Si la tarea se replanifico alguna vez: una fila [`REPLANIFICAR`] en sus
/// `## Transiciones`. Una replanificada exige un `approve` nuevo antes de
/// empezar, sea cual sea su carril (TASK-256: `start`, `auto` y el panel).
pub fn replanificada(cuerpo: &Cuerpo) -> bool {
    cuerpo.transiciones().iter().any(|f| f.fase == REPLANIFICAR)
}

/// Dias sin actividad por defecto (clave `dias_sin_actividad`, D1a).
pub const DIAS_POR_DEFECTO: u64 = 7;

/// Cuanto puede ir una fecha por delante de `ahora` (relojes algo
/// desajustados) y seguir contando como actividad: un dia.
pub const MARGEN_FUTURO: u64 = 86_400;

/// La actividad de una tarea (F3-10, D2a), la unica regla para `liberar`,
/// `reasignar`, `status` y `board`: el instante mas reciente entre la
/// ultima fila de sus transiciones (tambien `pausa` y `reanudar`: la pausa
/// no exime) y el ultimo commit de `origin/<rama>`, sin las fechas de mas
/// de [`MARGEN_FUTURO`] por delante de `ahora`. Sin ninguna, `None`: no se
/// sabe.
pub fn actividad_conocida(
    ultima_transicion: Option<u64>,
    commit_rama: Option<u64>,
    ahora: u64,
) -> Option<u64> {
    let conocida = |x: Option<u64>| x.filter(|&x| x <= ahora.saturating_add(MARGEN_FUTURO));
    conocida(ultima_transicion).max(conocida(commit_rama))
}

/// Estados desde los que se libera (D6a); una en curso vuelve a
/// [`PLANIFICADA`].
pub const LIBERABLES: [&str; 3] = [PLANIFICADA, EN_DISENO, EN_CURSO];

/// Lo comun de las dos: la tarea, quien la lanza y cuando, la actividad de
/// su rama publicada y el umbral de dias; y lo que vio el ultimo intento.
#[derive(Debug)]
pub struct Dejar {
    pub(super) base: Lanzada,
    actividad_rama: Option<u64>,
    dias: u64,
    anterior: RefCell<Option<String>>,
    activa: RefCell<Option<u64>>,
    /// La version que confirmo la persona (`--confirmar so`, TASK-291); por
    /// terminal, ninguna.
    version: Option<String>,
}

impl Dejar {
    fn nueva(
        id: &str,
        asignado: Asignado,
        decidido_por: &'static str,
        ahora: u64,
        actividad_rama: Option<u64>,
        dias: u64,
    ) -> Self {
        Self {
            base: Lanzada::nueva(id, asignado, decidido_por, ahora),
            actividad_rama,
            dias,
            anterior: RefCell::new(None),
            activa: RefCell::new(None),
            version: None,
        }
    }

    /// Quien la llevaba (login o texto heredado) si el ultimo intento la
    /// cambio.
    pub fn anterior(&self) -> Option<String> {
        self.anterior.borrow().clone()
    }

    /// Dias sin actividad de la tarea si el ultimo intento la rechazo por
    /// `activa`.
    pub fn activa(&self) -> Option<u64> {
        *self.activa.borrow()
    }

    /// Con la version confirmada, la de la tarea con `pedido` tiene que ser
    /// ella ([`exigir_version`] a nombre de `orden`); por terminal, nada.
    fn exigir(&self, estado: &dyn Estado, orden: &str, pedido: &str) -> Result<(), Fallo> {
        exigir_version(
            estado,
            (&self.base.id, orden),
            self.version.as_deref(),
            pedido,
        )
    }

    /// Dias sin actividad a partir de los cuales otra persona puede dejarla.
    pub fn umbral(&self) -> u64 {
        self.dias
    }

    /// Si quien la lanza puede dejar la tarea `t` (D3).
    fn permiso(&self, t: &Tarea, cuerpo: &Cuerpo, orden: &str) -> Result<(), Fallo> {
        self.base.dueno.limpiar();
        *self.activa.borrow_mut() = None;
        let id = self.base.id.as_str();
        let Some(a) = t.asignado_a.as_ref() else {
            return Ok(());
        };
        if a.misma_persona(&self.base.asignado) {
            return Ok(());
        }
        self.base.dueno.guardar(a.login().map(str::to_owned));
        if let Some(login) = a.login() {
            let ahora = self.base.ahora;
            let actividad = actividad_conocida(cuerpo.ultima_fecha(), self.actividad_rama, ahora);
            if let Some(k) = actividad.map(|x| dias_sin_actividad(x, ahora))
                && k < self.dias
            {
                *self.activa.borrow_mut() = Some(k);
                return Err(Fallo::de_tarea(
                    "activa",
                    Mensaje::nuevo(&txt::ACTIVA)
                        .con("login", login)
                        .con("dias", k.to_string())
                        .con("umbral", self.dias.to_string())
                        .con("orden", orden),
                    id,
                ));
            }
        }
        if self.base.decidido_por != "persona" {
            let quien = a
                .login()
                .map(|l| format!("@{l}"))
                .or_else(|| a.heredado().map(str::to_owned))
                .unwrap_or_default();
            return Err(Fallo::de_tarea(
                "requiere-persona",
                Mensaje::nuevo(&txt::REQUIERE_PERSONA)
                    .con("quien", quien)
                    .con("orden", orden),
                id,
            ));
        }
        Ok(())
    }

    /// Anota quien la llevaba antes de cambiarla.
    fn anotar_anterior(&self, t: &Tarea) {
        *self.anterior.borrow_mut() = t
            .asignado_a
            .as_ref()
            .and_then(|a| a.login().or_else(|| a.heredado()))
            .map(str::to_owned);
    }

    /// `|<actividad o ->|<dias>|<ahora>` de la anotacion.
    fn cola(&self) -> String {
        format!(
            "{}|{}|{}",
            self.actividad_rama
                .map_or_else(|| "-".to_owned(), |x| x.to_string()),
            self.dias,
            self.base.ahora
        )
    }
}

/// Liberar la tarea `id`: queda sin asignar y lista para empezar.
#[derive(Debug)]
pub struct Liberar {
    d: Dejar,
}

impl Liberar {
    /// La liberacion de `id` por `quien` en `ahora` (segundos desde 1970,
    /// UTC), con la actividad de su rama publicada (`actividad_rama`) y el
    /// umbral de `dias`.
    pub fn nueva(
        id: &str,
        quien: &Quien,
        ahora: u64,
        actividad_rama: Option<u64>,
        dias: u64,
    ) -> Self {
        Self {
            d: Dejar::nueva(
                id,
                quien.asignado(),
                quien.decidido_por(),
                ahora,
                actividad_rama,
                dias,
            ),
        }
    }

    /// Lo comun que vio el ultimo intento.
    pub fn dejar(&self) -> &Dejar {
        &self.d
    }

    /// Solo se escribe si la version de la tarea con [`PEDIDO_LIBERAR`] es
    /// `version`, la que confirmo la persona (TASK-291).
    #[must_use]
    pub fn con_version(mut self, version: Option<&str>) -> Self {
        self.d.version = version.map(str::to_owned);
        self
    }
}

/// Lo que se confirma de `liberar` junto con la version de la tarea
/// (TASK-291, D1 del plan): la orden, que no lleva argumentos.
pub const PEDIDO_LIBERAR: &str = LIBERAR;

/// Lo que se confirma de `reasignar` a `login` junto con la version de la
/// tarea (TASK-291, D1): `reasignar=<login>` en minusculas, como compara la
/// lista de personas (`BETO` y `beto` son la misma).
pub fn pedido_reasignar(login: &str) -> String {
    format!("{REASIGNAR}={}", login.to_lowercase())
}

impl Operacion for Liberar {
    fn nombre(&self) -> &str {
        LIBERAR
    }

    fn anotacion(&self) -> String {
        self.d.base.anotacion(LIBERAR, &self.d.cola())
    }

    fn exige_red(&self) -> bool {
        // Cambia quien lleva una tarea compartida (D2b de F1-2).
        true
    }

    fn aplicar(&self, estado: &dyn Estado) -> Result<Vec<Cambio>, Fallo> {
        *self.d.anterior.borrow_mut() = None;
        let (mut t, cuerpo) = tarea_de(estado, &self.d.base.id)?;
        if !LIBERABLES.contains(&t.estado.as_str()) {
            return Err(por_estado(&self.d.base.id, &t.estado, LIBERAR, &LIBERABLES));
        }
        self.d.exigir(estado, LIBERAR, PEDIDO_LIBERAR)?;
        if t.asignado_a.is_none() && t.estado != EN_CURSO {
            // Ya libre: nada que escribir.
            return Ok(Vec::new());
        }
        self.d.permiso(&t, &cuerpo, LIBERAR)?;
        self.d.anotar_anterior(&t);
        if t.estado == EN_CURSO {
            PLANIFICADA.clone_into(&mut t.estado);
        }
        t.asignado_a = None;
        Ok(self.d.base.escribir(t, cuerpo, LIBERAR))
    }
}

/// Devolver al plan la tarea `id` (TASK-234, fricciones 2): `en-curso` pasa
/// a `en-diseno` con `plan_aprobado: false` para rehacer el plan con `tc2
/// plan`; rama, worktree, asignado y plan siguen como estaban. Ya en diseno
/// sin aprobar, `sin-cambios`; cualquier otro estado, `estado-no-valido`
/// (`en-revision` tiene su PR abierto). Solo la lleva su dueno o nadie
/// ([`Lanzada::tarea`]). Lo que se perderia del worktree lo comprueba la
/// orden antes de escribir ([`super::replanificar_en`]).
#[derive(Debug)]
pub struct Replanificar {
    pub(super) base: Lanzada,
}

impl Replanificar {
    /// La vuelta al plan de `id` por `quien` en `ahora` (segundos desde 1970,
    /// UTC).
    pub fn nueva(id: &str, quien: &Quien, ahora: u64) -> Self {
        Self {
            base: Lanzada::nueva(id, quien.asignado(), quien.decidido_por(), ahora),
        }
    }
}

impl Operacion for Replanificar {
    fn nombre(&self) -> &str {
        REPLANIFICAR
    }

    fn anotacion(&self) -> String {
        self.base
            .anotacion(REPLANIFICAR, &self.base.ahora.to_string())
    }

    fn exige_red(&self) -> bool {
        // Cambia el estado de una tarea compartida (D2b de F1-2).
        true
    }

    fn aplicar(&self, estado: &dyn Estado) -> Result<Vec<Cambio>, Fallo> {
        let (mut t, cuerpo) = self.base.tarea(estado, REPLANIFICAR)?;
        // `en-diseno` solo vale sin aprobar (ya esta como se pide: nada que
        // escribir); con el plan aprobado seria deshacer la aprobacion de una
        // persona: `estado-no-valido`.
        match (t.estado.as_str(), t.plan_aprobado) {
            (EN_CURSO, _) => {}
            (EN_DISENO, false) => return Ok(Vec::new()),
            _ => {
                return Err(por_estado(
                    &self.base.id,
                    &t.estado,
                    REPLANIFICAR,
                    &[EN_CURSO, EN_DISENO],
                ));
            }
        }
        EN_DISENO.clone_into(&mut t.estado);
        t.plan_aprobado = false;
        Ok(self.base.escribir(t, cuerpo, REPLANIFICAR))
    }
}

/// Reasignar la tarea `id` a otra persona de la lista.
#[derive(Debug)]
pub struct Reasignar {
    d: Dejar,
    a: Asignado,
}

impl Reasignar {
    /// La reasignacion de `id` a `a` (una persona de la lista, ya validada)
    /// por `quien` en `ahora`, con la actividad de su rama publicada y el
    /// umbral de `dias`.
    pub fn nueva(
        id: &str,
        quien: &Quien,
        a: Asignado,
        ahora: u64,
        actividad_rama: Option<u64>,
        dias: u64,
    ) -> Self {
        Self {
            d: Dejar::nueva(
                id,
                quien.asignado(),
                quien.decidido_por(),
                ahora,
                actividad_rama,
                dias,
            ),
            a,
        }
    }

    /// Lo comun que vio el ultimo intento.
    pub fn dejar(&self) -> &Dejar {
        &self.d
    }

    /// La persona a la que se reasigna.
    pub fn destino(&self) -> &Asignado {
        &self.a
    }

    /// Solo se escribe si la version de la tarea con [`pedido_reasignar`]
    /// del destino es `version`, la que confirmo la persona (TASK-291).
    #[must_use]
    pub fn con_version(mut self, version: Option<&str>) -> Self {
        self.d.version = version.map(str::to_owned);
        self
    }
}

impl Operacion for Reasignar {
    fn nombre(&self) -> &str {
        REASIGNAR
    }

    fn anotacion(&self) -> String {
        let resto = format!(
            "{}|{}|{}",
            self.a.id().unwrap_or_default(),
            self.a.login().unwrap_or_default(),
            self.d.cola()
        );
        self.d.base.anotacion(REASIGNAR, &resto)
    }

    fn exige_red(&self) -> bool {
        // Cambia quien lleva una tarea compartida (D2b de F1-2).
        true
    }

    fn aplicar(&self, estado: &dyn Estado) -> Result<Vec<Cambio>, Fallo> {
        *self.d.anterior.borrow_mut() = None;
        let (mut t, cuerpo) = tarea_de(estado, &self.d.base.id)?;
        if !ABIERTOS.contains(&t.estado.as_str()) {
            return Err(por_estado(&self.d.base.id, &t.estado, REASIGNAR, &ABIERTOS));
        }
        let pedido = pedido_reasignar(self.a.login().unwrap_or_default());
        self.d.exigir(estado, REASIGNAR, &pedido)?;
        if t.asignado_a
            .as_ref()
            .is_some_and(|x| x.misma_persona(&self.a))
        {
            // Ya la lleva: nada que escribir.
            return Ok(Vec::new());
        }
        self.d.permiso(&t, &cuerpo, REASIGNAR)?;
        // TASK-286 (N20, decision 6 del ADR F11-2): el agente nunca asigna,
        // tampoco su propia tarea ni una libre. Va tras `permiso` para que
        // `activa` y el `requiere-persona` sobre ajena salgan como antes.
        if self.d.base.decidido_por != "persona" {
            return Err(Fallo::de_tarea(
                "requiere-persona",
                Mensaje::nuevo(&txt::REASIGNAR_SIN_PERSONA),
                &self.d.base.id,
            ));
        }
        self.d.anotar_anterior(&t);
        t.asignado_a = Some(self.a.clone());
        Ok(self.d.base.escribir(t, cuerpo, REASIGNAR))
    }
}

/// Reconstruye una operacion de este modulo desde su anotacion (para el
/// catalogo): `liberar|TASK-NNN|<id>|<login>|<actividad o ->|<dias>|<ahora>`
/// o `reasignar|TASK-NNN|<id>|<login>|<id destino>|<login destino>|<actividad
/// o ->|<dias>|<ahora>`. Exigen red y no quedan pendientes; si se
/// re-ejecutaran, sin persona delante: `decidido_por: agente`, con lo que un
/// `reasignar` reconstruido se rechazaria `requiere-persona` (TASK-286). No
/// pasa: [`Operacion::exige_red`] es `true` y nunca se re-ejecutan.
pub fn desde_anotacion(a: &str) -> Option<Box<dyn Operacion>> {
    let AnotacionConDueno {
        orden: nombre,
        id,
        asignado,
        resto,
    } = AnotacionConDueno::leer(a)?;
    let partes: Vec<&str> = resto.map(|r| r.split('|').collect()).unwrap_or_default();
    let cola = |p: &[&str]| -> Option<(Option<u64>, u64, u64)> {
        let [actividad, dias, ahora] = p else {
            return None;
        };
        let actividad = match *actividad {
            "-" => None,
            x => Some(x.parse().ok()?),
        };
        Some((actividad, dias.parse().ok()?, ahora.parse().ok()?))
    };
    match nombre {
        REPLANIFICAR => Some(Box::new(Replanificar {
            base: Lanzada::nueva(id, asignado, "agente", resto?.parse().ok()?),
        })),
        LIBERAR => {
            let (actividad, dias, ahora) = cola(&partes)?;
            Some(Box::new(Liberar {
                d: Dejar::nueva(id, asignado, "agente", ahora, actividad, dias),
            }))
        }
        REASIGNAR => {
            let destino = Asignado::persona(partes.first()?.parse().ok()?, partes.get(1)?)?;
            let (actividad, dias, ahora) = cola(partes.get(2..)?)?;
            Some(Box::new(Reasignar {
                d: Dejar::nueva(id, asignado, "agente", ahora, actividad, dias),
                a: destino,
            }))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::estado::prueba::{
        AHORA, EnMemoria, Extra, ana, cuenta, estado, fila, motivo, texto,
    };
    use crate::tarea::DESCARTADA;

    const DIA: u64 = 86_400;

    /// Beto en un terminal.
    fn beto() -> Quien {
        Quien::Persona(cuenta(9, "beto"))
    }

    /// Ana en un terminal (reasignar solo lo lanza una persona, TASK-286).
    fn ana_persona() -> Quien {
        Quien::Persona(cuenta(7, "ana"))
    }

    fn persona(id: u64, login: &str) -> Asignado {
        Asignado::persona(id, login).unwrap_or_else(|| unreachable!())
    }

    /// Un `tarea.md` con una fila de transicion de hace `hace` segundos.
    /// Con el plan aprobado (estas operaciones no lo tocan).
    fn md(id: &str, estado: &str, asignado: Option<Asignado>, hace: u64) -> String {
        let extra = Extra {
            plan_aprobado: true,
            hace: Some(hace),
        };
        crate::estado::prueba::md(id, estado, asignado, extra)
    }

    /// C1 (unitario): el dueno (su agente) libera una en curso: `planificada`,
    /// `asignado_a: null`, `actualizado` y la fila; `rama` y `plan_aprobado`
    /// y el resto, igual. En diseno se queda en diseno.
    #[test]
    fn liberar_escribe_solo_lo_suyo() {
        let yo = ana().asignado();
        for (de, a) in [("en-curso", "planificada"), ("en-diseno", "en-diseno")] {
            let antes = md("TASK-001", de, Some(yo.clone()), 0);
            let s = estado(&[("TASK-001", antes.clone())]);
            let op = Liberar::nueva("TASK-001", &ana(), AHORA, None, 7);
            let r = op.aplicar(&s);
            let esperado = antes
                .replace(&format!("estado: \"{de}\""), &format!("estado: \"{a}\""))
                .replace("asignado_a: {id: 7, login: \"ana\"}", "asignado_a: null")
                .replace("actualizado: \"2026-11-01\"", "actualizado: \"2026-11-17\"")
                + &fila("liberar", "agente");
            assert_eq!(texto(&r), esperado, "{de}");
            assert!(esperado.contains("\nplan_aprobado: true\n"));
            assert!(esperado.contains("\nrama: \"feature/task-001-tarea-task-001\"\n"));
            assert_eq!(op.dejar().anterior().as_deref(), Some("ana"));
            assert!(op.exige_red());
        }
    }

    /// TASK-234, criterio 1 (unitario): `replanificar` pasa `en-curso` a
    /// `en-diseno` con `plan_aprobado: false` y la fila `replanificar`; el
    /// resto del `tarea.md` (rama y asignado incluidos), byte a byte. Repetir
    /// (ya en diseno sin aprobar), `sin-cambios`; `en-revision` y
    /// `planificada`, `estado-no-valido`; `terminada`, `terminada`; la de otra
    /// persona, `de-otra-persona`.
    #[test]
    fn replanificar_devuelve_al_plan_y_es_idempotente() {
        let yo = ana().asignado();
        let antes = md("TASK-001", "en-curso", Some(yo.clone()), 0);
        let s = estado(&[("TASK-001", antes.clone())]);
        let op = Replanificar::nueva("TASK-001", &ana(), AHORA);
        let esperado = antes
            .replace("estado: \"en-curso\"", "estado: \"en-diseno\"")
            .replace("plan_aprobado: true", "plan_aprobado: false")
            .replace("actualizado: \"2026-11-01\"", "actualizado: \"2026-11-17\"")
            + &fila("replanificar", "agente");
        let r = op.aplicar(&s);
        assert_eq!(texto(&r), esperado);
        assert!(op.exige_red());
        // Repetir sobre lo escrito: nada que escribir.
        let s = estado(&[("TASK-001", esperado)]);
        assert_eq!(op.aplicar(&s), Ok(Vec::new()));
        // `en-diseno` con el plan aprobado: no se deshace la aprobacion.
        let aprobada = md("TASK-001", "en-diseno", Some(yo.clone()), 0);
        assert!(aprobada.contains("\nplan_aprobado: true\n"));
        let r = Replanificar::nueva("TASK-001", &ana(), AHORA)
            .aplicar(&estado(&[("TASK-001", aprobada)]));
        assert_eq!(motivo(&r), Some("estado-no-valido"));
        // El resto de estados y de duenos.
        let s = estado(&[
            (
                "TASK-001",
                md("TASK-001", "en-revision", Some(yo.clone()), 0),
            ),
            ("TASK-002", md("TASK-002", "planificada", None, 0)),
            ("TASK-003", md("TASK-003", "terminada", Some(yo), 0)),
            (
                "TASK-004",
                md("TASK-004", "en-curso", Some(persona(9, "beto")), 0),
            ),
        ]);
        for (id, esperado) in [
            ("TASK-001", "estado-no-valido"),
            ("TASK-002", "estado-no-valido"),
            ("TASK-003", "terminada"),
            ("TASK-004", "de-otra-persona"),
        ] {
            let r = Replanificar::nueva(id, &ana(), AHORA).aplicar(&s);
            assert_eq!(motivo(&r), Some(esperado), "{id}");
        }
        // Su anotacion vuelve a ser la misma operacion.
        let a = op.anotacion();
        let de_vuelta = desde_anotacion(&a).map(|o| (o.nombre().to_owned(), o.anotacion()));
        assert_eq!(de_vuelta, Some((REPLANIFICAR.to_owned(), a)));
    }

    /// C3 (unitario): reasignar (una persona en su terminal, TASK-286)
    /// cambia solo `asignado_a` (al objeto de la lista) y anade la fila; el
    /// estado se conserva. Ya suya, nada.
    #[test]
    fn reasignar_escribe_solo_el_asignado() {
        let yo = ana().asignado();
        for e in ABIERTOS {
            let antes = md("TASK-001", e, Some(yo.clone()), 0);
            let s = estado(&[("TASK-001", antes.clone())]);
            let op = Reasignar::nueva(
                "TASK-001",
                &ana_persona(),
                persona(9, "beto"),
                AHORA,
                None,
                7,
            );
            let esperado = antes
                .replace(
                    "asignado_a: {id: 7, login: \"ana\"}",
                    "asignado_a: {id: 9, login: \"beto\"}",
                )
                .replace("actualizado: \"2026-11-01\"", "actualizado: \"2026-11-17\"")
                + &fila("reasignar", "persona");
            assert_eq!(texto(&op.aplicar(&s)), esperado, "{e}");
            assert_eq!(op.dejar().anterior().as_deref(), Some("ana"));
            // A quien ya la lleva: sin cambios.
            let op = Reasignar::nueva(
                "TASK-001",
                &ana_persona(),
                persona(7, "ana"),
                AHORA,
                None,
                7,
            );
            assert_eq!(op.aplicar(&s), Ok(Vec::new()), "{e}");
        }
    }

    /// TASK-286, criterio 1 (unitario, N20): el agente nunca asigna. En cada
    /// estado abierto, sobre su propia tarea y sobre una libre, `reasignar`
    /// lanzado por el agente se rechaza `requiere-persona` sin cambiar el
    /// dueno ni anotar el anterior; a quien ya la lleva, sin cambios.
    #[test]
    fn n20_el_agente_nunca_asigna() {
        for e in ABIERTOS {
            for dueno in [Some(ana().asignado()), None] {
                let s = estado(&[("TASK-001", md("TASK-001", e, dueno.clone(), 0))]);
                let op = Reasignar::nueva("TASK-001", &ana(), persona(9, "beto"), AHORA, None, 7);
                let r = op.aplicar(&s);
                assert_eq!(motivo(&r), Some("requiere-persona"), "{e} {dueno:?}");
                assert_eq!(op.dejar().anterior(), None, "{e} {dueno:?}");
                // La misma, lanzada por una persona, si se escribe.
                let op = Reasignar::nueva(
                    "TASK-001",
                    &ana_persona(),
                    persona(9, "beto"),
                    AHORA,
                    None,
                    7,
                );
                assert!(op.aplicar(&s).is_ok_and(|c| c.len() == 1), "{e} {dueno:?}");
            }
            let s = estado(&[("TASK-001", md("TASK-001", e, Some(persona(9, "beto")), 0))]);
            let op = Reasignar::nueva("TASK-001", &ana(), persona(9, "beto"), AHORA, None, 7);
            assert_eq!(op.aplicar(&s), Ok(Vec::new()), "{e}");
        }
    }

    /// C5 (unitario): la de otra persona con actividad de hace menos de N
    /// dias (por la fila o por el commit de la rama) se rechaza `activa`
    /// con los dias; con N o mas, procede (una persona en un terminal).
    #[test]
    fn otra_persona_activa_o_inactiva() {
        let de_ana = Some(persona(7, "ana"));
        let reciente = estado(&[("TASK-001", md("TASK-001", "en-curso", de_ana.clone(), DIA))]);
        let vieja = estado(&[("TASK-001", md("TASK-001", "en-curso", de_ana, 7 * DIA))]);
        // (motivo del rechazo o «ok», dias de `activa`, dueno) de liberar o
        // reasignar con la actividad de la rama `rama`.
        let probar = |s: &EnMemoria, reasignar: bool, rama: Option<u64>| {
            let (r, d) = if reasignar {
                let op = Reasignar::nueva("TASK-001", &beto(), persona(9, "beto"), AHORA, rama, 7);
                (
                    op.aplicar(s),
                    (op.dejar().activa(), op.dejar().base.dueno.login()),
                )
            } else {
                let op = Liberar::nueva("TASK-001", &beto(), AHORA, rama, 7);
                (
                    op.aplicar(s),
                    (op.dejar().activa(), op.dejar().base.dueno.login()),
                )
            };
            let m = match &r {
                Ok(c) if c.len() == 1 => "ok".to_owned(),
                otro => motivo(otro).unwrap_or("?").to_owned(),
            };
            (m, d.0, d.1)
        };
        for reasignar in [false, true] {
            let (m, dias, dueno) = probar(&reciente, reasignar, None);
            assert_eq!(
                (m.as_str(), dias, dueno.as_deref()),
                ("activa", Some(1), Some("ana"))
            );
            let (m, dias, _) = probar(&vieja, reasignar, None);
            assert_eq!((m.as_str(), dias), ("ok", None));
            // Un commit reciente en la rama la mantiene activa aunque la
            // fila sea vieja.
            let (m, dias, _) = probar(&vieja, reasignar, Some(AHORA - 2 * DIA));
            assert_eq!((m.as_str(), dias), ("activa", Some(2)));
            // Dentro del margen, una fecha por delante cuenta como de hoy.
            let (m, dias, _) = probar(&vieja, reasignar, Some(AHORA + MARGEN_FUTURO));
            assert_eq!((m.as_str(), dias), ("activa", Some(0)));
            // Mas alla (reloj adelantado) no se sabe: no bloquea y cuenta
            // la fila vieja (H2 de la ronda 1).
            let (m, dias, _) = probar(&vieja, reasignar, Some(AHORA + 30 * DIA));
            assert_eq!((m.as_str(), dias), ("ok", None));
        }
    }

    /// H2 de la ronda 1: la regla de actividad, con las fechas de mas de
    /// [`MARGEN_FUTURO`] por delante de `ahora` como desconocidas.
    #[test]
    fn actividad_conocida_sin_fechas_del_futuro() {
        let (fila, rama) = (AHORA - 9 * DIA, AHORA - 2 * DIA);
        assert_eq!(actividad_conocida(Some(fila), None, AHORA), Some(fila));
        assert_eq!(
            actividad_conocida(Some(fila), Some(rama), AHORA),
            Some(rama)
        );
        assert_eq!(
            actividad_conocida(Some(rama), Some(fila), AHORA),
            Some(rama)
        );
        assert_eq!(actividad_conocida(None, None, AHORA), None);
        // Sin fila, solo el commit de la rama (TASK-125: lo cubria el test
        // de `situacion::actividad`, que ya no existe).
        assert_eq!(actividad_conocida(None, Some(rama), AHORA), Some(rama));
        let borde = AHORA + MARGEN_FUTURO;
        assert_eq!(
            actividad_conocida(Some(fila), Some(borde), AHORA),
            Some(borde)
        );
        let lejos = borde + 1;
        assert_eq!(
            actividad_conocida(Some(fila), Some(lejos), AHORA),
            Some(fila)
        );
        assert_eq!(
            actividad_conocida(Some(lejos), Some(rama), AHORA),
            Some(rama)
        );
        assert_eq!(actividad_conocida(Some(lejos), None, AHORA), None);
    }

    /// C6 (unitario): el agente no quita a nadie una tarea aunque haya
    /// pasado N (`requiere-persona`); sobre la propia procede `liberar`; una
    /// sin dueno, cualquiera. `reasignar` del agente nunca procede (TASK-286:
    /// `n20_el_agente_nunca_asigna`).
    #[test]
    fn el_agente_no_quita_tareas() {
        let vieja = |a: Option<Asignado>| md("TASK-001", "en-curso", a, 30 * DIA);
        let s = estado(&[("TASK-001", vieja(Some(persona(9, "beto"))))]);
        let op = Liberar::nueva("TASK-001", &ana(), AHORA, None, 7);
        assert_eq!(motivo(&op.aplicar(&s)), Some("requiere-persona"));
        assert_eq!(op.dejar().base.dueno.login().as_deref(), Some("beto"));
        let op = Reasignar::nueva("TASK-001", &ana(), persona(7, "ana"), AHORA, None, 7);
        assert_eq!(motivo(&op.aplicar(&s)), Some("requiere-persona"));
        // Propia (de ana) o sin dueno: el agente si.
        for a in [Some(persona(7, "ana")), None] {
            let s = estado(&[("TASK-001", vieja(a))]);
            let r = Liberar::nueva("TASK-001", &ana(), AHORA, None, 7).aplicar(&s);
            assert!(r.is_ok_and(|c| c.len() == 1));
        }
    }

    /// C11 (unitario): liberar una terminada, descartada o en revision se
    /// rechaza por estado; una ya libre, sin cambios. Reasignar una
    /// terminada o descartada, tambien por estado.
    #[test]
    fn rechazos_por_estado_y_ya_libre() {
        let yo = Some(ana().asignado());
        let s = estado(&[
            ("TASK-001", md("TASK-001", "terminada", yo.clone(), 0)),
            ("TASK-002", md("TASK-002", DESCARTADA, yo.clone(), 0)),
            ("TASK-003", md("TASK-003", "en-revision", yo, 0)),
            ("TASK-004", md("TASK-004", "planificada", None, 0)),
            ("TASK-005", md("TASK-005", "en-diseno", None, 0)),
        ]);
        for (id, esperado) in [
            ("TASK-001", "terminada"),
            ("TASK-002", "descartada"),
            ("TASK-003", "estado-no-valido"),
            ("TASK-050", "no-existe"),
        ] {
            let r = Liberar::nueva(id, &ana(), AHORA, None, 7).aplicar(&s);
            assert_eq!(motivo(&r), Some(esperado), "{id}");
        }
        for id in ["TASK-004", "TASK-005"] {
            let op = Liberar::nueva(id, &ana(), AHORA, None, 7);
            assert_eq!(op.aplicar(&s), Ok(Vec::new()), "{id}");
            assert_eq!(op.dejar().anterior(), None);
        }
        for (id, esperado) in [("TASK-001", "terminada"), ("TASK-002", "descartada")] {
            let r = Reasignar::nueva(id, &ana(), persona(9, "beto"), AHORA, None, 7).aplicar(&s);
            assert_eq!(motivo(&r), Some(esperado), "{id}");
        }
        // En revision si se reasigna (D6a), por una persona (TASK-286).
        let r = Reasignar::nueva(
            "TASK-003",
            &ana_persona(),
            persona(9, "beto"),
            AHORA,
            None,
            7,
        )
        .aplicar(&s);
        assert!(r.is_ok_and(|c| c.len() == 1));
    }

    /// C12 (unitario): un `asignado_a` heredado de la 0.16 se reasigna sin
    /// esperar N dias (lo decide una persona) y queda como objeto; el
    /// agente, `requiere-persona`.
    #[test]
    fn heredado_se_reasigna_a_un_objeto() {
        let heredado = md("TASK-001", "en-curso", None, 0)
            .replace("asignado_a: null", "asignado_a: \"ana@x.com\"");
        let s = estado(&[("TASK-001", heredado.clone())]);
        let op = Reasignar::nueva("TASK-001", &beto(), persona(9, "beto"), AHORA, None, 7);
        let esperado = heredado
            .replace(
                "asignado_a: \"ana@x.com\"",
                "asignado_a: {id: 9, login: \"beto\"}",
            )
            .replace("actualizado: \"2026-11-01\"", "actualizado: \"2026-11-17\"")
            + &fila("reasignar", "persona");
        assert_eq!(texto(&op.aplicar(&s)), esperado);
        assert_eq!(op.dejar().anterior().as_deref(), Some("ana@x.com"));
        let op = Reasignar::nueva("TASK-001", &ana(), persona(9, "beto"), AHORA, None, 7);
        assert_eq!(motivo(&op.aplicar(&s)), Some("requiere-persona"));
        assert_eq!(op.dejar().base.dueno.login(), None);
    }

    /// TASK-291, criterio 2 (unitario): con `--confirmar so` solo se escribe
    /// con la version de la tarea de ahora y lo pedido. `liberar`: la buena
    /// escribe, la de otra tarea no, sin version como siempre. `reasignar`:
    /// la de `beto` no vale para `carla`, `BETO` confirmado vale para `beto`
    /// de la lista; y una version mala no da `sin-cambios` sobre una ya suya.
    #[test]
    fn con_version_solo_escribe_lo_confirmado() {
        use super::super::operacion::version_de_tarea;
        let antes = md("TASK-001", "en-curso", Some(ana().asignado()), 0);
        let s = estado(&[("TASK-001", antes.clone())]);
        let liberar = |v: Option<&str>| {
            Liberar::nueva("TASK-001", &ana(), AHORA, None, 7)
                .con_version(v)
                .aplicar(&s)
        };
        let buena = version_de_tarea(Some(&antes), PEDIDO_LIBERAR);
        assert!(liberar(Some(&buena)).is_ok_and(|c| c.len() == 1));
        assert!(liberar(None).is_ok_and(|c| c.len() == 1));
        let otra = version_de_tarea(Some("otra"), PEDIDO_LIBERAR);
        assert_eq!(motivo(&liberar(Some(&otra))), Some("version-cambiada"));

        let reasignar = |a: Asignado, v: &str| {
            Reasignar::nueva("TASK-001", &ana_persona(), a, AHORA, None, 7)
                .con_version(Some(v))
                .aplicar(&s)
        };
        let de_beto = version_de_tarea(Some(&antes), &pedido_reasignar("BETO"));
        assert_eq!(pedido_reasignar("BETO"), "reasignar=beto");
        assert!(reasignar(persona(9, "beto"), &de_beto).is_ok_and(|c| c.len() == 1));
        assert_eq!(
            motivo(&reasignar(persona(8, "carla"), &de_beto)),
            Some("version-cambiada")
        );
        // A quien ya la lleva, con una version que no es: rechazada, no
        // `sin-cambios`.
        assert_eq!(
            motivo(&reasignar(persona(7, "ana"), &de_beto)),
            Some("version-cambiada")
        );
    }

    /// Las anotaciones se reconstruyen igual y las malas no.
    #[test]
    fn anotacion_ida_y_vuelta() {
        let ops: [Box<dyn Operacion>; 3] = [
            Box::new(Liberar::nueva("TASK-001", &ana(), AHORA, None, 7)),
            Box::new(Liberar::nueva("TASK-001", &ana(), AHORA, Some(5), 30)),
            Box::new(Reasignar::nueva(
                "TASK-001",
                &ana(),
                persona(9, "beto"),
                AHORA,
                Some(5),
                7,
            )),
        ];
        let anotaciones: Vec<String> = ops.iter().map(|o| o.anotacion()).collect();
        assert_eq!(
            anotaciones,
            [
                "liberar|TASK-001|7|ana|-|7|1794910830",
                "liberar|TASK-001|7|ana|5|30|1794910830",
                "reasignar|TASK-001|7|ana|9|beto|5|7|1794910830",
            ]
        );
        for (o, a) in ops.iter().zip(&anotaciones) {
            let r = desde_anotacion(a);
            assert_eq!(
                r.as_ref()
                    .map(|x| (x.nombre().to_owned(), x.anotacion(), x.exige_red())),
                Some((o.nombre().to_owned(), a.clone(), true))
            );
        }
        for mala in [
            "liberar|TASK-001|7|ana|-|7",
            "liberar|TASK-001|7|ana|x|7|1",
            "liberar|TASK-001|7|ana|-|7|1|2",
            "liberar|TASK-1|7|ana|-|7|1",
            "liberar|TASK-001|0|ana|-|7|1",
            "reasignar|TASK-001|7|ana|0|beto|-|7|1",
            "reasignar|TASK-001|7|ana|9||-|7|1",
            "reasignar|TASK-001|7|ana|9|beto|-|7",
            "descartar|TASK-001|7|ana|m",
        ] {
            assert!(desde_anotacion(mala).is_none(), "{mala}");
        }
    }
}
