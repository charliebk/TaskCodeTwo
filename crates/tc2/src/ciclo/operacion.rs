//! Descartar, pausar, reanudar y terminar una tarea como operaciones de la
//! rama de estado (F3-7 y F7-1; ADR F1-2 y F1-9). Como [`crate::toma::Tomar`], pasan por el
//! punto unico de escritura y deciden solo con el estado que reciben; leen
//! unicamente el `tarea.md` de su tarea y lo reescriben: frontmatter, una
//! fila nueva en `## Transiciones` y el resto byte a byte.
//!
//! - Quien (D2 de TASK-034): quien lleva la tarea o cualquiera si no la lleva
//!   nadie; la de otra persona, `rechazada motivo=de-otra-persona` (o
//!   `asignado-heredado` si es un texto de la 0.16).
//! - [`Descartar`]: de `planificada`, `en-diseno`, `en-curso` o
//!   `en-revision` a `descartada` con su `motivo`; conserva `asignado_a` y
//!   `rama` (D7). Ya descartada, `sin-cambios` con el motivo de entonces;
//!   terminada, `rechazada motivo=terminada`. Exige red: cambia `next` y las
//!   dependencias de todos (D4).
//! - [`Pausar`]: la pausa no es un estado (D1): una fila `pausa` o
//!   `reanudar` sin tocar estado, asignado ni rama
//!   ([`crate::tarea::Cuerpo::en_pausa`]). Repetirla, o reanudar una que no
//!   esta en pausa, `sin-cambios`. Sin red queda pendiente (D4).
//!   Desde TASK-172a la pausa lleva su [`Retomada`] (commit de trabajo y
//!   nota) en `## Retomada` y en la anotacion:
//!   `pausa|TASK-NNN|<id>|<login>|<instante>[|<commit>|<nota>]` (sin
//!   retomada, la forma de antes). Repetida con algo nuevo, reescribe solo
//!   `## Retomada`, sin otra fila.
//!   Desde TASK-172b puede llevar ademas lo medido de una sesion
//!   ([`Coste`], cifra ACUMULADA), que aplica en el mismo `tarea.md` (fila
//!   de `## Coste` y `tokens_<fase>`, [`Coste::aplicar_a`]) restando lo ya
//!   anotado: repetirla o re-ejecutar la pendiente no duplica. La anotacion
//!   lo lleva detras de la retomada:
//!   `...|<instante>|<commit>|<nota>|<sesion>|<fase>|<e>|<cw>|<cr>|<s>`. La
//!   re-ejecucion nunca vuelve a medir: una pendiente sin cifra (las de
//!   TASK-172a) se aplica sin coste, y una con la cifra ilegible, tambien.
//! - [`Terminar`] (F7-1): de `en-revision` a `terminada` con la fila
//!   `finish`, detras del merge en la plataforma; ya terminada,
//!   `sin-cambios`. Sin `## Resultado` relleno (F7-2,
//!   [`Cuerpo::resultado_relleno`]), `rechazada
//!   motivo=resultado-sin-rellenar`. Sin informe de la revision IA
//!   guardado, `motivo=regla-4d-sin-informe`; con alguno de la ronda mas
//!   alta sin la seccion `## Regla 4D` completa, `motivo=regla-4d-sin-seccion`
//!   (TASK-055c, [`informes_de_ultima_ronda`]). Exige red. TASK-209c: con
//!   el modo de la base ([`Terminar::con_modo`]); en `Ci` no cuentan los
//!   informes `origen: local` ([`crate::revision::guardar::admitido`]) y,
//!   con el commit que mergeo la persona ([`Terminar::con_merge`]; en `Ci`
//!   desde TASK-209d), solo cuenta el informe de ese commit
//!   ([`md_del_commit`]). TASK-262: con los subagentes de la tarea leidos
//!   por `finish` ([`Terminar::con_agentes`]), sus filas `agente:<id>`,
//!   `tokens_<fase>` y `## Modelos` entran en el mismo commit del cierre.

use std::cell::{Cell, RefCell};

use crate::estado::{
    AnotacionConDueno, Cambio, Dueno, Estado, Fallo, Operacion, cambio_de_fase, por_estado,
    tarea_propia,
};
use crate::estimacion::{Commits, duracion, error_de_tarea};
use crate::fecha::instante;
use crate::hallazgos::regla_4d_completa;
use crate::i18n::Mensaje;
use crate::i18n::catalogo::ciclo as txt;
use crate::identidad::Quien;
use crate::metricas::FASES_TOKENS;
use crate::plan::operacion::modo_de_fila;
use crate::revision::Modo;
use crate::revision::guardar::{informes_de_ultima_ronda, md_del_commit};
use crate::tarea::{
    ABIERTOS, Aplicado, Asignado, Coste, Cuerpo, DESCARTADA, EN_REVISION, PAUSA, REANUDAR,
    Retomada, TERMINADA, Tarea, Uso, anotar_agentes, anotar_operaciones_git,
    anotar_tokens_de_finish,
};
use crate::transcripcion::Agente;

/// Nombre de `descartar`, de su operacion y de su fila de transicion.
pub const DESCARTAR: &str = "descartar";

/// Nombre de la operacion de `finish` y de su fila de transicion (la fase
/// `finish` que leen la estimacion y las metricas).
pub const TERMINAR: &str = "finish";

/// Motivo del rechazo de [`Terminar`] sin ningun informe de la revision IA
/// guardado (TASK-055c); se arregla relanzando `tc2 review`.
pub const REGLA_4D_SIN_INFORME: &str = "regla-4d-sin-informe";

/// Motivo del rechazo de [`Terminar`] con algun informe de la ronda mas alta
/// sin la seccion de la Regla 4D completa (TASK-055c); se arregla
/// relanzando `tc2 review`.
pub const REGLA_4D_SIN_SECCION: &str = "regla-4d-sin-seccion";

/// Largo maximo del motivo de un descarte, en caracteres: cabe en una
/// linea del ROADMAP y en la anotacion del commit.
pub const MOTIVO_MAX: usize = 500;

/// Si `motivo` vale para un descarte: no vacio, sin saltos de linea ni
/// caracteres de control (la regla de los titulos) y de [`MOTIVO_MAX`]
/// caracteres como mucho.
pub fn motivo_valido(motivo: &str) -> bool {
    crate::tarea::titulo_valido(motivo) && motivo.chars().count() <= MOTIVO_MAX
}

/// Si `nota` vale como nota de retomada de `tc2 pausa` (TASK-172a): la regla
/// de [`motivo_valido`] y sin `|`, que separa los campos de la anotacion.
pub fn nota_valida(nota: &str) -> bool {
    motivo_valido(nota) && !nota.contains('|')
}

/// La version que confirma la persona en `tc2 criterios` y `tc2
/// ronda-extra` con `--confirmar so` (TASK-261, D5 del plan), y en `tc2
/// liberar`, `reasignar`, `dependencias` y `approve --pedir-cambios`
/// (TASK-291, D1): el id de blob ([`crate::presencia::version_de`]) del
/// `tarea.md` de ahora (`md`) y del texto `nuevo` que se va a escribir (o
/// de lo que se pide), juntos. Ata a la vez la tarea de partida y lo que se
/// escribe.
pub(crate) fn version_de_tarea(md: Option<&str>, nuevo: &str) -> String {
    crate::presencia::version_de(Some(&format!("{}\n{nuevo}", md.unwrap_or_default())))
}

/// Con una version `confirmada`, la de la tarea `id` en `estado` con `nuevo`
/// ([`version_de_tarea`]) tiene que ser ella; si no, `rechazada
/// motivo=version-cambiada` de `orden`. Sin ella (por terminal), `Ok`. Va en
/// `aplicar`: un reintento del CAS la comprueba sobre el estado fresco.
pub(crate) fn exigir_version(
    estado: &dyn Estado,
    (id, orden): (&str, &str),
    confirmada: Option<&str>,
    nuevo: &str,
) -> Result<(), Fallo> {
    let Some(confirmada) = confirmada else {
        return Ok(());
    };
    let md = estado.leer(&format!("{id}/tarea.md"))?;
    let actual = version_de_tarea(md.as_deref(), nuevo);
    if actual == confirmada {
        return Ok(());
    }
    Err(Fallo::de_tarea(
        "version-cambiada",
        Mensaje::nuevo(&txt::TAREA_CAMBIADA)
            .con("orden", orden)
            .con("confirmada", confirmada)
            .con("actual", actual),
        id,
    ))
}

/// Lo comun de las operaciones de una tarea (tambien las de
/// [`super::liberar`]): la tarea, quien la lanza y cuando.
#[derive(Debug)]
pub(super) struct Lanzada {
    pub(super) id: String,
    pub(super) asignado: Asignado,
    pub(super) decidido_por: &'static str,
    pub(super) ahora: u64,
    pub(super) dueno: Dueno,
}

impl Lanzada {
    pub(super) fn nueva(
        id: &str,
        asignado: Asignado,
        decidido_por: &'static str,
        ahora: u64,
    ) -> Self {
        Self {
            id: id.to_owned(),
            asignado,
            decidido_por,
            ahora,
            dueno: Dueno::default(),
        }
    }

    /// La tarea de `estado`, si quien lanza `orden` puede cambiarla (D2): la
    /// lleva el o nadie.
    pub(super) fn tarea(&self, estado: &dyn Estado, orden: &str) -> Result<(Tarea, Cuerpo), Fallo> {
        tarea_propia(
            estado,
            &self.id,
            &self.asignado,
            orden,
            ("de-otra-persona", &txt::DE_OTRA_PERSONA),
            &self.dueno,
        )
    }

    /// `terminada`, `descartada` u otro estado que no es de [`ABIERTOS`].
    fn estado_no_valido(&self, estado: &str, orden: &str) -> Fallo {
        por_estado(&self.id, estado, orden, &ABIERTOS)
    }

