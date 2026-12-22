//! Soporte comun de los dobles de `Plataforma` de los tests (A8-05): cada
//! doble implementa [`Parcial`] solo con lo que usa y se pasa envuelto en
//! [`Doble`]. Una operacion que el test no espera hace `panic!` con su nombre
//! del contrato, en vez de devolver un error en silencio. Es el mismo fichero
//! para los tests de integracion y para los unitarios: `plataforma::prueba`
//! lo incluye con `#[path]` (4D-29), y alli `tc2::` resuelve al propio crate
//! por el alias `extern crate self as tc2` de `lib.rs`, solo en test.

use std::cell::RefCell;
use std::ffi::OsString;
use std::rc::Rc;

use tc2::contrato::{Informe, Resultado};
use tc2::plataforma::{
    Firma, ModeloPuertas, Paso, Plataforma, PrAbierto, ReglasLeidas, RevisionPublicada, Rol,
    Usuario, puertas,
};

/// Las operaciones de `Plataforma` que un doble puede dar. Por defecto,
/// todas hacen `panic!` con el nombre de la operacion.
pub trait Parcial {
    fn prs_abiertos(&self, _rol: Rol) -> Paso<Vec<PrAbierto>> {
        inesperada("prs-abiertos")
    }
    fn abrir_pr(&self, _rama: &str, _base: &str, _titulo: &str, _cuerpo: &str) -> Informe {
        inesperada("abrir-pr")
    }
    fn entorno_push(&self, _url_remoto: &str) -> Paso<Vec<(OsString, OsString)>> {
        inesperada("entorno-push")
    }
    /// Derivada, no una operacion de red: sin URL salvo que el doble la dé.
    fn url_pr(&self, _pr: u64) -> Option<String> {
        None
    }
    fn leer_revision(&self, _rol: Rol, _pr: u64, _origen: u64) -> Paso<RevisionPublicada> {
        inesperada("leer-revision")
    }
    fn pr_mergeado(&self, _rol: Rol, _rama: &str, _base: &str, _merge: &str) -> Paso<u64> {
        inesperada("pr-mergeado")
    }
    fn estado_puertas(&self, _rol: Rol, _pr: u64, _modelo: &ModeloPuertas) -> Informe {
        inesperada("estado-puertas")
    }
    fn merge_pr(&self, _pr: u64, _sha: &str) -> Informe {
        inesperada("merge-pr")
    }
    fn espejo_tablero(&self, _titulo: &str, _cuerpo: &str) -> Informe {
        inesperada("espejo-tablero")
    }
    fn integrar_en_lote(&self, _pr: u64, _sha: &str, _tarea: &str, _base: &str) -> Informe {
        inesperada("integrar-en-lote")
    }
    fn leer_puertas(&self, _rol: Rol, _rama: &str) -> Paso<ReglasLeidas> {
        inesperada("leer-puertas")
    }
    fn leer_permisos_ci(&self) -> Informe {
        inesperada("leer-permisos-ci")
    }
    fn firma_commit(&self, _sha: &str) -> Paso<Firma> {
        inesperada("firma-commit")
    }
    fn identidad(&self, _rol: Rol) -> Paso<Usuario> {
        inesperada("identidad")
    }
}

fn inesperada(op: &str) -> ! {
    panic!("doble de Plataforma: {op} no se esperaba")
}

/// Envoltorio que da `Plataforma` a un [`Parcial`]. Las operaciones que
/// [`Parcial`] no recoge siguen con el defecto del trait.
pub struct Doble<P>(pub P);

impl<P: Parcial> Plataforma for Doble<P> {
    fn prs_abiertos(&self, rol: Rol) -> Paso<Vec<PrAbierto>> {
        self.0.prs_abiertos(rol)
    }
    fn abrir_pr(&self, rama: &str, base: &str, titulo: &str, cuerpo: &str) -> Informe {
        self.0.abrir_pr(rama, base, titulo, cuerpo)
    }
    fn entorno_push(&self, url_remoto: &str) -> Paso<Vec<(OsString, OsString)>> {
        self.0.entorno_push(url_remoto)
    }
    fn url_pr(&self, pr: u64) -> Option<String> {
        self.0.url_pr(pr)
    }
    fn leer_revision(&self, rol: Rol, pr: u64, origen: u64) -> Paso<RevisionPublicada> {
        self.0.leer_revision(rol, pr, origen)
    }
    fn pr_mergeado(&self, rol: Rol, rama: &str, base: &str, merge: &str) -> Paso<u64> {
        self.0.pr_mergeado(rol, rama, base, merge)
    }
    fn estado_puertas(&self, rol: Rol, pr: u64, modelo: &ModeloPuertas) -> Informe {
        self.0.estado_puertas(rol, pr, modelo)
    }
    fn merge_pr(&self, pr: u64, sha: &str) -> Informe {
        self.0.merge_pr(pr, sha)
    }
    fn espejo_tablero(&self, titulo: &str, cuerpo: &str) -> Informe {
        self.0.espejo_tablero(titulo, cuerpo)
    }
    fn integrar_en_lote(&self, pr: u64, sha: &str, tarea: &str, base: &str) -> Informe {
        self.0.integrar_en_lote(pr, sha, tarea, base)
    }
    fn leer_puertas(&self, rol: Rol, rama: &str) -> Paso<ReglasLeidas> {
        self.0.leer_puertas(rol, rama)
    }
    fn leer_permisos_ci(&self) -> Informe {
        self.0.leer_permisos_ci()
    }
    fn firma_commit(&self, sha: &str) -> Paso<Firma> {
        self.0.firma_commit(sha)
    }
    fn identidad(&self, rol: Rol) -> Paso<Usuario> {
        self.0.identidad(rol)
    }
}

