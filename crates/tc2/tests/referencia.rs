//! Referencia generada desde el codigo (F8-5, TASK-062a): el documento
//! publicado es el que genera `tc2`, cada orden que lista existe en el
//! binario y la ayuda del terminal sale de la misma fuente.

#![allow(clippy::panic, clippy::expect_used, clippy::unwrap_used)]

mod comun;

use std::ffi::OsString;
use std::path::PathBuf;

use tc2::i18n::Idioma;
use tc2::referencia;

use comun::{Fixture, texto};

fn ruta(fichero: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs")
        .join(fichero)
}

/// Criterio 2: `docs/referencia.md` y `docs/referencia.en.md` son los que
/// genera el codigo, byte a byte (salvo `\r\n`, que no decide el codigo).
#[test]
fn referencia_publicada_es_la_generada() {
    let escribir = std::env::var_os("TC2_ESCRIBIR_REFERENCIA").is_some_and(|v| v == "1");
    for (idioma, fichero) in [
        (Idioma::Es, "referencia.md"),
        (Idioma::En, "referencia.en.md"),
    ] {
        let generada = referencia::markdown(idioma);
        let ruta = ruta(fichero);
        if escribir {
            std::fs::write(&ruta, &generada).unwrap();
        }
        let publicada = std::fs::read_to_string(&ruta)
            .unwrap_or_default()
            .replace("\r\n", "\n");
        assert!(
            publicada == generada,
            "{} no es la referencia que genera el codigo: regenerala con TC2_ESCRIBIR_REFERENCIA=1 cargo test -p tc2 --test referencia",
            ruta.display()
        );
    }
}

/// Entorno para lanzar ordenes sin que trabajen: la carpeta de la fixture
/// fuera de cualquier repo y las carpetas de usuario dentro de ella.
fn entorno_aislado(f: &Fixture) -> Vec<(OsString, OsString)> {
    let casa = f.raiz.join("casa");
    std::fs::create_dir_all(&casa).unwrap();
    let mut entorno = f.entorno();
    for v in [
        "HOME",
        "USERPROFILE",
        "APPDATA",
        "LOCALAPPDATA",
        "XDG_CACHE_HOME",
        "XDG_CONFIG_HOME",
    ] {
        entorno.push((v.into(), casa.clone().into_os_string()));
    }
    entorno.push((
        "GIT_CEILING_DIRECTORIES".into(),
        f.raiz.clone().into_os_string(),
    ));
    entorno
}

/// Criterio 3: cada orden de la referencia existe en el binario. Se lanza
/// con una opcion que no existe, en una carpeta vacia fuera de cualquier
/// repo y con las carpetas de usuario dentro de la fixture: ninguna orden
/// llega a trabajar, y ninguna puede responder «orden desconocida».
#[test]
fn cada_orden_de_la_referencia_existe_en_el_binario() {
    let f = Fixture::nueva("referencia-ordenes");
    let entorno = entorno_aislado(&f);
    let desconocida = "orden desconocida";
    let entradas = referencia::entradas(Idioma::Es);
    assert!(entradas.len() > 30, "solo {} ordenes", entradas.len());
    for e in entradas {
        let (_, _, stderr) = comun::correr(
            &f.raiz,
            entorno.clone(),
            &[e.orden, "--opcion-que-no-existe-062a"],
        );
        assert!(!stderr.contains(desconocida), "{}: {stderr}", e.orden);
    }
    // El control: una orden que no esta en la referencia si lo dice.
    let (_, _, stderr) = comun::correr(&f.raiz, entorno, &["no-existe-062a"]);
    assert!(stderr.contains(desconocida), "{stderr}");
}

