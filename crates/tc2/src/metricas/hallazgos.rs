//! Hallazgos y «a la primera» para metricas (F8-1, TASK-058b): parsers puros
//! sobre informes Markdown de la 0.16 y JSON `revision-ia` de la 2.0, con las
//! reglas de `resumirHallazgos` / `veredictoDeRonda` de taskctl 0.16.

use std::collections::BTreeMap;

use crate::hallazgos::{Clase, Dictamen, InformeTarea, Severidad};
use crate::tabla_md::celdas;

/// CRITICO, IMPORTANTE, MENOR, desconocida (indice en [`ResumenHallazgos::por_severidad`]).
pub const SEVERIDADES: [&str; 4] = ["CRITICO", "IMPORTANTE", "MENOR", "desconocida"];

/// Lo que dijo un informe de revision de la 0.16 ya leido.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Informe016<'a> {
    /// Nombre del fichero en `revision/`.
    pub fichero: &'a str,
    pub ronda: u32,
    /// Sufijo de `informe-revision-N-<revisor>.md`; vacio sin fragmentar.
    pub revisor: &'a str,
    pub texto: &'a str,
}

/// Veredicto de un informe o de una ronda (fail-closed como taskctl).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VeredictoInforme {
    SinLinea,
    Pendiente,
    CambiosSolicitados,
    Aprobada,
    Desconocido,
}

/// Hallazgos de una tarea: una vez por (revisor, id); `por_severidad` es
/// `None` si falta tabla en algun informe (sin dato, no cero).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ResumenHallazgos {
    pub por_severidad: Option<[u32; 4]>,
    /// Alguno de los informes leidos no tenia tabla bajo `## Hallazgos`.
    pub sin_tabla: bool,
}

/// Una fila de hallazgo leida de la tabla 0.16.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HallazgoLeido {
    pub id: String,
    pub severidad: Option<usize>,
    /// Columna `Clase` (F1-15 decision 12); `None` sin columna o con un
    /// valor fuera de la lista cerrada.
    pub clase: Option<Clase>,
}

/// Un hallazgo de una tarea contado una vez por `(revisora, id)` (F8-6):
/// severidad y clase como en [`resumir_016`] / [`resumir_20`], y la primera
/// ronda en que aparecio.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HallazgoUnico {
    /// Revisora (sufijo del informe 0.16, vacio sin fragmentar).
    pub revisora: String,
    /// Id en mayusculas.
    pub id: String,
    /// Indice en [`SEVERIDADES`]; `None` si no se reconoce.
    pub severidad: Option<usize>,
    pub clase: Option<Clase>,
    pub primera_ronda: u32,
}

/// `true` si `rondas == 1` y el veredicto de la ronda 1 fue aprobada (0.16).
pub fn aprobada_a_la_primera_016(rondas: Option<u32>, veredicto: Option<VeredictoInforme>) -> bool {
    rondas == Some(1) && veredicto == Some(VeredictoInforme::Aprobada)
}

/// `true` si `rondas == 1` y el dictamen de la ronda 1 fue verde (2.0).
pub fn aprobada_a_la_primera_20(rondas: Option<u32>, veredicto: Option<Dictamen>) -> bool {
    rondas == Some(1) && veredicto == Some(Dictamen::Verde)
}

const PREFIJO_VEREDICTO: &str = "- veredicto:";

fn es_linea_veredicto(linea: &str) -> bool {
    linea
        .trim()
        .to_ascii_lowercase()
        .starts_with(PREFIJO_VEREDICTO)
}

fn valor_linea_veredicto(linea: &str) -> String {
    let t = linea.trim();
    t.get(PREFIJO_VEREDICTO.len()..)
        .unwrap_or("")
        .trim()
        .trim_start_matches(['*', '_', '`'])
        .trim_end_matches(['*', '_', '`'])
        .trim()
        .to_ascii_lowercase()
}

fn veredicto_aprobado(texto: &str) -> bool {
    let lineas: Vec<&str> = texto.lines().filter(|l| es_linea_veredicto(l)).collect();
    if lineas.is_empty() {
        return false;
    }
    lineas.iter().all(|l| {
        let v = valor_linea_veredicto(l);
        if v.contains("pendiente") || v.contains("cambios-solicitados") {
            return false;
        }
        v.starts_with("aprobada")
    })
}

