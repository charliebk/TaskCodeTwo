//! TASK-245 (F11-9b), criterio 3: la confirmacion es una firma del desafio
//! que se verifica de verdad (`ssh-keygen -Y verify`, claves desechables) y
//! el firmador real se niega con una clave sin proteger. Que el agente no
//! puede producir el gesto de Windows Hello no tiene test automatico
//! honesto: es la prueba manual de Carlos (parada 2), aqui como `#[ignore]`.

#![allow(clippy::panic, clippy::expect_used, clippy::unwrap_used)]

mod comun;

use std::path::{Path, PathBuf};

use comun::{Fixture, ssh_keygen};
use tc2::presencia::{
    self, Confirmador, Desafio, FirmaSsh, NAMESPACE, Verbo, Veredicto, firmantes, firmar,
    veredicto_de_firma,
};

fn programa() -> &'static Path {
    Path::new("ssh-keygen")
}

fn desafio() -> Desafio {
    Desafio::nuevo(
        "approve",
        Verbo::Approve,
        &[("TASK-001", "ce013625030ba8dba906f756967f9e9ca394464a")],
    )
    .unwrap_or_else(|i| panic!("{}", i.linea()))
}

fn publica(clave: &Path) -> String {
    std::fs::read_to_string(format!("{}.pub", clave.display())).unwrap()
}

/// T3.2 (C3): la firma del desafio se verifica de verdad. La buena concede;
/// la de otra clave, la de otro namespace y la de otro texto (otro `nonce`)
/// se deniegan; el `allowed_signers` no lleva `no-touch-required` (una
/// firma `-sk` sin el bit de presencia no pasaria).
#[test]
fn la_firma_del_desafio_se_verifica_de_verdad() {
    let f = Fixture::nueva("presencia-firma");
    let clave = f.clave_ssh();
    let otra = f.raiz.join("otra");
    ssh_keygen(
        &["-q", "-t", "ed25519", "-N", "", "-C", "otra", "-f"],
        &otra,
    );
    let d = desafio();
    let texto = d.texto();
    let buena = firmar(programa(), &clave, &texto, NAMESPACE).unwrap();
    assert_eq!(
        veredicto_de_firma(programa(), &publica(&clave), &texto, &buena),
        Veredicto::Concedida(presencia::Firma(buena.clone()))
    );
    let de_otra = firmar(programa(), &otra, &texto, NAMESPACE).unwrap();
    assert_eq!(
        veredicto_de_firma(programa(), &publica(&clave), &texto, &de_otra),
        Veredicto::Denegada
    );
    let de_git = firmar(programa(), &clave, &texto, "git").unwrap();
    assert_eq!(
        veredicto_de_firma(programa(), &publica(&clave), &texto, &de_git),
        Veredicto::Denegada
    );
    let otro_texto = desafio().texto();
    assert_ne!(otro_texto, texto, "el nonce cambia");
    assert_eq!(
        veredicto_de_firma(programa(), &publica(&clave), &otro_texto, &buena),
        Veredicto::Denegada
    );
    let permitidos = firmantes(&publica(&clave));
    assert!(!permitidos.contains("no-touch-required"), "{permitidos}");
    assert!(
        !permitidos.contains("prueba"),
        "sin el comentario: {permitidos}"
    );
}

