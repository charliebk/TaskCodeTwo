//! Repo de juguete con una orden de verificacion que deja un testigo fuera
//! del repo (F5-6, TASK-046): si el fichero de `TESTIGO` existe, se
//! ejecuto algo del repo. Lo usan `tests/verificar.rs` y, sobre un clon con
//! remoto, `tests/seguridad.rs` (TASK-067a lo saca de `verificar.rs`).

use std::ffi::OsString;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Output, Stdio};

use super::{Fixture, escribir, texto, volcado};

pub const CLAVE: &str = "verificacion.comando";

/// Un `ExitStatus` con ese codigo, para devolver como un `Output` lo que
/// salio de una orden que se llamo dentro del proceso.
fn estado_de_salida(codigo: u8) -> std::process::ExitStatus {
    #[cfg(windows)]
    {
        std::os::windows::process::ExitStatusExt::from_raw(u32::from(codigo))
    }
    #[cfg(unix)]
    {
        std::os::unix::process::ExitStatusExt::from_raw(i32::from(codigo) << 8)
    }
}

/// Un repo de juguete con su carpeta de datos propia.
pub struct Caso {
    pub fx: Fixture,
    pub repo: PathBuf,
    pub datos: PathBuf,
    pub testigo: PathBuf,
    /// Entorno base de cada `tc2` (el de la fixture, o con el remoto).
    pub entorno: Vec<(OsString, OsString)>,
}

/// Lo que hace el script `paso` que llama el principal: salir bien, en rojo
/// con un codigo, o tardar mas que cualquier timeout de los tests.
#[derive(Clone, Copy)]
pub enum Paso {
    Verde,
    Rojo(u8),
    Lento,
    /// Rojo (codigo 6) tras escribir `LINEA-1` .. `LINEA-30`.
    Lineas,
}

pub fn cuerpo_paso(p: Paso) -> String {
    if cfg!(windows) {
        match p {
            Paso::Verde => "@exit /b 0\r\n".into(),
            Paso::Rojo(c) => format!("@echo FALLO-DEL-PASO\r\n@exit /b {c}\r\n"),
            Paso::Lento => "@ping -n 8 127.0.0.1 > nul\r\n@exit /b 0\r\n".into(),
            Paso::Lineas => "@for /L %%i in (1,1,30) do @echo LINEA-%%i\r\n@exit /b 6\r\n".into(),
        }
    } else {
        match p {
            Paso::Verde => "true\n".into(),
            Paso::Rojo(c) => format!("echo FALLO-DEL-PASO\nexit {c}\n"),
            Paso::Lento => "sleep 7\n".into(),
            Paso::Lineas => "for i in $(seq 1 30); do echo LINEA-$i; done\nexit 6\n".into(),
        }
    }
}

/// Ruta del script `paso`, que solo se alcanza por `%~dp0` desde el
/// principal.
pub fn ruta_paso() -> &'static str {
    if cfg!(windows) {
        "scripts/lib/paso.bat"
    } else {
        "scripts/lib/paso.sh"
    }
}

/// Config del proyecto: la orden nombra solo el script principal.
pub fn config(extra_orden: &str, rapida: Option<u32>, completa: u32) -> String {
    config_con(extra_orden, rapida, completa, None, "'incluido/*.cfg'")
}

/// Como [`config`], con otra shell y otros globs de `confianza_incluye`.
pub fn config_con(
    extra_orden: &str,
    rapida: Option<u32>,
    completa: u32,
    shell: Option<&str>,
    incluye: &str,
) -> String {
    let (comando, por_defecto) = if cfg!(windows) {
        (format!(r"scripts\verificar.bat{extra_orden}"), "cmd")
    } else {
        (format!("sh scripts/verificar.sh{extra_orden}"), "sh")
    };
    let shell = shell.unwrap_or(por_defecto);
    let rapida = rapida
        .map(|t| format!("    rapida: {{timeout: {t}}}\n"))
        .unwrap_or_default();
    format!(
        "---\nformato: 2\nverificacion:\n  comando: '{comando}'\n  shell: '{shell}'\n  perfiles:\n{rapida}    completa: {{timeout: {completa}, runner: {{github: linux}}}}\nconfianza_incluye: [{incluye}]\n"
    )
}

impl Caso {
    pub fn nuevo(nombre: &str) -> Self {
        let fx = Fixture::nueva(nombre);
        let repo = fx.raiz.join("repo");
        let datos = fx.raiz.join("datos");
        let testigo = fx.raiz.join("testigo");
        fx.crudo(&fx.raiz, &["init", "-q", "-b", "develop", "repo"]);
        let entorno = fx.entorno();
        Self {
            fx,
            repo,
            datos,
            testigo,
            entorno,
        }
    }

    /// Caso sobre el clon `repo` de la fixture, cuyos `tc2` llevan
    /// `entorno` (TASK-067a: el remoto por el ssh falso).
    pub fn sobre(fx: Fixture, repo: PathBuf, entorno: Vec<(OsString, OsString)>) -> Self {
        let datos = fx.raiz.join("datos");
        let testigo = fx.raiz.join("testigo");
        Self {
            fx,
            repo,
            datos,
            testigo,
            entorno,
        }
    }