/// Criterio 4: `--help`, `-h` y `ayuda` salen con 0 y con el texto
/// generado; `ayuda <orden>` da su uso y lo que hace.
#[test]
fn help_h_y_ayuda_dan_la_referencia() {
    let lista = referencia::lista(Idioma::Es);
    for args in [&["--help"][..], &["-h"], &["ayuda"]] {
        let o = comun::orden_tc2().args(args).output().unwrap();
        assert_eq!(o.status.code(), Some(0), "{args:?}");
        let stdout = texto(&o.stdout);
        assert!(
            stdout.starts_with("ayuda ok ordenes="),
            "{args:?}: {stdout}"
        );
        assert!(stdout.ends_with(&lista), "{args:?}: {stdout}");
        // La lista dice que hace cada orden: no se compara solo consigo misma.
        for e in referencia::entradas(Idioma::Es) {
            assert!(
                stdout
                    .lines()
                    .any(|l| l.starts_with(&format!("  {} ", e.orden))
                        && l.ends_with(&format!("  {}", e.que))),
                "{args:?}: falta «{}» con su descripcion: {stdout}",
                e.orden
            );
        }
        assert!(
            stdout.contains(
                "
  start            Toma una tarea y abre su rama.
"
            ),
            "{args:?}: {stdout}"
        );
        assert!(o.stderr.is_empty(), "{args:?}");
    }
    let esperado = referencia::de_orden("start", Idioma::En).unwrap();
    for args in [["ayuda", "start"], ["-h", "start"]] {
        let o = comun::orden_tc2()
            .args(args)
            .env(tc2::i18n::VARIABLE, "en")
            .output()
            .unwrap();
        assert_eq!(o.status.code(), Some(0), "{args:?}");
        let stdout = texto(&o.stdout);
        assert!(stdout.ends_with(&esperado), "{args:?}: {stdout}");
    }
    assert!(
        esperado.starts_with("tc2 start [--json] TASK-NNN\n"),
        "{esperado}"
    );
}

/// TASK-198, criterio 1: `tc2 ayuda identidad` y `tc2 ayuda plan` dicen, en
/// los dos idiomas, que la persona exporta `TC2_TOKEN_PERSONA` en su
/// terminal y fuera del agente (sin esa frase, un agente pegaria el token
/// en su sesion). Contra el texto que sale de `de_orden`, el de la ayuda.
#[test]
fn ayuda_de_identidad_y_plan_dice_token_y_terminal_fuera_del_agente() {
    for (idioma, terminal, fuera) in [
        (Idioma::Es, "en tu terminal", "fuera del agente"),
        (Idioma::En, "in your terminal", "outside the agent"),
    ] {
        for orden in ["identidad", "plan"] {
            let ayuda = referencia::de_orden(orden, idioma).unwrap();
            for buscado in ["TC2_TOKEN_PERSONA", terminal, fuera] {
                assert!(
                    ayuda.contains(buscado),
                    "{orden} {idioma:?}: falta {buscado}: {ayuda}"
                );
            }
        }
    }
}

/// TASK-289, criterio 2: la ayuda de `finish` nombra, en los dos idiomas,
/// los rechazos del camino confirmado (`sin-punta`, `version-cambiada` y
/// `carril-no-soportado`). Contra el texto de `de_orden`, el de la ayuda.
#[test]
fn t289_ayuda_de_finish_nombra_los_rechazos_confirmados() {
    for idioma in [Idioma::Es, Idioma::En] {
        let ayuda = referencia::de_orden("finish", idioma).unwrap();
        for motivo in ["sin-punta", "version-cambiada", "carril-no-soportado"] {
            let buscado = format!("motivo={motivo}");
            assert!(
                ayuda.contains(&buscado),
                "finish {idioma:?}: falta {buscado}: {ayuda}"
            );
        }
    }
}

// --- TASK-062b: la guia de una pagina ---

/// Lineas como mucho de cada guia (decision 1 del plan de TASK-062b).
const TOPE: usize = 100;

/// Ordenes de las guias cuyo control no puede dar `uso`, con su motivo. Lista
/// cerrada (riesgo 1 del plan de TASK-062b): una orden nueva en la guia que
/// no lo cumpla pone el test en rojo hasta que se anada aqui con su motivo.
/// - `guardar`: toma cualquier palabra tras el mensaje como ruta, asi que la
///   opcion inventada es una ruta mas; lo comprueba el repo antes de las rutas.
const SIN_CONTROL: &[&str] = &["guardar"];

const GUIAS: [(Idioma, &str); 2] = [(Idioma::Es, "guia.md"), (Idioma::En, "guia.en.md")];