/// Criterio 3 de TASK-265 (R2 del plan): la firma real (clave desechable)
/// del desafio de un verbo verifica con su texto y no con el del mismo
/// desafio con cualquier otro verbo (mismas tareas, versiones y `nonce`):
/// en particular, la de `approve` no vale para `pedir-cambios` ni para
/// `finish`.
#[test]
fn una_firma_de_un_verbo_no_vale_para_otro() {
    let f = Fixture::nueva("presencia-265-verbo");
    let clave = f.clave_ssh();
    let pub_ = publica(&clave);
    for v in Verbo::TODOS {
        let d = Desafio {
            verbo: v,
            ..desafio()
        };
        let firma = firmar(programa(), &clave, &d.texto(), NAMESPACE).unwrap();
        assert_eq!(
            veredicto_de_firma(programa(), &pub_, &d.texto(), &firma),
            Veredicto::Concedida(presencia::Firma(firma.clone())),
            "{v:?}"
        );
        for otro in Verbo::TODOS.into_iter().filter(|o| *o != v) {
            let suplantado = Desafio {
                verbo: otro,
                ..d.clone()
            };
            assert_eq!(
                veredicto_de_firma(programa(), &pub_, &suplantado.texto(), &firma),
                Veredicto::Denegada,
                "firma de {v:?} usada para {otro:?}"
            );
        }
    }
}

/// Criterio 2 de TASK-292: la firma real del desafio de `init` sobre
/// `objeto=repo` y un hash de plan no vale para `actualizar` con el mismo
/// objeto y hash, ni para `init` con otro hash.
#[test]
fn t292_la_firma_de_init_no_vale_para_actualizar_ni_otro_plan() {
    let f = Fixture::nueva("presencia-292-repo");
    let clave = f.clave_ssh();
    let pub_ = publica(&clave);
    let d = Desafio {
        verbo: Verbo::Init,
        tareas: vec![(presencia::REPO.to_owned(), "a".repeat(64))],
        nonce: "00ff".to_owned(),
    };
    let firma = firmar(programa(), &clave, &d.texto(), NAMESPACE).unwrap();
    assert_eq!(
        veredicto_de_firma(programa(), &pub_, &d.texto(), &firma),
        Veredicto::Concedida(presencia::Firma(firma.clone()))
    );
    let actualizar = Desafio {
        verbo: Verbo::Actualizar,
        ..d.clone()
    };
    let otro_plan = Desafio {
        tareas: vec![(presencia::REPO.to_owned(), "b".repeat(64))],
        ..d.clone()
    };
    for suplantado in [actualizar, otro_plan] {
        assert_eq!(
            veredicto_de_firma(programa(), &pub_, &suplantado.texto(), &firma),
            Veredicto::Denegada,
            "{suplantado:?}"
        );
    }
}

/// T3.1 con el firmador real (C3, decision 1): con la clave desechable sin
/// frase como clave de firma, `ClaveSinProteger` sin llegar a firmar (lo
/// decide `ssh-keygen -y` con una frase al azar); y fuera de Windows,
/// `NoDisponible` antes de mirar la clave.
#[test]
fn el_firmador_real_se_niega_con_una_clave_sin_proteger() {
    let f = Fixture::nueva("presencia-sin-proteger");
    let clave = f.clave_ssh();
    let real = FirmaSsh {
        programa: PathBuf::from("ssh-keygen"),
        privada: Some(clave),
        es_windows: true,
    };
    assert_eq!(real.proteccion(), Some(presencia::Proteccion::SinProteger));
    assert_eq!(real.confirmar(&desafio()), Veredicto::ClaveSinProteger);
    let fuera = FirmaSsh {
        es_windows: false,
        ..real
    };
    assert_eq!(fuera.confirmar(&desafio()), Veredicto::NoDisponible);
}

/// H1 de la ronda 1 (C3, decision 1): una clave con frase fuera del agente
/// es `Frase`, pero no vale como confirmacion del SO (la frase la puede
/// contestar un askpass de quien lanza la orden): `ClaveSinProteger` sin
/// llegar a firmar.
#[test]
fn una_clave_con_frase_no_vale_como_confirmacion() {
    let f = Fixture::nueva("presencia-frase");
    let clave = f.raiz.join("con-frase");
    ssh_keygen(
        &[
            "-q",
            "-t",
            "ed25519",
            "-N",
            "frase-de-prueba",
            "-C",
            "frase",
            "-f",
        ],
        &clave,
    );
    let real = FirmaSsh {
        programa: PathBuf::from("ssh-keygen"),
        privada: Some(clave),
        es_windows: true,
    };
    assert_eq!(real.proteccion(), Some(presencia::Proteccion::Frase));
    assert_eq!(real.confirmar(&desafio()), Veredicto::ClaveSinProteger);
}

