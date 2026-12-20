//! F3-4: `tc2 roadmap` con el binario real sobre clones con remoto bare
//! (C2 a C6 de TASK-031) y sobre la instantanea de ToolsaWeb de TASK-030.

#![allow(clippy::panic, clippy::expect_used, clippy::unwrap_used)]

mod comun;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use comun::tareas::{juego_de_next, tarea};
use comun::toolsaweb::{self, TW_ESPERADO, TW_HITOS};
use comun::{Fixture, escribir, valor};
use tc2::estado::{self, Estado, Fallo};
use tc2::plataforma::Personas;
use tc2::roadmap::{self, generar::ids_de_la_linea, mermaid, zona};
use tc2::situacion::{self, ROADMAP};
use tc2::tarea::{Cuerpo, Tarea};

const RAMA: &str = estado::RAMA;

/// `tc2 <args>` que tiene que salir con `codigo`; devuelve stdout.
fn con_codigo(f: &Fixture, dir: &Path, args: &[&str], codigo: i32) -> String {
    let (c, out, err) = comun::correr(dir, f.entorno(), args);
    assert_eq!(c, Some(codigo), "tc2 {args:?}: {out} {err}");
    out
}

/// `ROADMAP.md` publicado en el remoto, que tiene que ser UTF-8 valido (sin
/// pasar por `from_utf8_lossy`: los bytes tal cual).
fn roadmap_publicado(f: &Fixture, bare: &Path) -> String {
    String::from_utf8(f.publicado_bytes(bare, ROADMAP)).unwrap()
}

/// Lote de `import` fuera del repo.
fn lote(f: &Fixture, nombre: &str) -> PathBuf {
    let ruta = f.raiz.join(format!("{nombre}.md"));
    std::fs::write(
        &ruta,
        format!(
            "---\nlote: {nombre}\nsprint: 2\n---\n# Plan\n\n### H1 Uno de {nombre}\n> Objetivo\n- Criterio\n\n### H2 Dos de {nombre}\n> Objetivo\n- Criterio\nDependencias: H1\n"
        ),
    )
    .unwrap();
    ruta
}

/// Clon con remoto, la rama de estado creada por un `new` y montada en
/// `tareas/`.
fn con_estado_montado(f: &Fixture) -> (PathBuf, PathBuf) {
    let (bare, clon) = f.remoto_y_clon();
    con_codigo(f, &clon, &["new", "Primera"], 0);
    assert!(estado::montar(&f.git(), &clon).resultado.es_exito());
    (bare, clon)
}

/// 4D-19: la transaccion con ROADMAP publica el `ROADMAP.md` regenerado en
/// el mismo commit que los cambios de la operacion.
#[test]
fn la_transaccion_con_roadmap_lo_publica_en_el_mismo_commit() {
    let f = Fixture::nueva("roadmap-transaccion");
    let (bare, clon) = f.remoto_y_clon();
    let op = comun::ops::Poner(vec![("notas/a.md".to_owned(), "a\n".to_owned())]);
    let i = roadmap::transaccion_con_roadmap(&f.git(), &clon, &comun::ops::sin_catalogo, &op);
    assert_eq!(i.resultado, tc2::contrato::Resultado::Ok, "{}", i.linea());
    let tocados = f.crudo(&bare, &["show", "--name-only", "--format=", RAMA]);
    let tocados: Vec<&str> = tocados.lines().collect();
    assert!(tocados.contains(&"notas/a.md"), "{tocados:?}");
    assert!(tocados.contains(&ROADMAP), "{tocados:?}");
    assert!(roadmap_publicado(&f, &bare).starts_with("# "));
}

/// C2: la zona manual editada en `tareas/ROADMAP.md` (con CRLF) se publica
/// con `--escribir` y sigue identica byte a byte tras `new`, `import` y otro
/// `--escribir`; la carpeta montada queda al dia.
#[test]
fn zona_manual_editada_sobrevive_a_new_import_y_escribir() {
    let f = Fixture::nueva("roadmap-zona");
    let (bare, clon) = con_estado_montado(&f);
    let zona_nueva = "<!-- manual:inicio (a mano) -->\r\n## Hitos\r\n\r\n### H2 — Segundo  \r\nCon \u{a0}espacios raros\t y | barras\r\n### H0 — Base\r\n<!-- manual:fin -->\r\n";
    let fichero = clon.join("tareas").join(ROADMAP);
    let antes = std::fs::read_to_string(&fichero).unwrap();
    let Ok(Some(vieja)) = zona::extraer(&antes) else {
        panic!("sin zona: {antes}")
    };
    std::fs::write(&fichero, antes.replace(vieja, zona_nueva)).unwrap();

    let out = con_codigo(&f, &clon, &["roadmap", "--escribir"], 0);
    assert!(out.contains(" tareas=al-dia"), "{out}");
    let comprobar = |paso: &str| {
        let r = roadmap_publicado(&f, &bare);
        assert_eq!(zona::extraer(&r), Ok(Some(zona_nueva)), "tras {paso}");
        assert_eq!(
            f.crudo(&clon.join("tareas"), &["status", "--porcelain"]),
            "",
            "tras {paso}"
        );
    };
    comprobar("roadmap --escribir");
    // La zona manda en el orden de los hitos y en los apartados.
    assert!(roadmap_publicado(&f, &bare).contains("\n## H0 — Base\n"));
    con_codigo(&f, &clon, &["new", "Segunda"], 0);
    comprobar("new");
    let ruta = lote(&f, "zona");
    con_codigo(&f, &clon, &["import", ruta.to_str().unwrap()], 0);
    comprobar("import");
    let out = con_codigo(&f, &clon, &["roadmap", "--escribir"], 0);
    assert!(out.starts_with("roadmap sin-cambios"), "{out}");
    comprobar("el segundo --escribir");
    assert!(roadmap_publicado(&f, &bare).contains("\n## H2 — Segundo\n"));
    // Lo que hay en la carpeta montada es lo publicado.
    assert_eq!(
        std::fs::read_to_string(&fichero).unwrap(),
        roadmap_publicado(&f, &bare)
    );
}

