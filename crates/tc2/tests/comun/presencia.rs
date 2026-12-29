//! Dobles en proceso del camino confirmado (TASK-245): el [`Confirmador`],
//! la [`FuenteToken`] y el `resolver` de [`Confirmacion`], con un registro
//! unico y ordenado de lo que se pidio (testing A4 y A5 del plan). Ninguno
//! se elige por el entorno: los construye cada test.

use std::cell::RefCell;
use std::path::{Path, PathBuf};

use tc2::contrato::{Informe, Resultado};
use tc2::identidad::{Cuenta, Quien};
use tc2::plataforma::{Credenciales, Paso, Rol, Secreto};
use tc2::presencia::{self, Confirmador, Desafio, Firma, FuenteToken, Veredicto};

/// Token de `gh` que el resolver de prueba da por la persona.
pub const TOKEN_PERSONA: &str = "tok-persona";
/// Token de `gh` que el resolver de prueba da por el agente.
pub const TOKEN_AGENTE: &str = "tok-agente";

/// Lo que se pidio, en orden: `confirmar <verbo> <id> <version>` (en un
/// lote de TASK-246, `<id> <version>` por cada tarea en la misma linea),
/// `token` y `resolver`.
#[derive(Default)]
pub struct Registro(RefCell<Vec<String>>);

impl Registro {
    fn apuntar(&self, s: String) {
        self.0.borrow_mut().push(s);
    }

    /// Copia de lo apuntado.
    pub fn lineas(&self) -> Vec<String> {
        self.0.borrow().clone()
    }

    /// Cuantas lineas empiezan por `prefijo`.
    pub fn cuantas(&self, prefijo: &str) -> usize {
        self.0
            .borrow()
            .iter()
            .filter(|l| l.starts_with(prefijo))
            .count()
    }
}

fn confirmar_en(r: &Registro, d: &Desafio) {
    let mut l = format!("confirmar {}", d.verbo.nombre());
    for (id, v) in &d.tareas {
        l.push_str(&format!(" {id} {v}"));
    }
    r.apuntar(l);
}

/// Confirmador que da siempre `veredicto` (construido explicito por el
/// test) y, antes, corre `durante` (p. ej. cambiar el plan mientras la
/// persona confirma).
pub struct Fijo<'a> {
    pub veredicto: Veredicto,
    pub registro: &'a Registro,
    pub durante: Box<dyn Fn() + 'a>,
}

impl<'a> Fijo<'a> {
    /// Con `veredicto` y nada durante.
    pub fn nuevo(veredicto: Veredicto, registro: &'a Registro) -> Self {
        Self {
            veredicto,
            registro,
            durante: Box::new(|| {}),
        }
    }
}

impl Confirmador for Fijo<'_> {
    fn confirmar(&self, d: &Desafio) -> Veredicto {
        confirmar_en(self.registro, d);
        (self.durante)();
        self.veredicto.clone()
    }
}

/// Un veredicto concedido sin firma real (para los dobles que no firman).
pub fn concedida() -> Veredicto {
    Veredicto::Concedida(Firma("firma de prueba".to_owned()))
}

/// Confirmador que concede firmando el desafio de verdad con la clave
/// desechable `clave` (`ssh-keygen` del `PATH`) y verificandolo con
/// [`presencia::veredicto_de_firma`], como el real sin Windows Hello.
pub struct FirmaDesechable<'a> {
    pub clave: PathBuf,
    pub registro: &'a Registro,
}

impl Confirmador for FirmaDesechable<'_> {
    fn confirmar(&self, d: &Desafio) -> Veredicto {
        confirmar_en(self.registro, d);
        let programa = Path::new("ssh-keygen");
        let texto = d.texto();
        let firma = presencia::firmar(programa, &self.clave, &texto, presencia::NAMESPACE)
            .expect("firmar el desafio con la clave desechable");
        let publica = std::fs::read_to_string(format!("{}.pub", self.clave.display()))
            .expect("leer la publica");
        presencia::veredicto_de_firma(programa, &publica, &texto, &firma)
    }
}

/// Fuente de tokens que da, en orden, los de `tokens`.
pub struct Tokens<'a> {
    pub tokens: RefCell<Vec<&'static str>>,
    pub registro: &'a Registro,
}

impl<'a> Tokens<'a> {
    /// Con `tokens` en ese orden.
    pub fn de(tokens: &[&'static str], registro: &'a Registro) -> Self {
        Self {
            tokens: RefCell::new(tokens.iter().rev().copied().collect()),
            registro,
        }
    }
}

impl FuenteToken for Tokens<'_> {
    fn token_persona(&self) -> Result<Secreto, Informe> {
        self.registro.apuntar("token".to_owned());
        let t = self.tokens.borrow_mut().pop().expect("un token mas");
        Ok(Secreto::nuevo(t))
    }
}

/// El resolver de prueba: con [`TOKEN_PERSONA`] como token de la persona,
/// `cuenta` como persona; con [`TOKEN_AGENTE`], `cuenta` como agente; sin
/// el (p. ej. credenciales sin terminal) u otro, sin identidad.
pub fn resolver<'a>(
    registro: &'a Registro,
    cuenta: Cuenta,
) -> impl Fn(Box<dyn Credenciales>) -> Paso<Quien> + 'a {
    move |c: Box<dyn Credenciales>| {
        registro.apuntar("resolver".to_owned());
        let t = c.token(Rol::Persona);
        if t == Some(Secreto::nuevo(TOKEN_PERSONA)) {
            Ok(Quien::Persona(cuenta.clone()))
        } else if t == Some(Secreto::nuevo(TOKEN_AGENTE)) {
            Ok(Quien::Agente(cuenta.clone()))
        } else {
            Err(Informe::nuevo("identidad", Resultado::Rechazada).con("motivo", "identidad"))
        }
    }
}

/// Los veredictos que no conceden y el motivo de su linea (T1.1).
pub fn no_conceden() -> Vec<(Veredicto, &'static str)> {
    vec![
        (Veredicto::Denegada, "confirmacion"),
        (Veredicto::NoDisponible, "confirmacion-no-disponible"),
        (Veredicto::ClaveSinProteger, "clave-sin-proteger"),
        (
            Veredicto::Error("sin-clave-de-firma".to_owned()),
            "confirmacion",
        ),
    ]
}
