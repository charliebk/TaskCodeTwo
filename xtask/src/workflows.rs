//! Lint de lista blanca de los workflows de verificacion (TASK-041, F5-1).
//!
//! ADR F1-8, decision 1: los workflows de TaskCode separan dos clases de jobs
//! (ejecuta: solo `contents: read` y ningun secreto; privilegio: escribe, y
//! lee el PR solo como datos) y el lint se formula como **lista blanca**:
//!
//! - eventos admitidos: `workflow_call`, `pull_request`, `push`,
//!   `merge_group` y `workflow_dispatch` (fuera `pull_request_target`,
//!   `repository_dispatch`, `workflow_run`, comentarios...);
//! - bloque `permissions` arriba y en cada job, sin `write-all` ni
//!   `read-all`; un job con algun `write` es de clase privilegio; solo se
//!   leen `contents`, `checks` y `actions` (estos dos, para `buscar` de F5-2);
//! - acciones admitidas: `actions/checkout`, fijada por SHA, con
//!   `persist-credentials: false`, sin `clean:` distinto de `true` (F5-5) y
//!   nunca en clase privilegio; y
//!   `actions/upload-artifact` (informe de F5-4), fijada por SHA y solo en
//!   clase ejecuta;
//! - ni `secrets: inherit` (salvo el llamador de `revision-ia.yml`, perfil
//!   [`LLAMADOR_REVISION`]), ni secretos en clase ejecuta, ni
//!   `github.event.*`, `github.head_ref` o `toJSON(github...)` en `run:`
//!   (los datos del evento se pasan por `env:`).
//!
//! El workflow del revisor IA (`revision-ia.yml`, F6-3) pasa el mismo lint
//! con su perfil ([`REVISION`]): solo `workflow_call`; un job con
//! `environment:` es de clase privilegio aunque su GITHUB_TOKEN no escriba
//! (sus secretos estan ahi), y el unico entorno admitido es `revisor`;
//! ningun job escribe con GITHUB_TOKEN (el check lo publica la App del
//! revisor); y nada saca el head del PR: cada checkout lleva `ref:` sin
//! `head`, y `run:` no lleva `git checkout`, `switch`, `worktree`, `restore`,
//! `reset` ni `inputs.`.
//!
//! En la plantilla de GitLab se aplica lo que le corresponde: ningun
//! `secrets:` y ninguna variable que escribe el autor del MR o del commit en
//! `script:`. Ademas, las entradas de la plantilla son las del workflow.
//!
//! Los ficheros son YAML de un subconjunto pequeno (mapas y listas por
//! sangria, escalares, bloques `|` y mapas o listas de flujo sin anidar): el
//! lector de abajo basta para ellos sin anadir dependencias al xtask.
#![allow(clippy::panic)] // modulo solo de test: panic! es la forma de fallar

use std::collections::BTreeSet;
use std::path::PathBuf;

use distribucion::es_sha;

#[derive(Debug, Clone, PartialEq, Eq)]
enum Nodo {
    Escalar(String),
    Mapa(Vec<(String, Nodo)>),
    Lista(Vec<Nodo>),
}

impl Nodo {
    fn get(&self, clave: &str) -> Option<&Nodo> {
        match self {
            Nodo::Mapa(pares) => pares.iter().find(|(k, _)| k == clave).map(|(_, v)| v),
            _ => None,
        }
    }

    fn texto(&self) -> Option<&str> {
        match self {
            Nodo::Escalar(s) => Some(s),
            _ => None,
        }
    }

    fn claves(&self) -> Vec<&str> {
        match self {
            Nodo::Mapa(pares) => pares.iter().map(|(k, _)| k.as_str()).collect(),
            _ => Vec::new(),
        }
    }

    /// Todos los escalares del arbol, con la clave que los contiene.
    fn escalares<'a>(&'a self, clave: &'a str, salida: &mut Vec<(&'a str, &'a str)>) {
        match self {
            Nodo::Escalar(s) => salida.push((clave, s)),
            Nodo::Mapa(pares) => pares.iter().for_each(|(k, v)| v.escalares(k, salida)),
            Nodo::Lista(items) => items.iter().for_each(|v| v.escalares(clave, salida)),
        }
    }
}

struct Linea {
    sangria: usize,
    texto: String,
    vacia: bool,
}

/// Lee un documento YAML del subconjunto descrito arriba. Falla en cerrado:
/// si queda alguna linea sin consumir (sangria inesperada, continuacion de un
/// escalar plano...) o una linea de mapa no es `clave:`/`clave: valor`, el
/// documento no se entiende y el lint no puede darlo por bueno.
fn leer_yaml(texto: &str) -> Result<Nodo, String> {
    let mut lineas: Vec<Linea> = texto
        .lines()
        .map(|l| {
            let sin_fin = l.trim_end();
            let contenido = sin_fin.trim_start();
            Linea {
                sangria: sin_fin.len() - contenido.len(),
                texto: contenido.to_owned(),
                vacia: contenido.is_empty() || contenido.starts_with('#'),
            }
        })
        .collect();
    let mut i = 0;
    saltar_vacias(&lineas, &mut i);
    let raiz = match lineas.get(i).map(|l| l.sangria) {
        Some(sangria) => bloque(&mut lineas, &mut i, sangria)?,
        None => Nodo::Mapa(Vec::new()),
    };
    saltar_vacias(&lineas, &mut i);
    match lineas.get(i) {
        Some(l) => Err(format!(
            "documento no entendido: linea {}: {}",
            i + 1,
            l.texto
        )),
        None => Ok(raiz),
    }
}

/// `leer_yaml` para las pruebas que leen un documento que tiene que entenderse.
fn yaml(texto: &str) -> Nodo {
    leer_yaml(texto).unwrap_or_else(|e| panic!("{e}"))
}

fn saltar_vacias(lineas: &[Linea], i: &mut usize) {
    while lineas.get(*i).is_some_and(|l| l.vacia) {
        *i += 1;
    }
}

fn es_item(texto: &str) -> bool {
    texto == "-" || texto.starts_with("- ")
}

fn bloque(lineas: &mut [Linea], i: &mut usize, sangria: usize) -> Result<Nodo, String> {
    if lineas.get(*i).is_some_and(|l| es_item(&l.texto)) {
        lista(lineas, i, sangria)
    } else {
        mapa(lineas, i, sangria)
    }
}

fn mapa(lineas: &mut [Linea], i: &mut usize, sangria: usize) -> Result<Nodo, String> {
    let mut pares = Vec::new();
    loop {
        saltar_vacias(lineas, i);
        let Some(linea) = lineas.get(*i) else { break };
        if linea.sangria != sangria || es_item(&linea.texto) {
            break;
        }
        let texto = linea.texto.clone();
        *i += 1;
        let (clave, valor) = match texto.find(": ") {
            Some(p) => (texto[..p].to_owned(), quitar_comentario(&texto[p + 2..])),
            None => match quitar_comentario(&texto).strip_suffix(':') {
                Some(c) => (c.to_owned(), String::new()),
                None => return Err(format!("documento no entendido: linea {}: {texto}", *i)),
            },
        };
        let clave = sin_comillas(clave.trim()).to_owned();
        let nodo = if valor.starts_with('|') || valor.starts_with('>') {
            Nodo::Escalar(bloque_literal(lineas, i, sangria))
        } else if !valor.is_empty() {
            escalar_o_flujo(&valor)
        } else {
            saltar_vacias(lineas, i);
            match lineas.get(*i) {
                Some(sig) if sig.sangria > sangria => {
                    let s = sig.sangria;
                    bloque(lineas, i, s)?
                }
                Some(sig) if sig.sangria == sangria && es_item(&sig.texto) => {
                    lista(lineas, i, sangria)?
                }
                _ => Nodo::Escalar(String::new()),
            }
        };
        pares.push((clave, nodo));
    }
    Ok(Nodo::Mapa(pares))
}

fn lista(lineas: &mut [Linea], i: &mut usize, sangria: usize) -> Result<Nodo, String> {
    let mut items = Vec::new();
    loop {
        saltar_vacias(lineas, i);
        let Some(linea) = lineas.get(*i) else { break };
        if linea.sangria != sangria || !es_item(&linea.texto) {
            break;
        }
        let resto = linea.texto[1..].trim_start().to_owned();
        if resto.is_empty() {
            *i += 1;
            saltar_vacias(lineas, i);
            match lineas.get(*i) {
                Some(sig) if sig.sangria > sangria => {
                    let s = sig.sangria;
                    items.push(bloque(lineas, i, s)?);
                }
                _ => items.push(Nodo::Escalar(String::new())),
            }
        } else if resto.starts_with('|') || resto.starts_with('>') {
            // `- |`: un item que es un bloque literal (after_script de F5-2).
            *i += 1;
            items.push(Nodo::Escalar(bloque_literal(lineas, i, sangria)));
        } else if parece_clave(&resto) {
            // `- clave: valor`: el item es un mapa cuya primera clave empieza
            // donde acaba el guion; el resto de sus claves van a esa sangria.
            let s = linea.sangria + (linea.texto.len() - resto.len());
            if let Some(l) = lineas.get_mut(*i) {
                l.sangria = s;
                l.texto = resto;
            }
            items.push(mapa(lineas, i, s)?);
        } else {
            *i += 1;
            items.push(escalar_o_flujo(&quitar_comentario(&resto)));
        }
    }
    Ok(Nodo::Lista(items))
}

fn parece_clave(texto: &str) -> bool {
    if texto.starts_with(['"', '\'', '$', '{', '[']) {
        return false;
    }
    let clave = match texto.find(": ") {
        Some(p) => &texto[..p],
        None if texto.ends_with(':') => &texto[..texto.len() - 1],
        None => return false,
    };
    !clave.is_empty()
        && clave
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
}

/// Las lineas de un bloque `|` o `>`: todas las que van mas sangradas que la
/// clave, y las vacias entre ellas. Los `#` de dentro no son comentarios.
fn bloque_literal(lineas: &[Linea], i: &mut usize, sangria: usize) -> String {
    let mut texto = Vec::new();
    let base = lineas[*i..]
        .iter()
        .find(|x| !x.texto.is_empty())
        .map_or(0, |x| x.sangria);
    while let Some(l) = lineas.get(*i) {
        let en_blanco = l.texto.is_empty();
        if !en_blanco && l.sangria <= sangria {
            break;
        }
        if en_blanco {
            let sigue = lineas[*i..]
                .iter()
                .find(|x| !x.texto.is_empty())
                .is_some_and(|x| x.sangria > sangria);
            if !sigue {
                break;
            }
        }
        let relativa = if en_blanco {
            0
        } else {
            l.sangria.saturating_sub(base)
        };
        texto.push(format!("{}{}", " ".repeat(relativa), l.texto));
        *i += 1;
    }
    texto.join("\n")
}

fn quitar_comentario(valor: &str) -> String {
    let mut comillas: Option<char> = None;
    let mut anterior = ' ';
    for (p, c) in valor.char_indices() {
        match comillas {
            Some(q) if c == q => comillas = None,
            Some(_) => {}
            None if (c == '"' || c == '\'') && anterior == ' ' => comillas = Some(c),
            None if c == '#' && anterior == ' ' => return valor[..p].trim_end().to_owned(),
            None => {}
        }
        anterior = c;
    }
    valor.trim_end().to_owned()
}

fn sin_comillas(valor: &str) -> &str {
    let v = valor.trim();
    for q in ['"', '\''] {
        if v.len() >= 2 && v.starts_with(q) && v.ends_with(q) {
            return &v[1..v.len() - 1];
        }
    }
    v
}

fn escalar_o_flujo(valor: &str) -> Nodo {
    let v = valor.trim();
    let partes = |interior: &str| -> Vec<String> {
        interior
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .collect()
    };
    if v.starts_with('{') && v.ends_with('}') && !v.starts_with("{{") {
        let pares = partes(&v[1..v.len() - 1])
            .into_iter()
            .map(|p| match p.split_once(':') {
                Some((k, x)) => (
                    sin_comillas(k).to_owned(),
                    Nodo::Escalar(sin_comillas(x).to_owned()),
                ),
                None => (sin_comillas(&p).to_owned(), Nodo::Escalar(String::new())),
            })
            .collect();
        return Nodo::Mapa(pares);
    }
    if v.starts_with('[') && v.ends_with(']') {
        let items = partes(&v[1..v.len() - 1])
            .into_iter()
            .map(|p| Nodo::Escalar(sin_comillas(&p).to_owned()))
            .collect();
        return Nodo::Lista(items);
    }
    Nodo::Escalar(sin_comillas(v).to_owned())
}

// --- Lint del workflow de GitHub ---------------------------------------------

const EVENTOS_ADMITIDOS: [&str; 5] = [
    "workflow_call",
    "pull_request",
    "push",
    "merge_group",
    "workflow_dispatch",
];

/// Subida del informe JSON (F5-4): solo en clase ejecuta (sin escritura ni
/// secretos), fijada por SHA.
const SUBIDA: &str = "actions/upload-artifact";

const ACCIONES_ADMITIDAS: [&str; 2] = ["actions/checkout", SUBIDA];

/// Alcances que un job puede leer: el codigo, y (F5-2, `buscar`) los
/// check-runs y las ejecuciones donde vive la cache por arbol.
const LECTURAS_ADMITIDAS: [&str; 3] = ["contents", "checks", "actions"];

/// Datos del evento que el autor del PR controla: nunca dentro de `run:`.
/// Se buscan sobre el valor normalizado (ver `normalizar`).
const DATOS_DEL_EVENTO: [&str; 5] = [
    "github.event.",
    "github.event[",
    "github.head_ref",
    "tojson(github",
    "secrets.",
];

/// El valor en minusculas, sin espacios y con los corchetes de cadena como
/// puntos: `toJSON( github)` pasa a `tojson(github` y `github['event']` o
/// `secrets["X"]` a `github.event` y `secrets.x`, para que los patrones no
/// dependan de como se escriba la expresion.
fn normalizar(valor: &str) -> String {
    valor
        .to_ascii_lowercase()
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect::<String>()
        .replace("['", ".")
        .replace("[\"", ".")
        .replace("']", "")
        .replace("\"]", "")
}

fn usa_secretos(normalizado: &str) -> bool {
    normalizado.contains("secrets.") || normalizado.contains("secrets[")
}

fn eventos(on: &Nodo) -> Vec<String> {
    match on {
        Nodo::Escalar(s) => vec![s.clone()],
        Nodo::Lista(items) => items
            .iter()
            .filter_map(|n| n.texto().map(str::to_owned))
            .collect(),
        Nodo::Mapa(_) => on.claves().into_iter().map(str::to_owned).collect(),
    }
}

/// `Ok(true)` si los permisos tienen algun `write`; `Err` si no son un bloque
/// explicito valido.
fn escribe(permisos: Option<&Nodo>) -> Result<bool, String> {
    match permisos {
        None => Err("sin bloque permissions".to_owned()),
        Some(Nodo::Mapa(pares)) => {
            let mut escribe = false;
            for (alcance, valor) in pares {
                match valor.texto() {
                    Some("read" | "none") => {}
                    Some("write") => escribe = true,
                    otro => return Err(format!("permiso {alcance}: {otro:?}")),
                }
            }
            Ok(escribe)
        }
        Some(Nodo::Escalar(s)) if s == "{}" => Ok(false),
        Some(otro) => Err(format!("permissions no admitido: {otro:?}")),
    }
}

/// Lo que cambia entre los workflows de la lista blanca: el de verificacion
/// (F5-1) y el del revisor IA (F6-3).
struct Perfil {
    /// Eventos admitidos.
    eventos: &'static [&'static str],
    /// Entornos de despliegue admitidos (`environment:` de un job). Un job
    /// con entorno es de clase privilegio aunque su GITHUB_TOKEN no escriba:
    /// sus secretos estan ahi (F6-3).
    entornos: &'static [&'static str],
    /// Ningun job escribe con GITHUB_TOKEN (lo que se publica va con una
    /// App).
    sin_escritura: bool,
    /// Ningun checkout del head del PR (ni `ref:` con `head`, ni `git
    /// checkout`, `switch`, `worktree`, `restore` o `reset` en `run:`), y
    /// ninguna `inputs.`, `needs.` ni `steps.` en `run:` (la rama del PR
    /// llega por una entrada y las salidas de otro paso o job llevan datos
    /// del PR: van por `env:`).
    sin_head: bool,
    /// Unico workflow reutilizable al que un job puede llamar con `secrets:
    /// inherit` (prefijo de `uses:` hasta la `@`, fijado por SHA). GitHub
    /// solo da los secretos del entorno `revisor` al job de `revision-ia.yml`
    /// si el llamador hereda (E2E de TASK-049; adenda de F1-8).
    herencia_admitida: Option<&'static str>,
    /// Si es `Some(a)`, el unico alcance de `permissions` que un job puede
    /// poner en `write` (TASK-255: el llamador de `carril` solo `checks`).
    escritura_solo: Option<&'static str>,
    /// Alcances de lectura que el perfil admite ademas de
    /// [`LECTURAS_ADMITIDAS`] (TASK-237: `pull-requests` solo en los perfiles
    /// del carril, para D6a).
    lecturas_extra: &'static [&'static str],
    /// Nombres admitidos en `on.workflow_run.workflows` (TASK-237: el
    /// llamador de `carril` cuelga de `verificacion` y de `revision-ia`; el
    /// de `revision-ia`, solo de `verificacion`).
    disparadores: &'static [&'static str],
}

/// `verificacion.yml` (F5-1, F5-2).
const VERIFICACION: Perfil = Perfil {
    eventos: &EVENTOS_ADMITIDOS,
    entornos: &[],
    sin_escritura: false,
    sin_head: false,
    herencia_admitida: None,
    escritura_solo: None,
    lecturas_extra: &[],
    disparadores: &[],
};

/// `revision-ia.yml` (F6-3): solo reutilizable, secretos solo en el job del
/// entorno `revisor`, sin escritura del GITHUB_TOKEN y sin el head.
const REVISION: Perfil = Perfil {
    eventos: &["workflow_call"],
    entornos: &["revisor"],
    sin_escritura: true,
    sin_head: true,
    herencia_admitida: None,
    escritura_solo: None,
    lecturas_extra: &[],
    disparadores: &[],
};

/// El llamador de `revision-ia.yml` en el proyecto (F6-3): solo
/// `workflow_run`, sin escritura del GITHUB_TOKEN y con `secrets: inherit`
/// unicamente hacia el `revision-ia.yml` de TaskCodeTwo fijado por SHA.
const LLAMADOR_REVISION: Perfil = Perfil {
    eventos: &["workflow_run"],
    entornos: &[],
    sin_escritura: true,
    sin_head: false,
    herencia_admitida: Some("charliebk/TaskCodeTwo/.github/workflows/revision-ia.yml"),
    escritura_solo: None,
    lecturas_extra: &[],
    disparadores: &["verificacion"],
};

/// El llamador de `carril.yml` en el proyecto (TASK-255): solo
/// `workflow_run`, escritura unicamente de `checks`, sin `secrets: inherit`
/// y sin checkout del head ni `head_branch` en `run:`. TASK-237: lee los PR
/// y sus reviews (`pull-requests: read`: D6a y el camino de `revision-ia`)
/// y cuelga de `verificacion` y de `revision-ia`.
const LLAMADOR_CARRIL: Perfil = Perfil {
    eventos: &["workflow_run"],
    entornos: &[],
    sin_escritura: false,
    sin_head: true,
    herencia_admitida: None,
    escritura_solo: Some("checks"),
    lecturas_extra: &["pull-requests"],
    disparadores: &["verificacion", "revision-ia"],
};
/// `carril.yml` (TASK-180a): solo reutilizable, sin el head; `publicar`
/// escribe el check con GITHUB_TOKEN (la App de Actions que espera
/// `puertas.rs`), asi que la escritura se admite, solo de `checks`
/// (TASK-237), y el job queda en clase privilegio (sin checkout).
/// TASK-237: `calcular` lee las reviews del PR (`pull-requests: read`, D6a).
const CARRIL: Perfil = Perfil {
    eventos: &["workflow_call"],
    entornos: &[],
    sin_escritura: false,
    sin_head: true,
    herencia_admitida: None,
    escritura_solo: Some("checks"),
    lecturas_extra: &["pull-requests"],
    disparadores: &[],
};

/// Ordenes de git que en `run:` cambiarian el arbol de trabajo a otro commit.
const CAMBIAN_EL_ARBOL: [&str; 5] = ["checkout", "switch", "worktree", "restore", "reset"];

fn lint_github(texto: &str) -> Vec<String> {
    lint_con(texto, &VERIFICACION)
}

fn lint_revision(texto: &str) -> Vec<String> {
    let mut errores = lint_con(texto, &REVISION);
    errores.extend(sin_api_de_pago(texto).err());
    errores.extend(revisoras_del_propio_tc2(texto));
    errores
}

/// Repositorio del unico checkout externo de `revision-ia.yml`: el de tc2,
/// del que salen el binario y las revisoras.
const REPO_TC2: &str = "charliebk/TaskCodeTwo";

/// TASK-202: las revisoras salen del plugin de TaskCodeTwo, al mismo SHA que
/// el binario (`tc2-src/plugin`, prefijo `taskcodetwo`), nunca de un repo
/// externo. Sobre el arbol del YAML (bloque o flujo, claves con comillas,
/// mayusculas indistintas): ninguna entrada `plugin-*` de `workflow_call`,
/// ningun `actions/checkout` con `repository` distinto de [`REPO_TC2`] y,
/// en el `env:` de los pasos, `PLUGIN` y `PLUGIN_NOMBRE` fijos (al menos una
/// vez). Un `git clone` dentro de un `run:` queda fuera de esta regla.
fn revisoras_del_propio_tc2(texto: &str) -> Vec<String> {
    let raiz = match leer_yaml(texto) {
        Ok(r) => r,
        Err(e) => return vec![e],
    };
    let mut errores = Vec::new();
    let pares = |n: Option<&Nodo>| -> Vec<(String, String)> {
        match n {
            Some(Nodo::Mapa(ps)) => ps
                .iter()
                .map(|(k, v)| {
                    (
                        k.to_ascii_lowercase(),
                        v.texto().unwrap_or("").trim().to_owned(),
                    )
                })
                .collect(),
            _ => Vec::new(),
        }
    };
    let entradas = raiz
        .get("on")
        .and_then(|o| o.get("workflow_call"))
        .and_then(|w| w.get("inputs"));
    for (clave, _) in pares(entradas) {
        if clave.starts_with("plugin-") {
            errores.push(format!("entrada plugin-* no admitida: {clave}"));
        }
    }
    let (mut plugin, mut nombre) = (false, false);
    let jobs = match raiz.get("jobs") {
        Some(Nodo::Mapa(js)) => js.iter().map(|(_, j)| j).collect(),
        _ => Vec::new(),
    };
    for job in jobs {
        let pasos = match job.get("steps") {
            Some(Nodo::Lista(p)) => p.as_slice(),
            _ => &[],
        };
        for paso in pasos {
            let uses = paso.get("uses").and_then(Nodo::texto).unwrap_or("");
            if uses.to_ascii_lowercase().starts_with("actions/checkout@") {
                for (clave, valor) in pares(paso.get("with")) {
                    if clave == "repository" && !valor.eq_ignore_ascii_case(REPO_TC2) {
                        errores.push(format!(
                            "checkout de un repository distinto de {REPO_TC2}: {valor}"
                        ));
                    }
                }
            }
            for (clave, valor) in pares(paso.get("env")) {
                if clave == "plugin" {
                    plugin = true;
                    if valor != "${{ github.workspace }}/tc2-src/plugin" {
                        errores.push(format!("PLUGIN fuera de tc2-src/plugin: {valor}"));
                    }
                } else if clave == "plugin_nombre" {
                    nombre = true;
                    if valor != "taskcodetwo" {
                        errores.push(format!(
                            "prefijo de revisoras distinto de taskcodetwo: {valor}"
                        ));
                    }
                }
            }
        }
    }
    if !plugin {
        errores.push("PLUGIN fuera de tc2-src/plugin: falta".to_owned());
    }
    if !nombre {
        errores.push("prefijo de revisoras distinto de taskcodetwo: falta".to_owned());
    }
    errores
}

/// Lo que delata la API de pago en una linea del workflow (en minusculas):
/// la clave, el token o la URL de la API que el CLI preferiria al token de
/// la suscripcion, y la propia API.
const API_DE_PAGO: [&str; 4] = [
    "anthropic_api_key",
    "anthropic_auth_token",
    "anthropic_base_url",
    "api.anthropic.com",
];

/// TASK-196a (decision de Carlos: sin gasto extra): el revisor consulta al
/// modelo con la suscripcion de la persona (`CLAUDE_CODE_OAUTH_TOKEN`),
/// nunca con la API de pago: ninguna linea que no sea comentario nombra
/// [`API_DE_PAGO`] (variable, secreto, clave entre comillas, `export`,
/// asignacion o URL), en ningun job. Si estuvieran la clave y el token, el
/// CLI usaria la clave y cobraria. La unica excepcion es un `unset` de
/// nombres solos, que es justo lo que los quita del entorno.
fn sin_api_de_pago(texto: &str) -> Result<(), String> {
    for linea in texto.lines() {
        let t = linea.trim();
        if t.starts_with('#') || es_unset_de_nombres(t) {
            continue;
        }
        let n = t.to_ascii_lowercase();
        if API_DE_PAGO.iter().any(|p| n.contains(p)) {
            return Err(format!("api de pago de Anthropic en el workflow: {t}"));
        }
    }
    Ok(())
}

/// `unset A B C`: solo nombres de variable, sin nada mas en la linea.
fn es_unset_de_nombres(t: &str) -> bool {
    let mut partes = t.split_whitespace();
    partes.next() == Some("unset")
        && partes.all(|p| {
            !p.is_empty()
                && p.chars()
                    .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
        })
}

