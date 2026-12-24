//! Flujo neutral de las operaciones del puerto (TASK-139, grupo A1 de la
//! auditoria 4D): lo que no depende de la API de la plataforma (validar la
//! entrada, la idempotencia, la carrera de «ya existe» y las lineas de
//! resultado). Cada adaptador solo lee y escribe su API y traduce lo leido a
//! los tipos de aqui (F1-13, D1a), y asi los dos dan la misma linea byte a
//! byte (RR-15). El transporte es de [`super::conexion`] y la evaluacion de
//! las puertas, de [`super::puertas`].

use std::cell::OnceCell;

use super::conexion::{rama_valida, rol_no_valido, uso};
use super::credenciales::Rol;
use super::{Paso, Personas, PrAbierto, ReglasLeidas, Usuario, puertas};
use crate::contrato::{Informe, Resultado, Valor};
use crate::git::es_sha;
use crate::i18n::catalogo::plataforma as t;
use crate::i18n::{Mensaje, Texto};

/// Nombre de la operacion `abrir-pr`.
pub(crate) const ABRIR_PR: &str = "abrir-pr";

/// Nombre de la operacion `merge-pr`.
pub(crate) const MERGE_PR: &str = "merge-pr";

/// Nombre de la operacion `integrar-en-lote` (F4-7; ADR F1-16, decision 5).
pub(crate) const INTEGRAR_EN_LOTE: &str = "integrar-en-lote";

/// Nombre de la operacion `prs-abiertos`.
pub(crate) const PRS_ABIERTOS: &str = "prs-abiertos";

/// Nombre de la operacion `leer-puertas`.
pub(crate) const LEER_PUERTAS: &str = "leer-puertas";

/// Nombre de la operacion `leer-permisos-ci`.
pub(crate) const LEER_PERMISOS_CI: &str = "leer-permisos-ci";

/// Nombre de la operacion `firma-commit`.
pub(crate) const FIRMA_COMMIT: &str = "firma-commit";

/// Nombre de la operacion `identidad`.
pub(crate) const IDENTIDAD: &str = "identidad";

/// Nombre de la operacion `leer-plan`.
pub(crate) const LEER_PLAN: &str = "leer-plan";

/// Nombre de la operacion `espejo-tablero` (F8-4, adenda de TASK-061 a F1-13).
pub const ESPEJO_TABLERO: &str = "espejo-tablero";

/// Marca que identifica el issue del espejo del tablero: lo que se busca al
/// releer y lo que el cuerpo tiene que llevar.
pub const MARCA_ESPEJO: &str = "<!-- tc2:espejo-tablero -->";

/// Lo que dio la escritura que crea el PR.
pub(crate) enum Creado {
    /// Creado, con su numero.
    Pr(u64),
    /// La plataforma dice que ya existe (GitHub: 422 `already exists`;
    /// GitLab: 409). Lleva el diagnostico de la plataforma por si al releer
    /// no se encuentra abierto.
    YaExiste(Mensaje),
    /// Cualquier otro fallo, ya traducido.
    Fallo(Informe),
}

/// Las lecturas y la escritura de `abrir-pr` de un adaptador.
pub(crate) trait AbrePr {
    /// El PR abierto de `rama` contra `base`, si lo hay.
    fn abierto(&self, rama: &str, base: &str) -> Paso<Option<u64>>;

    /// Comprobacion antes de crear (GitLab abre un MR sin commits: lo
    /// comprueba aqui para dar la misma linea que GitHub). Por defecto,
    /// ninguna.
    fn antes_de_crear(&self, _rama: &str, _base: &str) -> Paso<()> {
        Ok(())
    }

    /// Crea el PR de `rama` contra `base`.
    fn crear(&self, rama: &str, base: &str, titulo: &str, cuerpo: &str) -> Creado;
}

