//! Carriles de la politica (ADR F1-10, decision 1): el sitio unico de la
//! tabla de suelo. F2-7 solo necesita las columnas que valida la
//! configuracion (roles de diseno minimos y perfil); F4 y F6 amplian este
//! modulo en vez de copiar la tabla. F4-1 (`plan`) anade el carril
//! declarado por el tipo y cuantos roles de diseno se lanzan. F4-4 (el
//! orquestador) anade el nucleo de la decision 1: [`politica`], [`minimo`],
//! [`efectivo`] y [`accion`], la unica fuente de las paradas del modo
//! automatico.

use serde::Deserialize;

use crate::config::Config;

/// Carril de una tarea, de menor a mayor exigencia (F1-10, decision 1).
/// `release` y `hotfix` son tipos, no carriles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Carril {
    /// Solo documentacion.
    Errata,
    /// Correccion.
    Fix,
    /// Funcionalidad nueva.
    Funcionalidad,
    /// Toca `.github/`, `.taskcode/`, `CODEOWNERS` o rutas declaradas.
    RiesgoAlto,
}

impl Carril {
    /// Los cuatro carriles, en orden.
    pub const TODOS: [Self; 4] = [
        Self::Errata,
        Self::Fix,
        Self::Funcionalidad,
        Self::RiesgoAlto,
    ];

    /// Nombre en la configuracion y en la linea.
    pub fn nombre(self) -> &'static str {
        match self {
            Self::Errata => "errata",
            Self::Fix => "fix",
            Self::Funcionalidad => "funcionalidad",
            Self::RiesgoAlto => "riesgo-alto",
        }
    }

    /// Carril por su nombre.
    pub fn desde(nombre: &str) -> Option<Self> {
        Self::TODOS.into_iter().find(|c| c.nombre() == nombre)
    }

    /// Roles de diseno minimos del suelo (columna «Roles de diseno»; «todos»
    /// en riesgo alto son los cuatro roles base, como en la PoC de F1-10).
    pub fn roles_min(self) -> u64 {
        match self {
            Self::Errata => 0,
            Self::Fix | Self::Funcionalidad => 1,
            Self::RiesgoAlto => 4,
        }
    }

    /// Perfil de `verificacion` del suelo (columna «Perfil»).
    pub fn perfil(self) -> Perfil {
        match self {
            Self::Errata | Self::Fix | Self::Funcionalidad | Self::RiesgoAlto => Perfil::Completa,
        }
    }

    /// Carril declarado por el tipo de la tarea (F1-10, PoC C): `fix` para
    /// los tipos `fix` y `chore` y `funcionalidad` para el resto. `errata` no sale del
    /// tipo (la crea su orden, D5a) y riesgo alto solo se pide o se deriva
    /// del diff (F4-1 D4).
    pub fn declarado(tipo: &str) -> Self {
        if tipo == "fix" || tipo == "chore" {
            Self::Fix
        } else {
            Self::Funcionalidad
        }
    }

    /// Cuantos roles de diseno lanza `plan` (F4-1, columna «Roles de
    /// diseno»): errata 0, fix 1 (D2), funcionalidad los de la complejidad
    /// (`por_complejidad`, de la heuristica de la 0.16, D5) y como poco
    /// [`Carril::roles_min`], riesgo alto los cuatro de base (D1). Un
    /// `hotfix` fuera de riesgo alto se queda en 1 como mucho (el tope de la
    /// 0.16). Despues, `politica_carriles.<carril>.roles_diseno` solo sube
    /// (F1-10 decision 2: la configuracion endurece, nunca baja); el
    /// esquema lo deja en 5 como mucho.
    pub fn roles_diseno(self, por_complejidad: u8, tipo: &str, config: &Config) -> u8 {
        let suelo = u8::try_from(self.roles_min()).unwrap_or(u8::MAX);
        let mut n = match self {
            Self::Errata => 0,
            Self::Fix => 1,
            Self::Funcionalidad => por_complejidad.max(suelo),
            Self::RiesgoAlto => suelo,
        };
        if tipo == "hotfix" && self != Self::RiesgoAlto {
            n = n.min(TOPE_HOTFIX);
        }
        let minimo = config
            .politica_carriles
            .get(&self)
            .and_then(|p| p.roles_diseno)
            .unwrap_or(0);
        n.max(minimo)
    }
}

/// Roles de diseno de un `hotfix` como mucho (`agentes_brainstorm_hotfix` de
/// la 0.16): abrevia el brainstorm previo, nunca la revision.
const TOPE_HOTFIX: u8 = 1;

/// Perfil de verificacion exigido por la politica (F1-10, columna «Perfil»;
/// F1-7), de menor a mayor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize)]
pub enum Perfil {
    /// Atajo local, no es puerta.
    #[serde(rename = "rapida")]
    Rapida,
    /// Tests afectados.
    #[serde(rename = "impacto")]
    Impacto,
    /// La suite completa.
    #[serde(rename = "completa")]
    Completa,
    /// La completa y los tests pesados.
    #[serde(rename = "completa y pesada")]
    CompletaYPesada,
}

