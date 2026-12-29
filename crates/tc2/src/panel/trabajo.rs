//! El trabajo asincrono del panel en modo trabajo (TASK-246, F11-9c; adenda
//! TASK-246 del ADR F11-1): un lote de `approve` lanzado por `POST
//! /api/v1/trabajos` corre en un hilo y se consulta con `GET
//! /api/v1/trabajos/<id>`.
//!
//! Solo vive en memoria: hay un hueco ([`Trabajos`]) y, mientras un trabajo
//! esta en curso, otro sale [`Lanzado::Ocupado`] (409) sin lanzar nada. El
//! hueco se libera al terminar, salga bien o mal, y tambien si el hilo se
//! interrumpe ([`Hueco`]). El panel no toma ningun cerrojo de fichero: el
//! de un escritor entre procesos es `confirmacion.lock`, uno por usuario
//! (TASK-266), y lo toma el hijo ([`crate::presencia::tomar_confirmacion`]). Tras reiniciar el panel el
//! trabajo ya no existe (404) y la bandeja se recalcula de la rama de
//! estado.

use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use serde::Serialize;

use super::accion::{self, LanzadorReal, Verbo, Vista};
use crate::contrato::Informe;
use crate::git::Git;
use crate::presencia;

/// Quien ejecuta la accion del trabajo; en los tests, un doble.
pub trait Ejecutor: Send + Sync {
    /// La accion `verbo` sobre `vistas` ([`accion::ejecutar`] en el real).
    fn ejecutar(&self, verbo: Verbo, vistas: &[Vista]) -> Result<Vec<String>, Informe>;
}

/// El ejecutor real: [`accion::ejecutar`] con el `tc2` de este proceso, el
/// entorno del panel (que la accion limpia), [`LanzadorReal`] y la
/// proteccion de la clave de firma del repo de `dir`.
#[derive(Debug, Clone)]
pub struct EjecutorReal {
    /// Carpeta del proyecto del panel.
    pub dir: PathBuf,
}

impl Ejecutor for EjecutorReal {
    fn ejecutar(&self, verbo: Verbo, vistas: &[Vista]) -> Result<Vec<String>, Informe> {
        // Git no es Send: se abre en el hilo del trabajo.
        let g = Git::nuevo();
        let firma = presencia::FirmaSsh::del_sistema(&g, &self.dir);
        let proteccion = || firma.proteccion();
        let programa = std::env::current_exe().map_err(|e| {
            Informe::nuevo(verbo.orden(), crate::contrato::Resultado::Error)
                .con("motivo", "no-se-lanza")
                .diagnostico(
                    crate::i18n::Mensaje::nuevo(
                        &crate::i18n::catalogo::presencia::ACCION_NO_SE_LANZA,
                    )
                    .con("orden", verbo.orden())
                    .con("id", "-")
                    .con("error", e.to_string()),
                )
        })?;
        let e = accion::Entorno {
            es_windows: cfg!(windows),
            proteccion: &proteccion,
            programa,
            entorno: std::env::vars_os().collect(),
            lanzador: &LanzadorReal,
        };
        accion::ejecutar(verbo, vistas, &e)
    }
}

/// En que esta un trabajo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Estado {
    /// El hijo no ha terminado.
    EnCurso,
    /// Terminado, bien o mal.
    Terminado,
}

/// Lo que paso con una tarea del trabajo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PorTarea {
    /// `TASK-NNN`.
    pub id: String,
    /// La version vista que se mando.
    pub version: String,
    /// `pendiente` (en curso), el resultado de su linea (`ok`,
    /// `rechazada`...), `no-tocada` (el lote se paro antes) o `desconocido`
    /// (el hijo no dio su linea: recarga la bandeja).
    pub resultado: String,
    /// El `motivo=` de su linea, si lo hay.
    pub motivo: Option<String>,
    /// Su linea de contrato tal cual.
    pub linea: Option<String>,
}