/// `abrir-pr`: valida la entrada, devuelve el PR que ya este abierto
/// (`sin-cambios`) o lo crea. Si al crear la plataforma dice que ya existe
/// (otro proceso lo abrio entre la lectura y la escritura), se relee: el
/// abierto es `sin-cambios`; si sigue sin verse, `conflicto
/// motivo=pr-existente`, la misma linea en las dos plataformas.
pub(crate) fn abrir_pr(
    a: &impl AbrePr,
    rama: &str,
    base: &str,
    titulo: &str,
    cuerpo: &str,
) -> Informe {
    if !rama_valida(rama) || !rama_valida(base) {
        return uso(ABRIR_PR, "rama-invalida", &t::RAMA_NO_VALIDA);
    }
    if titulo.trim().is_empty() || titulo.chars().any(char::is_control) {
        return uso(ABRIR_PR, "titulo-invalido", &t::TITULO_NO_VALIDO);
    }
    let sin_cambios =
        |n: u64| Informe::nuevo(ABRIR_PR, Resultado::SinCambios).con("pr", n.to_string());
    match a.abierto(rama, base) {
        Ok(Some(n)) => return sin_cambios(n),
        Ok(None) => {}
        Err(i) => return i,
    }
    if let Err(i) = a.antes_de_crear(rama, base) {
        return i;
    }
    match a.crear(rama, base, titulo, cuerpo) {
        Creado::Pr(n) => Informe::nuevo(ABRIR_PR, Resultado::Ok).con("pr", n.to_string()),
        Creado::YaExiste(diag) => match a.abierto(rama, base) {
            Ok(Some(n)) => sin_cambios(n),
            Ok(None) => Informe::nuevo(ABRIR_PR, Resultado::Conflicto)
                .con("motivo", "pr-existente")
                .diagnostico(diag),
            Err(i) => i,
        },
        Creado::Fallo(i) => i,
    }
}

/// Un issue abierto tal como lo lee un adaptador: numero, autor (`None` si
/// la cuenta se borro) y cuerpo.
pub(crate) struct IssueLeido {
    pub numero: u64,
    pub autor: Option<Usuario>,
    pub cuerpo: String,
}

/// Las lecturas y escrituras de `espejo-tablero` de un adaptador. Todas con
/// el token de la persona.
pub(crate) trait EscribeEspejo {
    /// La identidad de persona, que tiene que estar en la lista.
    fn persona(&self) -> Paso<()>;

    /// Los issues abiertos del repo (sin PR), de todas las paginas de la
    /// lista.
    fn abiertos(&self) -> Paso<Vec<IssueLeido>>;

    /// Crea el issue y da su numero.
    fn crear(&self, titulo: &str, cuerpo: &str) -> Paso<u64>;

    /// Reescribe el cuerpo del issue `n`.
    fn actualizar(&self, n: u64, cuerpo: &str) -> Paso<()>;
}

