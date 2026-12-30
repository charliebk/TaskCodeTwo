//! F5-6 (TASK-046): `tc2 confiar` y `tc2 verificar --perfil <p> [--hook]`
//! contra repos git temporales reales, sin mocks, con el binario compilado y
//! un `LOCALAPPDATA`/`XDG_CACHE_HOME` propio de cada test (el almacen de
//! confianza nunca es el de la maquina).
//!
//! Las ordenes del proyecto son scripts triviales (nunca `cargo`): `cmd` y
//! `.bat` en Windows, `sh` y `.sh` en el resto. Escriben en el fichero de
//! `TESTIGO` (fuera del repo) el perfil que reciben: si existe, se ejecuto
//! algo del repo.
//!
//! El test pesado (P1, presupuesto de 1 s) esta ignorado; se lanza a mano:
//!
//! ```text
//! cargo test -p tc2 --release --test verificar -- --ignored --nocapture
//! ```

#![allow(clippy::panic, clippy::expect_used, clippy::unwrap_used)]

mod comun;

use std::path::Path;
use std::process::Output;
use std::time::{Duration, Instant, SystemTime};

use comun::verificacion::{CLAVE, Caso, Paso, config, config_con, cuerpo_paso, ruta_paso};
use comun::{escribir, texto, valor, volcado};

/// Valor de una clave de la linea de contrato.
fn clave(o: &Output, k: &str) -> Option<String> {
    valor(&texto(&o.stdout), k).map(str::to_owned)
}

/// Cambia el `mtime` sin tocar el contenido.
fn tocar(ruta: &Path, segundos: u64) {
    let f = std::fs::File::options().write(true).open(ruta).unwrap();
    f.set_modified(SystemTime::now() + Duration::from_secs(segundos))
        .unwrap();
}

/// P3 — criterio 2: sin confianza no se ejecuta nada del repo y el aviso
/// dice que hacer; tras `tc2 confiar`, si.
#[test]
fn sin_confianza_no_se_ejecuta_nada_y_tras_confiar_si() {
    let c = Caso::nuevo("verificar-p3");
    c.proyecto(Paso::Verde);
    let o = c.verificar("rapida");
    assert_eq!(o.status.code(), Some(3), "{}", volcado(&o));
    assert_eq!(clave(&o, "motivo").as_deref(), Some("sin-confianza"));
    assert_eq!(clave(&o, "confianza").as_deref(), Some("nunca"));
    assert!(
        texto(&o.stderr).contains("`tc2 confiar verificacion.comando`"),
        "{}",
        volcado(&o)
    );
    assert!(!c.se_ejecuto(), "se ejecuto la orden sin confianza");

    c.confiar();
    let o = c.verificar("rapida");
    assert_eq!(o.status.code(), Some(0), "{}", volcado(&o));
    assert_eq!(clave(&o, "resultado").as_deref(), Some("verde"));
    assert_eq!(clave(&o, "confianza").as_deref(), Some("confiado"));
    assert_eq!(
        std::fs::read_to_string(&c.testigo).unwrap().trim(),
        "rapida",
        "TC2_PERFIL"
    );
    assert!(c.se_ejecuto());

    // En rojo, codigo distinto de 0 y el codigo del comando en la linea.
    escribir(&c.repo, ruta_paso(), &cuerpo_paso(Paso::Rojo(3)));
    c.confiar();
    let o = c.verificar("rapida");
    assert_eq!(o.status.code(), Some(3), "{}", volcado(&o));
    assert_eq!(clave(&o, "motivo").as_deref(), Some("rojo"));
    assert_eq!(clave(&o, "codigo").as_deref(), Some("3"));
}

/// P4 — criterio 2: con la orden confiada, cambiar un script del cierre
/// (alcanzado por `%~dp0`), un fichero de `confianza_incluye` o la orden da
/// `cambiado` y no se ejecuta; volver al contenido original da `confiado`.
#[test]
fn cambiar_cierre_globs_u_orden_da_cambiado_y_volver_da_confiado() {
    let c = Caso::nuevo("verificar-p4");
    c.proyecto(Paso::Verde);
    c.confiar();
    let config_original = config("", Some(60), 600);
    // Otra shell con la misma orden tambien cambia lo que se ejecuta (la
    // shell entra en la huella; no hace falta que este instalada: no se lanza).
    let otra_shell = if cfg!(windows) { "pwsh" } else { "bash" };
    let cambios: [(&str, String, String); 4] = [
        (
            ruta_paso(),
            cuerpo_paso(Paso::Verde),
            cuerpo_paso(Paso::Rojo(0)),
        ),
        ("incluido/a.cfg", "valor=1\n".into(), "valor=2\n".into()),
        (
            ".taskcode/config.yml",
            config_original.clone(),
            config(" --otra", Some(60), 600),
        ),
        (
            ".taskcode/config.yml",
            config_original.clone(),
            config_con("", Some(60), 600, Some(otra_shell), "'incluido/*.cfg'"),
        ),
    ];
    for (ruta, original, cambiado) in &cambios {
        escribir(&c.repo, ruta, cambiado);
        let o = c.verificar("rapida");
        assert_eq!(o.status.code(), Some(3), "{ruta}: {}", volcado(&o));
        assert_eq!(
            clave(&o, "confianza").as_deref(),
            Some("cambiado"),
            "{ruta}: {}",
            volcado(&o)
        );
        assert!(texto(&o.stderr).contains("`tc2 confiar verificacion.comando`"));
        assert!(!c.se_ejecuto(), "{ruta}: se ejecuto con el cierre cambiado");

        escribir(&c.repo, ruta, original);
        let o = c.verificar("rapida");
        assert_eq!(o.status.code(), Some(0), "{ruta}: {}", volcado(&o));
        assert_eq!(clave(&o, "confianza").as_deref(), Some("confiado"));
        assert!(c.se_ejecuto());
    }
}

/// P5 — criterio 2: un fichero del repo que diga «confiado» no cuenta; un
/// worktree comparte la confianza y otro clon no; el almacen esta en la
/// carpeta de datos y no deja nada en el arbol.
#[test]
fn la_confianza_es_del_repo_comun_y_vive_fuera_del_arbol() {
    let c = Caso::nuevo("verificar-p5");
    c.proyecto(Paso::Verde);
    escribir(
        &c.repo,
        ".taskcode/confianza.json",
        "{\"version\":1,\"claves\":{\"verificacion.comando\":\"confiado\"}}\n",
    );
    c.fx.crudo(&c.repo, &["add", "-A"]);
    c.fx.crudo(&c.repo, &["commit", "-q", "-m", "falsa confianza"]);
    let o = c.verificar("rapida");
    assert_eq!(clave(&o, "confianza").as_deref(), Some("nunca"));
    assert!(!c.se_ejecuto());

    c.confiar();
    assert_eq!(c.fx.crudo(&c.repo, &["status", "--porcelain"]), "");
    let almacen = c.datos.join("taskcodetwo").join("confianza");
    let ficheros: Vec<_> = std::fs::read_dir(&almacen)
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(ficheros.len(), 1, "{ficheros:?}");
    assert!(ficheros[0].ends_with(".json"), "{ficheros:?}");

    let wt = c.fx.raiz.join("wt");
    c.fx.crudo(
        &c.repo,
        &["worktree", "add", "-q", "-b", "otra", wt.to_str().unwrap()],
    );
    let o = c.tc2(&wt, &["verificar", "--perfil", "rapida"], None);
    assert_eq!(o.status.code(), Some(0), "worktree: {}", volcado(&o));
    assert_eq!(clave(&o, "confianza").as_deref(), Some("confiado"));
    assert!(c.se_ejecuto());

    c.fx.crudo(&c.fx.raiz, &["clone", "-q", "repo", "clon2"]);
    let o = c.tc2(
        &c.fx.raiz.join("clon2"),
        &["verificar", "--perfil", "rapida"],
        None,
    );
    assert_eq!(o.status.code(), Some(3), "otro clon: {}", volcado(&o));
    assert_eq!(clave(&o, "confianza").as_deref(), Some("nunca"));
    assert!(!c.se_ejecuto(), "otro clon heredo la confianza");
}

