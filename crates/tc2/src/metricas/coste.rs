//! Coste en dinero de una tarea, calculado AL LEER (F11-3a, TASK-242): nada
//! se escribe en `tarea.md` ni se anaden columnas a `## Coste`.
//!
//! Todo es entero, en micro-dolares (µUS$, `usd_micro`): precio en µUS$ por
//! millon de tokens, `tokens × precio / 10^6` con el redondeo (mitad hacia
//! arriba) UNA vez por fase; la tarea es la suma de sus fases y el proyecto
//! la suma de sus tareas, sin recalcular desde los tokens (un total puede
//! diferir unos µUS$ de valorar todo junto). Sin `f64`.
//!
//! Honestidad (decision de la persona): el importe es el EQUIVALENTE a precio
//! de API publico, no el gasto de nadie (una suscripcion no paga por token),
//! y solo se da cuando los datos lo sostienen:
//!
//! - la tarifa sale por id EXACTO de modelo (sin prefijos ni alias): un alias
//!   (`sonnet`), [`MIXTO`], un id sin tarifa o sin modelo da `usd_micro: None`
//!   y un aviso; un alias solo se valora si la configuracion lo declara, y
//!   entonces nunca es exacto;
//! - una fase solo con total (0.16, `finish`, `manual`) o con tokens sin
//!   reparto sale `estimado: true` y sin importe, salvo que la tarifa traiga
//!   `combinada` (y entonces tampoco es exacto);
//! - `## Coste` no separa la escritura de cache de 5 minutos de la de 1 hora
//!   y la de 1 hora cuesta mas: una fase que escribe cache se valora como
//!   5 minutos y no es exacta;
//! - `operaciones_git` guarda bytes de salida de CLI, no tokens: nunca suma.
//!
//! Exacto = las filas de la fase traen las 4 celdas, su suma es el
//! `tokens_<fase>` del frontmatter, el modelo es el USADO (`## Modelos`), no
//! es un alias, hay tarifa y no hay escritura de cache.
//!
//! Puro: trabaja sobre lo que [`super::fila`] ya leyo.

use std::collections::BTreeMap;

use crate::config::{MODELOS, Tarifa};
use crate::tarea::{Cuerpo, MIXTO, Uso};

use super::fila::{FASES_TOKENS, Fila};

/// Fecha (`AAAA-MM-DD`) en que se copiaron las cifras de [`TARIFAS_PUBLICAS`].
pub const FECHA_TARIFAS: &str = "2026-12-21";

/// Micro-dolares en un dolar: el divisor de `tokens × precio` (precio por
/// millon de tokens, en µUS$).
const MILLON: u128 = 1_000_000;

/// Cuantas fases de [`FASES_TOKENS`] son tokens (la ultima, `operaciones_git`,
/// son bytes y no se valora).
const FASES_DE_TOKENS: usize = 4;

const fn tarifa(entrada: u64, salida: u64, cache_lectura: u64, cache_escritura: u64) -> Tarifa {
    Tarifa {
        entrada,
        salida,
        cache_lectura: Some(cache_lectura),
        cache_escritura: Some(cache_escritura),
        combinada: None,
    }
}

