//! `tc2 desinstalar` (TASK-078, F2-14): un test (o mas) por criterio.
//!
//! Seguridad: nada toca el HOME, el `~/.claude`, el registro ni el PATH de
//! esta maquina. El HOME, `LOCALAPPDATA` y el ejecutable son falsos, dentro
//! de la carpeta de la fixture (bajo `temp_dir`, que se borra al acabar), y
//! el PATH de usuario, los procesos y el autoborrado van por
//! `MaquinaEnMemoria`. El PATH real de Windows y el autoborrado de verdad
//! solo se prueban en CI (`.github/scripts/probar-instalador.sh`).

#![allow(clippy::panic, clippy::expect_used, clippy::unwrap_used)]

mod comun;

use std::path::{Path, PathBuf};

use comun::migrado::{
    CLAVES_VERDE, con_versionados_016, hash_simulado, oid, publicada, repo_aplicable,
};
use comun::{Fixture, escribir};
use tc2::contrato::Resultado;
use tc2::desinstalar::{Contexto, Hecho, MaquinaEnMemoria, Opciones, desinstalar};
use tc2::i18n::Idioma;
use tc2::instalacion::{Entorno, Sistema};
use tc2::{estado, git};

/// Bloque que escribe `install.sh` (su `printf`, con las constantes que el
/// test de `xtask` exige a `install.sh`).
fn bloque(dir: &str) -> String {
    format!(
        "\n{}\n{}*\":{dir}:\"*) ;; *) export PATH=\"{dir}:$PATH\" ;; esac\n{}\n",
        distribucion::MARCA_INICIO_PERFIL,
        distribucion::LINEA_PERFIL,
        distribucion::MARCA_FIN_PERFIL
    )
}

fn entorno(sistema: Sistema, home: &Path, exe: PathBuf) -> Entorno {
    Entorno {
        sistema,
        home: Some(home.to_path_buf()),
        local_app_data: Some(home.join("AppData").join("Local")),
        xdg_cache_home: None,
        install_dir: None,
        claude_config_dir: None,
        exe,
        pid: 4242,
    }
}

fn op(args: &[&str]) -> Opciones {
    let v: Vec<String> = args.iter().map(|s| (*s).to_owned()).collect();
    tc2::desinstalar::leer_opciones(&v).unwrap()
}

fn correr(e: &Entorno, dir: &Path, g: &git::Git, m: &MaquinaEnMemoria, args: &[&str]) -> Hecho {
    let c = Contexto {
        entorno: e,
        dir,
        git: g,
        maquina: m,
    };
    desinstalar(&op(args), &c)
}

fn stdout(h: &Hecho) -> String {
    h.salida_en(false, Idioma::Es).stdout
}

/// Las lineas de contrato de una salida (acciones y la final), sin los
/// avisos para la persona que van detras (TASK-231).
fn contrato(s: &tc2::Salida) -> Vec<&str> {
    s.stdout
        .lines()
        .filter(|l| l.starts_with("accion ") || l.starts_with("desinstalar "))
        .collect()
}

/// Las lineas de accion con `clase` (y su `decision`).
fn decisiones(h: &Hecho, clase: &str) -> Vec<&'static str> {
    h.acciones
        .iter()
        .filter(|a| a.clase == clase)
        .map(|a| a.decision.texto())
        .collect()
}

/// Lo que deja `install.sh` (Unix) en un HOME: el binario, un temporal de
/// cada clase, el bloque en `.profile` y `.bashrc`, la cache del lanzador y
/// el almacen de confianza (F5-6).
fn instalacion_unix(home: &Path) -> (PathBuf, String) {
    let bin = home.join(".local").join("bin");
    escribir(&bin, "tc2", "binario");
    escribir(&bin, ".tc2-2.0.0-77.descarga", "a medias");
    escribir(&bin, ".tc2.nuevo.88", "a medias");
    escribir(&bin, "otra-herramienta", "de la persona");
    let perfil = "# mio\nalias ll='ls -l'\n";
    let dir = bin.to_string_lossy().replace('\\', "/");
    escribir(home, ".profile", &format!("{perfil}{}", bloque(&dir)));
    escribir(home, ".bashrc", &format!("{perfil}{}", bloque(&dir)));
    escribir(home, ".zshrc", perfil);
    escribir(
        &home
            .join(".cache")
            .join("taskcodetwo")
            .join("cli")
            .join("2.0.0"),
        "tc2",
        "del lanzador",
    );
    // F5-6: el almacen de confianza local tambien se va.
    escribir(
        &home.join(".cache").join("taskcodetwo").join("confianza"),
        "0123.json",
        "{}",
    );
    (bin.join("tc2"), perfil.to_owned())
}

/// Lo que deja `install.ps1` (Windows) en un `LOCALAPPDATA`: el binario, el
/// `.old` de `actualizar --cli`, temporales y la cache del lanzador.
fn instalacion_windows(home: &Path) -> PathBuf {
    let raiz = home.join("AppData").join("Local").join("taskcodetwo");
    let bin = raiz.join("bin");
    escribir(&bin, "tc2.exe", "binario");
    escribir(&bin, "tc2.exe.old", "anterior");
    escribir(&bin, ".tc2-2.0.0-77.descarga", "a medias");
    escribir(&bin, ".tc2.nuevo.88.exe", "a medias");
    escribir(&raiz.join("cli").join("2.0.0"), "tc2.exe", "del lanzador");
    bin.join("tc2.exe")
}

/// Repo con la rama de estado montada y un worktree de tarea publicado.
fn repo_con_estado(f: &Fixture) -> (PathBuf, PathBuf) {
    let (bare, clon) = f.remoto_y_clon();
    let g = f.git();
    assert!(estado::montar(&g, &clon).resultado.es_exito());
    let i = git::crear_rama_y_worktree(&g, &clon, "TASK-001", "feature", "x", "origin/develop");
    assert!(i.resultado.es_exito(), "{}", i.linea());
    let wt = clon.join(".taskcodetwo").join("worktrees").join("TASK-001");
    f.crudo(&wt, &["push", "-q", "origin", "feature/task-001-x"]);
    // Una linea de la persona en exclude, que debe quedar.
    let ex = clon.join(".git").join("info").join("exclude");
    let mut t = std::fs::read_to_string(&ex).unwrap();
    t.push_str("/mio/\n");
    std::fs::write(&ex, t).unwrap();
    (bare, clon)
}

/// C1: `--simular` en los dos ambitos imprime una linea por accion con
/// ruta, clase, dueno y decision, sale 0 y no cambia ni un byte.
#[test]
fn simular_no_toca_nada() {
    let f = Fixture::nueva("desinstalar-simular");
    let (bare, clon) = repo_con_estado(&f);
    let home = f.raiz.join("home");
    let (exe, _) = instalacion_unix(&home);
    let _ = instalacion_windows(&home);
    escribir(
        &home.join(".claude"),
        "settings.json",
        "{\"statusLine\": {\"type\": \"command\", \"command\": \"tc2 estado --stdin\"}}\n",
    );
    let g = f.git();
    let antes = [
        comun::instantanea(&home, &[]),
        comun::instantanea(&clon, &[]),
        comun::instantanea(&bare, &[]),
    ];
    for sistema in [Sistema::Linux, Sistema::Windows] {
        let exe = if sistema == Sistema::Windows {
            home.join("AppData/Local/taskcodetwo/bin/tc2.exe")
        } else {
            exe.clone()
        };
        let e = entorno(sistema, &home, exe);
        let m = MaquinaEnMemoria {
            path: Some(format!(
                "C:\\otro;{}",
                home.join("AppData/Local/taskcodetwo/bin").display()
            ))
            .into(),
            ..MaquinaEnMemoria::default()
        };
        for args in [
            &["--maquina", "--simular"][..],
            &["--proyecto", "--simular"][..],
            &[
                "--proyecto",
                "--maquina",
                "--simular",
                "--config",
                "--borrar-tareas",
                "taskcodetwo/tareas",
            ][..],
        ] {
            let h = correr(&e, &clon, &g, &m, args);
            let s = h.salida_en(false, Idioma::Es);
            assert_eq!(s.codigo, 0, "{args:?}: {}{}", s.stdout, s.stderr);
            let lineas = contrato(&s);
            assert_eq!(lineas.len(), h.acciones.len() + 1, "{}", s.stdout);
            assert!(
                h.acciones.iter().any(|a| a.decision.texto() == "borra"),
                "{}",
                s.stdout
            );
            for l in &lineas[..lineas.len() - 1] {
                assert!(l.starts_with("accion ruta="), "{l}");
                for k in [" clase=", " dueno=", " decision="] {
                    assert!(l.contains(k), "{l}");
                }
            }
            assert!(
                lineas.last().unwrap().starts_with("desinstalar ok "),
                "{}",
                s.stdout
            );
            assert!(lineas.last().unwrap().contains(" simular=si"));
            assert!(m.borrados.borrow().is_empty());
        }
        assert!(m.path.borrow().as_deref().unwrap().contains("taskcodetwo"));
    }
    let despues = [
        comun::instantanea(&home, &[]),
        comun::instantanea(&clon, &[]),
        comun::instantanea(&bare, &[]),
    ];
    assert_eq!(antes, despues);
}

