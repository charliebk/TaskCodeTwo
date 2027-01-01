//! Tarea hasta `finish` con la plataforma doble: revision, `## Resultado`
//! relleno, informe de la revision IA guardado, la orden lanzada por una
//! persona y el merge que hace la plataforma (salen de `tests/terminar.rs`
//! al tener segundo usuario, `tests/equipo.rs`; TASK-066c).

use std::path::Path;

use tc2::contrato::{Informe, Resultado};
use tc2::estado::{self, Operacion};
use tc2::git::Git;
use tc2::hallazgos::{Dictamen, InformeTarea};
use tc2::identidad::Quien;
use tc2::plataforma::{Paso, Plataforma, PrAbierto};
use tc2::tarea::Documento;
use tc2::{ciclo, revision, toma};

use super::Fixture;
use super::plataforma::{Doble, Parcial};

/// Quien lanza una orden de la biblioteca.
pub type QuienEs = dyn Fn() -> Result<Quien, Informe>;

/// Las operaciones del ciclo que una pendiente puede re-ejecutar.
pub fn catalogo(a: &str) -> Option<Box<dyn Operacion>> {
    toma::desde_anotacion(a)
        .or_else(|| revision::desde_anotacion(a))
        .or_else(|| ciclo::desde_anotacion(a))
}

/// Un subagente sintetico de Claude Code en `claude` (TASK-262): su
/// `meta.json` con `descripcion` y su transcripcion, que arranca ahora en
/// `cwd` con `uso` en una linea de `claude-opus-5-5`. Tambien lo usa
/// `rellenar-coste` en `tests/ciclo.rs` (TASK-294).
pub fn subagente(claude: &Path, aid: &str, descripcion: &str, cwd: &Path, uso: [u64; 4]) {
    let dir = claude.join("projects/p/s/subagents");
    std::fs::create_dir_all(&dir).unwrap();
    let meta = serde_json::json!({ "description": descripcion });
    std::fs::write(dir.join(format!("agent-{aid}.meta.json")), meta.to_string()).unwrap();
    let ts = tc2::fecha::instante(tc2::fecha::ahora());
    let [e, cw, cr, s] = uso;
    let primera =
        serde_json::json!({"type": "user", "timestamp": ts, "cwd": cwd.to_string_lossy()});
    let asistente = serde_json::json!({"type": "assistant", "message": {"id": "m1",
        "model": "claude-opus-5-5", "usage": {"input_tokens": e,
        "cache_creation_input_tokens": cw, "cache_read_input_tokens": cr, "output_tokens": s}}});
    std::fs::write(
        dir.join(format!("agent-{aid}.jsonl")),
        format!("{primera}\n{asistente}\n"),
    )
    .unwrap();
}

/// Pasa `id` a `en-revision` por la transaccion `Revisar`, como `quien`.
pub fn revisar(g: &Git, clon: &Path, id: &str, quien: &Quien) {
    let op = revision::Revisar::nueva(id, quien, tc2::fecha::ahora());
    let ctx = estado::Contexto::nuevo(g, clon, &catalogo, None);
    let i = estado::transaccion(&ctx, &op);
    assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
}

/// Rellena `## Resultado` del `tarea.md` de `id` en la rama de estado (lo
/// que exige `finish`, F7-2).
pub fn rellenar_resultado(f: &Fixture, clon: &Path, id: &str) {
    f.cambiar_estado(clon, &format!("{id}/tarea.md"), |md| {
        let md = md.expect("tarea.md en la rama de estado");
        let Ok(Documento::Formato2(t, mut cuerpo)) = tc2::tarea::leer(&md) else {
            panic!("tarea.md sin leer: {md}");
        };
        let resultado = cuerpo
            .secciones
            .iter_mut()
            .find(|s| s.titulo == "Resultado");
        let resultado = resultado.expect("plantilla con ## Resultado");
        resultado.texto = "## Resultado\n\nHecho.\n\n".to_owned();
        t.escribir(&cuerpo)
    });
}

