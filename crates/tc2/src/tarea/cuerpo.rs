//! Cuerpo Markdown de `tarea.md` por secciones (ADR F1-9, punto 4): se
//! reconocen por su titulo, no por su posicion, y se conservan byte a byte.

use crate::tabla_md::{celda, tabla};

/// Cuerpo de la plantilla de una tarea recien creada (F1-9, punto 6).
const PLANTILLA: &str = "## Objetivo

<que se quiere y por que>

## Criterios de aceptacion

- [ ] <criterio comprobable>

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
";

/// Hueco del objetivo en la plantilla.
const OBJETIVO_PLANTILLA: &str = "<que se quiere y por que>";
/// Hueco del criterio en la plantilla.
const CRITERIO_PLANTILLA: &str = "- [ ] <criterio comprobable>";
/// Hueco del resultado en la plantilla: con el, `## Resultado` esta sin
/// rellenar ([`Cuerpo::resultado_relleno`]).
const RESULTADO_PLANTILLA: &str = "<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>";

/// Una linea de texto libre que no abre seccion ni cerca: si empieza (con
/// hasta 3 espacios) por `#`, `` ` `` o `~`, se le antepone `\`.
fn escapar_linea(linea: &str) -> String {
    let sin = linea.trim_start_matches(' ');
    let sangria = linea.len() - sin.len();
    if sangria <= 3 && sin.starts_with(['#', '`', '~']) {
        format!("{}\\{sin}", &linea[..sangria])
    } else {
        linea.to_owned()
    }
}

/// Una seccion `## <titulo>` con su texto, incluida la linea del titulo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seccion {
    /// Titulo sin `## ` ni espacios al final.
    pub titulo: String,
    /// Texto tal cual, desde la linea `## ` hasta la siguiente seccion.
    pub texto: String,
}

/// Cuerpo de una tarea: lo que va antes de la primera seccion y las
/// secciones en su orden. Escribirlo es concatenar lo leido.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Cuerpo {
    /// Texto antes de la primera seccion (normalmente vacio).
    pub preambulo: String,
    /// Secciones en el orden del fichero.
    pub secciones: Vec<Seccion>,
}

/// Cerca de codigo de `linea` (CommonMark 4.5): hasta 3 espacios de
/// sangria y 3 o mas `` ` `` o `~` seguidos. Devuelve el caracter, cuantos
/// lleva y el resto de la linea.
fn cerca(linea: &str) -> Option<(char, usize, &str)> {
    let sin_sangria = linea.trim_start_matches(' ');
    if linea.len() - sin_sangria.len() > 3 {
        return None;
    }
    let c = sin_sangria
        .chars()
        .next()
        .filter(|c| matches!(c, '`' | '~'))?;
    let n = sin_sangria.chars().take_while(|x| *x == c).count();
    (n >= 3).then(|| (c, n, &sin_sangria[n..]))
}

/// Si `linea` abre un bloque: en una cerca de `` ` `` la informacion que
/// sigue no puede llevar `` ` ``.
fn abre(linea: &str) -> Option<(char, usize)> {
    let (c, n, resto) = cerca(linea)?;
    (c == '~' || !resto.contains('`')).then_some((c, n))
}

/// Si `linea` cierra el bloque abierto con `abierta`: el mismo caracter, al
/// menos tantos y nada mas que espacios detras.
fn cierra(linea: &str, abierta: (char, usize)) -> bool {
    cerca(linea)
        .is_some_and(|(c, n, resto)| c == abierta.0 && n >= abierta.1 && resto.trim().is_empty())
}

/// Titulo de `linea` si es un encabezado de seccion `## ` (no `###`).
fn titulo(linea: &str) -> Option<String> {
    let resto = linea.strip_prefix("## ")?;
    Some(resto.trim_end().to_owned())
}

impl Cuerpo {
    /// Parte `texto` en secciones. Un `## ` dentro de un bloque de codigo
    /// cercado no abre seccion.
    pub fn leer(texto: &str) -> Self {
        let mut cuerpo = Self::default();
        let mut abierta: Option<(char, usize)> = None;
        for linea in texto.split_inclusive('\n') {
            let encabezado = match abierta {
                Some(a) => {
                    if cierra(linea, a) {
                        abierta = None;
                    }
                    None
                }
                None => {
                    abierta = abre(linea);
                    titulo(linea)
                }
            };
            match (encabezado, cuerpo.secciones.last_mut()) {
                (Some(t), _) => cuerpo.secciones.push(Seccion {
                    titulo: t,
                    texto: linea.to_owned(),
                }),
                (None, Some(s)) => s.texto.push_str(linea),
                (None, None) => cuerpo.preambulo.push_str(linea),
            }
        }
        cuerpo
    }

    /// El cuerpo de una tarea recien creada.
    pub fn plantilla() -> Self {
        Self::leer(PLANTILLA)
    }

    /// La plantilla con el enunciado puesto (RF-01): `objetivo` en
    /// `## Objetivo` y un `- [ ] <criterio>` por criterio. Lo que venga vacio
    /// se queda con el texto de la plantilla. Una linea del objetivo que
    /// abriria una seccion o una cerca de codigo se escapa con `\`: el texto
    /// es dato no confiable y no puede cambiar la forma del cuerpo (F1-8).
    pub fn con_enunciado(objetivo: &str, criterios: &[String]) -> Self {
        // Se parte la plantilla por sus huecos antes de meter nada: un texto
        // que contenga el hueco del criterio no desvia la sustitucion.
        let partes = PLANTILLA
            .split_once(OBJETIVO_PLANTILLA)
            .and_then(|(a, resto)| resto.split_once(CRITERIO_PLANTILLA).map(|(b, c)| (a, b, c)));
        let Some((antes, entre, despues)) = partes else {
            return Self::plantilla();
        };
        let objetivo = if objetivo.trim().is_empty() {
            OBJETIVO_PLANTILLA.to_owned()
        } else {
            let lineas: Vec<String> = objetivo.trim().lines().map(escapar_linea).collect();
            lineas.join("\n")
        };
        let lista = if criterios.is_empty() {
            CRITERIO_PLANTILLA.to_owned()
        } else {
            lista_de_criterios(criterios)
        };
        Self::leer(&format!("{antes}{objetivo}{entre}{lista}{despues}"))
    }

