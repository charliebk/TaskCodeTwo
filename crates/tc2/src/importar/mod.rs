//! `tc2 import` (F3-2, RF-02): alta en bloque desde un fichero de
//! planificacion, con dependencias e hito (el sprint, D2 de TASK-029).
//!
//! - [`fichero`] lee el fichero (puro: limites, formato, claves y ciclos).
//! - [`Importar`] es **una sola** [`Operacion`] sobre la transaccion de F2-3:
//!   un commit, un push y N IDs consecutivos (ADR F1-2, punto 3). Comparte
//!   con `new` el nucleo [`crate::alta`] (reserva, rama y parecidas).
//!
//! Idempotencia (D1): cada tarea importada guarda `lote: "<lote>/<clave>"`.
//! Al repetir el import se crean solo las entradas cuya clave no esta; las
//! que ya estan no se actualizan (un import no sincroniza) y salen en
//! `existentes=`. Si no falta ninguna, `sin-cambios` sin commit.
//!
//! Dependencias: una clave del fichero se resuelve al ID de su entrada (la
//! nueva o la ya importada); un `TASK-NNN` tiene que existir en el estado
//! fresco del intento. Una referencia que no existe da `uso` (2): el fallo
//! es del fichero, y no se escribe nada.
//!
//! `--simular` («plan como dato», como `init` y `desinstalar`) calcula el
//! mismo plan con la misma [`Operacion`] sobre el estado que el clon ya
//! conoce: sin `fetch` ni transaccion, asi que no cambia ni un byte en local
//! ni en el remoto. `base=` dice sobre que commit se calculo; si otro clon
//! publico despues, los IDs reales pueden ser otros.

pub mod fichero;

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::alta::{self, Parecida};
use crate::contrato::{Informe, Resultado, Valor, corto};
use crate::estado::{self, Cambio, Catalogo, Estado, Fallo, Operacion};
use crate::git;
use crate::i18n::Mensaje;
use crate::i18n::catalogo::cli as txt_cli;
use crate::i18n::catalogo::importar as txt;
use crate::lectura::{TextosDeFichero, fichero_o_uso};
use crate::tarea::texto::{Parecido, parecido};
use fichero::{EntradaLote, ErrorLote, Limites};

/// Nombre de la operacion y de la orden.
pub const NOMBRE: &str = "import";

/// Lo que hace (o haria) un import sobre un estado.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Plan {
    /// IDs que se crean, en el orden del fichero.
    pub creadas: Vec<String>,
    /// IDs de las entradas que ya estaban importadas, en el orden del
    /// fichero.
    pub existentes: Vec<String>,
    /// Tareas abiertas (de fuera del lote) con un titulo parecido.
    pub parecidas: Vec<Parecida>,
    /// Tareas descartadas de las que depende alguna creada (TASK-120).
    pub descartadas: Vec<String>,
}

/// Alta en bloque de las entradas de un lote.
#[derive(Debug)]
pub struct Importar {
    lote: String,
    sprint: u32,
    entradas: Vec<EntradaLote>,
    fecha: String,
    ocupados: BTreeSet<u32>,
    plan: RefCell<Option<Plan>>,
    /// (referencia, linea) de la dependencia externa que no existe en el
    /// ultimo intento: `Fallo` no lleva claves (TASK-120).
    rechazo: RefCell<Option<(String, usize)>>,
    ahora: u64,
    commits: crate::estimacion::Commits,
    sin_cabecera: bool,
}

impl Importar {
    /// Import de `entradas` con el nombre de lote `lote`, en `sprint`.
    pub fn nuevo(lote: &str, sprint: u32, entradas: Vec<EntradaLote>) -> Self {
        Self {
            lote: lote.to_owned(),
            sprint,
            entradas,
            fecha: crate::fecha::hoy(),
            ocupados: BTreeSet::new(),
            plan: RefCell::new(None),
            rechazo: RefCell::new(None),
            ahora: crate::fecha::ahora(),
            commits: crate::estimacion::Commits::vacios(),
            sin_cabecera: false,
        }
    }

