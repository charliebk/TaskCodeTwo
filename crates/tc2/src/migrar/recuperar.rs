//! `tc2 actualizar --simular --desde <sha>` y `--plan <hash> --desde <sha>`
//! (TASK-212d; ADR F1-12, adenda TASK-211): en un proyecto ya migrado desde
//! `<sha>`, anade bajo `legado:` de cada tarea de la rama de estado las
//! claves de la 0.16 que le faltan.
//!
//! - El origen sale de los bytes de `<sha>` ([`super::origen`]) y lo que va
//!   al legado, de [`legado::de_v1`], el mismo camino que la migracion. Antes
//!   de leer la rama de estado se para con motivo si `<sha>` no tiene tareas
//!   de la 0.16 (`sin-origen`) o no es la base de una migracion
//!   (`sin-migracion`): ni su trailer `Migrado-desde` en la rama de estado ni
//!   el commit de la rama de formato 2 con `<sha>` de padre.
//! - Fusion ([`por_anadir`]): solo las claves que faltan
//!   ([`crate::tarea::Tarea::anadir_legado`]); las que ya estan no se tocan.
//!   Cada tarea reescrita se vuelve a leer y se compara con la leida: fuera
//!   del bloque `legado:` tiene que ser igual byte a byte (frontmatter y
//!   cuerpo) y su `legado:` el de antes con las anadidas detras; si no, o si
//!   el blob no es UTF-8, para sin escribir nada.
//! - El hash de la recuperacion lleva `<sha>`, la punta de la rama de estado
//!   leida y cada tarea anadida con sus claves y el hash del texto nuevo.
//!   `--simular` hace `fetch` de la rama de estado (la lectura fresca de
//!   [`crate::estado::leer_fresco`]); `--plan` lee lo ultimo traido y exige
//!   el mismo hash.
//! - `--plan` escribe por [`crate::estado::transaccion`] con aborto estricto
//!   (`exacta`, decision de Carlos): un commit en `taskcodetwo/tareas` sobre
//!   la punta simulada, sin `--force`, sin pendientes de otras ordenes y sin
//!   `ROADMAP.md`; si la rama ya no esta ahi, `rechazada motivo=ref-cambiada`
//!   sin reintentar. El cerrojo lo toma solo la transaccion; el marcador de
//!   la migracion no se lee ni se toca.

use std::collections::BTreeMap;
use std::path::Path;

use super::{Accion, NOMBRE, Tarea016, con_acciones, historia, informe, legado};
use crate::Salida;
use crate::contrato::{Informe, Resultado};
use crate::estado::{self, Cambio, Contexto, Estado, Fallo, Operacion};
use crate::git::{self, Git, Subcomando};
use crate::i18n::catalogo::actualizar as txt;
use crate::i18n::{Idioma, Mensaje};
use crate::tarea::{Documento, LEGADO};

/// Nombre de la operacion en la rama de estado (commit y anotacion).
const OPERACION: &str = "recuperar-legado";

/// Clase de las lineas `accion` de la recuperacion.
const CLASE: &str = "legado-tarea";

/// Una tarea de la rama de estado a la que se le anade legado.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Recuperada {
    /// `TASK-NNN/tarea.md`.
    ruta: String,
    /// Las claves anadidas, en su orden.
    claves: Vec<String>,
    /// El `tarea.md` con ellas.
    texto: String,
}

/// La recuperacion calculada sobre la punta `punta` de la rama de estado.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Recuperacion {
    base: String,
    punta: String,
    tareas: Vec<Recuperada>,
    /// Las tareas del origen con legado que no estan en la rama de estado
    /// (`ruta`, claves): se dicen, no se crean.
    ausentes: Vec<(String, Vec<String>)>,
}

impl Recuperacion {
    /// Una linea por tarea: `anadir` con sus claves y el hash del texto
    /// nuevo, o `ausente`.
    fn acciones(&self) -> Vec<Accion> {
        let mut v: Vec<Accion> = self
            .tareas
            .iter()
            .map(|r| {
                Accion::nueva(r.ruta.clone(), CLASE, "anadir")
                    .con("claves", r.claves.join(","))
                    .con("hash", distribucion::sha256::hex(r.texto.as_bytes()))
            })
            .collect();
        v.extend(self.ausentes.iter().map(|(ruta, claves)| {
            Accion::nueva(ruta.clone(), CLASE, "ausente").con("claves", claves.join(","))
        }));
        v
    }

