//! Los `tarea.md` de la rama de estado, de los dos formatos, leidos en un
//! solo proceso (F2-4b). Quien los usa decide que hacer con los que no se
//! leen: `next` los cuenta en `ilegibles=` (TASK-030 C4), `new` los salta e
//! `import` se rechaza con `tarea-ilegible` (TASK-120).

use super::lectura::Estado;
use super::transaccion::Fallo;
use crate::git::Cambio;
use crate::i18n::catalogo::comun as txt;
use crate::i18n::{Mensaje, Texto};
use crate::tarea::{
    Asignado, Cuerpo, DESCARTADA, Documento, ErrorTarea, TERMINADA, Tarea, Transicion,
};

/// `<carpeta de tarea>/tarea.md` en la raiz (la rama de estado es plana,
/// ADR F1-1), con la carpeta segun [`crate::tarea::id_de_carpeta`].
pub fn es_tarea_md(ruta: &str) -> bool {
    ruta.split_once('/')
        .is_some_and(|(c, r)| r == "tarea.md" && crate::tarea::id_de_carpeta(c).is_some())
}

/// Un `tarea.md` con su ruta y su lectura.
pub type Leida = (String, Result<Documento, ErrorTarea>);

/// Cada `tarea.md` de `rutas` con su lectura, en orden de ruta. Un fallo de
/// git es [`Fallo`]; un `tarea.md` que no se entiende va con su error.
pub fn tareas(estado: &dyn Estado, rutas: &[String]) -> Result<Vec<Leida>, Fallo> {
    let mds: Vec<String> = rutas.iter().filter(|r| es_tarea_md(r)).cloned().collect();
    let textos = estado.leer_varios(&mds)?;
    Ok(leidas(mds, textos))
}

/// Cada ruta con la lectura de su texto (en el mismo orden). Una ruta
/// listada cuyo blob no se pudo leer (`None`) va con su error, no se salta
/// en silencio (TASK-121): quien la usa la trata como ilegible.
pub fn leidas(rutas: Vec<String>, textos: Vec<Option<String>>) -> Vec<Leida> {
    rutas
        .into_iter()
        .zip(textos)
        .map(|(r, t)| {
            let leida = t.map_or_else(
                || Err(ErrorTarea::general("no se pudo leer el fichero")),
                |t| crate::tarea::leer(&t),
            );
            (r, leida)
        })
        .collect()
}

/// El `tarea.md` de `id` en formato 2, para cambiarlo: la lectura comun de
/// las operaciones de una tarea (`start`, `descartar`, `pausa`, `reanudar`).
/// Sin el fichero, `rechazada motivo=no-existe`; en formato 1 de la 0.16,
/// `formato-1` (se convierte con `tc2 actualizar`); si no se entiende,
/// `ilegible`. Los diagnosticos llevan el ID.
pub fn tarea_de(estado: &dyn Estado, id: &str) -> Result<(Tarea, Cuerpo), Fallo> {
    let rechazo = |motivo: &str, m: Mensaje| Fallo::de_tarea(motivo, m, id);
    let Some(texto) = estado.leer(&format!("{id}/tarea.md"))? else {
        return Err(rechazo("no-existe", Mensaje::nuevo(&txt::TAREA_NO_EXISTE)));
    };
    match crate::tarea::leer(&texto) {
        Ok(Documento::Formato2(t, c)) => Ok((t, c)),
        Ok(Documento::Formato1(..)) => {
            Err(rechazo("formato-1", Mensaje::nuevo(&txt::TAREA_FORMATO_1)))
        }
        Err(e) => Err(rechazo(
            "ilegible",
            Mensaje::nuevo(&txt::TAREA_ILEGIBLE).con("error", e.to_string()),
        )),
    }
}