/// `espejo-tablero` (persona; F8-4): un unico issue con `cuerpo`, que tiene
/// que llevar [`MARCA_ESPEJO`]. Valida sin llamar, exige la persona y busca
/// los abiertos con la marca y autor de la lista de personas (otro autor no
/// cuenta: nadie suplanta el espejo creando un issue con la marca). Sin
/// ninguno, lo crea (`ok issue=N`); con el mismo cuerpo, `sin-cambios`; si
/// no, reescribe el de numero menor (`ok issue=N actualizado=si`). Si hay
/// mas de uno (dos personas a la vez: los issues no dan «ya existe»),
/// `duplicados=M` dice cuantos sobran. Nada de lo leido sale en la linea.
pub(crate) fn espejo(
    a: &impl EscribeEspejo,
    personas: &Personas,
    titulo: &str,
    cuerpo: &str,
) -> Informe {
    if titulo.trim().is_empty() || titulo.chars().any(char::is_control) {
        return uso(ESPEJO_TABLERO, "titulo-invalido", &t::TITULO_NO_VALIDO);
    }
    if !cuerpo.contains(MARCA_ESPEJO) {
        return uso(ESPEJO_TABLERO, "cuerpo-sin-marca", &t::ESPEJO_SIN_MARCA);
    }
    if let Err(i) = a.persona() {
        return i;
    }
    let mut suyos: Vec<IssueLeido> = match a.abiertos() {
        Ok(v) => v
            .into_iter()
            .filter(|i| i.cuerpo.contains(MARCA_ESPEJO))
            .filter(|i| i.autor.as_ref().is_some_and(|u| u.es_persona(personas)))
            .collect(),
        Err(i) => return i,
    };
    suyos.sort_by_key(|i| i.numero);
    let sobran = suyos.len().saturating_sub(1);
    let con_duplicados = |i: Informe| {
        if sobran > 0 {
            i.con("duplicados", sobran.to_string())
        } else {
            i
        }
    };
    let Some(viejo) = suyos.first() else {
        return match a.crear(titulo, cuerpo) {
            Ok(n) => Informe::nuevo(ESPEJO_TABLERO, Resultado::Ok).con("issue", n.to_string()),
            Err(i) => i,
        };
    };
    let n = viejo.numero.to_string();
    if mismo_cuerpo(&viejo.cuerpo, cuerpo) {
        return con_duplicados(
            Informe::nuevo(ESPEJO_TABLERO, Resultado::SinCambios).con("issue", n),
        );
    }
    match a.actualizar(viejo.numero, cuerpo) {
        Ok(()) => con_duplicados(
            Informe::nuevo(ESPEJO_TABLERO, Resultado::Ok)
                .con("issue", n)
                .con("actualizado", "si"),
        ),
        Err(i) => i,
    }
}

/// El mismo cuerpo salvo finales de linea y blancos al final: una edicion
/// desde la web de la plataforma guarda `\r\n`, y sin esto cada ejecucion
/// reescribiria el issue.
fn mismo_cuerpo(a: &str, b: &str) -> bool {
    a.replace("\r\n", "\n").trim_end() == b.replace("\r\n", "\n").trim_end()
}

/// Entrada de `merge-pr`: el sha completo (sin llamar si no vale) y despues
/// la persona de la lista.
pub(crate) fn entrada_merge(sha: &str, exigir_persona: impl FnOnce() -> Paso<()>) -> Paso<()> {
    if !es_sha(sha) {
        return Err(uso(MERGE_PR, "sha-invalido", &t::SHA_ESPERADO_COMPLETO));
    }
    exigir_persona()
}

/// La tarea de `integrar-en-lote` (el trailer `Tarea:`) y la rama
/// `lote/<nombre>` de su lote (la unica base que se acepta).
#[derive(Debug, Clone, Copy)]
pub(crate) struct EnLote<'a> {
    pub tarea: &'a str,
    pub base: &'a str,
}

/// Entrada de `integrar-en-lote` (agente): el sha completo, el ID de la
/// tarea del trailer y la rama `lote/<nombre>` del lote, sin llamar si no
/// valen.
pub(crate) fn entrada_integrar(sha: &str, lote: EnLote<'_>) -> Paso<()> {
    if !es_sha(sha) {
        return Err(uso(
            INTEGRAR_EN_LOTE,
            "sha-invalido",
            &t::SHA_ESPERADO_COMPLETO,
        ));
    }
    if !crate::tarea::id_valido(lote.tarea) {
        return Err(uso(INTEGRAR_EN_LOTE, "id-invalido", &t::INTEGRAR_SIN_TAREA));
    }
    if !crate::tarea::rama_de_lote_valida(lote.base) {
        return Err(uso(
            INTEGRAR_EN_LOTE,
            "base-invalida",
            &t::INTEGRAR_SIN_LOTE,
        ));
    }
    Ok(())
}