    /// Anade `linea` al final de la seccion `titulo`, detras de su ultimo
    /// texto, conservando la seccion tal cual (lineas en blanco, notas
    /// libres y finales de linea: con CRLF, la linea va con CRLF); sin la
    /// seccion, la crea con [`Cuerpo::poner_seccion`]. La misma regla para
    /// `## Autorrevision` (TASK-175) y `## Rondas extra` (TASK-261).
    pub fn anadir_linea(&mut self, titulo: &str, linea: &str) {
        let texto = match self.seccion(titulo) {
            Some(s) => {
                let salto = if s.texto.contains("\r\n") {
                    "\r\n"
                } else {
                    "\n"
                };
                let cuerpo = s.texto.trim_end_matches(['\r', '\n']);
                format!("{cuerpo}{salto}{linea}{salto}{salto}")
            }
            None => format!("## {titulo}\n\n{linea}\n\n"),
        };
        self.poner_seccion(titulo, texto);
    }

    /// Texto del cuerpo: lo leido, byte a byte.
    pub fn escribir(&self) -> String {
        let mut s = self.preambulo.clone();
        for seccion in &self.secciones {
            s.push_str(&seccion.texto);
        }
        s
    }

    /// La primera seccion con ese titulo.
    pub fn seccion(&self, titulo: &str) -> Option<&Seccion> {
        self.secciones.iter().find(|s| s.titulo == titulo)
    }

    /// Si `## Resultado` esta relleno (F7-2): la seccion existe, tiene texto
    /// detras del titulo y no conserva el hueco de la plantilla.
    pub fn resultado_relleno(&self) -> bool {
        self.seccion_rellena("Resultado", RESULTADO_PLANTILLA)
    }

    /// Si la seccion `titulo` esta rellena: existe, tiene texto detras del
    /// titulo y no conserva `hueco` (el de su plantilla). La misma regla para
    /// `## Resultado` y para `## Reutilizacion (Regla 4D)` del plan.
    pub fn seccion_rellena(&self, titulo: &str, hueco: &str) -> bool {
        self.seccion(titulo)
            .and_then(|s| s.texto.split_once('\n'))
            .is_some_and(|(_, t)| !t.trim().is_empty() && !t.contains(hueco))
    }

    /// Anade una fila a la tabla de `## Transiciones` (F1-9: la escribe el
    /// CLI en cada transicion), justo detras de su ultima fila; el resto del
    /// cuerpo queda byte a byte. Sin tabla, la crea con su cabecera al final
    /// de la seccion; sin seccion, la crea al final del cuerpo.
    pub fn anadir_transicion(&mut self, t: &Transicion<'_>) {
        let fila = format!(
            "| {} | {} | {} | {} | {} |\n",
            t.fecha, t.fase, t.modo, t.decidido_por, t.version
        );
        self.anadir_fila(TRANSICIONES, CABECERA_TRANSICIONES, &fila);
    }

    /// Anade `fila` (con su salto de linea) a la tabla de la seccion
    /// `titulo`, justo detras de su ultima fila; el resto del cuerpo queda
    /// byte a byte. Sin tabla, la crea con `cabecera` (cabecera y separador)
    /// al final de la seccion; sin seccion, la crea al final del cuerpo. El
    /// mismo algoritmo para `## Transiciones` y `## Coste` (como
    /// `anadirFilaATabla` de la 0.16, TASK-160c).
    pub(super) fn anadir_fila(&mut self, titulo: &str, cabecera: &str, fila: &str) {
        if let Some(s) = self.secciones.iter_mut().find(|s| s.titulo == titulo) {
            let lineas: Vec<&str> = s.texto.split_inclusive('\n').collect();
            let texto = match lineas.iter().rposition(|l| l.trim_start().starts_with('|')) {
                Some(i) => {
                    let mut antes = lineas[..=i].concat();
                    if !antes.ends_with('\n') {
                        antes.push('\n');
                    }
                    format!("{antes}{fila}{}", lineas[i + 1..].concat())
                }
                None => {
                    let mut t = s.texto.clone();
                    separar(&mut t);
                    format!("{t}{cabecera}{fila}")
                }
            };
            s.texto = texto;
            return;
        }
        match self.secciones.last_mut() {
            Some(s) => separar(&mut s.texto),
            None => separar(&mut self.preambulo),
        }
        self.secciones.push(Seccion {
            titulo: titulo.to_owned(),
            texto: format!("## {titulo}\n\n{cabecera}{fila}"),
        });
    }
}