    fn claves(&self) -> usize {
        self.tareas.iter().map(|r| r.claves.len()).sum()
    }

    /// sha256 de `<sha>`, la punta y las lineas JSON de las acciones: si la
    /// rama de estado se mueve entre `--simular` y `--plan`, cambia.
    fn hash(&self) -> String {
        let mut lineas = vec![
            format!("desde={}", self.base),
            format!("estado={}", self.punta),
        ];
        lineas.extend(self.acciones().iter().map(|a| a.escribir(true)));
        distribucion::sha256::hex(lineas.join("\n").as_bytes())
    }

    fn cambios(&self) -> Vec<Cambio> {
        self.tareas
            .iter()
            .map(|r| Cambio::nuevo(r.ruta.clone(), r.texto.clone()))
            .collect()
    }
}

/// Lo que va al legado de cada tarea de la 0.16 de `tareas` que se lee, por
/// su ID ([`legado::de_v1`], el estado de su carpeta). Las que no se leen no
/// se migraron (la migracion las bloquea): no tienen legado.
fn al_legado(tareas: &[Tarea016]) -> BTreeMap<String, Vec<(String, String)>> {
    tareas
        .iter()
        .filter_map(|t| match crate::tarea::leer(t.texto.as_deref()?) {
            Ok(Documento::Formato1(v1, _)) => Some((t.id.clone(), legado::de_v1(&v1, t.estado))),
            _ => None,
        })
        .filter(|(_, e)| !e.is_empty())
        .collect()
}

/// `texto` sin las lineas del bloque `legado:` de su frontmatter (la clave y
/// sus lineas de continuacion, la misma regla que
/// [`crate::tarea::yaml::partir`]); todo lo demas, byte a byte.
fn sin_legado(texto: &str) -> String {
    let mut s = String::with_capacity(texto.len());
    let mut lineas = texto.split_inclusive('\n');
    if let Some(primera) = lineas.next() {
        s.push_str(primera);
    }
    let (mut dentro, mut saltando) = (true, false);
    let cabecera = format!("{LEGADO}:");
    for l in lineas {
        let linea = l.trim_end_matches('\n').trim_end_matches('\r');
        if dentro && linea.trim_end() == "---" {
            dentro = false;
        }
        if dentro {
            let sigue = linea.is_empty() || linea.starts_with([' ', '\t', '#']);
            saltando = if linea.starts_with(&cabecera) {
                true
            } else {
                saltando && sigue
            };
            if saltando {
                continue;
            }
        }
        s.push_str(l);
    }
    s
}

/// La relectura antes del commit: `nuevo` se lee como formato 2 con el
/// `legado:` de `antes` (`previo`) y las entradas `anadidas` detras, y fuera
/// de ese bloque es `antes` byte a byte.
fn intacta(
    antes: &str,
    nuevo: &str,
    previo: &[(String, String)],
    anadidas: &[(String, String)],
) -> bool {
    let esperado: Vec<(String, String)> = previo.iter().chain(anadidas).cloned().collect();
    let relectura = matches!(
        crate::tarea::leer(nuevo),
        Ok(Documento::Formato2(t, _)) if t.legado() == esperado.as_slice()
    );
    relectura && sin_legado(antes) == sin_legado(nuevo)
}

/// Rechazo de la tarea `ruta` con `motivo` y el diagnostico `texto`.
fn de_tarea(motivo: &str, texto: &'static crate::i18n::Texto, ruta: &str) -> Fallo {
    Fallo::rechazada(motivo, Mensaje::nuevo(texto).con("tarea", ruta))
}

