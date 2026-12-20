//! Cambios sin guardar en la carpeta montada de la rama de estado (TASK-229,
//! parte b del troceo de TASK-210).
//!
//! Si la persona cambia el principal a un commit en el que `tareas/` estaba
//! versionada en el codigo, git pisa en silencio sus ficheros: para el
//! principal estan ignorados (`/tareas/` en `exclude`). Aqui se detecta, sin
//! tocar nada, lo que falta o cambio en esa carpeta; `doctor`, `status` y
//! `board` lo avisan con el arreglo de [`SinGuardar::arreglo`].

use std::path::{Path, PathBuf};

use super::OP;
use super::lectura::carpetas_de_estado;
use crate::contrato::{Informe, Resultado};
use crate::git::{Git, Subcomando, exigir};
use crate::instalacion::Shell;

/// Como mucho, las rutas que el arreglo restaura de una vez; por encima se
/// manda a revisar con `git status` (no se compone una orden desmedida).
pub const MAX_RESTAURAR: usize = 20;

/// Lo que difiere del `HEAD` en la carpeta montada. Los ficheros nuevos
/// (`??`) no cuentan: son borradores legitimos, p. ej. antes de
/// `tc2 plan guardar`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SinGuardar {
    /// La carpeta montada.
    pub carpeta: PathBuf,
    /// Ficheros versionados que faltan en disco.
    pub borrados: Vec<String>,
    /// Ficheros versionados con cambios (una edicion a mano puede ser legitima).
    pub modificados: Vec<String>,
}

impl SinGuardar {
    /// Cuantos ficheros cuentan en el aviso.
    pub fn total(&self) -> usize {
        self.borrados.len() + self.modificados.len()
    }

    /// El arreglo no destructivo, como orden para `shell`: restaura solo lo
    /// borrado (como mucho [`MAX_RESTAURAR`] rutas) y, para lo modificado o si
    /// son demasiados, un `git status` de solo lectura. Nunca confirma, borra
    /// ni toca lo modificado o lo nuevo: un `M` puede ser una edicion a mano y
    /// restaurarlo no tiene vuelta. `--literal-pathspecs`: sin el, `restore`
    /// toma cada ruta como patron y `notas[1].md` pisaria tambien una edicion
    /// a mano de `notas1.md` (H1 de la ronda 1).
    pub fn arreglo(&self, shell: Shell) -> String {
        let carpeta = shell.comillas(&self.carpeta.display().to_string());
        let mut pasos = Vec::new();
        if !self.borrados.is_empty() && self.borrados.len() <= MAX_RESTAURAR {
            let rutas: Vec<String> = self.borrados.iter().map(|r| shell.comillas(r)).collect();
            pasos.push(format!(
                "git --literal-pathspecs -C {carpeta} restore --worktree -- {}",
                rutas.join(" ")
            ));
        }
        if !self.modificados.is_empty() || self.borrados.len() > MAX_RESTAURAR {
            pasos.push(format!("git -C {carpeta} status"));
        }
        shell.encadenar(&pasos)
    }
}

/// Lo que cambio en la carpeta montada, o `None` si no hay carpeta montada o
/// esta limpia. Solo lee (`GIT_OPTIONAL_LOCKS=0` en el puerto de git).
pub fn cambios_sin_guardar(git: &Git, dir: &Path) -> Result<Option<SinGuardar>, Informe> {
    let registradas = carpetas_de_estado(git, dir, OP)?;
    let Some(carpeta) = registradas.iter().find(|c| c.exists()).cloned() else {
        // Registrada y borrada a mano (prunable): no se puede comprobar, y
        // decir «limpia» seria falso (H7 de la ronda 1).
        return match registradas.first() {
            None => Ok(None),
            Some(_) => Err(Informe::nuevo(OP, Resultado::Error).con("motivo", "carpeta-ausente")),
        };
    };
    let s = exigir(
        git,
        &carpeta,
        OP,
        Subcomando::Status,
        &["--porcelain=v1", "-z"],
    )?;
    let (borrados, modificados) = clasificar(&s);
    if borrados.is_empty() && modificados.is_empty() {
        return Ok(None);
    }
    Ok(Some(SinGuardar {
        carpeta,
        borrados,
        modificados,
    }))
}

