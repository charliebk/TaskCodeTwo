//! Referencia generada desde el codigo (F8-5, TASK-062a): el documento
//! publicado es el que genera `tc2`, cada orden que lista existe en el
//! binario y la ayuda del terminal sale de la misma fuente.

#![allow(clippy::panic, clippy::expect_used, clippy::unwrap_used)]

mod comun;

use std::path::PathBuf;

use tc2::i18n::Idioma;
use tc2::referencia;

use comun::{Fixture, texto};

fn ruta(fichero: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs")
        .join(fichero)
}

/// Criterio 2: `docs/referencia.md` y `docs/referencia.en.md` son los que
/// genera el codigo, byte a byte (salvo `\r\n`, que no decide el codigo).
#[test]
fn referencia_publicada_es_la_generada() {
    let escribir = std::env::var_os("TC2_ESCRIBIR_REFERENCIA").is_some_and(|v| v == "1");
    for (idioma, fichero) in [
        (Idioma::Es, "referencia.md"),
        (Idioma::En, "referencia.en.md"),
    ] {
        let generada = referencia::markdown(idioma);
        let ruta = ruta(fichero);
        if escribir {
            std::fs::write(&ruta, &generada).unwrap();
        }
        let publicada = std::fs::read_to_string(&ruta)
            .unwrap_or_default()
            .replace("\r\n", "\n");
        assert!(
            publicada == generada,
            "{} no es la referencia que genera el codigo: regenerala con TC2_ESCRIBIR_REFERENCIA=1 cargo test -p tc2 --test referencia",
            ruta.display()
        );
    }
}

/// Criterio 3: cada orden de la referencia existe en el binario. Se lanza
/// con una opcion que no existe, en una carpeta vacia fuera de cualquier
/// repo y con las carpetas de usuario dentro de la fixture: ninguna orden
/// llega a trabajar, y ninguna puede responder «orden desconocida».
#[test]
fn cada_orden_de_la_referencia_existe_en_el_binario() {
    let f = Fixture::nueva("referencia-ordenes");
    let casa = f.raiz.join("casa");
    std::fs::create_dir_all(&casa).unwrap();
    let mut entorno = f.entorno();
    for v in [
        "HOME",
        "USERPROFILE",
        "APPDATA",
        "LOCALAPPDATA",
        "XDG_CACHE_HOME",
        "XDG_CONFIG_HOME",
    ] {
        entorno.push((v.into(), casa.clone().into_os_string()));
    }
    entorno.push((
        "GIT_CEILING_DIRECTORIES".into(),
        f.raiz.clone().into_os_string(),
    ));
    let desconocida = "orden desconocida";
    let entradas = referencia::entradas(Idioma::Es);
    assert!(entradas.len() > 30, "solo {} ordenes", entradas.len());
    for e in entradas {
        let (_, _, stderr) = comun::correr(
            &f.raiz,
            entorno.clone(),
            &[e.orden, "--opcion-que-no-existe-062a"],
        );
        assert!(!stderr.contains(desconocida), "{}: {stderr}", e.orden);
    }
    // El control: una orden que no esta en la referencia si lo dice.
    let (_, _, stderr) = comun::correr(&f.raiz, entorno, &["no-existe-062a"]);
    assert!(stderr.contains(desconocida), "{stderr}");
}

/// Criterio 4: `--help`, `-h` y `ayuda` salen con 0 y con el texto
/// generado; `ayuda <orden>` da su uso y lo que hace.
#[test]
fn help_h_y_ayuda_dan_la_referencia() {
    let lista = referencia::lista(Idioma::Es);
    for args in [&["--help"][..], &["-h"], &["ayuda"]] {
        let o = comun::orden_tc2().args(args).output().unwrap();
        assert_eq!(o.status.code(), Some(0), "{args:?}");
        let stdout = texto(&o.stdout);
        assert!(
            stdout.starts_with("ayuda ok ordenes="),
            "{args:?}: {stdout}"
        );
        assert!(stdout.ends_with(&lista), "{args:?}: {stdout}");
        // La lista dice que hace cada orden: no se compara solo consigo misma.
        for e in referencia::entradas(Idioma::Es) {
            assert!(
                stdout
                    .lines()
                    .any(|l| l.starts_with(&format!("  {} ", e.orden))
                        && l.ends_with(&format!("  {}", e.que))),
                "{args:?}: falta «{}» con su descripcion: {stdout}",
                e.orden
            );
        }
        assert!(
            stdout.contains(
                "
  start            Toma una tarea y abre su rama.
"
            ),
            "{args:?}: {stdout}"
        );
        assert!(o.stderr.is_empty(), "{args:?}");
    }
    let esperado = referencia::de_orden("start", Idioma::En).unwrap();
    for args in [["ayuda", "start"], ["-h", "start"]] {
        let o = comun::orden_tc2()
            .args(args)
            .env(tc2::i18n::VARIABLE, "en")
            .output()
            .unwrap();
        assert_eq!(o.status.code(), Some(0), "{args:?}");
        let stdout = texto(&o.stdout);
        assert!(stdout.ends_with(&esperado), "{args:?}: {stdout}");
    }
    assert!(
        esperado.starts_with("tc2 start [--json] TASK-NNN\n"),
        "{esperado}"
    );
}
