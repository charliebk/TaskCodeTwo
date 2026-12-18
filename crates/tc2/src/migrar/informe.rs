//! `tc2 actualizar --informe --desde <sha>` (TASK-212c; ADR F1-12, adenda
//! TASK-211): demuestra por tarea, campo y fichero que la migracion de
//! `<sha>` no perdio nada. Solo lee: ni cerrojo, ni marcador, ni `fetch`, ni
//! `push`.
//!
//! El origen sale de los bytes de `<sha>` ([`super::tareas_016`],
//! [`crate::tarea::yaml::partir`], [`super::formato2::plana_016`] y su
//! arbol), nunca de [`legado::FILAS`]. El destino es lo escrito en el commit
//! de formato 2 de esa migracion en la rama de estado (no su punta: lo que
//! se hizo despues no es una perdida), leido con git: nada se recalcula con
//! la conversion. El catalogo solo da el nombre de destino de cada clave o
//! fichero ([`legado::en_tarea_2`], [`legado::al_legado`]); el valor se
//! compara de lo leido, por su valor YAML (comillas, `null`/`~` y `\r\n` no
//! son perdidas; un `"10"` que pasa a `10`, si).
//!
//! Las recuperaciones del legado de `<sha>` (TASK-212d) son una fuente mas,
//! solo para `legado.<k>` de `TASK-NNN#k` (TASK-216, decisiones de Carlos):
//! los commits de la misma ref que la migracion, por `--ancestry-path`
//! detras de ella, cuya ultima linea `Operacion:` es la de la recuperacion
//! de `<sha>` entero ([`historia::es_recuperacion`]); de cada uno, solo las
//! claves de `legado:` que anade a cada `tarea.md` frente a su padre
//! ([`anadidas`]), comparadas por su valor YAML como las demas. Varias se
//! unen por tarea y clave; la linea dice cuantas con `recuperaciones=`.
//! Cuerpo, config y ficheros se siguen comparando solo con la migracion.
//! Fuera de alcance: los proyectos migrados sin trailer `Migrado-desde`
//! (solo por la rama de formato 2), que ya salen `sin-migracion`.
//!
//! Capas puras: [`campos`] (cada clave del frontmatter y el cuerpo de una
//! tarea, `TASK-NNN#clave`), [`config`] (cada clave de la config plana,
//! `config#clave`, contra su copia en el legado) y [`ficheros`] (cada fichero
//! versionado que va a la rama de estado, por objeto y modo, con su ruta de
//! origen). `.git/taskcode/` lo sigue escribiendo el clon tras migrar: lo que
//! ya no es lo del legado sale aparte (`cambiado`) y no cuenta como perdido.

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::Value;

use super::historia::rechazada;
use super::{CONFIG, NOMBRE, formato2, historia, legado};
use crate::contrato::{Informe, Resultado};
use crate::git::estado::{self as ge, Entrada};
use crate::git::{self, Git, Subcomando};
use crate::i18n::Mensaje;
use crate::i18n::catalogo::actualizar as txt;

/// Lo que se nombra de una tarea cuyo `tarea.md` de origen no se lee: se
/// compara entero.
const TAREA_MD: &str = "tarea.md";

/// Lo que se nombra del cuerpo de una tarea (fila 2 del ADR).
const CUERPO: &str = "cuerpo";

/// Prefijo de las perdidas de la config (decision de Carlos).
const PREFIJO_CONFIG: &str = "config";

/// Un `tarea.md` partido: sus claves en orden, su frontmatter como valor
/// YAML y su cuerpo.
fn frontmatter(texto: &str) -> Option<(Vec<String>, Value, &str)> {
    let p = crate::tarea::yaml::partir(texto).ok()?;
    let v: Value = crate::tarea::yaml::decodificar(&p.yaml()).ok()?;
    let claves = p.entradas.iter().map(|e| e.clave.clone()).collect();
    Some((claves, v, p.cuerpo))
}

