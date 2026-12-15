//! C1c: `push` reintenta un fallo transitorio y no un non-fast-forward;
//! `tag-anotado` sobre otro commit no publica nada; sin remoto, `sinred`.

#![allow(clippy::panic, clippy::expect_used, clippy::unwrap_used)]

mod comun;

use std::time::Duration;

use comun::{Fixture, contrato, escribir, registro_permitido};
use tc2::contrato::Resultado;
use tc2::git;

const SIN_ESPERA: [Duration; 2] = [Duration::ZERO, Duration::ZERO];

/// Corte de transporte en el primer push (como una red que cae): el
/// `receive-pack` del remoto muere sin responder la primera vez y despues
/// funciona. No es un rechazo del remoto (`[remote rejected]`), que desde F2-3
/// es `denegada` y no se reintenta.
fn transporte_que_falla_una_vez(f: &Fixture, clon: &std::path::Path) {
    let marca = f.raiz.join("fallado").to_str().unwrap().replace('\\', "/");
    let guion = f.raiz.join("receive-pack.sh");
    std::fs::write(
        &guion,
        format!(
            "#!/bin/sh\nif [ -f '{marca}' ]; then exec git receive-pack \"$@\"; fi\ntouch '{marca}'\nexit 1\n"
        ),
    )
    .unwrap();
    let guion = guion.to_str().unwrap().replace('\\', "/");
    f.crudo(
        clon,
        &[
            "config",
            "remote.origin.receivepack",
            &format!("sh '{guion}'"),
        ],
    );
}

#[test]
fn push_reintenta_lo_transitorio_y_rechaza_lo_que_no_procede() {
    let f = Fixture::nueva("push");
    let (bare, clon) = f.remoto_y_clon();
    let g = f.git();
    let wt = clon.join(".taskcodetwo/worktrees/TASK-007");
    let rama = "feature/task-007-login";

    git::crear_rama_y_worktree(&g, &clon, "TASK-007", "feature", "login", "origin/develop");
    escribir(&wt, "g.txt", "login\n");
    git::guardar(&g, &wt, "feat(TASK-007): login", &["g.txt"]);

    // Fallo transitorio: el segundo intento entra.
    transporte_que_falla_una_vez(&f, &clon);
    let i = git::push(&g, &wt, &SIN_ESPERA);
    contrato(&i);
    assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
    assert_eq!(i.valor("intentos"), Some("2"));

    // Otra persona publica en la misma rama; el agente guarda y publica encima.
    let otro = f.otro_clon(&bare, "otro");
    f.crudo(&otro, &["checkout", "-q", rama]);
    escribir(&otro, "h.txt", "de otro\n");
    f.crudo(&otro, &["add", "h.txt"]);
    f.crudo(&otro, &["commit", "-q", "-m", "otro"]);
    f.crudo(&otro, &["push", "-q", "origin", rama]);
    escribir(&wt, "i.txt", "mio\n");
    git::guardar(&g, &wt, "feat(TASK-007): mas", &["i.txt"]);
    let antes = g
        .registro()
        .iter()
        .filter(|l| l.starts_with("git push"))
        .count();
    let i = git::push(&g, &wt, &SIN_ESPERA);
    contrato(&i);
    assert_eq!(
        i.linea(),
        format!("push rechazada rama={rama} motivo=no-fast-forward")
    );
    assert_eq!(i.salida(false).codigo, 3);
    assert_eq!(i.salida(false).stderr, "lanza actualizar-rama\n");
    let despues = g
        .registro()
        .iter()
        .filter(|l| l.starts_with("git push"))
        .count();
    assert_eq!(despues - antes, 1, "un non-fast-forward no se reintenta");

    // Tags sobre otro commit: en remoto (sin traerlo) y solo en local.
    f.crudo(
        &otro,
        &["tag", "-a", "-m", "v0.2.0", "v0.2.0", "origin/develop"],
    );
    f.crudo(&otro, &["push", "-q", "origin", "v0.2.0"]);
    let i = git::tag_anotado(&g, &clon, "v0.2.0", "v0.2.0", rama, &SIN_ESPERA);
    contrato(&i);
    assert_eq!(
        i.linea(),
        "tag-anotado rechazada tag=v0.2.0 motivo=existe-en-otro-commit donde=remoto"
    );
    assert_eq!(i.salida(false).codigo, 3);
    f.crudo(&clon, &["tag", "v0.0.9", "origin/develop"]);
    let i = git::tag_anotado(&g, &clon, "v0.0.9", "v0.0.9", rama, &SIN_ESPERA);
    contrato(&i);
    assert_eq!(
        i.linea(),
        "tag-anotado rechazada tag=v0.0.9 motivo=existe-en-otro-commit donde=local"
    );
    assert_eq!(
        f.crudo(&bare, &["tag", "--list", "v0.0.9"]),
        "",
        "no se publico"
    );

    // Remoto que no es un repositorio: `denegada` (8), sin reintento.
    f.crudo(
        &clon,
        &[
            "remote",
            "set-url",
            "origin",
            f.raiz.join("no-existe").to_str().unwrap(),
        ],
    );
    let i = git::fetch(&g, &clon);
    contrato(&i);
    assert_eq!(
        i.linea(),
        "fetch denegada remoto=origin motivo=remoto-no-existe"
    );
    assert_eq!(i.salida(false).codigo, 8);
    let i = git::push(&g, &wt, &SIN_ESPERA);
    contrato(&i);
    assert_eq!(i.resultado, Resultado::Denegada, "{}", i.linea());
    assert_eq!(i.valor("intentos"), Some("1"));
    // A4-01: `ls-remote` clasifica el fallo como `fetch`; reintentar con red
    // no arregla un remoto que no existe.
    let i = git::comprobar_id(&g, &clon, "TASK-099");
    contrato(&i);
    assert_eq!(
        i.linea(),
        "comprobar-id denegada remoto=origin motivo=remoto-no-existe"
    );
    assert_eq!(i.salida(false).codigo, 8);
    let i = git::tag_anotado(&g, &clon, "v9.0.0", "v9.0.0", rama, &SIN_ESPERA);
    contrato(&i);
    assert_eq!(
        i.linea(),
        "tag-anotado denegada remoto=origin motivo=remoto-no-existe"
    );
    assert_eq!(i.salida(false).codigo, 8);

    // Sin remoto alcanzable (nadie escucha en el puerto): `sinred`, con
    // reintentos.
    f.crudo(
        &clon,
        &["remote", "set-url", "origin", "http://127.0.0.1:1/x.git"],
    );
    let i = git::fetch(&g, &clon);
    contrato(&i);
    assert_eq!(i.linea(), "fetch sinred remoto=origin");
    assert_eq!(i.salida(false).codigo, 4);
    let i = git::push(&g, &wt, &SIN_ESPERA);
    contrato(&i);
    assert_eq!(i.resultado, Resultado::Sinred, "{}", i.linea());
    assert_eq!(i.valor("intentos"), Some("3"));

    registro_permitido(&g.registro());
}