/// MEN-7 de calidad de la revision 1 (TASK-123, C2): con
/// `tareas/ROADMAP.md` entero en CRLF, o con `\r` sueltos dentro de la
/// zona, la zona se publica byte a byte con `--escribir` y sigue igual tras
/// `new` (con `core.autocrlf=false`, el de las fixtures).
#[test]
fn zona_con_crlf_puro_o_cr_sueltos_se_conserva() {
    for (variante, nota, salto) in [
        ("crlf-puro", "Nota", "\r\n"),
        ("cr-sueltos", "Nota\rcon\r\rretornos sueltos", "\n"),
    ] {
        let f = Fixture::nueva(&format!("roadmap-{variante}"));
        let (bare, clon) = con_estado_montado(&f);
        let fichero = clon.join("tareas").join(ROADMAP);
        let antes = std::fs::read_to_string(&fichero).unwrap();
        let Ok(Some(vieja)) = zona::extraer(&antes) else {
            panic!("sin zona: {antes}")
        };
        let zona_nueva = vieja
            .replacen("\n## Hitos\n", &format!("\n## Hitos\n{nota}\n"), 1)
            .replace('\n', salto);
        let editado = antes
            .replace('\n', salto)
            .replace(&vieja.replace('\n', salto), &zona_nueva);
        assert!(editado.contains(&zona_nueva), "{variante}");
        std::fs::write(&fichero, editado).unwrap();

        let out = con_codigo(&f, &clon, &["roadmap", "--escribir"], 0);
        assert!(out.contains(" tareas=al-dia"), "{variante}: {out}");
        for paso in ["roadmap --escribir", "new"] {
            if paso == "new" {
                con_codigo(&f, &clon, &["new", "Segunda"], 0);
            }
            assert_eq!(
                zona::extraer(&roadmap_publicado(&f, &bare)),
                Ok(Some(zona_nueva.as_str())),
                "{variante} tras {paso}"
            );
        }
    }
}

/// D3: una zona rota en `tareas/` se rechaza sin publicar; rota en lo
/// publicado, `new` no se bloquea y deja el ROADMAP anterior, y `next` y
/// `--comparar` lo avisan.
#[test]
fn zona_rota_no_bloquea_y_se_avisa() {
    let f = Fixture::nueva("roadmap-rota");
    let (bare, clon) = con_estado_montado(&f);
    let fichero = clon.join("tareas").join(ROADMAP);
    let roto = "# Roadmap\n<!-- manual:inicio -->\n### H1 — Uno\n";
    std::fs::write(&fichero, roto).unwrap();
    let antes = f.huella(&bare, &clon);
    let (c, out, err) = comun::correr(&clon, f.entorno(), &["roadmap", "--escribir"]);
    assert_eq!(c, Some(3), "{out}");
    assert!(
        out.starts_with("roadmap rechazada motivo=roadmap-roto roto=sin-fin"),
        "{out}"
    );
    assert!(err.contains("tareas/ROADMAP.md"), "{err}");
    // Nada publicado y el indice como estaba (MEN-1 de la revision 1): la
    // zona se valida antes de preparar nada.
    assert_eq!(antes, f.huella(&bare, &clon));

    // Lo publicado con la zona rota (un commit a mano en otro clon).
    let otro = f.otro_clon(&bare, "otro");
    f.crudo(&otro, &["checkout", "-q", RAMA]);
    escribir(&otro, ROADMAP, roto);
    f.crudo(&otro, &["commit", "-q", "-am", "zona rota"]);
    f.crudo(&otro, &["push", "-q", "origin", RAMA]);
    let otro_nuevo = f.otro_clon(&bare, "otro-nuevo");
    let out = con_codigo(&f, &otro_nuevo, &["new", "Pese a todo"], 0);
    assert!(out.starts_with("new ok id=TASK-002"), "{out}");
    assert_eq!(roadmap_publicado(&f, &bare), roto, "se deja el anterior");
    let out = con_codigo(&f, &otro_nuevo, &["next"], 0);
    assert!(out.contains(" roadmap-roto=sin-fin"), "{out}");
    let out = con_codigo(&f, &otro_nuevo, &["roadmap", "--comparar"], 3);
    assert!(
        out.starts_with("roadmap rechazada motivo=roadmap-roto roto=sin-fin"),
        "{out}"
    );
}