/// P2 — criterio 1 (D2a): en caliente y sin cambios no se hashea nada; un
/// script tocado (mismo contenido, otro `mtime`) se rehashea entero y sigue
/// confiado.
#[test]
fn en_caliente_no_se_rehashea_y_un_script_tocado_si() {
    let c = Caso::nuevo("verificar-p2");
    c.proyecto(Paso::Verde);
    c.confiar();
    let o = c.verificar("rapida");
    assert_eq!(o.status.code(), Some(0), "{}", volcado(&o));
    assert_eq!(
        clave(&o, "hasheados").as_deref(),
        Some("0"),
        "{}",
        volcado(&o)
    );

    let paso = c.repo.join(ruta_paso());
    tocar(&paso, 10);
    let tamano = std::fs::metadata(&paso).unwrap().len().to_string();
    let o = c.verificar("rapida");
    assert_eq!(o.status.code(), Some(0), "{}", volcado(&o));
    assert_eq!(clave(&o, "confianza").as_deref(), Some("confiado"));
    assert_eq!(clave(&o, "hasheados"), Some(tamano), "{}", volcado(&o));

    let o = c.verificar("rapida");
    assert_eq!(
        clave(&o, "hasheados").as_deref(),
        Some("0"),
        "{}",
        volcado(&o)
    );
}

/// TASK-249 (C2): con `--hook`, la orden sin confiar o cambiada sale con 0 y
/// el aviso propio `HOOK_CAMBIADA` manda pedirselo a la persona (el agente ya
/// no puede confiar); ninguno de los dos dice «ejecuta `tc2 confiar`», y
/// `nunca` y `cambiado` se distinguen.
#[test]
fn hook_sin_confianza_avisa_de_pedirselo_a_la_persona() {
    let c = Caso::nuevo("verificar-249");
    c.proyecto(Paso::Verde);

    let nunca = c.hook(false);
    assert_eq!(nunca.status.code(), Some(0), "nunca: {}", volcado(&nunca));
    assert_eq!(clave(&nunca, "confianza").as_deref(), Some("nunca"));
    let aviso_nunca = texto(&nunca.stderr);
    assert!(aviso_nunca.contains("NO se ha ejecutado"), "{aviso_nunca}");
    assert!(aviso_nunca.contains("Pidele a la persona"), "{aviso_nunca}");
    assert!(aviso_nunca.contains("no esta confiada"), "{aviso_nunca}");
    assert!(
        !aviso_nunca.contains("ejecuta `tc2 confiar"),
        "{aviso_nunca}"
    );
    assert!(!c.se_ejecuto());

    c.confiar();
    escribir(&c.repo, ruta_paso(), &cuerpo_paso(Paso::Rojo(0)));
    let cambiado = c.hook(false);
    assert_eq!(
        cambiado.status.code(),
        Some(0),
        "cambiado: {}",
        volcado(&cambiado)
    );
    assert_eq!(clave(&cambiado, "confianza").as_deref(), Some("cambiado"));
    let aviso_cambiado = texto(&cambiado.stderr);
    assert!(
        aviso_cambiado.contains("NO se ha ejecutado"),
        "{aviso_cambiado}"
    );
    assert!(
        aviso_cambiado.contains("Pidele a la persona"),
        "{aviso_cambiado}"
    );
    assert!(
        aviso_cambiado.contains("cambio desde que se confio"),
        "{aviso_cambiado}"
    );
    assert!(
        !aviso_cambiado.contains("ejecuta `tc2 confiar"),
        "{aviso_cambiado}"
    );
    assert_ne!(aviso_nunca, aviso_cambiado, "nunca y cambiado se confunden");
    assert!(!c.se_ejecuto(), "se ejecuto con el cierre cambiado");
}

/// P6 — criterio 3: `--hook` sale con 0 sin ejecutar con
/// `stop_hook_active: true`; sin confianza o sin `rapida`, 0 con aviso y sin
/// ejecutar; con la rapida en rojo, 2 con un resumen corto.
#[test]
fn hook_no_bloquea_sin_confianza_y_bloquea_en_rojo() {
    let c = Caso::nuevo("verificar-p6");
    c.proyecto(Paso::Rojo(4));

    let o = c.hook(false);
    assert_eq!(o.status.code(), Some(0), "sin confianza: {}", volcado(&o));
    assert!(
        texto(&o.stderr).contains("`tc2 confiar verificacion.comando`"),
        "{}",
        volcado(&o)
    );
    assert!(!c.se_ejecuto());

    c.confiar();
    let o = c.hook(true);
    assert_eq!(o.status.code(), Some(0), "activo: {}", volcado(&o));
    assert_eq!(clave(&o, "motivo").as_deref(), Some("stop-hook-activo"));
    assert!(!c.se_ejecuto(), "con stop_hook_active se ejecuto");

    let o = c.hook(false);
    assert_eq!(o.status.code(), Some(2), "rojo: {}", volcado(&o));
    assert!(
        texto(&o.stderr).contains("FALLO-DEL-PASO"),
        "{}",
        volcado(&o)
    );
    assert!(texto(&o.stderr).lines().count() <= 16, "{}", volcado(&o));
    assert!(c.se_ejecuto());

    // Sin perfil `rapida`: 0 con aviso, sin ejecutar.
    escribir(&c.repo, ".taskcode/config.yml", &config("", None, 600));
    let o = c.hook(false);
    assert_eq!(o.status.code(), Some(0), "sin rapida: {}", volcado(&o));
    assert_eq!(clave(&o, "motivo").as_deref(), Some("sin-perfil"));
    assert!(texto(&o.stderr).contains("rapida"), "{}", volcado(&o));
    assert!(!c.se_ejecuto());

    // Config invalida (la de la 0.16, sin `formato: 2`): 0 con aviso.
    escribir(&c.repo, ".taskcode/config.yml", "modo_flujo: automatico\n");
    let o = c.hook(false);
    assert_eq!(o.status.code(), Some(0), "config 0.16: {}", volcado(&o));
    assert!(!texto(&o.stderr).is_empty());
    assert!(!c.se_ejecuto());

    // YAML mal formado: el diagnostico del parser trae varias lineas; el
    // aviso del hook es una sola.
    escribir(
        &c.repo,
        ".taskcode/config.yml",
        "---\nformato: 2\nverificacion: [\n  - a: {\n",
    );
    let o = c.hook(false);
    assert_eq!(o.status.code(), Some(0), "yaml: {}", volcado(&o));
    assert_eq!(
        clave(&o, "motivo").as_deref(),
        Some("yaml"),
        "{}",
        volcado(&o)
    );
    assert_eq!(texto(&o.stderr).lines().count(), 1, "{}", volcado(&o));
    assert!(!c.se_ejecuto());
}

/// Ronda 1, IMP-1 (calidad): con `--hook`, una entrada de settings.json mal
/// escrita (perfil inexistente, opcion desconocida) no bloquea la parada:
/// sale con 0 y una linea que dice como arreglarla; y `stop_hook_active`
/// corta antes de validar los argumentos.
#[test]
fn hook_mal_escrito_no_bloquea_la_parada() {
    let c = Caso::nuevo("verificar-hook-mal");
    c.proyecto(Paso::Rojo(4));
    c.confiar();
    let falso = "{\"hook_event_name\":\"Stop\",\"stop_hook_active\":false}";
    let activo = "{\"hook_event_name\":\"Stop\",\"stop_hook_active\":true}";
    for (args, stdin) in [
        (&["verificar", "--perfil", "rapid", "--hook"][..], falso),
        (
            &["verificar", "--perfil", "rapida", "--hook", "--foo"][..],
            falso,
        ),
        (&["verificar", "--hook"][..], falso),
        (&["verificar", "--perfil", "rapid", "--hook"][..], activo),
    ] {
        let o = c.tc2(&c.repo, args, Some(stdin));
        assert_eq!(
            o.status.code(),
            Some(0),
            "{args:?} {stdin}: {}",
            volcado(&o)
        );
        assert!(texto(&o.stderr).lines().count() <= 1, "{}", volcado(&o));
        if stdin == falso {
            assert!(
                texto(&o.stderr).contains("settings.json"),
                "{}",
                volcado(&o)
            );
        } else {
            assert_eq!(clave(&o, "motivo").as_deref(), Some("stop-hook-activo"));
        }
        assert!(!c.se_ejecuto(), "{args:?}: se ejecuto");
    }
    // Sin `--hook` el error de uso sigue siendo uso (2).
    let o = c.tc2(&c.repo, &["verificar", "--perfil", "rapid"], None);
    assert_eq!(o.status.code(), Some(2), "{}", volcado(&o));
}

