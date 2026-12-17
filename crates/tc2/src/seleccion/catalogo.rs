//! Catalogo de seleccion (F1-15 decisiones 2 y 8): los metadatos que cada
//! skill declara en su bloque ```` ```yaml ```` (`rol` ∈ {`revisor`,
//! `diseno`, `ejecucion`}, `etiquetas`, `dominios`, `prioridad`; en las
//! revisoras `patrones_archivo`, y en la generica `fallback` y
//! `umbral_dominios`) y, para las ajenas, los que declara `recursos:` de la
//! configuracion ([`de_config`], F4-6).
//!
//! Se apoya en [`crate::inventario`]: el inventario dice que existe (y lee
//! las skills de una carpeta, `inventario::skills_de`); el catalogo saca,
//! de esas mismas cabeceras, que declara cada skill.
//! Solo se lee la cabecera de cada `SKILL.md` ([`MAX_CABECERA`]): un bloque
//! que cae mas alla no cuenta (la skill queda sin metadatos y no se elige).
//!
//! Fuentes:
//! - [`de_carpeta`]: `<dir>/<n>/SKILL.md` de un plugin dado por ruta (el
//!   revisor en CI, con el plugin a una version fijada) o de una carpeta de
//!   skills;
//! - [`de_instalados`]: los plugins habilitados del inventario, por la
//!   carpeta que el inventario eligio para cada uno;
//! - [`de_base`]: `.claude/skills` y `.claude/agents` del proyecto **en la
//!   base** (`origin/develop`), nunca del worktree del PR (decision 2); los
//!   agentes solo entran en el inventario.

use std::path::Path;

use serde::Deserialize;

use crate::contrato::Informe;
use crate::git::{Git, Subcomando};
use crate::inventario::{self, Entrada, Incidencia, Inventario, MAX_CABECERA, Origen, Tipo};
use crate::recursos::PLUGIN;

/// Roles que puede declarar una entrada del catalogo.
pub const ROLES: [&str; 3] = ["revisor", "diseno", "ejecucion"];

/// Una entrada del catalogo (una revisora o una skill de diseno o de
/// ejecucion).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Revisora {
    /// Id del inventario (`plugin:n` en un plugin).
    pub id: String,
    /// `revisor`, `diseno` o `ejecucion`.
    pub rol: String,
    /// Etiquetas (solape de S07).
    pub etiquetas: Vec<String>,
    /// Dominios de F1-15 que cubre (S06, S07, S10).
    pub dominios: Vec<String>,
    /// Prioridad (desempate de S07; mayor primero).
    pub prioridad: u32,
    /// Globs de `patrones_archivo`.
    pub patrones: Vec<String>,
    /// `fallback: true` (la generica): no compite por patrones.
    pub fallback: bool,
    /// `umbral_dominios` de la generica.
    pub umbral_dominios: Option<u32>,
    /// De donde se leyo (`SKILL.md` en disco o `<base>:<ruta>`).
    pub ruta: String,
}

/// Las entradas del catalogo, ordenadas por id y sin repetir: las
/// revisoras y las demas.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Catalogo {
    revisoras: Vec<Revisora>,
    otros: Vec<Revisora>,
}

impl Catalogo {
    /// Catalogo de `entradas` en cualquier orden: el resultado no depende
    /// del orden (se queda la primera de cada id tras ordenar).
    pub fn nuevo(mut entradas: Vec<Revisora>) -> Self {
        entradas.sort();
        entradas.dedup_by(|b, a| a.id == b.id);
        let (revisoras, otros) = entradas.into_iter().partition(|r| r.rol == "revisor");
        Self { revisoras, otros }
    }

    /// Las revisoras, por id.
    pub fn revisoras(&self) -> &[Revisora] {
        &self.revisoras
    }

    /// Las skills de diseno y de ejecucion, por id.
    pub fn otros(&self) -> &[Revisora] {
        &self.otros
    }

