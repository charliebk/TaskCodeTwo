//! El resumen de una tarea al cerrarla (F8-7, TASK-090a): la estimacion
//! guardada frente al real por fase (de su `## Duracion`), los tokens, las
//! rondas y los hallazgos (de su [`Fila`]). Lo da `finish` detras de su
//! linea (o, con `--json`, en el hermano `resumen`); un `finish` repetido
//! da el mismo, porque se lee de lo escrito.

use serde_json::{Value, json};

use super::fila::{FASES_TOKENS, Fila};
use super::{celda, millones, tokens_json};
use crate::Salida;
use crate::estimacion::duracion::Duracion;
use crate::i18n::catalogo::metricas as txt;
use crate::i18n::{Idioma, Mensaje};

/// Lo que se cuenta al cerrar una tarea.
#[derive(Debug, Clone, PartialEq)]
pub struct Resumen {
    pub id: String,
    /// `## Duracion`, si la tiene.
    pub duracion: Option<Duracion>,
    pub tokens: Option<u64>,
    /// Tokens (o bytes en `operaciones_git`) por fase ([`FASES_TOKENS`]);
    /// `None` la fase sin registrar (TASK-233).
    pub tokens_por_fase: [Option<u64>; 5],
    pub rondas: Option<u32>,
    /// CRITICO, IMPORTANTE y MENOR.
    pub hallazgos: Option<[u32; 3]>,
}

impl Resumen {
    /// El de la tarea de `fila`, con su `## Duracion` ([`Fila::duracion`]).
    pub fn de(fila: &Fila) -> Self {
        Self {
            id: fila.id.clone(),
            duracion: fila.duracion.clone(),
            tokens: fila.tokens_total(),
            tokens_por_fase: fila.tokens,
            rondas: fila.rondas,
            hallazgos: fila.hallazgos.por_severidad.map(|[c, i, m, _]| [c, i, m]),
        }
    }

    /// Las tablas en texto, con una linea en blanco delante.
    pub fn texto(&self, idioma: Idioma) -> String {
        let msj = |m| Mensaje::nuevo(m).texto(idioma);
        let mut t = format!(
            "\n{}\n",
            Mensaje::nuevo(&txt::CABECERA_RESUMEN)
                .con("id", self.id.as_str())
                .texto(idioma)
        );
        match &self.duracion {
            Some(d) if d.motivo.is_none() && !d.filas.is_empty() => {
                t.push_str(&format!(
                    "{}\n|{}\n",
                    msj(&txt::CABECERA_RESUMEN_FASES),
                    "---|".repeat(5)
                ));
                for f in &d.filas {
                    t.push_str(&format!(
                        "| {} | {} | {} | {} | {:.2} |\n",
                        f.fase, f.estimado, f.real, f.error, f.relativo
                    ));
                }
            }
            otro => {
                let motivo = otro
                    .as_ref()
                    .and_then(|d| d.motivo.clone())
                    .unwrap_or_else(|| "sin-duracion".to_owned());
                t.push_str(
                    &Mensaje::nuevo(&txt::RESUMEN_SIN_DURACION)
                        .con("motivo", motivo)
                        .texto(idioma),
                );
                t.push('\n');
            }
        }
        let h = |i: usize| celda(self.hallazgos, |x| x[i].to_string());
        t.push_str(&format!(
            "{}\n|{}\n| {} | {} | {} | {} | {} |\n",
            msj(&txt::CABECERA_RESUMEN_COSTE),
            "---|".repeat(5),
            celda(self.tokens, |n| millones(n as f64)),
            celda(self.rondas, |n| n.to_string()),
            h(0),
            h(1),
            h(2),
        ));
        // TASK-233: el reparto del total por fase, solo las registradas.
        let fases: Vec<String> = FASES_TOKENS
            .iter()
            .zip(self.tokens_por_fase)
            .filter_map(|(f, n)| n.map(|n| format!("{f}={n}")))
            .collect();
        if !fases.is_empty() {
            t.push_str(
                &Mensaje::nuevo(&txt::RESUMEN_TOKENS_POR_FASE)
                    .con("fases", fases.join(" "))
                    .texto(idioma),
            );
            t.push('\n');
        }
        t
    }

    /// El hermano `resumen` de la linea en JSON.
    pub fn json(&self) -> Value {
        let duracion = self.duracion.as_ref().map(|d| {
            let filas: Vec<Value> = d
                .filas
                .iter()
                .map(|f| {
                    json!({
                        "fase": f.fase,
                        "estimado_min": f.estimado,
                        "real_min": f.real,
                        "error_min": f.error,
                        "relativo": f.relativo,
                        "razon": f.razon,
                    })
                })
                .collect();
            json!({"filas": filas, "motivo": d.motivo, "sin_log": d.sin_log})
        });
        json!({
            "id": self.id,
            "duracion": duracion,
            "tokens": self.tokens,
            "tokens_por_fase": tokens_json(
                FASES_TOKENS.iter().zip(self.tokens_por_fase).map(|(k, v)| (*k, json!(v))),
            ),
            "rondas": self.rondas,
            "hallazgos": self.hallazgos.map(|[c, i, m]| {
                json!({"critico": c, "importante": i, "menor": m})
            }),
        })
    }