    /// IDs con rama (`git::ids_con_rama`), como en `new` (F2-4b).
    #[must_use]
    pub fn con_ocupados(mut self, ocupados: BTreeSet<u32>) -> Self {
        self.ocupados = ocupados;
        self
    }

    /// Los commits de `develop` para la estimacion de cada tarea (F3-13).
    #[must_use]
    pub fn con_commits(mut self, commits: crate::estimacion::Commits) -> Self {
        self.commits = commits;
        self
    }

    /// El lote sale del nombre del fichero (sin `lote:` en la cabecera):
    /// una tarea de otro lote con la misma clave y el titulo plegado igual
    /// (sin mayusculas, tildes ni signos) tambien cuenta como importada, y
    /// renombrar el fichero no duplica (TASK-120, D2). Riesgo aceptado: una
    /// entrada de otro plan con esa clave y ese titulo plegado cuenta como
    /// existente sin ningun aviso.
    #[must_use]
    pub fn sin_cabecera(mut self) -> Self {
        self.sin_cabecera = true;
        self
    }

    /// El plan del ultimo intento.
    pub fn plan(&self) -> Option<Plan> {
        self.plan.borrow().clone()
    }

    fn lote_de(&self, e: &EntradaLote) -> String {
        format!("{}/{}", self.lote, e.clave)
    }
}

impl Operacion for Importar {
    fn nombre(&self) -> &str {
        NOMBRE
    }
    fn anotacion(&self) -> String {
        format!("{NOMBRE}|{}|{}", self.lote, self.entradas.len())
    }
    fn exige_red(&self) -> bool {
        // Reserva IDs: sin red falla, nunca queda pendiente (F1-2 D2b).
        true
    }
    fn aplicar(&self, estado: &dyn Estado) -> Result<Vec<Cambio>, Fallo> {
        let rutas = estado.rutas();
        // Una sola lectura de los `tarea.md` y un solo historico para todo
        // el lote (F3-13).
        let leidas = crate::estado::tareas(estado, &rutas)?;
        *self.rechazo.borrow_mut() = None;
        // Un `tarea.md` de tarea que no se lee podria ser una ya importada:
        // sin el, se volveria a crear (TASK-120, D3). Todo o nada.
        if let Some((r, _)) = leidas
            .iter()
            .find(|(r, d)| d.is_err() && alta::numero(r).is_some())
        {
            return Err(Fallo::rechazada(
                "tarea-ilegible",
                Mensaje::nuevo(&txt::TAREA_ILEGIBLE).con("ruta", r.as_str()),
            ));
        }
        let historico = crate::estimacion::historico(&leidas, &self.commits);
        let tareas = alta::de_formato2(&leidas);
        let prefijo = format!("{}/", self.lote);
        let del_lote = |t: &crate::tarea::Tarea| {
            t.lote
                .as_deref()
                .and_then(|l| l.strip_prefix(&prefijo))
                .map(str::to_owned)
        };
        // Clave → ID de lo ya importado de este lote (la primera si hubiera
        // dos con la misma clave, puestas a mano).
        let mut mapa: BTreeMap<String, String> = BTreeMap::new();
        for t in &tareas {
            if let Some(c) = del_lote(t) {
                mapa.entry(c).or_insert_with(|| t.id.clone());
            }
        }
        // Sin cabecera, la segunda via: misma clave en cualquier lote y
        // titulo plegado igual, `Parecido::Duplicado` (TASK-120, D2).
        let mut renombradas: BTreeSet<String> = BTreeSet::new();
        if self.sin_cabecera {
            for e in &self.entradas {
                if mapa.contains_key(&e.clave) {
                    continue;
                }
                let fin = format!("/{}", e.clave);
                if let Some(t) = tareas.iter().find(|t| {
                    t.lote.as_deref().is_some_and(|l| l.ends_with(&fin))
                        && parecido(&e.titulo, &t.titulo) == Some(Parecido::Duplicado)
                }) {
                    mapa.insert(e.clave.clone(), t.id.clone());
                    renombradas.insert(t.id.clone());
                }
            }
        }
        let (existentes, faltan): (Vec<&EntradaLote>, Vec<&EntradaLote>) = self
            .entradas
            .iter()
            .partition(|e| mapa.contains_key(&e.clave));
        let existentes: Vec<String> = existentes
            .iter()
            .filter_map(|e| mapa.get(&e.clave).cloned())
            .collect();
        let ids = alta::reservar(&rutas, &self.ocupados, faltan.len())?;
        for (e, id) in faltan.iter().zip(&ids) {
            mapa.insert(e.clave.clone(), alta::formato_id(*id));
        }
        let mut entradas = Vec::with_capacity(faltan.len());
        for e in &faltan {
            let mut en = e.entrada(self.sprint);
            en.lote = Some(self.lote_de(e));
            for d in &e.dependencias {
                let id = match mapa.get(d) {
                    Some(id) => id.clone(),
                    None if rutas.iter().any(|r| *r == format!("{d}/tarea.md")) => d.clone(),
                    None => {
                        *self.rechazo.borrow_mut() = Some((d.clone(), e.linea));
                        return Err(Fallo::rechazada(
                            alta::REFERENCIA_INEXISTENTE,
                            Mensaje::nuevo(&txt::EXTERNA_INEXISTENTE)
                                .con("linea", e.linea.to_string())
                                .con("referencia", d.as_str())
                                .con("clave", e.clave.as_str()),
                        ));
                    }
                };
                en.dependencias.push(id);
            }
            entradas.push(en);
        }
        let descartadas = alta::descartadas(&tareas, entradas.iter().flat_map(|e| &e.dependencias));
        // Las del propio lote no cuentan como parecidas: son el mismo plan.
        let fuera: Vec<crate::tarea::Tarea> = tareas
            .into_iter()
            .filter(|t| del_lote(t).is_none() && !renombradas.contains(&t.id))
            .collect();
        let a = alta::altas(
            &fuera,
            &ids,
            &entradas,
            &self.fecha,
            &alta::Calculo {
                historico: &historico,
                ahora: self.ahora,
            },
        )?;
        *self.plan.borrow_mut() = Some(Plan {
            creadas: ids.iter().map(|n| alta::formato_id(*n)).collect(),
            existentes,
            parecidas: a.parecidas,
            descartadas,
        });
        Ok(a.cambios)
    }
}

