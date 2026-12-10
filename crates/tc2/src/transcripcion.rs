//! Lo que gasto una sesion de Claude Code con la tarea en curso, segun su
//! transcripcion (TASK-172b). Port minimo de la 0.16:
//!
//! - `sumarUsoTranscripcion` (`core/coste-transcripcion.ts`): una linea
//!   JSON por linea; cuentan las `type: "assistant"` con `message.usage`,
//!   cada `message.id` UNA vez con su ULTIMA aparicion (el streaming repite
//!   el id) y las sin id tal cual; un campo ausente o no numerico cuenta 0.
//!   Lo que no es JSON (tambien la ultima linea a medio escribir de una
//!   sesion viva) se ignora. Sin `lecturas` (ver [`crate::tarea::Coste`]).
//! - `ventanasEnCurso` y `filtroDeTarea` (`core/coste-automatico.ts`): de
//!   cada `start` de `## Transiciones` a la `review` siguiente (o hasta el
//!   instante de la pausa); una fila sin instante no abre ventana. Una linea
//!   cuenta si su `timestamp` cae en una ventana, su `gitBranch` (si lo
//!   trae) es la rama de la tarea y su `cwd` (si lo trae) esta dentro del
//!   repo. Mismo filtro que la 0.16 para que la fuente `sesion:<id>` sea la
//!   misma medida en los dos registradores (si no, uno pierde o duplica).
//! - `transcripcionDeSesion` (`fs/coste-automatico.ts`): la transcripcion
//!   es `<config>/projects/*/<id>.jsonl` (`<config>`: `CLAUDE_CONFIG_DIR` o
//!   `~/.claude`). En la 0.16 gana la primera; aqui, con mas de una, no se
//!   mide (`sesion-ambigua`): no se sabe cual es.
//!
//! Ninguna medida inventa una cifra: sin ventana, sin rama, sin
//! transcripcion o sin lineas que cuenten, [`medir`] dice el motivo.

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value};

use crate::tarea::{Cuerpo, Uso};

/// Largo maximo de un id de sesion.
const SESION_MAX: usize = 128;

/// Si `id` vale como id de sesion (`SESION_ID_RE` de la 0.16:
/// `[0-9A-Za-z_-]{1,128}`). Se valida antes de componer rutas.
pub fn sesion_valida(id: &str) -> bool {
    (1..=SESION_MAX).contains(&id.len())
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

/// Intervalos semiabiertos `[desde, hasta)` en milisegundos UTC en los que
/// la tarea estuvo en curso segun `## Transiciones` (`ventanasEnCurso`).
pub fn ventanas_en_curso(cuerpo: &Cuerpo, hasta_ms: i64) -> Vec<(i64, i64)> {
    let mut ventanas = Vec::new();
    let mut abierta: Option<i64> = None;
    for f in cuerpo.transiciones() {
        let Some(t) = f.fecha.map(|s| s.saturating_mul(1000)) else {
            continue;
        };
        match (f.fase, abierta) {
            ("start", None) => abierta = Some(t),
            ("review", Some(a)) => {
                if t > a {
                    ventanas.push((a, t));
                }
                abierta = None;
            }
            _ => {}
        }
    }
    if let Some(a) = abierta.filter(|a| hasta_ms > *a) {
        ventanas.push((a, hasta_ms));
    }
    ventanas
}

/// Una ruta para comparar: canonica si existe (en Windows resuelve los
/// nombres cortos como `NULLCA~1`), con `/`, sin el prefijo `\\?\` y, en
/// Windows, en minusculas (como `path.relative` de Node).
fn normalizar(ruta: &Path) -> String {
    let r = std::fs::canonicalize(ruta).unwrap_or_else(|_| ruta.to_path_buf());
    let s = r.to_string_lossy().replace('\\', "/");
    let s = s.strip_prefix("//?/").unwrap_or(&s);
    let s = if cfg!(windows) {
        s.to_lowercase()
    } else {
        s.to_owned()
    };
    s.trim_end_matches('/').to_owned()
}

/// El filtro de lineas de una tarea (`filtroDeTarea` de la 0.16).
pub struct Filtro<'a> {
    ventanas: &'a [(i64, i64)],
    rama: &'a str,
    raiz: String,
    /// `cwd` ya normalizados: una transcripcion repite el mismo en cada
    /// linea.
    vistos: RefCell<HashMap<String, bool>>,
}

