//! Mensajes de `tc2 panel` (F11-2 y F11-4a).

crate::i18n::textos! {
    USO_PANEL {
        es: "uso: panel [--json] [--puerto N] [--sin-navegador] [--trabajo]",
        en: "usage: panel [--json] [--puerto N] [--sin-navegador] [--trabajo]",
    }
    QUE_PANEL {
        es: "Sin --json arranca el panel local en 127.0.0.1 (pagina con tres familias de pestanas: Informacion y Trabajo, de solo lectura, y Accion, que solo existe con --trabajo; --puerto fija el puerto y --sin-navegador no lo abre; --trabajo admite ademas el lote de approve por POST con Origin propio, sin escribir panel.json); con --json da en JSON los datos del panel (tareas con estado, hito, persona, dependencias, tokens por fase y fechas). Sin --trabajo, de solo lectura.",
        en: "Without --json it starts the local panel on 127.0.0.1 (a page with three tab families: Information and Work, read-only, and Action, which only exists with --trabajo; --puerto sets the port and --sin-navegador does not open the browser; --trabajo also accepts the approve batch by POST with its own Origin, without writing panel.json); with --json it gives the panel data as JSON (tasks with state, milestone, person, dependencies, tokens per phase and dates). Without --trabajo, read-only.",
    }
    URL_PANEL {
        es: "panel en {url} (Ctrl+C para salir)",
        en: "panel at {url} (Ctrl+C to quit)",
    }
    REUSADO {
        es: "panel ya en marcha en {url}",
        en: "panel already running at {url}",
    }
    NAVEGADOR_FALLO {
        es: "no se pudo abrir el navegador ({error}): abre {url}",
        en: "could not open the browser ({error}): open {url}",
    }
    PUERTO_NO_DISPONIBLE {
        es: "no se pudo abrir el puerto {puerto} en 127.0.0.1: {error}",
        en: "could not open port {puerto} on 127.0.0.1: {error}",
    }
    SIN_AZAR {
        es: "el sistema no da numeros aleatorios para el token: el panel no arranca",
        en: "the system gives no random numbers for the token: the panel does not start",
    }
    VIVO_NO_ESCRITO {
        es: "no se pudo escribir panel.json ({error}): este panel no se podra reutilizar",
        en: "could not write panel.json ({error}): this panel cannot be reused",
    }
}