/// Estado de la plataforma doble de `finish` y `release`: da `abiertos` (sin
/// los ya mergeados) y `puertas`, apunta los roles, los modelos, los PR
/// abiertos (rama, base,
/// titulo y cuerpo; `abrir-pr` da el PR `pr_nuevo`) y los merges pedidos y,
/// al mergear, corre `mergear` (el merge de verdad en el remoto). Con
/// `en_cola` (TASK-173), `merge-pr` queda `esperando motivo=en-cola` y el PR
/// sigue abierto, como con la merge queue de GitHub. TASK-209d: da
/// `pr_mergeado` (apunta rama, base y merge pedidos) y, en `leer-revision`,
/// lo de `revision` solo al origen que lleva (a otro, `esperando
/// motivo=sin-check`, como GitHub); sin ellos, `panic!`.
#[derive(Default)]
pub struct Apuntes {
    pub abiertos: Vec<PrAbierto>,
    pub puertas: Option<Informe>,
    pub pr_nuevo: u64,
    pub roles: RefCell<Vec<Rol>>,
    pub modelos: RefCell<Vec<ModeloPuertas>>,
    pub abiertos_nuevos: RefCell<Vec<[String; 4]>>,
    pub merges: RefCell<Vec<(u64, String)>>,
    pub mergear: Option<Box<dyn Fn()>>,
    pub en_cola: bool,
    pub encolados: RefCell<Vec<(u64, String)>>,
    pub pr_mergeado: Option<Paso<u64>>,
    pub mergeados: RefCell<Vec<[String; 3]>>,
    pub revision: Option<(u64, Paso<RevisionPublicada>)>,
    pub lecturas: RefCell<Vec<(u64, u64)>>,
}

impl Parcial for Rc<Apuntes> {
    fn prs_abiertos(&self, rol: Rol) -> Paso<Vec<PrAbierto>> {
        self.roles.borrow_mut().push(rol);
        // Como la plataforma real: un PR ya mergeado no esta abierto.
        let merges = self.merges.borrow();
        let abierto = |p: &&PrAbierto| !merges.iter().any(|(n, _)| *n == p.numero);
        Ok(self.abiertos.iter().filter(abierto).cloned().collect())
    }
    fn abrir_pr(&self, rama: &str, base: &str, titulo: &str, cuerpo: &str) -> Informe {
        let pedido = [rama, base, titulo, cuerpo].map(str::to_owned);
        self.abiertos_nuevos.borrow_mut().push(pedido);
        Informe::nuevo("abrir-pr", Resultado::Ok).con("pr", self.pr_nuevo.to_string())
    }
    fn estado_puertas(&self, rol: Rol, _: u64, modelo: &ModeloPuertas) -> Informe {
        self.roles.borrow_mut().push(rol);
        self.modelos.borrow_mut().push(modelo.clone());
        self.puertas
            .clone()
            .unwrap_or_else(|| Informe::nuevo(puertas::ESTADO_PUERTAS, Resultado::Error))
    }
    fn merge_pr(&self, pr: u64, sha: &str) -> Informe {
        if self.en_cola {
            self.encolados.borrow_mut().push((pr, sha.to_owned()));
            return Informe::nuevo("merge-pr", Resultado::Esperando)
                .con("pr", pr.to_string())
                .con("motivo", "en-cola");
        }
        self.merges.borrow_mut().push((pr, sha.to_owned()));
        if let Some(m) = &self.mergear {
            m();
        }
        Informe::nuevo("merge-pr", Resultado::Ok)
    }
    fn pr_mergeado(&self, rol: Rol, rama: &str, base: &str, merge: &str) -> Paso<u64> {
        self.roles.borrow_mut().push(rol);
        self.mergeados
            .borrow_mut()
            .push([rama, base, merge].map(str::to_owned));
        match &self.pr_mergeado {
            Some(r) => r.clone(),
            None => inesperada("pr-mergeado"),
        }
    }
    fn leer_revision(&self, rol: Rol, pr: u64, origen: u64) -> Paso<RevisionPublicada> {
        self.roles.borrow_mut().push(rol);
        self.lecturas.borrow_mut().push((pr, origen));
        match &self.revision {
            Some((o, r)) if *o == origen => r.clone(),
            Some(_) => Err(Informe::nuevo("leer-revision", Resultado::Esperando)
                .con("pr", pr.to_string())
                .con("motivo", "sin-check")),
            None => inesperada("leer-revision"),
        }
    }
}

/// Plataforma a la que no se le puede pedir nada (cualquier operacion es
/// `panic!`).
#[derive(Clone)]
pub struct Nada;

impl Parcial for Nada {}