impl<'a> Filtro<'a> {
    /// El filtro con las `ventanas`, la `rama` de la tarea y la `raiz` del
    /// repo.
    pub fn nuevo(ventanas: &'a [(i64, i64)], rama: &'a str, raiz: &Path) -> Self {
        Self {
            ventanas,
            rama,
            raiz: normalizar(raiz),
            vistos: RefCell::new(HashMap::new()),
        }
    }

    /// Si `cwd` es la raiz o esta dentro.
    fn dentro(&self, cwd: &str) -> bool {
        if let Some(v) = self.vistos.borrow().get(cwd) {
            return *v;
        }
        let n = normalizar(Path::new(cwd));
        let v = n == self.raiz
            || n.strip_prefix(self.raiz.as_str())
                .is_some_and(|r| r.starts_with('/'));
        self.vistos.borrow_mut().insert(cwd.to_owned(), v);
        v
    }

    /// Si la linea de asistente `linea` cuenta (ver la cabecera).
    pub fn incluye(&self, linea: &Map<String, Value>) -> bool {
        let texto = |k: &str| linea.get(k).and_then(Value::as_str);
        let Some(t) = texto("timestamp").and_then(crate::fecha::ms_de_iso) else {
            return false;
        };
        if !self.ventanas.iter().any(|(d, h)| t >= *d && t < *h) {
            return false;
        }
        if texto("gitBranch").is_some_and(|r| !r.is_empty() && r != self.rama) {
            return false;
        }
        !texto("cwd").is_some_and(|c| !c.is_empty() && !self.dentro(c))
    }
}

/// Un campo del `usage`: entero no negativo; otra cosa, 0.
fn campo(usage: &Map<String, Value>, k: &str) -> u64 {
    usage.get(k).and_then(Value::as_u64).unwrap_or(0)
}

/// Lo gastado segun la transcripcion `texto`, con las lineas de asistente
/// que `incluir` acepta (ver la cabecera). `None` si ninguna cuenta.
pub fn sumar_uso(texto: &str, incluir: impl Fn(&Map<String, Value>) -> bool) -> Option<Uso> {
    let mut por_id: HashMap<String, Uso> = HashMap::new();
    let mut sin_id: Vec<Uso> = Vec::new();
    for obj in lineas_de_asistente(texto) {
        if !incluir(&obj) {
            continue;
        }
        let Some((mensaje, usage)) = mensaje_con_uso(&obj) else {
            continue;
        };
        let uso = Uso {
            entrada: campo(usage, "input_tokens"),
            cache_escritura: campo(usage, "cache_creation_input_tokens"),
            cache_lectura: campo(usage, "cache_read_input_tokens"),
            salida: campo(usage, "output_tokens"),
        };
        match mensaje.get("id").and_then(Value::as_str) {
            Some(id) if !id.is_empty() => {
                // La ultima aparicion gana.
                por_id.insert(id.to_owned(), uso);
            }
            _ => sin_id.push(uso),
        }
    }
    if por_id.is_empty() && sin_id.is_empty() {
        return None;
    }
    let mut suma = [0u64; 4];
    for u in por_id.values().chain(&sin_id) {
        for (s, x) in suma.iter_mut().zip(u.campos()) {
            *s = s.saturating_add(x);
        }
    }
    Some(Uso::de_campos(suma))
}

/// La transcripcion de la sesion `id`: `<config>/projects/*/<id>.jsonl`.
/// Ninguna, `sin-transcripcion`; mas de una, `sesion-ambigua`.
pub fn ruta_de_sesion(config: &Path, id: &str) -> Result<PathBuf, &'static str> {
    let nombre = format!("{id}.jsonl");
    let halladas: Vec<PathBuf> = std::fs::read_dir(config.join("projects"))
        .map(|dirs| {
            dirs.flatten()
                .map(|d| d.path().join(&nombre))
                .filter(|p| p.is_file())
                .collect()
        })
        .unwrap_or_default();
    match halladas.as_slice() {
        [] => Err("sin-transcripcion"),
        [una] => Ok(una.clone()),
        _ => Err("sesion-ambigua"),
    }
}

