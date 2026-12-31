//! Nucleo del CLI `tc2` de TaskCodeTwo.
//!
//! Modulos: [`contrato`] (salida de toda operacion, ADR F1-4), [`git`]
//! (capa de operaciones Git deterministas, F2-2) y [`estado`] (rama de
//! estado `taskcodetwo/tareas`, F2-3), [`alta`] (alta de tareas con reserva de
//! ID, F2-4) [`tarea`] (modelo de tarea y frontmatter YAML, F2-5) y
//! [`plataforma`] (puerto Plataforma y adaptadores GitHub y GitLab, F2-6 y
//! F2-9), [`carril`] (tabla de suelo de F1-10) y [`config`] (configuracion
//! con esquema validado, F2-7) e [`i18n`] (mensajes en espanol e ingles,
//! F2-8), [`version`] (`version --json` y `compatible`, F2-12) y
//! [`actualizar_cli`] (`actualizar --cli`, F2-12) e [`identidad`] (quien
//! ejecuta y `tc2 identidad`, F2-13) y [`huella`] (los nombres que la 2.0
//! deja en un repo, F1-12 D1a) e [`init`] (deja un repo listo, F3-1) e
//! [`instalacion`] (donde vive el `tc2` de la
//! maquina, F2-12 y F2-14) y [`desinstalar`] (quitar TaskCodeTwo, F2-14) e
//! [`importar`] (alta en bloque con dependencias e hito, F3-2) y [`grafo`] y
//! [`siguiente`] (orden de trabajo y `next`, F3-3) y [`situacion`] y
//! [`roadmap`] (el calculo comun y `roadmap`, F3-4) y [`tablero`]
//! (`board` y `status`, F3-5) y [`toma`] (`start`, F3-6) y [`solape`]
//! (aviso de solape de `start`, F3-11) y [`ciclo`]
//! (`descartar`, `pausa` y `reanudar`, F3-7; `liberar` y `reasignar`,
//! F3-10) y [`doctor`] (F3-8) y [`plan`] (`plan` y `plan guardar`, F4-1;
//! `approve`, F4-2) y [`revision`] (`review`, F6-2) y [`seleccion`]
//! (`revisoras`, revisoras y modelo de F1-15, F6-3) y [`hallazgos`]
//! (`hallazgos`, hallazgos con evidencia, F6-4) y [`auto`] (el orquestador
//! del modo automatico, F4-4) y [`lote`] (`lote`, F4-7) y [`metricas`]
//! (`metricas`, F8-1) y [`regla4d`] (pistas deterministas de la Regla 4D,
//! F7-5) y [`espejo`] (`espejo`, el tablero en un issue, F8-4) y [`panel`]
//! (`panel --json`, los datos del panel, F11-2) y [`confirmacion_remota`]
//! (derivacion y verificacion D4 de la confirmacion remota, ADR F11-3) y
//! [`credenciales_persona`] (el detector de D7 del ADR F11-3, TASK-296) y
//! [`sistema`] (ordenes de solo lectura del sistema). Las capas que vienen
//! entran como modulos de esta biblioteca.

pub mod actualizar_cli;
pub mod alta;
pub mod auto;
pub mod carril;
pub mod ciclo;
pub mod confianza;
pub mod config;
pub mod confirmacion_remota;
pub mod contrato;
pub mod credenciales_persona;
pub mod dato;
pub mod descarga;
pub mod desinstalar;
pub mod doctor;
mod escritura;
pub mod espejo;
pub mod estado;
pub mod estimacion;
pub mod fecha;
pub mod git;
pub mod glob;
pub mod grafo;
pub mod hallazgos;
pub mod huella;
pub mod i18n;
pub mod identidad;
pub mod importar;
pub mod init;
pub mod instalacion;
pub mod inventario;
mod lectura;
pub mod lote;
pub mod metricas;
pub mod migrar;
pub mod panel;
pub mod plan;
mod plan_dato;
pub mod plataforma;
pub mod presencia;
pub mod proceso;
pub mod progreso;
#[cfg(test)]
mod prueba;
pub mod recursos;
pub mod referencia;
pub mod regla4d;
pub mod release;
pub mod reparto;
pub mod revision;
pub mod roadmap;
pub mod seleccion;
pub mod siguiente;
pub mod sistema;
pub mod situacion;
pub mod solape;
mod tabla_md;
pub mod tablero;
pub mod tarea;
pub mod terminar;
pub mod toma;
pub mod transcripcion;
pub mod verificacion;
pub mod version;
mod yaml;

// 4D-29: el doble de `Plataforma` de `tests/comun/plataforma.rs` escribe
// `tc2::`; con este alias el mismo fichero compila tambien en los tests
// unitarios (`plataforma::prueba`).
#[cfg(test)]
extern crate self as tc2;

pub use version::PROTOCOLO;

use contrato::{Informe, Resultado};
use i18n::catalogo::cli as txt;
use i18n::{Idioma, Mensaje};

/// Version del CLI, la de `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Resultado de interpretar la linea de ordenes: que escribir y con que
/// codigo salir. Sin efectos, para poder probarlo sin lanzar procesos.
#[derive(Debug, PartialEq, Eq)]
pub struct Salida {
    /// Codigo de salida del proceso.
    pub codigo: u8,
    /// Texto para la salida estandar (vacio si no hay).
    pub stdout: String,
    /// Texto para la salida de error (vacio si no hay).
    pub stderr: String,
}

/// Clave del JSON con los avisos para la persona de una orden que acabo bien
/// (adenda de TASK-231 al ADR F1-4): hermana de `resumen`, solo para leer.
pub const AVISOS_PERSONA: &str = "avisos_persona";

/// Idioma de los avisos de [`Salida::con_avisos`]: con `--json`, espanol fijo
/// (el JSON no cambia con el idioma, C1 de TASK-032); en texto, el de la
/// persona.
pub(crate) fn idioma_de_avisos(json: bool, idioma: Idioma) -> Idioma {
    if json { Idioma::Es } else { idioma }
}

impl Salida {
    /// Pone `valor` en la clave `clave` del ultimo objeto JSON de stdout (el
    /// informe final; antes pueden ir lineas de accion). `false` si stdout no
    /// acaba en un objeto JSON y no se toco.
    pub fn con_hermano_json(&mut self, clave: &str, valor: serde_json::Value) -> bool {
        use serde_json::Value;
        let cuerpo = self.stdout.trim_end();
        let (previo, ultima) = match cuerpo.rfind('\n') {
            Some(i) => cuerpo.split_at(i + 1),
            None => ("", cuerpo),
        };
        let Ok(Value::Object(raiz)) = serde_json::from_str::<Value>(ultima) else {
            return false;
        };
        // Se anade al final del texto: el orden de las claves del contrato no
        // cambia (serde_json las ordenaria por nombre).
        let (clave, valor) = (Value::String(clave.to_owned()), valor);
        let separador = if raiz.is_empty() { "" } else { "," };
        let cuerpo = ultima.trim_end().strip_suffix('}').unwrap_or_default();
        self.stdout = format!("{previo}{cuerpo}{separador}{clave}:{valor}}}\n");
        true
    }

    /// Quita del ultimo objeto JSON de stdout la clave `clave` si es la
    /// ultima (siempre lo es la que puso [`Self::con_hermano_json`]) y da su
    /// valor. `None` si no esta y no se toco nada.
    fn quitar_hermano_json(&mut self, clave: &str) -> Option<serde_json::Value> {
        use serde_json::Value;
        let cuerpo = self.stdout.trim_end();
        let (previo, ultima) = match cuerpo.rfind('\n') {
            Some(i) => cuerpo.split_at(i + 1),
            None => ("", cuerpo),
        };
        let Ok(Value::Object(mut raiz)) = serde_json::from_str::<Value>(ultima) else {
            return None;
        };
        let valor = raiz.remove(clave)?;
        let marca = format!("{}:", Value::String(clave.to_owned()));
        let desde = ultima
            .rfind(&format!(",{marca}"))
            .or_else(|| ultima.rfind(&format!("{{{marca}")))?;
        // Solo si es la ultima: tras su valor (tal como lo escribe
        // `con_hermano_json`, compacto) no queda mas que el `}` final. Con
        // claves detras no se toca nada (R2-M1 de TASK-231).
        let cola = &ultima[desde + 1 + marca.len()..];
        if cola != format!("{valor}}}") {
            return None;
        }
        // Con `{"clave":..}` queda `{`; con `,"clave":..` queda lo anterior.
        let resto = if ultima[desde..].starts_with('{') {
            "{"
        } else {
            &ultima[..desde]
        };
        self.stdout = format!("{previo}{resto}}}\n");
        Some(valor)
    }

    /// Los avisos para la persona de una orden (adenda de TASK-231 al ADR
    /// F1-4). Con codigo 0 van por stdout, detras de todo lo que ya hay (la
    /// linea de contrato sigue primera): una linea cada uno en texto y, con
    /// `--json`, en la clave hermana [`AVISOS_PERSONA`]; stderr queda vacio
    /// en un exito. Si la orden fallo, o stdout no es un objeto JSON, van a
    /// stderr, junto al diagnostico.
    #[must_use]
    pub fn con_avisos(mut self, avisos: &[String], json: bool) -> Salida {
        if avisos.is_empty() {
            return self;
        }
        // Varias llamadas sobre la misma salida (progreso y solape de
        // `start`) se juntan en una sola lista: nunca dos claves iguales.
        let mut todos = Vec::new();
        if json
            && self.codigo == 0
            && let Some(serde_json::Value::Array(previos)) =
                self.quitar_hermano_json(AVISOS_PERSONA)
        {
            todos = previos;
        }
        todos.extend(avisos.iter().map(|a| serde_json::Value::String(a.clone())));
        let en_stdout = self.codigo == 0
            && (!json || self.con_hermano_json(AVISOS_PERSONA, serde_json::Value::Array(todos)));
        if en_stdout && !json {
            if !self.stdout.is_empty() && !self.stdout.ends_with('\n') {
                self.stdout.push('\n');
            }
            for a in avisos {
                self.stdout.push_str(a);
                self.stdout.push('\n');
            }
        } else if !en_stdout {
            for a in avisos {
                self.stderr.push_str(a);
                self.stderr.push('\n');
            }
        }
        self
    }
}

/// Interpreta los argumentos (sin el nombre del programa) y ejecuta la orden
/// en la carpeta actual, con los mensajes en espanol.
pub fn ejecutar<I, S>(args: I) -> Salida
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    ejecutar_en(Idioma::Es, args)
}

