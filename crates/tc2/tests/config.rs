//! Configuracion `.taskcode/config.yml` (F2-7): esquema publicado, valores
//! por defecto, configuraciones hostiles y lectura desde `origin/develop`.

#![allow(clippy::panic, clippy::expect_used, clippy::unwrap_used)]

mod comun;

use std::collections::BTreeSet;
use std::path::PathBuf;

use serde_json::Value;
use tc2::carril::Carril;
use tc2::config::{self, Config, ModoFlujo, Motivo, Runner, TipoDerivado};
use tc2::i18n::Idioma;

use comun::{Fixture, escribir};

const CABECERA: &str = "---\nformato: 2\n";

fn ruta_esquema() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("esquemas/config.schema.json")
}

fn esquema() -> Value {
    serde_json::from_str(&config::esquema_json()).expect("el esquema generado es JSON")
}

#[test]
fn esquema_publicado_es_el_generado() {
    let generado = config::esquema_json();
    let ruta = ruta_esquema();
    if std::env::var_os("TC2_ESCRIBIR_ESQUEMA").is_some_and(|v| v == "1") {
        std::fs::create_dir_all(ruta.parent().unwrap()).unwrap();
        std::fs::write(&ruta, &generado).unwrap();
    }
    let publicado = std::fs::read_to_string(&ruta)
        .unwrap_or_default()
        .replace("\r\n", "\n");
    assert!(
        publicado == generado,
        "{} no es el esquema que genera el codigo: regeneralo con TC2_ESCRIBIR_ESQUEMA=1 cargo test -p tc2 --test config",
        ruta.display()
    );
}

/// Recorre el esquema: cada objeto cerrado, y la lista de hojas con su ruta
/// (`a.b`, `a[].b`).
fn recorrer(v: &Value, ruta: &str, hojas: &mut Vec<String>) {
    if let Some(formas) = v.get("anyOf").and_then(Value::as_array) {
        hojas.push(ruta.to_owned());
        for f in formas {
            if f.get("type") == Some(&Value::from("object")) {
                assert_eq!(f["additionalProperties"], Value::Bool(false), "{ruta}");
            }
        }
        return;
    }
    match v.get("type").and_then(Value::as_str) {
        // Mapa abierto (`tarifas`): sus valores si son un objeto cerrado.
        Some("object") if v["additionalProperties"].is_object() => {
            recorrer(&v["additionalProperties"], &format!("{ruta}.*"), hojas);
        }
        Some("object") => {
            assert_eq!(
                v["additionalProperties"],
                Value::Bool(false),
                "{ruta} abierto"
            );
            let props = v["properties"].as_object().unwrap();
            for (k, x) in props {
                let r = if ruta.is_empty() {
                    k.clone()
                } else {
                    format!("{ruta}.{k}")
                };
                recorrer(x, &r, hojas);
            }
            if let Some(req) = v.get("required").and_then(Value::as_array) {
                for r in req {
                    assert!(
                        props.contains_key(r.as_str().unwrap()),
                        "{ruta}: requerida sin propiedad"
                    );
                }
            }
        }
        Some("array") if v["items"].get("type") == Some(&Value::from("object")) => {
            recorrer(&v["items"], &format!("{ruta}[]"), hojas);
        }
        _ => hojas.push(ruta.to_owned()),
    }
}

#[test]
fn esquema_cerrado_y_con_las_claves_de_la_tabla() {
    let e = esquema();
    assert_eq!(e["$schema"], "https://json-schema.org/draft/2020-12/schema");
    assert_eq!(e["required"], serde_json::json!(["formato"]));
    let claves: Vec<&String> = e["properties"].as_object().unwrap().keys().collect();
    assert!(
        claves.len() <= config::TOPE_CLAVES,
        "{} claves",
        claves.len()
    );
    for k in &claves {
        let d = e["properties"][k.as_str()]["description"].as_str().unwrap();
        assert!(d.contains("[F1-"), "{k} sin ADR de origen: {d}");
    }
    let mut hojas = Vec::new();
    recorrer(&e, "", &mut hojas);
    // El suelo de F1-10 esta en el esquema: riesgo alto no baja de 4 roles.
    assert_eq!(
        e["properties"]["politica_carriles"]["properties"]["riesgo-alto"]["properties"]["roles_diseno"]
            ["minimum"],
        4
    );
    assert_eq!(e["properties"]["tope_rondas"]["default"], 2);
}