/// A7-09 (TASK-145): un `config.yml` en el arbol que existe y no se lee
/// (UTF-16LE con BOM) da `error` (1) con la ruta a nombre de la orden, sin
/// el `sin-config` ni el arreglo de `tc2 init`, en `verificar` y en
/// `confiar`; con `--hook` no bloquea la parada (0 y un aviso) y no se
/// ejecuta nada del repo.
#[test]
fn config_ilegible_da_error_y_el_hook_no_bloquea() {
    let c = Caso::nuevo("verificar-config-utf16");
    c.proyecto(Paso::Rojo(4));
    c.confiar();
    let mut utf16 = vec![0xFF, 0xFE];
    utf16.extend(
        config("", Some(60), 600)
            .encode_utf16()
            .flat_map(u16::to_le_bytes),
    );
    std::fs::write(c.repo.join(".taskcode/config.yml"), utf16).unwrap();
    for (orden, o) in [
        ("verificar", c.verificar("rapida")),
        ("confiar", c.confiar_como_persona()),
    ] {
        assert_eq!(o.status.code(), Some(1), "{orden}: {}", volcado(&o));
        assert_eq!(
            texto(&o.stdout).trim(),
            format!("{orden} error ruta=.taskcode/config.yml"),
            "{}",
            volcado(&o)
        );
        let err = texto(&o.stderr);
        assert!(
            err.contains("no se puede leer .taskcode/config.yml: "),
            "{}",
            volcado(&o)
        );
        assert!(!err.contains("tc2 init"), "{}", volcado(&o));
    }
    let o = c.hook(false);
    assert_eq!(o.status.code(), Some(0), "{}", volcado(&o));
    assert!(
        texto(&o.stderr).contains("no se puede leer .taskcode/config.yml"),
        "{}",
        volcado(&o)
    );
    // TASK-249 (revision M1): una config ilegible no es falta de confianza;
    // el hook no debe mandar pedirselo a la persona (HOOK_CAMBIADA).
    assert!(
        !texto(&o.stderr).contains("Pidele a la persona"),
        "{}",
        volcado(&o)
    );
    assert!(
        !c.se_ejecuto(),
        "se ejecuto la orden con la config ilegible"
    );
}

/// Ronda 1, MEN-1 (calidad): con `--hook` y un perfil que no es `rapida`,
/// un timeout agotado es rojo y bloquea (2); el resumen trae solo las
/// ultimas 15 lineas de la salida.
#[test]
fn hook_bloquea_con_timeout_fuera_de_rapida_y_resume_15_lineas() {
    let c = Caso::nuevo("verificar-hook-cola");
    c.proyecto(Paso::Lineas);
    c.confiar();
    let o = c.hook(false);
    assert_eq!(o.status.code(), Some(2), "{}", volcado(&o));
    let err = texto(&o.stderr);
    let lineas: Vec<&str> = err.lines().map(str::trim).collect();
    assert!(lineas.contains(&"LINEA-30"), "{err}");
    assert!(lineas.contains(&"LINEA-16"), "{err}");
    assert!(!lineas.contains(&"LINEA-15"), "{err}");
    assert!(!lineas.contains(&"LINEA-1"), "{err}");
    let _ = c.se_ejecuto();

    escribir(&c.repo, ruta_paso(), &cuerpo_paso(Paso::Lento));
    escribir(&c.repo, ".taskcode/config.yml", &config("", Some(60), 1));
    c.confiar();
    let o = c.tc2(
        &c.repo,
        &["verificar", "--perfil", "completa", "--hook"],
        Some("{\"stop_hook_active\":false}"),
    );
    assert_eq!(o.status.code(), Some(2), "completa: {}", volcado(&o));
    assert_eq!(clave(&o, "motivo").as_deref(), Some("timeout"));
}

/// Ronda 1, IMP-1 (rust): el cierre sigue scripts con espacios en el nombre
/// (entre comillas) y con caracteres no ASCII: cambiarlos da `cambiado`.
#[test]
fn el_cierre_sigue_nombres_con_espacios_y_no_ascii() {
    let c = Caso::nuevo("verificar-nombres");
    c.proyecto(Paso::Verde);
    let (espacio, acento) = if cfg!(windows) {
        escribir(
            &c.repo,
            "scripts/verificar.bat",
            "@echo off\r\necho %TC2_PERFIL%> \"%TESTIGO%\"\r\ncall \"%~dp0lib\\mi paso.bat\"\r\nrem %~dp0lib\\verificación.bat\r\nexit /b %ERRORLEVEL%\r\n",
        );
        ("scripts/lib/mi paso.bat", "scripts/lib/verificación.bat")
    } else {
        escribir(
            &c.repo,
            "scripts/verificar.sh",
            "echo \"$TC2_PERFIL\" > \"$TESTIGO\"\n# \"%~dp0lib/mi paso.sh\"\n. \"$(dirname \"$0\")/lib/mi paso.sh\"\n# %~dp0lib/verificación.sh\n",
        );
        ("scripts/lib/mi paso.sh", "scripts/lib/verificación.sh")
    };
    escribir(&c.repo, espacio, &cuerpo_paso(Paso::Verde));
    escribir(&c.repo, acento, &cuerpo_paso(Paso::Verde));
    c.fx.crudo(&c.repo, &["add", "-A"]);
    c.fx.crudo(&c.repo, &["commit", "-q", "-m", "nombres raros"]);
    c.confiar();
    for ruta in [espacio, acento] {
        let o = c.verificar("rapida");
        assert_eq!(
            clave(&o, "confianza").as_deref(),
            Some("confiado"),
            "{}",
            volcado(&o)
        );
        assert!(c.se_ejecuto());
        escribir(&c.repo, ruta, &cuerpo_paso(Paso::Rojo(0)));
        let o = c.verificar("rapida");
        assert_eq!(
            clave(&o, "confianza").as_deref(),
            Some("cambiado"),
            "{ruta}: {}",
            volcado(&o)
        );
        assert!(!c.se_ejecuto(), "{ruta}: se ejecuto cambiado");
        escribir(&c.repo, ruta, &cuerpo_paso(Paso::Verde));
    }
}

