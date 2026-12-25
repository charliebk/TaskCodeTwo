//! C2b, C3a y la parte de locale de C3b: `tc2 guardar` y
//! `tc2 actualizar-rama` lanzados como proceso, como los lanzaria el agente.

#![allow(clippy::panic, clippy::expect_used, clippy::unwrap_used)]

mod comun;

use std::path::Path;
use std::process::Output;

use comun::{Fixture, escribir, texto};
use tc2::contrato::Resultado;
use tc2::git;

fn tc2(f: &Fixture, dir: &Path, args: &[&str], locale: Option<&str>) -> Output {
    let mut c = comun::orden_tc2();
    c.current_dir(dir).args(args).envs(f.entorno());
    // Sin locale fijado, el idioma no puede venir del runner (macOS trae
    // LANG=en_US): se quitan las variables que lee `main.rs` y queda espanol.
    for var in ["TC2_IDIOMA", "LC_ALL", "LC_MESSAGES", "LANG"] {
        c.env_remove(var);
    }
    if let Some(l) = locale {
        c.env("LANG", l).env("LC_ALL", l);
    }
    c.output().expect("lanzar tc2")
}

#[test]
fn guardar_y_actualizar_rama_por_el_binario_cumplen_el_contrato() {
    let f = Fixture::nueva("binario");
    let (_bare, clon) = f.remoto_y_clon();
    let g = f.git();
    let i = git::crear_rama_y_worktree(&g, &clon, "TASK-010", "feature", "bin", "origin/develop");
    assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
    let wt = clon.join(".taskcodetwo/worktrees/TASK-010");

    // RF-23: con otros cambios en el worktree, solo se guardan las rutas dadas.
    escribir(&wt, "a.txt", "a\n");
    escribir(&wt, "b.txt", "b\n");
    escribir(&wt, "README.md", "cambiado\n");
    let o = tc2(&f, &wt, &["guardar", "feat(TASK-010): a", "a.txt"], None);
    let out = texto(&o.stdout);
    assert_eq!(o.status.code(), Some(0), "{out} {}", texto(&o.stderr));
    assert!(o.stderr.is_empty());
    assert_eq!(out.lines().count(), 1);
    assert!(out.starts_with("guardar ok commit="), "{out}");
    assert!(out.ends_with(" ficheros=1 sin-guardar=2\n"), "{out}");
    let en_commit = f.crudo(&wt, &["show", "--name-only", "--format=", "HEAD"]);
    assert_eq!(en_commit.trim(), "a.txt");

    // --json con la misma informacion.
    let o = tc2(
        &f,
        &wt,
        &["guardar", "--json", "feat(TASK-010): b", "b.txt"],
        None,
    );
    let out = texto(&o.stdout);
    assert_eq!(o.status.code(), Some(0));
    assert!(
        out.starts_with("{\"comando\":\"guardar\",\"resultado\":\"ok\",\"codigo\":0,"),
        "{out}"
    );
    assert!(
        out.contains("\"ficheros\":\"1\",\"sin-guardar\":\"1\""),
        "{out}"
    );

    // Salida identica con un locale traducido en el entorno padre.
    f.crudo(&wt, &["checkout", "-q", "--", "README.md"]);
    let c = tc2(&f, &wt, &["actualizar-rama"], None);
    let es = tc2(&f, &wt, &["actualizar-rama"], Some("es_ES.UTF-8"));
    assert_eq!(c.status.code(), Some(0), "{}", texto(&c.stderr));
    assert_eq!(
        texto(&c.stdout),
        "actualizar-rama sin-cambios base=origin/develop\n"
    );
    assert_eq!(c.stdout, es.stdout);
    assert_eq!(c.status.code(), es.status.code());
    assert!(c.stderr.is_empty() && es.stderr.is_empty());

    // Uso: sin rutas, codigo 2 y la forma de llamarlo en stderr.
    let o = tc2(&f, &wt, &["guardar", "mensaje"], None);
    assert_eq!(o.status.code(), Some(2));
    assert_eq!(texto(&o.stdout), "guardar uso motivo=sin-rutas\n");
    assert_eq!(
        texto(&o.stderr),
        "uso: guardar \"<mensaje>\" <rutas...> [--json]\n"
    );
}

/// Unidad de `subst` que se quita al soltarla, tambien si el test falla.
#[cfg(windows)]
struct Unidad(String);

#[cfg(windows)]
impl Drop for Unidad {
    fn drop(&mut self) {
        let _ = std::process::Command::new("subst")
            .args([self.0.as_str(), "/D"])
            .output();
    }
}

