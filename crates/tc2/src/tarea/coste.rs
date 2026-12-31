//! `## Coste` de `tarea.md` (TASK-172b): el desglose del coste por fase de
//! la 0.16 (`core/coste-registro.ts`), la misma tabla de 11 columnas que
//! escribe `taskctl registrar-coste`, y la fila que anade `tc2 pausa` con
//! lo medido en la transcripcion de una sesion: fuente `sesion:<id>`, o
//! `sesion:dif:<id>` si ya habia filas suyas (`filasDeVolcado` de
//! `core/coste-automatico.ts`, para una sola fuente).
//!
//! La cifra medida es ACUMULADA (todo lo de la sesion dentro de las
//! ventanas): [`Coste::aplicar_a`] resta lo que ya suman las filas de esa
//! sesion y solo anade la diferencia, con `tokens_<fase>` del frontmatter
//! en el mismo `tarea.md`. Repetir no duplica: sin diferencia no escribe.
//!
//! Como la 0.16, no escribe nada (fallo cerrado) si la sesion ya esta
//! anotada en otra fase, junto a otros ids o sin desglose, si algun campo
//! encoge (otra transcripcion, o recortada) o si el total dejaria de ser un
//! entero seguro para la 0.16 (2^53 - 1). `lecturas` va como `-`: tc2 no
//! cuenta las lecturas (no porta `esComandoBashDeLectura`), y `-` es «sin
//! dato», no 0 (`leerNumero` de la 0.16 lo admite).
//!
//! Puro: no lee ficheros; la medida es de [`crate::transcripcion`].

use super::{Cuerpo, PREFIJO_AGENTE, Tarea};
use crate::metricas::FASES_TOKENS;
use crate::tabla_md::{celda, tabla};

/// Titulo de la seccion del desglose del coste.
const COSTE: &str = "Coste";

/// Cabecera de la tabla (`CABECERA_COSTE` de la 0.16, 11 columnas desde
/// TASK-081) con su separador.
const CABECERA_COSTE: &str = "| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |\n|---|---|---|---|---|---|---|---|---|---|---|\n";

/// Prefijo de la fuente del hilo principal de una sesion (TASK-085 de la
/// 0.16).
const PREFIJO_SESION: &str = "sesion:";

/// Prefijo de un id cuya fila es la diferencia con lo ya anotado
/// (TASK-065 de la 0.16).
const PREFIJO_DIFERENCIA: &str = "dif:";

/// Celda sin dato (no es 0).
const SIN_DATO: &str = "-";

/// Mayor entero que la 0.16 lee de una celda (`Number.isSafeInteger`).
const ENTERO_SEGURO: u64 = (1 << 53) - 1;

/// Fase del coste de `tc2 pausa`: las ventanas de la 0.16 van de cada
/// `start` a la `review` siguiente, asi que lo medido es implementacion.
pub const FASE_PAUSA: &str = FASES_TOKENS[1];

/// Los cuatro campos del `usage` de una transcripcion, sumados.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Uso {
    /// `input_tokens`.
    pub entrada: u64,
    /// `cache_creation_input_tokens`.
    pub cache_escritura: u64,
    /// `cache_read_input_tokens`.
    pub cache_lectura: u64,
    /// `output_tokens`.
    pub salida: u64,
}

impl Uso {
    /// Los cuatro campos en el orden de la tabla.
    pub fn campos(&self) -> [u64; 4] {
        [
            self.entrada,
            self.cache_escritura,
            self.cache_lectura,
            self.salida,
        ]
    }

    /// Lo contrario de [`Uso::campos`].
    pub fn de_campos([entrada, cache_escritura, cache_lectura, salida]: [u64; 4]) -> Self {
        Self {
            entrada,
            cache_escritura,
            cache_lectura,
            salida,
        }
    }

    /// Los tokens procesados: la suma de los cuatro campos.
    pub fn total(&self) -> u64 {
        self.campos().into_iter().fold(0, u64::saturating_add)
    }
}