/// NOTA-2 de la revision 2 de TASK-031 (TASK-123, C4): un ROADMAP de la 0.16
/// con texto dentro de la marca de fin no se migra a ciegas: `next` y
/// `--comparar` lo avisan como `roadmap-roto=sin-fin` y el diagnostico dice
/// el arreglo (cerrar con la marca exacta).
#[test]
fn roadmap_016_con_texto_en_la_marca_de_fin_avisa_el_arreglo() {
    let f = Fixture::nueva("roadmap-fin-con-texto");
    let (bare, clon) = f.remoto_y_clon();
    f.publicar_estado(
        &bare,
        &[(
            ROADMAP,
            "# Roadmap\n\n<!-- manual:inicio -->\n## Hitos\n\n### H1 — Uno\n<!-- manual:fin (lo de arriba se edita a mano) -->\n",
        )],
    );
    f.crudo(&clon, &["fetch", "-q", "origin"]);
    let out = con_codigo(&f, &clon, &["next"], 0);
    assert!(out.contains(" roadmap-roto=sin-fin"), "{out}");
    let (c, out, err) = comun::correr(&clon, f.entorno(), &["roadmap", "--comparar"]);
    assert_eq!(c, Some(3), "{out}");
    assert!(
        out.starts_with("roadmap rechazada motivo=roadmap-roto roto=sin-fin"),
        "{out}"
    );
    assert!(err.contains("cierre con «<!-- manual:fin -->»"), "{err}");
}

/// 4D-112: un `tareas/ROADMAP.md` sin marcas de zona (la rama `Ok(None)` de
/// la lectura) se rechaza como zona rota `sin-zona`, sin publicar nada.
#[test]
fn roadmap_sin_zona_se_rechaza_sin_zona() {
    let f = Fixture::nueva("roadmap-sin-zona");
    let (bare, clon) = con_estado_montado(&f);
    let fichero = clon.join("tareas").join(ROADMAP);
    std::fs::write(&fichero, "# Roadmap\n\n### H1 — Uno\n").unwrap();
    let antes = f.huella(&bare, &clon);
    let (c, out, err) = comun::correr(&clon, f.entorno(), &["roadmap", "--escribir"]);
    assert_eq!(c, Some(3), "{out}");
    assert!(
        out.starts_with("roadmap rechazada motivo=roadmap-roto roto=sin-zona"),
        "{out}"
    );
    assert!(err.contains("tareas/ROADMAP.md"), "{err}");
    assert_eq!(antes, f.huella(&bare, &clon));
}

/// Cambia la linea `## Hitos` de la zona de `tareas/ROADMAP.md` de `clon`
/// por ella mas `nota`.
fn anotar_zona(clon: &Path, nota: &str) {
    let fichero = clon.join("tareas").join(ROADMAP);
    let t = std::fs::read_to_string(&fichero).unwrap();
    assert!(t.contains("\n## Hitos\n"), "{t}");
    std::fs::write(
        &fichero,
        t.replacen("\n## Hitos\n", &format!("\n## Hitos\n{nota}\n"), 1),
    )
    .unwrap();
}

/// IMP-1 de la revision 1: A y B montan el mismo commit; A publica su zona
/// y B, que partio de la anterior, no la pisa: `zona-divergente`, nada
/// publicado, su edicion sigue en la carpeta y el indice como estaba. Si B
/// no edito la zona, no hay conflicto.
#[test]
fn zona_editada_a_la_vez_por_dos_no_se_pisa() {
    let f = Fixture::nueva("roadmap-divergente");
    let (bare, a) = con_estado_montado(&f);
    let b = f.otro_clon(&bare, "clon-b");
    assert!(estado::montar(&f.git(), &b).resultado.es_exito());

    anotar_zona(&a, "NOTA DE A");
    let out = con_codigo(&f, &a, &["roadmap", "--escribir"], 0);
    assert!(out.starts_with("roadmap ok "), "{out}");
    assert!(roadmap_publicado(&f, &bare).contains("NOTA DE A"));

    anotar_zona(&b, "NOTA DE B");
    let fichero_b = b.join("tareas").join(ROADMAP);
    let editado_b = std::fs::read_to_string(&fichero_b).unwrap();
    let antes = f.huella(&bare, &b);
    let (c, out, err) = comun::correr(&b, f.entorno(), &["roadmap", "--escribir"]);
    assert_eq!(c, Some(3), "{out} {err}");
    assert!(
        out.starts_with("roadmap rechazada ") && out.contains(" motivo=zona-divergente"),
        "{out}"
    );
    assert!(
        err.contains("tareas/ROADMAP.md") && err.contains("a mano"),
        "{err}"
    );
    let r = roadmap_publicado(&f, &bare);
    assert!(r.contains("NOTA DE A") && !r.contains("NOTA DE B"), "{r}");
    assert_eq!(std::fs::read_to_string(&fichero_b).unwrap(), editado_b);
    // Solo se movio la ref remota que trajo el fetch; el indice, igual.
    let sin_remota = |h: &str| {
        h.lines()
            .filter(|l| !l.contains(&format!("refs/remotes/origin/{RAMA}")))
            .collect::<Vec<_>>()
            .join("\n")
    };
    assert_eq!(sin_remota(&antes), sin_remota(&f.huella(&bare, &b)));
    assert_eq!(
        f.crudo(&b.join("tareas"), &["status", "--porcelain"]),
        " M ROADMAP.md\n"
    );

    // B descarta su edicion: sin conflicto, trae lo de A.
    f.crudo(&b.join("tareas"), &["checkout", "--", ROADMAP]);
    let out = con_codigo(&f, &b, &["roadmap", "--escribir"], 0);
    assert!(
        out.contains(" tareas=al-dia") || out.starts_with("roadmap sin-cambios"),
        "{out}"
    );
    f.crudo(
        &b.join("tareas"),
        &["merge", "-q", "--ff-only", &format!("origin/{RAMA}")],
    );
    assert!(
        std::fs::read_to_string(&fichero_b)
            .unwrap()
            .contains("NOTA DE A")
    );
}