/// Ronda 2, CRITICO-1: `linea` nombra `raro` (nombre con espacio) de forma
/// que las comillas no se emparejan. Va detras de la salida del script
/// principal (no se ejecuta en ninguna plataforma): lo que se prueba es el
/// cierre, que es el mismo para cualquier shell. `raro` tiene que entrar en
/// la confianza: cambiarlo da `cambiado` y no se ejecuta nada.
fn raro_entra_en_el_cierre(nombre: &str, linea: &str, raro: &str) {
    let c = Caso::nuevo(nombre);
    c.proyecto(Paso::Verde);
    let principal = if cfg!(windows) {
        "scripts/verificar.bat"
    } else {
        "scripts/verificar.sh"
    };
    let mut contenido = std::fs::read_to_string(c.repo.join(principal)).unwrap();
    if !cfg!(windows) {
        contenido.push_str("exit 0\n");
    }
    contenido.push_str(linea);
    contenido.push('\n');
    escribir(&c.repo, principal, &contenido);
    c.fx.crudo(&c.repo, &["add", "-A"]);
    c.fx.crudo(&c.repo, &["commit", "-q", "-m", "linea con el nombre"]);
    // Confiado antes de que exista `raro`, con la cache caliente: versionarlo
    // despues cambia el cierre aunque el principal no haya cambiado.
    c.confiar();
    let o = c.verificar("rapida");
    assert_eq!(
        clave(&o, "hasheados").as_deref(),
        Some("0"),
        "{}",
        volcado(&o)
    );
    let _ = c.se_ejecuto();
    escribir(&c.repo, raro, "echo bueno\n");
    c.fx.crudo(&c.repo, &["add", "-A"]);
    c.fx.crudo(&c.repo, &["commit", "-q", "-m", "nombre raro"]);
    let o = c.verificar("rapida");
    assert_eq!(
        clave(&o, "confianza").as_deref(),
        Some("cambiado"),
        "{}",
        volcado(&o)
    );
    assert!(!c.se_ejecuto(), "se ejecuto con {raro} nuevo sin confiar");
    let o = c.confiar_como_persona();
    assert_eq!(o.status.code(), Some(0), "{}", volcado(&o));
    // principal, paso, `incluido/a.cfg` (glob) y el raro.
    assert_eq!(
        clave(&o, "ficheros").as_deref(),
        Some("4"),
        "{}",
        volcado(&o)
    );
    let o = c.verificar("rapida");
    assert_eq!(
        clave(&o, "confianza").as_deref(),
        Some("confiado"),
        "{}",
        volcado(&o)
    );
    assert!(c.se_ejecuto());
    escribir(&c.repo, raro, "echo malo\n");
    let o = c.verificar("rapida");
    assert_eq!(o.status.code(), Some(3), "{}", volcado(&o));
    assert_eq!(
        clave(&o, "confianza").as_deref(),
        Some("cambiado"),
        "{}",
        volcado(&o)
    );
    assert!(!c.se_ejecuto(), "se ejecuto con {raro} cambiado");
}

/// Ronda 2, CRITICO-1 (cmd): un apostrofo suelto antes de una ruta entre
/// comillas con espacios en la misma linea.
#[test]
fn apostrofo_suelto_no_deja_fuera_un_script_con_espacios() {
    raro_entra_en_el_cierre(
        "verificar-apostrofo",
        r#"echo Don't panic & call "%~dp0lib\mi paso.bat""#,
        "scripts/lib/mi paso.bat",
    );
}

/// Ronda 2, CRITICO-1 (sh): comillas anidadas alrededor de una ruta con
/// espacios.
#[test]
fn comillas_anidadas_no_dejan_fuera_un_script_con_espacios() {
    raro_entra_en_el_cierre(
        "verificar-anidadas",
        r#". "$(dirname "$0")/lib/mi paso.sh""#,
        "scripts/lib/mi paso.sh",
    );
}

/// Ronda 1, IMP-2 (rust): `./` se normaliza en `confianza_incluye`, un glob
/// invalido falla cerrado (config rechazada en `confiar` y en `verificar`)
/// y un glob que no casa con nada se avisa en `tc2 confiar`.
#[test]
fn globs_de_confianza_incluye_normalizados_invalidos_y_vacios() {
    let c = Caso::nuevo("verificar-globs");
    c.proyecto(Paso::Verde);
    let mut globs = vec!["'./incluido/*.cfg'"];
    if cfg!(any(windows, target_os = "macos")) {
        globs.push("'INCLUIDO/*.cfg'");
    }
    for g in globs {
        escribir(
            &c.repo,
            ".taskcode/config.yml",
            &config_con("", Some(60), 600, None, g),
        );
        c.confiar();
        escribir(&c.repo, "incluido/a.cfg", "valor=2\n");
        let o = c.verificar("rapida");
        assert_eq!(
            clave(&o, "confianza").as_deref(),
            Some("cambiado"),
            "{g}: {}",
            volcado(&o)
        );
        assert!(!c.se_ejecuto(), "{g}: se ejecuto");
        escribir(&c.repo, "incluido/a.cfg", "valor=1\n");
    }

    escribir(
        &c.repo,
        ".taskcode/config.yml",
        &config_con("", Some(60), 600, None, "'incluido/['"),
    );
    let o = c.confiar_como_persona();
    assert_eq!(o.status.code(), Some(3), "confiar: {}", volcado(&o));
    assert!(texto(&o.stderr).contains("incluido/["), "{}", volcado(&o));
    let o = c.verificar("rapida");
    assert_eq!(o.status.code(), Some(3), "verificar: {}", volcado(&o));
    assert!(!c.se_ejecuto());

    escribir(
        &c.repo,
        ".taskcode/config.yml",
        &config_con("", Some(60), 600, None, "'incluido/*.cfg', 'nada/*.cfg'"),
    );
    let o = c.confiar_como_persona();
    assert_eq!(o.status.code(), Some(0), "{}", volcado(&o));
    assert_eq!(
        clave(&o, "globs-sin-ficheros").as_deref(),
        Some("nada/*.cfg")
    );
    // TASK-231: el aviso de un exito va por stdout, tras la linea.
    assert_eq!(texto(&o.stderr), "", "{}", volcado(&o));
    assert!(texto(&o.stdout).contains("nada/*.cfg"), "{}", volcado(&o));
}

/// Ronda 1, MENOR-1 (rust): en Windows y macOS un script nombrado con otras
/// mayusculas (`%~dp0LIB\PASO.BAT`) es el mismo fichero y entra en el cierre.
#[cfg(any(windows, target_os = "macos"))]
#[test]
fn el_cierre_no_distingue_mayusculas_en_windows_y_macos() {
    let c = Caso::nuevo("verificar-mayusculas");
    c.proyecto(Paso::Verde);
    if cfg!(windows) {
        escribir(
            &c.repo,
            "scripts/verificar.bat",
            "@echo off\r\necho %TC2_PERFIL%> \"%TESTIGO%\"\r\ncall \"%~dp0LIB\\PASO.BAT\"\r\nexit /b %ERRORLEVEL%\r\necho Don't & call \"%~dp0lib\\MI PASO.BAT\"\r\n",
        );
    } else {
        escribir(
            &c.repo,
            "scripts/verificar.sh",
            "echo \"$TC2_PERFIL\" > \"$TESTIGO\"\n# %~dp0LIB/PASO.SH\n. \"$(dirname \"$0\")/LIB/PASO.SH\"\nexit 0\n. \"$(dirname \"$0\")/lib/MI PASO.SH\"\n",
        );
    }
    // Ronda 3: un script de nombre raro (solo lo alcanza la busqueda por
    // nombre) nombrado con otras mayusculas.
    let raro = if cfg!(windows) {
        "scripts/lib/mi paso.bat"
    } else {
        "scripts/lib/mi paso.sh"
    };
    escribir(&c.repo, raro, "echo bueno\n");
    c.fx.crudo(&c.repo, &["add", "-A"]);
    c.fx.crudo(&c.repo, &["commit", "-q", "-m", "mayusculas"]);
    c.confiar();
    escribir(&c.repo, ruta_paso(), &cuerpo_paso(Paso::Rojo(0)));
    let o = c.verificar("rapida");
    assert_eq!(
        clave(&o, "confianza").as_deref(),
        Some("cambiado"),
        "{}",
        volcado(&o)
    );
    assert!(!c.se_ejecuto());

    escribir(&c.repo, ruta_paso(), &cuerpo_paso(Paso::Verde));
    let o = c.verificar("rapida");
    assert_eq!(
        clave(&o, "confianza").as_deref(),
        Some("confiado"),
        "{}",
        volcado(&o)
    );
    let _ = c.se_ejecuto();
    escribir(&c.repo, raro, "echo malo\n");
    let o = c.verificar("rapida");
    assert_eq!(
        clave(&o, "confianza").as_deref(),
        Some("cambiado"),
        "raro con otras mayusculas: {}",
        volcado(&o)
    );
    assert!(!c.se_ejecuto());
}