/// C2 (Unix): quita el binario, los temporales, el bloque de cada perfil
/// (el resto, byte a byte) y la cache del lanzador; lo de la persona queda.
#[test]
fn maquina_unix_quita_lo_suyo_y_deja_el_perfil_igual() {
    let f = Fixture::nueva("desinstalar-unix");
    let home = f.raiz.join("home");
    let (exe, perfil) = instalacion_unix(&home);
    let e = entorno(Sistema::Linux, &home, exe.clone());
    let m = MaquinaEnMemoria::default();
    let h = correr(&e, &f.raiz, &f.git(), &m, &["--maquina"]);
    assert_eq!(h.informe.resultado, Resultado::Ok, "{}", stdout(&h));
    let bin = home.join(".local").join("bin");
    assert!(!exe.exists());
    assert!(!bin.join(".tc2-2.0.0-77.descarga").exists());
    assert!(!bin.join(".tc2.nuevo.88").exists());
    assert!(
        bin.join("otra-herramienta").is_file(),
        "lo de la persona se queda"
    );
    for p in [".profile", ".bashrc", ".zshrc"] {
        assert_eq!(
            std::fs::read_to_string(home.join(p)).unwrap(),
            perfil,
            "{p}"
        );
    }
    assert!(!home.join(".cache").join("taskcodetwo").exists());
    assert!(home.join(".cache").is_dir());
    assert!(
        m.borrados.borrow().is_empty(),
        "en Unix se borra en el momento"
    );
}

/// C2 y C8 (Windows, con la maquina en memoria): quita `.old`, temporales,
/// la entrada del PATH de usuario (las demas intactas) y la cache; el
/// binario en marcha lo borra un auxiliar al salir, con su carpeta.
#[test]
fn maquina_windows_path_y_autoborrado() {
    let f = Fixture::nueva("desinstalar-windows");
    let home = f.raiz.join("home");
    let exe = instalacion_windows(&home);
    let bin = exe.parent().unwrap().to_path_buf();
    let raiz = bin.parent().unwrap().to_path_buf();
    // F5-6: el almacen de confianza local en `%LOCALAPPDATA%\taskcodetwo`.
    escribir(&raiz.join("confianza"), "0123.json", "{}");
    let e = entorno(Sistema::Windows, &home, exe.clone());
    let path = format!(
        "C:\\otro;%LOCALAPPDATA%\\taskcodetwo\\bin;;%SYSTEMROOT%\\x;{}\\",
        bin.display()
    );
    let m = MaquinaEnMemoria {
        path: Some(path).into(),
        ..MaquinaEnMemoria::default()
    };
    let h = correr(&e, &f.raiz, &f.git(), &m, &["--maquina"]);
    assert_eq!(h.informe.resultado, Resultado::Ok, "{}", stdout(&h));
    assert_eq!(
        m.path.borrow().as_deref(),
        Some("C:\\otro;;%SYSTEMROOT%\\x")
    );
    assert!(!bin.join("tc2.exe.old").exists());
    assert!(!bin.join(".tc2-2.0.0-77.descarga").exists());
    assert!(!bin.join(".tc2.nuevo.88.exe").exists());
    assert!(!raiz.join("cli").exists());
    assert!(!raiz.join("confianza").exists());
    assert!(stdout(&h).contains("clase=confianza dueno=taskcodetwo decision=borra"));
    // El binario en marcha: auxiliar que espera al PID y borra.
    let b = m.borrados.borrow();
    assert_eq!(b.len(), 1);
    assert_eq!(b[0].pid, 4242);
    assert_eq!(b[0].ficheros, vec![exe.clone()]);
    assert_eq!(b[0].dirs, vec![bin.clone(), raiz.clone()]);
    assert!(stdout(&h).contains("clase=binario dueno=taskcodetwo decision=borra motivo=al-salir"));
}

/// C8: si otro proceso ejecuta el binario, `pendiente motivo=en-uso` y ni el
/// binario, ni su `.old`, ni su carpeta, ni su entrada del PATH se tocan.
#[test]
fn binario_en_uso_por_otro_queda_pendiente_sin_nada_a_medias() {
    let f = Fixture::nueva("desinstalar-en-uso");
    let home = f.raiz.join("home");
    let exe = instalacion_windows(&home);
    let bin = exe.parent().unwrap().to_path_buf();
    let e = entorno(Sistema::Windows, &home, exe.clone());
    let path = format!("C:\\otro;{}", bin.display());
    let m = MaquinaEnMemoria {
        path: Some(path.clone()).into(),
        en_uso: vec![exe.clone()],
        ..MaquinaEnMemoria::default()
    };
    let antes = comun::instantanea(&bin, &[]);
    let h = correr(&e, &f.raiz, &f.git(), &m, &["--maquina"]);
    let s = h.salida_en(false, Idioma::Es);
    assert_eq!(s.codigo, 3, "{}", s.stdout);
    // Revision 1, IMP-1 de calidad: la linea final y el diagnostico nombran
    // el binario, no el temporal ni el `.old` del grupo.
    let fin = *contrato(&s).last().unwrap();
    assert_eq!(
        h.informe.valor("ruta"),
        Some(exe.display().to_string().as_str())
    );
    assert!(fin.contains("motivo=en-uso ruta="), "{fin}");
    assert!(
        s.stderr.contains(&format!("{} esta en uso", exe.display())),
        "{}",
        s.stderr
    );
    assert!(s.stdout.contains("decision=pendiente motivo=en-uso"));
    assert_eq!(comun::instantanea(&bin, &[]), antes);
    assert_eq!(m.path.borrow().as_deref(), Some(path.as_str()));
    assert!(m.borrados.borrow().is_empty());
    // Lo demas si se quito.
    assert!(!bin.parent().unwrap().join("cli").exists());
    // Revision 1, MEN-1 de calidad: la carpeta raiz no sale `borra` (el
    // binario sigue ahi; solo su carpeta, pendiente con el grupo) y el
    // resumen solo cuenta lo que se borra.
    assert_eq!(decisiones(&h, "carpeta"), vec!["pendiente"]);
    assert!(fin.contains(" borra=1 "), "{fin}");
}