/// Parte una linea en palabras, con las comillas dobles agrupando.
fn partir(linea: &str) -> Vec<String> {
    let (mut palabras, mut actual, mut dentro, mut hay) = (Vec::new(), String::new(), false, false);
    for c in linea.chars() {
        match c {
            '"' => {
                dentro = !dentro;
                hay = true;
            }
            c if c.is_whitespace() && !dentro => {
                if hay {
                    palabras.push(std::mem::take(&mut actual));
                    hay = false;
                }
            }
            c => {
                actual.push(c);
                hay = true;
            }
        }
    }
    if hay {
        palabras.push(actual);
    }
    palabras
}

/// Las lineas `tc2 ...` de los bloques de codigo de una guia.
fn ordenes_de(guia: &str) -> Vec<String> {
    let mut en_bloque = false;
    let mut ordenes = Vec::new();
    for l in guia.lines() {
        if l.starts_with("```") {
            en_bloque = !en_bloque;
        } else if en_bloque && l.trim_start().starts_with("tc2 ") {
            ordenes.push(l.trim_start().to_owned());
        }
    }
    ordenes
}

/// Criterio 2 de TASK-062b: cada orden de las guias pasa el parser real (no
/// sale con `uso` ni «orden desconocida») y, para que no sea un falso verde,
/// la misma orden con una opcion que no existe si sale con `uso`. Cada `/x`
/// citada es una skill del plugin y `taskctl` solo sale en el aviso.
#[test]
fn ordenes_de_las_guias_pasan_el_parser() {
    let f = Fixture::nueva("referencia-guias");
    let entorno = entorno_aislado(&f);
    let mut sin_control = Vec::new();
    for (_, fichero) in GUIAS {
        let guia = std::fs::read_to_string(ruta(fichero)).unwrap();
        // C2 de TASK-184: el `## Resultado` se publica con `tc2 resultado`,
        // no con git a mano.
        assert!(!guia.contains("git -C"), "{fichero} cita git -C");
        assert!(
            // Sin el salto final: la copia de trabajo puede estar en CRLF.
            guia.contains("\ntc2 resultado TASK-001 ../resultado.md"),
            "{fichero} sin tc2 resultado"
        );
        let ordenes = ordenes_de(&guia);
        assert!(
            ordenes.len() >= 8,
            "{fichero}: solo {} ordenes",
            ordenes.len()
        );
        for linea in &ordenes {
            let palabras = partir(linea);
            let mut args: Vec<&str> = palabras[1..].iter().map(String::as_str).collect();
            let (codigo, _, stderr) = comun::correr(&f.raiz, entorno.clone(), &args);
            assert_ne!(codigo, Some(2), "{fichero}: «{linea}» da uso: {stderr}");
            assert!(
                !stderr.contains("orden desconocida"),
                "{fichero}: «{linea}»: {stderr}"
            );
            args.push("--opcion-que-no-existe-062b");
            let (codigo, _, _) = comun::correr(&f.raiz, entorno.clone(), &args);
            if codigo != Some(2) && !SIN_CONTROL.contains(&args[0]) {
                sin_control.push(format!("{fichero}: {linea} -> {codigo:?}"));
            }
        }
        let skills = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../plugin/skills");
        // Las `/x` citadas en el texto y las que abren una linea de un bloque;
        // una ruta (`/usr/bin/env`) no es una skill.
        let lineas_skill = guia.lines().filter(|l| l.trim_start().starts_with('/'));
        let citas = guia.split("`/").skip(1);
        for trozo in citas.chain(lineas_skill.map(|l| &l.trim_start()[1..])) {
            let skill: String = trozo
                .chars()
                .take_while(|c| c.is_ascii_lowercase() || *c == '-')
                .collect();
            if trozo[skill.len()..].starts_with('/') {
                continue;
            }
            assert!(
                skills.join(&skill).join("SKILL.md").is_file(),
                "{fichero}: /{skill} no es una skill de plugin/skills"
            );
        }
        let mut avisos = 0;
        let mut previa_aviso = false;
        for l in guia.lines() {
            let aviso = l.starts_with('>');
            if aviso && !previa_aviso {
                avisos += 1;
            }
            previa_aviso = aviso;
            assert!(
                aviso || !l.to_lowercase().contains("taskctl"),
                "{fichero}: taskctl fuera del aviso de convivencia: {l}"
            );
        }
        assert!(avisos <= 1, "{fichero}: {avisos} avisos");
    }
    assert!(
        sin_control.is_empty(),
        "ordenes cuyo control con una opcion inexistente no da uso (falso verde posible):\n{}",
        sin_control.join("\n")
    );
}