/// Ronda 3, MEN-7: un script de nombre raro nombrado solo en la orden, tras
/// un apostrofo suelto, entra en el cierre (busqueda por nombre en la orden).
#[test]
fn script_raro_nombrado_solo_en_la_orden_entra_en_el_cierre() {
    let c = Caso::nuevo("verificar-raro-orden");
    c.proyecto(Paso::Verde);
    let (extra, raro) = if cfg!(windows) {
        (
            r#" & echo Don''t & call "scripts\mi paso.bat""#,
            "scripts/mi paso.bat",
        )
    } else {
        (
            r#" ; echo Don''t ; . "scripts/mi paso.sh""#,
            "scripts/mi paso.sh",
        )
    };
    escribir(&c.repo, raro, "echo bueno\n");
    escribir(
        &c.repo,
        ".taskcode/config.yml",
        &config(extra, Some(60), 600),
    );
    c.fx.crudo(&c.repo, &["add", "-A"]);
    c.fx.crudo(&c.repo, &["commit", "-q", "-m", "raro en la orden"]);
    let o = c.confiar_como_persona();
    assert_eq!(o.status.code(), Some(0), "{}", volcado(&o));
    // principal, paso, `incluido/a.cfg` y el raro.
    assert_eq!(
        clave(&o, "ficheros").as_deref(),
        Some("4"),
        "{}",
        volcado(&o)
    );
    escribir(&c.repo, raro, "echo malo\n");
    let o = c.verificar("rapida");
    assert_eq!(o.status.code(), Some(3), "{}", volcado(&o));
    assert_eq!(
        clave(&o, "confianza").as_deref(),
        Some("cambiado"),
        "{}",
        volcado(&o)
    );
    assert!(!c.se_ejecuto());
}

/// P7 — criterio 3: `--hook` y la orden sin hook toman la misma decision
/// con el mismo motivo; en `rapida` un timeout agotado no es rojo y en
/// `completa` si.
#[test]
fn hook_y_orden_deciden_igual_y_timeout_en_rapida_no_es_rojo() {
    let c = Caso::nuevo("verificar-p7");
    c.proyecto(Paso::Rojo(5));
    let decision = |o: &Output| {
        ["resultado", "motivo", "confianza", "codigo"]
            .map(|k| clave(o, k))
            .to_vec()
    };
    let comparar = |que: &str| {
        let sin = c.verificar("rapida");
        let _ = c.se_ejecuto();
        let con = c.hook(false);
        let _ = c.se_ejecuto();
        assert_eq!(
            decision(&sin),
            decision(&con),
            "{que}\n{}\n{}",
            volcado(&sin),
            volcado(&con)
        );
        assert_eq!(
            sin.stdout.split(|b| *b == b' ').next(),
            Some(&b"verificar"[..])
        );
    };
    comparar("nunca");
    c.confiar();
    comparar("confiado en rojo");
    escribir(&c.repo, ruta_paso(), &cuerpo_paso(Paso::Verde));
    c.confiar();
    comparar("confiado en verde");

    escribir(&c.repo, ruta_paso(), &cuerpo_paso(Paso::Lento));
    escribir(&c.repo, ".taskcode/config.yml", &config("", Some(1), 1));
    c.confiar();
    let t = Instant::now();
    let o = c.verificar("rapida");
    assert_eq!(o.status.code(), Some(0), "rapida: {}", volcado(&o));
    assert_eq!(clave(&o, "resultado").as_deref(), Some("excedido"));
    assert!(
        t.elapsed() < Duration::from_secs(6),
        "no se corto: {:?}",
        t.elapsed()
    );
    let o = c.hook(false);
    assert_eq!(o.status.code(), Some(0), "hook: {}", volcado(&o));
    assert_eq!(clave(&o, "resultado").as_deref(), Some("excedido"));
    let o = c.verificar("completa");
    assert_eq!(o.status.code(), Some(3), "completa: {}", volcado(&o));
    assert_eq!(clave(&o, "motivo").as_deref(), Some("timeout"));
    assert_eq!(clave(&o, "resultado").as_deref(), Some("rojo"));
}

/// P1 — criterio 1 (D1a), pesado: un cierre como el de ToolsaWeb (51
/// scripts versionados, unos 1,2 MB) con una orden confiada que sale
/// enseguida. `tc2 verificar --perfil rapida` entero (lanzar `tc2`, leer la
/// config, cierre, huella, almacen y lanzar la shell) en 1 s o menos en frio
/// (todos los `mtime` cambiados: se rehashea todo) y en caliente; sin
/// confiar, 1 s o menos en total. Imprime las cifras con `--nocapture`.
#[test]
#[ignore = "pesado: mide tiempo; a mano con --release -- --ignored --nocapture"]
fn presupuesto_de_un_segundo_con_un_cierre_como_el_de_toolsaweb() {
    let c = Caso::nuevo("verificar-p1");
    let n = 50;
    let relleno: String = (0..410)
        .map(|i| format!("# linea de relleno {i:04} para llegar al tamano de ToolsaWeb\n"))
        .collect();
    let mut principal = if cfg!(windows) {
        String::from("@exit /b 0\r\n")
    } else {
        String::from("exit 0\n")
    };
    for i in 0..n {
        let rel = format!("scripts/s{i:02}.py");
        escribir(&c.repo, &rel, &relleno);
        principal.push_str(&format!("rem {}\n", rel.replace('/', "\\")));
    }
    let (ruta, comando, shell) = if cfg!(windows) {
        ("scripts/verificar.bat", r"scripts\verificar.bat", "cmd")
    } else {
        ("scripts/verificar.sh", "sh scripts/verificar.sh", "sh")
    };
    escribir(&c.repo, ruta, &principal);
    escribir(
        &c.repo,
        ".taskcode/config.yml",
        &format!(
            "---\nformato: 2\nverificacion:\n  comando: '{comando}'\n  shell: '{shell}'\n  perfiles:\n    rapida: {{timeout: 60}}\n    completa: {{timeout: 600, runner: {{github: linux}}}}\n"
        ),
    );
    c.fx.crudo(&c.repo, &["add", "-A"]);
    c.fx.crudo(&c.repo, &["commit", "-q", "-m", "cierre grande"]);

    let medir = |que: &str| {
        let t = Instant::now();
        let o = c.verificar("rapida");
        let e = t.elapsed();
        println!(
            "P1 {que}: {} ms; {}",
            e.as_millis(),
            texto(&o.stdout).trim()
        );
        (o, e)
    };
    let (o, sin) = medir("sin confiar");
    assert_eq!(clave(&o, "confianza").as_deref(), Some("nunca"));
    c.confiar();
    let o = c.confiar_como_persona();
    println!("P1 confiar: {}", texto(&o.stdout).trim());
    assert_eq!(clave(&o, "ficheros").as_deref(), Some("51"));
    let bytes: u64 = clave(&o, "hasheados").unwrap().parse().unwrap();
    assert!(bytes > 1_000_000, "cierre de {bytes} bytes");
    for i in 0..n {
        tocar(&c.repo.join(format!("scripts/s{i:02}.py")), 30);
    }
    tocar(&c.repo.join(ruta), 30);
    let (o, frio) = medir("en frio");
    assert_eq!(clave(&o, "hasheados"), Some(bytes.to_string()));
    assert_eq!(o.status.code(), Some(0), "{}", volcado(&o));
    let (o, caliente) = medir("en caliente");
    assert_eq!(clave(&o, "hasheados").as_deref(), Some("0"));
    let limite = Duration::from_secs(1);
    assert!(sin <= limite, "sin confiar: {sin:?}");
    assert!(frio <= limite, "en frio: {frio:?}");
    assert!(caliente <= limite, "en caliente: {caliente:?}");
}

/// TASK-190: una orden que ejecuta un fichero que no nombra tal cual
/// (`.\chequeo` en cmd, `sh chequeo` en sh), como `python -m x` o `cargo
/// xtask`. Da `(orden, fichero, shell)`.
fn orden_por_nombre() -> (&'static str, &'static str, &'static str) {
    if cfg!(windows) {
        // `cmd` de tc2 no busca en la carpeta actual: `.\chequeo` resuelve
        // `chequeo.bat` por PATHEXT y el cierre no lo ve (extension implicita).
        (r".\chequeo", "chequeo.bat", "cmd")
    } else {
        ("sh chequeo", "chequeo", "sh")
    }
}