/// El valor de `ruta` (claves anidadas) en `v`.
fn en<'a>(v: &'a Value, ruta: &[&str]) -> Option<&'a Value> {
    ruta.iter().try_fold(v, |v, k| v.get(k))
}

/// Las claves del frontmatter de la tarea `id` de la 0.16 (`origen`) y su
/// cuerpo, comparadas con su `tarea.md` de la rama de estado (`destino`):
/// cuantas claves se compararon y las perdidas (`id#clave`, `id#cuerpo`).
/// Cada clave vale si su valor esta, igual, donde la deja el catalogo
/// ([`legado::en_tarea_2`]) o bajo `legado:` (el `estado` que no casa con
/// la carpeta, fila 18), o entre las claves de legado que anadieron las
/// recuperaciones (`recuperadas`, de [`anadidas`]), con el mismo valor. Un
/// origen que no se lee se compara entero (`id#tarea.md`); un destino que
/// no se lee lo pierde todo salvo lo recuperado.
pub(super) fn campos(
    id: &str,
    origen: Option<&str>,
    destino: Option<&str>,
    recuperadas: &[(String, Value)],
) -> (usize, Vec<String>) {
    let perdido = |c: &str| format!("{id}#{c}");
    let Some((claves, vo, cuerpo)) = origen.and_then(frontmatter) else {
        let igual = origen.is_some() && origen == destino;
        return (
            0,
            if igual {
                Vec::new()
            } else {
                vec![perdido(TAREA_MD)]
            },
        );
    };
    let d = destino.and_then(frontmatter);
    let mut perdidos = Vec::new();
    for k in &claves {
        let esta = vo.get(k).is_some_and(|valor| {
            let migrada = d.as_ref().is_some_and(|(_, vd, _)| {
                [
                    legado::en_tarea_2(k),
                    vec![crate::tarea::LEGADO, k.as_str()],
                ]
                .iter()
                .any(|r| en(vd, r) == Some(valor))
            });
            migrada || recuperadas.iter().any(|(rk, rv)| rk == k && rv == valor)
        });
        if !esta {
            perdidos.push(perdido(k));
        }
    }
    if d.as_ref().map(|(_, _, c)| *c) != Some(cuerpo) {
        perdidos.push(perdido(CUERPO));
    }
    (claves.len(), perdidos)
}

/// Las claves de `legado:` (con su valor YAML) que estan en el `tarea.md`
/// `despues` (el del commit de una recuperacion) y no en `antes` (el de su
/// padre): lo que anadio la recuperacion (decision 2 de Carlos en
/// TASK-216). Una clave que ya estaba, aunque cambie de valor, no cuenta;
/// un texto que no se lee no tiene legado.
pub(super) fn anadidas(antes: Option<&str>, despues: Option<&str>) -> Vec<(String, Value)> {
    let legado = |t: Option<&str>| {
        t.and_then(frontmatter)
            .and_then(|(_, v, _)| v.get(crate::tarea::LEGADO)?.as_object().cloned())
            .unwrap_or_default()
    };
    let previo = legado(antes);
    legado(despues)
        .into_iter()
        .filter(|(k, _)| !previo.contains_key(k))
        .collect()
}

/// Las claves de la config plana de la 0.16 (`origen`, de
/// [`formato2::plana_016`]) comparadas con su copia en el legado de la rama
/// de estado (`destino`, el texto de `legado/.taskcode/config.yml`): las que
/// no estan con el mismo valor, como `config#clave`. Sin copia o con una que
/// la 0.16 no lee, todas.
pub(super) fn config(origen: &[(String, Value)], destino: Option<&str>) -> Vec<String> {
    let copia = destino
        .and_then(|t| formato2::plana_016(t).ok())
        .unwrap_or_default();
    origen
        .iter()
        .filter(|par| !copia.contains(par))
        .map(|(k, _)| format!("{PREFIJO_CONFIG}#{k}"))
        .collect()
}

