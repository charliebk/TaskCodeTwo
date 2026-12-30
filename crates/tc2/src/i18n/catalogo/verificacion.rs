//! Mensajes de `tc2 confiar` y `tc2 verificar` (F5-6) y de la confianza
//! local (F1-8 decision 5).

crate::i18n::textos! {
    USO_CONFIAR {
        es: "uso: confiar [--json] <clave> [--confirmar so]",
        en: "usage: confiar [--json] <key> [--confirmar so]",
    }
    QUE_CONFIAR {
        es: "Confia en una orden de la configuracion del repo para que tc2 pueda ejecutarla; exige a la persona, por terminal (TC2_TOKEN_PERSONA) o con --confirmar so (firma de la huella completa del cierre con objeto=<clave> y, tras el gesto, la huella otra vez: si cambio, rechazada motivo=version-cambiada sin guardar); sin personas.yml en la base no se confirma. Un agente sale rechazada motivo=identidad rol=persona, codigo 3.",
        en: "Trusts a command from the repo configuration so tc2 can run it; it requires the person, by terminal (TC2_TOKEN_PERSONA) or with --confirmar so (signature of the full fingerprint of the closure with objeto=<key> and, after the gesture, the fingerprint again: if it changed, rechazada motivo=version-cambiada without saving); without personas.yml in the base nothing is confirmed. An agent gets rechazada motivo=identidad rol=persona, exit code 3.",
    }
    CLAVES_CONFIABLES {
        es: "{uso} (se pueden confiar: {claves})",
        en: "{uso} (keys that can be trusted: {claves})",
    }
    CLAVE_DESCONOCIDA {
        es: "tc2 no sabe confiar la clave «{clave}»: las que se pueden confiar son {claves}",
        en: "tc2 cannot trust the key «{clave}»: the keys that can be trusted are {claves}",
    }
    SIN_ORDEN {
        es: "{ruta} no declara {clave}: declarala antes de confiar en ella",
        en: "{ruta} does not declare {clave}: declare it before trusting it",
    }
    CONFIAR_SIN_PERSONA {
        es: "confiar solo lo lanza una persona de la lista, por terminal con TC2_TOKEN_PERSONA o con --confirmar so; sin personas.yml en la base no se confirma: el agente no confia en una orden (RR-04)",
        en: "confiar is only run by a person on the list, by terminal with TC2_TOKEN_PERSONA or with --confirmar so; without personas.yml in the base nothing is confirmed: the agent does not trust a command (RR-04)",
    }
    CONFIANZA_CAMBIADA {
        es: "lo que ejecuta {objeto} cambio durante la confirmacion: se confirmo la huella {confirmada} y ahora es {actual}; no se ha guardado nada, vuelve a lanzar confiar --confirmar so",
        en: "what {objeto} runs changed during the confirmation: fingerprint {confirmada} was confirmed and it is now {actual}; nothing was saved, run confiar --confirmar so again",
    }
    SIN_ALMACEN {
        es: "no se sabe donde guardar la confianza: define LOCALAPPDATA (Windows) o XDG_CACHE_HOME o HOME (resto)",
        en: "no place to store the trust: set LOCALAPPDATA (Windows) or XDG_CACHE_HOME or HOME (others)",
    }
    ALMACEN_NO_ESCRITO {
        es: "no se pudo escribir la confianza en {ruta}: {error}",
        en: "could not write the trust to {ruta}: {error}",
    }
    CIERRE_NO_LEIDO {
        es: "no se pudo leer un fichero de lo que ejecuta la orden: {error}",
        en: "could not read a file of what the command runs: {error}",
    }
    CIERRE_VACIO {
        es: "lo confiado no cubriria lo que ejecuta la orden de {clave}: no nombra por ruta ningun fichero versionado que se ejecute (solo datos como .md o .json, o nada) (p. ej. cargo xtask, python -m x, npm test) o confianza_incluye no casa con ningun fichero, y un cambio de ese codigo seguiria confiado. Declara en confianza_incluye de {ruta} los ficheros que ejecuta (p. ej. «xtask/**» y «Cargo.lock») y vuelve a confiar",
        en: "what is trusted would not cover what the {clave} command runs: it names no tracked runnable file by path (only data such as .md or .json, or nothing) (e.g. cargo xtask, python -m x, npm test) or confianza_incluye matches no file, and a change to that code would stay trusted. List in confianza_incluye of {ruta} the files it runs (e.g. «xtask/**» and «Cargo.lock») and trust it again",
    }
    GLOB_INVALIDO {
        es: "el glob «{glob}» de confianza_incluye no es valido ({error}) y no se confia ni se ejecuta nada: corrigelo en {ruta}",
        en: "the glob «{glob}» in confianza_incluye is not valid ({error}) and nothing is trusted or run: fix it in {ruta}",
    }
    GLOBS_SIN_FICHEROS {
        es: "aviso: estos globs de confianza_incluye no casan con ningun fichero versionado y no suman nada a la confianza: {globs}; revisalos en {ruta}",
        en: "warning: these confianza_incluye globs match no tracked file and add nothing to the trust: {globs}; check them in {ruta}",
    }
    USO_VERIFICAR {
        es: "uso: verificar [--json] --perfil <rapida|impacto|completa|pesada> [--hook]",
        en: "usage: verificar [--json] --perfil <rapida|impacto|completa|pesada> [--hook]",
    }
    QUE_VERIFICAR {
        es: "Lanza la verificacion del proyecto con el perfil indicado.",
        en: "Runs the project verification with the given profile.",
    }
    SIN_VERIFICACION {
        es: "{ruta} no declara verificacion: declara verificacion.comando, verificacion.shell y sus perfiles",
        en: "{ruta} does not declare verificacion: declare verificacion.comando, verificacion.shell and its profiles",
    }
    SIN_PERFIL {
        es: "{ruta} no declara el perfil {perfil}: anadelo en verificacion.perfiles con su timeout",
        en: "{ruta} does not declare the profile {perfil}: add it under verificacion.perfiles with its timeout",
    }
    NUNCA_CONFIADA {
        es: "la orden de {clave} no esta confiada en este repo y no se ejecuta: solo la persona puede confiar; que revise la orden y los scripts que lanza y, si se fia, que lance `tc2 confiar {clave}` en su terminal (un agente no puede)",
        en: "the command of {clave} is not trusted in this repo and is not run: only the person can trust it; they must review the command and the scripts it launches and, if they trust them, run `tc2 confiar {clave}` in their terminal (an agent cannot)",
    }
    CAMBIADA {
        es: "la orden de {clave} o un script que ejecuta cambio desde que se confio en ella y no se ejecuta: solo la persona puede volver a confiar; que revise el cambio y, si se fia, que lance `tc2 confiar {clave}` en su terminal (un agente no puede)",
        en: "the command of {clave} or a script it runs changed since it was trusted and is not run: only the person can trust it again; they must review the change and, if they trust it, run `tc2 confiar {clave}` in their terminal (an agent cannot)",
    }
    NO_SE_LANZA {
        es: "no se pudo lanzar la shell {shell}: {error}; comprueba que esta en el PATH o cambia verificacion.shell",
        en: "could not launch the shell {shell}: {error}; check that it is on the PATH or change verificacion.shell",
    }
    ROJO {
        es: "la verificacion {perfil} salio en rojo (codigo {codigo}): mira su salida y corrige lo que falle",
        en: "the {perfil} verification is red (exit code {codigo}): read its output and fix what fails",
    }
    TIMEOUT {
        es: "la verificacion {perfil} agoto su timeout de {timeout} s y cuenta como rojo: acelera la suite o sube verificacion.perfiles.{perfil}.timeout",
        en: "the {perfil} verification ran out of its {timeout} s timeout and counts as red: speed up the suite or raise verificacion.perfiles.{perfil}.timeout",
    }
    HOOK_NO_SE_EJECUTA {
        es: "tc2 verificar --hook: no se ejecuta la verificacion {perfil}: {motivo}",
        en: "tc2 verificar --hook: the {perfil} verification is not run: {motivo}",
    }
    HOOK_CAMBIADA {
        es: "tc2 verificar --hook: la verificacion {perfil} NO se ha ejecutado y el commit no se bloquea: {motivo}. Pidele a la persona que lo revise; hasta que confie, no se verifica nada",
        en: "tc2 verificar --hook: the {perfil} verification was NOT run and the commit is not blocked: {motivo}. Ask the person to review it; nothing is verified until they trust it",
    }
    HOOK_MAL_ESCRITO {
        es: "tc2 verificar --hook: la entrada del hook esta mal escrita y no se ejecuta nada: {motivo}; corrigela en settings.json (`tc2 verificar --perfil rapida --hook`)",
        en: "tc2 verificar --hook: the hook entry is malformed and nothing is run: {motivo}; fix it in settings.json (`tc2 verificar --perfil rapida --hook`)",
    }
    HOOK_ROJO {
        es: "tc2 verificar --hook: {motivo}. Ultimas lineas de su salida:",
        en: "tc2 verificar --hook: {motivo}. Last lines of its output:",
    }
}
