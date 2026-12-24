//! La app web del panel, embebida en el ejecutable: una tabla fija de ruta,
//! bytes y tipo MIME (TASK-240). Desde la TASK-241 los bytes son el `dist` de
//! la app Vue (`crates/tc2/web/dist`), que solo genera `cargo xtask web`; el
//! servicio es el mismo. Sin Node ni red al ejecutar.

/// `Content-Type` de HTML.
pub const HTML: &str = "text/html; charset=utf-8";
/// `Content-Type` de CSS.
pub const CSS: &str = "text/css; charset=utf-8";
/// `Content-Type` de JavaScript.
pub const JS: &str = "text/javascript; charset=utf-8";
/// `Content-Type` de JSON (la API).
pub const JSON: &str = "application/json";

/// Un recurso embebido: ruta, bytes y MIME.
pub type Recurso = (&'static str, &'static [u8], &'static str);

/// Los recursos servidos, en orden fijo y con rutas relativas a la raiz del
/// servidor; la tabla es cerrada: lo que no esta aqui da 404 (tampoco se sirve
/// `manifiesto.json`, que es solo para el test de reproducibilidad).
pub const RECURSOS: &[Recurso] = &[
    ("/", include_bytes!("../../web/dist/index.html"), HTML),
    ("/app.css", include_bytes!("../../web/dist/app.css"), CSS),
    ("/app.js", include_bytes!("../../web/dist/app.js"), JS),
];

/// El recurso de `ruta`, si la tabla lo tiene.
pub fn buscar(ruta: &str) -> Option<&'static Recurso> {
    RECURSOS.iter().find(|(r, _, _)| *r == ruta)
}

