//! Alta de tareas con reserva de ID (F2-4; ADR F1-2, punto 3, y F1-1).
//!
//! El ID se reserva con el push de la rama de estado: [`Alta`] calcula el
//! siguiente ID sobre el estado fresco de cada intento (maximo + 1, nunca el
//! recuento) y crea la carpeta fija `TASK-NNN/` con su `tarea.md`. Si otro
//! clon publico antes, el push se rechaza, la transaccion re-ejecuta la
//! operacion sobre lo nuevo y sale el numero siguiente. La carpeta publicada
//! es el compare-and-swap: reservar un numero sin crearla no reservaria nada.

use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;

use crate::estado::{Cambio, Estado, Fallo, Leida, Operacion};
use crate::estimacion::{Commits, Estimacion, Historico, historico};
use crate::i18n::catalogo::estado as txt;
use crate::i18n::{Idioma, Mensaje};
use crate::tarea::texto::{Parecido, parecido, slug};
use crate::tarea::{Cuerpo, Documento, Tarea};

/// Nombre de la operacion y de la orden del binario.
pub const NOMBRE: &str = "new";

/// Prefijo de las carpetas de tarea en la rama de estado.
const PREFIJO: &str = "TASK-";

/// Una tarea por crear (RF-01): lo que pone quien la da de alta, con las
/// dependencias ya resueltas a `TASK-NNN`. La comparten `new` (un lote de
/// una) e `import` (F3-2): un solo camino para reservar el ID, derivar la
/// rama y avisar de los titulos parecidos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entrada {
    /// Titulo ([`titulo_valido`]).
    pub titulo: String,
    /// Tipo (`tarea::TIPOS`); decide el prefijo de la rama.
    pub tipo: String,
    /// Sprint (el hito, D2 de TASK-029).
    pub sprint: u32,
    /// Objetivo; vacio deja el de la plantilla.
    pub objetivo: String,
    /// Criterios de aceptacion; sin ninguno queda el de la plantilla.
    pub criterios: Vec<String>,
    /// Etiquetas.
    pub etiquetas: Vec<String>,
    /// Complejidad (`tarea::COMPLEJIDADES`).
    pub complejidad: Option<String>,
    /// Dependencias, `TASK-NNN`.
    pub dependencias: Vec<String>,
    /// `lote/clave` si llega de un import (D1 de TASK-029).
    pub lote: Option<String>,
}

impl Entrada {
    /// Entrada con solo el titulo y los valores de la plantilla de F1-9.
    pub fn nueva(titulo: &str) -> Self {
        Self {
            titulo: titulo.to_owned(),
            tipo: TIPO.to_owned(),
            sprint: 0,
            objetivo: String::new(),
            criterios: Vec::new(),
            etiquetas: Vec::new(),
            complejidad: None,
            dependencias: Vec::new(),
            lote: None,
        }
    }

    /// Si el enunciado esta listo (RF-01). Sin objetivo ni criterios es el
    /// borrador de la plantilla, que `new` admite como hasta F2-4 salvo que
    /// `exige_criterios` (el import, como la 0.16, pide al menos uno). Con
    /// algo escrito, no esta listo si no hay criterios, si uno esta vacio o
    /// repetido, si queda un hueco de la plantilla (`<...>`) o si hay
    /// caracteres de control (el objetivo admite saltos de linea).
    pub fn listo(&self, exige_criterios: bool) -> Result<(), NoListo> {
        if self.objetivo.trim().is_empty() && self.criterios.is_empty() && !exige_criterios {
            return Ok(());
        }
        criterios_listos(&self.objetivo, &self.criterios)
    }
}

/// Si `criterios` (con su `objetivo`) estan listos (RF-01): la regla de
/// [`Entrada::listo`] sin el borrador de la plantilla, la misma en `new`,
/// `import` y `tc2 criterios` (TASK-261). No lo estan sin criterios, con uno
/// vacio o repetido, con un hueco de la plantilla (`<...>`), con caracteres
/// de control (el objetivo admite saltos de linea; un criterio, no) o con lo
/// que rechazaria `plan`.
pub(crate) fn criterios_listos(objetivo: &str, criterios: &[String]) -> Result<(), NoListo> {
    let objetivo = objetivo.trim();
    if criterios.is_empty() {
        return Err(NoListo::SinCriterios);
    }
    let control = |s: &str, salto: bool| {
        s.chars().any(|c| {
            (c.is_control() && !(salto && c == '\n')) || matches!(c, '\u{2028}' | '\u{2029}')
        })
    };
    if control(objetivo, true) || criterios.iter().any(|c| control(c, false)) {
        return Err(NoListo::Control);
    }
    let hueco = |s: &str| s.starts_with('<') && s.ends_with('>');
    if hueco(objetivo) {
        return Err(NoListo::Plantilla);
    }
    let mut vistos = BTreeSet::new();
    for c in criterios.iter().map(|c| c.trim()) {
        if c.is_empty() {
            return Err(NoListo::CriterioVacio);
        }
        if hueco(c) {
            return Err(NoListo::Plantilla);
        }
        if !vistos.insert(crate::tarea::texto::plegar(c)) {
            return Err(NoListo::Repetido);
        }
    }
    // Y la misma regla que `plan` (A3-08): lo que `plan` rechazaria no
    // se da de alta.
    let enunciado = crate::plan::heuristica::Enunciado {
        objetivo: objetivo.to_owned(),
        criterios: criterios.to_vec(),
    };
    enunciado
        .validar()
        .map_err(|(motivo, _)| NoListo::de_plan(motivo))
}

/// `motivo=` de una dependencia que no existe en el estado.
pub(crate) const REFERENCIA_INEXISTENTE: &str = "referencia-inexistente";

/// Si `rutas` (las del estado) tiene el `tarea.md` de `id`: la regla de
/// existencia de una dependencia, la misma en `new`, `import` y
/// `dependencias`.
pub(crate) fn existe_tarea(rutas: &[String], id: &str) -> bool {
    rutas.iter().any(|r| *r == format!("{id}/tarea.md"))
}

