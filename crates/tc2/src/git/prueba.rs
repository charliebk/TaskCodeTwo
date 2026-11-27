//! Soporte comun de los tests unitarios que lanzan git de sistema (A8-20):
//! la configuracion aislada de la del usuario y el git con el que se
//! preparan los escenarios, y la carpeta temporal de cada test (4D-30). Los
//! tests de integracion tienen el suyo en `tests/comun` (otro crate).

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;

pub(crate) type R<T> = Result<T, Box<dyn std::error::Error>>;

/// Carpeta temporal propia de un test unitario; se borra al soltarla, tambien
/// si el test falla antes de acabar.
pub(crate) struct Carpeta(PathBuf);

impl std::ops::Deref for Carpeta {
    type Target = Path;
    fn deref(&self) -> &Path {
        &self.0
    }
}

impl AsRef<Path> for Carpeta {
    fn as_ref(&self) -> &Path {
        &self.0
    }
}

impl Drop for Carpeta {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Crea vacia `temp_dir/tc2-tests/{nombre}-{pid}` (nunca en la raiz de
/// `C:\`), borrando lo que quedara de otra ejecucion.
pub(crate) fn carpeta(nombre: &str) -> std::io::Result<Carpeta> {
    let ruta = std::env::temp_dir()
        .join("tc2-tests")
        .join(format!("{nombre}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&ruta);
    std::fs::create_dir_all(&ruta)?;
    Ok(Carpeta(ruta))
}

/// Configuracion de git aislada de la del usuario.
pub(crate) const CONFIG: &str = "[user]\n\tname = Prueba\n\temail = prueba@example.com\n[core]\n\tautocrlf = false\n[init]\n\tdefaultBranch = develop\n[commit]\n\tgpgsign = false\n[tag]\n\tgpgsign = false\n";

/// Entorno que hace que git lea solo `raiz/gitconfig`.
pub(crate) fn entorno(raiz: &Path) -> Vec<(OsString, OsString)> {
    vec![
        ("GIT_CONFIG_NOSYSTEM".into(), "1".into()),
        (
            "GIT_CONFIG_GLOBAL".into(),
            raiz.join("gitconfig").into_os_string(),
        ),
    ]
}

/// Escribe [`CONFIG`] en `raiz/gitconfig`, la que lee [`entorno`].
pub(crate) fn aislar(raiz: &Path) -> R<()> {
    std::fs::write(raiz.join("gitconfig"), CONFIG)?;
    Ok(())
}

/// git de sistema para preparar el escenario; devuelve stdout recortado.
pub(crate) fn sh(raiz: &Path, dir: &Path, args: &[&str]) -> R<String> {
    let s = Command::new("git")
        .current_dir(dir)
        .args(args)
        .envs(entorno(raiz))
        .env("LC_ALL", "C")
        .env("GIT_TERMINAL_PROMPT", "0")
        .output()?;
    if !s.status.success() {
        return Err(format!("git {args:?}: {}", String::from_utf8_lossy(&s.stderr)).into());
    }
    Ok(String::from_utf8_lossy(&s.stdout).trim().to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `sh` lee la configuracion que deja `aislar`, no la del usuario.
    #[test]
    fn sh_lee_la_configuracion_aislada() -> R<()> {
        let raiz = carpeta("git-prueba")?;
        aislar(&raiz)?;
        assert_eq!(
            sh(&raiz, &raiz, &["config", "user.email"])?,
            "prueba@example.com"
        );
        Ok(())
    }

    /// Un git que falla da `Err` con la orden en el mensaje, no un `Ok` vacio.
    #[test]
    fn sh_con_un_git_que_falla_da_error() -> R<()> {
        let raiz = carpeta("git-prueba-falla")?;
        aislar(&raiz)?;
        let r = sh(&raiz, &raiz, &["orden-que-no-existe"]);
        let e = r.err().ok_or("sh tenia que fallar")?;
        assert!(e.to_string().contains("orden-que-no-existe"), "{e}");
        Ok(())
    }

    /// 4D-30: `carpeta` deja la ruta vacia aunque quedara algo de otra
    /// ejecucion, y soltar la [`Carpeta`] la borra.
    #[test]
    fn carpeta_nace_vacia_y_se_borra_al_soltarla() -> R<()> {
        let ruta = {
            let d = carpeta("git-prueba-carpeta")?;
            std::fs::write(d.join("resto"), "x")?;
            d.to_path_buf()
        };
        assert!(!ruta.exists(), "{ruta:?} sigue tras soltar la Carpeta");
        std::fs::create_dir_all(&ruta)?;
        std::fs::write(ruta.join("resto"), "x")?;
        let d = carpeta("git-prueba-carpeta")?;
        assert!(d.is_dir());
        assert_eq!(std::fs::read_dir(&d)?.count(), 0);
        Ok(())
    }
}