/// El script `chequeo`: escribe `que` en el testigo.
fn cuerpo_chequeo(que: &str) -> String {
    if cfg!(windows) {
        format!("@echo {que}> \"%TESTIGO%\"\r\n@exit /b 0\r\n")
    } else {
        format!("echo {que} > \"$TESTIGO\"\n")
    }
}

/// Config con la orden `comando` y, si hay, `confianza_incluye`.
fn config_orden(comando: &str, shell: &str, incluye: Option<&str>) -> String {
    let incluye = incluye
        .map(|g| format!("confianza_incluye: ['{g}']\n"))
        .unwrap_or_default();
    format!(
        "---\nformato: 2\nverificacion:\n  comando: '{comando}'\n  shell: '{shell}'\n  perfiles:\n    rapida: {{timeout: 60}}\n    completa: {{timeout: 600, runner: {{github: linux}}}}\n{incluye}"
    )
}

/// Commitea todo el arbol de `c`.
fn commitear(c: &Caso, mensaje: &str) {
    c.fx.crudo(&c.repo, &["add", "-A"]);
    c.fx.crudo(&c.repo, &["commit", "-q", "-m", mensaje]);
}

/// TASK-190, criterio 1 (N1 de la auditoria externa): sin
/// `confianza_incluye`, una orden que no nombra por ruta ningun script ni
/// binario versionado no se confia (`sin-ejecutable`), aunque nombre otro
/// fichero versionado (`README.md`, ronda 1 de revision); con un glob que no
/// casa con nada, `cierre-vacio` y el glob en `globs-sin-ficheros`. Nada se
/// guarda (`verificar` sigue en `nunca`). Con el fichero declarado, confia.
#[test]
fn una_orden_sin_ficheros_no_se_confia_salvo_con_confianza_incluye() {
    let c = Caso::nuevo("verificar-cierre-vacio");
    let (orden, fichero, shell) = orden_por_nombre();
    escribir(&c.repo, fichero, &cuerpo_chequeo("VERSION-CONFIADA"));
    escribir(&c.repo, "README.md", "# Proyecto\n");
    let rechazos = [
        (orden.to_owned(), None, "sin-ejecutable"),
        (format!("{orden} README.md"), None, "sin-ejecutable"),
        (orden.to_owned(), Some("noexiste/**"), "cierre-vacio"),
        ("echo hola".to_owned(), Some("noexiste/**"), "cierre-vacio"),
    ];
    for (comando, incluye, motivo) in &rechazos {
        escribir(
            &c.repo,
            ".taskcode/config.yml",
            &config_orden(comando, shell, *incluye),
        );
        commitear(&c, comando);
        let o = c.confiar_como_persona();
        assert_eq!(o.status.code(), Some(3), "{comando}: {}", volcado(&o));
        assert_eq!(clave(&o, "motivo").as_deref(), Some(*motivo), "{comando}");
        assert!(
            texto(&o.stderr).contains("confianza_incluye"),
            "{}",
            volcado(&o)
        );
        assert_eq!(
            clave(&o, "globs-sin-ficheros").is_some(),
            incluye.is_some(),
            "{comando}: {}",
            volcado(&o)
        );
        let o = c.verificar("rapida");
        assert_eq!(
            clave(&o, "confianza").as_deref(),
            Some("nunca"),
            "{comando}: {}",
            volcado(&o)
        );
        assert!(!c.se_ejecuto(), "{comando}: se ejecuto sin confianza");
    }

    escribir(
        &c.repo,
        ".taskcode/config.yml",
        &config_orden(orden, shell, Some(fichero)),
    );
    commitear(&c, "confianza_incluye");
    let o = c.confiar_como_persona();
    assert_eq!(o.status.code(), Some(0), "{}", volcado(&o));
    assert_eq!(
        clave(&o, "ficheros").as_deref(),
        Some("1"),
        "{}",
        volcado(&o)
    );
    let o = c.verificar("rapida");
    assert_eq!(
        clave(&o, "confianza").as_deref(),
        Some("confiado"),
        "{}",
        volcado(&o)
    );
    assert!(c.se_ejecuto(), "la orden confiada no se ejecuto");
}

/// TASK-190, ronda 2 de revision: un fichero versionado que no es de datos
/// (`ruby tools/build.rb`, `java -jar tools/x.jar`) basta para confiar sin
/// `confianza_incluye`; solo los de datos (`README.md`) no.
#[test]
fn una_orden_que_nombra_un_fichero_no_de_datos_se_confia() {
    let c = Caso::nuevo("verificar-nombra-ejecutable");
    let shell = if cfg!(windows) { "cmd" } else { "sh" };
    escribir(&c.repo, "tools/build.rb", "puts 1\n");
    escribir(&c.repo, "tools/x.jar", "PK");
    for comando in ["ruby tools/build.rb", "java -jar tools/x.jar"] {
        escribir(
            &c.repo,
            ".taskcode/config.yml",
            &config_orden(comando, shell, None),
        );
        commitear(&c, comando);
        let o = c.confiar_como_persona();
        assert_eq!(o.status.code(), Some(0), "{comando}: {}", volcado(&o));
        assert_eq!(
            clave(&o, "ficheros").as_deref(),
            Some("1"),
            "{comando}: {}",
            volcado(&o)
        );
    }
}

/// TASK-197, criterio 2 de TASK-190: el cierre por modulo es estrecho. Tras
/// confiar una orden que ejecuta `chequeo` por nombre y nombra otro script,
/// un cambio en un fichero que la orden no nombra (`src/lib.rs`) deja
/// `confiado` y la verificacion corre sin volver a confiar; el cambio del
/// modulo si da `cambiado`.
#[test]
fn un_cambio_fuera_del_cierre_por_modulo_no_pide_volver_a_confiar() {
    let c = Caso::nuevo("verificar-cierre-por-modulo");
    let (orden, fichero, shell) = orden_por_nombre();
    let otro = if cfg!(windows) {
        "tools/otro.bat"
    } else {
        "tools/otro.sh"
    };
    let orden = format!("{orden} {otro}");
    escribir(&c.repo, fichero, &cuerpo_chequeo("VERSION-CONFIADA"));
    escribir(
        &c.repo,
        otro,
        if cfg!(windows) {
            "@exit /b 0\r\n"
        } else {
            "exit 0\n"
        },
    );
    escribir(&c.repo, "src/lib.rs", "// uno\n");
    escribir(
        &c.repo,
        ".taskcode/config.yml",
        &config_orden(&orden, shell, None),
    );
    commitear(&c, "base");
    let o = c.confiar_como_persona();
    assert_eq!(o.status.code(), Some(0), "{}", volcado(&o));
    assert_eq!(
        clave(&o, "ficheros").as_deref(),
        Some("2"),
        "{}",
        volcado(&o)
    );

    escribir(&c.repo, "src/lib.rs", "// dos\n");
    commitear(&c, "cambia el codigo bajo prueba");
    let o = c.verificar("rapida");
    assert_eq!(
        clave(&o, "confianza").as_deref(),
        Some("confiado"),
        "{}",
        volcado(&o)
    );
    assert!(c.se_ejecuto(), "la orden confiada no se ejecuto");

    escribir(&c.repo, fichero, &cuerpo_chequeo("VERSION-NUEVA"));
    commitear(&c, "cambia el modulo");
    let o = c.verificar("rapida");
    assert_eq!(
        clave(&o, "confianza").as_deref(),
        Some("cambiado"),
        "{}",
        volcado(&o)
    );
    assert!(!c.se_ejecuto(), "se ejecuto el modulo cambiado");
}

