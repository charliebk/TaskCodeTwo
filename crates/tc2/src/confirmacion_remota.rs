//! Confirmacion remota de `approve` y `finish` por la review de un PR de
//! GitHub (ADR F11-3, decision B1; TASK-297 es su T-B). Modulo puro, sin
//! red, git ni i18n, que comparten el PC (T-C) y la CI (T-D):
//!
//! - [`derivar`] (D1 del ADR) da el titulo, el cuerpo y el mensaje del commit
//!   S del PR de confirmacion a partir del verbo, las tareas (con su titulo
//!   en esa version), el `nonce` y el repo. Es la unica definicion del
//!   formato (D2 del plan de TASK-297).
//! - [`verificar`] (D4 del ADR) comprueba, en un orden fijo (D4 del plan),
//!   que un PR leido de la plataforma confirma exactamente eso: no se parsea
//!   S para aceptarlo, se compara con lo derivado.
//! - [`MarcaConfirmacion`] es el formato de los trailers `Confirmacion*` del
//!   commit de estado que la escribe (D9 del plan); sus claves estan
//!   reservadas en `git::estado::fijo_valido`.
//!
//! El enlace de `approve` apunta al commit canonico del plan (R295-N2): el
//! primero de la rama de estado que introduce el blob, que da
//! `git::estado::plan_canonico`, junto con el titulo de la tarea en ese
//! commit.

use crate::plataforma::{Aprobador, Personas};
use crate::presencia::{Desafio, MAX_LOTE, Verbo};

/// Base fija de los PR de confirmacion: raiz vacia que nunca se mergea (D1
/// del ADR).
pub const BASE: &str = "tc2/confirmaciones";

/// Prefijo de la rama de cada PR de confirmacion; la sigue el `nonce`.
pub const PREFIJO_RAMA: &str = "tc2/confirmacion/";

/// Frase fija con la que empieza el cuerpo del PR (D2 del plan).
pub const FRASE: &str = "Confirmacion remota de tc2 (ADR F11-3): aprobar este PR confirma exactamente lo de abajo. No se mergea.";

/// Trailer del commit de estado confirmado por esta via; su valor es
/// [`VALOR_GITHUB`].
pub const CONFIRMACION: &str = "Confirmacion";

/// Trailer con el numero del PR de confirmacion.
pub const CONFIRMACION_PR: &str = "Confirmacion-Pr";

/// Trailer con el sha del commit S aprobado.
pub const CONFIRMACION_COMMIT: &str = "Confirmacion-Commit";

/// Valor de [`CONFIRMACION`].
pub const VALOR_GITHUB: &str = "github";

/// Las claves reservadas (D9 del plan): ningun fijo de un sello las usa
/// (`git::estado::fijo_valido`).
pub const CLAVES: [&str; 3] = [CONFIRMACION, CONFIRMACION_PR, CONFIRMACION_COMMIT];

/// Tope de caracteres del titulo de la tarea en el titulo del PR (texto no
/// confiable, F1-9, saneado con [`crate::tablero::sanear`]).
pub const MAX_TITULO: usize = 60;

/// Una tarea del desafio con lo que hace falta para derivar y verificar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TareaRemota {
    /// `TASK-NNN`.
    pub id: String,
    /// La version que se confirma: el `Plan-Blob` en `approve`, la punta en
    /// `finish` (40 hex en minuscula).
    pub version: String,
    /// El titulo de la tarea en esa version, sin sanear.
    pub titulo: String,
    /// En `approve`, el commit canonico del plan (R295-N2); en `finish`,
    /// `None`.
    pub enlace: Option<String>,
    /// Segundos desde 1970 de la ultima decision sobre la tarea por
    /// cualquier camino (D6 del plan); `None` si no hay.
    pub ultima_decision: Option<i64>,
}

/// Lo derivado de un desafio (D1 del ADR): titulo del PR (primera linea de
/// S), cuerpo del PR y mensaje completo de S.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Derivado {
    /// Titulo del PR.
    pub titulo: String,
    /// Cuerpo del PR.
    pub cuerpo: String,
    /// Mensaje del commit S, sin salto final.
    pub mensaje: String,
}

/// El PR de confirmacion tal como lo da la plataforma.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrLeido {
    /// Titulo.
    pub titulo: String,
    /// Cuerpo.
    pub cuerpo: String,
    /// Rama base.
    pub base: String,
    /// Rama de la cabeza.
    pub rama: String,
    /// Tipos de evento de su linea de tiempo (`renamed`...).
    pub eventos: Vec<String>,
}

