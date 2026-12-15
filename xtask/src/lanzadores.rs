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
/// los tres ASCII; en el `.cmd`, cada ejecucion va seguida de la lectura de
/// `%ERRORLEVEL%` y sin bloques entre parentesis (alli `%ERRORLEVEL%` se
/// leeria antes de ejecutar).
#[test]
fn lanzadores_ascii_con_sus_finales_de_linea() {
    let (sh, ps1, cmd) = (leer_del_repo(SH), leer_del_repo(PS1), leer_del_repo(CMD));
    for (nombre, texto) in [(SH, &sh), (PS1, &ps1), (CMD, &cmd)] {
        assert!(texto.is_ascii(), "{nombre} tiene caracteres no ASCII");
    }
    assert!(sh.starts_with("#!/bin/sh\n"));
    assert!(!sh.contains('\r'), "{SH} tiene \\r");
    assert_eq!(sh.lines().last(), Some("main \"$@\""));
    assert_eq!(ps1.lines().last(), Some("exit (Invoke-Tc2 $tc2.Exe $args)"));
    assert_eq!(
        cmd.matches('\n').count(),
        cmd.matches("\r\n").count(),
        "{CMD} sin CRLF"
    );
    let lineas: Vec<&str> = cmd.lines().map(|l| l.trim_end_matches('\r')).collect();
    let ejecuciones: Vec<usize> = (0..lineas.len())
        .filter(|&i| lineas[i].ends_with(" %*"))
        .collect();
    assert_eq!(
        ejecuciones.len(),
        3,
        "{CMD}: el exe de la cache, tc2.ps1 y el exe que deja tc2.ps1"
    );
    for i in ejecuciones {
        let tras = if lineas[i].starts_with('"') {
            "exit /b %ERRORLEVEL%"
        } else {
            assert!(
                lineas[i].contains(" -File \"%~dp0tc2.ps1\" "),
                "{}",
                lineas[i]
            );
            "set \"tc2_codigo=%ERRORLEVEL%\""
        };
        assert_eq!(lineas.get(i + 1), Some(&tras), "{}", lineas[i]);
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

/// El `plugin/cli.lock` del repo (TASK-193b) es el de la release de la
/// version del workspace, leido por los dos lanzadores: misma version, la
/// base de `v<version>`, el protocolo de `distribucion` y un fichero por
/// target. Lo genera `cargo xtask cli-lock` desde el `SHA256SUMS` publicado
/// (docs/distribucion/releases.md); subir la version sin regenerarlo falla
/// aqui.
#[test]
fn el_cli_lock_del_plugin_es_el_de_la_version_del_workspace() {
    let version = env!("CARGO_PKG_VERSION");
    let base = format!("https://github.com/charliebk/TaskCodeTwo/releases/download/v{version}/");
    let (sh, ps1) = leer_lock_con_los_dos(&leer_del_repo("plugin/cli.lock"));
    for (lanzador, leido) in [(SH, sh), (PS1, ps1)] {
        let leido = leido.unwrap_or_else(|e| panic!("{lanzador}: {e}"));
        let lineas: Vec<&str> = leido.lines().collect();
        assert_eq!(lineas.len(), TARGETS.len(), "{lanzador}: {leido}");
        for (linea, t) in lineas.iter().zip(TARGETS) {
            let campos: Vec<&str> = linea.split('|').collect();
            assert_eq!(
                campos[..5],
                [
                    "1",
                    version,
                    &format!("{PROTOCOLO}-{PROTOCOLO}"),
                    &base,
                    &t.fichero(version),
                ],
                "{lanzador}: {linea}"
            );
            assert_eq!(campos[5].len(), 64, "{lanzador}: {linea}");
        }
    }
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
        let quedan = ficheros(&dir.join("cli").join("2.0.0"));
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

/// Q-MEN-6 de la ronda 1: `Install-EnCache` de `tc2.ps1` baja a un temporal
/// con el pid y solo renombra al nombre final lo que casa con el sha256; con
/// el hash equivocado sale con el codigo de error y no queda nada, y con la
/// descarga cortada devuelve el error sin dejar nada. Como la de sh, con un
/// `Get-Descarga` falso que escribe y, si se le pide, falla.
#[test]
fn la_descarga_de_ps1_solo_deja_en_la_cache_un_binario_comprobado() {
    let ps1 = leer_del_repo(PS1);
    let funciones: String = ["Get-Sha256", "Install-EnCache"]
        .iter()
        .map(|n| funcion_ps1(&ps1, n))
        .collect();
    let correr = |suma: &str, cortada: bool| {
        let dir = temporal("cache-ps1");
        let cache = dir.join("cli").join("2.0.0");
        std::fs::create_dir_all(&cache).unwrap_or_else(|e| panic!("{e}"));
        let r = powershell(&format!(
            "{CABECERA_PS1}$repo = 'o/r'\n\
             function Get-Descarga([string]$url, [string]$fichero) {{\n    \
             [IO.File]::WriteAllText($fichero, 'binario')\n    \
             if (${cortada}) {{ throw 'cortada' }}\n}}\n\
             {funciones}\n\
             try {{\n    \
             $r = Install-EnCache 'http://127.0.0.1:1/tc2-x' '{suma}' '{}'\n    \
             if ($r) {{ \"devuelve $r\" }}\n\
             }} catch {{\n    \
             [Console]::Error.WriteLine($_.Exception.Message)\n    exit 3\n}}\n",
            cache.join("tc2.exe").to_string_lossy().replace('\'', "''")
        ));
        let quedan = ficheros(&cache);
        let contenido = std::fs::read_to_string(cache.join("tc2.exe"));
        let _ = std::fs::remove_dir_all(&dir);
        (r, quedan, contenido.ok())
    };
    let buena = sha256::hex(b"binario");
    // Bueno: solo el binario, con lo bajado.
    let (r, quedan, contenido) = correr(&buena, false);
    assert_eq!(r, Ok(String::new()));
    assert_eq!(quedan, ["tc2.exe"]);
    assert_eq!(contenido.as_deref(), Some("binario"));
    // Hash que no casa: sale con 3 y no queda nada.
    let (r, quedan, _) = correr(&"0".repeat(64), false);
    assert!(
        r.as_ref()
            .is_err_and(|e| e.starts_with("Some(3)") && e.contains("no casa con cli.lock")),
        "{r:?}"
    );
    assert!(quedan.is_empty(), "{quedan:?}");
    // Descarga cortada: devuelve el error, sin nada.
    let (r, quedan, _) = correr(&buena, true);
    assert_eq!(r, Ok("devuelve cortada".to_owned()));
    assert!(quedan.is_empty(), "{quedan:?}");
}

/// Los ficheros de `dir`, ordenados; ninguno si no existe.
fn ficheros(dir: &std::path::Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(dir)
        .map(|d| {
            d.flatten()
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default();
    v.sort();
    v
}

/// Los lanzadores de Windows ejecutados de verdad, con un `tc2.exe` de
/// mentira (un eco compilado con el `rustc` de la build) que se baja de un
/// servidor en 127.0.0.1.
#[cfg(windows)]
mod en_windows {
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::path::{Path, PathBuf};
    use std::process::{Command, Stdio};
    use std::sync::OnceLock;

    use distribucion::{TARGETS, sha256};

    use super::{CMD, PS1, ficheros, temporal};
    use crate::instaladores::leer_del_repo;

    /// Imprime sus argumentos entre corchetes, lo que le llega por la entrada
    /// y si la primera carpeta de su PSModulePath es la `pwsh7` del plugin
    /// de ensayo (la de quien lanza), y sale con 7; a `compatible` responde
    /// 0 sin mas, como un `tc2` aparte compatible.
    const ECO_RS: &str = "use std::io::Read;\nfn main() {\n    \
        let a: Vec<String> = std::env::args().skip(1).collect();\n    \
        if a.first().is_some_and(|x| x == \"compatible\") {\n        \
        std::process::exit(0);\n    }\n    \
        let mut e = String::new();\n    \
        let _ = std::io::stdin().read_to_string(&mut e);\n    \
        let mut s = format!(\"n={}\", a.len());\n    \
        for x in &a {\n        s.push_str(&format!(\" [{x}]\"));\n    }\n    \
        let p = std::env::var(\"PSModulePath\").unwrap_or_default();\n    \
        let pwsh7 = p.split(';').next().is_some_and(|d| d.ends_with(\"pwsh7\"));\n    \
        println!(\"{s} entrada=[{e}] pwsh7={pwsh7}\");\n    std::process::exit(7);\n}\n";

    /// Los argumentos que pierde Windows PowerShell 5.1 al llamar a un exe
    /// con `&` (Q-MEN-1 de la ronda 1) y las barras que `Invoke-Tc2` dobla
    /// antes de una comilla o al final (MEN-1 de la ronda 2).
    const RAROS: [&str; 10] = [
        "a b",
        "c\"d",
        "",
        "*",
        "x&y",
        r"a\",
        r"p q\",
        r#"z\"w"#,
        r"a\\",
        r#"m\\"n o"#,
    ];
    const ESPERADO: &str = r#"n=10 [a b] [c"d] [] [*] [x&y] [a\] [p q\] [z\"w] [a\\] [m\\"n o] entrada=[entrada] pwsh7=true"#;

    /// La carpeta de LOCALAPPDATA, con letras que no estan en las paginas de
    /// codigos de consola de Europa occidental (850, 437): la ruta de la cache
    /// no puede pasar por ellas.
    const LOCAL: &str = "local-\u{142}\u{f3}d\u{17a}-\u{732b}";

    /// Los bytes del eco, compilado una vez por ejecucion de las pruebas.
    fn eco() -> &'static [u8] {
        static ECO: OnceLock<Vec<u8>> = OnceLock::new();
        ECO.get_or_init(|| {
            let dir = temporal("eco");
            let fuente = dir.join("eco.rs");
            let exe = dir.join("eco.exe");
            std::fs::write(&fuente, ECO_RS).unwrap_or_else(|e| panic!("{e}"));
            let rustc = Path::new(env!("CARGO")).with_file_name("rustc.exe");
            let estado = Command::new(&rustc)
                .arg(&fuente)
                .arg("-o")
                .arg(&exe)
                .current_dir(&dir)
                .status()
                .unwrap_or_else(|e| panic!("{}: {e}", rustc.display()));
            assert!(estado.success(), "no compila el eco: {estado}");
            let bytes = std::fs::read(&exe).unwrap_or_else(|e| panic!("{e}"));
            let _ = std::fs::remove_dir_all(&dir);
            bytes
        })
    }

    /// Sirve `cuerpo` a cualquier GET en 127.0.0.1; devuelve la base.
    fn servir(cuerpo: &'static [u8]) -> String {
        let escucha = TcpListener::bind("127.0.0.1:0").unwrap_or_else(|e| panic!("{e}"));
        let puerto = escucha
            .local_addr()
            .unwrap_or_else(|e| panic!("{e}"))
            .port();
        std::thread::spawn(move || {
            for mut s in escucha.incoming().flatten() {
                let mut leido = Vec::new();
                let mut trozo = [0u8; 4096];
                while !leido.windows(4).any(|v| v == b"\r\n\r\n") {
                    match s.read(&mut trozo) {
                        Ok(0) | Err(_) => break,
                        Ok(n) => leido.extend_from_slice(&trozo[..n]),
                    }
                }
                let cabecera = format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    cuerpo.len()
                );
                let _ = s.write_all(cabecera.as_bytes());
                let _ = s.write_all(cuerpo);
            }
        });
        format!("http://127.0.0.1:{puerto}/")
    }

    /// Un plugin de ensayo: `bin/` con los dos lanzadores del repo,
    /// `cli.lock` con `version` como linea de la version y el sha256 del eco
    /// en todos los targets, [`LOCAL`] y `tmp` vacias para LOCALAPPDATA y
    /// TEMP, y en `pwsh7` un `Microsoft.PowerShell.Utility` que no carga,
    /// como el de pwsh 7 que la 5.1 hereda en PSModulePath (ver
    /// [`utility_que_no_carga`]).
    fn plugin(version: &str) -> PathBuf {
        let raiz = temporal("plugin");
        let bin = raiz.join("bin");
        let utility = raiz.join("pwsh7").join("Microsoft.PowerShell.Utility");
        for d in [&bin, &raiz.join(LOCAL), &raiz.join("tmp"), &utility] {
            std::fs::create_dir_all(d).unwrap_or_else(|e| panic!("{e}"));
        }
        utility_que_no_carga(&utility);
        for (ruta, nombre) in [(CMD, "tc2.cmd"), (PS1, "tc2.ps1")] {
            std::fs::write(bin.join(nombre), leer_del_repo(ruta)).unwrap_or_else(|e| panic!("{e}"));
        }
        let hash = sha256::hex(eco());
        let entradas: Vec<(String, String)> = TARGETS
            .iter()
            .map(|t| (t.fichero("2.0.0"), hash.clone()))
            .collect();
        let sumas = distribucion::sumas(&entradas).unwrap_or_else(|e| panic!("{e}"));
        let lock = distribucion::cli_lock("v2.0.0", "2.0.0", &sumas)
            .unwrap_or_else(|e| panic!("{e}"))
            .replace("version: \"2.0.0\"", version);
        std::fs::write(raiz.join("cli.lock"), lock).unwrap_or_else(|e| panic!("{e}"));
        raiz
    }

    /// Deja en `dir` un `Microsoft.PowerShell.Utility` que exporta lo mismo
    /// que el de serie de la 5.1 pero no carga, como el de pwsh 7: con el
    /// PSModulePath de quien lanza, la 5.1 no encuentra ninguna orden de
    /// Utility. Exportar solo unas pocas no vale: la primera que falta (el
    /// `Start-Sleep` del reintento de `Get-Descarga`) carga la de serie, y
    /// con ella las demas (IMP-1 de la ronda 2). El manifiesto es el de
    /// serie, en Latin-1 como el original, con `NestedModules` cambiado por
    /// un `u.psm1` que lanza un error.
    fn utility_que_no_carga(dir: &Path) {
        let windows = std::env::var_os("SystemRoot").unwrap_or_else(|| panic!("no hay SystemRoot"));
        let de_serie = Path::new(&windows)
            .join(r"System32\WindowsPowerShell\v1.0\Modules\Microsoft.PowerShell.Utility")
            .join("Microsoft.PowerShell.Utility.psd1");
        let bytes =
            std::fs::read(&de_serie).unwrap_or_else(|e| panic!("{}: {e}", de_serie.display()));
        let texto: String = bytes.iter().map(|&b| char::from(b)).collect();
        let mut cambiadas = 0;
        let manifiesto: String = texto
            .split_inclusive('\n')
            .map(|l| {
                if l.starts_with("NestedModules") {
                    cambiadas += 1;
                    "NestedModules=\"u.psm1\"\r\n"
                } else {
                    l
                }
            })
            .collect();
        assert_eq!(
            cambiadas,
            1,
            "{}: sin una linea NestedModules",
            de_serie.display()
        );
        let latin1: Vec<u8> = manifiesto
            .chars()
            .map(|c| u8::try_from(c).unwrap_or_else(|e| panic!("{e}")))
            .collect();
        for (nombre, contenido) in [
            ("Microsoft.PowerShell.Utility.psd1", latin1.as_slice()),
            ("u.psm1", b"throw 'modulo de pwsh 7'\n".as_slice()),
        ] {
            std::fs::write(dir.join(nombre), contenido).unwrap_or_else(|e| panic!("{e}"));
        }
    }

    #[derive(Clone, Copy, Debug)]
    enum Via {
        Cmd,
        Ps1,
    }

    /// La lista de carpetas de la variable `var` de las pruebas, con
    /// `delante` la primera.
    fn con_delante(var: &str, delante: Option<&Path>) -> std::ffi::OsString {
        let mut dirs: Vec<PathBuf> = delante.into_iter().map(Path::to_path_buf).collect();
        if let Some(lista) = std::env::var_os(var) {
            dirs.extend(std::env::split_paths(&lista));
        }
        std::env::join_paths(dirs).unwrap_or_else(|e| panic!("{e}"))
    }

    /// Ejecuta el lanzador por `via` con `args` y "entrada" por la entrada;
    /// devuelve el codigo, la salida y el error. Con `aparte`, esa carpeta
    /// va la primera del PATH.
    fn lanzar(
        raiz: &Path,
        via: Via,
        args: &[&str],
        base: &str,
        aparte: Option<&Path>,
    ) -> (Option<i32>, String, String) {
        let bin = raiz.join("bin");
        let mut orden = match via {
            Via::Cmd => Command::new(bin.join("tc2.cmd")),
            Via::Ps1 => {
                let mut c = Command::new("powershell.exe");
                c.args([
                    "-NoProfile",
                    "-NonInteractive",
                    "-ExecutionPolicy",
                    "Bypass",
                    "-File",
                ])
                .arg(bin.join("tc2.ps1"));
                c
            }
        };
        let mut hijo = orden
            .args(args)
            .env("LOCALAPPDATA", raiz.join(LOCAL))
            .env("TEMP", raiz.join("tmp"))
            .env("TMP", raiz.join("tmp"))
            .env("TC2_BASE_URL", base)
            .env_remove("TC2_LANZADOR_RUTA")
            .env("PATH", con_delante("PATH", aparte))
            .env(
                "PSModulePath",
                con_delante("PSModulePath", Some(&raiz.join("pwsh7"))),
            )
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap_or_else(|e| panic!("{via:?}: {e}"));
        if let Some(mut entrada) = hijo.stdin.take() {
            let _ = entrada.write_all(b"entrada");
        }
        let salida = hijo.wait_with_output().unwrap_or_else(|e| panic!("{e}"));
        (
            salida.status.code(),
            String::from_utf8_lossy(&salida.stdout).trim().to_owned(),
            String::from_utf8_lossy(&salida.stderr).trim().to_owned(),
        )
    }

    /// Q-MEN-1 de la ronda 1 y MEN-1 de la ronda 2: por `tc2.cmd` (camino
    /// frio y caliente) y por `tc2.ps1` (frio y caliente), los argumentos
    /// llegan intactos, con la entrada, el PSModulePath de quien lanza y el
    /// codigo de salida del binario. El frio deja en la cache solo el
    /// binario y en TEMP nada. IMP-1 de la ronda 2: el frio baja y comprueba
    /// el sha256 con el `Utility` de [`utility_que_no_carga`] delante.
    #[test]
    fn los_argumentos_llegan_intactos_por_los_lanzadores_de_windows() {
        let base = servir(eco());
        let raiz = plugin("version: \"2.0.0\"");
        let cache = raiz
            .join(LOCAL)
            .join("taskcodetwo")
            .join("cli")
            .join("2.0.0");
        for via in [Via::Cmd, Via::Ps1] {
            let _ = std::fs::remove_dir_all(&cache);
            for camino in ["frio", "caliente"] {
                let (codigo, salida, error) = lanzar(&raiz, via, &RAROS, &base, None);
                assert_eq!(
                    (codigo, salida.as_str()),
                    (Some(7), ESPERADO),
                    "{via:?} {camino}: {error}"
                );
                assert_eq!(ficheros(&cache), ["tc2.exe"], "{via:?} {camino}");
                assert!(ficheros(&raiz.join("tmp")).is_empty(), "{via:?} {camino}");
            }
        }
        let _ = std::fs::remove_dir_all(&raiz);
    }

    /// Sin el binario en la cache, la status line no descarga y usa el
    /// `tc2.exe` aparte compatible que elige `tc2.ps1`: `tc2.cmd` lo ejecuta
    /// por la ruta que este le deja en TC2_LANZADOR_RUTA, con sus
    /// argumentos, y no queda nada en TEMP ni en la cache.
    #[test]
    fn tc2_cmd_ejecuta_el_tc2_aparte_que_elige_tc2_ps1() {
        let raiz = plugin("version: \"2.0.0\"");
        let aparte = raiz.join("aparte");
        std::fs::create_dir_all(&aparte).unwrap_or_else(|e| panic!("{e}"));
        std::fs::write(aparte.join("tc2.exe"), eco()).unwrap_or_else(|e| panic!("{e}"));
        let (codigo, salida, error) = lanzar(
            &raiz,
            Via::Cmd,
            &["estado", "--stdin"],
            "http://127.0.0.1:1/",
            Some(&aparte),
        );
        assert_eq!(
            (codigo, salida.as_str()),
            (
                Some(7),
                "n=2 [estado] [--stdin] entrada=[entrada] pwsh7=true"
            ),
            "{error}"
        );
        assert!(ficheros(&raiz.join("tmp")).is_empty());
        assert!(ficheros(&raiz.join(LOCAL)).is_empty());
        let _ = std::fs::remove_dir_all(&raiz);
    }

    /// R-MEN-3 / Q-MEN-4 de la ronda 1: una version de `cli.lock` con `"`,
    /// `&`, `%` o `!` no rompe `tc2.cmd` ni se ejecuta: delega en `tc2.ps1`,
    /// que sale con 3 y el arreglo.
    #[test]
    fn tc2_cmd_con_una_version_rara_delega_en_tc2_ps1() {
        for version in [
            "version: \"2.0.0\" & echo INYECTADO & rem \"",
            "version: \"9.9.9\" & echo INYECTADO",
            "version: \"2.0.0&echo INYECTADO\"",
            "version: \"2.0.0%PATH%\"",
            "version: \"2.0.0!PATH!\"",
        ] {
            let raiz = plugin(version);
            let (codigo, salida, error) =
                lanzar(&raiz, Via::Cmd, &["version"], "http://127.0.0.1:1/", None);
            assert_eq!(codigo, Some(3), "{version}: {salida} {error}");
            assert!(
                error.contains("cli.lock trae una version que no vale"),
                "{version}: {error}"
            );
            assert!(salida.is_empty(), "{version}: {salida}");
            let _ = std::fs::remove_dir_all(&raiz);
        }
    }
}