/// Donde deja la migracion el fichero versionado `e` de la 0.16 en la rama
/// de estado: lo de `tareas/` donde lo pone [`historia::aplanar`] con los
/// movimientos `movs` (el `.gitkeep` de una carpeta de estado desaparece, y
/// el `tarea.md` de una tarea lo compara [`campos`]); lo que va al legado,
/// en su destino ([`legado::al_legado`]). `None` si no va a la rama de
/// estado.
fn en_la_rama_de_estado(e: &Entrada, movs: &[historia::Movimiento<'_>]) -> Option<String> {
    let Some(dentro) = e.ruta.strip_prefix("tareas/") else {
        return legado::al_legado(&e.ruta).map(|a| a.destino);
    };
    if super::ruta_016(&e.ruta).is_some_and(|r| r.resto == TAREA_MD) {
        return None;
    }
    let suelta = Entrada {
        ruta: dentro.to_owned(),
        ..e.clone()
    };
    historia::aplanar(std::slice::from_ref(&suelta), movs)
        .ok()?
        .pop()
        .map(|x| x.ruta)
}

/// Los ficheros versionados de la 0.16 (`origen`, el arbol de la base) que
/// van a la rama de estado, comparados por objeto y modo con lo escrito
/// (`destino`, el arbol del commit de formato 2): cuantos se compararon y
/// los perdidos, por su ruta de origen.
pub(super) fn ficheros(origen: &[Entrada], destino: &[Entrada]) -> (usize, Vec<String>) {
    let por_ruta: BTreeMap<&str, &Entrada> = destino.iter().map(|e| (e.ruta.as_str(), e)).collect();
    // Las tareas que mueve la migracion: las carpetas con `tarea.md`.
    let tareas: Vec<(String, String, &str)> = origen
        .iter()
        .filter_map(|e| super::ruta_016(&e.ruta).filter(|r| r.resto == TAREA_MD))
        .map(|r| (format!("{}/{}", r.carpeta, r.tarea), r.id, r.estado))
        .collect();
    let movs: Vec<historia::Movimiento<'_>> = tareas
        .iter()
        .map(|(origen, destino, estado)| historia::Movimiento {
            origen,
            destino,
            estado,
            hash: None,
        })
        .collect();
    let mut n = 0;
    let mut perdidos = Vec::new();
    for e in origen {
        let Some(a) = en_la_rama_de_estado(e, &movs) else {
            continue;
        };
        n += 1;
        match por_ruta.get(a.as_str()) {
            Some(d) if d.sha == e.sha && d.modo == e.modo => {}
            _ => perdidos.push(e.ruta.clone()),
        }
    }
    (n, perdidos)
}

/// El commit de formato 2 de la migracion de `base` en la rama de estado
/// (la local o, sin ella, la de `origin`): el hijo del aplanado que lleva el
/// trailer de `base` ([`historia::trailer`]) con el asunto de
/// [`historia::ASUNTO_FORMATO_2`], o el propio aplanado si la migracion no
/// escribio ese commit. No mira la punta: lo de despues no es la migracion.
/// Devuelve el commit y la ref donde se encontro (TASK-216: en ella se
/// buscan las recuperaciones). Sin el, `rechazada motivo=sin-migracion`:
/// `base` no es la base de ninguna migracion (la recuperacion lo exige
/// antes de escribir, TASK-212d).
pub(super) fn migracion(
    g: &Git,
    principal: &Path,
    base: &str,
) -> Result<(String, String), Informe> {
    let rama = crate::huella::RAMA_ESTADO;
    let trailer = historia::trailer(base);
    for r in [
        format!("refs/heads/{rama}"),
        format!("refs/remotes/{}/{rama}", git::REMOTO),
    ] {
        if git::commit_de(g, principal, NOMBRE, &r)?.is_none() {
            continue;
        }
        let con_trailer = git::exigir(
            g,
            principal,
            NOMBRE,
            Subcomando::Log,
            &[
                "--format=%H",
                "--fixed-strings",
                &format!("--grep={trailer}"),
                "--end-of-options",
                &r,
            ],
        )?;
        for aplanado in con_trailer.lines().map(str::trim).filter(|l| !l.is_empty()) {
            if !historia::lleva_trailer(g, principal, aplanado, &trailer)? {
                continue;
            }
            let hijos = git::exigir(
                g,
                principal,
                NOMBRE,
                Subcomando::Log,
                &[
                    "--ancestry-path",
                    "--format=%H%x09%P%x09%s",
                    "--end-of-options",
                    &format!("{aplanado}..{r}"),
                ],
            )?;
            let formato2 = hijos
                .lines()
                .filter_map(|l| {
                    let mut c = l.splitn(3, '\t');
                    Some((c.next()?, c.next()?, c.next()?))
                })
                .find(|(_, padres, asunto)| {
                    *padres == aplanado && *asunto == historia::ASUNTO_FORMATO_2
                })
                .map_or(aplanado, |(h, _, _)| h);
            return Ok((formato2.to_owned(), r));
        }
    }
    Err(rechazada(
        "sin-migracion",
        Mensaje::nuevo(&txt::INFORME_SIN_MIGRACION)
            .con("desde", base)
            .con("rama", rama),
    ))
}

/// Los commits de recuperacion del legado de `base` en la ref `rama`
/// detras de la migracion `m` (`--ancestry-path m..rama`, la misma ref
/// donde se encontro `m`): los que tienen `recuperar-legado` en el mensaje
/// y cuya ultima linea `Operacion:` ([`crate::estado::anotacion_de`]) es la
/// de la recuperacion de `base` entero ([`historia::es_recuperacion`]).
fn recuperaciones(
    g: &Git,
    principal: &Path,
    base: &str,
    m: &str,
    rama: &str,
) -> Result<Vec<String>, Informe> {
    let candidatos = git::exigir(
        g,
        principal,
        NOMBRE,
        Subcomando::Log,
        &[
            "--ancestry-path",
            "--format=%H",
            "--fixed-strings",
            &format!("--grep={}", historia::RECUPERAR_LEGADO),
            "--end-of-options",
            &format!("{m}..{rama}"),
        ],
    )?;
    let mut v = Vec::new();
    for c in candidatos.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let mensaje = ge::mensaje_de(g, principal, NOMBRE, c)?;
        if crate::estado::anotacion_de(&mensaje)
            .is_some_and(|a| historia::es_recuperacion(&a, base))
        {
            v.push(c.to_owned());
        }
    }
    Ok(v)
}