/// El commit S de la cabeza del PR.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommitS {
    /// Su sha.
    pub sha: String,
    /// Su mensaje completo.
    pub mensaje: String,
}

/// Lo que recibe [`verificar`]. Los `aprobadores` ya vienen reducidos a la
/// ultima review que decide de cada cuenta (D5 del plan: la regla vive en
/// `plataforma::github`).
#[derive(Debug, Clone, Copy)]
pub struct Entrada<'a> {
    /// Verbo del commit de estado.
    pub verbo: Verbo,
    /// Tareas `(id, version)` del commit de estado, con titulo y enlace.
    pub tareas: &'a [TareaRemota],
    /// `dueno/nombre`.
    pub repo: &'a str,
    /// El PR.
    pub pr: &'a PrLeido,
    /// Su commit S.
    pub s: &'a CommitS,
    /// Las aprobaciones vigentes del PR.
    pub aprobadores: &'a [Aprobador],
    /// La lista de personas de la base.
    pub personas: &'a Personas,
    /// Los commits de estado que citan S (`Confirmacion-Commit`).
    pub citas_de_s: &'a [String],
    /// El commit que se verifica (en la CI); `None` en el PC (D7 del plan).
    pub commit_propio: Option<&'a str>,
}

/// Lo que da una verificacion aceptada.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verificada {
    /// El `nonce` del desafio.
    pub nonce: String,
    /// Los ids de todas las personas cuya aprobacion vale, ordenados
    /// (R295-N3: entran todos en `firmantes` de D6a).
    pub aprobadores: Vec<u64>,
}

/// Por que no se acepta (una variante por condicion de D4, en su orden).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rechazo {
    /// Verbo, tareas, repo o `nonce` fuera de forma.
    DesafioInvalido,
    /// S no tiene exactamente una linea `nonce=` de 32 hex.
    SinNonce,
    /// La rama no es `tc2/confirmacion/<nonce>`.
    RamaDistinta,
    /// La base no es [`BASE`].
    BaseDistinta,
    /// El mensaje de S no es el derivado.
    MensajeDistinto,
    /// El titulo del PR no es el derivado.
    TituloDistinto,
    /// El cuerpo del PR no es el derivado.
    CuerpoDistinto,
    /// El PR cambio de titulo.
    Renombrado,
    /// Otro commit de estado ya cita S.
    YaUsado,
    /// Ninguna persona de la lista aprueba S.
    SinAprobacion,
    /// Ninguna aprobacion posterior y alguna sin fecha legible.
    FechaIlegible,
    /// Las aprobaciones son anteriores a la ultima decision.
    AprobacionAnterior,
}

impl Rechazo {
    /// Codigo estable (D12 del plan: sin cambios de catalogo).
    pub fn motivo(self) -> &'static str {
        match self {
            Self::DesafioInvalido => "desafio-invalido",
            Self::SinNonce => "sin-nonce",
            Self::RamaDistinta => "rama-distinta",
            Self::BaseDistinta => "base-distinta",
            Self::MensajeDistinto => "mensaje-distinto",
            Self::TituloDistinto => "titulo-distinto",
            Self::CuerpoDistinto => "cuerpo-distinto",
            Self::Renombrado => "renombrado",
            Self::YaUsado => "ya-usado",
            Self::SinAprobacion => "sin-aprobacion",
            Self::FechaIlegible => "fecha-ilegible",
            Self::AprobacionAnterior => "aprobacion-anterior",
        }
    }
}

/// `n` cifras hexadecimales en minuscula (version, enlace, `nonce`, sha de S;
/// tambien la version de `git::estado::plan_canonico`).
pub(crate) fn es_hex(t: &str, n: usize) -> bool {
    t.len() == n && distribucion::hex_minuscula(t)
}

/// D3 del plan: `approve` de 1 a [`MAX_LOTE`] tareas o `finish` de una; ids
/// validos; version de 40 hex; enlace de 40 hex en `approve` y ninguno en
/// `finish`; repo `dueno/nombre`.
fn validar(verbo: Verbo, tareas: &[TareaRemota], repo: &str) -> Result<(), Rechazo> {
    let cuantas = match verbo {
        Verbo::Approve => (1..=MAX_LOTE).contains(&tareas.len()),
        Verbo::Finish => tareas.len() == 1,
        _ => false,
    };
    let validas = tareas.iter().all(|t| {
        let enlace = match verbo {
            Verbo::Approve => t.enlace.as_deref().is_some_and(|e| es_hex(e, 40)),
            _ => t.enlace.is_none(),
        };
        crate::tarea::id_valido(&t.id) && es_hex(&t.version, 40) && enlace
    });
    if cuantas && validas && crate::plataforma::github::repo_valido(repo) {
        Ok(())
    } else {
        Err(Rechazo::DesafioInvalido)
    }
}

