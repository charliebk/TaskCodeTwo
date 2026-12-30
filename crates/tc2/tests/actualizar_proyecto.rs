//! `tc2 actualizar --simular` (F9-1, TASK-063a) con el binario real sobre un
//! repo de la 0.16 pequeno: el plan como dato, sin tocar nada.
//!
//! Las copias de ToolsaWeb y OpenDockTrading se prueban a mano (TASK-171:
//! son datos de prueba, no viven en el repo); este test es lo que corre en CI.

#![allow(clippy::panic, clippy::expect_used, clippy::unwrap_used)]

mod comun;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use comun::migrado::{
    CLAVES_VERDE, DECLARADA, LOG_GITFLOW, bare, con_versionados_016, git_taskcode, hash_simulado,
    oid, publicada, repo_adopcion, repo_aplicable, roadmap_016, tarea_defecto,
};
use comun::{Fixture, correr, escribir};
use serde_json::Value;

/// Un `tarea.md` de la 0.16 con `cuerpo` detras del frontmatter.
fn tarea_016(id: &str, cuerpo: &str) -> String {
    format!(
        "---\nid: {id}\ntitulo: \"Uno\"\ntipo: feature\nsprint: 1\netiquetas: []\ncomplejidad: media\nmodelo_sugerido: sonnet\nestado: planificada\nplan_aprobado: false\nrama: feature/x\nasignado_a: ana\nagente_revisor: general-purpose\nskills_recomendados: []\nregla_seleccion_skill: null\nultimo_commit_revisado: null\nrevision_codex: false\ntokens_diseno: null\ntokens_implementacion: null\ntokens_revision: null\ncreado: 2026-11-01\nactualizado: 2026-11-01\ndependencias: []\n---\n## Objetivo\n\nUno.\n{cuerpo}"
    )
}

/// Repo de la 0.16: una planificada, una en curso, dos archivadas (con y sin
/// `## Descartada`) y la config plana.
fn repo(f: &Fixture) -> PathBuf {
    let repo = f.repo_sin_remoto("repo-016");
    escribir(
        &repo,
        "tareas/00-planificadas/TASK-001/tarea.md",
        &tarea_016("TASK-001", ""),
    );
    escribir(
        &repo,
        "tareas/02-en-curso/TASK-002/tarea.md",
        &tarea_016("TASK-002", ""),
    );
    escribir(
        &repo,
        "tareas/05-archivadas/TASK-003/tarea.md",
        &tarea_016(
            "TASK-003",
            "\n## Descartada (2026-11-02)\n\nLa cubre la TASK-001.\nSin mas.\n\nOtro parrafo.\n",
        ),
    );
    escribir(
        &repo,
        "tareas/05-archivadas/TASK-004/tarea.md",
        &tarea_016("TASK-004", ""),
    );
    // MEN-1 de la ronda 1: los otros estados a medias, una tarea ilegible y
    // el mismo ID en dos carpetas (MEN-3).
    escribir(
        &repo,
        "tareas/01-en-diseno/TASK-005/tarea.md",
        &tarea_016("TASK-005", ""),
    );
    escribir(
        &repo,
        "tareas/03-en-revision/TASK-006/tarea.md",
        &tarea_016("TASK-006", ""),
    );
    escribir(
        &repo,
        "tareas/00-planificadas/TASK-007/tarea.md",
        "no es una tarea\n",
    );
    // MEN-6 de la ronda 2: repetida e ilegible, un solo `aviso`.
    escribir(&repo, "tareas/04-terminadas/TASK-007/tarea.md", "tampoco\n");
    escribir(
        &repo,
        "tareas/04-terminadas/TASK-001/tarea.md",
        &tarea_016("TASK-001", ""),
    );
    // `formato` de la 0.16 no da una segunda accion (MEN-2 de la ronda 1).
    escribir(
        &repo,
        ".taskcode/config.yml",
        "# comentario: con dos puntos\nrama_base: develop\nmodo_flujo: automatico\ncomando_verificacion: cargo test\ntimeout_verificacion: 60\nformato: 1\n",
    );
    f.crudo(&repo, &["add", "-A"]);
    f.crudo(&repo, &["commit", "-q", "-m", "tareas"]);
    repo
}

/// Todos los ficheros de `dir` (con `.git`) y su contenido.
fn instantanea(dir: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut m = BTreeMap::new();
    let mut pila = vec![dir.to_path_buf()];
    while let Some(d) = pila.pop() {
        for e in std::fs::read_dir(&d).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                pila.push(p);
            } else {
                m.insert(p.clone(), std::fs::read(&p).unwrap());
            }
        }
    }
    m
}

/// C1 y C2 de TASK-063a: el plan lista cada tarea `de -> a`, las archivadas
/// a `descartada` con el motivo de `## Descartada` (o «a pedir»), la config
/// antes y despues y las precondiciones; no cambia ni un byte (con `.git`)
/// y dos llamadas dan el mismo plan.
#[test]
fn simular_lista_el_plan_sin_tocar_nada() {
    let f = Fixture::nueva("actualizar-simular");
    let repo = repo(&f);
    // Mismo contenido y otra fecha: un `git status` con cerrojos opcionales
    // refrescaria el indice (lo escribiria); `--simular` no debe.
    let fichero = std::fs::File::options()
        .write(true)
        .open(repo.join("tareas/00-planificadas/TASK-001/tarea.md"))
        .unwrap();
    fichero
        .set_modified(std::time::SystemTime::now() + std::time::Duration::from_secs(120))
        .unwrap();
    drop(fichero);
    let antes = instantanea(&repo);
    let (c, out, err) = correr(&repo, f.entorno(), &["actualizar", "--simular"]);
    assert_eq!(c, Some(0), "{out}{err}");
    assert_eq!(instantanea(&repo), antes, "--simular ha escrito");
    let (_, otra, _) = correr(&repo, f.entorno(), &["actualizar", "--simular"]);
    assert_eq!(otra, out);
    for esperado in [
        "accion ruta=tareas/00-planificadas/TASK-001 clase=tarea dueno=taskcode-0.16 decision=mover a=TASK-001 estado=planificada claves-legado=2 hash=",
        "accion ruta=tareas/02-en-curso/TASK-002 clase=precondicion dueno=taskcode-0.16 decision=bloquea motivo=tarea-a-medias estado=en-curso\n",
        "decision=descartar a=TASK-003 estado=descartada claves-legado=3 motivo=La%20cubre%20la%20TASK-001.%20Sin%20mas. hash=",
        // IMP-1 de rust-wasm, ronda 1: sin motivo no hay hash y bloquea.
        "decision=descartar a=TASK-004 estado=descartada claves-legado=3 motivo=a-pedir\n",
        "accion ruta=tareas/05-archivadas/TASK-004 clase=precondicion dueno=taskcode-0.16 decision=bloquea motivo=sin-motivo\n",
        "accion ruta=.taskcode/config.yml#modo_flujo clase=config dueno=taskcode-0.16 decision=conservar\n",
        "accion ruta=.taskcode/config.yml#comando_verificacion clase=config dueno=taskcode-0.16 decision=renombrar a=verificacion.comando\n",
        "accion ruta=.taskcode/config.yml#timeout_verificacion clase=config dueno=taskcode-0.16 decision=renombrar a=verificacion.perfiles.completa.timeout\n",
        "accion ruta=tareas/01-en-diseno/TASK-005 clase=precondicion dueno=taskcode-0.16 decision=bloquea motivo=tarea-a-medias estado=en-diseno\n",
        "accion ruta=tareas/03-en-revision/TASK-006 clase=precondicion dueno=taskcode-0.16 decision=bloquea motivo=tarea-a-medias estado=en-revision\n",
        "decision=mover a=TASK-007 estado=planificada claves-legado=0 aviso=ilegible\n",
        "accion ruta=tareas/04-terminadas/TASK-001 clase=tarea dueno=taskcode-0.16 decision=mover a=TASK-001 estado=terminada claves-legado=3 aviso=id-repetido hash=",
        "accion ruta=.taskcode/config.yml#formato clase=config dueno=taskcode-0.16 decision=a-declarar valor=2\n",
        "accion ruta=taskcodetwo/tareas clase=rama-de-estado dueno=taskcode-0.16 decision=crear\n",
        "clase=marcador dueno=taskcode-0.16 decision=ausente\n",
        "decision=mover a=TASK-007 estado=terminada claves-legado=0 aviso=ilegible,id-repetido\n",
        "actualizar ok simulado=si tareas=9 descartadas=2 claves-legado=20 precondiciones=6 nombran=0 sin-clasificar=0 plan=",
        "accion ruta=- clase=hecho-a-mano dueno=taskcode-0.16 decision=sin-inventario\n",
        // TASK-187b: un ID repetido tambien bloquea.
        "accion ruta=tareas/04-terminadas/TASK-001 clase=precondicion dueno=taskcode-0.16 decision=bloquea motivo=id-repetido a=TASK-001\n",
        "accion ruta=tareas/04-terminadas/TASK-007 clase=precondicion dueno=taskcode-0.16 decision=bloquea motivo=id-repetido a=TASK-007\n",
    ] {
        assert!(out.contains(esperado), "falta {esperado:?} en\n{out}");
    }
    assert_eq!(out.matches("config.yml#formato").count(), 1, "{out}");
    // TASK-064a: el hash es del `tarea.md` convertido, no del original: las
    // dos TASK-001 tienen el mismo texto y estado distinto.
    let hash_de = |carpeta: &str| {
        out.lines()
            .find(|l| {
                l.starts_with(&format!(
                    "accion ruta=tareas/{carpeta}/TASK-001 clase=tarea"
                ))
            })
            .and_then(|l| l.rsplit("hash=").next())
            .map(str::to_owned)
    };
    let (h1, h2) = (hash_de("00-planificadas"), hash_de("04-terminadas"));
    assert!(h1.as_ref().is_some_and(|h| h.len() == 64), "{out}");
    assert_ne!(h1, h2, "{out}");
    assert!(!out.contains("ruta=tareas/00-planificadas/TASK-001 clase=tarea dueno=taskcode-0.16 decision=mover a=TASK-001 estado=planificada claves-legado=2 aviso"), "{out}");
    assert!(!out.contains("arbol-sucio"), "{out}");

    // Arbol sucio: precondicion; el plan cambia de hash y sigue sin escribir.
    escribir(&repo, "nuevo.txt", "x");
    let antes = instantanea(&repo);
    let (c, sucio, _) = correr(&repo, f.entorno(), &["actualizar", "--simular"]);
    assert_eq!(c, Some(0));
    assert_eq!(instantanea(&repo), antes);
    assert!(
        sucio.contains("clase=precondicion dueno=taskcode-0.16 decision=bloquea motivo=arbol-sucio ficheros=1\n"),
        "{sucio}"
    );
    let plan = |s: &str| s.rsplit("plan=").next().map(str::trim).map(str::to_owned);
    assert_ne!(plan(&sucio), plan(&out));
}

/// C3 de TASK-063a: `--json` da una linea JSON por accion y la final.
#[test]
fn simular_en_json() {
    let f = Fixture::nueva("actualizar-simular-json");
    let repo = repo(&f);
    let (c, out, err) = correr(&repo, f.entorno(), &["actualizar", "--simular", "--json"]);
    assert_eq!(c, Some(0), "{out}{err}");
    let lineas: Vec<Value> = out
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(lineas[0]["accion"]["clase"], "tarea");
    let fin = lineas.last().unwrap();
    assert_eq!(fin["claves"]["tareas"], "9");
    assert_eq!(fin["claves"]["simulado"], "si");

    // MEN-1 de la ronda 1: una migracion a medias deja el marcador.
    escribir(&repo, ".git/taskcodetwo/actualizar/previo.json", "{}");
    let (_, out, _) = correr(&repo, f.entorno(), &["actualizar", "--simular"]);
    assert!(
        out.contains("clase=marcador dueno=taskcode-0.16 decision=presente\n"),
        "{out}"
    );
}

/// C2 de TASK-063a: con `formato: 2` no hay nada que migrar; sin
/// `--simular`, uso (aplicar es de F9-2); `--cli` sigue en la
/// autoactualizacion (C4).
#[test]
fn ya_migrado_uso_y_cli() {
    let f = Fixture::nueva("actualizar-simular-formato-2");
    let repo = repo(&f);
    escribir(&repo, ".taskcode/config.yml", "---\nformato: 2\n");
    f.crudo(&repo, &["commit", "-q", "-am", "formato 2"]);
    let (c, out, err) = correr(&repo, f.entorno(), &["actualizar", "--simular"]);
    assert_eq!(c, Some(0), "{out}{err}");
    assert!(
        out.starts_with("actualizar sin-cambios simulado=si formato=2 plan="),
        "{out}"
    );
    assert_eq!(out.lines().count(), 1, "{out}");

    // IMP-1 de la ronda 1: una config de la 2.0 que no vale, o de un formato
    // mas nuevo, no se planifica como de la 0.16: se rechaza.
    for (config, motivo) in [
        ("---\nformato: 3\n", "formato-nuevo"),
        (
            "---\nformato: 2\nclave_que_no_existe: 1\n",
            "config-invalida",
        ),
        ("---\nformato: [\n", "yaml"),
    ] {
        escribir(&repo, ".taskcode/config.yml", config);
        f.crudo(&repo, &["commit", "-q", "-am", motivo]);
        let (c, out, _) = correr(&repo, f.entorno(), &["actualizar", "--simular"]);
        assert_eq!(
            (c, out.as_str()),
            (
                Some(3),
                format!("actualizar rechazada motivo={motivo}\n").as_str()
            ),
            "{config}"
        );
    }

    let (c, out, _) = correr(&repo, f.entorno(), &["actualizar"]);
    assert_eq!(
        (c, out.as_str()),
        (Some(2), "actualizar uso motivo=sin-simular\n")
    );
    let (c, out, _) = correr(&repo, f.entorno(), &["actualizar", "--simular", "de-mas"]);
    assert_eq!(
        (c, out.as_str()),
        (Some(2), "actualizar uso motivo=argumentos\n")
    );
    let (_, out, _) = correr(
        &repo,
        f.entorno(),
        &["actualizar", "--cli", "--version", "x"],
    );
    assert!(out.contains("motivo=version-invalida"), "{out}");
}

const INVENTARIO: &str = "- fichero: scripts/lector.py\n  alcance: entero\n  cubierto_por: tareas-json\n  motivo: lector propio\n- fichero: scripts/verificar.bat\n  alcance:\n    - {desde: 2, hasta: 2, texto: candado}\n  cubierto_por: puertas-en-ci\n  motivo: candado\n- fichero: scripts/verificar.bat\n  alcance:\n    - {desde: 4, hasta: 4, texto: \"taskctl roadmap\"}\n  cubierto_por: estado-descartada\n  motivo: ya cubierto\n";

/// C1 de TASK-063b: el uso de cada campo de la 0.16 (tareas fuera del
/// defecto de las de formato 1 leidas), con `rama` frente a la que deriva
/// la 0.16 y los campos sin uso a 0.
#[test]
fn uso_de_campos_fuera_del_defecto() {
    let f = Fixture::nueva("actualizar-uso");
    let repo = repo_adopcion(&f);
    // MEN-4 de code-quality, ronda 1: una tarea con cada campo de la tabla
    // de defectos fuera de su defecto, y otra rama que la que deriva la 0.16.
    escribir(
        &repo,
        "tareas/04-terminadas/TASK-004/tarea.md",
        &tarea_defecto(
            "TASK-004",
            "Cuatro",
            &[
                ("tipo", "fix"),
                ("sprint", "2"),
                ("etiquetas", "[web]"),
                ("complejidad", "media"),
                ("modelo_sugerido", "opus"),
                ("estado", "terminada"),
                ("plan_aprobado", "true"),
                ("asignado_a", "ana"),
                ("agente_revisor", "otro"),
                ("skills_recomendados", "[x]"),
                ("regla_seleccion_skill", "solape"),
                ("rama", "feature/otra-4"),
                ("ultimo_commit_revisado", "abc"),
                ("revision_codex", "true"),
                ("tokens_diseno", "1"),
                ("tokens_implementacion", "1"),
                ("tokens_revision", "1"),
                ("dependencias", "[TASK-001]"),
            ],
        ),
    );
    f.crudo(&repo, &["add", "-A"]);
    f.crudo(&repo, &["commit", "-q", "-m", "tarea 4"]);
    let (c, out, err) = correr(&repo, f.entorno(), &["actualizar", "--simular"]);
    assert_eq!(c, Some(0), "{out}{err}");
    // TASK-001 en el defecto (con la rama que deriva la 0.16), TASK-002 con
    // sprint, etiquetas, tokens_diseno, rama y actualizado, y TASK-004.
    let dos = ["sprint", "etiquetas", "tokens_diseno", "rama"];
    let tres = ["id", "titulo", "creado"];
    let uno_002 = ["actualizado"];
    let campos = [
        "id",
        "titulo",
        "tipo",
        "sprint",
        "etiquetas",
        "complejidad",
        "modelo_sugerido",
        "estado",
        "plan_aprobado",
        "rama",
        "asignado_a",
        "agente_revisor",
        "skills_recomendados",
        "regla_seleccion_skill",
        "ultimo_commit_revisado",
        "revision_codex",
        "tokens_diseno",
        "tokens_implementacion",
        "tokens_revision",
        "creado",
        "actualizado",
        "dependencias",
    ];
    for campo in campos {
        let n = if tres.contains(&campo) {
            3
        } else if dos.contains(&campo) {
            2
        } else {
            1
        };
        let n = if uno_002.contains(&campo) { 1 } else { n };
        let l = format!(
            "accion ruta=tareas#{campo} clase=uso dueno=taskcode-0.16 decision=informar distintas={n} de=3\n"
        );
        assert!(out.contains(&l), "falta {l:?} en\n{out}");
    }
    assert_eq!(out.matches("clase=uso").count(), 22, "{out}");
    assert!(
        out.contains("clase=hecho-a-mano dueno=taskcode-0.16 decision=sin-inventario\n"),
        "{out}"
    );
}

/// C2 de TASK-063b: lo hecho a mano segun el inventario (sin 2.0 y con la
/// 2.0.0 prevista, el resto propio y los totales) y lo que nombra TaskCode
/// sin clasificar (`taskctl` como palabra; ni `tareas/` ni la config).
#[test]
fn hecho_a_mano_y_sin_clasificar() {
    let f = Fixture::nueva("actualizar-hecho-a-mano");
    let repo = repo_adopcion(&f);
    let inventario = f.raiz.join("inventario.yml");
    std::fs::write(&inventario, INVENTARIO).unwrap();
    let ruta = inventario.to_str().unwrap();
    let (c, out, err) = correr(
        &repo,
        f.entorno(),
        &["actualizar", "--inventario", ruta, "--simular"],
    );
    assert_eq!(c, Some(0), "{out}{err}");
    for esperado in [
        // Un fichero entero que otro de su carpeta nombra: con sustitucion.
        "accion ruta=scripts/lector.py:1-3 clase=hecho-a-mano dueno=taskcode-0.16 decision=hueco-bloqueante con-2.0=retirar-con-sustitucion cubierto-por=tareas-json lineas=3 de=3 motivo=lector%20propio\n",
        "accion ruta=scripts/verificar.bat:2 clase=hecho-a-mano dueno=taskcode-0.16 decision=hueco con-2.0=retirar cubierto-por=puertas-en-ci lineas=1 de=5 motivo=candado\n",
        "accion ruta=scripts/verificar.bat:4 clase=hecho-a-mano dueno=taskcode-0.16 decision=retirar con-2.0=retirar cubierto-por=estado-descartada lineas=1 de=5 motivo=ya%20cubierto\n",
        "accion ruta=scripts/verificar.bat:resto clase=hecho-a-mano dueno=taskcode-0.16 decision=queda-propio con-2.0=queda-propio lineas=3 de=5\n",
        "accion ruta=README.md clase=sin-clasificar dueno=taskcode-0.16 decision=informar lineas=2 en=1,3\n",
        "retiran=1 quedan=7 retiran-2.0=5 quedan-2.0=3 huecos-bloqueantes=3 nombran=3 sin-clasificar=1 plan=",
    ] {
        assert!(out.contains(esperado), "falta {esperado:?} en\n{out}");
    }
    assert!(!out.contains("ruta=otro.md"), "{out}");
    assert!(!out.contains("sin-inventario"), "{out}");
}