/// Revision 1, IMP-2 de calidad (C8): con `TC2_INSTALL_DIR` en uso y el
/// directorio por defecto, cada uno con su entrada en el PATH, la del en uso
/// se queda y la otra se quita sobre el PATH real (no sobre uno ya
/// recortado): sin revertir el PATH del grupo en uso, la aplicacion falla.
#[test]
fn dos_directorios_en_el_path_con_uno_en_uso() {
    let f = Fixture::nueva("desinstalar-dos-dirs");
    let home = f.raiz.join("home");
    let defecto = instalacion_windows(&home);
    let dir_defecto = defecto.parent().unwrap().to_path_buf();
    let propio = f.raiz.join("mio").join("bin");
    escribir(&propio, "tc2.exe", "binario");
    let exe = propio.join("tc2.exe");
    let mut e = entorno(Sistema::Windows, &home, exe.clone());
    e.install_dir = Some(propio.clone());
    let m = MaquinaEnMemoria {
        path: Some(format!(
            r"C:\a;{};{};C:\b",
            propio.display(),
            dir_defecto.display()
        ))
        .into(),
        en_uso: vec![exe.clone()],
        ..MaquinaEnMemoria::default()
    };
    let h = correr(&e, &f.raiz, &f.git(), &m, &["--maquina"]);
    assert_eq!(h.informe.resultado, Resultado::Rechazada, "{}", stdout(&h));
    assert_eq!(h.informe.valor("motivo"), Some("en-uso"));
    assert_eq!(
        m.path.borrow().clone(),
        Some(format!(r"C:\a;{};C:\b", propio.display()))
    );
    assert!(exe.is_file());
    assert!(
        !defecto.exists(),
        "el del directorio por defecto si se quita"
    );
}

/// C3: la status line se quita solo si su `command` es el de la 2.0; la de
/// la 0.16 y una ajena quedan identicas byte a byte.
#[test]
fn status_line_solo_la_de_la_2() {
    let f = Fixture::nueva("desinstalar-status");
    for (texto, se_quita, dueno) in [
        (
            "{\n  \"model\": \"x\",\n  \"statusLine\": {\n    \"type\": \"command\",\n    \"command\": \"tc2 estado --stdin\"\n  },\n  \"env\": {}\n}\n",
            true,
            "taskcodetwo",
        ),
        (
            "{\n  \"statusLine\": {\"type\": \"command\", \"command\": \"taskctl estado --stdin\"}\n}\n",
            false,
            "taskcode-016",
        ),
        (
            "{\"statusLine\":{\"type\":\"command\",\"command\":\"npx ccstatusline tc2 estado --stdin\"}}",
            false,
            "ajeno",
        ),
    ] {
        let home = f.raiz.join(format!("home-{dueno}"));
        escribir(&home.join(".claude"), "settings.json", texto);
        let e = entorno(Sistema::Linux, &home, home.join("x").join("tc2"));
        let h = correr(
            &e,
            &f.raiz,
            &f.git(),
            &MaquinaEnMemoria::default(),
            &["--maquina"],
        );
        let ahora = std::fs::read_to_string(home.join(".claude").join("settings.json")).unwrap();
        let a = h
            .acciones
            .iter()
            .find(|a| a.clase == "status-line")
            .unwrap();
        assert_eq!(a.dueno, dueno);
        if se_quita {
            assert_eq!(ahora, "{\n  \"model\": \"x\",\n  \"env\": {}\n}\n");
            assert_eq!(a.decision.texto(), "borra");
        } else {
            assert_eq!(ahora, texto);
            assert_eq!(a.decision.texto(), "conserva");
            assert_eq!(h.informe.resultado, Resultado::SinCambios);
        }
    }
}

/// C4: los hooks nunca se editan; uno que nombra `tc2` se lista como aviso.
#[test]
fn hooks_nunca_se_editan_y_se_avisa() {
    let f = Fixture::nueva("desinstalar-hooks");
    let home = f.raiz.join("home");
    let texto = "{\"hooks\":{\"Stop\":[{\"hooks\":[{\"type\":\"command\",\"command\":\"tc2 guardar x\"},{\"type\":\"command\",\"command\":\"otro\"}]}]},\"statusLine\":{\"type\":\"command\",\"command\":\"tc2 estado --stdin\"}}";
    escribir(&home.join(".claude"), "settings.json", texto);
    let e = entorno(Sistema::Linux, &home, home.join("x").join("tc2"));
    let h = correr(
        &e,
        &f.raiz,
        &f.git(),
        &MaquinaEnMemoria::default(),
        &["--maquina"],
    );
    let ahora = std::fs::read_to_string(home.join(".claude").join("settings.json")).unwrap();
    // Solo se va la status line; la clave hooks queda igual.
    assert_eq!(
        ahora,
        "{\"hooks\":{\"Stop\":[{\"hooks\":[{\"type\":\"command\",\"command\":\"tc2 guardar x\"},{\"type\":\"command\",\"command\":\"otro\"}]}]}}"
    );
    assert_eq!(decisiones(&h, "hook"), vec!["conserva"]);
    let s = h.salida_en(false, Idioma::Es);
    assert!(
        s.stdout
            .contains("clase=hook dueno=ajeno decision=conserva motivo=nombra-tc2")
    );
    assert!(s.stdout.contains("nunca edita los hooks"), "{}", s.stdout);
    // Sin status line: el settings con hooks ajenos queda identico.
    let solo_hooks = "{\"hooks\":{\"Stop\":[{\"hooks\":[{\"type\":\"command\",\"command\":\"/x/tc2.exe guardar\"}]}]}}\n";
    escribir(&home.join(".claude"), "settings.json", solo_hooks);
    let h = correr(
        &e,
        &f.raiz,
        &f.git(),
        &MaquinaEnMemoria::default(),
        &["--maquina"],
    );
    assert_eq!(
        std::fs::read_to_string(home.join(".claude").join("settings.json")).unwrap(),
        solo_hooks
    );
    assert_eq!(h.informe.resultado, Resultado::SinCambios);
}

/// C5: quita el worktree de estado y el de tarea (limpio y publicado), sus
/// registros, `.taskcodetwo/`, `.git/taskcodetwo/` y las lineas propias de
/// `exclude`; el remoto queda igual.
#[test]
fn proyecto_quita_worktrees_comun_y_exclude_sin_tocar_el_remoto() {
    let f = Fixture::nueva("desinstalar-proyecto");
    let (bare, clon) = repo_con_estado(&f);
    let remoto_antes = f.crudo(&clon, &["ls-remote", "origin"]);
    let e = entorno(Sistema::Linux, &f.raiz.join("home"), f.raiz.join("tc2"));
    let h = correr(
        &e,
        &clon,
        &f.git(),
        &MaquinaEnMemoria::default(),
        &["--proyecto"],
    );
    assert_eq!(h.informe.resultado, Resultado::Ok, "{}", stdout(&h));
    assert_eq!(decisiones(&h, "worktree-estado"), vec!["borra"]);
    assert_eq!(decisiones(&h, "worktree-tarea"), vec!["borra"]);
    let wts = f.crudo(&clon, &["worktree", "list", "--porcelain"]);
    assert_eq!(
        wts.lines().filter(|l| l.starts_with("worktree ")).count(),
        1,
        "{wts}"
    );
    assert!(!clon.join("tareas").exists());
    assert!(!clon.join(".taskcodetwo").exists());
    assert!(!clon.join(".git").join("taskcodetwo").exists());
    let wt_reg = clon.join(".git").join("worktrees");
    // Vacia o inexistente.
    assert!(comun::instantanea(&wt_reg, &[]).is_empty());
    let ex = std::fs::read_to_string(clon.join(".git").join("info").join("exclude")).unwrap();
    assert!(
        !ex.contains("/.taskcodetwo/worktrees/") && !ex.contains("/tareas/"),
        "{ex}"
    );
    assert!(ex.ends_with("/mio/\n"), "{ex}");
    assert_eq!(f.crudo(&clon, &["ls-remote", "origin"]), remoto_antes);
    assert!(!f.crudo(&bare, &["ls-remote", "."]).is_empty());
    // La rama de estado local y la de la tarea se conservan.
    f.crudo(
        &clon,
        &["rev-parse", "--verify", "refs/heads/taskcodetwo/tareas"],
    );
    f.crudo(
        &clon,
        &["rev-parse", "--verify", "refs/heads/feature/task-001-x"],
    );
}