/// Lo medido de una sesion al parar: la cifra ACUMULADA de su transcripcion
/// en las ventanas, la fase a la que va y la sesion.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Coste {
    /// Id de la sesion de Claude Code ([`crate::transcripcion::sesion_valida`]).
    pub sesion: String,
    /// Fase, una de [`FASES_TOKENS`].
    pub fase: String,
    /// Lo medido, acumulado.
    pub uso: Uso,
}

/// Lo que hizo [`Coste::aplicar_a`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Aplicado {
    /// Fila escrita y `tokens_<fase>` sumado con esta diferencia (0 si no
    /// habia nada nuevo y no se escribio nada).
    Sumado(u64),
    /// No se escribio nada por este motivo (`otra-fase`, `sin-reparto`,
    /// `encoge`, `fuera-de-rango`, `fase-invalida`).
    Omitido(&'static str),
}

/// Una fila de `## Coste` leida ([`Cuerpo::costes`]): las celdas tal cual
/// (vacias sin la columna).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FilaCoste<'a> {
    /// Instante en segundos desde 1970 (UTC); `None` si la fecha no tiene
    /// la forma exacta `AAAA-MM-DDTHH:MM:SSZ`.
    pub fecha: Option<i64>,
    /// La celda `fecha` tal cual.
    pub texto_fecha: &'a str,
    /// `diseno`, `implementacion` o `revision`.
    pub fase: &'a str,
    /// `agente:<id>[,<id>...]`, `sesion:<id>` o `manual`.
    pub fuente: &'a str,
    /// `entrada`, `cache_escritura`, `cache_lectura`, `salida`, `lecturas`
    /// y `total`, en ese orden.
    pub numeros: [&'a str; 6],
    /// Ronda de revision (`-` fuera de la revision o sin dato; F8-6).
    pub ronda: &'a str,
    /// Revisora de la fila de revision (`-` sin dato; F8-6).
    pub revisor: &'a str,
}

impl Cuerpo {
    /// Las filas de `## Coste` en el orden del fichero, por su cabecera
    /// (el unico lector, como [`Cuerpo::transiciones`]). Sin seccion o sin
    /// cabecera y separador, ninguna.
    pub fn costes(&self) -> Vec<FilaCoste<'_>> {
        let texto = self.seccion(COSTE).map_or("", |s| s.texto.as_str());
        tabla(texto)
            .iter()
            .map(|f| {
                let c = |k: &str| celda(f, k).unwrap_or_default();
                FilaCoste {
                    fecha: celda(f, "fecha").and_then(crate::fecha::segundos_de),
                    texto_fecha: c("fecha"),
                    fase: c("fase"),
                    fuente: c("fuente"),
                    numeros: [
                        c("entrada"),
                        c("cache_escritura"),
                        c("cache_lectura"),
                        c("salida"),
                        c("lecturas"),
                        c("total"),
                    ],
                    ronda: c("ronda"),
                    revisor: c("revisor"),
                }
            })
            .collect()
    }
}

/// Una celda numerica como `leerNumero` de la 0.16: `-` es `Some(None)`
/// (sin dato); un entero seguro, `Some(Some(n))`; otra cosa, `None`.
fn numero(c: &str) -> Option<Option<u64>> {
    if c == SIN_DATO {
        return Some(None);
    }
    let ok = !c.is_empty() && c.bytes().all(|b| b.is_ascii_digit());
    ok.then(|| c.parse().ok().filter(|n| *n <= ENTERO_SEGURO))
        .flatten()
        .map(Some)
}

/// Lo que cuenta de una fila valida (la unica lectura de sus cifras, TASK-242
/// y Regla 4D): para restar lo ya anotado, sumar los tokens por revisora y
/// valorar el coste.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cifras<'a> {
    /// Fase de [`FASES_TOKENS`].
    pub fase: &'a str,
    /// `agente:...`, `sesion:...` o `manual`.
    pub fuente: &'a str,
    /// Los cuatro campos del `usage`; `None` si alguno no tiene dato.
    pub desglose: Option<[u64; 4]>,
    /// Celda `total`, con dato.
    pub total: u64,
}