/// H5 y H6 de la ronda 2 (C3): `firmar` lanza su `ssh-keygen` con el
/// entorno vaciado salvo la lista blanca. Un «ssh-keygen» falso vuelca su
/// entorno: no llega nada del proceso que no este en la lista (las
/// `CARGO_*` que pone `cargo test`, y con ellas cualquier `SSH_SK_HELPER` o
/// `SSH_ASKPASS` que hubiera), y si llega lo de la lista (control positivo).
#[test]
fn firmar_no_hereda_el_entorno_del_proceso() {
    assert!(
        std::env::var_os("CARGO_PKG_NAME").is_some(),
        "cargo test pone CARGO_PKG_NAME: sin ella el test no prueba nada"
    );
    let f = Fixture::nueva("presencia-entorno");
    let volcado = f.raiz.join("entorno.txt");
    let falso = if cfg!(windows) {
        let p = f.raiz.join("ssh-keygen-falso.cmd");
        std::fs::write(&p, format!("@set > \"{}\"\r\n", volcado.display())).unwrap();
        p
    } else {
        let p = f.raiz.join("ssh-keygen-falso");
        std::fs::write(&p, format!("#!/bin/sh\nenv > \"{}\"\n", volcado.display())).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        p
    };
    let clave = f.clave_ssh();
    let r = firmar(&falso, &clave, &desafio().texto(), NAMESPACE);
    assert!(r.is_err(), "el falso no firma: {r:?}");
    let entorno = std::fs::read_to_string(&volcado).expect("el falso no corrio");
    let mayus = entorno.to_uppercase();
    assert!(!mayus.contains("CARGO_PKG_NAME"), "{entorno}");
    assert!(!mayus.contains("SSH_SK_HELPER"), "{entorno}");
    let esperada = if cfg!(windows) {
        "SYSTEMROOT="
    } else {
        "HOME="
    };
    assert!(mayus.contains(esperada), "{entorno}");
}

/// H5 de la ronda 2: con el entorno limpio, el `ssh-keygen` del sistema
/// (Windows) sigue firmando y verificando, con una clave desechable sin
/// frase (la firma no necesita `-sk`). Sin el OpenSSH del sistema no hay
/// nada que comprobar.
#[test]
fn el_ssh_keygen_del_sistema_firma_con_el_entorno_limpio() {
    let sistema = Path::new(presencia::SSH_KEYGEN_SISTEMA);
    if !cfg!(windows) || !sistema.is_file() {
        return;
    }
    let f = Fixture::nueva("presencia-sistema");
    let clave = f.clave_ssh();
    let texto = desafio().texto();
    let firma = firmar(sistema, &clave, &texto, NAMESPACE).unwrap();
    assert_eq!(
        veredicto_de_firma(sistema, &publica(&clave), &texto, &firma),
        Veredicto::Concedida(presencia::Firma(firma.clone()))
    );
}

/// Prueba manual de Carlos (parada 2, testing A7): el firmador real con su
/// clave `ecdsa-sk` y Windows Hello. Saca el dialogo de Hello; aceptarlo da
/// `Concedida`, cancelarlo `Denegada`. No corre en la verificacion.
#[test]
#[ignore = "manual: Windows Hello, prueba de Carlos"]
fn manual_windows_hello_concede_con_el_gesto() {
    let dir = std::env::current_dir().unwrap();
    let real = FirmaSsh::del_sistema(&tc2::git::Git::nuevo(), &dir);
    assert_eq!(real.proteccion(), Some(presencia::Proteccion::Fido));
    let v = real.confirmar(&desafio());
    assert!(matches!(v, Veredicto::Concedida(_)), "{v:?}");
}