/// Tarifas publicas por id EXACTO de modelo, en µUS$ por millon de tokens:
/// entrada, salida, lectura de cache y escritura de cache de 5 minutos.
///
/// Fuente: tabla «Model pricing» de la API de Anthropic,
/// <https://platform.claude.com/docs/en/about-claude/pricing> (la antigua
/// <https://docs.anthropic.com/en/docs/about-claude/pricing> redirige ahi),
/// leida el 2026-12-21 ([`FECHA_TARIFAS`]): estan TODAS sus filas no
/// retiradas salvo Haiku 5.5. La pagina da el NOMBRE comercial, no el id de
/// la API: los ids siguen la convencion `claude-<familia>-<N>-<M>` del repo
/// (`claude-opus-5-5`, `claude-sonnet-5-5`; los de Fable y Mythos, sin
/// verificar contra la API); un id que no case no se valora (no se adivina).
/// Quedan fuera, a proposito, los modelos retirados (Opus 4.1, Opus 4,
/// Sonnet 4.5, Sonnet 4) y Haiku 5.5 (el precio depende del tamano del
/// prompt de cada peticion, que un total no da).
pub const TARIFAS_PUBLICAS: [(&str, Tarifa); 18] = [
    (
        "claude-fable-5-2",
        tarifa(8_000_000, 40_000_000, 200_000, 10_000_000),
    ),
    (
        "claude-mythos-5-2",
        tarifa(8_000_000, 40_000_000, 200_000, 10_000_000),
    ),
    (
        "claude-fable-5-1",
        tarifa(10_000_000, 50_000_000, 250_000, 12_500_000),
    ),
    (
        "claude-mythos-5-1",
        tarifa(10_000_000, 50_000_000, 250_000, 12_500_000),
    ),
    (
        "claude-fable-5",
        tarifa(10_000_000, 50_000_000, 1_000_000, 12_500_000),
    ),
    (
        "claude-mythos-5",
        tarifa(10_000_000, 50_000_000, 1_000_000, 12_500_000),
    ),
    (
        "claude-opus-5-6",
        tarifa(4_000_000, 20_000_000, 200_000, 5_000_000),
    ),
    (
        "claude-opus-5-5",
        tarifa(4_000_000, 20_000_000, 200_000, 5_000_000),
    ),
    (
        "claude-opus-5",
        tarifa(5_000_000, 25_000_000, 500_000, 6_250_000),
    ),
    (
        "claude-opus-4-8",
        tarifa(5_000_000, 25_000_000, 500_000, 6_250_000),
    ),
    (
        "claude-opus-4-7",
        tarifa(5_000_000, 25_000_000, 500_000, 6_250_000),
    ),
    (
        "claude-opus-4-6",
        tarifa(5_000_000, 25_000_000, 500_000, 6_250_000),
    ),
    (
        "claude-opus-4-5",
        tarifa(5_000_000, 25_000_000, 500_000, 6_250_000),
    ),
    (
        "claude-sonnet-5-6",
        tarifa(2_000_000, 10_000_000, 100_000, 2_500_000),
    ),
    (
        "claude-sonnet-5-5",
        tarifa(2_000_000, 10_000_000, 100_000, 2_500_000),
    ),
    (
        "claude-sonnet-5",
        tarifa(2_000_000, 10_000_000, 200_000, 2_500_000),
    ),
    (
        "claude-sonnet-4-6",
        tarifa(3_000_000, 15_000_000, 300_000, 3_750_000),
    ),
    (
        "claude-haiku-4-5",
        tarifa(1_000_000, 5_000_000, 100_000, 1_250_000),
    ),
];

/// De donde sale una tarifa.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fuente {
    /// La tabla publica de [`TARIFAS_PUBLICAS`].
    Publica,
    /// La clave `tarifas` de la configuracion.
    Config,
}

impl Fuente {
    /// `fuente_tarifa`: `publica:AAAA-MM-DD` o `config`.
    pub fn texto(self) -> String {
        match self {
            Self::Publica => format!("publica:{FECHA_TARIFAS}"),
            Self::Config => "config".to_owned(),
        }
    }
}

/// Las tarifas con que se valora: las publicas, y por encima, las de la
/// configuracion (que sustituyen solo el modelo que declaran).
#[derive(Debug, Clone, Copy)]
pub struct Tarifas<'a> {
    config: &'a BTreeMap<String, Tarifa>,
}

impl<'a> Tarifas<'a> {
    /// Las tarifas de `config` (`Config::tarifas`) sobre las publicas.
    pub fn nuevas(config: &'a BTreeMap<String, Tarifa>) -> Self {
        Self { config }
    }

    /// La tarifa del modelo `modelo` (id exacto) y de donde sale; `None` si
    /// no hay.
    pub fn resolver(&self, modelo: &str) -> Option<(Tarifa, Fuente)> {
        if let Some(t) = self.config.get(modelo) {
            return Some((*t, Fuente::Config));
        }
        TARIFAS_PUBLICAS
            .iter()
            .find(|(id, _)| *id == modelo)
            .map(|(_, t)| (*t, Fuente::Publica))
    }
}

/// Lo que suman las filas de `## Coste` de una fase.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Desglose {
    /// Suma de las cuatro celdas de las filas que las traen.
    pub uso: Uso,
    /// Filas validas de la fase (`FilaCoste::cifras`).
    pub filas: u32,
    /// Todas las filas traen las cuatro celdas.
    pub completas: bool,
}