/// La linea de enlace de `t` (D2 del plan): el plan en su commit canonico en
/// `approve`, la punta en `finish`.
fn enlace(verbo: Verbo, repo: &str, t: &TareaRemota) -> String {
    match &t.enlace {
        Some(c) if verbo == Verbo::Approve => format!(
            "plan {}: https://github.com/{repo}/blob/{c}/{}",
            t.id,
            crate::plan::plantillas::ruta_plan_final(&t.id)
        ),
        _ => format!(
            "punta {}: https://github.com/{repo}/commit/{}",
            t.id, t.version
        ),
    }
}

/// Titulo, cuerpo y mensaje de S del desafio (D1 del ADR, D2 y D3 del
/// plan). El texto firmado sale de [`Desafio::texto`]; el titulo de la
/// tarea, saneado ([`crate::tablero::sanear`], [`MAX_TITULO`]); vacio tras
/// sanear, [`Rechazo::DesafioInvalido`].
pub fn derivar(
    verbo: Verbo,
    tareas: &[TareaRemota],
    nonce: &str,
    repo: &str,
) -> Result<Derivado, Rechazo> {
    validar(verbo, tareas, repo)?;
    if !es_hex(nonce, 32) {
        return Err(Rechazo::DesafioInvalido);
    }
    let desafio = Desafio {
        verbo,
        tareas: tareas
            .iter()
            .map(|t| (t.id.clone(), t.version.clone()))
            .collect(),
        nonce: nonce.to_owned(),
    };
    let titulo = match tareas {
        [t] => {
            let limpio = crate::tablero::sanear(&t.titulo, MAX_TITULO);
            if limpio.is_empty() {
                return Err(Rechazo::DesafioInvalido);
            }
            format!(
                "tc2 {} {} v{} ({limpio})",
                verbo.nombre(),
                t.id,
                &t.version[..8]
            )
        }
        _ => format!(
            "tc2 {} {} (lote de {})",
            verbo.nombre(),
            desafio.ids(),
            tareas.len()
        ),
    };
    let enlaces: Vec<String> = tareas.iter().map(|t| enlace(verbo, repo, t)).collect();
    let firmado = format!("{}\n{}", desafio.texto(), enlaces.join("\n"));
    Ok(Derivado {
        mensaje: format!("{titulo}\n\n{firmado}"),
        cuerpo: format!("{FRASE}\n\n{firmado}"),
        titulo,
    })
}

/// El `nonce` de S: su unica linea `nonce=` con 32 hex (paso 2 de D4).
fn nonce_de(mensaje: &str) -> Option<&str> {
    let mut lineas = mensaje.lines().filter_map(|l| l.strip_prefix("nonce="));
    let nonce = lineas.next()?;
    (lineas.next().is_none() && es_hex(nonce, 32)).then_some(nonce)
}