/// MEN-2 de la revision 1: si `--escribir` no publica (remoto inalcanzable),
/// el indice de `tareas/` queda como estaba y la edicion sigue ahi.
#[test]
fn escribir_que_falla_deja_el_indice_como_estaba() {
    let f = Fixture::nueva("roadmap-falla");
    let (_bare, clon) = con_estado_montado(&f);
    anotar_zona(&clon, "SIN RED");
    let lejos = f.raiz.join("no-existe.git");
    f.crudo(
        &clon,
        &["remote", "set-url", "origin", lejos.to_str().unwrap()],
    );
    let (c, out, _) = comun::correr(&clon, f.entorno(), &["roadmap", "--escribir"]);
    assert_ne!(c, Some(0), "{out}");
    assert_eq!(
        f.crudo(&clon.join("tareas"), &["status", "--porcelain"]),
        " M ROADMAP.md\n"
    );
    assert!(
        std::fs::read_to_string(clon.join("tareas").join(ROADMAP))
            .unwrap()
            .contains("SIN RED")
    );
}

/// Repo sin remoto con la rama de estado creada por un `new` y montada en
/// `tareas/`.
fn sin_remoto_montado(f: &Fixture) -> PathBuf {
    let solo = f.repo_sin_remoto("solo");
    con_codigo(f, &solo, &["new", "Primera"], 0);
    assert!(estado::montar(&f.git(), &solo).resultado.es_exito());
    solo
}

/// Sin remoto, la zona editada se prepara antes de la transaccion (el
/// adelanto de la carpeta va dentro) y se publica en la rama local.
#[test]
fn zona_editada_sin_remoto() {
    let f = Fixture::nueva("roadmap-sin-remoto");
    let solo = sin_remoto_montado(&f);
    anotar_zona(&solo, "LOCAL");
    let out = con_codigo(&f, &solo, &["roadmap", "--escribir"], 0);
    assert!(out.contains(" tareas=al-dia"), "{out}");
    let r = f.crudo(&solo, &["show", &format!("{RAMA}:{ROADMAP}")]);
    assert!(r.contains("\n## Hitos\nLOCAL\n"), "{r}");
    assert_eq!(
        f.crudo(&solo.join("tareas"), &["status", "--porcelain"]),
        ""
    );
}

/// Cambia el apartado `## En curso` (fuera de la zona manual) de
/// `tareas/ROADMAP.md` de `clon`.
fn editar_fuera_de_la_zona(clon: &Path) {
    let fichero = clon.join("tareas").join(ROADMAP);
    let t = std::fs::read_to_string(&fichero).unwrap();
    assert!(t.contains("\n## En curso\n"), "{t}");
    std::fs::write(
        &fichero,
        t.replace("\n## En curso\n", "\n## En curso EDIT\n"),
    )
    .unwrap();
}

/// MEN-2 de la revision 1 (TASK-123, C1): sin remoto, con la zona y una
/// linea de fuera editadas, la carpeta no se puede adelantar a lo publicado
/// (`tareas-con-cambios`) y `restaurar_indice` deja el indice como estaba:
/// ` M` y no `M `, con la edicion intacta en la carpeta.
#[test]
fn restaurar_indice_deja_el_indice_si_la_transaccion_se_rechaza() {
    let f = Fixture::nueva("roadmap-restaurar");
    let solo = sin_remoto_montado(&f);
    anotar_zona(&solo, "DENTRO");
    editar_fuera_de_la_zona(&solo);
    let fichero = solo.join("tareas").join(ROADMAP);
    let editado = std::fs::read(&fichero).unwrap();
    let (c, out, err) = comun::correr(&solo, f.entorno(), &["roadmap", "--escribir"]);
    assert_ne!(c, Some(0), "{out} {err}");
    assert!(out.contains(" motivo=tareas-con-cambios"), "{out} {err}");
    assert_eq!(
        f.crudo(&solo.join("tareas"), &["status", "--porcelain"]),
        " M ROADMAP.md\n"
    );
    assert_eq!(std::fs::read(&fichero).unwrap(), editado);
}