/// Guarda, como `quien`, el informe en verde de la revision IA de la cabeza
/// del worktree `wt` (lo que deja `tc2 review`, TASK-055c).
pub fn guardar_informe_verde(
    f: &Fixture,
    g: &Git,
    clon: &Path,
    wt: &Path,
    id: &str,
    quien: &Quien,
) {
    let sha = f.crudo(wt, &["rev-parse", "HEAD"]).trim().to_owned();
    guardar_informe_de(g, clon, id, quien, (&sha, false));
}

/// Guarda, como `quien`, el informe en verde de la revision del commit
/// `sha`, de origen `local` si `local` (lo que deja `tc2 review --informe`
/// en modo sin puertas, TASK-209a).
pub fn guardar_informe_de(
    g: &Git,
    clon: &Path,
    id: &str,
    quien: &Quien,
    (sha, local): (&str, bool),
) {
    let informe = InformeTarea::nuevo(
        id,
        (12, sha, 1),
        ("success", Dictamen::Verde),
        "r",
        Vec::new(),
    );
    let informe = if local { informe.local() } else { informe };
    let op = revision::GuardarRevision::nueva(id, quien, &informe);
    let ctx = estado::Contexto::nuevo(g, clon, &catalogo, None);
    let i = estado::transaccion(&ctx, &op);
    assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
}

/// La orden `orden` (`finish` o `release`) lanzada por `quien` en `dir` con
/// la plataforma `p`.
pub fn lanzar_como<P: Parcial + Clone + 'static>(
    g: &Git,
    dir: &Path,
    quien: &QuienEs,
    p: &P,
    orden: impl FnOnce(&revision::Entorno<'_>) -> Informe,
) -> Informe {
    lanzar_con_claude(g, dir, (quien, None), p, orden)
}

/// Como [`lanzar_como`] con la carpeta de Claude Code `claude` (la de las
/// transcripciones que lee `finish`, TASK-262).
pub fn lanzar_con_claude<P: Parcial + Clone + 'static>(
    g: &Git,
    dir: &Path,
    (quien, claude): (&QuienEs, Option<&Path>),
    p: &P,
    orden: impl FnOnce(&revision::Entorno<'_>) -> Informe,
) -> Informe {
    let base = toma::Entorno {
        dir,
        git: g,
        quien,
        catalogo: &catalogo,
        ahora: tc2::fecha::ahora(),
    };
    let p = p.clone();
    let conectar = move || -> Paso<Box<dyn Plataforma>> { Ok(Box::new(Doble(p.clone()))) };
    let e = revision::Entorno {
        base: &base,
        conectar: &conectar,
        esperas: &[],
        claude,
    };
    let i = orden(&e);
    eprintln!("  {}", i.linea());
    i
}

/// El PR 12 abierto de la rama del worktree `wt` contra `develop`, con su
/// cabeza.
pub fn pr_de(f: &Fixture, wt: &Path) -> PrAbierto {
    PrAbierto {
        numero: 12,
        rama: f.crudo(wt, &["branch", "--show-current"]).trim().to_owned(),
        base: "develop".to_owned(),
        sha: f.crudo(wt, &["rev-parse", "HEAD"]).trim().to_owned(),
        borrador: false,
    }
}

/// Lo que hace la plataforma doble al mergear: en un clon nuevo `nombre`,
/// el merge `--no-ff` de `origin/<origen>` en `destino` con `mensaje`,
/// publicado.
pub fn mergear(
    f: &Fixture,
    bare: &Path,
    nombre: &str,
    (origen, destino): (&str, &str),
    mensaje: &str,
) -> Box<dyn Fn()> {
    let otro = f.otro_clon(bare, nombre);
    let entorno = f.entorno();
    let (origen, destino) = (format!("origin/{origen}"), destino.to_owned());
    let mensaje = mensaje.to_owned();
    Box::new(move || {
        let git = |args: &[&str]| super::git::git_en(&otro, &entorno, args);
        git(&["fetch", "-q", "origin"]);
        git(&[
            "checkout",
            "-q",
            "-B",
            &destino,
            &format!("origin/{destino}"),
        ]);
        git(&["merge", "-q", "--no-ff", "-m", &mensaje, &origen]);
        git(&["push", "-q", "origin", &destino]);
    })
}