#[test]
fn tabla_de_f1_11_igual_que_el_esquema() {
    let adr = std::fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../docs/adr/F1-11-extensiones-declaradas.md"),
    )
    .unwrap();
    let inicio = adr.find("<!-- esquema:inicio -->").unwrap();
    let fin = adr.find("<!-- esquema:fin -->").unwrap();
    let mut del_adr = BTreeSet::new();
    for l in adr[inicio..fin].lines() {
        let l = l.trim();
        if let Some(resto) = l.strip_prefix("| `")
            && let Some((clave, _)) = resto.split_once('`')
        {
            del_adr.insert(clave.replace("<p>", "*"));
        }
    }
    // Las filas de contenedor (mapa y lista) no son hojas.
    del_adr.remove("verificacion");
    del_adr.remove("derivados");
    let mut hojas = Vec::new();
    recorrer(&esquema(), "", &mut hojas);
    let mut del_esquema = BTreeSet::new();
    for h in hojas {
        if !["verificacion", "derivados", "confianza_incluye"]
            .iter()
            .any(|p| h == *p || h.starts_with(&format!("{p}.")) || h.starts_with(&format!("{p}[")))
        {
            continue;
        }
        let mut partes: Vec<&str> = h.split('.').collect();
        if partes.len() == 4 && partes[1] == "perfiles" {
            partes[2] = "*";
        }
        del_esquema.insert(partes.join("."));
    }
    assert_eq!(del_esquema, del_adr);
}

#[test]
fn config_minima_da_los_valores_por_defecto() {
    let c = config::leer(CABECERA).unwrap();
    assert_eq!(c, Config::suelo());
    assert_eq!(c.modo_flujo, ModoFlujo::Manual);
    // TASK-209a: sin la clave, con puertas (nunca sin puertas por omision);
    // `local` sin `revisor_id` (o con 0) vale.
    assert_eq!(c.modo_revision, config::ModoRevision::Ci);
    for texto in [
        "modo_revision: local\n",
        "modo_revision: local\nplataforma: {proveedor: 'github', api: 'https://api.github.com', revisor_id: 0}\n",
    ] {
        let c = config::leer(&format!("{CABECERA}{texto}")).unwrap();
        assert_eq!(c.modo_revision, config::ModoRevision::Local, "{texto}");
    }
    assert_eq!(c.tope_rondas, 2);
    assert_eq!(c.seleccion.modelos_permitidos, ["haiku", "sonnet", "opus"]);
    assert!(c.politica_carriles.is_empty() && c.rutas_carril.is_empty());
    assert!(c.verificacion.is_none() && c.plataforma.is_none() && c.lote.is_none());
    // Los valores por defecto anidados salen de la tabla.
    let c = config::leer(&format!(
        "{CABECERA}derivados:\n  - comando: 'x'\n    tipo: 'comprueba'\npolitica_carriles:\n  fix: {{lote: false}}\n"
    ))
    .unwrap();
    assert_eq!(c.derivados[0].timeout, 60);
    assert_eq!(c.derivados[0].fases, config::FASES);
    assert!(c.derivados[0].escribe.is_empty());
    let fix = &c.politica_carriles[&Carril::Fix];
    assert_eq!((fix.lote, fix.paradas_extra.len()), (Some(false), 0));
}