/// Ronda 1 de TASK-197, H1: una palabra de la orden que casa por azar con un
/// script de la raiz (`cargo test` con `test.bat`) no salva un glob de
/// `confianza_incluye` mal escrito (`xtsk/**` por `xtask/**`): `cierre-vacio`.
#[test]
fn una_palabra_que_casa_con_un_script_no_salva_un_glob_mal_escrito() {
    let c = Caso::nuevo("verificar-glob-con-errata");
    let shell = if cfg!(windows) { "cmd" } else { "sh" };
    let script = if cfg!(windows) { "test.bat" } else { "test.sh" };
    escribir(&c.repo, script, &cuerpo_chequeo("X"));
    escribir(&c.repo, "xtask/main.rs", "fn main() {}\n");
    escribir(
        &c.repo,
        ".taskcode/config.yml",
        &config_orden("cargo test", shell, Some("xtsk/**")),
    );
    commitear(&c, "glob con errata");
    let o = c.confiar_como_persona();
    assert_eq!(o.status.code(), Some(3), "{}", volcado(&o));
    assert_eq!(
        clave(&o, "motivo").as_deref(),
        Some("cierre-vacio"),
        "{}",
        volcado(&o)
    );
}

/// Ronda 1 de TASK-197, H5: `cmd` resuelve `.\chequeo` por `PATHEXT` y prueba
/// `.exe` antes que `.bat`: un PR que anade `chequeo.exe` cambia el cierre.
#[test]
fn anadir_un_ejecutable_homonimo_del_modulo_da_cambiado() {
    let c = Caso::nuevo("verificar-pathext");
    let (orden, fichero, shell) = orden_por_nombre();
    let otro = if cfg!(windows) {
        "tools/otro.bat"
    } else {
        "tools/otro.sh"
    };
    escribir(&c.repo, fichero, &cuerpo_chequeo("VERSION-CONFIADA"));
    escribir(
        &c.repo,
        otro,
        if cfg!(windows) {
            "@exit /b 0\r\n"
        } else {
            "exit 0\n"
        },
    );
    escribir(
        &c.repo,
        ".taskcode/config.yml",
        &config_orden(&format!("{orden} {otro}"), shell, None),
    );
    commitear(&c, "base");
    c.confiar();
    escribir(&c.repo, "chequeo.exe", "MZ-del-pr");
    commitear(&c, "el PR anade chequeo.exe");
    let o = c.verificar("rapida");
    assert_eq!(
        clave(&o, "confianza").as_deref(),
        Some("cambiado"),
        "{}",
        volcado(&o)
    );
    assert!(!c.se_ejecuto(), "se ejecuto con un chequeo.exe nuevo");
}

/// TASK-190, criterio 2 en una maquina ya expuesta: una entrada que guardo
/// una version anterior con el cierre vacio (y la huella que daba) ya no es
/// `confiado`: `verificar` da `cambiado` y no ejecuta nada.
#[test]
fn una_confianza_antigua_con_cierre_vacio_ya_no_vale() {
    let c = Caso::nuevo("verificar-cierre-vacio-antiguo");
    let (orden, fichero, shell) = orden_por_nombre();
    escribir(&c.repo, fichero, &cuerpo_chequeo("VERSION-CONFIADA"));
    escribir(
        &c.repo,
        ".taskcode/config.yml",
        &config_orden(orden, shell, Some(fichero)),
    );
    commitear(&c, "con confianza_incluye");
    c.confiar();
    // El almacen que dejaria una version anterior sin `confianza_incluye`:
    // la huella que hoy calcula `estado` para esa orden (la funcion real,
    // `cierre::huella`), con el cierre vacio en cmd y en sh (`candidatos`
    // ignora `chequeo` y `.\chequeo` no esta versionado tal cual). Asi solo
    // la regla nueva de `estado` puede dar `cambiado`.
    escribir(
        &c.repo,
        ".taskcode/config.yml",
        &config_orden(orden, shell, None),
    );
    commitear(&c, "sin confianza_incluye");
    let almacen: Vec<_> = walk(&c.datos)
        .into_iter()
        .filter(|p| p.extension().is_some_and(|e| e == "json"))
        .collect();
    assert_eq!(almacen.len(), 1, "{almacen:?}");
    let texto_orden = format!("{shell}\n{orden}");
    let huella = tc2::confianza::cierre::huella(&texto_orden, &[], &[]);
    let mut a: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&almacen[0]).unwrap()).unwrap();
    a["claves"][CLAVE] = serde_json::json!({"huella": huella, "ficheros": []});
    std::fs::write(&almacen[0], serde_json::to_string(&a).unwrap()).unwrap();

    let o = c.verificar("rapida");
    assert_eq!(o.status.code(), Some(3), "{}", volcado(&o));
    assert_eq!(
        clave(&o, "confianza").as_deref(),
        Some("cambiado"),
        "{}",
        volcado(&o)
    );
    assert!(
        !c.se_ejecuto(),
        "se ejecuto con una confianza de cierre vacio"
    );
}

/// Ficheros bajo `dir`, recursivo.
fn walk(dir: &Path) -> Vec<std::path::PathBuf> {
    let mut v = Vec::new();
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let p = e.path();
        if p.is_dir() {
            v.extend(walk(&p));
        } else {
            v.push(p);
        }
    }
    v
}

/// TASK-190, criterio 3: un fichero versionado que nombra la orden entra en
/// el cierre aunque no tenga extension de script (`tools/check.exe`), y
/// cambiar sus bytes da `cambiado` sin ejecutar nada.
#[test]
fn un_binario_nombrado_por_la_orden_se_hashea() {
    let c = Caso::nuevo("verificar-binario");
    let (comando, shell) = if cfg!(windows) {
        (r"tools\check.exe", "cmd")
    } else {
        ("tools/check.exe", "sh")
    };
    escribir(&c.repo, "tools/check.exe", "MZ-uno");
    escribir(
        &c.repo,
        ".taskcode/config.yml",
        &config_orden(comando, shell, None),
    );
    commitear(&c, "binario");
    let o = c.confiar_como_persona();
    assert_eq!(o.status.code(), Some(0), "{}", volcado(&o));
    assert_eq!(
        clave(&o, "ficheros").as_deref(),
        Some("1"),
        "{}",
        volcado(&o)
    );

    escribir(&c.repo, "tools/check.exe", "MZ-dos");
    let o = c.verificar("rapida");
    assert_eq!(o.status.code(), Some(3), "{}", volcado(&o));
    assert_eq!(
        clave(&o, "confianza").as_deref(),
        Some("cambiado"),
        "{}",
        volcado(&o)
    );
    assert!(!c.se_ejecuto(), "se ejecuto un binario cambiado");
}

/// TASK-248 (RR-04): sin plataforma (repo sin `origin`) la identidad no se
/// resuelve y `tc2 confiar` falla cerrado: 3, `motivo=identidad
/// rol=persona` y ningun almacen escrito; `verificar` sigue sin ejecutar.
#[test]
fn confiar_sin_plataforma_falla_cerrado_y_no_escribe_el_almacen() {
    let c = Caso::nuevo("verificar-confiar-sin-plataforma");
    c.proyecto(Paso::Verde);
    let o = c.tc2(&c.repo, &["confiar", CLAVE], None);
    assert_eq!(o.status.code(), Some(3), "{}", volcado(&o));
    assert_eq!(clave(&o, "motivo").as_deref(), Some("identidad"));
    assert_eq!(clave(&o, "rol").as_deref(), Some("persona"));
    assert!(
        !c.datos.join("taskcodetwo").join("confianza").exists(),
        "se escribio el almacen: {}",
        volcado(&o)
    );
    let o = c.verificar("rapida");
    assert_eq!(clave(&o, "motivo").as_deref(), Some("sin-confianza"));
    assert!(!c.se_ejecuto());
}

// --- TASK-292: `confiar <clave> --confirmar so` ---

use comun::presencia::{
    Fijo, FirmaDesechable, Registro, TOKEN_AGENTE, TOKEN_PERSONA, Tokens, concedida, no_conceden,
    resolver,
};
use tc2::presencia::Confirmacion;

/// Ficheros del almacen de confianza de `c` (0 si no existe).
fn en_el_almacen(c: &Caso) -> usize {
    std::fs::read_dir(c.almacen()).map_or(0, Iterator::count)
}