/// El rechazo de la tarea `id` si su `asignado_a` es otra persona que
/// `quien`, comun a las operaciones de una tarea: `None` si no la lleva
/// nadie o la lleva el. La de una persona de la lista se rechaza con `ajena`
/// (motivo y texto de la orden: `tomada` en `start`, `de-otra-persona` en
/// `descartar`, `pausa` y `reanudar`) y devuelve su login; un texto heredado
/// de la 0.16, `asignado-heredado` en todas.
pub fn de_otra_persona(
    id: &str,
    asignado_a: Option<&Asignado>,
    quien: &Asignado,
    orden: &str,
    ajena: (&str, &'static Texto),
) -> Option<(Fallo, Option<String>)> {
    let a = asignado_a.filter(|a| !a.misma_persona(quien))?;
    let rechazo = |motivo: &str, m: Mensaje| Fallo::de_tarea(motivo, m, id);
    Some(match (a.login(), a.heredado()) {
        (Some(login), _) => (
            rechazo(ajena.0, Mensaje::nuevo(ajena.1).con("login", login)),
            Some(login.to_owned()),
        ),
        (None, texto) => (
            rechazo(
                "asignado-heredado",
                Mensaje::nuevo(&txt::TAREA_ASIGNADO_HEREDADO)
                    .con("texto", texto.unwrap_or_default())
                    .con("orden", orden),
            ),
            None,
        ),
    })
}

/// El `tarea.md` de `id` tras la fase `fase` (4D-17): `actualizado` con el
/// dia de `instante` y la fila de `## Transiciones` con el instante, la
/// fase, el modo, quien decidio y la version de tc2. El resto del
/// frontmatter (el estado nuevo...) lo pone antes quien llama; `t` y
/// `cuerpo` quedan como se escribieron.
pub fn cambio_de_fase(
    id: &str,
    t: &mut Tarea,
    cuerpo: &mut Cuerpo,
    instante: &str,
    fase: &str,
    modo: &str,
    decidido_por: &str,
) -> Cambio {
    instante
        .get(..10)
        .unwrap_or_default()
        .clone_into(&mut t.actualizado);
    cuerpo.anadir_transicion(&Transicion {
        fecha: instante,
        fase,
        modo,
        decidido_por,
        version: crate::VERSION,
    });
    Cambio::nuevo(format!("{id}/tarea.md"), t.escribir(cuerpo))
}

/// El rechazo de la tarea `id` en un `estado` que no admite la `orden`
/// (no es de `admitidos`): `terminada`, `descartada` o `estado-no-valido`.
pub fn por_estado(id: &str, estado: &str, orden: &str, admitidos: &[&str]) -> Fallo {
    let (motivo, m) = match estado {
        TERMINADA => ("terminada", Mensaje::nuevo(&txt::TAREA_TERMINADA)),
        DESCARTADA => ("descartada", Mensaje::nuevo(&txt::TAREA_DESCARTADA)),
        otro => (
            "estado-no-valido",
            Mensaje::nuevo(&txt::TAREA_ESTADO_NO_VALIDO)
                .con("estado", otro)
                .con("estados", admitidos.join(", ")),
        ),
    };
    Fallo::de_tarea(motivo, m.con("orden", orden), id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::Idioma;

    /// Motivo y diagnostico (en los dos idiomas) de un rechazo.
    fn partes(f: &Fallo) -> (String, Vec<String>) {
        match f {
            Fallo::Rechazada {
                motivo,
                diagnostico,
            } => (
                motivo.clone(),
                [Idioma::Es, Idioma::En]
                    .into_iter()
                    .map(|i| diagnostico.texto(i))
                    .collect(),
            ),
            Fallo::Error(_) => (String::new(), Vec::new()),
        }
    }

    /// Los rechazos comunes de `start` y de `descartar`/`pausa`/`reanudar`
    /// llevan el ID y la orden; el de estado, los estados que la admiten.
    #[test]
    fn rechazos_comunes_por_estado_y_por_asignado() {
        for (estado, motivo) in [
            (TERMINADA, "terminada"),
            (DESCARTADA, "descartada"),
            ("en-curso", "estado-no-valido"),
        ] {
            let (m, textos) = partes(&por_estado(
                "TASK-007",
                estado,
                "start",
                &["planificada", "en-diseno"],
            ));
            assert_eq!(m, motivo);
            for t in textos {
                assert!(t.contains("TASK-007") && t.contains("tc2 start"), "{t}");
                if motivo == "estado-no-valido" {
                    assert!(
                        t.contains("en-curso") && t.contains("planificada, en-diseno"),
                        "{t}"
                    );
                }
            }
        }
        let ana = Asignado::persona(7, "ana");
        let beto = Asignado::persona(9, "beto");
        let yo = ana.clone().unwrap_or_else(|| unreachable!());
        let ajena = (
            "de-otra-persona",
            &crate::i18n::catalogo::ciclo::DE_OTRA_PERSONA,
        );
        assert!(de_otra_persona("TASK-007", None, &yo, "pausa", ajena).is_none());
        assert!(de_otra_persona("TASK-007", ana.as_ref(), &yo, "pausa", ajena).is_none());
        let (f, dueno) = de_otra_persona("TASK-007", beto.as_ref(), &yo, "pausa", ajena)
            .unwrap_or_else(|| unreachable!());
        assert_eq!(dueno.as_deref(), Some("beto"));
        let (m, textos) = partes(&f);
        assert_eq!(m, "de-otra-persona");
        assert!(
            textos
                .iter()
                .all(|t| t.contains("beto") && t.contains("TASK-007")),
            "{textos:?}"
        );
    }

    /// Estado que lista `TASK-002/tarea.md` pero no puede leer su blob
    /// (`EnMemoria` nunca da `None` para una ruta que lista).
    struct BlobPerdido(crate::estado::prueba::EnMemoria);

    impl Estado for BlobPerdido {
        fn rutas(&self) -> Vec<String> {
            let mut r = self.0.rutas();
            r.push("TASK-002/tarea.md".to_owned());
            r.sort();
            r
        }
        fn leer(&self, ruta: &str) -> Result<Option<String>, Fallo> {
            self.0.leer(ruta)
        }
    }

    /// `TASK-001` planificada y `TASK-003` que depende de `TASK-002`, cuyo
    /// blob no se lee.
    fn con_blob_perdido() -> BlobPerdido {
        let md = |id: &str, deps: &[&str]| {
            let mut t = Tarea::nueva(id, "t", "2026-01-01");
            t.dependencias = deps.iter().map(|d| (*d).to_owned()).collect();
            t.escribir(&Cuerpo::leer(""))
        };
        BlobPerdido(crate::estado::prueba::estado(&[
            ("TASK-001", md("TASK-001", &[])),
            ("TASK-003", md("TASK-003", &["TASK-002"])),
        ]))
    }

    /// TASK-121 (C2): un `tarea.md` listado cuyo blob no se lee sale con su
    /// error, no desaparece.
    #[test]
    fn blob_ilegible_es_error() {
        let l = tareas(&con_blob_perdido(), &con_blob_perdido().rutas());
        let Ok(l) = l else {
            unreachable!("{l:?}");
        };
        let rutas: Vec<&str> = l.iter().map(|(r, _)| r.as_str()).collect();
        assert_eq!(
            rutas,
            [
                "TASK-001/tarea.md",
                "TASK-002/tarea.md",
                "TASK-003/tarea.md"
            ]
        );
        assert!(l[0].1.is_ok() && l[1].1.is_err() && l[2].1.is_ok(), "{l:?}");
    }

    /// TASK-121 (C2): `next` (la situacion comun) cuenta ese blob en
    /// `ilegibles=` y bloquea a quien depende de el.
    #[test]
    fn blob_ilegible_sale_en_ilegibles_de_la_situacion() {
        let s = crate::situacion::calcular(&con_blob_perdido());
        let Ok(s) = s else {
            unreachable!("{s:?}");
        };
        assert_eq!(s.ilegibles, ["TASK-002"]);
        assert_eq!(s.listas, ["TASK-001"]);
    }

    #[test]
    fn rutas_de_tarea_md() {
        for r in [
            "TASK-001/tarea.md",
            "TASK-1000/tarea.md",
            "TASK-012a/tarea.md",
            "task-013/tarea.md",
        ] {
            assert!(es_tarea_md(r), "{r}");
        }
        for r in [
            "ROADMAP.md",
            "CHANGELOG.md",
            "TASK-/tarea.md",
            // TASK-151 (4D-01): menos de tres cifras ya no es una tarea.
            "TASK-1/tarea.md",
            "TASK-01/tarea.md",
            "TASK-01ab/tarea.md",
            "TASK-001/plan.md",
            "TASK-001/x/tarea.md",
            "x/TASK-001/tarea.md",
            "TASK-00A/tarea.md",
            "TÁSK-001/tarea.md",
        ] {
            assert!(!es_tarea_md(r), "{r}");
        }
    }

    /// TASK-155 (4D-17): la fase escrita en `tarea.md` lleva `actualizado`
    /// con el dia del instante y la fila con fecha, fase, modo, quien y la
    /// version de tc2, en `{id}/tarea.md`; `t` y `cuerpo` quedan como se
    /// escribieron.
    #[test]
    fn cambio_de_fase_pone_la_fecha_y_la_fila() {
        // El `id:` del frontmatter difiere a proposito (MEN-2 de la revision
        // 1): la ruta es la del ID pedido, no la del frontmatter.
        let mut t = Tarea::nueva("TASK-070", "Uno", "2026-11-01");
        let mut c = Cuerpo::con_enunciado("Que haga algo", &["a".to_owned()]);
        let cambio = cambio_de_fase(
            "TASK-007",
            &mut t,
            &mut c,
            "2026-11-19T10:20:30Z",
            "review",
            "manual",
            "persona",
        );
        assert_eq!(cambio.ruta, "TASK-007/tarea.md");
        assert_eq!(t.actualizado, "2026-11-19");
        assert!(
            cambio.contenido.contains("\nactualizado: \"2026-11-19\"\n"),
            "{}",
            cambio.contenido
        );
        let fila = format!(
            "| 2026-11-19T10:20:30Z | review | manual | persona | {} |\n",
            crate::VERSION
        );
        assert!(cambio.contenido.ends_with(&fila), "{}", cambio.contenido);
        assert_eq!(cambio.contenido, t.escribir(&c));
    }
}
