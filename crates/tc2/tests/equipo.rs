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
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use comun::plataforma::Apuntes;
use comun::remoto::{Preparar, como_persona_en, cuenta, editar, tocar, worktree};
use comun::terminar::{
    guardar_informe_verde, lanzar_como, mergear, pr_de, rellenar_resultado, revisar,
};
use comun::{
    CONFIG_REVISOR, Fixture, a_la_vez, claves_json, correr, hasta_no_agotada, sin_hora, valor,
};
use tc2::ciclo::dejar_en;
use tc2::contrato::{Informe, Resultado};
use tc2::identidad::Quien;
use tc2::plataforma::puertas;

/// `personas.yml` con las tres personas del recorrido.
const PERSONAS: &str = "---\npersonas:\n  - {id: 1001, login: \"ana\"}\n  - {id: 1002, login: \"beto\"}\n  - {id: 1003, login: \"carla\"}\n";

/// El remoto, las tres personas (login y clon) y el registro de pushes.
struct Equipo {
    f: Fixture,
    bare: PathBuf,
    personas: [(&'static str, PathBuf); 3],
    registro: PathBuf,
}

/// Un dia, en segundos.
const DIA: u64 = 86_400;

/// Lo que dejan las altas: la tarea del titulo unico (la que se disputa en
/// la toma) y las otras dos con su rama, por ID.
struct Altas {
    unica: String,
    otras: [(String, String); 2],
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
        // Revisor para `finish` y un dia sin actividad para el abandono.
        let config = format!("{CONFIG_REVISOR}dias_sin_actividad: 1\n");
        let (bare, a, [b, c]) = f.equipo(
            &Preparar {
                personas: PERSONAS,
                config: Some(&config),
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

    /// El clon de `login`.
    fn clon(&self, login: &str) -> &Path {
        &self.personas.iter().find(|(l, _)| *l == login).unwrap().1
    }

    /// `tc2 <args>` de `login` desde su clon, con el «ssh» que registra.
    fn tc2(&self, login: &'static str, dir: &Path, args: &[&str]) -> Dicho {
        Self::tc2_con(
            self.f.entorno_ssh_con_registro(&self.registro),
            login,
            dir,
            args,
        )
    }

    /// `tc2 <args>` de `login` fuera de una carrera (sin registro ni espera).
    fn en_serie(&self, login: &'static str, args: &[&str]) -> Dicho {
        Self::tc2_con(self.f.entorno_ssh(), login, self.clon(login), args)
    }

    fn tc2_con(
        entorno: Vec<(OsString, OsString)>,
        login: &'static str,
        dir: &Path,
        args: &[&str],
    ) -> Dicho {
        let (codigo, linea, err) = correr(dir, entorno, args);
        // TASK-231: con codigo 0 los avisos van por stdout tras la linea y
        // stderr queda vacio; `err` guarda los avisos (o el diagnostico).
        let err = if codigo == Some(0) {
            comun::avisos_persona(&linea, &err)
        } else {
            err
        };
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
    fn fase_altas(&self) -> Altas {
        let antes = self.pushes();
        let dichos = self.a_la_vez([
            vec!["new", "Mismo titulo"],
            vec!["new", "Mismo titulo"],
            vec!["new", "Revisar facturas de enero"],
        ]);
        let agotadas = dichos.iter().filter(|d| d.codigo == Some(5)).count();
        // `agotada` (5) es «reintenta, nada escrito»: se relanza en serie.
        let dichos: Vec<Dicho> = dichos
            .into_iter()
            .map(|d| {
                let login = d.login;
                let titulo = if login == "carla" {
                    "Revisar facturas de enero"
                } else {
                    "Mismo titulo"
                };
                hasta_no_agotada(
                    d,
                    |d| d.codigo,
                    || self.tc2(login, self.clon(login), &["new", titulo]),
                )
            })
            .collect();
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
        let mut otras: Vec<(String, String)> = dichos
            .iter()
            .filter(|d| d.login != "carla")
            .map(|d| {
                let id = valor(&d.linea, "id").unwrap().to_owned();
                (id, valor(&d.linea, "rama").unwrap().to_owned())
            })
            .collect();
        otras.sort();
        Altas {
            unica: valor(&carla.linea, "id").unwrap().to_owned(),
            otras: [otras.remove(0), otras.remove(0)],
        }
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

    /// Fase solape: ana trabaja en `x` (`src/x/a.rs`, publicado); beto, en
    /// `y`, toca otro fichero de la misma carpeta y luego el mismo: `start`
    /// le avisa primero de la carpeta y despues del fichero, con la tarea y
    /// `@ana`, sin dejar de salir 0 (F3-11, el aviso no bloquea).
    fn fase_solape(&self, (x, rama_x): (&str, &str), (y, rama_y): (&str, &str)) {
        for (login, id) in [("ana", x), ("beto", y)] {
            let d = self.en_serie(login, &["start", id]);
            assert_eq!(d.codigo, Some(0), "solape: {d:?}");
        }
        tocar(&self.f, self.clon("ana"), x, rama_x, &["src/x/a.rs"], true);
        let avisos = |d: &Dicho| -> Vec<String> {
            d.err
                .lines()
                .filter(|l| l.starts_with("aviso:"))
                .map(str::to_owned)
                .collect()
        };
        // Otro fichero de la misma carpeta: aviso de modulo.
        tocar(&self.f, self.clon("beto"), y, rama_y, &["src/x/b.rs"], true);
        let d = self.en_serie("beto", &["start", y]);
        assert_eq!(d.codigo, Some(0), "solape: {d:?}");
        assert_eq!(
            valor(&d.linea, "solape-modulos"),
            Some(format!("{x}:src/x").as_str()),
            "solape: {d:?}"
        );
        assert_eq!(valor(&d.linea, "solape-ficheros"), None, "solape: {d:?}");
        let a = avisos(&d);
        assert_eq!(a.len(), 1, "solape: {d:?}");
        for parte in [x, "@ana", "src/x"] {
            assert!(a[0].contains(parte), "solape: {d:?}");
        }
        // El mismo fichero: aviso de fichero.
        tocar(&self.f, self.clon("beto"), y, rama_y, &["src/x/a.rs"], true);
        let d = self.en_serie("beto", &["start", y]);
        assert_eq!(d.codigo, Some(0), "solape: {d:?}");
        assert_eq!(
            valor(&d.linea, "solape-ficheros"),
            Some(format!("{x}:src/x/a.rs").as_str()),
            "solape: {d:?}"
        );
        assert_eq!(
            valor(&d.linea, "solape-asignados"),
            Some(format!("{x}:@ana").as_str()),
            "solape: {d:?}"
        );
        let a = avisos(&d);
        assert_eq!(a.len(), 1, "solape: {d:?}");
        for parte in [x, "@ana", "src/x/a.rs"] {
            assert!(a[0].contains(parte), "solape: {d:?}");
        }
    }

    /// Fase abandono: pasado el dia sin actividad, carla, en un terminal, se
    /// reasigna `x` (de ana) y sigue en la misma rama con los commits de ana;
    /// ana ya no puede pedir su revision. Una tarea con `asignado_a` heredado
    /// de la 0.16 (texto libre) se reasigna sin esperar dias.
    fn fase_abandono(&self, (x, rama_x): (&str, &str)) {
        let de_ana = self.f.crudo(
            self.clon("ana"),
            &["rev-parse", &format!("refs/heads/{rama_x}")],
        );
        let de_ana = de_ana.trim();
        let carla = cuenta(1003, "carla");
        let out = como_persona_en(
            self.clon("carla"),
            self.f.entorno_ssh(),
            carla.clone(),
            tc2::fecha::ahora() + 2 * DIA,
            |e| dejar_en(e, x, Some("carla")),
        );
        assert!(
            out.starts_with(&format!("reasignar ok id={x} ")),
            "abandono: {out}"
        );
        assert_eq!(
            valor(&out, "asignado-anterior"),
            Some("ana"),
            "abandono: {out}"
        );
        let md = self.f.publicado(&self.bare, &format!("{x}/tarea.md"));
        assert!(
            md.contains("\nasignado_a: {id: 1003, login: \"carla\"}\n"),
            "abandono: {md}"
        );
        // carla sigue en la rama de ana.
        let d = self.en_serie("carla", &["start", x]);
        assert_eq!(d.codigo, Some(0), "abandono: {d:?}");
        let suya = self.f.crudo(
            self.clon("carla"),
            &["rev-parse", &format!("refs/heads/{rama_x}")],
        );
        assert_eq!(
            suya.trim(),
            de_ana,
            "abandono: la rama de carla no es la de ana"
        );
        assert!(worktree(self.clon("carla"), x).is_dir(), "abandono");
        // ana ya no la lleva: su `review` se rechaza sin escribir.
        let antes = self.f.punta(&self.bare);
        let d = self.en_serie("ana", &["review", x]);
        assert_eq!(d.codigo, Some(3), "abandono: {d:?}");
        assert_eq!(
            valor(&d.linea, "motivo"),
            Some("de-otra-persona"),
            "abandono: {d:?}"
        );
        assert_eq!(
            valor(&d.linea, "asignado"),
            Some("carla"),
            "abandono: {d:?}"
        );
        assert_eq!(
            self.f.punta(&self.bare),
            antes,
            "abandono: review de ana escribio"
        );
        // Tarea heredada de la 0.16: `asignado_a` de texto libre.
        let d = self.en_serie("carla", &["new", "Tarea heredada"]);
        assert_eq!(d.codigo, Some(0), "abandono: {d:?}");
        let h = valor(&d.linea, "id").unwrap().to_owned();
        // Con actividad de hoy en su rama publicada: con un login, el umbral
        // de dias la frenaria (`activa`); heredada, no.
        let rama_h = valor(&d.linea, "rama").unwrap();
        let destino = format!("origin/develop:refs/heads/{rama_h}");
        self.f
            .git_ssh(self.clon("carla"), &["push", "-q", "origin", &destino]);
        editar(
            &self.f,
            self.clon("carla"),
            &h,
            "asignado_a: null",
            "asignado_a: \"ana@x.com\"",
        );
        let out = como_persona_en(
            self.clon("carla"),
            self.f.entorno_ssh(),
            carla,
            tc2::fecha::ahora(),
            |e| dejar_en(e, &h, Some("carla")),
        );
        assert!(
            out.starts_with(&format!("reasignar ok id={h} ")),
            "abandono: {out}"
        );
        assert_eq!(
            valor(&out, "asignado-anterior"),
            Some("ana@x.com"),
            "abandono: {out}"
        );
        // Solo ana ve `x` entre las que ya no son suyas.
        for (login, dir) in &self.personas {
            let (c, out, err) = correr(dir, self.f.entorno_ssh(), &["status", "--json"]);
            assert_eq!(c, Some(0), "abandono {login}: {out} {err}");
            let ya_no = &claves_json(&out)["ya-no-tuyas"];
            if *login == "ana" {
                assert_eq!(*ya_no, serde_json::json!([x]), "abandono {login}: {out}");
            } else {
                assert!(
                    ya_no.is_null() || *ya_no == serde_json::json!([]),
                    "abandono {login}: {out}"
                );
            }
        }
    }

    /// Fase merge: `y` (beto) se integra con las puertas en verde; despues,
    /// `x` (carla) con un check en rojo sale `rechazada` sin merge ni
    /// escritura (F7-1, merge solo con puertas).
    fn fase_merge(&self, (x, rama_x): (&str, &str), (y, rama_y): (&str, &str)) {
        let g = self.f.git_remoto();
        for (login, n, id) in [("beto", 1002, y), ("carla", 1003, x)] {
            let quien = Quien::Agente(cuenta(n, login));
            revisar(&g, self.clon(login), id, &quien);
            rellenar_resultado(&self.f, self.clon(login), id);
            let wt = worktree(self.clon(login), id);
            guardar_informe_verde(&self.f, &g, self.clon(login), &wt, id, &quien);
        }
        // T1 = y, en verde.
        let wt_y = worktree(self.clon("beto"), y);
        let doble = Rc::new(Apuntes {
            abiertos: vec![pr_de(&self.f, &wt_y)],
            puertas: Some(Informe::nuevo(puertas::ESTADO_PUERTAS, Resultado::Ok)),
            mergear: Some(mergear(
                &self.f,
                &self.bare,
                "plataforma-y",
                (rama_y, "develop"),
                "merge y",
            )),
            ..Apuntes::default()
        });
        // TASK-285: `finish` solo lo cierra la persona.
        let beto = || Ok(Quien::Persona(cuenta(1002, "beto")));
        let i = lanzar_como(&g, self.clon("beto"), &beto, &doble, |e| {
            tc2::terminar::terminar_en(e, y).0
        });
        assert_eq!(i.resultado, Resultado::Ok, "merge: {}", i.linea());
        assert_eq!(doble.merges.borrow().len(), 1, "merge: {}", i.linea());
        let en_develop = |rama: &str| {
            comun::git::git_intento(
                &self.bare,
                &self.f.entorno(),
                &["merge-base", "--is-ancestor", rama, "develop"],
            )
            .status
            .success()
        };
        assert!(en_develop(rama_y), "merge: y no esta en develop");
        // T2 = x, con un check en rojo.
        let wt_x = worktree(self.clon("carla"), x);
        let antes = self.f.punta(&self.bare);
        let doble = Rc::new(Apuntes {
            abiertos: vec![pr_de(&self.f, &wt_x)],
            puertas: Some(
                Informe::nuevo(puertas::ESTADO_PUERTAS, Resultado::Rechazada)
                    .con("motivo", "check-rojo")
                    .con_lista("checks", vec!["verificacion".to_owned()]),
            ),
            ..Apuntes::default()
        });
        let carla = || Ok(Quien::Persona(cuenta(1003, "carla")));
        let i = lanzar_como(&g, self.clon("carla"), &carla, &doble, |e| {
            tc2::terminar::terminar_en(e, x).0
        });
        assert_eq!(i.resultado, Resultado::Rechazada, "merge: {}", i.linea());
        assert_eq!(
            i.valor("motivo"),
            Some("check-rojo"),
            "merge: {}",
            i.linea()
        );
        assert!(doble.merges.borrow().is_empty(), "merge: {}", i.linea());
        assert!(!en_develop(rama_x), "merge: x entro en develop");
        assert_eq!(
            self.f.punta(&self.bare),
            antes,
            "merge: escribio con el check en rojo"
        );
        let md = self.f.publicado(&self.bare, &format!("{x}/tarea.md"));
        assert!(md.contains("\nestado: \"en-revision\"\n"), "merge: {md}");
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
                    let mut v: serde_json::Value = serde_json::from_str(&out).unwrap();
                    let commit = v["claves"]["commit"].as_str().unwrap().to_owned();
                    assert_eq!(commit, punta[..12], "{fase} {login} {args:?}: {out}");
                    // `ya-no-tuyas` es de cada clon (las que dejo de llevar).
                    if let Some(c) = v["claves"].as_object_mut() {
                        c.remove("ya-no-tuyas");
                    }
                    // Los avisos para la persona tambien (TASK-231): son de
                    // cada clon (`ya no es tuya`, `tareas/` con cambios...).
                    if let Some(o) = v.as_object_mut() {
                        o.remove(tc2::AVISOS_PERSONA);
                    }
                    (*login, sin_hora(&v.to_string()))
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

/// TASK-066b (altas a la vez, toma a la vez) y TASK-066c (solape,
/// abandono y reasignacion, merge solo con puertas), con el mismo tablero en
/// los tres clones tras cada fase.
#[test]
fn recorrido_de_tres_personas() {
    let e = Equipo::nuevo();
    let altas = e.fase_altas();
    e.tablero_igual("altas");
    e.fase_toma(&altas.unica);
    e.tablero_igual("toma");
    // ana lleva la mas baja de las otras (x) y beto la mas alta (y).
    let [(x, rama_x), (y, rama_y)] = &altas.otras;
    let (x, y) = ((x.as_str(), rama_x.as_str()), (y.as_str(), rama_y.as_str()));
    e.fase_solape(x, y);
    e.tablero_igual("solape");
    e.fase_abandono(x);
    e.tablero_igual("abandono");
    e.fase_merge(x, y);
    e.tablero_igual("merge");
}