#[test]
fn configs_hostiles_rechazadas_con_la_ruta() {
    use Motivo::{ConfigInvalida as Inv, Formato, Yaml};
    let runner = "runner: {github: windows}";
    let casos: Vec<(String, Motivo, &str, &str)> = vec![
        ("politica_carriles: {riesgo-alto: {aprobaciones: 1}}".into(), Inv, "politica_carriles.riesgo-alto.aprobaciones", "clave no admitida"),
        ("politica_carriles: {fix: {paradas_quitar: [merge-pr]}}".into(), Inv, "politica_carriles.fix.paradas_quitar", "clave no admitida"),
        ("politica_carriles: {release: {}}".into(), Inv, "politica_carriles.release", "clave no admitida"),
        ("politica_carriles: {funcionalidad: {plan_aprobado: false}}".into(), Inv, "politica_carriles.funcionalidad.plan_aprobado", "solo admite true"),
        ("politica_carriles: {riesgo-alto: {lote: true}}".into(), Inv, "politica_carriles.riesgo-alto.lote", "solo admite false"),
        ("politica_carriles: {fix: {perfil: rapida}}".into(), Inv, "politica_carriles.fix.perfil", "no admitido"),
        ("politica_carriles: {riesgo-alto: {roles_diseno: 2}}".into(), Inv, "politica_carriles.riesgo-alto.roles_diseno", "de 4 a 5"),
        ("politica_carriles: {funcionalidad: {paradas_extra: [[start]]}}".into(), Inv, "politica_carriles.funcionalidad.paradas_extra[0]", "texto"),
        ("rutas_carril: {errata: ['docs/**']}".into(), Inv, "rutas_carril.errata", "clave no admitida"),
        ("rutas_carril: {riesgo-alto: ['!docs/**']}".into(), Inv, "rutas_carril.riesgo-alto[0]", "negaciones"),
        ("rutas_carril: {fix: ['src/../x']}".into(), Inv, "rutas_carril.fix[0]", ".."),
        ("rutas_carril: {fix: []}".into(), Inv, "rutas_carril.fix", "al menos 1"),
        ("rutas_metodo: ['plugin/../x']".into(), Inv, "rutas_metodo[0]", ".."),
        ("rutas_metodo: ['!plugin/skills/**']".into(), Inv, "rutas_metodo[0]", "negaciones"),
        ("rutas_metodo: {fix: ['x']}".into(), Inv, "rutas_metodo", "lista"),
        (format!("verificacion:\n  comando: \"scripts\\verificar.bat\"\n  shell: 'cmd'\n  perfiles:\n    completa: {{timeout: 60, {runner}}}"), Inv, "verificacion.comando", "comillas simples"),
        ("verificacion:\n  comando: 'x'\n  shell: 'cmd'\n  perfiles:\n    completa: {timeout: 60}".into(), Inv, "verificacion.perfiles.completa.runner", "obligatoria"),
        (format!("verificacion:\n  comando: 'x'\n  shell: 'cmd'\n  perfiles:\n    completa: {{timeout: 60, {runner}}}\n    rapida: {{timeout: 60, {runner}}}"), Inv, "verificacion.perfiles.rapida.runner", "clave no admitida"),
        ("verificacion:\n  comando: 'x'\n  shell: 'zsh'\n  perfiles:\n    completa: {timeout: 60, runner: [windows]}".into(), Inv, "verificacion.shell", "no admitido"),
        ("estados: [x]".into(), Inv, "estados", "clave no admitida"),
        ("comando_verificacion: 'cargo test'".into(), Inv, "comando_verificacion", "tc2 actualizar"),
        ("derivados:\n  - comando: 'x'\n    tipo: 'genera'".into(), Inv, "derivados[0].escribe", "obligatoria"),
        ("derivados:\n  - comando: 'x'\n    tipo: 'genera'\n    escribe: ['tareas/ROADMAP.md']".into(), Inv, "derivados[0].escribe[0]", "reservada"),
        ("derivados:\n  - comando: 'x'\n    tipo: 'comprueba'\n    fases: ['merge']".into(), Inv, "derivados[0].fases[0]", "no admitido"),
        ("confianza_incluye: ['**']".into(), Inv, "confianza_incluye[0]", "todo el arbol"),
        ("plataforma: {proveedor: 'gitlab', api: 'http://git.empresa.com'}".into(), Inv, "plataforma.api", "https"),
        ("seleccion: {modelos_permitidos: [gpt]}".into(), Inv, "seleccion.modelos_permitidos[0]", "no admitido"),
        ("seleccion: {dominios_extra: {datos: {}}}".into(), Inv, "seleccion.dominios_extra.datos", "clave no admitida"),
        ("recursos:\n  - {id: 'a', tipo: 'skill'}\n  - {id: 'a', tipo: 'agente'}".into(), Inv, "recursos[1].id", "repetido"),
        ("modo_flujo: 'rapido'".into(), Inv, "modo_flujo", "no admitido"),
        ("modo_revision: 'sin-puertas'".into(), Inv, "modo_revision", "no admitido"),
        ("modo_revision: 'local'\nplataforma: {proveedor: 'github', api: 'https://api.github.com', revisor_id: 99001}".into(), Inv, "modo_revision", "revisor_id"),
        ("derivados:\n  - comando: 'x'\n    tipo: 'comprueba'\n    escribe: ['tareas/x.md']".into(), Inv, "derivados[0].escribe", "prohibida"),
        ("derivados:\n  - comando: 'x'\n    tipo: 'genera'\n    escribe: ['tareas/ROADMAP.md.']".into(), Inv, "derivados[0].escribe[0]", "punto"),
        ("derivados:\n  - comando: 'x'\n    tipo: 'genera'\n    escribe: ['tareas/TASK-001 /x']".into(), Inv, "derivados[0].escribe[0]", "espacio"),
        ("derivados:\n  - comando: 'x'\n    tipo: 'genera'\n    escribe: ['tareas/ROADMA~1.MD']".into(), Inv, "derivados[0].escribe[0]", "~"),
        ("derivados:\n  - comando: 'x'\n    tipo: 'comprueba'\n    fases: ['new', 'new']".into(), Inv, "derivados[0].fases", "repetido"),
        ("derivados:\n  - comando: |\n      uno\n      dos\n    tipo: 'comprueba'".into(), Inv, "derivados[0].comando", "saltos de linea"),
        ("confianza_incluye: ['**/']".into(), Inv, "confianza_incluye[0]", "todo el arbol"),
        ("confianza_incluye: ['./**/*.*']".into(), Inv, "confianza_incluye[0]", "todo el arbol"),
        ("verificacion:\n  comando: 'x'\n  shell: 'sh'\n  perfiles:\n    completa: {timeout: 60, runner: [windows, self-hosted]}".into(), Inv, "verificacion.perfiles.completa.runner", "ninguna forma"),
        (format!("verificacion:\n  comando: 'x'\n  shell: 'sh'\n  perfiles:\n    completa: {{timeout: 60, {runner}}}\n  programada: {{comando: 'x', cron: '99 99 99 99 99', {runner}}}"), Inv, "verificacion.programada.cron", "5 campos"),
        (format!("verificacion:\n  comando: 'x'\n  shell: 'sh'\n  perfiles:\n    completa: {{timeout: 60, {runner}}}\n  programada: {{comando: 'x', cron: '0 3 * * 1 0', {runner}}}"), Inv, "verificacion.programada.cron", "5 campos"),
        ("tope_rondas: 0".into(), Inv, "tope_rondas", "de 1 a 10"),
        ("tope_rondas: '2'".into(), Inv, "tope_rondas", "de 1 a 10"),
        ("lote: {presupuesto_tokens: 0}".into(), Inv, "lote.presupuesto_tokens", "1 o mas"),
        ("tarifas: {m: {entrada: 1.5, salida: 1}}".into(), Inv, "tarifas.m.entrada", "de 0 a"),
        ("tarifas: {m: {entrada: -1, salida: 1}}".into(), Inv, "tarifas.m.entrada", "de 0 a"),
        ("tarifas: {m: {entrada: 1}}".into(), Inv, "tarifas.m.salida", "obligatoria"),
        ("tarifas: {m: {entrada: 1, salida: 1, lecturas: 2}}".into(), Inv, "tarifas.m.lecturas", "clave no admitida"),
        ("tarifas: {' m': {entrada: 1, salida: 1}}".into(), Inv, "tarifas. m", "espacios"),
        ("tarifas: [1]".into(), Inv, "tarifas", "mapa"),
        ("politica_carriles:\n  fix:\n    lote: false\n    lote: false".into(), Yaml, "", "YAML"),
        ("a: &x 1\nb: *x".into(), Yaml, "", "YAML"),
    ];
    for (cuerpo, motivo, ruta, fragmento) in &casos {
        let e = config::leer(&format!("{CABECERA}{cuerpo}\n")).expect_err(cuerpo);
        assert_eq!(e.motivo, *motivo, "{cuerpo}: {e:?}");
        let x = e.errores.iter().find(|x| x.ruta == *ruta);
        assert!(
            x.is_some_and(|x| x.mensaje.texto(Idioma::Es).contains(fragmento)),
            "{cuerpo}: se esperaba «{fragmento}» en {ruta}: {:?}",
            e.errores
        );
    }
    for (texto, ruta) in [
        ("formato: 2\n", ""),
        ("\u{feff}---\nformato: 2\n", ""),
        ("---\ntope_rondas: 2\n", "formato"),
        ("---\nformato: 1\n", "formato"),
        ("---\n", "formato"),
    ] {
        let e = config::leer(texto).expect_err(texto);
        assert_eq!(
            (e.motivo, e.errores[0].ruta.as_str()),
            (Formato, ruta),
            "{texto:?}"
        );
    }
    let e = config::leer("---\nformato: 3\n").unwrap_err();
    assert_eq!(e.motivo, Motivo::FormatoNuevo);
    assert!(
        e.informe()
            .diagnostico_en(Idioma::Es)
            .unwrap_or_default()
            .contains("actualiza tc2")
    );
    // El arreglo de la 0.16 sale por la ruta, no por el texto del valor.
    let i = config::leer(&format!("{CABECERA}modo_flujo: 'tc2 actualizar'\n"))
        .unwrap_err()
        .informe();
    assert!(
        !i.diagnostico_en(Idioma::Es)
            .unwrap_or_default()
            .contains("quedan claves de la 0.16")
    );
    // Dos errores: salen los dos, no solo el primero.
    let e = config::leer(&format!("{CABECERA}estados: 1\ntope_rondas: 0\n")).unwrap_err();
    let rutas: Vec<&str> = e.errores.iter().map(|x| x.ruta.as_str()).collect();
    assert_eq!(rutas, ["estados", "tope_rondas"]);
}