/// Como [`ejecutar`], con los mensajes dirigidos a la persona en `idioma`
/// (F2-8). stdout y el codigo de salida no cambian con el idioma.
pub fn ejecutar_en<I, S>(idioma: Idioma, args: I) -> Salida
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let args: Vec<String> = args.into_iter().map(|a| a.as_ref().to_owned()).collect();
    match args.as_slice() {
        // F3-12: la status line, lo primero y sin identidad, catalogo ni git.
        [a, b] if a == progreso::ESTADO && b == "--stdin" => return progreso::estado_del_proceso(),
        [a] if a == "--version" || a == "-V" => {
            return Salida {
                codigo: 0,
                stdout: format!("tc2 {VERSION}\n"),
                stderr: String::new(),
            };
        }
        _ => {}
    }
    let Some((orden, resto)) = args.split_first() else {
        return uso_de_tc2(Mensaje::nuevo(&txt::FALTA_LA_ORDEN), idioma);
    };
    // `--json` en cualquier posicion tras la orden, en todas (4D-103).
    let (json, resto) = con_json(resto);
    match orden.as_str() {
        "guardar" | "actualizar-rama" => orden_git(orden, &resto).salida_en(json, idioma),
        alta::NOMBRE => {
            let (mut parecidas, mut avisos) = (Vec::new(), Vec::new());
            let s = orden_new(&resto, &mut parecidas, &mut avisos).salida_en(json, idioma);
            con_aviso(s, &parecidas, &avisos, json, idioma)
        }
        importar::NOMBRE => {
            let (mut parecidas, mut avisos) = (Vec::new(), Vec::new());
            let s = importar::orden(&resto, &catalogo, &mut parecidas, &mut avisos)
                .salida_en(json, idioma);
            con_aviso(s, &parecidas, &avisos, json, idioma)
        }
        siguiente::NOMBRE => siguiente::orden(&resto, json, idioma),
        roadmap::NOMBRE => roadmap::orden(&resto, json, idioma, &catalogo),
        tablero::STATUS | tablero::BOARD | espejo::NOMBRE => {
            orden_tablero(orden, &resto, json, idioma)
        }
        version::VERSION => orden_version(json, &resto, idioma),
        version::COMPATIBLE => {
            // Sin `current_exe` (no deberia pasar) se toma el del
            // instalador: el arreglo por defecto del ADR F1-14, punto 5.
            let modo = instalacion::Entorno::del_proceso()
                .map_or(instalacion::Modo::Instalador, |e| e.modo());
            version::compatible(&resto, modo).salida_en(json, idioma)
        }
        // TASK-292: `actualizar --plan <hash> --confirmar so` (con `--cli`,
        // `--confirmar` sigue siendo el `uso` de la autoactualizacion).
        actualizar_cli::NOMBRE if migrar::es_de_proyecto(&resto) => {
            match presencia::sacar_confirmar(&resto) {
                Err(motivo) => presencia::uso(orden, motivo).salida_en(json, idioma),
                Ok((resto, confirmar)) => match tablero::carpeta_actual(migrar::NOMBRE) {
                    Err(i) => i.salida_en(json, idioma),
                    Ok(dir) if confirmar => {
                        let g = git::Git::nuevo();
                        con_confirmacion_en((&dir, &g, fecha::ahora()), |c| {
                            migrar::orden_confirmada(&resto, &g, &dir, (json, idioma), c)
                        })
                    }
                    Ok(dir) => migrar::orden(&resto, &git::Git::nuevo(), &dir, json, idioma),
                },
            }
        }
        actualizar_cli::NOMBRE => actualizar_cli::orden(&resto).salida_en(json, idioma),
        desinstalar::NOMBRE => desinstalar::orden(&resto, json, idioma),
        // TASK-292: `init --plan <hash> --confirmar so`.
        init::NOMBRE => match presencia::sacar_confirmar(&resto) {
            Err(motivo) => presencia::uso(orden, motivo).salida_en(json, idioma),
            Ok((resto, false)) => init::orden(&resto, json, idioma),
            Ok((resto, true)) => match tablero::carpeta_actual(init::NOMBRE) {
                Err(i) => i.salida_en(json, idioma),
                Ok(dir) => {
                    let g = git::Git::nuevo();
                    con_confirmacion_en((&dir, &g, fecha::ahora()), |c| {
                        init::orden_confirmada(&resto, &dir, &g, c).salida_en(json, idioma)
                    })
                }
            },
        },
        doctor::NOMBRE => orden_doctor(&resto, json, idioma),
        toma::NOMBRE => {
            let mut solape = None;
            let s = de_una_tarea(toma::NOMBRE, (json, idioma), |e| {
                let (i, s) = toma::orden_con_solape(&resto, e);
                solape = s;
                i
            });
            con_aviso_de_solape(s, solape.as_ref(), json, idioma)
        }
        ciclo::resultado::NOMBRE => de_una_tarea(ciclo::resultado::NOMBRE, (json, idioma), |e| {
            ciclo::orden_resultado(&resto, e)
        }),
        ciclo::autorrevision::NOMBRE => {
            de_una_tarea(ciclo::autorrevision::NOMBRE, (json, idioma), |e| {
                ciclo::orden_autorrevision(&resto, e)
            })
        }
        ciclo::modelos::NOMBRE => {
            let claude = dir_claude();
            de_una_tarea(ciclo::modelos::NOMBRE, (json, idioma), |e| {
                ciclo::orden_modelos(&resto, e, claude.as_deref())
            })
        }
        ciclo::DESCARTAR => de_una_tarea(ciclo::DESCARTAR, (json, idioma), |e| {
            ciclo::orden_descartar(&resto, e)
        }),
        ciclo::PAUSA | ciclo::REANUDAR => {
            let reanudar = orden == ciclo::REANUDAR;
            let claude = dir_claude();
            de_una_tarea(orden, (json, idioma), |e| {
                ciclo::orden_pausa(&resto, reanudar, e, claude.as_deref())
            })
        }
        ciclo::REPLANIFICAR => de_una_tarea(ciclo::REPLANIFICAR, (json, idioma), |e| {
            ciclo::orden_replanificar(&resto, e)
        }),
        // TASK-291: tambien por `--confirmar so`.
        ciclo::dependencias::NOMBRE => match presencia::sacar_confirmar(&resto) {
            Err(motivo) => presencia::uso(orden, motivo).salida_en(json, idioma),
            Ok((resto, confirmar)) => {
                let mut avisos = Vec::new();
                let s = de_una_tarea(orden, (json, idioma), |e| {
                    if confirmar {
                        con_confirmacion(e, |c| {
                            ciclo::orden_dependencias(&resto, e, &mut avisos, Some(c))
                        })
                    } else {
                        ciclo::orden_dependencias(&resto, e, &mut avisos, None)
                    }
                });
                con_aviso(s, &[], &avisos, json, idioma)
            }
        },
        // TASK-261: solo la persona, por terminal o con `--confirmar so`;
        // TASK-291: `liberar` y `reasignar` tambien por `--confirmar so`.
        ciclo::criterios::NOMBRE
        | ciclo::ronda_extra::NOMBRE
        | ciclo::LIBERAR
        | ciclo::REASIGNAR => {
            let f = match orden.as_str() {
                ciclo::criterios::NOMBRE => ciclo::orden_criterios,
                ciclo::ronda_extra::NOMBRE => ciclo::orden_ronda_extra,
                ciclo::LIBERAR => ciclo::orden_liberar,
                _ => ciclo::orden_reasignar,
            };
            match presencia::sacar_confirmar(&resto) {
                Err(motivo) => presencia::uso(orden, motivo).salida_en(json, idioma),
                Ok((resto, false)) => de_una_tarea(orden, (json, idioma), |e| f(&resto, e, None)),
                Ok((resto, true)) => de_una_tarea(orden, (json, idioma), |e| {
                    con_confirmacion(e, |c| f(&resto, e, Some(c)))
                }),
            }
        }
        plan::NOMBRE => {
            let mut avisos = Vec::new();
            let s = de_una_tarea(plan::NOMBRE, (json, idioma), |e| {
                plan::orden(&resto, e, &mut avisos)
            });
            con_aviso(s, &[], &avisos, json, idioma)
        }
        // TASK-245: `--confirmar so` pide el camino confirmado; TASK-296:
        // `--confirmar github`, el remoto (ADR F11-3).
        plan::aprobar::NOMBRE => match presencia::sacar_confirmar_con(&resto, &CON_GITHUB) {
            Err(motivo) => presencia::uso(plan::aprobar::NOMBRE, motivo).salida_en(json, idioma),
            Ok((resto, None)) => de_una_tarea(plan::aprobar::NOMBRE, (json, idioma), |e| {
                plan::orden_approve(&resto, e)
            }),
            // TASK-246: una linea por tarea y, en un lote, la de cierre.
            Ok((resto, Some(presencia::Via::So))) => {
                de_varias(plan::aprobar::NOMBRE, (json, idioma), |e| {
                    con_confirmacion(e, |c| plan::orden_approve_confirmado(&resto, e, c))
                })
            }
            Ok((resto, Some(presencia::Via::Github))) => {
                orden_confirmar_github(plan::aprobar::NOMBRE, &resto).salida_en(json, idioma)
            }
        },
        revision::NOMBRE => de_una_tarea(revision::NOMBRE, (json, idioma), |e| {
            orden_review(&resto, e)
        }),
        terminar::NOMBRE => {
            let (resto, confirmar) = match presencia::sacar_confirmar_con(&resto, &CON_GITHUB) {
                Ok((resto, Some(presencia::Via::Github))) => {
                    return orden_confirmar_github(terminar::NOMBRE, &resto)
                        .salida_en(json, idioma);
                }
                // R1-ENRUTADO: sin comodin, quitar el brazo de `github` no
                // compila.
                Ok((resto, Some(presencia::Via::So))) => (resto, true),
                Ok((resto, None)) => (resto, false),
                Err(motivo) => {
                    return presencia::uso(terminar::NOMBRE, motivo).salida_en(json, idioma);
                }
            };
            let mut resumen = None;
            let mut s = de_una_tarea(terminar::NOMBRE, (json, idioma), |e| {
                con_plataforma(e, |r| {
                    let (i, x) = if confirmar {
                        con_confirmacion(e, |c| terminar::orden_confirmada(&resto, r, c))
                    } else {
                        terminar::orden(&resto, r)
                    };
                    resumen = x;
                    i
                })
            });
            if let Some(r) = resumen {
                r.poner_en(&mut s, json, idioma);
            }
            s
        }
        auto::NOMBRE => de_una_tarea(auto::NOMBRE, (json, idioma), |e| orden_auto(&resto, e)),
        lote::NOMBRE if resto.iter().any(|a| a == lote::INFORME) => {
            orden_lote_informe(&resto, json, idioma)
        }
        lote::NOMBRE => de_una_tarea(lote::NOMBRE, (json, idioma), |e| orden_lote(&resto, e)),
        release::NOMBRE => orden_release(&resto).salida_en(json, idioma),
        seleccion::orden::NOMBRE => orden_revisoras(&resto).salida_en(json, idioma),
        seleccion::carril::NOMBRE => orden_carril(&resto).salida_en(json, idioma),
        seleccion::orden::SELECCION => orden_seleccion(&resto).salida_en(json, idioma),
        hallazgos::orden::NOMBRE => hallazgos::orden::orden(&resto, json, idioma),
        estimacion::NOMBRE => orden_estimar(&resto, json, idioma),
        metricas::NOMBRE => orden_metricas(&resto, json, idioma),
        panel::NOMBRE => orden_panel(&resto, json, idioma),
        verificacion::ejecutar::NOMBRE => verificacion::ejecutar::orden(&resto, json, idioma),
        // TASK-292: tambien `confiar <clave> --confirmar so`.
        confianza::NOMBRE => {
            let i = match presencia::sacar_confirmar(&resto) {
                Err(motivo) => presencia::uso(orden, motivo),
                Ok((resto, false)) => confianza::orden(&resto, || {
                    let dir = tablero::carpeta_actual(confianza::NOMBRE)?;
                    resolver_quien(&dir, &git::Git::nuevo(), fecha::ahora())
                }),
                Ok((resto, true)) => match tablero::carpeta_actual(confianza::NOMBRE) {
                    Err(i) => i,
                    Ok(dir) => {
                        let g = git::Git::nuevo();
                        con_confirmacion_en((&dir, &g, fecha::ahora()), |c| {
                            confianza::orden_confirmada(&resto, &dir, c)
                        })
                    }
                },
            };
            let s = i.salida_en(json, idioma);
            let aviso = confianza::aviso_globs(&i, idioma_de_avisos(json, idioma))
                .filter(|_| s.codigo == 0);
            s.con_avisos(&aviso.into_iter().collect::<Vec<_>>(), json)
        }
        identidad::NOMBRE => {
            let i = orden_identidad(&resto);
            let aviso = identidad::aviso_sin_lista(&i, idioma_de_avisos(json, idioma));
            i.salida_en(json, idioma)
                .con_avisos(&aviso.into_iter().collect::<Vec<_>>(), json)
        }
        // F8-5: `--help` y `-h`, lo primero que teclea una persona nueva, son
        // `ayuda` con todo lo que lleve detras (`tc2 -h plan`).
        referencia::NOMBRE | "--help" | "-h" => referencia::orden(&resto, json, idioma),
        otro => uso_de_tc2(
            Mensaje::nuevo(&txt::ORDEN_DESCONOCIDA).con("orden", otro),
            idioma,
        ),
    }
}