/// `Ok` si todas las `dependencias` existen en `rutas`; si no, el rechazo
/// `referencia-inexistente` de la primera que falta, con el `mensaje` de la
/// orden que llama (cada una dice lo que no ha hecho).
pub(crate) fn exigir_existentes<'a>(
    rutas: &[String],
    dependencias: impl IntoIterator<Item = &'a String>,
    mensaje: &'static crate::i18n::Texto,
) -> Result<(), Fallo> {
    match dependencias.into_iter().find(|d| !existe_tarea(rutas, d)) {
        Some(d) => Err(Fallo::rechazada(
            REFERENCIA_INEXISTENTE,
            Mensaje::nuevo(mensaje).con("referencia", d.as_str()),
        )),
        None => Ok(()),
    }
}

/// Una dependencia que no existe es un fallo de la llamada (el fichero o
/// los argumentos), no del estado: `uso` (2) en vez de `rechazada` (C2).
pub(crate) fn referencia_a_uso(i: &mut crate::contrato::Informe) {
    if i.resultado == crate::contrato::Resultado::Rechazada
        && i.valor("motivo") == Some(REFERENCIA_INEXISTENTE)
    {
        i.resultado = crate::contrato::Resultado::Uso;
    }
}

/// Un sprint: entero sin signo, sin espacios ni `+` (`--sprint`, `sprint:`).
pub(crate) fn sprint_de(v: &str) -> Option<u32> {
    v.bytes()
        .all(|b| b.is_ascii_digit())
        .then(|| v.parse().ok())
        .flatten()
}

/// `uso` de `new` con `motivo` y `diagnostico`.
fn uso(motivo: &str, diagnostico: impl Into<Mensaje>) -> crate::contrato::Informe {
    crate::contrato::Informe::nuevo(NOMBRE, crate::contrato::Resultado::Uso)
        .con("motivo", motivo)
        .diagnostico(diagnostico)
}

/// Lee los argumentos de `new` (sin `--json`): el titulo y los campos de
/// RF-01 (`--tipo`, `--objetivo`, `--criterio`..., `--etiqueta`...,
/// `--complejidad`, `--sprint`, `--dependencia`...). Rechaza con `uso` un
/// valor fuera de su lista y un enunciado que no esta listo
/// ([`Entrada::listo`]).
pub fn entrada_de_args(args: &[String]) -> Result<Entrada, crate::contrato::Informe> {
    use crate::i18n::catalogo::cli as tc;
    use crate::i18n::catalogo::importar as ti;
    let invalido = |opcion: &str, valor: &str, permitidos: &str| {
        uso(
            "valor-invalido",
            Mensaje::nuevo(&ti::VALOR_INVALIDO)
                .con("opcion", opcion)
                .con("valor", valor)
                .con("permitidos", permitidos),
        )
        .con("opcion", opcion.trim_start_matches('-'))
    };
    let mut titulos: Vec<&String> = Vec::new();
    let mut e = Entrada::nueva("");
    let mut vistas: BTreeSet<&str> = BTreeSet::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let opcion = a.as_str();
        if !opcion.starts_with("--") {
            titulos.push(a);
            continue;
        }
        let repetible = matches!(opcion, "--criterio" | "--etiqueta" | "--dependencia");
        let conocida = repetible
            || matches!(
                opcion,
                "--tipo" | "--objetivo" | "--complejidad" | "--sprint"
            );
        if !conocida || (!repetible && !vistas.insert(opcion)) {
            return Err(uso("argumentos-de-mas", &ti::USO_NEW_CAMPOS));
        }
        let v = &crate::contrato::valor_de(&mut it, |m| {
            uso(m, &ti::USO_NEW_CAMPOS).con("opcion", &opcion[2..])
        })?;
        match opcion {
            "--tipo" if crate::tarea::TIPOS.contains(&v.as_str()) => v.clone_into(&mut e.tipo),
            "--tipo" => return Err(invalido(opcion, v, &crate::tarea::TIPOS.join(", "))),
            "--complejidad" if crate::tarea::COMPLEJIDADES.contains(&v.as_str()) => {
                e.complejidad = Some(v.clone());
            }
            "--complejidad" => {
                return Err(invalido(opcion, v, &crate::tarea::COMPLEJIDADES.join(", ")));
            }
            "--sprint" => {
                e.sprint = sprint_de(v).ok_or_else(|| invalido(opcion, v, "0, 1, 2..."))?;
            }
            // Un argumento con CRLF (Windows) cuenta como saltos de linea.
            "--objetivo" => e.objetivo = v.replace("\r\n", "\n"),
            "--criterio" => e.criterios.push(v.clone()),
            "--etiqueta" if crate::tarea::login_valido(v) => e.etiquetas.push(v.clone()),
            "--etiqueta" => {
                return Err(uso(
                    "valor-invalido",
                    Mensaje::nuevo(&ti::ETIQUETA_INVALIDA).con("valor", v.as_str()),
                )
                .con("opcion", "etiqueta"));
            }
            _ if crate::tarea::id_valido(v) => {
                if !e.dependencias.contains(v) {
                    e.dependencias.push(v.clone());
                }
            }
            _ => return Err(invalido(opcion, v, "TASK-NNN")),
        }
    }
    let titulo = match titulos.as_slice() {
        [t] if titulo_valido(t) => (*t).clone(),
        [_] => return Err(uso("titulo-invalido", &tc::TITULO_INVALIDO)),
        [] => return Err(uso("sin-titulo", &ti::USO_NEW_CAMPOS)),
        _ => return Err(uso("argumentos-de-mas", &tc::TITULO_ENTRE_COMILLAS)),
    };
    e.titulo = titulo;
    if let Err(c) = e.listo(false) {
        return Err(uso(
            "enunciado-no-listo",
            Mensaje::nuevo(&ti::NO_LISTO)
                .con("titulo", e.titulo.as_str())
                .con_mensaje("causa", c.mensaje()),
        )
        .con("causa", c.causa()));
    }
    Ok(e)
}

/// Por que un enunciado no esta listo (RF-01).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoListo {
    /// Hay enunciado pero ningun criterio.
    SinCriterios,
    /// Un criterio vacio.
    CriterioVacio,
    /// Queda un hueco de la plantilla.
    Plantilla,
    /// Un criterio repetido.
    Repetido,
    /// Caracteres de control.
    Control,
    /// Hay criterios pero no objetivo (la regla de `plan`).
    SinObjetivo,
    /// Mas criterios de los que admite `plan`.
    DemasiadosCriterios,
    /// Otro `motivo=` de la regla de `plan` que el alta no conoce todavia:
    /// sale tal cual en `causa=`, sin rotularlo como otra causa (el texto
    /// del diagnostico es el que le da `plan`).
    Plan(&'static str),
}