/// Un fichero de `.git/taskcode/` comparado con su copia en el legado de la
/// migracion (TASK-093a: lo que `desinstalar --taskcode` puede borrar).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Local {
    /// `.git/taskcode/<rel>`.
    pub ruta: String,
    /// Donde quedo su dato: `<commit de la migracion>:<ruta en el legado>`.
    pub a: String,
    /// sha256 de los bytes que se compararon.
    pub hash: String,
}

/// Lo que calcula el informe sin perdida (TASK-093a: la parte de calculo de
/// [`evaluar`], que presenta [`informe`] y consume `desinstalar --taskcode`): los
/// recuentos del origen, lo perdido y donde esta cada fichero local.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Veredicto {
    /// `desde` resuelto a su SHA.
    pub base: String,
    /// El commit de formato 2 de la migracion ([`migracion`]).
    pub migracion: String,
    pub recuperaciones: usize,
    pub tareas: usize,
    pub campos: usize,
    pub config: usize,
    pub ficheros: usize,
    /// Los ficheros de `.git/taskcode/` que van al legado, en orden de ruta.
    pub locales: Vec<Local>,
    /// Los de `locales` cuyos bytes ya no son los del legado.
    pub cambiados: Vec<String>,
    pub perdidos: Vec<String>,
}

/// La orden `actualizar --informe --desde <desde>` en `dir`: `ok ...
/// perdidos=0` con los recuentos del origen, o `rechazada motivo=perdidos`
/// (3) con la lista entera de lo perdido (`perdido=`). Sin tareas de la 0.16
/// ni config en `desde`, `rechazada motivo=sin-origen`; sin migracion de
/// `desde` en la rama de estado, `rechazada motivo=sin-migracion`.
pub(super) fn orden(g: &Git, dir: &Path, desde: &str) -> Informe {
    evaluar(g, dir, desde).map_or_else(|i| i, |v| informe(&v))
}

