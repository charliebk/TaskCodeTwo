//! Plan de `desinstalar --taskcode --proyecto --desde <sha>` (F9-10, TASK-093a;
//! ADR F1-12, adenda TASK-211): quita del proyecto lo que deja TaskCode (0.16 a 0.2x) sin
//! perder ningun dato.
//!
//! Primero la puerta: el informe sin perdida de `actualizar --informe
//! --desde <sha>` ([`crate::migrar::sin_perdida`]). Si no esta en verde
//! (`perdidos`, `sin-migracion`, `sin-origen`...), una sola linea `clase=
//! informe` que bloquea: `rechazada` sin tocar nada, tambien con
//! `--simular`. En verde, cada linea dice el tipo de su dato (`dato=`) y,
//! si esta en el legado, donde (`a=<migracion>:<ruta>`), sacados del
//! veredicto y del catalogo ([`legado`]), sin recalcular:
//!
//! - cada fichero de `.git/taskcode/` igual en el legado se borra solo si
//!   sus bytes siguen siendo los comparados ([`Efecto::FicheroSi`]);
//!   `cadena.lock` (fila 77) es `regenerado`; uno cambiado tras migrar (o
//!   que el informe no comparo) se conserva y bloquea (decision 6); luego
//!   sus carpetas, si quedan vacias;
//! - `logs/` y `.claude/` (filas 78 y 79) son del proyecto: se conservan;
//! - lo versionado de tipo legado (filas 36, 69, 70, 83-85) lo quita la
//!   persona con `git rm` (decision 5): `tc2` no escribe en `develop`.
//!
//! No toca la rama de estado, ni `develop`, ni la config de formato 2.

use std::collections::BTreeMap;
use std::path::Path;

use super::{Accion, Contexto, Decision, Efecto, NOMBRE, t};
use crate::contrato::{Informe, Resultado};
use crate::git::estado::{dir_comun, entradas_de_arbol};
use crate::git::localizar_principal;
use crate::huella::DUENO_TASKCODE;
use crate::i18n::Mensaje;
use crate::i18n::catalogo::desinstalar as txt;
use crate::instalacion::Shell;
use crate::migrar::legado::{self, Tipo};
use crate::migrar::{Veredicto, recorrer_git_taskcode};

/// Clase de la linea de la puerta.
const CLASE_INFORME: &str = "informe";

/// Motivo de un fichero de `.git/taskcode/` que no es el del legado.
const CAMBIADO: &str = "cambiado-tras-migrar";

/// Motivo de un fichero de `.git/taskcode/` sin copia en el legado.
const SIN_COPIA: &str = "no-esta-en-el-legado";

/// Las carpetas del proyecto que TaskCode usa y no son suyas (filas 78 y 79).
const DEL_PROYECTO: [&str; 2] = ["logs", ".claude"];

/// La linea que para el plan: el informe de `desde` no esta en verde.
fn puerta(desde: &str, motivo: &str) -> Accion {
    let mut a =
        Accion::nueva(desde, CLASE_INFORME, DUENO_TASKCODE, Decision::Conserva).motivo(motivo);
    a.extra.bloquea = true;
    a
}

/// Una linea de TaskCode que se borra con `efecto`.
fn borra(ruta: &Path, clase: &'static str, efecto: Efecto) -> Accion {
    let mut a = Accion::nueva(t(ruta), clase, DUENO_TASKCODE, Decision::Borra);
    a.efecto = efecto;
    a
}

/// El tipo del dato de la ruta `ruta` en el catalogo: `legado` si va al
/// legado ([`legado::al_legado`], tambien por la regla por defecto) y, si
/// no, el de su fila ([`legado::fila_fichero`]).
fn tipo_de(ruta: &str) -> Option<Tipo> {
    if legado::al_legado(ruta).is_some() {
        return Some(Tipo::Legado);
    }
    legado::fila_fichero(ruta).map(|x| x.tipo)
}

/// El diagnostico de la linea que bloquea, si es de este plan.
pub(super) fn diagnostico(b: &Accion) -> Option<Mensaje> {
    match (b.clase, b.motivo.as_deref()) {
        (CLASE_INFORME, Some(m)) => Some(
            Mensaje::nuevo(&txt::INFORME_NO_VERDE)
                .con("desde", b.ruta.as_str())
                .con("motivo", m),
        ),
        (_, Some(CAMBIADO)) => {
            Some(Mensaje::nuevo(&txt::CAMBIADO_TRAS_MIGRAR).con("ruta", b.ruta.as_str()))
        }
        (_, Some(SIN_COPIA)) => {
            Some(Mensaje::nuevo(&txt::NO_ESTA_EN_EL_LEGADO).con("ruta", b.ruta.as_str()))
        }
        _ => None,
    }
}