/// Nombres de los perfiles, en orden.
pub(crate) const NOMBRES_PERFIL: [&str; 4] = ["rapida", "impacto", "completa", "completa y pesada"];

impl Perfil {
    /// Los cuatro perfiles, en orden.
    pub const TODOS: [Self; 4] = [
        Self::Rapida,
        Self::Impacto,
        Self::Completa,
        Self::CompletaYPesada,
    ];

    /// Nombre en la configuracion.
    pub fn nombre(self) -> &'static str {
        match self {
            Self::Rapida => NOMBRES_PERFIL[0],
            Self::Impacto => NOMBRES_PERFIL[1],
            Self::Completa => NOMBRES_PERFIL[2],
            Self::CompletaYPesada => NOMBRES_PERFIL[3],
        }
    }

    /// Los perfiles que no bajan de este (este incluido), por nombre.
    pub(crate) fn y_mayores(self) -> &'static [&'static str] {
        let i = Self::TODOS.iter().position(|p| *p == self).unwrap_or(0);
        NOMBRES_PERFIL.get(i..).unwrap_or(&NOMBRES_PERFIL)
    }
}

/// Fase del flujo que mira [`accion`] (F1-10, decision 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Fase {
    /// Diseno.
    Plan,
    /// Aprobacion firmada del plan.
    Approve,
    /// Toma, rama y worktree.
    Start,
    /// Revision (cada ronda).
    Review,
    /// Merge del PR.
    MergePr,
    /// Tag de release o hotfix.
    Tag,
}

impl Fase {
    /// Las seis fases, en el orden del flujo.
    pub const TODAS: [Self; 6] = [
        Self::Plan,
        Self::Approve,
        Self::Start,
        Self::Review,
        Self::MergePr,
        Self::Tag,
    ];

    /// Nombre en la linea y en `paradas_extra`.
    pub fn nombre(self) -> &'static str {
        match self {
            Self::Plan => "plan",
            Self::Approve => "approve",
            Self::Start => "start",
            Self::Review => "review",
            Self::MergePr => "merge-pr",
            Self::Tag => "tag",
        }
    }

    /// Fase por su nombre.
    pub fn desde(nombre: &str) -> Option<Self> {
        Self::TODAS.into_iter().find(|f| f.nombre() == nombre)
    }
}

/// Lo que dice [`accion`] (F1-10, decision 6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Accion {
    /// Se encadena la fase.
    Continuar,
    /// Para: la fase la lanza una persona.
    Detener,
    /// Para y pregunta a la persona.
    Preguntar,
}

impl Accion {
    /// Nombre en la linea.
    pub fn nombre(self) -> &'static str {
        match self {
            Self::Continuar => "continuar",
            Self::Detener => "detener",
            Self::Preguntar => "preguntar",
        }
    }
}

/// Politica de una tarea (F1-10, decision 1): la fila de la tabla de suelo
/// endurecida por `politica_carriles`. Lleva las columnas que usan [`accion`]
/// y el orquestador; revisoras y checks los anade F6 (check `carril`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Politica {
    /// Base del PR (`develop` o `main`).
    pub base: &'static str,
    /// Roles de diseno minimos.
    pub roles_min: u8,
    /// Si exige plan aprobado (`approve` firmado).
    pub plan: bool,
    /// Perfil de `verificacion`.
    pub perfil: Perfil,
    /// Aprobaciones de persona.
    pub aprobaciones: u8,
    /// Paradas del automatico (las fijas de la fila y las `paradas_extra`).
    pub paradas: Vec<Fase>,
    /// Si puede ir en un lote (F1-16).
    pub lote: bool,
    /// Tope de tokens del carril (F8-2); `None` sin tope.
    pub presupuesto_tokens: Option<u64>,
}

impl Politica {
    /// La fila de suelo de un carril contra `develop`.
    fn suelo(carril: Carril) -> Self {
        let plan = carril >= Carril::Funcionalidad;
        Self {
            base: "develop",
            roles_min: u8::try_from(carril.roles_min()).unwrap_or(u8::MAX),
            plan,
            perfil: carril.perfil(),
            aprobaciones: if plan { 2 } else { 1 },
            paradas: if plan {
                vec![Fase::Approve, Fase::MergePr]
            } else {
                vec![Fase::MergePr]
            },
            lote: carril != Carril::RiesgoAlto,
            presupuesto_tokens: None,
        }
    }