    /// El `tarea.md` con `actualizado` de hoy y la fila `fase`, con el modo
    /// congelado en `plan` ([`modo_de_fila`]).
    pub(super) fn escribir(&self, t: Tarea, cuerpo: Cuerpo, fase: &str) -> Vec<Cambio> {
        self.escribir_con(t, cuerpo, fase, |_, _| {})
    }

    /// Como [`Lanzada::escribir`], y antes de escribir `despues` ve la tarea
    /// y el cuerpo ya con la fila `fase` y puede tocar el cuerpo (el
    /// `## Duracion` de `finish`, F8-7).
    pub(super) fn escribir_con(
        &self,
        mut t: Tarea,
        mut cuerpo: Cuerpo,
        fase: &str,
        despues: impl FnOnce(&Tarea, &mut Cuerpo),
    ) -> Vec<Cambio> {
        let modo = modo_de_fila(&cuerpo);
        let mut cambio = cambio_de_fase(
            &self.id,
            &mut t,
            &mut cuerpo,
            &instante(self.ahora),
            fase,
            &modo,
            self.decidido_por,
        );
        despues(&t, &mut cuerpo);
        cambio.contenido = t.escribir(&cuerpo);
        vec![cambio]
    }

    /// El `tarea.md` con `actualizado` de hoy y sin fila nueva.
    pub(super) fn reescribir(&self, mut t: Tarea, cuerpo: &Cuerpo) -> Vec<Cambio> {
        instante(self.ahora)
            .get(..10)
            .unwrap_or_default()
            .clone_into(&mut t.actualizado);
        vec![Cambio::nuevo(
            format!("{}/tarea.md", self.id),
            t.escribir(cuerpo),
        )]
    }

    /// `<nombre>|TASK-NNN|<id>|<login>|<resto>` ([`AnotacionConDueno`]).
    pub(super) fn anotacion(&self, nombre: &str, resto: &str) -> String {
        AnotacionConDueno {
            orden: nombre,
            id: &self.id,
            asignado: self.asignado.clone(),
            resto: Some(resto),
        }
        .escribir()
    }
}

/// Descartar la tarea `id` con un motivo (RF-07).
#[derive(Debug)]
pub struct Descartar {
    pub(super) base: Lanzada,
    motivo: String,
}

impl Descartar {
    /// El descarte de `id` por `quien` con `motivo` en el instante `ahora`
    /// (segundos desde 1970, UTC). El motivo se valida antes, en la orden
    /// ([`motivo_valido`]).
    pub fn nueva(id: &str, quien: &Quien, motivo: &str, ahora: u64) -> Self {
        Self {
            base: Lanzada::nueva(id, quien.asignado(), quien.decidido_por(), ahora),
            motivo: motivo.to_owned(),
        }
    }
}

impl Operacion for Descartar {
    fn nombre(&self) -> &str {
        DESCARTAR
    }

    fn anotacion(&self) -> String {
        self.base.anotacion(DESCARTAR, &self.motivo)
    }

    fn exige_red(&self) -> bool {
        // Cambia `next` y las dependencias de todos: sin red falla (D4).
        true
    }

    fn aplicar(&self, estado: &dyn Estado) -> Result<Vec<Cambio>, Fallo> {
        let (mut t, cuerpo) = self.base.tarea(estado, DESCARTAR)?;
        match t.estado.as_str() {
            // Ya descartada: nada que escribir; el motivo es el de entonces.
            DESCARTADA => return Ok(Vec::new()),
            e if ABIERTOS.contains(&e) => {}
            otro => return Err(self.base.estado_no_valido(otro, DESCARTAR)),
        }
        DESCARTADA.clone_into(&mut t.estado);
        t.motivo = Some(self.motivo.clone());
        Ok(self.base.escribir(t, cuerpo, DESCARTAR))
    }
}

/// Terminar la tarea `id` tras su merge en `develop` (F7-1, TASK-054):
/// de `en-revision` a `terminada` con su fila `finish`, la fase que ya leen
/// la estimacion y las metricas, y en el mismo commit su `## Duracion`
/// (F8-7, TASK-090a): la estimacion guardada frente al real, medido con la
/// fila `finish` ya puesta. El resto del `tarea.md`, incluido un
/// `## Resultado` ya escrito, byte a byte: exigirlo es F7-2.
#[derive(Debug)]
pub struct Terminar {
    pub(super) base: Lanzada,
    /// Los commits de `develop` para el real (un `git log` leido antes de
    /// la transaccion, como en `start`); sin ellos, `historia: sin-log`.
    commits: Commits,
    /// La tarea escrita en el ultimo intento (para el resumen de `finish`).
    escrito: RefCell<Option<(Tarea, Cuerpo)>>,
    /// El modo de revision de la base (TASK-209c); sin [`Terminar::con_modo`],
    /// `Ci` sin origen: el suelo, que no admite informes `origen: local`.
    modo: Modo,
    /// El commit de la rama que mergeo la persona (TASK-209c en `Local`,
    /// TASK-209d en `Ci`): la Regla 4D se exige en su informe y no en el de
    /// la ronda mas alta.
    mergeado: Option<String>,
    /// Tokens por fase de `finish --tokens` (TASK-233), ya validados en su
    /// forma; vacio sin la opcion.
    tokens: Vec<(&'static str, u64)>,
    /// Lo que paso con `tokens` en el ultimo intento: `registrados` u
    /// `omitido:<motivo>`; `None` sin la opcion.
    tokens_resultado: Cell<Option<&'static str>>,
    /// Los subagentes de la tarea leidos por `finish` en las transcripciones
    /// de Claude Code (TASK-262); `None` si no se leyeron.
    agentes: Option<Vec<Agente>>,
    /// Lo que paso con `agentes` en el ultimo intento: cuantos se anotaron
    /// o el motivo por el que no; `None` si no se leyeron.
    agentes_resultado: Cell<Option<Result<usize, &'static str>>>,
}

impl Terminar {
    /// El cierre de `id` por `quien` en el instante `ahora` (segundos desde
    /// 1970, UTC).
    pub fn nueva(id: &str, quien: &Quien, ahora: u64) -> Self {
        Self::con_base(Lanzada::nueva(
            id,
            quien.asignado(),
            quien.decidido_por(),
            ahora,
        ))
    }

    /// Sin commits leidos: el real sale de `tarea.md` y `## Duracion` lo
    /// dice (`historia: sin-log`) hasta [`Terminar::con_commits`]. Sin modo
    /// ni merge (la re-ejecucion desde la anotacion no los tiene; tampoco
    /// queda pendiente: exige red), el suelo de [`Terminar::con_modo`].
    fn con_base(base: Lanzada) -> Self {
        Self {
            base,
            commits: Commits::sin_log(),
            escrito: RefCell::new(None),
            modo: Modo::Ci { origen: None },
            mergeado: None,
            tokens: Vec::new(),
            tokens_resultado: Cell::new(None),
            agentes: None,
            agentes_resultado: Cell::new(None),
        }
    }

    /// Los subagentes de la tarea (TASK-262,
    /// [`crate::transcripcion::agentes_de_tarea`]), que entran en el mismo
    /// commit del cierre ([`anotar_agentes`]) salvo con `--tokens` (gana la
    /// cifra a mano, D5).
    #[must_use]
    pub fn con_agentes(mut self, agentes: Vec<Agente>) -> Self {
        self.agentes = Some(agentes);
        self
    }

    /// Lo que hicieron los subagentes en el ultimo intento: `Ok(n)` con los
    /// que se anotaron o `Err(motivo)` (`con-tokens`, `ya-terminada`,
    /// `fuera-de-rango`, `fase-invalida`); `None` si no se leyeron.
    pub fn agentes_resultado(&self) -> Option<Result<usize, &'static str>> {
        self.agentes_resultado.get()
    }

    /// Los tokens por fase de `finish --tokens` (TASK-233), que entran en el
    /// mismo commit del cierre ([`anotar_tokens_de_finish`]).
    #[must_use]
    pub fn con_tokens(mut self, tokens: Vec<(&'static str, u64)>) -> Self {
        self.tokens = tokens;
        self
    }

    /// Lo que hizo `--tokens` en el ultimo intento: `registrados` o
    /// `omitido:<motivo>` (`ya-terminada`, `fuera-de-rango`); `None` sin la
    /// opcion.
    pub fn tokens_resultado(&self) -> Option<&'static str> {
        self.tokens_resultado.get()
    }

    /// El modo de revision de la base, que decide que informes cuentan para
    /// la Regla 4D (TASK-209c).
    #[must_use]
    pub fn con_modo(mut self, modo: Modo) -> Self {
        self.modo = modo;
        self
    }

    /// El commit de la rama que mergeo la persona (`sha` de 40 hex): la
    /// Regla 4D se exige en el informe guardado de ese commit admitido en el
    /// modo (TASK-209c en `Local`; TASK-209d en `Ci`, solo el de la CI).
    #[must_use]
    pub fn con_merge(mut self, sha: &str) -> Self {
        self.mergeado = Some(sha.to_owned());
        self
    }

    /// Los commits de `develop` para medir el real (F8-7).
    #[must_use]
    pub fn con_commits(mut self, commits: Commits) -> Self {
        self.commits = commits;
        self
    }

    /// La tarea como quedo escrita en el ultimo intento (`None` si no se
    /// escribio: ya estaba terminada o se rechazo).
    pub fn escrito(&self) -> Option<(Tarea, Cuerpo)> {
        self.escrito.borrow().clone()
    }

    /// Quien lleva la tarea si la rechazo por ser de otra persona (para
    /// [`crate::estado::con_dueno`] desde `finish`).
    pub(crate) fn dueno(&self) -> &Dueno {
        &self.base.dueno
    }
}

impl Operacion for Terminar {
    fn nombre(&self) -> &str {
        TERMINAR
    }

    fn anotacion(&self) -> String {
        self.base.anotacion(TERMINAR, &self.base.ahora.to_string())
    }