/// El plan de `--taskcode --proyecto --desde <desde>` en el proyecto de `c.dir`.
pub(super) fn plan_proyecto(
    desde: &str,
    c: &Contexto<'_>,
    v: &mut Vec<Accion>,
) -> Result<(), Informe> {
    let veredicto = match crate::migrar::sin_perdida(c.git, c.dir, desde) {
        Ok(x) if x.perdidos.is_empty() => x,
        Ok(_) => {
            v.push(puerta(desde, "perdidos"));
            return Ok(());
        }
        Err(i) if i.resultado == Resultado::Rechazada => {
            v.push(puerta(desde, i.valor("motivo").unwrap_or("rechazada")));
            return Ok(());
        }
        Err(i) => return Err(i.renombrado(NOMBRE)),
    };
    let principal = localizar_principal(c.git, c.dir).map_err(|i| i.renombrado(NOMBRE))?;
    let comun = dir_comun(c.git, &principal, NOMBRE)?;
    git_taskcode(&comun, &veredicto, v)?;
    for carpeta in DEL_PROYECTO {
        let p = principal.join(carpeta);
        if p.exists() {
            let mut a = Accion::nueva(t(&p), "carpeta", "proyecto", Decision::Conserva);
            a.extra.dato = Some(Tipo::DelProyecto.nombre());
            v.push(a);
        }
    }
    versionados(c, &principal, &veredicto, v)
}

/// Las lineas de `.git/taskcode/` de la carpeta comun `comun` frente al
/// veredicto `ver`: sus ficheros en orden de ruta y despues sus carpetas, de
/// la mas honda a la raiz. Nada si no existe.
pub(super) fn git_taskcode(
    comun: &Path,
    ver: &Veredicto,
    v: &mut Vec<Accion>,
) -> Result<(), Informe> {
    let Some((ficheros, carpetas)) =
        recorrer_git_taskcode(comun).map_err(|i| i.renombrado(NOMBRE))?
    else {
        return Ok(());
    };
    for f in &ficheros {
        let tipo = tipo_de(&f.ruta);
        let local = ver.locales.iter().find(|l| l.ruta == f.ruta);
        let igual = local.filter(|_| !ver.cambiados.contains(&f.ruta));
        let mut a = match (igual, tipo) {
            (Some(l), _) => borra(
                &f.path,
                "git-taskcode",
                Efecto::FicheroSi {
                    ruta: f.path.clone(),
                    hash: l.hash.clone(),
                },
            ),
            // Sin dato propio (`cadena.lock`): se borra si no cambia.
            (None, Some(Tipo::Regenerado)) => {
                let Some(bytes) = crate::lectura::opcional(NOMBRE, &f.path)? else {
                    continue;
                };
                borra(
                    &f.path,
                    "git-taskcode",
                    Efecto::FicheroSi {
                        ruta: f.path.clone(),
                        hash: distribucion::sha256::hex(&bytes),
                    },
                )
            }
            // Lo que no es lo del legado: borrarlo lo perderia. Cambiado
            // tras migrar, o que nunca llego al legado (con token, o
            // aparecido entre el informe y el plan).
            (None, _) => {
                let motivo = if local.is_some() { CAMBIADO } else { SIN_COPIA };
                let mut a = Accion::nueva(
                    t(&f.path),
                    "git-taskcode",
                    DUENO_TASKCODE,
                    Decision::Conserva,
                )
                .motivo(motivo);
                a.extra.bloquea = true;
                a
            }
        };
        a.extra.dato = tipo.map(Tipo::nombre);
        a.extra.a = local.map(|l| l.a.clone());
        v.push(a);
    }
    for d in &carpetas {
        v.push(borra(
            &d.path,
            "carpeta",
            Efecto::CarpetaSiVacia(d.path.clone()),
        ));
    }
    Ok(())
}