    /// Huella del catalogo (12 hex del sha256 de su forma canonica, como
    /// [`Inventario::huella`]): lo que cada entrada declara, sin la `ruta`
    /// de la que se leyo (la misma skill en otra maquina da la misma huella).
    pub fn huella(&self) -> String {
        let canonica: Vec<_> = self
            .revisoras
            .iter()
            .chain(&self.otros)
            .map(|r| {
                (
                    &r.id,
                    &r.rol,
                    &r.etiquetas,
                    &r.dominios,
                    r.prioridad,
                    &r.patrones,
                    r.fallback,
                    r.umbral_dominios,
                )
            })
            .collect();
        let s = format!("{canonica:?}");
        crate::contrato::corto(&distribucion::sha256::hex(s.as_bytes()))
    }

    /// La revisora de id `id`.
    pub fn revisora(&self, id: &str) -> Option<&Revisora> {
        self.revisoras.iter().find(|r| r.id == id)
    }
}

/// El bloque yaml de una skill.
#[derive(Debug, Deserialize)]
struct Bloque {
    rol: Option<String>,
    #[serde(default)]
    patrones_archivo: Vec<String>,
    #[serde(default)]
    fallback: bool,
    umbral_dominios: Option<u32>,
    #[serde(default)]
    etiquetas: Vec<String>,
    #[serde(default)]
    dominios: Vec<String>,
    #[serde(default)]
    prioridad: u32,
}

/// El primer bloque ```` ```yaml ```` de `cabecera` (el texto entre la
/// valla de apertura y la de cierre), o `None` si no hay o no se cierra.
pub fn bloque_yaml(cabecera: &str) -> Option<&str> {
    let mut desde = None;
    let mut pos = 0;
    for l in cabecera.split_inclusive('\n') {
        let t = l.trim();
        match desde {
            None if t == "```yaml" => desde = Some(pos + l.len()),
            Some(d) if t == "```" => return cabecera.get(d..pos),
            _ => {}
        }
        pos += l.len();
    }
    None
}

/// La revisora que declara el texto de una skill: `None` si no tiene bloque
/// yaml, no es `rol: revisor` o el bloque no se entiende (lo instalado sin
/// metadatos no se elige, decision 2).
pub fn revisora_de(id: &str, texto: &str, ruta: &str) -> Option<Revisora> {
    recurso_de(id, texto, ruta).filter(|r| r.rol == "revisor")
}

/// La entrada que declara el texto de una skill, con cualquiera de los
/// [`ROLES`]: `None` si no tiene bloque yaml, su `rol` no es de la lista o
/// el bloque no se entiende.
pub fn recurso_de(id: &str, texto: &str, ruta: &str) -> Option<Revisora> {
    let mut corte = texto
        .len()
        .min(usize::try_from(MAX_CABECERA).unwrap_or(usize::MAX));
    while !texto.is_char_boundary(corte) {
        corte -= 1;
    }
    let cabecera = texto.get(..corte).unwrap_or_default();
    let b: Bloque =
        serde_saphyr::from_str_with_options(bloque_yaml(cabecera)?, crate::yaml::opciones())
            .ok()?;
    let rol = b.rol.filter(|r| ROLES.contains(&r.as_str()))?;
    Some(Revisora {
        id: id.to_owned(),
        rol,
        etiquetas: b.etiquetas,
        dominios: b.dominios,
        prioridad: b.prioridad,
        patrones: b.patrones_archivo,
        fallback: b.fallback,
        umbral_dominios: b.umbral_dominios,
        ruta: ruta.to_owned(),
    })
}

/// Lo leido de una fuente: las entradas que existen y las que declaran
/// metadatos de seleccion.
#[derive(Debug, Clone, Default)]
pub struct Lectura {
    /// Skills y agentes encontrados (para el inventario).
    pub entradas: Vec<Entrada>,
    /// Entradas del catalogo (revisoras y skills de diseno o ejecucion).
    pub revisoras: Vec<Revisora>,
    /// Lo que no se pudo leer (C8): no cuenta como instalado ni como
    /// ausente.
    pub ilegibles: Vec<Incidencia>,
    /// Avisos que no impiden leer (`nombre-distinto`).
    pub avisos: Vec<Incidencia>,
}