/// C5: un worktree de tarea con commits sin publicar (o cambios) deja todo
/// `rechazada` sin tocar nada.
#[test]
fn worktree_de_tarea_sin_publicar_rechaza_sin_tocar_nada() {
    let f = Fixture::nueva("desinstalar-rechazada");
    let (bare, clon) = repo_con_estado(&f);
    let wt = clon.join(".taskcodetwo").join("worktrees").join("TASK-001");
    escribir(&wt, "nuevo.txt", "x\n");
    f.crudo(&wt, &["add", "nuevo.txt"]);
    f.crudo(&wt, &["commit", "-q", "-m", "sin publicar"]);
    let antes = [
        comun::instantanea(&clon, &[]),
        comun::instantanea(&bare, &[]),
    ];
    let e = entorno(Sistema::Linux, &f.raiz.join("home"), f.raiz.join("tc2"));
    let h = correr(
        &e,
        &clon,
        &f.git(),
        &MaquinaEnMemoria::default(),
        &["--proyecto", "--config"],
    );
    let s = h.salida_en(false, Idioma::Es);
    assert_eq!(s.codigo, 3, "{}", s.stdout);
    assert!(
        s.stdout
            .lines()
            .last()
            .unwrap()
            .contains("motivo=sin-publicar")
    );
    assert_eq!(
        [
            comun::instantanea(&clon, &[]),
            comun::instantanea(&bare, &[])
        ],
        antes
    );
    // Con cambios sin guardar, igual.
    escribir(&wt, "otro.txt", "y\n");
    f.crudo(&wt, &["push", "-q", "origin", "feature/task-001-x"]);
    let h = correr(
        &e,
        &clon,
        &f.git(),
        &MaquinaEnMemoria::default(),
        &["--proyecto"],
    );
    assert_eq!(h.informe.valor("motivo"), Some("cambios-sin-guardar"));
}

/// C6: la config de la 2.0 y `personas.yml` solo se borran con `--config`;
/// la de la 0.16 nunca.
#[test]
fn config_solo_con_la_opcion() {
    let f = Fixture::nueva("desinstalar-config");
    let (_bare, clon) = f.remoto_y_clon();
    escribir(&clon, ".taskcode/config.yml", "---\nformato: 2\n");
    escribir(&clon, ".taskcode/personas.yml", "---\npersonas: []\n");
    let e = entorno(Sistema::Linux, &f.raiz.join("home"), f.raiz.join("tc2"));
    let g = f.git();
    let m = MaquinaEnMemoria::default();
    let h = correr(&e, &clon, &g, &m, &["--proyecto"]);
    assert_eq!(decisiones(&h, "config"), vec!["conserva", "conserva"]);
    assert!(stdout(&h).contains("decision=conserva motivo=sin-config"));
    assert!(clon.join(".taskcode/config.yml").is_file());
    let h = correr(&e, &clon, &g, &m, &["--proyecto", "--config"]);
    assert_eq!(decisiones(&h, "config"), vec!["borra", "borra"]);
    assert!(!clon.join(".taskcode/config.yml").exists());
    assert!(!clon.join(".taskcode/personas.yml").exists());
    // La de la 0.16 (sin formato 2) se queda aun con --config.
    escribir(&clon, ".taskcode/config.yml", "modo_flujo: automatico\n");
    // Revision 1, IMP-2 de rust: y con ella `personas.yml`, compartido.
    escribir(&clon, ".taskcode/personas.yml", "---\npersonas: []\n");
    let h = correr(&e, &clon, &g, &m, &["--proyecto", "--config"]);
    assert_eq!(decisiones(&h, "config"), vec!["conserva", "conserva"]);
    assert!(h.acciones.iter().all(|a| a.dueno == "taskcode-016"));
    assert_eq!(
        std::fs::read_to_string(clon.join(".taskcode/config.yml")).unwrap(),
        "modo_flujo: automatico\n"
    );
    assert!(clon.join(".taskcode/personas.yml").is_file());
    // Revision 1, MEN-4 de calidad: la reconoce `config::leer`, tambien con
    // un comentario detras de `formato: 2`.
    escribir(&clon, ".taskcode/config.yml", "---\nformato: 2 # version\n");
    let h = correr(&e, &clon, &g, &m, &["--proyecto", "--config", "--simular"]);
    assert_eq!(decisiones(&h, "config"), vec!["borra", "borra"]);
}

/// TASK-117: una config de la 2.0 (`formato: 2`) con el esquema roto no se
/// borra con `--config`: queda para la persona, con la orden en stderr.
#[test]
fn config_formato_2_rota_queda_para_la_persona() {
    let f = Fixture::nueva("desinstalar-config-rota");
    let (_bare, clon) = f.remoto_y_clon();
    let rota = "---\nformato: 2\nclave_que_no_existe: 1\n";
    escribir(&clon, ".taskcode/config.yml", rota);
    let e = entorno(Sistema::Linux, &f.raiz.join("home"), f.raiz.join("tc2"));
    let h = correr(
        &e,
        &clon,
        &f.git(),
        &MaquinaEnMemoria::default(),
        &["--proyecto", "--config"],
    );
    let s = h.salida_en(false, Idioma::Es);
    assert_eq!(
        std::fs::read_to_string(clon.join(".taskcode/config.yml")).unwrap(),
        rota
    );
    assert!(
        s.stdout.contains(
            "clase=config dueno=taskcodetwo decision=persona motivo=config-invalida orden=rm%20-rf%20"
        ),
        "{}",
        s.stdout
    );
    assert!(
        s.stdout.contains("rm -rf '") && s.stdout.contains("config.yml'"),
        "{}",
        s.stdout
    );
}

/// TASK-117 (criterio 5): las rutas y ordenes de la salida llevan un solo
/// separador, el del sistema, aunque lleguen con `/` mezclados (como
/// `LOCALAPPDATA` o el ejecutable leidos del entorno). El sufijo `#...` de
/// un miembro de `settings.json` no es ruta.
#[test]
fn rutas_con_un_solo_separador() {
    let f = Fixture::nueva("desinstalar-separador");
    let home = f.raiz.join("home");
    let sistema = Sistema::actual();
    // Fuera de los instaladores: su linea lleva una orden con la ruta.
    let exe = home.join("otro/sitio").join(sistema.binario());
    escribir(exe.parent().unwrap(), sistema.binario(), "fuera");
    if sistema == Sistema::Windows {
        let _ = instalacion_windows(&home);
    } else {
        let _ = instalacion_unix(&home);
    }
    escribir(
        &home.join(".claude"),
        "settings.json",
        "{\"statusLine\": {\"type\": \"command\", \"command\": \"tc2 estado --stdin\"}}\n",
    );
    let mut e = entorno(sistema, &home, exe);
    e.local_app_data = Some(home.join("AppData/Local"));
    let h = correr(
        &e,
        &f.raiz,
        &f.git(),
        &MaquinaEnMemoria::default(),
        &["--maquina", "--simular"],
    );
    let otro = if cfg!(windows) { '/' } else { '\\' };
    for a in &h.acciones {
        for texto in std::iter::once(a.ruta.as_str()).chain(a.orden.as_deref()) {
            let ruta = texto.split('#').next().unwrap();
            assert!(!ruta.contains(otro), "{texto}\n{}", stdout(&h));
        }
    }
    assert!(
        h.acciones
            .iter()
            .any(|a| a.motivo.as_deref() == Some("fuera-de-los-instaladores") && a.orden.is_some()),
        "{}",
        stdout(&h)
    );
}

/// TASK-117 (criterio 6): el gitconfig de las fixtures apaga el
/// mantenimiento y el gc automaticos, que en macOS creaban
/// `.git/objects/maintenance.lock` mientras se tomaba una instantanea.
#[test]
fn la_fixture_desactiva_el_mantenimiento_automatico() {
    let f = Fixture::nueva("desinstalar-mantenimiento");
    let valor = |clave: &str| f.crudo(&f.raiz, &["config", "--get", clave]);
    assert_eq!(valor("maintenance.auto").trim(), "false");
    assert_eq!(valor("gc.auto").trim(), "0");
}