    /// `s` (la salida de `finish`) con el resumen: en texto, detras de la
    /// linea; en JSON, en el hermano `resumen`.
    pub fn poner_en(&self, s: &mut Salida, json: bool, idioma: Idioma) {
        if !json {
            s.stdout.push_str(&self.texto(idioma));
            return;
        }
        s.con_hermano_json("resumen", self.json());
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::contrato::{Informe, Resultado};
    use crate::estimacion::duracion::FilaDuracion;
    use crate::metricas::fila::fila_vacia;

    fn resumen(duracion: Option<Duracion>) -> Resumen {
        let mut f = fila_vacia(
            "",
            "TASK-001",
            "terminada",
            [Some(1_200_000), None, Some(300_000), None, None],
        );
        f.rondas = Some(2);
        f.hallazgos.por_severidad = Some([0, 1, 3, 0]);
        f.duracion = duracion;
        Resumen::de(&f)
    }

    /// TASK-090a, criterio 4: en texto, el resumen va detras de la linea de
    /// `finish` (estimado frente a real por fase, tokens, rondas y
    /// hallazgos); con `--json`, en el hermano `resumen` de la misma linea.
    /// Que repetir `finish` da el mismo, en `tests/terminar.rs`.
    #[test]
    fn finish_resumen_detras_de_la_linea_y_repetible() {
        let d = Duracion {
            filas: vec![FilaDuracion {
                fase: "total".to_owned(),
                estimado: 96,
                real: 70,
                error: 26,
                relativo: 0.37,
                razon: 1.37,
            }],
            ..Duracion::default()
        };
        let r = resumen(Some(d));
        let i = Informe::nuevo("finish", Resultado::Ok).con("id", "TASK-001");
        let mut s = i.salida_en(false, Idioma::Es);
        let linea = s.stdout.clone();
        r.poner_en(&mut s, false, Idioma::Es);
        assert!(s.stdout.starts_with(&linea), "{}", s.stdout);
        let resto = &s.stdout[linea.len()..];
        assert!(resto.contains("Resumen de TASK-001"), "{resto}");
        assert!(
            resto.contains("| total | 96 | 70 | 26 | 0.37 |\n"),
            "{resto}"
        );
        // TASK-233: tras la tabla de coste, el reparto por fase registrada.
        assert!(
            resto.ends_with(
                "| 1,5 M | 2 | 0 | 1 | 3 |\ntokens por fase: diseno=1200000 revision=300000\n"
            ),
            "{resto}"
        );

        let mut s = i.salida_en(true, Idioma::Es);
        r.poner_en(&mut s, true, Idioma::Es);
        let v: Value = serde_json::from_str(s.stdout.trim()).unwrap();
        assert_eq!(v["resultado"], "ok", "{v}");
        assert_eq!(v["resumen"]["duracion"]["filas"][0]["real_min"], 70, "{v}");
        assert_eq!(v["resumen"]["hallazgos"]["menor"], 3, "{v}");
        assert_eq!(v["resumen"]["tokens"], 1_500_000, "{v}");
        let por_fase = &v["resumen"]["tokens_por_fase"];
        assert_eq!(por_fase["diseno"], 1_200_000, "{v}");
        assert_eq!(por_fase["revision"], 300_000, "{v}");
        assert!(por_fase["implementacion"].is_null(), "{v}");
    }

    /// TASK-233: sin ninguna fase registrada no hay linea de tokens por fase.
    #[test]
    fn resumen_sin_tokens_no_pone_la_linea_por_fase() {
        let mut r = resumen(None);
        r.tokens = None;
        r.tokens_por_fase = [None; 5];
        let t = r.texto(Idioma::Es);
        assert!(!t.contains("tokens por fase"), "{t}");
        assert!(t.ends_with("| — | 2 | 0 | 1 | 3 |\n"), "{t}");
    }

    /// TASK-090a, criterio 3: sin cifras, el motivo y ningun numero
    /// inventado; sin `## Duracion`, `sin-duracion`.
    #[test]
    fn resumen_sin_cifras_da_el_motivo() {
        let d = Duracion {
            motivo: Some("sin-real:sin-review".to_owned()),
            ..Duracion::default()
        };
        let t = resumen(Some(d)).texto(Idioma::Es);
        assert!(
            t.contains("sin cifras de duracion: sin-real:sin-review\n"),
            "{t}"
        );
        assert!(!t.contains("| fase |"), "{t}");
        let t = resumen(None).texto(Idioma::En);
        assert!(t.contains("no duration figures: sin-duracion\n"), "{t}");
    }
}