/// Un trabajo del panel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Trabajo {
    /// Su id (azar).
    pub trabajo: String,
    /// La orden (`approve` o, de una tarea, `finish`).
    pub verbo: &'static str,
    /// En curso o terminado.
    pub estado: Estado,
    /// Una entrada por tarea, en el orden del lote.
    pub tareas: Vec<PorTarea>,
    /// La linea de cierre del lote o la del rechazo sin lanzar nada.
    pub cierre: Option<String>,
}

/// Lo que da [`Trabajos::lanzar`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Lanzado {
    /// En marcha, con su id y los dialogos que vera la persona (el gesto del
    /// desafio y uno por cada commit firmado).
    Aceptado {
        /// Id del trabajo.
        id: String,
        /// [`Verbo::dialogos`]: `1 + N` en `approve`, 1 en `finish`.
        dialogos: usize,
    },
    /// Ya hay un trabajo en curso: no se lanza nada (409).
    Ocupado,
    /// Sin azar del sistema para el id.
    SinAzar,
}

/// El hueco de trabajos del panel: uno a la vez.
pub struct Trabajos {
    actual: Mutex<Option<Trabajo>>,
    ejecutor: Arc<dyn Ejecutor>,
}

impl Trabajos {
    /// Sin trabajos, con `ejecutor`.
    pub fn nuevos(ejecutor: Arc<dyn Ejecutor>) -> Arc<Self> {
        Arc::new(Self {
            actual: Mutex::new(None),
            ejecutor,
        })
    }

    fn bloquear(&self) -> MutexGuard<'_, Option<Trabajo>> {
        self.actual.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Lanza `verbo` sobre `vistas` en un hilo si no hay otro trabajo en
    /// curso.
    pub fn lanzar(self: &Arc<Self>, verbo: Verbo, vistas: Vec<Vista>) -> Lanzado {
        let mut actual = self.bloquear();
        if actual.as_ref().is_some_and(|t| t.estado == Estado::EnCurso) {
            return Lanzado::Ocupado;
        }
        let Some(id) = super::aleatorio_hex(16) else {
            return Lanzado::SinAzar;
        };
        *actual = Some(Trabajo {
            trabajo: id.clone(),
            verbo: verbo.orden(),
            estado: Estado::EnCurso,
            tareas: vistas
                .iter()
                .map(|v| PorTarea {
                    id: v.id.clone(),
                    version: v.version.clone(),
                    resultado: "pendiente".to_owned(),
                    motivo: None,
                    linea: None,
                })
                .collect(),
            cierre: None,
        });
        drop(actual);
        let dialogos = verbo.dialogos(vistas.len());
        let (yo, de) = (Arc::clone(self), id.clone());
        std::thread::spawn(move || {
            let _hueco = Hueco {
                trabajos: &yo,
                id: &de,
            };
            let r = yo.ejecutor.ejecutar(verbo, &vistas);
            yo.terminar(&de, r);
        });
        Lanzado::Aceptado { id, dialogos }
    }

    /// El trabajo `id`, si es el que hay.
    pub fn consultar(&self, id: &str) -> Option<Trabajo> {
        self.bloquear().clone().filter(|t| t.trabajo == id)
    }

    /// Cierra el trabajo `id` con lo que dio la accion.
    fn terminar(&self, id: &str, r: Result<Vec<String>, Informe>) {
        let mut actual = self.bloquear();
        let Some(t) = actual.as_mut().filter(|t| t.trabajo == id) else {
            return;
        };
        match r {
            Ok(lineas) => {
                for p in &mut t.tareas {
                    clasificar(p, t.verbo, &lineas);
                }
                t.cierre = lineas
                    .iter()
                    .find(|l| l.split_whitespace().any(|x| x.starts_with("lote=")))
                    .cloned();
            }
            Err(i) => {
                // El hijo murio por el plazo o no dio ninguna linea: pudo
                // publicar antes, asi que no se sabe (H1 de la ronda 1). Los
                // demas `Err` son de antes de lanzar: nada se toco.
                let lanzado = matches!(i.valor("motivo"), Some("sin-respuesta" | "sin-linea"));
                for p in &mut t.tareas {
                    if lanzado {
                        "desconocido".clone_into(&mut p.resultado);
                    } else {
                        i.resultado.texto().clone_into(&mut p.resultado);
                    }
                    p.motivo = i.valor("motivo").map(str::to_owned);
                }
                t.cierre = Some(i.linea());
            }
        }
        t.estado = Estado::Terminado;
    }
}