/// Revision 1, MEN-3: lanzado desde dentro de un worktree que se va a
/// quitar, o con un worktree bloqueado (`git worktree lock`), `rechazada`
/// sin tocar nada.
#[test]
fn worktree_bloqueado_o_carpeta_actual_dentro_rechaza() {
    let f = Fixture::nueva("desinstalar-dentro");
    let (bare, clon) = repo_con_estado(&f);
    let wt = clon.join(".taskcodetwo").join("worktrees").join("TASK-001");
    let e = entorno(Sistema::Linux, &f.raiz.join("home"), f.raiz.join("tc2"));
    let g = f.git();
    let m = MaquinaEnMemoria::default();
    let antes = [
        comun::instantanea(&clon, &[]),
        comun::instantanea(&bare, &[]),
    ];
    let h = correr(&e, &wt, &g, &m, &["--proyecto"]);
    assert_eq!(h.informe.resultado, Resultado::Rechazada, "{}", stdout(&h));
    assert_eq!(h.informe.valor("motivo"), Some("carpeta-actual-dentro"));
    assert!(h.acciones.iter().all(|a| a.decision.texto() != "borra"));
    assert_eq!(
        [
            comun::instantanea(&clon, &[]),
            comun::instantanea(&bare, &[])
        ],
        antes
    );
    f.crudo(&clon, &["worktree", "lock", wt.to_str().unwrap()]);
    let antes = [
        comun::instantanea(&clon, &[]),
        comun::instantanea(&bare, &[]),
    ];
    let h = correr(&e, &clon, &g, &m, &["--proyecto"]);
    assert_eq!(h.informe.valor("motivo"), Some("worktree-bloqueado"));
    assert_eq!(
        [
            comun::instantanea(&clon, &[]),
            comun::instantanea(&bare, &[])
        ],
        antes
    );
    f.crudo(&clon, &["worktree", "unlock", wt.to_str().unwrap()]);
}

/// Revision 1, MEN-2 de calidad: `--borrar-tareas` con commits locales sin
/// publicar en la rama de estado avisa y deja el sha para recuperarlos.
#[test]
fn rama_de_estado_adelantada_avisa_con_el_sha() {
    let f = Fixture::nueva("desinstalar-adelantada");
    let (_bare, clon) = repo_con_estado(&f);
    let tareas = clon.join("tareas");
    escribir(&tareas, "local.md", "solo local\n");
    f.crudo(&tareas, &["add", "local.md"]);
    f.crudo(&tareas, &["commit", "-q", "-m", "solo local"]);
    let sha = f.crudo(&tareas, &["rev-parse", "HEAD"]).trim().to_owned();
    let e = entorno(Sistema::Linux, &f.raiz.join("home"), f.raiz.join("tc2"));
    let h = correr(
        &e,
        &clon,
        &f.git(),
        &MaquinaEnMemoria::default(),
        &[
            "--proyecto",
            "--simular",
            "--borrar-tareas",
            "taskcodetwo/tareas",
        ],
    );
    let s = h.salida_en(false, Idioma::Es);
    assert!(
        s.stdout.contains(&format!(
            "clase=rama-estado dueno=taskcodetwo decision=borra motivo=adelantada-del-remoto sha={sha}"
        )),
        "{}",
        s.stdout
    );
    assert!(
        s.stdout
            .contains(&format!("git branch taskcodetwo/tareas {sha}")),
        "{}",
        s.stdout
    );
}

/// Revision 1, MEN-5 de rust: un `tc2` que no es el nuestro en
/// `~/.local/bin` se queda como `ajeno`. TASK-117: este no arranca (no es
/// ejecutable), y la linea lo dice.
#[test]
fn un_tc2_ajeno_no_se_borra() {
    let f = Fixture::nueva("desinstalar-ajeno");
    let home = f.raiz.join("home");
    let bin = home.join(".local").join("bin");
    escribir(&bin, "tc2", "#!/bin/sh\necho otro\n");
    let e = entorno(Sistema::Linux, &home, f.raiz.join("otro").join("tc2"));
    let h = correr(
        &e,
        &f.raiz,
        &f.git(),
        &MaquinaEnMemoria::default(),
        &["--maquina"],
    );
    assert!(bin.join("tc2").is_file());
    assert!(
        stdout(&h).contains("clase=binario dueno=ajeno decision=conserva motivo=no-arranca"),
        "{}",
        stdout(&h)
    );
    assert_eq!(h.informe.resultado, Resultado::SinCambios);
}

/// Entorno del sistema anfitrion con `install_dir/tc2[.exe]`, copia de
/// `origen`. La fixture va en `target/tmp` (antivirus, ver `en_target`).
fn con_binario_instalado(f: &Fixture, origen: &Path) -> (Entorno, PathBuf) {
    let sistema = Sistema::actual();
    let dir = f.raiz.join("instalado");
    std::fs::create_dir_all(&dir).unwrap();
    let bin = dir.join(sistema.binario());
    std::fs::copy(origen, &bin).unwrap();
    let mut e = entorno(
        sistema,
        &f.raiz.join("home"),
        f.raiz.join("otro").join(sistema.binario()),
    );
    e.install_dir = Some(dir);
    (e, bin)
}

/// TASK-117: un binario llamado `tc2` que arranca y no es `tc2` (el propio
/// ejecutable de este test: a `version --json` responde libtest con una
/// opcion desconocida y sale 101) se queda como `ajeno` con `no-es-tc2`.
#[test]
fn un_tc2_ajeno_que_arranca_no_se_borra() {
    let f = Fixture::en_target("desinstalar-ajeno-arranca");
    let (e, bin) = con_binario_instalado(&f, &std::env::current_exe().unwrap());
    let h = correr(
        &e,
        &f.raiz,
        &f.git(),
        &MaquinaEnMemoria::default(),
        &["--maquina"],
    );
    assert!(bin.is_file());
    assert!(
        stdout(&h).contains("clase=binario dueno=ajeno decision=conserva motivo=no-es-tc2"),
        "{}",
        stdout(&h)
    );
}

/// TASK-117: la rama positiva de `es_tc2`: un `tc2` de verdad en
/// `TC2_INSTALL_DIR` (que no es el que se ejecuta) es nuestro y se borra.
#[test]
fn un_tc2_de_verdad_en_install_dir_se_borra() {
    let f = Fixture::en_target("desinstalar-tc2-de-verdad");
    let (e, bin) = con_binario_instalado(&f, Path::new(comun::BINARIO));
    let h = correr(
        &e,
        &f.raiz,
        &f.git(),
        &MaquinaEnMemoria::default(),
        &["--maquina", "--simular"],
    );
    assert!(bin.is_file(), "con --simular no se borra");
    assert!(
        stdout(&h).contains("clase=binario dueno=taskcodetwo decision=borra"),
        "{}",
        stdout(&h)
    );
}

/// C7: la rama local de estado solo con `--borrar-tareas <nombre exacto>`;
/// la remota nunca: se imprime el `git push --delete` para la persona.
#[test]
fn rama_local_solo_con_borrar_tareas_y_la_remota_nunca() {
    let f = Fixture::nueva("desinstalar-rama");
    let (_bare, clon) = repo_con_estado(&f);
    let remoto_antes = f.crudo(&clon, &["ls-remote", "origin"]);
    let e = entorno(Sistema::Linux, &f.raiz.join("home"), f.raiz.join("tc2"));
    let g = f.git();
    let m = MaquinaEnMemoria::default();
    let h = correr(&e, &clon, &g, &m, &["--proyecto"]);
    assert_eq!(decisiones(&h, "rama-estado"), vec!["conserva"]);
    assert_eq!(decisiones(&h, "rama-remota"), vec!["conserva"]);
    f.crudo(
        &clon,
        &["rev-parse", "--verify", "refs/heads/taskcodetwo/tareas"],
    );
    // Otro nombre: uso, sin tocar nada.
    let s = tc2::ejecutar(["desinstalar", "--proyecto", "--borrar-tareas", "tareas"]);
    assert_eq!(s.codigo, 2);
    assert!(s.stdout.contains("motivo=rama-no-coincide"));
    let h = correr(
        &e,
        &clon,
        &g,
        &m,
        &["--proyecto", "--borrar-tareas", "taskcodetwo/tareas"],
    );
    assert_eq!(h.informe.resultado, Resultado::Ok, "{}", stdout(&h));
    assert_eq!(decisiones(&h, "rama-estado"), vec!["borra"]);
    let s = h.salida_en(false, Idioma::Es);
    assert!(s.stdout.contains(
        "clase=rama-remota dueno=taskcodetwo decision=persona orden=git%20push%20origin%20--delete%20taskcodetwo/tareas"
    ));
    assert!(
        s.stdout
            .contains("git push origin --delete taskcodetwo/tareas")
    );
    let local = f.crudo(&clon, &["for-each-ref", "refs/heads/taskcodetwo/"]);
    assert!(local.is_empty(), "{local}");
    assert_eq!(f.crudo(&clon, &["ls-remote", "origin"]), remoto_antes);
}