/// Sin orden o con una que no existe: el mensaje con el uso global en stderr
/// y el codigo de `uso` (2, `contrato.rs`).
fn uso_de_tc2(m: Mensaje, idioma: Idioma) -> Salida {
    Salida {
        codigo: Resultado::Uso.codigo(),
        stdout: String::new(),
        stderr: format!("{}\n", m.con("uso", uso_global(idioma)).texto(idioma)),
    }
}

/// Uso global de `tc2`: une el uso de cada orden de la referencia (los
/// `USO_*` del catalogo, sin su prefijo «uso: »), sin reescribirlo.
fn uso_global(idioma: Idioma) -> String {
    let ordenes: Vec<&str> = referencia::entradas(idioma)
        .into_iter()
        .map(|e| e.uso)
        .collect();
    Mensaje::nuevo(&txt::USO)
        .con("ordenes", ordenes.join(" | tc2 "))
        .texto(idioma)
}

/// El aviso de titulos parecidos va a stderr con codigo 0: es la unica
/// excepcion a «diagnostico solo si falla» (F2-4b, D1). Por el mismo canal
/// van los `avisos` de `new` e `import` (dependencias descartadas, sprint 0;
/// TASK-120): solo para la persona, sin claves en el contrato.
fn con_aviso(
    s: Salida,
    parecidas: &[alta::Parecida],
    avisos: &[Mensaje],
    json: bool,
    idioma: Idioma,
) -> Salida {
    if s.codigo != 0 {
        return s;
    }
    let idioma = idioma_de_avisos(json, idioma);
    let textos: Vec<String> = alta::aviso_parecidas(parecidas, idioma)
        .into_iter()
        .chain(avisos.iter().map(|m| m.texto(idioma)))
        .collect();
    s.con_avisos(&textos, json)
}

/// El aviso de solape de `start` (F3-11) va a stderr con codigo 0, como el
/// de titulos parecidos: solo para la persona; el canal fiable son las
/// claves `solape*` de la linea y del JSON. Nunca cambia codigo ni stdout.
fn con_aviso_de_solape(
    s: Salida,
    solape: Option<&solape::Solape>,
    json: bool,
    idioma: Idioma,
) -> Salida {
    if s.codigo != 0 {
        return s;
    }
    let idioma = idioma_de_avisos(json, idioma);
    let textos: Vec<String> = solape
        .map(solape::Solape::avisos)
        .unwrap_or_default()
        .iter()
        .map(|a| a.texto(idioma))
        .collect();
    s.con_avisos(&textos, json)
}

/// Quita `--json` de donde este y dice si estaba. Contrato de todas las
/// ordenes (ADR F1-4 decision 4, adenda de TASK-168): `--json` vale en
/// cualquier posicion tras la orden y un valor literal `--json` (un titulo,
/// un mensaje, una ruta) no se puede pasar; una ruta asi va como `./--json`.
fn con_json(args: &[String]) -> (bool, Vec<String>) {
    let json = args.iter().any(|a| a == "--json");
    (
        json,
        args.iter().filter(|a| *a != "--json").cloned().collect(),
    )
}

/// `version [--json]`: con `--json`, exactamente `{version, protocolo,
/// target, sha256}` (ADR F1-14, punto 5); sin el, la linea de contrato.
fn orden_version(json: bool, args: &[String], idioma: Idioma) -> Salida {
    if !args.is_empty() {
        return Informe::nuevo(version::VERSION, Resultado::Uso)
            .con("motivo", "argumentos-de-mas")
            .diagnostico(&i18n::catalogo::actualizar::USO_VERSION)
            .salida_en(json, idioma);
    }
    let datos = version::ejecutable(version::VERSION).and_then(|exe| version::datos(&exe));
    match datos {
        Ok(d) if json => Salida {
            codigo: 0,
            stdout: format!("{}\n", d.json()),
            stderr: String::new(),
        },
        Ok(d) => version::informe(&d).salida_en(false, idioma),
        Err(i) => i.salida_en(json, idioma),
    }
}

/// Las dos operaciones Git publicas (ADR F1-4 D1a), en la carpeta actual.
fn orden_git(orden: &str, args: &[String]) -> Informe {
    let dir = match tablero::carpeta_actual(orden) {
        Ok(d) => d,
        Err(i) => return i,
    };
    let g = git::Git::nuevo();
    if orden == "guardar" {
        let Some((mensaje, rutas)) = args.split_first() else {
            return Informe::nuevo(orden, Resultado::Uso)
                .con("motivo", "sin-mensaje")
                .diagnostico(&txt::USO_GUARDAR);
        };
        let rutas: Vec<&str> = rutas.iter().map(String::as_str).collect();
        git::guardar(&g, &dir, mensaje, &rutas)
    } else if args.is_empty() {
        match base_de_la_rama_actual(&g, &dir, orden) {
            Ok(base) => git::actualizar_rama(&g, &dir, &base, &git::ESPERAS_PUSH),
            Err(i) => i,
        }
    } else {
        Informe::nuevo(orden, Resultado::Uso)
            .con("motivo", "argumentos-de-mas")
            .diagnostico(&txt::USO_ACTUALIZAR_RAMA)
    }
}

/// La base en `origin` de la rama actual de `dir` (F4-7): la de la tarea
/// de la rama de estado que tiene esa `rama:` ([`tarea::base_de`], la de su
/// lote si va en uno) y, sin rama de estado o sin tarea con esa rama, la del
/// prefijo. Un fallo al leer el estado falla cerrado: no se adivina la base.
fn base_de_la_rama_actual(
    g: &git::Git,
    dir: &std::path::Path,
    op: &str,
) -> Result<String, Informe> {
    let Some(rama) = git::rama_actual(g, dir, op)? else {
        // Sin rama, `actualizar-rama` lo rechaza con su motivo.
        return Ok(git::en_origin(tarea::base_de(None, "")));
    };
    let vista = match estado::leer(g, dir) {
        Ok(v) => v,
        Err(i) if i.valor("motivo") == Some("sin-rama-de-estado") => {
            return Ok(git::en_origin(tarea::base_de(None, &rama)));
        }
        Err(i) => return Err(i.renombrado(op)),
    };
    let leidas =
        estado::tareas(&vista, &estado::Estado::rutas(&vista)).map_err(|f| f.informe(op))?;
    let base = base_de_leidas(&leidas, &rama).map_err(|e| {
        let (motivo, id, diag) = match e {
            SinBase::Ilegible { id, error } => (
                "tarea-ilegible",
                id.clone(),
                Mensaje::nuevo(&i18n::catalogo::comun::TAREA_ILEGIBLE)
                    .con("id", id)
                    .con("error", error),
            ),
            SinBase::RamaEditada { id, declarada } => (
                "rama-editada",
                id.clone(),
                Mensaje::nuevo(&txt::RAMA_EDITADA)
                    .con("rama", rama.as_str())
                    .con("id", id)
                    .con("declarada", declarada),
            ),
        };
        Informe::nuevo(op, Resultado::Rechazada)
            .con("motivo", motivo)
            .con("id", id.as_str())
            .diagnostico(diag)
    })?;
    Ok(git::en_origin(tarea::base_de(base.as_deref(), &rama)))
}

/// Por que [`base_de_leidas`] no da la base de la rama: la tarea cuyo ID
/// lleva la rama no se entiende, o su `rama:` es otra.
#[derive(Debug, PartialEq, Eq)]
enum SinBase {
    Ilegible {
        id: String,
        error: String,
    },
    /// `declarada`: la `rama:` del `tarea.md` (vacia si no tiene).
    RamaEditada {
        id: String,
        declarada: String,
    },
}

/// La clave `base:` de la tarea de `leidas` cuya `rama:` es `rama`. Falla
/// cerrado en vez de caer a la base del prefijo si la tarea cuyo ID lleva
/// la rama (`<tipo>/task-nnn-...`) no se entiende (MEN-1 de la ronda 1 de
/// TASK-086) o, sin ninguna tarea con esa `rama:`, la suya es otra (la rama
/// se edito a mano; arrastre de TASK-039).
fn base_de_leidas(leidas: &[estado::Leida], rama: &str) -> Result<Option<String>, SinBase> {
    let nombre = rama.split_once('/').map_or("", |(_, n)| n);
    let es_de_la_rama = |id: &str| nombre.starts_with(&format!("{}-", id.to_lowercase()));
    let mut editada = None;
    for (ruta, d) in leidas {
        match d {
            Ok(tarea::Documento::Formato2(t, _)) if t.rama.as_deref() == Some(rama) => {
                return Ok(t.base.clone());
            }
            Ok(tarea::Documento::Formato2(t, _)) if es_de_la_rama(&t.id) => {
                editada.get_or_insert_with(|| SinBase::RamaEditada {
                    id: t.id.clone(),
                    declarada: t.rama.clone().unwrap_or_default(),
                });
            }
            Ok(_) => {}
            Err(e) => {
                let id = ruta.split('/').next().unwrap_or_default();
                if es_de_la_rama(id) {
                    return Err(SinBase::Ilegible {
                        id: id.to_owned(),
                        error: e.to_string(),
                    });
                }
            }
        }
    }
    editada.map_or(Ok(None), Err)
}

/// `identidad [--json]` (F2-13) en la carpeta actual, con el terminal y los
/// tokens del proceso.
fn orden_identidad(args: &[String]) -> Informe {
    use std::io::IsTerminal;
    let dir = match tablero::carpeta_actual(identidad::NOMBRE) {
        Ok(d) => d,
        Err(i) => return i,
    };
    let g = git::Git::nuevo();
    identidad::orden(
        args,
        identidad::Entorno {
            dir: &dir,
            git: &g,
            tty: std::io::stdin().is_terminal(),
            credenciales: plataforma::de_entorno(),
            ahora: fecha::ahora(),
        },
    )
}