/// Libera el hueco si el hilo del trabajo se interrumpe sin terminarlo: el
/// trabajo queda terminado y sus tareas sin linea, `desconocido`.
struct Hueco<'a> {
    trabajos: &'a Trabajos,
    id: &'a str,
}

impl Drop for Hueco<'_> {
    fn drop(&mut self) {
        let mut actual = self.trabajos.bloquear();
        if let Some(t) = actual
            .as_mut()
            .filter(|t| t.trabajo == self.id && t.estado == Estado::EnCurso)
        {
            for p in &mut t.tareas {
                "desconocido".clone_into(&mut p.resultado);
            }
            t.estado = Estado::Terminado;
        }
    }
}

/// El resultado de `p` por su linea en `lineas` (`<op> <resultado> ...
/// id=<id> ...`). Sin linea, `desconocido`: el hijo murio o no la dio, y no
/// se sabe si se escribio (riesgos, estados intermedios).
fn clasificar(p: &mut PorTarea, op: &str, lineas: &[String]) {
    let propia = format!("id={}", p.id);
    let Some(l) = lineas.iter().find(|l| {
        let mut w = l.split_whitespace();
        w.next() == Some(op) && w.any(|x| x == propia)
    }) else {
        "desconocido".clone_into(&mut p.resultado);
        return;
    };
    let resultado = l.split_whitespace().nth(1).unwrap_or("desconocido");
    p.motivo = l
        .split_whitespace()
        .find_map(|x| x.strip_prefix("motivo="))
        .map(str::to_owned);
    p.resultado = if p.motivo.as_deref() == Some("no-tocada") {
        "no-tocada".to_owned()
    } else {
        resultado.to_owned()
    };
    p.linea = Some(l.clone());
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contrato::Resultado;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::mpsc::{Receiver, Sender, channel};
    use std::time::{Duration, Instant};

    /// Doble de [`Ejecutor`] que se queda esperando en un canal hasta que el
    /// test le da lo que tiene que devolver, y cuenta sus llamadas.
    struct Bloqueado {
        respuestas: Mutex<Receiver<Result<Vec<String>, Informe>>>,
        llamadas: AtomicUsize,
    }

    impl Ejecutor for Bloqueado {
        fn ejecutar(&self, _: Verbo, _: &[Vista]) -> Result<Vec<String>, Informe> {
            self.llamadas.fetch_add(1, Ordering::SeqCst);
            self.respuestas
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .recv()
                .unwrap_or_else(|_| Err(Informe::nuevo("approve", Resultado::Error)))
        }
    }

    fn vistas(ids: &[&str]) -> Vec<Vista> {
        ids.iter()
            .map(|id| Vista {
                id: (*id).to_owned(),
                version: "ab".repeat(20),
            })
            .collect()
    }

    /// Espera (hasta 10 s) a que el trabajo `id` termine.
    fn terminado(t: &Trabajos, id: &str) -> Trabajo {
        let limite = Instant::now() + Duration::from_secs(10);
        loop {
            match t.consultar(id) {
                Some(x) if x.estado == Estado::Terminado => return x,
                _ if Instant::now() > limite => unreachable!("el trabajo {id} no termino"),
                _ => std::thread::sleep(Duration::from_millis(10)),
            }
        }
    }

    fn id_de(l: &Lanzado) -> String {
        match l {
            Lanzado::Aceptado { id, .. } => id.clone(),
            otro => unreachable!("no se lanzo: {otro:?}"),
        }
    }

    /// P2.3 (criterio 2 de TASK-246, un escritor): con un trabajo en curso,
    /// otro sale `Ocupado` (409) y no llega al ejecutor. Tras un primer lote
    /// **fallido** el hueco se libera y un tercero entra; su resultado se lee
    /// por tarea (`ok`, el motivo de la que fallo y `desconocido` para la que
    /// no tiene linea) con la linea de cierre.
    #[test]
    fn un_segundo_trabajo_con_el_primero_en_marcha_da_409() {
        let (tx, rx): (Sender<Result<Vec<String>, Informe>>, _) = channel();
        let doble = Arc::new(Bloqueado {
            respuestas: Mutex::new(rx),
            llamadas: AtomicUsize::new(0),
        });
        let t = Trabajos::nuevos(doble.clone());
        let primero = t.lanzar(Verbo::Approve, vistas(&["TASK-001"]));
        assert!(
            matches!(&primero, Lanzado::Aceptado { dialogos: 2, .. }),
            "{primero:?}"
        );
        let id1 = id_de(&primero);
        assert_eq!(
            t.lanzar(Verbo::Approve, vistas(&["TASK-002"])),
            Lanzado::Ocupado
        );
        assert_eq!(t.consultar(&id1).map(|x| x.estado), Some(Estado::EnCurso));
        // El primero falla (rechazo sin lanzar): el hueco se libera igual.
        let rechazo = Informe::nuevo("approve", Resultado::Rechazada).con("motivo", "confirmacion");
        tx.send(Err(rechazo)).unwrap_or_default();
        let fin = terminado(&t, &id1);
        assert_eq!(fin.tareas[0].resultado, "rechazada");
        assert_eq!(fin.tareas[0].motivo.as_deref(), Some("confirmacion"));
        assert_eq!(
            fin.cierre.as_deref(),
            Some("approve rechazada motivo=confirmacion")
        );

        let tercero = t.lanzar(
            Verbo::Approve,
            vistas(&["TASK-001", "TASK-002", "TASK-003"]),
        );
        assert!(
            matches!(&tercero, Lanzado::Aceptado { dialogos: 4, .. }),
            "{tercero:?}"
        );
        let id3 = id_de(&tercero);
        assert!(t.consultar(&id1).is_none(), "solo vive el ultimo");
        tx.send(Ok(vec![
            "approve ok id=TASK-001 commit=abc".to_owned(),
            "approve rechazada id=TASK-002 motivo=plan-esqueleto".to_owned(),
            "approve rechazada lote=3 hechas=1 motivo=plan-esqueleto".to_owned(),
        ]))
        .unwrap_or_default();
        let fin = terminado(&t, &id3);
        let resultados: Vec<(&str, Option<&str>)> = fin
            .tareas
            .iter()
            .map(|p| (p.resultado.as_str(), p.motivo.as_deref()))
            .collect();
        assert_eq!(
            resultados,
            [
                ("ok", None),
                ("rechazada", Some("plan-esqueleto")),
                ("desconocido", None),
            ]
        );
        assert_eq!(
            fin.cierre.as_deref(),
            Some("approve rechazada lote=3 hechas=1 motivo=plan-esqueleto")
        );
        assert_eq!(doble.llamadas.load(Ordering::SeqCst), 2);

        // H1 de la ronda 1: si el hijo murio por el plazo (`sin-respuesta`)
        // o no dio linea (`sin-linea`), pudo publicar: `desconocido`, no
        // `error`.
        for motivo in ["sin-respuesta", "sin-linea"] {
            let l = t.lanzar(Verbo::Approve, vistas(&["TASK-001", "TASK-002"]));
            let id = id_de(&l);
            let muerto = Informe::nuevo("approve", Resultado::Error).con("motivo", motivo);
            tx.send(Err(muerto)).unwrap_or_default();
            let fin = terminado(&t, &id);
            for p in &fin.tareas {
                assert_eq!(p.resultado, "desconocido", "{motivo}");
                assert_eq!(p.motivo.as_deref(), Some(motivo));
            }
        }
    }
}