impl NoListo {
    /// La causa del alta para un `motivo=` de `Enunciado::validar`.
    fn de_plan(motivo: &'static str) -> Self {
        match motivo {
            "objetivo-vacio" => Self::SinObjetivo,
            "sin-criterios" => Self::SinCriterios,
            "criterio-vacio" => Self::CriterioVacio,
            "demasiados-criterios" => Self::DemasiadosCriterios,
            otro => Self::Plan(otro),
        }
    }

    /// Valor de `causa=` en la linea de contrato.
    pub fn causa(self) -> &'static str {
        match self {
            Self::SinCriterios => "sin-criterios",
            Self::CriterioVacio => "criterio-vacio",
            Self::Plantilla => "plantilla",
            Self::Repetido => "criterio-repetido",
            Self::Control => "caracter-de-control",
            Self::SinObjetivo => "objetivo-vacio",
            Self::DemasiadosCriterios => "demasiados-criterios",
            Self::Plan(motivo) => motivo,
        }
    }

    /// La causa explicada, para el diagnostico.
    pub fn mensaje(self) -> Mensaje {
        use crate::i18n::catalogo::importar as t;
        Mensaje::nuevo(match self {
            Self::SinCriterios => &t::CAUSA_SIN_CRITERIOS,
            Self::CriterioVacio => &t::CAUSA_CRITERIO_VACIO,
            Self::Plantilla => &t::CAUSA_PLANTILLA,
            Self::Repetido => &t::CAUSA_REPETIDO,
            Self::Control => &t::CAUSA_CONTROL,
            Self::SinObjetivo => &t::CAUSA_SIN_OBJETIVO,
            // Un motivo de `plan` sin texto propio aqui lleva el mismo que le
            // da `plan` (`Planificar::enunciado_invalido`); `causa=` dice el
            // motivo exacto.
            Self::DemasiadosCriterios | Self::Plan(_) => {
                return Mensaje::nuevo(&t::CAUSA_DEMASIADOS_CRITERIOS)
                    .con("max", crate::plan::heuristica::MAX_CRITERIOS.to_string());
            }
        })
    }
}

/// Alta de una tarea: reserva el siguiente ID y escribe su `tarea.md`, con
/// su estimacion (F3-13).
#[derive(Debug)]
pub struct Alta {
    entrada: Entrada,
    fecha: String,
    ocupados: BTreeSet<u32>,
    id: Cell<Option<u32>>,
    parecidas: RefCell<Vec<Parecida>>,
    ahora: u64,
    commits: Commits,
    estimacion: RefCell<Option<Estimacion>>,
    descartadas: RefCell<Vec<String>>,
}

impl Alta {
    /// Alta con `titulo` y la fecha de hoy (UTC).
    pub fn nueva(titulo: &str) -> Self {
        Self::con_fecha(titulo, &crate::fecha::hoy())
    }

    /// Alta con una fecha `AAAA-MM-DD` dada.
    pub fn con_fecha(titulo: &str, fecha: &str) -> Self {
        Self::de_entrada(Entrada::nueva(titulo), fecha)
    }

    /// Alta de `entrada` con la fecha de hoy (UTC).
    pub fn con_entrada(entrada: Entrada) -> Self {
        Self::de_entrada(entrada, &crate::fecha::hoy())
    }

    fn de_entrada(entrada: Entrada, fecha: &str) -> Self {
        Self {
            entrada,
            fecha: fecha.to_owned(),
            ocupados: BTreeSet::new(),
            id: Cell::new(None),
            parecidas: RefCell::new(Vec::new()),
            ahora: crate::fecha::ahora(),
            commits: Commits::vacios(),
            estimacion: RefCell::new(None),
            descartadas: RefCell::new(Vec::new()),
        }
    }

    /// IDs que ya tienen rama de tarea (`git::ids_con_rama`, leidos una vez
    /// antes de la transaccion): el ID nuevo queda por encima (F2-4b).
    #[must_use]
    pub fn con_ocupados(mut self, ocupados: BTreeSet<u32>) -> Self {
        self.ocupados = ocupados;
        self
    }

    /// Los commits de `develop` para el historico de la estimacion (un
    /// `git log` leido antes de la transaccion, F3-13).
    #[must_use]
    pub fn con_commits(mut self, commits: Commits) -> Self {
        self.commits = commits;
        self
    }

    /// La estimacion escrita en el ultimo intento.
    pub fn estimacion(&self) -> Option<Estimacion> {
        self.estimacion.borrow().clone()
    }

    /// Los commits de `develop` con los que se estimo (para
    /// [`crate::estimacion::con_historia`]).
    pub fn commits(&self) -> &Commits {
        &self.commits
    }

    /// Rama derivada del ID del ultimo intento (F2-4b).
    pub fn rama(&self) -> Option<String> {
        self.id()
            .map(|id| rama_de(&id, &self.entrada.tipo, &self.entrada.titulo))
    }

    /// ID calculado en el ultimo intento (el que publico, si la transaccion
    /// salio bien).
    pub fn id(&self) -> Option<String> {
        self.id.get().map(formato_id)
    }

    /// Tareas abiertas parecidas vistas en el ultimo intento.
    pub fn parecidas(&self) -> Vec<Parecida> {
        self.parecidas.borrow().clone()
    }

    /// Dependencias descartadas vistas en el ultimo intento (TASK-120).
    pub fn descartadas(&self) -> Vec<String> {
        self.descartadas.borrow().clone()
    }
}