/// C9: en modo plugin o gestor el binario no se borra y la linea lleva la
/// orden exacta que lo quita.
#[test]
fn plugin_y_gestor_no_borran_el_binario() {
    let f = Fixture::nueva("desinstalar-modos");
    let home = f.raiz.join("home");
    let cli = home.join(".cache").join("taskcodetwo").join("cli");
    escribir(&cli.join("2.0.0"), "tc2", "del plugin");
    escribir(&cli.join("1.9.0"), "tc2", "vieja");
    escribir(
        &home.join(".claude").join("plugins"),
        "installed_plugins.json",
        "{\"version\":2,\"plugins\":{\"taskcodetwo@taskcodetwo\":[{\"scope\":\"user\"}]}}",
    );
    let exe = cli.join("2.0.0").join("tc2");
    let e = entorno(Sistema::Linux, &home, exe.clone());
    let h = correr(
        &e,
        &f.raiz,
        &f.git(),
        &MaquinaEnMemoria::default(),
        &["--maquina"],
    );
    let s = h.salida_en(false, Idioma::Es);
    assert!(exe.is_file(), "el binario del plugin no se borra");
    assert!(
        !cli.join("1.9.0").exists(),
        "las otras versiones de la cache si"
    );
    assert!(s.stdout.contains(
        "clase=binario dueno=plugin decision=persona orden=claude%20plugin%20uninstall%20taskcodetwo@taskcodetwo%20--scope%20user"
    ), "{}", s.stdout);
    assert!(s.stdout.contains("clase=cache-cli dueno=taskcodetwo decision=persona motivo=en-uso-por-el-plugin orden=rm%20-rf"));
    assert!(
        s.stdout
            .contains("claude plugin uninstall taskcodetwo@taskcodetwo --scope user")
    );
    // Gestor: cargo.
    let exe = home.join(".cargo").join("bin").join("tc2");
    escribir(exe.parent().unwrap(), "tc2", "de cargo");
    let e = entorno(Sistema::Linux, &home, exe.clone());
    let h = correr(
        &e,
        &f.raiz,
        &f.git(),
        &MaquinaEnMemoria::default(),
        &["--maquina"],
    );
    assert!(exe.is_file());
    assert!(stdout(&h).contains(
        "clase=binario dueno=gestor decision=persona motivo=cargo orden=cargo%20uninstall%20tc2"
    ));
}

/// C10: con la huella de la 0.16 en el HOME falso y en el repo, todo eso
/// queda identico byte a byte, aun con `--config` y `--borrar-tareas`.
#[test]
fn huella_de_la_016_intacta() {
    let f = Fixture::nueva("desinstalar-016");
    let (_bare, clon) = f.remoto_y_clon();
    escribir(&clon, ".taskcode/config.yml", "modo_flujo: automatico\n");
    escribir(&clon, ".taskcode/doctor-deploy.yml", "desactivados: []\n");
    escribir(&clon, "tareas/ROADMAP.md", "# Roadmap\n");
    f.crudo(&clon, &["add", "."]);
    f.crudo(&clon, &["commit", "-q", "-m", "0.16"]);
    let c016 = clon.join(".git").join("taskcode");
    escribir(&c016, "puertas.log", "verde\n");
    escribir(&c016, "gitflow/gitflow.log", "start\n");
    escribir(
        &clon.join(".git").join("taskcodetwo"),
        "identidad.yml",
        "---\n",
    );
    // La marca de sincronizacion de F3-5b tambien es de la 2.0: se va con
    // la carpeta propia.
    escribir(
        &clon.join(".git").join("taskcodetwo"),
        tc2::huella::FICHERO_SINCRONIZACION,
        "1800000000\n",
    );
    let home = f.raiz.join("home");
    let claude = home.join(".claude");
    escribir(
        &claude,
        "settings.json",
        "{\"statusLine\":{\"type\":\"command\",\"command\":\"taskctl estado --stdin\"}}",
    );
    escribir(
        &claude.join("plugins"),
        "installed_plugins.json",
        "{\"version\":2,\"plugins\":{\"taskcode-plugin@taskcode-marketplace\":[{\"scope\":\"user\"}]}}",
    );
    escribir(
        &claude.join("plugins/cache/taskcode-marketplace/taskcode-plugin/0.16.1/bin"),
        "taskctl",
        "0.16",
    );
    let (exe, _) = instalacion_unix(&home);
    let huella = || {
        [
            comun::instantanea(&c016, &[]),
            comun::instantanea(&clon.join(".taskcode"), &[]),
            comun::instantanea(&clon.join("tareas"), &[]),
            comun::instantanea(&claude, &[]),
        ]
    };
    let antes = huella();
    let e = entorno(Sistema::Linux, &home, exe);
    let h = correr(
        &e,
        &clon,
        &f.git(),
        &MaquinaEnMemoria::default(),
        &[
            "--proyecto",
            "--maquina",
            "--config",
            "--borrar-tareas",
            "taskcodetwo/tareas",
        ],
    );
    assert_eq!(h.informe.resultado, Resultado::Ok, "{}", stdout(&h));
    assert_eq!(huella(), antes);
    assert!(!clon.join(".git").join("taskcodetwo").exists());
    assert!(
        stdout(&h).contains("dueno=taskcode-016 decision=conserva motivo=desinstalacion-f9-10")
    );
}

/// C11: una segunda ejecucion responde `sin-cambios`.
#[test]
fn segunda_ejecucion_sin_cambios() {
    let f = Fixture::nueva("desinstalar-dos-veces");
    let (_bare, clon) = repo_con_estado(&f);
    let home = f.raiz.join("home");
    let (exe, _) = instalacion_unix(&home);
    escribir(
        &home.join(".claude"),
        "settings.json",
        "{\"statusLine\":{\"type\":\"command\",\"command\":\"tc2 estado --stdin\"}}",
    );
    let e = entorno(Sistema::Linux, &home, exe);
    let g = f.git();
    let m = MaquinaEnMemoria::default();
    let todo = [
        "--proyecto",
        "--maquina",
        "--config",
        "--borrar-tareas",
        "taskcodetwo/tareas",
    ];
    let h = correr(&e, &clon, &g, &m, &todo);
    assert_eq!(h.informe.resultado, Resultado::Ok, "{}", stdout(&h));
    let h = correr(&e, &clon, &g, &m, &todo);
    let s = h.salida_en(false, Idioma::Es);
    assert_eq!(s.codigo, 0);
    assert!(
        contrato(&s)
            .last()
            .unwrap()
            .starts_with("desinstalar sin-cambios "),
        "{}",
        s.stdout
    );
    // Y en Windows (maquina en memoria), tras el autoborrado.
    let home = f.raiz.join("home-w");
    let exe = instalacion_windows(&home);
    let e = entorno(Sistema::Windows, &home, exe.clone());
    let m = MaquinaEnMemoria {
        path: Some(format!("{}", exe.parent().unwrap().display())).into(),
        ..MaquinaEnMemoria::default()
    };
    assert_eq!(
        correr(&e, &clon, &g, &m, &["--maquina"]).informe.resultado,
        Resultado::Ok
    );
    // Lo que haria el auxiliar.
    std::fs::remove_dir_all(home.join("AppData/Local/taskcodetwo")).unwrap();
    assert_eq!(
        correr(&e, &clon, &g, &m, &["--maquina"]).informe.resultado,
        Resultado::SinCambios
    );
}

