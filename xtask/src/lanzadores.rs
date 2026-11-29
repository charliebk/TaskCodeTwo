//! Pruebas de los lanzadores del plugin (`plugin/bin/tc2`, `tc2.ps1` y
//! `tc2.cmd`; TASK-114, F2-12b, ADR F1-14 punto 4).
//!
//! Lo que copian de los instaladores tiene que ser identico byte a byte; la
//! tabla de alias, la de P12; la lectura de `cli.lock`, la del formato que
//! escribe `distribucion::cli_lock` (tambien con CRLF); la regla de version,
//! la de `distribucion::version_valida`. Las protecciones de la descarga
//! (sha256 de 64 hex, temporal y renombrado) se ejecutan de verdad con bash
//! y con PowerShell. El recorrido entero, con el binario real, lo prueba el
//! job `lanzador-ensayo` de `release.yml` en Windows, macOS y Linux.
#![allow(clippy::panic)] // modulo solo de test: panic! es la forma de fallar

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use distribucion::{PROTOCOLO, STATUS_LINE, TARGETS, sha256, version_valida};

use crate::instaladores::{alias_de_p12, alias_en, funcion_sh, leer_del_repo};
use crate::workflows::bash;

const SH: &str = "plugin/bin/tc2";
const PS1: &str = "plugin/bin/tc2.ps1";
const CMD: &str = "plugin/bin/tc2.cmd";

/// Funciones de `install.sh` que el lanzador sh copia tal cual.
const COPIAS_SH: [&str; 7] = [
    "hay",
    "destinos",
    "redirecciones_https",
    "descargar",
    "detectar_alias",
    "sha256_de",
    "base_admitida",
];

/// Funciones de `install.ps1` que `tc2.ps1` copia tal cual.
const COPIAS_PS1: [&str; 4] = [
    "Get-Descarga",
    "Get-AliasP12",
    "Assert-BaseUrl",
    "Get-Sha256",
];

/// La definicion de la funcion anidada `nombre` de un script de PowerShell:
/// de `    function <nombre>` a la primera `    }` en la columna 4.
fn funcion_ps1(texto: &str, nombre: &str) -> String {
    let inicio = format!("    function {nombre}");
    let desde = texto
        .match_indices(&inicio)
        .map(|(i, _)| i)
        .find(|&i| {
            texto[i + inicio.len()..]
                .chars()
                .next()
                .is_some_and(|c| c == '(' || c == ' ')
        })
        .unwrap_or_else(|| panic!("sin funcion {nombre}"));
    let resto = &texto[desde..];
    let fin = resto
        .find("\n    }\n")
        .unwrap_or_else(|| panic!("{nombre} sin cerrar"));
    resto[..fin + 6].to_owned()
}