/// La recuperacion de `origen` (las entradas de legado por ID) sobre
/// `estado`, la rama de estado en `punta`. Para (sin escribir nada) ante una
/// tarea que no es UTF-8 (`no-utf8`), que no se lee como formato 2
/// (`ilegible`) o que cambiaria fuera de `legado:` (`reescritura`).
fn por_anadir(
    base: &str,
    punta: &str,
    origen: &BTreeMap<String, Vec<(String, String)>>,
    estado: &dyn Estado,
) -> Result<Recuperacion, Fallo> {
    let rutas: Vec<String> = origen.keys().map(|id| format!("{id}/tarea.md")).collect();
    let textos = estado.leer_varios(&rutas)?;
    let mut r = Recuperacion {
        base: base.to_owned(),
        punta: punta.to_owned(),
        tareas: Vec::new(),
        ausentes: Vec::new(),
    };
    for ((ruta, entradas), texto) in rutas.into_iter().zip(origen.values()).zip(textos) {
        let Some(texto) = texto else {
            let claves = entradas.iter().map(|(k, _)| k.clone()).collect();
            r.ausentes.push((ruta, claves));
            continue;
        };
        // La lectura de git pasa los bytes que no son UTF-8 a U+FFFD.
        if texto.contains('\u{FFFD}') {
            return Err(de_tarea("no-utf8", &txt::RECUPERAR_NO_UTF8, &ruta));
        }
        let Ok(Documento::Formato2(mut t, cuerpo)) = crate::tarea::leer(&texto) else {
            return Err(de_tarea("ilegible", &txt::RECUPERAR_ILEGIBLE, &ruta));
        };
        let previo = t.legado().to_vec();
        let claves = t.anadir_legado(entradas);
        if claves.is_empty() {
            continue;
        }
        let anadidas: Vec<(String, String)> = t.legado()[previo.len()..].to_vec();
        let nuevo = t.escribir(&cuerpo);
        if !intacta(&texto, &nuevo, &previo, &anadidas) {
            return Err(de_tarea("reescritura", &txt::RECUPERAR_REESCRITURA, &ruta));
        }
        r.tareas.push(Recuperada {
            ruta,
            claves,
            texto: nuevo,
        });
    }
    Ok(r)
}

/// La recuperacion como operacion de la rama de estado: se re-ejecuta sobre
/// lo que recibe y solo procede si da el hash esperado (`plan-distinto` si
/// no). La transaccion la escribe solo sobre `punta` (`exacta`).
struct RecuperarLegado {
    base: String,
    punta: String,
    origen: BTreeMap<String, Vec<(String, String)>>,
    hash: String,
}

impl Operacion for RecuperarLegado {
    fn nombre(&self) -> &str {
        OPERACION
    }

    fn anotacion(&self) -> String {
        format!("{OPERACION}|{}|{}", self.base, self.hash)
    }

    fn exige_red(&self) -> bool {
        // Sin red no queda pendiente: se re-ejecutaria sobre otra punta.
        true
    }

    fn aplicar(&self, estado: &dyn Estado) -> Result<Vec<Cambio>, Fallo> {
        let r = por_anadir(&self.base, &self.punta, &self.origen, estado)?;
        if r.hash() != self.hash {
            return Err(Fallo::rechazada(
                "plan-distinto",
                Mensaje::nuevo(&txt::PLAN_DISTINTO).con("esperado", self.hash.as_str()),
            ));
        }
        Ok(r.cambios())
    }
}

/// Si `base` es la base de una migracion: el trailer `Migrado-desde` de
/// `base` en la rama de estado ([`informe::migracion`]) o, si no, un commit
/// de la rama de formato 2 ([`historia::ASUNTO_RAMA_FORMATO_2`]) con `base`
/// de primer padre. Si no, el `rechazada motivo=sin-migracion` del informe.
fn es_base(g: &Git, principal: &Path, base: &str) -> Result<(), Informe> {
    let Err(sin) = informe::migracion(g, principal, base) else {
        return Ok(());
    };
    let commits = git::exigir(
        g,
        principal,
        NOMBRE,
        Subcomando::Log,
        &[
            "--all",
            "--format=%P%x09%s",
            "--fixed-strings",
            &format!("--grep={}", historia::ASUNTO_RAMA_FORMATO_2),
        ],
    )?;
    let hija = commits.lines().any(|l| {
        l.split_once('\t').is_some_and(|(padres, asunto)| {
            asunto == historia::ASUNTO_RAMA_FORMATO_2 && padres.split(' ').next() == Some(base)
        })
    });
    if hija { Ok(()) } else { Err(sin) }
}