/// Un proyecto de la 0.16 migrado de verdad (TASK-093a): el de
/// `actualizar_proyecto` con lo versionado de la 0.2x y su `.git/taskcode/`,
/// migrado y publicado con `tc2 actualizar --plan`. Devuelve el clon, la
/// base de la migracion y la punta de la rama de estado (su commit de
/// formato 2).
fn migrado(f: &Fixture) -> (PathBuf, String, String) {
    let (repo, ruta, _) = repo_aplicable(f);
    con_versionados_016(f, &repo);
    let base = oid(f, &repo, "HEAD");
    let h = hash_simulado(f, &repo, &["--config", &ruta]);
    let (c, out, err) = comun::correr(
        &repo,
        f.entorno(),
        &["actualizar", "--plan", &h, "--config", &ruta],
    );
    let m = publicada(f, &repo, &h, CLAVES_VERDE, (c, &out, &err));
    let estado = m["estado"].as_str().unwrap().to_owned();
    (repo, base, estado)
}

/// La carpeta comun de git de `repo`, como la ve `tc2` (no la de la
/// fixture: en Windows pueden diferir en los nombres cortos).
fn comun_de(f: &Fixture, repo: &Path) -> PathBuf {
    let s = f.crudo(
        repo,
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
    );
    PathBuf::from(s.trim())
}

/// `p` como lo escribe la linea `accion` (las rutas de prueba no llevan
/// nada que escapar).
fn r(p: &Path) -> String {
    let s = Sistema::actual().ruta(p);
    assert!(!s.contains(['%', ' ']), "{s}");
    s
}

/// Las ramas que no se tocan (C2): `develop`, la de estado y su remota en
/// el clon y en el bare, y los commits de `git log -- tareas` en `develop`
/// y de la rama de estado.
fn ramas_y_tareas(f: &Fixture, repo: &Path) -> [String; 4] {
    let pat = [
        "refs/heads/develop",
        "refs/heads/taskcodetwo/tareas",
        "refs/remotes/origin/taskcodetwo/tareas",
    ];
    [
        f.refs(repo, &pat),
        f.refs(&f.raiz.join("remoto.git"), &pat),
        f.crudo(repo, &["log", "--format=%H", "develop", "--", "tareas"]),
        f.crudo(repo, &["rev-list", "taskcodetwo/tareas"]),
    ]
}

/// T7 de TASK-093a (C4): `--taskcode --proyecto --simular --desde <base>` lista
/// cada cosa que borraria y donde quedo su dato: cada fichero de
/// `.git/taskcode/` con `dato=legado a=<migracion>:legado/git-taskcode/<x>`,
/// `cadena.lock` con `dato=regenerado`, sus carpetas, `logs/` y `.claude/`
/// del proyecto, y lo versionado de tipo legado para la persona con `git
/// rm`. La lista, escrita a mano; no cambia ni un byte (con `.git`).
#[test]
fn simular_taskcode_lista_cada_cosa_y_donde_quedo_su_dato() {
    let f = Fixture::nueva("desinstalar-taskcode-simular");
    let (repo, base, m) = migrado(&f);
    escribir(&repo, "logs/x.log", "log\n");
    escribir(&repo, ".claude/settings.json", "{}\n");
    escribir(&repo, ".git/taskcode/cadena.lock", "");
    let antes = comun::instantanea(&repo, &[]);
    let e = entorno(Sistema::Linux, &f.raiz.join("home"), f.raiz.join("tc2"));
    let h = correr(
        &e,
        &repo,
        &f.git(),
        &MaquinaEnMemoria::default(),
        &["--taskcode", "--proyecto", "--desde", &base, "--simular"],
    );
    assert_eq!(
        comun::instantanea(&repo, &[]),
        antes,
        "--simular ha escrito"
    );
    let comun = comun_de(&f, &repo);
    let principal = comun.parent().unwrap().to_path_buf();
    let gt = comun.join("taskcode");
    let local = |x: &str, dato: &str| {
        format!(
            "accion ruta={} clase=git-taskcode dueno=taskcode-016 decision=borra dato={dato}{}",
            r(&gt.join(x)),
            if dato == "legado" {
                format!(" a={m}:legado/git-taskcode/{x}")
            } else {
                String::new()
            }
        )
    };
    let versionado = |x: &str| {
        format!(
            "accion ruta={} clase=versionado dueno=taskcode-016 decision=persona motivo=versionado orden=git%20rm%20--%20'{x}' dato=legado a={m}:legado/{x}",
            r(&principal.join(x))
        )
    };
    let mut esperado = vec![
        local("cadena.lock", "regenerado"),
        local("freno-ultimo-verde.json", "legado"),
        local("gitflow/gitflow-2026-11-16.log", "legado"),
        local("progreso-contador", "legado"),
        local("progreso.json", "legado"),
        local("puertas.log", "legado"),
        format!(
            "accion ruta={} clase=carpeta dueno=taskcode-016 decision=borra",
            r(&gt.join("gitflow"))
        ),
        format!(
            "accion ruta={} clase=carpeta dueno=taskcode-016 decision=borra",
            r(&gt)
        ),
        format!(
            "accion ruta={} clase=carpeta dueno=proyecto decision=conserva dato=del-proyecto",
            r(&principal.join("logs"))
        ),
        format!(
            "accion ruta={} clase=carpeta dueno=proyecto decision=conserva dato=del-proyecto",
            r(&principal.join(".claude"))
        ),
    ];
    for x in [
        ".taskcode/doctor-deploy.yml",
        "docs/BOARD.md",
        "docs/INDEX.md",
        "docs/METRICAS.md",
        "docs/doctor-deploy/informe.md",
        "docs/doctor-deploy/sub/a.json",
        "docs/registro-puertas.md",
    ] {
        esperado.push(versionado(x));
    }
    esperado.push(
        "desinstalar ok ambito=proyecto simular=si borra=8 conserva=2 persona=7 pendiente=0"
            .to_owned(),
    );
    let s = h.salida_en(false, Idioma::Es);
    assert_eq!(contrato(&s), esperado, "{}", s.stdout);
    assert_eq!(s.codigo, 0);
    assert!(
        s.stdout
            .contains("quitalo tu con: git rm -- 'docs/BOARD.md'"),
        "{}",
        s.stdout
    );
}

/// Ronda 1 de TASK-093a (H1 de calidad): un versionado que cambio tras
/// migrar (`docs/BOARD.md` con un commit nuevo) ya no es su copia del
/// legado: se conserva con `motivo=distinto-del-legado` y sin `git rm`; los
/// demas siguen para la persona.
#[test]
fn versionado_distinto_del_legado_se_conserva() {
    let f = Fixture::nueva("desinstalar-taskcode-distinto");
    let (repo, base, m) = migrado(&f);
    escribir(&repo, "docs/BOARD.md", "# Board cambiado tras migrar\n");
    f.crudo(&repo, &["commit", "-q", "-a", "-m", "board tras migrar"]);
    let e = entorno(Sistema::Linux, &f.raiz.join("home"), f.raiz.join("tc2"));
    let h = correr(
        &e,
        &repo,
        &f.git(),
        &MaquinaEnMemoria::default(),
        &["--taskcode", "--proyecto", "--desde", &base, "--simular"],
    );
    let principal = comun_de(&f, &repo).parent().unwrap().to_path_buf();
    let s = h.salida_en(false, Idioma::Es);
    let board = format!("accion ruta={} ", r(&principal.join("docs/BOARD.md")));
    let lineas: Vec<&str> = s.stdout.lines().filter(|l| l.starts_with(&board)).collect();
    assert_eq!(
        lineas,
        [format!(
            "{board}clase=versionado dueno=taskcode-016 decision=conserva motivo=distinto-del-legado dato=legado a={m}:legado/docs/BOARD.md"
        )],
        "{}",
        s.stdout
    );
    assert_eq!(
        contrato(&s).last().copied(),
        Some("desinstalar ok ambito=proyecto simular=si borra=7 conserva=1 persona=6 pendiente=0"),
        "{}",
        s.stdout
    );
}

