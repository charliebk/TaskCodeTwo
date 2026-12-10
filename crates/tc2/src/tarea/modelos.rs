//! `## Modelos` de `tarea.md` (TASK-185a): el modelo que uso cada fuente de
//! `## Coste` (`agente:<id>` o `sesion:<id>`), en una tabla aparte
//! `| fuente | modelo |`. No es una columna de `## Coste` porque el plugin
//! (`leerCostes` de la 0.16) descarta las filas que no tienen 9 u 11
//! columnas (decision de Carlos del 2026-12-10).
//!
//! Se lee por cabecera, como `## Coste`. Sin la seccion o sin fila, el
//! modelo de una fuente es «sin dato»: nunca se inventa. Escribir solo
//! anade filas, nunca reescribe las que hay.
//!
//! Puro: no lee ficheros; los modelos salen de [`crate::transcripcion`].

use std::collections::{BTreeMap, BTreeSet};

use super::Cuerpo;
use super::coste::ids_de_sesion;
use crate::tabla_md::{celda, tabla};

/// Titulo de la seccion.
pub const MODELOS: &str = "Modelos";

/// Cabecera de la tabla con su separador.
const CABECERA_MODELOS: &str = "| fuente | modelo |\n|---|---|\n";

/// Prefijo de la fuente de un subagente en `## Coste`.
pub const PREFIJO_AGENTE: &str = "agente:";

/// Prefijo de la fuente del hilo principal de una sesion.
pub const PREFIJO_SESION: &str = "sesion:";

/// Valor del modelo usado de una fase con fuentes de modelos distintos: los
/// tokens de `## Coste` no se desglosan por modelo (TASK-185b).
pub const MIXTO: &str = "mixto";

/// Las fuentes de una celda `fuente` de `## Coste`, una a una: cada id de
/// `agente:a,b` como `agente:<id>` y cada sesion de `sesion:<id>` o
/// `sesion:dif:<id>` como `sesion:<id>`; `manual` no da ninguna.
fn fuentes_de(celda: &str) -> Vec<String> {
    match celda.strip_prefix(PREFIJO_AGENTE) {
        Some(resto) => resto
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|id| format!("{PREFIJO_AGENTE}{id}"))
            .collect(),
        None => ids_de_sesion(celda)
            .into_iter()
            .map(|(id, _)| format!("{PREFIJO_SESION}{id}"))
            .collect(),
    }
}

/// Un modelo que cabe en una celda: letras, cifras, `.`, `-` y `_`, como
/// los ids de modelo de Claude (`claude-sonnet-5-5`). Lo demas no se anota.
pub fn modelo_valido(m: &str) -> bool {
    !m.is_empty()
        && m.len() <= 64
        && m.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_'))
}

impl Cuerpo {
    /// Fuente -> modelo de `## Modelos`; las filas sin fuente o con un
    /// modelo que no vale no cuentan, y la primera fila de una fuente gana.
    pub fn modelos(&self) -> BTreeMap<String, String> {
        let texto = self.seccion(MODELOS).map_or("", |s| s.texto.as_str());
        let mut m = BTreeMap::new();
        for f in tabla(texto) {
            let fuente = celda(&f, "fuente").unwrap_or_default();
            let modelo = celda(&f, "modelo").unwrap_or_default();
            if !fuente.is_empty() && modelo_valido(modelo) {
                m.entry(fuente.to_owned())
                    .or_insert_with(|| modelo.to_owned());
            }
        }
        m
    }

    /// Las fuentes de `## Coste` una a una, sin repetir y en orden: cada id
    /// de `agente:a,b` como `agente:<id>` y cada sesion de `sesion:<id>` o
    /// `sesion:dif:<id>` como `sesion:<id>`. `manual` no tiene modelo.
    pub fn fuentes_de_coste(&self) -> Vec<String> {
        let mut v: Vec<String> = Vec::new();
        for f in self.costes() {
            for id in fuentes_de(f.fuente) {
                if !v.contains(&id) {
                    v.push(id);
                }
            }
        }
        v
    }