/// TASK-242 (C1): `tarifas` es un mapa abierto por id de modelo con enteros
/// en µUS$ por millon; sin la clave, vacio; el esquema publicado la lleva
/// con su ADR y el tope de claves es 16.
#[test]
fn tarifas_por_modelo_en_enteros() {
    use tc2::config::Tarifa;

    let c = config::leer(&format!(
        "{CABECERA}tarifas:\n  claude-x-1: {{entrada: 3000000, salida: 15000000, cache_lectura: 300000}}\n  otro: {{entrada: 0, salida: 0, combinada: 9}}\n"
    ))
    .unwrap();
    assert_eq!(
        c.tarifas["claude-x-1"],
        Tarifa {
            entrada: 3_000_000,
            salida: 15_000_000,
            cache_lectura: Some(300_000),
            cache_escritura: None,
            combinada: None,
        }
    );
    assert_eq!(c.tarifas["otro"].combinada, Some(9));
    assert!(config::leer(CABECERA).unwrap().tarifas.is_empty());

    let e = esquema();
    assert_eq!(config::TOPE_CLAVES, 16);
    let t = &e["properties"]["tarifas"];
    assert!(
        t["description"]
            .as_str()
            .unwrap()
            .contains("[F1-11 adenda de TASK-242")
    );
    assert_eq!(t["default"], serde_json::json!({}));
    let tarifa = &t["additionalProperties"];
    assert_eq!(tarifa["required"], serde_json::json!(["entrada", "salida"]));
    assert_eq!(tarifa["additionalProperties"], Value::Bool(false));
    assert_eq!(tarifa["properties"]["entrada"]["type"], "integer");
    assert_eq!(
        tarifa["properties"]["entrada"]["maximum"],
        config::TOPE_TARIFA
    );
    // Pasarse del tope tambien se rechaza.
    let e = config::leer(&format!(
        "{CABECERA}tarifas: {{m: {{entrada: {}, salida: 1}}}}\n",
        config::TOPE_TARIFA + 1
    ))
    .unwrap_err();
    assert_eq!(e.errores[0].ruta, "tarifas.m.entrada");
}