/// TASK-195a (tropiezos G1-G3 del ensayo de TASK-071b): cada guia dice lo
/// que `tc2` exige a la persona, en el paso en que lo exige.
/// - G1: `identidad` en su terminal con `TC2_TOKEN_PERSONA`, antes de `plan`.
/// - G2: `approve` con la clave de firma de Git, entre `approve` y `start`.
/// - G3: `finish` exige el informe de `revision-ia` (`regla-4d-sin-informe`)
///   y enlaza la guia que instala el workflow, que existe.
/// - TASK-209e: el paso 5 explica el modo sin puertas y el cierre tras un
///   merge a mano, sin la promesa vieja de que no cierra.
#[test]
fn guias_dicen_lo_que_exige_a_la_persona() {
    for (_, fichero) in GUIAS {
        let guia = std::fs::read_to_string(ruta(fichero))
            .unwrap()
            .replace("\r\n", "\n");
        let pos = |buscado: &str| {
            guia.find(buscado)
                .unwrap_or_else(|| panic!("{fichero} sin «{buscado}»"))
        };
        let plan = pos("\ntc2 plan TASK-001");
        let identidad = pos("\ntc2 identidad");
        assert!(identidad < plan, "{fichero}: identidad va despues de plan");
        let tramo = &guia[identidad..plan];
        for buscado in ["TC2_TOKEN_PERSONA", "terminal", "identidad cache=falta"] {
            assert!(
                tramo.contains(buscado),
                "{fichero}: «{buscado}» no va entre identidad y plan"
            );
        }
        let approve = pos("\ntc2 approve TASK-001\n");
        let start = pos("\ntc2 start TASK-001");
        let tramo = &guia[plan..start];
        assert!(
            plan < approve && approve < start,
            "{fichero}: orden de pasos"
        );
        for buscado in ["TC2_TOKEN_PERSONA", "gpg.format", "user.signingkey"] {
            assert!(
                tramo.contains(buscado),
                "{fichero}: «{buscado}» no va con approve"
            );
        }
        let finish = pos("\ntc2 finish TASK-001");
        // TASK-195b (G7): `finish` lo lanza la persona, como approve.
        // El parrafo justo antes del bloque de `finish` (MEN-1 de la revision).
        let antes = &guia[pos("\n## 5")..finish];
        let antes = &antes[..antes.rfind("\n```").unwrap_or(antes.len())];
        let cierre = &antes[antes.rfind("\n\n").unwrap_or(0)..];
        assert!(
            cierre.contains("TC2_TOKEN_PERSONA"),
            "{fichero}: finish no dice que lo lanza la persona"
        );
        let tramo = &guia[finish..];
        // Hasta el siguiente encabezado, del nivel que sea.
        let fin = tramo.find("\n#").unwrap_or(tramo.len());
        let tramo = &tramo[..fin];
        // TASK-209e: el merge a mano cierra solo con merge commit. TASK-214:
        // GitLab en `ci` ya no da `no-soportada`; cierra solo con el status
        // `revision-ia` verde sin hallazgos en su `description`.
        for buscado in [
            "revision-ia",
            "regla-4d-sin-informe",
            "](ci/revision-ia.md",
            "revision-ia=ok",
            "merge commit",
            "criticos=0 importantes=0 menores=0",
            "`description`",
        ] {
            assert!(
                tramo.contains(buscado),
                "{fichero}: «{buscado}» no va tras finish"
            );
        }
        // TASK-209e: `finish` cierra tras el merge de la persona, asi que la
        // promesa vieja no vuelve, y el paso 5 explica el modo sin puertas.
        for vieja in [
            "un merge a mano lo deja sin cerrar",
            "a manual merge leaves it unclosed",
            "no-soportada",
        ] {
            assert!(!guia.contains(vieja), "{fichero}: aun dice «{vieja}»");
        }
        let paso5 = &guia[pos("\n## 5") + 1..];
        let paso5 = &paso5[..paso5.find("\n#").unwrap_or(paso5.len())];
        for buscado in ["modo_revision: local", "--informe"] {
            assert!(
                paso5.contains(buscado),
                "{fichero}: «{buscado}» no va en el paso 5 (modo sin puertas)"
            );
        }
        // TASK-230 (MEN-3 de TASK-209e): el Atajo dice que en `local` `/auto`
        // para tambien en el merge. Se mide en su tramo, no en toda la guia
        // (el paso 5 ya trae `modo_revision: local`: falso verde).
        let atajo = &guia[pos("`/auto TASK-001`")..];
        let atajo = &atajo[..atajo.find("\n#").unwrap_or(atajo.len())];
        for buscado in ["modo_revision: local", "merge"] {
            assert!(
                atajo.contains(buscado),
                "{fichero}: Â«{buscado}Â» no va en el Atajo (/auto en modo local)"
            );
        }
        // El enlace de la entrada lleva a la seccion que instala el workflow,
        // y esa seccion sigue existiendo con ese titulo.
        assert!(
            guia.contains("](ci/revision-ia.md#lo-que-hay-que-crear-la-persona)"),
            "{fichero}: sin el enlace a la seccion que instala el workflow"
        );
        let revision = std::fs::read_to_string(ruta("ci/revision-ia.md")).unwrap();
        assert!(
            revision.contains("\n## Lo que hay que crear (la persona)"),
            "docs/ci/revision-ia.md sin la seccion del ancla"
        );
    }
}