impl Operacion for Alta {
    fn nombre(&self) -> &str {
        NOMBRE
    }
    fn anotacion(&self) -> String {
        format!("{NOMBRE}|{}", self.entrada.titulo)
    }
    fn exige_red(&self) -> bool {
        // Reserva algo compartido: sin red falla, nunca queda pendiente (D2b).
        true
    }
    fn aplicar(&self, estado: &dyn Estado) -> Result<Vec<Cambio>, Fallo> {
        let rutas = estado.rutas();
        // Las dependencias tienen que existir en el estado fresco (RF-03).
        exigir_existentes(
            &rutas,
            &self.entrada.dependencias,
            &crate::i18n::catalogo::importar::DEPENDENCIA_INEXISTENTE,
        )?;
        let ids = reservar(&rutas, &self.ocupados, 1)?;
        self.id.set(ids.first().copied());
        // Sobre el mismo estado fresco del intento: dos altas a la vez se ven
        // (la segunda en publicar avisa de la primera, TASK-076 C1). Una sola
        // lectura de los `tarea.md` (los dos formatos, en orden de ruta, en un
        // solo proceso, F2-4b) para las parecidas y el historico (F3-13).
        let leidas = crate::estado::tareas(estado, &rutas)?;
        let h = historico(&leidas, &self.commits);
        let tareas = de_formato2(&leidas);
        *self.descartadas.borrow_mut() = descartadas(&tareas, &self.entrada.dependencias);
        let a = altas(
            &tareas,
            &ids,
            std::slice::from_ref(&self.entrada),
            &self.fecha,
            &Calculo {
                historico: &h,
                ahora: self.ahora,
            },
        )?;
        *self.parecidas.borrow_mut() = a.parecidas;
        *self.estimacion.borrow_mut() = a.estimaciones.into_iter().next();
        Ok(a.cambios)
    }
}

/// Lo que sale de [`altas`]: un `tarea.md` por entrada y las tareas abiertas
/// que se le parecen.
#[derive(Debug)]
pub(crate) struct Altas {
    /// Un cambio por entrada, en su orden.
    pub cambios: Vec<Cambio>,
    /// Tareas abiertas parecidas a alguna entrada, sin repetir, por ID.
    pub parecidas: Vec<Parecida>,
    /// La estimacion de cada entrada, en su orden (F3-13).
    pub estimaciones: Vec<Estimacion>,
}

/// Con que se estima cada tarea nueva (F3-13): el historico, calculado una
/// vez por intento aunque el lote traiga muchas, y la hora del calculo.
#[derive(Debug)]
pub(crate) struct Calculo<'a> {
    /// Muestras de las terminadas.
    pub historico: &'a Historico,
    /// Segundos desde 1970 (UTC).
    pub ahora: u64,
}

/// Nucleo puro del alta (F2-4 y F3-2): `entradas[i]` nace con el ID
/// `ids[i]`. Comprueba la rama derivada de cada una, busca las tareas
/// abiertas de `tareas` con un titulo parecido y le pone su estimacion
/// (F3-13, aunque sea `sin-datos`).
pub(crate) fn altas(
    tareas: &[Tarea],
    ids: &[u32],
    entradas: &[Entrada],
    fecha: &str,
    calculo: &Calculo<'_>,
) -> Result<Altas, Fallo> {
    let mut cambios = Vec::with_capacity(entradas.len());
    let mut estimaciones = Vec::with_capacity(entradas.len());
    let mut vistas = BTreeSet::new();
    let mut parecidas = Vec::new();
    for (i, e) in entradas.iter().enumerate() {
        let id = formato_id(
            ids.get(i)
                .copied()
                .ok_or_else(|| Fallo::Error((&crate::i18n::catalogo::estado::SIN_IDS).into()))?,
        );
        comprobar_rama(&id, &e.tipo, &e.titulo)?;
        let (mut t, cuerpo) = tarea_y_cuerpo(&id, e, fecha);
        estimaciones.push(crate::estimacion::recalcular(
            &mut t,
            &cuerpo,
            calculo.historico,
            calculo.ahora,
        ));
        cambios.push(Cambio::nuevo(format!("{id}/tarea.md"), t.escribir(&cuerpo)));
        for p in parecidas_a(tareas, &e.titulo) {
            if vistas.insert(p.id.clone()) {
                parecidas.push(p);
            }
        }
    }
    parecidas.sort_by(|a: &Parecida, b| a.id.cmp(&b.id));
    Ok(Altas {
        cambios,
        parecidas,
        estimaciones,
    })
}

/// `n` IDs consecutivos desde [`siguiente_id`]: los de un lote no dejan
/// huecos entre si (ADR F1-2, punto 3).
pub(crate) fn reservar(
    rutas: &[String],
    ocupados: &BTreeSet<u32>,
    n: usize,
) -> Result<Vec<u32>, Fallo> {
    let primero = siguiente_id(rutas, ocupados)?;
    (0..n)
        .map(|i| {
            u32::try_from(i)
                .ok()
                .and_then(|i| primero.checked_add(i))
                .ok_or_else(|| Fallo::Error((&crate::i18n::catalogo::estado::SIN_IDS).into()))
        })
        .collect()
}

/// Una tarea abierta con un titulo igual o casi igual al del alta (RR-12).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Parecida {
    /// ID de la tarea parecida.
    pub id: String,
    /// Su titulo.
    pub titulo: String,
    /// Como se parece.
    pub parecido: Parecido,
}

/// Las tareas de formato 2 de lo que lee [`crate::estado::tareas`]. Los
/// `tarea.md` que no se leen o son de formato 1 se saltan sin fallar, y las
/// carpetas con sufijo no cuentan aqui (filtro de siempre del alta).
pub(crate) fn de_formato2(leidas: &[Leida]) -> Vec<Tarea> {
    leidas
        .iter()
        .filter(|(r, _)| numero(r).is_some())
        .filter_map(|(_, d)| match d {
            Ok(Documento::Formato2(t, _)) => Some(t.clone()),
            _ => None,
        })
        .collect()
}

/// Las `dependencias` que son tareas descartadas de `tareas`, sin repetir y
/// en su orden (TASK-120): depender de una descartada se avisa, no se
/// rechaza (`new` e `import`).
pub(crate) fn descartadas<'a>(
    tareas: &[Tarea],
    dependencias: impl IntoIterator<Item = &'a String>,
) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    for d in dependencias {
        if !v.contains(d)
            && tareas
                .iter()
                .any(|t| t.id == *d && t.estado == crate::tarea::DESCARTADA)
        {
            v.push(d.clone());
        }
    }
    v
}

/// El aviso de dependencias descartadas (stderr con codigo 0, como el de
/// parecidas); `None` si no hay.
pub(crate) fn aviso_descartadas(ids: &[String]) -> Option<Mensaje> {
    (!ids.is_empty()).then(|| {
        Mensaje::nuevo(&crate::i18n::catalogo::importar::DEPENDENCIA_DESCARTADA)
            .con("ids", ids.join(", "))
    })
}