/// D4 del ADR en el orden fijo de D4 del plan; el primer fallo decide.
pub fn verificar(e: &Entrada<'_>) -> Result<Verificada, Rechazo> {
    // (1) Forma de lo que viene del commit de estado.
    validar(e.verbo, e.tareas, e.repo)?;
    // (2) El nonce, unico dato que se toma de fuera.
    let nonce = nonce_de(&e.s.mensaje).ok_or(Rechazo::SinNonce)?;
    // (3) y (4) Rama y base.
    if e.pr.rama != format!("{PREFIJO_RAMA}{nonce}") {
        return Err(Rechazo::RamaDistinta);
    }
    if e.pr.base != BASE {
        return Err(Rechazo::BaseDistinta);
    }
    // (5) S igual a lo derivado; solo se tolera un salto final (D10).
    let d = derivar(e.verbo, e.tareas, nonce, e.repo)?;
    let s = e.s.mensaje.strip_suffix('\n').unwrap_or(&e.s.mensaje);
    if s != d.mensaje {
        return Err(Rechazo::MensajeDistinto);
    }
    // (6) y (7) Titulo y cuerpo exactos.
    if e.pr.titulo != d.titulo {
        return Err(Rechazo::TituloDistinto);
    }
    if e.pr.cuerpo != d.cuerpo {
        return Err(Rechazo::CuerpoDistinto);
    }
    // (8) Sin cambios de titulo.
    if e.pr.eventos.iter().any(|ev| ev == "renamed") {
        return Err(Rechazo::Renombrado);
    }
    // (9) Un solo uso (D7).
    if e.citas_de_s
        .iter()
        .any(|c| Some(c.as_str()) != e.commit_propio)
    {
        return Err(Rechazo::YaUsado);
    }
    // (10) Personas de la lista que aprueban S.
    let candidatos: Vec<&Aprobador> = e
        .aprobadores
        .iter()
        .filter(|a| a.usuario.es_persona(e.personas) && a.commit.as_deref() == Some(&e.s.sha))
        .collect();
    if candidatos.is_empty() {
        return Err(Rechazo::SinAprobacion);
    }
    // (11) Posteriores a la ultima decision de cualquier tarea (D6).
    let umbral = e.tareas.iter().filter_map(|t| t.ultima_decision).max();
    let fecha = |a: &Aprobador| a.enviada.as_deref().and_then(crate::fecha::segundos_de);
    let mut ids: Vec<u64> = candidatos
        .iter()
        .filter(|a| fecha(a).is_some_and(|f| umbral.is_none_or(|u| f > u)))
        .map(|a| a.usuario.id)
        .collect();
    if ids.is_empty() {
        return Err(if candidatos.iter().any(|a| fecha(a).is_none()) {
            Rechazo::FechaIlegible
        } else {
            Rechazo::AprobacionAnterior
        });
    }
    // (12) Todos los que valen (R295-N3).
    ids.sort_unstable();
    ids.dedup();
    Ok(Verificada {
        nonce: nonce.to_owned(),
        aprobadores: ids,
    })
}

/// Lo que marca el commit de estado escrito por una confirmacion remota
/// (D3 del ADR, D9 del plan): unica definicion del formato de los trailers
/// `Confirmacion: github`, `Confirmacion-Pr` y `Confirmacion-Commit`. Van en
/// el mensaje (como `Operacion:`), no como fijos de un sello.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MarcaConfirmacion {
    /// Numero del PR de confirmacion.
    pub pr: u64,
    /// Sha del commit S aprobado.
    pub commit: String,
}

impl MarcaConfirmacion {
    /// Los tres trailers, en ese orden.
    pub fn trailers(&self) -> Vec<(&'static str, String)> {
        vec![
            (CONFIRMACION, VALOR_GITHUB.to_owned()),
            (CONFIRMACION_PR, self.pr.to_string()),
            (CONFIRMACION_COMMIT, self.commit.clone()),
        ]
    }

    /// La marca de `mensaje` si lleva `Confirmacion: github`, un
    /// `Confirmacion-Pr` mayor que 0 y un `Confirmacion-Commit` de 40 hex;
    /// si no, `None`.
    pub fn leer(mensaje: &str) -> Option<Self> {
        use crate::git::estado::trailer_de;
        if trailer_de(mensaje, CONFIRMACION)? != VALOR_GITHUB {
            return None;
        }
        let pr: u64 = trailer_de(mensaje, CONFIRMACION_PR)?.parse().ok()?;
        let commit = trailer_de(mensaje, CONFIRMACION_COMMIT)?;
        (pr > 0 && es_hex(commit, 40)).then(|| Self {
            pr,
            commit: commit.to_owned(),
        })
    }
}

#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
#[cfg(test)]
mod tests {
    use super::*;
    use crate::plataforma::github::aprobadores_de_json;

    const REPO: &str = "dueno/repo";
    const NONCE: &str = "0123456789abcdef0123456789abcdef";
    /// Ultima decision de la fixture y una review un segundo despues.
    const DECISION: &str = "2026-12-30T10:00:00Z";
    const DESPUES: &str = "2026-12-30T10:00:01Z";

    fn sha(c: char) -> String {
        c.to_string().repeat(40)
    }

    fn tarea(id: &str, version: char, titulo: &str) -> TareaRemota {
        TareaRemota {
            id: id.to_owned(),
            version: sha(version),
            titulo: titulo.to_owned(),
            enlace: Some(sha('c')),
            ultima_decision: crate::fecha::segundos_de(DECISION),
        }
    }