#[cfg(test)]
fn lint_carril(texto: &str) -> Vec<String> {
    lint_con(texto, &CARRIL)
}

#[cfg(test)]
fn lint_llamador_carril(texto: &str) -> Vec<String> {
    lint_con(texto, &LLAMADOR_CARRIL)
}

#[cfg(test)]
fn lint_llamador_revision(texto: &str) -> Vec<String> {
    lint_con(texto, &LLAMADOR_REVISION)
}

/// `secrets: inherit` solo hacia el reutilizable que admite el perfil, y
/// fijado por SHA.
fn hereda_admitido(job: &Nodo, perfil: &Perfil) -> bool {
    let (Some(admitido), Some(uses)) = (
        perfil.herencia_admitida,
        job.get("uses").and_then(Nodo::texto),
    ) else {
        return false;
    };
    uses.split_once('@')
        .is_some_and(|(destino, version)| destino == admitido && es_sha(version))
}

fn lint_con(texto: &str, perfil: &Perfil) -> Vec<String> {
    let raiz = match leer_yaml(texto) {
        Ok(r) => r,
        Err(e) => return vec![e],
    };
    let mut errores = Vec::new();
    match raiz.get("on") {
        None => errores.push("sin bloque on".to_owned()),
        Some(on) => {
            for e in eventos(on) {
                if !perfil.eventos.contains(&e.as_str()) {
                    errores.push(format!("evento no admitido: {e}"));
                }
            }
            if on
                .get("workflow_call")
                .and_then(|w| w.get("secrets"))
                .is_some()
            {
                errores.push("workflow_call declara secretos".to_owned());
            }
            // TASK-237: de que workflows cuelga un `workflow_run`.
            if let Some(w) = on.get("workflow_run").and_then(|w| w.get("workflows")) {
                for d in eventos(w) {
                    if !perfil.disparadores.contains(&d.as_str()) {
                        errores.push(format!("disparador no admitido: {d}"));
                    }
                }
            }
        }
    }
    if let Err(e) = escribe(raiz.get("permissions")) {
        errores.push(format!("raiz: {e}"));
    }
    // `env` y `defaults` de la raiz llegan a todos los jobs, tambien a los de
    // clase ejecuta: ningun secreto en ellos, y en `defaults` (que acaba en
    // la linea de comandos: shell, working-directory) tampoco datos del evento.
    for bloque_raiz in ["env", "defaults"] {
        let mut valores = Vec::new();
        if let Some(n) = raiz.get(bloque_raiz) {
            n.escalares(bloque_raiz, &mut valores);
        }
        for (_, valor) in valores {
            let normalizado = normalizar(valor);
            if usa_secretos(&normalizado) {
                errores.push(format!("raiz: secreto en {bloque_raiz}"));
            }
            if bloque_raiz == "defaults" {
                for dato in DATOS_DEL_EVENTO {
                    if normalizado.contains(dato) {
                        errores.push(format!("raiz: {dato} en defaults"));
                    }
                }
            }
        }
    }
    let Some(jobs @ Nodo::Mapa(_)) = raiz.get("jobs") else {
        errores.push("sin jobs".to_owned());
        return errores;
    };
    for nombre in jobs.claves() {
        let Some(job) = jobs.get(nombre) else {
            continue;
        };
        let escritura = match escribe(job.get("permissions")) {
            Ok(p) => p,
            Err(e) => {
                errores.push(format!("job {nombre}: {e}"));
                false
            }
        };
        if escritura && perfil.sin_escritura {
            errores.push(format!("job {nombre}: escritura con GITHUB_TOKEN"));
        }
        if let (Some(solo), Some(Nodo::Mapa(pares))) =
            (perfil.escritura_solo, job.get("permissions"))
        {
            for (alcance, valor) in pares {
                if valor.texto() == Some("write") && alcance != solo {
                    errores.push(format!(
                        "job {nombre}: escritura fuera de {solo}: {alcance}"
                    ));
                }
            }
        }
        let entorno = job.get("environment");
        if let Some(n) = entorno {
            let valor = n.texto().or_else(|| n.get("name").and_then(Nodo::texto));
            if !valor.is_some_and(|v| perfil.entornos.contains(&v)) {
                errores.push(format!("job {nombre}: entorno no admitido: {valor:?}"));
            }
        }
        let privilegio = escritura || entorno.is_some();
        if let Some(Nodo::Mapa(pares)) = job.get("permissions") {
            for (alcance, valor) in pares {
                if valor.texto() == Some("read")
                    && !LECTURAS_ADMITIDAS.contains(&alcance.as_str())
                    && !perfil.lecturas_extra.contains(&alcance.as_str())
                {
                    errores.push(format!("job {nombre}: lectura no admitida: {alcance}"));
                }
            }
        }
        // Un job que llama a otro workflow reutilizable: fijado por SHA.
        if let Some(uses) = job.get("uses").and_then(Nodo::texto) {
            let version = uses.split_once('@').map_or("", |(_, v)| v);
            if !es_sha(version) {
                errores.push(format!(
                    "job {nombre}: workflow reutilizable sin fijar por SHA: {uses}"
                ));
            }
        }
        let mut valores = Vec::new();
        job.escalares("", &mut valores);
        for (clave, valor) in &valores {
            if *clave == "secrets" && *valor == "inherit" && !hereda_admitido(job, perfil) {
                errores.push(format!("job {nombre}: secrets: inherit"));
            }
            let normalizado = normalizar(valor);
            if !privilegio && usa_secretos(&normalizado) {
                errores.push(format!("job {nombre}: secreto en clase ejecuta"));
            }
            if *clave == "run" {
                for dato in DATOS_DEL_EVENTO {
                    if normalizado.contains(dato) {
                        errores.push(format!("job {nombre}: {dato} en run"));
                    }
                }
                if perfil.sin_head {
                    // `inputs.`, y las salidas de otro paso o job (llevan
                    // datos del PR: rutas, diagnosticos), solo por `env:`.
                    for dato in ["inputs.", "needs.", "steps."] {
                        if normalizado.contains(dato) {
                            errores.push(format!("job {nombre}: {dato} en run"));
                        }
                    }
                    // `git [-C dir] checkout ...`: la orden de git en
                    // cualquier posicion de una linea que llama a git.
                    for linea in valor.lines() {
                        let t: Vec<&str> = linea.split_whitespace().collect();
                        if !t.contains(&"git") {
                            continue;
                        }
                        for orden in CAMBIAN_EL_ARBOL {
                            if t.contains(&orden) {
                                errores.push(format!("job {nombre}: git {orden} en run"));
                            }
                        }
                    }
                }
            }
        }
        let pasos = match job.get("steps") {
            Some(Nodo::Lista(p)) => p.as_slice(),
            _ => &[],
        };
        for paso in pasos {
            let Some(uses) = paso.get("uses").and_then(Nodo::texto) else {
                continue;
            };
            let (accion, version) = uses.split_once('@').unwrap_or((uses, ""));
            if !ACCIONES_ADMITIDAS.contains(&accion) {
                errores.push(format!("job {nombre}: accion no admitida: {accion}"));
                continue;
            }
            if !es_sha(version) {
                errores.push(format!("job {nombre}: {accion} sin fijar por SHA"));
            }
            if accion == SUBIDA {
                if privilegio {
                    errores.push(format!("job {nombre}: {SUBIDA} en clase privilegio"));
                }
                continue;
            }
            let con = paso.get("with");
            let opcion = |k: &str| con.and_then(|w| w.get(k));
            if opcion("persist-credentials").and_then(Nodo::texto) != Some("false") {
                errores.push(format!(
                    "job {nombre}: checkout sin persist-credentials: false"
                ));
            }
            // F1-8, decision 6 (D3b b), adenda F5-5: el `clean: true` por
            // defecto deja el directorio limpio en cada job del runner propio.
            if opcion("clean").is_some_and(|c| c.texto() != Some("true")) {
                errores.push(format!("job {nombre}: checkout sin clean: true"));
            }
            // F1-8: un job con privilegio nunca hace checkout (en un PR, sin
            // `ref:` saca el merge ref, que es codigo del PR).
            if privilegio {
                errores.push(format!("job {nombre}: checkout en clase privilegio"));
            }
            if privilegio && (opcion("ref").is_some() || opcion("repository").is_some()) {
                errores.push(format!(
                    "job {nombre}: checkout con ref o repository en clase privilegio"
                ));
            }
            // F6-3: la base y el plugin se sacan; el head del PR, nunca (sin
            // `ref:` en un evento de PR sale el merge ref, codigo del PR).
            if perfil.sin_head {
                match opcion("ref").and_then(Nodo::texto) {
                    Some(r) if normalizar(r).contains("head") => {
                        errores.push(format!("job {nombre}: checkout del head del PR"));
                    }
                    Some(_) => {}
                    None => errores.push(format!("job {nombre}: checkout sin ref fija")),
                }
            }
        }
    }
    errores
}

// --- Lint de la plantilla de GitLab ------------------------------------------

/// Variables predefinidas que escribe el autor del MR o del commit: nunca
/// dentro de `script:` (se pasan, si hace falta, por `variables:`).
const VARIABLES_DEL_AUTOR: [&str; 7] = [
    "CI_MERGE_REQUEST_TITLE",
    "CI_MERGE_REQUEST_DESCRIPTION",
    "CI_MERGE_REQUEST_SOURCE_BRANCH_NAME",
    "CI_COMMIT_MESSAGE",
    "CI_COMMIT_TITLE",
    "CI_COMMIT_DESCRIPTION",
    "CI_COMMIT_REF_NAME",
];

/// La cabecera `spec:` y el cuerpo de una plantilla con `spec:inputs`.
fn partir_plantilla(texto: &str) -> Result<(Nodo, Nodo), String> {
    match texto.split_once("\n---") {
        Some((cabecera, cuerpo)) => Ok((leer_yaml(cabecera)?, leer_yaml(cuerpo)?)),
        None => Ok((Nodo::Mapa(Vec::new()), leer_yaml(texto)?)),
    }
}

/// Claves de primer nivel que no son jobs.
const CLAVES_GLOBALES: [&str; 6] = [
    "variables",
    "default",
    "include",
    "stages",
    "workflow",
    "spec",
];

/// `$VAR` o `${VAR}` en la expresion, con el nombre completo (`$VAR_X` no es
/// `$VAR`).
fn lee_variable(expresion: &str, variable: &str) -> bool {
    if expresion.contains(&format!("${{{variable}}}")) {
        return true;
    }
    let buscado = format!("${variable}");
    expresion.match_indices(&buscado).any(|(p, _)| {
        !expresion[p + buscado.len()..]
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphanumeric() || c == '_')
    })
}

fn lint_gitlab(texto: &str) -> Vec<String> {
    let (cabecera, cuerpo) = match partir_plantilla(texto) {
        Ok(p) => p,
        Err(e) => return vec![e],
    };
    let mut errores = Vec::new();
    if cabecera.get("spec").and_then(|s| s.get("inputs")).is_none() {
        errores.push("sin spec:inputs".to_owned());
    }
    let jobs: Vec<&str> = cuerpo
        .claves()
        .into_iter()
        .filter(|k| !CLAVES_GLOBALES.contains(k))
        .collect();
    // `rules:if` se evalua al crear el pipeline, sin las `variables:` de los
    // jobs (GitLab no las ve ahi): una regla que lea una variable de job no
    // casa nunca. Las reglas usan variables globales o predefinidas.
    let de_job: BTreeSet<&str> = jobs
        .iter()
        .filter_map(|j| cuerpo.get(j).and_then(|n| n.get("variables")))
        .flat_map(Nodo::claves)
        .collect();
    for nombre in &jobs {
        let mut condiciones = Vec::new();
        if let Some(reglas) = cuerpo.get(nombre).and_then(|n| n.get("rules")) {
            reglas.escalares("rules", &mut condiciones);
        }
        for (clave, condicion) in condiciones {
            for variable in &de_job {
                if clave == "if" && lee_variable(condicion, variable) {
                    errores.push(format!(
                        "job {nombre}: rules:if lee la variable de job {variable}"
                    ));
                }
            }
        }
    }
    for nombre in jobs {
        let Some(job) = cuerpo.get(nombre) else {
            continue;
        };
        if job.get("secrets").is_some() {
            errores.push(format!("job {nombre}: secrets"));
        }
        let mut lineas = Vec::new();
        for clave in ["script", "before_script", "after_script"] {
            if let Some(s) = job.get(clave) {
                s.escalares(clave, &mut lineas);
            }
        }
        for (clave, linea) in lineas {
            for variable in VARIABLES_DEL_AUTOR {
                if linea.contains(variable) {
                    errores.push(format!("job {nombre}: {variable} en {clave}"));
                }
            }
        }
    }
    errores
}

// --- Pruebas -------------------------------------------------------------------

fn leer(relativa: &str) -> String {
    sin_crlf(&crate::instaladores::leer_del_repo(relativa))
}

/// Fines de linea LF, con independencia de `core.autocrlf` en el clon.
fn sin_crlf(texto: &str) -> String {
    texto.replace("\r\n", "\n")
}

fn plantilla(texto: &str) -> (Nodo, Nodo) {
    partir_plantilla(texto).unwrap_or_else(|e| panic!("{e}"))
}

const WORKFLOW: &str = ".github/workflows/verificacion.yml";
const PLANTILLA: &str = "plantillas/gitlab/verificacion.gitlab-ci.yml";

#[test]
fn el_lector_entiende_el_subconjunto() {
    let doc = "\
a: 1 # comentario
b:
  - c: x
    d: 'y # no'
  - z
e: { k: v, j: w }
f: [p, q]
g: |
  linea # dentro
    sangrada

  tras vacia
h:
- i
j:
  - |
    if x; then
      y
    fi
";
    let raiz = yaml(doc);
    assert_eq!(
        raiz.get("j"),
        Some(&Nodo::Lista(vec![Nodo::Escalar(
            "if x; then\n  y\nfi".into()
        )]))
    );
    assert_eq!(raiz.get("a"), Some(&Nodo::Escalar("1".into())));
    let Some(Nodo::Lista(b)) = raiz.get("b") else {
        panic!("b no es lista: {raiz:?}");
    };
    assert_eq!(b[0].get("d"), Some(&Nodo::Escalar("y # no".into())));
    assert_eq!(b[1], Nodo::Escalar("z".into()));
    assert_eq!(
        raiz.get("e").and_then(|e| e.get("j")),
        Some(&Nodo::Escalar("w".into()))
    );
    assert_eq!(
        raiz.get("f"),
        Some(&Nodo::Lista(vec![
            Nodo::Escalar("p".into()),
            Nodo::Escalar("q".into())
        ]))
    );
    assert_eq!(
        raiz.get("g").and_then(Nodo::texto),
        Some("linea # dentro\n  sangrada\n\ntras vacia")
    );
    assert_eq!(
        raiz.get("h"),
        Some(&Nodo::Lista(vec![Nodo::Escalar("i".into())]))
    );
}

#[test]
fn el_workflow_reutilizable_pasa_el_lint() {
    let texto = leer(WORKFLOW);
    let raiz = yaml(&texto);
    // El lector ve lo que hay que ver: tres jobs con sus pasos.
    let jobs = raiz.get("jobs").map(Nodo::claves).unwrap_or_default();
    assert_eq!(jobs, ["buscar", "ejecutar", "verificacion"]);
    assert_eq!(lint_github(&texto), Vec::<String>::new());
}

#[test]
fn la_plantilla_de_gitlab_pasa_el_lint() {
    let texto = leer(PLANTILLA);
    let (_, cuerpo) = plantilla(&texto);
    assert!(cuerpo.claves().contains(&"verificacion-completa"));
    assert_eq!(lint_gitlab(&texto), Vec::<String>::new());
}

/// Las entradas comunes son las mismas en los dos: lo propio de cada
/// plataforma es el runner (`runner-*` y `shell` en GitHub, `tags-*` y
/// `stage` en GitLab).
#[test]
fn workflow_y_plantilla_tienen_las_mismas_entradas() {
    let raiz = yaml(&leer(WORKFLOW));
    let github: BTreeSet<&str> = raiz
        .get("on")
        .and_then(|o| o.get("workflow_call"))
        .and_then(|w| w.get("inputs"))
        .map(Nodo::claves)
        .unwrap_or_default()
        .into_iter()
        .filter(|k| !k.starts_with("runner-") && *k != "shell")
        .collect();
    let texto = leer(PLANTILLA);
    let (cabecera, _) = plantilla(&texto);
    let gitlab: BTreeSet<&str> = cabecera
        .get("spec")
        .and_then(|s| s.get("inputs"))
        .map(Nodo::claves)
        .unwrap_or_default()
        .into_iter()
        .filter(|k| !k.starts_with("tags-") && *k != "stage")
        .collect();
    assert_eq!(github.len(), 9, "{github:?}");
    assert_eq!(github, gitlab);
}

// --- Cola de merge (F5-3) ---------------------------------------------------------

/// El `run:` del paso `nombre` del job `job` del workflow, tal cual.
fn run_del_paso(texto: &str, job: &str, nombre: &str) -> String {
    let raiz = yaml(texto);
    let Some(Nodo::Lista(pasos)) = raiz
        .get("jobs")
        .and_then(|j| j.get(job))
        .and_then(|j| j.get("steps"))
    else {
        panic!("job {job} sin pasos");
    };
    pasos
        .iter()
        .find(|p| p.get("name").and_then(Nodo::texto) == Some(nombre))
        .and_then(|p| p.get("run"))
        .and_then(Nodo::texto)
        .unwrap_or_else(|| panic!("job {job}: sin paso {nombre}"))
        .to_owned()
}

/// El `bash` de los runners de GitHub. En Windows, `CreateProcess` mira
/// `System32` antes que el `PATH` y daria el `bash.exe` de WSL: se busca el
/// de Git en el `PATH` y, si no esta, junto al `git` instalado.
fn ruta_bash() -> PathBuf {
    if !cfg!(windows) {
        return PathBuf::from("bash");
    }
    let sistema = std::env::var("SystemRoot")
        .unwrap_or_else(|_| r"C:\Windows".to_owned())
        .to_lowercase();
    let en_path = std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default())
        .map(|d| d.join("bash.exe"))
        .find(|c| {
            let texto = c.to_string_lossy().to_lowercase();
            c.is_file() && !texto.starts_with(&sistema) && !texto.contains("windowsapps")
        });
    if let Some(ruta) = en_path {
        return ruta;
    }
    // `git --exec-path` = <git>/mingw64/libexec/git-core; bash en <git>/bin.
    let salida = std::process::Command::new("git")
        .arg("--exec-path")
        .output()
        .unwrap_or_else(|e| panic!("sin bash en el PATH ni git: {e}"));
    let nucleo = PathBuf::from(String::from_utf8_lossy(&salida.stdout).trim());
    let ruta = nucleo
        .ancestors()
        .nth(3)
        .map(|g| g.join("bin").join("bash.exe"))
        .unwrap_or_default();
    assert!(ruta.is_file(), "sin bash de Git: {}", ruta.display());
    ruta
}

/// Ejecuta `script` con el `bash` de [`ruta_bash`] y el `entorno` dado: `Ok`
/// con lo que imprime, recortado, o `Err` con el codigo de salida y el error.
/// La unica forma de lanzar un `run:` o un trozo de script desde las pruebas
/// de `xtask` (4D-90). El script va en una variable de entorno y no como
/// argumento de `bash -c`: en Windows, el bash de Git deshace un `\\` de la
/// linea de ordenes y `${x#\\}` llegaria como `${x#\}` (TASK-114).
pub(crate) fn bash(script: &str, entorno: &[(&str, &str)]) -> Result<String, String> {
    let proceso = std::process::Command::new(ruta_bash())
        .arg("-c")
        .arg("eval \"$XTASK_SCRIPT\"")
        .env("XTASK_SCRIPT", script)
        .envs(entorno.iter().copied())
        .output()
        .unwrap_or_else(|e| panic!("bash no arranca (hace falta bash en el PATH): {e}"));
    if proceso.status.success() {
        Ok(String::from_utf8_lossy(&proceso.stdout).trim().to_owned())
    } else {
        Err(format!(
            "{:?}: {}",
            proceso.status.code(),
            String::from_utf8_lossy(&proceso.stderr).trim()
        ))
    }
}