/// C2 de TASK-063b: un inventario que no casa con el commit (capacidad
/// desconocida, bloque sin su texto, fichero que no esta) es error, sin
/// plan a medias.
#[test]
fn inventario_invalido() {
    let f = Fixture::nueva("actualizar-inventario-invalido");
    let repo = repo_adopcion(&f);
    let inventario = f.raiz.join("inventario.yml");
    let ruta = inventario.to_str().unwrap().to_owned();
    for (texto, falta) in [
        (
            INVENTARIO.replace("puertas-en-ci", "otra"),
            "capacidad desconocida",
        ),
        (
            INVENTARIO.replace("texto: candado", "texto: cerrojo"),
            "no contiene",
        ),
        (
            INVENTARIO.replace("scripts/lector.py", "scripts/no.py"),
            "no esta en el commit",
        ),
        // MEN-2 de code-quality, ronda 1: los demas errores.
        (
            INVENTARIO.replace("alcance: entero", "alcance: funciones"),
            "alcance \"funciones\"",
        ),
        (
            INVENTARIO.replace("{desde: 2, hasta: 2", "{desde: 0, hasta: 2"),
            "bloque sin lineas validas",
        ),
        (
            INVENTARIO.replace("{desde: 2, hasta: 2", "{desde: 2, hasta: 1"),
            "bloque sin lineas validas",
        ),
        (
            INVENTARIO.replace("{desde: 4, hasta: 4", "{desde: 4, hasta: 9"),
            "no contiene",
        ),
        ("- [\n".to_owned(), "no es una lista YAML"),
        // MENOR-4 de rust-wasm, ronda 1: vacio, no lista vacia sin aviso.
        (String::new(), "esta vacio"),
    ] {
        std::fs::write(&inventario, &texto).unwrap();
        let (c, out, err) = correr(
            &repo,
            f.entorno(),
            &["actualizar", "--simular", "--inventario", &ruta],
        );
        assert_eq!(
            (c, out.as_str()),
            (Some(1), "actualizar error motivo=inventario\n"),
            "{texto}"
        );
        assert!(err.contains(falta), "{err}");
    }
    let (c, out, err) = correr(
        &repo,
        f.entorno(),
        &["actualizar", "--simular", "--inventario", "no-existe.yml"],
    );
    assert_eq!(
        (c, out.as_str()),
        (Some(1), "actualizar error motivo=inventario\n")
    );
    assert!(err.contains("no se puede leer no-existe.yml"), "{err}");
}

/// MEN-1 y MEN-3 de code-quality y MENOR-1 de rust-wasm (ronda 1): un
/// fichero entero que nadie carga se retira sin sustitucion; `sustitucion:
/// true` la pide; el texto de un bloque se compara con los espacios
/// seguidos como uno; un fichero CRLF cuenta sus lineas como LF; una
/// practica con varios tramos; `en=` cita las 6 primeras lineas.
#[test]
fn hecho_a_mano_casos() {
    let f = Fixture::nueva("actualizar-hecho-a-mano-casos");
    let repo = repo_adopcion(&f);
    // Sin conversion de finales de linea: el blob guarda el CRLF.
    escribir(&repo, ".gitattributes", "*.bat -text\n");
    escribir(&repo, "scripts/solo.py", "a\nb\n");
    escribir(&repo, "scripts/propio.py", "def leer():\n    pass\n");
    escribir(
        &repo,
        "scripts/crlf.bat",
        "uno\r\ndos  tres\r\ncuatro\r\ncinco\r\n\r\n",
    );
    escribir(&repo, "docs/muchas.md", &"taskctl x\n".repeat(8));
    f.crudo(&repo, &["add", "-A"]);
    f.crudo(&repo, &["commit", "-q", "-m", "casos"]);
    let inventario = f.raiz.join("inventario.yml");
    std::fs::write(
        &inventario,
        "- fichero: scripts/solo.py\n  alcance: entero\n  cubierto_por: estado-descartada\n  motivo: solo\n- fichero: scripts/propio.py\n  alcance: entero\n  cubierto_por: estado-descartada\n  motivo: propio\n  sustitucion: true\n- fichero: scripts/crlf.bat\n  alcance:\n    - {desde: 1, hasta: 1, texto: uno}\n    - {desde: 2, hasta: 3, texto: \"dos tres cuatro\"}\n  cubierto_por: cli-2\n  motivo: crlf\n  sustitucion: true\n",
    )
    .unwrap();
    let (c, out, err) = correr(
        &repo,
        f.entorno(),
        &[
            "actualizar",
            "--simular",
            "--inventario",
            inventario.to_str().unwrap(),
        ],
    );
    assert_eq!(c, Some(0), "{out}{err}");
    for esperado in [
        "accion ruta=scripts/propio.py:1-2 clase=hecho-a-mano dueno=taskcode-0.16 decision=retirar-con-sustitucion con-2.0=retirar-con-sustitucion cubierto-por=estado-descartada lineas=2 de=2 motivo=propio\n",
        "accion ruta=scripts/solo.py:1-2 clase=hecho-a-mano dueno=taskcode-0.16 decision=retirar con-2.0=retirar cubierto-por=estado-descartada lineas=2 de=2 motivo=solo\n",
        "accion ruta=scripts/crlf.bat:1,2-3 clase=hecho-a-mano dueno=taskcode-0.16 decision=hueco con-2.0=retirar-con-sustitucion cubierto-por=cli-2 lineas=3 de=4 motivo=crlf\n",
        "accion ruta=scripts/crlf.bat:resto clase=hecho-a-mano dueno=taskcode-0.16 decision=queda-propio con-2.0=queda-propio lineas=1 de=4\n",
        "accion ruta=docs/muchas.md clase=sin-clasificar dueno=taskcode-0.16 decision=informar lineas=8 en=1,2,3,4,5,6\n",
    ] {
        assert!(out.contains(esperado), "falta {esperado:?} en\n{out}");
    }
}

/// C3 y C4 de TASK-064a: con `--config` (fuera del repo, en cualquier orden)
/// la accion de `formato` lleva el hash de la config que se escribira, que
/// cambia con lo declarado; la clave de la 0.16 que la 2.0 no tiene se
/// retira. Una config declarada que no vale, o que no se lee, es
/// `error motivo=config`; repetir la opcion o dejarla sin valor, uso.
#[test]
fn simular_con_config_declarada() {
    let f = Fixture::nueva("actualizar-config-declarada");
    let repo = repo(&f);
    let declarada = f.raiz.join("config-2.yml");
    let ruta = declarada.to_str().unwrap().to_owned();
    std::fs::write(&declarada, DECLARADA).unwrap();
    let antes = instantanea(&repo);
    let (c, out, err) = correr(
        &repo,
        f.entorno(),
        &["actualizar", "--config", &ruta, "--simular"],
    );
    assert_eq!(c, Some(0), "{out}{err}");
    assert_eq!(instantanea(&repo), antes, "--simular ha escrito");
    let formato = |s: &str| {
        s.lines()
            .find(|l| l.contains("config.yml#formato"))
            .map(str::to_owned)
            .unwrap_or_default()
    };
    let linea = formato(&out);
    assert!(
        linea.starts_with("accion ruta=.taskcode/config.yml#formato clase=config dueno=taskcode-0.16 decision=anadir valor=2 hash="),
        "{out}"
    );
    assert!(
        out.contains("accion ruta=.taskcode/config.yml#rama_base clase=config dueno=taskcode-0.16 decision=legado\n"),
        "{out}"
    );
    let (_, otra, _) = correr(
        &repo,
        f.entorno(),
        &["actualizar", "--simular", "--config", &ruta],
    );
    assert_eq!(otra, out);
    std::fs::write(&declarada, DECLARADA.replace("bash", "sh")).unwrap();
    let (_, cambiada, _) = correr(
        &repo,
        f.entorno(),
        &["actualizar", "--simular", "--config", &ruta],
    );
    assert_ne!(formato(&cambiada), linea, "{cambiada}");
    // Y con la 0.16: la misma declarada con otro timeout da otro hash.
    std::fs::write(&declarada, DECLARADA).unwrap();
    let config = repo.join(".taskcode/config.yml");
    let texto = std::fs::read_to_string(&config).unwrap();
    escribir(
        &repo,
        ".taskcode/config.yml",
        &texto.replace("timeout_verificacion: 60", "timeout_verificacion: 90"),
    );
    f.crudo(&repo, &["commit", "-q", "-am", "timeout"]);
    let (_, timeout, _) = correr(
        &repo,
        f.entorno(),
        &["actualizar", "--simular", "--config", &ruta],
    );
    assert!(
        formato(&timeout).contains("decision=anadir valor=2 hash="),
        "{timeout}"
    );
    assert_ne!(formato(&timeout), linea, "{timeout}");

    for (texto, falta) in [
        ("a: [\n", "no es un mapa YAML"),
        ("- a\n", "tiene que ser un mapa YAML"),
        (
            "verificacion:\n  perfiles:\n    completa:\n      runner: {github: 'linux'}\n",
            "verificacion",
        ),
    ] {
        std::fs::write(&declarada, texto).unwrap();
        let (c, out, err) = correr(
            &repo,
            f.entorno(),
            &["actualizar", "--simular", "--config", &ruta],
        );
        assert_eq!(
            (c, out.as_str()),
            (Some(1), "actualizar error motivo=config\n"),
            "{texto}"
        );
        assert!(err.contains("la config declarada no vale"), "{err}");
        assert!(err.contains(falta), "{err}");
    }
    let (c, out, err) = correr(
        &repo,
        f.entorno(),
        &["actualizar", "--simular", "--config", "no-existe.yml"],
    );
    assert_eq!(
        (c, out.as_str()),
        (Some(1), "actualizar error motivo=config\n")
    );
    assert!(err.contains("no se puede leer no-existe.yml"), "{err}");
    for args in [
        &["actualizar", "--simular", "--config", "a", "--config", "b"][..],
        &["actualizar", "--simular", "--config"][..],
        &["actualizar", "--config", "a"][..],
        &["actualizar", "--simular", "--simular"][..],
    ] {
        let (c, out, _) = correr(&repo, f.entorno(), args);
        assert_eq!(
            (c, out.as_str()),
            (Some(2), "actualizar uso motivo=argumentos\n"),
            "{args:?}"
        );
    }
}

/// TASK-064b (N-4 de la ronda 4 de TASK-064a): una config de la 0.16 que la
/// 0.16 rechaza no se migra; sale rechazada con su linea y sin tocar nada.
#[test]
fn config_016_que_la_016_rechaza() {
    let f = Fixture::nueva("actualizar-config-016-rechazada");
    let repo = repo(&f);
    let config = repo.join(".taskcode/config.yml");
    let texto = std::fs::read_to_string(&config).unwrap();
    escribir(
        &repo,
        ".taskcode/config.yml",
        &format!("{texto}rama_base: main\n"),
    );
    f.crudo(&repo, &["commit", "-q", "-am", "repetida"]);
    let antes = instantanea(&repo);
    let (c, out, err) = correr(&repo, f.entorno(), &["actualizar", "--simular"]);
    assert_eq!(
        (c, out.as_str()),
        (Some(3), "actualizar rechazada motivo=config-016\n"),
        "{err}"
    );
    assert!(err.contains("la config de la 0.16 no vale"), "{err}");
    assert!(
        err.contains("la clave \"rama_base\" esta repetida"),
        "{err}"
    );
    assert_eq!(instantanea(&repo), antes, "--simular ha escrito");
}

/// [`instantanea`] sin el fichero vacio del cerrojo del clon, que `--plan`
/// crea al tomarlo (TASK-187c, decision de Carlos: no cuenta como escribir).
fn instantanea_sin_cerrojo(repo: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut m = instantanea(repo);
    m.remove(&repo.join(".git/taskcodetwo/estado.lock"));
    m
}

/// `actualizar --plan <hash>` (con `extra`) en `dir`, comprobando que no
/// escribe nada en `repo` (ni un byte, con `.git`, salvo el cerrojo, ni una
/// ref, ni el marcador): codigo y stdout.
fn plan_sin_escribir(
    f: &Fixture,
    repo: &Path,
    dir: &Path,
    hash: &str,
    extra: &[&str],
) -> (Option<i32>, String) {
    let antes = instantanea_sin_cerrojo(repo);
    let refs = f.crudo(repo, &["for-each-ref"]);
    let mut args = vec!["actualizar", "--plan", hash];
    args.extend_from_slice(extra);
    let (c, out, err) = correr(dir, f.entorno(), &args);
    assert_eq!(
        instantanea_sin_cerrojo(repo),
        antes,
        "--plan ha escrito: {out}{err}"
    );
    assert_eq!(f.crudo(repo, &["for-each-ref"]), refs);
    assert!(
        !repo
            .join(".git/taskcodetwo/actualizar/previo.json")
            .exists()
    );
    (c, format!("{out}{err}"))
}

/// C1 de TASK-187b: `--plan` con el hash simulado y sin `--config` sale
/// `rechazada motivo=config-a-declarar` (TASK-187c); si el plan cambia
/// despues de simular, `motivo=plan-distinto`. Sin escribir nada. Un hash
/// que no tiene la forma es `uso`.
#[test]
fn plan_distinto_y_plan_valido_sin_escribir() {
    let f = Fixture::nueva("actualizar-plan-distinto");
    let repo = repo_adopcion(&f);
    // IMP-1 de la ronda 1: un ignorado y un no versionado fuera de
    // `tareas/` no bloquean (el pathspec de `sueltos_en_tareas`).
    escribir(&repo, ".gitignore", "*.log\n");
    f.crudo(&repo, &["add", "-A"]);
    f.crudo(&repo, &["commit", "-q", "-m", "ignora"]);
    escribir(&repo, "fuera.log", "x");
    escribir(&repo, "target/x.log", "x");
    let h = hash_simulado(&f, &repo, &[]);
    // MEN-1 de la ronda 1: el hash en mayusculas es el mismo.
    for hash in [h.clone(), h.to_ascii_uppercase()] {
        let (c, out) = plan_sin_escribir(&f, &repo, &repo, &hash, &[]);
        assert_eq!(c, Some(3), "{out}");
        assert!(
            out.contains(&format!(
                "actualizar rechazada motivo=config-a-declarar plan={h}"
            )),
            "{out}"
        );
        assert!(!out.contains("accion "), "{out}");
    }

    escribir(
        &repo,
        "tareas/04-terminadas/TASK-001/tarea.md",
        &tarea_defecto("TASK-001", "Otro", &[("rama", "feature/task-001-otro")]),
    );
    f.crudo(&repo, &["commit", "-q", "-am", "cambia"]);
    let (c, out) = plan_sin_escribir(&f, &repo, &repo, &h, &[]);
    assert_eq!(c, Some(3), "{out}");
    assert!(
        out.contains("actualizar rechazada motivo=plan-distinto plan="),
        "{out}"
    );
    assert!(out.contains(&format!("esperado={h}")), "{out}");

    for malo in [&h[..63], "x"] {
        let (c, out, _) = correr(&repo, f.entorno(), &["actualizar", "--plan", malo]);
        assert_eq!(c, Some(2), "{malo}: {out}");
    }
    let (c, _, _) = correr(
        &repo,
        f.entorno(),
        &["actualizar", "--simular", "--plan", &h],
    );
    assert_eq!(c, Some(2));

    // MEN-3 de la ronda 1: fuera de un repo, el mismo rechazo que
    // `--simular`.
    let fuera = f.raiz.join("sin-repo");
    std::fs::create_dir_all(&fuera).unwrap();
    for args in [
        vec!["actualizar", "--plan", &h],
        vec!["actualizar", "--simular"],
    ] {
        let (c, out, err) = correr(&fuera, f.entorno(), &args);
        assert_eq!(c, Some(3), "{args:?}: {out}{err}");
        assert!(
            out.contains("actualizar rechazada motivo=no-es-repo"),
            "{args:?}: {out}{err}"
        );
    }
}

/// C1 de TASK-187b: cada precondicion bloquea `--plan` con el hash recien
/// simulado (`rechazada motivo=precondicion`) y su linea la nombra.
#[test]
fn precondiciones_bloquean_y_se_nombran() {
    type Preparar = fn(&Fixture, &Path);
    let casos: [(&str, Preparar, &str); 7] = [
        (
            "a-medias",
            |f, r| {
                escribir(
                    r,
                    "tareas/02-en-curso/TASK-009/tarea.md",
                    &tarea_defecto("TASK-009", "Nueve", &[("rama", "feature/nueve")]),
                );
                f.crudo(r, &["add", "-A"]);
                f.crudo(r, &["commit", "-q", "-m", "a medias"]);
            },
            "accion ruta=tareas/02-en-curso/TASK-009 clase=precondicion dueno=taskcode-0.16 decision=bloquea motivo=tarea-a-medias",
        ),
        (
            "sucio",
            |_, r| escribir(r, "nuevo.txt", "x"),
            "accion ruta=. clase=precondicion dueno=taskcode-0.16 decision=bloquea motivo=arbol-sucio ficheros=1\n",
        ),
        (
            "repetido",
            |f, r| {
                escribir(
                    r,
                    "tareas/00-planificadas/TASK-001/tarea.md",
                    &tarea_defecto("TASK-001", "Otra", &[("rama", "feature/otra-1")]),
                );
                f.crudo(r, &["add", "-A"]);
                f.crudo(r, &["commit", "-q", "-m", "repetido"]);
            },
            "clase=precondicion dueno=taskcode-0.16 decision=bloquea motivo=id-repetido a=TASK-001\n",
        ),
        (
            "ignorado",
            |f, r| {
                escribir(r, ".gitignore", "*.log\n");
                f.crudo(r, &["add", "-A"]);
                f.crudo(r, &["commit", "-q", "-m", "ignora"]);
                escribir(r, "tareas/04-terminadas/a b.log", "x");
            },
            "accion ruta=tareas/04-terminadas/a%20b.log clase=precondicion dueno=taskcode-0.16 decision=bloquea motivo=ignorado\n",
        ),
        (
            "no-versionado",
            |_, r| escribir(r, "tareas/04-terminadas/TASK-001/suelto.md", "x"),
            "accion ruta=tareas/04-terminadas/TASK-001/suelto.md clase=precondicion dueno=taskcode-0.16 decision=bloquea motivo=no-versionado\n",
        ),
        // MEN-2 de la ronda 1: una carpeta nueva sale fichero a fichero.
        (
            "carpeta-nueva",
            |_, r| {
                escribir(r, "tareas/nueva/a.md", "a");
                escribir(r, "tareas/nueva/b.md", "b");
            },
            "accion ruta=tareas/nueva/b.md clase=precondicion dueno=taskcode-0.16 decision=bloquea motivo=no-versionado\n",
        ),
        (
            "desacoplado",
            |f, r| {
                f.crudo(r, &["switch", "-q", "--detach"]);
            },
            "accion ruta=HEAD clase=precondicion dueno=taskcode-0.16 decision=bloquea motivo=head-desacoplado\n",
        ),
    ];
    for (nombre, preparar, linea) in casos {
        let f = Fixture::nueva(&format!("actualizar-pre-{nombre}"));
        let repo = repo_adopcion(&f);
        preparar(&f, &repo);
        let h = hash_simulado(&f, &repo, &[]);
        let (c, out) = plan_sin_escribir(&f, &repo, &repo, &h, &[]);
        assert_eq!(c, Some(3), "{nombre}: {out}");
        assert!(out.contains(linea), "{nombre}: falta {linea:?} en\n{out}");
        assert!(
            out.contains("actualizar rechazada motivo=precondicion plan="),
            "{nombre}: {out}"
        );
        // Solo las causas: ninguna accion de tarea ni de config.
        assert!(!out.contains("clase=tarea "), "{nombre}: {out}");
    }
}