    /// Escribe y commitea la config, el principal, el `paso` y el fichero de
    /// `confianza_incluye`.
    pub fn proyecto(&self, paso: Paso) {
        if cfg!(windows) {
            escribir(
                &self.repo,
                "scripts/verificar.bat",
                "@echo off\r\necho %TC2_PERFIL%> \"%TESTIGO%\"\r\ncall \"%~dp0lib\\paso.bat\"\r\nexit /b %ERRORLEVEL%\r\n",
            );
        } else {
            // En sh, `%~dp0` solo aparece en el comentario: el cierre lo
            // resuelve igual (la PoC A1 de F1-8 sigue tokens, no la shell).
            escribir(
                &self.repo,
                "scripts/verificar.sh",
                "echo \"$TC2_PERFIL\" > \"$TESTIGO\"\n# %~dp0lib/paso.sh\n. \"$(dirname \"$0\")/lib/paso.sh\"\n",
            );
        }
        escribir(&self.repo, ruta_paso(), &cuerpo_paso(paso));
        escribir(&self.repo, "incluido/a.cfg", "valor=1\n");
        escribir(
            &self.repo,
            ".taskcode/config.yml",
            &config("", Some(60), 600),
        );
        self.fx.crudo(&self.repo, &["add", "-A"]);
        self.fx
            .crudo(&self.repo, &["commit", "-q", "-m", "proyecto"]);
    }

    pub fn tc2(&self, dir: &Path, args: &[&str], stdin: Option<&str>) -> Output {
        let mut c = super::orden_tc2();
        c.args(args)
            .current_dir(dir)
            .envs(self.entorno.clone())
            .env("LOCALAPPDATA", &self.datos)
            .env("XDG_CACHE_HOME", &self.datos)
            .env("TESTIGO", &self.testigo)
            .stdin(if stdin.is_some() {
                Stdio::piped()
            } else {
                Stdio::null()
            })
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let mut hijo = c.spawn().expect("lanzar tc2");
        if let Some(s) = stdin {
            hijo.stdin.take().unwrap().write_all(s.as_bytes()).unwrap();
        }
        hijo.wait_with_output().expect("esperar a tc2")
    }

    pub fn verificar(&self, perfil: &str) -> Output {
        self.tc2(&self.repo, &["verificar", "--perfil", perfil], None)
    }

    pub fn hook(&self, activo: bool) -> Output {
        let json = format!(
            "{{\"session_id\":\"abc\",\"cwd\":\"x\",\"hook_event_name\":\"Stop\",\"stop_hook_active\":{activo}}}"
        );
        self.tc2(
            &self.repo,
            &["verificar", "--perfil", "rapida", "--hook"],
            Some(&json),
        )
    }

    /// Lo que hace la persona con `tc2 confiar verificacion.comando`, dentro
    /// del proceso de la prueba (TASK-248): el binario solo confia a una
    /// persona con terminal y token, asi que el arnes llama a
    /// `tc2::confianza::confiar_clave` con el almacen de `datos` y devuelve
    /// lo que habria salido (codigo, linea, diagnostico y aviso de globs).
    /// Ninguna variable de escape en el binario.
    pub fn confiar_como_persona(&self) -> Output {
        use tc2::i18n::Idioma;
        let almacen = self.almacen();
        let i = match tc2::confianza::confiar_clave(&self.repo, &almacen, CLAVE) {
            Ok(i) | Err(i) => i,
        };
        let s = i.salida_en(false, Idioma::Es);
        let aviso = tc2::confianza::aviso_globs(&i, Idioma::Es).filter(|_| s.codigo == 0);
        let s = s.con_avisos(&aviso.into_iter().collect::<Vec<_>>(), false);
        Output {
            status: estado_de_salida(s.codigo),
            stdout: s.stdout.into_bytes(),
            stderr: s.stderr.into_bytes(),
        }
    }

    /// El almacen de confianza de `datos`, el que usa el binario de
    /// [`Caso::tc2`].
    pub fn almacen(&self) -> PathBuf {
        tc2::confianza::almacen(&tc2::instalacion::Entorno::de_variables(
            tc2::instalacion::Sistema::actual(),
            PathBuf::from("tc2"),
            0,
            |k| match k {
                "LOCALAPPDATA" | "XDG_CACHE_HOME" => Some(self.datos.display().to_string()),
                _ => None,
            },
        ))
        .expect("almacen de confianza")
    }

    pub fn confiar(&self) {
        let o = self.confiar_como_persona();
        assert_eq!(o.status.code(), Some(0), "{}", volcado(&o));
        assert!(texto(&o.stdout).starts_with("confiar ok clave=verificacion.comando"));
    }

    /// Si se ejecuto el comando del proyecto (y lo deja listo para la
    /// siguiente comprobacion).
    pub fn se_ejecuto(&self) -> bool {
        let si = self.testigo.exists();
        let _ = std::fs::remove_file(&self.testigo);
        si
    }
}