/// Lo versionado de tipo legado en el commit actual (filas 36, 69, 70 y
/// 83-85; la config no, que tras migrar es la de formato 2): lo quita la
/// persona con `git rm` si su copia del legado de la migracion es igual
/// (decision 5); si no, se conserva y se dice.
fn versionados(
    c: &Contexto<'_>,
    principal: &Path,
    ver: &Veredicto,
    v: &mut Vec<Accion>,
) -> Result<(), Informe> {
    let en_legado: BTreeMap<String, String> =
        entradas_de_arbol(c.git, principal, NOMBRE, &ver.migracion)?
            .into_iter()
            .map(|e| (e.ruta, e.sha))
            .collect();
    let shell = Shell::de_sistema(c.entorno.sistema);
    for e in entradas_de_arbol(c.git, principal, NOMBRE, "HEAD")? {
        let de_tipo_legado = legado::fila_fichero(&e.ruta).is_some_and(|x| x.tipo == Tipo::Legado);
        if !de_tipo_legado || e.ruta == crate::config::RUTA {
            continue;
        }
        let Some(al) = legado::al_legado(&e.ruta) else {
            continue;
        };
        let mut a = Accion::nueva(
            t(&principal.join(&e.ruta)),
            "versionado",
            DUENO_TASKCODE,
            Decision::Persona,
        );
        a = if en_legado.get(&al.destino) == Some(&e.sha) {
            a.motivo("versionado")
                .orden(format!("git rm -- {}", shell.comillas(&e.ruta)))
        } else {
            a.decision = Decision::Conserva;
            a.motivo("distinto-del-legado")
        };
        a.extra.dato = Some(Tipo::Legado.nombre());
        a.extra.a = Some(format!("{}:{}", ver.migracion, al.destino));
        v.push(a);
    }
    Ok(())
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::migrar::LocalComparado;

    /// T6 de TASK-093a (decision 6): un fichero de `.git/taskcode/` que el
    /// veredicto da por cambiado tras migrar se conserva y bloquea, con su
    /// dato y donde esta su copia; el igual se borra comprobando sus bytes;
    /// `cadena.lock`, sin legado, es `regenerado`; uno que el informe no
    /// comparo (nunca llego al legado) tambien bloquea, con su propio motivo
    /// (ronda 1); las carpetas, al final y de dentro afuera.
    #[test]
    fn cambiado_tras_migrar_bloquea() -> std::io::Result<()> {
        let comun = crate::git::prueba::carpeta("desinstalar-taskcode-cambiado")?;
        let raiz = comun.join("taskcode");
        std::fs::create_dir_all(raiz.join("gitflow"))?;
        std::fs::write(raiz.join("puertas.log"), "nuevo\n")?;
        std::fs::write(raiz.join("progreso.json"), "{}\n")?;
        std::fs::write(raiz.join("cadena.lock"), "")?;
        std::fs::write(raiz.join("gitflow/x.log"), "x\n")?;
        let local = |r: &str, hash: &str| LocalComparado {
            ruta: format!(".git/taskcode/{r}"),
            a: format!("m:legado/git-taskcode/{r}"),
            hash: hash.to_owned(),
        };
        let ver = Veredicto {
            migracion: "m".to_owned(),
            locales: vec![local("progreso.json", "h1"), local("puertas.log", "h2")],
            cambiados: vec![".git/taskcode/puertas.log".to_owned()],
            ..Veredicto::default()
        };
        let mut v = Vec::new();
        git_taskcode(&comun, &ver, &mut v).unwrap();
        let p = |r: &str| crate::contrato::escapar_valor(&t(&raiz.join(r)), false);
        let raiz_t = crate::contrato::escapar_valor(&t(&raiz), false);
        let lineas: Vec<String> = v.iter().map(Accion::linea).collect();
        assert_eq!(
            lineas,
            [
                format!(
                    "accion ruta={} clase=git-taskcode dueno=taskcode-016 decision=borra dato=regenerado",
                    p("cadena.lock")
                ),
                format!(
                    "accion ruta={} clase=git-taskcode dueno=taskcode-016 decision=conserva motivo=no-esta-en-el-legado dato=legado",
                    p("gitflow/x.log")
                ),
                format!(
                    "accion ruta={} clase=git-taskcode dueno=taskcode-016 decision=borra dato=legado a=m:legado/git-taskcode/progreso.json",
                    p("progreso.json")
                ),
                format!(
                    "accion ruta={} clase=git-taskcode dueno=taskcode-016 decision=conserva motivo=cambiado-tras-migrar dato=legado a=m:legado/git-taskcode/puertas.log",
                    p("puertas.log")
                ),
                format!(
                    "accion ruta={} clase=carpeta dueno=taskcode-016 decision=borra",
                    p("gitflow")
                ),
                format!("accion ruta={raiz_t} clase=carpeta dueno=taskcode-016 decision=borra"),
            ]
        );
        let bloquean: Vec<bool> = v.iter().map(|a| a.extra.bloquea).collect();
        assert_eq!(bloquean, [false, true, false, true, false, false]);
        assert_eq!(
            v.get(2).map(|a| a.efecto.clone()),
            Some(Efecto::FicheroSi {
                ruta: raiz.join("progreso.json"),
                hash: "h1".to_owned()
            })
        );
        assert_eq!(
            v.get(3)
                .and_then(diagnostico)
                .map(|m| m.texto(crate::i18n::Idioma::Es)),
            Some(format!(
                "no se ha tocado nada: {} cambio despues de la migracion y lo nuevo no esta en el legado. Copialo donde quieras conservarlo (o borralo tu) y repite",
                t(&raiz.join("puertas.log"))
            ))
        );
        assert_eq!(
            v.get(1)
                .and_then(diagnostico)
                .map(|m| m.texto(crate::i18n::Idioma::Es)),
            Some(format!(
                "no se ha tocado nada: {} no tiene copia en el legado de la migracion. Copialo donde quieras conservarlo (o borralo tu) y repite",
                t(&raiz.join("gitflow/x.log"))
            ))
        );
        Ok(())
    }
}