/// Opciones de la orden (sin `--json`).
#[derive(Debug, Clone, PartialEq, Eq)]
struct Opciones {
    simular: bool,
    sprint: Option<u32>,
    fichero: String,
}

fn uso(motivo: &str) -> Informe {
    Informe::nuevo(NOMBRE, Resultado::Uso)
        .con("motivo", motivo)
        .diagnostico(&txt::USO_IMPORT)
}

fn opciones(args: &[String]) -> Result<Opciones, Informe> {
    let mut simular = false;
    let mut sprint = None;
    let mut fichero = None;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--simular" if !simular => simular = true,
            "--sprint" if sprint.is_none() => {
                let v = it.next().ok_or_else(|| uso("sprint-invalido"))?;
                sprint = Some(alta::sprint_de(v).ok_or_else(|| uso("sprint-invalido"))?);
            }
            f if !f.starts_with("--") && fichero.is_none() => fichero = Some(f.to_owned()),
            _ => return Err(uso("argumentos")),
        }
    }
    let fichero = fichero.ok_or_else(|| uso("sin-fichero"))?;
    Ok(Opciones {
        simular,
        sprint,
        fichero,
    })
}

fn de_error(e: ErrorLote) -> Informe {
    let mut i = Informe::nuevo(NOMBRE, Resultado::Uso).con("motivo", e.motivo);
    for (k, v) in e.claves {
        i = i.con(k, v);
    }
    i.diagnostico(e.mensaje)
}

/// Textos de la lectura del fichero de `import`
/// ([`crate::lectura::fichero_o_uso`]: tope de `limites`, UTF-8, no vacio;
/// ruta y error saneados, F1-8; un fallo es `uso`). Pasar del tope es
/// `motivo=fichero-grande` con su `limite=` ([`fichero::grande`]).
const TEXTOS: TextosDeFichero = TextosDeFichero {
    no_se_lee: &txt::NO_SE_LEE,
    no_utf8: &txt::NO_UTF8,
    vacio: &txt::VACIO,
};