/// Criterio 1 de TASK-062b: las dos guias caben en el tope y estan
/// enlazadas desde el README y desde la referencia de su idioma.
#[test]
fn guias_caben_en_el_tope_y_estan_enlazadas() {
    let readme = std::fs::read_to_string(ruta("../README.md")).unwrap();
    for (idioma, fichero) in GUIAS {
        let guia = std::fs::read_to_string(ruta(fichero)).unwrap();
        let lineas = guia.lines().count();
        assert!(lineas <= TOPE, "{fichero}: {lineas} lineas, mas que {TOPE}");
        assert!(
            readme.contains(&format!("(docs/{fichero})")),
            "README sin {fichero}"
        );
        assert!(
            referencia::markdown(idioma).contains(&format!("]({fichero})")),
            "la referencia en {idioma:?} no enlaza {fichero}"
        );
    }
}

/// Criterio 2 de TASK-229: en la ultima seccion («Si algo falla») cada guia
/// avisa de no cambiar el principal a un commit anterior con `tareas/`
/// montado y remite a `tc2 doctor`; sin subir el tope de lineas.
#[test]
fn guias_avisan_de_no_volver_atras_con_tareas_montado() {
    for (_, fichero) in GUIAS {
        let guia = std::fs::read_to_string(ruta(fichero)).unwrap();
        let ultima = guia.rsplit("\n## ").next().unwrap();
        assert!(
            ultima.contains("`tareas/`") && ultima.contains("`tc2 doctor`"),
            "{fichero}: la ultima seccion no avisa de `tareas/` ni de `tc2 doctor`"
        );
        assert!(guia.lines().count() <= TOPE, "{fichero}");
    }
}

// --- TASK-218: la migracion desde TaskCode no se ensena ---

/// Marcas de la migracion desde TaskCode que no pueden salir en lo publico.
const MARCAS_MIGRACION: [&str; 5] = [
    "--taskcode",
    "actualizar --simular",
    "actualizar --plan",
    "actualizar --deshacer",
    "actualizar --informe",
];

/// Criterio 1 de TASK-218: ni la referencia, ni `ayuda`, ni las guias, ni
/// la pagina de instalacion nombran la migracion; `actualizar --cli` si sale,
/// para que no sea un falso verde.
#[test]
fn migracion_legado_no_sale_en_referencia_ni_guias() {
    let mut textos: Vec<(String, String)> = Vec::new();
    for fichero in [
        "referencia.md",
        "referencia.en.md",
        "guia.md",
        "guia.en.md",
        "distribucion/instalar.md",
    ] {
        textos.push((
            fichero.to_owned(),
            std::fs::read_to_string(ruta(fichero)).unwrap(),
        ));
    }
    for idioma in [Idioma::Es, Idioma::En] {
        textos.push((format!("lista {idioma:?}"), referencia::lista(idioma)));
        for orden in ["actualizar", "desinstalar"] {
            textos.push((
                format!("{orden} {idioma:?}"),
                referencia::de_orden(orden, idioma).unwrap(),
            ));
        }
    }
    for (donde, texto) in &textos {
        for marca in MARCAS_MIGRACION {
            assert!(!texto.contains(marca), "{donde} nombra «{marca}»");
        }
    }
    let actualizar = referencia::de_orden("actualizar", Idioma::Es).unwrap();
    assert!(actualizar.contains("actualizar --cli"), "{actualizar}");
}