#[test]
fn traduccion_de_toolsaweb_de_f1_11_es_valida() {
    let yaml = r"verificacion:
  comando: 'scripts\verificar.bat'
  shell: 'cmd'
  perfiles:
    rapida:   {timeout: 180}
    impacto:  {timeout: 1800}
    completa: {timeout: 4800, runner: [self-hosted, windows, toolsaweb]}
    pesada:   {timeout: 4800, runner: [self-hosted, windows, toolsaweb]}
  huella_arbol: ['Cargo.lock', 'web/package-lock.json']
  huella_local: 'python -I scripts/huella-local.py'
derivados:
  - comando: 'python -I scripts/grafo-tareas.py --escribir'
    tipo: 'genera'
    escribe: ['tareas/hitos.md']
  - comando: 'python -I scripts/grafo-tareas.py --comprobar'
    tipo: 'comprueba'
confianza_incluye: ['scripts/cache-verificacion.py', 'scripts/memo_ficheros.py']
modo_flujo: 'automatico'
";
    let c = config::leer(&format!("{CABECERA}{yaml}")).unwrap();
    let v = c.verificacion.unwrap();
    assert_eq!(v.comando, r"scripts\verificar.bat");
    assert_eq!(v.perfiles.completa.timeout, 4800);
    assert_eq!(
        v.perfiles.pesada.unwrap().runner,
        Some(Runner::Etiquetas(vec![
            "self-hosted".into(),
            "windows".into(),
            "toolsaweb".into()
        ]))
    );
    assert_eq!(v.perfiles.rapida.unwrap().runner, None);
    assert_eq!(c.derivados[0].tipo, TipoDerivado::Genera);
    assert_eq!(c.derivados[0].escribe, ["tareas/hitos.md"]);
    // Las rutas de escribe se guardan normalizadas.
    let n = config::leer(&format!(
        "{CABECERA}derivados:\n  - comando: 'x'\n    tipo: 'genera'\n    escribe: ['./tareas//a/../hitos.md']\n"
    ))
    .unwrap();
    assert_eq!(n.derivados[0].escribe, ["tareas/hitos.md"]);
    // Falsos positivos que no se rechazan: ~ sin cifra y globs solo de la raiz.
    let n = config::leer(&format!(
        "{CABECERA}derivados:
  - comando: 'x'
    tipo: 'genera'
    escribe: ['tareas/notas~v2.md']
confianza_incluye: ['*.*', '.*']
"
    ))
    .unwrap();
    assert_eq!(n.confianza_incluye, ["*.*", ".*"]);
    // Un cron valido con rangos, listas y pasos.
    let prog =
        "programada: {comando: 'x', cron: '*/15 0-6,22 1 1-12/2 0-7', runner: {github: linux}}";
    assert!(config::leer(&format!(
        "{CABECERA}verificacion:\n  comando: 'x'\n  shell: 'sh'\n  perfiles:\n    completa: {{timeout: 60, runner: {{github: linux}}}}\n  {prog}\n"
    ))
    .is_ok());
    assert_eq!(c.confianza_incluye.len(), 2);
    assert_eq!(c.modo_flujo, ModoFlujo::Automatico);
}

