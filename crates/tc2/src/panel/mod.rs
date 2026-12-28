//! `tc2 panel --json` (F11-2, TASK-130): los datos del panel en el contrato v1
//! del ADR F11-1, de solo lectura. Sin `--json`, `tc2 panel` arranca el
//! servidor local con la pagina estatica (F11-4a, TASK-240); el servidor
//! llama a [`panel_de`], el mismo productor. La pagina Vue llega con F11-4b.
//!
//! Lee con las mismas funciones que `tc2 metricas`, `next` y `roadmap`
//! ([`fuente::abrir`], [`situacion::calcular`], [`fuente::filas`]) y compone
//! con [`datos::componer`]. Lee la rama de estado local, sin `fetch`: ningun
//! paso escribe (ADR F11-1, modo lectura).

pub mod accion;
pub mod datos;
mod navegador;
pub mod servidor;
pub mod trabajo;
mod vivo;
pub mod web;

/// El azar del panel (`id` y `nonce` de `panel.json`), tambien el `nonce`
/// del desafio de la confirmacion personal (TASK-245): un solo generador.
pub(crate) use vivo::aleatorio_hex;

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::Value;

use crate::Salida;
use crate::auto::{Observado, puerta_de};
use crate::carril::{self, Carril, Fase};
use crate::ciclo::liberar::replanificada;
use crate::config;
use crate::contrato::{Informe, Resultado};
use crate::estado;
use crate::git::{self, Git};
use crate::hallazgos::Dictamen;
use crate::i18n::Idioma;
use crate::i18n::catalogo::panel as txt;
use crate::metricas::fuente::{self, Origen};
use crate::revision::guardar;
use crate::situacion;
use crate::tarea::{EN_DISENO, EN_REVISION};
use datos::{Aviso, Entrada, Formato, Panel};

/// Nombre de la orden.
pub const NOMBRE: &str = "panel";

fn uso(motivo: &str) -> Informe {
    Informe::nuevo(NOMBRE, Resultado::Uso)
        .con("motivo", motivo)
        .diagnostico(&txt::USO_PANEL)
}

/// Los datos del panel del repo de `dir` en el instante `ahora`: el unico
/// productor, para `tc2 panel --json` y para el servidor de F11-4.
pub fn panel_de(g: &Git, dir: &Path, ahora: u64) -> Result<Panel, Informe> {
    let a = fuente::abrir(g, dir).map_err(|i| i.renombrado(NOMBRE))?;
    let nombre = a.raiz.file_name().map_or_else(
        || a.raiz.display().to_string(),
        |n| n.to_string_lossy().into_owned(),
    );
    let s = situacion::calcular(a.estado.as_ref()).map_err(|f| f.informe(NOMBRE))?;
    let (filas, _, _) = fuente::filas(a.estado.as_ref(), &nombre).map_err(|f| f.informe(NOMBRE))?;
    let mut avisos = Vec::new();
    // Sin poder leer la historia no se inventa quien cerro: `null` y aviso.
    let cierres = fuente::cierres(g, &a).unwrap_or_else(|_| {
        avisos.push(Aviso::nuevo("cierres_no_leidos", Vec::new()));
        BTreeMap::new()
    });
    match fuente::restos_016(g, &a) {
        Ok(true) => avisos.push(Aviso::nuevo("restos_016", Vec::new())),
        Ok(false) => {}
        Err(_) => avisos.push(Aviso::nuevo("restos_016_no_leidos", Vec::new())),
    }
    // Las tarifas de la config de la base: sin base ni config, el suelo (sin
    // tarifas propias); con una invalida, falla cerrado como el resto de
    // ordenes (decision del plan de TASK-243).
    let config = crate::config::de_base_o_suelo(g, dir, NOMBRE)?;
    let (personas, personas_ilegibles) = crate::roadmap::personas_y_aviso(g, &a.raiz);
    if personas_ilegibles {
        avisos.push(Aviso::nuevo("personas_ilegibles", Vec::new()));
    }
    // El mismo calculo de `next --personas N` (criterio 3 de TASK-273), con
    // N las personas de la base (D2: al menos 1).
    let n = personas.entradas().len().max(1);
    let reparto = situacion::reparto(a.estado.as_ref(), &s, n).map_err(|f| f.informe(NOMBRE))?;
    let mut versiones = BTreeMap::new();
    let puertas = puertas_de(g, &a, &s, &mut avisos, &mut versiones);
    let (formato, rama_estado, develop) = match a.origen {
        Origen::Rama20 => (
            Formato::V20,
            a.sha.clone(),
            fuente::commit_develop(g, &a.raiz).ok().flatten(),
        ),
        Origen::Carpetas016 => (Formato::V016, None, a.sha.clone()),
    };
    Ok(datos::componer(&Entrada {
        nombre: &nombre,
        formato,
        ahora,
        rama_estado: rama_estado.as_deref(),
        develop: develop.as_deref(),
        situacion: &s,
        filas: &filas,
        cierres: &cierres,
        puertas: &puertas,
        versiones: &versiones,
        personas: &personas,
        tarifas: &config.tarifas,
        avisos,
        reparto: &reparto,
    }))
}