/// A4-01 (decision 1 del plan de TASK-142): sin `origin`, `comprobar-id`
/// mira solo las ramas locales, como `ids_con_rama`.
#[test]
fn comprobar_id_sin_origin_mira_lo_local() {
    let f = Fixture::nueva("sin-origin");
    let repo = f.repo_sin_remoto("repo");
    let g = f.git();
    let i = git::comprobar_id(&g, &repo, "TASK-007");
    contrato(&i);
    assert_eq!(i.linea(), "comprobar-id ok id=TASK-007");
    f.crudo(&repo, &["branch", "feature/task-007-x"]);
    let i = git::comprobar_id(&g, &repo, "TASK-007");
    contrato(&i);
    assert_eq!(
        i.linea(),
        "comprobar-id rechazada id=TASK-007 motivo=ocupada ramas=feature/task-007-x"
    );
}

/// TASK-189 (decision de Carlos): `guardar` y el push de la rama de la tarea
/// corren los hooks del proyecto, como el git de la persona (su pre-commit,
/// el pre-push de Git LFS); crear el worktree (`post-checkout`) no, y el
/// push con el entorno del agente ([`git::Git::derivado`]) tampoco.
#[test]
fn guardar_y_push_corren_los_hooks_del_proyecto() {
    let f = Fixture::nueva("push-hooks");
    let (bare, clon) = f.remoto_y_clon();
    let g = f.git();
    let testigo = f.raiz.join("testigo.txt");
    let cuerpo = format!(
        "#!/bin/sh\necho \"$(basename \"$0\")\" >> \"{}\"\n",
        testigo.to_str().unwrap().replace('\\', "/")
    );
    for h in ["pre-commit", "pre-push", "post-checkout"] {
        escribir(&clon, &format!(".git/hooks/{h}"), &cuerpo);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let ruta = clon.join(".git/hooks").join(h);
            std::fs::set_permissions(ruta, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
    }
    let corridos = || std::fs::read_to_string(&testigo).unwrap_or_default();
    let wt = clon.join(".taskcodetwo/worktrees/TASK-008");
    let i = git::crear_rama_y_worktree(&g, &clon, "TASK-008", "feature", "lfs", "origin/develop");
    assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
    assert_eq!(corridos(), "", "crear el worktree ejecuto un hook");

    escribir(&wt, "a.txt", "a\n");
    let i = git::guardar(&g, &wt, "feat(TASK-008): a", &["a.txt"]);
    assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
    assert_eq!(corridos(), "pre-commit\n");
    let i = git::push(&g, &wt, &SIN_ESPERA);
    assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
    assert_eq!(corridos(), "pre-commit\npre-push\n");

    // El entorno del agente nunca: su token no llega a un hook versionado.
    escribir(&wt, "b.txt", "b\n");
    let i = git::guardar(&g, &wt, "feat(TASK-008): b", &["b.txt"]);
    assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
    let i = git::push(&g.derivado(vec![]), &wt, &SIN_ESPERA);
    assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
    assert_eq!(corridos(), "pre-commit\npre-push\npre-commit\n");
    std::fs::remove_file(&testigo).unwrap();

    // `actualizar-rama` publica la misma rama de la tarea: con su pre-push.
    let otro = f.otro_clon(&bare, "otro");
    f.subir_a_develop(&otro, &[("base.txt", "base\n")], "base");
    let i = git::actualizar_rama(&g, &wt, "origin/develop", &SIN_ESPERA);
    assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
    assert_eq!(corridos(), "pre-push\n", "{}", i.linea());
    std::fs::remove_file(&testigo).unwrap();

    // Un pre-push que falla para el push una vez, sin reintentos: no es
    // falta de red.
    escribir(
        &clon,
        ".git/hooks/pre-push",
        // Escribe `fatal:` como un script que llama a git y falla: el motivo
        // sale de la traza de git, no del texto del hook.
        // Y lanza un git propio (hereda la traza): sus hijos no cuentan.
        &format!("{cuerpo}git -c alias.zz='!true' zz\necho 'fatal: lfs-sin-objetos' >&2\nexit 1\n"),
    );
    escribir(&wt, "c.txt", "c\n");
    let i = git::guardar(&g, &wt, "feat(TASK-008): c", &["c.txt"]);
    assert_eq!(i.resultado, Resultado::Ok, "{}", i.linea());
    let i = git::push(&g, &wt, &SIN_ESPERA);
    contrato(&i);
    assert_eq!(i.resultado, Resultado::Denegada, "{}", i.linea());
    assert_eq!(i.valor("motivo"), Some("hook-local"), "{}", i.linea());
    assert_eq!(i.valor("intentos"), Some("1"), "{}", i.linea());
    assert_eq!(corridos(), "pre-commit\npre-push\n");
}

/// TASK-196b: con una cabecera previa para el mismo servidor (la que deja
/// `actions/checkout` en `.git/config`, o la del entorno de quien lanza), el
/// entorno del agente (`entorno_git`, como lo compone `derivado` en el push
/// de `lote` y de `review`) hace que git mande una sola `Authorization`, la
/// del agente. Con dos, GitHub responde 400 y el push sale `sinred`. Un
/// servidor HTTP local guarda las cabeceras de la primera peticion de git.
#[test]
fn el_agente_manda_una_sola_cabecera_aunque_el_clon_traiga_otra() {
    use std::io::{BufRead, BufReader, Write};
    use tc2::plataforma::{Proveedor, Secreto, entorno_git};

    let f = Fixture::nueva("una-cabecera");
    let servidor = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}/", servidor.local_addr().unwrap());
    let oyente = std::thread::spawn(move || {
        let (conexion, _) = servidor.accept().unwrap();
        let mut lector = BufReader::new(conexion.try_clone().unwrap());
        let mut cabeceras = Vec::new();
        loop {
            let mut l = String::new();
            if lector.read_line(&mut l).unwrap() == 0 || l.trim().is_empty() {
                break;
            }
            cabeceras.push(l.trim().to_owned());
        }
        let mut c = conexion;
        c.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
            .unwrap();
        cabeceras
    });

    let mut previa = f.entorno();
    previa.extend([
        ("GIT_CONFIG_COUNT".into(), "1".into()),
        (
            "GIT_CONFIG_KEY_0".into(),
            format!("http.{base}.extraheader").into(),
        ),
        (
            "GIT_CONFIG_VALUE_0".into(),
            "Authorization: Basic cHJldmlh".into(),
        ),
    ]);
    let url = format!("{base}o/r.git");
    let agente = tc2::git::Git::nuevo()
        .con_entorno(previa)
        .derivado(entorno_git(
            Proveedor::GitHub,
            &url,
            &Secreto::nuevo("tok"),
            None,
        ));
    let _ = agente.ejecutar(&f.raiz, git::Subcomando::LsRemote, &[&url]);

    let cabeceras = oyente.join().unwrap();
    let auth: Vec<&String> = cabeceras
        .iter()
        .filter(|l| l.to_ascii_lowercase().starts_with("authorization:"))
        .collect();
    // base64("x-access-token:tok")
    assert_eq!(
        auth,
        ["Authorization: Basic eC1hY2Nlc3MtdG9rZW46dG9r"],
        "{cabeceras:?}"
    );
}