impl Cuerpo {
    /// Las filas de `## Transiciones` en el orden del fichero (4D-59: el
    /// unico lector), por su cabecera y con la fecha estricta de
    /// [`crate::fecha::segundos_de`]. Sin seccion o sin cabecera y
    /// separador, ninguna.
    pub fn transiciones(&self) -> Vec<FilaTransicion<'_>> {
        let texto = self.seccion(TRANSICIONES).map_or("", |s| s.texto.as_str());
        tabla(texto)
            .iter()
            .map(|f| FilaTransicion {
                fecha: celda(f, "fecha").and_then(crate::fecha::segundos_de),
                texto_fecha: celda(f, "fecha").unwrap_or_default(),
                fase: celda(f, "fase").unwrap_or_default(),
                modo: celda(f, "modo").unwrap_or_default(),
                version: celda(f, "version").unwrap_or_default(),
            })
            .collect()
    }

    /// Si la tarea esta en pausa (D1 de TASK-034): de las filas de
    /// `## Transiciones` con fase [`PAUSA`] o [`REANUDAR`], la ultima es
    /// `pausa`. Sin ninguna de las dos, no. La pausa no es un estado (F1-9
    /// cierra la lista): son estas filas, las que F1-17 descuenta.
    pub fn en_pausa(&self) -> bool {
        self.transiciones()
            .iter()
            .rev()
            .map(|f| f.fase)
            .find(|fase| *fase == PAUSA || *fase == REANUDAR)
            == Some(PAUSA)
    }

    /// Lo que dejo la ultima `tc2 pausa` para retomar la tarea (TASK-172a),
    /// leido de `## Retomada`; sin esa seccion, `Ok(None)`. Un commit que no
    /// es un SHA completo ([`crate::git::es_sha`]; p. ej. `develop`, editado a
    /// mano) no es una retomada valida: `Err` con ese texto, y quien reanuda
    /// falla cerrado (MEN-1 de la ronda 1).
    pub fn retomada(&self) -> Result<Option<Retomada>, String> {
        let Some(s) = self.seccion(RETOMADA) else {
            return Ok(None);
        };
        let mut r = Retomada::default();
        for l in s.texto.lines() {
            if let Some(c) = l.strip_prefix(COMMIT_RETOMADA) {
                let c = c.trim();
                if !crate::git::es_sha(c) {
                    return Err(c.to_owned());
                }
                r.commit = Some(c.to_owned());
            } else if let Some(n) = l.strip_prefix(NOTA_RETOMADA) {
                r.nota = Some(n.to_owned());
            }
        }
        Ok(Some(r))
    }

    /// La ultima linea 4D de `## Autorrevision` (TASK-170b, adenda a F1-9):
    /// `- 4D — <sha>: ... N tests mutados` (o `1 test mutado`),
    /// `- 4D ronda K — <sha>: ...` o `- 4D menores — <sha>: ...`, con el sha
    /// en hex minusculas (7 a 64) y N entero sin signo. Sin seccion o sin
    /// ninguna linea `- 4D`, `Ok(None)`; si la ultima esta mal formada,
    /// `Err` con esa linea (quien la exige falla cerrado).
    pub fn autorrevision_4d(&self) -> Result<Option<Autorrevision4d>, String> {
        let Some(s) = self.seccion(AUTORREVISION) else {
            return Ok(None);
        };
        let Some(linea) = s.texto.lines().rev().find(|l| es_linea_4d(l)) else {
            return Ok(None);
        };
        leer_linea_4d(linea.trim())
            .map(Some)
            .map_err(|_| linea.trim().to_owned())
    }

    /// Si `## Dato que lo motiva` trae el dato de un cambio del metodo
    /// (F8-3, TASK-060b): alguna linea con un token `vX.Y.Z[-pre]` (una
    /// version de [`distribucion::version_valida`] con `v` delante) y otro
    /// token con alguna cifra. Sin seccion, `false`. Solo la forma: la cifra
    /// la comprueba la revision por pares.
    pub fn dato_que_lo_motiva(&self) -> bool {
        self.seccion(DATO_QUE_LO_MOTIVA)
            .is_some_and(|s| s.texto.lines().any(linea_con_dato))
    }

    /// Escribe `## Retomada` con `r` (la reescribe si ya estaba; si no, va
    /// justo antes de `## Transiciones`, o al final sin ella); con `r` vacia,
    /// la quita. El resto del cuerpo queda byte a byte, salvo la linea en
    /// blanco que separa la seccion de la anterior.
    pub fn poner_retomada(&mut self, r: &Retomada) {
        let ya = self.secciones.iter().position(|s| s.titulo == RETOMADA);
        if r.vacia() {
            if let Some(i) = ya {
                self.secciones.remove(i);
            }
            return;
        }
        let mut texto = format!("## {RETOMADA}\n\n");
        if let Some(c) = &r.commit {
            texto.push_str(&format!("{COMMIT_RETOMADA}{c}\n"));
        }
        if let Some(n) = &r.nota {
            texto.push_str(&format!("{NOTA_RETOMADA}{n}\n"));
        }
        texto.push('\n');
        self.poner_seccion(RETOMADA, texto);
    }

    /// Pone la seccion `titulo` con `texto` (con su encabezado `## titulo` y
    /// la linea en blanco final): si ya esta, la reemplaza; si no, la crea
    /// justo antes de `## Transiciones`, o al final sin ella. El resto del
    /// cuerpo queda byte a byte, salvo la linea en blanco que separa la
    /// seccion de la anterior (`## Retomada`; `## Duracion` de F8-7).
    pub fn poner_seccion(&mut self, titulo: &str, texto: String) {
        if let Some(s) = self.secciones.iter_mut().find(|s| s.titulo == titulo) {
            s.texto = texto;
            return;
        }
        let i = self
            .secciones
            .iter()
            .position(|s| s.titulo == TRANSICIONES)
            .unwrap_or(self.secciones.len());
        match i.checked_sub(1).and_then(|j| self.secciones.get_mut(j)) {
            Some(s) => separar(&mut s.texto),
            None => separar(&mut self.preambulo),
        }
        self.secciones.insert(
            i,
            Seccion {
                titulo: titulo.to_owned(),
                texto,
            },
        );
    }

    /// Instante, en segundos desde 1970 (UTC), de la ultima fila de
    /// `## Transiciones` cuya fecha se entiende (F3-10, D2a: la actividad de
    /// la tarea; cuentan tambien `pausa` y `reanudar`). Sin seccion o sin
    /// ninguna fila fechada, `None`.
    pub fn ultima_fecha(&self) -> Option<u64> {
        self.transiciones()
            .iter()
            .rev()
            .find_map(|f| f.fecha)
            .and_then(|s| u64::try_from(s).ok())
    }
}