impl<'a> FilaCoste<'a> {
    /// La celda `total` tal cual.
    pub fn total(&self) -> &'a str {
        self.numeros[5]
    }

    /// Si la celda `total` es un entero que la 0.16 lee (`numero`).
    pub fn total_entero(&self) -> bool {
        matches!(numero(self.total()), Some(Some(_)))
    }

    /// La fila si la leeria `leerCostes` de la 0.16: fecha de instante o
    /// de dia, una fase de [`FASES_TOKENS`], fuente, numeros validos y
    /// `total` con dato. Si no, `None` (no cuenta).
    pub fn cifras(&self) -> Option<Cifras<'a>> {
        let dia =
            self.texto_fecha.len() == 10 && crate::fecha::ms_de_iso(self.texto_fecha).is_some();
        if (self.fecha.is_none() && !dia)
            || !FASES_TOKENS.contains(&self.fase)
            || self.fuente.is_empty()
        {
            return None;
        }
        let mut n = [None; 6];
        for (v, c) in n.iter_mut().zip(self.numeros) {
            *v = numero(c)?;
        }
        let [e, cw, cr, s, _, total] = n;
        let desglose = e
            .zip(cw)
            .zip(cr)
            .zip(s)
            .map(|(((e, cw), cr), s)| [e, cw, cr, s]);
        Some(Cifras {
            fase: self.fase,
            fuente: self.fuente,
            desglose,
            total: total?,
        })
    }
}

/// Los ids de una fuente `sesion:a,dif:b`, con si son diferencia; vacio si
/// no es de sesion (`idsDeFuente` de la 0.16, para el prefijo `sesion:`).
pub(super) fn ids_de_sesion(fuente: &str) -> Vec<(&str, bool)> {
    let Some(resto) = fuente.strip_prefix(PREFIJO_SESION) else {
        return Vec::new();
    };
    resto
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| match s.strip_prefix(PREFIJO_DIFERENCIA) {
            Some(id) => (id, true),
            None => (s, false),
        })
        .collect()
}

/// `tokens_<fase>` de `t`, por la posicion de `fase` en [`FASES_TOKENS`].
fn tokens_de<'t>(t: &'t mut Tarea, fase: &str) -> Option<&'t mut Option<u64>> {
    match FASES_TOKENS.iter().position(|f| *f == fase)? {
        0 => Some(&mut t.tokens_diseno),
        1 => Some(&mut t.tokens_implementacion),
        2 => Some(&mut t.tokens_revision),
        3 => Some(&mut t.tokens_verificacion),
        4 => Some(&mut t.tokens_operaciones_git),
        _ => None,
    }
}

/// Suma `bytes` de salida de operaciones Git al campo
/// `tokens_operaciones_git` (F8-2 / D3a cifra 2). No usa la transcripcion.
pub fn anotar_operaciones_git(t: &mut Tarea, bytes: u64) {
    let slot = t.tokens_operaciones_git.get_or_insert(0);
    *slot = slot.saturating_add(bytes);
}

