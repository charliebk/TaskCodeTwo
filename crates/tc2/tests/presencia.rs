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
    self, Confirmador, Desafio, FirmaSsh, NAMESPACE, Veredicto, firmantes, firmar,
    veredicto_de_firma,
};

fn programa() -> &'static Path {
    Path::new("ssh-keygen")
}

fn desafio() -> Desafio {
    Desafio::nuevo(
        "approve",
        "TASK-001",
        "ce013625030ba8dba906f756967f9e9ca394464a",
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
