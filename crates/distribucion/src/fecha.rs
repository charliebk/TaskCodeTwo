//! Fechas UTC sin dependencias (A8-03, 4D-53): el reloj en segundos desde
//! 1970, el instante `AAAA-MM-DDTHH:MM:SSZ` y la fecha civil del algoritmo de
//! Howard Hinnant, una sola vez para `tc2` (que las reexporta en
//! `tc2::fecha`) y `xtask`.

/// Segundos desde 1970 (0 si el reloj esta antes, que deja cualquier cache
/// por caducada o del futuro). Es la unica lectura del reloj (4D-51).
pub fn ahora() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// Instante UTC `AAAA-MM-DDTHH:MM:SSZ` de unos segundos desde 1970, con la
/// fecha de [`fecha_de_dias`].
pub fn instante(segundos: u64) -> String {
    let dias = i64::try_from(segundos / 86_400).unwrap_or(0);
    let resto = segundos % 86_400;
    format!(
        "{}T{:02}:{:02}:{:02}Z",
        fecha_de_dias(dias),
        resto / 3600,
        resto % 3600 / 60,
        resto % 60
    )
}

/// Fecha civil `AAAA-MM-DD` de un numero de dias desde 1970-01-01
/// (algoritmo de Howard Hinnant, `civil_from_days`).
pub fn fecha_de_dias(dias: i64) -> String {
    let z = dias + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let a = yoe + era * 400 + i64::from(m <= 2);
    format!("{a:04}-{m:02}-{d:02}")
}

/// Dias desde 1970-01-01 de una fecha civil, la inversa de [`fecha_de_dias`]
/// (algoritmo de Howard Hinnant, `days_from_civil`).
pub fn dias_desde_epoca(anio: i64, mes: i64, dia: i64) -> i64 {
    let y = if mes <= 2 { anio - 1 } else { anio };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (mes + 9) % 12;
    let doy = (153 * mp + 2) / 5 + dia - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Dias del mes `mes` (1-12) del ano `anio` (gregoriano proleptico).
pub fn dias_del_mes(anio: i64, mes: i64) -> i64 {
    match mes {
        2 if anio % 4 == 0 && (anio % 100 != 0 || anio % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Los asserts de fechas que estaban en `alta` y en `toma`, juntos.
    #[test]
    fn fechas_civiles() {
        assert_eq!(fecha_de_dias(0), "1970-01-01");
        assert_eq!(fecha_de_dias(11_016), "2000-02-29");
        assert_eq!(fecha_de_dias(20_772), "2026-11-15");
        assert_eq!(fecha_de_dias(-1), "1969-12-31");
        // Antes del 0000-03-01 la era es negativa: exige `div_euclid`.
        assert_eq!(fecha_de_dias(-719_469), "0000-02-29");
    }

    /// 4D-52: `dias_desde_epoca` deshace `fecha_de_dias`, tambien en los 29
    /// de febrero y antes de 1970.
    #[test]
    fn dias_desde_epoca_es_la_inversa_de_fecha_de_dias() {
        for (dias, a, m, d) in [
            (-1, 1969, 12, 31),
            (0, 1970, 1, 1),
            (11_016, 2000, 2, 29),
            (19_782, 2024, 2, 29),
            (20_772, 2026, 11, 15),
        ] {
            assert_eq!(dias_desde_epoca(a, m, d), dias, "{a}-{m}-{d}");
            assert_eq!(fecha_de_dias(dias), format!("{a:04}-{m:02}-{d:02}"));
        }
        assert_eq!(dias_del_mes(2024, 2), 29);
        assert_eq!(dias_del_mes(1900, 2), 28);
        assert_eq!(dias_del_mes(2000, 2), 29);
    }

    /// 4D-51: el reloj da un instante posterior al 2026-11-15 (cuando se
    /// escribio) y anterior al 2100.
    #[test]
    fn ahora_es_reciente() {
        let s = ahora();
        assert!(s > 20_772 * 86_400, "{s}");
        assert!(s < 4_102_444_800, "{s}");
    }

    #[test]
    fn instante_en_utc() {
        assert_eq!(instante(0), "1970-01-01T00:00:00Z");
        assert_eq!(instante(86_399), "1970-01-01T23:59:59Z");
        assert_eq!(instante(951_868_799), "2000-02-29T23:59:59Z");
        assert_eq!(instante(1_794_910_830), "2026-11-17T10:20:30Z");
        assert_eq!(instante(1_794_931_452), "2026-11-17T16:04:12Z");
    }
}