/// Las entradas que declara `recursos:` de la configuracion (F1-14, F4-6):
/// solo las que dicen un `rol` de [`ROLES`]; las demas no se eligen.
pub fn de_config(recursos: &[crate::config::Recurso]) -> Vec<Revisora> {
    recursos
        .iter()
        .filter_map(|r| {
            let rol = r.rol.clone().filter(|x| ROLES.contains(&x.as_str()))?;
            Some(Revisora {
                id: r.id.clone(),
                rol,
                etiquetas: r.etiquetas.clone(),
                dominios: r.dominios.clone(),
                prioridad: r.prioridad.unwrap_or(0),
                patrones: Vec::new(),
                fallback: false,
                umbral_dominios: None,
                ruta: ".taskcode/config.yml".to_owned(),
            })
        })
        .collect()
}

/// Las skills de `skills` (`<n>/SKILL.md`) con el `prefijo` de ids
/// (`plugin:` o vacio) y su `origen`, leidas con
/// `inventario::skills_de`: lo que no se puede leer queda en
/// [`Lectura::ilegibles`] (C8), y cada cabecera se lee una sola vez.
pub fn de_carpeta(skills: &Path, prefijo: &str, origen: &Origen) -> Lectura {
    let mut l = Lectura::default();
    for s in inventario::skills_de(skills, prefijo, origen, &mut l.ilegibles, &mut l.avisos) {
        if let Some(r) = recurso_de(&s.entrada.id, &s.cabecera, &s.ruta.display().to_string()) {
            l.revisoras.push(r);
        }
        l.entradas.push(s.entrada);
    }
    l
}

/// Las revisoras de los plugins habilitados de `inv`, leidas de la carpeta
/// que el inventario eligio para cada uno ([`inventario::Plugin::carpeta`]:
/// la instalacion que vale para el `scope` de este proyecto), sin volver a
/// leer `installed_plugins.json`. Los sincronizados de claude.ai no se leen
/// (no traen revisoras con metadatos).
///
/// La misma skill en varios plugins (p. ej. `taskcode-plugin` y
/// `taskcodetwo` instalados a la vez) entra una sola vez
/// ([`sin_repetir_nombre`], TASK-203).
pub fn de_instalados(inv: &Inventario) -> Vec<Revisora> {
    let mut salida = Vec::new();
    for p in inv.plugins() {
        let Some(dir) = &p.carpeta else {
            continue;
        };
        let origen = Origen::Plugin {
            nombre: p.nombre.clone(),
            version: p.version.clone(),
        };
        salida
            .extend(de_carpeta(&dir.join("skills"), &format!("{}:", p.nombre), &origen).revisoras);
    }
    sin_repetir_nombre(salida)
}

/// Una entrada por nombre de skill (lo que va tras `plugin:`): la del
/// plugin [`PLUGIN`] si la trae; si no, la primera por orden (id y demas
/// campos), asi que el resultado no depende del orden de lectura.
fn sin_repetir_nombre(mut entradas: Vec<Revisora>) -> Vec<Revisora> {
    let nombre = |r: &Revisora| {
        r.id.split_once(':')
            .map_or(r.id.as_str(), |(_, n)| n)
            .to_owned()
    };
    let ajena = |r: &Revisora| r.id.split_once(':').map(|(p, _)| p) != Some(PLUGIN);
    entradas.sort_by_cached_key(|r| (nombre(r), ajena(r), r.clone()));
    entradas.dedup_by(|b, a| nombre(a) == nombre(b));
    entradas
}

/// El tipo y el nombre de carpeta o fichero de una ruta del proyecto:
/// `.claude/skills/<n>/SKILL.md` o `.claude/agents/<n>.md` (`.md` sin
/// distinguir mayusculas), sin subcarpetas; lo demas, `None`.
fn de_ruta(ruta: &str) -> Option<(Tipo, &str)> {
    let (tipo, n) = match ruta.strip_prefix(".claude/skills/") {
        Some(r) => (Tipo::Skill, r.strip_suffix("/SKILL.md")?),
        None => {
            let (n, ext) = ruta.strip_prefix(".claude/agents/")?.rsplit_once('.')?;
            if !ext.eq_ignore_ascii_case("md") {
                return None;
            }
            (Tipo::Agente, n)
        }
    };
    (!n.is_empty() && !n.contains('/')).then_some((tipo, n))
}