/// MEN-1 de calidad de la revision 1: un cambio solo fuera de la zona no se
/// publica y se avisa en stderr (codigo 0).
#[test]
fn cambio_fuera_de_la_zona_se_avisa() {
    let f = Fixture::nueva("roadmap-fuera");
    let (bare, clon) = con_estado_montado(&f);
    let antes = roadmap_publicado(&f, &bare);
    editar_fuera_de_la_zona(&clon);
    let (c, out, err) = comun::correr(&clon, f.entorno(), &["roadmap", "--escribir"]);
    assert_eq!(c, Some(0), "{out} {err}");
    assert!(out.contains(" avisos=fuera-de-zona"), "{out}");
    let err = comun::avisos_persona(&out, &err);
    assert!(
        err.starts_with("aviso: tareas/ROADMAP.md tiene cambios fuera de la zona manual"),
        "{err}"
    );
    assert_eq!(roadmap_publicado(&f, &bare), antes);
}

/// MEN-6 de calidad de la revision 1: una lista de personas ilegible en la
/// base se avisa; sin lista, no.
#[test]
fn personas_ilegibles_se_avisan() {
    let f = Fixture::nueva("roadmap-personas");
    let (_bare, clon) = con_estado_montado(&f);
    let (c, _, err) = comun::correr(&clon, f.entorno(), &["roadmap", "--comparar"]);
    assert_eq!((c, err.as_str()), (Some(0), ""));
    f.subir_a_develop(
        &clon,
        &[(".taskcode/personas.yml", "personas: [ esto no\n")],
        "personas rotas",
    );
    let (c, out, err) = comun::correr(&clon, f.entorno(), &["roadmap", "--comparar"]);
    assert_eq!(c, Some(0), "{out}");
    assert!(out.contains(" avisos=personas-ilegibles"), "{out}");
    let err = comun::avisos_persona(&out, &err);
    assert!(
        err.starts_with("aviso: no se pudo leer la lista de personas"),
        "{err}"
    );
}

/// MEN-5 de calidad de la revision 1 (TASK-123, C3): un `asignado_a`
/// heredado se convierte con la lista de personas de `origin/develop`; un
/// clon con otro `origin/develop` ve desfasado lo que publico el otro y
/// `--comparar` explica esa causa posible. Con develop traido, coincide.
#[test]
fn origin_develop_distinto_comparar_lo_explica() {
    let f = Fixture::nueva("roadmap-develop-distinto");
    let (bare, a) = f.remoto_y_clon();
    let b = f.otro_clon(&bare, "clon-b");
    // Los heredados se convierten por correo: `ana` con el de la tarea.
    let personas = comun::remoto::PERSONAS.replacen(
        "login: \"ana\"}",
        "login: \"ana\", correos: [\"ana@x.com\"]}",
        1,
    );
    assert_ne!(personas, comun::remoto::PERSONAS);
    f.subir_a_develop(&a, &[(".taskcode/personas.yml", &personas)], "personas");
    let heredada = tarea("TASK-001", 1, "en-curso", &[]).replacen(
        "asignado_a: null",
        "asignado_a: \"ana@x.com\"",
        1,
    );
    assert!(heredada.contains("ana@x.com"), "{heredada}");
    f.publicar_estado(&bare, &[("TASK-001/tarea.md", heredada)]);
    let out = con_codigo(&f, &a, &["roadmap", "--escribir"], 0);
    assert!(out.starts_with("roadmap ok "), "{out}");
    con_codigo(&f, &a, &["roadmap", "--comparar"], 0);

    let (c, out, err) = comun::correr(&b, f.entorno(), &["roadmap", "--comparar"]);
    assert_eq!(c, Some(3), "{out} {err}");
    assert!(
        out.starts_with("roadmap rechazada motivo=desfasado"),
        "{out}"
    );
    assert!(
        err.contains("origin/develop") && err.contains("personas"),
        "{err}"
    );
    f.crudo(&b, &["fetch", "-q", "origin"]);
    con_codigo(&f, &b, &["roadmap", "--comparar"], 0);
}

/// Refs del remoto y del clon.
fn refs(f: &Fixture, bare: &Path, clon: &Path) -> BTreeMap<String, String> {
    let mut m = BTreeMap::new();
    for (lado, dir) in [("remoto", bare), ("clon", clon)] {
        for l in f.refs(dir, &[]).lines() {
            let (r, sha) = l.split_once(' ').unwrap();
            m.insert(format!("{lado}:{r}"), sha.to_owned());
        }
    }
    m
}

/// Refs que cambian (o aparecen o desaparecen) entre dos fotos.
fn cambiadas(a: &BTreeMap<String, String>, b: &BTreeMap<String, String>) -> Vec<String> {
    let mut v: Vec<String> = a
        .keys()
        .chain(b.keys())
        .filter(|k| a.get(*k) != b.get(*k))
        .cloned()
        .collect();
    v.dedup();
    v
}

/// `status --porcelain` y arbol de `HEAD` del worktree principal.
fn principal(f: &Fixture, clon: &Path) -> (String, String) {
    (
        f.crudo(clon, &["status", "--porcelain"]),
        f.crudo(clon, &["rev-parse", "HEAD^{tree}"]),
    )
}