/// Veredicto de un informe Markdown 0.16.
pub fn veredicto_informe(texto: &str) -> VeredictoInforme {
    let lineas: Vec<&str> = texto.lines().filter(|l| es_linea_veredicto(l)).collect();
    if lineas.is_empty() {
        return VeredictoInforme::SinLinea;
    }
    let valores: Vec<String> = lineas.iter().map(|l| valor_linea_veredicto(l)).collect();
    if valores.iter().any(|v| v.contains("pendiente")) {
        return VeredictoInforme::Pendiente;
    }
    if valores
        .iter()
        .any(|v| v.starts_with("cambios-solicitados") || v.starts_with("cambios solicitados"))
    {
        return VeredictoInforme::CambiosSolicitados;
    }
    if veredicto_aprobado(texto) {
        return VeredictoInforme::Aprobada;
    }
    VeredictoInforme::Desconocido
}

/// Veredicto de una ronda con varios informes (revision fragmentada).
pub fn veredicto_ronda(textos: &[&str]) -> VeredictoInforme {
    if textos.is_empty() {
        return VeredictoInforme::SinLinea;
    }
    let v: Vec<VeredictoInforme> = textos.iter().map(|t| veredicto_informe(t)).collect();
    if v.iter()
        .any(|x| matches!(x, VeredictoInforme::SinLinea | VeredictoInforme::Pendiente))
    {
        return VeredictoInforme::Pendiente;
    }
    if v.contains(&VeredictoInforme::Desconocido) {
        return VeredictoInforme::Desconocido;
    }
    if v.contains(&VeredictoInforme::CambiosSolicitados) {
        return VeredictoInforme::CambiosSolicitados;
    }
    VeredictoInforme::Aprobada
}

