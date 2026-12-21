//! `tc2 panel --json` (F11-2, TASK-130): los datos del panel en el contrato v1
//! del ADR F11-1, de solo lectura. El servidor y la pagina Vue (F11-4) llegan
//! despues; llamaran a [`panel_de`], el mismo productor.
//!
//! Lee con las mismas funciones que `tc2 metricas`, `next` y `roadmap`
//! ([`fuente::abrir`], [`situacion::calcular`], [`fuente::filas`]) y compone
//! con [`datos::componer`]. Lee la rama de estado local, sin `fetch`: ningun
//! paso escribe (ADR F11-1, modo lectura).

pub mod datos;

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::Value;

use crate::Salida;
use crate::contrato::{Informe, Resultado};
use crate::git::{self, Git};
use crate::i18n::Idioma;
use crate::i18n::catalogo::panel as txt;
use crate::metricas::fuente::{self, Origen};
use crate::situacion;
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
    let (personas, personas_ilegibles) = crate::roadmap::personas_y_aviso(g, &a.raiz);
    if personas_ilegibles {
        avisos.push(Aviso::nuevo("personas_ilegibles", Vec::new()));
    }
    let (formato, rama_estado, develop) = match a.origen {
        Origen::Rama20 => (
            Formato::V20,
            a.sha.clone(),
            git::commit_de(g, &a.raiz, NOMBRE, "refs/heads/develop")
                .ok()
                .flatten(),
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
        personas: &personas,
        avisos,
    }))
}

/// `panel --json` en `dir`. Sin `--json` (la pagina llega con F11-4) o con
/// argumentos, `uso`.
pub fn orden(args: &[String], json: bool, idioma: Idioma, dir: &Path, g: &Git) -> Salida {
    if !args.is_empty() {
        return uso("argumentos-de-mas").salida_en(json, idioma);
    }
    if !json {
        return uso("solo-json").salida_en(json, idioma);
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
