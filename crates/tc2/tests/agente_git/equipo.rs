//! TASK-066d (F9-4 contra la plataforma real): tres clones del repo de
//! pruebas, cada uno con la identidad del agente, lanzan el binario `tc2` a
//! la vez contra la rama de estado del remoto real.
//!
//! La carrera no se supone: un hook `pre-push` en cada clon apunta el intento
//! en un registro y espera 2 s antes de enviar el pack (git ya leyo las
//! referencias del remoto), asi que los tres preparan su commit sobre la
//! misma punta y el remoto rechaza a los que llegan tarde. El recorrido falla
//! si el registro no muestra la carrera.

use std::collections::BTreeSet;
use std::path::PathBuf;

use super::{Clon, clonar};
use crate::comun::{a_la_vez, correr, hasta_no_agotada, valor};
use tc2::git::Git;
use tc2::identidad;
use tc2::plataforma::{AutorGit, CredencialesFijas, Proveedor, Rol, Secreto};

/// Lo que dijo una orden: codigo, linea de contrato y stderr.
#[derive(Debug)]
pub struct Dicho {
    pub codigo: Option<i32>,
    pub linea: String,
    pub err: String,
}

/// Tres clones del agente contra el remoto real y el registro de pushes.
pub struct EquipoReal {
    clones: [Clon; 3],
    registro: PathBuf,
    sufijo: String,
}

impl EquipoReal {
    /// Tres clones de `develop` de `remoto` (`url` y prefijo de la cabecera)
    /// con el `token` y el `autor` del agente, cada uno con el hook que
    /// registra sus pushes.
    pub fn nuevo(
        proveedor: Proveedor,
        remoto: (&str, &str),
        token: &Secreto,
        autor: &AutorGit,
        sufijo: &str,
    ) -> Self {
        let clones = ["a", "b", "c"].map(|n| {
            let nombre = format!("e2e-equipo-{n}-{sufijo}");
            clonar(proveedor, remoto, token, autor, "develop", &nombre)
        });
        let registro = clones[0].raiz().join("pushes.log");
        let ruta = registro.to_string_lossy().replace('\\', "/");
        for c in &clones {
            let hook = format!("#!/bin/sh\necho push >> \"{ruta}\"\nsleep 2\nexit 0\n");
            std::fs::write(c.dir.join(".git/hooks/pre-push"), hook).unwrap();
        }
        Self {
            clones,
            registro,
            sufijo: sufijo.to_owned(),
        }
    }

    /// Intentos de publicar apuntados por el hook hasta ahora.
    pub fn pushes(&self) -> usize {
        std::fs::read_to_string(&self.registro)
            .map(|s| s.lines().count())
            .unwrap_or(0)
    }

    /// `tc2 <args>` desde el clon `i`, sin terminal (el agente).
    pub fn tc2(&self, i: usize, args: &[&str]) -> Dicho {
        let c = &self.clones[i];
        let (codigo, linea, err) = correr(&c.dir, c.entorno(), args);
        Dicho { codigo, linea, err }
    }

    /// Los tres a la vez, cada uno con sus argumentos.
    pub fn a_la_vez(&self, args: [Vec<&str>; 3]) -> Vec<Dicho> {
        let entradas: Vec<_> = (0..3).zip(args).collect();
        a_la_vez(entradas, |(i, args)| self.tc2(i, &args))
    }

    /// `tc2 identidad` en el clon `i` por el camino de produccion, con un
    /// terminal y el token de la `persona`: la linea de contrato.
    pub fn identificar(&self, i: usize, persona: Secreto) -> String {
        let c = &self.clones[i];
        let g = Git::nuevo().con_entorno(c.entorno());
        let e = identidad::Entorno {
            dir: &c.dir,
            git: &g,
            tty: true,
            credenciales: Box::new(CredencialesFijas::nuevas().con(Rol::Persona, persona)),
            ahora: tc2::fecha::ahora(),
        };
        identidad::orden(&[], e).linea()
    }

    /// `ruta` en la rama de estado del remoto, leida por git (sin `tc2`).
    pub fn publicado(&self, ruta: &str) -> String {
        let c = &self.clones[0];
        c.git(&c.dir, &["fetch", "-q", "origin", tc2::estado::RAMA]);
        c.git(&c.dir, &["show", &format!("FETCH_HEAD:{ruta}")])
    }