    fn exige_red(&self) -> bool {
        // Va detras de un merge en la plataforma: sin red no hay nada.
        true
    }

    fn aplicar(&self, estado: &dyn Estado) -> Result<Vec<Cambio>, Fallo> {
        self.tokens_resultado.set(None);
        self.agentes_resultado.set(None);
        let (mut t, mut cuerpo) = self.base.tarea(estado, TERMINAR)?;
        match t.estado.as_str() {
            // Ya terminada (un `finish` repetido tras el merge): nada, y los
            // tokens tampoco (TASK-233: solo entran en el `finish` que cierra;
            // los subagentes, igual, TASK-262).
            TERMINADA => {
                if !self.tokens.is_empty() {
                    self.tokens_resultado.set(Some("omitido:ya-terminada"));
                }
                if self.agentes.is_some() {
                    self.agentes_resultado.set(Some(Err("ya-terminada")));
                }
                return Ok(Vec::new());
            }
            EN_REVISION => {}
            otro => return Err(por_estado(&self.base.id, otro, TERMINAR, &[EN_REVISION])),
        }
        if !cuerpo.resultado_relleno() {
            return Err(Fallo::de_tarea(
                "resultado-sin-rellenar",
                Mensaje::nuevo(&txt::RESULTADO_SIN_RELLENAR),
                &self.base.id,
            ));
        }
        // TASK-055c: la Regla 4D en el informe de la ronda mas alta, de los
        // admitidos en el modo de la base; con el merge que hizo la persona,
        // en el del commit que se mergeo (TASK-209c en `Local`; TASK-209d en
        // `Ci`, el del check del PR mergeado).
        let id = &self.base.id;
        let informes = match (self.modo, &self.mergeado) {
            (_, Some(sha)) => md_del_commit(estado, id, sha, self.modo)?
                .into_iter()
                .collect(),
            (modo, None) => informes_de_ultima_ronda(estado, id, modo)?,
        };
        let sin_informe = match self.modo {
            Modo::Local => &txt::REGLA_4D_SIN_INFORME_LOCAL,
            Modo::Ci { .. } => &txt::REGLA_4D_SIN_INFORME,
        };
        let falta = if informes.is_empty() {
            Some((REGLA_4D_SIN_INFORME, sin_informe))
        } else if !informes.iter().all(|md| regla_4d_completa(md)) {
            Some((REGLA_4D_SIN_SECCION, &txt::REGLA_4D_SIN_SECCION))
        } else {
            None
        };
        if let Some((motivo, texto)) = falta {
            return Err(Fallo::de_tarea(motivo, Mensaje::nuevo(texto), id));
        }
        TERMINADA.clone_into(&mut t.estado);
        if !self.tokens.is_empty() {
            let fecha = instante(self.base.ahora);
            let r = anotar_tokens_de_finish(&mut t, &mut cuerpo, &fecha, &self.tokens);
            self.tokens_resultado.set(Some(match r {
                Ok(()) => "registrados",
                Err("fuera-de-rango") => "omitido:fuera-de-rango",
                Err(_) => "omitido:fase-invalida",
            }));
        }
        // TASK-262: los subagentes leidos, solo sin `--tokens` (D5); un fallo
        // no tumba el cierre: no se anota ninguno y se dice el motivo.
        if let Some(agentes) = &self.agentes {
            let r = if self.tokens.is_empty() {
                anotar_agentes(&mut t, &mut cuerpo, &instante(self.base.ahora), agentes)
            } else {
                Err("con-tokens")
            };
            self.agentes_resultado.set(Some(r));
        }
        let cambios = self.base.escribir_con(t, cuerpo, TERMINAR, |t, c| {
            let medida = error_de_tarea(t, c, self.commits.de_tarea(id));
            c.poner_seccion(
                duracion::SECCION,
                duracion::escribir(&medida, !self.commits.leido()),
            );
            self.escrito.replace(Some((t.clone(), c.clone())));
        });
        Ok(cambios)
    }
}

/// Pausar (o reanudar) la tarea `id` (RF-08).
#[derive(Debug)]
pub struct Pausar {
    pub(super) base: Lanzada,
    reanudar: bool,
    retomada: Retomada,
    coste: Option<Coste>,
    /// Bytes de stdout de operaciones Git de la fase (F8-2 / D3a).
    operaciones_git: Option<u64>,
    /// Lo que hizo el coste en la ultima aplicacion (para la linea).
    aplicado: Cell<Option<Aplicado>>,
}

impl Pausar {
    /// La pausa de `id` por `quien` en el instante `ahora`; con `reanudar`,
    /// la vuelta.
    pub fn nueva(id: &str, quien: &Quien, reanudar: bool, ahora: u64) -> Self {
        Self {
            base: Lanzada::nueva(id, quien.asignado(), quien.decidido_por(), ahora),
            reanudar,
            retomada: Retomada::default(),
            coste: None,
            operaciones_git: None,
            aplicado: Cell::new(None),
        }
    }

    /// La pausa con lo que deja para retomarla (TASK-172a): el commit de
    /// trabajo y la nota, ya validada ([`nota_valida`]).
    #[must_use]
    pub fn con_retomada(mut self, r: Retomada) -> Self {
        self.retomada = r;
        self
    }

    /// La pausa con lo medido de una sesion (TASK-172b), cifra acumulada.
    #[must_use]
    pub fn con_coste(mut self, c: Coste) -> Self {
        self.coste = Some(c);
        self
    }

    /// Bytes de stdout de `guardar`/`push` (u otras operaciones de fase)
    /// para `tokens_operaciones_git` (F8-2).
    #[must_use]
    pub fn con_operaciones_git(mut self, bytes: u64) -> Self {
        self.operaciones_git = Some(bytes);
        self
    }

    /// Lo que hizo el coste en la ultima aplicacion; `None` sin coste o si
    /// no se llego a aplicar (rechazada).
    pub fn aplicado(&self) -> Option<Aplicado> {
        self.aplicado.get()
    }

    fn fase(&self) -> &'static str {
        if self.reanudar { REANUDAR } else { PAUSA }
    }

    /// Aplica el coste (si lo lleva) a la tarea y su cuerpo con la fecha de
    /// la pausa; si sumo algo, `true`.
    fn aplicar_coste(&self, t: &mut Tarea, cuerpo: &mut Cuerpo) -> bool {
        let Some(c) = &self.coste else {
            return false;
        };
        let r = c.aplicar_a(t, cuerpo, &instante(self.base.ahora));
        self.aplicado.set(Some(r));
        matches!(r, Aplicado::Sumado(n) if n > 0)
    }

    /// Suma los bytes de operaciones Git al frontmatter; `true` si anoto.
    fn aplicar_operaciones_git(&self, t: &mut Tarea) -> bool {
        let Some(bytes) = self.operaciones_git.filter(|b| *b > 0) else {
            return false;
        };
        anotar_operaciones_git(t, bytes);
        true
    }
}

impl Operacion for Pausar {
    fn nombre(&self) -> &str {
        self.fase()
    }

    fn anotacion(&self) -> String {
        // Con el instante: si queda pendiente sin red, la fila lleva la hora
        // de la pausa y no la de su publicacion (F1-17 mide las pausas).
        let instante = self.base.ahora.to_string();
        let r = &self.retomada;
        let ops = self.operaciones_git.filter(|b| *b > 0);
        let mut resto = if r.vacia() && self.coste.is_none() && ops.is_none() {
            instante
        } else {
            format!(
                "{instante}|{}|{}",
                r.commit.as_deref().unwrap_or_default(),
                r.nota.as_deref().unwrap_or_default()
            )
        };
        if let Some(c) = &self.coste {
            let [e, cw, cr, s] = c.uso.campos();
            resto.push_str(&format!("|{}|{}|{e}|{cw}|{cr}|{s}", c.sesion, c.fase));
        }
        // Bytes de operaciones Git: viajan con la pendiente (F8-2 / IMP-3).
        if let Some(n) = ops {
            resto.push_str(&format!("|{n}"));
        }
        self.base.anotacion(self.fase(), &resto)
    }

    fn exige_red(&self) -> bool {
        // Transicion de una tarea propia: sin red queda pendiente (D4).
        false
    }

    fn aplicar(&self, estado: &dyn Estado) -> Result<Vec<Cambio>, Fallo> {
        self.aplicado.set(None);
        let (mut t, mut cuerpo) = self.base.tarea(estado, self.fase())?;
        if !ABIERTOS.contains(&t.estado.as_str()) {
            return Err(self.base.estado_no_valido(&t.estado, self.fase()));
        }
        if self.reanudar {
            if !cuerpo.en_pausa() {
                // Ya sin pausa: nada que escribir.
                return Ok(Vec::new());
            }
            return Ok(self.base.escribir(t, cuerpo, REANUDAR));
        }
        if !cuerpo.en_pausa() {
            // La retomada de una pausa anterior no vale para esta.
            cuerpo.poner_retomada(&self.retomada);
            self.aplicar_coste(&mut t, &mut cuerpo);
            // Bytes de guardar/push solo al entrar en pausa (F8-2 / D3a).
            self.aplicar_operaciones_git(&mut t);
            return Ok(self.base.escribir(t, cuerpo, PAUSA));
        }
        // Ya en pausa: sin fila nueva; solo lo nuevo de la retomada (otro
        // commit de trabajo u otra nota). Una ilegible se reescribe entera.
        let antes = cuerpo.retomada().ok().flatten().unwrap_or_default();
        let nueva = Retomada {
            commit: self
                .retomada
                .commit
                .clone()
                .or_else(|| antes.commit.clone()),
            nota: self.retomada.nota.clone().or_else(|| antes.nota.clone()),
        };
        // Y la diferencia del coste, si crecio desde lo ya anotado.
        let sumado = self.aplicar_coste(&mut t, &mut cuerpo);
        if nueva == antes && !sumado {
            return Ok(Vec::new());
        }
        cuerpo.poner_retomada(&nueva);
        Ok(self.base.reescribir(t, &cuerpo))
    }
}

