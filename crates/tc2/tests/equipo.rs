//! F9-4 (TASK-066): el flujo con tres personas a la vez (ana, beto y carla)
//! sobre el mismo remoto, como un unico recorrido acumulado: cada fase deja
//! el estado sobre el que trabaja la siguiente y, tras cada una, las tres ven
//! el mismo tablero. El remoto es el bare de la fixture servido por el «ssh»
//! falso (`comun::remoto`); las identidades son de cache (limite declarado en
//! la tarea: no hay tres usuarios reales de plataforma).
//!
//! La simultaneidad se exige, no se supone: el «ssh» apunta cada intento de
//! publicar y lo retrasa 1 s, y cada fase falla si no observa la carrera
//! (un push de mas, un reintento o un `agotada`).

#![allow(clippy::panic, clippy::expect_used, clippy::unwrap_used)]

mod comun;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use comun::remoto::Preparar;
use comun::{Fixture, a_la_vez, claves_json, correr, sin_hora, valor};

/// `personas.yml` con las tres personas del recorrido.
const PERSONAS: &str = "---\npersonas:\n  - {id: 1001, login: \"ana\"}\n  - {id: 1002, login: \"beto\"}\n  - {id: 1003, login: \"carla\"}\n";

/// El remoto, las tres personas (login y clon) y el registro de pushes.
struct Equipo {
    f: Fixture,
    bare: PathBuf,
    personas: [(&'static str, PathBuf); 3],
    registro: PathBuf,
}

/// Lo que dijo una orden: quien, codigo, linea de contrato y stderr.
#[derive(Debug)]
struct Dicho {
    login: &'static str,
    codigo: Option<i32>,
    linea: String,
    err: String,
}

impl Equipo {
    fn nuevo() -> Self {
        let f = Fixture::en_target("equipo");
        let (bare, a, [b, c]) = f.equipo(
            &Preparar {
                personas: PERSONAS,
                ..Default::default()
            },
            [(1002, "beto"), (1003, "carla")],
        );
        let registro = f.raiz.join("pushes.log");
        Self {
            f,
            bare,
            personas: [("ana", a), ("beto", b), ("carla", c)],
            registro,
        }
    }

    /// Intentos de publicar apuntados hasta ahora.
    fn pushes(&self) -> usize {
        std::fs::read_to_string(&self.registro)
            .map(|s| s.lines().count())
            .unwrap_or(0)
    }

    /// `tc2 <args>` de `login` desde su clon, con el «ssh» que registra.
    fn tc2(&self, login: &'static str, dir: &Path, args: &[&str]) -> Dicho {
        let (codigo, linea, err) =
            correr(dir, self.f.entorno_ssh_con_registro(&self.registro), args);
        Dicho {
            login,
            codigo,
            linea,
            err,
        }
    }

    /// Los tres a la vez, cada uno con sus argumentos.
    fn a_la_vez(&self, args: [Vec<&str>; 3]) -> Vec<Dicho> {
        let entradas: Vec<_> = self.personas.iter().zip(args).collect();
        a_la_vez(entradas, |((login, dir), args)| self.tc2(login, dir, &args))
    }

    /// Fase altas: dos `new` con el mismo titulo y uno distinto, a la vez.
    /// Devuelve el ID del titulo unico.
    fn fase_altas(&self) -> String {
        let antes = self.pushes();
        let mut dichos = self.a_la_vez([
            vec!["new", "Mismo titulo"],
            vec!["new", "Mismo titulo"],
            vec!["new", "Revisar facturas de enero"],
        ]);
        let agotadas = dichos.iter().filter(|d| d.codigo == Some(5)).count();
        // `agotada` (5) es «reintenta, nada escrito»: se relanza en serie.
        for d in &mut dichos {
            for _ in 0..10 {
                if d.codigo != Some(5) {
                    break;
                }
                let titulo = if d.login == "carla" {
                    "Revisar facturas de enero"
                } else {
                    "Mismo titulo"
                };
                let dir = &self.personas.iter().find(|(l, _)| *l == d.login).unwrap().1;
                *d = self.tc2(d.login, dir, &["new", titulo]);
            }
        }
        for d in &dichos {
            assert_eq!(d.codigo, Some(0), "altas: {d:?}");
            assert!(d.linea.starts_with("new ok "), "altas: {d:?}");
        }
        // Tres IDs y tres ramas distintos, y lo publicado es lo dicho.
        let ids: BTreeSet<&str> = dichos
            .iter()
            .map(|d| valor(&d.linea, "id").unwrap())
            .collect();
        let esperados: BTreeSet<&str> = ["TASK-001", "TASK-002", "TASK-003"].into();
        assert_eq!(ids, esperados, "altas: {dichos:?}");
        let mut ramas = BTreeSet::new();
        for d in &dichos {
            let (id, rama) = (
                valor(&d.linea, "id").unwrap(),
                valor(&d.linea, "rama").unwrap(),
            );
            let md = self.f.publicado(&self.bare, &format!("{id}/tarea.md"));
            assert!(md.contains(&format!("\nrama: \"{rama}\"\n")), "altas: {md}");
            ramas.insert(rama);
        }
        assert_eq!(ramas.len(), 3, "altas: {dichos:?}");
        // Un solo aviso de duplicado: el del segundo «Mismo titulo».
        let avisados: Vec<&Dicho> = dichos
            .iter()
            .filter(|d| valor(&d.linea, "parecidas").is_some())
            .collect();
        assert_eq!(avisados.len(), 1, "altas: {dichos:?}");
        assert_ne!(avisados[0].login, "carla", "altas: {dichos:?}");
        assert!(avisados[0].err.contains("(duplicado)"), "altas: {dichos:?}");
        // La carrera ocurrio: algun push rechazado y reintentado.
        let pushes = self.pushes() - antes;
        let reintentos = dichos
            .iter()
            .filter(|d| valor(&d.linea, "intentos").is_some_and(|n| n != "1"))
            .count();
        assert!(
            pushes > 3 && (reintentos > 0 || agotadas > 0),
            "altas: sin carrera observada (pushes={pushes}, reintentos={reintentos}, agotadas={agotadas}): {dichos:?}"
        );
        let carla = dichos.iter().find(|d| d.login == "carla").unwrap();
        valor(&carla.linea, "id").unwrap().to_owned()
    }

    /// Fase toma: los tres `start <id>` a la vez; solo uno la toma.
    fn fase_toma(&self, id: &str) {
        let antes = self.pushes();
        let dichos = self.a_la_vez([vec!["start", id], vec!["start", id], vec!["start", id]]);
        let ok: Vec<&Dicho> = dichos.iter().filter(|d| d.codigo == Some(0)).collect();
        assert_eq!(ok.len(), 1, "toma: {dichos:?}");
        let ganador = ok[0].login;
        assert!(
            ok[0].linea.starts_with(&format!("start ok id={id} ")),
            "toma: {dichos:?}"
        );
        for d in dichos.iter().filter(|d| d.login != ganador) {
            assert_eq!(d.codigo, Some(3), "toma: {d:?}");
            assert!(
                d.linea.starts_with(&format!("start rechazada id={id} ")),
                "toma: {d:?}"
            );
            assert_eq!(valor(&d.linea, "motivo"), Some("tomada"), "toma: {d:?}");
            assert_eq!(valor(&d.linea, "asignado"), Some(ganador), "toma: {d:?}");
        }
        let md = self.f.publicado(&self.bare, &format!("{id}/tarea.md"));
        let n = 1001
            + self
                .personas
                .iter()
                .position(|(l, _)| *l == ganador)
                .unwrap();
        assert!(
            md.contains(&format!(
                "\nasignado_a: {{id: {n}, login: \"{ganador}\"}}\n"
            )),
            "toma: {md}"
        );
        // La carrera ocurrio: algun perdedor llego a publicar y se le rechazo.
        let pushes = self.pushes() - antes;
        assert!(
            pushes >= 2,
            "toma: sin carrera observada (pushes={pushes}): {dichos:?}"
        );
    }

    /// Tras `fase`, `board`, `status` y `roadmap` (JSON) iguales en los tres
    /// clones salvo la hora de sincronizacion, sin `fetch` del arnes, y con
    /// el `commit=` de la rama de estado del bare.
    fn tablero_igual(&self, fase: &str) {
        let punta = self.f.punta(&self.bare);
        for args in [
            ["board", "--sin-plataforma", "--json"].as_slice(),
            ["status", "--json"].as_slice(),
            ["roadmap", "--json"].as_slice(),
        ] {
            let vistas: Vec<(&str, String)> = self
                .personas
                .iter()
                .map(|(login, dir)| {
                    let (c, out, err) = correr(dir, self.f.entorno_ssh(), args);
                    assert_eq!(c, Some(0), "{fase} {login} {args:?}: {out} {err}");
                    let commit = claves_json(&out)["commit"].as_str().unwrap().to_owned();
                    assert_eq!(commit, punta[..12], "{fase} {login} {args:?}: {out}");
                    (*login, sin_hora(&out))
                })
                .collect();
            for (login, vista) in &vistas[1..] {
                assert_eq!(
                    vista, &vistas[0].1,
                    "{fase} {args:?}: {login} no ve lo mismo que {}",
                    vistas[0].0
                );
            }
        }
    }
}

/// C1-C3 de TASK-066b: altas a la vez, toma a la vez y el mismo tablero en
/// los tres clones tras cada fase.
#[test]
fn recorrido_de_tres_personas() {
    let e = Equipo::nuevo();
    let unica = e.fase_altas();
    e.tablero_igual("altas");
    e.fase_toma(&unica);
    e.tablero_igual("toma");
}