/// `integrar-en-lote` solo mergea un PR cuya base es exactamente la rama de
/// su lote (`esperada`, `lote/<nombre>`; MEN-2 de TASK-086): contra
/// `develop`, `main`, otro `lote/*` u otra, `rechazada
/// motivo=base-no-es-lote` antes de escribir nada (el merge en `develop` es
/// de la persona, F1-6 decision 4).
pub(crate) fn base_de_lote(pr: u64, base: &str, esperada: &str) -> Paso<()> {
    if base == esperada {
        return Ok(());
    }
    Err(Informe::nuevo(INTEGRAR_EN_LOTE, Resultado::Rechazada)
        .con("pr", pr.to_string())
        .con("base", base)
        .con("motivo", "base-no-es-lote")
        .diagnostico(
            Mensaje::nuevo(&t::BASE_NO_ES_LOTE)
                .con("base", base)
                .con("esperada", esperada),
        ))
}

/// Titulo y cuerpo del merge de `integrar-en-lote` del PR `pr` de la tarea
/// `tarea`: el cuerpo es el trailer `Tarea:` que busca la comprobacion del
/// primer padre del lote (ADR F1-16, decision 6).
pub(crate) fn mensaje_integracion(tarea: &str, pr: u64) -> (String, String) {
    (
        format!("Integra {tarea} en el lote (#{pr})"),
        format!("Tarea: {tarea}"),
    )
}

/// Las lecturas que el revisor no hace (F1-6 decision 1): `rechazada
/// motivo=identidad rol=revisor` sin llamar a la plataforma.
pub(crate) fn sin_revisor(op: &str, rol: Rol) -> Paso<()> {
    if rol == Rol::Revisor {
        return Err(rol_no_valido(op, rol));
    }
    Ok(())
}

/// Entrada de `estado-puertas`: el revisor no la lee y la persona tiene
/// que estar en la lista.
pub(crate) fn entrada_estado(rol: Rol, exigir_persona: impl FnOnce() -> Paso<()>) -> Paso<()> {
    sin_revisor(puertas::ESTADO_PUERTAS, rol)?;
    if rol == Rol::Persona {
        exigir_persona()?;
    }
    Ok(())
}

/// El head `leido` del PR tiene que ser el `sha` evaluado (los dos ya en
/// minusculas: `es_sha` no admite otra forma); si no, el merge `op`
/// (`merge-pr` o `integrar-en-lote`) se rechaza con `head-cambiado`.
pub(crate) fn mismo_head(op: &str, pr: u64, leido: Option<&str>, sha: &str) -> Paso<()> {
    if leido == Some(sha) {
        return Ok(());
    }
    Err(Informe::nuevo(op, Resultado::Rechazada)
        .con("pr", pr.to_string())
        .con("motivo", "head-cambiado")
        .diagnostico(Mensaje::nuevo(&t::HEAD_CAMBIADO).con("cita", "")))
}

/// El estado del PR leido antes de evaluarlo (`estado-puertas`) o
/// mergearlo (`merge-pr`): mergeado es `sin-cambios estado=mergeado`, y
/// cerrado sin mergear, `rechazada motivo=pr-cerrado` con el diagnostico
/// `cerrado`.
pub(crate) fn segun_estado(
    op: &str,
    pr: u64,
    mergeado: bool,
    abierto: bool,
    cerrado: &'static Texto,
) -> Paso<()> {
    if mergeado {
        return Err(puertas::mergeado_en(op, pr));
    }
    if !abierto {
        return Err(puertas::pr_cerrado_en(op, pr, cerrado));
    }
    Ok(())
}

/// Un PR (o MR) de la lista de abiertos, tal como lo lee un adaptador.
pub(crate) struct PrLeido {
    /// Numero del PR (en GitLab, el `iid` del MR).
    pub(crate) numero: u64,
    /// Rama de origen.
    pub(crate) rama: String,
    /// Rama base (destino) del PR (TASK-174).
    pub(crate) base: String,
    /// Sha de la cabeza, sin validar (vacio si la API no lo da).
    pub(crate) sha: String,
    /// Si es borrador.
    pub(crate) borrador: bool,
    /// Si la rama de origen es del propio repo (no de un fork).
    pub(crate) propio: bool,
}