/// Una fila de `## Transiciones` leida ([`Cuerpo::transiciones`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FilaTransicion<'a> {
    /// Instante en segundos desde 1970 (UTC); `None` si la fecha no tiene
    /// la forma exacta `AAAA-MM-DDTHH:MM:SSZ`.
    pub fecha: Option<i64>,
    /// La celda `fecha` tal cual (vacia sin la columna): las filas de solo
    /// dia de la 0.16 (`AAAA-MM-DD`, anteriores a TASK-052) no tienen
    /// instante, pero si dia (F8-1).
    pub texto_fecha: &'a str,
    /// Fase (`start`, `review`, `pausa`...); vacia sin la columna.
    pub fase: &'a str,
    /// Modo (`manual`, `automatico`...); vacio sin la columna.
    pub modo: &'a str,
    /// Version de quien la escribio (`0.16.1` de taskctl, la de tc2...);
    /// vacia sin la columna.
    pub version: &'a str,
}

/// Fase de la fila que pone una tarea en pausa (`tc2 pausa`).
pub const PAUSA: &str = "pausa";

/// Fase de la fila que la saca de la pausa (`tc2 reanudar`).
pub const REANUDAR: &str = "reanudar";

/// Titulo de la seccion de transiciones.
const TRANSICIONES: &str = "Transiciones";

/// Titulo de la seccion que deja `tc2 pausa` (TASK-172a).
const RETOMADA: &str = "Retomada";
/// Linea del commit de trabajo en `## Retomada`.
const COMMIT_RETOMADA: &str = "- commit: ";
/// Linea de la nota en `## Retomada`.
const NOTA_RETOMADA: &str = "- nota: ";

/// Lo que deja `tc2 pausa` para retomar la tarea (TASK-172a): el commit de
/// trabajo de la rama (el que `reanudar` exige en `origin`) y la nota.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Retomada {
    /// SHA completo del commit de trabajo; `None` sin worktree en el clon.
    pub commit: Option<String>,
    /// Nota de retomada, ya validada; `None` sin `--nota`.
    pub nota: Option<String>,
}

impl Retomada {
    /// Si no lleva nada.
    pub fn vacia(&self) -> bool {
        self.commit.is_none() && self.nota.is_none()
    }
}

/// Titulo de la seccion de la autorrevision (TASK-170b; la escribe
/// `tc2 autorrevision`, TASK-175).
pub const AUTORREVISION: &str = "Autorrevision";
/// Titulo de la seccion de los criterios de aceptacion (F1-9; la reescribe
/// `tc2 criterios`, TASK-261).
pub const CRITERIOS: &str = "Criterios de aceptacion";
/// Titulo de la seccion de las rondas extra de revision (F1-16; la escribe
/// `tc2 ronda-extra`, TASK-261).
pub const RONDAS_EXTRA: &str = "Rondas extra";
/// Titulo en singular de [`RONDAS_EXTRA`], escrito a mano en tareas
/// anteriores: se lee igual y `tc2 ronda-extra` anade en el si es el unico.
pub const RONDA_EXTRA: &str = "Ronda extra";

/// La lista de `## Criterios de aceptacion`: un `- [ ] <criterio>` por
/// criterio, sin los espacios de alrededor, unidos con `\n` (sin salto
/// final). La de `new` ([`Cuerpo::con_enunciado`]) y la de `tc2 criterios`.
pub fn lista_de_criterios(criterios: &[String]) -> String {
    let v: Vec<String> = criterios
        .iter()
        .map(|c| format!("- [ ] {}", c.trim()))
        .collect();
    v.join("\n")
}
/// Titulo de la seccion con el dato de un cambio del metodo (TASK-060b).
const DATO_QUE_LO_MOTIVA: &str = "Dato que lo motiva";

/// Si la linea `l` cita una version `vX.Y.Z[-pre]` y, en otro token, una
/// cifra ([`Cuerpo::dato_que_lo_motiva`]). Los tokens van sin la
/// puntuacion de los bordes (`` `v0.20.0`: ``, `(2,4)`).
fn linea_con_dato(l: &str) -> bool {
    let tokens: Vec<&str> = l
        .split_whitespace()
        .map(|t| t.trim_matches(|c: char| !c.is_ascii_alphanumeric()))
        .collect();
    let es_version = |t: &str| {
        t.strip_prefix('v')
            .is_some_and(distribucion::version_valida)
    };
    tokens.iter().any(|t| es_version(t))
        && tokens
            .iter()
            .any(|t| !es_version(t) && t.bytes().any(|b| b.is_ascii_digit()))
}
/// Comienzo de la linea 4D en `## Autorrevision`.
const LINEA_4D: &str = "- 4D";
/// Separador entre la cabecera de la linea 4D y su sha.
const GUION_4D: &str = " — ";
/// Lo que sigue al numero de tests mutados en la linea 4D, en plural y en
/// singular (`1 test mutado`).
const TESTS_MUTADOS: [&str; 2] = [" tests mutados", " test mutado"];
/// Cabecera de la linea 4D del ciclo corto de menores (`- 4D menores — `).
const MENORES_4D: &str = " menores";

/// La autorrevision 4D anotada en `## Autorrevision` (TASK-170b): el sha de
/// la rama que se reviso, cuantos tests se mutaron y la ronda, si la hay.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Autorrevision4d {
    /// Sha (corto o completo) en hex minusculas.
    pub sha: String,
    /// N de `N tests mutados` (0 vale: tarea sin tests nuevos).
    pub mutados: u32,
    /// K de `- 4D ronda K`; `None` en la primera y en la de menores.
    pub ronda: Option<u32>,
}

/// Si `linea` es una linea 4D (`- 4D` y fin o espacio detras), bien o mal
/// formada.
fn es_linea_4d(linea: &str) -> bool {
    linea
        .trim()
        .strip_prefix(LINEA_4D)
        .is_some_and(|r| r.is_empty() || r.starts_with(' '))
}