/// Las tareas que esperan a la persona y la puerta (`approve` o `merge-pr`),
/// leidas del estado local sin red: lo que clasifica es
/// [`crate::auto::puerta_de`], el de `tc2 auto`. Una tarea que no se lee
/// (formato 1, ilegible) o sin rama local no se cuenta. De las que esperan
/// `approve`, en `versiones` la version de su plan
/// ([`crate::presencia::version_del_plan`], TASK-246).
fn puertas_de(
    g: &Git,
    a: &fuente::Abierto<'_>,
    s: &situacion::Situacion,
    avisos: &mut Vec<Aviso>,
    versiones: &mut BTreeMap<String, String>,
) -> BTreeMap<String, Fase> {
    let mut puertas = BTreeMap::new();
    if a.origen != Origen::Rama20 {
        return puertas;
    }
    let estado = a.estado.as_ref();
    let rutas = estado.rutas();
    let mut aviso_config = Vec::new();
    let config = config::de_base_o_suelo_con_aviso(g, &a.raiz, &mut aviso_config);
    if !aviso_config.is_empty() {
        avisos.push(Aviso::nuevo("config_no_leida", Vec::new()));
    }
    for f in &s.fichas {
        let id = f.nodo.id.as_str();
        let Ok((t, cuerpo)) = estado::tarea_de(estado, id) else {
            continue;
        };
        let rama = crate::auto::rama_de_tarea(&t);
        let plan_redactado =
            t.estado == EN_DISENO && crate::auto::plan_redactado(estado, &t, &rutas);
        let exige_plan = carril::exige_plan(
            t.carril.as_deref().and_then(Carril::desde),
            None,
            &t.tipo,
            (t.base_en(&rama), &rama),
            &config,
        ) || replanificada(&cuerpo);
        let obs = Observado {
            estado: &t.estado,
            en_pausa: cuerpo.en_pausa(),
            plan_redactado,
            plan_aprobado: t.plan_aprobado,
            exige_plan,
            con_worktree: false,
            worktree: None,
            con_commits: false,
        };
        let revision_verde = t.estado == EN_REVISION
            && git::commit_de(g, &a.raiz, NOMBRE, &format!("refs/heads/{rama}"))
                .ok()
                .flatten()
                .and_then(|sha| guardar::informe_del_commit(estado, id, &sha).ok().flatten())
                .is_some_and(|(_, i)| i.veredicto == Dictamen::Verde);
        if let Some(puerta) = puerta_de(&obs, revision_verde) {
            if matches!(puerta, Fase::Approve)
                && let Ok(v) = crate::presencia::version_del_plan(estado, id, NOMBRE)
            {
                versiones.insert(id.to_owned(), v);
            }
            puertas.insert(id.to_owned(), puerta);
        }
    }
    puertas
}

/// Lee `--puerto N`, `--sin-navegador` y `--trabajo` (TASK-246); lo demas
/// es `uso`.
fn opciones(args: &[String]) -> Result<servidor::Opciones, &'static str> {
    let mut op = servidor::Opciones::default();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--sin-navegador" => op.sin_navegador = true,
            "--trabajo" => op.trabajo = true,
            "--puerto" => {
                let n = it.next().ok_or("puerto-sin-valor")?;
                op.puerto = Some(n.parse::<u16>().map_err(|_| "puerto-invalido")?);
            }
            _ => return Err("argumentos-de-mas"),
        }
    }
    Ok(op)
}

/// `panel --json` da los datos; sin `--json`, arranca el servidor local
/// (F11-4a) y no vuelve hasta que termina. Argumentos que no son de la orden,
/// `uso`.
pub fn orden(args: &[String], json: bool, idioma: Idioma, dir: &Path, g: &Git) -> Salida {
    if !json {
        return match opciones(args) {
            Ok(op) => servidor::arrancar(op, idioma, dir, g),
            Err(motivo) => uso(motivo).salida_en(json, idioma),
        };
    }
    if !args.is_empty() {
        return uso("argumentos-de-mas").salida_en(json, idioma);
    }
    let panel = match panel_de(g, dir, crate::fecha::ahora()) {
        Ok(p) => p,
        Err(i) => return i.salida_en(true, idioma),
    };
    let i = Informe::nuevo(NOMBRE, Resultado::Ok)
        .con("version", datos::VERSION.to_string())
        .con("tareas", panel.tareas.len().to_string());
    let mut s = i.salida_en(true, idioma);
    if let Ok(Value::Object(mut raiz)) = serde_json::from_str::<Value>(&i.json_en(idioma)) {
        raiz.insert(
            "panel".to_owned(),
            serde_json::to_value(&panel).unwrap_or(Value::Null),
        );
        s.stdout = format!("{}\n", Value::Object(raiz));
    }
    s
}