    fn review(
        estado: &str,
        login: &str,
        id: u64,
        tipo: &str,
        commit: &str,
        fecha: Option<&str>,
    ) -> String {
        let fecha = fecha.map_or(String::new(), |f| format!(r#","submitted_at":"{f}""#));
        format!(
            r#"{{"state":"{estado}","commit_id":"{commit}","user":{{"login":"{login}","id":{id},"type":"{tipo}"}}{fecha}}}"#
        )
    }

    fn aprueba(id: u64) -> String {
        review("APPROVED", "ana", id, "User", &sha('5'), Some(DESPUES))
    }

    /// Un caso de D4 que se puede estropear de uno en uno.
    struct Caso {
        verbo: Verbo,
        tareas: Vec<TareaRemota>,
        pr: PrLeido,
        s: CommitS,
        reviews: Vec<String>,
        citas: Vec<String>,
        propio: Option<String>,
    }

    impl Caso {
        /// El caso valido: PR y S de [`derivar`], aprobado por 1001.
        fn valido(verbo: Verbo, tareas: Vec<TareaRemota>) -> Self {
            let d = derivar(verbo, &tareas, NONCE, REPO).expect("derivable");
            Self {
                verbo,
                tareas,
                pr: PrLeido {
                    titulo: d.titulo,
                    cuerpo: d.cuerpo,
                    base: BASE.to_owned(),
                    rama: format!("{PREFIJO_RAMA}{NONCE}"),
                    eventos: vec!["committed".to_owned()],
                },
                s: CommitS {
                    sha: sha('5'),
                    mensaje: d.mensaje,
                },
                reviews: vec![aprueba(1001)],
                citas: vec![],
                propio: None,
            }
        }

        fn verificar(&self) -> Result<Verificada, Rechazo> {
            let json = format!("[{}]", self.reviews.join(","));
            let (_, aprobadores) = aprobadores_de_json(&json).expect("json");
            verificar(&Entrada {
                verbo: self.verbo,
                tareas: &self.tareas,
                repo: REPO,
                pr: &self.pr,
                s: &self.s,
                aprobadores: &aprobadores,
                personas: &Personas::nuevas([1001, 1002]),
                citas_de_s: &self.citas,
                commit_propio: self.propio.as_deref(),
            })
        }
    }

    fn una() -> Caso {
        Caso::valido(Verbo::Approve, vec![tarea("TASK-001", 'a', "Uno")])
    }

    /// Criterio 1 (D1 del ADR, D2 y D3 del plan): textos literales de
    /// approve de una, lote de dos y finish, con `Desafio::texto()` byte a
    /// byte dentro; titulo hostil saneado; entradas invalidas rechazadas.
    #[test]
    fn t297_derivar_titulo_cuerpo_y_s_del_desafio() {
        let (a, b, c) = (sha('a'), sha('b'), sha('c'));
        let ruta = "planificacion/plan-final.md";
        let firmado_uno = format!(
            "tc2-confirmacion\nverbo=approve\ntarea=TASK-001 version={a}\nnonce={NONCE}\n\nplan TASK-001: https://github.com/{REPO}/blob/{c}/TASK-001/{ruta}"
        );
        let d = derivar(
            Verbo::Approve,
            &[tarea("TASK-001", 'a', "Uno")],
            NONCE,
            REPO,
        )
        .unwrap();
        assert_eq!(d.titulo, "tc2 approve TASK-001 vaaaaaaaa (Uno)");
        assert_eq!(d.mensaje, format!("{}\n\n{firmado_uno}", d.titulo));
        assert_eq!(d.cuerpo, format!("{FRASE}\n\n{firmado_uno}"));
        let desafio = Desafio {
            verbo: Verbo::Approve,
            tareas: vec![("TASK-001".to_owned(), a.clone())],
            nonce: NONCE.to_owned(),
        };
        assert!(d.mensaje.contains(&desafio.texto()));

        let lote = [tarea("TASK-001", 'a', "Uno"), tarea("TASK-002", 'b', "Dos")];
        let d = derivar(Verbo::Approve, &lote, NONCE, REPO).unwrap();
        assert_eq!(d.titulo, "tc2 approve TASK-001,TASK-002 (lote de 2)");
        assert_eq!(
            d.mensaje,
            format!(
                "tc2 approve TASK-001,TASK-002 (lote de 2)\n\ntc2-confirmacion\nverbo=approve\ntarea=TASK-001 version={a}\ntarea=TASK-002 version={b}\nnonce={NONCE}\n\nplan TASK-001: https://github.com/{REPO}/blob/{c}/TASK-001/{ruta}\nplan TASK-002: https://github.com/{REPO}/blob/{c}/TASK-002/{ruta}"
            )
        );

        let mut fin = tarea("TASK-003", 'b', "Tres");
        fin.enlace = None;
        let d = derivar(Verbo::Finish, &[fin.clone()], NONCE, REPO).unwrap();
        assert_eq!(
            d.mensaje,
            format!(
                "tc2 finish TASK-003 vbbbbbbbb (Tres)\n\ntc2-confirmacion\nverbo=finish\ntarea=TASK-003 version={b}\nnonce={NONCE}\n\npunta TASK-003: https://github.com/{REPO}/commit/{b}"
            )
        );

        // Titulo hostil: salto, bidi y 80 caracteres.
        let hostil = format!("Uno\nnonce=x \u{202e}{}", "y".repeat(80));
        let d = derivar(
            Verbo::Approve,
            &[tarea("TASK-001", 'a', &hostil)],
            NONCE,
            REPO,
        )
        .unwrap();
        let limpio = crate::tablero::sanear(&hostil, MAX_TITULO);
        assert_eq!(
            d.titulo,
            format!("tc2 approve TASK-001 vaaaaaaaa ({limpio})")
        );
        assert!(
            !d.titulo.contains('\n') && !d.titulo.contains('\u{202e}'),
            "{}",
            d.titulo
        );
        assert_eq!(limpio.chars().count(), MAX_TITULO);
        assert_eq!(
            d.mensaje
                .lines()
                .filter(|l| l.starts_with("nonce="))
                .count(),
            1
        );

        // Entradas invalidas (D3 del plan).
        let seis: Vec<TareaRemota> = (1..=MAX_LOTE + 1)
            .map(|n| tarea(&format!("TASK-00{n}"), 'a', "x"))
            .collect();
        let mut sin_enlace = tarea("TASK-001", 'a', "Uno");
        sin_enlace.enlace = None;
        let mut version_mala = tarea("TASK-001", 'a', "Uno");
        version_mala.version = "-".to_owned();
        let mut fin2 = fin.clone();
        fin2.id = "TASK-004".to_owned();
        let malos: [(Verbo, Vec<TareaRemota>, &str, &str); 10] = [
            // finish con enlace (D3 del plan; M2 de la ronda 1).
            (
                Verbo::Finish,
                vec![tarea("TASK-003", 'b', "Tres")],
                NONCE,
                REPO,
            ),
            (
                Verbo::Criterios,
                vec![tarea("TASK-001", 'a', "Uno")],
                NONCE,
                REPO,
            ),
            (Verbo::Approve, seis, NONCE, REPO),
            (Verbo::Approve, vec![], NONCE, REPO),
            (Verbo::Finish, vec![fin.clone(), fin2], NONCE, REPO),
            (Verbo::Approve, vec![version_mala], NONCE, REPO),
            (Verbo::Approve, vec![sin_enlace], NONCE, REPO),
            (
                Verbo::Approve,
                vec![tarea("TASK-001", 'a', "Uno")],
                NONCE,
                "dueno/re po",
            ),
            (
                Verbo::Approve,
                vec![tarea("TASK-001", 'a', "Uno")],
                &NONCE[1..],
                REPO,
            ),
            (
                Verbo::Approve,
                vec![tarea("TASK-001", 'a', " \u{202e}\n")],
                NONCE,
                REPO,
            ),
        ];
        for (i, (verbo, tareas, nonce, repo)) in malos.into_iter().enumerate() {
            assert_eq!(
                derivar(verbo, &tareas, nonce, repo),
                Err(Rechazo::DesafioInvalido),
                "fila {i}"
            );
        }
        // El lote llega a MAX_LOTE.
        let cinco: Vec<TareaRemota> = (1..=MAX_LOTE)
            .map(|n| tarea(&format!("TASK-00{n}"), 'a', "x"))
            .collect();
        assert!(derivar(Verbo::Approve, &cinco, NONCE, REPO).is_ok());
    }

    /// Criterio 1: el caso valido de una tarea y de un lote, con S con un
    /// salto final, el commit propio citado, dos personas y una
    /// `CHANGES_REQUESTED` vieja seguida de `APPROVED`.
    #[test]
    fn t297_verificar_acepta_el_caso_valido() {
        let mut c = una();
        assert_eq!(
            c.verificar(),
            Ok(Verificada {
                nonce: NONCE.to_owned(),
                aprobadores: vec![1001],
            })
        );
        c.s.mensaje.push('\n');
        c.citas = vec![sha('9')];
        c.propio = Some(sha('9'));
        c.reviews = vec![
            review(
                "CHANGES_REQUESTED",
                "beto",
                1002,
                "User",
                &sha('5'),
                Some(DECISION),
            ),
            aprueba(1002),
            aprueba(1001),
        ];
        assert_eq!(c.verificar().map(|v| v.aprobadores), Ok(vec![1001, 1002]));

        let mut lote = Caso::valido(
            Verbo::Approve,
            vec![tarea("TASK-001", 'a', "Uno"), tarea("TASK-002", 'b', "Dos")],
        );
        lote.tareas[1].ultima_decision = None;
        assert_eq!(lote.verificar().map(|v| v.aprobadores), Ok(vec![1001]));

        // Sin ninguna decision previa no hay umbral: la aprobacion vale
        // (M1 de la ronda 1).
        let mut primera = una();
        primera.tareas[0].ultima_decision = None;
        assert_eq!(primera.verificar().map(|v| v.aprobadores), Ok(vec![1001]));

        let mut fin = tarea("TASK-003", 'b', "Tres");
        fin.enlace = None;
        assert!(Caso::valido(Verbo::Finish, vec![fin]).verificar().is_ok());
    }

    /// Criterio 1: una fila por condicion de D4, cada una con su variante
    /// exacta de [`Rechazo`] (R9 del plan).
    #[test]
    fn t297_verificar_rechaza_cada_condicion_de_d4() {
        type Cambio = Box<dyn Fn(&mut Caso)>;
        let s5 = sha('5');
        let con_review =
            |r: String| -> Cambio { Box::new(move |c: &mut Caso| c.reviews = vec![r.clone()]) };
        let filas: Vec<(&str, Cambio, Rechazo)> = vec![
            (
                "verbo",
                Box::new(|c| c.verbo = Verbo::Criterios),
                Rechazo::DesafioInvalido,
            ),
            (
                "bot",
                con_review(review("APPROVED", "app", 1001, "Bot", &s5, Some(DESPUES))),
                Rechazo::SinAprobacion,
            ),
            (
                "fuera de lista",
                con_review(review("APPROVED", "ana", 1009, "User", &s5, Some(DESPUES))),
                Rechazo::SinAprobacion,
            ),
            (
                "web-flow",
                con_review(review(
                    "APPROVED",
                    "web-flow",
                    1001,
                    "User",
                    &s5,
                    Some(DESPUES),
                )),
                Rechazo::SinAprobacion,
            ),
            (
                "aprobada y luego cambios",
                Box::new(|c| {
                    c.reviews.push(review(
                        "CHANGES_REQUESTED",
                        "ana",
                        1001,
                        "User",
                        &sha('5'),
                        Some(DESPUES),
                    ))
                }),
                Rechazo::SinAprobacion,
            ),
            (
                "dismissed",
                Box::new(|c| {
                    c.reviews.push(review(
                        "DISMISSED",
                        "ana",
                        1001,
                        "User",
                        &sha('5'),
                        Some(DESPUES),
                    ))
                }),
                Rechazo::SinAprobacion,
            ),
            (
                "otro commit_id",
                con_review(review(
                    "APPROVED",
                    "ana",
                    1001,
                    "User",
                    &sha('6'),
                    Some(DESPUES),
                )),
                Rechazo::SinAprobacion,
            ),
            (
                "byte cambiado en S",
                Box::new(|c| {
                    c.s.mensaje = c.s.mensaje.replacen("verbo=approve", "verbo=approvf", 1)
                }),
                Rechazo::MensajeDistinto,
            ),
            (
                "dos saltos finales",
                Box::new(|c| c.s.mensaje.push_str("\n\n")),
                Rechazo::MensajeDistinto,
            ),
            (
                "enlace a otro blob",
                Box::new(|c| {
                    let mut t = c.tareas.clone();
                    t[0].enlace = Some(sha('d'));
                    c.s.mensaje = derivar(c.verbo, &t, NONCE, REPO).unwrap().mensaje;
                }),
                Rechazo::MensajeDistinto,
            ),
            (
                "sin nonce",
                Box::new(|c| c.s.mensaje = c.s.mensaje.replacen("nonce=", "nonce:", 1)),
                Rechazo::SinNonce,
            ),
            (
                "dos nonce",
                Box::new(|c| c.s.mensaje.push_str(&format!("\nnonce={NONCE}"))),
                Rechazo::SinNonce,
            ),
            (
                "otra rama",
                Box::new(|c| c.pr.rama = format!("{PREFIJO_RAMA}{}", "f".repeat(32))),
                Rechazo::RamaDistinta,
            ),
            (
                "base develop",
                Box::new(|c| c.pr.base = "develop".to_owned()),
                Rechazo::BaseDistinta,
            ),
            (
                "titulo con otra mayuscula",
                Box::new(|c| c.pr.titulo = c.pr.titulo.replace("Uno", "uno")),
                Rechazo::TituloDistinto,
            ),
            (
                "titulo con espacio final",
                Box::new(|c| c.pr.titulo.push(' ')),
                Rechazo::TituloDistinto,
            ),
            (
                "cuerpo cambiado",
                Box::new(|c| c.pr.cuerpo.push('\n')),
                Rechazo::CuerpoDistinto,
            ),
            (
                "renamed",
                Box::new(|c| c.pr.eventos.push("renamed".to_owned())),
                Rechazo::Renombrado,
            ),
            (
                "citada por otro commit",
                Box::new(|c| {
                    c.citas = vec![sha('9'), sha('8')];
                    c.propio = Some(sha('9'));
                }),
                Rechazo::YaUsado,
            ),
            (
                "submitted_at igual al umbral",
                con_review(review("APPROVED", "ana", 1001, "User", &s5, Some(DECISION))),
                Rechazo::AprobacionAnterior,
            ),
            (
                "decision B1 posterior",
                Box::new(|c| {
                    c.tareas[0].ultima_decision = crate::fecha::segundos_de("2026-12-30T10:00:02Z")
                }),
                Rechazo::AprobacionAnterior,
            ),
            (
                "submitted_at ausente",
                con_review(review("APPROVED", "ana", 1001, "User", &s5, None)),
                Rechazo::FechaIlegible,
            ),
            (
                "submitted_at con zona",
                con_review(review(
                    "APPROVED",
                    "ana",
                    1001,
                    "User",
                    &s5,
                    Some("2026-12-30T11:00:01+00:00"),
                )),
                Rechazo::FechaIlegible,
            ),
        ];
        for (nombre, cambio, esperado) in filas {
            let mut c = una();
            cambio(&mut c);
            assert_eq!(c.verificar(), Err(esperado), "{nombre}");
        }
        // Lote: la segunda tarea tiene una decision posterior a la review.
        let mut lote = Caso::valido(
            Verbo::Approve,
            vec![tarea("TASK-001", 'a', "Uno"), tarea("TASK-002", 'b', "Dos")],
        );
        lote.tareas[1].ultima_decision = crate::fecha::segundos_de("2026-12-30T10:00:05Z");
        assert_eq!(lote.verificar(), Err(Rechazo::AprobacionAnterior));
        // Una persona valida y otra anterior: solo cuenta la posterior.
        let mut c = una();
        c.reviews = vec![
            aprueba(1001),
            review("APPROVED", "beto", 1002, "User", &s5, Some(DECISION)),
        ];
        assert_eq!(c.verificar().map(|v| v.aprobadores), Ok(vec![1001]));
    }

    /// Criterio 2 (R295-N2): la linea de enlace es exacta y una S derivada
    /// con otro commit que tiene el mismo blob no vale.
    #[test]
    fn t297_enlace_de_otro_commit_con_el_mismo_blob_no_vale() {
        let (c1, c3) = (sha('1'), sha('3'));
        let mut t = tarea("TASK-001", 'a', "Uno");
        t.enlace = Some(c1.clone());
        let d = derivar(Verbo::Approve, &[t.clone()], NONCE, REPO).unwrap();
        assert!(d.mensaje.ends_with(&format!(
            "\nplan TASK-001: https://github.com/{REPO}/blob/{c1}/TASK-001/planificacion/plan-final.md"
        )));
        for titulo in ["Uno", "Dos"] {
            let mut otra = t.clone();
            otra.enlace = Some(c3.clone());
            otra.titulo = titulo.to_owned();
            let mut caso = Caso::valido(Verbo::Approve, vec![otra]);
            caso.tareas = vec![t.clone()];
            caso.pr.titulo = d.titulo.clone();
            caso.pr.cuerpo = d.cuerpo.clone();
            assert_eq!(caso.verificar(), Err(Rechazo::MensajeDistinto), "{titulo}");
        }
        // Y con el enlace canonico, vale.
        assert!(Caso::valido(Verbo::Approve, vec![t]).verificar().is_ok());
    }
}