/// La parte de la linea 4D que falla (friccion 13 de TASK-225): el motivo
/// del rechazo de `leer_linea_4d`, para que el error diga cual.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Parte4d {
    /// Lo que va entre `- 4D` y la raya: nada, ` menores` o ` ronda K`.
    Cabecera,
    /// Falta la raya ` — ` tras la cabecera.
    Raya,
    /// El sha no es hex minusculas de 7 a 64 (o falta el `:`).
    Sha,
    /// Falta `N tests mutados` (o `1 test mutado`).
    TestsMutados,
    /// N no es un entero sin signo suelto (con signo, decimal o pegado a
    /// una letra).
    Numero,
}

impl Parte4d {
    /// Nombre de la parte en el diagnostico (`parte=`).
    pub fn nombre(self) -> &'static str {
        match self {
            Self::Cabecera => "cabecera",
            Self::Raya => "raya",
            Self::Sha => "sha",
            Self::TestsMutados => "tests-mutados",
            Self::Numero => "numero",
        }
    }
}

/// La linea 4D `linea` (con o sin espacios alrededor) leida con la regla
/// que exige `review` (TASK-170b); la parte que falla si no es una linea 4D
/// o esta mal formada. La valida `tc2 autorrevision` antes de anotarla
/// (TASK-175). Basta `leer_linea_4d`: entre `- 4D` y la raya solo admite
/// nada, ` menores` o ` ronda K`, asi que ya descarta `- 4Dx`.
pub fn linea_4d(linea: &str) -> Result<Autorrevision4d, Parte4d> {
    leer_linea_4d(linea.trim())
}
/// Lee una linea 4D ya recortada; la parte que falla si no tiene la forma de
/// la adenda.
fn leer_linea_4d(linea: &str) -> Result<Autorrevision4d, Parte4d> {
    let (cabecera, resto) = linea
        .strip_prefix(LINEA_4D)
        .ok_or(Parte4d::Cabecera)?
        .split_once(GUION_4D)
        .ok_or(Parte4d::Raya)?;
    let ronda = match cabecera.strip_prefix(" ronda ") {
        Some(k) => Some(numero(k).ok_or(Parte4d::Cabecera)?),
        None if cabecera.is_empty() || cabecera == MENORES_4D => None,
        None => return Err(Parte4d::Cabecera),
    };
    let (sha, detalle) = resto.split_once(':').ok_or(Parte4d::Sha)?;
    if !(7..=64).contains(&sha.len()) || !distribucion::hex_minuscula(sha) {
        return Err(Parte4d::Sha);
    }
    let fin = TESTS_MUTADOS
        .iter()
        .filter_map(|t| detalle.find(t))
        .min()
        .ok_or(Parte4d::TestsMutados)?;
    let antes = &detalle[..fin];
    let cifras = antes.len() - antes.trim_end_matches(|c: char| c.is_ascii_digit()).len();
    let (previo, n) = antes.split_at(antes.len() - cifras);
    // N entero sin signo y suelto: al inicio, detras de un espacio o de un
    // `(` (`(3 tests mutados, ...)`), no de `-`, `.` ni de una letra
    if !(previo.is_empty() || previo.ends_with([' ', '('])) {
        return Err(Parte4d::Numero);
    }
    Ok(Autorrevision4d {
        sha: sha.to_owned(),
        mutados: numero(n).ok_or(Parte4d::Numero)?,
        ronda,
    })
}
/// Un numero decimal sin signo ni espacios.
fn numero(t: &str) -> Option<u32> {
    if t.is_empty() || !t.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    t.parse().ok()
}

/// Cabecera de la tabla de transiciones (plantilla de F1-9, punto 6).
const CABECERA_TRANSICIONES: &str =
    "| fecha | fase | modo | decidido_por | version |\n|---|---|---|---|---|\n";

/// Deja `texto` terminado en una linea en blanco (si no esta vacio), para
/// que lo que se anada detras empiece un bloque nuevo.
fn separar(texto: &mut String) {
    if texto.is_empty() {
        return;
    }
    if !texto.ends_with('\n') {
        texto.push('\n');
    }
    if !texto.ends_with("\n\n") {
        texto.push('\n');
    }
}

