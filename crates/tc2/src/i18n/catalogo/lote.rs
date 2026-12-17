//! Mensajes de `tc2 lote` (F4-7).

crate::i18n::textos! {
    USO_LOTE {
        es: "uso: lote [--json] <TASK-a..TASK-b | TASK-a TASK-b ...> --nombre <nombre> [--reanudar] [--presupuesto-tokens <N>] [--presupuesto-tiempo <minutos>] [--informe] (enteros mayores que 0)",
        en: "usage: lote [--json] <TASK-a..TASK-b | TASK-a TASK-b ...> --nombre <name> [--reanudar] [--presupuesto-tokens <N>] [--presupuesto-tiempo <minutes>] [--informe] (integers greater than 0)",
    }
    QUE_LOTE {
        es: "Encadena varias tareas en modo automatico con un presupuesto de tokens o de tiempo.",
        en: "Chains several tasks in automatic mode with a token or time budget.",
    }
    PRESUPUESTO {
        es: "la siguiente tarea (tarea=) pasaria del presupuesto del lote: lo gastado (gastado=) mas una tarea tipica (tipica=) supera el tope (presupuesto=) en excede=; no se reserva ni se aparta nada. Para seguir, amplialo: repite tc2 lote con --reanudar y la cifra nueva",
        en: "the next task (tarea=) would exceed the batch budget: what was spent (gastado=) plus a typical task (tipica=) goes over the limit (presupuesto=) in excede=; nothing is reserved or set aside. To go on, raise it: run tc2 lote again with --reanudar and the new figure",
    }
    PRESUPUESTO_SIN_REANUDAR {
        es: "el presupuesto pedido no es el del diario del lote: solo se cambia con --reanudar, que lo anota; repite con --reanudar o sin las cifras",
        en: "the requested budget is not the one in the batch log: it only changes with --reanudar, which records it; run again with --reanudar or without the figures",
    }
    PARADO {
        es: "el lote esta parado (parada=, en su diario) y no sigue solo: lo decide una persona; para seguir sin repetir lo integrado ni lo apartado, repite tc2 lote con --reanudar",
        en: "the batch is stopped (parada=, in its log) and does not go on by itself: a person decides; to go on without repeating what was merged or set aside, run tc2 lote again with --reanudar",
    }
    NADA {
        es: "ninguna tarea pedida entra en el lote: mira fuera= (motivo de cada una), arreglalo y repite tc2 lote",
        en: "none of the requested tasks can go in the batch: see fuera= (the reason for each), fix it and run tc2 lote again",
    }
    MANIFIESTO {
        es: "las tareas del lote ya no son las que se lanzaron (orden= frente al diario): el lote para; lanza otro con otro --nombre",
        en: "the batch tasks are no longer the ones it was launched with (orden= against the log): the batch stops; launch another one with another --nombre",
    }
    AJENOS {
        es: "la rama del lote tiene un commit que no es un merge del lote con lo revisado (commit=): el lote para y no abre el PR final; lo decide una persona",
        en: "the batch branch has a commit that is not a batch merge of reviewed work (commit=): the batch stops and does not open the final PR; a person decides",
    }
    RAMA_AJENA {
        es: "la rama del lote ya existe en origin y el lote no tiene diario: no es de este lote; elige otro --nombre o lo decide una persona",
        en: "the batch branch already exists on origin and the batch has no log: it is not this batch's; choose another --nombre or a person decides",
    }
    INTERFERIDA {
        es: "la rama de la tarea en origin ya no esta en el commit revisado: el lote para sin integrar",
        en: "the task branch on origin is no longer at the reviewed commit: the batch stops without merging",
    }
    VERIFICACION_ROJA {
        es: "el check verificacion del PR de la tarea (pr=) esta en rojo: el lote no la integra y la aparta, con sus dependientes",
        en: "the verificacion check of the task PR (pr=) is red: the batch does not merge it and sets it aside, with its dependents",
    }
    VERIFICACION_PENDIENTE {
        es: "el check verificacion del PR de la tarea (pr=) aun no esta en verde (en curso o sin publicar): el lote no la integra todavia; espera y repite tc2 lote",
        en: "the verificacion check of the task PR (pr=) is not green yet (running or not published): the batch does not merge it yet; wait and run tc2 lote again",
    }
    VERIFICACION_SIN_LEER {
        es: "no se pudo leer el check verificacion del PR de la tarea (pr=): el lote para sin integrar",
        en: "the verificacion check of the task PR (pr=) could not be read: the batch stops without merging",
    }
    VERIFICACION_SIN_ORIGEN {
        es: "la configuracion no da un origen fijo al check verificacion (plataforma.proveedor y plataforma.revisor_id): el lote no integra sin comprobarlo y para",
        en: "the configuration gives no fixed origin to the verificacion check (plataforma.proveedor and plataforma.revisor_id): the batch does not merge without checking it and stops",
    }
    SIN_MODO_LOCAL {
        es: "la configuracion de la base declara modo_revision: local (sin puertas): ahi mergea la persona y el lote integraria sin ella; el lote no se lanza en ese modo. Lleva cada tarea con tc2 auto",
        en: "the base configuration declares modo_revision: local (no gates): there the person merges and the batch would merge without them; the batch does not run in that mode. Take each task with tc2 auto",
    }
    SIN_DEVELOP {
        es: "no hay origin/develop de donde sacar la rama del lote",
        en: "there is no origin/develop to branch the batch from",
    }
    SIN_ORIGIN {
        es: "el repo no tiene remoto origin: el lote necesita la plataforma",
        en: "the repo has no origin remote: the batch needs the platform",
    }
    CREDENCIAL_DE_PERSONA {
        es: "el lote no se lanza con la credencial de la persona en el entorno (TC2_TOKEN_PERSONA o su App; ADR F1-16 D2a, mientras A5 siga abierto): lanzalo en una sesion sin ella",
        en: "the batch is not run with the person's credential in the environment (TC2_TOKEN_PERSONA or their App; ADR F1-16 D2a, while A5 is open): run it in a session without it",
    }
    DIARIO_ILEGIBLE {
        es: "el diario {ruta} de la rama de estado no se entiende: no se adivina, el lote para",
        en: "the log {ruta} in the state branch cannot be read: nothing is guessed, the batch stops",
    }
    LOTE_YA_EXISTE {
        es: "ya hay un lote {nombre} con otras tareas: elige otro --nombre",
        en: "there is already a batch {nombre} with other tasks: choose another --nombre",
    }
    SIN_DIARIO {
        es: "el lote {nombre} no tiene diario: lanzalo con tc2 lote",
        en: "batch {nombre} has no log: launch it with tc2 lote",
    }
    DE_OTRO_LOTE {
        es: "la tarea {id} ya es de otro lote (base:)",
        en: "task {id} already belongs to another batch (base:)",
    }
    EMPEZADA_FUERA {
        es: "la tarea {id} ya tiene rama de trabajo fuera del lote: no se le cambia la base",
        en: "task {id} already has a work branch outside the batch: its base is not changed",
    }
}