/// Tareas abiertas de `tareas` cuyo titulo se parece a `titulo`.
fn parecidas_a(tareas: &[Tarea], titulo: &str) -> Vec<Parecida> {
    tareas
        .iter()
        .filter(|t| crate::tarea::ABIERTOS.contains(&t.estado.as_str()))
        .filter_map(|t| {
            parecido(titulo, &t.titulo).map(|p| Parecida {
                id: t.id.clone(),
                titulo: t.titulo.clone(),
                parecido: p,
            })
        })
        .collect()
}

/// Una linea de aviso con las tareas parecidas, en `idioma`; `None` si no
/// hay. Va a stderr aunque el alta salga bien: es solo un aviso (D1).
pub fn aviso_parecidas(p: &[Parecida], idioma: Idioma) -> Option<String> {
    if p.is_empty() {
        return None;
    }
    let lista: Vec<String> = p
        .iter()
        .map(|x| {
            let m = match x.parecido {
                Parecido::Duplicado => Mensaje::nuevo(&txt::PARECIDA_DUPLICADO),
                Parecido::Casi(c) => Mensaje::nuevo(&txt::PARECIDA_CASI)
                    .con("unidad", (c / 100).to_string())
                    .con("centesimas", format!("{:02}", c % 100)),
            };
            m.con("id", x.id.as_str())
                .con("titulo", x.titulo.as_str())
                .texto(idioma)
        })
        .collect();
    Some(
        Mensaje::nuevo(&txt::AVISO_PARECIDAS)
            .con("lista", lista.join("; "))
            .texto(idioma),
    )
}

/// Reconstruye un [`Alta`] desde su anotacion (para el catalogo).
///
/// La anotacion solo lleva el titulo, y la reconstruida es un alta con ese
/// titulo y lo demas de la plantilla (tipo, objetivo, criterios,
/// dependencias y lote se pierden). No hace falta mas: un `new` exige red
/// ([`Operacion::exige_red`], F1-2 D2b), asi que sin red falla y nunca
/// queda pendiente de reintento; el catalogo no llega a reconstruir uno con
/// datos. Si `new` dejara de exigir red, la anotacion tendria que llevar la
/// entrada entera (lo vigila `anotacion_ida_y_vuelta`).
pub fn desde_anotacion(a: &str) -> Option<Box<dyn Operacion>> {
    alta_de_anotacion(a).map(|x| Box::new(x) as Box<dyn Operacion>)
}

/// La mitad sin `Box` de [`desde_anotacion`].
fn alta_de_anotacion(a: &str) -> Option<Alta> {
    let titulo = a.strip_prefix(NOMBRE)?.strip_prefix('|')?;
    titulo_valido(titulo).then(|| Alta::nueva(titulo))
}

pub use crate::tarea::titulo_valido;

/// `TASK-NNN` con al menos tres cifras (`TASK-1000` sin renumerar).
pub fn formato_id(n: u32) -> String {
    format!("{PREFIJO}{n:03}")
}

/// El numero de la carpeta de tarea ([`crate::tarea::id_de_carpeta`]) del
/// primer componente de `ruta`: una `task-013/` puesta a mano tambien ocupa
/// el 13. Las carpetas con sufijo de troceo no dan numero (su parte con
/// letra no se lee como cifras): no cuentan para el siguiente ID.
pub(crate) fn numero(ruta: &str) -> Option<u32> {
    let id = crate::tarea::id_de_carpeta(ruta.split('/').next()?)?;
    id.get(PREFIJO.len()..)?.parse().ok()
}

/// Los IDs con rama `*/task-*` para el alta de `orden` (`new` o `import`,
/// 4D-18), leidos una vez antes de la transaccion: el ID nuevo queda por
/// encima de todos (F2-4b). Sin red no se reserva nada: el informe va a
/// nombre de `orden` y con `pendiente=no`.
pub fn ocupados_de(
    g: &crate::git::Git,
    dir: &std::path::Path,
    orden: &str,
) -> Result<BTreeSet<u32>, crate::contrato::Informe> {
    crate::git::ids_con_rama(g, dir, orden).map_err(|i| {
        let i = i.renombrado(orden);
        if i.resultado == crate::contrato::Resultado::Sinred {
            i.con("pendiente", "no")
        } else {
            i
        }
    })
}

/// Siguiente ID: el maximo de las carpetas `TASK-<cifras>` y de los IDs con
/// rama (`ocupados`) mas uno (cuentan terminadas y descartadas, que no se
/// borran; los huecos no se rellenan). Adenda de F2-4b al ADR F1-2 punto 3.
pub fn siguiente_id(rutas: &[String], ocupados: &BTreeSet<u32>) -> Result<u32, Fallo> {
    let maximo = rutas
        .iter()
        .filter_map(|r| numero(r))
        .chain(ocupados.iter().copied())
        .max()
        .unwrap_or(0);
    maximo
        .checked_add(1)
        .ok_or_else(|| Fallo::Error((&crate::i18n::catalogo::estado::SIN_IDS).into()))
}

/// Tipo con el que nace una tarea (plantilla de F1-9, punto 6).
const TIPO: &str = "feature";

/// Rama de la tarea `id` (ADR F1-3 y F1-9 punto 6): `<tipo>/task-nnn-<slug>`
/// con el slug del titulo (F2-4b).
pub fn rama_de(id: &str, tipo: &str, titulo: &str) -> String {
    crate::git::nombre_de_rama(id, tipo, &slug(titulo))
}

/// La rama derivada pasa la validacion de las operaciones de rama: si no,
/// `start` no podria crearla.
fn comprobar_rama(id: &str, tipo: &str, titulo: &str) -> Result<(), Fallo> {
    crate::git::rama::rama_valida(NOMBRE, id, tipo, &slug(titulo))
        .map(drop)
        .map_err(|i| {
            Fallo::Error(
                crate::i18n::Mensaje::nuevo(&crate::i18n::catalogo::estado::RAMA_DERIVADA_INVALIDA)
                    .con("id", id)
                    .con("motivo", i.valor("motivo").unwrap_or_default()),
            )
        })
}

/// `tarea.md` de una tarea recien creada con solo el titulo: el modelo de
/// F2-5 con la plantilla de F1-9 (punto 6) y la rama derivada del ID (F2-4b).
pub fn tarea_md(id: &str, titulo: &str, fecha: &str) -> String {
    tarea_de(id, &Entrada::nueva(titulo), fecha)
}