/// La linea `uso: ...` del diagnostico de una orden con argumentos de mas.
fn uso_de(f: &Fixture, args: &[&str]) -> (Option<i32>, String) {
    let (codigo, _, stderr) = comun::correr(&f.raiz, entorno_aislado(f), args);
    assert!(!stderr.contains("orden desconocida"), "{args:?}: {stderr}");
    let uso = stderr
        .lines()
        .find(|l| l.starts_with("uso: "))
        .unwrap_or_else(|| panic!("{args:?}: sin linea de uso: {stderr}"))
        .to_owned();
    (codigo, uso)
}

/// Criterio 1 de TASK-218: oculta no es borrada. Quien pide algo de la
/// migracion sigue sin recibir «orden desconocida» y, si se equivoca, recibe
/// la ayuda completa de la migracion; los demas, la publica. El texto
/// completo de `desinstalar` empieza por el publico (contra la deriva de la
/// parte duplicada).
#[test]
fn migracion_legado_sigue_en_el_binario() {
    let f = Fixture::nueva("referencia-migracion");
    let (c, publico) = uso_de(&f, &["actualizar", "--opcion-que-no-existe"]);
    assert_eq!(c, Some(2));
    assert!(!publico.contains("--simular"), "{publico}");
    let (c, completo) = uso_de(&f, &["actualizar", "--simular", "--opcion-que-no-existe"]);
    assert_eq!(c, Some(2));
    for parte in [
        "actualizar --simular",
        "actualizar --plan",
        "actualizar --cli",
    ] {
        assert!(completo.contains(parte), "{completo}");
    }
    let (_, publico) = uso_de(&f, &["desinstalar", "--opcion-que-no-existe"]);
    let (c, completo) = uso_de(&f, &["desinstalar", "--taskcode", "--opcion-que-no-existe"]);
    assert_eq!(c, Some(2));
    assert!(completo.starts_with(&format!("{} ", publico)), "{completo}");
    assert!(
        completo.contains("desinstalar --taskcode --proyecto --desde"),
        "{completo}"
    );
    // Con sus argumentos completos la orden de la migracion existe: no sale
    // «orden desconocida» (la comprueba uso_de en los casos de arriba, y aqui).
    let (_, _, stderr) = comun::correr(
        &f.raiz,
        entorno_aislado(&f),
        &[
            "desinstalar",
            "--taskcode",
            "--proyecto",
            "--desde",
            "x",
            "--simular",
        ],
    );
    assert!(!stderr.contains("orden desconocida"), "{stderr}");
}

// --- TASK-256: fricciones 40 y 41 ---

/// El diagnostico `ronda-repetida` de `review` en `idioma`, con sus huecos.
fn ronda_repetida(idioma: Idioma) -> String {
    tc2::i18n::Mensaje::nuevo(&tc2::i18n::catalogo::revision::RONDA_REPETIDA)
        .con("id", "TASK-001")
        .con("ronda", "1")
        .con("anterior", "1")
        .con("sha", "abc123")
        .texto(idioma)
}

/// Las ordenes `tc2 ...` citadas entre comillas invertidas de `texto`.
fn ordenes_citadas(texto: &str) -> Vec<Vec<String>> {
    texto
        .split('`')
        .skip(1)
        .step_by(2)
        .filter(|c| c.starts_with("tc2 "))
        .map(|c| c.split_whitespace().skip(1).map(str::to_owned).collect())
        .collect()
}

/// Las opciones `--x` de un uso.
fn opciones_de(uso: &str) -> Vec<String> {
    uso.split(|c: char| c.is_whitespace() || "[]()|".contains(c))
        .filter(|p| p.starts_with("--"))
        .map(str::to_owned)
        .collect()
}