/// C3: `new`, `import` y `roadmap --escribir` solo mueven la rama de estado
/// (local y remota, y la del remoto); `roadmap` y `--comparar` no cambian
/// ninguna ref. El worktree principal no cambia nunca.
#[test]
fn solo_cambia_la_rama_de_estado() {
    let f = Fixture::nueva("roadmap-refs");
    let (bare, clon) = con_estado_montado(&f);
    let base = principal(&f, &clon);
    let ruta = lote(&f, "refs");
    let estado_refs = [
        format!("clon:refs/heads/{RAMA}"),
        format!("clon:refs/remotes/origin/{RAMA}"),
        format!("remoto:refs/heads/{RAMA}"),
    ];
    // Un commit ajeno que deja el ROADMAP desfasado, para que `--escribir`
    // tenga algo que publicar.
    let desfasar = || {
        let otro = f.raiz.join("ajeno");
        if !otro.exists() {
            f.otro_clon(&bare, "ajeno");
            f.crudo(&otro, &["checkout", "-q", RAMA]);
        }
        f.crudo(&otro, &["pull", "-q", "--ff-only", "origin", RAMA]);
        let mut t = Tarea::nueva("TASK-090", "Ajena", "2026-01-01");
        t.sprint = 1;
        escribir(&otro, "TASK-090/tarea.md", &t.escribir(&Cuerpo::leer("")));
        f.crudo(&otro, &["add", "TASK-090/tarea.md"]);
        f.crudo(&otro, &["commit", "-q", "-m", "ajena"]);
        f.crudo(&otro, &["push", "-q", "origin", RAMA]);
    };
    let pasos: Vec<(&str, Vec<&str>, bool)> = vec![
        ("new", vec!["new", "Segunda"], true),
        ("import", vec!["import", ruta.to_str().unwrap()], true),
        ("roadmap", vec!["roadmap"], false),
        ("roadmap --comparar", vec!["roadmap", "--comparar"], false),
        ("roadmap --escribir", vec!["roadmap", "--escribir"], true),
    ];
    for (nombre, args, escribe) in pasos {
        if nombre == "roadmap --escribir" {
            desfasar();
            f.crudo(&clon, &["fetch", "-q", "origin"]);
            let out = con_codigo(&f, &clon, &["roadmap", "--comparar"], 3);
            assert!(out.contains("motivo=desfasado"), "{out}");
        }
        let antes = refs(&f, &bare, &clon);
        con_codigo(&f, &clon, &args, 0);
        let despues = refs(&f, &bare, &clon);
        let c = cambiadas(&antes, &despues);
        if escribe {
            assert!(!c.is_empty(), "{nombre} no escribio");
            for r in &c {
                assert!(estado_refs.contains(r), "{nombre} movio {r}");
            }
        } else {
            assert!(c.is_empty(), "{nombre} movio {c:?}");
        }
        assert_eq!(principal(&f, &clon), base, "{nombre} toco el principal");
        assert_eq!(
            f.crudo(&clon.join("tareas"), &["status", "--porcelain"]),
            ""
        );
    }
    con_codigo(&f, &clon, &["roadmap", "--comparar"], 0);
}

/// Valor de `clave=` (lista separada por comas) de una linea de contrato.
fn lista(linea: &str, clave: &str) -> Vec<String> {
    valor(linea, clave)
        .unwrap_or_default()
        .split(',')
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .collect()
}

/// Clon con remoto y, publicado y traido, el juego de `next` (terminada,
/// ilegible, descartada, H2 antes que H1) con TASK-009 en revision.
fn con_juego_de_next(f: &Fixture) -> (PathBuf, PathBuf) {
    let (bare, clon) = f.remoto_y_clon();
    let mut juego = juego_de_next();
    juego.push((
        "TASK-009/tarea.md".to_owned(),
        tarea("TASK-009", 2, "en-revision", &[]),
    ));
    f.publicar_estado(&bare, &juego);
    f.crudo(&clon, &["fetch", "-q", "origin"]);
    (bare, clon)
}

/// C4 (repo de prueba) y C5: «Listas para empezar» y «En marcha» del
/// ROADMAP son `listas=` y `en-marcha=` de `tc2 next`; `--escribir` dos
/// veces seguidas da `sin-cambios` la segunda, y entonces lo publicado es lo
/// que imprime `roadmap`.
#[test]
fn roadmap_y_next_coinciden_y_escribir_es_idempotente() {
    let f = Fixture::nueva("roadmap-next");
    let (bare, clon) = con_juego_de_next(&f);
    let next = con_codigo(&f, &clon, &["next"], 0);
    let impreso = con_codigo(&f, &clon, &["roadmap"], 0);
    assert_eq!(
        ids_de_la_linea(&impreso, "Listas para empezar"),
        Some(lista(&next, "listas"))
    );
    assert_eq!(
        ids_de_la_linea(&impreso, "En marcha"),
        Some(lista(&next, "en-marcha"))
    );
    assert_eq!(lista(&next, "listas"), ["TASK-006", "TASK-002"]);
    assert_eq!(lista(&next, "en-marcha"), ["TASK-009", "TASK-003"]);
    // Sin `--escribir`, lo publicado (de otra herramienta) no esta al dia.
    let out = con_codigo(&f, &clon, &["roadmap", "--comparar"], 3);
    assert!(
        out.starts_with("roadmap rechazada motivo=desfasado"),
        "{out}"
    );

    let primera = con_codigo(&f, &clon, &["roadmap", "--escribir"], 0);
    assert!(primera.starts_with("roadmap ok "), "{primera}");
    let segunda = con_codigo(&f, &clon, &["roadmap", "--escribir"], 0);
    assert!(segunda.starts_with("roadmap sin-cambios"), "{segunda}");
    con_codigo(&f, &clon, &["roadmap", "--comparar"], 0);
    assert_eq!(
        con_codigo(&f, &clon, &["roadmap"], 0),
        roadmap_publicado(&f, &bare)
    );
    assert_eq!(impreso, roadmap_publicado(&f, &bare));
    // `--json` lleva el texto y el commit.
    let j = con_codigo(&f, &clon, &["roadmap", "--json"], 0);
    let v: serde_json::Value = serde_json::from_str(&j).unwrap();
    assert_eq!(v["claves"]["texto"], impreso.as_str());
    assert_eq!(v["claves"]["commit"].as_str().map(str::len), Some(12));
}