    /// El modelo usado en la fase `fase` segun `## Modelos` (TASK-185b):
    /// `Some` solo si todas las fuentes de sus filas de `## Coste` tienen
    /// modelo; con varios distintos, [`MIXTO`]. Sin filas, con alguna fila
    /// sin modelo posible (`manual`, aunque haya otras de agente: MEN-1 de
    /// la ronda 1) o con alguna fuente sin fila, `None`: el llamador usa el
    /// anotado, nunca un modelo a medias.
    pub fn modelo_usado_en(&self, fase: &str) -> Option<String> {
        let modelos = self.modelos();
        let mut usados = BTreeSet::new();
        for f in self.costes().iter().filter(|f| f.fase == fase) {
            let fuentes = fuentes_de(f.fuente);
            if fuentes.is_empty() {
                return None;
            }
            for fuente in fuentes {
                usados.insert(modelos.get(&fuente)?.clone());
            }
        }
        match usados.len() {
            0 => None,
            1 => usados.pop_first(),
            _ => Some(MIXTO.to_owned()),
        }
    }

    /// Anade a `## Modelos` las fuentes de `nuevos` que aun no tienen fila,
    /// en orden; las que ya la tienen o con un modelo que no vale se saltan.
    /// Devuelve cuantas filas anadio.
    pub fn anadir_modelos(&mut self, nuevos: &BTreeMap<String, String>) -> usize {
        let ya = self.modelos();
        // La fila sigue la cabecera que haya (se lee por cabecera: las
        // columnas pueden ir en otro orden); sin tabla, la de siempre.
        let cabecera: Vec<String> = self
            .seccion(MODELOS)
            .and_then(|s| s.texto.lines().find_map(crate::tabla_md::celdas))
            .map(|c| c.into_iter().map(str::to_owned).collect())
            .unwrap_or_else(|| vec!["fuente".to_owned(), "modelo".to_owned()]);
        // MEN-1 de la ronda 1: una tabla sin las dos columnas (editada a
        // mano) no se lee, asi que no se escribe en ella: cada ejecucion
        // anadiria una fila que nadie lee.
        if !["fuente", "modelo"]
            .iter()
            .all(|k| cabecera.iter().any(|c| c == k))
        {
            return 0;
        }
        let mut n = 0;
        for (fuente, modelo) in nuevos {
            let fuente_valida = !fuente.is_empty() && !fuente.contains(['|', '\n', '\r']);
            if ya.contains_key(fuente) || !fuente_valida || !modelo_valido(modelo) {
                continue;
            }
            let celdas: Vec<&str> = cabecera
                .iter()
                .map(|k| match k.as_str() {
                    "fuente" => fuente.as_str(),
                    "modelo" => modelo.as_str(),
                    _ => "-",
                })
                .collect();
            self.anadir_fila(
                MODELOS,
                CABECERA_MODELOS,
                &format!("| {} |\n", celdas.join(" | ")),
            );
            n += 1;
        }
        n
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use crate::tarea::{Cuerpo, Documento, leer};

    const COSTE: &str = "## Coste\n\n| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |\n|---|---|---|---|---|---|---|---|---|---|---|\n| 2026-12-10T10:00:00Z | revision | agente:a1,b2 | 1 | 1 | 1 | 1 | - | 4 | 1 | - |\n| 2026-12-10T11:00:00Z | implementacion | sesion:s1 | 1 | 1 | 1 | 1 | - | 4 | - | - |\n| 2026-12-10T12:00:00Z | implementacion | sesion:dif:s1 | 1 | 1 | 1 | 1 | - | 4 | - | - |\n| 2026-12-10T13:00:00Z | diseno | manual | - | - | - | - | - | 9 | - | - |\n";

    fn cuerpo(resto: &str) -> Result<Cuerpo, String> {
        let base = crate::estado::prueba::md(
            "TASK-001",
            "en-curso",
            None,
            crate::estado::prueba::Extra::default(),
        );
        let md = format!("{}\n{resto}", base.trim_end());
        match leer(&md).map_err(|e| format!("{e:?}"))? {
            Documento::Formato1(_, c) | Documento::Formato2(_, c) => Ok(c),
        }
    }

    fn mapa(pares: &[(&str, &str)]) -> BTreeMap<String, String> {
        pares
            .iter()
            .map(|(f, m)| ((*f).to_owned(), (*m).to_owned()))
            .collect()
    }

    /// C1 de TASK-185b: el modelo usado de una fase solo si todas sus
    /// fuentes lo tienen; varios distintos, `mixto`; `manual` o una fuente
    /// sin fila, `None` (se usara el anotado).
    #[test]
    fn modelo_usado_por_fase() -> Result<(), String> {
        let tabla = |filas: &str| {
            format!(
                "{COSTE}
## Modelos

| fuente | modelo |
|---|---|
{filas}"
            )
        };
        let c = cuerpo(&tabla(
            "| agente:a1 | sonnet |
| sesion:s1 | opus |
",
        ))?;
        assert_eq!(c.modelo_usado_en("implementacion").as_deref(), Some("opus"));
        assert_eq!(c.modelo_usado_en("revision"), None, "b2 sin fila");
        assert_eq!(c.modelo_usado_en("diseno"), None, "manual");
        assert_eq!(c.modelo_usado_en("otra"), None);
        let c = cuerpo(&tabla(
            "| agente:a1 | sonnet |
| agente:b2 | sonnet |
",
        ))?;
        assert_eq!(c.modelo_usado_en("revision").as_deref(), Some("sonnet"));
        let c = cuerpo(&tabla(
            "| agente:a1 | sonnet |
| agente:b2 | haiku |
",
        ))?;
        assert_eq!(c.modelo_usado_en("revision").as_deref(), Some(super::MIXTO));
        // MEN-1 de la ronda 1: `manual` junto a un agente con modelo no da
        // el del agente (los tokens manuales no tienen modelo conocido).
        let mas = COSTE.replace(
            "| diseno | manual |",
            "| diseno | agente:d1 | 1 | 1 | 1 | 1 | - | 4 | - | - |\n| 2026-12-10T14:00:00Z | diseno | manual |",
        );
        let c = cuerpo(&format!(
            "{mas}\n## Modelos\n\n| fuente | modelo |\n|---|---|\n| agente:d1 | opus |\n"
        ))?;
        assert_eq!(c.modelo_usado_en("diseno"), None);
        Ok(())
    }

    /// C1 de TASK-185a: sin `## Modelos`, ningun modelo (sin dato, no
    /// inventado); las fuentes de `## Coste` se parten por id, la sesion
    /// `dif:` es la misma y `manual` no cuenta.
    #[test]
    fn sin_seccion_sin_modelos_y_fuentes_por_id() -> Result<(), String> {
        let c = cuerpo(COSTE)?;
        assert!(c.modelos().is_empty());
        assert_eq!(
            c.fuentes_de_coste(),
            vec!["agente:a1", "agente:b2", "sesion:s1"]
        );
        Ok(())
    }

    /// C1 de TASK-185a: se lee por cabecera (columnas en otro orden), una
    /// celda que no es un modelo no cuenta, y anadir solo escribe las
    /// fuentes sin fila, sin tocar las que hay; repetir no anade nada.
    #[test]
    fn leer_y_anadir_sin_reescribir() -> Result<(), String> {
        let mut c = cuerpo(&format!(
            "{COSTE}\n## Modelos\n\n| modelo | fuente |\n|---|---|\n| claude-opus-5-5 | sesion:s1 |\n| a b | agente:zz |\n"
        ))?;
        assert_eq!(c.modelos(), mapa(&[("sesion:s1", "claude-opus-5-5")]));
        let nuevos = mapa(&[
            ("sesion:s1", "otro-modelo"),
            ("agente:a1", "claude-sonnet-5-5"),
            ("agente:b2", "con|barra"),
        ]);
        assert_eq!(c.anadir_modelos(&nuevos), 1);
        assert_eq!(
            c.modelos(),
            mapa(&[
                ("sesion:s1", "claude-opus-5-5"),
                ("agente:a1", "claude-sonnet-5-5"),
            ])
        );
        assert_eq!(c.anadir_modelos(&nuevos), 0);

        // MEN-1 de la ronda 1: una tabla sin las columnas no se toca.
        let mut rara = cuerpo(&format!(
            "{COSTE}
## Modelos

| a | b |
|---|---|
"
        ))?;
        assert_eq!(rara.anadir_modelos(&nuevos), 0);

        let mut sin = cuerpo(COSTE)?;
        assert_eq!(
            sin.anadir_modelos(&mapa(&[("agente:a1", "claude-haiku-5-5")])),
            1
        );
        let texto = sin.seccion(super::MODELOS).map(|s| s.texto.clone());
        assert_eq!(
            texto.as_deref(),
            Some(
                "## Modelos\n\n| fuente | modelo |\n|---|---|\n| agente:a1 | claude-haiku-5-5 |\n"
            )
        );
        Ok(())
    }
}