/// Una carpeta nueva y vacia en el temporal del sistema.
fn temporal(prefijo: &str) -> PathBuf {
    static N: AtomicUsize = AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!(
        "tc2-xtask-lanzador-{prefijo}-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
    dir
}

/// Ejecuta `script` con PowerShell (`pwsh` o, en Windows, el `powershell`
/// de serie) desde un fichero: `Ok` con lo que imprime, recortado, o `Err`
/// con el codigo y el error. Sin PowerShell la prueba falla: los runners de
/// la CI lo traen en los tres sistemas.
fn powershell(script: &str) -> Result<String, String> {
    let dir = temporal("ps1");
    let ruta = dir.join("prueba.ps1");
    std::fs::write(&ruta, script).unwrap_or_else(|e| panic!("{}: {e}", ruta.display()));
    let candidatos: &[&str] = if cfg!(windows) {
        &["pwsh", "powershell"]
    } else {
        &["pwsh"]
    };
    let salida = candidatos
        .iter()
        .find_map(|exe| {
            std::process::Command::new(exe)
                .args([
                    "-NoProfile",
                    "-NonInteractive",
                    "-ExecutionPolicy",
                    "Bypass",
                    "-File",
                ])
                .arg(&ruta)
                .output()
                .ok()
        })
        .unwrap_or_else(|| panic!("sin PowerShell (pwsh) en el PATH"));
    let _ = std::fs::remove_dir_all(&dir);
    if salida.status.success() {
        Ok(String::from_utf8_lossy(&salida.stdout).trim().to_owned())
    } else {
        Err(format!(
            "{:?}: {}{}",
            salida.status.code(),
            String::from_utf8_lossy(&salida.stdout).trim(),
            String::from_utf8_lossy(&salida.stderr).trim()
        ))
    }
}

/// Cabecera de los scripts de PowerShell de las pruebas: el modo estricto
/// del lanzador y un `Fallo` que lanza, como el suyo.
const CABECERA_PS1: &str = "Set-StrictMode -Version 2.0\n$ErrorActionPreference = 'Stop'\n\
     function Fallo([string]$p, [string]$a) { throw \"FALLO $p\" }\n";

/// `fallo` del lanzador sh, para los trozos que se ejecutan con bash.
fn fallo_sh() -> String {
    funcion_sh(&leer_del_repo(SH), "fallo")
}

#[test]
fn las_copias_son_identicas_a_los_instaladores() {
    let (sh, install_sh) = (leer_del_repo(SH), leer_del_repo("instalar/install.sh"));
    for nombre in COPIAS_SH {
        assert_eq!(
            funcion_sh(&sh, nombre),
            funcion_sh(&install_sh, nombre),
            "{nombre}: la copia de {SH} no es la de install.sh"
        );
    }
    let (ps1, install_ps1) = (leer_del_repo(PS1), leer_del_repo("instalar/install.ps1"));
    for nombre in COPIAS_PS1 {
        assert_eq!(
            funcion_ps1(&ps1, nombre),
            funcion_ps1(&install_ps1, nombre),
            "{nombre}: la copia de {PS1} no es la de install.ps1"
        );
    }
}

#[test]
fn la_tabla_de_alias_de_los_lanzadores_es_la_de_p12() {
    assert_eq!(alias_en(&leer_del_repo(SH)), alias_de_p12(false));
    assert_eq!(alias_en(&leer_del_repo(PS1)), alias_de_p12(true));
}

/// sh sin `\r` (lo ejecuta su shebang) y `.cmd` con CRLF (lo lee cmd.exe),
/// los tres ASCII; en el `.cmd`, cada ejecucion va seguida de
/// `exit /b %ERRORLEVEL%` y sin bloques entre parentesis (alli `%ERRORLEVEL%`
/// se leeria antes de ejecutar).
#[test]
fn lanzadores_ascii_con_sus_finales_de_linea() {
    let (sh, ps1, cmd) = (leer_del_repo(SH), leer_del_repo(PS1), leer_del_repo(CMD));
    for (nombre, texto) in [(SH, &sh), (PS1, &ps1), (CMD, &cmd)] {
        assert!(texto.is_ascii(), "{nombre} tiene caracteres no ASCII");
    }
    assert!(sh.starts_with("#!/bin/sh\n"));
    assert!(!sh.contains('\r'), "{SH} tiene \\r");
    assert_eq!(sh.lines().last(), Some("main \"$@\""));
    assert_eq!(ps1.lines().last(), Some("exit $LASTEXITCODE"));
    assert_eq!(
        cmd.matches('\n').count(),
        cmd.matches("\r\n").count(),
        "{CMD} sin CRLF"
    );
    let lineas: Vec<&str> = cmd.lines().map(|l| l.trim_end_matches('\r')).collect();
    let ejecuciones: Vec<usize> = (0..lineas.len())
        .filter(|&i| lineas[i].ends_with(" %*"))
        .collect();
    assert_eq!(ejecuciones.len(), 2, "{CMD}: el exe y tc2.ps1");
    for i in ejecuciones {
        assert_eq!(
            lineas.get(i + 1),
            Some(&"exit /b %ERRORLEVEL%"),
            "{}",
            lineas[i]
        );
        assert!(lineas[i].starts_with('"') || lineas[i].contains(" -File \"%~dp0"));
    }
    assert!(
        !lineas
            .iter()
            .any(|l| !l.starts_with("rem ") && (l.ends_with('(') || l.starts_with(')'))),
        "{CMD} con un bloque entre parentesis"
    );
}

/// D2: la status line (`tc2 estado --stdin`, la de `distribucion`) no
/// descarga; los dos lanzadores con camino frio la reconocen igual.
#[test]
fn los_lanzadores_reconocen_la_status_line() {
    let palabras: Vec<&str> = STATUS_LINE.split(' ').collect();
    let [_, orden, opcion] = palabras.as_slice() else {
        panic!("STATUS_LINE no es tc2 <orden> <opcion>: {STATUS_LINE}");
    };
    assert!(leer_del_repo(SH).contains(&format!(
        "[ \"$#\" -eq 2 ] && [ \"$1\" = {orden} ] && [ \"$2\" = {opcion} ]"
    )));
    assert!(leer_del_repo(PS1).contains(&format!(
        "$argumentos.Count -eq 2 -and $argumentos[0] -ceq '{orden}' -and $argumentos[1] -ceq '{opcion}'"
    )));
}

/// El `cli.lock` de una release de ensayo, con un hash distinto por target.
fn lock_de_ensayo() -> (String, Vec<String>) {
    let hashes: Vec<String> = (0..TARGETS.len())
        .map(|i| format!("{:x}", i + 10).repeat(64))
        .collect();
    let entradas: Vec<(String, String)> = TARGETS
        .iter()
        .zip(&hashes)
        .map(|(t, h)| (t.fichero("2.0.0"), h.clone()))
        .collect();
    let sumas = distribucion::sumas(&entradas).unwrap_or_else(|e| panic!("{e}"));
    let lock =
        distribucion::cli_lock("v2.0.0-rc.1", "2.0.0", &sumas).unwrap_or_else(|e| panic!("{e}"));
    (lock, hashes)
}

/// Lo que tienen que leer los dos lanzadores de [`lock_de_ensayo`]: por
/// target, `formato|version|protocolo|base|fichero|sha256`.
fn esperado_del_lock(hashes: &[String]) -> String {
    TARGETS
        .iter()
        .zip(hashes)
        .map(|(t, h)| {
            format!(
                "1|2.0.0|{PROTOCOLO}-{PROTOCOLO}|https://github.com/charliebk/TaskCodeTwo/releases/download/v2.0.0-rc.1/|{}|{h}",
                t.fichero("2.0.0")
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// `leer_lock` (sh) y `Read-CliLock` (ps1) sobre `lock` escrito en un fichero.
fn leer_lock_con_los_dos(lock: &str) -> (Result<String, String>, Result<String, String>) {
    let dir = temporal("lock");
    let ruta = dir.join("cli.lock");
    std::fs::write(&ruta, lock).unwrap_or_else(|e| panic!("{}: {e}", ruta.display()));
    let alias: Vec<&str> = TARGETS.iter().map(|t| t.alias).collect();
    let sh = bash(
        &format!(
            "{}for a in {}; do leer_lock \"$LOCK\" \"$a\"; printf '%s|%s|%s|%s|%s|%s\\n' \
             \"$lock_formato\" \"$lock_version\" \"$lock_protocolo\" \"$lock_base\" \
             \"$lock_fichero\" \"$lock_sha256\"; done",
            funcion_sh(&leer_del_repo(SH), "leer_lock"),
            alias.join(" ")
        ),
        &[("LOCK", &ruta.to_string_lossy())],
    );
    let ps1 = powershell(&format!(
        "{CABECERA_PS1}{}\nforeach ($a in @('{}')) {{\n    $l = Read-CliLock '{}' $a\n    \
         Write-Output ('{{0}}|{{1}}|{{2}}|{{3}}|{{4}}|{{5}}' -f $l.formato, $l.version, \
         $l.protocolo, $l.base, $l.fichero, $l.sha256)\n}}\n",
        funcion_ps1(&leer_del_repo(PS1), "Read-CliLock"),
        alias.join("', '"),
        ruta.to_string_lossy().replace('\'', "''")
    ));
    let _ = std::fs::remove_dir_all(&dir);
    (sh, ps1.map(|s| s.replace("\r\n", "\n")))
}

/// La forma de linea de `cli.lock` es contrato: los dos lanzadores leen de
/// la salida de `distribucion::cli_lock` la version, el protocolo, la base y
/// el fichero y el sha256 de cada target.
#[test]
fn los_lanzadores_leen_lo_que_escribe_cli_lock() {
    let (lock, hashes) = lock_de_ensayo();
    let esperado = esperado_del_lock(&hashes);
    let (sh, ps1) = leer_lock_con_los_dos(&lock);
    assert_eq!(sh, Ok(esperado.clone()), "{SH}");
    assert_eq!(ps1, Ok(esperado), "{PS1}");
}

/// Proteccion de riesgos: con un checkout CRLF de `cli.lock`, el `\r` no
/// entra en ningun valor (si no, la version seria `2.0.0\r` y el hash nunca
/// casaria).
#[test]
fn el_cr_de_un_cli_lock_con_crlf_no_entra_en_los_valores() {
    let (lock, hashes) = lock_de_ensayo();
    let (sh, ps1) = leer_lock_con_los_dos(&lock.replace('\n', "\r\n"));
    let esperado = esperado_del_lock(&hashes);
    assert_eq!(sh, Ok(esperado.clone()), "{SH}");
    assert_eq!(ps1, Ok(esperado), "{PS1}");
}

/// La regla de version de los dos lanzadores es la de
/// `distribucion::version_valida`, caso a caso (incluidos los que sacarian
/// la ruta de la cache).
#[test]
fn la_regla_de_version_de_los_lanzadores_es_la_de_rust() {
    let casos = [
        "1.2.3",
        "10.20.30",
        "0.0.0",
        "1.2.3-rc.1",
        "1.2.3-a-b",
        "1.2.3--",
        "123456789.0.0",
        "1234567890.0.0",
        "01.02.03",
        "1.2",
        "1.2.3.4",
        "",
        "1..3",
        ".1.2",
        "1.2.",
        "1.2.3-",
        "1.2.x",
        "a.b.c",
        "1.2.3-a b",
        "1.2.3-a/b",
        "1.2.3-a\\b",
        "../x",
        "-1.2.3",
        "1.2.3_x",
        "1.2.3-.",
    ];
    let esperado: Vec<&str> = casos
        .iter()
        .map(|v| if version_valida(v) { "1" } else { "0" })
        .collect();
    assert!(esperado.contains(&"1") && esperado.contains(&"0"));
    let sh = bash(
        &format!(
            "{}printf '%s\\n' \"$CASOS\" | while IFS= read -r v; do \
             if version_valida \"$v\"; then echo 1; else echo 0; fi; done",
            funcion_sh(&leer_del_repo(SH), "version_valida")
        ),
        &[("CASOS", &casos.join("\n"))],
    );
    assert_eq!(sh, Ok(esperado.join("\n")), "{SH}");
    let lista: Vec<String> = casos.iter().map(|c| format!("'{c}'")).collect();
    let ps1 = powershell(&format!(
        "{CABECERA_PS1}{}\nforeach ($v in @({})) {{ if (Test-VersionValida $v) {{ '1' }} else {{ '0' }} }}\n",
        funcion_ps1(&leer_del_repo(PS1), "Test-VersionValida"),
        lista.join(", ")
    ));
    assert_eq!(
        ps1.map(|s| s.replace("\r\n", "\n")),
        Ok(esperado.join("\n")),
        "{PS1}"
    );
}

/// Proteccion de riesgos: si la herramienta de sha256 falla o no da 64 hex,
/// no se sigue (nunca se compara una suma vacia con otra). En sh, con un
/// `sha256sum` falso; en PowerShell, con un `Get-FileHash` falso (una funcion
/// gana a la cmdlet).
#[test]
fn sin_64_hex_la_suma_no_sigue() {
    let dir = temporal("suma");
    std::fs::write(dir.join("f"), "abc").unwrap_or_else(|e| panic!("{e}"));
    let buena = sha256::hex(b"abc");
    let funciones = format!(
        "{}{}{}",
        fallo_sh(),
        funcion_sh(&leer_del_repo(SH), "hay"),
        funcion_sh(&leer_del_repo(SH), "sha256_de")
    );
    let script = format!(
        "cd \"$DIR\" && mkdir -p falsos && printf '#!/bin/sh\\nprintf \"%%s\\\\n\" \"$FALSO_SALIDA\"\\nexit \"$FALSO_CODIGO\"\\n' >falsos/sha256sum && chmod +x falsos/sha256sum && PATH=\"$PWD/falsos:$PATH\"\n{funciones}sha256_de f"
    );
    let dir_texto = dir.to_string_lossy().into_owned();
    let correr = |salida: &str, codigo: &str| {
        bash(
            &script,
            &[
                ("DIR", &dir_texto),
                ("FALSO_SALIDA", salida),
                ("FALSO_CODIGO", codigo),
            ],
        )
    };
    assert_eq!(correr(&format!("{buena}  f"), "0"), Ok(buena.clone()));
    assert_eq!(correr(&format!("\\{buena}  f"), "0"), Ok(buena.clone()));
    for (salida, codigo) in [
        ("zz  f".to_owned(), "0"),
        (String::new(), "0"),
        (format!("{buena}  f"), "1"),
        (format!("{}  f", &buena[..63]), "0"),
        (format!("{}  f", buena.to_uppercase()), "0"),
    ] {
        let r = correr(&salida, codigo);
        assert!(r.is_err(), "{salida:?} {codigo}: {r:?}");
    }
    let ps1 = |hash: &str| {
        powershell(&format!(
            "{CABECERA_PS1}function Get-FileHash {{ [pscustomobject]@{{ Hash = '{hash}' }} }}\n{}\nGet-Sha256 'x'\n",
            funcion_ps1(&leer_del_repo(PS1), "Get-Sha256")
        ))
    };
    assert_eq!(ps1(&buena.to_uppercase()), Ok(buena.clone()));
    for malo in ["", "zz", &buena[..63]] {
        assert!(ps1(malo).is_err(), "{malo:?}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// Proteccion de riesgos: `instalar_en_cache` baja a un temporal con el pid
/// y solo renombra al nombre final lo que casa con el sha256; con el hash
/// equivocado o la descarga cortada no queda ni el binario ni el temporal.
/// Con un `curl` falso que escribe en `-o` y sale con el codigo dado.
#[test]
fn la_descarga_solo_deja_en_la_cache_un_binario_comprobado() {
    let sh = leer_del_repo(SH);
    let funciones: String = [
        "fallo",
        "hay",
        "destinos",
        "redirecciones_https",
        "descargar",
        "sha256_de",
        "instalar_en_cache",
    ]
    .iter()
    .map(|n| funcion_sh(&sh, n))
    .collect();
    let curl = "#!/bin/sh\\nwhile [ \"$#\" -gt 0 ]; do [ \"$1\" = -o ] && printf %%s \"$FALSO_CONTENIDO\" >\"$2\"; shift; done\\nexit \"$FALSO_CODIGO\"\\n";
    let script = format!(
        "cd \"$DIR\" && mkdir -p falsos cli/2.0.0 && printf '{curl}' >falsos/curl && chmod +x falsos/curl && PATH=\"$PWD/falsos:$PATH\"\nREPO=o/r\n{funciones}instalar_en_cache http://127.0.0.1:1/tc2-x \"$SUMA\" cli/2.0.0/tc2 || echo \"devuelve $?\""
    );
    let correr = |suma: &str, codigo: &str| {
        let dir = temporal("cache");
        let r = bash(
            &script,
            &[
                ("DIR", &dir.to_string_lossy()),
                ("SUMA", suma),
                ("FALSO_CONTENIDO", "binario"),
                ("FALSO_CODIGO", codigo),
            ],
        );
        let mut quedan: Vec<String> = std::fs::read_dir(dir.join("cli").join("2.0.0"))
            .map(|d| {
                d.flatten()
                    .map(|e| e.file_name().to_string_lossy().into_owned())
                    .collect()
            })
            .unwrap_or_default();
        quedan.sort();
        let contenido = std::fs::read_to_string(dir.join("cli").join("2.0.0").join("tc2"));
        let _ = std::fs::remove_dir_all(&dir);
        (r, quedan, contenido.ok())
    };
    let buena = sha256::hex(b"binario");
    // Bueno: solo el binario, con lo bajado.
    let (r, quedan, contenido) = correr(&buena, "0");
    assert_eq!(r, Ok(String::new()));
    assert_eq!(quedan, ["tc2"]);
    assert_eq!(contenido.as_deref(), Some("binario"));
    // Hash que no casa: sale con 3 y no queda nada.
    let (r, quedan, _) = correr(&"0".repeat(64), "0");
    assert!(
        r.as_ref()
            .is_err_and(|e| e.starts_with("Some(3)") && e.contains("no casa con cli.lock")),
        "{r:?}"
    );
    assert!(quedan.is_empty(), "{quedan:?}");
    // Descarga cortada (curl escribe y falla): devuelve 1, sin nada.
    let (r, quedan, _) = correr(&buena, "56");
    assert_eq!(r, Ok("devuelve 1".to_owned()));
    assert!(quedan.is_empty(), "{quedan:?}");
}