#[test]
fn de_base_lee_origin_develop_y_no_el_worktree() {
    let fx = Fixture::nueva("config-base");
    let (_bare, clon) = fx.remoto_y_clon();
    fx.subir_a_develop(
        &clon,
        &[(
            ".taskcode/config.yml",
            &format!("{CABECERA}tope_rondas: 3\n"),
        )],
        "config",
    );
    // Un commit local sin subir y un cambio sin commitear, los dos invalidos:
    // ninguno cuenta.
    escribir(
        &clon,
        ".taskcode/config.yml",
        &format!("{CABECERA}estados: 1\n"),
    );
    fx.crudo(&clon, &["commit", "-q", "-am", "local"]);
    escribir(&clon, ".taskcode/config.yml", "modo_flujo: manual\n");
    let c = config::de_base(&fx.git(), &clon).unwrap();
    assert_eq!(c.tope_rondas, 3);
    // Desde una subcarpeta del clon, la misma (TASK-034, ronda 1): la ruta
    // es desde la raiz del repo, no desde donde se lanza.
    let sub = clon.join("docs").join("dentro");
    std::fs::create_dir_all(&sub).unwrap();
    let c = config::de_base(&fx.git(), &sub).unwrap();
    assert_eq!(c.tope_rondas, 3);
}