/// T1 y T3 de TASK-093a (C1 y C2): en un proyecto migrado, `--taskcode
/// --proyecto --desde <base>` borra `.git/taskcode/` entero (tambien
/// `cadena.lock`) y deja `logs/` y `.claude/` igual y lo versionado en su
/// sitio (lo quita la persona); `develop`, la rama de estado y su remota no
/// se mueven, `git log -- tareas` es el mismo y `actualizar --informe` sigue
/// en `perdidos=0`.
#[test]
fn desinstalar_taskcode_proyecto_sin_rastro_y_sin_perder_tareas() {
    let f = Fixture::nueva("desinstalar-taskcode-proyecto");
    let (repo, base, _) = migrado(&f);
    escribir(&repo, "logs/x.log", "log\n");
    escribir(&repo, ".claude/settings.json", "{}\n");
    escribir(&repo, ".git/taskcode/cadena.lock", "");
    let del_proyecto = || {
        [
            comun::instantanea(&repo.join("logs"), &[]),
            comun::instantanea(&repo.join(".claude"), &[]),
            comun::instantanea(&repo.join("docs"), &[]),
        ]
    };
    let (proyecto, ramas) = (del_proyecto(), ramas_y_tareas(&f, &repo));
    assert!(repo.join(".git/taskcode/puertas.log").is_file());
    let e = entorno(Sistema::Linux, &f.raiz.join("home"), f.raiz.join("tc2"));
    let h = correr(
        &e,
        &repo,
        &f.git(),
        &MaquinaEnMemoria::default(),
        &["--taskcode", "--proyecto", "--desde", &base],
    );
    let s = h.salida_en(false, Idioma::Es);
    assert_eq!(ramas_y_tareas(&f, &repo), ramas, "{}{}", s.stdout, s.stderr);
    assert_eq!(s.codigo, 0, "{}{}", s.stdout, s.stderr);
    assert_eq!(
        contrato(&s).last().copied(),
        Some("desinstalar ok ambito=proyecto borra=8 conserva=2 persona=7 pendiente=0"),
        "{}",
        s.stdout
    );
    assert!(!repo.join(".git/taskcode").exists(), "{}", s.stdout);
    assert_eq!(del_proyecto(), proyecto);
    assert!(repo.join("docs/BOARD.md").is_file());
    let (c, out, err) = comun::correr(
        &repo,
        f.entorno(),
        &["actualizar", "--informe", "--desde", &base],
    );
    assert_eq!(c, Some(0), "{out}{err}");
    assert!(
        out.ends_with(" locales=0 cambiados=0 perdidos=0\n"),
        "{out}"
    );
}

/// T4 y T5 de TASK-093a (C3): sin el informe sin perdida en verde, `--taskcode
/// --proyecto` sale `rechazada` (3) con una sola linea `clase=informe` y el
/// motivo del informe, sin tocar nada (con `.git`, `.git/taskcode/`
/// incluido), tambien con `--simular`: una base sin migracion
/// (`sin-migracion`), una que no es un commit (`desde`) y una clave quitada
/// de un `tarea.md` en la rama de estado (`perdidos`).
#[test]
fn informe_no_verde_rechaza_sin_tocar_nada() {
    let f = Fixture::nueva("desinstalar-taskcode-no-verde");
    let (repo, base, estado) = migrado(&f);
    let e = entorno(Sistema::Linux, &f.raiz.join("home"), f.raiz.join("tc2"));
    let rechaza = |desde: &str, motivo: &str| {
        for simular in [true, false] {
            let antes = comun::instantanea(&repo, &[]);
            let mut args = vec!["--taskcode", "--proyecto", "--desde", desde];
            if simular {
                args.push("--simular");
            }
            let h = correr(&e, &repo, &f.git(), &MaquinaEnMemoria::default(), &args);
            let s = h.salida_en(false, Idioma::Es);
            assert_eq!(
                comun::instantanea(&repo, &[]),
                antes,
                "{motivo}: ha escrito"
            );
            assert_eq!(s.codigo, 3, "{}{}", s.stdout, s.stderr);
            let sim = if simular { " simular=si" } else { "" };
            assert_eq!(
                s.stdout,
                format!(
                    "accion ruta={desde} clase=informe dueno=taskcode-016 decision=conserva motivo={motivo}\ndesinstalar rechazada ambito=proyecto{sim} borra=0 conserva=1 persona=0 pendiente=0 motivo={motivo} ruta={desde}\n"
                )
            );
            assert!(
                s.stderr.contains(&format!(
                    "el informe sin perdida de la migracion de {desde} no esta en verde ({motivo})"
                )),
                "{}",
                s.stderr
            );
        }
        assert!(repo.join(".git/taskcode/puertas.log").is_file());
    };
    let previa = oid(&f, &repo, &format!("{base}^"));
    rechaza(&previa, "sin-migracion");
    rechaza("no-existe", "desde");
    // Una clave quitada en la rama de estado (la tecnica de
    // `informe_nombra_lo_perdido`).
    let wt = repo.join("tareas");
    let tarea = "TASK-002/tarea.md";
    let md = std::fs::read_to_string(wt.join(tarea)).unwrap();
    let sin = md.replacen("sprint: 3\n", "", 1);
    assert_ne!(sin, md);
    escribir(&wt, tarea, &sin);
    f.crudo(&wt, &["commit", "-q", "--amend", "-a", "--no-edit"]);
    assert_ne!(oid(&f, &repo, "taskcodetwo/tareas"), estado);
    rechaza(&base, "perdidos");
}

/// Sin ambito, `uso`; y la orden esta en la linea de ordenes.
#[test]
fn sin_ambito_es_uso() {
    let s = tc2::ejecutar(["desinstalar"]);
    assert_eq!(s.codigo, 2);
    assert_eq!(s.stdout, "desinstalar uso motivo=sin-ambito\n");
    let s = tc2::ejecutar_en(
        Idioma::En,
        ["desinstalar", "--json", "--maquina", "--config"],
    );
    assert_eq!(s.codigo, 2);
    assert!(s.stdout.contains("\"motivo\":\"opcion-de-proyecto\""));
}

/// TASK-231 (criterio 1, friccion 5): un `desinstalar` que acaba bien con
/// acciones para la persona sale con codigo 0 y stderr vacio: la orden a
/// ejecutar (el aviso) va en stdout tras la linea final, y con `--json`, en
/// `avisos_persona`.
#[test]
fn desinstalar_ok_con_acciones_de_la_persona_no_escribe_en_stderr() {
    let f = Fixture::nueva("desinstalar-sin-stderr");
    let home = f.raiz.join("home");
    let cli = home.join(".cache").join("taskcodetwo").join("cli");
    escribir(&cli.join("2.0.0"), "tc2", "del plugin");
    escribir(
        &home.join(".claude").join("plugins"),
        "installed_plugins.json",
        "{\"version\":2,\"plugins\":{\"taskcodetwo@taskcodetwo\":[{\"scope\":\"user\"}]}}",
    );
    let e = entorno(Sistema::Linux, &home, cli.join("2.0.0").join("tc2"));
    let h = correr(
        &e,
        &f.raiz,
        &f.git(),
        &MaquinaEnMemoria::default(),
        &["--maquina"],
    );
    let aviso = "claude plugin uninstall taskcodetwo@taskcodetwo --scope user";
    let s = h.salida_en(false, Idioma::Es);
    assert_eq!((s.codigo, s.stderr.as_str()), (0, ""), "{}", s.stdout);
    let lineas: Vec<&str> = s.stdout.lines().collect();
    let fin = lineas.iter().position(|l| l.starts_with("desinstalar ok "));
    let aviso_en = lineas
        .iter()
        .position(|l| l.contains(aviso) && !l.starts_with("accion "));
    assert!(
        fin < aviso_en,
        "el aviso va tras la linea final: {}",
        s.stdout
    );
    let j = h.salida_en(true, Idioma::Es);
    assert_eq!(j.stderr, "", "{}", j.stdout);
    let ultima = j.stdout.lines().last().unwrap();
    assert!(ultima.contains("\"avisos_persona\":["), "{ultima}");
}