/// El calculo del informe: el [`Veredicto`], o la linea que lo para
/// (`sin-origen`, `sin-migracion`, `desde`, `config-016` o un error).
pub(super) fn evaluar(g: &Git, dir: &Path, desde: &str) -> Result<Veredicto, Informe> {
    let super::Origen {
        principal,
        base,
        tareas,
        texto_config,
    } = super::origen(g, dir, desde)?;
    if tareas.is_empty() && texto_config.is_none() {
        return Err(rechazada(
            "sin-origen",
            Mensaje::nuevo(&txt::INFORME_SIN_ORIGEN).con("desde", base.as_str()),
        ));
    }
    let plana = formato2::plana_016(texto_config.as_deref().unwrap_or_default())
        .map_err(super::config_016)?;
    let (m, rama) = migracion(g, &principal, &base)?;
    let recs = recuperaciones(g, &principal, &base, &m, &rama)?;
    let mut r = Veredicto {
        recuperaciones: recs.len(),
        tareas: tareas.len(),
        config: plana.len(),
        ..Veredicto::default()
    };

    let rutas: Vec<String> = tareas
        .iter()
        .map(|t| format!("{}/{TAREA_MD}", t.id))
        .collect();
    let refs: Vec<&str> = rutas.iter().map(String::as_str).collect();
    // Lo que anadio cada recuperacion, unido por tarea (y clave en `campos`).
    let mut recuperadas: Vec<Vec<(String, Value)>> = vec![Vec::new(); tareas.len()];
    for c in &recs {
        let antes = ge::leer_blobs(g, &principal, NOMBRE, &format!("{c}^"), &refs)?;
        let despues = ge::leer_blobs(g, &principal, NOMBRE, c, &refs)?;
        for ((de_tarea, a), d) in recuperadas.iter_mut().zip(antes).zip(despues) {
            de_tarea.extend(anadidas(a.as_deref(), d.as_deref()));
        }
    }
    let escritas = ge::leer_blobs(g, &principal, NOMBRE, &m, &refs)?;
    for ((t, escrita), recuperada) in tareas.iter().zip(escritas).zip(&recuperadas) {
        let (n, perdidos) = campos(&t.id, t.texto.as_deref(), escrita.as_deref(), recuperada);
        r.campos += n;
        r.perdidos.extend(perdidos);
    }

    let copia = legado::al_legado(CONFIG).map(|a| a.destino);
    let copia = match copia {
        Some(c) => ge::leer_blobs(g, &principal, NOMBRE, &m, &[c.as_str()])?
            .pop()
            .flatten(),
        None => None,
    };
    r.perdidos.extend(config(&plana, copia.as_deref()));

    let origen = ge::entradas_de_arbol(g, &principal, NOMBRE, &base)?;
    let destino = ge::entradas_de_arbol(g, &principal, NOMBRE, &m)?;
    let (n, perdidos) = ficheros(&origen, &destino);
    r.ficheros = n;
    r.perdidos.extend(perdidos);

    let comun = ge::dir_comun(g, &principal, NOMBRE)?;
    let locales: Vec<(String, Vec<u8>, String)> = super::leer_git_taskcode(&comun)?
        .unwrap_or_default()
        .into_iter()
        .filter_map(|l| {
            let a = legado::al_legado(&l.ruta)?;
            Some((l.ruta, l.bytes, format!("{m}:{}", a.destino)))
        })
        .collect();
    let nombres: Vec<String> = locales.iter().map(|(_, _, n)| n.clone()).collect();
    let escritos = ge::leer_objetos(g, &principal, NOMBRE, &nombres)?;
    for ((ruta, bytes, a), escrito) in locales.into_iter().zip(escritos) {
        if escrito.as_deref() != Some(bytes.as_slice()) {
            r.cambiados.push(ruta.clone());
        }
        r.locales.push(Local {
            ruta,
            a,
            hash: distribucion::sha256::hex(&bytes),
        });
    }
    r.base = base;
    r.migracion = m;
    Ok(r)
}

