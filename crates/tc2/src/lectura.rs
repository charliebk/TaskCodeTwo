//! Lectura acotada de un fichero externo (A3-03): la de `plan guardar`,
//! `approve --pedir-cambios` e `import`, en un solo sitio y con un solo
//! tope. Cada orden traduce el fallo a su propio informe.
//!
//! El fichero lo pasa quien lanza la orden: es un dato no confiable (F1-8),
//! asi que la ruta y el error del sistema salen ya saneados
//! ([`sanear`]: controles a espacio, sin los de formato, 200 caracteres como mucho).
//!
//! Tambien la lectura de un fichero propio del proyecto o de la maquina
//! (la de `init`, `desinstalar` y la configuracion, A7-01 y A7-09):
//! [`opcional`] distingue «no existe» de «no se lee», y [`no_se_lee`] da el
//! informe `error` de lo segundo a nombre de la orden. Esas rutas las
//! calcula `tc2`, no las pasa la persona: no se sanean.
//!
//! Y el «leer con tope» de todos (A8-17): [`acotado`] lee como mucho un
//! byte mas del tope y rechaza si llega a leerlo; [`con_tope`] y
//! [`texto_con_tope`] lo aplican a un fichero. El texto es UTF-8 estricto:
//! unos bytes que no lo son dan `InvalidData`, nunca `U+FFFD` (decision 3
//! de TASK-150, para los informes del revisor). Las entradas que no son
//! informes (un diff, la respuesta de la revisora, una lista de rutas) usan
//! [`texto_con_tope_lossy`]: el mismo tope y `U+FFFD`, como antes.

use std::io::{self, Read as _};
use std::path::Path;

use crate::contrato::{Informe, Resultado};
use crate::i18n::catalogo::comun::NO_SE_LEE;
use crate::i18n::{Mensaje, Texto};
use crate::plataforma::errores::sanear;

/// Informe `{op} error` de un fichero que no se lee (o no se escribe), el
/// unico de todas las ordenes (IMP-1 de TASK-156): el diagnostico es
/// `texto` (el `NO_SE_LEE` del catalogo de la orden) con `{ruta}` y
/// `{error}`. Con `ruta_en_linea`, la linea lleva ademas `ruta=` (la
/// lectura de un fichero propio: `init`, `desinstalar`, la configuracion);
/// `seleccion`, `revisoras` y `hallazgos` no la ponen.
pub(crate) fn no_se_lee(
    op: &str,
    texto: &'static Texto,
    ruta: &Path,
    error: impl std::fmt::Display,
    ruta_en_linea: bool,
) -> Informe {
    let r = ruta.display().to_string();
    let i = Informe::nuevo(op, Resultado::Error);
    let i = if ruta_en_linea {
        i.con("ruta", r.clone())
    } else {
        i
    };
    i.diagnostico(
        Mensaje::nuevo(texto)
            .con("ruta", r)
            .con("error", error.to_string()),
    )
}