/// `import [--simular] [--sprint N] <fichero>` en la carpeta actual. Las
/// tareas abiertas parecidas quedan en `parecidas` para el aviso, y los
/// demas avisos de un import que sale bien (dependencias descartadas,
/// sprint 0 sin pedirlo; TASK-120) en `avisos`.
pub fn orden(
    args: &[String],
    catalogo: Catalogo<'_>,
    parecidas: &mut Vec<Parecida>,
    avisos: &mut Vec<Mensaje>,
) -> Informe {
    let o = match opciones(args) {
        Ok(o) => o,
        Err(i) => return i,
    };
    let dir = match std::env::current_dir() {
        Ok(d) => d,
        Err(e) => {
            return Informe::nuevo(NOMBRE, Resultado::Error)
                .diagnostico(Mensaje::nuevo(&txt_cli::CARPETA_ACTUAL).con("error", e.to_string()));
        }
    };
    let g = git::Git::nuevo();
    importar_en(&g, &dir, &o, catalogo, parecidas, avisos)
}

fn importar_en(
    g: &git::Git,
    dir: &Path,
    o: &Opciones,
    catalogo: Catalogo<'_>,
    parecidas: &mut Vec<Parecida>,
    avisos: &mut Vec<Mensaje>,
) -> Informe {
    let limites = Limites::default();
    let ruta = dir.join(&o.fichero);
    let texto = match fichero_o_uso(NOMBRE, &ruta, limites.bytes, &TEXTOS, |_| {
        de_error(fichero::grande(limites))
    }) {
        Ok(t) => t,
        Err(i) => return i,
    };
    let lote = match fichero::leer(&texto, limites) {
        Ok(l) => l,
        Err(e) => return de_error(e),
    };
    let sprint = match (lote.sprint, o.sprint) {
        (Some(c), Some(f)) if c != f => {
            return Informe::nuevo(NOMBRE, Resultado::Uso)
                .con("motivo", "sprint-en-conflicto")
                .diagnostico(
                    Mensaje::nuevo(&txt::SPRINT_EN_CONFLICTO)
                        .con("cabecera", c.to_string())
                        .con("opcion", f.to_string()),
                );
        }
        (c, f) => c.or(f).unwrap_or(0),
    };
    // Sin `lote:` en la cabecera, el nombre del fichero (en slug).
    let nombre = lote.nombre.clone().unwrap_or_else(|| {
        let tallo = ruta
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        crate::tarea::texto::slug(&tallo)
    });
    let ocupados = match alta::ocupados_de(g, dir, NOMBRE) {
        Ok(x) => x,
        Err(i) => return i,
    };
    // La historia de `develop` para la estimacion (F3-13), una vez.
    let mut op = Importar::nuevo(&nombre, sprint, lote.entradas)
        .con_ocupados(ocupados)
        .con_commits(crate::estimacion::commits_de(g, dir));
    if lote.nombre.is_none() {
        op = op.sin_cabecera();
    }
    let mut i = if o.simular {
        simular(g, dir, &op, parecidas)
    } else {
        let mut i =
            crate::roadmap::transaccion_con_roadmap(g, dir, catalogo, &op).renombrado(NOMBRE);
        alta::referencia_a_uso(&mut i);
        if i.resultado.es_exito()
            && let Some(p) = op.plan()
        {
            i = con_plan(i, &p, parecidas);
        }
        i
    };
    con_rechazo(&mut i, &op);
    if i.resultado.es_exito() {
        // Si el `git log` fallo, `historia=sin-log` (R1-04), tambien al simular.
        i = crate::estimacion::con_historia(i, &op.commits);
        if let Some(p) = op.plan() {
            avisos.extend(alta::aviso_descartadas(&p.descartadas));
            avisos.extend(aviso_sprint_cero(lote.sprint, o.sprint, p.creadas.len()));
        }
    }
    i
}