/// C1 de TASK-187b: con un inventario que deja un hueco bloqueante, `--plan`
/// (con el mismo `--inventario`) sale `rechazada motivo=hueco-bloqueante`.
#[test]
fn hueco_bloqueante_rechaza() {
    let f = Fixture::nueva("actualizar-plan-hueco");
    let repo = repo_adopcion(&f);
    let inventario = f.raiz.join("inventario.yml");
    std::fs::write(&inventario, INVENTARIO).unwrap();
    let ruta = inventario.to_str().unwrap();
    let h = hash_simulado(&f, &repo, &["--inventario", ruta]);
    let (c, out) = plan_sin_escribir(&f, &repo, &repo, &h, &["--inventario", ruta]);
    assert_eq!(c, Some(3), "{out}");
    assert!(
        out.contains("actualizar rechazada motivo=hueco-bloqueante plan="),
        "{out}"
    );
    assert!(out.contains("huecos-bloqueantes=3"), "{out}");
    assert!(
        out.contains("accion ruta=scripts/lector.py:1-3 clase=hecho-a-mano dueno=taskcode-0.16 decision=hueco-bloqueante"),
        "{out}"
    );
}

/// C2 de TASK-187b (MEN-4 de F9-1): desde un worktree enlazado, `--plan`
/// sale `rechazada motivo=worktree-enlazado` antes de planificar, aunque el
/// hash sea el del principal; `--simular` si vale ahi.
#[test]
fn worktree_enlazado_rechaza_antes_de_planificar() {
    let f = Fixture::nueva("actualizar-plan-worktree");
    let repo = repo_adopcion(&f);
    let h = hash_simulado(&f, &repo, &[]);
    let wt = f.raiz.join("wt");
    f.crudo(&repo, &["worktree", "add", "-q", wt.to_str().unwrap()]);
    let (c, out) = plan_sin_escribir(&f, &repo, &wt, &h, &[]);
    assert_eq!(c, Some(3), "{out}");
    assert!(
        out.contains("actualizar rechazada motivo=worktree-enlazado"),
        "{out}"
    );
    let (c, out, err) = correr(&wt, f.entorno(), &["actualizar", "--simular"]);
    assert_eq!(c, Some(0), "{out}{err}");
}

/// Lo versionado que va al legado y su destino, escrito a mano (no sale de
/// `legado::FILAS`: quitar una fila del catalogo vaciaria los dos lados).
const AL_LEGADO: [(&str, &str); 9] = [
    (".taskcode/config.yml", "legado/.taskcode/config.yml"),
    (".taskcode/config-2.yml", "legado/.taskcode/config-2.yml"),
    (
        ".taskcode/doctor-deploy.yml",
        "legado/.taskcode/doctor-deploy.yml",
    ),
    ("docs/BOARD.md", "legado/docs/BOARD.md"),
    ("docs/INDEX.md", "legado/docs/INDEX.md"),
    ("docs/METRICAS.md", "legado/docs/METRICAS.md"),
    (
        "docs/registro-puertas.md",
        "legado/docs/registro-puertas.md",
    ),
    (
        "docs/doctor-deploy/informe.md",
        "legado/docs/doctor-deploy/informe.md",
    ),
    (
        "docs/doctor-deploy/sub/a.json",
        "legado/docs/doctor-deploy/sub/a.json",
    ),
];

/// Lo de `.git/taskcode/` de [`git_taskcode`] que va a
/// `legado/git-taskcode/`, escrito a mano.
const LOCALES: [&str; 5] = [
    "freno-ultimo-verde.json",
    LOG_GITFLOW,
    "progreso-contador",
    "progreso.json",
    "puertas.log",
];

/// Las rutas de `rev` bajo `legado/`, ordenadas.
fn bajo_legado(f: &Fixture, repo: &Path, rev: &str) -> Vec<String> {
    let mut v: Vec<String> = f
        .crudo(repo, &["ls-tree", "-r", "--name-only", rev])
        .lines()
        .filter(|l| l.starts_with("legado/"))
        .map(str::to_owned)
        .collect();
    v.sort();
    v
}

/// Corta la migracion de `args` tras `fijar`, con las dos ramas creadas y
/// el marcador con sus SHA: el montaje falla ([`filtro_en_tareas`]) y la
/// vuelta atras se para en `ramas` (`packed-refs.lock`); despues quita el
/// filtro y el `.lock`, asi que el siguiente `--plan` la reanuda. Con el
/// push de TASK-199 un verde ya no lleva vuelta atras: el corte necesita un
/// fallo antes del criterio. Devuelve la salida del corte.
fn cortar_tras_fijar(f: &Fixture, repo: &Path, args: &[&str]) -> String {
    filtro_en_tareas(f, repo, "exit 1");
    escribir(repo, ".git/packed-refs.lock", "");
    let (c, out, err) = correr(repo, f.entorno(), args);
    assert_ne!(c, Some(0), "{out}{err}");
    assert!(out.contains("vuelta-atras=parada paso=ramas"), "{out}{err}");
    std::fs::remove_file(repo.join(".git/packed-refs.lock")).unwrap();
    f.crudo(repo, &["config", "--unset", "core.attributesFile"]);
    format!("{out}{err}")
}

/// Lo que la vuelta atras deja: las refs de antes, `git status` limpio, sin
/// cache de `git subtree` ni carpeta del marcador.
fn como_antes(f: &Fixture, repo: &Path, refs: &str, out: &str) {
    assert_eq!(f.crudo(repo, &["for-each-ref"]), refs, "{out}");
    assert_eq!(f.crudo(repo, &["status", "--porcelain"]), "", "{out}");
    assert!(!repo.join(".git/subtree-cache").exists(), "{out}");
    assert!(!repo.join(".git/taskcodetwo/actualizar").exists(), "{out}");
}

/// C1 de TASK-199: con un plan valido y el criterio en verde, `--plan`
/// publica la rama de estado y `actualizar/formato-2` en los SHA del
/// marcador y sale `esperando motivo=pr` (7) con la orden para abrir el
/// PR; el clon queda en `actualizar/formato-2` con `tareas/` montada. Sin
/// `origin`, `rechazada motivo=sin-remoto` sin escribir nada.
#[test]
fn verde_publica_las_dos_ramas_y_pide_pr() {
    let f = Fixture::nueva("actualizar-plan-verde");
    let (repo, ruta, h) = repo_aplicable(&f);
    let url = bare(&f).to_str().unwrap().to_owned();
    f.crudo(&repo, &["remote", "remove", "origin"]);
    let (c, out) = plan_sin_escribir(&f, &repo, &repo, &h, &["--config", &ruta]);
    assert_eq!(c, Some(3), "{out}");
    assert!(
        out.contains("actualizar rechazada motivo=sin-remoto"),
        "{out}"
    );
    f.crudo(&repo, &["remote", "add", "origin", &url]);

    let (c, out, err) = correr(
        &repo,
        f.entorno(),
        &["actualizar", "--plan", &h, "--config", &ruta],
    );
    publicada(&f, &repo, &h, CLAVES_VERDE, (c, &out, &err));
}

/// C1 de TASK-228: tras migrar con `tc2 actualizar`, `tc2 doctor` da `ok` en
/// `exclude`, `gitignore` y `versionar` (o no dice nada de `versionar`): la
/// migracion escribe las dos lineas de `info/exclude` y de `.gitignore` que
/// `init` exige.
#[test]
fn doctor_da_ok_tras_migrar() {
    let f = Fixture::nueva("actualizar-doctor-ok");
    let (repo, ruta, h) = repo_aplicable(&f);
    let (c, out, err) = correr(
        &repo,
        f.entorno(),
        &["actualizar", "--plan", &h, "--config", &ruta],
    );
    publicada(&f, &repo, &h, CLAVES_VERDE, (c, &out, &err));
    let (_, doctor, _) = correr(&repo, f.entorno(), &["doctor", "--json"]);
    let v: serde_json::Value = serde_json::from_str(&doctor).unwrap();
    let de = |id: &str| -> Vec<&str> {
        v["hallazgos"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|h| h["area"] == "instalacion" && h["id"] == id)
            .map(|h| h["estado"].as_str().unwrap())
            .collect()
    };
    assert_eq!(de("exclude"), ["ok"], "{doctor}");
    assert_eq!(de("gitignore"), ["ok"], "{doctor}");
    // `versionar` no sale: con el arbol limpio y nada que cambiar, `init` no
    // pide versionar nada.
    assert!(de("versionar").is_empty(), "{doctor}");
}

/// C1 de TASK-212b: tras un verde, la rama de estado lleva en `legado/`, en
/// el mismo commit de formato 2 que los `tarea.md`, cada fichero de la
/// lista (escrita a mano) con el mismo objeto que en la base o, los de
/// `.git/taskcode/`, que en el disco (CRLF y un `0xF1` incluidos), y nada
/// mas; ni el aplanado, ni `actualizar/formato-2` ni `develop` lo llevan, y
/// `CHANGELOG.md` sigue con su objeto en `actualizar/formato-2`.
#[test]
fn legado_en_el_mismo_commit_byte_a_byte() {
    let f = Fixture::nueva("actualizar-legado");
    let (repo, ruta, _) = repo_aplicable(&f);
    con_versionados_016(&f, &repo);
    let base = oid(&f, &repo, "HEAD");
    let h = hash_simulado(&f, &repo, &["--config", &ruta]);
    let (c, out, err) = correr(
        &repo,
        f.entorno(),
        &["actualizar", "--plan", &h, "--config", &ruta],
    );
    let m = publicada(&f, &repo, &h, CLAVES_VERDE, (c, &out, &err));
    let estado = m["estado"].as_str().unwrap();

    let mut esperadas: Vec<String> = AL_LEGADO.iter().map(|(_, d)| (*d).to_owned()).collect();
    esperadas.extend(LOCALES.iter().map(|r| format!("legado/git-taskcode/{r}")));
    esperadas.sort();
    assert_eq!(bajo_legado(&f, &repo, estado), esperadas);
    for (origen, destino) in AL_LEGADO {
        assert_eq!(
            oid(&f, &repo, &format!("{estado}:{destino}")),
            oid(&f, &repo, &format!("{base}:{origen}")),
            "{origen}"
        );
    }
    let config = f.crudo(
        &repo,
        &[
            "cat-file",
            "blob",
            &format!("{estado}:legado/.taskcode/config.yml"),
        ],
    );
    assert!(
        config.starts_with("# comentario de la persona: se conserva\r\n"),
        "{config:?}"
    );
    let taskcode = repo.join(".git/taskcode");
    assert!(
        std::fs::read(taskcode.join(LOG_GITFLOW))
            .unwrap()
            .contains(&0xF1)
    );
    for r in LOCALES {
        let disco = taskcode.join(r);
        let en_disco = f.crudo(
            &repo,
            &["hash-object", "--no-filters", disco.to_str().unwrap()],
        );
        assert_eq!(
            oid(&f, &repo, &format!("{estado}:legado/git-taskcode/{r}")),
            en_disco.trim(),
            "{r}"
        );
    }
    // El mismo commit que los `tarea.md`, sobre el aplanado.
    let cambiados = f.crudo(
        &repo,
        &["diff-tree", "-r", "--name-only", "--no-commit-id", estado],
    );
    for r in esperadas
        .iter()
        .map(String::as_str)
        .chain(["TASK-001/tarea.md"])
    {
        assert!(cambiados.lines().any(|l| l == r), "{r}: {cambiados}");
    }
    let padre = format!("{estado}^");
    let cuenta = |rev: &str| {
        f.crudo(&repo, &["ls-tree", "-r", "--name-only", rev])
            .lines()
            .count()
    };
    assert_eq!(cuenta(estado), cuenta(&padre) + esperadas.len());
    for rev in [padre.as_str(), "actualizar/formato-2", "develop"] {
        assert!(bajo_legado(&f, &repo, rev).is_empty(), "{rev}");
    }
    assert_eq!(
        oid(&f, &repo, "actualizar/formato-2:CHANGELOG.md"),
        oid(&f, &repo, &format!("{base}:CHANGELOG.md"))
    );

    // C1 de TASK-212c: `--informe` solo lee y da `perdidos=0` con los
    // recuentos del origen, contados a mano: 2 tareas de 22 claves, las 4
    // claves de la config, `tareas/notas.md`, `tareas/ROADMAP.md` y los 9
    // de [`AL_LEGADO`], y los 5 de [`LOCALES`].
    let verde = format!(
        "actualizar ok informe=si desde={base} migracion={estado} recuperaciones=0 tareas=2 campos=44 config=4 ficheros=11 locales=5 cambiados=0 perdidos=0\n"
    );
    let (c, out, err) = informe_sin_escribir(&f, &repo, &base, &[]);
    assert_eq!((c, out.as_str()), (Some(0), verde.as_str()), "{err}");
    // Lo de despues de la migracion no es la migracion: se lee su commit,
    // no la punta de la rama de estado.
    let wt = repo.join("tareas");
    let md = std::fs::read_to_string(wt.join("TASK-001/tarea.md")).unwrap();
    escribir(
        &wt,
        "TASK-001/tarea.md",
        &md.replace("\u{d1}a a\u{f1}o", "Otro"),
    );
    f.crudo(&wt, &["commit", "-q", "-am", "titulo nuevo"]);
    assert_ne!(oid(&f, &repo, "taskcodetwo/tareas"), estado);
    let (c, out, err) = informe_sin_escribir(&f, &repo, &base, &["--json"]);
    assert_eq!(c, Some(0), "{out}{err}");
    let j: Value = serde_json::from_str(out.trim()).unwrap();
    assert_eq!(j["claves"]["migracion"], estado, "{out}");
    assert_eq!(j["claves"]["perdidos"], "0", "{out}");
}

/// `actualizar --informe --desde <base>` (con `extra`) en `repo`,
/// comprobando que solo lee (C1 de TASK-212c): ni un byte cambia (con
/// `.git`), ni una ref en el clon ni en el remoto, y no toma el cerrojo ni
/// hace `fetch` (ni su fichero ni `FETCH_HEAD` aparecen). Codigo, stdout y
/// stderr.
fn informe_sin_escribir(
    f: &Fixture,
    repo: &Path,
    base: &str,
    extra: &[&str],
) -> (Option<i32>, String, String) {
    for sobra in [".git/taskcodetwo/estado.lock", ".git/FETCH_HEAD"] {
        let _ = std::fs::remove_file(repo.join(sobra));
    }
    let antes = instantanea(repo);
    let refs = (
        f.crudo(repo, &["for-each-ref"]),
        f.crudo(&bare(f), &["for-each-ref"]),
    );
    let mut args = vec!["actualizar", "--informe", "--desde", base];
    args.extend_from_slice(extra);
    let (c, out, err) = correr(repo, f.entorno(), &args);
    assert_eq!(instantanea(repo), antes, "--informe ha escrito: {out}{err}");
    assert_eq!(
        (
            f.crudo(repo, &["for-each-ref"]),
            f.crudo(&bare(f), &["for-each-ref"])
        ),
        refs
    );
    (c, out, err)
}