impl Coste {
    /// Anade a `cuerpo` la fila de lo que crecio la sesion desde lo ya
    /// anotado (con fecha `fecha`, `AAAA-MM-DDTHH:MM:SSZ`) y lo suma a
    /// `tokens_<fase>` de `t`, todo o nada (ver la cabecera del modulo).
    pub fn aplicar_a(&self, t: &mut Tarea, cuerpo: &mut Cuerpo, fecha: &str) -> Aplicado {
        if !FASES_TOKENS.contains(&self.fase.as_str()) {
            return Aplicado::Omitido("fase-invalida");
        }
        let filas = cuerpo.costes();
        let suyas: Vec<Cifras<'_>> = filas
            .iter()
            .filter_map(FilaCoste::cifras)
            .filter(|a| {
                ids_de_sesion(a.fuente)
                    .iter()
                    .any(|(id, _)| *id == self.sesion)
            })
            .collect();
        if suyas.iter().any(|a| a.fase != self.fase) {
            return Aplicado::Omitido("otra-fase");
        }
        let mut anotado = [0u64; 4];
        let mut anotado_total = 0u64;
        for a in &suyas {
            let Some(d) = a.desglose.filter(|_| ids_de_sesion(a.fuente).len() == 1) else {
                return Aplicado::Omitido("sin-reparto");
            };
            for (x, y) in anotado.iter_mut().zip(d) {
                *x = x.saturating_add(y);
            }
            anotado_total = anotado_total.saturating_add(a.total);
        }
        let medido = self.uso.campos();
        let mut delta = [0u64; 4];
        for ((d, m), a) in delta.iter_mut().zip(medido).zip(anotado) {
            let Some(x) = m.checked_sub(a) else {
                return Aplicado::Omitido("encoge");
            };
            *d = x;
        }
        let Some(total) = self.uso.total().checked_sub(anotado_total) else {
            return Aplicado::Omitido("encoge");
        };
        if total == 0 {
            return Aplicado::Sumado(0);
        }
        let Some(campo) = tokens_de(t, &self.fase) else {
            return Aplicado::Omitido("fase-invalida");
        };
        let Some(nuevo) = campo
            .unwrap_or(0)
            .checked_add(total)
            .filter(|n| *n <= ENTERO_SEGURO)
        else {
            return Aplicado::Omitido("fuera-de-rango");
        };
        *campo = Some(nuevo);
        let dif = if suyas.is_empty() {
            ""
        } else {
            PREFIJO_DIFERENCIA
        };
        let fuente = format!("{PREFIJO_SESION}{dif}{}", self.sesion);
        let fila = fila_de_coste(fecha, &self.fase, &fuente, Some(delta), total);
        cuerpo.anadir_fila(COSTE, CABECERA_COSTE, &fila);
        Aplicado::Sumado(total)
    }
}

/// Fuente de las filas de `## Coste` que escribe `tc2 finish --tokens`.
const FUENTE_FINISH: &str = "finish";

/// Una fila de `## Coste` (11 columnas, con salto de linea): `desglose` son
/// los cuatro campos del `usage` (`None`, sin dato) y `total` los tokens.
/// La comparten [`Coste::aplicar_a`] y [`anotar_tokens_de_finish`].
fn fila_de_coste(
    fecha: &str,
    fase: &str,
    fuente: &str,
    desglose: Option<[u64; 4]>,
    total: u64,
) -> String {
    let [e, cw, cr, s] = match desglose {
        Some(d) => d.map(|n| n.to_string()),
        None => [(); 4].map(|()| SIN_DATO.to_owned()),
    };
    format!(
        "| {fecha} | {fase} | {fuente} | {e} | {cw} | {cr} | {s} | {SIN_DATO} | {total} | {SIN_DATO} | {SIN_DATO} |\n"
    )
}

/// `tc2 finish --tokens` (TASK-233): suma los tokens de cada fase de `fases`
/// a `tokens_<fase>` de `t` y anade a `cuerpo` una fila `finish` por fase
/// (sin desglose), todo o nada: si alguna suma pasa del entero seguro de la
/// 0.16 o la fase no es de tokens, `Err` con el motivo y nada escrito.
pub fn anotar_tokens_de_finish(
    t: &mut Tarea,
    cuerpo: &mut Cuerpo,
    fecha: &str,
    fases: &[(&str, u64)],
) -> Result<(), &'static str> {
    let filas: Vec<Fila<'_>> = fases
        .iter()
        .map(|(fase, n)| (*fase, FUENTE_FINISH.to_owned(), None, *n))
        .collect();
    anotar_filas(t, cuerpo, fecha, &filas)
}

/// Una fila para [`anotar_filas`]: fase, fuente, desglose y total.
type Fila<'a> = (&'a str, String, Option<[u64; 4]>, u64);