/// Una fila de `## Transiciones` (F1-9, punto 6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Transicion<'a> {
    /// Instante, `AAAA-MM-DDTHH:MM:SSZ` en UTC.
    pub fecha: &'a str,
    /// Fase que se entra (`start`, `review`...).
    pub fase: &'a str,
    /// Modo de la tarea (`manual`, `automatico`...).
    pub modo: &'a str,
    /// `persona` o `agente` (F2-13).
    pub decidido_por: &'a str,
    /// Version del CLI que la escribe.
    pub version: &'a str,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn secciones_por_titulo_y_byte_a_byte() {
        let t = "intro\n## Transiciones\r\n| a |\n## Resultado \nhecho\n```md\n## no es seccion\n```\n### sub\n## Objetivo\nx";
        let c = Cuerpo::leer(t);
        assert_eq!(c.preambulo, "intro\n");
        let titulos: Vec<&str> = c.secciones.iter().map(|s| s.titulo.as_str()).collect();
        assert_eq!(titulos, ["Transiciones", "Resultado", "Objetivo"]);
        assert!(
            c.seccion("Resultado")
                .is_some_and(|s| s.texto.contains("## no es seccion"))
        );
        assert!(c.seccion("Escenarios").is_none());
        assert_eq!(c.escribir(), t);
        let p = Cuerpo::plantilla();
        assert_eq!(p.escribir(), PLANTILLA);
        assert_eq!(p.secciones.len(), 5);
    }

    /// TASK-055a: la plantilla (con el hueco) no esta rellena; con texto si;
    /// el hueco en otra seccion no cuenta; sin seccion o en blanco, no.
    #[test]
    fn resultado_relleno_si_hay_texto_que_no_es_el_hueco() {
        assert!(!Cuerpo::plantilla().resultado_relleno());
        let con = |r: &str| Cuerpo::leer(&format!("## Objetivo\n\nx\n\n## Resultado{r}"));
        assert!(con("\n\nHecho.\n").resultado_relleno());
        assert!(!con("").resultado_relleno());
        assert!(!con("\n \n\t\n").resultado_relleno());
        assert!(!con(&format!("\n\nHecho y {RESULTADO_PLANTILLA}\n")).resultado_relleno());
        let fuera = format!("## Objetivo\n\n{RESULTADO_PLANTILLA}\n\n## Resultado\n\nHecho.\n");
        assert!(Cuerpo::leer(&fuera).resultado_relleno());
        assert!(!Cuerpo::leer("## Objetivo\n\nHecho.\n").resultado_relleno());
    }

    #[test]
    fn enunciado_en_la_plantilla_sin_romper_las_secciones() {
        assert_eq!(Cuerpo::con_enunciado("", &[]), Cuerpo::plantilla());
        let c = Cuerpo::con_enunciado(
            "Primera linea\n## no es seccion\n```\n  # tampoco",
            &["uno".to_owned(), " dos ".to_owned()],
        );
        let titulos: Vec<&str> = c.secciones.iter().map(|s| s.titulo.as_str()).collect();
        assert_eq!(
            titulos,
            [
                "Objetivo",
                "Criterios de aceptacion",
                "Escenarios",
                "Resultado",
                "Transiciones"
            ]
        );
        let objetivo = c.seccion("Objetivo").map(|s| s.texto.as_str());
        assert_eq!(
            objetivo,
            Some("## Objetivo\n\nPrimera linea\n\\## no es seccion\n\\```\n  \\# tampoco\n\n")
        );
        let criterios = c
            .seccion("Criterios de aceptacion")
            .map(|s| s.texto.as_str());
        assert_eq!(
            criterios,
            Some("## Criterios de aceptacion\n\n- [ ] uno\n- [ ] dos\n\n")
        );
        assert_eq!(escapar_linea("    # codigo"), "    # codigo");
        // Un objetivo con el texto del hueco del criterio no lo desvia.
        let c = Cuerpo::con_enunciado(
            "ver - [ ] <criterio comprobable> aqui",
            &["real".to_owned()],
        );
        let t = c.escribir();
        assert!(
            t.contains("\n\nver - [ ] <criterio comprobable> aqui\n\n"),
            "{t}"
        );
        assert!(t.contains("\n\n- [ ] real\n\n"), "{t}");
    }

    const T: Transicion<'static> = Transicion {
        fecha: "2026-11-17T10:00:00Z",
        fase: "start",
        modo: "manual",
        decidido_por: "agente",
        version: "0.1.0",
    };
    const FILA: &str = "| 2026-11-17T10:00:00Z | start | manual | agente | 0.1.0 |\n";

    /// F3-6: la fila va detras de la ultima de la tabla y el resto del
    /// cuerpo queda byte a byte (tambien lo que sigue a la tabla).
    #[test]
    fn anadir_transicion_conserva_el_resto() {
        let mut p = Cuerpo::plantilla();
        p.anadir_transicion(&T);
        assert_eq!(p.escribir(), format!("{PLANTILLA}{FILA}"));
        // Con filas previas, texto detras y otra seccion despues.
        let t = "## Objetivo\n\nx\n\n## Transiciones\n\n| fecha | fase | modo | decidido_por | version |\n|---|---|---|---|---|\n| a | plan | manual | persona | 0.1.0 |\n\nnota final\n## Otra\r\ny";
        let mut c = Cuerpo::leer(t);
        c.anadir_transicion(&T);
        let esperado = t.replace(
            "| a | plan | manual | persona | 0.1.0 |\n",
            &format!("| a | plan | manual | persona | 0.1.0 |\n{FILA}"),
        );
        assert_eq!(c.escribir(), esperado);
        // Ultima fila sin salto final.
        let mut c = Cuerpo::leer("## Transiciones\n|---|");
        c.anadir_transicion(&T);
        assert_eq!(c.escribir(), format!("## Transiciones\n|---|\n{FILA}"));
    }

    /// Sin tabla se crea con su cabecera; sin seccion, al final del cuerpo.
    #[test]
    fn anadir_transicion_sin_tabla_o_sin_seccion() {
        let mut c = Cuerpo::leer("## Transiciones\ntexto");
        c.anadir_transicion(&T);
        assert_eq!(
            c.escribir(),
            format!("## Transiciones\ntexto\n\n{CABECERA_TRANSICIONES}{FILA}")
        );
        let mut c = Cuerpo::leer("## Objetivo\nx");
        c.anadir_transicion(&T);
        assert_eq!(
            c.escribir(),
            format!("## Objetivo\nx\n\n## Transiciones\n\n{CABECERA_TRANSICIONES}{FILA}")
        );
        assert_eq!(
            c.seccion("Transiciones").map(|s| s.titulo.as_str()),
            Some("Transiciones")
        );
        let mut c = Cuerpo::leer("");
        c.anadir_transicion(&T);
        assert_eq!(
            c.escribir(),
            format!("## Transiciones\n\n{CABECERA_TRANSICIONES}{FILA}")
        );
        // Lo escrito se vuelve a leer igual.
        assert_eq!(Cuerpo::leer(&c.escribir()), c);
    }

    /// TASK-034 (C9 y C10): en pausa si la ultima fila `pausa`/`reanudar`
    /// es `pausa`; las demas filas no cuentan, ni una `pausa` fuera de la
    /// seccion.
    #[test]
    fn en_pausa_por_la_ultima_fila_de_pausa_o_reanudar() {
        let fila = |fase: &'static str| Transicion { fase, ..T };
        let mut c = Cuerpo::plantilla();
        assert!(!c.en_pausa());
        c.anadir_transicion(&fila(PAUSA));
        assert!(c.en_pausa());
        // Otra transicion detras no la saca de la pausa.
        c.anadir_transicion(&fila("start"));
        assert!(c.en_pausa());
        c.anadir_transicion(&fila(REANUDAR));
        assert!(!c.en_pausa());
        c.anadir_transicion(&fila(PAUSA));
        assert!(c.en_pausa());
        // Una «pausa» en otra seccion o fuera de la columna de la fase, no.
        let c = Cuerpo::leer(
            "## Objetivo\n| x | pausa | y |\n## Transiciones\n| fecha | fase |\n|---|---|\n| a | reanudar | pausa |\n",
        );
        assert!(!c.en_pausa());
        assert!(!Cuerpo::leer("").en_pausa());
    }

    /// TASK-172a: `## Retomada` va justo antes de `## Transiciones` (cuya
    /// ultima linea sigue siendo la ultima fila), se reescribe en su sitio,
    /// se lee igual y con una retomada vacia se quita.
    #[test]
    fn retomada_antes_de_transiciones_ida_y_vuelta() {
        let mut c = Cuerpo::plantilla();
        c.anadir_transicion(&T);
        assert_eq!(c.retomada(), Ok(None));
        let r = Retomada {
            commit: Some("a".repeat(40)),
            nota: Some("seguir por el test | de C3".to_owned()),
        };
        c.poner_retomada(&r);
        let t = c.escribir();
        assert!(
            t.contains(&format!(
                "\n\n## Retomada\n\n- commit: {}\n- nota: seguir por el test | de C3\n\n## Transiciones\n",
                "a".repeat(40)
            )),
            "{t}"
        );
        assert!(t.ends_with(FILA), "{t}");
        assert_eq!(Cuerpo::leer(&t).retomada(), Ok(Some(r)));
        let solo_nota = Retomada {
            commit: None,
            nota: Some("otra".to_owned()),
        };
        c.poner_retomada(&solo_nota);
        assert_eq!(c.retomada(), Ok(Some(solo_nota)));
        assert_eq!(
            c.secciones.iter().filter(|s| s.titulo == RETOMADA).count(),
            1
        );
        c.poner_retomada(&Retomada::default());
        assert_eq!(c.retomada(), Ok(None));
        assert_eq!(c.escribir(), format!("{PLANTILLA}{FILA}"));
        // Sin `## Transiciones`, al final.
        let mut c = Cuerpo::leer("## Objetivo\nx");
        c.poner_retomada(&Retomada {
            commit: None,
            nota: Some("n".to_owned()),
        });
        assert_eq!(
            c.escribir(),
            "## Objetivo\nx\n\n## Retomada\n\n- nota: n\n\n"
        );
    }

    /// MEN-1 de la ronda 1: un commit de `## Retomada` que no es un SHA
    /// completo (editado a mano: una rama, uno corto, uno en mayusculas) no
    /// es una retomada valida.
    #[test]
    fn retomada_con_commit_que_no_es_sha_no_vale() {
        for malo in ["develop", "abc1234", &"A".repeat(40), ""] {
            let c = Cuerpo::leer(&format!(
                "## Retomada\n\n- commit: {malo}\n- nota: n\n\n## Transiciones\n"
            ));
            assert_eq!(c.retomada(), Err(malo.to_owned()), "{malo}");
        }
        let c = Cuerpo::leer(&format!("## Retomada\n\n- commit: {}\n", "b".repeat(40)));
        assert_eq!(
            c.retomada().map(|r| r.and_then(|r| r.commit)),
            Ok(Some("b".repeat(40)))
        );
    }

    /// TASK-081 (D2a): la ultima fila fechada de `## Transiciones`, tambien
    /// una `pausa`; sin filas, ni cabecera ni separador cuentan; una fila de
    /// otra seccion, tampoco.
    #[test]
    fn ultima_fecha_de_las_transiciones() {
        let mut c = Cuerpo::plantilla();
        assert_eq!(c.ultima_fecha(), None);
        c.anadir_transicion(&T);
        // 2026-11-17T10:00:00Z.
        assert_eq!(c.ultima_fecha(), Some(1_794_909_600));
        c.anadir_transicion(&Transicion {
            fecha: "2026-11-20T00:00:01Z",
            fase: PAUSA,
            ..T
        });
        assert_eq!(c.ultima_fecha(), Some(1_795_132_801));
        // Una fila final que no se entiende no tapa la anterior.
        let c = Cuerpo::leer(&format!("{}| basura | x |\n", c.escribir()));
        assert_eq!(c.ultima_fecha(), Some(1_795_132_801));
        let c = Cuerpo::leer(
            "## Objetivo\n| 2030-01-01T00:00:00Z | start |\n## Transiciones\n| fecha | fase |\n|---|---|\n",
        );
        assert_eq!(c.ultima_fecha(), None);
        assert_eq!(Cuerpo::leer("").ultima_fecha(), None);
    }

    /// 4D-59: las cuatro lecturas de `## Transiciones` van por la cabecera
    /// (columnas en otro orden) y con la fecha estricta (una fila
    /// `2026-11-20` no tiene fecha: `ultima_fecha` la salta y `eventos` la
    /// cuenta como mala, pero su fase cuenta para `en_pausa`).
    #[test]
    fn transiciones_por_cabecera_y_fecha_estricta() {
        let c = Cuerpo::leer(&format!(
            "## Transiciones\n\n| modo | fecha | fase | version |\n|---|---|---|---|\n| automatico | 2026-11-17T10:00:00Z | plan | {v} |\n| manual | 2026-11-17T10:00:01Z | start | {v} |\n| manual | 2026-11-20 | pausa | {v} |\n",
            v = crate::VERSION
        ));
        let filas = c.transiciones();
        assert_eq!(
            filas
                .iter()
                .map(|f| (f.fecha, f.fase, f.modo))
                .collect::<Vec<_>>(),
            [
                (Some(1_794_909_600), "plan", "automatico"),
                (Some(1_794_909_601), "start", "manual"),
                (None, PAUSA, "manual"),
            ]
        );
        assert_eq!(c.ultima_fecha(), Some(1_794_909_601));
        assert!(c.en_pausa());
        assert_eq!(
            crate::plan::operacion::modo_congelado(&c).as_deref(),
            Some("automatico")
        );
        let ev = crate::estimacion::eventos(&c, Vec::new());
        assert_eq!(ev.filas_malas, 1);
        assert_eq!(ev.transiciones.len(), 2);
    }

    #[test]
    fn cercas_como_commonmark() {
        let titulos = |t: &str| -> Vec<String> {
            Cuerpo::leer(t)
                .secciones
                .into_iter()
                .map(|s| s.titulo)
                .collect()
        };
        // Cuatro acentos no se cierran con tres; `~~~` no cierra `` ``` ``.
        assert_eq!(titulos("## A\n````\n```\n## B\n````\n## C\n"), ["A", "C"]);
        // Se cierra con tantos o mas acentos que los de apertura.
        assert_eq!(titulos("## A\n````\n## B\n`````\n## C\n"), ["A", "C"]);
        assert_eq!(titulos("## A\n```\n~~~\n## B\n```\n## C\n"), ["A", "C"]);
        // `` ```x``` `` no abre (lleva acentos en la informacion), una
        // sangria de 4 no es cerca, y una cierre con texto detras no cierra.
        assert_eq!(titulos("## A\n```x```\n## B\n"), ["A", "B"]);
        assert_eq!(titulos("## A\n    ```\n## B\n"), ["A", "B"]);
        assert_eq!(
            titulos("## A\n~~~ md\n~~~ no\n## B\n~~~\n## C\n"),
            ["A", "C"]
        );
    }

    /// TASK-170b: la ultima linea 4D de `## Autorrevision` manda (ronda 2
    /// sobre ronda 1), N=0 vale; un sha que no es hex (`develop`) o sin
    /// `N tests mutados` da `Err` con la linea; sin linea, `None`.
    #[test]
    fn autorrevision_4d_toma_la_ultima_linea() {
        let leer = |t: &str| Cuerpo::leer(&format!("## Autorrevision\n\n{t}\n## Transiciones\n"));
        let c = leer(
            "- 4D — f67b0cc3: helper buscado; 6 tests mutados\n- 4D ronda 2 — e4dd026f: 0 tests mutados",
        );
        assert_eq!(
            c.autorrevision_4d(),
            Ok(Some(Autorrevision4d {
                sha: "e4dd026f".to_owned(),
                mutados: 0,
                ronda: Some(2),
            }))
        );
        let primera = leer("- 4D — f67b0cc3: criterios citados; 13 tests mutados, los 13 en rojo");
        assert_eq!(
            primera
                .autorrevision_4d()
                .map(|a| a.map(|a| (a.mutados, a.ronda))),
            Ok(Some((13, None)))
        );
        let rama = "- 4D — develop: 3 tests mutados";
        assert_eq!(leer(rama).autorrevision_4d(), Err(rama.to_owned()));
        let sin_n = "- 4D — e4dd026f: helper buscado";
        assert_eq!(leer(sin_n).autorrevision_4d(), Err(sin_n.to_owned()));
        assert_eq!(leer("- otra cosa").autorrevision_4d(), Ok(None));
        assert_eq!(Cuerpo::plantilla().autorrevision_4d(), Ok(None));
    }

    /// TASK-170b, ronda 1: formas reales de las lineas 4D del repo (singular,
    /// ciclo corto de menores, texto entre el sha y N) y N con signo,
    /// decimal o pegado a una letra rechazados.
    #[test]
    fn autorrevision_4d_lee_las_formas_reales() {
        let leer = |t: &str| {
            Cuerpo::leer(&format!("## Autorrevision\n\n{t}\n## Transiciones\n"))
                .autorrevision_4d()
                .map(|a| a.map(|a| (a.sha, a.mutados, a.ronda)))
        };
        let real = |sha: &str, n: u32, ronda: Option<u32>| Ok(Some((sha.to_owned(), n, ronda)));
        assert_eq!(
            leer(
                "- 4D ronda 2 — 32bf36c7: usos buscados (DIRECTORIOS_SECRETO solo en es_secreto), 1 test mutado (raiz nunca, rojo)"
            ),
            real("32bf36c7", 1, Some(2))
        );
        assert_eq!(
            leer("- 4D menores — 0281794: usos buscados, 0 tests mutados (solo doc)"),
            real("0281794", 0, None)
        );
        assert_eq!(
            leer("- 4D — e3a242bb: usos buscados, 5 tests mutados, los 5 en rojo"),
            real("e3a242bb", 5, None)
        );
        // TASK-232: N detras de `(`, con detalle con parentesis delante
        assert_eq!(
            leer(
                "- 4D — e4dd026f: usos buscados (helper X: reutilizado), (3 tests mutados, los 3 en rojo)"
            ),
            real("e4dd026f", 3, None)
        );
        for mala in [
            "- 4D — e3a242bb: usos buscados, (-3 tests mutados)",
            "- 4D — e3a242bb: usos buscados, (x5 tests mutados)",
            "- 4D — e3a242bb: usos buscados, -3 tests mutados",
            "- 4D — e3a242bb: usos buscados, 1.5 tests mutados",
            "- 4D — e3a242bb: usos buscados, x5 tests mutados",
            "- 4D otra — e3a242bb: 2 tests mutados",
        ] {
            assert_eq!(leer(mala), Err(mala.to_owned()));
        }
    }
}