/// Reconstruye una operacion de este modulo desde su anotacion (para el
/// catalogo): `descartar|TASK-NNN|<id>|<login>|<motivo>`,
/// `pausa|TASK-NNN|<id>|<login>|<instante>[|<commit>|<nota>[|<sesion>|<fase>|<e>|<cw>|<cr>|<s>][|<ops>]]` o
/// `reanudar|TASK-NNN|<id>|<login>|<instante>` o
/// `finish|TASK-NNN|<id>|<login>|<instante>`. Se re-ejecuta
/// sin persona delante: `decidido_por: agente`, como en
/// [`crate::toma::desde_anotacion`].
pub fn desde_anotacion(a: &str) -> Option<Box<dyn Operacion>> {
    let AnotacionConDueno {
        orden: nombre,
        id,
        asignado,
        resto,
    } = AnotacionConDueno::leer(a)?;
    let resto = resto?;
    match nombre {
        DESCARTAR if motivo_valido(resto) => Some(Box::new(Descartar {
            base: Lanzada::nueva(id, asignado, "agente", crate::fecha::ahora()),
            motivo: resto.to_owned(),
        })),
        TERMINAR => Some(Box::new(Terminar::con_base(Lanzada::nueva(
            id,
            asignado,
            "agente",
            resto.parse().ok()?,
        )))),
        PAUSA | REANUDAR => {
            let campos: Vec<&str> = resto.split('|').collect();
            let ahora: u64 = campos.first()?.parse().ok()?;
            let (retomada, coste, operaciones_git) =
                match (nombre, campos.get(1..).unwrap_or_default()) {
                    (_, []) => (Retomada::default(), None, None),
                    (PAUSA, [commit, nota, cola @ ..]) => {
                        let retomada = Retomada {
                            commit: campo(commit, crate::git::es_sha)?,
                            nota: campo(nota, nota_valida)?,
                        };
                        let (coste, operaciones_git) = match cola {
                            [] => (None, None),
                            // Solo bytes de operaciones Git (sin coste de sesion).
                            [ops] => (None, Some(ops_de(ops)?)),
                            // Coste (6) o coste + ops (7).
                            [sesion, fase, e, cw, cr, s, resto @ ..] => {
                                let coste = coste_de(&[*sesion, *fase, *e, *cw, *cr, *s]);
                                let operaciones_git = match resto {
                                    [] => None,
                                    [ops] => Some(ops_de(ops)?),
                                    _ => return None,
                                };
                                (coste, operaciones_git)
                            }
                            _ => return None,
                        };
                        (retomada, coste, operaciones_git)
                    }
                    _ => return None,
                };
            Some(Box::new(Pausar {
                base: Lanzada::nueva(id, asignado, "agente", ahora),
                reanudar: nombre == REANUDAR,
                retomada,
                coste,
                operaciones_git,
                aplicado: Cell::new(None),
            }))
        }
        _ => None,
    }
}