/// La linea final del informe: la presentacion de [`Veredicto`].
fn informe(r: &Veredicto) -> Informe {
    let (base, m) = (r.base.as_str(), r.migracion.as_str());
    let mut i = if r.perdidos.is_empty() {
        Informe::nuevo(NOMBRE, Resultado::Ok)
    } else {
        Informe::nuevo(NOMBRE, Resultado::Rechazada).con("motivo", "perdidos")
    }
    .con("informe", "si")
    .con("desde", base)
    .con("migracion", m)
    .con("recuperaciones", r.recuperaciones.to_string())
    .con("tareas", r.tareas.to_string())
    .con("campos", r.campos.to_string())
    .con("config", r.config.to_string())
    .con("ficheros", r.ficheros.to_string())
    .con("locales", r.locales.len().to_string())
    .con("cambiados", r.cambiados.len().to_string());
    if !r.cambiados.is_empty() {
        i = i.con_lista("cambiado", r.cambiados.clone());
    }
    i = i.con("perdidos", r.perdidos.len().to_string());
    if r.perdidos.is_empty() {
        return i;
    }
    // La lista entera, tambien en JSON (no la recorta como el criterio).
    i.con_lista("perdido", r.perdidos.clone()).diagnostico(
        Mensaje::nuevo(&txt::INFORME_PERDIDOS).con("perdidos", r.perdidos.len().to_string()),
    )
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod tests {
    use super::*;

    /// Una tarea de la 0.16 con claves renombradas, de legado, una
    /// desconocida y el `estado` que no casa con la carpeta.
    const ORIGEN: &str = "---\r\nid: TASK-010\r\ntitulo: Diez\r\nsprint: 4\r\nestado: planificada\r\nmodelo_sugerido: opus\r\nregla_seleccion_skill: ~\r\nrevision_codex: true\r\nzonas: \"1\"\r\n---\r\n## Objetivo\r\n\r\nDiez.\r\n";

    /// Lo escrito en la rama de estado para [`ORIGEN`], a mano: comillas,
    /// `null` y `\n` donde el origen no las tiene.
    const DESTINO: &str = "---\nformato: 2\nid: \"TASK-010\"\ntitulo: \"Diez\"\nsprint: 4\nestado: \"terminada\"\nroles:\n  diseno: {modelo: null, skills: [], regla: null}\n  implementacion: {modelo: \"opus\", skills: [], regla: null}\n  revision: {agente: null, modelo: null, skills: [], regla: null}\nlegado:\n  estado: planificada\n  revision_codex: true\n  zonas: \"1\"\n---\n## Objetivo\r\n\r\nDiez.\r\n";

    /// C1 y C2 de TASK-212c, capa `campos`: comillas, `~`/`null` y `\r\n`
    /// del frontmatter no son perdidas; una clave quitada, un valor
    /// cambiado (tambien de texto a numero), una del legado quitada o el
    /// cuerpo cambiado si, cada una con su nombre; sin destino, todo.
    #[test]
    fn campos_por_valor() {
        assert_eq!(
            campos("TASK-010", Some(ORIGEN), Some(DESTINO), &[]),
            (8, vec![])
        );
        for (de, a, perdido) in [
            ("sprint: 4\n", "", "sprint"),
            ("titulo: \"Diez\"", "titulo: \"Once\"", "titulo"),
            ("  revision_codex: true\n", "", "revision_codex"),
            ("  estado: planificada\n", "", "estado"),
            ("modelo: \"opus\"", "modelo: \"sonnet\"", "modelo_sugerido"),
            ("zonas: \"1\"", "zonas: 1", "zonas"),
            ("Diez.\r\n", "Diez.\n", "cuerpo"),
        ] {
            let d = DESTINO.replacen(de, a, 1);
            assert_ne!(d, DESTINO, "{de}");
            assert_eq!(
                campos("TASK-010", Some(ORIGEN), Some(&d), &[]),
                (8, vec![format!("TASK-010#{perdido}")]),
                "{de}"
            );
        }
        let (n, todo) = campos("TASK-010", Some(ORIGEN), None, &[]);
        assert_eq!((n, todo.len()), (8, 9), "{todo:?}");
        // Un origen que no se lee se compara entero.
        assert_eq!(
            campos("TASK-011", Some("x\n"), Some("x\n"), &[]),
            (0, vec![])
        );
        assert_eq!(
            campos("TASK-011", Some("x\n"), Some("y\n"), &[]),
            (0, vec!["TASK-011#tarea.md".to_owned()])
        );
        assert_eq!(
            campos("TASK-011", None, None, &[]),
            (0, vec!["TASK-011#tarea.md".to_owned()])
        );
    }

    /// TASK-216, decisiones 2 y 3 de Carlos, capa `campos`: lo recuperado
    /// salva una clave que la migracion no escribio solo con el mismo valor
    /// YAML (`"1"` frente a `1` sigue siendo perdida) y solo esa clave: no
    /// el cuerpo ni otra clave.
    #[test]
    fn campos_con_lo_recuperado() {
        let sin = DESTINO
            .replacen("  revision_codex: true\n", "", 1)
            .replacen("  zonas: \"1\"\n", "", 1)
            .replacen("Diez.\r\n", "Diez.\n", 1);
        assert_eq!(
            campos("TASK-010", Some(ORIGEN), Some(&sin), &[]),
            (
                8,
                vec![
                    "TASK-010#revision_codex".to_owned(),
                    "TASK-010#zonas".to_owned(),
                    "TASK-010#cuerpo".to_owned(),
                ]
            )
        );
        let rec = |pares: &[(&str, Value)]| -> Vec<(String, Value)> {
            pares
                .iter()
                .map(|(k, v)| ((*k).to_owned(), v.clone()))
                .collect()
        };
        let buenas = rec(&[
            ("revision_codex", Value::Bool(true)),
            ("zonas", Value::String("1".to_owned())),
        ]);
        assert_eq!(
            campos("TASK-010", Some(ORIGEN), Some(&sin), &buenas),
            (8, vec!["TASK-010#cuerpo".to_owned()])
        );
        let otro_valor = rec(&[
            ("revision_codex", Value::Bool(false)),
            ("zonas", Value::from(1)),
        ]);
        assert_eq!(
            campos("TASK-010", Some(ORIGEN), Some(&sin), &otro_valor),
            (
                8,
                vec![
                    "TASK-010#revision_codex".to_owned(),
                    "TASK-010#zonas".to_owned(),
                    "TASK-010#cuerpo".to_owned(),
                ]
            )
        );
    }

    /// TASK-216, decision 2 de Carlos: de una recuperacion solo cuentan las
    /// claves de `legado:` que no estaban en el padre, con su valor; las que
    /// ya estaban (aunque cambien) no, y sin `legado:` o sin texto, nada.
    #[test]
    fn anadidas_solo_lo_nuevo_del_legado() {
        let antes = DESTINO.replacen("  zonas: \"1\"\n", "", 1);
        let despues = antes.replacen(
            "  revision_codex: true\n",
            "  revision_codex: false\n  zonas: \"1\"\n  nueva: 10\n",
            1,
        );
        assert_eq!(
            anadidas(Some(&antes), Some(&despues)),
            [
                ("nueva".to_owned(), Value::from(10)),
                ("zonas".to_owned(), Value::String("1".to_owned())),
            ]
        );
        assert!(anadidas(Some(&antes), Some(&antes)).is_empty());
        assert_eq!(anadidas(None, Some(DESTINO)).len(), 3);
        assert!(anadidas(Some(DESTINO), None).is_empty());
        let sin_legado = DESTINO.replacen(
            "legado:\n  estado: planificada\n  revision_codex: true\n  zonas: \"1\"\n",
            "",
            1,
        );
        assert_ne!(sin_legado, DESTINO);
        assert!(anadidas(None, Some(&sin_legado)).is_empty());
    }

    /// C2 de TASK-212c, capa `config`: cada clave contra la copia del
    /// legado, con su valor; las perdidas como `config#clave` (decision de
    /// Carlos), todas si no hay copia o la 0.16 no la leeria.
    #[test]
    fn config_por_clave() {
        let texto =
            "# nota\r\nrama_base: develop\nmodo_flujo: automatico # c\ntimeout_verificacion: 60\n";
        let plana = formato2::plana_016(texto).unwrap();
        assert!(config(&plana, Some(texto)).is_empty());
        assert!(
            config(
                &plana,
                Some("modo_flujo: \"automatico\"\nrama_base: develop\ntimeout_verificacion: 60\n")
            )
            .is_empty()
        );
        assert_eq!(
            config(&plana, Some(&texto.replace("develop", "main"))),
            ["config#rama_base"]
        );
        assert_eq!(
            config(&plana, Some(&texto.replace("60", "\"60\""))),
            ["config#timeout_verificacion"]
        );
        let todas = [
            "config#rama_base",
            "config#modo_flujo",
            "config#timeout_verificacion",
        ];
        assert_eq!(config(&plana, None), todas);
        assert_eq!(config(&plana, Some("sin dos puntos\n")), todas);
    }

    fn e(modo: &str, sha: &str, ruta: &str) -> Entrada {
        Entrada {
            modo: modo.to_owned(),
            sha: sha.to_owned(),
            ruta: ruta.to_owned(),
        }
    }

    /// C2 de TASK-212c, capa `ficheros`: cada fichero que va a la rama de
    /// estado, en su sitio (aplanado o legado), con el mismo objeto y modo;
    /// el `tarea.md` (lo mira `campos`), el `.gitkeep` de las carpetas de
    /// estado y lo que no va a la rama de estado no cuentan.
    #[test]
    fn ficheros_por_objeto_y_modo() {
        let origen = [
            e("100644", "a1", "tareas/04-terminadas/TASK-002/tarea.md"),
            e(
                "100755",
                "a2",
                "tareas/04-terminadas/TASK-002/planificacion/x.sh",
            ),
            e("100644", "a3", "tareas/00-planificadas/.gitkeep"),
            e("100644", "a4", "tareas/ROADMAP.md"),
            e("100644", "a5", "tareas/00-planificadas/TASK-009/suelto.md"),
            e("100644", "a6", "docs/BOARD.md"),
            e("100644", "a7", ".taskcode/config.yml"),
            e("100644", "a8", "src/main.rs"),
            e("100644", "a9", "CHANGELOG.md"),
        ];
        let destino = vec![
            e("100644", "b1", "TASK-002/tarea.md"),
            e("100755", "a2", "TASK-002/planificacion/x.sh"),
            e("100644", "a4", "ROADMAP.md"),
            e("100644", "a5", "00-planificadas/TASK-009/suelto.md"),
            e("100644", "a6", "legado/docs/BOARD.md"),
            e("100644", "a7", "legado/.taskcode/config.yml"),
        ];
        assert_eq!(ficheros(&origen, &destino), (5, vec![]));
        let cambiar = |ruta: &str, f: &dyn Fn(&mut Entrada)| {
            let mut d = destino.clone();
            d.iter_mut().filter(|x| x.ruta == ruta).for_each(f);
            ficheros(&origen, &d).1
        };
        assert_eq!(
            cambiar("TASK-002/planificacion/x.sh", &|x| x.modo =
                "100644".to_owned()),
            ["tareas/04-terminadas/TASK-002/planificacion/x.sh"]
        );
        assert_eq!(
            cambiar("legado/docs/BOARD.md", &|x| x.sha = "c6".to_owned()),
            ["docs/BOARD.md"]
        );
        assert_eq!(
            cambiar("ROADMAP.md", &|x| x.ruta = "otro.md".to_owned()),
            ["tareas/ROADMAP.md"]
        );
        assert_eq!(ficheros(&origen, &[]).1.len(), 5);
    }
}