/// Anade a `cuerpo` una fila de `## Coste` por cada una de `filas` y suma
/// sus totales a `tokens_<fase>` de `t`, todo o nada: las filas de una
/// misma fase se suman antes de mirar el rango (TASK-262), y si alguna
/// suma pasa del entero seguro de la 0.16 o la fase no es de tokens, `Err`
/// con el motivo y nada escrito. La comparten `finish --tokens` y los
/// subagentes de `finish` ([`anotar_agentes`]).
fn anotar_filas(
    t: &mut Tarea,
    cuerpo: &mut Cuerpo,
    fecha: &str,
    filas: &[Fila<'_>],
) -> Result<(), &'static str> {
    let mut sumas: Vec<(&str, u64)> = Vec::new();
    for (fase, _, _, n) in filas {
        let actual = tokens_de(t, fase).ok_or("fase-invalida")?.unwrap_or(0);
        let i = match sumas.iter().position(|(f, _)| f == fase) {
            Some(i) => i,
            None => {
                sumas.push((fase, actual));
                sumas.len() - 1
            }
        };
        sumas[i].1 = sumas[i]
            .1
            .checked_add(*n)
            .filter(|s| *s <= ENTERO_SEGURO)
            .ok_or("fuera-de-rango")?;
    }
    for (fase, suma) in sumas {
        if let Some(campo) = tokens_de(t, fase) {
            *campo = Some(suma);
        }
    }
    for (fase, fuente, desglose, n) in filas {
        let fila = fila_de_coste(fecha, fase, fuente, *desglose, *n);
        cuerpo.anadir_fila(COSTE, CABECERA_COSTE, &fila);
    }
    Ok(())
}