/// Una dependencia externa que no existe lleva `linea=` (la de su `###`) y
/// `referencia=`, como el mismo error contra una clave del fichero
/// (TASK-120).
fn con_rechazo(i: &mut Informe, op: &Importar) {
    if i.valor("motivo") == Some(alta::REFERENCIA_INEXISTENTE)
        && let Some((referencia, linea)) = op.rechazo.borrow().clone()
    {
        i.claves
            .push(("linea".to_owned(), Valor::Texto(linea.to_string())));
        i.claves
            .push(("referencia".to_owned(), Valor::Texto(referencia)));
    }
}

/// Sin `sprint:` en la cabecera ni `--sprint`, lo creado queda en el sprint
/// 0: se avisa (TASK-120).
fn aviso_sprint_cero(
    cabecera: Option<u32>,
    opcion: Option<u32>,
    creadas: usize,
) -> Option<Mensaje> {
    (cabecera.is_none() && opcion.is_none() && creadas > 0)
        .then(|| Mensaje::nuevo(&txt::SPRINT_CERO))
}

/// Pone `creadas=`, `existentes=`, `ids=` (y `parecidas=`) al principio.
fn con_plan(mut i: Informe, p: &Plan, parecidas: &mut Vec<Parecida>) -> Informe {
    let mut delante = vec![
        (
            "creadas".to_owned(),
            Valor::Texto(p.creadas.len().to_string()),
        ),
        (
            "existentes".to_owned(),
            Valor::Texto(p.existentes.len().to_string()),
        ),
    ];
    if !p.creadas.is_empty() {
        delante.push(("ids".to_owned(), Valor::Lista(p.creadas.clone())));
    }
    if !p.parecidas.is_empty() {
        let ids = p.parecidas.iter().map(|x| x.id.clone()).collect();
        delante.push(("parecidas".to_owned(), Valor::Lista(ids)));
    }
    parecidas.clone_from(&p.parecidas);
    delante.append(&mut i.claves);
    i.claves = delante;
    i
}