/// TASK-256 C4: las guias citan el titulo exacto que exige `approve`
/// (`## Reutilizacion (Regla 4D)`, sin tilde) y no el de la tilde, que
/// `approve` no reconoce.
#[test]
fn guias_citan_el_titulo_exacto_de_la_reutilizacion() {
    let titulo = format!("## {}", tc2::plan::plantillas::REUTILIZACION);
    for (_, fichero) in GUIAS {
        let guia = std::fs::read_to_string(ruta(fichero)).unwrap();
        assert!(guia.contains(&titulo), "{fichero} sin «{titulo}»");
        assert!(
            !guia.contains("Reutilización (Regla 4D)"),
            "{fichero} con el titulo con tilde"
        );
    }
}

/// TASK-256 C5: la guia (parrafo «Sin puertas») y el diagnostico
/// `ronda-repetida` del mismo idioma nombran los cuatro pasos de la ronda 2
/// local; las guias no pasan del tope.
#[test]
fn guia_y_ronda_repetida_nombran_los_pasos_de_la_ronda_2() {
    let pasos = [
        ("revisoras", "--detalle"),
        ("abiertos", "--ronda"),
        ("validar", "--abiertos"),
        ("veredicto", "--ronda"),
    ];
    for (idioma, fichero) in GUIAS {
        let guia = std::fs::read_to_string(ruta(fichero))
            .unwrap()
            .replace("\r\n", "\n");
        assert!(guia.lines().count() <= TOPE, "{fichero} pasa de {TOPE}");
        let parrafo = guia
            .split("\n\n")
            .find(|p| p.contains("modo_revision: local"))
            .unwrap_or_else(|| panic!("{fichero} sin el parrafo «Sin puertas»"));
        let citadas = ordenes_citadas(&ronda_repetida(idioma));
        for (paso, opcion) in pasos {
            let en_guia = match paso {
                "revisoras" => format!("`tc2 revisoras {opcion}`"),
                "abiertos" => "`tc2 hallazgos abiertos`".to_owned(),
                otro => format!("`tc2 hallazgos {otro} {opcion}`"),
            };
            assert!(parrafo.contains(&en_guia), "{fichero} sin {en_guia}");
            assert!(
                citadas
                    .iter()
                    .any(|o| o.iter().any(|p| p == paso) && o.iter().any(|p| p == opcion)),
                "ronda-repetida {idioma:?} sin {paso} {opcion}: {citadas:?}"
            );
        }
    }
}

/// TASK-256 C5: cada orden del diagnostico `ronda-repetida` existe con esas
/// opciones: el subcomando de `hallazgos` y cada `--x` estan en el uso de su
/// orden (el que imprime su parser), en los dos idiomas.
#[test]
fn ordenes_de_ronda_repetida_existen() {
    use tc2::i18n::Mensaje;
    use tc2::i18n::catalogo::{hallazgos, revision, seleccion};
    for idioma in [Idioma::Es, Idioma::En] {
        let citadas = ordenes_citadas(&ronda_repetida(idioma));
        assert_eq!(citadas.len(), 6, "{idioma:?}: {citadas:?}");
        for orden in citadas {
            let uso = match orden[0].as_str() {
                "hallazgos" => {
                    let todo = Mensaje::nuevo(&hallazgos::USO_HALLAZGOS).texto(idioma);
                    let sub = format!("hallazgos [--json] {}", orden[1]);
                    // Su tramo del uso: hasta el siguiente `| hallazgos`
                    // (el de `ronda` lleva un `|` propio entre parentesis).
                    let desde = todo
                        .find(&sub)
                        .unwrap_or_else(|| panic!("{idioma:?}: sin {sub}"));
                    let resto = &todo[desde..];
                    let fin = resto.find("| hallazgos ").unwrap_or(resto.len());
                    resto[..fin].to_owned()
                }
                "revisoras" => Mensaje::nuevo(&seleccion::USO_REVISORAS).texto(idioma),
                "review" => Mensaje::nuevo(&revision::USO_REVIEW).texto(idioma),
                otra => panic!("{idioma:?}: orden inesperada {otra}"),
            };
            let validas = opciones_de(&uso);
            for o in orden.iter().filter(|p| p.starts_with("--")) {
                assert!(validas.contains(o), "{idioma:?}: {o} no esta en «{uso}»");
            }
        }
    }
}