/// El [`Desglose`] de cada fase de [`FASES_TOKENS`]; `None` sin filas.
pub fn desglose_por_fase(cuerpo: &Cuerpo) -> [Option<Desglose>; 5] {
    let mut d: [Option<Desglose>; 5] = [None; 5];
    for f in cuerpo.costes() {
        let Some(c) = f.cifras() else { continue };
        let Some(i) = FASES_TOKENS.iter().position(|x| *x == c.fase) else {
            continue;
        };
        let Some(slot) = d.get_mut(i) else { continue };
        let fase = slot.get_or_insert(Desglose {
            uso: Uso::default(),
            filas: 0,
            completas: true,
        });
        fase.filas = fase.filas.saturating_add(1);
        match c.desglose {
            Some(celdas) => {
                let mut suma = fase.uso.campos();
                for (s, x) in suma.iter_mut().zip(celdas) {
                    *s = s.saturating_add(x);
                }
                fase.uso = Uso::de_campos(suma);
            }
            None => fase.completas = false,
        }
    }
    d
}

/// El coste de una fase.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CosteFase {
    /// Fase de [`FASES_TOKENS`].
    pub fase: &'static str,
    /// Importe equivalente en µUS$; `None` si no se sostiene.
    pub usd_micro: Option<u64>,
    /// Las filas cuadran con el total, el modelo es el usado y exacto, y no
    /// hay escritura de cache (ver la cabecera del modulo).
    pub exacto: bool,
    /// Hay tokens sin reparto (solo total).
    pub estimado: bool,
    /// De donde sale la tarifa; `None` si no hubo.
    pub fuente: Option<Fuente>,
    /// Por que no hay importe o no es exacto, como codigos.
    pub avisos: Vec<String>,
}

/// µUS$ de `micro` (tokens × precio, aun sin dividir) redondeados una vez,
/// mitad hacia arriba.
fn redondear(micro: u128) -> u64 {
    u64::try_from(micro.saturating_add(MILLON / 2) / MILLON).unwrap_or(u64::MAX)
}

/// El producto `tokens × precio` en u128 (no desborda: 2^53 × 10^12).
fn por(tokens: u64, precio: u64) -> u128 {
    u128::from(tokens) * u128::from(precio)
}

/// Coste de la fase `fase` con `tokens` (el del frontmatter), el modelo
/// `(id, es_el_usado)` y lo que sumaron sus filas.
fn de_fase(
    tarifas: &Tarifas<'_>,
    fase: &'static str,
    modelo: Option<(&str, bool)>,
    tokens: u64,
    desglose: Option<&Desglose>,
) -> CosteFase {
    let mut c = CosteFase {
        fase,
        usd_micro: None,
        exacto: false,
        estimado: false,
        fuente: None,
        avisos: Vec::new(),
    };
    let Some((modelo, usado)) = modelo else {
        c.avisos.push("sin-modelo".to_owned());
        return c;
    };
    if modelo == MIXTO {
        c.avisos.push("modelo-mixto".to_owned());
        return c;
    }
    let Some((t, fuente)) = tarifas.resolver(modelo) else {
        c.avisos.push(format!("sin-tarifa:{modelo}"));
        return c;
    };
    c.fuente = Some(fuente);
    let uso = desglose.map(|d| d.uso).unwrap_or_default();
    let suma = uso.total();
    if suma > tokens {
        c.avisos.push("desglose-mayor-que-total".to_owned());
    }
    let resto = tokens.saturating_sub(suma);
    let mut micro = por(uso.entrada, t.entrada) + por(uso.salida, t.salida);
    for (n, precio, aviso) in [
        (
            uso.cache_lectura,
            t.cache_lectura,
            "sin-tarifa-cache-lectura",
        ),
        (
            uso.cache_escritura,
            t.cache_escritura,
            "sin-tarifa-cache-escritura",
        ),
    ] {
        if n == 0 {
            continue;
        }
        let Some(p) = precio else {
            c.avisos.push(format!("{aviso}:{modelo}"));
            return c;
        };
        micro += por(n, p);
    }
    if resto > 0 {
        c.estimado = true;
        let Some(p) = t.combinada else {
            c.avisos.push(format!("tokens-sin-desglose:{resto}"));
            return c;
        };
        micro += por(resto, p);
    }
    if uso.cache_escritura > 0 {
        c.avisos.push("cache-escritura-5m-supuesta".to_owned());
    }
    c.usd_micro = Some(redondear(micro));
    let completas = desglose.is_some_and(|d| d.completas);
    let alias = MODELOS.contains(&modelo);
    c.exacto = usado && !alias && completas && suma == tokens && uso.cache_escritura == 0;
    c
}