/// Los subagentes de la tarea que lee `finish` (TASK-262,
/// [`crate::transcripcion::agentes_de_tarea`]): una fila `agente:<id>` con
/// su desglose en la fase en que arranco, la suma a `tokens_<fase>` y su
/// modelo en `## Modelos`, todo o nada ([`anotar_filas`]). Un `agente:<id>`
/// ya en `## Coste` (o repetido) se salta: repetir no duplica. Devuelve
/// cuantos anoto.
pub fn anotar_agentes(
    t: &mut Tarea,
    cuerpo: &mut Cuerpo,
    fecha: &str,
    agentes: &[crate::transcripcion::Agente],
) -> Result<usize, &'static str> {
    let mut vistas = cuerpo.fuentes_de_coste();
    let mut filas: Vec<Fila<'_>> = Vec::new();
    let mut modelos = std::collections::BTreeMap::new();
    for a in agentes {
        let fuente = format!("{PREFIJO_AGENTE}{}", a.id);
        if vistas.contains(&fuente) {
            continue;
        }
        vistas.push(fuente.clone());
        if let Some(m) = &a.modelo {
            modelos.insert(fuente.clone(), m.clone());
        }
        filas.push((a.fase, fuente, Some(a.uso.campos()), a.uso.total()));
    }
    anotar_filas(t, cuerpo, fecha, &filas)?;
    cuerpo.anadir_modelos(&modelos);
    Ok(filas.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    const FECHA: &str = "2026-11-17T10:20:30Z";

    fn tarea() -> Tarea {
        Tarea::nueva("TASK-001", "Uno", "2026-11-01")
    }

    fn coste(sesion: &str, uso: [u64; 4]) -> Coste {
        Coste {
            sesion: sesion.to_owned(),
            fase: FASE_PAUSA.to_owned(),
            uso: Uso::de_campos(uso),
        }
    }

    /// F8-2: los bytes de CLI no pasan por la transcripcion.
    #[test]
    fn anotar_operaciones_git_suma_bytes() {
        let mut t = Tarea::nueva("TASK-001", "x", "2026-12-05");
        anotar_operaciones_git(&mut t, 100);
        anotar_operaciones_git(&mut t, 50);
        assert_eq!(t.tokens_operaciones_git, Some(150));
        assert_eq!(t.tokens_implementacion, None);
    }

    /// C1: la primera vez, una fila `sesion:<id>` de 11 columnas al final
    /// del cuerpo (seccion nueva) y `tokens_implementacion` con su total,
    /// en el mismo `tarea.md`.
    #[test]
    fn primera_fila_y_tokens_de_la_fase() {
        let mut t = tarea();
        t.tokens_implementacion = Some(5);
        let mut c = Cuerpo::plantilla();
        let r = coste("s-1", [1, 20, 300, 4]).aplicar_a(&mut t, &mut c, FECHA);
        assert_eq!(r, Aplicado::Sumado(325));
        assert_eq!(t.tokens_implementacion, Some(330));
        let fila = format!(
            "| {FECHA} | implementacion | sesion:s-1 | 1 | 20 | 300 | 4 | - | 325 | - | - |\n"
        );
        assert!(
            c.escribir()
                .ends_with(&format!("\n\n## Coste\n\n{CABECERA_COSTE}{fila}")),
            "{}",
            c.escribir()
        );
        let filas = c.costes();
        assert_eq!(filas.len(), 1);
        assert_eq!(filas[0].fuente, "sesion:s-1");
        assert_eq!(filas[0].numeros, ["1", "20", "300", "4", "-", "325"]);
        assert_eq!(filas[0].fecha, crate::fecha::segundos_de(FECHA));
        assert_eq!((filas[0].ronda, filas[0].revisor), ("-", "-"));
    }

    /// TASK-233 C1: `fila_de_coste` da la fila de 11 columnas de siempre (con
    /// y sin desglose) y `anotar_tokens_de_finish` escribe una fila `finish`
    /// por fase, que `costes()` lee con su total, y suma a `tokens_<fase>`;
    /// una suma fuera de rango no escribe nada (todo o nada).
    #[test]
    fn tokens_de_finish_filas_y_todo_o_nada() {
        assert_eq!(
            fila_de_coste(FECHA, "diseno", "sesion:s", Some([1, 2, 3, 4]), 10),
            format!("| {FECHA} | diseno | sesion:s | 1 | 2 | 3 | 4 | - | 10 | - | - |\n")
        );
        let mut t = tarea();
        t.tokens_diseno = Some(5);
        let mut c = Cuerpo::plantilla();
        let fases = [("diseno", 1000), ("revision", 300)];
        assert_eq!(
            anotar_tokens_de_finish(&mut t, &mut c, FECHA, &fases),
            Ok(())
        );
        assert_eq!(
            (t.tokens_diseno, t.tokens_revision),
            (Some(1005), Some(300))
        );
        let filas = c.costes();
        assert_eq!(filas.len(), 2);
        assert_eq!((filas[0].fase, filas[0].fuente), ("diseno", "finish"));
        assert_eq!(filas[0].numeros, ["-", "-", "-", "-", "-", "1000"]);
        assert_eq!(filas[1].fase, "revision");
        assert_eq!(filas[1].numeros.last(), Some(&"300"));

        let antes = c.escribir();
        let mal = [("diseno", 1), ("revision", ENTERO_SEGURO)];
        assert_eq!(
            anotar_tokens_de_finish(&mut t, &mut c, FECHA, &mal),
            Err("fuera-de-rango")
        );
        assert_eq!(
            (t.tokens_diseno, t.tokens_revision),
            (Some(1005), Some(300))
        );
        assert_eq!(c.escribir(), antes);
    }

    /// TASK-089a: `costes()` da la ronda y la revisora de cada fila, con
    /// una tabla como la que deja `taskctl registrar-coste --fase revision`.
    #[test]
    fn costes_da_ronda_y_revisora() {
        let c = Cuerpo::leer(&format!(
            "## Coste

{CABECERA_COSTE}             | 2026-12-08T19:56:22Z | diseno | agente:a1 | 36 | 64366 | 815155 | 17420 | 29 | 896977 | - | - |
             | 2026-12-08T20:46:27Z | revision | agente:ae | 20 | 99214 | 773933 | 7387 | 1 | 880554 | 1 | rust-wasm-reviewer |
             | 2026-12-08T21:10:00Z | revision | agente:a0 | 20 | 9 | 7 | 3 | 1 | 39 | 2 | code-quality-reviewer |
"
        ));
        let v: Vec<(&str, &str, &str)> = c
            .costes()
            .iter()
            .map(|f| (f.fase, f.ronda, f.revisor))
            .collect();
        assert_eq!(
            v,
            [
                ("diseno", "-", "-"),
                ("revision", "1", "rust-wasm-reviewer"),
                ("revision", "2", "code-quality-reviewer")
            ]
        );
    }

    /// C2: la misma cifra otra vez no escribe nada (ni toca los tokens); una
    /// mayor anade solo la diferencia como `sesion:dif:<id>`; otra sesion es
    /// otra fila entera.
    #[test]
    fn repetir_resta_lo_ya_anotado() {
        let mut t = tarea();
        let mut c = Cuerpo::plantilla();
        let medido = coste("s-1", [1, 20, 300, 4]);
        assert_eq!(
            medido.aplicar_a(&mut t, &mut c, FECHA),
            Aplicado::Sumado(325)
        );
        let (t1, c1) = (t.clone(), c.clone());
        assert_eq!(medido.aplicar_a(&mut t, &mut c, FECHA), Aplicado::Sumado(0));
        assert_eq!((&t, &c), (&t1, &c1));
        let mas = coste("s-1", [2, 20, 310, 6]);
        assert_eq!(mas.aplicar_a(&mut t, &mut c, FECHA), Aplicado::Sumado(13));
        assert_eq!(t.tokens_implementacion, Some(338));
        assert!(
            c.escribir().ends_with(&format!(
                "| {FECHA} | implementacion | sesion:dif:s-1 | 1 | 0 | 10 | 2 | - | 13 | - | - |\n"
            )),
            "{}",
            c.escribir()
        );
        assert_eq!(mas.aplicar_a(&mut t, &mut c, FECHA), Aplicado::Sumado(0));
        let otra = coste("s-2", [0, 0, 7, 0]);
        assert_eq!(otra.aplicar_a(&mut t, &mut c, FECHA), Aplicado::Sumado(7));
        assert_eq!(t.tokens_implementacion, Some(345));
        assert_eq!(c.costes().len(), 3);
    }

    /// Los fallos cerrados de la 0.16: anotada en otra fase, junto a otros
    /// ids o sin desglose, un campo que encoge, un total fuera de rango o una
    /// fase que no existe. Nada cambia.
    #[test]
    fn fallos_cerrados_sin_tocar_nada() {
        let cabecera = format!("## Coste\n\n{CABECERA_COSTE}");
        for (filas, medido, motivo) in [
            (
                "| 2026-11-01T00:00:00Z | diseno | sesion:s-1 | 1 | 1 | 1 | 1 | - | 4 | - | - |\n",
                [9, 9, 9, 9],
                "otra-fase",
            ),
            (
                "| 2026-11-01T00:00:00Z | implementacion | sesion:s-1,s-9 | 1 | 1 | 1 | 1 | - | 4 | - | - |\n",
                [9, 9, 9, 9],
                "sin-reparto",
            ),
            (
                "| 2026-11-01 | implementacion | sesion:s-1 | - | - | - | - | - | 4 | - | - |\n",
                [9, 9, 9, 9],
                "sin-reparto",
            ),
            (
                "| 2026-11-01T00:00:00Z | implementacion | sesion:s-1 | 1 | 5 | 1 | 1 | - | 8 | - | - |\n",
                [9, 4, 9, 9],
                "encoge",
            ),
            ("", [ENTERO_SEGURO, 1, 0, 0], "fuera-de-rango"),
        ] {
            let mut t = tarea();
            let mut c = Cuerpo::leer(&format!("{cabecera}{filas}"));
            let antes = (t.clone(), c.clone());
            let r = coste("s-1", medido).aplicar_a(&mut t, &mut c, FECHA);
            assert_eq!(r, Aplicado::Omitido(motivo), "{filas}");
            assert_eq!((t, c), antes, "{filas}");
        }
        let mut malo = coste("s-1", [1, 1, 1, 1]);
        malo.fase = "plan".to_owned();
        let (mut t, mut c) = (tarea(), Cuerpo::plantilla());
        assert_eq!(
            malo.aplicar_a(&mut t, &mut c, FECHA),
            Aplicado::Omitido("fase-invalida")
        );
        assert_eq!(c, Cuerpo::plantilla());
    }

    /// Las filas que la 0.16 no leeria no cuentan para restar (fecha,
    /// fase o numeros que no valen); las de otra fuente con el mismo id
    /// tampoco (`agente:s-1`, `manual`).
    #[test]
    fn solo_restan_las_filas_validas_de_la_sesion() {
        let filas = "| x | implementacion | sesion:s-1 | 1 | 1 | 1 | 1 | - | 4 | - | - |\n\
                     | 2026-11-01T00:00:00Z | plan | sesion:s-1 | 1 | 1 | 1 | 1 | - | 4 | - | - |\n\
                     | 2026-11-01T00:00:00Z | implementacion | sesion:s-1 | 1 | a | 1 | 1 | - | 4 | - | - |\n\
                     | 2026-11-01T00:00:00Z | implementacion | agente:s-1 | 1 | 1 | 1 | 1 | - | 4 | - | - |\n\
                     | 2026-11-01T00:00:00Z | implementacion | manual | - | - | - | - | - | 4 | - | - |\n";
        let mut c = Cuerpo::leer(&format!("## Coste\n\n{CABECERA_COSTE}{filas}"));
        let mut t = tarea();
        let r = coste("s-1", [1, 1, 1, 1]).aplicar_a(&mut t, &mut c, FECHA);
        assert_eq!(r, Aplicado::Sumado(4));
        assert!(
            c.escribir().ends_with(&format!(
                "| {FECHA} | implementacion | sesion:s-1 | 1 | 1 | 1 | 1 | - | 4 | - | - |\n"
            )),
            "{}",
            c.escribir()
        );
    }

    /// TASK-242: `cifras` es la lectura unica de una fila (Regla 4D): solo la
    /// fila que la 0.16 leeria da cifras, con o sin las cuatro celdas, y de
    /// ella viven `tokens_por_revisora` y el estimador (`total_entero`).
    #[test]
    fn cifras_es_la_lectura_unica_de_una_fila() {
        let c = Cuerpo::leer(&format!(
            "## Coste\n\n{CABECERA_COSTE}\
             | 2026-11-01T00:00:00Z | revision | agente:a | 1 | 2 | 3 | 4 | - | 10 | 1 | r |\n\
             | ayer | revision | agente:a | 1 | 2 | 3 | 4 | - | 10 | 1 | r |\n\
             | 2026-11-01 | diseno | finish | - | - | - | - | - | 7 | - | - |\n\
             | 2026-11-01T00:00:00Z | revision | agente:a | 1 | 2 | 3 | 4 | - | - | 1 | r |\n"
        ));
        let filas = c.costes();
        let v: Vec<_> = filas
            .iter()
            .map(|f| f.cifras().map(|c| (c.desglose, c.total)))
            .collect();
        assert_eq!(
            v,
            [Some((Some([1, 2, 3, 4]), 10)), None, Some((None, 7)), None]
        );
        let enteros: Vec<bool> = filas.iter().map(FilaCoste::total_entero).collect();
        assert_eq!(enteros, [true, true, true, false]);
        // Las revisoras suman solo las filas que se leen.
        let m = crate::metricas::acierto::tokens_por_revisora(&c);
        assert_eq!(m.get("r"), Some(&10));
    }

    #[test]
    fn celdas_numericas_como_la_016() {
        assert_eq!(numero("-"), Some(None));
        assert_eq!(numero("0"), Some(Some(0)));
        assert_eq!(
            numero(&ENTERO_SEGURO.to_string()),
            Some(Some(ENTERO_SEGURO))
        );
        for malo in ["", "+1", "1.5", "-1", &(ENTERO_SEGURO + 1).to_string()] {
            assert_eq!(numero(malo), None, "{malo}");
        }
        assert_eq!(
            ids_de_sesion("sesion: a ,dif:b,,"),
            [("a", false), ("b", true)]
        );
        assert!(ids_de_sesion("agente:a").is_empty());
    }
}