/// Separa la salida de `status --porcelain=v1 -z` en borrados y modificados
/// (funcion pura). Borrado es solo lo que falta en disco pero sigue en el
/// indice (`D` en la segunda columna): es lo unico que `restore --worktree`
/// recupera. Un borrado ya preparado (`D ` en el indice) y el resto, salvo
/// `??` y `!!` que se ignoran, son modificados: se revisan con `git status`
/// (H5). En un renombrado o una copia la entrada siguiente es la ruta de
/// origen y se salta.
fn clasificar(salida: &str) -> (Vec<String>, Vec<String>) {
    let mut borrados = Vec::new();
    let mut modificados = Vec::new();
    let mut entradas = salida.split('\0');
    while let Some(e) = entradas.next() {
        let mut c = e.chars();
        let (Some(x), Some(y)) = (c.next(), c.next()) else {
            continue;
        };
        let ruta = e.get(3..).unwrap_or_default().to_owned();
        if matches!(x, 'R' | 'C') || matches!(y, 'R' | 'C') {
            entradas.next();
        }
        match (x, y) {
            ('?', _) | ('!', _) => {}
            (' ' | 'M' | 'A' | 'T', 'D') => borrados.push(ruta),
            _ => modificados.push(ruta),
        }
    }
    (borrados, modificados)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clasifica_borrado_modificado_y_nuevo() {
        let (b, m) = clasificar(" D a/tarea.md\0 M b/tarea.md\0?? c.md\0MD e.md\0");
        assert_eq!(b, ["a/tarea.md", "e.md"]);
        assert_eq!(m, ["b/tarea.md"]);
    }

    /// H5: un borrado ya preparado en el indice no lo recupera
    /// `restore --worktree`: va con los modificados, a revisar.
    #[test]
    fn un_borrado_preparado_en_el_indice_se_revisa_no_se_restaura() {
        let (b, m) = clasificar("D  d.md\0");
        assert!(b.is_empty(), "{b:?}");
        assert_eq!(m, ["d.md"]);
    }

    #[test]
    fn un_renombrado_salta_el_origen() {
        let (b, m) = clasificar("R  nuevo.md\0viejo.md\0 D x.md\0");
        assert_eq!(b, ["x.md"]);
        assert_eq!(m, ["nuevo.md"]);
    }

    fn con(b: usize, m: &[&str]) -> SinGuardar {
        SinGuardar {
            carpeta: PathBuf::from("tareas"),
            borrados: (0..b).map(|i| format!("t{i}.md")).collect(),
            modificados: m.iter().map(|s| (*s).to_owned()).collect(),
        }
    }

    #[test]
    fn el_arreglo_solo_restaura_borrados_y_nunca_toca_lo_demas() {
        let a = con(1, &["editado.md"]).arreglo(Shell::Sh);
        assert!(
            a.contains("git --literal-pathspecs -C 'tareas' restore --worktree -- 't0.md'"),
            "{a}"
        );
        assert!(a.contains("status"), "{a}");
        for malo in ["commit", "add", "clean", "reset", "editado.md"] {
            assert!(!a.contains(malo), "{malo} en {a}");
        }
    }

    /// H4: el borde del tope. Con exactamente 20 se restaura; con 21, no.
    #[test]
    fn el_tope_restaura_veinte_y_no_veintiuno() {
        let veinte = con(MAX_RESTAURAR, &[]).arreglo(Shell::Sh);
        assert!(
            veinte.contains("restore") && !veinte.contains("status"),
            "{veinte}"
        );
        let veintiuno = con(MAX_RESTAURAR + 1, &[]).arreglo(Shell::Sh);
        assert!(!veintiuno.contains("restore"), "{veintiuno}");
    }

    #[test]
    fn con_mas_de_veinte_borrados_solo_se_manda_a_revisar() {
        let a = con(MAX_RESTAURAR + 1, &[]).arreglo(Shell::Sh);
        assert!(!a.contains("restore"), "{a}");
        assert!(a.contains("status"), "{a}");
    }
}