/// Una orden sobre una tarea (`start`, F3-6; `descartar`, `pausa` y
/// `reanudar`, F3-7; `liberar` y `reasignar`, F3-10; `plan`, F4-1;
/// `approve`, F4-2) en la carpeta actual:
/// quien la lanza sale de
/// [`identidad::resolver`] con el terminal y los tokens del proceso.
///
/// Si la transicion sale bien, refresca el progreso en vivo de la tarea
/// (F3-12): [`progreso::refrescar`], o [`progreso::quitar`] tras
/// `descartar`, `liberar` y `reasignar`. Un fallo ahi no cambia la
/// transicion: la linea gana `progreso=no-escrito` y stderr un aviso, con el
/// mismo codigo.
fn de_una_tarea(
    nombre: &str,
    (json, idioma): (bool, Idioma),
    orden: impl FnOnce(&toma::Entorno<'_>) -> Informe,
) -> Salida {
    de_varias(nombre, (json, idioma), |e| vec![orden(e)])
}

/// Si la orden `nombre` borra el progreso de su tarea en vez de refrescarlo:
/// `descartar`, `liberar` y `reasignar` (la tarea deja de ser de quien la
/// llevaba). Aparte para probarlo sin el binario (TASK-286: `reasignar` del
/// agente ya no llega a escribir).
fn quita_el_progreso(nombre: &str) -> bool {
    [ciclo::DESCARTAR, ciclo::LIBERAR, ciclo::REASIGNAR].contains(&nombre)
}

/// [`de_una_tarea`] de una orden que da una linea por tarea (el lote de
/// `approve --confirmar so`, TASK-246): cada informe con su progreso, en
/// orden, y el codigo de salida del ultimo (el cierre del lote).
fn de_varias(
    nombre: &str,
    (json, idioma): (bool, Idioma),
    orden: impl FnOnce(&toma::Entorno<'_>) -> Vec<Informe>,
) -> Salida {
    let dir = match tablero::carpeta_actual(nombre) {
        Ok(d) => d,
        Err(i) => return i.salida_en(json, idioma),
    };
    let g = git::Git::nuevo();
    let ahora = fecha::ahora();
    let informes = transicion(&dir, &g, ahora, orden);
    let mut total: Option<Salida> = None;
    for i in informes {
        // `start` que publico la toma (`estado=`) ya escribio el progreso con
        // lo que calculo dentro (un solo `git log` y una sola lectura de
        // todos los `tarea.md`, R1-05 y R1-06 de TASK-083).
        let hecho = nombre == toma::NOMBRE && i.valor("estado").is_some();
        let s = con_progreso(i, |id| {
            if hecho {
                Ok(progreso::Refresco::Escrito)
            } else if quita_el_progreso(nombre) {
                progreso::quitar(&g, &dir, id)
            } else {
                progreso::refrescar(&g, &dir, id, ahora)
            }
        })
        .salida(json, idioma);
        total = Some(match total {
            None => s,
            Some(t) => Salida {
                codigo: s.codigo,
                stdout: t.stdout + &s.stdout,
                stderr: t.stderr + &s.stderr,
            },
        });
    }
    total.unwrap_or_else(|| Informe::nuevo(nombre, Resultado::Error).salida_en(json, idioma))
}

/// El informe de una transicion y, si fallo el refresco del progreso, el
/// aviso para stderr.
struct ConProgreso {
    informe: Informe,
    aviso: Option<Mensaje>,
}

impl ConProgreso {
    fn salida(self, json: bool, idioma: Idioma) -> Salida {
        let ia = idioma_de_avisos(json, idioma);
        let avisos: Vec<String> = self.aviso.iter().map(|a| a.texto(ia)).collect();
        self.informe
            .salida_en(json, idioma)
            .con_avisos(&avisos, json)
    }
}

/// Refresca el progreso de la tarea (`id=` de la linea) si la transicion
/// salio bien; un fallo de `refrescar` no toca el resultado. Si la propia
/// transicion ya dice `progreso=no-escrito` (`start`), solo el aviso.
fn con_progreso(
    i: Informe,
    refrescar: impl FnOnce(&str) -> Result<progreso::Refresco, String>,
) -> ConProgreso {
    let aviso = |id: &str, e: &str| {
        Some(
            Mensaje::nuevo(&i18n::catalogo::progreso::AVISO_NO_ESCRITO)
                .con("id", id)
                .con("error", tablero::sanear(e, 200)),
        )
    };
    let id = match i.valor("id") {
        Some(id) if i.resultado.es_exito() => id.to_owned(),
        _ => {
            return ConProgreso {
                informe: i,
                aviso: None,
            };
        }
    };
    if i.valor(progreso::CLAVE) == Some(progreso::NO_ESCRITO) {
        return ConProgreso {
            aviso: aviso(&id, "escritura"),
            informe: i,
        };
    }
    match refrescar(&id) {
        Ok(progreso::Refresco::EscritoSinAnterior) => ConProgreso {
            informe: i.con(progreso::CLAVE, progreso::SIN_ANTERIOR),
            aviso: None,
        },
        Ok(_) => ConProgreso {
            informe: i,
            aviso: None,
        },
        Err(e) => ConProgreso {
            informe: i.con(progreso::CLAVE, progreso::NO_ESCRITO),
            aviso: aviso(&id, &e),
        },
    }
}

/// Quien lanza la orden en `dir`: la terminal del proceso y los tokens de su
/// entorno, resueltos por [`identidad::resolver`].
fn resolver_quien(dir: &std::path::Path, g: &git::Git, ahora: u64) -> git::Paso<identidad::Quien> {
    use std::io::IsTerminal;
    resolver_quien_con(
        (dir, g, ahora),
        plataforma::de_entorno(),
        std::io::stdin().is_terminal(),
    )
}

/// [`resolver_quien`] con unas `credenciales` y un `tty` dados: el camino
/// confirmado (TASK-245) lo llama con el token leido tras el gesto y
/// `tty=true`, solo en el proceso que acaba de recibir la confirmacion.
fn resolver_quien_con(
    (dir, g, ahora): (&std::path::Path, &git::Git, u64),
    credenciales: Box<dyn plataforma::Credenciales>,
    tty: bool,
) -> git::Paso<identidad::Quien> {
    identidad::resolver(identidad::Entorno {
        dir,
        git: g,
        tty,
        credenciales,
        ahora,
    })
}

/// Quien es tras el gesto del camino confirmado (TASK-245): siempre
/// [`resolver_quien_con`] con `tty=true`, aunque el proceso no tenga
/// terminal (la accion del panel lanza el hijo sin ella). Con terminal,
/// [`identidad::resolver`] trae antes la rama base y la lista de personas es
/// la de ahora; con `false` valdria una lista vieja del clon (H3 de la
/// revision de TASK-245, corregido en TASK-257).
fn resolver_tras_el_gesto(
    (dir, g, ahora): (&std::path::Path, &git::Git, u64),
    credenciales: Box<dyn plataforma::Credenciales>,
) -> git::Paso<identidad::Quien> {
    resolver_quien_con((dir, g, ahora), credenciales, true)
}

/// La confirmacion real de `approve` y `finish` (TASK-245), de `criterios`
/// y `ronda-extra` (TASK-261) y de `liberar`, `reasignar`, `dependencias` y
/// `approve --pedir-cambios` (TASK-291), con `--confirmar so`: la firma del desafio
/// con la clave de `user.signingkey` por el `ssh-keygen` del sistema (ruta
/// absoluta), el token de `gh auth token` y quien es por
/// [`resolver_tras_el_gesto`]. Ni el confirmador ni la fuente del token los
/// elige una variable de entorno; `gh` si sale del `PATH` (H4 de TASK-245,
/// descartado en TASK-257: el token se lee solo tras el gesto y pasa por
/// [`identidad::exigir_persona`], y un `gh` del `PATH` solo puede dar un
/// token que el propio usuario ya tiene, A5 del ADR F11-1). El cerrojo de la
/// confirmacion vive en la raiz de datos del usuario (TASK-266).
fn con_confirmacion<T>(
    e: &toma::Entorno<'_>,
    f: impl FnOnce(&presencia::Confirmacion<'_>) -> T,
) -> T {
    con_confirmacion_en((e.dir, e.git, e.ahora), f)
}

/// [`con_confirmacion`] en la carpeta `dir` con `g` y la hora `ahora`, sin
/// entorno de tarea: el de los verbos de repo (`confiar`, `init` y
/// `actualizar --plan`, TASK-292).
fn con_confirmacion_en<T>(
    (dir, g, ahora): (&std::path::Path, &git::Git, u64),
    f: impl FnOnce(&presencia::Confirmacion<'_>) -> T,
) -> T {
    let carpeta = entorno_de_variables().raiz_de_datos();
    let firma = presencia::FirmaSsh::del_sistema(g, dir);
    let resolver =
        |c: Box<dyn plataforma::Credenciales>| resolver_tras_el_gesto((dir, g, ahora), c);
    let fuente = presencia::GhAuthToken { git: g, dir };
    f(&presencia::Confirmacion {
        confirmador: &firma,
        fuente: &fuente,
        resolver: &resolver,
        carpeta_usuario: carpeta.as_deref(),
    })
}

/// La transicion en `dir`, con quien la lanza resuelto por
/// [`identidad::resolver`].
fn transicion<T>(
    dir: &std::path::Path,
    g: &git::Git,
    ahora: u64,
    orden: impl FnOnce(&toma::Entorno<'_>) -> T,
) -> T {
    let quien = || resolver_quien(dir, g, ahora);
    let e = toma::Entorno {
        dir,
        git: g,
        quien: &quien,
        catalogo: &catalogo,
        ahora,
    };
    orden(&e)
}

/// `review [--json] TASK-NNN` (F6-2): el entorno de `start` mas el
/// adaptador de la plataforma de `origin` (la deteccion de `start`, la lista
/// de personas de la base y los tokens o la App del agente del proceso);
/// `review` le pide siempre con el rol de agente.
fn orden_review(args: &[String], e: &toma::Entorno<'_>) -> Informe {
    con_plataforma(e, |r| revision::orden(args, r))
}

/// `auto [--json] TASK-NNN` (F4-4): con el entorno de `review`.
fn orden_auto(args: &[String], e: &toma::Entorno<'_>) -> Informe {
    con_plataforma(e, |r| auto::orden(args, r))
}

/// `lote [--json] ... --nombre <n>` (F4-7): con el entorno de `review`, como
/// `auto`, y nunca con la credencial de la persona en el entorno (D2a de
/// F1-16, mientras A5 siga abierto).
fn orden_lote(args: &[String], e: &toma::Entorno<'_>) -> Informe {
    if lote::con_credencial_de_persona(|v| std::env::var(v).ok()) {
        return Informe::nuevo(lote::NOMBRE, Resultado::Rechazada)
            .con("motivo", "credencial-de-persona")
            .diagnostico(&i18n::catalogo::lote::CREDENCIAL_DE_PERSONA);
    }
    con_plataforma(e, |r| lote::orden(args, r))
}

/// `lote --informe ...` (TASK-087e) en la carpeta actual: solo lectura, sin
/// la guarda de la credencial de la persona (D-e2) ni el progreso de las
/// transiciones. Sin `--json` y con exito, el informe va detras de la linea
/// de contrato (como `estimar`).
fn orden_lote_informe(args: &[String], json: bool, idioma: Idioma) -> Salida {
    let dir = match tablero::carpeta_actual(lote::NOMBRE) {
        Ok(d) => d,
        Err(i) => return i.salida_en(json, idioma),
    };
    let g = git::Git::nuevo();
    let mut texto = None;
    let i = transicion(&dir, &g, fecha::ahora(), |e| {
        con_plataforma(e, |r| {
            let (i, t) = lote::orden_informe(args, r);
            texto = t;
            i
        })
    });
    let mut s = i.salida_en(json, idioma);
    if let (false, true, Some(t)) = (json, i.resultado.es_exito(), texto) {
        s.stdout.push_str(&t);
    }
    s
}

/// `release [--json] vX.Y.Z` (F7-3) en la carpeta actual: sin tarea, con el
/// entorno de `review` (como `lote --informe`).
fn orden_release(args: &[String]) -> Informe {
    let dir = match tablero::carpeta_actual(release::NOMBRE) {
        Ok(d) => d,
        Err(i) => return i,
    };
    let g = git::Git::nuevo();
    transicion(&dir, &g, fecha::ahora(), |e| {
        con_plataforma(e, |r| release::orden(args, r))
    })
}

/// El entorno de `review` sobre el de `e`, con el adaptador de la
/// plataforma de `origin`.
fn con_plataforma(
    e: &toma::Entorno<'_>,
    orden: impl FnOnce(&revision::Entorno<'_>) -> Informe,
) -> Informe {
    let conectar = || -> plataforma::Paso<Box<dyn plataforma::Plataforma>> {
        let credenciales = plataforma::de_entorno();
        let destino = identidad::destino_de(e.git, e.dir, &credenciales.hosts_api())?;
        let personas = identidad::personas_de_base(e.git, e.dir)?;
        identidad::adaptador(destino, credenciales, personas)
    };
    let claude = dir_claude();
    orden(&revision::Entorno {
        base: e,
        conectar: &conectar,
        esperas: &git::ESPERAS_PUSH,
        claude: claude.as_deref(),
    })
}

/// La carpeta de Claude Code (`CLAUDE_CONFIG_DIR` o `~/.claude`), solo para
/// leer el inventario (F3-9, F6-3).
pub(crate) fn dir_claude() -> Option<std::path::PathBuf> {
    entorno_de_variables().dir_claude()
}

/// El [`instalacion::Entorno`] de las variables del proceso, sin ejecutable
/// (para leer carpetas: la de Claude Code y la raiz de datos del usuario).
fn entorno_de_variables() -> instalacion::Entorno {
    instalacion::Entorno::de_variables(
        instalacion::Sistema::actual(),
        std::path::PathBuf::new(),
        std::process::id(),
        |k| std::env::var(k).ok(),
    )
}

/// `revisoras [--json] ...` (F6-3) en la carpeta actual: la entrada
/// estandar para `--rutas -`.
fn orden_revisoras(args: &[String]) -> Informe {
    let dir = match tablero::carpeta_actual(seleccion::orden::NOMBRE) {
        Ok(d) => d,
        Err(i) => return i,
    };
    let g = git::Git::nuevo();
    let claude = dir_claude();
    // Con tope: la orden falla si pasa, como con fichero.
    let stdin = || lectura::texto_acotado_lossy(std::io::stdin(), seleccion::orden::TOPE_RUTAS);
    seleccion::orden::orden(
        args,
        &seleccion::orden::Entorno {
            dir: &dir,
            git: &g,
            claude: claude.as_deref(),
            stdin: &stdin,
        },
    )
}

/// `carril [--json] ...` (TASK-180a) en la carpeta actual, con la entrada
/// estandar para `--rutas -` (con el mismo tope que `revisoras`).
fn orden_carril(args: &[String]) -> Informe {
    let dir = match tablero::carpeta_actual(seleccion::carril::NOMBRE) {
        Ok(d) => d,
        Err(i) => return i,
    };
    let g = git::Git::nuevo();
    let stdin = || lectura::texto_acotado_lossy(std::io::stdin(), seleccion::orden::TOPE_RUTAS);
    seleccion::carril::orden(
        args,
        &seleccion::carril::Entorno {
            dir: &dir,
            git: &g,
            stdin: &stdin,
        },
    )
}

/// `seleccion [--json] ...` (F4-6) en la carpeta actual.
fn orden_seleccion(args: &[String]) -> Informe {
    let dir = match tablero::carpeta_actual(seleccion::orden::SELECCION) {
        Ok(d) => d,
        Err(i) => return i,
    };
    let g = git::Git::nuevo();
    let claude = dir_claude();
    let stdin = || Ok(Some(String::new()));
    seleccion::orden::orden_seleccion(
        args,
        &seleccion::orden::Entorno {
            dir: &dir,
            git: &g,
            claude: claude.as_deref(),
            stdin: &stdin,
        },
    )
}

/// `estimar [--json] [TASK-NNN | --error TASK-NNN]` (F3-13) en la carpeta
/// actual. Sin `--json` y con exito, la linea para la persona va detras de
/// la de contrato (como mucho 5 lineas, F1-4 decision 4).
fn orden_estimar(args: &[String], json: bool, idioma: Idioma) -> Salida {
    let dir = match tablero::carpeta_actual(estimacion::NOMBRE) {
        Ok(d) => d,
        Err(i) => return i.salida_en(json, idioma),
    };
    let g = git::Git::nuevo();
    let e = estimacion::Entorno {
        dir: &dir,
        git: &g,
        catalogo: &catalogo,
        ahora: fecha::ahora(),
    };
    let (i, linea) = estimacion::orden(args, &e);
    let mut s = i.salida_en(json, idioma);
    if let (false, true, Some(l)) = (json, i.resultado.es_exito(), linea) {
        s.stdout.push_str(&l);
        s.stdout.push('\n');
    }
    s
}

/// `metricas [--json] [--por-version] [--hasta AAAA-MM-DD] [--repo DIR]...`
/// (F8-1) en la carpeta actual (solo lectura).
fn orden_metricas(args: &[String], json: bool, idioma: Idioma) -> Salida {
    let dir = match tablero::carpeta_actual(metricas::NOMBRE) {
        Ok(d) => d,
        Err(i) => return i.salida_en(json, idioma),
    };
    metricas::orden(args, json, idioma, &dir, &git::Git::nuevo())
}

/// `panel --json` (F11-2) en la carpeta actual (solo lectura).
fn orden_panel(args: &[String], json: bool, idioma: Idioma) -> Salida {
    let dir = match tablero::carpeta_actual(panel::NOMBRE) {
        Ok(d) => d,
        Err(i) => return i.salida_en(json, idioma),
    };
    panel::orden(args, json, idioma, &dir, &git::Git::nuevo())
}

/// `status` o `board` (F3-5), o `espejo` (F8-4), en la carpeta actual.
fn orden_tablero(orden: &str, args: &[String], json: bool, idioma: Idioma) -> Salida {
    let dir = match tablero::carpeta_actual(orden) {
        Ok(d) => d,
        Err(i) => return i.salida_en(json, idioma),
    };
    let g = git::Git::nuevo();
    let conectar = tablero::conectar_produccion(&g, &dir);
    let e = tablero::Entorno {
        dir: &dir,
        git: &g,
        conectar: &conectar,
    };
    match orden {
        tablero::STATUS => tablero::orden_status(args, json, idioma, &e),
        espejo::NOMBRE => espejo::orden(args, json, idioma, &e),
        _ => tablero::orden_board(args, json, idioma, &e),
    }
}

/// `doctor [--json]` (F3-8) en la carpeta actual, con la plataforma de
/// produccion (la misma deteccion y los mismos tokens que `board`).
fn orden_doctor(args: &[String], json: bool, idioma: Idioma) -> Salida {
    let dir = match tablero::carpeta_actual(doctor::NOMBRE) {
        Ok(d) => d,
        Err(i) => return i.salida_en(json, idioma),
    };
    let g = git::Git::nuevo();
    let conectar = tablero::conectar_produccion(&g, &dir);
    let claude = dir_claude();
    let e = doctor::Entorno {
        dir: &dir,
        git: &g,
        conectar: &conectar,
        claude: claude.as_deref(),
        hello: lector_hello(presencia::disponible(cfg!(windows))),
        credenciales: lector_credenciales(presencia::disponible(cfg!(windows))),
    };
    doctor::orden(args, json, idioma, &e)
}

/// El detector de credenciales de persona de `doctor` y de `--confirmar
/// github` (TASK-296): como [`lector_hello`], solo donde hay confirmacion
/// del SO; fuera, `None` y ningun hallazgo `entorno credenciales-persona`.
fn lector_credenciales(es_windows: bool) -> Option<&'static dyn credenciales_persona::Sondas> {
    es_windows
        .then_some(&credenciales_persona::SondasDelSistema as &dyn credenciales_persona::Sondas)
}

/// Las vias de `--confirmar` de `approve` y `finish` (D6 de TASK-296); las
/// demas ordenes solo admiten `so` ([`presencia::sacar_confirmar`]).
const CON_GITHUB: [presencia::Via; 2] = [presencia::Via::So, presencia::Via::Github];

/// `approve|finish ... --confirmar github` (TASK-296, D7 del plan): fuera de
/// Windows, `confirmacion-no-disponible` sin lanzar nada; despues el host de
/// `origin`, el detector de credenciales de persona (antes de validar los
/// argumentos de la tarea: falla cerrado sin crear nada en la plataforma) y,
/// solo sin credenciales, pedir, que hasta T-C (TASK-299) es
/// [`credenciales_persona::no_disponible`].
fn orden_confirmar_github(op: &str, args: &[String]) -> Informe {
    let ids: Vec<&str> = args
        .iter()
        .map(String::as_str)
        .filter(|a| a.starts_with("TASK-"))
        .collect();
    let ids = if ids.is_empty() {
        "-".to_owned()
    } else {
        ids.join(",")
    };
    let Some(sondas) = lector_credenciales(presencia::disponible(cfg!(windows))) else {
        return credenciales_persona::no_disponible(op, &ids);
    };
    let dir = match tablero::carpeta_actual(op) {
        Ok(d) => d,
        Err(i) => return i,
    };
    let host = match presencia::host_de_origin(&git::Git::nuevo(), &dir, op) {
        Ok(h) => h,
        Err(i) => return i,
    };
    credenciales_persona::confirmar_github(op, &ids, sondas, &host, &mut || {
        credenciales_persona::no_disponible(op, &ids)
    })
}

/// El lector de Windows Hello de `doctor` (TASK-257): solo donde hay
/// confirmacion del SO ([`presencia::disponible`]); fuera, `None` y ningun
/// hallazgo `entorno hello` (D5).
fn lector_hello(es_windows: bool) -> Option<&'static dyn doctor::hello::Biometria> {
    es_windows.then_some(&doctor::hello::BiometriaDelSistema as &dyn doctor::hello::Biometria)
}

/// Catalogo de produccion: reconstruye las operaciones de la rama de estado
/// desde su anotacion. Las operaciones nuevas se anaden aqui.
fn catalogo(anotacion: &str) -> Option<Box<dyn estado::Operacion>> {
    alta::desde_anotacion(anotacion)
        .or_else(|| roadmap::desde_anotacion(anotacion))
        .or_else(|| toma::desde_anotacion(anotacion))
        .or_else(|| ciclo::desde_anotacion(anotacion))
        .or_else(|| revision::desde_anotacion(anotacion))
}

/// `new "<titulo>" [campos de RF-01]`: alta de una tarea con su ID reservado
/// por el push de la rama de estado (F2-4). Sale `new ok id=TASK-NNN
/// rama=... [parecidas=...]`; las tareas abiertas parecidas quedan ademas en
/// `parecidas` para el aviso. Un enunciado que no esta listo o una
/// dependencia que no existe es `uso` sin escribir nada (TASK-029).
fn orden_new(
    args: &[String],
    parecidas: &mut Vec<alta::Parecida>,
    avisos: &mut Vec<Mensaje>,
) -> Informe {
    let entrada = match alta::entrada_de_args(args) {
        Ok(e) => e,
        Err(i) => return i,
    };
    let dir = match tablero::carpeta_actual(alta::NOMBRE) {
        Ok(d) => d,
        Err(i) => return i,
    };
    let g = git::Git::nuevo();
    let ocupados = match alta::ocupados_de(&g, &dir, alta::NOMBRE) {
        Ok(o) => o,
        Err(i) => return i,
    };
    // La historia de `develop` para la estimacion (F3-13), tambien antes.
    let op = alta::Alta::con_entrada(entrada)
        .con_ocupados(ocupados)
        .con_commits(estimacion::commits_de(&g, &dir));
    let mut i = roadmap::transaccion_con_roadmap(&g, &dir, &catalogo, &op).renombrado(alta::NOMBRE);
    alta::referencia_a_uso(&mut i);
    if i.resultado == Resultado::Ok
        && let (Some(id), Some(rama)) = (op.id(), op.rama())
    {
        i.claves
            .insert(0, ("id".to_owned(), contrato::Valor::Texto(id)));
        i.claves
            .insert(1, ("rama".to_owned(), contrato::Valor::Texto(rama)));
        *parecidas = op.parecidas();
        if !parecidas.is_empty() {
            let ids = parecidas.iter().map(|p| p.id.clone()).collect();
            i.claves
                .insert(2, ("parecidas".to_owned(), contrato::Valor::Lista(ids)));
        }
        i = estimacion::con_claves(i, op.estimacion().as_ref());
        // Si el `git log` fallo, `historia=sin-log` (R1-04), como `start`.
        i = estimacion::con_historia(i, op.commits());
        avisos.extend(alta::aviso_descartadas(&op.descartadas()));
    }
    i
}

#[cfg(test)]
mod tests {
    use super::*;

    /// T2.3 (TASK-257): `doctor` lleva lector de Windows Hello solo donde
    /// hay confirmacion del SO.
    #[test]
    fn t257_doctor_mira_hello_solo_en_windows() {
        assert!(lector_hello(false).is_none());
        assert!(lector_hello(true).is_some());
        // TASK-296: el detector de credenciales de persona, igual.
        assert!(lector_credenciales(false).is_none());
        assert!(lector_credenciales(true).is_some());
    }

    /// R1-ENRUTADO (TASK-296): `approve` y `finish` con `--confirmar
    /// github` van por [`orden_confirmar_github`] (el detector, o fuera de
    /// Windows `confirmacion-no-disponible`), no por el camino `so` ni el de
    /// terminal, que sin tarea darian `uso`. Solo lectura: el detector no
    /// escribe nada.
    #[test]
    fn t296_approve_y_finish_con_github_van_por_el_detector() {
        for op in [plan::aprobar::NOMBRE, terminar::NOMBRE] {
            let s = ejecutar([op, "--confirmar", "github"]);
            let linea = s.stdout.lines().next().unwrap_or_default();
            assert!(
                [
                    format!("{op} rechazada motivo={}", credenciales_persona::MOTIVO),
                    format!("{op} rechazada motivo=confirmacion-no-disponible"),
                ]
                .iter()
                .any(|p| linea.starts_with(p.as_str())),
                "{op}: {linea}"
            );
            assert_eq!(s.codigo, 3, "{op}");
        }
    }

    /// T3.1 (TASK-257, H3 de TASK-245): tras el gesto se resuelve con
    /// terminal, que trae antes la rama base de `origin` (un `git fetch` en
    /// el registro del puerto), aunque el proceso no tenga terminal.
    #[test]
    fn t257_resolver_tras_el_gesto_va_con_terminal() -> git::prueba::R<()> {
        let raiz = git::prueba::carpeta("t257-tras-el-gesto")?;
        git::prueba::aislar(&raiz)?;
        git::prueba::sh(&raiz, &raiz, &["init", "-q", "--bare", "origen.git"])?;
        git::prueba::sh(&raiz, &raiz, &["init", "-q", "-b", "develop", "clon"])?;
        let clon = raiz.join("clon");
        let origen = raiz.join("origen.git");
        let url = origen.to_str().ok_or("ruta no UTF-8")?;
        git::prueba::sh(&raiz, &clon, &["remote", "add", "origin", url])?;
        git::prueba::sh(
            &raiz,
            &clon,
            &["commit", "-q", "--allow-empty", "-m", "uno"],
        )?;
        git::prueba::sh(&raiz, &clon, &["push", "-q", "origin", "develop"])?;
        let g = git::Git::nuevo().con_entorno(git::prueba::entorno(&raiz));
        // Sin plataforma reconocible acaba en error; importa lo que lanzo.
        let _ = resolver_tras_el_gesto(
            (&clon, &g, 0),
            Box::new(plataforma::CredencialesFijas::nuevas()),
        );
        let registro = g.registro();
        assert!(
            registro.iter().any(|l| l.starts_with("git fetch")),
            "{registro:?}"
        );
        Ok(())
    }

    /// TASK-286 (D4): `descartar`, `liberar` y `reasignar` borran el progreso
    /// de la tarea; el resto de ordenes de una tarea lo refrescan.
    #[test]
    fn quita_el_progreso_solo_al_soltar_la_tarea() {
        for nombre in [ciclo::DESCARTAR, ciclo::LIBERAR, ciclo::REASIGNAR] {
            assert!(quita_el_progreso(nombre), "{nombre}");
        }
        for nombre in [toma::NOMBRE, ciclo::REPLANIFICAR, "review", "pausa", "x"] {
            assert!(!quita_el_progreso(nombre), "{nombre}");
        }
    }

    /// MEN-1 de la ronda 1 de TASK-086: la base de la rama actual es la
    /// `base:` de la tarea con esa `rama:`; sin tarea, `None` (el prefijo);
    /// con el `tarea.md` de la tarea de la rama ilegible, error (no se cae a
    /// `develop`), y uno ilegible de otra tarea no molesta.
    #[test]
    fn base_de_leidas_falla_cerrado() {
        let mut t = tarea::Tarea::nueva("TASK-002", "Dos", "2026-11-30");
        t.rama = Some("fix/task-002-dos".to_owned());
        t.base = Some("lote/noche".to_owned());
        let bien = tarea::Documento::Formato2(t, tarea::Cuerpo::plantilla());
        let roto = || tarea::leer("---\nroto\n");
        assert!(roto().is_err());
        let leidas: Vec<estado::Leida> = vec![
            ("TASK-001/tarea.md".to_owned(), roto()),
            ("TASK-002/tarea.md".to_owned(), Ok(bien)),
        ];
        assert_eq!(
            base_de_leidas(&leidas, "fix/task-002-dos"),
            Ok(Some("lote/noche".to_owned()))
        );
        assert_eq!(base_de_leidas(&leidas, "fix/task-009-x"), Ok(None));
        let r = base_de_leidas(&leidas, "feature/task-001-uno");
        assert!(matches!(r, Err(SinBase::Ilegible { id, .. }) if id == "TASK-001"));
    }

    /// Arrastre de TASK-039 (Parte a de TASK-087a): si la rama lleva el ID
    /// de una tarea cuya `rama:` es otra (rama editada a mano), error en vez
    /// de caer a `develop`; si otra tarea si tiene esa `rama:`, manda esa.
    #[test]
    fn base_de_leidas_rama_editada_falla_cerrado() {
        let tarea_con = |id: &str, rama: Option<&str>| {
            let mut t = tarea::Tarea::nueva(id, "Una", "2026-12-01");
            t.rama = rama.map(str::to_owned);
            t.base = Some("lote/noche".to_owned());
            tarea::Documento::Formato2(t, tarea::Cuerpo::plantilla())
        };
        let leidas: Vec<estado::Leida> = vec![
            (
                "TASK-001/tarea.md".to_owned(),
                Ok(tarea_con("TASK-001", Some("feature/task-001-uno"))),
            ),
            (
                "TASK-002/tarea.md".to_owned(),
                Ok(tarea_con("TASK-002", None)),
            ),
        ];
        assert_eq!(
            base_de_leidas(&leidas, "feature/task-001-uno-bis"),
            Err(SinBase::RamaEditada {
                id: "TASK-001".to_owned(),
                declarada: "feature/task-001-uno".to_owned(),
            })
        );
        assert_eq!(
            base_de_leidas(&leidas, "fix/task-002-dos"),
            Err(SinBase::RamaEditada {
                id: "TASK-002".to_owned(),
                declarada: String::new(),
            })
        );
        assert_eq!(
            base_de_leidas(&leidas, "feature/task-001-uno"),
            Ok(Some("lote/noche".to_owned()))
        );
        assert_eq!(base_de_leidas(&leidas, "fix/task-009-x"), Ok(None));
    }

    #[test]
    fn new_sin_titulo_o_con_salto_de_linea_es_uso() {
        for (args, motivo) in [
            (vec!["new"], "sin-titulo"),
            (vec!["new", "--json"], "sin-titulo"),
            (vec!["new", "a", "b"], "argumentos-de-mas"),
            (vec!["new", "a\tb"], "titulo-invalido"),
            (vec!["new", "linea\notra"], "titulo-invalido"),
            (vec!["new", "  "], "titulo-invalido"),
        ] {
            let s = ejecutar(&args);
            assert_eq!(s.codigo, 2, "{args:?}");
            assert!(s.stdout.contains(motivo), "{args:?}: {}", s.stdout);
        }
    }

    #[test]
    fn version_corta_y_larga() {
        for a in ["--version", "-V"] {
            let s = ejecutar([a]);
            assert_eq!(s.codigo, 0);
            assert_eq!(s.stdout, format!("tc2 {VERSION}\n"));
        }
    }

    /// TASK-027, criterio 4: `version --json` da exactamente las cuatro
    /// claves del ADR F1-14 (punto 5), con el sha256 del ejecutable.
    #[test]
    fn version_json_exactamente_version_protocolo_target_sha256() {
        let s = ejecutar(["version", "--json"]);
        assert_eq!((s.codigo, s.stderr.as_str()), (0, ""));
        let v: serde_json::Value = serde_json::from_str(&s.stdout).unwrap_or_default();
        let claves: Vec<&str> = v
            .as_object()
            .map(|o| o.keys().map(String::as_str).collect())
            .unwrap_or_default();
        let mut ordenadas = claves.clone();
        ordenadas.sort_unstable();
        assert_eq!(ordenadas, ["protocolo", "sha256", "target", "version"]);
        assert_eq!(v["version"], VERSION);
        assert_eq!(v["protocolo"], PROTOCOLO);
        let alias = distribucion::Target::actual().map(|t| t.alias);
        assert_eq!(v["target"].as_str(), alias);
        let exe = std::env::current_exe().unwrap_or_default();
        let bytes = std::fs::read(exe).unwrap_or_default();
        assert_eq!(v["sha256"], distribucion::sha256::hex(&bytes));
        assert_eq!(s.stdout.lines().count(), 1);
        // Sin --json, la linea de contrato con las mismas claves.
        let l = ejecutar(["version"]);
        assert_eq!(l.codigo, 0);
        assert!(l.stdout.starts_with(&format!(
            "version ok version={VERSION} protocolo={PROTOCOLO} target="
        )));
        assert_eq!(ejecutar(["version", "de-mas"]).codigo, 2);
    }

    /// TASK-027, criterio 5: un rango que no incluye el protocolo sale
    /// `rechazada` (3) con el motivo y el arreglo, en los dos idiomas.
    #[test]
    fn compatible_fuera_de_rango_es_rechazada_con_el_arreglo() {
        let fuera = format!("{}-{}", PROTOCOLO + 1, PROTOCOLO + 2);
        let es = ejecutar_en(Idioma::Es, ["compatible", "--protocolo", &fuera]);
        let en = ejecutar_en(Idioma::En, ["compatible", "--protocolo", &fuera]);
        for s in [&es, &en] {
            assert_eq!(s.codigo, 3);
            assert_eq!(
                s.stdout,
                format!(
                    "compatible rechazada protocolo={PROTOCOLO} rango={fuera} motivo=protocolo-incompatible arreglo=tc2%20actualizar%20--cli\n"
                )
            );
            assert!(
                s.stderr
                    .contains("motivo=protocolo-incompatible arreglo=\"tc2 actualizar --cli\""),
                "{}",
                s.stderr
            );
            assert_eq!(s.stderr.lines().count(), 1);
        }
        assert!(es.stderr.starts_with("este tc2 habla el protocolo"));
        assert!(en.stderr.starts_with("this tc2 speaks protocol"));
        // En JSON el arreglo va tal cual.
        let j = ejecutar_en(Idioma::En, ["compatible", "--json", "--protocolo", &fuera]);
        assert_eq!(j.codigo, 3);
        assert!(j.stdout.contains("\"arreglo\":\"tc2 actualizar --cli\""));
        // Dentro del rango, ok; mal escrito, uso.
        let dentro = format!("1-{PROTOCOLO}");
        let ok = ejecutar(["compatible", "--protocolo", &dentro]);
        assert_eq!(
            (ok.codigo, ok.stdout),
            (
                0,
                format!("compatible ok protocolo={PROTOCOLO} rango={dentro}\n")
            )
        );
        for args in [
            vec!["compatible"],
            vec!["compatible", "--protocolo"],
            vec!["compatible", "--protocolo", "3-1"],
            vec!["compatible", "--protocolo", "x"],
        ] {
            assert_eq!(ejecutar(&args).codigo, 2, "{args:?}");
        }
    }

    /// F3-6: el catalogo de produccion reconstruye la toma desde su
    /// anotacion, igual que el alta y el roadmap.
    #[test]
    fn el_catalogo_reconstruye_la_toma() {
        let op = catalogo("start|TASK-001|7|ana");
        assert_eq!(
            op.map(|o| (o.nombre().to_owned(), o.anotacion())),
            Some(("start".to_owned(), "start|TASK-001|7|ana".to_owned()))
        );
        assert!(catalogo("start|TASK-001|7").is_none());
    }

    /// F3-7: el catalogo reconstruye descartar, pausa y reanudar (una pausa
    /// pendiente sin red se re-ejecuta desde aqui, TASK-034 C8).
    #[test]
    fn el_catalogo_reconstruye_descartar_pausa_y_reanudar() {
        for a in [
            "descartar|TASK-001|7|ana|ya no | hace falta",
            "pausa|TASK-001|7|ana|1794910830",
            "reanudar|TASK-001|7|ana|1794910830",
        ] {
            let op = catalogo(a);
            assert_eq!(op.map(|o| o.anotacion()), Some(a.to_owned()), "{a}");
        }
        assert!(catalogo("pausa|TASK-001|7|ana").is_none());
    }

    /// TASK-033 C5: un ID mal formado (o sin ID, o de mas) es `uso` (2) sin
    /// tocar nada, con el diagnostico en los dos idiomas.
    #[test]
    fn start_con_id_mal_formado_es_uso() {
        for (args, motivo) in [
            (vec!["start"], "sin-id"),
            (vec!["start", "TASK-1"], "id-invalido"),
            (vec!["start", "task-001"], "id-invalido"),
            (
                vec!["start", "--json", "TASK-001", "x"],
                "argumentos-de-mas",
            ),
        ] {
            let es = ejecutar_en(Idioma::Es, &args);
            let en = ejecutar_en(Idioma::En, &args);
            assert_eq!((es.codigo, en.codigo), (2, 2), "{args:?}");
            assert!(es.stdout.contains(motivo), "{args:?}: {}", es.stdout);
            assert_eq!(es.stderr, "uso: start [--json] TASK-NNN\n");
            assert_eq!(en.stderr, "usage: start [--json] TASK-NNN\n");
        }
        assert_eq!(
            ejecutar(["start", "TASK-1"]).stdout,
            "start uso motivo=id-invalido\n"
        );
    }

    /// TASK-034 C11 y C2: `descartar`, `pausa` y `reanudar` con un ID mal
    /// formado, sin ID o con argumentos de mas son `uso` (2) como `start`;
    /// `descartar` sin motivo o con uno invalido, tambien. Nada se lee: no
    /// hay repo en la carpeta de los tests de la biblioteca que importe.
    #[test]
    fn descartar_pausa_y_reanudar_mal_llamados_son_uso() {
        let largo = "m".repeat(ciclo::MOTIVO_MAX + 1);
        for (args, motivo, es, en) in [
            (
                vec!["descartar"],
                "sin-id",
                "uso: descartar",
                "usage: descartar",
            ),
            (
                vec!["descartar", "TASK-1", "m"],
                "id-invalido",
                "uso: descartar",
                "usage: descartar",
            ),
            (
                vec!["descartar", "TASK-001"],
                "sin-motivo",
                "uso: descartar",
                "usage: descartar",
            ),
            (
                vec!["descartar", "TASK-001", ""],
                "motivo-invalido",
                "el motivo",
                "the reason",
            ),
            (
                vec!["descartar", "TASK-001", "  "],
                "motivo-invalido",
                "el motivo",
                "the reason",
            ),
            (
                vec!["descartar", "TASK-001", "a\nb"],
                "motivo-invalido",
                "el motivo",
                "the reason",
            ),
            (
                vec!["descartar", "TASK-001", "a\tb"],
                "motivo-invalido",
                "el motivo",
                "the reason",
            ),
            (
                vec!["descartar", "TASK-001", &largo],
                "motivo-invalido",
                "el motivo",
                "the reason",
            ),
            (
                vec!["descartar", "--json", "TASK-001", "m", "x"],
                "argumentos-de-mas",
                "uso: descartar",
                "usage: descartar",
            ),
            (vec!["pausa"], "sin-id", "uso: pausa", "usage: pausa"),
            (
                vec!["pausa", "task-001"],
                "id-invalido",
                "uso: pausa",
                "usage: pausa",
            ),
            (
                vec!["pausa", "TASK-001", "x"],
                "argumentos-de-mas",
                "uso: pausa",
                "usage: pausa",
            ),
            (
                vec!["reanudar"],
                "sin-id",
                "uso: reanudar",
                "usage: reanudar",
            ),
            (
                vec!["reanudar", "TASK-001a1"],
                "id-invalido",
                "uso: reanudar",
                "usage: reanudar",
            ),
            (
                vec!["reanudar", "TASK-001", "x"],
                "argumentos-de-mas",
                "uso: reanudar",
                "usage: reanudar",
            ),
        ] {
            let s_es = ejecutar_en(Idioma::Es, &args);
            let s_en = ejecutar_en(Idioma::En, &args);
            assert_eq!((s_es.codigo, s_en.codigo), (2, 2), "{args:?}");
            let json = args.contains(&"--json");
            if !json {
                assert_eq!(
                    s_es.stdout,
                    format!("{} uso motivo={motivo}\n", args[0]),
                    "{args:?}"
                );
                assert_eq!(s_es.stdout, s_en.stdout);
                assert!(s_es.stderr.starts_with(es), "{args:?}: {}", s_es.stderr);
                assert!(s_en.stderr.starts_with(en), "{args:?}: {}", s_en.stderr);
            } else {
                assert_eq!(s_es.stdout.lines().count(), 1);
                assert!(
                    s_es.stdout.contains(&format!("\"motivo\":\"{motivo}\"")),
                    "{}",
                    s_es.stdout
                );
            }
        }
    }

    /// F3-12: un fallo al refrescar el progreso nunca cambia el resultado de
    /// la transicion (mismo codigo; la linea gana `progreso=no-escrito` y
    /// stderr un aviso); una transicion que no sale bien no lo refresca.
    #[test]
    fn el_progreso_no_cambia_la_transicion() {
        let ok = Informe::nuevo("start", Resultado::Ok).con("id", "TASK-001");
        let s =
            con_progreso(ok.clone(), |_| Err("disco lleno".to_owned())).salida(false, Idioma::Es);
        // TASK-231: con codigo 0 el aviso va tras la linea, no a stderr.
        assert_eq!((s.codigo, s.stderr.as_str()), (0, ""));
        let mut lineas = s.stdout.lines();
        assert_eq!(
            lineas.next(),
            Some("start ok id=TASK-001 progreso=no-escrito")
        );
        assert!(
            lineas.next().is_some_and(|l| l
                .starts_with("aviso: no se pudo escribir el progreso de TASK-001 (disco lleno)")),
            "{}",
            s.stdout
        );
        let s =
            con_progreso(ok.clone(), |_| Ok(progreso::Refresco::Escrito)).salida(false, Idioma::Es);
        assert_eq!(
            (s.codigo, s.stdout.as_str(), s.stderr.as_str()),
            (0, "start ok id=TASK-001\n", "")
        );
        // TASK-128: sin rotar el anterior, la linea lo dice y stderr no.
        let s = con_progreso(ok, |_| Ok(progreso::Refresco::EscritoSinAnterior))
            .salida(false, Idioma::Es);
        assert_eq!(
            (s.codigo, s.stdout.as_str(), s.stderr.as_str()),
            (0, "start ok id=TASK-001 progreso=sin-anterior\n", "")
        );
        let mut llamado = false;
        let mal = Informe::nuevo("pausa", Resultado::Rechazada).con("id", "TASK-001");
        let s = con_progreso(mal, |_| {
            llamado = true;
            Ok(progreso::Refresco::Escrito)
        })
        .salida(false, Idioma::Es);
        assert_eq!((s.codigo, llamado), (3, false));
        // `start` que ya lo intento: solo el aviso, sin volver a refrescar.
        let ya = Informe::nuevo("start", Resultado::Ok)
            .con("id", "TASK-001")
            .con("progreso", "no-escrito");
        let mut llamado = false;
        let s = con_progreso(ya, |_| {
            llamado = true;
            Ok(progreso::Refresco::Escrito)
        })
        .salida(false, Idioma::Es);
        assert_eq!((s.codigo, llamado), (0, false));
        assert!(
            s.stdout
                .starts_with("start ok id=TASK-001 progreso=no-escrito\n"),
            "{}",
            s.stdout
        );
        assert_eq!((s.stdout.lines().count(), s.stderr.as_str()), (2, ""));
        let sin_cambios = Informe::nuevo("pausa", Resultado::SinCambios).con("id", "TASK-001");
        let s = con_progreso(sin_cambios, |_| Err("x".to_owned())).salida(true, Idioma::En);
        assert_eq!((s.codigo, s.stderr.as_str()), (0, ""));
        assert!(
            s.stdout.contains("\"progreso\":\"no-escrito\""),
            "{}",
            s.stdout
        );
        assert!(
            // Con `--json` el idioma de los avisos es siempre el espanol.
            s.stdout.contains("\"avisos_persona\":[\"aviso: "),
            "{}",
            s.stdout
        );
    }

    /// TASK-231 (criterio 1, friccion 8): `finish` imprime su linea ok por
    /// stdout, la primera, y stderr queda vacio aunque el refresco del
    /// progreso falle (el aviso de `progreso=no-escrito` va tras la linea).
    #[test]
    fn finish_imprime_su_ok_por_stdout_con_stderr_vacio() {
        let ok = Informe::nuevo("finish", Resultado::Ok).con("id", "TASK-001");
        let s = con_progreso(ok, |_| Err("disco lleno".to_owned())).salida(false, Idioma::Es);
        assert_eq!((s.codigo, s.stderr.as_str()), (0, ""));
        assert_eq!(
            s.stdout.lines().next(),
            Some("finish ok id=TASK-001 progreso=no-escrito")
        );
    }

    /// TASK-231 (I1 de la revision 1): dos llamadas sobre la misma salida (el
    /// progreso y el solape de `start`) dejan una sola clave `avisos_persona`
    /// con los dos avisos, en orden, y el resto del objeto intacto.
    #[test]
    fn con_avisos_dos_veces_con_json_junta_los_avisos_en_una_clave() {
        let s = Informe::nuevo("start", Resultado::Ok)
            .con("id", "TASK-001")
            .salida(true)
            .con_avisos(&["aviso: uno".to_owned()], true)
            .con_avisos(&["aviso: dos".to_owned()], true);
        assert_eq!(s.stdout.matches(AVISOS_PERSONA).count(), 1, "{}", s.stdout);
        let v: serde_json::Value = serde_json::from_str(&s.stdout).unwrap_or_default();
        assert_eq!(
            v[AVISOS_PERSONA],
            serde_json::json!(["aviso: uno", "aviso: dos"])
        );
        assert_eq!(v["claves"]["id"], "TASK-001");
        assert_eq!(s.stderr, "");
        // En texto, cada llamada anade sus lineas detras de las anteriores.
        let t = Informe::nuevo("start", Resultado::Ok)
            .salida(false)
            .con_avisos(&["aviso: uno".to_owned()], false)
            .con_avisos(&["aviso: dos".to_owned()], false);
        assert_eq!(t.stdout, "start ok\naviso: uno\naviso: dos\n");
    }

    /// TASK-232 (R2-M1 de TASK-231): `quitar_hermano_json` solo actua si la
    /// clave es la ultima; con otra clave detras no toca nada ni la corta.
    #[test]
    fn quitar_hermano_json_solo_quita_la_ultima_clave() {
        let ultima = "{\"a\":1,\"avisos_persona\":[\"x\"]}\n";
        let mut s = Salida {
            codigo: 0,
            stdout: ultima.to_owned(),
            stderr: String::new(),
        };
        assert_eq!(
            s.quitar_hermano_json(AVISOS_PERSONA),
            Some(serde_json::json!(["x"]))
        );
        assert_eq!(s.stdout, "{\"a\":1}\n");
        let medio = "{\"avisos_persona\":[\"x\"],\"b\":2}\n";
        let mut s = Salida {
            codigo: 0,
            stdout: medio.to_owned(),
            stderr: String::new(),
        };
        assert_eq!(s.quitar_hermano_json(AVISOS_PERSONA), None);
        assert_eq!(s.stdout, medio);
        let detras = "{\"a\":1,\"avisos_persona\":[\"x\"],\"b\":2}\n";
        let mut s = Salida {
            codigo: 0,
            stdout: detras.to_owned(),
            stderr: String::new(),
        };
        assert_eq!(s.quitar_hermano_json(AVISOS_PERSONA), None);
        assert_eq!(s.stdout, detras);
    }

    /// TASK-231 (criterio 1): `con_avisos` con codigo 0 deja stderr vacio, la
    /// linea de contrato primera y los avisos detras; con `--json`, un solo
    /// objeto con `avisos_persona`; con un fallo, stderr intacto mas los
    /// avisos.
    #[test]
    fn con_avisos_saca_los_avisos_de_stderr_con_codigo_0() {
        let ok = || Informe::nuevo("new", Resultado::Ok).con("id", "TASK-001");
        let avisos = ["aviso: uno".to_owned(), "aviso: dos".to_owned()];
        let s = ok().salida(false).con_avisos(&avisos, false);
        assert_eq!(
            (s.codigo, s.stdout.as_str(), s.stderr.as_str()),
            (0, "new ok id=TASK-001\naviso: uno\naviso: dos\n", "")
        );
        let s = ok().salida(true).con_avisos(&avisos, true);
        assert_eq!(s.stdout.lines().count(), 1, "{}", s.stdout);
        assert!(
            s.stdout
                .contains("\"avisos_persona\":[\"aviso: uno\",\"aviso: dos\"]"),
            "{}",
            s.stdout
        );
        assert_eq!(s.stderr, "");
        let sin = ok().salida(false).con_avisos(&[], false);
        assert_eq!(sin.stdout, "new ok id=TASK-001\n");
        let fallo = Informe::nuevo("new", Resultado::Rechazada).salida(false);
        let antes = fallo.stderr.clone();
        let s = fallo.con_avisos(&avisos, false);
        assert_eq!(s.stdout, "new rechazada\n");
        assert_eq!(s.stderr, format!("{antes}aviso: uno\naviso: dos\n"));
    }

    /// TASK-036: `plan` y `plan guardar` mal llamados son `uso` (2) sin
    /// leer nada, con el diagnostico en los dos idiomas.
    #[test]
    fn plan_mal_llamado_es_uso() {
        for (args, motivo) in [
            (vec!["plan"], "sin-id"),
            (vec!["plan", "TASK-1"], "id-invalido"),
            (vec!["plan", "TASK-001", "--carril"], "carril-invalido"),
            (
                vec!["plan", "TASK-001", "--carril", "release"],
                "carril-invalido",
            ),
            (
                vec!["plan", "TASK-001", "--carril", "fix", "--carril", "fix"],
                "argumentos-de-mas",
            ),
            (vec!["plan", "TASK-001", "x"], "argumentos-de-mas"),
            (vec!["plan", "guardar"], "sin-id"),
            (vec!["plan", "guardar", "TASK-001"], "sin-destino"),
            (
                vec!["plan", "guardar", "TASK-001", "plan-final.md"],
                "sin-fichero",
            ),
            (
                vec!["plan", "guardar", "TASK-001", "tarea.md", "f"],
                "destino-invalido",
            ),
            (
                vec!["plan", "guardar", "TASK-001", "plan-final.md", "f", "x"],
                "argumentos-de-mas",
            ),
        ] {
            let es = ejecutar_en(Idioma::Es, &args);
            let en = ejecutar_en(Idioma::En, &args);
            assert_eq!((es.codigo, en.codigo), (2, 2), "{args:?}");
            assert_eq!(es.stdout, format!("plan uso motivo={motivo}\n"), "{args:?}");
            assert_eq!(es.stdout, en.stdout);
            assert_ne!(es.stderr, en.stderr, "{args:?}");
            assert_eq!(es.stderr.lines().count(), 1, "{args:?}");
        }
    }

    /// TASK-037: `approve` mal llamado es `uso` (2) sin leer nada;
    /// `--decidido-por automatico` no existe en la 2.0 (F1-10 decision 6).
    #[test]
    fn approve_mal_llamado_es_uso() {
        for (args, motivo) in [
            (vec!["approve"], "sin-id"),
            (vec!["approve", "TASK-1"], "id-invalido"),
            (vec!["approve", "TASK-001", "x"], "argumentos-de-mas"),
            (
                vec!["approve", "TASK-001", "--pedir-cambios"],
                "sin-fichero",
            ),
            (
                vec![
                    "approve",
                    "TASK-001",
                    "--pedir-cambios",
                    "a",
                    "--pedir-cambios",
                    "b",
                ],
                "argumentos-de-mas",
            ),
            (
                vec!["approve", "TASK-001", "--decidido-por", "automatico"],
                "decidido-por",
            ),
            (
                vec!["approve", "TASK-001", "--decidido-por=automatico"],
                "decidido-por",
            ),
        ] {
            let es = ejecutar_en(Idioma::Es, &args);
            let en = ejecutar_en(Idioma::En, &args);
            assert_eq!((es.codigo, en.codigo), (2, 2), "{args:?}");
            assert_eq!(
                es.stdout,
                format!("approve uso motivo={motivo}\n"),
                "{args:?}"
            );
            assert_eq!(es.stdout, en.stdout);
            assert_ne!(es.stderr, en.stderr, "{args:?}");
            assert_eq!(es.stderr.lines().count(), 1, "{args:?}");
        }
        let s = ejecutar_en(
            Idioma::Es,
            ["approve", "TASK-001", "--decidido-por", "automatico"],
        );
        assert!(s.stderr.contains("decision 6"), "{}", s.stderr);
    }

    /// 4D-103 (3): sin orden o con una que no existe sigue siendo `uso`, con
    /// su mensaje y el uso global en stderr.
    #[test]
    fn sin_orden_o_desconocida_es_uso_con_su_mensaje() {
        let global = uso_global(Idioma::Es);
        for (args, mensaje) in [
            (vec![], "tc2: falta la orden. ".to_owned()),
            (vec!["nada"], "tc2: orden desconocida «nada». ".to_owned()),
            (
                vec!["--json"],
                "tc2: orden desconocida «--json». ".to_owned(),
            ),
        ] {
            let s = ejecutar(&args);
            assert_eq!(s.codigo, Resultado::Uso.codigo(), "{args:?}");
            assert_eq!(s.stdout, "", "{args:?}");
            assert_eq!(s.stderr, format!("{mensaje}{global}\n"), "{args:?}");
        }
    }

    /// 4D-103 (1): `guardar`, `actualizar-rama` y `new` aceptan `--json` en
    /// cualquier posicion, como las demas ordenes.
    #[test]
    fn json_detras_en_guardar_actualizar_rama_y_new() {
        for (args, motivo) in [
            (vec!["guardar", "mensaje", "--json"], "sin-rutas"),
            (
                vec!["actualizar-rama", "de-mas", "--json"],
                "argumentos-de-mas",
            ),
            (vec!["new", "--json"], "sin-titulo"),
            (vec!["new", "x", "y", "--json"], "argumentos-de-mas"),
        ] {
            let s = ejecutar(&args);
            assert_eq!(s.codigo, Resultado::Uso.codigo(), "{args:?}");
            let v: serde_json::Value = serde_json::from_str(&s.stdout).unwrap_or_default();
            assert_eq!(v["comando"], args[0], "{args:?}: {}", s.stdout);
            assert_eq!(v["claves"]["motivo"], motivo, "{args:?}: {}", s.stdout);
        }
    }

    /// 4D-103 (2): `--json` se quita de cualquier posicion; lo que queda son
    /// los argumentos de la orden (aqui, uno de mas en `version`).
    #[test]
    fn json_en_cualquier_posicion_se_quita_de_los_argumentos() {
        for args in [["version", "x", "--json"], ["version", "--json", "x"]] {
            let s = ejecutar(args);
            assert_eq!(s.codigo, Resultado::Uso.codigo(), "{args:?}");
            let v: serde_json::Value = serde_json::from_str(&s.stdout).unwrap_or_default();
            assert_eq!(
                v["claves"]["motivo"], "argumentos-de-mas",
                "{args:?}: {}",
                s.stdout
            );
        }
    }

    #[test]
    fn guardar_sin_mensaje_o_sin_rutas_es_uso() {
        let s = ejecutar(["guardar"]);
        assert_eq!(
            (s.codigo, s.stdout.as_str()),
            (
                2,
                "guardar uso motivo=sin-mensaje
"
            )
        );
        let s = ejecutar(["guardar", "--json", "mensaje"]);
        assert_eq!(s.codigo, 2);
        assert!(
            s.stdout
                .starts_with("{\"comando\":\"guardar\",\"resultado\":\"uso\"")
        );
        let s = ejecutar(["actualizar-rama", "de-mas"]);
        assert_eq!(
            s.stdout,
            "actualizar-rama uso motivo=argumentos-de-mas
"
        );
    }

    /// MEN-2 de la ronda 1 de TASK-175: `autorrevision` (y `resultado`, de
    /// TASK-184, y `modelos`, de TASK-185a) llegan por el despacho a su
    /// orden: sin id, `uso`.
    #[test]
    fn autorrevision_y_resultado_pasan_por_el_despacho() {
        for orden in ["autorrevision", "resultado", "modelos"] {
            let s = ejecutar([orden]);
            assert_eq!(
                (s.codigo, s.stdout),
                (2, format!("{orden} uso motivo=sin-id\n")),
                "{orden}"
            );
        }
    }

    #[test]
    fn new_y_actualizar_rama_en_ingles_mismo_stdout_y_codigo() {
        for args in [
            vec!["new"],
            vec!["new", "a\tb"],
            vec!["new", "--json", "a", "b"],
            vec!["actualizar-rama", "de-mas"],
            vec!["guardar"],
        ] {
            let es = ejecutar_en(Idioma::Es, &args);
            let en = ejecutar_en(Idioma::En, &args);
            assert_eq!(es.codigo, en.codigo, "{args:?}");
            assert!(!en.stderr.is_empty(), "{args:?}");
            assert_ne!(es.stderr, en.stderr, "{args:?}: stderr sin traducir");
            if args.contains(&"--json") {
                assert!(en.stdout.contains("\"diagnostico\":"), "{args:?}");
            } else {
                assert_eq!(es.stdout, en.stdout, "{args:?}");
            }
        }
        // D1 de TASK-163: un solo uso de `new`, el que lleva los campos.
        assert_eq!(
            ejecutar_en(Idioma::En, ["new"]).stderr,
            format!("{}\n", i18n::catalogo::importar::USO_NEW_CAMPOS.en)
        );
    }

    /// 4D-67: el uso global sale de los `USO_*` de cada orden, en los dos
    /// idiomas; las cuatro que faltaban en el texto escrito a mano aparecen.
    #[test]
    fn uso_global_sale_de_los_uso() {
        for (idioma, prefijo, completos) in [
            (
                Idioma::Es,
                "tc2: falta la orden. Uso: tc2 --version | tc2 ",
                [
                    "confiar [--json] <clave> [--confirmar so] |",
                    "seleccion [--json] TASK-NNN",
                ],
            ),
            (
                Idioma::En,
                "tc2: missing command. Usage: tc2 --version | tc2 ",
                [
                    "confiar [--json] <key> [--confirmar so] |",
                    "seleccion [--json] TASK-NNN",
                ],
            ),
        ] {
            let sin_orden = ejecutar_en(idioma, Vec::<&str>::new()).stderr;
            assert!(sin_orden.starts_with(prefijo), "{sin_orden}");
            let desconocida = ejecutar_en(idioma, ["no-existe"]).stderr;
            let global = uso_global(idioma);
            assert!(sin_orden.ends_with(&format!("{global}\n")), "{sin_orden}");
            assert!(
                desconocida.ends_with(&format!("{global}\n")),
                "{desconocida}"
            );
            for orden in [
                "tc2 doctor [--recursos]",
                "tc2 init [--simular] [--aplicar-puertas]",
                "status --seguir",
                "tc2 seleccion ",
            ]
            .into_iter()
            .chain(completos)
            {
                assert!(global.contains(orden), "{idioma:?}: falta «{orden}»");
            }
        }
    }
}