/// `tarea.md` de `entrada` con el ID `id`: el enunciado en el cuerpo y el
/// resto en el frontmatter. El tipo y la rama salen del mismo campo: no
/// pueden divergir.
fn tarea_de(id: &str, e: &Entrada, fecha: &str) -> String {
    let (t, cuerpo) = tarea_y_cuerpo(id, e, fecha);
    t.escribir(&cuerpo)
}

/// El modelo y el cuerpo de [`tarea_de`], sin escribir (el alta les pone la
/// estimacion antes, F3-13).
fn tarea_y_cuerpo(id: &str, e: &Entrada, fecha: &str) -> (Tarea, Cuerpo) {
    let mut t = Tarea::nueva(id, &e.titulo, fecha);
    e.tipo.clone_into(&mut t.tipo);
    t.sprint = e.sprint;
    t.etiquetas.clone_from(&e.etiquetas);
    t.complejidad.clone_from(&e.complejidad);
    t.dependencias.clone_from(&e.dependencias);
    t.lote.clone_from(&e.lote);
    t.rama = Some(rama_de(id, &e.tipo, &e.titulo));
    (t, Cuerpo::con_enunciado(&e.objetivo, &e.criterios))
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::prueba::cadenas as rutas;

    #[test]
    fn de_formato2_salta_las_carpetas_con_sufijo() {
        // TASK-151 (MEN-1 de la revision 1): las partes de un troceo no
        // cuentan para las parecidas, como antes de la regla comun.
        let leida = |id: &str| {
            let texto = tarea_de(id, &Entrada::nueva("x"), "2026-11-26");
            (format!("{id}/tarea.md"), crate::tarea::leer(&texto))
        };
        let leidas = vec![leida("TASK-001"), leida("TASK-001a")];
        let ids: Vec<String> = de_formato2(&leidas).into_iter().map(|t| t.id).collect();
        assert_eq!(ids, ["TASK-001"]);
    }

    #[test]
    fn siguiente_id_es_el_maximo_mas_uno() {
        // TASK-007 es una descartada: cuenta igual; el hueco no se rellena.
        let r = rutas(&[
            "LEEME.md",
            "ROADMAP.md",
            "TASK-001/tarea.md",
            "TASK-007/tarea.md",
            "TASK-007/planificacion/plan-final.md",
            "notas/TASK-050.md",
            "TASK-1a/tarea.md",
            "TASK-/tarea.md",
            "TASK-+9/tarea.md",
            // TASK-151: menos de tres cifras no es una carpeta de tarea.
            "TASK-12/tarea.md",
        ]);
        let sin = BTreeSet::new();
        assert_eq!(siguiente_id(&r, &sin), Ok(8));
        // Una carpeta en minusculas puesta a mano tambien ocupa su numero.
        assert_eq!(
            siguiente_id(&rutas(&["task-013/tarea.md", "TASK-002/tarea.md"]), &sin),
            Ok(14)
        );
        assert_eq!(siguiente_id(&rutas(&["ñ/x", "TAS"]), &sin), Ok(1));
        assert_eq!(siguiente_id(&[], &sin), Ok(1));
        assert_eq!(siguiente_id(&rutas(&["TASK-999/tarea.md"]), &sin), Ok(1000));
        assert_eq!(formato_id(1000), "TASK-1000");
        assert_eq!(formato_id(8), "TASK-008");
        let tope = rutas(&[&format!("TASK-{}/tarea.md", u32::MAX)]);
        assert!(matches!(siguiente_id(&tope, &sin), Err(Fallo::Error(_))));
        // F2-4b: una rama sin carpeta tambien ocupa su numero (adenda F1-2).
        assert_eq!(siguiente_id(&r, &BTreeSet::from([5, 12])), Ok(13));
        assert_eq!(siguiente_id(&r, &BTreeSet::from([3])), Ok(8));
        assert!(matches!(
            siguiente_id(&[], &BTreeSet::from([u32::MAX])),
            Err(Fallo::Error(_))
        ));
    }

    #[test]
    fn plantilla_escapa_el_titulo_y_sigue_f1_9() {
        let t = tarea_md("TASK-008", "C:\\ruta\\ \"x\" {fecha}", "2026-11-15");
        assert!(
            t.contains("titulo: \"C:\\\\ruta\\\\ \\\"x\\\" {fecha}\"\n"),
            "{t}"
        );
        let claves: Vec<&str> = t
            .lines()
            .skip(1)
            .take_while(|l| *l != "---")
            .filter(|l| !l.starts_with(' '))
            .filter_map(|l| l.split(':').next())
            .collect();
        assert_eq!(
            claves,
            [
                "formato",
                "id",
                "titulo",
                "tipo",
                "sprint",
                "etiquetas",
                "complejidad",
                "carril",
                "estado",
                "motivo",
                "plan_aprobado",
                "rama",
                "asignado_a",
                "roles",
                "estimacion",
                "tokens_diseno",
                "tokens_implementacion",
                "tokens_revision",
                "creado",
                "actualizado",
                "dependencias",
            ]
        );
        // Adenda de TASK-029 a F1-9: una tarea importada lleva ademas `lote`,
        // la ultima clave conocida; sin lote no se escribe.
        let mut e = Entrada::nueva("x");
        e.lote = Some("hito37/F3-2".to_owned());
        let importada = tarea_de("TASK-009", &e, "2026-11-17");
        let ultimas: Vec<&str> = importada
            .lines()
            .skip(1)
            .take_while(|l| *l != "---")
            .filter_map(|l| l.split(':').next())
            .collect();
        assert_eq!(ultimas.len(), claves.len() + 4); // + las 3 de `roles` y `lote`
        assert_eq!(ultimas.last(), Some(&"lote"));
        assert!(importada.contains("\ndependencias: []\nlote: \"hito37/F3-2\"\n---\n"));
        let leida = match crate::tarea::leer(&importada) {
            Ok(Documento::Formato2(t, _)) => Some((t.claves_desconocidas().len(), t.lote)),
            _ => None,
        };
        assert_eq!(leida, Some((0, Some("hito37/F3-2".to_owned()))));
        for malo in ["sin-barra", "/clave", "lote/"] {
            let t = importada.replace("hito37/F3-2", malo);
            assert!(crate::tarea::leer(&t).is_err(), "{malo}");
        }
        assert!(!t.contains("\nlote:"));
        assert!(t.contains("id: \"TASK-008\"\n"));
        assert!(t.contains("creado: \"2026-11-15\"\nactualizado: \"2026-11-15\"\n"));
        assert!(
            t.contains("rama: \"feature/task-008-c-ruta-x-fecha\"\n"),
            "{t}"
        );
    }

    /// C7: el `tarea.md` lleva `rama: feature/task-nnn-<slug>` y esa rama
    /// pasa `rama_valida`; un titulo sin letras latinas da el slug `tarea`.
    #[test]
    fn rama_derivada_del_id_pasa_rama_valida() {
        for (titulo, rama) in [
            (
                "Nombres únicos de tarea",
                "feature/task-076-nombres-unicos-de-tarea",
            ),
            ("Задача без латиницы", "feature/task-076-tarea"),
            ("漢字", "feature/task-076-tarea"),
        ] {
            assert_eq!(rama_de("TASK-076", TIPO, titulo), rama);
            let md = tarea_md("TASK-076", titulo, "2026-11-16");
            let leida = match crate::tarea::leer(&md) {
                Ok(crate::tarea::Documento::Formato2(t, _)) => t.rama,
                _ => None,
            };
            assert_eq!(leida.as_deref(), Some(rama));
            let slug = rama.trim_start_matches("feature/task-076-");
            assert_eq!(
                crate::git::rama::rama_valida("t", "TASK-076", TIPO, slug).ok(),
                Some(rama.to_owned())
            );
            assert_eq!(comprobar_rama("TASK-076", TIPO, titulo), Ok(()));
        }
        assert_eq!(rama_de("TASK-1000", TIPO, "x"), "feature/task-1000-x");
    }

    /// TASK-029: con `tipo` como parametro, cada tipo del modelo da una rama
    /// que pasa `rama_valida`, y el `tarea.md` lleva ese tipo y esa rama.
    #[test]
    fn rama_derivada_por_tipo_pasa_rama_valida() {
        for tipo in crate::tarea::TIPOS {
            let mut e = Entrada::nueva("Arreglar el login");
            tipo.clone_into(&mut e.tipo);
            let rama = rama_de("TASK-029", tipo, &e.titulo);
            assert_eq!(rama, format!("{tipo}/task-029-arreglar-el-login"));
            assert_eq!(comprobar_rama("TASK-029", tipo, &e.titulo), Ok(()));
            let leida = match crate::tarea::leer(&tarea_de("TASK-029", &e, "2026-11-17")) {
                Ok(Documento::Formato2(t, _)) => Some((t.tipo, t.rama)),
                _ => None,
            };
            assert_eq!(leida, Some((tipo.to_owned(), Some(rama))));
        }
    }

    use crate::prueba::cadenas as args;

    /// C9 (unitario): `new` acepta los campos de RF-01 y rechaza con `uso`
    /// un valor fuera de su lista o un enunciado que no esta listo.
    #[test]
    fn new_acepta_los_campos_de_rf_01() {
        let e = entrada_de_args(&args(&[
            "--tipo",
            "fix",
            "Arreglar el login",
            "--objetivo",
            "Que entre",
            "--criterio",
            "a",
            "--criterio",
            "b",
            "--etiqueta",
            "rust",
            "--complejidad",
            "media",
            "--sprint",
            "3",
            "--dependencia",
            "TASK-001",
            "--dependencia",
            "TASK-001",
        ]));
        let mut esperada = Entrada::nueva("Arreglar el login");
        "fix".clone_into(&mut esperada.tipo);
        "Que entre".clone_into(&mut esperada.objetivo);
        esperada.criterios = vec!["a".into(), "b".into()];
        esperada.etiquetas = vec!["rust".into()];
        esperada.complejidad = Some("media".into());
        esperada.sprint = 3;
        esperada.dependencias = vec!["TASK-001".into()];
        assert_eq!(e, Ok(esperada));
        // Solo el titulo sigue valiendo (borrador de la plantilla, F2-4).
        assert_eq!(entrada_de_args(&args(&["x"])), Ok(Entrada::nueva("x")));
        let motivo = |a: &[&str]| {
            entrada_de_args(&args(a)).err().map(|i| {
                (
                    i.valor("motivo").unwrap_or_default().to_owned(),
                    i.valor("causa").unwrap_or_default().to_owned(),
                )
            })
        };
        let m = |a: &str, b: &str| Some((a.to_owned(), b.to_owned()));
        for (a, esperado) in [
            (
                vec!["x", "--objetivo", "solo"],
                m("enunciado-no-listo", "sin-criterios"),
            ),
            (
                vec!["x", "--criterio", "<criterio comprobable>"],
                m("enunciado-no-listo", "plantilla"),
            ),
            (
                vec![
                    "x",
                    "--objetivo",
                    "<que se quiere y por que>",
                    "--criterio",
                    "c",
                ],
                m("enunciado-no-listo", "plantilla"),
            ),
            (
                vec!["x", "--criterio", "  "],
                m("enunciado-no-listo", "criterio-vacio"),
            ),
            (
                vec!["x", "--criterio", "Uno", "--criterio", "uno"],
                m("enunciado-no-listo", "criterio-repetido"),
            ),
            (
                vec!["x", "--criterio", "a\nb"],
                m("enunciado-no-listo", "caracter-de-control"),
            ),
            (vec!["x", "--tipo", "epica"], m("valor-invalido", "")),
            (
                vec!["x", "--complejidad", "enorme"],
                m("valor-invalido", ""),
            ),
            (vec!["x", "--sprint", "-2"], m("valor-invalido", "")),
            (
                vec!["x", "--etiqueta", "con espacio"],
                m("valor-invalido", ""),
            ),
            (vec!["x", "--dependencia", "F2-4"], m("valor-invalido", "")),
            (vec!["x", "--tipo"], m("falta-valor", "")),
            (
                vec!["x", "--tipo", "fix", "--tipo", "fix"],
                m("argumentos-de-mas", ""),
            ),
            (vec!["x", "--otra", "v"], m("argumentos-de-mas", "")),
            (vec!["--criterio", "c"], m("sin-titulo", "")),
        ] {
            assert_eq!(motivo(&a), esperado, "{a:?}");
        }
        // El objetivo admite varias lineas.
        assert!(entrada_de_args(&args(&["x", "--objetivo", "a\nb", "--criterio", "c"])).is_ok());
    }

    #[test]
    fn reservar_da_ids_consecutivos_sin_huecos() {
        let r = rutas(&["TASK-004/tarea.md"]);
        assert_eq!(reservar(&r, &BTreeSet::from([6]), 3), Ok(vec![7, 8, 9]));
        assert_eq!(reservar(&r, &BTreeSet::new(), 0), Ok(vec![]));
        let tope = rutas(&[&format!("TASK-{}/tarea.md", u32::MAX - 2)]);
        assert_eq!(reservar(&tope, &BTreeSet::new(), 2).map(|v| v.len()), Ok(2));
        assert!(matches!(
            reservar(&tope, &BTreeSet::new(), 3),
            Err(Fallo::Error(_))
        ));
    }

    #[test]
    fn aviso_de_parecidas_en_los_dos_idiomas() {
        assert_eq!(aviso_parecidas(&[], Idioma::Es), None);
        let p = [
            Parecida {
                id: "TASK-007".into(),
                titulo: "Exportar informes".into(),
                parecido: Parecido::Duplicado,
            },
            Parecida {
                id: "TASK-009".into(),
                titulo: "Exprotar informes".into(),
                parecido: Parecido::Casi(86),
            },
            Parecida {
                id: "TASK-010".into(),
                titulo: "x".into(),
                parecido: Parecido::Casi(100),
            },
        ];
        assert_eq!(
            aviso_parecidas(&p, Idioma::Es).as_deref(),
            Some(
                "aviso: ya hay tareas abiertas con un titulo igual o parecido: TASK-007 \"Exportar informes\" (duplicado); TASK-009 \"Exprotar informes\" (parecido 0,86); TASK-010 \"x\" (parecido 1,00)"
            )
        );
        assert_eq!(
            aviso_parecidas(&p[1..2], Idioma::En).as_deref(),
            Some(
                "warning: there are already open tasks with the same or a similar title: TASK-009 \"Exprotar informes\" (similarity 0.86)"
            )
        );
    }

    /// La regla de `plan` en el alta (A3-08): con objetivo, 12 criterios
    /// valen y 13 no; sin objetivo, tampoco.
    #[test]
    fn listo_con_la_regla_de_plan() {
        let mut e = Entrada::nueva("X");
        e.objetivo = "o".to_owned();
        e.criterios = (1..=12).map(|i| format!("criterio {i}")).collect();
        assert_eq!(e.listo(false), Ok(()));
        e.criterios.push("criterio 13".to_owned());
        assert_eq!(e.listo(false), Err(NoListo::DemasiadosCriterios));
        assert_eq!(e.listo(true), Err(NoListo::DemasiadosCriterios));
        e.criterios.truncate(1);
        e.objetivo.clear();
        assert_eq!(e.listo(false), Err(NoListo::SinObjetivo));
    }

    /// Cada `motivo=` de `Enunciado::validar` tiene su causa; uno que el
    /// alta no conoce sale tal cual, no rotulado como otro.
    #[test]
    fn causa_de_cada_motivo_de_plan() {
        for (motivo, causa) in [
            ("objetivo-vacio", NoListo::SinObjetivo),
            ("sin-criterios", NoListo::SinCriterios),
            ("criterio-vacio", NoListo::CriterioVacio),
            ("demasiados-criterios", NoListo::DemasiadosCriterios),
        ] {
            assert_eq!(NoListo::de_plan(motivo), causa);
            assert_eq!(causa.causa(), motivo);
        }
        let otro = NoListo::de_plan("motivo-nuevo");
        assert_eq!(otro, NoListo::Plan("motivo-nuevo"));
        assert_eq!(otro.causa(), "motivo-nuevo");
        assert_eq!(
            otro.mensaje().texto(Idioma::Es),
            NoListo::DemasiadosCriterios.mensaje().texto(Idioma::Es)
        );
    }

    #[test]
    fn anotacion_ida_y_vuelta() {
        let a = Alta::con_fecha("con | barra", "2026-11-15");
        assert_eq!(a.anotacion(), "new|con | barra");
        // La reconstruida es la misma operacion (como en `ciclo`).
        let r = desde_anotacion(&a.anotacion());
        assert_eq!(
            r.as_ref()
                .map(|x| (x.nombre().to_owned(), x.anotacion(), x.exige_red())),
            Some((a.nombre().to_owned(), a.anotacion(), a.exige_red()))
        );
        // Solo el titulo: basta porque un `new` exige red y nunca queda
        // pendiente (F1-2 D2b). Si dejara de exigirla, esto sale en rojo.
        assert!(a.exige_red());
        assert_eq!(
            alta_de_anotacion(&a.anotacion()).map(|x| x.entrada),
            Some(Entrada::nueva("con | barra"))
        );
        assert!(desde_anotacion("new|").is_none());
        assert!(desde_anotacion("otra|x").is_none());
        assert!(desde_anotacion("newx|t").is_none());
        assert!(!titulo_valido("a\nb"));
        assert!(!titulo_valido("a\tb"));
        assert!(!titulo_valido("a\u{2028}b"));
        assert!(!titulo_valido("a\u{2029}b"));
        assert!(!titulo_valido("a\u{85}b"));
        assert!(!titulo_valido("   "));
        assert!(titulo_valido("Título con ñ"));
    }

    /// TASK-120 (D5): `new --dependencia` a una descartada se da de alta y
    /// queda para el aviso, como en `import`; a una abierta, no.
    #[test]
    fn new_con_dependencia_descartada_avisa() {
        use crate::estado::prueba::{self, Extra};
        let e = prueba::estado(&[
            (
                "TASK-001",
                prueba::md("TASK-001", crate::tarea::DESCARTADA, None, Extra::default()),
            ),
            (
                "TASK-002",
                prueba::md("TASK-002", crate::tarea::EN_CURSO, None, Extra::default()),
            ),
        ]);
        for (deps, esperadas) in [
            (vec!["TASK-002", "TASK-001"], vec!["TASK-001"]),
            (vec!["TASK-002"], vec![]),
        ] {
            let mut entrada = Entrada::nueva("Nueva");
            entrada.dependencias = rutas(&deps);
            let a = Alta::con_entrada(entrada);
            let r = a.aplicar(&e);
            assert!(r.is_ok(), "{r:?}");
            assert_eq!(a.descartadas(), rutas(&esperadas), "{deps:?}");
        }
    }
}
