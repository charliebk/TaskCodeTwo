//! Fechas UTC sin dependencias (A8-03): el instante `AAAA-MM-DDTHH:MM:SSZ`
//! de las transiciones, la marca de sincronizacion y la estimacion (F3-5b,
//! D6a), y la fecha civil del algoritmo de Howard Hinnant, una sola vez.
//!
//! El calculo y el reloj viven en `distribucion::fecha` (4D-53, 4D-51), que
//! tambien usa `xtask`; aqui se reexportan para que `tc2` siga llamando a
//! `crate::fecha`.

pub use distribucion::fecha::{ahora, instante};
use distribucion::fecha::{dias_del_mes, dias_desde_epoca};

/// Fecha de hoy en UTC, `AAAA-MM-DD`.
pub(crate) fn hoy() -> String {
    instante(ahora()).get(..10).unwrap_or_default().to_owned()
}

/// Segundos desde 1970 de `AAAA-MM-DDTHH:MM:SSZ` exacto (la fecha que
/// escriben [`instante`] y la 0.16, de la que es la inversa); cualquier otra
/// forma, `None` (fila ilegible, como `fecha()` de la PoC de F1-17).
pub fn segundos_de(fecha: &str) -> Option<i64> {
    let b = fecha.as_bytes();
    let forma = b.len() == 20
        && b.iter().enumerate().all(|(i, c)| match i {
            4 | 7 => *c == b'-',
            10 => *c == b'T',
            13 | 16 => *c == b':',
            19 => *c == b'Z',
            _ => c.is_ascii_digit(),
        });
    if !forma {
        return None;
    }
    ms_de_iso(fecha).map(|ms| ms.div_euclid(1000))
}

/// Milisegundos desde la epoca de un texto ISO 8601 / RFC 3339
/// (`AAAA-MM-DD`, opcionalmente `THH:MM[:SS[.fff]]` y `Z` o `+HH:MM`);
/// `None` si no tiene esa forma o algun campo esta fuera de rango.
pub(crate) fn ms_de_iso(s: &str) -> Option<i64> {
    let num = |x: &str| -> Option<i64> {
        (!x.is_empty() && x.bytes().all(|b| b.is_ascii_digit()))
            .then(|| x.parse().ok())
            .flatten()
    };
    let (fecha, resto) = s.split_at_checked(10)?;
    let mut f = fecha.split('-');
    let (anio, mes, dia) = (num(f.next()?)?, num(f.next()?)?, num(f.next()?)?);
    if f.next().is_some()
        || !(1..=12).contains(&mes)
        || !(1..=dias_del_mes(anio, mes)).contains(&dia)
    {
        return None;
    }
    let mut ms = dias_desde_epoca(anio, mes, dia) * 86_400_000;
    if resto.is_empty() {
        return Some(ms);
    }
    let resto = resto.strip_prefix(['T', 't', ' '])?;
    // Zona: `Z`, `+HH:MM` o `-HH:MM` al final.
    let (hora, zona) = match resto.find(['Z', 'z', '+', '-']) {
        Some(i) => resto.split_at(i),
        None => (resto, ""),
    };
    let desfase = match zona {
        "" | "Z" | "z" => 0,
        z => {
            let signo = if z.starts_with('-') { -1 } else { 1 };
            let (h, m) = z.get(1..)?.split_once(':')?;
            let (h, m) = (num(h)?, num(m)?);
            if h > 23 || m > 59 {
                return None;
            }
            signo * (h * 60 + m) * 60_000
        }
    };
    let (hms, frac) = hora.split_once('.').unwrap_or((hora, ""));
    let mut p = hms.split(':');
    let h = num(p.next()?)?;
    let mi = num(p.next()?)?;
    let se = p.next().map_or(Some(0), num)?;
    // Sin segundo intercalar (como `strptime` de la PoC de F1-17).
    if p.next().is_some() || h > 23 || mi > 59 || se > 59 {
        return None;
    }
    let fr = if frac.is_empty() {
        0
    } else {
        if !frac.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        // Los tres primeros digitos son milisegundos.
        let mut d: String = frac.chars().take(3).collect();
        while d.len() < 3 {
            d.push('0');
        }
        num(&d)?
    };
    ms += ((h * 60 + mi) * 60 + se) * 1000 + fr - desfase;
    Some(ms)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Venia de `estimacion::real` (`fechas_exactas`).
    #[test]
    fn segundos_de_solo_la_forma_exacta() {
        assert_eq!(segundos_de("2026-11-17T10:00:00Z"), Some(1_794_909_600));
        for malo in [
            "2026-11-17",
            "2026-11-17T10:00:00",
            "2026-11-17 10:00:00Z",
            "2026-11-17T10:00:00+00:00",
            "2026-13-17T10:00:00Z",
            "x",
        ] {
            assert_eq!(segundos_de(malo), None, "{malo}");
        }
    }

    /// Dias que no existen en su mes y segundo 60 (H2 de TASK-083, ronda
    /// 1): ninguna fecha, como `strptime`. Venian de `inventario` (4D-52).
    #[test]
    fn ms_de_iso_aplica_el_desfase_horario() {
        // MEN-3 de TASK-161: +02:00 va dos horas por delante de UTC y
        // -02:00 dos por detras.
        let utc = |t: &str| ms_de_iso(t).unwrap_or_default();
        assert_eq!(
            utc("2026-01-01T10:00:00+02:00"),
            utc("2026-01-01T08:00:00Z")
        );
        assert_eq!(
            utc("2026-01-01T10:00:00-02:00"),
            utc("2026-01-01T12:00:00Z")
        );
        assert_ne!(utc("2026-01-01T08:00:00Z"), 0);
    }

    #[test]
    fn ms_de_iso_rechaza_lo_que_no_es_fecha() {
        for malo in [
            "2026-02-29T10:00:00Z",
            "2026-02-31T10:00:00Z",
            "2026-04-31T10:00:00Z",
            "2026-06-31",
            "2026-09-31",
            "2026-11-31",
            "1900-02-29",
            "2026-01-01T10:00:60Z",
            "2026-01-32",
            "2026-01-00",
        ] {
            assert_eq!(ms_de_iso(malo), None, "{malo}");
        }
        for bueno in [
            "2024-02-29T10:00:00Z",
            "2000-02-29",
            "2026-02-28T23:59:59Z",
            "2026-04-30",
            "2026-12-31T00:00:00Z",
            "2026-01-31",
        ] {
            assert!(ms_de_iso(bueno).is_some(), "{bueno}");
        }
        assert_eq!(
            ms_de_iso("2024-02-29"),
            ms_de_iso("2024-03-01").map(|x| x - 86_400_000)
        );
    }
}
