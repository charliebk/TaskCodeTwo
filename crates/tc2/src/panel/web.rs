//! La pagina estatica del panel, embebida en el ejecutable (TASK-240): una
//! tabla fija de ruta, bytes y tipo MIME. Sin Node ni red al ejecutar; la
//! TASK-241 sustituye los ficheros por el `dist` de Vue.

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
/// servidor; la tabla es cerrada: lo que no esta aqui da 404.
pub const RECURSOS: &[Recurso] = &[
    ("/", include_bytes!("estatico/index.html"), HTML),
    ("/app.css", include_bytes!("estatico/app.css"), CSS),
    ("/app.js", include_bytes!("estatico/app.js"), JS),
];

/// El recurso de `ruta`, si la tabla lo tiene.
pub fn buscar(ruta: &str) -> Option<&'static Recurso> {
    RECURSOS.iter().find(|(r, _, _)| *r == ruta)
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::*;

    fn texto(ruta: &str) -> String {
        String::from_utf8(buscar(ruta).expect("recurso").1.to_vec()).expect("utf-8")
    }

    /// La tabla es fija: el orden, las rutas relativas a la raiz y un MIME
    /// de un conjunto cerrado.
    #[test]
    fn la_tabla_es_fija_con_rutas_relativas_y_mime_cerrado() {
        let rutas: Vec<&str> = RECURSOS.iter().map(|(r, _, _)| *r).collect();
        assert_eq!(rutas, ["/", "/app.css", "/app.js"]);
        for (ruta, bytes, mime) in RECURSOS {
            assert!(ruta.starts_with('/') && !ruta.contains(".."), "{ruta}");
            assert!(!ruta.contains(':') && !ruta.contains('\\'), "{ruta}");
            assert!(!bytes.is_empty(), "{ruta}");
            assert!([HTML, CSS, JS].contains(mime), "{ruta}: {mime}");
        }
        assert!(buscar("/Cargo.toml").is_none());
    }

    /// Nada externo ni dinamico: la CSP `default-src 'self'` lo bloquearia.
    #[test]
    fn la_pagina_no_llama_a_nada_externo_ni_evalua() {
        for (ruta, _, _) in RECURSOS {
            let t = texto(ruta);
            assert!(!t.contains("http://") && !t.contains("https://"), "{ruta}");
            assert!(
                !t.contains("eval(") && !t.contains("new Function"),
                "{ruta}"
            );
            assert!(!t.contains("<script>"), "{ruta}: script en linea");
        }
    }

    /// Las dos pestanas y el tema claro/oscuro (sistema y selector).
    #[test]
    fn la_pagina_trae_las_pestanas_y_el_tema() {
        let html = texto("/");
        assert!(html.contains("Dashboard") && html.contains("Planificación"));
        assert!(html.contains("selector-tema"));
        let css = texto("/app.css");
        assert!(css.contains("prefers-color-scheme: dark"));
        assert!(css.contains("data-tema=\"oscuro\"") && css.contains("data-tema=\"claro\""));
        let js = texto("/app.js");
        assert!(js.contains("navigator.language") && js.contains("localStorage"));
    }
}