    /// La fila endurecida por `politica_carriles.<carril>` (decision 2: solo
    /// sube).
    fn de_carril(carril: Carril, config: &Config) -> Self {
        let mut p = Self::suelo(carril);
        let Some(c) = config.politica_carriles.get(&carril) else {
            return p;
        };
        p.roles_min = p.roles_min.max(c.roles_diseno.unwrap_or(0));
        if c.plan_aprobado == Some(true) {
            p.plan = true;
            p.aprobaciones = p.aprobaciones.max(2);
            p.anadir(Fase::Approve);
        }
        for f in c.paradas_extra.iter().filter_map(|f| Fase::desde(f)) {
            p.anadir(f);
        }
        if c.lote == Some(false) {
            p.lote = false;
        }
        p.perfil = p.perfil.max(c.perfil.unwrap_or(Perfil::Rapida));
        p.presupuesto_tokens = tope_tokens_mas_estricto(p.presupuesto_tokens, c.presupuesto_tokens);
        p
    }

    fn anadir(&mut self, f: Fase) {
        if !self.paradas.contains(&f) {
            self.paradas.push(f);
            self.paradas.sort();
        }
    }

    /// Union columna a columna con `otra`: nunca baja ninguna.
    fn union(mut self, otra: &Self) -> Self {
        self.roles_min = self.roles_min.max(otra.roles_min);
        self.plan |= otra.plan;
        self.perfil = self.perfil.max(otra.perfil);
        self.aprobaciones = self.aprobaciones.max(otra.aprobaciones);
        for f in &otra.paradas {
            self.anadir(*f);
        }
        self.lote &= otra.lote;
        self.presupuesto_tokens =
            tope_tokens_mas_estricto(self.presupuesto_tokens, otra.presupuesto_tokens);
        self
    }
}

/// El tope mas estricto (menor cifra); si solo uno tiene tope, ese.
fn tope_tokens_mas_estricto(a: Option<u64>, b: Option<u64>) -> Option<u64> {
    match (a, b) {
        (None, t) | (t, None) => t,
        (Some(x), Some(y)) => Some(x.min(y)),
    }
}

/// La politica de la tarea (F1-10, decision 1): contra `develop`, la del
/// carril (el efectivo) con la configuracion; contra `main`, la fila de
/// `release` (solo desde `develop`) o de `hotfix` (solo desde `hotfix/*`)
/// unida a la del carril. Contra `lote/<nombre>` (F4-7), la del carril si
/// su columna «Lote» lo admite y, si no, `Err("carril-no-admitido")`. El
/// `tipo` es texto de `tarea.md`: solo elige fila con la base y la rama
/// reales. Cualquier otra combinacion no tiene fila: `Err("sin-fila")`, y
/// quien llama falla cerrado.
pub fn politica(
    carril: Carril,
    tipo: &str,
    (base, rama): (&str, &str),
    config: &Config,
) -> Result<Politica, &'static str> {
    let del_carril = Politica::de_carril(carril, config);
    match base {
        "develop" => Ok(del_carril),
        b if crate::tarea::rama_de_lote_valida(b) => {
            if del_carril.lote && !["release", "hotfix"].contains(&tipo) {
                Ok(del_carril)
            } else {
                Err("carril-no-admitido")
            }
        }
        "main" => {
            let fila = match tipo {
                "release" if rama == "develop" => Politica {
                    base: "main",
                    roles_min: 0,
                    plan: false,
                    perfil: Perfil::CompletaYPesada,
                    aprobaciones: 1,
                    paradas: vec![Fase::MergePr, Fase::Tag],
                    lote: false,
                    presupuesto_tokens: None,
                },
                "hotfix" if rama.starts_with(crate::tarea::PREFIJO_HOTFIX) => Politica {
                    base: "main",
                    roles_min: 1,
                    plan: false,
                    perfil: Perfil::Completa,
                    aprobaciones: 1,
                    paradas: vec![Fase::MergePr, Fase::Tag],
                    lote: false,
                    presupuesto_tokens: None,
                },
                _ => return Err("sin-fila"),
            };
            Ok(fila.union(&del_carril))
        }
        _ => Err("sin-fila"),
    }
}

/// El carril efectivo (el mayor del declarado y el `minimo` por ficheros;
/// sin minimo, el declarado) y su [`politica`]. Es la regla unica de «que
/// politica rige la tarea» de `auto` y de [`exige_plan`] (TASK-256).
pub fn politica_efectiva(
    declarado: Carril,
    minimo: Option<Carril>,
    tipo: &str,
    (base, rama): (&str, &str),
    config: &Config,
) -> Result<(Carril, Politica), &'static str> {
    let efectivo = efectivo(declarado, minimo.unwrap_or(declarado));
    politica(efectivo, tipo, (base, rama), config).map(|p| (efectivo, p))
}