/// La primera carga externa de `texto`, si la hay: un `src=`/`href=`/`url(`/
/// `import`/`fetch` cuyo destino empieza por `http://`, `https://` o `//`.
/// Los literales de texto (p. ej. los espacios de nombres SVG de Vue o su
/// enlace de errores) no se cargan, y la CSP `default-src 'self'` bloquearia
/// cualquier carga real; este control lo hace visible antes de embeber.
pub fn carga_externa(texto: &str) -> Option<String> {
    const INICIOS: [&str; 6] = ["src=", "href=", "url(", "import", "fetch(", "from"];
    const DESTINOS: [&str; 5] = ["http://", "https://", "ws://", "wss://", "//"];
    for inicio in INICIOS {
        for (i, _) in texto.match_indices(inicio) {
            let resto = texto[i + inicio.len()..].trim_start_matches([' ', '(', '"', '\'', '`']);
            if DESTINOS.iter().any(|d| resto.starts_with(d)) {
                return Some(texto[i..].chars().take(60).collect());
            }
        }
    }
    None
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::*;
    use std::path::Path;

    fn texto(ruta: &str) -> String {
        String::from_utf8(buscar(ruta).expect("recurso").1.to_vec()).expect("utf-8")
    }

    fn web() -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("web")
    }

    /// Criterio 2: la tabla es fija (orden, rutas relativas a la raiz, MIME de
    /// un conjunto cerrado) y sus bytes son los de `web/dist`.
    #[test]
    fn la_tabla_es_fija_y_embebe_web_dist() {
        let rutas: Vec<&str> = RECURSOS.iter().map(|(r, _, _)| *r).collect();
        assert_eq!(rutas, ["/", "/app.css", "/app.js"]);
        for (ruta, bytes, mime) in RECURSOS {
            assert!(ruta.starts_with('/') && !ruta.contains(".."), "{ruta}");
            assert!(!ruta.contains(':') && !ruta.contains('\\'), "{ruta}");
            assert!([HTML, CSS, JS].contains(mime), "{ruta}: {mime}");
            let fichero = if *ruta == "/" {
                "index.html"
            } else {
                &ruta[1..]
            };
            let en_disco = std::fs::read(web().join("dist").join(fichero)).expect("dist");
            assert_eq!(*bytes, en_disco.as_slice(), "{ruta}");
        }
        assert!(buscar("/Cargo.toml").is_none());
        assert!(buscar("/manifiesto.json").is_none());
    }

    /// Criterio 2: ningun fichero de `web/dist` queda fuera de la tabla (un
    /// chunk que vite emitiera daria 404) ni la tabla apunta a uno que falte.
    #[test]
    fn el_dist_y_la_tabla_tienen_los_mismos_ficheros() {
        let mut en_dist: Vec<String> = std::fs::read_dir(web().join("dist"))
            .expect("dist")
            .map(|e| {
                e.expect("entrada")
                    .file_name()
                    .to_string_lossy()
                    .into_owned()
            })
            .filter(|n| n != distribucion::manifiesto::FICHERO)
            .collect();
        en_dist.sort();
        let mut en_tabla: Vec<String> = RECURSOS
            .iter()
            .map(|(r, _, _)| if *r == "/" { "index.html" } else { &r[1..] }.to_owned())
            .collect();
        en_tabla.sort();
        assert_eq!(en_dist, en_tabla);
    }

    /// Criterio 1: el indice carga la app, el bundle trae las dos pestanas, el
    /// selector de tema y los textos es/en, y la CSS el tema del sistema y el
    /// forzado claro/oscuro.
    #[test]
    fn la_app_trae_las_pestanas_y_el_tema() {
        let html = texto("/");
        assert!(html.contains("/app.js") && html.contains("/app.css"));
        let js = texto("/app.js");
        // Lo que solo existe si la pestana y su componente estan montados (los
        // textos "Dashboard"/"Planificación" vienen de i18n y no lo prueban).
        for id in ["pestana-dashboard", "pestana-planificacion"] {
            assert!(js.contains(id), "boton {id}");
        }
        for id in ["dashboard", "planificacion"] {
            let con_id = ["\"", "'", "`"]
                .iter()
                .any(|q| js.contains(&format!("id:{q}{id}{q}")));
            assert!(con_id, "componente con id {id}");
        }
        assert!(js.contains("Dashboard") && js.contains("Planificación"));
        assert!(js.contains("Planning") && js.contains("selector-tema"));
        assert!(js.contains("data-tema") && js.contains("localStorage"));
        assert!(js.contains("navigator.language"));
        let css = texto("/app.css");
        assert!(css.contains("prefers-color-scheme:dark"));
        assert!(css.contains("data-tema=oscuro") && css.contains("data-tema=claro"));
    }

    /// Criterio 4: nada del `dist` carga URLs externas ni evalua codigo: la CSP
    /// `default-src 'self'` lo bloquearia.
    #[test]
    fn el_dist_no_carga_nada_externo_ni_evalua() {
        for (ruta, _, _) in RECURSOS {
            let t = texto(ruta);
            assert_eq!(carga_externa(&t), None, "{ruta}");
            assert!(
                !t.contains("eval(") && !t.contains("new Function"),
                "{ruta}"
            );
            assert!(!t.contains("<script>"), "{ruta}: script en linea");
            assert!(!t.contains("sourceMappingURL"), "{ruta}: sourcemap");
        }
    }

    #[test]
    fn carga_externa_distingue_cargas_de_literales() {
        assert!(carga_externa(r#"<script src="https://cdn.x/a.js">"#).is_some());
        assert!(carga_externa("a{background:url(http://x/y.png)}").is_some());
        assert!(carga_externa(r#"import"https://x/m.js""#).is_some());
        assert!(carga_externa(r#"fetch("//otro/api")"#).is_some());
        assert!(carga_externa(r#"import("https://cdn.x/m.js")"#).is_some());
        assert!(carga_externa(r#"new WebSocket(src="wss://x/s")"#).is_some());
        assert!(carga_externa(r#"var n="http://www.w3.org/2000/svg""#).is_none());
        assert!(carga_externa(r#"href="/app.css""#).is_none());
    }

    /// Criterio 3: el manifiesto de `dist/` coincide con lo recalculado de las
    /// fuentes y del dist; falla si cambia `web/src` o el lockfile sin
    /// regenerar con `cargo xtask web`, o si se edita el dist a mano.
    #[test]
    fn el_manifiesto_coincide_con_las_fuentes_y_el_dist() {
        let guardado =
            std::fs::read_to_string(web().join("dist").join(distribucion::manifiesto::FICHERO))
                .expect("dist/manifiesto.json: ejecuta `cargo xtask web`");
        let calculado = distribucion::manifiesto::calcular(&web()).expect("manifiesto");
        let distinta = guardado
            .lines()
            .zip(calculado.lines())
            .find(|(a, b)| a != b)
            .map_or_else(String::new, |(a, b)| {
                format!("guardado: {a}\ncalculado: {b}")
            });
        assert!(
            guardado == calculado,
            "el dist esta desactualizado: ejecuta `cargo xtask web`\n{distinta}"
        );
    }
}