/// `prs-abiertos` (adenda de TASK-032 a F1-4 y F1-13): el revisor no lista
/// PR; con lo que da `leer`, los de forks y las ramas que tc2 no habria
/// creado (no casan con ninguna tarea) se saltan, y un sha que no es de 40
/// hex es `invalida` (falla cerrado). El sha va en minusculas y la lista,
/// por numero.
pub(crate) fn prs_abiertos(
    rol: Rol,
    leer: impl FnOnce() -> Paso<Vec<PrLeido>>,
    invalida: impl Fn() -> Informe,
) -> Paso<Vec<PrAbierto>> {
    sin_revisor(PRS_ABIERTOS, rol)?;
    let mut v = Vec::new();
    for p in leer()? {
        if !p.propio || !rama_valida(&p.rama) {
            continue;
        }
        let sha = p.sha.to_ascii_lowercase();
        if !es_sha(&sha) {
            return Err(invalida());
        }
        v.push(PrAbierto {
            numero: p.numero,
            rama: p.rama,
            base: p.base,
            sha,
            borrador: p.borrador,
        });
    }
    v.sort_by_key(|p| p.numero);
    Ok(v)
}

/// Reparto de `pr-mergeado` (TASK-209d; extraido en TASK-214 para que GitHub
/// y GitLab den la misma linea, RR-15): de los `candidatos` que ya casan con
/// la rama, la base y el merge commit, uno es el PR; ninguno,
/// `rechazada motivo=sin-pr-mergeado`, y varios, `rechazada
/// motivo=pr-mergeado-ambiguo prs=...`.
pub(crate) fn unico_mergeado(
    op: &str,
    candidatos: &[u64],
    (rama, base, merge): (&str, &str, &str),
) -> Paso<u64> {
    let diag = |texto| {
        Mensaje::nuevo(texto)
            .con("rama", rama)
            .con("base", base)
            .con("merge", crate::contrato::corto(merge))
    };
    match candidatos {
        [n] => Ok(*n),
        [] => Err(Informe::nuevo(op, Resultado::Rechazada)
            .con("motivo", "sin-pr-mergeado")
            .diagnostico(diag(&t::SIN_PR_MERGEADO))),
        varios => {
            let prs: Vec<String> = varios.iter().map(u64::to_string).collect();
            Err(Informe::nuevo(op, Resultado::Rechazada)
                .con("motivo", "pr-mergeado-ambiguo")
                .con_lista("prs", prs.clone())
                .diagnostico(diag(&t::PR_MERGEADO_AMBIGUO).con("prs", prs.join(","))))
        }
    }
}

/// `leer-puertas` de una rama: valida la rama y el rol, lee lo comun al
/// repo con `comun` y las reglas de la rama, con sus checks publicados,
/// con `por_rama(comun, rama, con_checks)`.
pub(crate) fn leer_puertas<C>(
    rol: Rol,
    rama: &str,
    comun: impl Fn() -> Paso<C>,
    por_rama: impl Fn(&C, &str, bool) -> Paso<ReglasLeidas>,
) -> Paso<ReglasLeidas> {
    leer_rama(rol, rama, true, &OnceCell::new(), &comun, &por_rama)
}

/// `leer-puertas` de varias `ramas` (R1-06 de TASK-035): lo comun al repo
/// se lee una sola vez, al llegar a la primera rama valida (si ninguna lo
/// es, no se lee), y los checks publicados solo en `checks_de`. Un
/// resultado por rama, en el mismo orden.
pub(crate) fn leer_en_lote<C>(
    rol: Rol,
    ramas: &[&str],
    checks_de: &str,
    comun: impl Fn() -> Paso<C>,
    por_rama: impl Fn(&C, &str, bool) -> Paso<ReglasLeidas>,
) -> Vec<Paso<ReglasLeidas>> {
    let leido = OnceCell::new();
    ramas
        .iter()
        .map(|rama| leer_rama(rol, rama, *rama == checks_de, &leido, &comun, &por_rama))
        .collect()
}