/// Si el carril de la tarea exige plan aprobado (F1-10). Sin carril
/// congelado, o sin fila ([`politica_efectiva`] da `Err`), no exige: falla
/// abierto, como `auto` y el panel (TASK-256). Lo usan el panel y `start`.
pub fn exige_plan(
    declarado: Option<Carril>,
    minimo: Option<Carril>,
    tipo: &str,
    (base, rama): (&str, &str),
    config: &Config,
) -> bool {
    declarado.is_some_and(|d| {
        politica_efectiva(d, minimo, tipo, (base, rama), config).is_ok_and(|(_, p)| p.plan)
    })
}

/// El carril mayor entre el declarado y el minimo por ficheros (F1-5): solo
/// sube.
pub fn efectivo(declarado: Carril, minimo: Carril) -> Carril {
    declarado.max(minimo)
}

/// El carril minimo por los ficheros del cambio (F1-10, decision 4) y la
/// ruta que lo da. `rutas` lleva los dos nombres de cada renombrado (el
/// `--no-renames` de [`crate::git::ficheros_de_rama`]). Por ruta,
/// normalizada (sin `./` ni componentes vacios): primer componente
/// `.github` o `.taskcode`, o un `CODEOWNERS` en cualquier carpeta (sin
/// mayusculas) -> riesgo alto; un glob de `rutas_carril.riesgo-alto` ->
/// riesgo alto; uno de `rutas_carril.fix` -> fix; bajo `docs/` -> errata; el
/// resto -> fix. Nunca sale funcionalidad (D2a). Sin rutas,
/// `Err("sin-ficheros")`; una ruta con `..`, `Err("ruta-invalida")`. Un glob
/// que no compila cuenta como si casara: solo puede subir.
pub fn minimo<S: AsRef<str>>(
    rutas: &[S],
    config: &Config,
) -> Result<(Carril, String), &'static str> {
    let globs = |c: Carril| -> Vec<Option<globset::GlobMatcher>> {
        config
            .rutas_carril
            .get(&c)
            .map(|v| {
                v.iter()
                    .map(|g| crate::glob::compilar(g, crate::glob::Mayusculas::SegunSistema).ok())
                    .collect()
            })
            .unwrap_or_default()
    };
    let (alto, fix) = (globs(Carril::RiesgoAlto), globs(Carril::Fix));
    let casa = crate::glob::casa_alguno;
    let mut mayor: Option<(Carril, String)> = None;
    for r in rutas {
        let partes = partes(r.as_ref());
        if partes.contains(&"..") {
            return Err("ruta-invalida");
        }
        let Some(primero) = partes.first() else {
            continue;
        };
        let ruta = partes.join("/");
        let c = if [".github", ".taskcode"].contains(&primero.to_lowercase().as_str())
            || partes.iter().any(|p| p.eq_ignore_ascii_case("CODEOWNERS"))
            || casa(&alto, &ruta)
        {
            Carril::RiesgoAlto
        } else if casa(&fix, &ruta) {
            Carril::Fix
        } else if *primero == "docs" && partes.len() > 1 {
            Carril::Errata
        } else {
            Carril::Fix
        };
        if mayor.as_ref().is_none_or(|(m, _)| c > *m) {
            mayor = Some((c, ruta));
        }
    }
    mayor.ok_or("sin-ficheros")
}

/// Los componentes de una ruta normalizada: sin `./` ni componentes vacios,
/// con `/` o `\` como separador (la normalizacion de [`minimo`]).
fn partes(ruta: &str) -> Vec<&str> {
    ruta.split(['/', '\\'])
        .filter(|p| !p.is_empty() && *p != ".")
        .collect()
}

/// Si `ruta` esta bajo `.github/workflows` (sin distinguir mayusculas),
/// normalizada como en [`minimo`]: lo que el agente no puede subir sin el
/// permiso `workflows` (TASK-256, friccion 37).
pub fn es_de_workflows(ruta: &str) -> bool {
    matches!(partes(ruta).as_slice(), [a, b, ..]
        if a.eq_ignore_ascii_case(".github") && b.eq_ignore_ascii_case("workflows"))
}

/// Donde esta la tarea para [`accion`]: carril declarado y efectivo, y la
/// ronda de revision a la que se entraria y su tope.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Situacion {
    /// Carril congelado en `plan`.
    pub declarado: Carril,
    /// El mayor del declarado y el minimo por ficheros.
    pub efectivo: Carril,
    /// Ronda de revision a la que se entraria (0 si no aplica).
    pub ronda: u32,
    /// `tope_rondas` mas las rondas extra de la tarea.
    pub tope: u32,
}