/// El coste de una tarea: la suma de sus fases.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CosteTarea {
    /// Las fases con tokens, en el orden de [`FASES_TOKENS`] (sin
    /// `operaciones_git`).
    pub fases: Vec<CosteFase>,
    /// Suma de las fases con importe; `None` si ninguna lo tiene.
    pub usd_micro: Option<u64>,
    /// Todas las fases con tokens tienen importe (si no, la suma es parcial).
    pub completo: bool,
    /// Completo, con fases y todas exactas.
    pub exacto: bool,
    /// `Config` si alguna fase uso una tarifa de la configuracion.
    pub fuente: Fuente,
    /// Los avisos de las fases, como `<fase>:<codigo>`.
    pub avisos: Vec<String>,
}

/// El coste de la tarea de `f`: modelo por rol de `f.acierto.eleccion`
/// (diseno, implementacion, revision; verificacion no tiene) y reparto de
/// `f.desglose`. Las fases sin tokens no cuentan; `operaciones_git`, nunca.
pub fn de_tarea(tarifas: &Tarifas<'_>, f: &Fila) -> CosteTarea {
    let mut fases = Vec::new();
    for (i, nombre) in FASES_TOKENS.iter().take(FASES_DE_TOKENS).enumerate() {
        let Some(tokens) = f.tokens.get(i).copied().flatten().filter(|t| *t > 0) else {
            continue;
        };
        let modelo = f
            .acierto
            .eleccion
            .get(i)
            .and_then(|e| e.modelo.as_deref().map(|m| (m, e.modelo_usado)));
        let desglose = f.desglose.get(i).and_then(Option::as_ref);
        fases.push(de_fase(tarifas, nombre, modelo, tokens, desglose));
    }
    let usd_micro = fases
        .iter()
        .filter_map(|x| x.usd_micro)
        .reduce(u64::saturating_add);
    let completo = fases.iter().all(|x| x.usd_micro.is_some());
    CosteTarea {
        usd_micro,
        completo,
        exacto: completo && !fases.is_empty() && fases.iter().all(|x| x.exacto),
        fuente: if fases.iter().any(|x| x.fuente == Some(Fuente::Config)) {
            Fuente::Config
        } else {
            Fuente::Publica
        },
        avisos: fases
            .iter()
            .flat_map(|x| x.avisos.iter().map(move |a| format!("{}:{a}", x.fase)))
            .collect(),
        fases,
    }
}

/// El coste de un proyecto: la suma de sus tareas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CosteProyecto {
    /// Suma de las tareas con importe; `None` si ninguna lo tiene.
    pub usd_micro: Option<u64>,
    /// Todas las tareas con tokens tienen todo su importe.
    pub completo: bool,
    /// Alguna tarea con tokens y todas exactas.
    pub exacto: bool,
    /// `Config` si alguna tarea uso una tarifa de la configuracion.
    pub fuente: Fuente,
}