/// TASK-192 (N3 de la auditoria externa), control de no regresion: con la
/// carpeta temporal montada como unidad (`subst`), un `pre-commit` en
/// `X:\dev\null` corre si git lo busca alli (control positivo con la ruta
/// completa) y no con `tc2 guardar`. Se pone rojo si `tc2` apuntara los hooks
/// a la raiz de su unidad; con `/dev/null` pasa igual, porque Git 2.56 para
/// Windows no ejecuto un hook alli (el ataque de N3 no se reprodujo). La red
/// del valor nuevo es `git::puerto::tests::los_hooks_se_buscan_bajo_un_fichero`.
#[cfg(windows)]
#[test]
fn un_hook_en_la_raiz_de_la_unidad_no_corre_con_guardar() {
    let f = Fixture::nueva("binario-hooks-unidad");
    let (_bare, clon) = f.remoto_y_clon();
    let g = f.git();
    let i = git::crear_rama_y_worktree(&g, &clon, "TASK-011", "feature", "hk", "origin/develop");
    assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
    let libre = ('M'..='Z')
        .rev()
        .map(|l| format!("{l}:"))
        .find(|l| !Path::new(&format!("{l}\\")).exists())
        .expect("ninguna letra de unidad libre");
    let o = std::process::Command::new("subst")
        .arg(&libre)
        .arg(&f.raiz)
        .output()
        .expect("lanzar subst");
    assert!(o.status.success(), "subst: {}", texto(&o.stderr));
    let _unidad = Unidad(libre.clone());
    let en_unidad = |p: &Path| {
        Path::new(&format!("{libre}\\")).join(p.strip_prefix(&f.raiz).expect("bajo la raiz"))
    };
    let wt = en_unidad(&clon.join(".taskcodetwo/worktrees/TASK-011"));
    let testigo = f.raiz.join("testigo.txt");
    escribir(
        &f.raiz,
        "dev/null/pre-commit",
        &format!(
            "#!/bin/sh\necho pre-commit >> \"{}\"\n",
            testigo.to_str().unwrap().replace('\\', "/")
        ),
    );

    // Control positivo: git con el hooksPath en la raiz de la unidad
    // ejecuta el hook.
    let raiz_unidad = format!("core.hooksPath={libre}\\dev\\null");
    escribir(&wt, "a.txt", "a\n");
    let o = std::process::Command::new("git")
        .current_dir(&wt)
        .envs(f.entorno())
        .args(["-c", &raiz_unidad, "add", "a.txt"])
        .output()
        .unwrap();
    assert!(o.status.success(), "{}", texto(&o.stderr));
    let o = std::process::Command::new("git")
        .current_dir(&wt)
        .envs(f.entorno())
        .args(["-c", &raiz_unidad, "commit", "-q", "-m", "control"])
        .output()
        .unwrap();
    assert!(o.status.success(), "{}", texto(&o.stderr));
    assert!(
        testigo.exists(),
        "git no ejecuto el hook de {libre}\\dev\\null"
    );
    std::fs::remove_file(&testigo).unwrap();

    escribir(&wt, "b.txt", "b\n");
    let o = tc2(&f, &wt, &["guardar", "feat(TASK-011): b", "b.txt"], None);
    assert_eq!(
        o.status.code(),
        Some(0),
        "{} {}",
        texto(&o.stdout),
        texto(&o.stderr)
    );
    assert!(
        !testigo.exists(),
        "tc2 guardar ejecuto el hook de {libre}\\dev\\null"
    );
}

/// TASK-245 (decision 2 de Carlos): los hijos de `git` no reciben los
/// tokens por rol. `tc2 guardar` (que corre el `pre-commit` del proyecto,
/// TASK-189) con `TC2_TOKEN_*` en el entorno del proceso: el hook corre
/// (control positivo: vuelca su entorno) y en ese entorno no hay ningun
/// `TC2_TOKEN_`.
#[test]
fn los_hijos_de_git_no_reciben_tokens() {
    let f = Fixture::nueva("binario-tokens");
    let (_bare, clon) = f.remoto_y_clon();
    let g = f.git();
    let i = git::crear_rama_y_worktree(&g, &clon, "TASK-012", "feature", "tok", "origin/develop");
    assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
    let wt = clon.join(".taskcodetwo/worktrees/TASK-012");
    let volcado = f.raiz.join("entorno-del-hook.txt");
    escribir(
        &clon,
        ".git/hooks/pre-commit",
        &format!(
            "#!/bin/sh\nenv > \"{}\"\n",
            volcado.to_str().unwrap().replace('\\', "/")
        ),
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let ruta = clon.join(".git/hooks/pre-commit");
        std::fs::set_permissions(ruta, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    escribir(&wt, "a.txt", "a\n");
    let mut c = comun::orden_tc2();
    c.current_dir(&wt)
        .args(["guardar", "feat(TASK-012): a", "a.txt"])
        .envs(f.entorno());
    for rol in tc2::plataforma::Rol::TODOS {
        c.env(rol.variable(), "secreto-de-prueba");
    }
    let o = c.output().expect("lanzar tc2");
    assert_eq!(o.status.code(), Some(0), "{}", texto(&o.stderr));
    let entorno = std::fs::read_to_string(&volcado).expect("el pre-commit no corrio");
    assert!(entorno.contains("GIT_"), "{entorno}");
    assert!(!entorno.contains("TC2_TOKEN_"), "{entorno}");
    assert!(!entorno.contains("secreto-de-prueba"), "{entorno}");
}