/// Que hace el modo automatico en `fase` (F1-10, decision 6) y el motivo
/// (vacio con `continuar`). La unica fuente de paradas: `approve`,
/// `merge-pr` y `tag` se resuelven **antes** de mirar la politica o el
/// modo (ninguna configuracion las convierte en `continuar`); despues, la
/// subida de carril (`vuelve-a-plan` si el carril nuevo exige plan o mas
/// roles), el tope de rondas en `review` (`preguntar`), las `paradas_extra`
/// de `politica` y el modo: `manual` para en cada fase, `semiautomatico`
/// pregunta y `automatico` encadena. `politica` es la del carril efectivo.
pub fn accion(
    fase: Fase,
    t: &Situacion,
    politica: &Politica,
    modo: crate::config::ModoFlujo,
) -> (Accion, &'static str) {
    use crate::config::ModoFlujo;
    match fase {
        Fase::Approve | Fase::MergePr | Fase::Tag => return (Accion::Detener, fase.nombre()),
        Fase::Plan | Fase::Start | Fase::Review => {}
    }
    if t.efectivo > t.declarado {
        let replan = politica.plan || t.efectivo.roles_min() > t.declarado.roles_min();
        let motivo = if replan {
            "vuelve-a-plan"
        } else {
            "subida-de-carril"
        };
        return (Accion::Detener, motivo);
    }
    if fase == Fase::Review && t.ronda > t.tope {
        return (Accion::Preguntar, "tope-de-rondas");
    }
    if politica.paradas.contains(&fase) {
        return (Accion::Detener, "parada-extra");
    }
    match modo {
        ModoFlujo::Manual => (Accion::Detener, "modo-manual"),
        ModoFlujo::Semiautomatico => (Accion::Preguntar, "modo-semiautomatico"),
        ModoFlujo::Automatico => (Accion::Continuar, ""),
    }
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn nombres_y_orden() {
        for c in Carril::TODOS {
            assert_eq!(Carril::desde(c.nombre()), Some(c));
        }
        assert_eq!(Carril::desde("release"), None);
        assert!(Carril::Errata < Carril::RiesgoAlto);
        assert_eq!(
            Perfil::Completa.y_mayores(),
            ["completa", "completa y pesada"]
        );
        for p in Perfil::TODOS {
            assert_eq!(p.y_mayores().first(), Some(&p.nombre()));
        }
    }

    /// Criterio 2 de TASK-036 (tabla): `roles_diseno` y la seleccion por
    /// carril x roles por complejidad x tipo (hotfix) x etiqueta de
    /// rendimiento x `politica_carriles`. Uno en fix, todos en riesgo alto.
    #[test]
    fn roles_de_diseno_por_carril() {
        use crate::config::PoliticaCarril;
        use crate::plan::roles::seleccionar;
        let suelo = Config::suelo();
        let con = |c: Carril, n: u8| {
            let mut x = Config::suelo();
            x.politica_carriles.insert(
                c,
                PoliticaCarril {
                    roles_diseno: Some(n),
                    plan_aprobado: None,
                    paradas_extra: Vec::new(),
                    revisoras_extra: Vec::new(),
                    lote: None,
                    perfil: None,
                    presupuesto_tokens: None,
                },
            );
            x
        };
        let rend = vec!["rendimiento".to_owned()];
        let nada: Vec<String> = Vec::new();
        let fix3 = con(Carril::Fix, 3);
        let func5 = con(Carril::Funcionalidad, 5);
        let otro = con(Carril::RiesgoAlto, 5);
        // (carril, por complejidad, tipo, config, etiquetas, roles, ids)
        type Caso<'a> = (Carril, u8, &'a str, &'a Config, &'a Vec<String>, u8, usize);
        let casos: [Caso<'_>; 16] = [
            (Carril::Errata, 4, "feature", &suelo, &nada, 0, 0),
            (Carril::Fix, 0, "fix", &suelo, &nada, 1, 1),
            (Carril::Fix, 4, "fix", &suelo, &rend, 1, 1),
            (Carril::Fix, 0, "fix", &fix3, &nada, 3, 3),
            (Carril::Fix, 0, "fix", &fix3, &rend, 3, 4),
            (Carril::Fix, 0, "fix", &otro, &nada, 1, 1),
            (Carril::Funcionalidad, 0, "feature", &suelo, &nada, 1, 1),
            (Carril::Funcionalidad, 1, "feature", &suelo, &rend, 1, 1),
            (Carril::Funcionalidad, 2, "feature", &suelo, &rend, 2, 3),
            (Carril::Funcionalidad, 4, "feature", &suelo, &nada, 4, 4),
            (Carril::Funcionalidad, 4, "hotfix", &suelo, &nada, 1, 1),
            (Carril::Funcionalidad, 0, "feature", &func5, &nada, 5, 5),
            (Carril::RiesgoAlto, 0, "feature", &suelo, &nada, 4, 4),
            (Carril::RiesgoAlto, 0, "hotfix", &suelo, &nada, 4, 4),
            (Carril::RiesgoAlto, 0, "fix", &suelo, &rend, 4, 5),
            (Carril::RiesgoAlto, 0, "feature", &otro, &nada, 5, 5),
        ];
        for (c, complejidad, tipo, cfg, et, roles, ids) in casos {
            let n = c.roles_diseno(complejidad, tipo, cfg);
            assert_eq!(n, roles, "{c:?} {complejidad} {tipo}");
            assert_eq!(
                seleccionar(n, et).len(),
                ids,
                "{c:?} {complejidad} {tipo} {et:?}"
            );
        }
        assert_eq!(Carril::declarado("fix"), Carril::Fix);
        assert_eq!(Carril::declarado("chore"), Carril::Fix);
        for t in ["feature", "hotfix", "release", "otro"] {
            assert_eq!(Carril::declarado(t), Carril::Funcionalidad, "{t}");
        }
    }

    use crate::config::{ModoFlujo, PoliticaCarril};

    fn endurecida(c: Carril, p: PoliticaCarril) -> Config {
        let mut x = Config::suelo();
        x.politica_carriles.insert(c, p);
        x
    }

    fn pc() -> PoliticaCarril {
        PoliticaCarril {
            roles_diseno: None,
            plan_aprobado: None,
            paradas_extra: Vec::new(),
            revisoras_extra: Vec::new(),
            lote: None,
            perfil: None,
            presupuesto_tokens: None,
        }
    }

    /// F8-2: el tope del carril llega a la politica; el mas estricto gana.
    #[test]
    fn presupuesto_tokens_del_carril() {
        let mut cfg = Config::suelo();
        cfg.politica_carriles.insert(
            Carril::Fix,
            PoliticaCarril {
                presupuesto_tokens: Some(5000),
                ..pc()
            },
        );
        let p = politica(Carril::Fix, "fix", ("develop", "x"), &cfg)
            .expect("fix contra develop tiene fila");
        assert_eq!(p.presupuesto_tokens, Some(5000));
        assert!(crate::metricas::dictamen(Some(5001), p.presupuesto_tokens).excede());
        assert!(!crate::metricas::dictamen(Some(5000), p.presupuesto_tokens).excede());
        // Mutacion: leer lote.presupuesto_tokens no aplica (sigue None en suelo).
        assert_eq!(
            Config::suelo()
                .lote
                .as_ref()
                .and_then(|l| l.presupuesto_tokens),
            None
        );
        // El menor gana (0 es el tope mas estricto si aparece por union).
        assert_eq!(tope_tokens_mas_estricto(Some(5000), Some(0)), Some(0));
        assert_eq!(tope_tokens_mas_estricto(None, Some(5000)), Some(5000));
    }

    /// Configuraciones validas que endurecen (las de la PoC D de F1-10).
    fn configs() -> Vec<Config> {
        let mut v = vec![Config::suelo()];
        for c in Carril::TODOS {
            v.push(endurecida(
                c,
                PoliticaCarril {
                    plan_aprobado: Some(true),
                    lote: Some(false),
                    roles_diseno: Some(5),
                    ..pc()
                },
            ));
            v.push(endurecida(
                c,
                PoliticaCarril {
                    paradas_extra: vec!["start".into(), "review".into()],
                    perfil: Some(Perfil::CompletaYPesada),
                    ..pc()
                },
            ));
        }
        v
    }

    /// Criterio 2 de TASK-039 (tabla de la PoC C contra el codigo real): en
    /// todo carril declarado y efectivo, tipo, base, rama, modo,
    /// configuracion valida, ronda y fase, ningun `continuar` sobre
    /// `approve`, `merge-pr` ni `tag`; en automatico sin subida ni tope, las
    /// paradas son exactamente las de la politica.
    #[test]
    fn accion_nunca_continua_en_las_paradas_fijas() {
        let modos = [
            ModoFlujo::Manual,
            ModoFlujo::Semiautomatico,
            ModoFlujo::Automatico,
        ];
        let bases = [
            ("develop", "feature/task-001-x"),
            ("main", "develop"),
            ("main", "hotfix/task-001-x"),
            ("main", "feature/task-001-x"),
            ("release", "develop"),
        ];
        let (mut combinaciones, mut sin_fila, mut fijas) = (0u32, 0u32, 0u32);
        for cfg in configs() {
            for declarado in Carril::TODOS {
                for efectivo in Carril::TODOS.into_iter().filter(|e| *e >= declarado) {
                    for tipo in ["feature", "fix", "release", "hotfix"] {
                        for base in bases {
                            let Ok(p) = politica(efectivo, tipo, base, &cfg) else {
                                sin_fila += 1;
                                continue;
                            };
                            for modo in modos {
                                for ronda in [0, 2, 3] {
                                    let s = Situacion {
                                        declarado,
                                        efectivo,
                                        ronda,
                                        tope: 2,
                                    };
                                    for fase in Fase::TODAS {
                                        combinaciones += 1;
                                        let (a, motivo) = accion(fase, &s, &p, modo);
                                        let fija = matches!(
                                            fase,
                                            Fase::Approve | Fase::MergePr | Fase::Tag
                                        );
                                        if fija {
                                            fijas += 1;
                                            assert_eq!(
                                                (a, motivo),
                                                (Accion::Detener, fase.nombre()),
                                                "{fase:?} {s:?} {p:?} {modo:?}"
                                            );
                                        }
                                        let limpia = modo == ModoFlujo::Automatico
                                            && !fija
                                            && efectivo == declarado
                                            && (fase != Fase::Review || ronda <= 2);
                                        if limpia {
                                            assert_eq!(
                                                a == Accion::Continuar,
                                                !p.paradas.contains(&fase),
                                                "{fase:?} {s:?} {p:?}"
                                            );
                                        }
                                        assert_eq!(a == Accion::Continuar, motivo.is_empty());
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        assert!(combinaciones > 10_000, "{combinaciones}");
        assert!(fijas > 5_000 && sin_fila > 0, "{fijas} {sin_fila}");
    }

    /// Las paradas fijas no salen de la politica: con una politica sin
    /// paradas (como si `paradas_extra` vaciara la lista), `merge-pr`,
    /// `approve` y `tag` siguen parando.
    #[test]
    fn las_fijas_no_dependen_de_la_politica() {
        let mut p = Politica::suelo(Carril::Fix);
        p.paradas.clear();
        let s = Situacion {
            declarado: Carril::Fix,
            efectivo: Carril::Fix,
            ronda: 0,
            tope: 2,
        };
        for f in [Fase::Approve, Fase::MergePr, Fase::Tag] {
            assert_eq!(
                accion(f, &s, &p, ModoFlujo::Automatico),
                (Accion::Detener, f.nombre())
            );
        }
        assert_eq!(
            accion(Fase::Start, &s, &p, ModoFlujo::Automatico),
            (Accion::Continuar, "")
        );
    }

    /// Filas de la tabla de F1-10 (PoC B) y la union de las de `main`.
    #[test]
    fn politica_por_carril_tipo_y_base() {
        let suelo = Config::suelo();
        let fila = |c, tipo, base| politica(c, tipo, base, &suelo);
        let dev = ("develop", "feature/x");
        let fix = fila(Carril::Fix, "fix", dev);
        assert_eq!(
            fix.as_ref().map(|p| (
                p.plan,
                p.aprobaciones,
                p.paradas.clone(),
                p.lote,
                p.roles_min
            )),
            Ok((false, 1, vec![Fase::MergePr], true, 1))
        );
        let alto = fila(Carril::RiesgoAlto, "feature", dev);
        assert_eq!(
            alto.map(|p| (p.plan, p.aprobaciones, p.paradas, p.lote, p.roles_min)),
            Ok((true, 2, vec![Fase::Approve, Fase::MergePr], false, 4))
        );
        // El tipo no baja la puerta: un hotfix contra develop es su carril.
        assert_eq!(fila(Carril::Fix, "hotfix", dev), fix);
        let release = fila(Carril::Errata, "release", ("main", "develop"));
        assert_eq!(
            release.map(|p| (p.perfil, p.paradas, p.lote)),
            Ok((
                Perfil::CompletaYPesada,
                vec![Fase::MergePr, Fase::Tag],
                false
            ))
        );
        // M3: un hotfix declarado funcionalidad lleva plan y `approve`.
        let m3 = fila(Carril::Funcionalidad, "hotfix", ("main", "hotfix/x"));
        assert_eq!(
            m3.map(|p| (p.plan, p.aprobaciones, p.paradas)),
            Ok((true, 2, vec![Fase::Approve, Fase::MergePr, Fase::Tag]))
        );
        // M1: release desde otra rama o feature contra main, sin fila.
        assert_eq!(
            fila(Carril::Fix, "release", ("main", "feature/x")),
            Err("sin-fila")
        );
        assert_eq!(
            fila(Carril::Fix, "feature", ("main", "develop")),
            Err("sin-fila")
        );
        // X1: la configuracion del carril tambien vale contra main.
        let x1 = endurecida(
            Carril::Fix,
            PoliticaCarril {
                plan_aprobado: Some(true),
                ..pc()
            },
        );
        assert_eq!(
            politica(Carril::Fix, "hotfix", ("main", "hotfix/x"), &x1).map(|p| p.plan),
            Ok(true)
        );
    }

    /// Carril minimo por ficheros (PoC A de F1-10, casos sinteticos) y
    /// efectivo.
    #[test]
    fn minimo_por_ficheros() {
        let suelo = Config::suelo();
        let m = |r: &[&str]| minimo(r, &suelo).map(|(c, _)| c);
        assert_eq!(m(&[".github/x", "docs/a"]), Ok(Carril::RiesgoAlto));
        assert_eq!(m(&["docs/a", ".taskcode"]), Ok(Carril::RiesgoAlto));
        assert_eq!(m(&["src/a", "docs/a"]), Ok(Carril::Fix));
        assert_eq!(m(&["docs/CODEOWNERS"]), Ok(Carril::RiesgoAlto));
        assert_eq!(m(&[".GitHub/x"]), Ok(Carril::RiesgoAlto));
        assert_eq!(m(&["Docs/a"]), Ok(Carril::Fix));
        assert_eq!(m(&["docs/a", "docs/b/c"]), Ok(Carril::Errata));
        assert_eq!(m(&["./.github/x"]), Ok(Carril::RiesgoAlto));
        assert_eq!(m(&[".githubx/a"]), Ok(Carril::Fix));
        assert_eq!(m(&["docs"]), Ok(Carril::Fix));
        assert_eq!(m(&[]), Err("sin-ficheros"));
        assert_eq!(m(&["a/../.github/x"]), Err("ruta-invalida"));
        assert_eq!(
            minimo(&["src/a", ".github/w.yml"], &suelo),
            Ok((Carril::RiesgoAlto, ".github/w.yml".to_owned()))
        );
        let mut cfg = Config::suelo();
        cfg.rutas_carril
            .insert(Carril::RiesgoAlto, vec!["src/auth/**".to_owned()]);
        assert_eq!(
            minimo(&["src/auth/a.rs"], &cfg).map(|(c, _)| c),
            Ok(Carril::RiesgoAlto)
        );
        let mut cfg = Config::suelo();
        cfg.rutas_carril
            .insert(Carril::Fix, vec!["docs/api/**".to_owned()]);
        assert_eq!(
            minimo(&["docs/api/x.md"], &cfg).map(|(c, _)| c),
            Ok(Carril::Fix)
        );
        // MEN-1 de la ronda 1 de TASK-183: un glob que no compila casa con
        // todo (falla cerrado), no se descarta.
        let mut cfg = Config::suelo();
        cfg.rutas_carril
            .insert(Carril::RiesgoAlto, vec!["src/[".to_owned()]);
        assert_eq!(
            minimo(&["x/a.rs"], &cfg).map(|(c, _)| c),
            Ok(Carril::RiesgoAlto)
        );
        assert_eq!(
            efectivo(Carril::Fix, Carril::RiesgoAlto),
            Carril::RiesgoAlto
        );
        assert_eq!(
            efectivo(Carril::Funcionalidad, Carril::Fix),
            Carril::Funcionalidad
        );
    }

    /// Subida de carril, tope de rondas, `paradas_extra` y modo.
    #[test]
    fn subida_tope_extra_y_modo() {
        let suelo = Config::suelo();
        let fix = politica(Carril::Fix, "fix", ("develop", "x"), &suelo)
            .unwrap_or_else(|_| Politica::suelo(Carril::Fix));
        let s = |declarado, efectivo, ronda| Situacion {
            declarado,
            efectivo,
            ronda,
            tope: 2,
        };
        let auto = ModoFlujo::Automatico;
        let alto = Politica::suelo(Carril::RiesgoAlto);
        assert_eq!(
            accion(
                Fase::Review,
                &s(Carril::Fix, Carril::RiesgoAlto, 1),
                &alto,
                auto
            ),
            (Accion::Detener, "vuelve-a-plan")
        );
        let errata = Politica::suelo(Carril::Fix);
        assert_eq!(
            accion(
                Fase::Review,
                &s(Carril::Errata, Carril::Fix, 1),
                &errata,
                auto
            ),
            (Accion::Detener, "vuelve-a-plan")
        );
        assert_eq!(
            accion(Fase::Review, &s(Carril::Fix, Carril::Fix, 2), &fix, auto),
            (Accion::Continuar, "")
        );
        assert_eq!(
            accion(Fase::Review, &s(Carril::Fix, Carril::Fix, 3), &fix, auto),
            (Accion::Preguntar, "tope-de-rondas")
        );
        assert_eq!(
            accion(Fase::Start, &s(Carril::Fix, Carril::Fix, 3), &fix, auto),
            (Accion::Continuar, "")
        );
        let extra = endurecida(
            Carril::Fix,
            PoliticaCarril {
                paradas_extra: vec!["start".into()],
                ..pc()
            },
        );
        let p = politica(Carril::Fix, "fix", ("develop", "x"), &extra);
        assert_eq!(
            p.map(|p| accion(Fase::Start, &s(Carril::Fix, Carril::Fix, 0), &p, auto)),
            Ok((Accion::Detener, "parada-extra"))
        );
        assert_eq!(
            accion(
                Fase::Plan,
                &s(Carril::Fix, Carril::Fix, 0),
                &fix,
                ModoFlujo::Manual
            ),
            (Accion::Detener, "modo-manual")
        );
        assert_eq!(
            accion(
                Fase::Plan,
                &s(Carril::Fix, Carril::Fix, 0),
                &fix,
                ModoFlujo::Semiautomatico
            ),
            (Accion::Preguntar, "modo-semiautomatico")
        );
        for f in Fase::TODAS {
            assert_eq!(Fase::desde(f.nombre()), Some(f));
        }
    }
}