/// El coste del proyecto: la suma de `tareas`, sin recalcular desde los
/// tokens (el redondeo es por fase y no se repite).
pub fn de_proyecto(tareas: &[CosteTarea]) -> CosteProyecto {
    let con_tokens = || tareas.iter().filter(|t| !t.fases.is_empty());
    CosteProyecto {
        usd_micro: tareas
            .iter()
            .filter_map(|t| t.usd_micro)
            .reduce(u64::saturating_add),
        completo: tareas.iter().all(|t| t.completo),
        exacto: con_tokens().next().is_some() && con_tokens().all(|t| t.exacto),
        fuente: if tareas.iter().any(|t| t.fuente == Fuente::Config) {
            Fuente::Config
        } else {
            Fuente::Publica
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::metricas::acierto::Eleccion;
    use crate::metricas::fila::{fila, fila_vacia, tests::md_016};

    const SIN_CONFIG: BTreeMap<String, Tarifa> = BTreeMap::new();

    fn eleccion(modelo: &str, usado: bool) -> Eleccion {
        Eleccion {
            modelo: Some(modelo.to_owned()),
            modelo_usado: usado,
            ..Eleccion::default()
        }
    }

    fn desglose(celdas: [u64; 4], completas: bool) -> Desglose {
        Desglose {
            uso: Uso::de_campos(celdas),
            filas: 1,
            completas,
        }
    }

    /// Una fila con `implementacion` (la fase 1) de `tokens` tokens, repartidos
    /// como `d` y con el modelo `m`.
    fn con_implementacion(tokens: u64, d: Option<Desglose>, m: Option<Eleccion>) -> Fila {
        let mut f = fila_vacia("p", "TASK-001", "terminada", [None; 5]);
        f.tokens[1] = Some(tokens);
        f.desglose[1] = d;
        if let Some(m) = m {
            f.acierto.eleccion[1] = m;
        }
        f
    }

    fn config_de(modelo: &str, t: Tarifa) -> BTreeMap<String, Tarifa> {
        BTreeMap::from([(modelo.to_owned(), t)])
    }

    /// Una tarifa de config que cobra `entrada` por millon de tokens de
    /// entrada y nada mas.
    fn solo_entrada(entrada: u64) -> Tarifa {
        Tarifa {
            entrada,
            salida: 0,
            cache_lectura: None,
            cache_escritura: None,
            combinada: None,
        }
    }

    /// C1: sin config salen las publicas con su fecha; con `tarifas` de un
    /// modelo, solo ese cambia y queda marcado `config`; sin tarifa, `None`.
    #[test]
    fn publica_por_defecto_y_la_config_sustituye_solo_su_modelo() -> Result<(), &'static str> {
        let nada = SIN_CONFIG;
        let t = Tarifas::nuevas(&nada);
        let (opus, fuente) = t.resolver("claude-opus-5-5").ok_or("publica")?;
        assert_eq!(fuente, Fuente::Publica);
        assert_eq!(fuente.texto(), format!("publica:{FECHA_TARIFAS}"));
        assert_eq!(
            (
                opus.entrada,
                opus.salida,
                opus.cache_lectura,
                opus.cache_escritura
            ),
            (4_000_000, 20_000_000, Some(200_000), Some(5_000_000))
        );
        // Modelos vigentes de la pagina que faltaban (H1 de la ronda 1).
        for (id, esperada) in [
            (
                "claude-opus-5-6",
                (4_000_000, 20_000_000, 200_000, 5_000_000),
            ),
            (
                "claude-sonnet-5-6",
                (2_000_000, 10_000_000, 100_000, 2_500_000),
            ),
            (
                "claude-opus-4-5",
                (5_000_000, 25_000_000, 500_000, 6_250_000),
            ),
            (
                "claude-sonnet-4-6",
                (3_000_000, 15_000_000, 300_000, 3_750_000),
            ),
            (
                "claude-fable-5-2",
                (8_000_000, 40_000_000, 200_000, 10_000_000),
            ),
        ] {
            let (x, fuente) = t.resolver(id).ok_or(id)?;
            assert_eq!(fuente, Fuente::Publica, "{id}");
            assert_eq!(
                (x.entrada, x.salida, x.cache_lectura, x.cache_escritura),
                (esperada.0, esperada.1, Some(esperada.2), Some(esperada.3)),
                "{id}"
            );
        }
        // Ni un id repetido ni uno retirado o de precio por prompt.
        let ids: Vec<&str> = TARIFAS_PUBLICAS.iter().map(|(id, _)| *id).collect();
        for (i, id) in ids.iter().enumerate() {
            assert!(!ids[..i].contains(id), "{id} repetido");
        }
        for fuera in ["claude-haiku-5-5", "claude-opus-4-1", "claude-sonnet-4-5"] {
            assert_eq!(t.resolver(fuera), None, "{fuera}");
        }
        assert_eq!(t.resolver("sonnet"), None);
        assert_eq!(t.resolver("claude-opus-5-5[1m]"), None);

        let cfg = config_de("claude-opus-5-5", solo_entrada(7));
        let t = Tarifas::nuevas(&cfg);
        let (opus, fuente) = t.resolver("claude-opus-5-5").ok_or("config")?;
        assert_eq!((opus.entrada, fuente), (7, Fuente::Config));
        assert_eq!(Fuente::Config.texto(), "config");
        // Los demas siguen siendo los publicos.
        let (sonnet, fuente) = t.resolver("claude-sonnet-5-5").ok_or("publica")?;
        assert_eq!((sonnet.entrada, fuente), (2_000_000, Fuente::Publica));
        Ok(())
    }

    /// C2: con las cuatro celdas que cuadran, `usd_micro` es la suma de
    /// tokens × tarifa de CADA celda (sin cruzar entrada con salida) y
    /// `exacto`; se redondea una sola vez por fase.
    #[test]
    fn fase_con_cuatro_celdas_que_cuadran_es_exacta() {
        let nada = SIN_CONFIG;
        let t = Tarifas::nuevas(&nada);
        // 1 entrada, 300 lectura de cache, 24 salida con Opus 5.5:
        // 1×4 + 24×20 + 300×0,2 = 544 µUS$.
        let f = con_implementacion(
            325,
            Some(desglose([1, 0, 300, 24], true)),
            Some(eleccion("claude-opus-5-5", true)),
        );
        let c = de_tarea(&t, &f);
        assert_eq!(c.usd_micro, Some(544));
        assert!(c.exacto && c.completo, "{c:?}");
        assert_eq!(c.fuente, Fuente::Publica);
        assert!(c.avisos.is_empty());
        assert_eq!(c.fases.len(), 1);
        assert_eq!(c.fases[0].fase, "implementacion");

        // Redondeo una vez: 1 entrada + 1 salida a 0,5 µUS$ cada una dan
        // 1 µUS$ (no 1 + 1 = 2 de redondear cada celda).
        let cfg = config_de(
            "m",
            Tarifa {
                salida: 500_000,
                ..solo_entrada(500_000)
            },
        );
        let t = Tarifas::nuevas(&cfg);
        let f = con_implementacion(
            2,
            Some(desglose([1, 0, 0, 1], true)),
            Some(eleccion("m", true)),
        );
        assert_eq!(de_tarea(&t, &f).usd_micro, Some(1));
        // Y 1 token a 0,5 µUS$ redondea hacia arriba.
        let f = con_implementacion(
            1,
            Some(desglose([1, 0, 0, 0], true)),
            Some(eleccion("m", true)),
        );
        assert_eq!(de_tarea(&t, &f).usd_micro, Some(1));
    }

    /// C2: solo el total (0.16) es `estimado` y sin importe; con `combinada`
    /// en la config, con importe pero ya no exacto; un reparto que no suma
    /// el total deja el resto como estimado y una suma mayor lo avisa.
    #[test]
    fn solo_total_es_estimado_sin_importe_y_con_combinada_no_exacto() {
        let nada = SIN_CONFIG;
        let t = Tarifas::nuevas(&nada);
        let f = con_implementacion(1000, None, Some(eleccion("claude-opus-5-5", true)));
        let c = de_tarea(&t, &f);
        assert_eq!(c.usd_micro, None);
        assert!(!c.exacto && !c.completo);
        assert!(c.fases[0].estimado);
        assert_eq!(c.avisos, ["implementacion:tokens-sin-desglose:1000"]);

        let cfg = config_de(
            "claude-opus-5-5",
            Tarifa {
                combinada: Some(3_000_000),
                ..solo_entrada(0)
            },
        );
        let t = Tarifas::nuevas(&cfg);
        let c = de_tarea(&t, &f);
        // 1000 × 3 = 3000 µUS$.
        assert_eq!(c.usd_micro, Some(3000));
        assert!(c.fases[0].estimado && !c.exacto);
        assert_eq!(c.fuente, Fuente::Config);

        // Reparto parcial: 10 de 100 con detalle; 90 de resto a la combinada.
        let f = con_implementacion(
            100,
            Some(desglose([10, 0, 0, 0], true)),
            Some(eleccion("claude-opus-5-5", true)),
        );
        let c = de_tarea(&t, &f);
        assert_eq!((c.usd_micro, c.exacto), (Some(270), false));
        // Reparto mayor que el total: aviso, sin resto, no exacto.
        let nada = SIN_CONFIG;
        let t = Tarifas::nuevas(&nada);
        let f = con_implementacion(
            5,
            Some(desglose([10, 0, 0, 0], true)),
            Some(eleccion("claude-opus-5-5", true)),
        );
        let c = de_tarea(&t, &f);
        assert_eq!((c.usd_micro, c.exacto), (Some(40), false));
        assert_eq!(c.avisos, ["implementacion:desglose-mayor-que-total"]);
    }

    /// C2: alias, `mixto`, sin modelo o sin tarifa dan `None` con su aviso;
    /// un alias en la config valora pero no es exacto; el modelo anotado (no
    /// el usado) no es exacto; escribir cache no es exacto y se avisa; y
    /// `operaciones_git` (bytes) no suma.
    #[test]
    fn sin_tarifa_alias_cache_y_bytes_de_git() {
        let nada = SIN_CONFIG;
        let t = Tarifas::nuevas(&nada);
        let d = Some(desglose([1, 0, 0, 1], true));
        for (m, aviso) in [
            (
                Some(eleccion("sonnet", true)),
                "implementacion:sin-tarifa:sonnet",
            ),
            (Some(eleccion("mixto", true)), "implementacion:modelo-mixto"),
            (
                Some(eleccion("<synthetic>", true)),
                "implementacion:sin-tarifa:<synthetic>",
            ),
            (
                Some(eleccion("claude-opus-5-5[1m]", true)),
                "implementacion:sin-tarifa:claude-opus-5-5[1m]",
            ),
            (None, "implementacion:sin-modelo"),
        ] {
            let c = de_tarea(&t, &con_implementacion(2, d, m));
            assert_eq!((c.usd_micro, c.exacto), (None, false), "{aviso}");
            assert_eq!(c.avisos, [aviso]);
        }

        // Un alias declarado a mano en la config: valor, pero no exacto.
        let cfg = config_de("sonnet", solo_entrada(1_000_000));
        let tc = Tarifas::nuevas(&cfg);
        let c = de_tarea(
            &tc,
            &con_implementacion(
                2,
                Some(desglose([2, 0, 0, 0], true)),
                Some(eleccion("sonnet", true)),
            ),
        );
        assert_eq!((c.usd_micro, c.exacto), (Some(2), false));

        // El modelo anotado en el frontmatter (no el usado) no es exacto.
        let c = de_tarea(
            &t,
            &con_implementacion(2, d, Some(eleccion("claude-opus-5-5", false))),
        );
        assert_eq!((c.usd_micro.is_some(), c.exacto), (true, false));
        // Las filas sin las cuatro celdas no son exactas aunque sumen igual.
        let c = de_tarea(
            &t,
            &con_implementacion(
                2,
                Some(desglose([1, 0, 0, 1], false)),
                Some(eleccion("claude-opus-5-5", true)),
            ),
        );
        assert_eq!((c.usd_micro.is_some(), c.exacto), (true, false));

        // Escritura de cache: tarifa de 5 min (1000 × 5 = 5000 µUS$), no exacto.
        let c = de_tarea(
            &t,
            &con_implementacion(
                1000,
                Some(desglose([0, 1000, 0, 0], true)),
                Some(eleccion("claude-opus-5-5", true)),
            ),
        );
        assert_eq!((c.usd_micro, c.exacto), (Some(5000), false));
        assert_eq!(c.avisos, ["implementacion:cache-escritura-5m-supuesta"]);
        // Sin tarifa de cache en la config, esa fase no se valora.
        let cfg = config_de("m", solo_entrada(1));
        let tc = Tarifas::nuevas(&cfg);
        let c = de_tarea(
            &tc,
            &con_implementacion(
                5,
                Some(desglose([0, 0, 5, 0], true)),
                Some(eleccion("m", true)),
            ),
        );
        assert_eq!(c.usd_micro, None);
        assert_eq!(c.avisos, ["implementacion:sin-tarifa-cache-lectura:m"]);

        // `operaciones_git` son bytes: ni suma ni aparece.
        let mut f = con_implementacion(
            325,
            Some(desglose([1, 0, 300, 24], true)),
            Some(eleccion("claude-opus-5-5", true)),
        );
        f.tokens[4] = Some(9_999_999);
        let c = de_tarea(&t, &f);
        assert_eq!(c.usd_micro, Some(544));
        assert!(c.fases.iter().all(|x| x.fase != "operaciones_git"));
    }

    /// C3: el proyecto es la suma de los importes de las tareas, y cada tarea
    /// la de sus fases, sin recalcular desde los tokens: con 0,5 µUS$ por
    /// token, dos fases de 1 token dan 2 y dos tareas de eso, 4 (juntas
    /// serian 2).
    #[test]
    fn proyecto_es_la_suma_de_tareas_y_tarea_la_de_fases() {
        let cfg = config_de("m", solo_entrada(500_000));
        let t = Tarifas::nuevas(&cfg);
        let tarea = || {
            let mut f = con_implementacion(
                1,
                Some(desglose([1, 0, 0, 0], true)),
                Some(eleccion("m", true)),
            );
            f.tokens[0] = Some(1);
            f.desglose[0] = Some(desglose([1, 0, 0, 0], true));
            f.acierto.eleccion[0] = eleccion("m", true);
            de_tarea(&t, &f)
        };
        let uno = tarea();
        assert_eq!(uno.usd_micro, Some(2));
        let sin_datos = de_tarea(&t, &fila_vacia("p", "TASK-002", "terminada", [None; 5]));
        assert_eq!(
            (sin_datos.usd_micro, sin_datos.exacto, sin_datos.completo),
            (None, false, true)
        );
        let p = de_proyecto(&[uno.clone(), tarea(), sin_datos]);
        assert_eq!(p.usd_micro, Some(4));
        assert!(p.exacto && p.completo);
        assert_eq!(p.fuente, Fuente::Config);
        // Una tarea sin importe deja el proyecto incompleto y no exacto.
        let nada = SIN_CONFIG;
        let tp = Tarifas::nuevas(&nada);
        let sin = de_tarea(&tp, &con_implementacion(9, None, None));
        let p = de_proyecto(&[uno, sin]);
        assert_eq!((p.usd_micro, p.completo, p.exacto), (Some(2), false, false));
        // Con tarifas publicas, la fuente del proyecto es la publica (H4).
        let publica = de_tarea(
            &tp,
            &con_implementacion(
                325,
                Some(desglose([1, 0, 300, 24], true)),
                Some(eleccion("claude-opus-5-5", true)),
            ),
        );
        assert_eq!(publica.fuente, Fuente::Publica);
        assert_eq!(de_proyecto(&[publica]).fuente, Fuente::Publica);
        assert_eq!(de_proyecto(&[]).usd_micro, None);
        assert!(!de_proyecto(&[]).exacto);
    }

    /// H3 (ronda 1): `desglose_por_fase` suma las cuatro celdas por fase y marca
    /// incompleta la fase con alguna fila sin ellas (`finish`, `manual`); una
    /// fila que la 0.16 no leeria no cuenta, y `operaciones_git` tiene su sitio.
    #[test]
    fn desglose_por_fase_marca_incompleta_la_fase_con_filas_sin_celdas() -> Result<(), &'static str>
    {
        let c = Cuerpo::leer(
            "## Coste\n\n| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |\n|---|---|---|---|---|---|---|---|---|---|---|\n\
             | 2026-11-17T10:00:00Z | implementacion | sesion:a | 1 | 2 | 3 | 4 | - | 10 | - | - |\n\
             | 2026-11-17T10:10:00Z | implementacion | sesion:dif:a | 1 | 0 | 0 | 1 | - | 2 | - | - |\n\
             | 2026-11-17T10:20:00Z | revision | finish | - | - | - | - | - | 7 | - | - |\n\
             | 2026-11-17T10:30:00Z | revision | agente:r | 5 | 0 | 0 | 5 | - | 10 | 1 | x |\n\
             | ayer | diseno | sesion:b | 9 | 9 | 9 | 9 | - | 36 | - | - |\n",
        );
        let d = desglose_por_fase(&c);
        let imp = d[1].ok_or("implementacion")?;
        assert_eq!(
            (imp.uso.campos(), imp.filas, imp.completas),
            ([2, 2, 3, 5], 2, true)
        );
        let rev = d[2].ok_or("revision")?;
        assert_eq!(
            (rev.uso.campos(), rev.filas, rev.completas),
            ([5, 0, 0, 5], 2, false)
        );
        assert_eq!((d[0], d[3], d[4]), (None, None, None));
        Ok(())
    }
    /// C2 de punta a punta: de un `tarea.md` con `## Coste` y `## Modelos`,
    /// `fila` lee el reparto y el modelo usado, y el coste sale exacto; las
    /// filas que no se leerian (fecha mala) no cuentan.
    #[test]
    fn de_un_tarea_md_con_coste_y_modelos() -> Result<(), Box<dyn std::error::Error>> {
        let md = md_016(&[]).replace("tokens_implementacion: 1000", "tokens_implementacion: 325")
            + "
## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-11-17T10:20:30Z | implementacion | sesion:s1 | 1 | 0 | 300 | 24 | - | 325 | - | - |
| ayer | implementacion | sesion:s1 | 9 | 9 | 9 | 9 | - | 36 | - | - |

## Modelos

| fuente | modelo |
|---|---|
| sesion:s1 | claude-opus-5-5 |
";
        let f = fila("p", &crate::tarea::leer(&md)?, &[]);
        let d = f.desglose[1].ok_or("desglose")?;
        assert_eq!(
            (d.uso.campos(), d.filas, d.completas),
            ([1, 0, 300, 24], 1, true)
        );
        assert_eq!(f.desglose[0], None);
        let nada = SIN_CONFIG;
        let c = de_tarea(&Tarifas::nuevas(&nada), &f);
        assert_eq!(c.usd_micro, Some(544));
        assert!(c.exacto, "{c:?}");
        Ok(())
    }
}
