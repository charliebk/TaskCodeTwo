//! El marcador de `tc2 actualizar --plan` (TASK-187c; ADR F1-12 punto 4):
//! `.git/taskcodetwo/actualizar/previo.json`, con lo que la vuelta atras
//! necesita para deshacer la migracion. Se escribe de una vez (temporal y
//! renombrado, [`crate::escritura::atomica`]) y siempre con el cerrojo del
//! clon tomado.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::{MARCADOR, NOMBRE};
use crate::contrato::{Informe, Resultado};
use crate::git::rama::informe_de_fichero;
use crate::i18n::Mensaje;
use crate::i18n::catalogo::actualizar as txt;

/// Version del formato del marcador: otra se rechaza sin tocar nada.
pub const VERSION: u32 = 1;

/// Lo que se apunta antes de escribir nada y, antes de `fijar`, los SHA de
/// las ramas que va a crear.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Marcador {
    pub version: u32,
    /// Hash del plan que se aplica.
    pub plan: String,
    /// Rama y commit previos.
    pub rama: String,
    pub sha: String,
    /// Si `/tareas/` no estaba en `info/exclude`: la vuelta atras la quita.
    pub exclude_tareas: bool,
    /// Punta de `actualizar/formato-2` y de la rama de estado, si ya se
    /// conocen (segunda escritura).
    pub formato2: Option<String>,
    pub estado: Option<String>,
    /// Si la migracion termino de verdad: ese marcador nunca se deshace
    /// (decision de Carlos en TASK-187e). Lo pone a `true` quien deja la
    /// migracion puesta (TASK-064c); un marcador sin el campo es `false`.
    #[serde(default)]
    pub completa: bool,
    /// Si `/.taskcodetwo/worktrees/` no estaba en `info/exclude` y el
    /// montaje la escribio (TASK-228): la vuelta atras la quita tambien. Un
    /// marcador anterior no lo sabe y se lee como `false`; la version del
    /// formato no cambia.
    #[serde(default)]
    pub exclude_worktrees: bool,
}

/// La ruta del marcador bajo la carpeta comun `comun`.
pub fn ruta(comun: &Path) -> PathBuf {
    crate::huella::en_comun(comun).join(MARCADOR)
}

/// La carpeta del marcador (`.git/taskcodetwo/actualizar/`).
fn carpeta(comun: &Path) -> PathBuf {
    ruta(comun)
        .parent()
        .map_or_else(|| crate::huella::en_comun(comun), Path::to_path_buf)
}

fn error(r: &Path, e: &std::io::Error) -> Informe {
    informe_de_fichero(NOMBRE, r, e)
}

/// El marcador de `comun`, si hay. Uno que no se entiende o de otra version
/// es `rechazada motivo=marcador-invalido`.
pub fn leer(comun: &Path) -> Result<Option<Marcador>, Informe> {
    let r = ruta(comun);
    let texto = match std::fs::read_to_string(&r) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(error(&r, &e)),
    };
    let invalido = |detalle: String| {
        Informe::nuevo(NOMBRE, Resultado::Rechazada)
            .con("motivo", "marcador-invalido")
            .diagnostico(
                Mensaje::nuevo(&txt::MARCADOR_INVALIDO)
                    .con("ruta", r.display().to_string())
                    .con("error", detalle)
                    .con("formato2", crate::git::RamaPropia::Formato2.nombre())
                    .con("estado", crate::git::RamaPropia::Estado.nombre()),
            )
    };
    let m: Marcador = serde_json::from_str(&texto).map_err(|e| invalido(e.to_string()))?;
    if m.version != VERSION {
        return Err(invalido(format!("version {}", m.version)));
    }
    Ok(Some(m))
}

impl Marcador {
    /// Escribe el marcador en `comun` de una vez.
    pub fn escribir(&self, comun: &Path) -> Result<(), Informe> {
        let r = ruta(comun);
        let texto =
            serde_json::to_string_pretty(self).map_err(|e| error(&r, &std::io::Error::other(e)))?;
        crate::escritura::atomica(&r, format!("{texto}\n").as_bytes()).map_err(|e| error(&r, &e))
    }
}

/// Si hay una migracion de la 0.16 sin terminar: un marcador que existe y no
/// dice `completa`. Uno `completa: true` lo deja toda migracion terminada
/// para siempre y no bloquea nada (la cadena de formatos 2.x, TASK-227).
pub fn pendiente(comun: &Path) -> Result<bool, Informe> {
    Ok(leer(comun)?.is_some_and(|m| !m.completa))
}

/// Borra la carpeta del marcador entera; si no existe, nada.
pub fn borrar_carpeta(comun: &Path) -> Result<(), Informe> {
    let c = carpeta(comun);
    crate::escritura::borrar_carpeta(&c).map_err(|e| error(&c, &e))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::git::prueba::carpeta as temporal;

    /// C1: lo que se escribe se lee igual, sin temporales al lado, y otra
    /// version se rechaza.
    #[test]
    fn ida_y_vuelta() {
        let comun = temporal("marcador-ida").unwrap();
        assert_eq!(leer(&comun).unwrap(), None);
        let mut m = Marcador {
            version: VERSION,
            plan: "a".repeat(64),
            rama: "develop".into(),
            sha: "b".repeat(40),
            exclude_tareas: true,
            formato2: None,
            estado: None,
            completa: false,
            exclude_worktrees: true,
        };
        m.escribir(&comun).unwrap();
        m.formato2 = Some("c".repeat(40));
        m.estado = Some("d".repeat(40));
        m.escribir(&comun).unwrap();
        assert_eq!(leer(&comun).unwrap(), Some(m.clone()));
        let sueltos: Vec<_> = std::fs::read_dir(carpeta(&comun))
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect();
        assert_eq!(sueltos, ["previo.json"]);

        m.version = VERSION + 1;
        m.escribir(&comun).unwrap();
        let i = leer(&comun).unwrap_err();
        assert_eq!(i.valor("motivo"), Some("marcador-invalido"));
        std::fs::write(ruta(&comun), "{").unwrap();
        assert_eq!(
            leer(&comun).unwrap_err().valor("motivo"),
            Some("marcador-invalido")
        );

        borrar_carpeta(&comun).unwrap();
        assert!(!carpeta(&comun).exists());
        borrar_carpeta(&comun).unwrap();
    }

    /// Un marcador de TASK-187d, sin `completa`, se lee con `false`; uno con
    /// `completa: true` se lee asi.
    #[test]
    fn marcador_sin_completa() {
        let comun = temporal("marcador-sin-completa").unwrap();
        std::fs::create_dir_all(carpeta(&comun)).unwrap();
        let viejo = format!(
            "{{\"version\":1,\"plan\":\"{}\",\"rama\":\"develop\",\"sha\":\"{}\",\"exclude_tareas\":true,\"formato2\":null,\"estado\":null}}",
            "a".repeat(64),
            "b".repeat(40)
        );
        std::fs::write(ruta(&comun), &viejo).unwrap();
        let mut m = leer(&comun).unwrap().unwrap();
        assert!(!m.completa);
        // TASK-228: sin `exclude_worktrees` se lee con `false`.
        assert!(!m.exclude_worktrees);
        m.completa = true;
        m.escribir(&comun).unwrap();
        assert!(leer(&comun).unwrap().unwrap().completa);
    }
}