/// 4D-20: la politica que nunca falla da, sin base, el suelo y el aviso
/// detras de los que ya habia.
#[test]
fn de_base_o_suelo_con_aviso_sin_base_da_el_suelo_y_el_aviso() {
    let fx = Fixture::nueva("config-con-aviso");
    fx.crudo(&fx.raiz, &["init", "-q", "-b", "develop", "solo"]);
    let mut avisos = vec!["previo".to_owned()];
    let c = config::de_base_o_suelo_con_aviso(&fx.git(), &fx.raiz.join("solo"), &mut avisos);
    assert_eq!(c, Config::suelo());
    assert_eq!(avisos, ["previo", "config-de-base-no-leida"]);
}

/// A8-10 (4D-108, venia de `ciclo`): la politica comun de `plan` y de
/// `liberar`: sin configuracion en la base, el suelo; con una que no vale, su
/// rechazo a nombre de la orden que la pidio.
#[test]
fn de_base_o_suelo_a_nombre_de_la_orden() {
    let fx = Fixture::nueva("config-suelo");
    let (_bare, clon) = fx.remoto_y_clon();
    assert_eq!(
        config::de_base_o_suelo(&fx.git(), &clon, "plan").map_err(|i| i.linea()),
        Ok(Config::suelo())
    );
    fx.subir_a_develop(
        &clon,
        &[(
            config::RUTA,
            "---
formato: 9
",
        )],
        "config",
    );
    fx.crudo(&clon, &["fetch", "-q", "origin"]);
    let i = config::de_base_o_suelo(&fx.git(), &clon, "plan").unwrap_err();
    assert_eq!(i.comando, "plan", "{}", i.linea());
    assert_eq!(
        i.resultado,
        tc2::contrato::Resultado::Rechazada,
        "{}",
        i.linea()
    );
}

#[test]
fn sin_config_o_de_la_016_rechazada_con_el_contrato() {
    let fx = Fixture::nueva("config-contrato");
    let (_bare, clon) = fx.remoto_y_clon();
    let i = config::de_base(&fx.git(), &clon).unwrap_err();
    comun::contrato(&i);
    let s = i.salida(false);
    assert_eq!(
        (s.codigo, s.stdout.as_str()),
        (
            3,
            "config rechazada motivo=sin-config errores=1
"
        )
    );
    assert!(s.stderr.contains("tc2 init"), "{}", s.stderr);

    // La configuracion de la 0.16 (sin `---` ni `formato`).
    fx.subir_a_develop(
        &clon,
        &[(
            ".taskcode/config.yml",
            "modo_flujo: automatico\ncomando_verificacion: \"cargo test\"\n",
        )],
        "config 0.16",
    );
    fx.crudo(&clon, &["fetch", "-q", "origin"]);
    let s = config::de_base(&fx.git(), &clon).unwrap_err().salida(false);
    assert_eq!(
        (s.codigo, s.stdout.as_str()),
        (
            3,
            "config rechazada motivo=formato errores=1
"
        )
    );
    assert!(s.stderr.contains("tc2 actualizar"), "{}", s.stderr);

    // Esquema: todas las rutas en la linea y el arreglo en stderr.
    let i = config::leer(&format!(
        "{CABECERA}comando_verificacion: 'x'\ntope_rondas: 11\n"
    ))
    .unwrap_err()
    .informe();
    comun::contrato(&i);
    assert_eq!(
        i.linea(),
        "config rechazada motivo=config-invalida errores=2 claves=comando_verificacion,tope_rondas"
    );
    let s = i.salida(true);
    assert!(s.stdout.contains("\"codigo\":3"), "{}", s.stdout);
    assert!(s.stdout.contains("tc2 actualizar"), "{}", s.stdout);

    // Sin origin/develop: rechazada, no un panico.
    let fx2 = Fixture::nueva("config-sin-base");
    fx2.crudo(&fx2.raiz, &["init", "-q", "-b", "develop", "solo"]);
    let solo = fx2.raiz.join("solo");
    let s = config::de_base(&fx2.git(), &solo)
        .unwrap_err()
        .salida(false);
    assert_eq!(
        (s.codigo, s.stdout.as_str()),
        (
            3,
            "config rechazada motivo=sin-base
"
        )
    );
}