/// Nodos de un bloque Mermaid de `--grafo`: `(TASK-NNN, clase)` en orden.
fn nodos_del_grafo(grafo: &str) -> Vec<(String, String)> {
    grafo
        .lines()
        .filter_map(|l| {
            let (_, resto) = l.split_once("[\"")?;
            let (etiqueta, clase) = resto.split_once("\"]:::")?;
            let id = etiqueta.split(' ').next()?;
            Some((id.to_owned(), clase.to_owned()))
        })
        .collect()
}

/// TASK-122 (C1): `roadmap --grafo` imprime en Mermaid todas las tareas
/// (abiertas, terminada, descartada e ilegible) y sus dependencias, sin
/// escribir nada: ni refs (la rama de estado ya estaba traida), ni el
/// worktree principal, ni `tareas/`. Con `--json`, `ok` con el mismo texto.
#[test]
fn roadmap_grafo_imprime_todas_sin_escribir() {
    let f = Fixture::nueva("roadmap-grafo");
    let (bare, clon) = con_juego_de_next(&f);
    assert!(estado::montar(&f.git(), &clon).resultado.es_exito());
    let antes = (refs(&f, &bare, &clon), principal(&f, &clon));
    let (c, grafo, err) = comun::correr(&clon, f.entorno(), &["roadmap", "--grafo"]);
    assert_eq!(c, Some(0), "{grafo} {err}");
    assert!(grafo.starts_with("```mermaid\nflowchart TD\n"), "{grafo}");
    assert!(grafo.ends_with("```\n"), "{grafo}");
    assert!(!err.contains("aviso"), "{err}");
    let mut ids: Vec<String> = nodos_del_grafo(&grafo).into_iter().map(|n| n.0).collect();
    ids.sort();
    let todas: Vec<String> = (1..=10).map(|n| format!("TASK-{n:03}")).collect();
    assert_eq!(ids, todas, "{grafo}");
    for linea in [
        ":::terminada\n",
        "  T007[\"TASK-007 · ",
        "  T005[\"TASK-005 · (ilegible)\"]:::borde\n",
        "  T001 --> T002\n",
        "  T007 --> T008\n",
        "  T005 --> T010\n",
    ] {
        assert!(grafo.contains(linea), "falta {linea:?} en {grafo}");
    }
    assert_eq!(
        nodos_del_grafo(&grafo)
            .into_iter()
            .filter(|n| n.0 == "TASK-001" || n.0 == "TASK-007")
            .map(|n| n.1)
            .collect::<Vec<_>>(),
        ["terminada", "descartada"]
    );
    let despues = (refs(&f, &bare, &clon), principal(&f, &clon));
    assert_eq!(antes, despues, "--grafo escribio");
    assert_eq!(
        f.crudo(&clon.join("tareas"), &["status", "--porcelain"]),
        ""
    );
    let j = con_codigo(&f, &clon, &["roadmap", "--grafo", "--json"], 0);
    let v: serde_json::Value = serde_json::from_str(&j).unwrap();
    assert_eq!(v["resultado"], "ok");
    assert_eq!(v["claves"]["texto"], grafo.as_str());
    assert_eq!(v["claves"]["aristas"], "4");
}

/// TASK-122 (C2): las listas para empezar salen en el grafo en el orden de
/// `listas=` de `tc2 next` y las en marcha en el de `en-marcha=`, sobre el
/// mismo estado.
#[test]
fn roadmap_grafo_sigue_el_orden_de_next() {
    let f = Fixture::nueva("roadmap-grafo-orden");
    let (_bare, clon) = con_juego_de_next(&f);
    let next = con_codigo(&f, &clon, &["next"], 0);
    let grafo = con_codigo(&f, &clon, &["roadmap", "--grafo"], 0);
    let de_clase = |clase: &str| -> Vec<String> {
        nodos_del_grafo(&grafo)
            .into_iter()
            .filter(|n| n.1 == clase)
            .map(|n| n.0)
            .collect()
    };
    assert_eq!(de_clase("lista"), lista(&next, "listas"), "{grafo}");
    assert_eq!(de_clase("marcha"), lista(&next, "en-marcha"), "{grafo}");
    assert_eq!(de_clase("lista"), ["TASK-006", "TASK-002"]);
}

