//! `tarea.md` y juegos de tareas de prueba para publicar en la rama de
//! estado.

use std::path::Path;

use tc2::estado::ROADMAP;
use tc2::tarea::{Cuerpo, Tarea};

use super::{Fixture, escribir};

/// 2026-10-01T09:00:00Z.
pub const BASE: u64 = 1_790_845_200;

/// Cabecera de la tabla de transiciones de un `tarea.md`.
pub const CABECERA: &str =
    "## Transiciones\n\n| fecha | fase | modo | decidido_por | version |\n|---|---|---|---|---|\n";

/// Fila de transiciones de `fase` a las `ts`.
pub fn fila(ts: u64, fase: &str) -> String {
    format!(
        "| {} | {fase} | manual | persona | 0.1 |\n",
        tc2::fecha::instante(ts)
    )
}

/// Una terminada («Hecha {id}», plan aprobado, con `criterios` marcados y
/// lo que ponga `ajustar`) con `imp` minutos de implementacion (sin huecos
/// de mas de 45), 10 de rondas y 5 de cierre, el dia `dia` desde [`BASE`]:
/// su ruta y su texto.
pub fn terminada(
    id: &str,
    dia: u64,
    imp: u64,
    criterios: &str,
    ajustar: impl FnOnce(&mut Tarea),
) -> (String, String) {
    let mut t = Tarea::nueva(id, &format!("Hecha {id}"), "2026-10-01");
    "terminada".clone_into(&mut t.estado);
    ajustar(&mut t);
    t.plan_aprobado = true;
    let s = BASE + dia * 86_400;
    let r1 = s + imp * 60;
    let cuerpo = format!(
        "## Objetivo\n\nHecha.\n\n## Criterios de aceptacion\n\n{criterios}\n\n{CABECERA}{}{}{}{}",
        fila(s, "start"),
        fila(r1, "review"),
        fila(r1 + 600, "review"),
        fila(r1 + 900, "finish"),
    );
    (format!("{id}/tarea.md"), t.escribir(&Cuerpo::leer(&cuerpo)))
}

/// `tarea.md` de `id` («Titulo de {id}») en `sprint` y `estado`, con sus
/// dependencias; una descartada lleva `motivo` (sin el no se lee).
pub fn tarea(id: &str, sprint: u32, estado: &str, deps: &[&str]) -> String {
    tarea_con(id, sprint, estado, deps, |_| {})
}

/// Como [`tarea`], con lo que ponga `ajustar` (rama, asignado, roles...)
/// antes de escribirla.
pub fn tarea_con(
    id: &str,
    sprint: u32,
    estado: &str,
    deps: &[&str],
    ajustar: impl FnOnce(&mut Tarea),
) -> String {
    let mut t = Tarea::nueva(id, &format!("Titulo de {id}"), "2026-01-01");
    t.sprint = sprint;
    t.estado = estado.to_owned();
    // Una descartada sin `motivo` no se lee.
    if estado == "descartada" {
        t.motivo = Some("ya no hace falta".to_owned());
    }
    t.dependencias = deps.iter().map(|d| (*d).to_owned()).collect();
    ajustar(&mut t);
    t.escribir(&Cuerpo::leer(""))
}

/// El bloque `estimacion:` de un `tarea.md` (F3-13), tal cual: desde su
/// linea hasta la de `tokens_diseno:`, sin ella.
pub fn bloque_estimacion(md: &str) -> String {
    let i = md.find("\nestimacion:").expect("sin bloque estimacion") + 1;
    let fin = md[i..].find("\ntokens_diseno:").expect("sin tokens_diseno") + i + 1;
    md[i..fin].to_owned()
}

/// Modelo y cuerpo de un `tarea.md` de formato 2; otra cosa hace fallar el
/// test.
pub fn leer2(md: &str) -> (Tarea, Cuerpo) {
    match tc2::tarea::leer(md) {
        Ok(tc2::tarea::Documento::Formato2(t, c)) => (t, c),
        otro => panic!("se esperaba formato 2: {otro:?}"),
    }
}

/// Juego de tareas de `next` (rutas y textos): H2 va antes que H1 en la
/// zona manual del ROADMAP; TASK-005 es ilegible y bloquea a TASK-010;
/// TASK-007 esta descartada y bloquea a TASK-008.
pub fn juego_de_next() -> Vec<(String, String)> {
    let mut v: Vec<(String, String)> = [
        ("TASK-001", tarea("TASK-001", 1, "terminada", &[])),
        (
            "TASK-002",
            tarea("TASK-002", 1, "planificada", &["TASK-001"]),
        ),
        ("TASK-003", tarea("TASK-003", 1, "en-curso", &[])),
        (
            "TASK-004",
            tarea("TASK-004", 2, "planificada", &["TASK-003"]),
        ),
        ("TASK-005", "---\nid: TASK-005\nroto: [\n---\n".to_owned()),
        ("TASK-006", tarea("TASK-006", 2, "planificada", &[])),
        ("TASK-007", tarea("TASK-007", 2, "descartada", &[])),
        (
            "TASK-008",
            tarea("TASK-008", 2, "planificada", &["TASK-007"]),
        ),
        (
            "TASK-010",
            tarea("TASK-010", 2, "planificada", &["TASK-005"]),
        ),
    ]
    .into_iter()
    .map(|(id, md)| (format!("{id}/tarea.md"), md))
    .collect();
    v.push((
        ROADMAP.to_owned(),
        "# Roadmap\n\n<!-- manual:inicio -->\n### H2 — Antes\n### H1 — Despues\n<!-- manual:fin -->\n"
            .to_owned(),
    ));
    v
}

/// Un commit de la rama de estado de prueba: ficheros y mensaje.
pub type Commit<'a> = (&'a [(String, String)], &'a str);

/// Crea la rama de estado local de `repo` (sin remoto) con `commits`, cada
/// uno con el autor «Intruso <intruso@example.org>» (distinto de quien lo
/// cierra: el panel no puede sacar de ahi ni el login ni el correo), y vuelve
/// a `develop`.
pub fn rama_de_estado(f: &Fixture, repo: &Path, commits: &[Commit<'_>]) {
    f.crudo(repo, &["checkout", "-q", "--orphan", "taskcodetwo/tareas"]);
    f.crudo(repo, &["rm", "-rf", "-q", "--ignore-unmatch", "."]);
    for (ficheros, mensaje) in commits {
        for (ruta, texto) in *ficheros {
            escribir(repo, ruta, texto);
        }
        f.crudo(repo, &["add", "-A"]);
        f.crudo(
            repo,
            &[
                "-c",
                "user.name=Intruso",
                "-c",
                "user.email=intruso@example.org",
                "commit",
                "-q",
                "--allow-empty",
                "-m",
                mensaje,
            ],
        );
    }
    f.crudo(repo, &["checkout", "-q", "-f", "develop"]);
}