/// La orden: con `esperado` `None`, `--simular --desde <desde>`; con el
/// hash, `--plan <hash> --desde <desde>`.
pub(super) fn orden(
    g: &Git,
    dir: &Path,
    desde: &str,
    esperado: Option<&str>,
    json: bool,
    idioma: Idioma,
) -> Salida {
    match evaluar(g, dir, desde, esperado) {
        Ok((r, fin)) => {
            let acciones = r.acciones();
            con_acciones(
                &acciones.iter().collect::<Vec<_>>(),
                fin.salida_en(json, idioma),
                json,
            )
        }
        Err(i) => i.salida_en(json, idioma),
    }
}

fn evaluar(
    g: &Git,
    dir: &Path,
    desde: &str,
    esperado: Option<&str>,
) -> Result<(Recuperacion, Informe), Informe> {
    let o = super::origen(g, dir, desde)?;
    if o.tareas.is_empty() {
        return Err(historia::rechazada(
            "sin-origen",
            Mensaje::nuevo(&txt::RECUPERAR_SIN_TAREAS).con("desde", o.base.as_str()),
        ));
    }
    es_base(g, &o.principal, &o.base)?;
    let origen = al_legado(&o.tareas);
    let vista = match esperado {
        None => estado::leer_fresco(g, &o.principal, crate::fecha::ahora()).map(|(v, _)| v),
        Some(_) => estado::leer(g, &o.principal),
    }
    .map_err(|i| i.renombrado(NOMBRE))?;
    let punta = vista.commit().unwrap_or_default().to_owned();
    let r = por_anadir(&o.base, &punta, &origen, &vista).map_err(|f| f.informe(NOMBRE))?;
    let hash = r.hash();
    let fin = |resultado: Resultado| {
        Informe::nuevo(NOMBRE, resultado)
            .con("recuperacion", "si")
            .con("desde", o.base.as_str())
            .con("estado", punta.as_str())
            .con("recuperadas", r.tareas.len().to_string())
            .con("claves-anadidas", r.claves().to_string())
            .con("ausentes", r.ausentes.len().to_string())
    };
    let sin_nada = if r.claves() == 0 {
        Resultado::SinCambios
    } else {
        Resultado::Ok
    };
    let Some(esperado) = esperado else {
        let i = fin(sin_nada).con("simulado", "si").con("plan", hash);
        return Ok((r, i));
    };
    if esperado != hash {
        return Err(Informe::nuevo(NOMBRE, Resultado::Rechazada)
            .con("motivo", "plan-distinto")
            .con("plan", hash)
            .con("esperado", esperado)
            .diagnostico(Mensaje::nuevo(&txt::PLAN_DISTINTO).con("esperado", esperado)));
    }
    if r.claves() == 0 {
        let i = fin(sin_nada).con("plan", hash);
        return Ok((r, i));
    }
    let op = RecuperarLegado {
        base: o.base.clone(),
        punta: punta.clone(),
        origen,
        hash: hash.clone(),
    };
    let ninguna = |_: &str| -> Option<Box<dyn Operacion>> { None };
    let mut c = Contexto::nuevo(g, &o.principal, &ninguna, None);
    c.exacta = Some(punta.clone());
    let i = estado::como_orden(estado::transaccion(&c, &op), NOMBRE, "recuperacion", "si");
    if i.resultado != Resultado::Ok {
        return Err(i.con("desde", o.base.as_str()));
    }
    let i = i
        .con("desde", o.base.as_str())
        .con("recuperadas", r.tareas.len().to_string())
        .con("claves-anadidas", r.claves().to_string())
        .con("plan", hash);
    Ok((r, i))
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod tests {
    use super::*;

    /// La relectura antes del commit: fuera de `legado:`, byte a byte; un
    /// cambio en otra clave, en el cuerpo o en los finales de linea del
    /// frontmatter no pasa; el bloque `legado:` y sus lineas de continuacion
    /// si se quitan.
    #[test]
    fn sin_legado_quita_solo_el_bloque() {
        let con = "---\r\nid: x\r\nlegado:\r\n  a: 1\r\n\r\n  # nota\r\n  b: |\r\n    t\r\nz: 2\r\n---\r\nlegado: no es frontmatter\r\n";
        assert_eq!(
            sin_legado(con),
            "---\r\nid: x\r\nz: 2\r\n---\r\nlegado: no es frontmatter\r\n"
        );
        assert_eq!(sin_legado("---\nid: x\n---\n"), "---\nid: x\n---\n");
    }

    /// La relectura mira tambien el `legado:` escrito: el de antes y las
    /// anadidas detras, en ese orden; otro orden u otro valor no pasa aunque
    /// lo de fuera sea igual.
    #[test]
    fn intacta_relee_el_legado() {
        use crate::tarea::{Cuerpo, Tarea};
        let md = Tarea::nueva("TASK-001", "Uno", "2026-12-18").escribir(&Cuerpo::plantilla());
        let con = |bloque: &str| {
            md.replacen(
                "dependencias: []\n",
                &format!("dependencias: []\n{bloque}"),
                1,
            )
        };
        let antes = con("legado:\n  a: 1\n");
        let e = |k: &str, v: &str| (k.to_owned(), format!("{k}: {v}\n"));
        let (previo, anadidas) = ([e("a", "1")], [e("b", "2")]);
        assert!(intacta(
            &antes,
            &con("legado:\n  a: 1\n  b: 2\n"),
            &previo,
            &anadidas
        ));
        for malo in [
            "legado:\n  b: 2\n  a: 1\n",
            "legado:\n  a: 3\n  b: 2\n",
            "legado:\n  a: 1\n",
        ] {
            assert!(!intacta(&antes, &con(malo), &previo, &anadidas), "{malo}");
        }
    }

    /// C1 de TASK-212d, guarda antes del commit: una tarea que al
    /// reescribirse cambiaria fuera de `legado:` (un comentario o `\r\n` en
    /// el frontmatter, que `escribir` no conserva) para con `reescritura`;
    /// un blob que no es UTF-8, con `no-utf8`; una que no es de formato 2,
    /// con `ilegible`. La que no esta sale `ausente` y la que ya lo tiene
    /// todo no sale.
    #[test]
    fn por_anadir_para_antes_de_escribir() {
        use crate::estado::prueba::estado;
        use crate::tarea::{Cuerpo, Tarea};
        let md = Tarea::nueva("TASK-001", "Uno", "2026-12-18").escribir(&Cuerpo::plantilla());
        let entradas = vec![(
            "revision_codex".to_owned(),
            "revision_codex: false\n".to_owned(),
        )];
        let origen: BTreeMap<String, Vec<(String, String)>> = ["TASK-001", "TASK-002"]
            .into_iter()
            .map(|id| (id.to_owned(), entradas.clone()))
            .collect();
        let motivo =
            |texto: String| match por_anadir("b", "p", &origen, &estado(&[("TASK-001", texto)])) {
                Err(Fallo::Rechazada { motivo, .. }) => motivo,
                otro => format!("{otro:?}"),
            };
        let comentado = md.replacen("sprint: 0\n", "sprint: 0 # nota\n", 1);
        assert_ne!(comentado, md);
        assert_eq!(motivo(comentado), "reescritura");
        let crlf = md.replacen("tipo: \"feature\"\n", "tipo: \"feature\"\r\n", 1);
        assert_ne!(crlf, md);
        assert_eq!(motivo(crlf), "reescritura");
        assert_eq!(motivo(md.replacen("Uno", "U\u{FFFD}no", 1)), "no-utf8");
        assert_eq!(motivo("---\nid: TASK-001\n---\n".to_owned()), "ilegible");

        let r = por_anadir("b", "p", &origen, &estado(&[("TASK-001", md.clone())])).unwrap();
        let esperado = md.replacen(
            "dependencias: []\n",
            "dependencias: []\nlegado:\n  revision_codex: false\n",
            1,
        );
        assert_eq!(
            r.tareas,
            [Recuperada {
                ruta: "TASK-001/tarea.md".to_owned(),
                claves: vec!["revision_codex".to_owned()],
                texto: esperado.clone(),
            }]
        );
        assert_eq!(
            r.ausentes,
            [(
                "TASK-002/tarea.md".to_owned(),
                vec!["revision_codex".to_owned()]
            )]
        );
        let ya = por_anadir("b", "p", &origen, &estado(&[("TASK-001", esperado)])).unwrap();
        assert!(ya.tareas.is_empty());
        // La punta entra en el hash.
        assert_ne!(
            r.hash(),
            Recuperacion {
                punta: "q".to_owned(),
                ..r.clone()
            }
            .hash()
        );
    }
}