/// Lee un fichero; `Ok(None)` si no existe y el error del sistema si no se
/// lee (el inventario lo necesita, 4D-54).
pub(crate) fn si_existe(ruta: &Path) -> io::Result<Option<Vec<u8>>> {
    match std::fs::read(ruta) {
        Ok(b) => Ok(Some(b)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

/// [`si_existe`] con el informe [`no_se_lee`] (con `ruta=`) si no se lee.
pub(crate) fn opcional(op: &str, ruta: &Path) -> Result<Option<Vec<u8>>, Informe> {
    si_existe(ruta).map_err(|e| no_se_lee(op, &NO_SE_LEE, ruta, e, true))
}

/// Lee de `r` como mucho `tope` bytes: se lee un byte de mas, y si llega a
/// leerse, `None` (sin carrera entre mirar el tamano y leer).
pub(crate) fn acotado(r: impl io::Read, tope: u64) -> io::Result<Option<Vec<u8>>> {
    let mut b = Vec::new();
    r.take(tope.saturating_add(1)).read_to_end(&mut b)?;
    Ok((b.len() as u64 <= tope).then_some(b))
}

/// Los bytes de `ruta` con [`acotado`]: `None` si pasa de `tope`.
pub(crate) fn con_tope(ruta: &Path, tope: u64) -> io::Result<Option<Vec<u8>>> {
    acotado(std::fs::File::open(ruta)?, tope)
}

/// El texto de `ruta` con [`con_tope`]: `None` si pasa de `tope` e
/// `InvalidData` si no es UTF-8.
pub(crate) fn texto_con_tope(ruta: &Path, tope: u64) -> io::Result<Option<String>> {
    con_tope(ruta, tope)?
        .map(|b| String::from_utf8(b).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e)))
        .transpose()
}

/// El texto de `r` con [`acotado`]: `None` si pasa de `tope`, y los bytes
/// que no son UTF-8 como `U+FFFD` (IMP-1 de TASK-150). Vale para stdin
/// (4D-55).
pub(crate) fn texto_acotado_lossy(r: impl io::Read, tope: u64) -> io::Result<Option<String>> {
    Ok(acotado(r, tope)?.map(|b| String::from_utf8_lossy(&b).into_owned()))
}

/// El texto de `ruta` con [`texto_acotado_lossy`].
pub(crate) fn texto_con_tope_lossy(ruta: &Path, tope: u64) -> io::Result<Option<String>> {
    texto_acotado_lossy(std::fs::File::open(ruta)?, tope)
}

/// Tope del JSON que Claude Code pasa por stdin (status line y hook `Stop`).
const TOPE_STDIN: u64 = 1 << 20;

/// El JSON que Claude Code pasa por stdin, con [`texto_acotado_lossy`] y
/// [`TOPE_STDIN`]: vacio si no se lee o pasa del tope (D3 de TASK-161).
pub(crate) fn stdin_de_claude_code() -> String {
    texto_acotado_lossy(io::stdin().lock(), TOPE_STDIN)
        .ok()
        .flatten()
        .unwrap_or_default()
}

/// Tope de un fichero externo (D4 de TASK-029).
pub const MAX_BYTES: usize = 1 << 20;

/// Por que no se leyo el fichero.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Motivo {
    /// No se abre o falla la lectura (`error` dice por que).
    NoSeLee,
    /// Pasa del tope.
    Grande,
    /// No es UTF-8.
    NoUtf8,
    /// Vacio o solo con espacios.
    Vacio,
}

/// Un fichero que no se leyo: el motivo, y la ruta y el error saneados
/// (`error` vacio salvo en [`Motivo::NoSeLee`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoSeLeyo {
    /// Por que.
    pub motivo: Motivo,
    /// La ruta, saneada.
    pub ruta: String,
    /// El error del sistema, saneado.
    pub error: String,
}

/// Lee `ruta` sin cargar mas de `tope` bytes: se lee como mucho un byte de
/// mas, y si llega a leerse el fichero es demasiado grande (sin carrera
/// entre mirar el tamano y leer). UTF-8 estricto y no vacio.
pub fn fichero(ruta: &Path, tope: usize) -> Result<String, NoSeLeyo> {
    let mal = |motivo: Motivo, error: String| NoSeLeyo {
        motivo,
        ruta: sanear(&ruta.display().to_string()),
        error,
    };
    let no_se_lee = |e: io::Error| mal(Motivo::NoSeLee, sanear(&e.to_string()));
    let f = std::fs::File::open(ruta).map_err(no_se_lee)?;
    let bytes = acotado(f, u64::try_from(tope).unwrap_or(u64::MAX))
        .map_err(no_se_lee)?
        .ok_or_else(|| mal(Motivo::Grande, String::new()))?;
    let texto = String::from_utf8(bytes).map_err(|_| mal(Motivo::NoUtf8, String::new()))?;
    if texto.trim().is_empty() {
        return Err(mal(Motivo::Vacio, String::new()));
    }
    Ok(texto)
}

/// Los textos del catalogo de una orden para [`fichero_o_uso`].
pub(crate) struct TextosDeFichero {
    /// No se abre o falla la lectura (`{ruta}` y `{error}`).
    pub(crate) no_se_lee: &'static Texto,
    /// No es UTF-8 (`{ruta}`).
    pub(crate) no_utf8: &'static Texto,
    /// Vacio o solo con espacios (`{ruta}`).
    pub(crate) vacio: &'static Texto,
}