/// Ejecuta con `bash` el `run:` de «Perfiles del evento» extraido de `texto`,
/// con el entorno del paso simulado, y devuelve lo que escribe en
/// `GITHUB_OUTPUT` (o el error y el codigo de salida).
fn perfiles_del_evento(
    texto: &str,
    evento: &str,
    base: &str,
    origen: &str,
    cola: &str,
) -> Result<String, String> {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static N: AtomicUsize = AtomicUsize::new(0);
    let script = run_del_paso(texto, "buscar", "Perfiles del evento");
    let salida = std::env::temp_dir().join(format!(
        "tc2-xtask-perfiles-{}-{}.txt",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::write(&salida, "").unwrap_or_else(|e| panic!("{}: {e}", salida.display()));
    let resultado = bash(
        &script,
        &[
            ("EVENTO", evento),
            ("BASE", base),
            ("ORIGEN", origen),
            ("FORZADOS", ""),
            ("COLA", cola),
            ("GITHUB_OUTPUT", &salida.to_string_lossy()),
        ],
    );
    let escrito = std::fs::read_to_string(&salida).unwrap_or_default();
    let _ = std::fs::remove_file(&salida);
    resultado.map(|_| escrito.trim().to_owned())
}

/// Adenda F5-3 de F1-7 (D1): con `cola-de-merge` el PR corre la impacto y el
/// `merge_group` la completa; la release sigue con completa y pesada, y con
/// `false` cada evento da lo mismo que antes de la entrada. Se ejecuta el
/// `case` real del workflow.
#[test]
fn la_cola_de_merge_elige_los_perfiles_del_evento() {
    let texto = leer(WORKFLOW);
    let casos: [(&str, &str, &str, &str, &str); 10] = [
        // (evento, base, origen, cola, perfiles)
        (
            "pull_request",
            "develop",
            "feature/x",
            "false",
            r#"["completa"]"#,
        ),
        (
            "pull_request",
            "main",
            "develop",
            "false",
            r#"["completa","pesada"]"#,
        ),
        (
            "pull_request",
            "main",
            "hotfix/x",
            "false",
            r#"["completa"]"#,
        ),
        ("merge_group", "", "", "false", r#"["completa"]"#),
        ("push", "", "", "false", "[]"),
        (
            "pull_request",
            "develop",
            "feature/x",
            "true",
            r#"["impacto"]"#,
        ),
        (
            "pull_request",
            "main",
            "develop",
            "true",
            r#"["completa","pesada"]"#,
        ),
        ("pull_request", "main", "hotfix/x", "true", r#"["impacto"]"#),
        ("merge_group", "", "", "true", r#"["completa"]"#),
        ("workflow_dispatch", "", "", "true", r#"["completa"]"#),
    ];
    for (evento, base, origen, cola, esperado) in casos {
        assert_eq!(
            perfiles_del_evento(&texto, evento, base, origen, cola),
            Ok(format!("perfiles={esperado}")),
            "{evento} {base}<-{origen} cola={cola}"
        );
    }
    assert!(
        perfiles_del_evento(&texto, "pull_request_target", "", "", "true").is_err(),
        "un evento no admitido falla"
    );
}

// --- Runner propio (F5-5) ----------------------------------------------------------

/// Ejecuta con `bash` el `run:` de «Runner propio» extraido de `texto`, con el
/// entorno del paso simulado; devuelve lo que imprime o el codigo de salida y
/// el error.
fn runner_propio(texto: &str, entorno: &[(&str, &str)]) -> Result<String, String> {
    bash(&run_del_paso(texto, "buscar", "Runner propio"), entorno)
}

/// Entradas del workflow con el runner de la pesada dado (JSON de runs-on) y
/// la completa en un runner de GitHub.
fn entradas_con_pesada(runner: &str) -> String {
    format!(
        r#"{{"runner-completa":"\"ubuntu-latest\"","runner-pesada":{}}}"#,
        cadena_json(runner)
    )
}

/// `texto` como cadena JSON (comillas y barras escapadas): basta para los
/// runs-on de estas pruebas.
fn cadena_json(texto: &str) -> String {
    format!("\"{}\"", texto.replace('\\', "\\\\").replace('"', "\\\""))
}

/// F1-8, decision 6 (D3b), y adenda F5-5: el runner propio solo en la release
/// de develop a main de un repo privado con el head en el mismo repo; en
/// cualquier otro caso `buscar` falla cerrado con exit 2 y su motivo. Un
/// perfil en un runner de GitHub no se ve afectado en ningun evento. Se
/// ejecuta el `run:` real del workflow.
#[test]
fn el_runner_propio_solo_en_la_release_de_un_privado() {
    let texto = leer(WORKFLOW);
    let release: [(&str, &str); 8] = [
        ("PERFILES", r#"["completa","pesada"]"#),
        ("ENTRADAS", ""),
        ("EVENTO", "pull_request"),
        ("PRIVADO", "true"),
        ("BASE", "main"),
        ("ORIGEN", "develop"),
        ("REPO", "o/r"),
        ("REPO_HEAD", "o/r"),
    ];
    fn cambiar<'a>(
        base: &[(&'a str, &'a str)],
        cambios: &[(&'a str, &'a str)],
    ) -> Vec<(&'a str, &'a str)> {
        let mut e = base.to_vec();
        for &(k, v) in cambios {
            if let Some(par) = e.iter_mut().find(|(x, _)| *x == k) {
                par.1 = v;
            }
        }
        e
    }
    let propio = entradas_con_pesada(r#"["self-hosted","windows","tc2-e2e"]"#);
    let github = entradas_con_pesada(r#""ubuntu-latest""#);
    let malos = [
        ("repo publico", vec![("PRIVADO", "false")], "repo publico"),
        (
            "PR a develop",
            vec![
                ("PERFILES", r#"["pesada"]"#),
                ("BASE", "develop"),
                ("ORIGEN", "feature/x"),
            ],
            "solo en la release",
        ),
        (
            "workflow_dispatch",
            vec![
                ("PERFILES", r#"["pesada"]"#),
                ("EVENTO", "workflow_dispatch"),
                ("BASE", ""),
                ("ORIGEN", ""),
                ("REPO_HEAD", ""),
            ],
            "solo en la release",
        ),
        (
            "merge_group",
            vec![
                ("PERFILES", r#"["pesada"]"#),
                ("EVENTO", "merge_group"),
                ("BASE", ""),
                ("ORIGEN", ""),
                ("REPO_HEAD", ""),
            ],
            "solo en la release",
        ),
        (
            "head de un fork",
            vec![("REPO_HEAD", "otro/r")],
            "viene de otro repo (otro/r)",
        ),
        (
            "hotfix",
            vec![("PERFILES", r#"["pesada"]"#), ("ORIGEN", "hotfix/x")],
            "solo en la release",
        ),
        (
            "develop a otra rama",
            vec![("PERFILES", r#"["pesada"]"#), ("BASE", "release")],
            "solo en la release",
        ),
        // Cada condicion por separado: con base y origen de la release, otro
        // evento (con `perfiles` forzados) tampoco pasa.
        (
            "otro evento con base y origen de la release",
            vec![("PERFILES", r#"["pesada"]"#), ("EVENTO", "merge_group")],
            "solo en la release",
        ),
    ];
    // La release de un privado del mismo repo pasa; la etiqueta no distingue
    // mayusculas, y un runs-on que no es cadena ni lista (grupo) cuenta como
    // runner propio.
    for runner in [
        r#"["self-hosted","windows","tc2-e2e"]"#,
        r#"["Self-Hosted","windows"]"#,
        r#""self-hosted""#,
    ] {
        let entradas = entradas_con_pesada(runner);
        let salida = runner_propio(&texto, &cambiar(&release, &[("ENTRADAS", &entradas)]));
        assert_eq!(
            salida,
            Ok("Runner propio en pesada: release de develop a main en o/r (privado)".to_owned()),
            "{runner}"
        );
    }
    for (caso, cambios, motivo) in &malos {
        let mut e = cambios.clone();
        e.push(("ENTRADAS", &propio));
        let salida = runner_propio(&texto, &cambiar(&release, &e));
        assert!(
            matches!(&salida, Err(m) if m.starts_with("Some(2): ") && m.contains(motivo) && m.contains("runner propio en pesada")),
            "{caso}: {salida:?}"
        );
        // Con la pesada en un runner de GitHub, el mismo evento sigue igual.
        let mut e = cambios.clone();
        e.push(("ENTRADAS", &github));
        assert_eq!(
            runner_propio(&texto, &cambiar(&release, &e)),
            Ok("Runner propio: ningun perfil de este evento lo usa".to_owned()),
            "{caso} con runner de GitHub"
        );
    }
    let grupo = entradas_con_pesada(r#"{"group":"propios"}"#);
    assert!(
        matches!(runner_propio(&texto, &cambiar(&release, &[("ENTRADAS", &grupo), ("PRIVADO", "false")])), Err(m) if m.contains("repo publico")),
        "un grupo de runners cuenta como runner propio"
    );
    // Revision de TASK-045, MEN-1: `private` sin valor no se confunde con un
    // repo publico, y unos perfiles ilegibles fallan cerrado.
    assert!(
        matches!(runner_propio(&texto, &cambiar(&release, &[("ENTRADAS", &propio), ("PRIVADO", "")])), Err(m) if m.starts_with("Some(2): ") && m.contains("no consta si el repo es privado")),
        "private vacio"
    );
    assert!(
        matches!(runner_propio(&texto, &cambiar(&release, &[("ENTRADAS", &propio), ("PERFILES", "basura")])), Err(m) if m.starts_with("Some(2): ") && m.contains("perfiles ilegibles")),
        "perfiles ilegibles"
    );
    // MEN-2: el motivo nombra el origen y dice que hacer.
    assert!(
        matches!(runner_propio(&texto, &cambiar(&release, &[("ENTRADAS", &propio), ("ORIGEN", "feature/x")])), Err(m) if m.contains("origen feature/x") && m.contains("Que hacer:")),
        "motivo con origen y accion"
    );
    // IMP-1: una etiqueta sin `self-hosted` no la reconoce `buscar`; la para
    // el aislamiento de `ejecutar` (el_aislamiento_va_antes_del_checkout...).
    let suelta = entradas_con_pesada(r#"["windows","tc2-e2e"]"#);
    assert_eq!(
        runner_propio(
            &texto,
            &cambiar(&release, &[("ENTRADAS", &suelta), ("PRIVADO", "false")])
        ),
        Ok("Runner propio: ningun perfil de este evento lo usa".to_owned()),
        "etiqueta suelta: limite conocido de buscar"
    );
    let ilegible = entradas_con_pesada("no-es-json");
    assert!(
        matches!(runner_propio(&texto, &cambiar(&release, &[("ENTRADAS", &ilegible)])), Err(m) if m.starts_with("Some(2): ") && m.contains("runner-pesada ilegible")),
        "un runs-on ilegible falla cerrado"
    );
    // Sin perfiles (push) no hay nada que mirar.
    assert_eq!(
        runner_propio(
            &texto,
            &cambiar(
                &release,
                &[
                    ("PERFILES", "[]"),
                    ("EVENTO", "push"),
                    ("ENTRADAS", &propio)
                ]
            )
        ),
        Ok("Runner propio: ningun perfil de este evento lo usa".to_owned())
    );
}

/// Windows PowerShell sin perfil y sin la directiva de la maquina, solo para el
/// proceso del paso: con `AllSigned` (E2E de TASK-045) el `.ps1` sin firmar que
/// genera el runner no llega a ejecutarse y el aislamiento no comprueba nada.
const SHELL_AISLAMIENTO: &str =
    r#"powershell -NoProfile -ExecutionPolicy Bypass -Command ". '{0}'""#;

/// El paso de aislamiento es el primero de `ejecutar` (antes del checkout),
/// solo en un runner propio y en Windows PowerShell; `Err` con lo que falla.
fn aislamiento_antes_del_checkout(texto: &str) -> Result<(), String> {
    let raiz = yaml(texto);
    let Some(Nodo::Lista(pasos)) = raiz
        .get("jobs")
        .and_then(|j| j.get("ejecutar"))
        .and_then(|j| j.get("steps"))
    else {
        return Err("ejecutar sin pasos".to_owned());
    };
    let primero = pasos.first().ok_or("ejecutar sin pasos")?;
    let campo = |k: &str| primero.get(k).and_then(Nodo::texto);
    if campo("name") != Some("aislamiento del runner propio") {
        return Err(format!(
            "el primer paso de ejecutar no es el aislamiento: {:?}",
            campo("name").or(campo("uses"))
        ));
    }
    if campo("if") != Some("runner.environment == 'self-hosted'") {
        return Err(format!("aislamiento con if {:?}", campo("if")));
    }
    if campo("shell") != Some(SHELL_AISLAMIENTO) {
        return Err(format!("aislamiento con shell {:?}", campo("shell")));
    }
    // La regla del evento, con los datos del llamador por `env:` (revision de
    // TASK-045, IMP-1): no depende de la etiqueta del runs-on.
    for (clave, valor) in [
        ("EVENTO", "${{ github.event_name }}"),
        ("PRIVADO", "${{ github.event.repository.private }}"),
        ("BASE", "${{ github.base_ref }}"),
        ("ORIGEN", "${{ github.head_ref }}"),
        ("REPO", "${{ github.repository }}"),
        (
            "REPO_HEAD",
            "${{ github.event.pull_request.head.repo.full_name }}",
        ),
    ] {
        let real = primero
            .get("env")
            .and_then(|e| e.get(clave))
            .and_then(Nodo::texto);
        if real != Some(valor) {
            return Err(format!("aislamiento con env {clave} {real:?}"));
        }
    }
    let run = campo("run").unwrap_or_default();
    // Cada guarda entera, no solo su literal: un `if ($false)` que conserva
    // el SID tambien tiene que dar error (revision de TASK-045, MEN-1).
    // whoami por ruta: el de Git (usr\bin) en el PATH no entiende /groups.
    for exigido in [
        "if ($env:RUNNER_OS -ne 'Windows') {",
        "if ($env:PRIVADO -cne 'true' -or $env:EVENTO -cne 'pull_request' -or $env:BASE -cne 'main' -or $env:ORIGEN -cne 'develop' -or $env:REPO_HEAD -cne $env:REPO) {",
        "if ($id.User.Value -eq 'S-1-5-18') {",
        r#"$grupos = (& "$env:SystemRoot\System32\whoami.exe" /groups /fo csv) -join"#,
        "if ($LASTEXITCODE -ne 0) {",
        "if ($grupos -match 'S-1-5-32-544') {",
        "if (-not $bash) {",
        "if (-not (Get-Command jq -ErrorAction SilentlyContinue)) {",
    ] {
        let Some(linea) = run.lines().find(|l| l.contains(exigido)) else {
            return Err(format!("aislamiento sin {exigido}"));
        };
        // Cada guarda corta el paso: un `exit 0` lo dejaria en verde
        // (revision de TASK-045, ronda 2).
        if exigido.starts_with("if (") && !linea.trim_end().ends_with("; exit 2 }") {
            return Err(format!("guarda sin exit 2: {exigido}"));
        }
    }
    Ok(())
}

/// F1-8, decision 6 (D3b a): en un runner propio, antes de sacar codigo, se
/// comprueba que es Windows y que la cuenta no es SYSTEM ni administradora.
/// Quitar el paso, ponerlo despues del checkout o cambiar su condicion o su
/// shell rompe la prueba.
#[test]
fn el_aislamiento_va_antes_del_checkout_en_el_runner_propio() {
    let texto = leer(WORKFLOW);
    assert_eq!(aislamiento_antes_del_checkout(&texto), Ok(()));
    let inicio = texto
        .find("      - name: aislamiento del runner propio\n")
        .unwrap_or_else(|| panic!("sin paso de aislamiento"));
    let checkout = "      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1\n        with:\n          persist-credentials: false\n";
    let fin = inicio
        + texto[inicio..]
            .find(checkout)
            .unwrap_or_else(|| panic!("sin checkout tras el aislamiento"));
    let paso = &texto[inicio..fin];
    let quitado = format!("{}{}", &texto[..inicio], &texto[fin..]);
    let movido = format!(
        "{}{checkout}{paso}{}",
        &texto[..inicio],
        &texto[fin + checkout.len()..]
    );
    let mutaciones = [
        ("quitado", quitado),
        ("despues del checkout", movido),
        (
            "en cualquier runner",
            texto.replacen(
                "if: runner.environment == 'self-hosted'",
                "if: runner.os == 'Windows'",
                1,
            ),
        ),
        (
            "en bash",
            texto.replacen(
                &format!("        shell: {SHELL_AISLAMIENTO}\n"),
                "        shell: bash\n",
                1,
            ),
        ),
        (
            "con la directiva de la maquina",
            texto.replacen(
                &format!("        shell: {SHELL_AISLAMIENTO}\n"),
                "        shell: powershell\n",
                1,
            ),
        ),
        (
            "sin comprobar jq",
            texto.replacen(
                "if (-not (Get-Command jq",
                "if ($false -and -not (Get-Command jq",
                1,
            ),
        ),
        (
            "sin comprobar bash",
            texto.replacen("if (-not $bash) {", "if ($false) {", 1),
        ),
        (
            "guarda de SYSTEM desactivada",
            texto.replacen(
                "if ($id.User.Value -eq 'S-1-5-18') {",
                "if ($false -and $id.User.Value -eq 'S-1-5-18') {",
                1,
            ),
        ),
        (
            "guarda de Windows desactivada",
            texto.replacen(
                "if ($env:RUNNER_OS -ne 'Windows') {",
                "if ($false -and $env:RUNNER_OS -ne 'Windows') {",
                1,
            ),
        ),
        (
            "guarda de SYSTEM que sale con 0",
            texto.replacen(
                "como SYSTEM; F1-8, decision 6\"; exit 2 }",
                "como SYSTEM; F1-8, decision 6\"; exit 0 }",
                1,
            ),
        ),
        (
            "guarda de Windows que sale con 0",
            texto.replacen(
                "($env:RUNNER_OS); F1-8, decision 6\"; exit 2 }",
                "($env:RUNNER_OS); F1-8, decision 6\"; exit 0 }",
                1,
            ),
        ),
        (
            "sin mirar el codigo de whoami",
            texto.replacen("if ($LASTEXITCODE -ne 0) {", "if ($false) {", 1),
        ),
        (
            "sin la regla del evento",
            texto.replacen(
                "-or $env:REPO_HEAD -cne $env:REPO) {",
                ") {",
                1,
            ),
        ),
        (
            "regla con el evento de otro sitio",
            texto.replacen(
                &format!("        shell: {SHELL_AISLAMIENTO}\n        env:\n          EVENTO: ${{{{ github.event_name }}}}\n"),
                &format!("        shell: {SHELL_AISLAMIENTO}\n        env:\n          EVENTO: pull_request\n"),
                1,
            ),
        ),
        (
            "sin el grupo Administradores",
            texto.replacen("$grupos -match 'S-1-5-32-544'", "$false", 1),
        ),
    ];
    for (caso, mutado) in &mutaciones {
        assert_ne!(mutado, &texto, "{caso}: la mutacion no casa");
        assert!(aislamiento_antes_del_checkout(mutado).is_err(), "{caso}");
    }
}

/// E2E de TASK-045: con una ruta de Windows como argumento, GNU `sha256sum`
/// escapa la barra invertida y antepone `\` a la linea, asi que la huella local
/// de la pesada en el runner propio no casaria nunca con la cache. El workflow
/// solo resume por la entrada estandar.
#[test]
fn sha256sum_solo_por_la_entrada_estandar() {
    let con_ruta = |texto: &str| {
        texto.lines().any(|l| {
            l.split("sha256sum")
                .skip(1)
                .any(|resto| resto.trim_start().starts_with('"'))
        })
    };
    let texto = leer(WORKFLOW);
    assert!(
        texto.contains("sha256sum < \"$HUELLA\""),
        "sin la huella local"
    );
    assert!(!con_ruta(&texto), "sha256sum con una ruta como argumento");
    let mutado = texto.replacen("sha256sum < \"$HUELLA\"", "sha256sum \"$HUELLA\"", 1);
    assert_ne!(mutado, texto, "la mutacion no casa");
    assert!(con_ruta(&mutado), "la mutacion no se detecta");
}

/// D3: la impacto nunca se cachea. `buscar` no le calcula clave (sin clave no
/// hay candidatos) y el publicador no le escribe linea `arbol=`; el resumen
/// lleva `cola-de-merge=`. La entrada es booleana y falsa por defecto en las
/// dos plataformas, y la plantilla la aplica con las reglas de `merge_train`.
#[test]
fn la_impacto_nunca_se_cachea_y_la_cola_es_explicita() {
    let texto = leer(WORKFLOW);
    let candidatos = run_del_paso(&texto, "buscar", "Candidatos de la cache por arbol");
    assert!(
        candidatos.contains(r#"jq -r '.[] | select(. != "impacto")'"#),
        "{candidatos}"
    );
    assert!(candidatos.contains("if [ \"$claves\" = '{}' ]; then"));
    let publicar = run_del_paso(&texto, "verificacion", "Publicar el check verificacion");
    assert!(
        publicar.contains("if [ \"$p\" = impacto ]; then continue; fi"),
        "{publicar}"
    );
    assert!(publicar.contains("\ncola-de-merge=$COLA\""), "{publicar}");
    let raiz = yaml(&texto);
    let entrada = raiz
        .get("on")
        .and_then(|o| o.get("workflow_call"))
        .and_then(|w| w.get("inputs"))
        .and_then(|i| i.get("cola-de-merge"));
    assert_eq!(
        entrada.and_then(|e| e.get("type")).and_then(Nodo::texto),
        Some("boolean")
    );
    assert_eq!(
        entrada.and_then(|e| e.get("default")).and_then(Nodo::texto),
        Some("false")
    );

    let texto_gl = leer(PLANTILLA);
    let (cabecera, cuerpo) = plantilla(&texto_gl);
    let entrada_gl = cabecera
        .get("spec")
        .and_then(|s| s.get("inputs"))
        .and_then(|i| i.get("cola-de-merge"));
    assert_eq!(
        entrada_gl.and_then(|e| e.get("type")).and_then(Nodo::texto),
        Some("boolean")
    );
    assert_eq!(
        entrada_gl
            .and_then(|e| e.get("default"))
            .and_then(Nodo::texto),
        Some("false")
    );
    let reglas = |job: &str| {
        let mut condiciones = Vec::new();
        if let Some(r) = cuerpo.get(job).and_then(|n| n.get("rules")) {
            r.escalares("rules", &mut condiciones);
        }
        condiciones
            .into_iter()
            .filter(|(k, _)| *k == "if")
            .map(|(_, c)| c.to_owned())
            .collect::<Vec<_>>()
    };
    let mr = "$CI_PIPELINE_SOURCE == \"merge_request_event\"";
    assert_eq!(
        reglas("verificacion-impacto"),
        [
            "$TC2_PERFILES =~ / impacto /".to_owned(),
            format!(
                "{mr} && $TC2_COLA_DE_MERGE =~ / true / && $CI_MERGE_REQUEST_EVENT_TYPE != \"merge_train\" && ($CI_MERGE_REQUEST_TARGET_BRANCH_NAME != \"main\" || $CI_MERGE_REQUEST_SOURCE_BRANCH_NAME != \"develop\")"
            ),
        ]
    );
    assert_eq!(
        reglas("verificacion-completa"),
        [
            "$TC2_PERFILES =~ / completa /".to_owned(),
            format!("{mr} && $TC2_COLA_DE_MERGE !~ / true /"),
            format!("{mr} && $CI_MERGE_REQUEST_EVENT_TYPE == \"merge_train\""),
            format!(
                "{mr} && $CI_MERGE_REQUEST_TARGET_BRANCH_NAME == \"main\" && $CI_MERGE_REQUEST_SOURCE_BRANCH_NAME == \"develop\""
            ),
        ]
    );
    let mut despues = Vec::new();
    if let Some(s) = cuerpo
        .get(".tc2-verificacion")
        .and_then(|b| b.get("after_script"))
    {
        s.escalares("after_script", &mut despues);
    }
    assert!(
        despues
            .iter()
            .any(|(_, l)| l.contains("[ \"$TC2_PERFIL\" != impacto ]")),
        "{despues:?}"
    );
}

/// Un workflow minimo que cumple todo: el caso positivo de las mutaciones.
const BUENO: &str = "\
on:
  pull_request:
permissions: {}
jobs:
  ejecutar:
    permissions:
      contents: read
    env:
      BASE: ${{ github.base_ref }}
      TITULO: ${{ github.event.pull_request.title }}
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
        with:
          persist-credentials: false
      - run: echo \"$TITULO\"
  publicar:
    permissions:
      checks: write
    steps:
      - env:
          GH_TOKEN: ${{ github.token }}
        run: |
          # comentario con secrets en prosa no cuenta: es un bloque
          gh api repos/x/check-runs
";

/// Aplica cada caso `(original, mutado, esperado)` sobre `base` (la primera
/// aparicion de `original`) y exige que `errores` del texto mutado traiga uno
/// que contenga `esperado`. El unico bucle de mutaciones del lint (4D-89):
/// los validadores que devuelven `Result<(), String>` entran con
/// `|t| f(t).err().into_iter().collect()`.
fn mutaciones_dan_su_error(
    base: &str,
    casos: &[(&str, &str, &str)],
    errores: impl Fn(&str) -> Vec<String>,
) {
    for (original, mutado, esperado) in casos {
        assert!(base.contains(original), "el caso no casa: {original}");
        let errores = errores(&base.replacen(original, mutado, 1));
        assert!(
            errores.iter().any(|e| e.contains(esperado)),
            "«{esperado}» no salio; errores: {errores:?}"
        );
    }
}

/// Un validador sin errores no cumple ninguna mutacion.
#[test]
#[should_panic(expected = "no salio")]
fn una_mutacion_sin_su_error_da_rojo() {
    mutaciones_dan_su_error(
        BUENO,
        &[("permissions: {}", "permissions: {}", "x")],
        |_| Vec::new(),
    );
}

/// Un caso cuyo `original` no esta en la base es un caso roto.
#[test]
#[should_panic(expected = "el caso no casa")]
fn un_caso_que_no_casa_da_rojo() {
    mutaciones_dan_su_error(BUENO, &[("no esta en BUENO", "x", "x")], |_| {
        vec!["x".to_owned()]
    });
}

#[test]
fn el_caso_positivo_pasa() {
    assert_eq!(lint_github(BUENO), Vec::<String>::new());
}

#[test]
fn cada_mutacion_prohibida_da_su_error() {
    let casos: [(&str, &str, &str); 13] = [
        (
            "  pull_request:\n",
            "  pull_request_target:\n",
            "evento no admitido: pull_request_target",
        ),
        (
            "  pull_request:\n",
            "  pull_request:\n  workflow_run:\n",
            "evento no admitido: workflow_run",
        ),
        ("permissions: {}\n", "permissions: write-all\n", "raiz"),
        (
            "    permissions:\n      contents: read\n",
            "    runs-on: x\n",
            "job ejecutar: sin bloque permissions",
        ),
        (
            "      - run: echo \"$TITULO\"",
            "      - run: echo \"${{ github.event.pull_request.title }}\"",
            "github.event. en run",
        ),
        (
            "      - run: echo \"$TITULO\"",
            "      - run: git push origin ${{ github.head_ref }}",
            "github.head_ref en run",
        ),
        (
            "      BASE: ${{ github.base_ref }}",
            "      BASE: ${{ secrets.TOKEN }}",
            "secreto en clase ejecuta",
        ),
        (
            "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1",
            "actions/checkout@v4",
            "sin fijar por SHA",
        ),
        (
            "          persist-credentials: false\n",
            "          fetch-depth: 0\n",
            "persist-credentials",
        ),
        (
            "          persist-credentials: false\n",
            "          persist-credentials: false\n          clean: false\n",
            "checkout sin clean: true",
        ),
        (
            "          persist-credentials: false\n",
            "          persist-credentials: false\n          clean: ${{ inputs.limpiar }}\n",
            "checkout sin clean: true",
        ),
        (
            "      - env:\n          GH_TOKEN",
            "      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1\n        with:\n          persist-credentials: false\n          ref: ${{ github.event.pull_request.head.sha }}\n      - env:\n          GH_TOKEN",
            "ref o repository en clase privilegio",
        ),
        (
            "      - run: echo \"$TITULO\"",
            "      - uses: actions/github-script@60a0d83039c74a4aee543508d2ffcb1c3799cdea",
            "accion no admitida: actions/github-script",
        ),
    ];
    mutaciones_dan_su_error(BUENO, &casos, lint_github);
    let llamador = "on:\n  push:\npermissions: {}\njobs:\n  v:\n    permissions:\n      contents: read\n    uses: o/r/.github/workflows/x.yml@0000000000000000000000000000000000000000\n    secrets: inherit\n";
    assert!(
        lint_github(llamador)
            .iter()
            .any(|e| e.contains("secrets: inherit")),
        "{:?}",
        lint_github(llamador)
    );
}

#[test]
fn la_plantilla_de_gitlab_rechaza_datos_del_autor_y_secretos() {
    let texto = leer(PLANTILLA);
    let original = "    - $[[ inputs.comando ]] $[[ inputs.argumentos-completa ]]\n";
    assert!(texto.contains(original));
    let mutado = texto.replacen(
        original,
        "    - echo \"$CI_COMMIT_MESSAGE\"\n    - $[[ inputs.comando ]]\n",
        1,
    );
    let errores = lint_gitlab(&mutado);
    assert!(
        errores
            .iter()
            .any(|e| e.contains("verificacion-completa: CI_COMMIT_MESSAGE en script")),
        "{errores:?}"
    );
    let con_secreto = texto.replacen(
        "verificacion-pesada:\n",
        "verificacion-pesada:\n  secrets:\n    CLAVE:\n      vault: x/y@z\n",
        1,
    );
    assert!(
        lint_gitlab(&con_secreto)
            .iter()
            .any(|e| e.contains("verificacion-pesada: secrets")),
        "{:?}",
        lint_gitlab(&con_secreto)
    );
    assert!(lint_gitlab("a:\n  script: [x]\n").contains(&"sin spec:inputs".to_owned()));
}

/// Un clon de Windows con `core.autocrlf=true` (si `.gitattributes` no
/// aplica) da los `.yml` con CRLF: `leer` los deja en LF y las pruebas que
/// buscan lineas literales siguen valiendo.
#[test]
fn leer_normaliza_crlf() {
    let con_crlf = leer(PLANTILLA).replace('\n', "\r\n");
    let texto = sin_crlf(&con_crlf);
    assert!(!texto.contains('\r'));
    assert!(texto.contains("    - $[[ inputs.comando ]] $[[ inputs.argumentos-completa ]]\n"));
    assert_eq!(lint_gitlab(&texto), Vec::<String>::new());
}

/// Lo que el lector no entiende no se descarta en silencio: el lint falla.
#[test]
fn el_lector_falla_en_cerrado() {
    let continuacion = BUENO.replacen(
        "      - run: echo \"$TITULO\"\n",
        "      - run: echo uno\n          dos\n  malo:\n    permissions: write-all\n    steps:\n      - run: echo ${{ github.event.issue.title }}\n",
        1,
    );
    let sangria_impar = BUENO.replacen(
        "      - run: echo \"$TITULO\"\n",
        "      - run: echo a\n         b\n  otro:\n    permissions: write-all\n",
        1,
    );
    let sin_dos_puntos = BUENO.replacen("permissions: {}\n", "permissions: {}\nsuelto\n", 1);
    for texto in [continuacion, sangria_impar, sin_dos_puntos] {
        assert_ne!(texto, BUENO);
        let errores = lint_github(&texto);
        assert!(
            errores.iter().any(|e| e.contains("documento no entendido")),
            "{errores:?}"
        );
    }
}

/// `env` y `defaults` de la raiz, corchetes y espacios en las expresiones.
#[test]
fn el_lint_ve_la_raiz_y_las_formas_alternativas() {
    let casos: [(&str, &str, &str); 5] = [
        (
            "permissions: {}\n",
            "permissions: {}\nenv:\n  CLAVE: ${{ secrets.TOKEN }}\n",
            "raiz: secreto en env",
        ),
        (
            "permissions: {}\n",
            "permissions: {}\ndefaults:\n  run:\n    working-directory: ${{ github.head_ref }}\n",
            "raiz: github.head_ref en defaults",
        ),
        (
            "      - run: echo \"$TITULO\"",
            "      - run: echo ${{ github['event']['pull_request']['title'] }}",
            "github.event. en run",
        ),
        (
            "      BASE: ${{ github.base_ref }}",
            "      BASE: ${{ secrets['TOKEN'] }}",
            "secreto en clase ejecuta",
        ),
        (
            "      - run: echo \"$TITULO\"",
            "      - run: echo '${{ toJSON( github) }}'",
            "tojson(github en run",
        ),
    ];
    mutaciones_dan_su_error(BUENO, &casos, lint_github);
}

/// Un job que llama a otro workflow reutilizable lo fija por SHA.
#[test]
fn uses_a_nivel_de_job_exige_sha() {
    let llamador = |version: &str| {
        format!(
            "on:\n  push:\npermissions: {{}}\njobs:\n  v:\n    permissions:\n      contents: read\n    uses: o/r/.github/workflows/x.yml@{version}\n"
        )
    };
    assert_eq!(
        lint_github(&llamador("0123456789abcdef0123456789abcdef01234567")),
        Vec::<String>::new()
    );
    // MEN-4 (TASK-153): la regla es `distribucion::es_sha`, en minusculas
    // como lo da git; un pin en mayusculas no vale.
    for version in ["v1", "0123456789ABCDEF0123456789ABCDEF01234567"] {
        let errores = lint_github(&llamador(version));
        assert!(
            errores
                .iter()
                .any(|e| e.contains("job v: workflow reutilizable sin fijar por SHA")),
            "{version}: {errores:?}"
        );
    }
}

/// El grupo de concurrencia incluye la PR o la ref: solo se encolan las
/// ejecuciones del mismo PR, no las de otros.
#[test]
fn la_concurrencia_es_por_pr_o_ref() {
    let raiz = yaml(&leer(WORKFLOW));
    let grupo = raiz
        .get("jobs")
        .and_then(|j| j.get("ejecutar"))
        .and_then(|e| e.get("concurrency"))
        .and_then(|c| c.get("group"))
        .and_then(Nodo::texto)
        .unwrap_or_default();
    assert!(
        grupo.contains("github.event.pull_request.number || github.ref"),
        "{grupo}"
    );
}

/// F5-4: `ejecutar` sube el informe aunque el comando falle, el publicador
/// nombra los artefactos en el resumen, la plantilla los guarda siempre y la
/// subida no se admite en un job que escribe.
#[test]
fn el_informe_se_sube_siempre_y_solo_desde_ejecutar() {
    let raiz = yaml(&leer(WORKFLOW));
    let job = |n: &str| raiz.get("jobs").and_then(|j| j.get(n));
    let pasos = |n: &str| match job(n).and_then(|j| j.get("steps")) {
        Some(Nodo::Lista(p)) => p.clone(),
        _ => Vec::new(),
    };
    let subida = pasos("ejecutar")
        .into_iter()
        .find(|p| {
            p.get("uses")
                .and_then(Nodo::texto)
                .is_some_and(|u| u.starts_with("actions/upload-artifact@"))
        })
        .unwrap_or_else(|| panic!("ejecutar no sube el informe"));
    assert_eq!(subida.get("if").and_then(Nodo::texto), Some("always()"));
    let con = |k: &str| {
        subida
            .get("with")
            .and_then(|w| w.get(k))
            .and_then(Nodo::texto)
    };
    assert_eq!(
        con("name"),
        Some("informe-verificacion-${{ matrix.perfil }}")
    );
    assert_eq!(con("if-no-files-found"), Some("ignore"));
    let publicar = pasos("verificacion")
        .first()
        .and_then(|p| p.get("run"))
        .and_then(Nodo::texto)
        .map(str::to_owned)
        .unwrap_or_default();
    assert!(publicar.contains("informe=$informes"), "{publicar}");

    let texto = leer(PLANTILLA);
    let (_, cuerpo) = plantilla(&texto);
    let artefactos = cuerpo
        .get(".tc2-verificacion")
        .and_then(|b| b.get("artifacts"));
    assert_eq!(
        artefactos.and_then(|a| a.get("when")).and_then(Nodo::texto),
        Some("always")
    );
    assert!(
        cuerpo
            .get(".tc2-verificacion")
            .and_then(|b| b.get("variables"))
            .and_then(|v| v.get("TC2_INFORME"))
            .is_some()
    );

    let en_privilegio = BUENO.replacen(
        "      - env:\n          GH_TOKEN",
        "      - uses: actions/upload-artifact@ea165f8d65b6e75b540449e92b4886f43607fa02\n      - env:\n          GH_TOKEN",
        1,
    );
    assert_ne!(en_privilegio, BUENO);
    let errores = lint_github(&en_privilegio);
    assert!(
        errores
            .iter()
            .any(|e| e.contains("job publicar: actions/upload-artifact en clase privilegio")),
        "{errores:?}"
    );
    let sin_sha = BUENO.replacen(
        "      - run: echo \"$TITULO\"",
        "      - uses: actions/upload-artifact@v4",
        1,
    );
    assert!(
        lint_github(&sin_sha)
            .iter()
            .any(|e| e.contains("actions/upload-artifact sin fijar por SHA")),
        "{:?}",
        lint_github(&sin_sha)
    );
}

/// F5-2: `buscar` lee check-runs y ejecuciones sin escribir; el comando se
/// salta con un acierto; el publicador escribe la linea `arbol=` por perfil;
/// la plantilla deja la linea en el artefacto. Mutaciones negativas: `buscar`
/// con escritura (hace checkout: clase privilegio con codigo del PR) y una
/// lectura fuera de la lista.
#[test]
fn la_cache_por_arbol_respeta_las_clases() {
    let texto = leer(WORKFLOW);
    let raiz = yaml(&texto);
    let job = |n: &str| raiz.get("jobs").and_then(|j| j.get(n));
    let permiso = |n: &str, alcance: &str| {
        job(n)
            .and_then(|j| j.get("permissions"))
            .and_then(|p| p.get(alcance))
            .and_then(Nodo::texto)
            .map(str::to_owned)
    };
    assert_eq!(permiso("buscar", "checks").as_deref(), Some("read"));
    assert_eq!(permiso("buscar", "actions").as_deref(), Some("read"));
    assert_eq!(permiso("ejecutar", "checks"), None);
    let pasos = |n: &str| match job(n).and_then(|j| j.get("steps")) {
        Some(Nodo::Lista(p)) => p.clone(),
        _ => Vec::new(),
    };
    let comando = pasos("ejecutar")
        .into_iter()
        .find(|p| {
            p.get("name")
                .and_then(Nodo::texto)
                .is_some_and(|n| n.starts_with("comando del proyecto"))
        })
        .unwrap_or_else(|| panic!("sin paso del comando"));
    assert_eq!(
        comando.get("if").and_then(Nodo::texto),
        Some("steps.cache.outputs.acierto != 'si'")
    );
    let publicar = pasos("verificacion")
        .first()
        .and_then(|p| p.get("run"))
        .and_then(Nodo::texto)
        .map(str::to_owned)
        .unwrap_or_default();
    assert!(
        publicar.contains(
            "arbol=$arbol perfil=$p runner=$r clave=$k local=$huella origen=$origen $estado"
        ),
        "{publicar}"
    );

    let original = "      contents: read\n      checks: read\n";
    assert!(texto.contains(original));
    let con_escritura = texto.replacen(original, "      contents: read\n      checks: write\n", 1);
    let errores = lint_github(&con_escritura);
    assert!(
        errores
            .iter()
            .any(|e| e.contains("job buscar: checkout en clase privilegio")),
        "{errores:?}"
    );
    let otra_lectura = texto.replacen(
        original,
        "      contents: read\n      pull-requests: read\n",
        1,
    );
    let errores = lint_github(&otra_lectura);
    assert!(
        errores
            .iter()
            .any(|e| e.contains("job buscar: lectura no admitida: pull-requests")),
        "{errores:?}"
    );

    let plantilla_texto = leer(PLANTILLA);
    let (_, cuerpo) = plantilla(&plantilla_texto);
    let base = cuerpo.get(".tc2-verificacion");
    let mut rutas = Vec::new();
    if let Some(p) = base
        .and_then(|b| b.get("artifacts"))
        .and_then(|a| a.get("paths"))
    {
        p.escalares("paths", &mut rutas);
    }
    assert!(
        rutas
            .iter()
            .any(|(_, r)| *r == ".tc2/cache-verificacion-*.txt"),
        "{rutas:?}"
    );
    let mut despues = Vec::new();
    if let Some(s) = base.and_then(|b| b.get("after_script")) {
        s.escalares("after_script", &mut despues);
    }
    assert!(
        despues
            .iter()
            .any(|(_, l)| l.contains("CI_JOB_STATUS")
                && l.contains("cache-verificacion-$TC2_PERFIL")),
        "{despues:?}"
    );
}

/// `rules:if` no ve las `variables:` de los jobs: la plantilla no las usa en
/// las reglas, y el lint lo detecta si alguien lo vuelve a hacer.
#[test]
fn las_reglas_de_gitlab_no_leen_variables_de_job() {
    let texto = leer(PLANTILLA);
    let (_, cuerpo) = plantilla(&texto);
    assert!(cuerpo.claves().contains(&"variables"));
    let mutado = texto.replacen(
        "    TC2_PERFIL: rapida\n",
        "    TC2_PERFIL: rapida\n    TC2_SOLO: rapida\n",
        1,
    );
    let mutado = mutado.replacen(
        "    - if: $TC2_PERFILES =~ / rapida /\n",
        "    - if: $TC2_SOLO == \"rapida\"\n",
        1,
    );
    assert_ne!(mutado, texto);
    let errores = lint_gitlab(&mutado);
    assert!(
        errores
            .iter()
            .any(|e| e.contains("verificacion-rapida: rules:if lee la variable de job TC2_SOLO")),
        "{errores:?}"
    );
}

/// Las lineas `ordenes=` y `clave=` del `after_script` de la plantilla, tal
/// cual, para ejecutarlas con `bash`.
fn clave_de_gitlab(texto: &str) -> String {
    let (_, cuerpo) = plantilla(texto);
    let mut despues = Vec::new();
    if let Some(s) = cuerpo
        .get(".tc2-verificacion")
        .and_then(|b| b.get("after_script"))
    {
        s.escalares("after_script", &mut despues);
    }
    let lineas: Vec<&str> = despues
        .iter()
        .flat_map(|(_, bloque)| bloque.lines())
        .map(str::trim)
        .filter(|l| l.starts_with("ordenes=") || l.starts_with("clave="))
        .collect();
    assert_eq!(lineas.len(), 2, "{despues:?}");
    lineas.join("\n")
}

/// 4D-93 (A10-03): en GitLab la clave de la cache lleva las ordenes
/// (comando, argumentos del perfil y huella local), como la del workflow
/// (`verificacion.yml`, `ordenes`): otro comando, otros argumentos u otra
/// huella local dan otra clave. Se ejecutan las lineas reales del
/// `after_script`. Y cada job enlaza `TC2_ARGUMENTOS` con los argumentos de
/// su perfil.
#[test]
fn la_clave_de_gitlab_lleva_las_ordenes() {
    let texto = leer(PLANTILLA);
    let script = format!(
        "runner=r; huella=h\n{}\nprintf '%s' \"$clave\"",
        clave_de_gitlab(&texto)
    );
    let base = [
        ("TC2_PERFIL", "completa"),
        ("TC2_COMANDO", "scripts/verificar.sh"),
        ("TC2_ARGUMENTOS", "--perfil completa"),
        ("TC2_HUELLA_LOCAL", "rustc -V"),
    ];
    let clave = |cambio: Option<(&str, &str)>| {
        let entorno: Vec<(&str, &str)> = base
            .iter()
            .map(|&(k, v)| match cambio {
                Some((c, nuevo)) if c == k => (k, nuevo),
                _ => (k, v),
            })
            .collect();
        bash(&script, &entorno).unwrap_or_else(|e| panic!("{e}"))
    };
    let original = clave(None);
    assert!(es_sha(&original), "{original}");
    for (variable, otro) in [
        ("TC2_COMANDO", "scripts/otro.sh"),
        ("TC2_ARGUMENTOS", "--perfil pesada"),
        ("TC2_HUELLA_LOCAL", "cargo -V"),
    ] {
        assert_ne!(clave(Some((variable, otro))), original, "{variable}");
    }
    let (_, cuerpo) = plantilla(&texto);
    for perfil in ["rapida", "impacto", "completa", "pesada"] {
        let variables = cuerpo
            .get(&format!("verificacion-{perfil}"))
            .and_then(|j| j.get("variables"));
        assert_eq!(
            variables
                .and_then(|v| v.get("TC2_ARGUMENTOS"))
                .and_then(Nodo::texto),
            Some(format!("$[[ inputs.argumentos-{perfil} ]]").as_str()),
            "{perfil}"
        );
    }
}

// --- Revisor IA (F6-3) -----------------------------------------------------------

const REVISION_IA: &str = ".github/workflows/revision-ia.yml";

/// Los `with.name` de los pasos `actions/upload-artifact` de un job.
fn artefactos_subidos(raiz: &Nodo, job: &str) -> Vec<String> {
    let Some(Nodo::Lista(pasos)) = raiz
        .get("jobs")
        .and_then(|j| j.get(job))
        .and_then(|j| j.get("steps"))
    else {
        return Vec::new();
    };
    pasos
        .iter()
        .filter(|p| {
            p.get("uses")
                .and_then(Nodo::texto)
                .is_some_and(|u| u.starts_with("actions/upload-artifact@"))
        })
        .map(|p| {
            p.get("with")
                .and_then(|w| w.get("name"))
                .and_then(Nodo::texto)
                .unwrap_or_default()
                .to_owned()
        })
        .collect()
}

/// `validar` sube exactamente el artefacto `revision-ia-hallazgos` y
/// `publicar` lee ese mismo nombre; si no casan, el check sale siempre
/// `failure` con veredicto `incompleta` y solo el E2E lo veria.
fn validar_sube_lo_que_lee_publicar(texto: &str) -> Result<(), String> {
    const NOMBRE: &str = "revision-ia-hallazgos";
    let raiz = leer_yaml(texto)?;
    let subidos = artefactos_subidos(&raiz, "validar");
    if subidos != [NOMBRE] {
        return Err(format!("validar sube {subidos:?}, no [\"{NOMBRE}\"]"));
    }
    let mut valores = Vec::new();
    if let Some(j) = raiz.get("jobs").and_then(|j| j.get("publicar")) {
        j.escalares("", &mut valores);
    }
    let lee = valores
        .iter()
        .any(|(k, v)| *k == "run" && v.contains(&format!("-f name={NOMBRE} ")));
    if !lee {
        return Err(format!("publicar no lee el artefacto {NOMBRE}"));
    }
    Ok(())
}

/// Conclusiones que admite la API de check-runs.
const CONCLUSIONES: [&str; 8] = [
    "action_required",
    "cancelled",
    "failure",
    "neutral",
    "success",
    "skipped",
    "stale",
    "timed_out",
];

/// Los `run` de un job, juntos.
fn runs_del_job(raiz: &Nodo, job: &str) -> String {
    let mut valores = Vec::new();
    if let Some(j) = raiz.get("jobs").and_then(|j| j.get(job)) {
        j.escalares("", &mut valores);
    }
    valores
        .iter()
        .filter(|(k, _)| *k == "run")
        .map(|(_, v)| *v)
        .collect::<Vec<_>>()
        .join("\n")
}

/// F6-5: la conclusion la calcula `tc2 hallazgos veredicto` en `validar` y
/// `publicar` solo la transporta: lee `check.json` del artefacto, las
/// unicas conclusiones que nombra son `success` y `failure` (nunca
/// `neutral`, que GitHub da por cumplido) y `success` no aparece como
/// literal (solo puede venir de `check.json`; el literal `failure` es el de
/// la revision incompleta sin artefacto).
fn publicar_transporta_el_veredicto(texto: &str) -> Result<(), String> {
    let raiz = leer_yaml(texto)?;
    if !runs_del_job(&raiz, "validar").contains("tc2 hallazgos veredicto ") {
        return Err("validar no corre tc2 hallazgos veredicto".to_owned());
    }
    let run = runs_del_job(&raiz, "publicar");
    if !run.contains("jq -r '.conclusion // \"\"' \"$dir/check.json\"") {
        return Err("publicar no lee check.json del artefacto".to_owned());
    }
    let palabras: BTreeSet<&str> = run
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .filter(|p| CONCLUSIONES.contains(p))
        .collect();
    if palabras != BTreeSet::from(["failure", "success"]) {
        return Err(format!(
            "publicar nombra las conclusiones {palabras:?}; solo se admiten success y failure"
        ));
    }
    // `success` solo puede salir una vez, en el `case` que copia check.json:
    // contar la palabra no depende de como se escriba la clave en jq
    // (`conclusion:`, `"conclusion":`, `.conclusion =`, `--arg`...).
    let exitos = run
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .filter(|p| *p == "success")
        .count();
    if exitos != 1 || !run.contains("success|failure) cp \"$dir/check.json\"") {
        return Err("publicar pone success como literal: tiene que venir de check.json".to_owned());
    }
    Ok(())
}

/// F6-6: `preparar` lee el check de la ronda anterior (`checks: read`), corre
/// `tc2 hallazgos anterior` y `tc2 hallazgos ronda` y pasa la ronda a `tc2
/// revisoras`; `validar` pasa los abiertos a `validar` y la ronda a
/// `veredicto`. Sin una de esas piezas el workflow seguiria dando siempre la
/// ronda 1 (o un `incompleta`) y solo el E2E lo veria.
fn rondas_en_el_workflow(texto: &str) -> Result<(), String> {
    let raiz = leer_yaml(texto)?;
    let checks = raiz
        .get("jobs")
        .and_then(|j| j.get("preparar"))
        .and_then(|j| j.get("permissions"))
        .and_then(|p| p.get("checks"))
        .and_then(Nodo::texto);
    if checks != Some("read") {
        return Err("preparar sin checks: read".to_owned());
    }
    let preparar = runs_del_job(&raiz, "preparar");
    for (pieza, error) in [
        (
            "tc2 hallazgos anterior ",
            "preparar no corre tc2 hallazgos anterior",
        ),
        (
            "tc2 hallazgos ronda ",
            "preparar no corre tc2 hallazgos ronda",
        ),
        (
            "tc2 hallazgos abiertos ",
            "preparar no corre tc2 hallazgos abiertos",
        ),
        // El diff incremental sin lo que entro de la base por un merge.
        (
            "tc2 hallazgos desde ",
            "preparar no corre tc2 hallazgos desde",
        ),
        // Todos los check-runs de cada commit, no solo el ultimo.
        (
            "-f check_name=revision-ia -f filter=all ",
            "preparar no pide filter=all",
        ),
        // TASK-178: los candidatos 4D del head del PR, sin checkout, y al
        // prompt de cada revisora.
        (
            "tc2 hallazgos candidatos --base \"origin/$BASE\" --head \"$HEAD_SHA\"",
            "preparar no saca los candidatos 4D del head",
        ),
        // Criterio 2 (IMP-2 de calidad, ronda 1): desde la base, y un fallo
        // de tc2 o de git no para el paso.
        (
            "(cd base && tc2 hallazgos candidatos --base \"origin/$BASE\" --head \"$HEAD_SHA\") > \"$salida/candidatos.md\" 2>/dev/null || :",
            "los candidatos 4D no salen de la base o paran el paso si fallan",
        ),
        (
            "if [ \"$(head -n 1 \"$salida/candidatos.md\")\" = \"## Candidatos 4D\" ]; then",
            "los candidatos 4D se pasan sin mirar si hay seccion",
        ),
        (
            "candidatos=(--candidatos \"$salida/candidatos.md\")",
            "el prompt no recibe los candidatos 4D",
        ),
        (
            "\"${partes[@]}\" \"${candidatos[@]}\"",
            "el prompt no recibe los candidatos 4D",
        ),
    ] {
        if !preparar.contains(pieza) {
            return Err(error.to_owned());
        }
    }
    let revisoras = preparar
        .split("tc2 revisoras ")
        .nth(1)
        .and_then(|r| r.split("> \"$salida/seleccion.json\"").next())
        .unwrap_or_default();
    if !revisoras.contains("--ronda \"$numero\"") {
        return Err("tc2 revisoras sin --ronda".to_owned());
    }
    let validar = runs_del_job(&raiz, "validar");
    let veredicto = validar
        .split("tc2 hallazgos veredicto ")
        .nth(1)
        .and_then(|r| r.lines().next())
        .unwrap_or_default();
    if !veredicto.contains("\"${ronda[@]}\"") || !validar.contains("ronda=(--ronda ") {
        return Err("veredicto sin --ronda".to_owned());
    }
    if !validar.contains("abiertos=(--abiertos ") || !validar.contains("\"${abiertos[@]}\"") {
        return Err("validar sin --abiertos".to_owned());
    }
    Ok(())
}

/// Variables de los `run:` del revisor que apuntan a ficheros con datos del
/// PR o del modelo: la respuesta y lo que se saca de ella. Cuentan con o sin
/// llaves y con o sin comillas (`$respuesta`, `"${respuesta}"`).
const VARIABLES_DEL_PR: [&str; 5] = ["respuesta", "completo", "texto", "prosa", "prosa_i"];

/// Trozos de ruta de esos mismos ficheros escritos a mano: el diff, los
/// diffs del artefacto, la respuesta cortada y sus partes. Los prompts van
/// aparte (`prompts/` salvo `prompts/lista.tsv`).
const RUTAS_DEL_PR: [&str; 7] = [
    "diff-",
    "/diffs/",
    "principio-",
    "final-",
    "respuesta-",
    "completo-",
    "prosa-",
];

/// Ordenes que sacan el contenido de un fichero (como palabra suelta, en
/// cualquier punto de la orden).
const LECTORAS: [&str; 33] = [
    "cat", "head", "tail", "sed", "awk", "gawk", "jq", "tee", "base64", "grep", "egrep", "fgrep",
    "rg", "cut", "tr", "xxd", "od", "hexdump", "less", "more", "paste", "sort", "uniq", "nl",
    "fold", "rev", "tac", "strings", "column", "iconv", "dd", "perl", "python3",
];

/// Palabras que pueden ir delante de una asignacion sin cambiarla.
const ANTES_DE_ASIGNAR: [&str; 12] = [
    "!", "if", "then", "elif", "else", "while", "until", "do", "local", "export", "readonly",
    "declare",
];

/// Una orden simple de una linea de shell.
#[derive(Default)]
struct Orden {
    /// Su texto, con lo que va dentro de sus `$( )` y sus comillas.
    texto: String,
    /// Sus palabras de primer nivel, sin las redirecciones.
    palabras: Vec<String>,
    /// Si manda su stdout a un fichero (`>`, `>>`, `1>`, `&>`; no `>&2`,
    /// `2>` ni `> /dev/stderr`).
    redirige: bool,
}

impl Orden {
    /// Solo asigna variables (`x=$(...)`): lo que lee no sale a stdout.
    fn asigna(&self) -> bool {
        let resto: Vec<&String> = self
            .palabras
            .iter()
            .skip_while(|p| ANTES_DE_ASIGNAR.contains(&p.as_str()))
            .collect();
        !resto.is_empty()
            && resto.iter().all(|p| {
                p.split_once('=').is_some_and(|(n, _)| {
                    let n = n.strip_suffix('+').unwrap_or(n);
                    n.chars()
                        .next()
                        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
                        && n.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
                })
            })
    }

    /// Lee un fichero: nombra una [`LECTORAS`] o usa `$(<fichero)`.
    fn lee(&self) -> bool {
        self.texto.contains("$(<")
            || self
                .texto
                .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '-'))
                .any(|p| LECTORAS.contains(&p))
    }

    /// Nombra un fichero con datos del PR o del modelo.
    fn nombra_datos(&self) -> bool {
        let t = &self.texto;
        let sigue_el_nombre = |resto: &str| {
            resto
                .chars()
                .next()
                .is_some_and(|c| c.is_ascii_alphanumeric() || c == '_')
        };
        let variable = VARIABLES_DEL_PR.iter().any(|v| {
            [format!("${v}"), format!("${{{v}")].iter().any(|r| {
                t.match_indices(r.as_str())
                    .any(|(i, m)| !sigue_el_nombre(t.get(i + m.len()..).unwrap_or_default()))
            })
        });
        let prompt = t.match_indices("prompts/").any(|(i, m)| {
            !t.get(i + m.len()..)
                .unwrap_or_default()
                .starts_with("lista.tsv")
        });
        variable || prompt || RUTAS_DEL_PR.iter().any(|r| t.contains(r))
    }
}

/// Contexto del analizador de [`tuberias`].
#[derive(Clone, Copy)]
enum Ctx {
    Simples,
    Dobles,
    /// Dentro de `$( )`, con los `(` abiertos dentro.
    Sust(u32),
}

/// Lo que va juntando [`tuberias`].
#[derive(Default)]
struct Analisis {
    tuberias: Vec<Vec<Orden>>,
    tuberia: Vec<Orden>,
    orden: Orden,
    palabra: String,
}

impl Analisis {
    fn cerrar_palabra(&mut self) {
        if !self.palabra.is_empty() {
            self.orden.palabras.push(std::mem::take(&mut self.palabra));
        }
    }

    fn cerrar_orden(&mut self) {
        self.cerrar_palabra();
        let o = std::mem::take(&mut self.orden);
        if !o.texto.trim().is_empty() {
            self.tuberia.push(o);
        }
    }

    fn cerrar_tuberia(&mut self) {
        self.cerrar_orden();
        if !self.tuberia.is_empty() {
            self.tuberias.push(std::mem::take(&mut self.tuberia));
        }
    }

    fn anotar(&mut self, s: &str) {
        self.orden.texto.push_str(s);
        self.palabra.push_str(s);
    }

    /// La redireccion que empieza en `cs[i]` (`[n]>`, `>>`, `>|`, `&>`,
    /// `>&n`); devuelve donde acaba.
    fn redireccion(&mut self, cs: &[char], i: usize) -> usize {
        let ambas = cs.get(i) == Some(&'&');
        let fd = if !ambas
            && !self.palabra.is_empty()
            && self.palabra.chars().all(|d| d.is_ascii_digit())
        {
            std::mem::take(&mut self.palabra)
        } else {
            self.cerrar_palabra();
            String::from("1")
        };
        let mut j = i + if ambas { 2 } else { 1 };
        while matches!(cs.get(j), Some('>' | '|')) {
            j += 1;
        }
        while matches!(cs.get(j), Some(' ' | '\t')) {
            j += 1;
        }
        let duplica = !ambas && cs.get(j) == Some(&'&');
        let mut destino = String::new();
        let mut comilla = None;
        while let Some(&d) = cs.get(j) {
            match comilla {
                Some(q) if d == q => comilla = None,
                Some(_) => destino.push(d),
                None if d == '"' || d == '\'' => comilla = Some(d),
                None if d.is_whitespace() || ";|<>()".contains(d) => break,
                None if d == '&' && !destino.is_empty() => break,
                None => destino.push(d),
            }
            j += 1;
        }
        let a_la_consola = [
            "/dev/stdout",
            "/dev/stderr",
            "/dev/fd/1",
            "/dev/fd/2",
            "/proc/self/fd/1",
            "/proc/self/fd/2",
        ]
        .contains(&destino.as_str());
        if fd == "1" && !duplica && !a_la_consola {
            self.orden.redirige = true;
        }
        self.orden.texto.extend(cs.get(i..j).unwrap_or_default());
        j
    }
}

/// Las tuberias de una linea de shell (separadas por `;`, `&&`, `||` y
/// `&`), cada una con sus ordenes (separadas por `|`). Respeta comillas y
/// `$( )`: un `>` o un `;` dentro de ellas no separa ni redirige. Desde un
/// `#` a principio de palabra, comentario.
fn tuberias(linea: &str) -> Vec<Vec<Orden>> {
    let cs: Vec<char> = linea.chars().collect();
    let mut pila: Vec<Ctx> = Vec::new();
    let mut a = Analisis::default();
    let mut i = 0;
    while let Some(&c) = cs.get(i) {
        let sig = cs.get(i + 1).copied();
        let ctx = pila.last().copied();
        if !matches!(ctx, Some(Ctx::Simples)) {
            if c == '\\' {
                a.anotar(&String::from_iter(cs.get(i..i + 2).unwrap_or(&[c])));
                i += 2;
                continue;
            }
            if c == '$' && sig == Some('(') {
                pila.push(Ctx::Sust(0));
                a.anotar("$(");
                i += 2;
                continue;
            }
        }
        match ctx {
            Some(Ctx::Simples) => {
                if c == '\'' {
                    pila.pop();
                }
            }
            Some(Ctx::Dobles) => {
                if c == '"' {
                    pila.pop();
                }
            }
            Some(Ctx::Sust(n)) => match c {
                '\'' => pila.push(Ctx::Simples),
                '"' => pila.push(Ctx::Dobles),
                '(' => {
                    pila.pop();
                    pila.push(Ctx::Sust(n + 1));
                }
                ')' => {
                    pila.pop();
                    if n > 0 {
                        pila.push(Ctx::Sust(n - 1));
                    }
                }
                _ => {}
            },
            None => match c {
                '\'' => pila.push(Ctx::Simples),
                '"' => pila.push(Ctx::Dobles),
                '#' if a.palabra.is_empty() => break,
                ' ' | '\t' => {
                    a.cerrar_palabra();
                    a.orden.texto.push(c);
                    i += 1;
                    continue;
                }
                ';' | '\n' => {
                    a.cerrar_tuberia();
                    i += 1;
                    continue;
                }
                '|' => {
                    if sig == Some('|') {
                        a.cerrar_tuberia();
                    } else {
                        a.cerrar_orden();
                    }
                    i += if matches!(sig, Some('|' | '&')) { 2 } else { 1 };
                    continue;
                }
                '&' if sig != Some('>') => {
                    a.cerrar_tuberia();
                    i += if sig == Some('&') { 2 } else { 1 };
                    continue;
                }
                '&' | '>' => {
                    i = a.redireccion(&cs, i);
                    continue;
                }
                _ => {}
            },
        }
        a.anotar(&c.to_string());
        i += 1;
    }
    a.cerrar_tuberia();
    a.tuberias
}

/// Si `linea` saca a stdout un fichero con datos del PR o del modelo
/// ([`VARIABLES_DEL_PR`], [`RUTAS_DEL_PR`], los prompts): alguna orden de
/// una tuberia lo lee con una [`LECTORAS`] y la ultima orden de esa tuberia
/// ni redirige su stdout a un fichero ni solo asigna una variable
/// (`x=$(...)`). Un `>` solo cuenta si redirige esa orden: el de otra orden
/// de la linea o el de dentro de unas comillas, no; `>&2` y `2>` tampoco
/// (el procesador de Actions lee stderr igual que stdout). `tee` sin
/// redirigir escribe en stdout. `jq --rawfile <var> <fichero>` carga el
/// fichero en una variable: no cuenta. Es heuristico: ve lo que esta
/// escrito en la linea, no lo que vale una variable en ejecucion.
fn saca_datos_a_stdout(linea: &str) -> bool {
    let mut palabras = Vec::new();
    let mut it = linea.split_whitespace();
    while let Some(p) = it.next() {
        if p == "--rawfile" {
            it.next();
            it.next();
        } else {
            palabras.push(p);
        }
    }
    tuberias(&palabras.join(" ")).iter().any(|t| {
        let sale = t.last().is_some_and(|u| !u.redirige && !u.asigna());
        sale && t.iter().any(|o| o.lee() && o.nombra_datos())
    })
}

/// F6-7: el prompt de cada revisora solo lo escribe `tc2 hallazgos
/// prompt`; la prosa del modelo solo entra en el check por `tc2 hallazgos
/// validar --prosa`; y ningun `run:` saca a stdout la respuesta, el diff ni
/// el prompt, que el procesador de Actions leeria como comandos
/// (`::add-mask::`, `::stop-commands::`). Los grupos `{ ... } > fichero`
/// cuentan como redirigidos. Es una red de regresion heuristica (ver
/// [`saca_datos_a_stdout`]), no una garantia: en `preparar`, toda linea que
/// nombra `prompts/` (salvo `prompts/lista.tsv`) cuenta como escritura de un
/// prompt y solo puede ser la de `tc2 hallazgos prompt`.
fn datos_inertes_en_el_workflow(texto: &str) -> Result<(), String> {
    let raiz = leer_yaml(texto)?;
    let preparar = runs_del_job(&raiz, "preparar");
    let lineas: Vec<&str> = preparar.lines().collect();
    let escriben: Vec<usize> = (0..lineas.len())
        .filter(|i| {
            lineas[*i]
                .replace("prompts/lista.tsv", "")
                .contains("prompts/")
        })
        .collect();
    let por_tc2 = match escriben.as_slice() {
        [i] => {
            lineas[*i]
                .trim()
                .ends_with("--salida \"$salida/prompts/$i.md\"")
                && i.checked_sub(1)
                    .is_some_and(|j| lineas[j].trim().starts_with("tc2 hallazgos prompt "))
        }
        _ => false,
    };
    if !por_tc2 || preparar.contains("tc2 hallazgos instrucciones") {
        return Err("el prompt no lo escribe solo tc2 hallazgos prompt".to_owned());
    }
    let validar = runs_del_job(&raiz, "validar");
    let llamada = validar
        .split("tc2 hallazgos validar ")
        .nth(1)
        .and_then(|r| r.split("); then").next())
        .unwrap_or_default();
    if !llamada.contains("--prosa \"$prosa_i\"")
        || validar.contains("cat \"$respuesta\"")
        || !validar.contains("cat \"$prosa_i\"")
    {
        return Err(
            "la prosa del modelo no entra solo por tc2 hallazgos validar --prosa".to_owned(),
        );
    }
    for job in ["preparar", "consultar", "validar", "publicar"] {
        let mut redirigido = false;
        // Las lineas que siguen tras `\` van juntas.
        let run = runs_del_job(&raiz, job).replace("\\\n", " ");
        for linea in run.lines() {
            let t = linea.trim();
            if t == "{" {
                redirigido = true;
                continue;
            }
            if redirigido {
                if t.starts_with('}') {
                    redirigido = false;
                }
                continue;
            }
            if saca_datos_a_stdout(t) {
                return Err(format!(
                    "job {job}: run envia a stdout datos del PR o del modelo: {t}"
                ));
            }
        }
    }
    Ok(())
}

/// TASK-196a: volver a la API de pago, en cualquier forma, es un error del
/// lint (la decision de Carlos se comprueba en el repo, no en un entorno).
#[test]
fn la_api_de_pago_no_vuelve_al_revisor() {
    let texto = leer(REVISION_IA);
    assert_eq!(sin_api_de_pago(&texto), Ok(()));
    let token = "          CLAUDE_CODE_OAUTH_TOKEN: ${{ secrets.CLAUDE_CODE_OAUTH_TOKEN }}\n";
    let con = |extra: &str| format!("{token}          {extra}\n");
    let error = "api de pago de Anthropic en el workflow";
    // Una forma por linea, cada una sola (MEN-1 y MEN-2 de la ronda 1).
    let formas = [
        "CLAVE: ${{ secrets.ANTHROPIC_API_KEY }}",
        "OTRA: ${{ secrets['ANTHROPIC_API_KEY'] }}",
        "ANTHROPIC_API_KEY: sk-ant-literal",
        "\"ANTHROPIC_API_KEY\": abc",
        "ANTHROPIC_AUTH_TOKEN: ${{ secrets.T }}",
        "ANTHROPIC_BASE_URL: https://proxy.example",
    ];
    let mutados: Vec<String> = formas.iter().map(|f| con(f)).collect();
    let mut casos: Vec<(&str, &str, &str)> =
        mutados.iter().map(|m| (token, m.as_str(), error)).collect();
    casos.push((
        "          huecos=6\n",
        "          huecos=6\n          curl -sS https://api.anthropic.com/v1/messages\n",
        error,
    ));
    casos.push((
        "          huecos=6\n",
        "          huecos=6\n          export ANTHROPIC_API_KEY=sk-ant-x\n",
        error,
    ));
    // Un `unset` con algo mas detras ya no es la excepcion.
    casos.push((
        "unset GH_TOKEN ANTHROPIC_API_KEY ANTHROPIC_AUTH_TOKEN\n",
        "unset GH_TOKEN; export ANTHROPIC_API_KEY=x\n",
        error,
    ));
    mutaciones_dan_su_error(&texto, &casos, lint_revision);
    // Un comentario que nombra la API no es usarla.
    let comentado = texto.replacen(
        "          huecos=6\n",
        "          # antes: curl https://api.anthropic.com con ANTHROPIC_API_KEY\n          huecos=6\n",
        1,
    );
    assert_eq!(sin_api_de_pago(&comentado), Ok(()));
}

/// El workflow del revisor pasa el lint con el perfil revision-ia: cuatro
/// jobs (F6-4); `consultar` y `publicar` en el entorno `revisor`, sin
/// checkout, cada uno solo con su secreto; `preparar` y `validar` sin
/// secretos; `validar` corre `tc2 hallazgos validar` y `publicar` lee
/// `revision-ia-hallazgos`, no las respuestas del modelo en bruto.
#[test]
fn el_workflow_del_revisor_pasa_el_lint() {
    let texto = leer(REVISION_IA);
    let raiz = yaml(&texto);
    let jobs = raiz.get("jobs").map(Nodo::claves).unwrap_or_default();
    assert_eq!(jobs, ["preparar", "consultar", "validar", "publicar"]);
    assert_eq!(lint_revision(&texto), Vec::<String>::new());
    let job = |n: &str| raiz.get("jobs").and_then(|j| j.get(n));
    let valores = |n: &str| -> Vec<String> {
        let mut v = Vec::new();
        if let Some(j) = job(n) {
            j.escalares("", &mut v);
        }
        v.iter().map(|(_, x)| normalizar(x)).collect()
    };
    let usa = |n: &str, buscado: &str| valores(n).iter().any(|v| v.contains(buscado));
    let entorno = |n: &str| {
        job(n)
            .and_then(|j| j.get("environment"))
            .and_then(Nodo::texto)
    };
    assert_eq!(entorno("consultar"), Some("revisor"));
    assert_eq!(entorno("publicar"), Some("revisor"));
    assert_eq!(entorno("preparar"), None);
    assert_eq!(entorno("validar"), None);
    let secretos = [
        ("CLAUDE_CODE_OAUTH_TOKEN", "consultar"),
        ("ANTHROPIC_API_KEY", "ninguno"),
        ("TC2_APP_REVISOR_ID", "publicar"),
        ("TC2_APP_REVISOR_CLAVE", "publicar"),
    ];
    for (s, dueno) in secretos {
        let buscado = format!("secrets.{}", s.to_ascii_lowercase());
        for n in jobs.iter().copied() {
            assert_eq!(usa(n, &buscado), n == dueno, "{s} en {n}");
        }
    }
    for n in ["preparar", "validar"] {
        assert!(!usa(n, "secrets."), "secreto en {n}");
    }
    // validar valida con tc2 y sube el artefacto que lee publicar.
    assert!(runs_del_job(&raiz, "validar").contains("tc2 hallazgos validar"));
    assert_eq!(
        artefactos_subidos(&raiz, "validar"),
        ["revision-ia-hallazgos"]
    );
    assert_eq!(validar_sube_lo_que_lee_publicar(&texto), Ok(()));
    assert_eq!(publicar_transporta_el_veredicto(&texto), Ok(()));
    assert_eq!(rondas_en_el_workflow(&texto), Ok(()));
    assert_eq!(datos_inertes_en_el_workflow(&texto), Ok(()));
    assert_eq!(revisoras_del_propio_tc2(&texto), Vec::<String>::new());
    let entradas = raiz
        .get("on")
        .and_then(|o| o.get("workflow_call"))
        .and_then(|w| w.get("inputs"))
        .map(Nodo::claves)
        .unwrap_or_default();
    assert!(entradas.contains(&"tc2-sha"), "{entradas:?}");
    assert!(
        !entradas.iter().any(|e| e.starts_with("plugin-")),
        "{entradas:?}"
    );
    // publicar: solo el artefacto validado, nunca las respuestas en bruto.
    assert!(usa("publicar", "revision-ia-hallazgos"));
    assert!(!usa("publicar", "revision-ia-prompts"));
    assert!(!usa("publicar", "needs.consultar.outputs"));
    assert!(!usa("publicar", "api.anthropic.com"));
    // Lo que viene de otro job (las respuestas del modelo) entra por env,
    // nunca interpolado en run.
    for n in jobs.iter().copied() {
        assert!(
            !normalizar(&runs_del_job(&raiz, n)).contains("needs."),
            "needs. en run de {n}"
        );
    }
    // Con el perfil de verificacion, el entorno y el evento no valen.
    assert!(!lint_github(&texto).is_empty());
}

#[test]
fn cada_mutacion_del_revisor_da_su_error() {
    let texto = leer(REVISION_IA);
    let casos: [(&str, &str, &str); 19] = [
        // TASK-202: revisoras solo del plugin de TaskCodeTwo.
        (
            "      tc2-sha:\n",
            "      plugin-repo:\n        type: string\n      tc2-sha:\n",
            "entrada plugin-* no admitida: plugin-repo",
        ),
        (
            "          repository: charliebk/TaskCodeTwo\n          ref: ${{ steps.version.outputs.sha }}\n",
            "          repository: ${{ inputs.plugin-repo }}\n          ref: ${{ steps.version.outputs.sha }}\n",
            "checkout de un repository distinto de charliebk/TaskCodeTwo",
        ),
        (
            "          repository: charliebk/TaskCodeTwo\n          ref: ${{ steps.version.outputs.sha }}\n",
            "          repository: charliebk/TaskCode\n          ref: ${{ steps.version.outputs.sha }}\n",
            "checkout de un repository distinto de charliebk/TaskCodeTwo",
        ),
        (
            "          PLUGIN: ${{ github.workspace }}/tc2-src/plugin\n",
            "          PLUGIN: ${{ github.workspace }}/plugin/x\n",
            "PLUGIN fuera de tc2-src/plugin",
        ),
        // Formas equivalentes del YAML (revision de TASK-202b, IMP-1).
        (
            "      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1\n        with:\n          persist-credentials: false\n          repository: charliebk/TaskCodeTwo\n          ref: ${{ steps.version.outputs.sha }}\n          path: tc2-src\n",
            "      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1\n        with: {persist-credentials: false, repository: evil/x, ref: '${{ steps.version.outputs.sha }}', path: tc2-src}\n",
            "checkout de un repository distinto de charliebk/TaskCodeTwo: evil/x",
        ),
        (
            "          repository: charliebk/TaskCodeTwo\n          ref: ${{ steps.version.outputs.sha }}\n",
            "          \"Repository\": evil/x\n          ref: ${{ steps.version.outputs.sha }}\n",
            "checkout de un repository distinto de charliebk/TaskCodeTwo: evil/x",
        ),
        (
            "      tc2-sha:\n",
            "      \"Plugin-Repo\": {type: string}\n      tc2-sha:\n",
            "entrada plugin-* no admitida: plugin-repo",
        ),
        (
            "          PLUGIN_NOMBRE: taskcodetwo\n",
            "          PLUGIN_NOMBRE: taskcode-plugin\n",
            "prefijo de revisoras distinto de taskcodetwo",
        ),
        (
            "  workflow_call:\n",
            "  pull_request:\n  workflow_call:\n",
            "evento no admitido: pull_request",
        ),
        (
            "          ref: ${{ inputs.base }}\n",
            "          ref: ${{ inputs.head-sha }}\n",
            "checkout del head del PR",
        ),
        (
            "          ref: ${{ inputs.base }}\n",
            "",
            "checkout sin ref fija",
        ),
        (
            "          git -C base fetch --no-tags -q origin \"$HEAD_SHA\"\n",
            "          git -C base fetch --no-tags -q origin \"$HEAD_SHA\"\n          git -C base checkout \"$HEAD_SHA\"\n",
            "git checkout en run",
        ),
        (
            "    environment: revisor\n",
            "",
            "job consultar: secreto en clase ejecuta",
        ),
        (
            "    timeout-minutes: 15\n    environment: revisor\n",
            "    timeout-minutes: 15\n",
            "job publicar: secreto en clase ejecuta",
        ),
        (
            "    environment: revisor\n",
            "    environment: produccion\n",
            "entorno no admitido",
        ),
        (
            "    permissions:\n      actions: read\n    steps:\n      - name: Publicar",
            "    permissions:\n      actions: read\n      checks: write\n    steps:\n      - name: Publicar",
            "job publicar: escritura con GITHUB_TOKEN",
        ),
        (
            "          CONSULTAR: ${{ needs.consultar.result }}\n          R0:",
            "          CONSULTAR: ${{ needs.consultar.result }}\n          CLAVE: ${{ secrets.CLAUDE_CODE_OAUTH_TOKEN }}\n          R0:",
            "job validar: secreto en clase ejecuta",
        ),
        (
            "          FORZADA: ${{ inputs.tc2-sha }}\n",
            "          FORZADA: ${{ secrets.CLAUDE_CODE_OAUTH_TOKEN }}\n",
            "job preparar: secreto en clase ejecuta",
        ),
        (
            "          set -eu\n          rustup toolchain install\n",
            "          set -eu\n          echo ${{ inputs.rama }}\n          rustup toolchain install\n",
            "inputs. en run",
        ),
    ];
    mutaciones_dan_su_error(&texto, &casos, lint_revision);
    // Un checkout en el publicador: privilegio por el entorno.
    let con_checkout = texto.replacen(
        "    steps:\n      - name: Publicar",
        "    steps:\n      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1\n        with:\n          persist-credentials: false\n          ref: develop\n      - name: Publicar",
        1,
    );
    assert_ne!(con_checkout, texto);
    let errores = lint_revision(&con_checkout);
    assert!(
        errores
            .iter()
            .any(|e| e.contains("job publicar: checkout en clase privilegio")),
        "{errores:?}"
    );
    // consultar no sube artefactos: es de clase privilegio.
    let con_subida = texto.replacen(
        "          done < \"$dir/prompts/lista.tsv\"\n\n  validar:\n",
        "          done < \"$dir/prompts/lista.tsv\"\n      - uses: actions/upload-artifact@ea165f8d65b6e75b540449e92b4886f43607fa02\n        with:\n          name: x\n          path: y\n\n  validar:\n",
        1,
    );
    assert_ne!(con_subida, texto);
    let errores = lint_revision(&con_subida);
    assert!(
        errores
            .iter()
            .any(|e| e.contains("job consultar: actions/upload-artifact en clase privilegio")),
        "{errores:?}"
    );
    // El artefacto que sube validar y el que lee publicar tienen que casar:
    // renombrar cualquiera de los dos da rojo.
    let artefactos: [(&str, &str, &str); 2] = [
        (
            "          name: revision-ia-hallazgos\n",
            "          name: otro-nombre\n",
            "validar sube [\"otro-nombre\"]",
        ),
        (
            "-f name=revision-ia-hallazgos ",
            "-f name=otro-nombre ",
            "publicar no lee el artefacto revision-ia-hallazgos",
        ),
    ];
    mutaciones_dan_su_error(&texto, &artefactos, |t| {
        validar_sube_lo_que_lee_publicar(t)
            .err()
            .into_iter()
            .collect()
    });
    // F6-5: una mutacion por regla del veredicto da rojo.
    let veredicto: [(&str, &str, &str); 8] = [
        (
            "          tc2 hallazgos veredicto --salida",
            "          tc2 hallazgos resumen --salida",
            "validar no corre tc2 hallazgos veredicto",
        ),
        (
            "[ -s \"$dir/check.json\" ]; then\n            conclusion=$(jq -r '.conclusion // \"\"' \"$dir/check.json\")",
            "[ -s \"$dir/resumen.txt\" ]; then\n            conclusion=$(jq -r '.conclusion // \"\"' \"$dir/resumen.json\")",
            "publicar no lee check.json del artefacto",
        ),
        (
            "            success|failure) cp",
            "            success|failure|neutral) cp",
            "solo se admiten success y failure",
        ),
        (
            "{conclusion: \"failure\", output: {title: \"revision-ia: incompleta",
            "{conclusion: \"neutral\", output: {title: \"revision-ia: incompleta",
            "solo se admiten success y failure",
        ),
        (
            "{conclusion: \"failure\", output: {title: \"revision-ia: incompleta",
            "{conclusion: \"success\", output: {title: \"revision-ia: incompleta",
            "success como literal",
        ),
        // La clave entre comillas tambien es jq valido (MEN-1 de la ronda 1
        // de TASK-051).
        (
            "{conclusion: \"failure\", output: {title: \"revision-ia: incompleta",
            "{\"conclusion\": \"success\", output: {title: \"revision-ia: incompleta",
            "success como literal",
        ),
        // El fallback de la API rechazada, igual.
        (
            "{conclusion: \"failure\", output: {title: \"revision-ia: incompleta (la API",
            "{\"conclusion\" : \"success\", output: {title: \"revision-ia: incompleta (la API",
            "success como literal",
        ),
        // Un case que ya no copia check.json.
        (
            "            success|failure) cp \"$dir/check.json\"",
            "            success|failure) cp \"$dir/otro.json\"",
            "success como literal",
        ),
    ];
    mutaciones_dan_su_error(&texto, &veredicto, |t| {
        publicar_transporta_el_veredicto(t)
            .err()
            .into_iter()
            .collect()
    });
    // F6-6: una mutacion por regla de las rondas da rojo.
    let rondas: [(&str, &str, &str); 15] = [
        (
            "2>/dev/null || :\n",
            "2>/dev/null\n",
            "los candidatos 4D no salen de la base o paran el paso si fallan",
        ),
        (
            "(cd base && tc2 hallazgos candidatos",
            "(tc2 hallazgos candidatos",
            "los candidatos 4D no salen de la base o paran el paso si fallan",
        ),
        (
            "\")\" = \"## Candidatos 4D\" ]; then",
            "\")\" != \"\" ]; then",
            "los candidatos 4D se pasan sin mirar si hay seccion",
        ),
        (
            "candidatos=(--candidatos \"$salida/candidatos.md\")",
            "candidatos=()",
            "el prompt no recibe los candidatos 4D",
        ),
        (
            " --base \"origin/$BASE\" --head \"$HEAD_SHA\")",
            " --base \"origin/$BASE\")",
            "preparar no saca los candidatos 4D del head",
        ),
        (
            "\"${partes[@]}\" \"${candidatos[@]}\"",
            "\"${partes[@]}\"",
            "el prompt no recibe los candidatos 4D",
        ),
        (
            "linea=$(cd base && tc2 hallazgos desde ",
            "linea=$(cd base && tc2 hallazgos base ",
            "preparar no corre tc2 hallazgos desde",
        ),
        (
            " -f filter=all -f per_page=100",
            " -f per_page=100",
            "preparar no pide filter=all",
        ),
        (
            "      actions: read\n      checks: read\n    outputs:",
            "      actions: read\n    outputs:",
            "preparar sin checks: read",
        ),
        (
            "linea=$(cd base && tc2 hallazgos anterior ",
            "linea=$(cd base && tc2 hallazgos previo ",
            "preparar no corre tc2 hallazgos anterior",
        ),
        (
            "(cd base && tc2 hallazgos ronda ",
            "(cd base && tc2 hallazgos rondas ",
            "preparar no corre tc2 hallazgos ronda",
        ),
        (
            "              tc2 hallazgos abiertos --ronda",
            "              tc2 hallazgos repartir --ronda",
            "preparar no corre tc2 hallazgos abiertos",
        ),
        (
            " --ronda \"$numero\" --detalle",
            " --detalle",
            "tc2 revisoras sin --ronda",
        ),
        (
            "\"$out/resumen.txt\" \"${ronda[@]}\" \"${veredicto[@]}\"",
            "\"$out/resumen.txt\" \"${veredicto[@]}\"",
            "veredicto sin --ronda",
        ),
        (
            "\"${informe[@]}\" \"${abiertos[@]}\" \\",
            "\"${informe[@]}\" \\",
            "validar sin --abiertos",
        ),
    ];
    mutaciones_dan_su_error(&texto, &rondas, |t| {
        rondas_en_el_workflow(t).err().into_iter().collect()
    });
    // F6-7: una mutacion por regla de los datos inertes da rojo.
    let inertes: [(&str, &str, &str); 7] = [
        (
            "            printf '%s\\t%s\\t%s\\n' \"$i\" \"$rid\" \"$modelo\" >> \"$salida/prompts/lista.tsv\"\n",
            "            cp \"$salida/contexto.txt\" \"$salida/prompts/0.md\"\n            printf '%s\\t%s\\t%s\\n' \"$i\" \"$rid\" \"$modelo\" >> \"$salida/prompts/lista.tsv\"\n",
            "el prompt no lo escribe solo tc2 hallazgos prompt",
        ),
        (
            "            printf '%s\\t%s\\t%s\\n' \"$i\" \"$rid\" \"$modelo\" >> \"$salida/prompts/lista.tsv\"\n",
            "            echo x >> \"$salida/prompts/${i}.md\"\n            printf '%s\\t%s\\t%s\\n' \"$i\" \"$rid\" \"$modelo\" >> \"$salida/prompts/lista.tsv\"\n",
            "el prompt no lo escribe solo tc2 hallazgos prompt",
        ),
        (
            "            printf '%s\\t%s\\t%s\\n' \"$i\" \"$rid\" \"$modelo\" >> \"$salida/prompts/lista.tsv\"\n",
            "            echo \"## Lo que devuelves\" >> \"$salida/prompts/$i.md\"\n            printf '%s\\t%s\\t%s\\n' \"$i\" \"$rid\" \"$modelo\" >> \"$salida/prompts/lista.tsv\"\n",
            "el prompt no lo escribe solo tc2 hallazgos prompt",
        ),
        (
            " --resumen \"$out/resumen-$i.md\" --prosa \"$prosa_i\"); then",
            " --resumen \"$out/resumen-$i.md\"); then",
            "la prosa del modelo no entra solo por tc2 hallazgos validar --prosa",
        ),
        (
            "                cat \"$prosa_i\"\n",
            "                cat \"$respuesta\"\n",
            "la prosa del modelo no entra solo por tc2 hallazgos validar --prosa",
        ),
        (
            "            printf '%s: %s; %s\\n' \"$rid\" \"$estado\" \"$linea\" >> \"$out/resumen.txt\"\n",
            "            printf '%s: %s; %s\\n' \"$rid\" \"$estado\" \"$linea\" >> \"$out/resumen.txt\"\n            head -c 2000 \"$respuesta\"\n",
            "job validar: run envia a stdout datos del PR o del modelo",
        ),
        (
            "            echo \"$rid: $estado\"\n",
            "            echo \"$rid: $estado\"\n            cat \"$texto\" | tee -a \"$RUNNER_TEMP/log.txt\"\n",
            "job consultar: run envia a stdout datos del PR o del modelo",
        ),
    ];
    mutaciones_dan_su_error(&texto, &inertes, |t| {
        datos_inertes_en_el_workflow(t).err().into_iter().collect()
    });
}

/// F6-7, menores de la ronda 1: el lint de datos a stdout ve las variantes
/// que se le escapaban (sin comillas, con llaves, `>&2`, un `>` de otra
/// orden o entre comillas, mas lectoras, rutas a mano) y sigue sin ver las
/// lineas que redirigen o asignan.
#[test]
fn saca_datos_a_stdout_ve_las_variantes() {
    let salen = [
        "cat \"$respuesta\"",
        "cat $respuesta",
        "cat ${respuesta}",
        "cat \"${prosa_i}\"",
        "echo \"$(head -c 5 \"$respuesta\")\"",
        "cat \"$respuesta\" >&2",
        "cat \"$respuesta\" 1>&2",
        "cat \"$respuesta\" > /dev/stderr",
        "cat \"$respuesta\" 2>/dev/null",
        "cat \"$respuesta\"; echo \"a > b\"",
        "cat \"$respuesta\"; echo ok > /dev/null",
        "echo ok > /dev/null && cat \"$texto\"",
        "grep -h . \"$respuesta\"",
        "grep \"> \" \"$respuesta\"",
        "cut -c1-80 \"$respuesta\"",
        "xxd \"$completo\"",
        "tr a b < \"$respuesta\"",
        "printf '%s' \"$(<\"$respuesta\")\"",
        "cat \"$RUNNER_TEMP/diff-${i}-cortado.txt\"",
        "cat \"$salida/prompts/0.md\"",
        "cat \"$texto\" | tee -a \"$RUNNER_TEMP/log.txt\"",
        "head -c 9 \"$completo\" | sed '$d'",
        "if cat \"$prosa\"; then",
    ];
    for l in salen {
        assert!(saca_datos_a_stdout(l), "no se ve: {l}");
    }
    let no_salen = [
        "cat \"$respuesta\" > \"$RUNNER_TEMP/copia.txt\"",
        "cat \"$respuesta\" >> \"$out\" 2>&1",
        "cat \"$respuesta\" &> /dev/null",
        "cat \"$texto\" | tee -a \"$RUNNER_TEMP/log.txt\" > /dev/null",
        "head -c 9 \"$completo\" | sed '$d' > \"$RUNNER_TEMP/principio-$i.md\"",
        "x=$(cat \"$respuesta\")",
        "if ! linea=$(jq -r . \"$respuesta\"); then",
        "estado=\"ok tokens=$(jq -r '\"\\(.a)+\\(.b)\"' \"$respuesta\")\"",
        "printf 'r%s=%s\\n'\"$i\" \"$(base64 -w0 < \"$texto\")\" >> \"$GITHUB_OUTPUT\"",
        "jq -n --rawfile p \"$dir/prompts/$i.md\" '{}'",
        "cat \"$respuestas\"",
        "cat \"$salida/prompts/lista.tsv\"",
        "echo \"cat $respuesta\" > \"$RUNNER_TEMP/orden.txt\"",
        "# cat \"$respuesta\"",
        "wc -c < \"$respuesta\"",
    ];
    for l in no_salen {
        assert!(!saca_datos_a_stdout(l), "falso positivo: {l}");
    }
}

/// El llamador de la guia de F6-3 pasa el lint de su perfil; `secrets:
/// inherit` hacia otro reutilizable, sin SHA, o con el perfil de
/// verificacion, no (adenda F6-3 de F1-8).
#[test]
fn llamador_de_revision_ia_hereda_solo_hacia_revision_ia() {
    let llamador = bloque_de_la_guia(include_str!("../../docs/ci/revision-ia.md"), "revision-ia");
    assert_eq!(lint_llamador_revision(&llamador), Vec::<String>::new());
    let malos = [
        llamador.replace(
            "charliebk/TaskCodeTwo/.github/workflows/revision-ia.yml",
            "o/r/.github/workflows/revision-ia.yml",
        ),
        llamador.replace(
            "revision-ia.yml@0000000000000000000000000000000000000000",
            "revision-ia.yml@main",
        ),
    ];
    for malo in &malos {
        assert_ne!(malo, &llamador);
        let errores = lint_llamador_revision(malo);
        assert!(
            errores.iter().any(|e| e.contains("secrets: inherit")),
            "{errores:?}"
        );
    }
    assert!(
        lint_github(&llamador)
            .iter()
            .any(|e| e.contains("secrets: inherit"))
    );
    // El reutilizable (perfil revision-ia) sigue sin admitir la herencia,
    // tampoco hacia el destino admitido en el llamador.
    assert!(
        lint_revision(&llamador)
            .iter()
            .any(|e| e.contains("secrets: inherit"))
    );
    // F6-6: el llamador da checks: read (preparar lee la ronda anterior) y
    // nunca checks: write.
    assert!(llamador.contains("      checks: read\n"), "{llamador}");
    let checks_escritura = llamador.replace("      checks: read\n", "      checks: write\n");
    assert!(
        lint_llamador_revision(&checks_escritura)
            .iter()
            .any(|e| e.contains("escritura")),
        "{:?}",
        lint_llamador_revision(&checks_escritura)
    );
    // El llamador no escribe con el GITHUB_TOKEN.
    let con_escritura = llamador.replace("      contents: read\n", "      contents: write\n");
    assert_ne!(con_escritura, llamador);
    assert!(
        lint_llamador_revision(&con_escritura)
            .iter()
            .any(|e| e.contains("escritura")),
        "{:?}",
        lint_llamador_revision(&con_escritura)
    );
}

/// Los bloques ```yaml de una guia, sin las vallas (TASK-255).
fn bloques_yaml(guia: &str) -> Vec<String> {
    let guia = guia.replace("\r\n", "\n");
    let mut bloques = Vec::new();
    let mut resto = guia.as_str();
    while let Some(i) = resto.find("```yaml\n") {
        resto = &resto[i + "```yaml\n".len()..];
        let Some(fin) = resto.find("```") else {
            panic!("un bloque yaml de la guia no se cierra");
        };
        bloques.push(resto[..fin].to_owned());
        resto = &resto[fin + 3..];
    }
    bloques
}

/// Los bloques de la guia con la linea `name: <nombre>` en la raiz, con un
/// SHA cualquiera en lugar de `@<sha>`.
fn bloques_con_nombre(guia: &str, nombre: &str) -> Vec<String> {
    let linea = format!("name: {nombre}");
    bloques_yaml(guia)
        .into_iter()
        .filter(|b| b.lines().any(|l| l == linea))
        .map(|b| b.replace("@<sha>", "@0000000000000000000000000000000000000000"))
        .collect()
}

/// El unico bloque de la guia con `name: <nombre>`: con dos, no se sabria
/// cual se copia al proyecto (N5 de TASK-255).
fn bloque_de_la_guia(guia: &str, nombre: &str) -> String {
    let mut bloques = bloques_con_nombre(guia, nombre);
    assert_eq!(
        bloques.len(),
        1,
        "la guia debe tener un solo bloque name: {nombre}"
    );
    bloques.remove(0)
}

/// TASK-255: el bloque del llamador de `docs/ci/carril.md`, con un SHA
/// cualquiera.
fn llamador_de_carril_de_la_guia() -> String {
    bloque_de_la_guia(include_str!("../../docs/ci/carril.md"), "carril")
}

/// N5 (TASK-255): el llamador `name: carril` esta una sola vez en la guia; un
/// segundo bloque igual (copia que envejece) se detecta.
#[test]
fn el_llamador_de_carril_esta_una_sola_vez_en_la_guia() {
    let guia = include_str!("../../docs/ci/carril.md");
    assert_eq!(bloques_con_nombre(guia, "carril").len(), 1);
    let doble = format!("{guia}\n```yaml\n{}```\n", llamador_de_carril_de_la_guia());
    assert_eq!(bloques_con_nombre(&doble, "carril").len(), 2);
}

/// N4 (TASK-255): `carril` y `revision-ia` cuelgan del mismo
/// `verificacion`, y el workflow del proyecto que llama a
/// `verificacion.yml` en la guia se llama `verificacion`. Renombrar uno sin
/// los otros deja sin check (limite de `docs/ci/carril.md`). TASK-237:
/// `carril` cuelga tambien de `revision-ia`, que es el `name:` del llamador
/// de la guia de `revision-ia`.
#[test]
fn carril_y_revision_ia_cuelgan_del_mismo_verificacion() {
    let disparador = |bloque: &str| {
        yaml(bloque)
            .get("on")
            .and_then(|o| o.get("workflow_run"))
            .and_then(|w| w.get("workflows"))
            .cloned()
    };
    let lista = |v: &[&str]| {
        Some(Nodo::Lista(
            v.iter().map(|x| Nodo::Escalar((*x).to_owned())).collect(),
        ))
    };
    assert_eq!(
        disparador(&llamador_de_carril_de_la_guia()),
        lista(&["verificacion", "revision-ia"])
    );
    let revision = bloque_de_la_guia(include_str!("../../docs/ci/revision-ia.md"), "revision-ia");
    assert_eq!(disparador(&revision), lista(&["verificacion"]));
    assert_eq!(
        yaml(&revision).get("name").and_then(Nodo::texto),
        Some("revision-ia")
    );
    let guia = include_str!("../../docs/ci/verificacion-reutilizable.md");
    let llamadores: Vec<String> = bloques_yaml(guia)
        .into_iter()
        .filter(|b| {
            b.contains("workflows/verificacion.yml@") && b.lines().any(|l| l.starts_with("name:"))
        })
        .collect();
    assert!(
        !llamadores.is_empty(),
        "la guia no tiene un llamador con name:"
    );
    for bloque in &llamadores {
        assert_eq!(
            yaml(bloque).get("name").and_then(Nodo::texto),
            Some("verificacion"),
            "{bloque}"
        );
    }
}

/// N2 (TASK-255), leido del arbol YAML: `base-unica` solo filtra el evento
/// (forks y runs sin PR llegan al rojo); `carril` depende de el, corre aunque
/// caiga (`!cancelled()`) y le pasa el motivo con el orden que no convierte un
/// motivo vacio en `base-unica-caida`. Nadie condiciona a la `conclusion` de
/// `verificacion`.
#[test]
fn el_llamador_de_carril_pasa_el_motivo_rojo() {
    let raiz = yaml(&llamador_de_carril_de_la_guia());
    let job = |n: &str| {
        raiz.get("jobs")
            .and_then(|j| j.get(n))
            .unwrap_or_else(|| panic!("sin job {n}"))
    };
    let texto = |nodo: &Nodo, ruta: &[&str]| -> Option<String> {
        let mut n = nodo;
        for clave in ruta {
            n = n.get(clave)?;
        }
        n.texto().map(str::to_owned)
    };
    let pr = "github.event.workflow_run.event == 'pull_request'";
    // TASK-237: `base-unica` corre tambien en el camino de `revision-ia`
    // cuando `pr-de-revision` encontro el head.
    let enrutado = "needs.pr-de-revision.outputs.head-sha != ''";
    assert_eq!(
        texto(job("base-unica"), &["if"]),
        Some(format!("${{{{ !cancelled() && ({pr} || {enrutado}) }}}}"))
    );
    assert_eq!(
        texto(job("base-unica"), &["needs"]).as_deref(),
        Some("pr-de-revision")
    );
    assert_eq!(
        texto(job("base-unica"), &["outputs", "motivo"]).as_deref(),
        Some("${{ steps.base.outputs.motivo }}")
    );
    assert_eq!(
        texto(job("carril"), &["needs"]).as_deref(),
        Some("base-unica")
    );
    assert_eq!(
        texto(job("carril"), &["if"]),
        Some(format!("${{{{ !cancelled() && {pr} }}}}"))
    );
    assert_eq!(
        texto(job("carril-revision"), &["if"]),
        Some(format!("${{{{ !cancelled() && {enrutado} }}}}"))
    );
    for j in ["carril", "carril-revision"] {
        assert_eq!(
            texto(job(j), &["with", "motivo-rojo"]).as_deref(),
            Some(
                "${{ needs.base-unica.result != 'success' && 'base-unica-caida' || needs.base-unica.outputs.motivo }}"
            ),
            "{j}"
        );
    }
    let mut escalares = Vec::new();
    raiz.escalares("", &mut escalares);
    let con_conclusion: Vec<_> = escalares
        .iter()
        .filter(|(_, v)| v.contains("conclusion"))
        .collect();
    assert!(con_conclusion.is_empty(), "{con_conclusion:?}");
}

/// N3 (TASK-255): las claves `with:` del llamador son entradas de
/// `carril.yml` y estan todas las `required`; `motivo-rojo` va en las dos.
#[test]
fn el_llamador_de_carril_usa_entradas_del_reutilizable() {
    let llamador = yaml(&llamador_de_carril_de_la_guia());
    let reutilizable = yaml(&leer(".github/workflows/carril.yml"));
    let Some(entradas) = reutilizable
        .get("on")
        .and_then(|o| o.get("workflow_call"))
        .and_then(|w| w.get("inputs"))
    else {
        panic!("carril.yml sin on.workflow_call.inputs");
    };
    // TASK-237: los dos jobs que llaman al reutilizable, con `pr`.
    for job in ["carril", "carril-revision"] {
        let with = llamador
            .get("jobs")
            .and_then(|j| j.get(job))
            .and_then(|c| c.get("with"))
            .map(Nodo::claves)
            .unwrap_or_default();
        assert!(with.contains(&"motivo-rojo"), "{job}: {with:?}");
        assert!(with.contains(&"pr"), "{job}: {with:?}");
        for clave in &with {
            assert!(
                entradas.get(clave).is_some(),
                "{job}: with.{clave} no es entrada de carril.yml"
            );
        }
        for clave in entradas.claves() {
            let requerida = entradas
                .get(clave)
                .and_then(|e| e.get("required"))
                .and_then(Nodo::texto)
                == Some("true");
            assert!(
                !requerida || with.contains(&clave),
                "{job}: falta la entrada requerida {clave}"
            );
        }
    }
}

/// C1 de TASK-237: el camino de `revision-ia` del llamador. `pr-de-revision`
/// solo corre con un run de `revision-ia` (un `workflow_run`); los dos jobs
/// que llaman al reutilizable tienen el mismo `uses:` (no divergen) y
/// `pull-requests: read`; y `carril-revision` no toma nada del evento (su
/// `head_sha` y su `head_branch` son la punta de la rama por defecto): todo
/// sale de `pr-de-revision`.
#[test]
fn el_camino_de_revision_ia_no_usa_el_head_del_evento() {
    let llamador = llamador_de_carril_de_la_guia();
    let raiz = yaml(&llamador);
    let job = |n: &str| {
        raiz.get("jobs")
            .and_then(|j| j.get(n))
            .unwrap_or_else(|| panic!("sin job {n}"))
    };
    assert_eq!(
        job("pr-de-revision").get("if").and_then(Nodo::texto),
        Some(
            "github.event.workflow_run.name == 'revision-ia' && github.event.workflow_run.event == 'workflow_run'"
        )
    );
    let uses = |n: &str| job(n).get("uses").and_then(Nodo::texto).map(str::to_owned);
    assert!(uses("carril").is_some());
    assert_eq!(uses("carril"), uses("carril-revision"));
    for j in ["carril", "carril-revision"] {
        let permisos = job(j)
            .get("permissions")
            .map(Nodo::claves)
            .unwrap_or_default();
        assert!(permisos.contains(&"pull-requests"), "{j}: {permisos:?}");
    }
    // `base-unica` repite su comprobacion con la lista de PR del router en
    // ese camino (su script no cambia).
    let env_base = |clave: &str| {
        let Some(Nodo::Lista(pasos)) = job("base-unica").get("steps") else {
            panic!("base-unica sin pasos");
        };
        pasos
            .iter()
            .find_map(|p| {
                p.get("env")
                    .and_then(|e| e.get(clave))
                    .and_then(Nodo::texto)
            })
            .unwrap_or_default()
            .to_owned()
    };
    assert_eq!(
        env_base("PRS"),
        "${{ needs.pr-de-revision.outputs.head-sha != '' && needs.pr-de-revision.outputs.prs || toJSON(github.event.workflow_run.pull_requests) }}"
    );
    assert_eq!(
        env_base("HEAD_REPO"),
        "${{ needs.pr-de-revision.outputs.head-sha != '' && github.repository || github.event.workflow_run.head_repository.full_name }}"
    );
    let mut valores = Vec::new();
    job("carril-revision").escalares("", &mut valores);
    for (clave, valor) in &valores {
        assert!(
            !valor.contains("github.event."),
            "carril-revision.{clave} usa el evento: {valor}"
        );
    }
    let with = job("carril-revision")
        .get("with")
        .map(Nodo::claves)
        .unwrap_or_default();
    for clave in ["head-sha", "base", "rama", "pr"] {
        let valor = job("carril-revision")
            .get("with")
            .and_then(|w| w.get(clave))
            .and_then(Nodo::texto)
            .unwrap_or_default();
        assert_eq!(
            valor,
            format!("${{{{ needs.pr-de-revision.outputs.{clave} }}}}"),
            "{with:?}"
        );
    }
}

/// C1 de TASK-237: el `run:` real de «PR del run de revision-ia», con `bash`,
/// `jq` y un `gh` de pega. Casa solo el head (de un PR a `main`) cuyo check
/// `revision-ia` enlaza el run; con dos PR del mismo head a bases distintas
/// `prs` lleva los dos y «Una sola base» da `varias-bases`; sin coincidencia
/// o con dos heads, sin salidas; con un `RUN_ID` que no es numerico, 100 PR o
/// una rama con caracteres raros, sin salidas y sin llamadas de mas. Nunca
/// falla (no hay `carril` que publicar si no enruta).
#[test]
#[allow(clippy::too_many_lines)] // una tabla de casos del mismo arnes
fn el_router_de_revision_ia_casa_el_run_con_el_pr() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static N: AtomicUsize = AtomicUsize::new(0);
    let llamador = llamador_de_carril_de_la_guia();
    let script = run_del_paso(&llamador, "pr-de-revision", "PR del run de revision-ia");
    let base_unica = run_del_paso(&llamador, "base-unica", "Una sola base");
    let a = "a".repeat(40);
    let b = "b".repeat(40);
    let d = "d".repeat(40);
    let url = "https://github.com/o/r/actions/runs/555";
    // Un PR con la forma de `GET pulls`; `repo` es el `head.repo` (`null`, un
    // fork borrado).
    let pr_de = |n: u32, sha: &str, base: &str, rama: &str, repo: &str| {
        let repo = if repo == "null" {
            "null".to_owned()
        } else {
            format!(r#"{{"full_name":"{repo}"}}"#)
        };
        format!(
            r#"{{"number":{n},"head":{{"sha":"{sha}","ref":"{rama}","repo":{repo}}},"base":{{"ref":"{base}"}}}}"#
        )
    };
    let pr = |n: u32, sha: &str, base: &str, rama: &str| pr_de(n, sha, base, rama, "o/r");
    // Un check `revision-ia` con la forma de la API y su `details_url`.
    let checks = |urls: &[&str]| {
        let v: Vec<String> = urls
            .iter()
            .enumerate()
            .map(|(i, u)| {
                format!(
                    r#"{{"id":{},"name":"revision-ia","app":{{"id":5846307}},"details_url":"{u}"}}"#,
                    i + 1
                )
            })
            .collect();
        format!(
            r#"{{"total_count":{},"check_runs":[{}]}}"#,
            v.len(),
            v.join(",")
        )
    };
    // `prs`: la lista de PR abiertos; `por_head`: la pagina de checks de cada
    // head. Da (salidas de GITHUB_OUTPUT, llamadas a gh, resultado).
    let enrutar = |run_id: &str, prs: &str, por_head: &[(&str, String)]| {
        let n = N.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("xtask-router-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{e}"));
        let dir_s = dir.to_string_lossy().replace('\\', "/");
        std::fs::write(dir.join("prs.json"), prs).unwrap_or_else(|e| panic!("{e}"));
        let mut casos = String::new();
        for (sha, pagina) in por_head {
            std::fs::write(dir.join(format!("{sha}.json")), pagina)
                .unwrap_or_else(|e| panic!("{e}"));
            casos.push_str(&format!(
                "    */commits/{sha}/check-runs) cat '{dir_s}/{sha}.json' ;;\n"
            ));
        }
        let pega = format!(
            "gh() {{
  printf '%s\\n' \"$*\" >> '{dir_s}/gh.txt'
  case \"$4\" in
    */pulls) cat '{dir_s}/prs.json' ;;
{casos}    *) printf '{{\"total_count\":0,\"check_runs\":[]}}' ;;
  esac
}}
"
        );
        let pega = if cfg!(windows) {
            format!("jq() {{ command jq -b \"$@\"; }}\n{pega}")
        } else {
            pega
        };
        let salida = format!("{dir_s}/salida.txt");
        std::fs::write(dir.join("salida.txt"), "").unwrap_or_else(|e| panic!("{e}"));
        let r = bash(
            &format!("{pega}{script}"),
            &[
                ("GH_TOKEN", "x"),
                ("REPO", "o/r"),
                ("SERVIDOR", "https://github.com"),
                ("RUN_ID", run_id),
                ("GITHUB_OUTPUT", salida.as_str()),
            ],
        );
        let leer_de = |f: &str| std::fs::read_to_string(dir.join(f)).unwrap_or_default();
        let (salida, gh) = (leer_de("salida.txt"), leer_de("gh.txt"));
        let _ = std::fs::remove_dir_all(&dir);
        (salida, gh, r)
    };
    let valor = |salida: &str, clave: &str| -> String {
        salida
            .lines()
            .find_map(|l| l.strip_prefix(&format!("{clave}=")))
            .unwrap_or_default()
            .to_owned()
    };
    let lista = |v: &[String]| format!("[{}]", v.join(","));

    // Dos PR a `main` y uno a `develop`: casa el head cuyo check enlaza el
    // run, y no mira los checks del PR a `develop`.
    let prs = lista(&[
        pr(1, &a, "main", "hotfix/task-001-a"),
        pr(2, &b, "main", "hotfix/task-002-b"),
        pr(3, &d, "develop", "feature/task-003-d"),
    ]);
    let (salida, gh, r) = enrutar(
        "555",
        &prs,
        &[
            (&a, checks(&["https://github.com/o/r/actions/runs/554"])),
            (
                &b,
                checks(&["https://github.com/o/r/actions/runs/554", url]),
            ),
        ],
    );
    assert!(r.is_ok(), "{r:?}");
    assert_eq!(valor(&salida, "head-sha"), b, "{salida}");
    assert_eq!(valor(&salida, "base"), "main", "{salida}");
    assert_eq!(valor(&salida, "rama"), "hotfix/task-002-b", "{salida}");
    assert_eq!(valor(&salida, "pr"), "2", "{salida}");
    assert_eq!(
        valor(&salida, "prs"),
        r#"[{"number":2,"base":{"ref":"main"}}]"#,
        "{salida}"
    );
    assert!(
        gh.starts_with("api --method GET repos/o/r/pulls -f state=open -f per_page=100\n")
            && gh.lines().count() == 3
            && !gh.contains(&d)
            && gh.contains(&format!(
                "api --method GET repos/o/r/commits/{b}/check-runs -f check_name=revision-ia -f filter=all -f per_page=100"
            )),
        "{gh}"
    );

    // El mismo head con un PR a `main` y otro a `develop`: `prs` lleva los
    // dos y «Una sola base» da `varias-bases`.
    let prs = lista(&[
        pr(4, &a, "main", "hotfix/task-004-a"),
        pr(5, &a, "develop", "hotfix/task-004-a"),
    ]);
    let (salida, _, r) = enrutar("555", &prs, &[(&a, checks(&[url]))]);
    assert!(r.is_ok(), "{r:?}");
    let todos = valor(&salida, "prs");
    assert!(
        todos.contains("\"number\":4") && todos.contains("\"number\":5"),
        "{salida}"
    );
    let fichero =
        std::env::temp_dir().join(format!("tc2-xtask-router-base-{}.txt", std::process::id()));
    std::fs::write(&fichero, "").unwrap_or_else(|e| panic!("{e}"));
    let r = bash(
        &base_unica,
        &[
            ("PRS", todos.as_str()),
            ("HEAD_REPO", "o/r"),
            ("REPO", "o/r"),
            ("GITHUB_OUTPUT", &fichero.to_string_lossy()),
        ],
    );
    let motivo = std::fs::read_to_string(&fichero).unwrap_or_default();
    let _ = std::fs::remove_file(&fichero);
    assert!(
        r.is_ok() && motivo.trim_end() == "motivo=varias-bases",
        "{r:?} {motivo}"
    );

    // Sin salidas: ningun head casa, o casan dos.
    let prs = lista(&[
        pr(1, &a, "main", "hotfix/task-001-a"),
        pr(2, &b, "main", "hotfix/task-002-b"),
    ]);
    for (caso, por_head) in [
        (
            "ninguno",
            vec![(a.as_str(), checks(&[])), (b.as_str(), checks(&["otro"]))],
        ),
        (
            "dos",
            vec![(a.as_str(), checks(&[url])), (b.as_str(), checks(&[url]))],
        ),
    ] {
        let (salida, _, r) = enrutar("555", &prs, &por_head);
        assert!(r.is_ok() && salida.is_empty(), "{caso}: {r:?} {salida}");
    }

    // Sin salidas y sin llamadas de mas: `RUN_ID` que no es numerico (ni
    // una llamada), 100 PR (solo la de la lista) o una rama rara.
    for malo in ["", "1;touch pwned", "555\n1"] {
        let (salida, gh, r) = enrutar(malo, &prs, &[(&a, checks(&[url]))]);
        assert!(
            r.is_ok() && salida.is_empty() && gh.is_empty(),
            "{malo:?}: {r:?} {salida} {gh}"
        );
    }
    let cien: Vec<String> = (1..=100)
        .map(|i| pr(i, &a, "main", "hotfix/task-001-a"))
        .collect();
    let (salida, gh, r) = enrutar("555", &lista(&cien), &[(&a, checks(&[url]))]);
    assert!(
        r.is_ok() && salida.is_empty() && gh.lines().count() == 1,
        "{r:?} {salida} {gh}"
    );
    for rama in ["hotfix/a b", "hotfix/$(touch pwned)"] {
        let prs = lista(&[pr(1, &a, "main", rama)]);
        let (salida, _, r) = enrutar("555", &prs, &[(&a, checks(&[url]))]);
        assert!(r.is_ok() && salida.is_empty(), "{rama}: {r:?} {salida}");
    }

    // H1 de la ronda 1: un PR de fork a `main` con el mismo SHA, primero en
    // la lista, no elige la rama ni el numero: enruta el interno.
    let prs = lista(&[
        pr_de(9, &a, "main", "hotfix/task-001-del-fork", "atacante/r"),
        pr(8, &a, "main", "hotfix/task-050-legitima"),
    ]);
    let (salida, _, r) = enrutar("555", &prs, &[(&a, checks(&[url]))]);
    assert!(r.is_ok(), "{r:?}");
    assert_eq!(
        valor(&salida, "rama"),
        "hotfix/task-050-legitima",
        "{salida}"
    );
    assert_eq!(valor(&salida, "pr"), "8", "{salida}");
    // Solo PR de fork (o con `head.repo` nulo): no enruta, ni lee checks.
    for repo in ["atacante/r", "null"] {
        let prs = lista(&[pr_de(9, &a, "main", "hotfix/task-001-x", repo)]);
        let (salida, gh, r) = enrutar("555", &prs, &[(&a, checks(&[url]))]);
        assert!(
            r.is_ok() && salida.is_empty() && gh.lines().count() == 1,
            "{repo}: {r:?} {salida} {gh}"
        );
    }
    // Dos PR internos a `main` con el mismo head: no se elige uno.
    let prs = lista(&[
        pr(8, &a, "main", "hotfix/task-050-uno"),
        pr(7, &a, "main", "hotfix/task-051-otro"),
    ]);
    let (salida, _, r) = enrutar("555", &prs, &[(&a, checks(&[url]))]);
    assert!(r.is_ok() && salida.is_empty(), "{r:?} {salida}");
}

/// N1 (TASK-255): el `run:` real de «Una sola base», con `bash` y `jq` (sin
/// `jq` el test falla, no se salta), da el motivo de cada caso y no falla.
#[test]
fn base_unica_del_llamador_de_carril_da_el_motivo() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static N: AtomicUsize = AtomicUsize::new(0);
    let script = run_del_paso(
        &llamador_de_carril_de_la_guia(),
        "base-unica",
        "Una sola base",
    );
    let motivo = |prs: &str, head_repo: &str| -> String {
        let salida = std::env::temp_dir().join(format!(
            "tc2-xtask-base-unica-{}-{}.txt",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::write(&salida, "").unwrap_or_else(|e| panic!("{}: {e}", salida.display()));
        let r = bash(
            &script,
            &[
                ("PRS", prs),
                ("HEAD_REPO", head_repo),
                ("REPO", "o/r"),
                ("GITHUB_OUTPUT", &salida.to_string_lossy()),
            ],
        );
        let escrito = std::fs::read_to_string(&salida).unwrap_or_default();
        let _ = std::fs::remove_file(&salida);
        assert!(
            r.is_ok(),
            "base-unica no debe fallar (hace falta jq): {r:?}"
        );
        let Some(valor) = escrito.trim_end().strip_prefix("motivo=") else {
            panic!("sin motivo= en GITHUB_OUTPUT: {escrito:?}");
        };
        valor.to_owned()
    };
    let pr = |n: u32, base: &str| format!(r#"{{"number":{n},"base":{{"ref":"{base}"}}}}"#);
    assert_eq!(motivo("[]", "otro/r"), "fork");
    assert_eq!(motivo("[]", "o/r"), "sin-pr");
    assert_eq!(motivo(&format!("[{}]", pr(1, "develop")), "o/r"), "");
    assert_eq!(
        motivo(
            &format!("[{},{}]", pr(1, "develop"), pr(2, "develop")),
            "o/r"
        ),
        ""
    );
    assert_eq!(
        motivo(&format!("[{},{}]", pr(1, "develop"), pr(2, "main")), "o/r"),
        "varias-bases"
    );
}

/// El llamador de `docs/ci/carril.md` pasa el perfil `LLAMADOR_CARRIL`.
#[test]
fn llamador_de_carril_de_la_guia_pasa_el_perfil() {
    let llamador = llamador_de_carril_de_la_guia();
    assert_eq!(lint_llamador_carril(&llamador), Vec::<String>::new());
    // Es de la clase privilegio: ni el perfil de verificacion lo admite.
    assert!(
        lint_github(&llamador)
            .iter()
            .any(|e| e.contains("evento no admitido: workflow_run"))
    );
    // Una sola base y rama solo por `with:`: lo que dice la guia.
    assert!(llamador.contains("needs: base-unica"), "{llamador}");
    assert!(llamador.contains("      rama: ${{ github.event.workflow_run.head_branch }}\n"));
}

/// El perfil `LLAMADOR_CARRIL` rechaza secretos, escritura fuera de `checks`,
/// el checkout del head, `head_branch` en `run:` y otro evento.
#[test]
fn llamador_de_carril_rechaza_lo_que_no_es_suyo() {
    let llamador = llamador_de_carril_de_la_guia();
    let casos = [
        (
            llamador.replace(
                "    uses: charliebk",
                "    secrets: inherit\n    uses: charliebk",
            ),
            "secrets: inherit",
        ),
        (
            llamador.replace("contents: read,", "contents: write,"),
            "escritura fuera de checks: contents",
        ),
        (
            llamador.replace(
                "      - name: Una sola base\n",
                "      - uses: actions/checkout@0000000000000000000000000000000000000000\n        with:\n          ref: ${{ github.event.workflow_run.head_sha }}\n          persist-credentials: false\n      - name: Una sola base\n",
            ),
            "checkout del head del PR",
        ),
        // T2d: `head_branch` en `run:` lo rechaza la regla global
        // DATOS_DEL_EVENTO (todos los perfiles), no el perfil del llamador.
        (
            llamador.replace(
                "echo \"motivo=$motivo\"",
                "echo \"${{ github.event.workflow_run.head_branch }}\"",
            ),
            "github.event. en run",
        ),
        // `HEAD_REPO` interpolado en el `run:` en vez de por `env:`.
        (
            llamador.replace(
                "[ \"$HEAD_REPO\" != \"$REPO\" ]",
                "[ \"${{ github.event.workflow_run.head_repository.full_name }}\" != \"$REPO\" ]",
            ),
            "github.event. en run",
        ),
        (
            llamador.replace("workflow_run:", "pull_request_target:"),
            "evento no admitido: pull_request_target",
        ),
    ];
    for (malo, esperado) in &casos {
        assert_ne!(malo, &llamador, "{esperado}");
        let errores = lint_llamador_carril(malo);
        assert!(
            errores.iter().any(|e| e.contains(esperado)),
            "{esperado}: {errores:?}"
        );
    }
}
// --- Check carril (TASK-180a) -----------------------------------------------

/// `carril.yml` pasa el lint con su perfil: dos jobs; `calcular` sin
/// escritura ni secretos, saca la base y tc2 (nunca el head) y corre `tc2
/// carril`; `publicar` escribe solo `checks`, sin checkout, y publica el
/// check-run `carril`. Sacar el head o hacer checkout en `publicar` lo pone
/// rojo.
#[test]
fn el_workflow_del_carril_pasa_el_lint() {
    let texto = leer(".github/workflows/carril.yml");
    let raiz = yaml(&texto);
    let jobs = raiz.get("jobs").map(Nodo::claves).unwrap_or_default();
    assert_eq!(jobs, ["calcular", "publicar"]);
    assert_eq!(lint_carril(&texto), Vec::<String>::new());
    let job = |n: &str| raiz.get("jobs").and_then(|j| j.get(n));
    let permisos = |n: &str| {
        job(n)
            .and_then(|j| j.get("permissions"))
            .map(Nodo::claves)
            .unwrap_or_default()
    };
    // TASK-237: `calcular` lee los checks del head y las reviews del PR.
    assert_eq!(
        permisos("calcular"),
        ["contents", "actions", "checks", "pull-requests"]
    );
    assert_eq!(permisos("publicar"), ["checks"]);
    // TASK-255: con `motivo-rojo` no se calcula (ni compila tc2 ni trae el
    // head); `publicar` da el rojo.
    assert_eq!(
        job("calcular")
            .and_then(|j| j.get("if"))
            .and_then(Nodo::texto),
        Some("inputs.motivo-rojo == ''")
    );
    assert!(texto.contains("tc2 carril --json"), "no corre tc2 carril");
    assert!(
        texto.contains("-f name=carril"),
        "no publica el check carril"
    );
    let malos = [
        (
            texto.replace("ref: ${{ inputs.base }}", "ref: ${{ inputs.head-sha }}"),
            "checkout del head",
        ),
        (
            texto.replace(
                "    permissions:
      checks: write
    steps:
",
                "    permissions:
      checks: write
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
        with:
          persist-credentials: false
          ref: develop
",
            ),
            "checkout en clase privilegio",
        ),
        (
            texto.replace(
                "-f \"output[summary]=${RESUMEN:-sin resumen}\"",
                "-f \"output[summary]=${{ needs.calcular.outputs.resumen }}\"",
            ),
            "needs. en run",
        ),
        (
            texto.replace(
                "-f \"output[title]=$TITULO\"",
                "-f \"output[title]=${{ steps.x.outputs.titulo }}\"",
            ),
            "steps. en run",
        ),
    ];
    for (malo, error) in &malos {
        assert_ne!(malo, &texto, "{error}");
        let errores = lint_carril(malo);
        assert!(
            errores.iter().any(|e| e.contains(error)),
            "{error}: {errores:?}"
        );
    }
}

/// C2 de TASK-237 (T2.1): `pull-requests: read` solo en los perfiles del
/// carril. `carril.yml` y su llamador lo llevan y pasan; inyectado en
/// `verificacion.yml`, `revision-ia.yml` o el llamador de `revision-ia`, es
/// `lectura no admitida`. Y `publicar` de `carril.yml` solo escribe `checks`.
#[test]
fn pull_requests_read_solo_en_los_perfiles_del_carril() {
    let carril = leer(".github/workflows/carril.yml");
    assert!(carril.contains("      pull-requests: read\n"), "{carril}");
    assert_eq!(lint_carril(&carril), Vec::<String>::new());
    let llamador = llamador_de_carril_de_la_guia();
    assert!(llamador.contains("pull-requests: read"), "{llamador}");
    assert_eq!(lint_llamador_carril(&llamador), Vec::<String>::new());
    let con_lectura = |texto: &str, ancla: &str| {
        assert!(texto.contains(ancla), "sin {ancla:?}");
        texto.replacen(ancla, &format!("{ancla}      pull-requests: read\n"), 1)
    };
    let ancla = "    permissions:\n      contents: read\n";
    let casos: [(&str, Vec<String>); 3] = [
        (
            "verificacion",
            lint_github(&con_lectura(
                &leer(".github/workflows/verificacion.yml"),
                ancla,
            )),
        ),
        (
            "revision-ia",
            lint_revision(&con_lectura(
                &leer(".github/workflows/revision-ia.yml"),
                ancla,
            )),
        ),
        (
            "llamador de revision-ia",
            lint_llamador_revision(&con_lectura(
                &bloque_de_la_guia(include_str!("../../docs/ci/revision-ia.md"), "revision-ia"),
                ancla,
            )),
        ),
    ];
    for (nombre, errores) in &casos {
        assert!(
            errores
                .iter()
                .any(|e| e.contains("lectura no admitida: pull-requests")),
            "{nombre}: {errores:?}"
        );
    }
    for alcance in ["pull-requests", "contents"] {
        let malo = carril.replacen(
            "      checks: write\n",
            &format!("      checks: write\n      {alcance}: write\n"),
            1,
        );
        assert_ne!(malo, carril);
        let errores = lint_carril(&malo);
        assert!(
            errores
                .iter()
                .any(|e| e.contains(&format!("escritura fuera de checks: {alcance}"))),
            "{alcance}: {errores:?}"
        );
    }
}

/// C2 de TASK-237 (T2.2): `workflow_run` por disparador. El llamador de
/// `carril` cuelga de `verificacion` y `revision-ia`; el de `revision-ia`, solo
/// de `verificacion` (no de si mismo); otro nombre se rechaza en los dos, y
/// `carril.yml` sigue sin admitir `workflow_run`.
#[test]
fn workflow_run_solo_de_los_disparadores_del_perfil() {
    let llamador = llamador_de_carril_de_la_guia();
    let lista = "workflows: [verificacion, revision-ia]";
    assert!(llamador.contains(lista), "{llamador}");
    let revision = bloque_de_la_guia(include_str!("../../docs/ci/revision-ia.md"), "revision-ia");
    assert!(revision.contains("workflows: [verificacion]"), "{revision}");
    let error = |errores: &[String], e: &str| errores.iter().any(|x| x.contains(e));
    let malos = [
        (
            lint_llamador_revision(&revision.replace(
                "workflows: [verificacion]",
                "workflows: [verificacion, revision-ia]",
            )),
            "disparador no admitido: revision-ia",
        ),
        (
            lint_llamador_revision(&revision.replace(
                "workflows: [verificacion]",
                "workflows: [verificacion, otro]",
            )),
            "disparador no admitido: otro",
        ),
        (
            lint_llamador_carril(&llamador.replace(lista, "workflows: [verificacion, otro]")),
            "disparador no admitido: otro",
        ),
        (
            lint_carril(&leer(".github/workflows/carril.yml").replacen(
                "on:\n  workflow_call:\n",
                "on:\n  workflow_run:\n    workflows: [verificacion]\n  workflow_call:\n",
                1,
            )),
            "evento no admitido: workflow_run",
        ),
    ];
    for (errores, esperado) in &malos {
        assert!(error(errores, esperado), "{esperado}: {errores:?}");
    }
}

/// TASK-236: los runs de `carril` del mismo head se encolan sin cancelar el
/// que corre (su `publicar` corre siempre y publicaria despues del nuevo), y
/// el token solo esta donde no corre tc2. Vacio si se cumple.
fn forma_del_carril(texto: &str) -> Vec<String> {
    let raiz = yaml(texto);
    let mut errores = Vec::new();
    let concurrencia = raiz.get("concurrency");
    let grupo = concurrencia
        .and_then(|c| c.get("group"))
        .and_then(Nodo::texto)
        .unwrap_or_default();
    if !(grupo.contains("inputs.head-sha") && grupo.contains("github.repository")) {
        errores.push(format!("grupo sin head-sha o repo: {grupo:?}"));
    }
    for malo in ["github.ref", "github.run_id", "github.workflow"] {
        if grupo.contains(malo) {
            errores.push(format!("grupo con {malo}"));
        }
    }
    if concurrencia
        .and_then(|c| c.get("cancel-in-progress"))
        .and_then(Nodo::texto)
        != Some("false")
    {
        errores.push("cancel-in-progress distinto de false".to_owned());
    }
    let Some(Nodo::Lista(pasos)) = raiz
        .get("jobs")
        .and_then(|j| j.get("calcular"))
        .and_then(|j| j.get("steps"))
    else {
        return vec!["calcular sin pasos".to_owned()];
    };
    let mut con_token = Vec::new();
    for paso in pasos {
        let nombre = paso.get("name").and_then(Nodo::texto).unwrap_or("-");
        let run = paso.get("run").and_then(Nodo::texto).unwrap_or("");
        let env = paso.get("env").map(Nodo::claves).unwrap_or_default();
        let token = env.iter().any(|k| *k == "GH_TOKEN" || *k == "TOKEN");
        if run.contains("tc2 carril") && token {
            errores.push(format!("token en un paso con tc2 carril: {nombre}"));
        }
        // M1 de TASK-236, cerrado en TASK-237: un paso que corre tc2 no
        // lleva el token en ningun valor de `env:`, se llame como se llame.
        let mut valores = Vec::new();
        if let Some(e) = paso.get("env") {
            e.escalares("env", &mut valores);
        }
        let token_en_valor = valores.iter().any(|(_, v)| {
            let n = normalizar(v);
            n.contains("github.token") || usa_secretos(&n)
        });
        if run.contains("tc2 carril") && token_en_valor {
            errores.push(format!("token en el env de un paso con tc2: {nombre}"));
        }
        if env.contains(&"GH_TOKEN") && nombre != "Version de tc2" {
            con_token.push(nombre);
            if run.contains("tc2 ") {
                errores.push(format!("tc2 en un paso con GH_TOKEN: {nombre}"));
            }
        }
    }
    if con_token != ["Datos de la plataforma"] {
        errores.push(format!("pasos con GH_TOKEN: {con_token:?}"));
    }
    errores
}

#[test]
fn el_carril_se_encola_por_head_y_el_token_no_llega_a_tc2() {
    let texto = leer(".github/workflows/carril.yml");
    assert_eq!(forma_del_carril(&texto), Vec::<String>::new());
    let grupo = "group: carril-${{ github.repository }}-${{ inputs.head-sha }}";
    let tc2_con_token = "          BASE: ${{ inputs.base }}
          RAMA: ${{ inputs.rama }}
          HEAD_SHA: ${{ inputs.head-sha }}
        run: |
          set -eu
          salida=\"$RUNNER_TEMP/carril\"
          id=";
    let malos = [
        (texto.replace(grupo, "group: carril"), "grupo sin head-sha"),
        (
            texto.replace(grupo, &format!("{grupo}-${{{{ github.ref }}}}")),
            "grupo con github.ref",
        ),
        (
            texto.replace(grupo, &format!("{grupo}-${{{{ github.run_id }}}}")),
            "grupo con github.run_id",
        ),
        (
            texto.replace("cancel-in-progress: false", "cancel-in-progress: true"),
            "cancel-in-progress",
        ),
        (
            texto.replace(
                tc2_con_token,
                &format!("          GH_TOKEN: ${{{{ github.token }}}}\n{tc2_con_token}"),
            ),
            "token en un paso con tc2 carril: Carril efectivo",
        ),
        (
            texto.replace(
                "jq -s . \"$salida/commits.json\"",
                "tc2 carril --json; jq -s . \"$salida/commits.json\"",
            ),
            "tc2 en un paso con GH_TOKEN: Datos de la plataforma",
        ),
        // M1 de TASK-236, cerrado en TASK-237: el token con otro nombre de
        // variable en un paso que corre tc2.
        (
            texto.replace(
                tc2_con_token,
                &format!("          TC2_TOKEN_AGENTE: ${{{{ github.token }}}}\n{tc2_con_token}"),
            ),
            "token en el env de un paso con tc2: Carril efectivo",
        ),
        (
            texto.replace(
                tc2_con_token,
                &format!("          OTRO: ${{{{ secrets.X }}}}\n{tc2_con_token}"),
            ),
            "token en el env de un paso con tc2: Carril efectivo",
        ),
    ];
    for (malo, error) in &malos {
        assert_ne!(malo, &texto, "{error}");
        let errores = forma_del_carril(malo);
        assert!(
            errores.iter().any(|e| e.contains(error)),
            "{error}: {errores:?}"
        );
    }
}

/// Lo que deja una corrida de los tres pasos de `calcular` de `carril.yml`.
struct Corrida {
    /// Lo escrito en `GITHUB_OUTPUT` (vacio si un paso cayo antes).
    salida: String,
    /// Los argumentos de cada llamada a `tc2`, una por linea.
    llamadas: String,
    /// Los argumentos de cada llamada a `gh`, una por linea.
    gh: String,
    /// El primer paso que cayo, con su error.
    caida: Option<String>,
}

/// El check carril falla cerrado (IMP-1 de la ronda 1 de TASK-180a): con
/// `git`, `tc2` y `gh` de pega, los pasos «Puertas sin firma», «Firma del
/// approve» y «Carril efectivo» dan `success` solo con `tc2` en `ok` y
/// `puertas` igual a `ok` (TASK-236); «Publicar» publica `success` solo si
/// `calcular` acabo bien y dio `success`, y `publicar` corre siempre
/// (`if: always()`), tambien si `calcular` cae. Una tarea de la rama que no
/// se lee da rojo (MEN-2). Los JSON imitan los de `tc2 carril` que prueban
/// `puertas_cumplidas_dan_verde` y
/// `firma_sin_leer_de_otro_commit_o_ilegible_da_rojo`
/// (`crates/tc2/tests/carril.rs`); xtask no depende de tc2.
#[test]
#[allow(clippy::too_many_lines)] // una tabla de casos del mismo arnes
fn el_check_carril_falla_cerrado() {
    let texto = leer(".github/workflows/carril.yml");
    let raiz = yaml(&texto);
    let publicar_job = raiz.get("jobs").and_then(|j| j.get("publicar"));
    assert_eq!(
        publicar_job.and_then(|j| j.get("if")).and_then(Nodo::texto),
        Some("always()")
    );
    let dir = std::env::temp_dir().join(format!("xtask-carril-{}", std::process::id()));
    let dir_s = dir.to_string_lossy().replace('\\', "/");
    let pasos = [
        "Puertas sin firma",
        "Datos de la plataforma",
        "Carril efectivo",
    ]
    .map(|p| (p, run_del_paso(&texto, "calcular", p)));
    let s1 = "1".repeat(40);
    let s2 = "2".repeat(40);
    let head = "c".repeat(40);
    // `tc2` de pega: apunta sus argumentos y da la respuesta `n` de la lista;
    // con `--firma F`, `F` tiene que existir desde `base/` y traer `s1`; con
    // `--revision F`, traer un check `revision-ia`; con `--reviews F`, una
    // review `APPROVED`, y `--head` tiene que ser el head (TASK-237).
    // `gh` de pega: apunta lo que pide y responde con la forma de
    // `commit_api`, `check_run` y `review_api` de
    // `crates/tc2/tests/carril.rs` (si cambian, cambian los dos); con
    // `cae`, falla (la API caida).
    let calcular_con = |respuestas: &[(&str, u8)],
                        rama: &str,
                        pr: &str,
                        cae: &str,
                        head_sha: &str|
     -> Corrida {
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("base")).unwrap_or_else(|e| panic!("{e}"));
        let salida = format!("{dir_s}/salida.txt");
        let casos: String = respuestas
            .iter()
            .enumerate()
            .map(|(i, (json, codigo))| {
                format!("{}) printf '%s' '{json}'; return {codigo} ;;\n", i + 1)
            })
            .collect();
        let pega = "cd '@DIR@'
git() { :; }
tc2() {
  printf '%s\\n' \"$*\" >> '@DIR@/llamadas.txt'
  f=; r=; v=; h=; ant=
  for a in \"$@\"; do
    case \"$ant\" in --firma) f=$a ;; --revision) r=$a ;; --reviews) v=$a ;; --head) h=$a ;; esac
    ant=$a
  done
  if [ -n \"$f\" ] && { [ ! -f \"$f\" ] || ! grep -q '@S1@' \"$f\"; }; then return 97; fi
  if [ -n \"$r\" ] && { [ ! -f \"$r\" ] || ! grep -q 'revision-ia' \"$r\"; }; then return 97; fi
  if [ -n \"$v\" ] && { [ ! -f \"$v\" ] || ! grep -q 'APPROVED' \"$v\" || [ \"$h\" != '@HEAD@' ]; }; then return 97; fi
  case $(( $(wc -l < '@DIR@/llamadas.txt') )) in
@CASOS@  *) return 98 ;;
  esac
}
gh() {
  printf '%s\\n' \"$*\" >> '@DIR@/gh.txt'
  if [ -n \"${GH_CAE:-}\" ]; then return 1; fi
  case \"$4\" in
    */check-runs) printf '{\"total_count\":1,\"check_runs\":[{\"id\":10,\"name\":\"revision-ia\",\"status\":\"completed\",\"conclusion\":\"success\",\"head_sha\":\"@HEAD@\",\"app\":{\"id\":5846307}}]}\\n' ;;
    */reviews) printf '[{\"id\":1,\"user\":{\"login\":\"beto\",\"id\":1002,\"type\":\"User\"},\"state\":\"APPROVED\",\"commit_id\":\"@HEAD@\"}]\\n' ;;
    *) printf '{\"sha\":\"%s\",\"commit\":{\"verification\":{\"verified\":true,\"reason\":\"valid\"}},\"committer\":{\"login\":\"ana\",\"id\":1001,\"type\":\"User\"}}\\n' \"${4##*/}\" ;;
  esac
}
"
        .replace("@DIR@", &dir_s)
        .replace("@S1@", &s1)
        .replace("@HEAD@", &head)
        .replace("@CASOS@", &casos);
        // El jq.exe de Windows escribe CRLF salvo con `-b`; en el runner, LF.
        let pega = if cfg!(windows) {
            format!("jq() {{ command jq -b \"$@\"; }}\n{pega}")
        } else {
            pega
        };
        let mut caida = None;
        for (nombre, run) in &pasos {
            let r = bash(
                &format!("{pega}{run}"),
                &[
                    ("RUNNER_TEMP", dir_s.as_str()),
                    ("GITHUB_OUTPUT", salida.as_str()),
                    ("HEAD_SHA", head_sha),
                    ("BASE", "develop"),
                    ("RAMA", rama),
                    ("REPO", "o/r"),
                    ("PR", pr),
                    ("GH_CAE", cae),
                    ("GH_TOKEN", "x"),
                ],
            );
            if let Err(e) = r {
                caida = Some(format!("{nombre}: {e}"));
                break;
            }
        }
        let leer_de = |n: &str| std::fs::read_to_string(dir.join(n)).unwrap_or_default();
        Corrida {
            salida: leer_de("salida.txt"),
            llamadas: leer_de("llamadas.txt"),
            gh: leer_de("gh.txt"),
            caida,
        }
    };
    let calcular =
        |respuestas: &[(&str, u8)], rama: &str| calcular_con(respuestas, rama, "7", "", &head);
    let ok = r#"{"comando":"carril","resultado":"ok","claves":{"carril":"fix","minimo":"fix","declarado":"ninguno","avisos":[],"puertas":"ok"}}"#;
    let sin_tarea = r#"{"comando":"carril","resultado":"ok","claves":{"carril":"fix","minimo":"fix","declarado":"ninguno","avisos":["tarea-no-leida:no-existe"],"puertas":"ok"}}"#;
    let rechazada = r#"{"comando":"carril","resultado":"rechazada","claves":{"motivo":"formato"},"diagnostico":"no vale"}"#;
    let puerta = |faltas: &[&str], aprobaciones: &[&str]| -> String {
        let lista = |v: &[&str]| {
            v.iter()
                .map(|x| format!("\"{x}\""))
                .collect::<Vec<_>>()
                .join(",")
        };
        let aprob = if aprobaciones.is_empty() {
            String::new()
        } else {
            format!(",\"aprobaciones\":[{}]", lista(aprobaciones))
        };
        format!(
            r#"{{"comando":"carril","resultado":"rechazada","claves":{{"carril":"funcionalidad","minimo":"funcionalidad","declarado":"funcionalidad","avisos":[],"motivo":"puerta","puertas":[{}]{aprob}}},"diagnostico":"faltan puertas"}}"#,
            lista(faltas)
        )
    };
    let exito = |c: &Corrida| c.caida.is_none() && c.salida.contains("conclusion=success\n");
    let rojo = |c: &Corrida| c.caida.is_none() && c.salida.contains("conclusion=failure\n");

    let c = calcular(&[(ok, 0)], "fix/task-001-x");
    assert!(
        exito(&c)
            && c.salida.contains("titulo=carril: fix\n")
            && c.salida.contains("resumen<<FIN_")
            && c.salida.contains(" puertas=ok ")
            && !c.salida.contains("FIN_CARRIL"),
        "delimitador aleatorio y puertas=ok: {}",
        c.salida
    );
    assert!(
        c.llamadas
            .contains("--base develop --rama fix/task-001-x --tarea TASK-001")
            && c.llamadas.lines().count() == 1
            && c.gh.is_empty(),
        "{} / {}",
        c.llamadas,
        c.gh
    );
    // Verde solo con `puertas` igual a `ok`.
    for json in [
        ok.replace(r#""puertas":"ok""#, r#""puertas":"sin-evaluar""#),
        ok.replace(r#","puertas":"ok""#, ""),
        ok.replace(r#""puertas":"ok""#, r#""puertas":"otra-cosa""#),
    ] {
        assert_ne!(json, ok);
        let c = calcular(&[(&json, 0)], "fix/task-001-x");
        assert!(rojo(&c), "{json}: {}", c.salida);
    }
    let c = calcular(&[(sin_tarea, 0)], "otra-rama");
    assert!(
        exito(&c),
        "sin tarea en la rama, el aviso no cuenta: {}",
        c.salida
    );
    let c = calcular(&[(sin_tarea, 0)], "fix/task-999-x");
    assert!(
        rojo(&c) && c.salida.contains("titulo=carril: sin la tarea TASK-999\n"),
        "tarea de la rama sin leer: {}",
        c.salida
    );
    // TASK-238: las ramas chore (y las de subtarea con letra) tambien son de
    // tarea; con `ok` no se ve, porque da `success` aunque el regex no case.
    // La lista va a mano (xtask no depende de tc2); la ata a `TIPOS` el lint
    // de `crates/tc2/tests/carril.rs`.
    for (rama, id) in [
        ("chore/task-999-x", "--tarea TASK-999\n"),
        ("chore/task-999a-x", "--tarea TASK-999a\n"),
    ] {
        let c = calcular(&[(sin_tarea, 0)], rama);
        assert!(
            rojo(&c) && c.llamadas.ends_with(id),
            "tarea de la rama {rama} sin leer: {} / {}",
            c.salida,
            c.llamadas
        );
    }
    let c = calcular(&[(rechazada, 3)], "fix/task-001-x");
    assert!(
        rojo(&c) && c.salida.contains("formato: no vale"),
        "{}",
        c.salida
    );
    let c = calcular(&[("", 101)], "fix/task-001-x");
    assert!(rojo(&c), "{}", c.salida);

    // Sin approve: rojo con el motivo literal y sin pedir la firma.
    let c = calcular(
        &[(&puerta(&["falta:sin-aprobacion"], &[]), 3)],
        "fix/task-001-x",
    );
    assert!(
        rojo(&c)
            && c.salida
                .contains("titulo=carril: puertas (falta:sin-aprobacion)\n")
            && c.salida.contains("docs/ci/carril.md")
            && c.gh.is_empty(),
        "{} / {}",
        c.salida,
        c.gh
    );
    // Con approve: se pide su firma y la segunda pasada la lleva por ruta
    // absoluta (tc2 corre en `base/`).
    let firma_sin_leer = puerta(&["falta:firma-sin-leer"], &[&s1]);
    let c = calcular(&[(&firma_sin_leer, 3), (ok, 0)], "fix/task-001-x");
    let segunda = c.llamadas.lines().nth(1).unwrap_or_default();
    assert!(
        exito(&c)
            && c.gh == format!("api --method GET repos/o/r/commits/{s1}\n")
            && segunda.contains(&format!("--firma {dir_s}/carril/firmas.json")),
        "{c:?}",
        c = (&c.salida, &c.llamadas, &c.gh, &c.caida)
    );
    let c = calcular(
        &[
            (&puerta(&["falta:firma-sin-leer"], &[&s1, &s2]), 3),
            (ok, 0),
        ],
        "fix/task-001-x",
    );
    let firmas = std::fs::read_to_string(dir.join("carril/firmas.json")).unwrap_or_default();
    assert!(
        exito(&c)
            && c.gh.lines().count() == 2
            && c.gh.contains(&s2)
            && firmas.trim_start().starts_with('[')
            && firmas.matches("\"sha\"").count() == 2,
        "{} / {firmas} / {:?}",
        c.gh,
        c.caida
    );
    // Un SHA que no es de 40 hex tira el paso sin pedir nada (ni ejecutarlo).
    let mayusculas = "A".repeat(40);
    for malo in ["abc;touch pwned", &s1[1..], mayusculas.as_str()] {
        let c = calcular(
            &[(&puerta(&["falta:firma-sin-leer"], &[malo]), 3), (ok, 0)],
            "fix/task-001-x",
        );
        assert!(
            c.caida
                .as_deref()
                .is_some_and(|e| e.starts_with("Puertas sin firma"))
                && c.gh.is_empty()
                && !dir.join("pwned").exists()
                && !dir.join("base/pwned").exists(),
            "{malo}: {:?} / {}",
            c.caida,
            c.gh
        );
    }
    // La segunda pasada decide, y no hay tercera.
    for segunda in [
        firma_sin_leer.clone(),
        puerta(&["falta:firma-no-vale"], &[]),
    ] {
        let c = calcular(
            &[(&firma_sin_leer, 3), (&segunda, 3), (ok, 0)],
            "fix/task-001-x",
        );
        assert!(
            rojo(&c) && c.llamadas.lines().count() == 2,
            "{} / {}",
            c.salida,
            c.llamadas
        );
    }
    // TASK-237: con `pide`, «Datos de la plataforma» lee lo pedido y la
    // segunda pasada lo lleva por ruta absoluta (una sola segunda pasada).
    let pide = |faltas: &[&str], aprobaciones: &[&str], pide: &[&str]| -> String {
        let lista = pide
            .iter()
            .map(|x| format!("\"{x}\""))
            .collect::<Vec<_>>()
            .join(",");
        puerta(faltas, aprobaciones).replace(
            r#""motivo":"puerta""#,
            &format!(r#""motivo":"puerta","pide":[{lista}]"#),
        )
    };
    let con_revision = ok.replace(
        r#""puertas":"ok""#,
        r#""puertas":"ok","revision":"10","revisor":"5846307""#,
    );
    let c = calcular(
        &[
            (
                &pide(&["falta:revision-ia-sin-leer"], &[], &["revision"]),
                3,
            ),
            (&con_revision, 0),
        ],
        "hotfix/task-001-x",
    );
    let segunda = c.llamadas.lines().nth(1).unwrap_or_default();
    assert!(
        exito(&c)
            && c.gh
                == format!(
                    "api --method GET repos/o/r/commits/{head}/check-runs -f check_name=revision-ia -f filter=all -f per_page=100\n"
                )
            && segunda.contains(&format!("--revision {dir_s}/carril/revision.json"))
            && !segunda.contains("--reviews")
            && c.salida.contains("revision=10\nrevisor=5846307\n"),
        "{c:?}",
        c = (&c.salida, &c.llamadas, &c.gh, &c.caida)
    );
    // Firma, revision y reviews a la vez: los tres ficheros en la misma
    // segunda pasada, y las reviews con el head.
    let c = calcular(
        &[
            (
                &pide(
                    &[
                        "falta:revision-ia-sin-leer",
                        "falta:d6a-sin-leer",
                        "falta:firma-sin-leer",
                    ],
                    &[&s1],
                    &["revision", "reviews"],
                ),
                3,
            ),
            (ok, 0),
        ],
        "hotfix/task-001-x",
    );
    let segunda = c.llamadas.lines().nth(1).unwrap_or_default();
    assert!(
        exito(&c)
            && c.gh
                .contains("api --method GET repos/o/r/pulls/7/reviews -f per_page=100\n")
            && c.gh.lines().count() == 3
            && segunda.contains(&format!("--firma {dir_s}/carril/firmas.json"))
            && segunda.contains(&format!("--revision {dir_s}/carril/revision.json"))
            && segunda.contains(&format!(
                "--reviews {dir_s}/carril/reviews.json --head {head}"
            ))
            && c.llamadas.lines().count() == 2,
        "{c:?}",
        c = (&c.salida, &c.llamadas, &c.gh, &c.caida)
    );
    // TD.2: un `pr` que no son digitos tira el paso sin llamar a `gh`; sin
    // `pr` (un llamador viejo) no se leen las reviews y D6a sigue sin leer:
    // rojo, nunca verde.
    let d6a_sin_leer = pide(&["falta:d6a-sin-leer"], &[], &["reviews"]);
    for malo in ["01a", "1;touch pwned", "0"] {
        let c = calcular_con(
            &[(&d6a_sin_leer, 3), (ok, 0)],
            "fix/task-001-x",
            malo,
            "",
            &head,
        );
        assert!(
            c.caida
                .as_deref()
                .is_some_and(|e| e.starts_with("Datos de la plataforma"))
                && c.gh.is_empty()
                && !dir.join("pwned").exists()
                && !dir.join("base/pwned").exists(),
            "{malo}: {:?} / {}",
            c.caida,
            c.gh
        );
    }
    let c = calcular_con(
        &[(&d6a_sin_leer, 3), (ok, 0)],
        "fix/task-001-x",
        "",
        "",
        &head,
    );
    assert!(
        rojo(&c)
            && c.gh.is_empty()
            && c.llamadas.lines().count() == 1
            && c.salida
                .contains("titulo=carril: puertas (falta:d6a-sin-leer)\n"),
        "{c:?}",
        c = (&c.salida, &c.llamadas, &c.gh, &c.caida)
    );
    // Un dato pedido fuera de la lista cerrada tira el primer paso.
    let c = calcular(
        &[(&pide(&["falta:x"], &[], &["otra;cosa"]), 3), (ok, 0)],
        "fix/task-001-x",
    );
    assert!(
        c.caida
            .as_deref()
            .is_some_and(|e| e.starts_with("Puertas sin firma"))
            && c.gh.is_empty(),
        "{:?}",
        c.caida
    );
    // C3.2: con la API caida (o cualquier motivo) un hotfix sin
    // `revision.json` nunca da verde: el paso cae y `publicar` da rojo.
    let c = calcular_con(
        &[
            (
                &pide(&["falta:revision-ia-sin-leer"], &[], &["revision"]),
                3,
            ),
            (ok, 0),
        ],
        "hotfix/task-001-x",
        "7",
        "1",
        &head,
    );
    assert!(
        c.caida
            .as_deref()
            .is_some_and(|e| e.starts_with("Datos de la plataforma"))
            && !c.salida.contains("conclusion=success")
            && c.llamadas.lines().count() == 1,
        "{c:?}",
        c = (&c.salida, &c.llamadas, &c.gh, &c.caida)
    );
    // H2 de la ronda 1: un head que no es de 40 hex en minusculas tira
    // «Datos de la plataforma» antes de pedir los check-runs.
    let mayusculas = "C".repeat(40);
    for malo in ["abc123", mayusculas.as_str(), "x/../../pulls"] {
        let c = calcular_con(
            &[
                (
                    &pide(&["falta:revision-ia-sin-leer"], &[], &["revision"]),
                    3,
                ),
                (ok, 0),
            ],
            "hotfix/task-001-x",
            "7",
            "",
            malo,
        );
        assert!(
            c.caida
                .as_deref()
                .is_some_and(|e| e.starts_with("Datos de la plataforma"))
                && c.gh.is_empty(),
            "{malo}: {:?} / {}",
            c.caida,
            c.gh
        );
    }
    // `revision` o `revisor` que no son digitos tiran «Carril efectivo».
    let malo = ok.replace(
        r#""puertas":"ok""#,
        r#""puertas":"ok","revision":"1;x","revisor":"5846307""#,
    );
    let c = calcular(&[(&malo, 0)], "fix/task-001-x");
    assert!(
        c.caida
            .as_deref()
            .is_some_and(|e| e.starts_with("Carril efectivo")),
        "{:?}",
        c.caida
    );

    let publicar = run_del_paso(&texto, "publicar", "Publicar el check carril");
    // `gh` de pega: tambien a stderr, que es lo que `bash` devuelve en rojo.
    let publica_con = |resultado: &str, conclusion: &str, motivo: &str| {
        let script = format!("gh() {{ echo \"gh $*\"; echo \"gh $*\" >&2; }}\n{publicar}");
        bash(
            &script,
            &[
                ("REPO", "o/r"),
                ("HEAD_SHA", "abc123"),
                ("RESULTADO", resultado),
                ("CONCLUSION", conclusion),
                ("TITULO", ""),
                ("RESUMEN", ""),
                ("MOTIVO", motivo),
                ("REVISION", ""),
                ("REVISOR", ""),
                ("EJECUCION", "https://x"),
            ],
        )
    };
    let publica = |resultado: &str, conclusion: &str| publica_con(resultado, conclusion, "");
    let r = publica("success", "success");
    assert!(
        r.as_ref().is_ok_and(|s| s.contains("conclusion=success")),
        "{r:?}"
    );
    for (resultado, conclusion) in [
        ("success", "failure"),
        ("success", ""),
        ("failure", ""),
        ("cancelled", "success"),
    ] {
        let r = publica(resultado, conclusion);
        assert!(r.is_err(), "{resultado}/{conclusion}: {r:?}");
    }
    // TASK-255: con `motivo-rojo` (calcular saltado) publica rojo con el texto
    // fijo del motivo; un motivo fuera de la lista no se repite; y un motivo
    // nunca da verde, ni con `calcular` en `success`.
    for (motivo, texto) in [
        ("varias-bases", "abre un PR por base con commits distintos"),
        ("fork", "trae los commits a una rama de tarea propia"),
        ("sin-pr", "relanza o empuja de nuevo"),
        ("base-unica-caida", "el job base-unica del llamador fallo"),
    ] {
        let r = publica_con("skipped", "", motivo);
        assert!(
            r.as_ref().is_err_and(|e| e.contains("conclusion=failure")
                && e.contains(&format!("output[title]=carril: rojo ({motivo})"))
                && e.contains(texto)),
            "{motivo}: {r:?}"
        );
    }
    let r = publica_con("skipped", "", "inyectado-xyz");
    assert!(
        r.as_ref().is_err_and(
            |e| e.contains("carril: rojo (motivo desconocido)") && !e.contains("inyectado-xyz")
        ),
        "{r:?}"
    );
    let r = publica_con("success", "success", "varias-bases");
    assert!(
        r.as_ref().is_err_and(|e| e.contains("conclusion=failure")),
        "un motivo nunca da verde: {r:?}"
    );

    // TASK-237: la relectura de `revision-ia` antes de publicar. `gh` de
    // pega: el GET da `pagina` (o falla con `fallo`) y apunta lo que pide;
    // el POST se ve en la salida. Se mira el `conclusion=` del POST.
    let log = dir.join("gh-publicar.txt");
    let log_s = log.to_string_lossy().replace('\\', "/");
    let relee = |conclusion: &str, revision: &str, pagina: &str| {
        let _ = std::fs::create_dir_all(&dir);
        let _ = std::fs::remove_file(&log);
        let script = format!(
            "gh() {{ echo \"gh $*\" >> '{log_s}'; if [ \"$3\" = GET ]; then [ \"$PAGINA\" != fallo ] || return 1; printf '%s' \"$PAGINA\"; return 0; fi; echo \"gh $*\"; echo \"gh $*\" >&2; }}\n{publicar}"
        );
        let script = if cfg!(windows) {
            format!("jq() {{ command jq -b \"$@\"; }}\n{script}")
        } else {
            script
        };
        let r = bash(
            &script,
            &[
                ("REPO", "o/r"),
                ("HEAD_SHA", head.as_str()),
                ("RESULTADO", "success"),
                ("CONCLUSION", conclusion),
                ("TITULO", "carril: fix"),
                ("RESUMEN", "r"),
                ("MOTIVO", ""),
                ("REVISION", revision),
                ("REVISOR", "5846307"),
                ("EJECUCION", "https://x"),
                ("PAGINA", pagina),
            ],
        );
        let pedido = std::fs::read_to_string(&log).unwrap_or_default();
        let salida = match r {
            Ok(s) | Err(s) => s,
        };
        (salida, pedido)
    };
    let check = |id: u64, app: u64| {
        format!(
            r#"{{"id":{id},"name":"revision-ia","status":"completed","conclusion":"success","app":{{"id":{app}}}}}"#
        )
    };
    let pagina = |checks: &[String]| {
        format!(
            r#"{{"total_count":{},"check_runs":[{}]}}"#,
            checks.len(),
            checks.join(",")
        )
    };
    let relectura = format!(
        "gh api --method GET repos/o/r/commits/{head}/check-runs -f check_name=revision-ia -f filter=all -f per_page=100\n"
    );
    let post = format!("-f head_sha={head} ");
    for (caso, texto, verde, titulo) in [
        ("el mismo", pagina(&[check(10, 5_846_307)]), true, ""),
        (
            "uno viejo y el mismo",
            pagina(&[check(9, 5_846_307), check(10, 5_846_307)]),
            true,
            "",
        ),
        (
            "otro mas nuevo de otra App",
            pagina(&[check(10, 5_846_307), check(11, 15_368)]),
            true,
            "",
        ),
        (
            "otro mas nuevo de esa App",
            pagina(&[check(11, 5_846_307), check(10, 5_846_307)]),
            false,
            "revision-ia cambio durante el calculo",
        ),
        (
            "el GET falla",
            "fallo".to_owned(),
            false,
            "no se pudo releer revision-ia",
        ),
        (
            "pagina incompleta",
            pagina(&[check(10, 5_846_307)]).replace("\"total_count\":1", "\"total_count\":150"),
            false,
            "no se pudo releer revision-ia",
        ),
        (
            "no es json",
            "<html>".to_owned(),
            false,
            "no se pudo releer revision-ia",
        ),
    ] {
        let (salida, pedido) = relee("success", "10", &texto);
        let esperado = if verde {
            "conclusion=success"
        } else {
            "conclusion=failure"
        };
        assert!(
            pedido.starts_with(&relectura)
                && salida.contains(esperado)
                && salida.contains(&post)
                && salida.contains(titulo),
            "{caso}: {salida} / {pedido}"
        );
    }
    // Sin `revision` (no es un hotfix) o con un rojo calculado, no relee.
    for (conclusion, revision) in [("success", ""), ("failure", "10")] {
        let (_, pedido) = relee(conclusion, revision, &pagina(&[check(11, 5_846_307)]));
        assert!(
            !pedido.contains("--method GET"),
            "{conclusion}/{revision}: {pedido}"
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
}