/// Bytes de `tokens_operaciones_git` en la anotacion; vacio o no digitos, `None`.
fn ops_de(s: &str) -> Option<u64> {
    (!s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
        .then(|| s.parse().ok())
        .flatten()
        .filter(|n| *n > 0)
}

/// El coste de la anotacion de una pausa (`<sesion>|<fase>|<e>|<cw>|<cr>|<s>`);
/// sin esos campos o con alguno ilegible, `None`: la pausa se re-ejecuta
/// sin coste (nunca vuelve a medir) en vez de perderse.
fn coste_de(medido: &[&str]) -> Option<Coste> {
    let [sesion, fase, e, cw, cr, s] = medido else {
        return None;
    };
    let n = |x: &str| -> Option<u64> {
        (!x.is_empty() && x.bytes().all(|b| b.is_ascii_digit()))
            .then(|| x.parse().ok())
            .flatten()
    };
    let uso = Uso::de_campos([n(e)?, n(cw)?, n(cr)?, n(s)?]);
    let vale = crate::transcripcion::sesion_valida(sesion) && FASES_TOKENS.contains(fase);
    vale.then(|| Coste {
        sesion: (*sesion).to_owned(),
        fase: (*fase).to_owned(),
        uso,
    })
}

/// Un campo opcional de la anotacion de la pausa: vacio, `Some(None)`; que
/// vale, `Some(Some(_))`; que no vale, `None` (anotacion ilegible).
fn campo(texto: &str, vale: fn(&str) -> bool) -> Option<Option<String>> {
    if texto.is_empty() {
        Some(None)
    } else {
        vale(texto).then(|| Some(texto.to_owned()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::estado::prueba::{AHORA, EnMemoria, Extra, ana, estado, guardado, motivo, texto};

    /// Sin plan aprobado ni filas de transicion.
    fn md(id: &str, estado: &str, asignado: Option<Asignado>) -> String {
        crate::estado::prueba::md(id, estado, asignado, Extra::default())
    }

    /// TASK-001 con ese `tarea.md` y los informes guardados de cada
    /// `(commit, ronda)` (lo que exige `finish` desde TASK-055c).
    fn con_informes(tarea: String, informes: &[(char, u32)]) -> EnMemoria {
        let mut ficheros = vec![("TASK-001/tarea.md".to_owned(), tarea)];
        for (c, ronda) in informes {
            ficheros.extend(guardado("TASK-001", *c, *ronda));
        }
        EnMemoria(ficheros.into_iter().collect())
    }

    /// La fila que anade el agente de Ana.
    fn fila(fase: &str) -> String {
        crate::estado::prueba::fila(fase, "agente")
    }

    /// El `## Duracion` de una tarea sin `estimacion` cerrada sin `git log`
    /// (TASK-090a, criterio 3: el motivo, sin cifras).
    const SIN_DURACION: &str = "## Duracion\n\nmotivo: sin-estimacion\nhistoria: sin-log\n\n";

    /// C1 (unitario): desde cada estado de origen, `estado: descartada`, el
    /// motivo, `actualizado` y la fila; asignado, rama y el resto, igual.
    #[test]
    fn descartar_escribe_solo_lo_suyo() {
        let yo = ana().asignado();
        for (e, asignado) in [
            ("planificada", None),
            ("en-diseno", None),
            ("en-curso", Some(yo.clone())),
            ("en-revision", Some(yo.clone())),
        ] {
            let antes = md("TASK-001", e, asignado);
            let s = estado(&[("TASK-001", antes.clone())]);
            let op = Descartar::nueva("TASK-001", &ana(), "ya no hace falta | x", AHORA);
            let r = op.aplicar(&s);
            let esperado = antes
                .replace(
                    &format!("estado: \"{e}\"\nmotivo: null"),
                    "estado: \"descartada\"\nmotivo: \"ya no hace falta | x\"",
                )
                .replace("actualizado: \"2026-11-01\"", "actualizado: \"2026-11-17\"")
                + &fila("descartar");
            assert_eq!(texto(&r), esperado, "{e}");
            assert!(op.exige_red());
            assert_eq!(op.base.dueno.login(), None);
        }
    }

    /// C6 y C7 (unitarios): de otra persona o heredada se rechaza; ya
    /// descartada, nada que escribir; terminada, rechazada; ilegible o
    /// inexistente, como `start` (la lectura comun, `tarea_de`).
    #[test]
    fn descartar_rechazos_y_sin_cambios() {
        let beto = Asignado::persona(9, "beto");
        let heredado = md("TASK-003", "planificada", None)
            .replace("asignado_a: null", "asignado_a: \"ana@x.com\"");
        let s = estado(&[
            ("TASK-001", md("TASK-001", "en-curso", beto.clone())),
            ("TASK-002", md("TASK-002", DESCARTADA, None)),
            ("TASK-003", heredado),
            ("TASK-004", md("TASK-004", "terminada", None)),
            ("TASK-005", md("TASK-005", DESCARTADA, beto)),
            ("TASK-006", "---\nid: TASK-006\n---\n".to_owned()),
        ]);
        let op = Descartar::nueva("TASK-001", &ana(), "m", AHORA);
        assert_eq!(motivo(&op.aplicar(&s)), Some("de-otra-persona"));
        assert_eq!(op.base.dueno.login().as_deref(), Some("beto"));
        let op = Descartar::nueva("TASK-002", &ana(), "otro motivo", AHORA);
        assert_eq!(op.aplicar(&s), Ok(Vec::new()));
        for (id, esperado) in [
            ("TASK-003", "asignado-heredado"),
            ("TASK-004", "terminada"),
            ("TASK-005", "de-otra-persona"),
            ("TASK-006", "ilegible"),
            ("TASK-050", "no-existe"),
        ] {
            let r = Descartar::nueva(id, &ana(), "m", AHORA).aplicar(&s);
            assert_eq!(motivo(&r), Some(esperado), "{id}");
        }
    }

    /// TASK-054a T6 (unitario): `en-revision` pasa a `terminada` con la fila
    /// `finish` y el `## Resultado` escrito, byte a byte; ya terminada, nada;
    /// `en-curso` u otro estado abierto, `estado-no-valido`; descartada,
    /// `descartada`; de otra persona,
    /// rechazada. La anotacion va y vuelve.
    #[test]
    fn terminar_solo_desde_en_revision() {
        let yo = ana().asignado();
        let antes = md("TASK-001", "en-revision", Some(yo.clone())).replace(
            "<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>",
            "Hecho | con `finish`.\n\n- sin hallazgos",
        );
        assert!(antes.contains("Hecho | con `finish`."), "{antes}");
        let op = Terminar::nueva("TASK-001", &ana(), AHORA);
        let r = op.aplicar(&con_informes(antes.clone(), &[('a', 1)]));
        let esperado = antes
            .replace("estado: \"en-revision\"", "estado: \"terminada\"")
            .replace("actualizado: \"2026-11-01\"", "actualizado: \"2026-11-17\"")
            .replace("## Transiciones", &format!("{SIN_DURACION}## Transiciones"))
            + &fila("finish");
        assert_eq!(texto(&r), esperado);
        assert!(op.exige_red());
        assert_eq!(op.nombre(), "finish");
        let ya = md("TASK-001", "terminada", Some(yo.clone()));
        assert_eq!(op.aplicar(&estado(&[("TASK-001", ya)])), Ok(Vec::new()));
        for (e, esperado) in [
            ("planificada", "estado-no-valido"),
            ("en-diseno", "estado-no-valido"),
            ("en-curso", "estado-no-valido"),
            (DESCARTADA, "descartada"),
        ] {
            let s = estado(&[("TASK-001", md("TASK-001", e, Some(yo.clone())))]);
            assert_eq!(motivo(&op.aplicar(&s)), Some(esperado), "{e}");
        }
        let beto = Asignado::persona(9, "beto");
        let s = estado(&[("TASK-001", md("TASK-001", "en-revision", beto))]);
        assert_eq!(motivo(&op.aplicar(&s)), Some("de-otra-persona"));
        assert_eq!(op.anotacion(), format!("finish|TASK-001|7|ana|{AHORA}"));
        let vuelta = desde_anotacion(&op.anotacion()).map(|o| o.anotacion());
        assert_eq!(vuelta, Some(op.anotacion()));
        assert!(desde_anotacion("finish|TASK-001|7|ana|x").is_none());
    }

    /// TASK-090a, criterios 2 y 3 (unitario): con estimacion y real, el
    /// commit de cierre lleva `terminada`, la fila `finish` y `## Duracion`
    /// antes de `## Transiciones`, con las fases, `total` y `agente`
    /// (estimado el del plan, real el total); con los commits leidos, sin
    /// `historia: sin-log`. Sin `review`, el motivo y ninguna cifra.
    #[test]
    fn terminar_escribe_duracion_en_el_commit_de_cierre() {
        let est = "estimacion:\n  calculada: \"2026-11-10\"\n  nivel: \"fase\"\n  n: 5\n  por_fase: {implementacion: [30, 50], rondas: [10, 20]}\n  total: [45, 80]\n  agente: 50\n";
        let fila_en = |hace: u64, fase: &str| {
            format!(
                "| {} | {fase} | manual | persona | 0.1 |\n",
                crate::fecha::instante(AHORA - hace)
            )
        };
        let base = md("TASK-001", "en-revision", Some(ana().asignado()))
            .replace("estimacion: null\n", est)
            .replace(
                "<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>",
                "Hecho.\n\n- sin hallazgos",
            );
        let con_review = format!(
            "{base}{}{}",
            fila_en(3600, "start"),
            fila_en(1200, "review")
        );
        let log = format!(
            "{}\u{1f}\u{1f}{}\u{1f}feat(TASK-001): a\n",
            "a".repeat(40),
            AHORA - 1800
        );
        let op = Terminar::nueva("TASK-001", &ana(), AHORA).con_commits(Commits::de_log(&log));
        let escrito = texto(&op.aplicar(&con_informes(con_review, &[('a', 1)])));
        assert!(escrito.contains("estado: \"terminada\""), "{escrito}");
        assert!(escrito.ends_with(&fila("finish")), "{escrito}");
        let d = escrito.find("## Duracion").unwrap_or(usize::MAX);
        let t = escrito.find("## Transiciones");
        assert!(t.is_some_and(|t| d < t), "{escrito}");
        let leida = duracion::leer(&Cuerpo::leer(&escrito)).unwrap_or_default();
        let fases: Vec<&str> = leida.filas.iter().map(|f| f.fase.as_str()).collect();
        assert_eq!(
            fases,
            ["implementacion", "rondas", "total", "agente"],
            "{escrito}"
        );
        let (total, agente) = (leida.fila("total"), leida.fila("agente"));
        assert_eq!(agente.map(|a| a.estimado), Some(50));
        assert_eq!(agente.map(|a| a.real), total.map(|t| t.real));
        assert!(leida.motivo.is_none() && !leida.sin_log, "{escrito}");
        let estado_escrito = op.escrito().map(|(t, _)| t.estado);
        assert_eq!(estado_escrito.as_deref(), Some(TERMINADA));

        let sin_review = format!("{base}{}", fila_en(3600, "start"));
        let op = Terminar::nueva("TASK-001", &ana(), AHORA);
        let escrito = texto(&op.aplicar(&con_informes(sin_review, &[('a', 1)])));
        let leida = duracion::leer(&Cuerpo::leer(&escrito)).unwrap_or_default();
        assert_eq!(
            leida.motivo.as_deref(),
            Some("sin-real:sin-review"),
            "{escrito}"
        );
        assert!(leida.filas.is_empty() && leida.sin_log, "{escrito}");
    }

    /// TASK-055a (unitario): `en-revision` sin `## Resultado`, con la
    /// seccion en blanco o con el hueco de la plantilla sale `rechazada
    /// motivo=resultado-sin-rellenar` sin escribir; relleno, pasa a
    /// `terminada` con el `## Resultado` byte a byte.
    #[test]
    fn terminar_exige_resultado() {
        let yo = ana().asignado();
        let con_hueco = md("TASK-001", "en-revision", Some(yo));
        // `## Resultado` de la plantilla cambiado por `resultado`.
        let antes = con_hueco.find("## Resultado\n").unwrap_or_default();
        let desde = con_hueco.find("## Transiciones").unwrap_or_default();
        assert!(antes > 0 && desde > antes, "{con_hueco}");
        let con =
            |resultado: &str| format!("{}{resultado}{}", &con_hueco[..antes], &con_hueco[desde..]);
        let op = Terminar::nueva("TASK-001", &ana(), AHORA);
        for (caso, texto_md) in [
            ("hueco", con_hueco.clone()),
            ("ausente", con("")),
            ("en blanco", con("## Resultado\n\n  \n\n")),
        ] {
            let r = op.aplicar(&estado(&[("TASK-001", texto_md)]));
            assert_eq!(motivo(&r), Some("resultado-sin-rellenar"), "{caso}");
        }
        let resultado = "## Resultado\n\nHecho: `finish` exige esto.\n\n- sin hallazgos\n\n";
        let relleno = con(resultado);
        let r = op.aplicar(&con_informes(relleno.clone(), &[('a', 1)]));
        let esperado = relleno
            .replace("estado: \"en-revision\"", "estado: \"terminada\"")
            .replace("actualizado: \"2026-11-01\"", "actualizado: \"2026-11-17\"")
            .replace("## Transiciones", &format!("{SIN_DURACION}## Transiciones"))
            + &fila("finish");
        let escrito = texto(&r);
        assert_eq!(escrito, esperado);
        let seccion = Cuerpo::leer(&escrito)
            .seccion("Resultado")
            .map(|s| s.texto.clone());
        assert_eq!(seccion.as_deref(), Some(resultado));
    }

    /// Un subagente leido por `finish` (TASK-262).
    fn agente(id: &str, fase: &'static str, uso: [u64; 4], modelo: Option<&str>) -> Agente {
        Agente {
            id: id.to_owned(),
            fase,
            uso: Uso::de_campos(uso),
            modelo: modelo.map(str::to_owned),
        }
    }

    /// El frontmatter y el cuerpo de un `tarea.md` escrito.
    fn leida(escrito: &str) -> Result<(Tarea, Cuerpo), String> {
        match crate::tarea::leer(escrito) {
            Ok(crate::tarea::Documento::Formato2(t, c)) => Ok((t, c)),
            otro => Err(format!("{otro:?}")),
        }
    }

    /// T2 de TASK-262 (unitario): el `finish` que cierra anota los
    /// subagentes de las tres fases en el mismo `tarea.md`: `tokens_<fase>`
    /// exactos (implementacion, la suma de dos), una fila `agente:<id>` con
    /// su desglose cada uno y su modelo en `## Modelos`; el `agente:` ya
    /// anotado no se repite. Con `--tokens`, los agentes no entran; dos de
    /// la misma fase que juntos se salen del rango no escriben ninguno sin
    /// tumbar el cierre; ya terminada, nada.
    #[test]
    fn t262_finish_registra_los_tokens_de_todas_las_fases() -> Result<(), String> {
        let ya = "| 2026-11-10T10:00:00Z | implementacion | agente:ya | 1 | 2 | 3 | 1 | - | 7 | - | - |\n";
        let base = md("TASK-001", "en-revision", Some(ana().asignado())).replace(
            "<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>",
            "Hecho.",
        ) + "\n## Coste\n\n| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |\n|---|---|---|---|---|---|---|---|---|---|---|\n"
            + ya;
        let s = con_informes(base.clone(), &[('a', 1)]);
        let agentes = vec![
            agente("d1", "diseno", [1, 2, 3, 4], Some("claude-opus-5-5")),
            agente("ya", "implementacion", [1000, 0, 0, 0], Some("otro")),
            agente(
                "i1",
                "implementacion",
                [10, 0, 0, 5],
                Some("claude-sonnet-5-5"),
            ),
            agente("i2", "implementacion", [0, 20, 0, 0], None),
            agente("r1", "revision", [100, 0, 0, 0], Some("claude-haiku-5-5")),
            // Ronda 2 (MEN-2): el mismo agente repetido en la lista, una vez.
            agente(
                "i1",
                "implementacion",
                [10, 0, 0, 5],
                Some("claude-sonnet-5-5"),
            ),
        ];
        let op = Terminar::nueva("TASK-001", &ana(), AHORA).con_agentes(agentes.clone());
        let (t, c) = leida(&texto(&op.aplicar(&s)))?;
        assert_eq!(op.agentes_resultado(), Some(Ok(4)));
        assert_eq!(t.estado, TERMINADA);
        assert_eq!(
            (t.tokens_diseno, t.tokens_implementacion, t.tokens_revision),
            (Some(10), Some(35), Some(100))
        );
        let filas: Vec<(&str, &str, Vec<&str>)> = c
            .costes()
            .iter()
            .map(|f| (f.fase, f.fuente, f.numeros.to_vec()))
            .collect();
        let fecha = crate::fecha::instante(AHORA);
        assert_eq!(
            filas,
            vec![
                (
                    "implementacion",
                    "agente:ya",
                    vec!["1", "2", "3", "1", "-", "7"]
                ),
                ("diseno", "agente:d1", vec!["1", "2", "3", "4", "-", "10"]),
                (
                    "implementacion",
                    "agente:i1",
                    vec!["10", "0", "0", "5", "-", "15"]
                ),
                (
                    "implementacion",
                    "agente:i2",
                    vec!["0", "20", "0", "0", "-", "20"]
                ),
                (
                    "revision",
                    "agente:r1",
                    vec!["100", "0", "0", "0", "-", "100"]
                ),
            ]
        );
        assert!(
            c.escribir()
                .contains(&format!("| {fecha} | diseno | agente:d1 |"))
        );
        let modelos: Vec<(String, String)> = c.modelos().into_iter().collect();
        assert_eq!(
            modelos,
            [
                ("agente:d1", "claude-opus-5-5"),
                ("agente:i1", "claude-sonnet-5-5"),
                ("agente:r1", "claude-haiku-5-5"),
            ]
            .map(|(f, m)| (f.to_owned(), m.to_owned()))
        );

        // Con `--tokens` gana la cifra a mano (D5).
        let op = Terminar::nueva("TASK-001", &ana(), AHORA)
            .con_tokens(vec![("diseno", 5)])
            .con_agentes(agentes);
        let (t, c) = leida(&texto(&op.aplicar(&s)))?;
        assert_eq!(op.agentes_resultado(), Some(Err("con-tokens")));
        assert_eq!((t.tokens_diseno, t.tokens_revision), (Some(5), None));
        assert_eq!(c.costes().len(), 2);

        // Juntos fuera de rango: ninguno, y la tarea se cierra igual.
        let mitad = 1u64 << 52;
        let op = Terminar::nueva("TASK-001", &ana(), AHORA).con_agentes(vec![
            agente("g1", "revision", [mitad, 0, 0, 0], None),
            agente("g2", "revision", [mitad, 0, 0, 0], None),
        ]);
        let (t, c) = leida(&texto(&op.aplicar(&s)))?;
        assert_eq!(op.agentes_resultado(), Some(Err("fuera-de-rango")));
        assert_eq!((t.estado.as_str(), t.tokens_revision), (TERMINADA, None));
        assert_eq!(c.costes().len(), 1);

        // Ya terminada: nada.
        let cerrada = md("TASK-001", "terminada", Some(ana().asignado()));
        let op = Terminar::nueva("TASK-001", &ana(), AHORA).con_agentes(vec![agente(
            "d1",
            "diseno",
            [1, 0, 0, 0],
            None,
        )]);
        assert_eq!(
            op.aplicar(&estado(&[("TASK-001", cerrada)])),
            Ok(Vec::new())
        );
        assert_eq!(op.agentes_resultado(), Some(Err("ya-terminada")));
        Ok(())
    }

    /// TASK-055c criterios 1 y 2 (unitario): con `## Resultado` relleno y
    /// sin informes guardados, `regla-4d-sin-informe`. La ronda mas alta
    /// manda: una ronda vieja sin la seccion no frena; la ultima sin la
    /// seccion, sin `- Diluvio:` o empatada con otra que no la trae da
    /// `regla-4d-sin-seccion`. Nada se escribe al rechazar.
    #[test]
    fn terminar_exige_regla_4d() {
        let tarea = md("TASK-001", "en-revision", Some(ana().asignado())).replace(
            "<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>",
            "Hecho.",
        );
        let op = Terminar::nueva("TASK-001", &ana(), AHORA);
        let r = op.aplicar(&estado(&[("TASK-001", tarea.clone())]));
        assert_eq!(motivo(&r), Some("regla-4d-sin-informe"));
        // Quita de los `.md` de esos commits la seccion entera o una linea.
        let sin = |informes: &[(char, u32)], quitar: &str, commits: &str| {
            let mut s = con_informes(tarea.clone(), informes);
            for (ruta, texto) in &mut s.0 {
                let de_esos = commits
                    .chars()
                    .any(|c| ruta.contains(&format!("revision-ia-{c}")));
                if ruta.ends_with(".md") && de_esos {
                    *texto = texto.replace(quitar, "");
                }
            }
            op.aplicar(&s)
        };
        let vieja_sin = sin(&[('a', 1), ('b', 2)], "## Regla 4D", "a");
        assert_eq!(motivo(&vieja_sin), None, "{vieja_sin:?}");
        assert_eq!(vieja_sin.map(|c| c.len()), Ok(1));
        for (caso, r) in [
            (
                "ultima sin seccion",
                sin(&[('b', 1), ('a', 2)], "## Regla 4D", "a"),
            ),
            (
                "ultima sin diluvio",
                sin(&[('a', 2)], "- Diluvio: cumple\n", "a"),
            ),
            ("empate", sin(&[('b', 2), ('c', 2)], "## Regla 4D", "c")),
        ] {
            assert_eq!(motivo(&r), Some("regla-4d-sin-seccion"), "{caso}");
        }
    }

    /// Un informe guardado como [`guardado`], de origen `local` si `local`
    /// y sin la seccion de la Regla 4D en su `.md` si `!con_4d`.
    fn guardado_de(c: char, ronda: u32, local: bool, con_4d: bool) -> [(String, String); 2] {
        let mut i = crate::estado::prueba::informe("TASK-001", c, ronda);
        if local {
            i = i.local();
        }
        let [json, (ruta, md)] = crate::revision::GuardarRevision::nueva("TASK-001", &ana(), &i)
            .ficheros()
            .map(|(r, t)| (r, t.to_owned()));
        let md = if con_4d {
            md
        } else {
            md.replace("## Regla 4D", "")
        };
        [json, (ruta, md)]
    }

    /// TASK-001 en revision con `## Resultado` y esos informes guardados.
    fn con_guardados(guardados: &[[(String, String); 2]]) -> EnMemoria {
        let tarea = md("TASK-001", "en-revision", Some(ana().asignado())).replace(
            "<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>",
            "Hecho.",
        );
        let mut ficheros = vec![("TASK-001/tarea.md".to_owned(), tarea)];
        ficheros.extend(guardados.iter().flatten().cloned());
        EnMemoria(ficheros.into_iter().collect())
    }

    /// TASK-209c criterio 3 (unitario): con la base en `ci` no cuenta un
    /// informe `origen: local`, y se quita antes de buscar la ronda mas
    /// alta: solo el local, `regla-4d-sin-informe`; el local de ronda 5
    /// completo y el de la CI de ronda 3 sin la seccion,
    /// `regla-4d-sin-seccion` (manda el de la CI); el local de ronda 5 sin la
    /// seccion y el de la CI completo, cierra. En `local` valen los dos y
    /// manda la ronda 5.
    #[test]
    fn terminar_en_ci_no_admite_informes_locales() {
        let op = |m: Modo| Terminar::nueva("TASK-001", &ana(), AHORA).con_modo(m);
        let (ci, local) = (
            Modo::Ci {
                origen: Some(99001),
            },
            Modo::Local,
        );
        let casos = [
            (
                "solo local",
                vec![guardado_de('a', 5, true, true)],
                Some("regla-4d-sin-informe"),
                None,
            ),
            (
                "local alto completo, ci bajo sin seccion",
                vec![
                    guardado_de('a', 5, true, true),
                    guardado_de('b', 3, false, false),
                ],
                Some("regla-4d-sin-seccion"),
                None,
            ),
            (
                "local alto sin seccion, ci bajo completo",
                vec![
                    guardado_de('a', 5, true, false),
                    guardado_de('b', 3, false, true),
                ],
                None,
                Some("regla-4d-sin-seccion"),
            ),
        ];
        for (caso, guardados, en_ci, en_local) in casos {
            let s = con_guardados(&guardados);
            let r = op(ci).aplicar(&s);
            assert_eq!(motivo(&r), en_ci, "{caso} en ci: {r:?}");
            let r = op(local).aplicar(&s);
            assert_eq!(motivo(&r), en_local, "{caso} en local: {r:?}");
        }
    }

    /// TASK-209c criterio 1 (unitario): en `local`, con el commit que se
    /// mergeo, solo cuenta el informe de ese commit (de cualquier origen):
    /// el de otro commit de ronda mas alta no lo tapa y, sin el suyo,
    /// `regla-4d-sin-informe` aunque haya otros.
    #[test]
    fn terminar_en_local_exige_el_informe_del_commit_mergeado() {
        let s = con_guardados(&[
            guardado_de('a', 2, true, true),
            guardado_de('b', 1, false, false),
            guardado_de('c', 1, false, true),
        ]);
        let op = |sha: char| {
            Terminar::nueva("TASK-001", &ana(), AHORA)
                .con_modo(Modo::Local)
                .con_merge(&sha.to_string().repeat(40))
        };
        for (sha, esperado) in [
            ('a', None),
            ('b', Some("regla-4d-sin-seccion")),
            ('c', None),
            ('d', Some("regla-4d-sin-informe")),
        ] {
            let r = op(sha).aplicar(&s);
            assert_eq!(motivo(&r), esperado, "{sha}: {r:?}");
        }
    }

    /// TASK-209d (unitario): en `ci`, con el commit que mergeo la persona,
    /// solo cuenta el informe de la CI de ese commit: el `local` de ese
    /// commit no vale (`regla-4d-sin-informe`) y el de otro commit de la
    /// ronda mas alta sin la seccion no lo tapa.
    #[test]
    fn terminar_en_ci_con_merge_exige_el_informe_ci_del_commit() {
        let s = con_guardados(&[
            guardado_de('a', 2, true, true),
            guardado_de('b', 1, false, false),
            guardado_de('c', 1, false, true),
        ]);
        let op = |sha: char| {
            Terminar::nueva("TASK-001", &ana(), AHORA)
                .con_modo(Modo::Ci { origen: Some(99) })
                .con_merge(&sha.to_string().repeat(40))
        };
        for (sha, esperado) in [
            ('a', Some("regla-4d-sin-informe")),
            ('b', Some("regla-4d-sin-seccion")),
            ('c', None),
            ('d', Some("regla-4d-sin-informe")),
        ] {
            let r = op(sha).aplicar(&s);
            assert_eq!(motivo(&r), esperado, "{sha}: {r:?}");
        }
    }

    /// C9 y C10 (unitarios): la pausa anade su fila sin tocar estado,
    /// asignado ni rama; repetirla no escribe; reanudar anade la suya y
    /// reanudar sin pausa no escribe.
    #[test]
    fn pausa_y_reanudar_por_filas() {
        let yo = ana().asignado();
        let antes = md("TASK-001", "en-curso", Some(yo));
        let s = estado(&[("TASK-001", antes.clone())]);
        let reanudar = Pausar::nueva("TASK-001", &ana(), true, AHORA);
        assert_eq!(reanudar.aplicar(&s), Ok(Vec::new()));
        let pausa = Pausar::nueva("TASK-001", &ana(), false, AHORA);
        let pausada = texto(&pausa.aplicar(&s));
        let esperado = antes.replace("actualizado: \"2026-11-01\"", "actualizado: \"2026-11-17\"")
            + &fila("pausa");
        assert_eq!(pausada, esperado);
        assert!(!pausa.exige_red());
        assert_eq!(pausa.nombre(), "pausa");
        let s = estado(&[("TASK-001", pausada.clone())]);
        assert_eq!(pausa.aplicar(&s), Ok(Vec::new()));
        assert_eq!(texto(&reanudar.aplicar(&s)), pausada + &fila("reanudar"));
        assert_eq!(reanudar.nombre(), "reanudar");
    }

    /// TASK-172a (C3, unitario): la pausa con retomada escribe `## Retomada`
    /// y su fila; repetida con otro commit, solo reescribe la retomada
    /// (conserva la nota, sin fila); repetida igual, nada; reanudar anade
    /// su fila y deja la retomada; la pausa siguiente sin retomada la quita.
    #[test]
    fn pausa_con_retomada() {
        let yo = ana().asignado();
        let antes = md("TASK-001", "en-curso", Some(yo));
        let s = estado(&[("TASK-001", antes)]);
        let (c1, c2) = ("1".repeat(40), "2".repeat(40));
        let r = |commit: &str, nota: Option<&str>| Retomada {
            commit: Some(commit.to_owned()),
            nota: nota.map(str::to_owned),
        };
        let pausa = Pausar::nueva("TASK-001", &ana(), false, AHORA)
            .con_retomada(r(&c1, Some("seguir por C3")));
        let pausada = texto(&pausa.aplicar(&s));
        let c = Cuerpo::leer(&pausada);
        assert!(c.en_pausa());
        assert_eq!(c.retomada(), Ok(Some(r(&c1, Some("seguir por C3")))));
        assert!(pausada.ends_with(&fila("pausa")), "{pausada}");
        let s = estado(&[("TASK-001", pausada.clone())]);
        let otra = Pausar::nueva("TASK-001", &ana(), false, AHORA).con_retomada(r(&c2, None));
        let repetida = texto(&otra.aplicar(&s));
        assert_eq!(
            repetida,
            pausada.replace(&format!("- commit: {c1}"), &format!("- commit: {c2}"))
        );
        assert_eq!(pausa.aplicar(&s), Ok(Vec::new()));
        let s = estado(&[("TASK-001", repetida.clone())]);
        let vuelta = texto(&Pausar::nueva("TASK-001", &ana(), true, AHORA).aplicar(&s));
        assert_eq!(vuelta, repetida.clone() + &fila("reanudar"));
        let s = estado(&[("TASK-001", vuelta)]);
        let sin = texto(&Pausar::nueva("TASK-001", &ana(), false, AHORA).aplicar(&s));
        assert_eq!(Cuerpo::leer(&sin).retomada(), Ok(None));
        assert!(nota_valida("seguir por C3") && !nota_valida("a | b") && !nota_valida("a\nb"));
    }

    /// TASK-172a (C3, unitario): la anotacion con retomada va y vuelta; la
    /// de antes (solo el instante) se sigue leyendo; con un commit que no es
    /// SHA, una nota con control o campos de mas, ilegible.
    #[test]
    fn anotacion_de_la_pausa_con_retomada() {
        let sha = "a".repeat(40);
        let con = |commit: Option<&str>, nota: Option<&str>| {
            Pausar::nueva("TASK-001", &ana(), false, AHORA).con_retomada(Retomada {
                commit: commit.map(str::to_owned),
                nota: nota.map(str::to_owned),
            })
        };
        for (op, esperada) in [
            (
                con(Some(&sha), Some("seguir")),
                format!("pausa|TASK-001|7|ana|1794910830|{sha}|seguir"),
            ),
            (
                con(Some(&sha), None),
                format!("pausa|TASK-001|7|ana|1794910830|{sha}|"),
            ),
            (
                con(None, Some("solo nota")),
                "pausa|TASK-001|7|ana|1794910830||solo nota".to_owned(),
            ),
            (
                con(None, None),
                "pausa|TASK-001|7|ana|1794910830".to_owned(),
            ),
        ] {
            assert_eq!(op.anotacion(), esperada);
            let r = desde_anotacion(&esperada).map(|x| x.anotacion());
            assert_eq!(r.as_deref(), Some(esperada.as_str()));
        }
        for mala in [
            "pausa|TASK-001|7|ana|1|xyz|nota".to_owned(),
            format!("pausa|TASK-001|7|ana|1|{sha}|a\u{7}b"),
            format!("pausa|TASK-001|7|ana|1|{sha}|n|de-mas"),
            format!("pausa|TASK-001|7|ana|1|{sha}"),
            format!("reanudar|TASK-001|7|ana|1|{sha}|n"),
        ] {
            assert!(desde_anotacion(&mala).is_none(), "{mala}");
        }
    }

    /// Lo medido de la sesion `s-1`, acumulado.
    fn medido(uso: [u64; 4]) -> Coste {
        Coste {
            sesion: "s-1".to_owned(),
            fase: crate::tarea::FASE_PAUSA.to_owned(),
            uso: Uso::de_campos(uso),
        }
    }

    /// `tokens_implementacion` de un `tarea.md`.
    fn tokens(md: &str) -> Option<u64> {
        match crate::tarea::leer(md) {
            Ok(crate::tarea::Documento::Formato2(t, _)) => t.tokens_implementacion,
            _ => None,
        }
    }

    /// F8-2: la pausa anota bytes de contrato de fase en
    /// `tokens_operaciones_git` (no en implementacion).
    #[test]
    fn pausa_anota_operaciones_git_por_bytes() {
        let ops = |md: &str| match crate::tarea::leer(md) {
            Ok(crate::tarea::Documento::Formato2(t, _)) => {
                (t.tokens_operaciones_git, t.tokens_implementacion)
            }
            _ => (None, Some(u64::MAX)),
        };
        let antes = md("TASK-001", "en-curso", Some(ana().asignado()));
        let s = estado(&[("TASK-001", antes)]);
        let op = Pausar::nueva("TASK-001", &ana(), false, AHORA).con_operaciones_git(42);
        let pausada = texto(&op.aplicar(&s));
        assert_eq!(ops(&pausada), (Some(42), None));
        // Mutacion: 0 no escribe.
        let s = estado(&[(
            "TASK-001",
            md("TASK-001", "en-curso", Some(ana().asignado())),
        )]);
        let cero = Pausar::nueva("TASK-001", &ana(), false, AHORA).con_operaciones_git(0);
        assert_eq!(ops(&texto(&cero.aplicar(&s))).0, None);
    }

    /// F8-2 / IMP-3: los bytes viajan en la anotacion; al reconstruir y
    /// aplicar, el frontmatter sigue en 42 (re-ejecucion de pendiente).
    #[test]
    fn anotacion_conserva_operaciones_git() {
        let ops = |md: &str| match crate::tarea::leer(md) {
            Ok(crate::tarea::Documento::Formato2(t, _)) => t.tokens_operaciones_git,
            _ => Some(u64::MAX),
        };
        let op = Pausar::nueva("TASK-001", &ana(), false, AHORA).con_operaciones_git(42);
        let a = op.anotacion();
        assert!(a.ends_with("|42"), "{a}");
        let vuelta = desde_anotacion(&a).map(|x| x.anotacion());
        assert_eq!(vuelta.as_deref(), Some(a.as_str()));
        let s = estado(&[(
            "TASK-001",
            md("TASK-001", "en-curso", Some(ana().asignado())),
        )]);
        let aplicada = desde_anotacion(&a).and_then(|x| match x.aplicar(&s) {
            Ok(c) => Some(ops(&texto(&Ok(c)))),
            Err(_) => None,
        });
        assert_eq!(aplicada, Some(Some(42)));
        // 0 no entra en la anotacion (sigue siendo solo el instante).
        let cero = Pausar::nueva("TASK-001", &ana(), false, AHORA).con_operaciones_git(0);
        assert_eq!(cero.anotacion(), "pausa|TASK-001|7|ana|1794910830");
    }

    /// TASK-172b C1 y C2 (unitario): la pausa con coste escribe la fila de
    /// `## Coste` y `tokens_implementacion` en el mismo `tarea.md` que su
    /// fila `pausa`; repetida con la misma cifra no escribe nada; con una
    /// mayor, solo la diferencia (`dif:`), sin otra fila de transicion.
    #[test]
    fn pausa_con_coste_resta_lo_ya_anotado() {
        let antes = md("TASK-001", "en-curso", Some(ana().asignado()));
        let s = estado(&[("TASK-001", antes)]);
        let op = Pausar::nueva("TASK-001", &ana(), false, AHORA).con_coste(medido([1, 2, 3, 4]));
        let r = op.aplicar(&s);
        assert_eq!(r.as_ref().map(Vec::len), Ok(1));
        let pausada = texto(&r);
        assert_eq!(op.aplicado(), Some(Aplicado::Sumado(10)));
        assert_eq!(tokens(&pausada), Some(10));
        let c = Cuerpo::leer(&pausada);
        assert!(c.en_pausa());
        let filas = c.costes();
        assert_eq!(
            filas
                .iter()
                .map(|f| (f.fuente, f.total()))
                .collect::<Vec<_>>(),
            [("sesion:s-1", "10")]
        );
        assert_eq!(filas[0].texto_fecha, instante(AHORA));
        let s = estado(&[("TASK-001", pausada)]);
        assert_eq!(op.aplicar(&s), Ok(Vec::new()));
        assert_eq!(op.aplicado(), Some(Aplicado::Sumado(0)));
        let mas = Pausar::nueva("TASK-001", &ana(), false, AHORA).con_coste(medido([1, 2, 13, 4]));
        let otra = texto(&mas.aplicar(&s));
        assert_eq!(tokens(&otra), Some(20));
        let c2 = Cuerpo::leer(&otra);
        assert_eq!(c2.transiciones().len(), c.transiciones().len());
        assert_eq!(
            c2.costes()
                .iter()
                .map(|f| (f.fuente, f.total()))
                .collect::<Vec<_>>(),
            [("sesion:s-1", "10"), ("sesion:dif:s-1", "10")]
        );
        // Reanudar no toca el coste.
        let s = estado(&[("TASK-001", otra.clone())]);
        let vuelta = texto(&Pausar::nueva("TASK-001", &ana(), true, AHORA).aplicar(&s));
        assert_eq!(tokens(&vuelta), Some(20));
        assert_eq!(Cuerpo::leer(&vuelta).costes().len(), 2);
    }

    /// TASK-172b C2 (unitario): la anotacion lleva la cifra ACUMULADA y va y
    /// vuelta (con y sin retomada); re-ejecutar la pendiente dos veces deja
    /// una sola fila; una pendiente sin cifra (la de TASK-172a) o con la
    /// cifra ilegible se re-ejecuta como pausa sin coste: nunca mide.
    #[test]
    fn pendiente_con_coste_no_duplica() -> Result<(), String> {
        let op = Pausar::nueva("TASK-001", &ana(), false, AHORA).con_coste(medido([1, 2, 3, 4]));
        let a = op.anotacion();
        assert_eq!(
            a,
            "pausa|TASK-001|7|ana|1794910830|||s-1|implementacion|1|2|3|4"
        );
        let leida = |a: &str| desde_anotacion(a).ok_or_else(|| format!("ilegible: {a}"));
        assert_eq!(leida(&a)?.anotacion(), a);
        let s = estado(&[(
            "TASK-001",
            md("TASK-001", "en-curso", Some(ana().asignado())),
        )]);
        let una = texto(&leida(&a)?.aplicar(&s));
        assert_eq!(tokens(&una), Some(10));
        let s2 = estado(&[("TASK-001", una.clone())]);
        assert_eq!(leida(&a)?.aplicar(&s2), Ok(Vec::new()));
        assert_eq!(Cuerpo::leer(&una).costes().len(), 1);
        for sin in [
            "pausa|TASK-001|7|ana|1794910830",
            "pausa|TASK-001|7|ana|1794910830||",
            "pausa|TASK-001|7|ana|1794910830|||s-1|implementacion|1|x|3|4",
            "pausa|TASK-001|7|ana|1794910830|||s-1|implementacion|1||3|4",
            "pausa|TASK-001|7|ana|1794910830|||../s|implementacion|1|2|3|4",
            "pausa|TASK-001|7|ana|1794910830|||s-1|plan|1|2|3|4",
        ] {
            let p = texto(&leida(sin)?.aplicar(&s));
            let c = Cuerpo::leer(&p);
            assert!(c.en_pausa(), "{sin}");
            assert!(c.costes().is_empty(), "{sin}");
            assert_eq!(tokens(&p), None, "{sin}");
        }
        for mala in [
            "pausa|TASK-001|7|ana|1|||s-1|implementacion|1|2|3",
            // 7 campos de cola con ops no digitos, o 8 campos: ilegible.
            "pausa|TASK-001|7|ana|1|||s-1|implementacion|1|2|3|4|x",
            "pausa|TASK-001|7|ana|1|||s-1|implementacion|1|2|3|4|5|6",
            "pausa|TASK-001|7|ana|1|xyz||s-1|implementacion|1|2|3|4",
            "reanudar|TASK-001|7|ana|1|||s-1|implementacion|1|2|3|4",
        ] {
            assert!(desde_anotacion(mala).is_none(), "{mala}");
        }
        // Coste + ops (7 campos de cola) va y vuelta.
        let con_ops = "pausa|TASK-001|7|ana|1|||s-1|implementacion|1|2|3|4|5";
        assert_eq!(
            desde_anotacion(con_ops).map(|x| x.anotacion()).as_deref(),
            Some(con_ops)
        );
        let sha = "a".repeat(40);
        let con = op.con_retomada(Retomada {
            commit: Some(sha.clone()),
            nota: Some("n".to_owned()),
        });
        let a = con.anotacion();
        assert_eq!(
            a,
            format!("pausa|TASK-001|7|ana|1794910830|{sha}|n|s-1|implementacion|1|2|3|4")
        );
        assert_eq!(leida(&a)?.anotacion(), a);
        Ok(())
    }

    /// Criterio 2 de TASK-039: con el modo congelado por `tc2 plan`, la
    /// fila de la pausa lleva ese modo, no `manual` fijo.
    #[test]
    fn la_pausa_lleva_el_modo_congelado() {
        let yo = ana().asignado();
        let plan = format!(
            "| 2026-11-16T09:00:00Z | plan | automatico | agente | {} |\n",
            crate::VERSION
        );
        let antes = md("TASK-001", "en-curso", Some(yo)) + &plan;
        let s = estado(&[("TASK-001", antes)]);
        let pausada = texto(&Pausar::nueva("TASK-001", &ana(), false, AHORA).aplicar(&s));
        assert!(
            pausada.ends_with(&format!(
                "| pausa | automatico | agente | {} |\n",
                crate::VERSION
            )),
            "{pausada}"
        );
    }

    /// C6 y C7 (unitarios): pausar o reanudar la de otra persona, una
    /// terminada o una descartada se rechaza.
    #[test]
    fn pausa_rechazos() {
        let s = estado(&[
            (
                "TASK-001",
                md("TASK-001", "planificada", Asignado::persona(9, "beto")),
            ),
            ("TASK-002", md("TASK-002", "terminada", None)),
            ("TASK-003", md("TASK-003", DESCARTADA, None)),
        ]);
        for reanudar in [false, true] {
            let op = Pausar::nueva("TASK-001", &ana(), reanudar, AHORA);
            assert_eq!(motivo(&op.aplicar(&s)), Some("de-otra-persona"));
            assert_eq!(op.base.dueno.login().as_deref(), Some("beto"));
            for (id, esperado) in [("TASK-002", "terminada"), ("TASK-003", "descartada")] {
                let r = Pausar::nueva(id, &ana(), reanudar, AHORA).aplicar(&s);
                assert_eq!(motivo(&r), Some(esperado), "{id} {reanudar}");
            }
        }
    }

    #[test]
    fn motivo_del_descarte() {
        for bueno in [
            "x",
            "ya no hace falta | por TASK-002",
            &"a".repeat(MOTIVO_MAX),
        ] {
            assert!(motivo_valido(bueno), "{bueno}");
        }
        for malo in [
            "",
            "   ",
            "a\nb",
            "a\tb",
            "a\u{2028}b",
            &"a".repeat(MOTIVO_MAX + 1),
        ] {
            assert!(!motivo_valido(malo), "{malo:?}");
        }
    }

    /// Las anotaciones se reconstruyen igual (la pausa, con su instante) y
    /// las malas no.
    #[test]
    fn anotacion_ida_y_vuelta() {
        let ops: [Box<dyn Operacion>; 3] = [
            Box::new(Descartar::nueva("TASK-001", &ana(), "por | esto", AHORA)),
            Box::new(Pausar::nueva("TASK-001", &ana(), false, AHORA)),
            Box::new(Pausar::nueva("TASK-001", &ana(), true, AHORA)),
        ];
        let anotaciones: Vec<String> = ops.iter().map(|o| o.anotacion()).collect();
        assert_eq!(
            anotaciones,
            [
                "descartar|TASK-001|7|ana|por | esto",
                "pausa|TASK-001|7|ana|1794910830",
                "reanudar|TASK-001|7|ana|1794910830",
            ]
        );
        for (o, a) in ops.iter().zip(&anotaciones) {
            let r = desde_anotacion(a);
            assert_eq!(
                r.as_ref()
                    .map(|x| (x.nombre().to_owned(), x.anotacion(), x.exige_red())),
                Some((o.nombre().to_owned(), a.clone(), o.exige_red()))
            );
        }
        for mala in [
            "descartar|TASK-001|7|ana",
            "descartar|TASK-001|7|ana|",
            "descartar|TASK-001|7|ana| ",
            "descartar|TASK-1|7|ana|m",
            "descartar|TASK-001|0|ana|m",
            "pausa|TASK-001|7|ana",
            "pausa|TASK-001|7|ana|x",
            "pausa|TASK-001|x|ana|1",
            "reanudar|TASK-01|7|ana|1",
            "start|TASK-001|7|ana|1",
        ] {
            assert!(desde_anotacion(mala).is_none(), "{mala}");
        }
    }
}