/// `--simular`: el plan sobre el estado conocido, sin `fetch` ni escribir.
fn simular(g: &git::Git, dir: &Path, op: &Importar, parecidas: &mut Vec<Parecida>) -> Informe {
    let vista = match estado::leer(g, dir) {
        Ok(v) => v,
        // Sin rama de estado todavia: el estado vacio (el primer ID es el
        // siguiente a las ramas de tarea).
        Err(i) if i.valor("motivo") == Some("sin-rama-de-estado") => estado::Vista::vacia(g, dir),
        Err(i) => return i.renombrado(NOMBRE),
    };
    match op.aplicar(&vista) {
        Ok(cambios) => {
            let r = if cambios.is_empty() {
                Resultado::SinCambios
            } else {
                Resultado::Ok
            };
            let mut i = Informe::nuevo(NOMBRE, r);
            if let Some(b) = vista.commit() {
                i = i.con("base", corto(b));
            }
            let p = op.plan().unwrap_or_default();
            let mut i = con_plan(i, &p, parecidas);
            // `simular=si` primero: se ve de un vistazo que no se escribio.
            i.claves
                .insert(0, ("simular".to_owned(), Valor::Texto("si".to_owned())));
            i
        }
        Err(f) => {
            let mut i = f.informe(NOMBRE);
            i.claves
                .insert(0, ("simular".to_owned(), Valor::Texto("si".to_owned())));
            alta::referencia_a_uso(&mut i);
            i
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| (*s).to_owned()).collect()
    }

    #[test]
    fn opciones_de_la_orden() {
        assert_eq!(
            opciones(&args(&["--simular", "f.md", "--sprint", "3"])),
            Ok(Opciones {
                simular: true,
                sprint: Some(3),
                fichero: "f.md".to_owned()
            })
        );
        for (a, m) in [
            (vec![], "sin-fichero"),
            (vec!["--simular"], "sin-fichero"),
            (vec!["a.md", "--simular", "--simular"], "argumentos"),
            (vec!["a.md", "b.md"], "argumentos"),
            (vec!["a.md", "--sprint", "1", "--sprint", "1"], "argumentos"),
            (vec!["a.md", "--otra"], "argumentos"),
            (vec!["a.md", "--sprint"], "sprint-invalido"),
            (vec!["a.md", "--sprint", "-1"], "sprint-invalido"),
            (vec!["a.md", "--sprint", "x"], "sprint-invalido"),
        ] {
            let r = opciones(&args(&a));
            assert_eq!(
                r.err().and_then(|i| i.valor("motivo").map(str::to_owned)),
                Some(m.to_owned()),
                "{a:?}"
            );
        }
    }

    /// La ruta de `import` es un dato no confiable (F1-8): el diagnostico de
    /// un fichero que no se lee sale saneado, sin saltos de linea ni
    /// secuencias de escape (A3-03).
    #[test]
    fn ruta_que_no_se_lee_saneada() {
        let ruta = std::env::temp_dir()
            .join("tc2-tests")
            .join("no\nexiste\u{1b}[31m.md");
        let l = Limites::default();
        let i = fichero_o_uso(NOMBRE, &ruta, l.bytes, &TEXTOS, |_| {
            de_error(fichero::grande(l))
        })
        .err();
        assert_eq!(
            i.as_ref().map(|i| (i.resultado, i.valor("motivo"))),
            Some((Resultado::Uso, Some("no-se-lee")))
        );
        let d = i
            .and_then(|i| i.diagnostico)
            .map(|m| m.texto(crate::i18n::Idioma::Es))
            .unwrap_or_default();
        assert!(d.contains("no existe [31m.md"), "{d}");
        assert!(!d.contains('\n') && !d.contains('\u{1b}'), "{d:?}");
    }

    #[test]
    fn anotacion_en_una_linea() {
        let op = Importar::nuevo("fase-3", 3, Vec::new());
        assert_eq!(op.anotacion(), "import|fase-3|0");
        assert!(op.exige_red());
    }

    use crate::estado::prueba::{self, EnMemoria, Extra};
    use crate::tarea::{Cuerpo, DESCARTADA, PLANIFICADA, Tarea};

    /// Las entradas de `texto` (un fichero de import valido).
    fn entradas(texto: &str) -> Vec<EntradaLote> {
        fichero::leer(texto, Limites::default())
            .map(|l| l.entradas)
            .unwrap_or_default()
    }

    /// Un `tarea.md` de `id` con ese titulo y ese `lote`.
    fn importada(id: &str, titulo: &str, lote: &str) -> String {
        let mut t = Tarea::nueva(id, titulo, "2026-11-01");
        t.lote = Some(lote.to_owned());
        t.escribir(&Cuerpo::plantilla())
    }

    /// (creadas, existentes) del plan tras aplicar `op` sobre `e`.
    fn plan_de(op: &Importar, e: &EnMemoria) -> (usize, Vec<String>) {
        let r = op.aplicar(e);
        assert!(r.is_ok(), "{r:?}");
        let p = op.plan().unwrap_or_default();
        (p.creadas.len(), p.existentes)
    }

    /// TASK-120 C2: sin cabecera, el mismo fichero renombrado reconoce lo
    /// que ya importo (misma clave y titulo plegado igual) y no lo duplica.
    #[test]
    fn renombrar_sin_cabecera_no_duplica() {
        let e = prueba::estado(&[("TASK-001", importada("TASK-001", "A1 Uno", "lote/A1"))]);
        let op =
            Importar::nuevo("lote-copia", 0, entradas("### A1 Uno\n> o\n- c\n")).sin_cabecera();
        assert_eq!(plan_de(&op, &e), (0, vec!["TASK-001".to_owned()]));
        // Plegado, no identico: mayusculas y signos no cuentan.
        let e = prueba::estado(&[(
            "TASK-001",
            importada("TASK-001", "A1 Exportar informes", "lote/A1"),
        )]);
        let op = Importar::nuevo(
            "lote-copia",
            0,
            entradas("### A1 exportar INFORMES!!\n> o\n- c\n"),
        )
        .sin_cabecera();
        assert_eq!(plan_de(&op, &e), (0, vec!["TASK-001".to_owned()]));
    }

    /// TASK-120 C2: la segunda via exige el titulo plegado igual y solo vale
    /// sin cabecera; una dependencia a la reconocida apunta a ella.
    #[test]
    fn la_segunda_via_exige_titulo_y_solo_sin_cabecera() {
        let e = prueba::estado(&[("TASK-001", importada("TASK-001", "A1 Uno", "lote/A1"))]);
        let texto = "### A1 Uno editado\n> o\n- c\n";
        let op = Importar::nuevo("lote-copia", 0, entradas(texto)).sin_cabecera();
        assert_eq!(plan_de(&op, &e), (1, Vec::new()));
        // Con `lote:` en la cabecera, el lote manda: nada cambia.
        let op = Importar::nuevo("lote-copia", 0, entradas("### A1 Uno\n> o\n- c\n"));
        assert_eq!(plan_de(&op, &e), (1, Vec::new()));
        // Otra clave con el mismo titulo tampoco cuenta.
        let e = prueba::estado(&[("TASK-001", importada("TASK-001", "A1 Uno", "lote/A2"))]);
        let op = Importar::nuevo("x", 0, entradas("### A1 Uno\n> o\n- c\n")).sin_cabecera();
        assert_eq!(plan_de(&op, &e), (1, Vec::new()));
        // La clave casa por el final del lote tras la barra: `A1` no es
        // `x/A10` aunque el titulo plegado sea igual.
        let e = prueba::estado(&[("TASK-001", importada("TASK-001", "A1 Uno", "x/A10"))]);
        let op = Importar::nuevo("y", 0, entradas("### A1 Uno\n> o\n- c\n")).sin_cabecera();
        assert_eq!(plan_de(&op, &e), (1, Vec::new()));
        // La reconocida es del mismo plan: no sale como parecida de una
        // entrada nueva de titulo casi igual.
        let titulo = "Exportar los informes semanales del equipo";
        let e = prueba::estado(&[(
            "TASK-001",
            importada("TASK-001", &format!("A1 {titulo}"), "lote/A1"),
        )]);
        let op = Importar::nuevo(
            "x",
            0,
            entradas(&format!(
                "### A1 {titulo}\n> o\n- c\n### A2 {titulo}\n> o\n- c\n"
            )),
        )
        .sin_cabecera();
        assert_eq!(plan_de(&op, &e), (1, vec!["TASK-001".to_owned()]));
        let p = op.plan().unwrap_or_default();
        assert!(p.parecidas.is_empty(), "{:?}", p.parecidas);
        // Reconocida, una entrada nueva que depende de ella la resuelve.
        let e = prueba::estado(&[("TASK-001", importada("TASK-001", "A1 Uno", "lote/A1"))]);
        let op = Importar::nuevo(
            "x",
            0,
            entradas("### A1 Uno\n> o\n- c\n### A2 Dos\n> o\n- c\nDependencias: A1\n"),
        )
        .sin_cabecera();
        let r = op.aplicar(&e);
        assert!(
            prueba::texto(&r).contains("\ndependencias: [\"TASK-001\"]\n"),
            "{r:?}"
        );
    }

    /// TASK-120 C3: un `tarea.md` de tarea que no se lee rechaza el import
    /// (podria ser una ya importada); formato 1 o carpeta con sufijo no.
    #[test]
    fn tarea_ilegible_rechaza_el_import() {
        let op = Importar::nuevo("x", 0, entradas("### A1 Uno\n> o\n- c\n"));
        let e = EnMemoria::de_rutas(&[("TASK-001/tarea.md", "---\nroto\n".to_owned())]);
        let r = op.aplicar(&e);
        assert_eq!(prueba::motivo(&r), Some("tarea-ilegible"), "{r:?}");
        let d = match r {
            Err(Fallo::Rechazada { diagnostico, .. }) => diagnostico.texto(crate::i18n::Idioma::Es),
            otro => format!("{otro:?}"),
        };
        assert!(d.starts_with("TASK-001/tarea.md no se puede leer"), "{d}");
        // Un `tarea.md` real de la 0.16 (formato 1).
        let v1 = include_str!("../../tests/fixtures/seleccion-taskcodetwo/TASK-077/tarea.md");
        for (ruta, texto) in [
            ("TASK-001/tarea.md", v1.to_owned()),
            ("TASK-001a/tarea.md", "---\nroto\n".to_owned()),
        ] {
            let e = EnMemoria::de_rutas(&[(ruta, texto)]);
            let r = op.aplicar(&e);
            assert!(r.is_ok(), "{ruta}: {r:?}");
        }
    }

    /// TASK-120 C4a: depender de una descartada (externa o ya importada)
    /// sale en el plan para el aviso; de una abierta, no.
    #[test]
    fn dependencia_descartada_avisa() {
        let e = prueba::estado(&[
            (
                "TASK-001",
                prueba::md("TASK-001", DESCARTADA, None, Extra::default()),
            ),
            (
                "TASK-002",
                prueba::md("TASK-002", PLANIFICADA, None, Extra::default()),
            ),
        ]);
        let op = Importar::nuevo(
            "x",
            0,
            entradas(
                "### A1 Uno\n> o\n- c\nDependencias: TASK-001, TASK-002\n### A2 Dos\n> o\n- c\nDependencias: TASK-001\n",
            ),
        );
        assert!(op.aplicar(&e).is_ok());
        let p = op.plan().unwrap_or_default();
        assert_eq!(p.descartadas, ["TASK-001"]);
        assert_eq!(
            alta::aviso_descartadas(&p.descartadas).map(|m| m.texto(crate::i18n::Idioma::Es)),
            Some("aviso: se depende de tareas descartadas: TASK-001".to_owned())
        );
        let op = Importar::nuevo(
            "x",
            0,
            entradas("### A1 Uno\n> o\n- c\nDependencias: TASK-002\n"),
        );
        assert!(op.aplicar(&e).is_ok());
        assert_eq!(
            op.plan().unwrap_or_default().descartadas,
            Vec::<String>::new()
        );
    }

    /// TASK-120 C4b: una externa que no existe da `linea=` y `referencia=`,
    /// en el orden del mismo error contra una clave del fichero.
    #[test]
    fn externa_inexistente_lleva_referencia_y_linea() {
        let e = prueba::estado(&[]);
        let op = Importar::nuevo(
            "x",
            0,
            entradas("### A1 Uno\n> o\n- c\n\n### A2 Dos\n> o\n- c\nDependencias: TASK-099\n"),
        );
        let mut i = op.aplicar(&e).err().map_or_else(
            || Informe::nuevo(NOMBRE, Resultado::Ok),
            |f| f.informe(NOMBRE),
        );
        alta::referencia_a_uso(&mut i);
        con_rechazo(&mut i, &op);
        assert_eq!(
            i.linea(),
            "import uso motivo=referencia-inexistente linea=5 referencia=TASK-099"
        );
        let d = i
            .diagnostico
            .map(|m| m.texto(crate::i18n::Idioma::Es))
            .unwrap_or_default();
        assert!(
            d.starts_with("linea 5: la dependencia TASK-099 de «A2»"),
            "{d}"
        );
        // Otro motivo no gana claves.
        let mut i = Informe::nuevo(NOMBRE, Resultado::Rechazada).con("motivo", "otro");
        con_rechazo(&mut i, &op);
        assert_eq!(i.claves.len(), 1);
    }

    /// TASK-120 C4c: sin `sprint:` ni `--sprint` y con algo creado, aviso.
    #[test]
    fn sprint_cero_sin_cabecera_ni_opcion_avisa() {
        assert!(aviso_sprint_cero(None, None, 1).is_some());
        for (c, o, n) in [(Some(0), None, 1), (None, Some(0), 1), (None, None, 0)] {
            assert!(aviso_sprint_cero(c, o, n).is_none(), "{c:?} {o:?} {n}");
        }
    }
}