fn leer_rama<C>(
    rol: Rol,
    rama: &str,
    con_checks: bool,
    leido: &OnceCell<Paso<C>>,
    comun: &impl Fn() -> Paso<C>,
    por_rama: &impl Fn(&C, &str, bool) -> Paso<ReglasLeidas>,
) -> Paso<ReglasLeidas> {
    validar_puertas(rol, rama)?;
    match leido.get_or_init(comun) {
        Ok(c) => por_rama(c, rama, con_checks),
        Err(i) => Err(i.clone()),
    }
}

/// Rama y rol de `leer-puertas` (agente o persona).
fn validar_puertas(rol: Rol, rama: &str) -> Paso<()> {
    if !rama_valida(rama) {
        return Err(uso(LEER_PUERTAS, "rama-invalida", &t::RAMA_NO_VALIDA));
    }
    sin_revisor(LEER_PUERTAS, rol)
}

/// Un fallo de la escritura del merge, con `pr=` delante.
pub(crate) fn merge_fallido(pr: u64, mut i: Informe) -> Informe {
    i.claves
        .insert(0, ("pr".to_owned(), Valor::Texto(pr.to_string())));
    i
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::{
        ESPEJO_TABLERO, EscribeEspejo, IssueLeido, MARCA_ESPEJO, MERGE_PR, Paso, espejo, mismo_head,
    };
    use crate::contrato::{Informe, Resultado};
    use crate::plataforma::{Personas, Usuario};

    const PERSONA: u64 = 1001;

    /// Plataforma en memoria: issues `(numero, autor, cuerpo)` y lo escrito.
    #[derive(Default)]
    struct Issues {
        hay: RefCell<Vec<(u64, u64, String)>>,
        escrito: RefCell<Vec<String>>,
        sin_persona: bool,
    }

    impl EscribeEspejo for Issues {
        fn persona(&self) -> Paso<()> {
            if self.sin_persona {
                return Err(
                    Informe::nuevo(ESPEJO_TABLERO, Resultado::Rechazada).con("motivo", "identidad")
                );
            }
            Ok(())
        }
        fn abiertos(&self) -> Paso<Vec<IssueLeido>> {
            self.escrito.borrow_mut().push("leer".into());
            Ok(self
                .hay
                .borrow()
                .iter()
                .map(|(n, autor, c)| IssueLeido {
                    numero: *n,
                    autor: Some(Usuario {
                        login: "x".into(),
                        id: *autor,
                        tipo: "User".into(),
                    }),
                    cuerpo: c.clone(),
                })
                .collect())
        }
        fn crear(&self, _titulo: &str, cuerpo: &str) -> Paso<u64> {
            let n = 40 + self.hay.borrow().len() as u64;
            self.hay.borrow_mut().push((n, PERSONA, cuerpo.into()));
            self.escrito.borrow_mut().push(format!("crear {n}"));
            Ok(n)
        }
        fn actualizar(&self, n: u64, cuerpo: &str) -> Paso<()> {
            for i in self.hay.borrow_mut().iter_mut().filter(|i| i.0 == n) {
                i.2 = cuerpo.into();
            }
            self.escrito.borrow_mut().push(format!("actualizar {n}"));
            Ok(())
        }
    }

    fn cuerpo(texto: &str) -> String {
        format!("{MARCA_ESPEJO}\n{texto}")
    }

    fn lanzar(a: &Issues, c: &str) -> String {
        espejo(a, &Personas::nuevas([PERSONA]), "Tablero de TaskCode", c).linea()
    }

    /// F8-4, criterio 1 de TASK-061a: crea si no hay, `sin-cambios` con el
    /// mismo cuerpo, `actualizado=si` sobre el mismo issue si cambia, y
    /// nunca un segundo `crear`.
    #[test]
    fn espejo_idempotente() {
        let a = Issues::default();
        assert_eq!(lanzar(&a, &cuerpo("v1")), "espejo-tablero ok issue=40");
        assert_eq!(
            lanzar(&a, &cuerpo("v1")),
            "espejo-tablero sin-cambios issue=40"
        );
        assert_eq!(
            lanzar(&a, &cuerpo("v2")),
            "espejo-tablero ok issue=40 actualizado=si"
        );
        assert_eq!(
            lanzar(&a, &cuerpo("v2")),
            "espejo-tablero sin-cambios issue=40"
        );
        // Guardado con CRLF (edicion web) y blancos al final: el mismo.
        a.hay.borrow_mut()[0].2 = cuerpo("v2\r\nfin\r\n");
        assert_eq!(
            lanzar(&a, &cuerpo("v2\nfin")),
            "espejo-tablero sin-cambios issue=40"
        );
        assert_eq!(
            *a.escrito.borrow(),
            [
                "leer",
                "crear 40",
                "leer",
                "leer",
                "actualizar 40",
                "leer",
                "leer"
            ]
        );
    }

    /// El issue con la marca de alguien de fuera de la lista no cuenta (se
    /// crea el propio); con dos propios se actualiza el de numero menor y se
    /// avisa de los que sobran.
    #[test]
    fn espejo_ignora_autores_de_fuera_y_avisa_duplicados() {
        let a = Issues::default();
        a.hay.borrow_mut().push((7, 4242, cuerpo("falso")));
        a.hay.borrow_mut().push((8, PERSONA, "sin marca".into()));
        assert_eq!(lanzar(&a, &cuerpo("v1")), "espejo-tablero ok issue=42");
        a.hay.borrow_mut().push((30, PERSONA, cuerpo("otro")));
        assert_eq!(
            lanzar(&a, &cuerpo("v1")),
            "espejo-tablero ok issue=30 actualizado=si duplicados=1"
        );
        assert_eq!(
            lanzar(&a, &cuerpo("v1")),
            "espejo-tablero sin-cambios issue=30 duplicados=1"
        );
    }

    /// Entrada mala o persona que no vale: sin leer ni escribir.
    #[test]
    fn espejo_valida_antes_de_llamar() {
        let a = Issues::default();
        assert_eq!(
            lanzar(&a, "sin la marca"),
            "espejo-tablero uso motivo=cuerpo-sin-marca"
        );
        let r = espejo(&a, &Personas::nuevas([PERSONA]), " ", &cuerpo("v1"));
        assert_eq!(r.linea(), "espejo-tablero uso motivo=titulo-invalido");
        let a = Issues {
            sin_persona: true,
            ..Issues::default()
        };
        assert_eq!(
            lanzar(&a, &cuerpo("v1")),
            "espejo-tablero rechazada motivo=identidad"
        );
        assert!(a.escrito.borrow().is_empty());
    }

    /// TASK-157 (MEN-1 de la revision 1): sin head leido (un MR de GitLab
    /// sin `sha`) tambien es `head-cambiado`; solo el mismo sha pasa.
    #[test]
    fn mismo_head_sin_head_leido_es_head_cambiado() {
        let sha = "a".repeat(40);
        assert!(mismo_head(MERGE_PR, 12, Some(&sha), &sha).is_ok());
        for leido in [None, Some("b".repeat(40))] {
            let r = mismo_head(MERGE_PR, 12, leido.as_deref(), &sha);
            let linea = r.err().map(|i| i.linea()).unwrap_or_default();
            assert_eq!(
                linea, "merge-pr rechazada pr=12 motivo=head-cambiado",
                "{leido:?}"
            );
        }
    }
}