/// C2 de TASK-212c: retocando la rama de estado ya escrita (decision de
/// Carlos: sin interruptor en el binario), `--informe` sale 3 con
/// `perdidos=1` y el nombre exacto de lo perdido: una clave quitada, un
/// valor cambiado, un fichero quitado de `legado/`; una tarea entera
/// quitada da sus 23 (22 claves y el cuerpo), todas tambien en `--json`;
/// `.git/taskcode/` cambiado desde la migracion sale aparte y no es perdida.
#[test]
fn informe_nombra_lo_perdido() {
    let f = Fixture::nueva("actualizar-informe-perdidos");
    let (repo, ruta, _) = repo_aplicable(&f);
    con_versionados_016(&f, &repo);
    let base = oid(&f, &repo, "HEAD");
    let h = hash_simulado(&f, &repo, &["--config", &ruta]);
    let (c, out, err) = correr(
        &repo,
        f.entorno(),
        &["actualizar", "--plan", &h, "--config", &ruta],
    );
    let m = publicada(&f, &repo, &h, CLAVES_VERDE, (c, &out, &err));
    let estado = m["estado"].as_str().unwrap().to_owned();
    let wt = repo.join("tareas");
    let tarea = "TASK-002/tarea.md";
    let md = std::fs::read_to_string(wt.join(tarea)).unwrap();
    let cambiar = |de: &str, a: &str| {
        let nuevo = md.replacen(de, a, 1);
        assert_ne!(nuevo, md, "{de}");
        escribir(&wt, tarea, &nuevo);
    };
    let config = wt.join("legado/.taskcode/config.yml");
    let casos: [(&dyn Fn(), &str); 4] = [
        (&|| cambiar("sprint: 3\n", ""), "1 perdido=TASK-002#sprint"),
        (
            &|| cambiar("titulo: \"Dos\"", "titulo: \"Tres\""),
            "1 perdido=TASK-002#titulo",
        ),
        (
            &|| std::fs::remove_file(wt.join("legado/docs/BOARD.md")).unwrap(),
            "1 perdido=docs/BOARD.md",
        ),
        // La config, clave a clave (`config#clave`, decision de Carlos) y
        // como fichero.
        (
            &|| {
                let t = std::fs::read_to_string(&config).unwrap();
                std::fs::write(&config, t.replace("rama_base: develop", "rama_base: main"))
                    .unwrap();
            },
            "2 perdido=config#rama_base,.taskcode/config.yml",
        ),
    ];
    for (retoque, perdido) in casos {
        f.crudo(&wt, &["reset", "-q", "--hard", &estado]);
        retoque();
        f.crudo(&wt, &["commit", "-q", "--amend", "-a", "--no-edit"]);
        let (c, out, err) = informe_sin_escribir(&f, &repo, &base, &[]);
        assert_eq!(c, Some(3), "{perdido}: {out}{err}");
        assert!(
            out.starts_with("actualizar rechazada motivo=perdidos informe=si"),
            "{out}"
        );
        assert!(
            out.ends_with(&format!(" perdidos={perdido}\n")),
            "{perdido}: {out}"
        );
        assert!(err.contains("no conserva "), "{err}");
    }

    // Una tarea entera: la lista no se recorta y llega entera al JSON.
    f.crudo(&wt, &["reset", "-q", "--hard", &estado]);
    std::fs::remove_file(wt.join(tarea)).unwrap();
    f.crudo(&wt, &["commit", "-q", "--amend", "-a", "--no-edit"]);
    let (c, out, err) = informe_sin_escribir(&f, &repo, &base, &["--json"]);
    assert_eq!(c, Some(3), "{out}{err}");
    let j: Value = serde_json::from_str(out.trim()).unwrap();
    let perdido: Vec<&str> = j["claves"]["perdido"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    assert_eq!(perdido.len(), 23, "{out}");
    assert_eq!(j["claves"]["perdidos"], "23", "{out}");
    assert!(perdido.contains(&"TASK-002#dependencias"), "{out}");
    assert_eq!(perdido.last(), Some(&"TASK-002#cuerpo"), "{out}");

    // `.git/taskcode/` cambiado tras migrar: aparte, sin perdida.
    f.crudo(&wt, &["reset", "-q", "--hard", &estado]);
    escribir(&repo, ".git/taskcode/puertas.log", "otra puerta\n");
    let (c, out, err) = informe_sin_escribir(&f, &repo, &base, &[]);
    assert_eq!(c, Some(0), "{out}{err}");
    assert!(
        out.ends_with(" locales=5 cambiados=1 cambiado=.git/taskcode/puertas.log perdidos=0\n"),
        "{out}"
    );
}

/// C2 de TASK-212c: una base sin tareas de la 0.16 y sin
/// `.taskcode/config.yml` se para con motivo (3, sin `perdidos=`); con una
/// de las dos ya no se para por eso (decision de Carlos: las dos a la vez),
/// sino porque no hay migracion de esa base. Un `--desde` que no es un
/// commit, tambien con motivo.
#[test]
fn informe_sin_origen_se_para() {
    let f = Fixture::nueva("actualizar-informe-sin-origen");
    let repo = f.repo_sin_remoto("repo-vacio");
    let informe = |desde: &str| {
        correr(
            &repo,
            f.entorno(),
            &["actualizar", "--informe", "--desde", desde],
        )
    };
    let (c, out, err) = informe("HEAD");
    assert_eq!(c, Some(3), "{out}{err}");
    assert!(
        out.starts_with("actualizar rechazada motivo=sin-origen"),
        "{out}"
    );
    assert!(!out.contains("perdidos="), "{out}");
    assert!(
        err.contains("no tiene tareas de la 0.16 ni .taskcode/config.yml"),
        "{err}"
    );
    escribir(&repo, ".taskcode/config.yml", "rama_base: develop\n");
    f.crudo(&repo, &["add", "-A"]);
    f.crudo(&repo, &["commit", "-q", "-m", "config"]);
    let (c, out, err) = informe("HEAD");
    assert_eq!(c, Some(3), "{out}{err}");
    assert!(
        out.starts_with("actualizar rechazada motivo=sin-migracion"),
        "{out}"
    );
    let (c, out, err) = informe("no-existe");
    assert_eq!(c, Some(3), "{out}{err}");
    assert!(
        out.starts_with("actualizar rechazada motivo=desde"),
        "{out}"
    );
}

/// C2 de TASK-212b: `--simular` lista una accion de legado por fichero, con
/// `blob=` el objeto de la base o `hash=` el sha256 de los bytes del disco;
/// lo que no tiene fila bajo `.taskcode/` o `.git/taskcode/`, con
/// `motivo=no-inventariado`; sin `.git/taskcode/`, `ausente`. Ninguna accion
/// nombra `CHANGELOG.md` y lo que va al legado no sale sin clasificar.
#[test]
fn simular_lista_el_legado_fichero_a_fichero() {
    let f = Fixture::nueva("actualizar-legado-simular");
    let repo = repo_adopcion(&f);
    let (c, out, err) = correr(&repo, f.entorno(), &["actualizar", "--simular"]);
    assert_eq!(c, Some(0), "{out}{err}");
    assert!(
        out.contains(
            "accion ruta=.git/taskcode clase=legado dueno=taskcode-0.16 decision=ausente\n"
        ),
        "{out}"
    );
    con_versionados_016(&f, &repo);
    escribir(&repo, ".taskcode/otro.yml", "x: 1\n");
    f.crudo(&repo, &["add", "-A"]);
    f.crudo(&repo, &["commit", "-q", "-m", "otro"]);
    git_taskcode(&repo);
    escribir(&repo.join(".git/taskcode"), "otro/nota.txt", "nota\n");
    let (c, out, err) = correr(&repo, f.entorno(), &["actualizar", "--simular"]);
    assert_eq!(c, Some(0), "{out}{err}");
    let linea = |origen: &str, destino: &str, hash: &str| {
        format!(
            "accion ruta={origen} clase=legado dueno=taskcode-0.16 decision=legado a={destino} {hash}"
        )
    };
    for (origen, destino) in AL_LEGADO
        .iter()
        .chain(&[(".taskcode/otro.yml", "legado/.taskcode/otro.yml")])
    {
        let blob = format!("blob={}", oid(&f, &repo, &format!("HEAD:{origen}")));
        let motivo = if *origen == ".taskcode/otro.yml" {
            " motivo=no-inventariado"
        } else {
            ""
        };
        let l = format!("{}{motivo}\n", linea(origen, destino, &blob));
        assert!(out.contains(&l), "falta {l:?} en\n{out}");
    }
    for r in LOCALES.iter().chain(&["otro/nota.txt"]) {
        let bytes = std::fs::read(repo.join(".git/taskcode").join(r)).unwrap();
        let hash = format!(
            "hash={} bytes={}",
            distribucion::sha256::hex(&bytes),
            bytes.len()
        );
        let motivo = if *r == "otro/nota.txt" {
            " motivo=no-inventariado"
        } else {
            ""
        };
        let l = format!(
            "{}{motivo}\n",
            linea(
                &format!(".git/taskcode/{r}"),
                &format!("legado/git-taskcode/{r}"),
                &hash
            )
        );
        assert!(out.contains(&l), "falta {l:?} en\n{out}");
    }
    assert_eq!(out.matches(" clase=legado ").count(), 16, "{out}");
    assert!(!out.contains("ruta=.git/taskcode clase=legado"), "{out}");
    assert!(!out.contains("CHANGELOG.md"), "{out}");
    assert!(
        !out.contains("ruta=docs/BOARD.md clase=sin-clasificar"),
        "{out}"
    );
}

/// Decisiones de Carlos en TASK-212b: un token en un fichero que va al
/// legado y un destino que la rama de estado no admite bloquean `--plan`
/// con la ruta y el motivo, sin escribir nada y sin mostrar el token.
#[test]
fn token_y_ruta_invalida_bloquean() {
    let f = Fixture::nueva("actualizar-legado-bloquea");
    let repo = repo_adopcion(&f);
    escribir(&repo, ".taskcode/a,b.yml", "x: 1\n");
    escribir(
        &repo,
        "docs/BOARD.md",
        "remoto https://ana:clave@host.com/x\n",
    );
    f.crudo(&repo, &["add", "-A"]);
    f.crudo(&repo, &["commit", "-q", "-m", "coma"]);
    escribir(
        &repo.join(".git/taskcode"),
        "puertas.log",
        "push https://ana:secreto@github.com/x verde\n",
    );
    let h = hash_simulado(&f, &repo, &[]);
    let (c, out) = plan_sin_escribir(&f, &repo, &repo, &h, &[]);
    assert_eq!(c, Some(3), "{out}");
    assert!(
        out.contains("actualizar rechazada motivo=precondicion plan="),
        "{out}"
    );
    assert!(out.contains("precondiciones=3"), "{out}");
    for ruta in [".git/taskcode/puertas.log", "docs/BOARD.md"] {
        assert!(
            out.contains(&format!("accion ruta={ruta} clase=precondicion dueno=taskcode-0.16 decision=bloquea motivo=token\n")),
            "{out}"
        );
    }
    assert!(
        out.lines().any(|l| l.starts_with("accion ruta=.taskcode/a")
            && l.ends_with(
                "clase=precondicion dueno=taskcode-0.16 decision=bloquea motivo=ruta-invalida"
            )),
        "{out}"
    );
    assert!(!out.contains("secreto") && !out.contains("clave@"), "{out}");
}

/// C2 de TASK-212b (decision de Carlos): `.git/taskcode/` entra en el hash
/// del plan; una linea mas en un log entre `--simular` y `--plan` sale
/// `rechazada motivo=plan-distinto`, sin escribir nada ni publicar.
#[test]
fn legado_cambiado_tras_simular_es_plan_distinto() {
    let f = Fixture::nueva("actualizar-legado-distinto");
    let (repo, ruta, h) = repo_aplicable(&f);
    let refs = f.crudo(&repo, &["for-each-ref"]);
    let log = repo.join(".git/taskcode").join(LOG_GITFLOW);
    let mut bytes = std::fs::read(&log).unwrap();
    bytes.extend_from_slice(b"finish TASK-001\n");
    std::fs::write(&log, bytes).unwrap();
    let (c, out) = plan_sin_escribir(&f, &repo, &repo, &h, &["--config", &ruta]);
    assert_eq!(c, Some(3), "{out}");
    assert!(
        out.contains("actualizar rechazada motivo=plan-distinto plan="),
        "{out}"
    );
    assert!(out.contains(&format!("esperado={h}")), "{out}");
    assert_eq!(f.crudo(&bare(&f), &["for-each-ref"]), "", "{out}");
    como_antes(&f, &repo, &refs, &out);
}

/// C2 de TASK-199 (corte entre los dos push, ADR F1-12): un hook
/// `pre-receive` del bare rechaza `actualizar/formato-2`. El marcador ya
/// dice `completa` antes del primer push: la rama de estado queda
/// publicada, sale el informe de la publicacion con el marcador y sin vuelta
/// atras (el clon sigue en `actualizar/formato-2` con `tareas/` montada).
/// Sin el hook, el segundo `--plan` publica lo que falta (`esperando
/// motivo=pr reintento=si`) y el tercero sale `sin-cambios motivo=terminada`.
#[test]
fn completa_antes_del_primer_push() {
    let f = Fixture::nueva("actualizar-plan-corte-push");
    let (repo, ruta, h) = repo_aplicable(&f);
    let b = bare(&f);
    let hook = b.join("hooks").join("pre-receive");
    std::fs::write(
        &hook,
        "#!/bin/sh\nwhile read viejo nuevo ref; do\n  case \"$ref\" in refs/heads/actualizar/*) echo rama protegida >&2; exit 1;; esac\ndone\nexit 0\n",
    )
    .unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    let args = ["actualizar", "--plan", &h, "--config", &ruta];
    let (c, out, err) = correr(&repo, f.entorno(), &args);
    assert_eq!(c, Some(8), "{out}{err}");
    assert!(
        out.contains("actualizar denegada rama=actualizar/formato-2 motivo="),
        "{out}{err}"
    );
    assert!(out.contains("marcador="), "{out}{err}");
    assert!(!out.contains("vuelta-atras"), "{out}{err}");
    assert!(err.contains("repite --plan"), "{out}{err}");
    let previo = repo.join(".git/taskcodetwo/actualizar/previo.json");
    let m: Value = serde_json::from_str(&std::fs::read_to_string(&previo).unwrap()).unwrap();
    assert_eq!(m["completa"], true, "{m}");
    assert_eq!(
        f.crudo(&b, &["for-each-ref", "--format=%(refname) %(objectname)"]),
        format!(
            "refs/heads/taskcodetwo/tareas {}\n",
            m["estado"].as_str().unwrap()
        )
    );
    assert_eq!(
        f.crudo(&repo, &["rev-parse", "--abbrev-ref", "HEAD"])
            .trim(),
        "actualizar/formato-2"
    );
    assert!(repo.join("tareas/.git").exists(), "{out}");

    std::fs::remove_file(&hook).unwrap();
    let (c, out, err) = correr(&repo, f.entorno(), &args);
    publicada(&f, &repo, &h, " reintento=si", (c, &out, &err));
    let (c, out, err) = correr(&repo, f.entorno(), &args);
    assert_eq!(c, Some(0), "{out}{err}");
    assert!(
        out.contains("actualizar sin-cambios motivo=terminada"),
        "{out}{err}"
    );
}

/// IMP de la revision de TASK-199: la rama remota (la de estado, la
/// primera que se publica, o `actualizar/formato-2`) ya apunta a un commit
/// ajeno (otro clon, una migracion anterior). El push es un
/// non-fast-forward: `rechazada motivo=no-fast-forward` con la rama y el
/// marcador, sin vuelta atras ni consejo de reintentar con red, el
/// marcador `completa` intacto y el bare con lo publicado antes de esa
/// rama. Un segundo `--plan` da lo mismo sin tocar nada.
#[test]
fn rama_remota_divergente_no_fast_forward() {
    for rama in ["taskcodetwo/tareas", "actualizar/formato-2"] {
        let f = Fixture::nueva(&format!("actualizar-plan-nff-{}", rama.replace('/', "-")));
        let (repo, ruta, h) = repo_aplicable(&f);
        let b = bare(&f);
        let ajeno = f.repo_sin_remoto("ajeno");
        f.crudo(
            &ajeno,
            &[
                "push",
                "-q",
                b.to_str().unwrap(),
                &format!("develop:refs/heads/{rama}"),
            ],
        );
        let suyo = f.crudo(&ajeno, &["rev-parse", "HEAD"]);
        let args = ["actualizar", "--plan", &h, "--config", &ruta];
        let previo = repo.join(".git/taskcodetwo/actualizar/previo.json");
        let mut primero = None;
        for vez in 1..=2 {
            let (c, out, err) = correr(&repo, f.entorno(), &args);
            assert_eq!(c, Some(3), "{rama} {vez}: {out}{err}");
            assert!(
                out.contains(&format!(
                    "actualizar rechazada motivo=no-fast-forward rama={rama} marcador="
                )),
                "{rama} {vez}: {out}{err}"
            );
            assert!(!out.contains("vuelta-atras"), "{rama} {vez}: {out}{err}");
            assert!(
                err.contains(&format!("origin/{rama} ya apunta a otro commit")),
                "{rama} {vez}: {out}{err}"
            );
            assert!(
                !err.contains("reintenta con red"),
                "{rama} {vez}: {out}{err}"
            );
            // La rama de estado nunca se borra (IMP-1 de TASK-200b).
            assert_eq!(
                propone_borrar(&err),
                rama != "taskcodetwo/tareas",
                "{rama} {vez}: {out}{err}"
            );
            // IMP-4 de TASK-200b: en `--plan` integrar la rama de estado
            // no cambia el SHA del marcador: sin bucle de «repite».
            if rama == "taskcodetwo/tareas" {
                assert!(err.contains("tc2 no puede resolverlo solo"), "{vez}: {err}");
                assert!(!err.contains("ntegra"), "{vez}: {err}");
            }
            let texto = std::fs::read_to_string(&previo).unwrap();
            let m: Value = serde_json::from_str(&texto).unwrap();
            assert_eq!(m["completa"], true, "{m}");
            let en_bare = if rama == "taskcodetwo/tareas" {
                format!("refs/heads/taskcodetwo/tareas {}", suyo.trim())
            } else {
                format!(
                    "refs/heads/actualizar/formato-2 {}\nrefs/heads/taskcodetwo/tareas {}",
                    suyo.trim(),
                    m["estado"].as_str().unwrap()
                )
            };
            assert_eq!(
                f.crudo(&b, &["for-each-ref", "--format=%(refname) %(objectname)"]),
                format!("{en_bare}\n"),
                "{rama} {vez}"
            );
            assert_eq!(
                f.crudo(&repo, &["rev-parse", "--abbrev-ref", "HEAD"])
                    .trim(),
                "actualizar/formato-2"
            );
            assert!(repo.join("tareas/.git").exists(), "{out}");
            match &primero {
                None => primero = Some(texto),
                Some(t) => assert_eq!(&texto, t),
            }
        }
    }
}

/// Si el diagnostico `err` propone borrar algo: dice «borra» fuera de
/// «nunca se borra» y «ni se borra», que dicen lo contrario.
fn propone_borrar(err: &str) -> bool {
    err.replace("nunca se borra", "")
        .replace("ni se borra", "")
        .contains("borra")
}

/// IMP-2 de la ronda 2 de TASK-199: un `.lock` en la ref del bare (otro push
/// en curso) es contencion, no divergencia: `rechazada motivo=ref-ocupada`
/// con la rama y el marcador, sin consejo de borrar la rama remota ni de
/// reintentar con red. Quitado el `.lock`, repetir `--plan` la publica
/// (`esperando motivo=pr reintento=si`).
#[test]
fn ref_remota_ocupada_no_es_divergencia() {
    let f = Fixture::nueva("actualizar-plan-ref-ocupada");
    let (repo, ruta, h) = repo_aplicable(&f);
    let lock = bare(&f).join("refs/heads/actualizar/formato-2.lock");
    std::fs::create_dir_all(lock.parent().unwrap()).unwrap();
    std::fs::write(&lock, "").unwrap();
    let args = ["actualizar", "--plan", &h, "--config", &ruta];
    let (c, out, err) = correr(&repo, f.entorno(), &args);
    assert_eq!(c, Some(3), "{out}{err}");
    assert!(
        out.contains("actualizar rechazada motivo=ref-ocupada rama=actualizar/formato-2 marcador="),
        "{out}{err}"
    );
    assert!(!out.contains("vuelta-atras"), "{out}{err}");
    assert!(err.contains("repite --plan"), "{out}{err}");
    for falso in ["borra", "ya apunta", "reintenta con red"] {
        assert!(!err.contains(falso), "{falso}: {out}{err}");
    }
    let previo = repo.join(".git/taskcodetwo/actualizar/previo.json");
    let m: Value = serde_json::from_str(&std::fs::read_to_string(&previo).unwrap()).unwrap();
    assert_eq!(m["completa"], true, "{m}");

    std::fs::remove_file(&lock).unwrap();
    let (c, out, err) = correr(&repo, f.entorno(), &args);
    publicada(&f, &repo, &h, " reintento=si", (c, &out, &err));
}

/// C2 de TASK-187c: si `fijar` no puede crear `actualizar/formato-2` (su
/// `.lock` ya existe), la vuelta atras lo deja todo como estaba y el
/// informe del fallo lo dice con `vuelta-atras=hecha`.
#[test]
fn fallo_en_fijar_vuelve_atras() {
    let f = Fixture::nueva("actualizar-plan-fallo-fijar");
    let (repo, ruta, h) = repo_aplicable(&f);
    let refs = f.crudo(&repo, &["for-each-ref"]);
    escribir(&repo, ".git/refs/heads/actualizar/formato-2.lock", "");
    let (c, out, err) = correr(
        &repo,
        f.entorno(),
        &["actualizar", "--plan", &h, "--config", &ruta],
    );
    assert_ne!(c, Some(0), "{out}{err}");
    assert!(out.contains("vuelta-atras=hecha"), "{out}{err}");
    como_antes(&f, &repo, &refs, &out);
}

/// C3 de TASK-064c: con el criterio de salida en rojo, `--plan` lo deshace
/// todo y sale `rechazada motivo=criterio` (3) con las claves del criterio
/// y `vuelta-atras=hecha`; refs y `git status` quedan como antes. El rojo
/// es una dependencia borrada en la rama de estado: no hay punto de prueba
/// en el binario; la migracion se para con la rama de estado ya fijada
/// ([`cortar_tras_fijar`]), su commit
/// de formato 2 se rehace sin la dependencia (mismo padre y mensaje, asi
/// que [`historia::raiz`] lo acepta) y el marcador apunta a el; el
/// siguiente `--plan` lo reanuda y el criterio lo ve.
#[test]
fn criterio_rojo_vuelve_atras() {
    let f = Fixture::nueva("actualizar-plan-criterio-rojo");
    let (repo, ruta, _) = repo_aplicable(&f);
    escribir(
        &repo,
        "tareas/04-terminadas/TASK-002/tarea.md",
        &tarea_defecto(
            "TASK-002",
            "Dos",
            &[
                ("sprint", "3"),
                ("rama", "feature/otra"),
                ("dependencias", "[TASK-001]"),
            ],
        ),
    );
    escribir(&repo, "tareas/ROADMAP.md", &roadmap_016("TASK-001"));
    f.crudo(&repo, &["commit", "-q", "-am", "dependencia"]);
    let h = hash_simulado(&f, &repo, &["--config", &ruta]);
    let base = f.crudo(&repo, &["rev-parse", "HEAD"]);
    let original = f.crudo(&repo, &["for-each-ref"]);
    let args = ["actualizar", "--plan", &h, "--config", &ruta];

    cortar_tras_fijar(&f, &repo, &args);
    let wt = f.raiz.join("estado-a-mano");
    let wt_str = wt.to_str().unwrap();
    f.crudo(
        &repo,
        &["worktree", "add", "-q", wt_str, "taskcodetwo/tareas"],
    );
    let md = std::fs::read_to_string(wt.join("TASK-002/tarea.md")).unwrap();
    let sin = md.replace("dependencias: [\"TASK-001\"]", "dependencias: []");
    assert_ne!(sin, md, "{md}");
    escribir(&wt, "TASK-002/tarea.md", &sin);
    f.crudo(&wt, &["commit", "-q", "--amend", "-a", "--no-edit"]);
    let rota = f.crudo(&wt, &["rev-parse", "HEAD"]);
    f.crudo(&repo, &["worktree", "remove", wt_str]);
    let previo = repo.join(".git/taskcodetwo/actualizar/previo.json");
    let mut m: Value = serde_json::from_str(&std::fs::read_to_string(&previo).unwrap()).unwrap();
    m["estado"] = Value::String(rota.trim().to_owned());
    std::fs::write(&previo, m.to_string()).unwrap();

    let (c, out, err) = correr(&repo, f.entorno(), &args);
    assert_eq!(c, Some(3), "{out}{err}");
    assert!(
        out.contains(
            "actualizar rechazada motivo=criterio tareas=2/2 formato2=2/2 diferencias=1 roadmap=distinto merge-base=ninguna historia=2/2 follow=2/2 vuelta-atras=hecha"
        ),
        "{out}{err}"
    );
    assert!(err.contains("TASK-002: dependencias"), "{out}{err}");
    como_antes(&f, &repo, &original, &out);
    assert_eq!(f.crudo(&repo, &["rev-parse", "HEAD"]), base);
    assert_eq!(
        f.crudo(&repo, &["rev-parse", "--abbrev-ref", "HEAD"])
            .trim(),
        "develop"
    );
    // TR1 del ADR F1-12: en rojo no se publica nada.
    assert_eq!(f.crudo(&bare(&f), &["for-each-ref"]), "", "{out}");
}

/// Pone o quita el permiso de solo lectura de `ruta`.
fn solo_lectura(ruta: &Path, si: bool) {
    let mut p = std::fs::metadata(ruta).unwrap().permissions();
    #[allow(clippy::permissions_set_readonly_false)]
    p.set_readonly(si);
    std::fs::set_permissions(ruta, p).unwrap();
}

/// Filtro `smudge` obligatorio en todo fichero (por `core.attributesFile`
/// del clon) que hace `accion` al sacar ficheros dentro de `tareas/` y deja
/// pasar el resto: hace fallar el montaje del worktree de estado sin hooks,
/// que ningun git de `tc2` ejecuta (TASK-067a).
fn filtro_en_tareas(f: &Fixture, repo: &Path, accion: &str) {
    let guion = f.raiz.join("filtro.sh");
    std::fs::write(
        &guion,
        format!("case \"$PWD\" in *tareas) {accion} ;; esac\ncat\n"),
    )
    .unwrap();
    let atributos = f.raiz.join("atributos");
    std::fs::write(&atributos, "* filter=tareas\n").unwrap();
    let guion = guion.to_str().unwrap().replace('\\', "/");
    for (clave, valor) in [
        ("filter.tareas.smudge", format!("sh \"{guion}\"")),
        ("filter.tareas.clean", "cat".to_owned()),
        ("filter.tareas.required", "true".to_owned()),
        (
            "core.attributesFile",
            atributos.to_str().unwrap().replace('\\', "/"),
        ),
    ] {
        f.crudo(repo, &["config", clave, &valor]);
    }
}

/// C3 de TASK-187d: un filtro `smudge` que falla solo dentro de `tareas/`
/// deja el `worktree add` del montaje en error; el fallo
/// lanza la vuelta atras, que quita el worktree sin forzar y vuelve a
/// `develop` sin moverla: las refs de antes, `git status` limpio y el mismo
/// plan al volver a simular.
#[test]
fn fallo_tras_el_montaje_vuelve_atras() {
    let f = Fixture::nueva("actualizar-plan-fallo-montaje");
    let (repo, ruta, h) = repo_aplicable(&f);
    let refs = f.crudo(&repo, &["for-each-ref"]);
    let develop = f.crudo(&repo, &["rev-parse", "develop"]);
    filtro_en_tareas(&f, &repo, "exit 1");
    let (c, out, err) = correr(
        &repo,
        f.entorno(),
        &["actualizar", "--plan", &h, "--config", &ruta],
    );
    assert_ne!(c, Some(0), "{out}{err}");
    assert!(!out.contains("esperando"), "{out}{err}");
    assert!(out.contains("vuelta-atras=hecha"), "{out}{err}");
    como_antes(&f, &repo, &refs, &out);
    assert_eq!(
        f.crudo(&repo, &["rev-parse", "--abbrev-ref", "HEAD"])
            .trim(),
        "develop"
    );
    assert_eq!(f.crudo(&repo, &["rev-parse", "develop"]), develop);
    assert!(!repo.join("tareas/.git").exists(), "{out}");
    assert_eq!(f.crudo(&bare(&f), &["for-each-ref"]), "", "{out}");
    assert_eq!(hash_simulado(&f, &repo, &["--config", &ruta]), h);
}

/// C3 de TASK-187c (MEN-2 de TASK-186): `adelantar` falla con
/// `actualizar/formato-2` ya creada; la vuelta atras la borra por CAS con el
/// SHA del marcador: 0 refs nuevas y `git status` limpio.
#[test]
fn adelantar_falla_tras_formato_2() {
    let f = Fixture::nueva("actualizar-plan-fallo-adelantar");
    let (repo, ruta, h) = repo_aplicable(&f);
    let refs = f.crudo(&repo, &["for-each-ref"]);
    escribir(&repo, ".git/refs/heads/taskcodetwo/tareas.lock", "");
    let (c, out, err) = correr(
        &repo,
        f.entorno(),
        &["actualizar", "--plan", &h, "--config", &ruta],
    );
    assert_ne!(c, Some(0), "{out}{err}");
    assert!(out.contains("vuelta-atras=hecha"), "{out}{err}");
    como_antes(&f, &repo, &refs, &out);
}

/// C1 y C2 de TASK-187c: si la vuelta atras no puede borrar las ramas
/// (`packed-refs.lock`, tras un montaje que falla), para ahi y conserva el
/// marcador, que tiene la rama y el SHA previos y los SHA de las dos ramas
/// creadas. El siguiente `--plan` la reanuda (TASK-187e): sin volver a
/// construir la historia, la publica con `reanudada=si` (TASK-199) y
/// `develop` no se mueve; con el cerrojo tomado por otro, `cerrojo`, antes
/// de leer el marcador.
#[test]
fn marcador_con_los_sha_y_paro() {
    let f = Fixture::nueva("actualizar-plan-paro");
    let (repo, ruta, h) = repo_aplicable(&f);
    let base = f.crudo(&repo, &["rev-parse", "HEAD"]);
    let original = f.crudo(&repo, &["for-each-ref"]);
    let args = ["actualizar", "--plan", &h, "--config", &ruta];
    cortar_tras_fijar(&f, &repo, &args);
    let texto =
        std::fs::read_to_string(repo.join(".git/taskcodetwo/actualizar/previo.json")).unwrap();
    let m: Value = serde_json::from_str(&texto).unwrap();
    let punta = |r: &str| f.crudo(&repo, &["rev-parse", r]);
    assert_eq!(m["version"], 1);
    assert_eq!(m["plan"], h.as_str());
    assert_eq!(m["rama"], "develop");
    assert_eq!(m["sha"], base.trim());
    assert_eq!(m["exclude_tareas"], true);
    assert_eq!(
        m["formato2"],
        punta("refs/heads/actualizar/formato-2").trim()
    );
    assert_eq!(m["estado"], punta("refs/heads/taskcodetwo/tareas").trim());
    // La cache se borro tras `construir`, antes de la vuelta atras (MEN-3
    // de TASK-186: tambien cuando sale bien).
    assert!(!repo.join(".git/subtree-cache").exists());

    // Con HEAD aun en `develop`, el arbol es el de la base y cuenta: un
    // fichero suelto en `tareas/` cambia el plan, sin tocar nada (MEN-1 de
    // rust-wasm en la ronda 1).
    let refs = f.crudo(&repo, &["for-each-ref"]);
    escribir(&repo, "tareas/suelto.md", "x");
    let (c, out, err) = correr(&repo, f.entorno(), &args);
    assert_eq!(c, Some(3), "{out}{err}");
    assert!(out.contains("motivo=plan-distinto"), "{out}{err}");
    assert_eq!(f.crudo(&repo, &["for-each-ref"]), refs);
    std::fs::remove_file(repo.join("tareas/suelto.md")).unwrap();

    // Un marcador de otro plan no se reanuda con este hash: `plan-distinto`
    // con el del marcador, sin tocar nada.
    let previo = repo.join(".git/taskcodetwo/actualizar/previo.json");
    let otro = "0".repeat(64);
    std::fs::write(&previo, texto.replace(h.as_str(), &otro)).unwrap();
    let refs = f.crudo(&repo, &["for-each-ref"]);
    let (c, out, err) = correr(&repo, f.entorno(), &args);
    assert_eq!(c, Some(3), "{out}{err}");
    assert!(
        out.contains(&format!(
            "actualizar rechazada motivo=plan-distinto plan={otro}"
        )),
        "{out}{err}"
    );
    assert_eq!(f.crudo(&repo, &["for-each-ref"]), refs);
    std::fs::write(&previo, &texto).unwrap();

    let (c, out, err) = correr(&repo, f.entorno(), &args);
    let m = publicada(
        &f,
        &repo,
        &h,
        &format!("{CLAVES_VERDE} reanudada=si"),
        (c, &out, &err),
    );
    assert_eq!(m["sha"], base.trim());
    assert_eq!(f.crudo(&repo, &["rev-parse", "develop"]), base);
    assert_eq!(
        f.crudo(
            &repo,
            &["for-each-ref", "--format=%(refname)", "refs/heads"]
        ),
        "refs/heads/actualizar/formato-2\nrefs/heads/develop\nrefs/heads/taskcodetwo/tareas\n",
        "{original}"
    );

    // Con el cerrojo de otro, ni se lee el marcador (aunque no se entienda).
    std::fs::create_dir_all(previo.parent().unwrap()).unwrap();
    std::fs::write(&previo, "{").unwrap();
    let cerrojo = std::fs::OpenOptions::new()
        .write(true)
        .open(repo.join(".git/taskcodetwo/estado.lock"))
        .unwrap();
    cerrojo.try_lock().unwrap();
    let (c, out, err) = correr(&repo, f.entorno(), &args);
    assert_eq!(c, Some(3), "{out}{err}");
    assert!(
        out.contains("actualizar rechazada motivo=cerrojo"),
        "{out}{err}"
    );
    drop(cerrojo);
    let (c, out, err) = correr(&repo, f.entorno(), &args);
    assert_eq!(c, Some(3), "{out}{err}");
    assert!(
        out.contains("actualizar rechazada motivo=marcador-invalido"),
        "{out}{err}"
    );
}

/// IMP-1 de la ronda 1 de TASK-187c: si `/tareas/` ya estaba en
/// `info/exclude`, el marcador dice `exclude_tareas: false` y la vuelta
/// atras no la quita.
#[test]
fn exclude_previo_no_se_toca() {
    let f = Fixture::nueva("actualizar-plan-exclude-previo");
    let (repo, ruta, h) = repo_aplicable(&f);
    let refs = f.crudo(&repo, &["for-each-ref"]);
    escribir(&repo, ".git/info/exclude", "x\n/tareas/\n");
    let args = ["actualizar", "--plan", &h, "--config", &ruta];
    cortar_tras_fijar(&f, &repo, &args);
    let texto =
        std::fs::read_to_string(repo.join(".git/taskcodetwo/actualizar/previo.json")).unwrap();
    let m: Value = serde_json::from_str(&texto).unwrap();
    assert_eq!(m["exclude_tareas"], false);
    // Con el marcador a mano fuera, la migracion entera deja la linea y el
    // montaje anade la de worktrees (TASK-228).
    for rama in ["actualizar/formato-2", "taskcodetwo/tareas"] {
        f.crudo(&repo, &["update-ref", "-d", &format!("refs/heads/{rama}")]);
    }
    std::fs::remove_dir_all(repo.join(".git/taskcodetwo/actualizar")).unwrap();
    let (c, out, err) = correr(&repo, f.entorno(), &args);
    publicada(&f, &repo, &h, CLAVES_VERDE, (c, &out, &err));
    assert_eq!(
        std::fs::read_to_string(repo.join(".git/info/exclude")).unwrap(),
        "x\n/tareas/\n/.taskcodetwo/worktrees/\n"
    );
    assert_eq!(
        f.crudo(&repo, &["status", "--porcelain"]),
        "",
        "{out}{refs}"
    );
}

/// I2 de la ronda 1 de TASK-228: el marcador dice `exclude_worktrees: false`
/// si `/.taskcodetwo/worktrees/` ya estaba en `info/exclude` y `true` si no;
/// asi la vuelta atras (que prueba `exclude_de_worktrees_solo_si_la_anadio`
/// en `migrar::aplicar`) nunca borra una linea de la persona.
#[test]
fn exclude_de_worktrees_previo_no_se_toca() {
    for (previa, nombre) in [(true, "con-previa"), (false, "sin-previa")] {
        let f = Fixture::nueva(&format!("actualizar-exclude-wt-{nombre}"));
        let (repo, ruta, h) = repo_aplicable(&f);
        let linea = "/.taskcodetwo/worktrees/";
        if previa {
            escribir(&repo, ".git/info/exclude", &format!("x\n{linea}\n"));
        }
        let args = ["actualizar", "--plan", &h, "--config", &ruta];
        cortar_tras_fijar(&f, &repo, &args);
        let texto =
            std::fs::read_to_string(repo.join(".git/taskcodetwo/actualizar/previo.json")).unwrap();
        let m: Value = serde_json::from_str(&texto).unwrap();
        assert_eq!(m["exclude_worktrees"], !previa, "{nombre}");
        assert_eq!(m["exclude_tareas"], true, "{nombre}");
        // La linea previa de la persona sigue ahi tras el corte.
        let exclude = std::fs::read_to_string(repo.join(".git/info/exclude")).unwrap();
        assert_eq!(exclude.lines().any(|l| l == linea), previa, "{exclude:?}");
    }
}

/// IMP-2 de la ronda 1 de TASK-187c: un fallo (`adelantar`) y la vuelta
/// atras parada (`packed-refs.lock`): el informe del fallo con el paso, la
/// causa y el marcador, y el diagnostico con los dos errores y que deshacer
/// a mano. Quedan la rama creada y el marcador.
#[test]
fn fallo_y_vuelta_atras_parada() {
    let f = Fixture::nueva("actualizar-plan-fallo-y-paro");
    let (repo, ruta, h) = repo_aplicable(&f);
    escribir(&repo, ".git/refs/heads/taskcodetwo/tareas.lock", "");
    escribir(&repo, ".git/packed-refs.lock", "");
    let (c, out, err) = correr(
        &repo,
        f.entorno(),
        &["actualizar", "--plan", &h, "--config", &ruta],
    );
    assert_eq!(c, Some(1), "{out}{err}");
    assert!(
        out.contains("git=branch vuelta-atras=parada paso=ramas causa=update-ref marcador="),
        "{out}{err}"
    );
    for trozo in ["tareas.lock", "packed-refs.lock", "Para deshacerla a mano"] {
        assert!(err.contains(trozo), "{trozo}: {out}{err}");
    }
    assert!(
        repo.join(".git/taskcodetwo/actualizar/previo.json")
            .is_file()
    );
    assert!(
        !f.crudo(&repo, &["for-each-ref", "refs/heads/actualizar/formato-2"])
            .is_empty()
    );
}

/// Un marcador escrito a mano en `.git/taskcodetwo/actualizar/`.
fn marcador_a_mano(repo: &Path, json: &str) -> PathBuf {
    let previo = repo.join(".git/taskcodetwo/actualizar/previo.json");
    std::fs::create_dir_all(previo.parent().unwrap()).unwrap();
    std::fs::write(&previo, json).unwrap();
    previo
}

/// C1 de TASK-187e: un marcador de una migracion terminada (`completa`)
/// no se deshace ni se aplica: `sin-cambios motivo=terminada` y nada
/// cambia, ni el marcador.
#[test]
fn marcador_terminado_no_se_toca() {
    let f = Fixture::nueva("actualizar-plan-terminada");
    let (repo, ruta, h) = repo_aplicable(&f);
    let refs = f.crudo(&repo, &["for-each-ref"]);
    let json = format!(
        "{{\"version\":1,\"plan\":\"{h}\",\"rama\":\"develop\",\"sha\":\"{}\",\"exclude_tareas\":true,\"formato2\":null,\"estado\":null,\"completa\":true}}",
        f.crudo(&repo, &["rev-parse", "HEAD"]).trim()
    );
    let previo = marcador_a_mano(&repo, &json);
    let (c, out, err) = correr(
        &repo,
        f.entorno(),
        &["actualizar", "--plan", &h, "--config", &ruta],
    );
    assert!(
        out.contains("actualizar sin-cambios motivo=terminada"),
        "{out}{err}"
    );
    assert_ne!(c, Some(3), "{out}{err}");
    assert_eq!(f.crudo(&repo, &["for-each-ref"]), refs);
    assert_eq!(std::fs::read_to_string(&previo).unwrap(), json);
}

/// C1 de TASK-187e: un marcador que se corto dentro de `construir` (sin
/// los SHA) no se puede reanudar: se deshace al entrar (tambien la cache
/// de `git subtree`) y la orden para con `no-reanudable`.
#[test]
fn marcador_no_reanudable_se_deshace() {
    let f = Fixture::nueva("actualizar-plan-no-reanudable");
    let (repo, ruta, h) = repo_aplicable(&f);
    let refs = f.crudo(&repo, &["for-each-ref"]);
    let json = format!(
        "{{\"version\":1,\"plan\":\"{h}\",\"rama\":\"develop\",\"sha\":\"{}\",\"exclude_tareas\":false,\"formato2\":null,\"estado\":null}}",
        f.crudo(&repo, &["rev-parse", "HEAD"]).trim()
    );
    marcador_a_mano(&repo, &json);
    std::fs::create_dir_all(repo.join(".git/subtree-cache/1")).unwrap();
    let (c, out, err) = correr(
        &repo,
        f.entorno(),
        &["actualizar", "--plan", &h, "--config", &ruta],
    );
    assert_eq!(c, Some(3), "{out}{err}");
    assert!(
        out.contains("actualizar rechazada motivo=no-reanudable"),
        "{out}{err}"
    );
    assert!(out.contains("vuelta-atras=hecha"), "{out}{err}");
    como_antes(&f, &repo, &refs, &out);
}

/// C2 de TASK-187e (IMP-3 de la ronda 1 de TASK-186): una base con un
/// submodulo sin inicializar simula sin precondiciones y `--plan` aplica de
/// punta a punta; el bare recibe `actualizar/formato-2` con el gitlink
/// (TASK-199).
#[test]
fn submodulo_por_la_orden() {
    let f = Fixture::nueva("actualizar-plan-submodulo");
    let (repo, ruta, _) = repo_aplicable(&f);
    std::fs::create_dir_all(repo.join("vendor/sub")).unwrap();
    f.crudo(
        &repo,
        &[
            "update-index",
            "--add",
            "--cacheinfo",
            "160000,1234567890123456789012345678901234567890,vendor/sub",
        ],
    );
    f.crudo(&repo, &["commit", "-q", "-m", "submodulo"]);
    let (_, sim, _) = correr(
        &repo,
        f.entorno(),
        &["actualizar", "--simular", "--config", &ruta],
    );
    assert!(sim.contains("precondiciones=0"), "{sim}");
    let h = hash_simulado(&f, &repo, &["--config", &ruta]);
    let (c, out, err) = correr(
        &repo,
        f.entorno(),
        &["actualizar", "--plan", &h, "--config", &ruta],
    );
    publicada(&f, &repo, &h, CLAVES_VERDE, (c, &out, &err));
    assert!(
        f.crudo(
            &bare(&f),
            &["ls-tree", "actualizar/formato-2", "vendor/sub"]
        )
        .starts_with("160000 commit 1234567890123456789012345678901234567890"),
        "{out}"
    );
}

/// C1 de TASK-187e: una migracion cortada con HEAD ya en
/// `actualizar/formato-2` y `tareas/` montada (un filtro ensucia el
/// worktree y el montaje falla despues, asi que la vuelta atras se para en
/// `worktree`) se reanuda: el plan se recalcula sobre el SHA del marcador y
/// no sobre HEAD (ahi ya es formato 2), sin switch, y se publica con
/// `reanudada=si`; `develop` no se mueve.
#[test]
fn reanuda_con_head_en_formato_2() {
    let f = Fixture::nueva("actualizar-plan-reanuda-formato-2");
    let (repo, ruta, h) = repo_aplicable(&f);
    let refs = f.crudo(&repo, &["for-each-ref"]);
    let develop = f.crudo(&repo, &["rev-parse", "develop"]);
    // El filtro ensucia el worktree (un `worktree remove` sin forzar se
    // niega) y `.git/info/exclude` de solo lectura hace fallar el paso de
    // despues del montaje, que le anade `/tareas/`.
    filtro_en_tareas(&f, &repo, "echo x > sucio.txt");
    let exclude = repo.join(".git/info/exclude");
    solo_lectura(&exclude, true);
    let args = ["actualizar", "--plan", &h, "--config", &ruta];
    let (c, out, err) = correr(&repo, f.entorno(), &args);
    assert_ne!(c, Some(0), "{out}{err}");
    assert!(
        out.contains("vuelta-atras=parada paso=worktree"),
        "{out}{err}"
    );
    assert_eq!(
        f.crudo(&repo, &["rev-parse", "--abbrev-ref", "HEAD"])
            .trim(),
        "actualizar/formato-2"
    );
    f.crudo(&repo, &["config", "--unset", "core.attributesFile"]);
    std::fs::remove_file(repo.join("tareas/sucio.txt")).unwrap();
    solo_lectura(&exclude, false);

    let (c, out, err) = correr(&repo, f.entorno(), &args);
    publicada(
        &f,
        &repo,
        &h,
        &format!("{CLAVES_VERDE} reanudada=si"),
        (c, &out, &err),
    );
    assert_eq!(f.crudo(&repo, &["rev-parse", "develop"]), develop, "{refs}");
}

/// El montaje de los tests de `--deshacer` (TASK-200a): el verde publicado
/// de [`repo_aplicable`] ([`publicada`]), `develop` empujado al bare y
/// otro clon del bare con una rama `tema` de un commit (para merges ajenos
/// a la migracion). Devuelve la fixture, el clon, el otro clon y el
/// marcador.
fn deshacer_montado(nombre: &str) -> (Fixture, PathBuf, PathBuf, Value) {
    let f = Fixture::nueva(nombre);
    let (repo, ruta, h) = repo_aplicable(&f);
    let (c, out, err) = correr(
        &repo,
        f.entorno(),
        &["actualizar", "--plan", &h, "--config", &ruta],
    );
    let m = publicada(&f, &repo, &h, CLAVES_VERDE, (c, &out, &err));
    f.crudo(&repo, &["push", "-q", "origin", "develop"]);
    let otro = f.otro_clon(&bare(&f), "otro");
    f.crudo(&otro, &["switch", "-q", "-c", "tema"]);
    escribir(&otro, "TEMA.md", "tema\n");
    f.crudo(&otro, &["add", "TEMA.md"]);
    f.crudo(&otro, &["commit", "-q", "-m", "tema"]);
    f.crudo(&otro, &["switch", "-q", "develop"]);
    (f, repo, otro, m)
}

/// `merge --no-ff` de `rama` en la rama actual de `otro`; devuelve el
/// merge.
fn merge_no_ff(f: &Fixture, otro: &Path, rama: &str) -> String {
    f.crudo(
        otro,
        &[
            "merge",
            "-q",
            "--no-ff",
            "-m",
            &format!("merge {rama}"),
            rama,
        ],
    );
    f.crudo(otro, &["rev-parse", "HEAD"]).trim().to_owned()
}

/// `actualizar --deshacer` en `repo`: sale `rechazada` (3) y no cambian
/// `for-each-ref` del clon y del bare, `status` ni el marcador. Devuelve
/// la salida y el diagnostico.
fn deshacer_sin_tocar(f: &Fixture, repo: &Path) -> (String, String) {
    let b = bare(f);
    let previo = repo.join(".git/taskcodetwo/actualizar/previo.json");
    let foto = || {
        (
            f.crudo(repo, &["for-each-ref"]),
            f.crudo(&b, &["for-each-ref"]),
            f.crudo(repo, &["status", "--porcelain"]),
            std::fs::read_to_string(&previo).unwrap(),
        )
    };
    let antes = foto();
    let (c, out, err) = correr(repo, f.entorno(), &["actualizar", "--deshacer"]);
    assert_eq!(c, Some(3), "{out}{err}");
    assert_eq!(foto(), antes, "{out}{err}");
    (out, err)
}

/// C3 de TASK-200a: otro clon mete en `develop` un merge ajeno (`--no-ff`
/// de `tema`) y la migracion con squash (sin segundo padre `formato2`) y lo
/// empuja; el clon hace `fetch`. `--deshacer` sale `rechazada
/// motivo=sin-merge` y pide `git fetch` sin tocar nada.
#[test]
fn deshacer_sin_merge_no_toca_nada() {
    let (f, repo, otro, m) = deshacer_montado("actualizar-deshacer-sin-merge");
    let formato2 = m["formato2"].as_str().unwrap();
    merge_no_ff(&f, &otro, "tema");
    f.crudo(
        &otro,
        &["merge", "-q", "--squash", "origin/actualizar/formato-2"],
    );
    f.crudo(&otro, &["commit", "-q", "-m", "migracion con squash"]);
    f.crudo(&otro, &["push", "-q", "origin", "develop"]);
    f.crudo(&repo, &["fetch", "-q", "origin"]);
    let (out, err) = deshacer_sin_tocar(&f, &repo);
    assert_eq!(
        out, "actualizar rechazada motivo=sin-merge rama=develop\n",
        "{err}"
    );
    assert!(err.contains("git fetch"), "{err}");
    assert!(err.contains("git revert"), "{err}");
    assert!(err.contains(formato2), "{err}");
}

/// Los nombres de `for-each-ref` de `dir`.
fn nombres_de_refs(f: &Fixture, dir: &Path) -> Vec<String> {
    f.crudo(dir, &["for-each-ref", "--format=%(refname)"])
        .lines()
        .map(str::to_owned)
        .collect()
}

/// `actualizar --deshacer` en `repo` hasta el `esperando motivo=pr` (7) del
/// revert, con las ordenes de `gh` y `glab`; despues, `tareas/` desmontada
/// y HEAD en `develop`, sin cambios en `status`, `actualizar/formato-2` en
/// su SHA en el clon y en el bare, y ninguna ref de antes desaparece (en el
/// clon y en el bare). Devuelve la punta de `actualizar/deshacer` en el
/// bare.
fn deshacer_publica(f: &Fixture, repo: &Path, m: &Value) -> String {
    let b = bare(f);
    let antes = (nombres_de_refs(f, repo), nombres_de_refs(f, &b));
    let (c, out, err) = correr(repo, f.entorno(), &["actualizar", "--deshacer"]);
    assert_eq!(c, Some(7), "{out}{err}");
    assert_eq!(
        out, "actualizar esperando motivo=pr rama=actualizar/deshacer base=develop\n",
        "{err}"
    );
    assert!(
        err.contains("gh pr create --base develop --head actualizar/deshacer"),
        "{err}"
    );
    assert!(
        err.contains("glab mr create --target-branch develop --source-branch actualizar/deshacer"),
        "{err}"
    );
    assert!(!repo.join("tareas/.git").exists(), "{out}");
    assert_eq!(
        f.crudo(repo, &["rev-parse", "--abbrev-ref", "HEAD"]).trim(),
        "develop"
    );
    assert_eq!(f.crudo(repo, &["status", "--porcelain"]), "", "{out}");
    for dir in [repo, b.as_path()] {
        assert_eq!(
            f.crudo(dir, &["rev-parse", "refs/heads/actualizar/formato-2"])
                .trim(),
            m["formato2"].as_str().unwrap(),
            "{}",
            dir.display()
        );
    }
    let despues = (nombres_de_refs(f, repo), nombres_de_refs(f, &b));
    for (a, d) in [(&antes.0, &despues.0), (&antes.1, &despues.1)] {
        for r in a {
            assert!(d.contains(r), "desaparece {r}: {d:?}");
        }
    }
    let revert = f
        .crudo(&b, &["rev-parse", "refs/heads/actualizar/deshacer"])
        .trim()
        .to_owned();
    assert_eq!(
        f.crudo(repo, &["rev-parse", "refs/heads/actualizar/deshacer"])
            .trim(),
        revert
    );
    revert
}

/// C1 y C2 de TASK-200b: el PR de la migracion se mergea con `--no-ff` en
/// `origin/develop` tras un merge ajeno, con un fichero anadido en el
/// propio merge (merge «malvado»), y despues entra otro commit; el clon
/// hace `fetch` y su `develop` local sigue en el SHA del marcador.
/// `--deshacer` deja en el bare `actualizar/deshacer` con el arbol de `git
/// revert -m 1 <merge>` sobre `origin/develop` y esa punta de padre, con
/// `tareas/` y la config de la 0.16; y la rama de estado avanzada sin
/// force un commit con el mismo arbol y `Congelada-por: <revert>`.
#[test]
fn deshacer_revierte_y_congela_sin_borrar() {
    let (f, repo, otro, m) = deshacer_montado("actualizar-deshacer-revierte");
    merge_no_ff(&f, &otro, "tema");
    f.crudo(
        &otro,
        &[
            "merge",
            "-q",
            "--no-ff",
            "--no-commit",
            "origin/actualizar/formato-2",
        ],
    );
    escribir(&otro, "MALVADO.md", "en el merge\n");
    f.crudo(&otro, &["add", "MALVADO.md"]);
    f.crudo(&otro, &["commit", "-q", "-m", "merge de la migracion"]);
    let merge = f.crudo(&otro, &["rev-parse", "HEAD"]).trim().to_owned();
    escribir(&otro, "POSTERIOR.md", "despues\n");
    f.crudo(&otro, &["add", "POSTERIOR.md"]);
    f.crudo(&otro, &["commit", "-q", "-m", "posterior"]);
    f.crudo(&otro, &["push", "-q", "origin", "develop"]);
    f.crudo(&repo, &["fetch", "-q", "origin"]);
    let punta = f
        .crudo(&repo, &["rev-parse", "refs/remotes/origin/develop"])
        .trim()
        .to_owned();
    assert_eq!(
        f.crudo(&repo, &["rev-parse", "refs/heads/develop"]).trim(),
        m["sha"].as_str().unwrap()
    );

    let revert = deshacer_publica(&f, &repo, &m);
    let b = bare(&f);
    // El revert de referencia, con `git revert` en el otro clon.
    f.crudo(&otro, &["switch", "-q", "-c", "x", "origin/develop"]);
    f.crudo(&otro, &["revert", "-m", "1", "--no-commit", &merge]);
    let esperado = f.crudo(&otro, &["write-tree"]);
    assert_eq!(
        f.crudo(&b, &["rev-parse", &format!("{revert}^{{tree}}")]),
        esperado
    );
    assert_eq!(
        f.crudo(&b, &["rev-parse", &format!("{revert}^@")]).trim(),
        punta
    );
    for ruta in [
        "tareas/ROADMAP.md",
        ".taskcode/config.yml",
        "POSTERIOR.md",
        "TEMA.md",
    ] {
        f.crudo(&b, &["cat-file", "-e", &format!("{revert}:{ruta}")]);
    }
    assert!(
        f.crudo(&b, &["ls-tree", "--name-only", &revert])
            .lines()
            .all(|l| l != "MALVADO.md")
    );
    assert!(
        f.crudo(&b, &["log", "-1", "--format=%B", &revert])
            .lines()
            .any(|l| l == format!("Deshace: {merge}"))
    );

    // La rama de estado, congelada.
    let estado = m["estado"].as_str().unwrap();
    let congelada = f
        .crudo(&b, &["rev-parse", "refs/heads/taskcodetwo/tareas"])
        .trim()
        .to_owned();
    assert_eq!(
        f.crudo(&b, &["rev-parse", &format!("{congelada}^@")])
            .trim(),
        estado
    );
    assert_eq!(
        f.crudo(&b, &["rev-parse", &format!("{congelada}^{{tree}}")]),
        f.crudo(&b, &["rev-parse", &format!("{estado}^{{tree}}")])
    );
    assert!(
        f.crudo(&b, &["log", "-1", "--format=%B", &congelada])
            .lines()
            .any(|l| l == format!("Congelada-por: {revert}"))
    );
    assert_eq!(
        f.crudo(&repo, &["rev-parse", "refs/heads/taskcodetwo/tareas"])
            .trim(),
        congelada
    );

    // IMP-2 de la revision de TASK-200b: un `--plan` despues no intenta
    // publicar la punta vieja de estado del marcador, que `origin` ya
    // contiene: `sin-cambios motivo=terminada` sin tocar el bare.
    let refs_bare = f.crudo(&b, &["for-each-ref"]);
    let config = f.raiz.join("config-2.yml");
    let (c, out, err) = correr(
        &repo,
        f.entorno(),
        &[
            "actualizar",
            "--plan",
            m["plan"].as_str().unwrap(),
            "--config",
            config.to_str().unwrap(),
        ],
    );
    assert_eq!(c, Some(0), "{out}{err}");
    assert_eq!(out, "actualizar sin-cambios motivo=terminada\n", "{err}");
    assert_eq!(f.crudo(&b, &["for-each-ref"]), refs_bare);
}

/// H-3 de TASK-200a: con un merge `--no-ff` de la migracion solo en el
/// `develop` local (en `origin/develop` esta con squash), `--deshacer` lo
/// localiza en la rama local y el revert va sobre su punta.
#[test]
fn deshacer_revierte_sobre_el_develop_local() {
    let (f, repo, otro, m) = deshacer_montado("actualizar-deshacer-local");
    f.crudo(
        &otro,
        &["merge", "-q", "--squash", "origin/actualizar/formato-2"],
    );
    f.crudo(&otro, &["commit", "-q", "-m", "migracion con squash"]);
    f.crudo(&otro, &["push", "-q", "origin", "develop"]);
    f.crudo(
        &otro,
        &[
            "switch",
            "-q",
            "-c",
            "con-merge",
            m["sha"].as_str().unwrap(),
        ],
    );
    merge_no_ff(&f, &otro, "origin/actualizar/formato-2");
    merge_no_ff(&f, &otro, "tema");
    f.crudo(&otro, &["push", "-q", "origin", "con-merge"]);
    f.crudo(&repo, &["fetch", "-q", "origin"]);
    f.crudo(&repo, &["branch", "-f", "develop", "origin/con-merge"]);
    let local = f
        .crudo(&repo, &["rev-parse", "refs/heads/develop"])
        .trim()
        .to_owned();
    let revert = deshacer_publica(&f, &repo, &m);
    assert_eq!(
        f.crudo(&bare(&f), &["rev-parse", &format!("{revert}^@")])
            .trim(),
        local
    );
}

/// Otro clon del bare con un commit en `taskcodetwo/tareas` (un fichero
/// `AJENO.md`) empujado al bare y el merge `--no-ff` de la migracion en
/// `develop`; el clon hace `fetch`. Devuelve la punta remota de estado.
fn estado_remoto_por_delante(f: &Fixture, repo: &Path, otro: &Path) -> String {
    merge_no_ff(f, otro, "origin/actualizar/formato-2");
    f.crudo(otro, &["push", "-q", "origin", "develop"]);
    f.crudo(
        otro,
        &["switch", "-q", "-c", "estado", "origin/taskcodetwo/tareas"],
    );
    escribir(otro, "AJENO.md", "otro\n");
    f.crudo(otro, &["add", "AJENO.md"]);
    f.crudo(otro, &["commit", "-q", "-m", "ajeno"]);
    f.crudo(otro, &["push", "-q", "origin", "estado:taskcodetwo/tareas"]);
    f.crudo(repo, &["fetch", "-q", "origin"]);
    f.crudo(otro, &["rev-parse", "HEAD"]).trim().to_owned()
}

/// IMP-1 de la revision de TASK-200b: otro clon empujo un commit a
/// `taskcodetwo/tareas` y el clon lo trajo con `fetch`: `--deshacer`
/// congela sobre esa punta remota (padre de la congelada, mismo arbol) y
/// publica las dos ramas sin forzar (7).
#[test]
fn deshacer_con_el_estado_remoto_por_delante_congela_sobre_el() {
    let (f, repo, otro, m) = deshacer_montado("actualizar-deshacer-por-delante");
    let remota = estado_remoto_por_delante(&f, &repo, &otro);
    deshacer_publica(&f, &repo, &m);
    let b = bare(&f);
    let congelada = f
        .crudo(&b, &["rev-parse", "refs/heads/taskcodetwo/tareas"])
        .trim()
        .to_owned();
    assert_eq!(
        f.crudo(&b, &["rev-parse", &format!("{congelada}^@")])
            .trim(),
        remota
    );
    assert_eq!(
        f.crudo(&b, &["rev-parse", &format!("{congelada}^{{tree}}")]),
        f.crudo(&b, &["rev-parse", &format!("{remota}^{{tree}}")])
    );
}

/// IMP-1 de la revision de TASK-200b: con la rama de estado local y la
/// remota divergentes de verdad (un commit en cada una), `rechazada
/// motivo=estado-diverge rama=taskcodetwo/tareas` (3) antes de escribir
/// ninguna ref, pidiendo integrar `origin/taskcodetwo/tareas` y repetir
/// `--deshacer`, sin proponer borrar nada.
#[test]
fn deshacer_con_el_estado_divergente_no_toca_nada() {
    let (f, repo, otro, _m) = deshacer_montado("actualizar-deshacer-diverge");
    estado_remoto_por_delante(&f, &repo, &otro);
    let tareas = repo.join("tareas");
    escribir(&tareas, "LOCAL.md", "local\n");
    f.crudo(&tareas, &["add", "LOCAL.md"]);
    f.crudo(&tareas, &["commit", "-q", "-m", "local"]);
    let (out, err) = deshacer_sin_tocar(&f, &repo);
    assert_eq!(
        out, "actualizar rechazada motivo=estado-diverge rama=taskcodetwo/tareas\n",
        "{err}"
    );
    assert!(err.contains("Integra origin/taskcodetwo/tareas"), "{err}");
    assert!(err.contains("repite --deshacer"), "{err}");
    assert!(!propone_borrar(&err), "{err}");
}

/// IMP-3 de la revision de TASK-200b: tras un `--deshacer` publicado, otro
/// clon reescribe `taskcodetwo/tareas` en el bare con un commit que no
/// contiene la congelada y el clon no hace `fetch`. Un segundo
/// `--deshacer` no se fia de `origin/taskcodetwo/tareas` (que aun dice la
/// congelada): sale `rechazada motivo=no-fast-forward` (3), no
/// «publicadas», y el bare sigue con el commit ajeno.
#[test]
fn deshacer_con_el_estado_reescrito_sin_fetch_no_dice_publicadas() {
    let (f, repo, otro, m) = deshacer_montado("actualizar-deshacer-reescrito");
    merge_no_ff(&f, &otro, "origin/actualizar/formato-2");
    f.crudo(&otro, &["push", "-q", "origin", "develop"]);
    f.crudo(&repo, &["fetch", "-q", "origin"]);
    deshacer_publica(&f, &repo, &m);
    let b = bare(&f);
    let estado = m["estado"].as_str().unwrap();
    let ajeno = f
        .crudo(
            &b,
            &[
                "commit-tree",
                &format!("{estado}^{{tree}}"),
                "-p",
                estado,
                "-m",
                "ajeno",
            ],
        )
        .trim()
        .to_owned();
    f.crudo(&b, &["update-ref", "refs/heads/taskcodetwo/tareas", &ajeno]);
    let (c, out, err) = correr(&repo, f.entorno(), &["actualizar", "--deshacer"]);
    assert_eq!(c, Some(3), "{out}{err}");
    assert_eq!(
        out, "actualizar rechazada motivo=no-fast-forward rama=taskcodetwo/tareas\n",
        "{err}"
    );
    assert!(!err.contains("publicadas"), "{err}");
    assert!(!propone_borrar(&err), "{err}");
    assert_eq!(
        f.crudo(&b, &["rev-parse", "refs/heads/taskcodetwo/tareas"])
            .trim(),
        ajeno
    );
}

/// El `legado:` que la migracion escribe en las dos tareas de
/// [`repo_aplicable`] (en `04-terminadas` con `estado: planificada` y el
/// resto en el defecto), escrito a mano: no sale de `legado::FILAS`.
const LEGADO_MIGRADO: &str =
    "legado:\n  estado: planificada\n  ultimo_commit_revisado: null\n  revision_codex: false\n";

/// Lo que deja la recuperacion en TASK-002, que ya tenia `revision_codex`
/// con otro valor: ese se queda y las otras dos van detras.
const LEGADO_FUSIONADO: &str =
    "legado:\n  revision_codex: true\n  estado: planificada\n  ultimo_commit_revisado: null\n";

/// Un proyecto migrado como Topoplanet (TASK-212d), en pequeno: el verde
/// publicado de [`repo_aplicable`], `develop` en el bare y, despues, en la
/// rama de estado publicada, TASK-001 sin `legado:` y con otro titulo y otro
/// cuerpo, y TASK-002 con solo `legado: {revision_codex: true}`. Devuelve la
/// fixture, el clon, la base de la migracion, la punta de estado publicada y
/// el `tarea.md` de TASK-001 que se espera tras recuperar (el cambiado, con
/// su legado de la migracion).
fn sin_legado_publicado(nombre: &str) -> (Fixture, PathBuf, String, String, String) {
    let f = Fixture::nueva(nombre);
    let (repo, ruta, h) = repo_aplicable(&f);
    let base = oid(&f, &repo, "HEAD");
    let (c, out, err) = correr(
        &repo,
        f.entorno(),
        &["actualizar", "--plan", &h, "--config", &ruta],
    );
    publicada(&f, &repo, &h, CLAVES_VERDE, (c, &out, &err));
    f.crudo(&repo, &["push", "-q", "origin", "develop"]);
    let wt = repo.join("tareas");
    let leer = |t: &str| std::fs::read_to_string(wt.join(t)).unwrap();
    let (uno, dos) = (leer("TASK-001/tarea.md"), leer("TASK-002/tarea.md"));
    for md in [&uno, &dos] {
        assert_eq!(md.matches(LEGADO_MIGRADO).count(), 1, "{md}");
    }
    let esperado = uno
        .replacen("titulo: \"\u{d1}a a\u{f1}o\"", "titulo: \"Otro\"", 1)
        .replacen("\nUno.\n", "\nUno, cambiado despues.\n", 1);
    assert_eq!(esperado.matches("Otro").count(), 1, "{esperado}");
    assert!(esperado.contains("cambiado despues"), "{esperado}");
    escribir(
        &wt,
        "TASK-001/tarea.md",
        &esperado.replacen(LEGADO_MIGRADO, "", 1),
    );
    escribir(
        &wt,
        "TASK-002/tarea.md",
        &dos.replacen(LEGADO_MIGRADO, "legado:\n  revision_codex: true\n", 1),
    );
    f.crudo(&wt, &["commit", "-q", "-am", "sin legado"]);
    f.crudo(&wt, &["push", "-q", "origin", "taskcodetwo/tareas"]);
    f.crudo(&repo, &["fetch", "-q", "origin"]);
    let punta = oid(&f, &repo, "taskcodetwo/tareas");
    (f, repo, base, punta, esperado)
}

/// `actualizar` con `args` en `repo`: codigo, stdout y stderr.
fn actualizar(f: &Fixture, repo: &Path, args: &[&str]) -> (Option<i32>, String, String) {
    let mut v = vec!["actualizar"];
    v.extend_from_slice(args);
    correr(repo, f.entorno(), &v)
}

/// El `plan=` de la linea final de `out`.
fn plan_de(out: &str) -> String {
    out.rsplit("plan=")
        .next()
        .map(str::trim)
        .filter(|h| h.len() == 64)
        .unwrap_or_else(|| panic!("sin plan en {out}"))
        .to_owned()
}

/// C1 de TASK-212d: en un proyecto ya migrado, `--simular --desde` lista
/// cada tarea con las claves que le faltan y `--plan <hash> --desde` las
/// anade bajo `legado:` en un commit de `taskcodetwo/tareas` cuyo padre es
/// la punta simulada (sin forzar), que solo toca los `tarea.md` de la lista
/// escrita a mano (ni `ROADMAP.md`) y deja cada tarea igual salvo
/// `legado:`: el titulo y el cuerpo cambiados despues de migrar se quedan,
/// y la clave que ya estaba con otro valor no se pisa. Una pendiente de
/// otra orden no entra en su commit ni se toca. Repetirlo da 0 claves y no
/// escribe.
#[test]
fn recuperar_anade_solo_las_claves_que_faltan() {
    let (f, repo, base, punta, uno) = sin_legado_publicado("actualizar-recuperar");
    let b = bare(&f);
    let pendiente = "refs/taskcodetwo/pendientes/000001";
    f.crudo(&repo, &["update-ref", pendiente, "develop"]);
    let refs_bare = f.crudo(&b, &["for-each-ref"]);

    let (c, out, err) = actualizar(&f, &repo, &["--simular", "--desde", &base]);
    assert_eq!(c, Some(0), "{out}{err}");
    assert_eq!(f.crudo(&b, &["for-each-ref"]), refs_bare, "{out}");
    let lineas: Vec<&str> = out.lines().collect();
    assert_eq!(lineas.len(), 3, "{out}");
    assert!(
        lineas[0].starts_with("accion ruta=TASK-001/tarea.md clase=legado-tarea dueno=taskcode-0.16 decision=anadir claves=estado,ultimo_commit_revisado,revision_codex hash="),
        "{out}"
    );
    assert!(
        lineas[1].starts_with("accion ruta=TASK-002/tarea.md clase=legado-tarea dueno=taskcode-0.16 decision=anadir claves=estado,ultimo_commit_revisado hash="),
        "{out}"
    );
    assert!(
        lineas[2].starts_with(&format!(
            "actualizar ok recuperacion=si desde={base} estado={punta} recuperadas=2 claves-anadidas=5 ausentes=0 simulado=si plan="
        )),
        "{out}"
    );
    let h = plan_de(&out);

    let (c, out, err) = actualizar(&f, &repo, &["--plan", &h, "--desde", &base]);
    assert_eq!(c, Some(0), "{out}{err}");
    let nueva = f
        .crudo(&b, &["rev-parse", "refs/heads/taskcodetwo/tareas"])
        .trim()
        .to_owned();
    assert!(
        out.ends_with(&format!(
            "actualizar ok recuperacion=si commit={} intentos=1 tareas=al-dia desde={base} recuperadas=2 claves-anadidas=5 plan={h}\n",
            &nueva[..12]
        )),
        "{out}{err}"
    );
    assert_eq!(
        f.crudo(&b, &["rev-parse", &format!("{nueva}^@")]).trim(),
        punta
    );
    assert_eq!(
        f.crudo(
            &b,
            &["diff-tree", "-r", "--name-only", "--no-commit-id", &nueva]
        ),
        "TASK-001/tarea.md\nTASK-002/tarea.md\n"
    );
    let en = |t: &str| f.crudo(&b, &["cat-file", "blob", &format!("{nueva}:{t}")]);
    assert_eq!(en("TASK-001/tarea.md"), uno);
    let dos_antes = f.crudo(
        &b,
        &["cat-file", "blob", &format!("{punta}:TASK-002/tarea.md")],
    );
    assert_eq!(
        en("TASK-002/tarea.md"),
        dos_antes.replacen("legado:\n  revision_codex: true\n", LEGADO_FUSIONADO, 1)
    );
    // La pendiente sigue donde estaba: ni publicada ni rechazada.
    assert_eq!(
        f.crudo(
            &repo,
            &["for-each-ref", "--format=%(refname)", "refs/taskcodetwo/"]
        ),
        format!("{pendiente}\n")
    );

    // Repetirlo: 0 claves, sin lineas y sin escribir.
    let (c, out, err) = actualizar(&f, &repo, &["--simular", "--desde", &base]);
    assert_eq!(c, Some(0), "{out}{err}");
    assert!(
        out.starts_with(&format!(
            "actualizar sin-cambios recuperacion=si desde={base} estado={nueva} recuperadas=0 claves-anadidas=0 ausentes=0 simulado=si plan="
        )),
        "{out}"
    );
    assert_eq!(out.lines().count(), 1, "{out}");
    let h = plan_de(&out);
    let refs_bare = f.crudo(&b, &["for-each-ref"]);
    let (c, out, err) = actualizar(&f, &repo, &["--plan", &h, "--desde", &base]);
    assert_eq!(c, Some(0), "{out}{err}");
    assert!(
        out.starts_with("actualizar sin-cambios recuperacion=si"),
        "{out}"
    );
    assert_eq!(f.crudo(&b, &["for-each-ref"]), refs_bare);
}

/// C1 de TASK-212d (aborto estricto, decision de Carlos): otro clon empuja
/// a `taskcodetwo/tareas` entre `--simular` y `--plan`. `--plan` sale
/// `rechazada motivo=ref-cambiada` sin reintentar ni escribir: el bare se
/// queda en el commit del otro clon y la rama local de estado no se mueve.
/// Repetido (ya con la punta nueva traida), `plan-distinto`.
#[test]
fn recuperar_con_la_ref_movida_aborta() {
    let (f, repo, base, punta, _) = sin_legado_publicado("actualizar-recuperar-ref-movida");
    let (_, out, _) = actualizar(&f, &repo, &["--simular", "--desde", &base]);
    let h = plan_de(&out);
    let otro = f.otro_clon(&bare(&f), "otro");
    f.crudo(
        &otro,
        &["switch", "-q", "-c", "estado", "origin/taskcodetwo/tareas"],
    );
    escribir(&otro, "AJENO.md", "otro\n");
    f.crudo(&otro, &["add", "AJENO.md"]);
    f.crudo(&otro, &["commit", "-q", "-m", "ajeno"]);
    f.crudo(
        &otro,
        &["push", "-q", "origin", "estado:taskcodetwo/tareas"],
    );
    let ajeno = oid(&f, &otro, "HEAD");

    let (c, out, err) = actualizar(&f, &repo, &["--plan", &h, "--desde", &base]);
    assert_eq!(c, Some(3), "{out}{err}");
    assert_eq!(
        out,
        format!(
            "actualizar rechazada recuperacion=si motivo=ref-cambiada esperada={} leida={} desde={base}\n",
            &punta[..12],
            &ajeno[..12]
        ),
        "{err}"
    );
    assert!(err.contains("no se ha escrito nada"), "{err}");
    assert_eq!(oid(&f, &bare(&f), "refs/heads/taskcodetwo/tareas"), ajeno);
    assert_eq!(oid(&f, &repo, "refs/heads/taskcodetwo/tareas"), punta);

    let (c, out, err) = actualizar(&f, &repo, &["--plan", &h, "--desde", &base]);
    assert_eq!(c, Some(3), "{out}{err}");
    assert!(
        out.starts_with("actualizar rechazada motivo=plan-distinto"),
        "{out}"
    );
    assert_eq!(oid(&f, &bare(&f), "refs/heads/taskcodetwo/tareas"), ajeno);
}

/// `actualizar` con `args` en `repo`, que sale `rechazada` (3) con `motivo`
/// sin `claves-anadidas=` y sin escribir nada: ni un byte (con `.git`) ni
/// una ref en el clon ni en el bare (C2 de TASK-212d).
fn recuperar_sin_escribir(f: &Fixture, repo: &Path, args: &[&str], motivo: &str) {
    let antes = instantanea(repo);
    let refs = (
        f.crudo(repo, &["for-each-ref"]),
        f.crudo(&bare(f), &["for-each-ref"]),
    );
    let (c, out, err) = actualizar(f, repo, args);
    assert_eq!(c, Some(3), "{args:?}: {out}{err}");
    assert!(
        out.starts_with(&format!("actualizar rechazada motivo={motivo}")),
        "{args:?}: {out}"
    );
    assert!(!out.contains("claves-anadidas="), "{out}");
    assert_eq!(instantanea(repo), antes, "{args:?} ha escrito: {out}{err}");
    assert_eq!(
        (
            f.crudo(repo, &["for-each-ref"]),
            f.crudo(&bare(f), &["for-each-ref"])
        ),
        refs
    );
}

/// C2 de TASK-212d: con una base equivocada, `--simular --desde` y `--plan
/// --desde` se paran con motivo antes de leer la rama de estado y sin
/// escribir nada: sin tareas de la 0.16 (`sin-origen`), con tareas pero sin
/// ser la base de la migracion (`sin-migracion`) o sin ser un commit
/// (`desde`). Decision de Carlos: la base vale por el trailer
/// `Migrado-desde` o por ser el padre del commit de la rama de formato 2;
/// con la rama de estado reescrita sin el trailer, la base sigue valiendo
/// por lo segundo y la de antes no.
#[test]
fn recuperar_con_base_equivocada_se_para() {
    let (f, repo, base, _, _) = sin_legado_publicado("actualizar-recuperar-base");
    let anterior = oid(&f, &repo, &format!("{base}^"));
    let cero = "0".repeat(64);
    for (desde, motivo) in [
        ("actualizar/formato-2", "sin-origen"),
        (anterior.as_str(), "sin-migracion"),
        ("no-existe", "desde"),
    ] {
        for args in [
            vec!["--simular", "--desde", desde],
            vec!["--plan", cero.as_str(), "--desde", desde],
        ] {
            recuperar_sin_escribir(&f, &repo, &args, motivo);
        }
    }

    // La rama de estado reescrita: un solo commit con el mismo arbol, sin
    // el trailer de la migracion en su historia.
    let wt = repo.join("tareas");
    let sola = f
        .crudo(
            &wt,
            &["commit-tree", "HEAD^{tree}", "-m", "estado reescrito"],
        )
        .trim()
        .to_owned();
    f.crudo(&wt, &["reset", "-q", "--hard", &sola]);
    f.crudo(&wt, &["push", "-q", "-f", "origin", "taskcodetwo/tareas"]);
    f.crudo(&repo, &["fetch", "-q", "origin"]);
    let (c, out, err) = actualizar(&f, &repo, &["--simular", "--desde", &base]);
    assert_eq!(c, Some(0), "{out}{err}");
    assert!(
        out.ends_with(&format!(
            " estado={sola} recuperadas=2 claves-anadidas=5 ausentes=0 simulado=si plan={}\n",
            plan_de(&out)
        )),
        "{out}"
    );
    recuperar_sin_escribir(
        &f,
        &repo,
        &["--simular", "--desde", &anterior],
        "sin-migracion",
    );
}

/// Un proyecto migrado cuya migracion no escribio `legado:` (como
/// Topoplanet antes de TASK-212b), en pequeno: el verde publicado de
/// [`repo_aplicable`] con su commit de formato 2 rehecho sin el
/// [`LEGADO_MIGRADO`] de las dos tareas (mismo asunto y mismo padre) y
/// publicado. Devuelve la fixture, el clon, la base, ese commit (la
/// migracion que lee `--informe`) y el `tarea.md` de TASK-001 con su
/// legado, para rehacerlo a mano.
fn migrado_sin_legado(nombre: &str) -> (Fixture, PathBuf, String, String, String) {
    let f = Fixture::nueva(nombre);
    let (repo, ruta, h) = repo_aplicable(&f);
    let base = oid(&f, &repo, "HEAD");
    let (c, out, err) = correr(
        &repo,
        f.entorno(),
        &["actualizar", "--plan", &h, "--config", &ruta],
    );
    publicada(&f, &repo, &h, CLAVES_VERDE, (c, &out, &err));
    f.crudo(&repo, &["push", "-q", "origin", "develop"]);
    let wt = repo.join("tareas");
    let uno = std::fs::read_to_string(wt.join("TASK-001/tarea.md")).unwrap();
    for t in ["TASK-001/tarea.md", "TASK-002/tarea.md"] {
        let md = std::fs::read_to_string(wt.join(t)).unwrap();
        assert_eq!(md.matches(LEGADO_MIGRADO).count(), 1, "{md}");
        escribir(&wt, t, &md.replacen(LEGADO_MIGRADO, "", 1));
    }
    f.crudo(&wt, &["commit", "-q", "--amend", "-a", "--no-edit"]);
    f.crudo(&wt, &["push", "-q", "-f", "origin", "taskcodetwo/tareas"]);
    f.crudo(&repo, &["fetch", "-q", "origin"]);
    let m = oid(&f, &repo, "taskcodetwo/tareas");
    (f, repo, base, m, uno)
}

/// Lo que pierde [`migrado_sin_legado`] sin recuperar, escrito a mano: las
/// tres claves de legado de cada tarea, en el orden del origen.
const SIN_LEGADO_PERDIDOS: &str = " perdidos=6 perdido=TASK-001#estado,TASK-001#ultimo_commit_revisado,TASK-001#revision_codex,TASK-002#estado,TASK-002#ultimo_commit_revisado,TASK-002#revision_codex\n";

/// La recuperacion de `base` en `repo`: `--simular --desde` y `--plan
/// --desde` con su hash, en verde.
fn recuperar(f: &Fixture, repo: &Path, base: &str) {
    let (c, out, err) = actualizar(f, repo, &["--simular", "--desde", base]);
    assert_eq!(c, Some(0), "{out}{err}");
    let h = plan_de(&out);
    let (c, out, err) = actualizar(f, repo, &["--plan", &h, "--desde", base]);
    assert_eq!(c, Some(0), "{out}{err}");
    assert!(
        out.lines()
            .last()
            .is_some_and(|l| l.starts_with("actualizar ok recuperacion=si commit=")),
        "{out}"
    );
}

/// C1 de TASK-216: tras migrar sin legado, `--informe` da las seis claves
/// perdidas con `recuperaciones=0`; los commits que anaden ese legado a
/// mano con una anotacion que no es la de la recuperacion de la base
/// entera (abreviada, de otra base, o no la ultima `Operacion:`) no
/// cuentan (decision 1 de Carlos); y tras `--simular --desde` y `--plan
/// --desde`, `perdidos=0` con `recuperaciones=1` y la migracion de siempre.
#[test]
fn informe_cuenta_las_recuperaciones() {
    let (f, repo, base, m, _) = migrado_sin_legado("actualizar-informe-recuperado");
    let (c, out, err) = informe_sin_escribir(&f, &repo, &base, &[]);
    assert_eq!(c, Some(3), "{out}{err}");
    assert!(
        out.contains(&format!(" migracion={m} recuperaciones=0 tareas=2 ")),
        "{out}"
    );
    assert!(out.ends_with(SIN_LEGADO_PERDIDOS), "{out}");

    let wt = repo.join("tareas");
    let otra = oid(&f, &repo, &format!("{base}^"));
    for anotacion in [
        format!("recuperar-legado|{}|x", &base[..12]),
        format!("recuperar-legado|{otra}|x"),
        format!("recuperar-legado|{base}|x\nOperacion: anotar|TASK-001"),
    ] {
        f.crudo(&wt, &["reset", "-q", "--hard", &m]);
        for t in ["TASK-001/tarea.md", "TASK-002/tarea.md"] {
            let md = std::fs::read_to_string(wt.join(t)).unwrap();
            let con = md.replacen(
                "dependencias: []\n",
                &format!("dependencias: []\n{LEGADO_MIGRADO}"),
                1,
            );
            assert_ne!(con, md, "{t}");
            escribir(&wt, t, &con);
        }
        let mensaje = format!("estado: recuperar-legado\n\nOperacion: {anotacion}\n");
        f.crudo(&wt, &["commit", "-q", "-a", "-m", &mensaje]);
        let (c, out, err) = informe_sin_escribir(&f, &repo, &base, &[]);
        assert_eq!(c, Some(3), "{anotacion}: {out}{err}");
        assert!(out.contains(" recuperaciones=0 "), "{anotacion}: {out}");
        assert!(out.ends_with(SIN_LEGADO_PERDIDOS), "{anotacion}: {out}");
    }
    f.crudo(&wt, &["reset", "-q", "--hard", &m]);

    recuperar(&f, &repo, &base);
    // La migracion sigue siendo `m`; los 3 ficheros, a mano:
    // `tareas/notas.md`, `tareas/ROADMAP.md` y `.taskcode/config.yml`.
    let (c, out, err) = informe_sin_escribir(&f, &repo, &base, &[]);
    assert_eq!(
        (c, out.as_str()),
        (
            Some(0),
            format!(
                "actualizar ok informe=si desde={base} migracion={m} recuperaciones=1 tareas=2 campos=44 config=4 ficheros=3 locales=5 cambiados=0 perdidos=0\n"
            )
            .as_str()
        ),
        "{err}"
    );
}

/// C1 de TASK-216, decision 2 de Carlos: una clave de legado puesta a mano
/// antes de la recuperacion no la anade la recuperacion y sigue perdida en
/// el informe; las que si anadio, no.
#[test]
fn informe_no_cuenta_lo_puesto_a_mano() {
    let (f, repo, base, _, uno) = migrado_sin_legado("actualizar-informe-a-mano");
    let wt = repo.join("tareas");
    let md = std::fs::read_to_string(wt.join("TASK-001/tarea.md")).unwrap();
    let a_mano = uno.replacen(LEGADO_MIGRADO, "legado:\n  estado: planificada\n", 1);
    assert_ne!(a_mano, uno);
    assert_ne!(a_mano, md);
    escribir(&wt, "TASK-001/tarea.md", &a_mano);
    f.crudo(&wt, &["commit", "-q", "-am", "legado a mano"]);
    f.crudo(&wt, &["push", "-q", "origin", "taskcodetwo/tareas"]);
    f.crudo(&repo, &["fetch", "-q", "origin"]);

    recuperar(&f, &repo, &base);
    let (c, out, err) = informe_sin_escribir(&f, &repo, &base, &[]);
    assert_eq!(c, Some(3), "{out}{err}");
    assert!(out.contains(" recuperaciones=1 "), "{out}");
    assert!(
        out.ends_with(" perdidos=1 perdido=TASK-001#estado\n"),
        "{out}"
    );
}

// --- TASK-292: `actualizar --plan <hash> --confirmar so` ---

use comun::presencia::{
    Fijo, Registro, TOKEN_AGENTE, TOKEN_PERSONA, Tokens, concedida, no_conceden, resolver,
};
use tc2::presencia::{Confirmacion, Veredicto};

/// `actualizar <args> --confirmar so` en `repo` con `conf` (la biblioteca):
/// codigo, stdout y stderr.
fn actualizar_confirmado(
    f: &Fixture,
    repo: &Path,
    args: &[&str],
    conf: &Confirmacion<'_>,
) -> (u8, String, String) {
    let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
    let s =
        tc2::migrar::orden_confirmada(&args, &f.git(), repo, (false, tc2::i18n::Idioma::Es), conf);
    (s.codigo, s.stdout, s.stderr)
}

/// [`repo_aplicable`] con `personas.yml` en `origin/develop` (D7): el repo,
/// la ruta de `--config` y el hash simulado con ella.
fn repo_confirmable(f: &Fixture) -> (PathBuf, String, String) {
    let (repo, ruta, _) = repo_aplicable(f);
    f.personas_en_base(&repo);
    let h = hash_simulado(f, &repo, &["--config", &ruta]);
    (repo, ruta, h)
}

/// Lo que `--plan` no debe tocar: los ficheros (con `.git`, sin el cerrojo
/// del clon), las refs del clon y las del bare.
fn sin_tocar(f: &Fixture, repo: &Path) -> (BTreeMap<PathBuf, Vec<u8>>, String, String) {
    (
        instantanea_sin_cerrojo(repo),
        f.crudo(repo, &["for-each-ref"]),
        f.crudo(&bare(f), &["for-each-ref"]),
    )
}

/// Criterio 1 de TASK-292: con cada veredicto que no concede, `actualizar
/// --plan --confirmar so` sale `actualizar rechazada motivo=<m>` sin escribir
/// ni publicar, con un solo desafio `confirmar actualizar repo <hash>` y sin
/// token ni resolver; con el token del agente, `motivo=identidad
/// rol=persona`.
#[test]
fn t292_actualizar_sin_firma_no_escribe() {
    let f = Fixture::nueva("actualizar-292-sin-firma");
    let (repo, ruta, h) = repo_confirmable(&f);
    let antes = sin_tocar(&f, &repo);
    let usuario = f.carpeta_usuario();
    let args = ["--plan", h.as_str(), "--config", ruta.as_str()];
    let mut casos = no_conceden();
    casos.push((concedida(), "identidad rol=persona"));
    for (v, motivo) in casos {
        let r = Registro::default();
        let confirmador = Fijo::nuevo(v.clone(), &r);
        let fuente = Tokens::de(&[TOKEN_AGENTE], &r);
        let resolver = resolver(&r, comun::remoto::cuenta(1001, "ana"));
        let conf = Confirmacion {
            confirmador: &confirmador,
            fuente: &fuente,
            resolver: &resolver,
            carpeta_usuario: Some(&usuario),
        };
        let (c, out, err) = actualizar_confirmado(&f, &repo, &args, &conf);
        assert_eq!(c, 3, "{v:?}: {out}{err}");
        assert_eq!(
            out,
            format!("actualizar rechazada motivo={motivo}\n"),
            "{v:?}"
        );
        assert_eq!(sin_tocar(&f, &repo), antes, "{v:?}");
        assert_eq!(
            r.cuantas(&format!("confirmar actualizar repo {h}")),
            1,
            "{v:?}"
        );
        let esperadas = if matches!(v, Veredicto::Concedida(_)) {
            3
        } else {
            1
        };
        assert_eq!(r.lineas().len(), esperadas, "{v:?}: {:?}", r.lineas());
    }
}

/// Criterio 3 de TASK-292: si el plan cambia entre `--simular` y la orden
/// confirmada, `plan-distinto` antes del gesto (ni desafio ni token) y sin
/// escribir; una precondicion sale igual, con la linea de su causa delante.
/// Control positivo: con el hash de ahora se llega al gesto (criterio 2:
/// `confirmar actualizar repo <hash>`).
#[test]
fn t292_plan_cambiado_tras_simular_no_pide_el_gesto() {
    let f = Fixture::nueva("actualizar-292-cambiado");
    let (repo, ruta, h) = repo_confirmable(&f);
    let log = repo.join(".git/taskcode").join(LOG_GITFLOW);
    let mut bytes = std::fs::read(&log).unwrap();
    bytes.extend_from_slice(b"finish TASK-001\n");
    std::fs::write(&log, bytes).unwrap();
    let antes = sin_tocar(&f, &repo);
    let usuario = f.carpeta_usuario();
    let r = Registro::default();
    let confirmador = Fijo::nuevo(Veredicto::Denegada, &r);
    let fuente = Tokens::de(&[TOKEN_PERSONA], &r);
    let resolver = resolver(&r, comun::remoto::cuenta(1001, "ana"));
    let conf = Confirmacion {
        confirmador: &confirmador,
        fuente: &fuente,
        resolver: &resolver,
        carpeta_usuario: Some(&usuario),
    };
    let (c, out, err) = actualizar_confirmado(&f, &repo, &["--plan", &h, "--config", &ruta], &conf);
    assert_eq!(c, 3, "{out}{err}");
    assert!(
        out.starts_with("actualizar rechazada motivo=plan-distinto plan=")
            && out.ends_with(&format!(" esperado={h}\n")),
        "{out}"
    );
    assert!(r.lineas().is_empty(), "ni gesto ni token: {:?}", r.lineas());
    assert_eq!(sin_tocar(&f, &repo), antes);

    escribir(&repo, "nuevo.txt", "x");
    let sucio = hash_simulado(&f, &repo, &["--config", &ruta]);
    let (c, out, _) =
        actualizar_confirmado(&f, &repo, &["--plan", &sucio, "--config", &ruta], &conf);
    assert_eq!(c, 3, "{out}");
    assert!(
        out.starts_with(
            "accion ruta=. clase=precondicion dueno=taskcode-0.16 decision=bloquea motivo=arbol-sucio ficheros=1\n"
        ),
        "{out}"
    );
    assert!(
        out.contains("actualizar rechazada motivo=precondicion plan="),
        "{out}"
    );
    assert!(r.lineas().is_empty(), "ni gesto ni token: {:?}", r.lineas());
    std::fs::remove_file(repo.join("nuevo.txt")).unwrap();

    let ahora = hash_simulado(&f, &repo, &["--config", &ruta]);
    let (c, out, _) =
        actualizar_confirmado(&f, &repo, &["--plan", &ahora, "--config", &ruta], &conf);
    assert_eq!(
        (c, out.as_str()),
        (3, "actualizar rechazada motivo=confirmacion\n")
    );
    assert_eq!(r.lineas(), [format!("confirmar actualizar repo {ahora}")]);
    assert_eq!(sin_tocar(&f, &repo), antes);
}

/// Criterio 3 de TASK-292 (D4): si el plan cambia durante el gesto (una
/// linea mas en un log de `.git/taskcode/`), tras el gesto se replanifica y
/// sale `plan-distinto` sin escribir ni publicar.
#[test]
fn t292_actualizar_cambiado_durante_el_gesto_no_escribe() {
    let f = Fixture::nueva("actualizar-292-durante");
    let (repo, ruta, h) = repo_confirmable(&f);
    let refs = f.crudo(&repo, &["for-each-ref"]);
    let usuario = f.carpeta_usuario();
    let r = Registro::default();
    let log = repo.join(".git/taskcode").join(LOG_GITFLOW);
    let confirmador = Fijo {
        veredicto: concedida(),
        registro: &r,
        durante: Box::new(move || {
            let mut bytes = std::fs::read(&log).unwrap();
            bytes.extend_from_slice(b"finish TASK-001\n");
            std::fs::write(&log, bytes).unwrap();
        }),
    };
    let fuente = Tokens::de(&[TOKEN_PERSONA], &r);
    let resolver = resolver(&r, comun::remoto::cuenta(1001, "ana"));
    let conf = Confirmacion {
        confirmador: &confirmador,
        fuente: &fuente,
        resolver: &resolver,
        carpeta_usuario: Some(&usuario),
    };
    let (c, out, err) = actualizar_confirmado(&f, &repo, &["--plan", &h, "--config", &ruta], &conf);
    assert_eq!(c, 3, "{out}{err}");
    assert!(
        out.starts_with("actualizar rechazada motivo=plan-distinto plan=")
            && out.ends_with(&format!(" esperado={h}\n")),
        "{out}"
    );
    assert_eq!(
        r.lineas(),
        [
            format!("confirmar actualizar repo {h}"),
            "token".to_owned(),
            "resolver".to_owned()
        ]
    );
    assert_eq!(f.crudo(&bare(&f), &["for-each-ref"]), "", "{out}");
    como_antes(&f, &repo, &refs, &out);
}

/// TASK-292 (R3): concedido de punta a punta, el plan se recalcula tras el
/// gesto con el cerrojo ya tomado (sin `motivo=cerrojo`) y la migracion se
/// publica como sin confirmar.
#[test]
fn t292_actualizar_confirmado_publica() {
    let f = Fixture::nueva("actualizar-292-publica");
    let (repo, ruta, h) = repo_confirmable(&f);
    let usuario = f.carpeta_usuario();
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
    let (c, out, err) = actualizar_confirmado(&f, &repo, &["--plan", &h, "--config", &ruta], &conf);
    publicada(
        &f,
        &repo,
        &h,
        CLAVES_VERDE,
        (Some(i32::from(c)), &out, &err),
    );
    assert_eq!(r.cuantas(&format!("confirmar actualizar repo {h}")), 1);
}

/// TASK-292 (D3, D7, D8): sin `personas.yml` en la base, `rechazada
/// motivo=identidad rol=persona` sin gesto ni token y sin escribir; sin
/// `--plan` (o con `--desde`), `uso motivo=confirmar-solo-plan`; ya
/// migrado, `sin-cambios` sin gesto.
#[test]
fn t292_actualizar_sin_personas_o_sin_plan_no_pide_el_gesto() {
    let f = Fixture::nueva("actualizar-292-previo");
    let (repo, ruta, h) = repo_aplicable(&f);
    let antes = sin_tocar(&f, &repo);
    let usuario = f.carpeta_usuario();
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
    let (c, out, _) = actualizar_confirmado(&f, &repo, &["--plan", &h, "--config", &ruta], &conf);
    assert_eq!(
        (c, out.as_str()),
        (3, "actualizar rechazada motivo=identidad rol=persona\n")
    );
    let sha = oid(&f, &repo, "HEAD");
    for args in [
        vec!["--simular", "--config", ruta.as_str()],
        vec!["--plan", h.as_str(), "--desde", sha.as_str()],
    ] {
        let (c, out, _) = actualizar_confirmado(&f, &repo, &args, &conf);
        assert_eq!(
            (c, out.as_str()),
            (2, "actualizar uso motivo=confirmar-solo-plan\n"),
            "{args:?}"
        );
    }
    // Ya migrado (D3): `sin-cambios` sin gesto, aun con la lista en la base.
    let migrado = Fixture::nueva("actualizar-292-migrado");
    let dos = migrado.repo_sin_remoto("repo-2");
    escribir(&dos, ".taskcode/config.yml", "---\nformato: 2\n");
    migrado.crudo(&dos, &["add", "-A"]);
    migrado.crudo(&dos, &["commit", "-q", "-m", "formato 2"]);
    migrado.personas_en_base(&dos);
    let h2 = hash_simulado(&migrado, &dos, &[]);
    let (c, out, _) = actualizar_confirmado(&migrado, &dos, &["--plan", &h2], &conf);
    assert_eq!(c, 0, "{out}");
    assert!(
        out.starts_with("actualizar sin-cambios formato=2 plan="),
        "{out}"
    );
    assert!(r.lineas().is_empty(), "{:?}", r.lineas());
    assert_eq!(sin_tocar(&f, &repo), antes);
}