/// Las lineas de asistente de una transcripcion como objetos JSON; lo que
/// no es JSON (la ultima linea a medio escribir) se salta.
fn lineas_de_asistente(texto: &str) -> impl Iterator<Item = Map<String, Value>> + '_ {
    texto.lines().filter_map(|linea| {
        let Ok(Value::Object(obj)) = serde_json::from_str::<Value>(linea.trim()) else {
            return None;
        };
        (obj.get("type").and_then(Value::as_str) == Some("assistant")).then_some(obj)
    })
}

/// Un objeto JSON de una transcripcion.
type Objeto = Map<String, Value>;

/// El `message` de una linea de asistente con su `usage`, si los trae.
fn mensaje_con_uso(obj: &Objeto) -> Option<(&Objeto, &Objeto)> {
    let mensaje = obj.get("message").and_then(Value::as_object)?;
    let usage = mensaje.get("usage").and_then(Value::as_object)?;
    Some((mensaje, usage))
}

/// El modelo que uso la transcripcion `texto` (TASK-185a): el de mas
/// tokens de salida entre sus lineas de asistente con `message.model` y
/// `usage` (cada `message.id` una vez, con su ultima aparicion; con empate,
/// el primero por nombre). Los que no son un id de modelo
/// ([`crate::tarea::modelo_valido`], p. ej. `<synthetic>`) no cuentan.
/// `None` si ninguna linea lo dice.
pub fn modelo_de(texto: &str) -> Option<String> {
    let mut por_id: HashMap<String, (String, u64)> = HashMap::new();
    let mut sin_id: Vec<(String, u64)> = Vec::new();
    for obj in lineas_de_asistente(texto) {
        let Some((mensaje, usage)) = mensaje_con_uso(&obj) else {
            continue;
        };
        let Some(modelo) = mensaje
            .get("model")
            .and_then(Value::as_str)
            .filter(|m| crate::tarea::modelo_valido(m))
        else {
            continue;
        };
        let par = (modelo.to_owned(), campo(usage, "output_tokens"));
        match mensaje.get("id").and_then(Value::as_str) {
            Some(id) if !id.is_empty() => {
                por_id.insert(id.to_owned(), par);
            }
            _ => sin_id.push(par),
        }
    }
    let mut salida: std::collections::BTreeMap<String, u64> = std::collections::BTreeMap::new();
    for (m, s) in por_id.into_values().chain(sin_id) {
        let t = salida.entry(m).or_default();
        *t = t.saturating_add(s);
    }
    let mut mejor: Option<(String, u64)> = None;
    for (m, s) in salida {
        if mejor.as_ref().is_none_or(|(_, b)| s > *b) {
            mejor = Some((m, s));
        }
    }
    mejor.map(|(m, _)| m)
}

/// La transcripcion del subagente `id` (TASK-185a):
/// `<config>/projects/*/*/subagents/agent-<id>.jsonl`. Un id que no vale
/// ([`sesion_valida`]), `id-invalido`; ninguna, `sin-transcripcion`; mas de
/// una, `agente-ambiguo`.
pub fn ruta_de_agente(config: &Path, id: &str) -> Result<PathBuf, &'static str> {
    if !sesion_valida(id) {
        return Err("id-invalido");
    }
    let nombre = format!("agent-{id}.jsonl");
    let mut halladas = Vec::new();
    for proyecto in std::fs::read_dir(config.join("projects"))
        .into_iter()
        .flatten()
        .flatten()
    {
        for sesion in std::fs::read_dir(proyecto.path())
            .into_iter()
            .flatten()
            .flatten()
        {
            let p = sesion.path().join("subagents").join(&nombre);
            if p.is_file() {
                halladas.push(p);
            }
        }
    }
    match halladas.as_slice() {
        [] => Err("sin-transcripcion"),
        [una] => Ok(una.clone()),
        _ => Err("agente-ambiguo"),
    }
}

/// Lo que hace falta para medir una sesion al parar una tarea.
pub struct Medida<'a> {
    /// Carpeta de configuracion de Claude Code; `None` si no se sabe.
    pub config: Option<&'a Path>,
    /// Id de la sesion (sin validar).
    pub sesion: &'a str,
    /// Cuerpo de la tarea (sus `## Transiciones`).
    pub cuerpo: &'a Cuerpo,
    /// Rama de la tarea.
    pub rama: Option<&'a str>,
    /// Raiz del repo (el worktree principal).
    pub raiz: &'a Path,
    /// Instante de la pausa, en milisegundos UTC.
    pub hasta_ms: i64,
}