/// Las skills de `.claude/skills` y los agentes de `.claude/agents` del
/// proyecto en `base` (un commit o una ref, en produccion `origin/develop`),
/// leidos con git: lo que el PR anada en su arbol no cuenta (decision 2).
/// Los agentes van al inventario, nunca al catalogo.
pub fn de_base(git: &Git, dir: &Path, base: &str) -> Result<Lectura, Informe> {
    const OP: &str = "revisoras";
    let listado = crate::git::exigir(
        git,
        dir,
        OP,
        Subcomando::LsTree,
        &[
            "-r",
            "--full-tree",
            "--name-only",
            "--end-of-options",
            base,
            "--",
            ".claude/skills",
            ".claude/agents",
        ],
    )?;
    let (rutas, tipos): (Vec<&str>, Vec<(Tipo, &str)>) = listado
        .lines()
        .filter_map(|r| de_ruta(r).map(|t| (r, t)))
        .unzip();
    let contenidos = crate::git::estado::leer_blobs(git, dir, OP, base, &rutas)?;
    let mut l = Lectura::default();
    for ((ruta, (tipo, carpeta)), texto) in rutas.iter().zip(tipos).zip(contenidos) {
        let Some(texto) = texto else { continue };
        let nombre = inventario::nombre_de(&texto, carpeta);
        if tipo == Tipo::Skill
            && let Some(r) = recurso_de(&nombre, &texto, &format!("{base}:{ruta}"))
        {
            l.revisoras.push(r);
        }
        l.entradas.push(Entrada {
            tipo,
            id: nombre,
            origen: Origen::Proyecto,
        });
    }
    Ok(l)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_bloque_yaml_se_lee_y_lo_demas_no_es_revisora() {
        let t = "---\nname: x\n---\n\ntexto\n\n```yaml\nrol: revisor\npatrones_archivo: [\"**/*.rs\"]   # nota\n```\n\nmas\n";
        let r = revisora_de("p:x", t, "x");
        assert_eq!(r.map(|r| r.patrones), Some(vec!["**/*.rs".to_owned()]));
        // Sin bloque, sin cierre, otro rol o yaml roto: no es revisora.
        assert!(revisora_de("p:x", "---\nname: x\n---\n", "x").is_none());
        assert!(revisora_de("p:x", "```yaml\nrol: revisor\n", "x").is_none());
        assert!(revisora_de("p:x", "```yaml\nrol: ejecucion\n```\n", "x").is_none());
        // F4-6: una skill de ejecucion entra en el catalogo con sus metadatos.
        let e = recurso_de(
            "p:x",
            "```yaml\nrol: ejecucion\netiquetas: [a, b]\ndominios: [rendimiento]\nprioridad: 10\n```\n",
            "x",
        );
        assert_eq!(
            e.map(|e| (e.rol, e.etiquetas, e.dominios, e.prioridad)),
            Some((
                "ejecucion".to_owned(),
                vec!["a".to_owned(), "b".to_owned()],
                vec!["rendimiento".to_owned()],
                10
            ))
        );
        assert!(recurso_de("p:x", "```yaml\nrol: otro\n```\n", "x").is_none());
        assert!(revisora_de("p:x", "```yaml\nrol: [\n```\n", "x").is_none());
        // Un bloque mas alla de la cabecera no cuenta.
        let lejos = format!(
            "{}\n```yaml\nrol: revisor\n```\n",
            "a".repeat(MAX_CABECERA as usize)
        );
        assert!(revisora_de("p:x", &lejos, "x").is_none());
    }

    /// A5-04: `de_base` lee tambien los agentes de `.claude/agents` de la
    /// base (`<n>.md`, sin subcarpetas) y los da al inventario con origen
    /// `Proyecto`; un bloque yaml en un agente no lo mete en el catalogo.
    #[test]
    fn de_base_lee_los_agentes_del_proyecto() -> crate::git::prueba::R<()> {
        use crate::git::prueba::{aislar, carpeta, entorno, sh};
        let raiz = carpeta("catalogo-agentes-de-base")?;
        aislar(&raiz)?;
        sh(&raiz, &raiz, &["init", "-q", "-b", "develop", "repo"])?;
        let repo = raiz.join("repo");
        let revisor = "```yaml\nrol: revisor\n```\n";
        for (ruta, texto) in [
            (
                ".claude/agents/mi-agente.MD",
                format!("---\nname: mi-agente\n---\n{revisor}"),
            ),
            (".claude/agents/sub/x.md", "---\nname: x\n---\n".to_owned()),
            (".claude/agents/nota.txt", "nota".to_owned()),
            (
                ".claude/skills/s/SKILL.md",
                format!("---\nname: s\n---\n{revisor}"),
            ),
        ] {
            let f = repo.join(ruta);
            std::fs::create_dir_all(f.parent().ok_or("sin padre")?)?;
            std::fs::write(f, texto)?;
        }
        sh(&raiz, &repo, &["add", "."])?;
        sh(&raiz, &repo, &["commit", "-q", "-m", "inicial"])?;
        let git = Git::nuevo().con_entorno(entorno(&raiz));
        let l = de_base(&git, &repo, "develop").map_err(|i| i.linea())?;
        let entrada = |tipo, id: &str| Entrada {
            tipo,
            id: id.to_owned(),
            origen: Origen::Proyecto,
        };
        assert_eq!(
            l.entradas,
            [
                entrada(Tipo::Agente, "mi-agente"),
                entrada(Tipo::Skill, "s")
            ]
        );
        let ids: Vec<&str> = l.revisoras.iter().map(|r| r.id.as_str()).collect();
        assert_eq!(ids, ["s"]);
        Ok(())
    }

    #[test]
    fn el_catalogo_no_depende_del_orden() {
        let r = |id: &str| Revisora {
            id: id.to_owned(),
            rol: "revisor".to_owned(),
            etiquetas: Vec::new(),
            dominios: Vec::new(),
            prioridad: 0,
            patrones: Vec::new(),
            fallback: false,
            umbral_dominios: None,
            ruta: String::new(),
        };
        // TASK-203: la misma skill en dos plugins entra una vez, la de
        // `taskcodetwo` si esta (no `taskcodetwox`); si no, la de menor id,
        // lea en el orden que lea.
        let leidas = vec![
            r("taskcode-plugin:x"),
            r("taskcodetwo:x"),
            r("b:y"),
            r("a:y"),
            r("taskcodetwox:z"),
            r("c:z"),
        ];
        let ids = |v: Vec<Revisora>| -> Vec<String> {
            sin_repetir_nombre(v).into_iter().map(|r| r.id).collect()
        };
        let mut al_reves = leidas.clone();
        al_reves.reverse();
        assert_eq!(ids(leidas), ["taskcodetwo:x", "a:y", "c:z"]);
        assert_eq!(ids(al_reves), ["taskcodetwo:x", "a:y", "c:z"]);
        let a = Catalogo::nuevo(vec![r("b"), r("a"), r("b")]);
        let b = Catalogo::nuevo(vec![r("a"), r("b")]);
        assert_eq!(a, b);
        assert_eq!(a.revisoras().len(), 2);
        // La huella no depende de la ruta de lectura, si de lo declarado.
        let en = |ruta: &str| Revisora {
            ruta: ruta.to_owned(),
            ..r("x")
        };
        let huella = |r: Revisora| Catalogo::nuevo(vec![r]).huella();
        assert_eq!(
            huella(en("C:/u1/.claude/x/SKILL.md")),
            huella(en("/home/u2/.claude/x/SKILL.md"))
        );
        assert_ne!(
            huella(en("x")),
            huella(Revisora {
                prioridad: 1,
                ..en("x")
            })
        );
    }
}