/// El texto de [`fichero`] o el informe `{op} uso` con su `motivo=`
/// (`no-se-lee`, `no-utf8`, `vacio`) y el diagnostico de `textos` con la ruta
/// saneada; pasar del tope da lo que diga `grande` con esa ruta (cada orden
/// tiene su motivo y su limite). La lectura de `import` y de `plan guardar`
/// / `approve --pedir-cambios`, una sola vez.
pub(crate) fn fichero_o_uso(
    op: &str,
    ruta: &Path,
    tope: usize,
    textos: &TextosDeFichero,
    grande: impl FnOnce(String) -> Informe,
) -> Result<String, Informe> {
    fichero(ruta, tope).map_err(|n| {
        let (motivo, m) = match n.motivo {
            Motivo::Grande => return grande(n.ruta),
            Motivo::NoSeLee => (
                "no-se-lee",
                Mensaje::nuevo(textos.no_se_lee).con("error", n.error),
            ),
            Motivo::NoUtf8 => ("no-utf8", Mensaje::nuevo(textos.no_utf8)),
            Motivo::Vacio => ("vacio", Mensaje::nuevo(textos.vacio)),
        };
        Informe::nuevo(op, Resultado::Uso)
            .con("motivo", motivo)
            .diagnostico(m.con("ruta", n.ruta))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Bytes que no son UTF-8: `NoUtf8`, sin reemplazarlos por `\u{FFFD}`;
    /// el mismo fichero en UTF-8, se lee.
    #[test]
    fn no_utf8_se_rechaza() -> std::io::Result<()> {
        let dir = crate::git::prueba::carpeta("lectura")?;
        let malo = dir.join("binario.md");
        std::fs::write(&malo, [b'a', 0xff, 0xfe, b'b'])?;
        let r = fichero(&malo, MAX_BYTES).map_err(|n| n.motivo);
        let bueno = dir.join("texto.md");
        std::fs::write(&bueno, "a\u{f1}b")?;
        let b = fichero(&bueno, MAX_BYTES).map_err(|n| n.motivo);
        assert_eq!(r, Err(Motivo::NoUtf8));
        assert_eq!(b, Ok("a\u{f1}b".to_owned()));
        Ok(())
    }

    /// 4D-54: lo que no existe da `Ok(None)`; lo que existe y no se lee (una
    /// carpeta), el error del sistema, nunca `None`.
    #[test]
    fn si_existe_distingue_ausente_de_ilegible() -> io::Result<()> {
        let dir = crate::git::prueba::carpeta("lectura-si-existe")?;
        let f = dir.join("f");
        std::fs::write(&f, "x")?;
        assert_eq!(si_existe(&dir.join("no-esta"))?, None);
        assert_eq!(si_existe(&f)?, Some(b"x".to_vec()));
        assert!(si_existe(&dir).is_err());
        Ok(())
    }

    /// 4D-55: lo de un `Read` (stdin) que no es UTF-8 sale con `U+FFFD`, no
    /// vacio; `tope + 1` bytes, `None`.
    #[test]
    fn texto_acotado_lossy_reemplaza_y_respeta_el_tope() -> io::Result<()> {
        let bytes = [b'{', 0xff, b'}'];
        assert_eq!(
            texto_acotado_lossy(&bytes[..], 3)?,
            Some("{\u{fffd}}".to_owned())
        );
        assert_eq!(texto_acotado_lossy(&bytes[..], 2)?, None);
        Ok(())
    }

    /// Frontera del tope: `tope` bytes se leen enteros; `tope + 1`, `None`.
    #[test]
    fn acotado_en_la_frontera() -> io::Result<()> {
        assert_eq!(acotado(&b"abcd"[..], 4)?, Some(b"abcd".to_vec()));
        assert_eq!(acotado(&b"abcde"[..], 4)?, None);
        assert_eq!(acotado(&b""[..], 0)?, Some(Vec::new()));
        assert_eq!(acotado(&b"a"[..], 0)?, None);
        Ok(())
    }

    /// Decision 3 de TASK-150: `texto_con_tope` rechaza lo que no es UTF-8
    /// con `InvalidData` (sin `U+FFFD`); `con_tope` da los bytes tal cual, y
    /// `texto_con_tope_lossy` (IMP-1), el texto con `U+FFFD` y el mismo tope.
    #[test]
    fn texto_con_tope_es_utf8_estricto() -> io::Result<()> {
        let dir = crate::git::prueba::carpeta("lectura-tope")?;
        let malo = dir.join("binario");
        std::fs::write(&malo, [b'a', 0xff])?;
        let texto = texto_con_tope(&malo, 16).map_err(|e| e.kind());
        let bytes = con_tope(&malo, 16)?;
        let lossy = texto_con_tope_lossy(&malo, 16)?;
        let grande = texto_con_tope_lossy(&malo, 1)?;
        assert_eq!(texto, Err(io::ErrorKind::InvalidData));
        assert_eq!(bytes, Some(vec![b'a', 0xff]));
        assert_eq!(lossy, Some("a\u{fffd}".to_owned()));
        assert_eq!(grande, None);
        Ok(())
    }
}
