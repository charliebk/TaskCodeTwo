//! Mensajes de `tc2 desinstalar` (F2-14).

crate::i18n::textos! {
    USO_DESINSTALAR {
        es: "uso: desinstalar (--maquina | --proyecto) [--simular] [--config] [--borrar-tareas <rama>] [--json]; --config y --borrar-tareas solo con --proyecto.",
        en: "usage: desinstalar (--maquina | --proyecto) [--simular] [--config] [--borrar-tareas <branch>] [--json]; --config and --borrar-tareas only with --proyecto.",
    }
    MIGRACION_USO_DESINSTALAR {
        es: "uso: desinstalar (--maquina | --proyecto) [--simular] [--config] [--borrar-tareas <rama>] [--json]; --config y --borrar-tareas solo con --proyecto. Lo de TaskCode (0.16 a 0.2x): desinstalar --taskcode --proyecto --desde <sha> [--simular] [--json]",
        en: "usage: desinstalar (--maquina | --proyecto) [--simular] [--config] [--borrar-tareas <branch>] [--json]; --config and --borrar-tareas only with --proyecto. What TaskCode (0.16 to 0.2x) left: desinstalar --taskcode --proyecto --desde <sha> [--simular] [--json]",
    }
    INFORME_NO_VERDE {
        es: "no se ha tocado nada: el informe sin perdida de la migracion de {desde} no esta en verde ({motivo}). Miralo con tc2 actualizar --informe --desde {desde}, recupera lo que falte y repite",
        en: "nothing was touched: the no-loss report of the migration from {desde} is not green ({motivo}). Check it with tc2 actualizar --informe --desde {desde}, recover what is missing and try again",
    }
    NO_ESTA_EN_EL_LEGADO {
        es: "no se ha tocado nada: {ruta} no tiene copia en el legado de la migracion. Copialo donde quieras conservarlo (o borralo tu) y repite",
        en: "nothing was touched: {ruta} has no copy in the migration's legacy. Copy it wherever you want to keep it (or delete it yourself) and try again",
    }
    CAMBIADO_TRAS_MIGRAR {
        es: "no se ha tocado nada: {ruta} cambio despues de la migracion y lo nuevo no esta en el legado. Copialo donde quieras conservarlo (o borralo tu) y repite",
        en: "nothing was touched: {ruta} changed after the migration and the new content is not in the legacy copy. Copy it wherever you want to keep it (or delete it yourself) and try again",
    }
    QUE_DESINSTALAR {
        es: "Quita tc2 de la maquina o del proyecto; con --simular solo muestra el plan.",
        en: "Removes tc2 from the machine or the project; with --simular it only shows the plan.",
    }
    NOMBRE_NO_COINCIDE {
        es: "--borrar-tareas exige el nombre exacto de la rama de estado, {rama}; se recibio «{nombre}». No se ha tocado nada",
        en: "--borrar-tareas needs the exact name of the state branch, {rama}; got «{nombre}». Nothing was touched",
    }
    HAZ_TU {
        es: "{clase} {ruta}: no lo quita tc2; quitalo tu con: {orden}",
        en: "{clase} {ruta}: tc2 does not remove it; remove it yourself with: {orden}",
    }
    AVISO_HOOK {
        es: "aviso: {ruta} tiene un hook que nombra tc2; desinstalar nunca edita los hooks: quitalo tu si ya no lo quieres",
        en: "warning: {ruta} has a hook that names tc2; desinstalar never edits hooks: remove it yourself if you no longer want it",
    }
    AVISO_ADELANTADA {
        es: "aviso: la rama local {rama} tiene commits que el remoto no tiene; se borra porque lo pediste con su nombre exacto. Para recuperarlos: git branch {rama} {sha}",
        en: "warning: the local branch {rama} has commits the remote does not have; it is deleted because you asked for it by its exact name. To recover them: git branch {rama} {sha}",
    }
    BLOQUEADA {
        es: "no se ha tocado nada: {ruta} ({motivo}). Guarda y publica sus cambios (o quitalo tu) y repite",
        en: "nothing was touched: {ruta} ({motivo}). Save and push its changes (or remove it yourself) and try again",
    }
    CERROJO_OCUPADO {
        es: "otro tc2 esta escribiendo el estado de este repo; no se ha tocado nada: espera a que acabe y repite",
        en: "another tc2 is writing this repo's state; nothing was touched: wait for it to finish and try again",
    }
    EN_USO {
        es: "{ruta} esta en uso por otro proceso: no se ha tocado ni el ni su entrada del PATH; cierralo y repite tc2 desinstalar --maquina (lo demas ya se quito)",
        en: "{ruta} is in use by another process: neither it nor its PATH entry was touched; close it and run tc2 desinstalar --maquina again (the rest is already removed)",
    }
    FALLO_AL_APLICAR {
        es: "no se pudo quitar {ruta}: {error}. Lo de las lineas anteriores ya se quito: arregla la causa y repite tc2 desinstalar",
        en: "could not remove {ruta}: {error}. What the previous lines list is already removed: fix the cause and run tc2 desinstalar again",
    }
    SIN_ENTORNO {
        es: "no se puede saber donde esta este tc2: {error}",
        en: "cannot tell where this tc2 is: {error}",
    }
}