/// Lo gastado por la sesion con la tarea en curso, acumulado; si no se
/// puede medir, el motivo (`sesion-invalida`, `sin-ventana`, `sin-rama`,
/// `sin-config`, `sin-transcripcion`, `sesion-ambigua`, `ilegible`,
/// `sin-uso`).
pub fn medir(m: &Medida<'_>) -> Result<Uso, &'static str> {
    if !sesion_valida(m.sesion) {
        return Err("sesion-invalida");
    }
    let ventanas = ventanas_en_curso(m.cuerpo, m.hasta_ms);
    if ventanas.is_empty() {
        return Err("sin-ventana");
    }
    let rama = m.rama.filter(|r| !r.is_empty()).ok_or("sin-rama")?;
    let config = m.config.ok_or("sin-config")?;
    let ruta = ruta_de_sesion(config, m.sesion)?;
    let bytes = std::fs::read(ruta).map_err(|_| "ilegible")?;
    let filtro = Filtro::nuevo(&ventanas, rama, m.raiz);
    sumar_uso(&String::from_utf8_lossy(&bytes), |l| filtro.incluye(l))
        .filter(|u| u.total() > 0)
        .ok_or("sin-uso")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Una linea de asistente sintetica.
    fn linea(id: &str, ts: &str, rama: &str, cwd: &str, uso: [u64; 4]) -> String {
        let [e, cw, cr, s] = uso;
        let id = if id.is_empty() {
            String::new()
        } else {
            format!("\"id\":\"{id}\",")
        };
        format!(
            "{{\"type\":\"assistant\",\"timestamp\":\"{ts}\",\"gitBranch\":\"{rama}\",\"cwd\":\"{cwd}\",\"message\":{{{id}\"usage\":{{\"input_tokens\":{e},\"cache_creation_input_tokens\":{cw},\"cache_read_input_tokens\":{cr},\"output_tokens\":{s}}}}}}}\n"
        )
    }

    fn cuerpo(filas: &[(&str, &str)]) -> Cuerpo {
        let mut t = String::from(
            "## Transiciones\n\n| fecha | fase | modo | decidido_por | version |\n|---|---|---|---|---|\n",
        );
        for (fecha, fase) in filas {
            t.push_str(&format!("| {fecha} | {fase} | manual | agente | 0.1 |\n"));
        }
        Cuerpo::leer(&t)
    }

    fn ms(iso: &str) -> i64 {
        crate::fecha::ms_de_iso(iso).unwrap_or_default()
    }

    /// `ventanasEnCurso`: de cada `start` a la `review` siguiente; un
    /// segundo `start` sin `review` no abre otra; una fila de solo dia no
    /// abre; la ultima abierta llega hasta la pausa.
    #[test]
    fn ventanas_de_start_a_review() {
        let c = cuerpo(&[
            ("2026-11-01", "start"),
            ("2026-11-02T10:00:00Z", "plan"),
            ("2026-11-02T11:00:00Z", "start"),
            ("2026-11-02T11:30:00Z", "start"),
            ("2026-11-02T12:00:00Z", "review"),
            ("2026-11-02T12:10:00Z", "pausa"),
            ("2026-11-02T13:00:00Z", "start"),
        ]);
        let hasta = ms("2026-11-02T14:00:00Z");
        assert_eq!(
            ventanas_en_curso(&c, hasta),
            [
                (ms("2026-11-02T11:00:00Z"), ms("2026-11-02T12:00:00Z")),
                (ms("2026-11-02T13:00:00Z"), hasta),
            ]
        );
        // En diseno (sin start), ninguna; abierta y la pausa en el mismo
        // instante, tampoco.
        assert!(ventanas_en_curso(&cuerpo(&[("2026-11-02T10:00:00Z", "plan")]), hasta).is_empty());
        let c = cuerpo(&[("2026-11-02T13:00:00Z", "start")]);
        assert!(ventanas_en_curso(&c, ms("2026-11-02T13:00:00Z")).is_empty());
    }

    /// C1: fuera de la ventana, de otra rama o de otro `cwd` no cuenta; sin
    /// `gitBranch` ni `cwd`, si; el mismo `message.id` cuenta una vez con
    /// su ultima aparicion; una sin id, tal cual; lo que no es JSON, las de
    /// usuario y la ultima linea a medio escribir, no.
    #[test]
    fn filtro_de_lineas_como_la_016() -> Result<(), Box<dyn std::error::Error>> {
        let raiz = std::env::temp_dir();
        let dentro = raiz.to_string_lossy().replace('\\', "/");
        let fuera = "/otro/repo";
        let ventanas = [(ms("2026-11-02T11:00:00Z"), ms("2026-11-02T12:00:00Z"))];
        let rama = "feature/task-001-uno";
        let en = "2026-11-02T11:15:00.500Z";
        let mut t = String::new();
        t += &linea("m1", en, rama, &dentro, [1, 1, 1, 1]);
        t += &linea("m1", en, rama, &dentro, [10, 20, 30, 40]);
        t += &linea("", en, rama, &dentro, [1, 0, 0, 0]);
        t += &linea("m2", "2026-11-02T10:59:59Z", rama, &dentro, [1000, 0, 0, 0]);
        t += &linea("m3", "2026-11-02T12:00:00Z", rama, &dentro, [1000, 0, 0, 0]);
        t += &linea("m4", en, "otra", &dentro, [1000, 0, 0, 0]);
        t += &linea("m5", en, rama, fuera, [1000, 0, 0, 0]);
        t += &linea("m6", en, "", "", [0, 0, 0, 100]);
        t += "no es json\n{\"type\":\"user\",\"message\":{\"usage\":{\"input_tokens\":5}}}\n";
        t += &format!(
            "{{\"type\":\"assistant\",\"timestamp\":\"{en}\",\"message\":{{\"id\":\"m7\",\"usage\":{{\"input_tok"
        );
        let filtro = Filtro::nuevo(&ventanas, rama, &raiz);
        let uso = sumar_uso(&t, |l| filtro.incluye(l)).ok_or("sin uso")?;
        assert_eq!(uso.campos(), [11, 20, 30, 140]);
        assert_eq!(uso.total(), 201);
        // Sin filtro cuentan todas las de asistente completas.
        assert_eq!(sumar_uso(&t, |_| true).map(|u| u.entrada), Some(4011));
        assert_eq!(sumar_uso("x\n{\"type\":\"user\"}\n", |_| true), None);
        Ok(())
    }

    #[test]
    fn sesiones_validas() {
        assert!(sesion_valida("940ae0b2-00e1-413d-8ffb-ac7dac528bb6"));
        assert!(sesion_valida(&"a".repeat(SESION_MAX)));
        for mala in [
            "",
            "../x",
            "a b",
            "a/b",
            "a.jsonl",
            &"a".repeat(SESION_MAX + 1),
        ] {
            assert!(!sesion_valida(mala), "{mala}");
        }
    }

    /// La transcripcion por su id: ninguna, una o mas de una (ambigua, no
    /// se adivina). Los fallos de [`medir`] dicen el motivo sin inventar.
    #[test]
    fn transcripcion_de_la_sesion_y_motivos() -> Result<(), Box<dyn std::error::Error>> {
        let dir = std::env::temp_dir().join(format!("tc2-transcripcion-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let (a, b) = (
            dir.join("projects").join("a"),
            dir.join("projects").join("b"),
        );
        std::fs::create_dir_all(&a)?;
        std::fs::create_dir_all(&b)?;
        let rama = "feature/task-001-uno";
        let c = cuerpo(&[("2026-11-02T11:00:00Z", "start")]);
        let hasta_ms = ms("2026-11-02T12:00:00Z");
        let m = |sesion: &'static str, rama: Option<&'static str>, config: Option<&Path>| {
            medir(&Medida {
                config,
                sesion,
                cuerpo: &c,
                rama,
                raiz: &dir,
                hasta_ms,
            })
        };
        assert_eq!(ruta_de_sesion(&dir, "s1"), Err("sin-transcripcion"));
        assert_eq!(m("s1", Some(rama), Some(&dir)), Err("sin-transcripcion"));
        let texto = linea("m1", "2026-11-02T11:30:00Z", rama, "", [1, 2, 3, 4]);
        std::fs::write(a.join("s1.jsonl"), &texto)?;
        assert_eq!(ruta_de_sesion(&dir, "s1"), Ok(a.join("s1.jsonl")));
        assert_eq!(m("s1", Some(rama), Some(&dir)).map(|u| u.total()), Ok(10));
        assert_eq!(m("s1", None, Some(&dir)), Err("sin-rama"));
        assert_eq!(m("s1", Some(rama), None), Err("sin-config"));
        assert_eq!(m("../s1", Some(rama), Some(&dir)), Err("sesion-invalida"));
        std::fs::write(b.join("s1.jsonl"), &texto)?;
        assert_eq!(m("s1", Some(rama), Some(&dir)), Err("sesion-ambigua"));
        std::fs::write(
            a.join("s2.jsonl"),
            linea("m1", "2026-11-02T10:00:00Z", rama, "", [1, 2, 3, 4]),
        )?;
        assert_eq!(m("s2", Some(rama), Some(&dir)), Err("sin-uso"));
        let en_diseno = medir(&Medida {
            config: Some(&dir),
            sesion: "s2",
            cuerpo: &cuerpo(&[("2026-11-02T11:00:00Z", "plan")]),
            rama: Some(rama),
            raiz: &dir,
            hasta_ms,
        });
        assert_eq!(en_diseno, Err("sin-ventana"));
        std::fs::remove_dir_all(&dir)?;
        Ok(())
    }
    /// Una linea de asistente con modelo, id y tokens de salida.
    fn con_modelo(id: &str, modelo: &str, salida: u64) -> String {
        let id = if id.is_empty() {
            String::new()
        } else {
            format!("\"id\":\"{id}\",")
        };
        format!(
            "{{\"type\":\"assistant\",\"message\":{{{id}\"model\":\"{modelo}\",\"usage\":{{\"output_tokens\":{salida}}}}}}}\n"
        )
    }

    /// C2 de TASK-185a: el modelo de mas tokens de salida; cada id una vez
    /// con su ultima aparicion (el streaming repite el id); `<synthetic>` y
    /// las lineas sin modelo no cuentan; sin ninguna, `None`.
    #[test]
    fn modelo_de_la_transcripcion() {
        let texto = [
            con_modelo("m1", "claude-sonnet-5-5", 10),
            con_modelo("m1", "claude-sonnet-5-5", 30),
            con_modelo("", "claude-haiku-5-5", 20),
            con_modelo("m2", "<synthetic>", 500),
            "no es json\n".to_owned(),
        ]
        .concat();
        assert_eq!(modelo_de(&texto).as_deref(), Some("claude-sonnet-5-5"));
        let mas = format!("{texto}{}", con_modelo("m3", "claude-haiku-5-5", 11));
        assert_eq!(modelo_de(&mas).as_deref(), Some("claude-haiku-5-5"));
        let empate = [con_modelo("a", "zeta", 5), con_modelo("b", "alfa", 5)].concat();
        assert_eq!(modelo_de(&empate).as_deref(), Some("alfa"));
        assert_eq!(modelo_de(&con_modelo("m2", "<synthetic>", 5)), None);
        assert_eq!(modelo_de(""), None);
    }

    /// C2 de TASK-185a: la transcripcion de un subagente por su id, en la
    /// carpeta de la sesion que lo lanzo; ninguna, una o mas de una; un id
    /// con ruta no se compone.
    #[test]
    fn transcripcion_del_agente() -> Result<(), Box<dyn std::error::Error>> {
        let dir = crate::git::prueba::carpeta("transcripcion-agente")?;
        let sub = |p: &str, s: &str| dir.join("projects").join(p).join(s).join("subagents");
        assert_eq!(ruta_de_agente(&dir, "a1"), Err("sin-transcripcion"));
        std::fs::create_dir_all(sub("p", "s1"))?;
        std::fs::write(sub("p", "s1").join("agent-a1.jsonl"), "")?;
        assert_eq!(
            ruta_de_agente(&dir, "a1"),
            Ok(sub("p", "s1").join("agent-a1.jsonl"))
        );
        assert_eq!(ruta_de_agente(&dir, "../a1"), Err("id-invalido"));
        std::fs::create_dir_all(sub("q", "s2"))?;
        std::fs::write(sub("q", "s2").join("agent-a1.jsonl"), "")?;
        assert_eq!(ruta_de_agente(&dir, "a1"), Err("agente-ambiguo"));
        Ok(())
    }
}