    /// El sha de la punta de la rama de estado en el remoto.
    pub fn punta(&self) -> String {
        let c = &self.clones[0];
        let r = format!("refs/heads/{}", tc2::estado::RAMA);
        let linea = c.git(&c.dir, &["ls-remote", "origin", &r]);
        linea
            .split_whitespace()
            .next()
            .unwrap_or_default()
            .to_owned()
    }
}

/// El recorrido de TASK-066d con el remoto real: una semilla en serie (la
/// rama de estado ya existe), tres `new` a la vez con tres IDs distintos
/// publicados y la carrera observada; despues la `persona` (token, id y
/// login de la API) se identifica en el clon `a` y `start` le asigna la
/// primera alta, con la fila `start` del agente. Devuelve el sha de la punta
/// de la rama de estado tras el `start`, para mirar su autor en la API.
pub fn recorrido(e: &EquipoReal, persona: Secreto, (id, login): (u64, &str)) -> String {
    let s = &e.sufijo;
    let semilla = format!("Semilla {s}");
    let d = hasta_no_agotada(
        e.tc2(0, &["new", &semilla]),
        |d| d.codigo,
        || e.tc2(0, &["new", &semilla]),
    );
    assert_eq!(d.codigo, Some(0), "semilla: {d:?}");
    let semilla = valor(&d.linea, "id").unwrap().to_owned();

    let titulos = ["a", "b", "c"].map(|n| format!("Alta {n} {s}"));
    let antes = e.pushes();
    let dichos = e.a_la_vez([0, 1, 2].map(|i| vec!["new", titulos[i].as_str()]));
    let agotadas = dichos.iter().filter(|d| d.codigo == Some(5)).count();
    let dichos: Vec<Dicho> = dichos
        .into_iter()
        .enumerate()
        .map(|(i, d)| hasta_no_agotada(d, |d| d.codigo, || e.tc2(i, &["new", &titulos[i]])))
        .collect();
    for d in &dichos {
        assert_eq!(d.codigo, Some(0), "altas: {d:?}");
        assert!(d.linea.starts_with("new ok "), "altas: {d:?}");
    }
    let ids: Vec<&str> = dichos
        .iter()
        .map(|d| valor(&d.linea, "id").unwrap())
        .collect();
    let distintos: BTreeSet<&str> = ids.iter().copied().collect();
    assert_eq!(distintos.len(), 3, "altas: {dichos:?}");
    assert!(!distintos.contains(semilla.as_str()), "altas: {dichos:?}");
    for (id, titulo) in ids.iter().zip(&titulos) {
        let md = e.publicado(&format!("{id}/tarea.md"));
        assert!(
            md.contains(titulo.as_str()),
            "altas: {id} sin publicar: {md}"
        );
    }
    let pushes = e.pushes() - antes;
    let reintentos = dichos
        .iter()
        .filter(|d| valor(&d.linea, "intentos").is_some_and(|n| n != "1"))
        .count();
    assert!(
        pushes > 3 && (reintentos > 0 || agotadas > 0),
        "altas: sin carrera observada (pushes={pushes}, reintentos={reintentos}, agotadas={agotadas}): {dichos:?}"
    );

    // Identidad real: la persona del token en el clon a, y `start` sin
    // terminal (el agente) le asigna la primera alta.
    let linea = e.identificar(0, persona);
    assert!(linea.starts_with("identidad ok "), "identidad: {linea}");
    assert_eq!(
        valor(&linea, "id"),
        Some(id.to_string().as_str()),
        "identidad: {linea}"
    );
    assert_eq!(valor(&linea, "login"), Some(login), "identidad: {linea}");
    let tarea = ids[0];
    let d = e.tc2(0, &["start", tarea]);
    assert_eq!(d.codigo, Some(0), "start: {d:?}");
    let md = e.publicado(&format!("{tarea}/tarea.md"));
    let asignado = format!("\nasignado_a: {{id: {id}, login: \"{login}\"}}\n");
    assert!(md.contains(&asignado), "start: sin {asignado:?}: {md}");
    let fila = md.lines().rev().find(|l| l.contains("| start |"));
    let fila = fila.unwrap_or_else(|| panic!("start: sin fila start: {md}"));
    assert!(
        fila.contains("| agente |"),
        "start: la fila no es del agente: {fila}"
    );
    e.punta()
}