/// Uso: argumentos de mas o desconocidos, con el diagnostico en es y en;
/// `--grafo` con otra accion tampoco (TASK-122).
#[test]
fn roadmap_uso() {
    let f = Fixture::nueva("roadmap-uso");
    for args in [
        vec!["roadmap", "x"],
        vec!["roadmap", "--comparar", "--escribir"],
        vec!["roadmap", "--grafo", "--escribir"],
        vec!["roadmap", "--comparar", "--grafo"],
    ] {
        let (c, out, err) = comun::correr(&f.raiz, f.entorno(), &args);
        assert_eq!(
            (c, out.as_str(), err.as_str()),
            (
                Some(2),
                "roadmap uso motivo=argumentos\n",
                "uso: roadmap [--comparar | --escribir | --grafo] [--json]\n"
            ),
            "{args:?}"
        );
    }
    let s = tc2::ejecutar_en(tc2::i18n::Idioma::En, ["roadmap", "x"]);
    assert_eq!(
        s.stderr,
        "usage: roadmap [--comparar | --escribir | --grafo] [--json]\n"
    );
    let (c, out, _) = comun::correr(&f.raiz, f.entorno(), &["roadmap"]);
    assert_eq!(c, Some(3), "{out}");
}

/// Estado en memoria.
struct EnMemoria(BTreeMap<String, String>);

impl Estado for EnMemoria {
    fn rutas(&self) -> Vec<String> {
        self.0.keys().cloned().collect()
    }
    fn leer(&self, ruta: &str) -> Result<Option<String>, Fallo> {
        Ok(self.0.get(ruta).cloned())
    }
}

/// Titulo de 60 caracteres (C6).
fn titulo_60(id: &str) -> String {
    let mut t = format!("{id} — Título largo de prueba con ñ para medir");
    while t.chars().count() < 60 {
        t.push('x');
    }
    t
}

/// La instantanea de ToolsaWeb (TASK-030) como estado: un `tarea.md` de
/// formato 2 por fila de `tareas.tsv` y la zona manual con `hitos.txt`.
fn toolsaweb() -> EnMemoria {
    let mut m = BTreeMap::new();
    for f in toolsaweb::filas() {
        let mut t = Tarea::nueva(&f.id, &titulo_60(&f.id), "2026-01-01");
        t.sprint = f.sprint;
        if f.descartada {
            t.estado = "descartada".to_owned();
            t.motivo = Some("descartada".to_owned());
        } else {
            t.estado = f.estado;
        }
        t.dependencias = f.dependencias;
        m.insert(format!("{}/tarea.md", f.id), t.escribir(&Cuerpo::leer("")));
    }
    let hitos: String = TW_HITOS
        .lines()
        .filter(|l| !l.starts_with('#') || l.starts_with("###"))
        .map(|l| format!("{l}\n"))
        .collect();
    m.insert(
        ROADMAP.to_owned(),
        format!("<!-- manual:inicio -->\n## Hitos\n\n{hitos}<!-- manual:fin -->\n"),
    );
    EnMemoria(m)
}

/// C4 (ToolsaWeb): las lineas del ROADMAP son las de `next` (la misma
/// situacion) y las del ROADMAP de ToolsaWeb en ese commit.
#[test]
fn toolsaweb_listas_y_en_marcha_como_next_y_su_roadmap() {
    let e = toolsaweb();
    let s = situacion::calcular(&e).unwrap();
    assert_eq!(s.fichas.len(), 404);
    let r = roadmap::de_estado(&e, &Personas::default()).unwrap();
    let listas = ids_de_la_linea(&r, "Listas para empezar").unwrap();
    let marcha = ids_de_la_linea(&r, "En marcha").unwrap();
    assert_eq!(listas, s.listas);
    assert_eq!(marcha, s.en_marcha);
    assert_eq!(listas.len(), 54);
    assert_eq!(
        Some(listas),
        ids_de_la_linea(TW_ESPERADO, "Listas para empezar")
    );
    assert_eq!(Some(marcha), ids_de_la_linea(TW_ESPERADO, "En marcha"));
}

/// C6: con la instantanea de ToolsaWeb y titulos de 60 caracteres el
/// fichero no pasa de 100 KB y cada bloque Mermaid (uno por hito abierto,
/// todos dibujados) tiene menos de 500 aristas y de 50 000 caracteres.
#[test]
fn toolsaweb_cabe() {
    let r = roadmap::de_estado(&toolsaweb(), &Personas::default()).unwrap();
    assert!(r.len() <= 100 * 1024, "{} bytes", r.len());
    let hitos_abiertos = r
        .lines()
        .filter(|l| {
            l.strip_prefix("## H")
                .is_some_and(|x| x.starts_with(|c: char| c.is_ascii_digit()))
        })
        .count();
    let bloques: Vec<&str> = r.split("```mermaid\n").skip(1).collect();
    assert!(hitos_abiertos > 1);
    assert_eq!(bloques.len(), hitos_abiertos, "un grafo por hito abierto");
    for b in bloques {
        let b = &b[..b.find("```").unwrap()];
        let aristas = b.lines().filter(|l| l.contains(" --> ")).count();
        assert!(aristas < mermaid::MAX_ARISTAS, "{aristas} aristas");
        assert!(b.chars().count() < mermaid::MAX_CARACTERES);
    }
    eprintln!(
        "ToolsaWeb: {} bytes, {hitos_abiertos} hitos abiertos",
        r.len()
    );
}