/// La huella completa de la orden de `c` ahora y su estado de confianza.
fn huella_y_estado(c: &Caso) -> (String, tc2::confianza::Estado) {
    let g = tc2::git::Git::nuevo();
    let repo = tc2::confianza::abrir(&g, &c.repo, "verificar").unwrap();
    let config = tc2::config::del_arbol(&repo.raiz).unwrap();
    let orden = tc2::confianza::orden_configurada(&config, CLAVE).unwrap();
    let ev = tc2::confianza::estado(
        &repo,
        &c.almacen(),
        CLAVE,
        &orden,
        &config.confianza_incluye,
        "verificar",
    )
    .unwrap();
    (ev.huella, ev.estado)
}

/// `confiar verificacion.comando --confirmar so` en `c` con la confirmacion
/// `conf` (el almacen de `datos`): la linea.
fn confiar_confirmado(c: &Caso, conf: &Confirmacion<'_>) -> String {
    tc2::confianza::confiar_confirmado(&c.repo, &c.almacen(), CLAVE, conf).linea()
}

/// Un proyecto con su orden y `personas.yml` en `origin/develop` (D7).
fn caso_confirmable(nombre: &str) -> Caso {
    let c = Caso::nuevo(nombre);
    c.proyecto(Paso::Verde);
    c.fx.personas_en_base(&c.repo);
    c
}

/// Criterio 1 de TASK-292: con cada veredicto que no concede, `confiar
/// --confirmar so` sale `confiar rechazada motivo=<m>` sin guardar nada, con
/// un solo desafio de `confiar` y sin token ni resolver; con el token del
/// agente tras el gesto, `motivo=identidad rol=persona`, tampoco guarda.
#[test]
fn t292_confiar_sin_firma_no_guarda() {
    let c = caso_confirmable("verificar-292-sin-firma");
    let usuario = c.fx.carpeta_usuario();
    for (v, motivo) in no_conceden() {
        let r = Registro::default();
        let confirmador = Fijo::nuevo(v.clone(), &r);
        let fuente = Tokens::de(&[TOKEN_PERSONA], &r);
        let resolver = resolver(&r, comun::remoto::cuenta(1001, "ana"));
        let conf = Confirmacion {
            confirmador: &confirmador,
            fuente: &fuente,
            resolver: &resolver,
            carpeta_usuario: Some(&usuario),
        };
        assert_eq!(
            confiar_confirmado(&c, &conf),
            format!("confiar rechazada motivo={motivo}"),
            "{v:?}"
        );
        assert_eq!(en_el_almacen(&c), 0, "{v:?}");
        assert_eq!(
            r.cuantas("confirmar confiar verificacion.comando "),
            1,
            "{v:?}"
        );
        assert_eq!(
            r.lineas().len(),
            1,
            "sin token ni resolver: {:?}",
            r.lineas()
        );
    }
    let r = Registro::default();
    let confirmador = Fijo::nuevo(concedida(), &r);
    let fuente = Tokens::de(&[TOKEN_AGENTE], &r);
    let resolver = resolver(&r, comun::remoto::cuenta(1001, "ana"));
    let conf = Confirmacion {
        confirmador: &confirmador,
        fuente: &fuente,
        resolver: &resolver,
        carpeta_usuario: Some(&usuario),
    };
    assert_eq!(
        confiar_confirmado(&c, &conf),
        "confiar rechazada motivo=identidad rol=persona"
    );
    assert_eq!(en_el_almacen(&c), 0);
    assert_eq!(r.cuantas("token"), 1, "{:?}", r.lineas());
    assert!(!c.se_ejecuto());
}

/// Criterio 2 de TASK-292: con la firma real del desafio (clave desechable)
/// y el token de la persona, el desafio firma `verbo=confiar` y
/// `objeto=verificacion.comando` con la huella completa del cierre; sale
/// `confiar ok` y la orden queda `confiado` con esa huella.
#[test]
fn t292_confiar_confirmado_firma_y_guarda() {
    let c = caso_confirmable("verificar-292-firma");
    let clave = c.fx.clave_ssh();
    let usuario = c.fx.carpeta_usuario();
    let r = Registro::default();
    let confirmador = FirmaDesechable {
        clave,
        registro: &r,
    };
    let fuente = Tokens::de(&[TOKEN_PERSONA], &r);
    let resolver = resolver(&r, comun::remoto::cuenta(1001, "ana"));
    let conf = Confirmacion {
        confirmador: &confirmador,
        fuente: &fuente,
        resolver: &resolver,
        carpeta_usuario: Some(&usuario),
    };
    let linea = confiar_confirmado(&c, &conf);
    assert!(
        linea.starts_with("confiar ok clave=verificacion.comando huella="),
        "{linea}"
    );
    let (huella, estado) = huella_y_estado(&c);
    assert_eq!(estado, tc2::confianza::Estado::Confiado);
    assert_eq!(huella.len(), 64, "{huella}");
    assert_eq!(
        r.lineas(),
        [
            format!("confirmar confiar verificacion.comando {huella}"),
            "token".to_owned(),
            "resolver".to_owned(),
        ]
    );
    let o = c.verificar("rapida");
    assert_eq!(o.status.code(), Some(0), "{}", volcado(&o));
    assert!(c.se_ejecuto());
}

/// Criterio 3 de TASK-292 (D4): si el cierre cambia durante el gesto (el
/// script que ejecuta la orden), `confiar` recalcula la huella antes de
/// guardar y sale `rechazada motivo=version-cambiada` sin guardar.
#[test]
fn t292_confiar_cierre_cambiado_durante_el_gesto_no_guarda() {
    let c = caso_confirmable("verificar-292-durante");
    let usuario = c.fx.carpeta_usuario();
    let r = Registro::default();
    let repo = c.repo.clone();
    let confirmador = Fijo {
        veredicto: concedida(),
        registro: &r,
        durante: Box::new(move || escribir(&repo, ruta_paso(), &cuerpo_paso(Paso::Rojo(4)))),
    };
    let fuente = Tokens::de(&[TOKEN_PERSONA], &r);
    let resolver = resolver(&r, comun::remoto::cuenta(1001, "ana"));
    let conf = Confirmacion {
        confirmador: &confirmador,
        fuente: &fuente,
        resolver: &resolver,
        carpeta_usuario: Some(&usuario),
    };
    assert_eq!(
        confiar_confirmado(&c, &conf),
        "confiar rechazada motivo=version-cambiada"
    );
    assert_eq!(en_el_almacen(&c), 0);
    assert_eq!(
        r.lineas()
            .iter()
            .map(|l| l.split(' ').take(3).collect::<Vec<_>>().join(" "))
            .collect::<Vec<_>>(),
        [
            "confirmar confiar verificacion.comando",
            "token",
            "resolver"
        ]
    );
    let o = c.verificar("rapida");
    assert_eq!(clave(&o, "confianza").as_deref(), Some("nunca"));
    assert!(!c.se_ejecuto());
}

/// TASK-292 (D3 y D7): sin orden configurada o sin `personas.yml` en la
/// base, `confiar --confirmar so` sale antes del gesto (ni desafio ni
/// token) y sin guardar.
#[test]
fn t292_confiar_sin_orden_o_sin_personas_no_pide_el_gesto() {
    let c = Caso::nuevo("verificar-292-previo");
    c.proyecto(Paso::Verde);
    let usuario = c.fx.carpeta_usuario();
    let r = Registro::default();
    let confirmador = Fijo::nuevo(concedida(), &r);
    let fuente = Tokens::de(&[TOKEN_PERSONA], &r);
    let resolver = resolver(&r, comun::remoto::cuenta(1001, "ana"));
    let conf = Confirmacion {
        confirmador: &confirmador,
        fuente: &fuente,
        resolver: &resolver,
        carpeta_usuario: Some(&usuario),
    };
    assert_eq!(
        confiar_confirmado(&c, &conf),
        "confiar rechazada motivo=identidad rol=persona"
    );
    c.fx.personas_en_base(&c.repo);
    escribir(&c.repo, ".taskcode/config.yml", "---\nformato: 2\n");
    assert_eq!(
        confiar_confirmado(&c, &conf),
        "confiar rechazada motivo=sin-orden clave=verificacion.comando"
    );
    assert!(r.lineas().is_empty(), "{:?}", r.lineas());
    assert_eq!(en_el_almacen(&c), 0);
}