/// Veredicto de la ronda 1 de informes 0.16; `None` sin informes de ronda 1.
pub fn veredicto_ronda1_016(informes: &[Informe016<'_>]) -> Option<VeredictoInforme> {
    let textos: Vec<&str> = informes
        .iter()
        .filter(|i| i.ronda == 1)
        .map(|i| i.texto)
        .collect();
    if textos.is_empty() {
        return None;
    }
    Some(veredicto_ronda(&textos))
}

/// Dictamen de la ronda 1 en JSON 2.0; `None` sin informe de ronda 1.
pub fn veredicto_ronda1_20(informes: &[InformeTarea]) -> Option<Dictamen> {
    let r1: Vec<_> = informes.iter().filter(|i| i.ronda == 1).collect();
    if r1.is_empty() {
        return None;
    }
    if r1.iter().all(|i| i.veredicto == Dictamen::Verde) {
        Some(Dictamen::Verde)
    } else if r1.iter().any(|i| i.veredicto == Dictamen::Rojo) {
        Some(Dictamen::Rojo)
    } else {
        Some(r1[0].veredicto)
    }
}

fn dentro_de_bloque(lineas: &[&str]) -> Vec<bool> {
    let mut en = vec![false; lineas.len()];
    let mut i = 0;
    while i < lineas.len() {
        let t = lineas[i].trim_start();
        let c = if t.starts_with("```") {
            '`'
        } else if t.starts_with("~~~") {
            '~'
        } else {
            i += 1;
            continue;
        };
        let len = t.chars().take_while(|x| *x == c).count();
        let mut j = i + 1;
        while j < lineas.len() {
            let lj = lineas[j].trim();
            let ok = lj.chars().count() >= len
                && lj.chars().take(len).all(|x| x == c)
                && lj.chars().skip(len).all(|x| x.is_whitespace());
            if ok {
                en[i..=j].fill(true);
                i = j + 1;
                break;
            }
            j += 1;
        }
        if j == lineas.len() {
            i += 1;
        }
    }
    en
}

fn normalizar_celda(s: &str) -> String {
    s.trim().to_string()
}

fn severidad_de(celda: &str) -> Option<usize> {
    let primera = normalizar_celda(celda)
        .split(|c: char| c.is_whitespace() || "() ,;:".contains(c))
        .next()
        .unwrap_or("")
        .trim_matches(['*', '_', '`'])
        .to_ascii_uppercase();
    match primera.as_str() {
        "CRITICO" => Some(0),
        "IMPORTANTE" => Some(1),
        "MENOR" => Some(2),
        "" | "—" | "-" => None,
        _ => None,
    }
}

fn es_marcador_sin_hallazgos(id: &str, severidad: &str, estado: &str) -> bool {
    let id_l = id.trim();
    if id_l.eq_ignore_ascii_case("(ninguno)") || id_l.eq_ignore_ascii_case("ninguno") {
        return true;
    }
    if estado.trim().eq_ignore_ascii_case("sin hallazgos") {
        return true;
    }
    let guion = |s: &str| s.trim().chars().all(|c| c == '-' || c == '—' || c == '–');
    guion(id) && guion(severidad)
}

fn indice_columna(cabecera: &[&str], nombre: &str) -> Option<usize> {
    cabecera
        .iter()
        .position(|c| c.trim().eq_ignore_ascii_case(nombre))
}

/// La primera tabla bajo `## Hallazgos` fuera de bloques de codigo; `None` si
/// no hay tabla reconocible (columnas ID y Estado).
pub fn leer_tabla_016(texto: &str) -> Option<Vec<HallazgoLeido>> {
    let owned: Vec<String> = texto.replace('\r', "").lines().map(str::to_owned).collect();
    let lineas: Vec<&str> = owned.iter().map(String::as_str).collect();
    let en_bloque = dentro_de_bloque(&lineas);
    let inicio = lineas.iter().enumerate().find(|(k, l)| {
        !en_bloque[*k] && l.trim().to_ascii_lowercase().starts_with("## hallazgos")
    })?;
    let mut i = inicio.0 + 1;
    while i < lineas.len() {
        if en_bloque[i] {
            i += 1;
            continue;
        }
        let l = lineas[i].trim();
        if l.starts_with("## ") {
            return None;
        }
        if l.starts_with('|') {
            break;
        }
        i += 1;
    }
    if i >= lineas.len() {
        return None;
    }
    let cab = celdas(lineas[i])?;
    let i_id = indice_columna(&cab, "id")?;
    let i_estado = indice_columna(&cab, "estado")?;
    let i_sev = indice_columna(&cab, "severidad");
    let i_clase = indice_columna(&cab, "clase");
    let mut out = Vec::new();
    i += 1;
    while i < lineas.len() {
        let l = lineas[i].trim();
        if !l.starts_with('|') {
            break;
        }
        if l.chars()
            .all(|c| c == '|' || c == '-' || c == ':' || c.is_whitespace())
        {
            i += 1;
            continue;
        }
        let c = celdas(l)?;
        let id = c.get(i_id).copied().unwrap_or("").trim();
        if id.is_empty() || id.to_ascii_lowercase().starts_with("(ej.") {
            i += 1;
            continue;
        }
        let sev_celda = i_sev.and_then(|ix| c.get(ix).copied()).unwrap_or("");
        let estado = c.get(i_estado).copied().unwrap_or("");
        if es_marcador_sin_hallazgos(id, sev_celda, estado) {
            i += 1;
            continue;
        }
        let severidad = severidad_de(sev_celda);
        let clase = i_clase
            .and_then(|ix| c.get(ix))
            .map(|s| s.trim().trim_matches('`').to_ascii_lowercase())
            .and_then(|s| Clase::TODAS.into_iter().find(|k| k.texto() == s));
        out.push(HallazgoLeido {
            id: id.to_owned(),
            severidad,
            clase,
        });
        i += 1;
    }
    Some(out)
}

type Unicos = BTreeMap<(String, String), HallazgoUnico>;

fn resumir_con_claves(informes: usize, sin_tabla_en: usize, unicos: &Unicos) -> ResumenHallazgos {
    if informes == 0 || sin_tabla_en > 0 {
        return ResumenHallazgos {
            por_severidad: None,
            sin_tabla: sin_tabla_en > 0,
        };
    }
    let mut conteo = [0u32; 4];
    for h in unicos.values() {
        let ix = h.severidad.unwrap_or(3);
        conteo[ix] = conteo[ix].saturating_add(1);
    }
    ResumenHallazgos {
        por_severidad: Some(conteo),
        sin_tabla: false,
    }
}

/// Unicos 0.16 y cuantos informes no tenian tabla: una vez por
/// `(revisor, id)`; severidad y clase de la ultima ronda que las da.
fn unicos_016(informes: &[Informe016<'_>]) -> (usize, Unicos) {
    let mut sin_tabla = 0;
    let mut unicos = Unicos::new();
    let mut ordenados: Vec<&Informe016<'_>> = informes.iter().collect();
    ordenados.sort_by(|a, b| a.ronda.cmp(&b.ronda).then_with(|| a.fichero.cmp(b.fichero)));
    for inf in ordenados {
        match leer_tabla_016(inf.texto) {
            None => sin_tabla += 1,
            Some(filas) => {
                for h in filas {
                    let id = h.id.to_ascii_uppercase();
                    let u = unicos
                        .entry((inf.revisor.to_owned(), id.clone()))
                        .or_insert(HallazgoUnico {
                            revisora: inf.revisor.to_owned(),
                            id,
                            severidad: None,
                            clase: None,
                            primera_ronda: inf.ronda,
                        });
                    u.severidad = h.severidad.or(u.severidad);
                    u.clase = h.clase.or(u.clase);
                }
            }
        }
    }
    (sin_tabla, unicos)
}

/// Hallazgos 0.16: una vez por `(revisor, id)`; severidad de la ultima ronda.
pub fn resumir_016(informes: &[Informe016<'_>]) -> ResumenHallazgos {
    let (sin_tabla, unicos) = unicos_016(informes);
    resumir_con_claves(informes.len(), sin_tabla, &unicos)
}

/// Los hallazgos unicos 0.16 (F8-6); `None` sin informes o si alguno no
/// tiene tabla (sin dato, como [`ResumenHallazgos::por_severidad`]).
pub fn desglose_016(informes: &[Informe016<'_>]) -> Option<Vec<HallazgoUnico>> {
    let (sin_tabla, unicos) = unicos_016(informes);
    (!informes.is_empty() && sin_tabla == 0).then(|| unicos.into_values().collect())
}

/// Unicos 2.0 desde JSON `revision-ia`: una vez por `(revisora, id)`;
/// severidad y clase de la ronda mas alta que lo reconoce.
fn unicos_20(informes: &[InformeTarea]) -> Unicos {
    let mut unicos = Unicos::new();
    // Ronda en que se leyo la severidad (la mas alta).
    let mut ronda_sev: BTreeMap<(String, String), u32> = BTreeMap::new();
    for inf in informes {
        for a in &inf.aceptados {
            let id = a.hallazgo.id.to_ascii_uppercase();
            let clave = (a.revisora.clone(), id.clone());
            let sev = match a.hallazgo.severidad {
                Severidad::Critico => 0,
                Severidad::Importante => 1,
                Severidad::Menor => 2,
            };
            let u = unicos.entry(clave.clone()).or_insert(HallazgoUnico {
                revisora: a.revisora.clone(),
                id,
                severidad: None,
                clase: None,
                primera_ronda: a.ronda,
            });
            u.primera_ronda = u.primera_ronda.min(a.ronda);
            let previa = ronda_sev.get(&clave).copied();
            if previa.is_none_or(|r| a.ronda >= r) {
                u.severidad = Some(sev);
                u.clase = Some(a.hallazgo.clase);
                ronda_sev.insert(clave, a.ronda);
            }
        }
    }
    unicos
}

/// Hallazgos 2.0 desde JSON `revision-ia`: unicos `(revisora, id)`; severidad
/// de la ronda mas alta que lo reconoce.
pub fn resumir_20(informes: &[InformeTarea]) -> ResumenHallazgos {
    if informes.is_empty() {
        return ResumenHallazgos::default();
    }
    resumir_con_claves(informes.len(), 0, &unicos_20(informes))
}

/// Los hallazgos unicos 2.0 (F8-6); `None` sin informes.
pub fn desglose_20(informes: &[InformeTarea]) -> Option<Vec<HallazgoUnico>> {
    (!informes.is_empty()).then(|| unicos_20(informes).into_values().collect())
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::hallazgos::InformeTarea;
    use crate::metricas::fila::revisor_de_informe;

    fn inf<'a>(ronda: u32, revisor: &'a str, texto: &'a str) -> Informe016<'a> {
        Informe016 {
            fichero: "x.md",
            ronda,
            revisor,
            texto,
        }
    }

    const TABLA1: &str = "\
## Hallazgos

| ID | Severidad | Estado | Fichero |
|---|---|---|---|
| MEN-1 | MENOR | corregido | a.rs |
";

    const TABLA2: &str = "\
## Hallazgos

| ID | Severidad | Estado | Fichero |
|---|---|---|---|
| MEN-1 | IMPORTANTE | corregido | a.rs |
";

    /// Criterio 1: una vez por revisor+id; severidad de la ultima ronda; sin
    /// tabla en uno → `por_severidad = None`.
    #[test]
    fn resumir_016_cuenta_una_vez_por_revisor_id() {
        let r = resumir_016(&[inf(1, "rev-a", TABLA1), inf(2, "rev-a", TABLA2)]);
        assert_eq!(r.por_severidad, Some([0, 1, 0, 0]));
        let mixto = resumir_016(&[inf(1, "rev-a", TABLA1), inf(2, "rev-a", "# sin tabla\n")]);
        assert_eq!(mixto.por_severidad, None);
        assert!(mixto.sin_tabla);
    }

    /// Criterio 1: solo ronda 1 aprobada cuenta.
    #[test]
    fn a_la_primera_solo_ronda_1_aprobada() {
        let apr = "- Veredicto: aprobada-con-correcciones\n";
        let cam = "- Veredicto: cambios-solicitados\n";
        assert!(aprobada_a_la_primera_016(
            Some(1),
            Some(veredicto_ronda(&[apr]))
        ));
        assert!(!aprobada_a_la_primera_016(
            Some(1),
            Some(veredicto_ronda(&[cam]))
        ));
        assert!(!aprobada_a_la_primera_016(
            Some(2),
            Some(veredicto_ronda(&[apr]))
        ));
    }

    #[test]
    fn leer_tabla_y_veredicto() {
        assert!(leer_tabla_016(TABLA1).is_some());
        assert_eq!(
            veredicto_informe("- Veredicto: pendiente\n"),
            VeredictoInforme::Pendiente
        );
        assert_eq!(
            veredicto_informe("- Veredicto: **aprobada** con correcciones\n"),
            VeredictoInforme::Aprobada
        );
        let (r, rev) = revisor_de_informe("informe-revision-2-rust-wasm-reviewer.md").unwrap();
        assert_eq!((r, rev), (2, "rust-wasm-reviewer"));
    }

    /// Criterio 1: JSON 2.0 con verde en ronda 1 y un MENOR.
    #[test]
    fn fuente_20_desde_informe_tarea() {
        let aceptado: crate::hallazgos::AceptadoDe = serde_json::from_str(
            r#"{"revisora":"rev:a","hallazgo":{"id":"MEN-1","severidad":"MENOR","clase":"contrato","fichero":"a.txt","linea":1,"descripcion":"d","evidencia":{"tipo":"borde","entrada":"x","esperado":"1","obtenido":"2"}},"ronda":1,"estado":"abierto"}"#,
        )
        .unwrap();
        let informe = InformeTarea::nuevo(
            "TASK-001",
            (1, &"c".repeat(40), 1),
            ("success", Dictamen::Verde),
            "r",
            vec![aceptado],
        );
        let h = resumir_20(std::slice::from_ref(&informe));
        assert_eq!(h.por_severidad, Some([0, 0, 1, 0]));
        assert!(aprobada_a_la_primera_20(Some(1), Some(Dictamen::Verde)));
        assert_eq!(resumir_20(&[]).por_severidad, None);
        assert_eq!(informe.ronda, 1);
    }

    fn aceptado(
        revisora: &str,
        id: &str,
        sev: &str,
        clase: &str,
        ronda: u32,
    ) -> crate::hallazgos::AceptadoDe {
        serde_json::from_str(&format!(
            r#"{{"revisora":"{revisora}","hallazgo":{{"id":"{id}","severidad":"{sev}","clase":"{clase}","fichero":"a.txt","linea":1,"descripcion":"d","evidencia":{{"tipo":"borde","entrada":"x","esperado":"1","obtenido":"2"}}}},"ronda":{ronda},"estado":"abierto"}}"#
        ))
        .unwrap()
    }

    /// TASK-089a, criterio 2: el desglose cuenta una vez por `(revisora, id)`
    /// con la misma clave que `resumir_*`, conserva la revisora, la clase
    /// (columna `Clase` en la 0.16; fuera de lista, `None`) y la primera
    /// ronda, y su recuento coincide con el resumen.
    #[test]
    fn desglose_por_revisora_clase_y_dedup() {
        let r1 = "## Hallazgos

| ID | Severidad | Estado | Clase |
|---|---|---|---|
                  | imp-1 | IMPORTANTE | abierto | puerta-seguridad |
                  | MEN-1 | MENOR | abierto | inventada |
";
        let r2 = "## Hallazgos

| ID | Severidad | Estado | Clase |
|---|---|---|---|
                  | IMP-1 | CRITICO | corregido | puerta-seguridad |
";
        let otra = "## Hallazgos

| ID | Severidad | Estado |
|---|---|---|
| IMP-1 | IMPORTANTE | abierto |
";
        let infs = [
            inf(1, "rev-a", r1),
            inf(2, "rev-a", r2),
            inf(2, "rev-b", otra),
        ];
        let d = desglose_016(&infs).unwrap();
        type Visto<'a> = (&'a str, &'a str, Option<usize>, Option<Clase>, u32);
        let v: Vec<Visto<'_>> = d
            .iter()
            .map(|h| {
                (
                    h.revisora.as_str(),
                    h.id.as_str(),
                    h.severidad,
                    h.clase,
                    h.primera_ronda,
                )
            })
            .collect();
        assert_eq!(
            v,
            [
                ("rev-a", "IMP-1", Some(0), Some(Clase::PuertaSeguridad), 1),
                ("rev-a", "MEN-1", Some(2), None, 1),
                ("rev-b", "IMP-1", Some(1), None, 2),
            ]
        );
        assert_eq!(resumir_016(&infs).por_severidad, Some([1, 1, 1, 0]));
        assert_eq!(
            desglose_016(&[inf(
                1,
                "rev-a",
                "# sin tabla
"
            )]),
            None
        );
        assert_eq!(desglose_016(&[]), None);

        let json = [
            InformeTarea::nuevo(
                "TASK-001",
                (1, &"c".repeat(40), 1),
                ("failure", Dictamen::Rojo),
                "r",
                vec![aceptado("rev:a", "imp-1", "IMPORTANTE", "contrato", 1)],
            ),
            InformeTarea::nuevo(
                "TASK-001",
                (2, &"d".repeat(40), 1),
                ("success", Dictamen::Verde),
                "r",
                vec![
                    aceptado("rev:a", "IMP-1", "MENOR", "correccion", 2),
                    aceptado("rev:b", "IMP-1", "IMPORTANTE", "puerta-seguridad", 2),
                ],
            ),
        ];
        // Los `revision-ia-<sha>.json` llegan sin orden de ronda: el mismo
        // resultado con la ronda 2 primero.
        let mut al_reves = json.clone();
        al_reves.reverse();
        assert_eq!(desglose_20(&al_reves), desglose_20(&json));
        let d = desglose_20(&json).unwrap();
        let v: Vec<(&str, Option<usize>, Option<Clase>, u32)> = d
            .iter()
            .map(|h| (h.revisora.as_str(), h.severidad, h.clase, h.primera_ronda))
            .collect();
        assert_eq!(
            v,
            [
                ("rev:a", Some(2), Some(Clase::Correccion), 1),
                ("rev:b", Some(1), Some(Clase::PuertaSeguridad), 2),
            ]
        );
        assert_eq!(resumir_20(&json).por_severidad, Some([0, 1, 1, 0]));
        assert_eq!(desglose_20(&[]), None);
    }
}
