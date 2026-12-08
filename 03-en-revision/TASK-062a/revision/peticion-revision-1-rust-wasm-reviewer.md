# Peticion de revision — TASK-062a (ronda 1)

- Tarea: TASK-062a — referencia generada y ayuda en el terminal (parte a de TASK-062)
- Rama revisada: feature/task-062-f8-5-guia-de-una-pagina-y-referencia-gen
- Rama base: develop
- Commit revisado (HEAD): f98f83c986daa5161b534129c780e83a1cf6f3d2
- Fecha: 2026-12-08
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: rust-wasm-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-062a (criterios de aceptacion y plan)
- Alcance: completa (motivo: primera ronda de revision)

## Instrucciones para el agente revisor

Eres un revisor INDEPENDIENTE del agente que implemento. Tu trabajo es
reproducir empiricamente, no leer el diff y opinar: clona el repo a un
directorio temporal, corre la suite tu mismo (salvo que esta
peticion ya traiga la verificacion de la ronda en verde para el commit revisado;
entonces vale ese resultado) y construye el caso que
rompe el codigo antes de reportarlo. Clasifica cada hallazgo como
CRITICO (perdida de datos, corrupcion de estado, el comando hace lo
contrario de lo que dice), IMPORTANTE (comportamiento incorrecto en un
caso real, no de borde) o MENOR (todo lo demas). Un "sin hallazgos"
explicito tambien vale; inventar hallazgos, no. Vuelca tu salida en el
informe de esta ronda (informe-revision-1-rust-wasm-reviewer.md), sin borrar la
peticion.

## Contexto permitido

Lee solo esto: el enunciado y el plan de la tarea, y los ficheros de tu parte del diff.
Si necesitas algo mas, leelo y anotalo con su motivo en `## Lecturas fuera del
contexto permitido` de tu informe.

- tareas/03-en-revision/TASK-062a/tarea.md
- tareas/03-en-revision/TASK-062a/planificacion/
- crates/tc2/src/i18n/catalogo/actualizar.rs
- crates/tc2/src/i18n/catalogo/auto.rs
- crates/tc2/src/i18n/catalogo/ciclo.rs
- crates/tc2/src/i18n/catalogo/cli.rs
- crates/tc2/src/i18n/catalogo/desinstalar.rs
- crates/tc2/src/i18n/catalogo/doctor.rs
- crates/tc2/src/i18n/catalogo/estimacion.rs
- crates/tc2/src/i18n/catalogo/hallazgos.rs
- crates/tc2/src/i18n/catalogo/identidad.rs
- crates/tc2/src/i18n/catalogo/importar.rs
- crates/tc2/src/i18n/catalogo/init.rs
- crates/tc2/src/i18n/catalogo/lote.rs
- crates/tc2/src/i18n/catalogo/metricas.rs
- crates/tc2/src/i18n/catalogo/mod.rs
- crates/tc2/src/i18n/catalogo/plan.rs
- crates/tc2/src/i18n/catalogo/referencia.rs
- crates/tc2/src/i18n/catalogo/release.rs
- crates/tc2/src/i18n/catalogo/revision.rs
- crates/tc2/src/i18n/catalogo/roadmap.rs
- crates/tc2/src/i18n/catalogo/seleccion.rs
- crates/tc2/src/i18n/catalogo/siguiente.rs
- crates/tc2/src/i18n/catalogo/tablero.rs
- crates/tc2/src/i18n/catalogo/terminar.rs
- crates/tc2/src/i18n/catalogo/toma.rs
- crates/tc2/src/i18n/catalogo/verificacion.rs
- crates/tc2/src/lib.rs
- crates/tc2/src/referencia.rs
- crates/tc2/tests/referencia.rs

## Commits a revisar (git log develop..HEAD)

````
f98f83c9 chore(TASK-062a): constancia de autorrevision
25020ee7 fix(TASK-062a): --help y -h son alias completos de ayuda
4ca824ca chore(TASK-062a): autorrevision 4D
c161a40b feat(TASK-062a): referencia generada desde el catalogo y orden ayuda
3249c88d chore(TASK-062a): tarea en curso
````

## Diff de tu dominio (28 fichero(s) de 31; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/src/i18n/catalogo/actualizar.rs b/crates/tc2/src/i18n/catalogo/actualizar.rs
index 923b0d7b..e56913cc 100644
--- a/crates/tc2/src/i18n/catalogo/actualizar.rs
+++ b/crates/tc2/src/i18n/catalogo/actualizar.rs
@@ -6,6 +6,10 @@ crate::i18n::textos! {
         es: "uso: version [--json]",
         en: "usage: version [--json]",
     }
+    QUE_VERSION {
+        es: "Muestra la version instalada de tc2 y los datos de su ejecutable.",
+        en: "Shows the installed tc2 version and the data of its executable.",
+    }
     NO_SE_LEE_EL_EJECUTABLE {
         es: "no se puede leer el ejecutable de tc2 ({ruta}): {error}",
         en: "cannot read the tc2 executable ({ruta}): {error}",
@@ -18,6 +22,10 @@ crate::i18n::textos! {
         es: "uso: compatible [--json] --protocolo <A-B> (A y B enteros, A <= B)",
         en: "usage: compatible [--json] --protocolo <A-B> (A and B integers, A <= B)",
     }
+    QUE_COMPATIBLE {
+        es: "Dice si este tc2 admite un rango de versiones del protocolo.",
+        en: "Says whether this tc2 supports a range of protocol versions.",
+    }
     PROTOCOLO_INCOMPATIBLE {
         es: "este tc2 habla el protocolo {protocolo} y se pide {rango}: motivo=protocolo-incompatible arreglo=\"tc2 actualizar --cli\"",
         en: "this tc2 speaks protocol {protocolo} and {rango} is required: motivo=protocolo-incompatible arreglo=\"tc2 actualizar --cli\"",
@@ -34,6 +42,10 @@ crate::i18n::textos! {
         es: "uso: actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json] (actualizar un proyecto, sin --cli, llega con F9-2)",
         en: "usage: actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json] (updating a project, without --cli, comes with F9-2)",
     }
+    QUE_ACTUALIZAR {
+        es: "Actualiza el propio tc2 a la ultima version o a la indicada.",
+        en: "Updates tc2 itself to the latest or to the given version.",
+    }
     GESTIONADO_POR_PLUGIN {
         es: "este tc2 es el del plugin ({ruta}) y lo actualiza el plugin: motivo=gestionado-por-plugin arreglo=\"actualiza el plugin taskcodetwo con /plugin en Claude Code\"",
         en: "this tc2 belongs to the plugin ({ruta}) and the plugin updates it: motivo=gestionado-por-plugin arreglo=\"update the taskcodetwo plugin with /plugin in Claude Code\"",
diff --git a/crates/tc2/src/i18n/catalogo/auto.rs b/crates/tc2/src/i18n/catalogo/auto.rs
index b0ffb768..b2420382 100644
--- a/crates/tc2/src/i18n/catalogo/auto.rs
+++ b/crates/tc2/src/i18n/catalogo/auto.rs
@@ -5,6 +5,10 @@ crate::i18n::textos! {
         es: "uso: auto [--json] TASK-NNN",
         en: "usage: auto [--json] TASK-NNN",
     }
+    QUE_AUTO {
+        es: "Lleva una tarea por su ciclo entero en modo automatico y para en las puertas humanas.",
+        en: "Takes a task through its whole cycle in automatic mode, stopping at the human gates.",
+    }
     GUARDA {
         es: "el modo automatico para aqui: falta un dato o algo fallo (motivo=); arreglalo y repite tc2 auto, o sigue con las ordenes sueltas",
         en: "automatic mode stops here: something is missing or failed (motivo=); fix it and run tc2 auto again, or go on with the individual commands",
diff --git a/crates/tc2/src/i18n/catalogo/ciclo.rs b/crates/tc2/src/i18n/catalogo/ciclo.rs
index 00da2f09..aea7ebad 100644
--- a/crates/tc2/src/i18n/catalogo/ciclo.rs
+++ b/crates/tc2/src/i18n/catalogo/ciclo.rs
@@ -7,10 +7,18 @@ crate::i18n::textos! {
         es: "uso: liberar [--json] TASK-NNN",
         en: "usage: liberar [--json] TASK-NNN",
     }
+    QUE_LIBERAR {
+        es: "Suelta una tarea asignada para que otra persona pueda tomarla.",
+        en: "Releases an assigned task so someone else can take it.",
+    }
     USO_REASIGNAR {
         es: "uso: reasignar [--json] TASK-NNN <login>",
         en: "usage: reasignar [--json] TASK-NNN <login>",
     }
+    QUE_REASIGNAR {
+        es: "Pasa una tarea a otra persona.",
+        en: "Hands a task over to another person.",
+    }
     ACTIVA {
         es: "la tarea {id} la lleva {login} y tuvo actividad hace {dias} dias (filas de Transiciones o commits de su rama publicada): solo su dueno puede lanzar tc2 {orden} sobre ella antes de {umbral} dias sin actividad (clave dias_sin_actividad)",
         en: "task {id} is taken by {login} and had activity {dias} days ago (Transitions rows or commits on its published branch): only its owner can run tc2 {orden} on it before {umbral} days without activity (dias_sin_actividad key)",
@@ -31,10 +39,18 @@ crate::i18n::textos! {
         es: "uso: descartar [--json] TASK-NNN \"<motivo>\"",
         en: "usage: descartar [--json] TASK-NNN \"<reason>\"",
     }
+    QUE_DESCARTAR {
+        es: "Descarta una tarea con su motivo, sin borrarla.",
+        en: "Discards a task with its reason, without deleting it.",
+    }
     USO_PAUSA {
         es: "uso: pausa [--json] TASK-NNN [--nota \"<texto>\"] [--sesion <id>]",
         en: "usage: pausa [--json] TASK-NNN [--nota \"<text>\"] [--sesion <id>]",
     }
+    QUE_PAUSA {
+        es: "Pausa una tarea en curso y guarda una nota para retomarla.",
+        en: "Pauses a task in progress and saves a note to resume it.",
+    }
     NOTA_INVALIDA {
         es: "la nota de retomada no puede estar vacia ni llevar saltos de linea, caracteres de control o |, y tiene como mucho {max} caracteres",
         en: "the resume note cannot be empty or contain line breaks, control characters or |, and has at most {max} characters",
@@ -59,6 +75,10 @@ crate::i18n::textos! {
         es: "uso: reanudar [--json] TASK-NNN",
         en: "usage: reanudar [--json] TASK-NNN",
     }
+    QUE_REANUDAR {
+        es: "Retoma una tarea pausada.",
+        en: "Resumes a paused task.",
+    }
     MOTIVO_INVALIDO {
         es: "el motivo del descarte no puede estar vacio ni llevar saltos de linea o caracteres de control, y tiene como mucho {max} caracteres",
         en: "the reason for discarding cannot be empty or contain line breaks or control characters, and has at most {max} characters",
diff --git a/crates/tc2/src/i18n/catalogo/cli.rs b/crates/tc2/src/i18n/catalogo/cli.rs
index 9abb585d..d18e5dcf 100644
--- a/crates/tc2/src/i18n/catalogo/cli.rs
+++ b/crates/tc2/src/i18n/catalogo/cli.rs
@@ -29,10 +29,18 @@ crate::i18n::textos! {
         es: "uso: guardar \"<mensaje>\" <rutas...> [--json]",
         en: "usage: guardar \"<message>\" <paths...> [--json]",
     }
+    QUE_GUARDAR {
+        es: "Commitea las rutas indicadas con su mensaje.",
+        en: "Commits the given paths with their message.",
+    }
     USO_ACTUALIZAR_RAMA {
         es: "uso: actualizar-rama [--json]",
         en: "usage: actualizar-rama [--json]",
     }
+    QUE_ACTUALIZAR_RAMA {
+        es: "Trae a la rama de la tarea lo nuevo de su base.",
+        en: "Brings the new changes of its base into the task branch.",
+    }
     RAMA_EDITADA {
         es: "la rama {rama} lleva el ID de {id}, pero su tarea.md dice rama: {declarada}: vuelve a {declarada} o corrige la clave rama: de {id}; no se adivina la base",
         en: "branch {rama} carries the ID of {id}, but its tarea.md says rama: {declarada}: go back to {declarada} or fix the rama: key of {id}; the base is not guessed",
diff --git a/crates/tc2/src/i18n/catalogo/desinstalar.rs b/crates/tc2/src/i18n/catalogo/desinstalar.rs
index 75084cc2..2c02d85a 100644
--- a/crates/tc2/src/i18n/catalogo/desinstalar.rs
+++ b/crates/tc2/src/i18n/catalogo/desinstalar.rs
@@ -5,6 +5,10 @@ crate::i18n::textos! {
         es: "uso: desinstalar (--maquina | --proyecto) [--simular] [--config] [--borrar-tareas <rama>] [--json]; --config y --borrar-tareas solo con --proyecto",
         en: "usage: desinstalar (--maquina | --proyecto) [--simular] [--config] [--borrar-tareas <branch>] [--json]; --config and --borrar-tareas only with --proyecto",
     }
+    QUE_DESINSTALAR {
+        es: "Quita tc2 de la maquina o del proyecto; con --simular solo muestra el plan.",
+        en: "Removes tc2 from the machine or the project; with --simular it only shows the plan.",
+    }
     NOMBRE_NO_COINCIDE {
         es: "--borrar-tareas exige el nombre exacto de la rama de estado, {rama}; se recibio «{nombre}». No se ha tocado nada",
         en: "--borrar-tareas needs the exact name of the state branch, {rama}; got «{nombre}». Nothing was touched",
diff --git a/crates/tc2/src/i18n/catalogo/doctor.rs b/crates/tc2/src/i18n/catalogo/doctor.rs
index c424be03..f43f356c 100644
--- a/crates/tc2/src/i18n/catalogo/doctor.rs
+++ b/crates/tc2/src/i18n/catalogo/doctor.rs
@@ -5,6 +5,10 @@ crate::i18n::textos! {
         es: "uso: doctor [--recursos] [--json]",
         en: "usage: doctor [--recursos] [--json]",
     }
+    QUE_DOCTOR {
+        es: "Comprueba que la maquina y el proyecto estan listos para trabajar.",
+        en: "Checks that the machine and the project are ready to work.",
+    }
     CON_FALLOS {
         es: "doctor encontro {n} fallo(s); el primero: {primero}. Detalle: {detalle}",
         en: "doctor found {n} failure(s); the first one: {primero}. Details: {detalle}",
diff --git a/crates/tc2/src/i18n/catalogo/estimacion.rs b/crates/tc2/src/i18n/catalogo/estimacion.rs
index e4f22283..7366d313 100644
--- a/crates/tc2/src/i18n/catalogo/estimacion.rs
+++ b/crates/tc2/src/i18n/catalogo/estimacion.rs
@@ -5,6 +5,10 @@ crate::i18n::textos! {
         es: "uso: estimar [--json] [TASK-NNN | --error TASK-NNN]",
         en: "usage: estimar [--json] [TASK-NNN | --error TASK-NNN]",
     }
+    QUE_ESTIMAR {
+        es: "Estima la duracion de una tarea o mide el error de su estimacion.",
+        en: "Estimates the duration of a task or measures the error of its estimate.",
+    }
     SIN_ESTIMACION {
         es: "sin estimacion guardada en {id}: la pone tc2 estimar (o start); sin ella no hay error que medir",
         en: "no saved estimate in {id}: tc2 estimar (or start) sets it; without it there is no error to measure",
diff --git a/crates/tc2/src/i18n/catalogo/hallazgos.rs b/crates/tc2/src/i18n/catalogo/hallazgos.rs
index d4ecd2dd..95df7cd9 100644
--- a/crates/tc2/src/i18n/catalogo/hallazgos.rs
+++ b/crates/tc2/src/i18n/catalogo/hallazgos.rs
@@ -5,6 +5,10 @@ crate::i18n::textos! {
         es: "uso: hallazgos [--json] validar --respuesta <fichero> --diff <fichero> --revisora <id> [--informe <informe.json>] [--abiertos <abiertos.json>] [--salida <salida.json>] [--resumen <salida.md>] [--prosa <salida.md>] | hallazgos [--json] veredicto --salida <carpeta> [--hallazgos <salida-de-validar.json>]... [--extra <lineas.txt>] [--ronda <ronda.json>] | hallazgos [--json] anterior --check-runs <json>... [--origen <app-id>] | hallazgos [--json] ronda --check-runs <json>... [--anotaciones <json>]... --rutas <fichero-nul> [--tarea TASK-NNN] [--origen <app-id>] --salida <carpeta> | hallazgos [--json] abiertos --ronda <ronda.json> --detalle <detalle.json> --salida <carpeta> | hallazgos [--json] desde --anterior <sha> --head <sha> --base <ref> | hallazgos [--json] prompt --revisora <id> --contexto <fichero> [--skill <SKILL.md>] [--seccion <seccion.md>] [--abiertos <abiertos.md>] --diff <fichero> --bytes <n> --tope <n> --salida <prompt.md> | hallazgos [--json] candidatos --base <ref> | hallazgos [--json] instrucciones",
         en: "usage: hallazgos [--json] validar --respuesta <file> --diff <file> --revisora <id> [--informe <report.json>] [--abiertos <open.json>] [--salida <output.json>] [--resumen <output.md>] [--prosa <output.md>] | hallazgos [--json] veredicto --salida <folder> [--hallazgos <validar-output.json>]... [--extra <lines.txt>] [--ronda <ronda.json>] | hallazgos [--json] anterior --check-runs <json>... [--origen <app-id>] | hallazgos [--json] ronda --check-runs <json>... [--anotaciones <json>]... --rutas <nul-file> [--tarea TASK-NNN] [--origen <app-id>] --salida <folder> | hallazgos [--json] abiertos --ronda <ronda.json> --detalle <detail.json> --salida <folder> | hallazgos [--json] desde --anterior <sha> --head <sha> --base <ref> | hallazgos [--json] prompt --revisora <id> --contexto <file> [--skill <SKILL.md>] [--seccion <section.md>] [--abiertos <open.md>] --diff <file> --bytes <n> --tope <n> --salida <prompt.md> | hallazgos [--json] candidatos --base <ref> | hallazgos [--json] instrucciones",
     }
+    QUE_HALLAZGOS {
+        es: "Herramientas de la revision por pares: valida, agrupa y resume hallazgos.",
+        en: "Peer review tools: validates, groups and summarizes findings.",
+    }
     NO_SE_LEE {
         es: "no se puede leer ni escribir {ruta}: {error}; comprueba la ruta y los permisos y vuelve a lanzar la orden",
         en: "cannot read or write {ruta}: {error}; check the path and permissions and run the command again",
diff --git a/crates/tc2/src/i18n/catalogo/identidad.rs b/crates/tc2/src/i18n/catalogo/identidad.rs
index cdb570ee..170f37f7 100644
--- a/crates/tc2/src/i18n/catalogo/identidad.rs
+++ b/crates/tc2/src/i18n/catalogo/identidad.rs
@@ -92,6 +92,10 @@ crate::i18n::textos! {
         es: "uso: identidad [--json]",
         en: "usage: identidad [--json]",
     }
+    QUE_IDENTIDAD {
+        es: "Dice con que cuenta de GitHub o GitLab trabajas.",
+        en: "Says which GitHub or GitLab account you work with.",
+    }
     NECESITA_TERMINAL {
         es: "`tc2 identidad` la lanza la persona en un terminal con TC2_TOKEN_PERSONA: sin terminal no se verifica ni se guarda nada",
         en: "`tc2 identidad` is run by the person in a terminal with TC2_TOKEN_PERSONA: without a terminal nothing is verified or stored",
diff --git a/crates/tc2/src/i18n/catalogo/importar.rs b/crates/tc2/src/i18n/catalogo/importar.rs
index 31c028fc..9a252aa7 100644
--- a/crates/tc2/src/i18n/catalogo/importar.rs
+++ b/crates/tc2/src/i18n/catalogo/importar.rs
@@ -5,6 +5,10 @@ crate::i18n::textos! {
         es: "uso: import [--json] [--simular] [--sprint <N>] <fichero>",
         en: "usage: import [--json] [--simular] [--sprint <N>] <file>",
     }
+    QUE_IMPORT {
+        es: "Da de alta varias tareas a partir de un fichero.",
+        en: "Creates several tasks from a file.",
+    }
     NO_SE_LEE {
         es: "no se puede leer {ruta}: {error}. No se ha importado nada",
         en: "cannot read {ruta}: {error}. Nothing was imported",
@@ -133,4 +137,8 @@ crate::i18n::textos! {
         es: "uso: new [--json] \"<titulo>\" [--tipo <tipo>] [--objetivo \"<texto>\"] [--criterio \"<texto>\"]... [--etiqueta <e>]... [--complejidad <c>] [--sprint <N>] [--dependencia TASK-NNN]...",
         en: "usage: new [--json] \"<title>\" [--tipo <type>] [--objetivo \"<text>\"] [--criterio \"<text>\"]... [--etiqueta <tag>]... [--complejidad <c>] [--sprint <N>] [--dependencia TASK-NNN]...",
     }
+    QUE_NEW_CAMPOS {
+        es: "Da de alta una tarea con su titulo, objetivo y criterios.",
+        en: "Creates a task with its title, goal and criteria.",
+    }
 }
diff --git a/crates/tc2/src/i18n/catalogo/init.rs b/crates/tc2/src/i18n/catalogo/init.rs
index 401a5bd1..e9d074eb 100644
--- a/crates/tc2/src/i18n/catalogo/init.rs
+++ b/crates/tc2/src/i18n/catalogo/init.rs
@@ -5,6 +5,10 @@ crate::i18n::textos! {
         es: "uso: init [--simular] [--aplicar-puertas] [--json]",
         en: "usage: init [--simular] [--aplicar-puertas] [--json]",
     }
+    QUE_INIT {
+        es: "Prepara el proyecto para trabajar con tc2; con --simular solo muestra el plan.",
+        en: "Prepares the project to work with tc2; with --simular it only shows the plan.",
+    }
     PUERTAS_SIN_PLATAFORMA {
         es: "--aplicar-puertas necesita hablar con la plataforma como persona y no puede ({motivo}). No se ha tocado nada: resuelvelo (remoto origin, TC2_TOKEN_PERSONA en un terminal, la clave plataforma) y repite tc2 init --aplicar-puertas",
         en: "--aplicar-puertas needs to talk to the platform as the person and cannot ({motivo}). Nothing was touched: fix it (origin remote, TC2_TOKEN_PERSONA in a terminal, the plataforma key) and run tc2 init --aplicar-puertas again",
diff --git a/crates/tc2/src/i18n/catalogo/lote.rs b/crates/tc2/src/i18n/catalogo/lote.rs
index 05fd676e..aafa0666 100644
--- a/crates/tc2/src/i18n/catalogo/lote.rs
+++ b/crates/tc2/src/i18n/catalogo/lote.rs
@@ -5,6 +5,10 @@ crate::i18n::textos! {
         es: "uso: lote [--json] <TASK-a..TASK-b | TASK-a TASK-b ...> --nombre <nombre> [--reanudar] [--presupuesto-tokens <N>] [--presupuesto-tiempo <minutos>] [--informe] (enteros mayores que 0)",
         en: "usage: lote [--json] <TASK-a..TASK-b | TASK-a TASK-b ...> --nombre <name> [--reanudar] [--presupuesto-tokens <N>] [--presupuesto-tiempo <minutes>] [--informe] (integers greater than 0)",
     }
+    QUE_LOTE {
+        es: "Encadena varias tareas en modo automatico con un presupuesto de tokens o de tiempo.",
+        en: "Chains several tasks in automatic mode with a token or time budget.",
+    }
     PRESUPUESTO {
         es: "la siguiente tarea (tarea=) pasaria del presupuesto del lote: lo gastado (gastado=) mas una tarea tipica (tipica=) supera el tope (presupuesto=) en excede=; no se reserva ni se aparta nada. Para seguir, amplialo: repite tc2 lote con --reanudar y la cifra nueva",
         en: "the next task (tarea=) would exceed the batch budget: what was spent (gastado=) plus a typical task (tipica=) goes over the limit (presupuesto=) in excede=; nothing is reserved or set aside. To go on, raise it: run tc2 lote again with --reanudar and the new figure",
diff --git a/crates/tc2/src/i18n/catalogo/metricas.rs b/crates/tc2/src/i18n/catalogo/metricas.rs
index 9bf8d037..64c06b09 100644
--- a/crates/tc2/src/i18n/catalogo/metricas.rs
+++ b/crates/tc2/src/i18n/catalogo/metricas.rs
@@ -5,6 +5,10 @@ crate::i18n::textos! {
         es: "uso: metricas [--json] [--por-version | --informe X.Y.Z] [--hasta AAAA-MM-DD] [--repo DIR]...",
         en: "usage: metricas [--json] [--por-version | --informe X.Y.Z] [--hasta YYYY-MM-DD] [--repo DIR]...",
     }
+    QUE_METRICAS {
+        es: "Mide tiempo por fase, rondas, hallazgos y tokens por tarea y por version.",
+        en: "Measures time per phase, rounds, findings and tokens per task and per version.",
+    }
     REPO_INEXISTENTE {
         es: "--repo {repo}: no es una carpeta; pasa la raiz de un repo git (no se ha leido nada)",
         en: "--repo {repo}: not a folder; pass the root of a git repo (nothing was read)",
diff --git a/crates/tc2/src/i18n/catalogo/mod.rs b/crates/tc2/src/i18n/catalogo/mod.rs
index 81820777..b65be6f7 100644
--- a/crates/tc2/src/i18n/catalogo/mod.rs
+++ b/crates/tc2/src/i18n/catalogo/mod.rs
@@ -47,6 +47,7 @@ modulos!(
     plan,
     plataforma,
     progreso,
+    referencia,
     release,
     revision,
     roadmap,
diff --git a/crates/tc2/src/i18n/catalogo/plan.rs b/crates/tc2/src/i18n/catalogo/plan.rs
index aa30afec..ead43838 100644
--- a/crates/tc2/src/i18n/catalogo/plan.rs
+++ b/crates/tc2/src/i18n/catalogo/plan.rs
@@ -6,6 +6,10 @@ crate::i18n::textos! {
         es: "uso: plan [--json] TASK-NNN [--carril fix|funcionalidad|riesgo-alto] | plan guardar [--json] TASK-NNN <destino> <fichero>",
         en: "usage: plan [--json] TASK-NNN [--carril fix|funcionalidad|riesgo-alto] | plan guardar [--json] TASK-NNN <destination> <file>",
     }
+    QUE_PLAN {
+        es: "Abre la fase de diseno de una tarea y guarda su plan.",
+        en: "Opens the design phase of a task and saves its plan.",
+    }
     DESTINO_INVALIDO {
         es: "el destino {destino} no vale: solo plan-final.md o brainstorm/salida-<rol>-<n>.md, con <rol> uno de {roles}",
         en: "destination {destino} is not valid: only plan-final.md or brainstorm/salida-<rol>-<n>.md, with <rol> one of {roles}",
@@ -66,6 +70,10 @@ crate::i18n::textos! {
         es: "uso: approve [--json] TASK-NNN [--pedir-cambios <fichero>] | approve [--json] --hito <n>",
         en: "usage: approve [--json] TASK-NNN [--pedir-cambios <file>] | approve [--json] --hito <n>",
     }
+    QUE_APPROVE {
+        es: "Aprueba el plan de una tarea o pide cambios; tambien aprueba un hito.",
+        en: "Approves the plan of a task or asks for changes; also approves a milestone.",
+    }
     HITO_VACIO {
         es: "el hito {hito} no tiene ninguna tarea abierta: comprueba el numero con tc2 roadmap",
         en: "milestone {hito} has no open task: check the number with tc2 roadmap",
diff --git a/crates/tc2/src/i18n/catalogo/referencia.rs b/crates/tc2/src/i18n/catalogo/referencia.rs
new file mode 100644
index 00000000..f44f8835
--- /dev/null
+++ b/crates/tc2/src/i18n/catalogo/referencia.rs
@@ -0,0 +1,28 @@
+//! Mensajes de `tc2 ayuda` y de la referencia generada (F8-5).
+
+crate::i18n::textos! {
+    USO_AYUDA {
+        es: "uso: ayuda [--json] [<orden>]",
+        en: "usage: ayuda [--json] [<command>]",
+    }
+    QUE_AYUDA {
+        es: "Lista las ordenes de tc2 o explica una; es lo mismo que docs/referencia.md.",
+        en: "Lists the tc2 commands or explains one; it is the same as docs/referencia.en.md.",
+    }
+    TITULO {
+        es: "Referencia de tc2",
+        en: "tc2 reference",
+    }
+    GENERADO {
+        es: "Generado desde el catalogo de tc2 (tc2::referencia): no lo edites a mano. Regeneralo con TC2_ESCRIBIR_REFERENCIA=1 cargo test -p tc2 --test referencia.",
+        en: "Generated from the tc2 catalog (tc2::referencia): do not edit it by hand. Regenerate it with TC2_ESCRIBIR_REFERENCIA=1 cargo test -p tc2 --test referencia.",
+    }
+    INTRO {
+        es: "Todas las ordenes de tc2. En el terminal, tc2 ayuda <orden> da lo mismo.",
+        en: "All the tc2 commands. In the terminal, tc2 ayuda <command> gives the same.",
+    }
+    CABECERA_TABLA {
+        es: "| Orden | Que hace |",
+        en: "| Command | What it does |",
+    }
+}
diff --git a/crates/tc2/src/i18n/catalogo/release.rs b/crates/tc2/src/i18n/catalogo/release.rs
index 38be46bb..f1cbe3ea 100644
--- a/crates/tc2/src/i18n/catalogo/release.rs
+++ b/crates/tc2/src/i18n/catalogo/release.rs
@@ -5,6 +5,10 @@ crate::i18n::textos! {
         es: "uso: release [--json] vX.Y.Z",
         en: "usage: release [--json] vX.Y.Z",
     }
+    QUE_RELEASE {
+        es: "Publica una version: abre y mergea el PR de develop a main con sus notas.",
+        en: "Publishes a version: opens and merges the develop to main PR with its notes.",
+    }
     VERSION_NO_MAYOR {
         es: "la version {tag} no es mayor que la ultima publicada en main ({ultimo}): pide una mayor",
         en: "version {tag} is not greater than the last one published on main ({ultimo}): ask for a greater one",
diff --git a/crates/tc2/src/i18n/catalogo/revision.rs b/crates/tc2/src/i18n/catalogo/revision.rs
index 1247f5c9..5e80718c 100644
--- a/crates/tc2/src/i18n/catalogo/revision.rs
+++ b/crates/tc2/src/i18n/catalogo/revision.rs
@@ -5,6 +5,10 @@ crate::i18n::textos! {
         es: "uso: review [--json] TASK-NNN",
         en: "usage: review [--json] TASK-NNN",
     }
+    QUE_REVIEW {
+        es: "Empuja la rama de la tarea y abre su PR para la revision.",
+        en: "Pushes the task branch and opens its PR for review.",
+    }
     DE_OTRA_PERSONA {
         es: "la tarea {id} la lleva {login}: solo quien la lleva la pasa a revision",
         en: "task {id} is taken by {login}: only whoever has it sends it to review",
diff --git a/crates/tc2/src/i18n/catalogo/roadmap.rs b/crates/tc2/src/i18n/catalogo/roadmap.rs
index 70f9c1ed..889f67f1 100644
--- a/crates/tc2/src/i18n/catalogo/roadmap.rs
+++ b/crates/tc2/src/i18n/catalogo/roadmap.rs
@@ -5,6 +5,10 @@ crate::i18n::textos! {
         es: "uso: roadmap [--comparar | --escribir | --grafo] [--json]",
         en: "usage: roadmap [--comparar | --escribir | --grafo] [--json]",
     }
+    QUE_ROADMAP {
+        es: "Muestra el orden de las tareas por dependencias, para todo el equipo.",
+        en: "Shows the order of the tasks by dependencies, for the whole team.",
+    }
     DESFASADO {
         es: "el ROADMAP.md publicado no esta al dia: ejecuta tc2 roadmap --escribir; si otro clon lo acaba de publicar, puede deberse a que vuestro origin/develop es distinto (de su lista de personas sale como se muestran los asignados heredados): trae antes develop con git fetch origin y vuelve a comparar",
         en: "the published ROADMAP.md is out of date: run tc2 roadmap --escribir; if another clone has just published it, it may be because your origin/develop differs (its list of people decides how inherited assignees are shown): first bring in develop with git fetch origin and compare again",
diff --git a/crates/tc2/src/i18n/catalogo/seleccion.rs b/crates/tc2/src/i18n/catalogo/seleccion.rs
index f2981fc3..dd63b137 100644
--- a/crates/tc2/src/i18n/catalogo/seleccion.rs
+++ b/crates/tc2/src/i18n/catalogo/seleccion.rs
@@ -5,10 +5,18 @@ crate::i18n::textos! {
         es: "uso: revisoras [--json] --rutas <fichero|-> [--nul] [--tarea TASK-NNN] [--carril <carril>] [--complejidad <nivel>] [--plugin <nombre>=<carpeta>]... [--informe <fichero> --seccion <salida> [--artefacto <nombre>]] [--ronda <n>] [--detalle <salida.json>]",
         en: "usage: revisoras [--json] --rutas <file|-> [--nul] [--tarea TASK-NNN] [--carril <lane>] [--complejidad <level>] [--plugin <name>=<folder>]... [--informe <file> --seccion <output> [--artefacto <name>]] [--ronda <n>] [--detalle <output.json>]",
     }
+    QUE_REVISORAS {
+        es: "Elige las revisoras que tocan segun las rutas cambiadas.",
+        en: "Picks the reviewers that apply to the changed paths.",
+    }
     USO_SELECCION {
         es: "uso: seleccion [--json] TASK-NNN | --tarea-fichero <tarea.md> [--rutas <fichero>]; da la tarea por su ID (rama de estado) o por fichero",
         en: "usage: seleccion [--json] TASK-NNN | --tarea-fichero <tarea.md> [--rutas <file>]; give the task by its ID (state branch) or by file",
     }
+    QUE_SELECCION {
+        es: "Muestra los roles que corresponden a una tarea, sin escribir nada.",
+        en: "Shows the roles that apply to a task, without writing anything.",
+    }
     NO_SE_LEE {
         es: "no se puede leer ni escribir {ruta}: {error}",
         en: "cannot read or write {ruta}: {error}",
diff --git a/crates/tc2/src/i18n/catalogo/siguiente.rs b/crates/tc2/src/i18n/catalogo/siguiente.rs
index 4c74b923..2f1222f9 100644
--- a/crates/tc2/src/i18n/catalogo/siguiente.rs
+++ b/crates/tc2/src/i18n/catalogo/siguiente.rs
@@ -5,4 +5,8 @@ crate::i18n::textos! {
         es: "uso: next [--json]",
         en: "usage: next [--json]",
     }
+    QUE_NEXT {
+        es: "Dice que tarea esta lista para empezar, por dependencias y prioridad.",
+        en: "Says which task is ready to start, by dependencies and priority.",
+    }
 }
diff --git a/crates/tc2/src/i18n/catalogo/tablero.rs b/crates/tc2/src/i18n/catalogo/tablero.rs
index 3475442b..0c4d52a0 100644
--- a/crates/tc2/src/i18n/catalogo/tablero.rs
+++ b/crates/tc2/src/i18n/catalogo/tablero.rs
@@ -5,14 +5,26 @@ crate::i18n::textos! {
         es: "uso: status [--json] | status --seguir",
         en: "usage: status [--json] | status --seguir",
     }
+    QUE_STATUS {
+        es: "Resume el estado del proyecto en pocas lineas.",
+        en: "Summarizes the state of the project in a few lines.",
+    }
     USO_BOARD {
         es: "uso: board [--sin-plataforma] [--json]",
         en: "usage: board [--sin-plataforma] [--json]",
     }
+    QUE_BOARD {
+        es: "Muestra el tablero de tareas por estado.",
+        en: "Shows the task board by state.",
+    }
     USO_ESPEJO {
         es: "uso: espejo [--json]",
         en: "usage: espejo [--json]",
     }
+    QUE_ESPEJO {
+        es: "Copia el tablero en un issue de la plataforma para quien no usa tc2.",
+        en: "Copies the board into a platform issue for people who do not use tc2.",
+    }
     ESPEJO_SIN_PERSONA {
         es: "espejo escribe el issue del tablero con la identidad de una persona: lanzalo desde tu terminal con TC2_TOKEN_PERSONA",
         en: "espejo writes the board issue with a person's identity: run it from your terminal with TC2_TOKEN_PERSONA",
diff --git a/crates/tc2/src/i18n/catalogo/terminar.rs b/crates/tc2/src/i18n/catalogo/terminar.rs
index 2335ff2e..67c5c758 100644
--- a/crates/tc2/src/i18n/catalogo/terminar.rs
+++ b/crates/tc2/src/i18n/catalogo/terminar.rs
@@ -5,6 +5,10 @@ crate::i18n::textos! {
         es: "uso: finish [--json] TASK-NNN",
         en: "usage: finish [--json] TASK-NNN",
     }
+    QUE_FINISH {
+        es: "Mergea el PR de la tarea si sus puertas estan en verde y la da por terminada.",
+        en: "Merges the task PR if its gates are green and marks the task as finished.",
+    }
     CARRIL_NO_SOPORTADO {
         es: "la rama {rama} de la tarea {id} no va contra develop ni es un hotfix/* contra main: finish integra en develop y los hotfix/* en main (los lotes los integra lote)",
         en: "branch {rama} of task {id} neither targets develop nor is a hotfix/* against main: finish merges into develop and hotfix/* into main (batches are merged by lote)",
diff --git a/crates/tc2/src/i18n/catalogo/toma.rs b/crates/tc2/src/i18n/catalogo/toma.rs
index e4688cc1..60bb9364 100644
--- a/crates/tc2/src/i18n/catalogo/toma.rs
+++ b/crates/tc2/src/i18n/catalogo/toma.rs
@@ -5,6 +5,10 @@ crate::i18n::textos! {
         es: "uso: start [--json] TASK-NNN",
         en: "usage: start [--json] TASK-NNN",
     }
+    QUE_START {
+        es: "Toma una tarea y abre su rama.",
+        en: "Takes a task and opens its branch.",
+    }
     RAMA_INVALIDA {
         es: "la rama {rama} de la tarea {id} no tiene la forma <tipo>/task-nnn-<slug>: corrigela en su tarea.md antes de empezarla",
         en: "branch {rama} of task {id} is not of the form <tipo>/task-nnn-<slug>: fix it in its tarea.md before starting it",
diff --git a/crates/tc2/src/i18n/catalogo/verificacion.rs b/crates/tc2/src/i18n/catalogo/verificacion.rs
index f3535b85..5010b6b0 100644
--- a/crates/tc2/src/i18n/catalogo/verificacion.rs
+++ b/crates/tc2/src/i18n/catalogo/verificacion.rs
@@ -6,6 +6,10 @@ crate::i18n::textos! {
         es: "uso: confiar [--json] <clave>",
         en: "usage: confiar [--json] <key>",
     }
+    QUE_CONFIAR {
+        es: "Confia en una orden de la configuracion del repo para que tc2 pueda ejecutarla.",
+        en: "Trusts a command from the repo configuration so tc2 can run it.",
+    }
     CLAVES_CONFIABLES {
         es: "{uso} (se pueden confiar: {claves})",
         en: "{uso} (keys that can be trusted: {claves})",
@@ -42,6 +46,10 @@ crate::i18n::textos! {
         es: "uso: verificar [--json] --perfil <rapida|impacto|completa|pesada> [--hook]",
         en: "usage: verificar [--json] --perfil <rapida|impacto|completa|pesada> [--hook]",
     }
+    QUE_VERIFICAR {
+        es: "Lanza la verificacion del proyecto con el perfil indicado.",
+        en: "Runs the project verification with the given profile.",
+    }
     SIN_VERIFICACION {
         es: "{ruta} no declara verificacion: declara verificacion.comando, verificacion.shell y sus perfiles",
         en: "{ruta} does not declare verificacion: declare verificacion.comando, verificacion.shell and its profiles",
diff --git a/crates/tc2/src/lib.rs b/crates/tc2/src/lib.rs
index 60415877..7e31f25d 100644
--- a/crates/tc2/src/lib.rs
+++ b/crates/tc2/src/lib.rs
@@ -64,6 +64,7 @@ pub mod plataforma;
 pub mod proceso;
 pub mod progreso;
 pub mod recursos;
+pub mod referencia;
 pub mod regla4d;
 pub mod release;
 pub mod revision;
@@ -233,6 +234,9 @@ where
             s
         }
         identidad::NOMBRE => orden_identidad(&resto).salida_en(json, idioma),
+        // F8-5: `--help` y `-h`, lo primero que teclea una persona nueva, son
+        // `ayuda` con todo lo que lleve detras (`tc2 -h plan`).
+        referencia::NOMBRE | "--help" | "-h" => referencia::orden(&resto, json, idioma),
         otro => uso_de_tc2(
             Mensaje::nuevo(&txt::ORDEN_DESCONOCIDA).con("orden", otro),
             idioma,
@@ -250,16 +254,12 @@ fn uso_de_tc2(m: Mensaje, idioma: Idioma) -> Salida {
     }
 }
 
-/// Uso global de `tc2`: une el uso de cada orden (los `USO_*` del catalogo,
-/// sin su prefijo «uso: »), sin reescribirlo.
+/// Uso global de `tc2`: une el uso de cada orden de la referencia (los
+/// `USO_*` del catalogo, sin su prefijo «uso: »), sin reescribirlo.
 fn uso_global(idioma: Idioma) -> String {
-    let ordenes: Vec<&str> = i18n::catalogo::usos()
-        .map(|t| {
-            let plantilla = t.en_idioma(idioma);
-            plantilla
-                .split_once(": ")
-                .map_or(plantilla, |(_, cuerpo)| cuerpo)
-        })
+    let ordenes: Vec<&str> = referencia::entradas(idioma)
+        .into_iter()
+        .map(|e| e.uso)
         .collect();
     Mensaje::nuevo(&txt::USO)
         .con("ordenes", ordenes.join(" | tc2 "))
diff --git a/crates/tc2/src/referencia.rs b/crates/tc2/src/referencia.rs
new file mode 100644
index 00000000..6564a241
--- /dev/null
+++ b/crates/tc2/src/referencia.rs
@@ -0,0 +1,194 @@
+//! Referencia de las ordenes de `tc2` (F8-5, TASK-062a): sale del catalogo
+//! (cada `USO_X` con su `QUE_X`) y la usan `docs/referencia*.md`, `tc2
+//! ayuda` y el uso global de los errores de uso. Una sola fuente: lo que
+//! dice la referencia es lo que imprime el binario.
+//!
+//! Hueco aceptado por escrito (plan de TASK-062a, decision 4): que cada orden
+//! del `match` de `ejecutar_en` tenga su `USO_*` no se comprueba aqui; se
+//! comprueba el sentido contrario (cada orden de la referencia existe).
+//! Fuera de la referencia queda `estado --stdin`, la entrada interna de la
+//! status line (F3-12), que no teclea una persona.
+
+use crate::Salida;
+use crate::contrato::{Informe, Resultado};
+use crate::i18n::catalogo::{self, referencia as txt};
+use crate::i18n::{Idioma, Mensaje, Texto};
+
+/// Nombre de la orden.
+pub const NOMBRE: &str = "ayuda";
+
+/// Una orden de la referencia.
+#[derive(Debug, Clone, Copy, PartialEq, Eq)]
+pub struct Entrada {
+    /// La orden, primer token de su uso (`plan`, `actualizar-rama`...).
+    pub orden: &'static str,
+    /// El uso sin su prefijo «uso: ».
+    pub uso: &'static str,
+    /// Que hace, en una linea.
+    pub que: &'static str,
+}
+
+/// La pareja `QUE_X` de un `USO_X`, si existe.
+pub fn que_de(uso: &Texto) -> Option<&'static Texto> {
+    let clave = uso.clave.replacen("::USO_", "::QUE_", 1);
+    catalogo::todos().find(|t| t.clave == clave)
+}
+
+/// El cuerpo de una plantilla de uso, sin «uso: » ni «usage: ».
+fn cuerpo(plantilla: &'static str) -> &'static str {
+    plantilla
+        .split_once(": ")
+        .map_or(plantilla, |(_, cuerpo)| cuerpo)
+}
+
+/// Las ordenes en el orden del catalogo.
+pub fn entradas(idioma: Idioma) -> Vec<Entrada> {
+    catalogo::usos()
+        .map(|t| {
+            let uso = cuerpo(t.en_idioma(idioma));
+            Entrada {
+                orden: uso.split_whitespace().next().unwrap_or(uso),
+                uso,
+                que: que_de(t).map_or("", |q| q.en_idioma(idioma)),
+            }
+        })
+        .collect()
+}
+
+/// Las ordenes por nombre, para la lista y el documento.
+fn ordenadas(idioma: Idioma) -> Vec<Entrada> {
+    let mut e = entradas(idioma);
+    e.sort_by_key(|e| e.orden);
+    e
+}
+
+/// El documento `docs/referencia.md` (o `.en.md`), con fin de linea `\n`.
+pub fn markdown(idioma: Idioma) -> String {
+    let e = ordenadas(idioma);
+    let mut s = format!(
+        "# {}\n\n<!-- {} -->\n\n{}\n\n{}\n|---|---|\n",
+        Mensaje::nuevo(&txt::TITULO).texto(idioma),
+        Mensaje::nuevo(&txt::GENERADO).texto(idioma),
+        Mensaje::nuevo(&txt::INTRO).texto(idioma),
+        Mensaje::nuevo(&txt::CABECERA_TABLA).texto(idioma),
+    );
+    for x in &e {
+        s.push_str(&format!("| [`{0}`](#{0}) | {1} |\n", x.orden, x.que));
+    }
+    for x in &e {
+        s.push_str(&format!(
+            "\n## {}\n\n{}\n\n```text\ntc2 {}\n```\n",
+            x.orden, x.que, x.uso
+        ));
+    }
+    s
+}
+
+/// La lista para el terminal: una orden por linea con lo que hace.
+pub fn lista(idioma: Idioma) -> String {
+    let e = ordenadas(idioma);
+    let ancho = e.iter().map(|x| x.orden.len()).max().unwrap_or(0);
+    e.iter()
+        .map(|x| format!("  {:ancho$}  {}\n", x.orden, x.que))
+        .collect()
+}
+
+/// Lo que dice `tc2 ayuda <orden>`: su uso y lo que hace.
+pub fn de_orden(nombre: &str, idioma: Idioma) -> Option<String> {
+    entradas(idioma)
+        .into_iter()
+        .find(|x| x.orden == nombre)
+        .map(|x| format!("tc2 {}\n{}\n", x.uso, x.que))
+}
+
+/// `tc2 ayuda [--json] [<orden>]`, y sus alias `tc2 --help` / `-h`:
+/// linea de contrato y, sin `--json`, el texto detras.
+pub fn orden(args: &[String], json: bool, idioma: Idioma) -> Salida {
+    let (informe, texto) = match args {
+        [] => {
+            let nombres = ordenadas(idioma)
+                .iter()
+                .map(|x| x.orden.to_owned())
+                .collect();
+            (
+                Informe::nuevo(NOMBRE, Resultado::Ok).con_lista("ordenes", nombres),
+                Some(lista(idioma)),
+            )
+        }
+        [nombre] => match entradas(idioma).into_iter().find(|x| x.orden == nombre) {
+            Some(x) => (
+                Informe::nuevo(NOMBRE, Resultado::Ok)
+                    .con("orden", x.orden)
+                    .con("uso", x.uso)
+                    .con("que", x.que),
+                de_orden(nombre, idioma),
+            ),
+            None => (
+                Informe::nuevo(NOMBRE, Resultado::Uso)
+                    .con("motivo", "orden-desconocida")
+                    .con("orden", nombre.as_str())
+                    .diagnostico(&txt::USO_AYUDA),
+                None,
+            ),
+        },
+        _ => (
+            Informe::nuevo(NOMBRE, Resultado::Uso)
+                .con("motivo", "argumentos-de-mas")
+                .diagnostico(&txt::USO_AYUDA),
+            None,
+        ),
+    };
+    let mut s = informe.salida_en(json, idioma);
+    if let (false, Some(t)) = (json, texto) {
+        s.stdout.push_str(&t);
+    }
+    s
+}
+
+#[cfg(test)]
+#[allow(clippy::panic)]
+mod tests {
+    use super::*;
+
+    /// Criterio 1 de TASK-062a: cada `USO_*` tiene su `QUE_*`, en una linea
+    /// y sin huecos, y cada orden sale una sola vez.
+    #[test]
+    fn cada_uso_tiene_su_que_y_nombre_unico() {
+        for t in catalogo::usos() {
+            let q = que_de(t).unwrap_or_else(|| panic!("{}: falta su QUE_", t.clave));
+            for texto in [q.es, q.en] {
+                assert!(!texto.contains('\n'), "{}: mas de una linea", q.clave);
+                assert!(!texto.contains('{'), "{}: tiene huecos", q.clave);
+                assert!(!texto.contains('|'), "{}: rompe la tabla", q.clave);
+            }
+        }
+        for idioma in [Idioma::Es, Idioma::En] {
+            let mut vistas = std::collections::HashSet::new();
+            for e in entradas(idioma) {
+                assert!(vistas.insert(e.orden), "{}: repetida", e.orden);
+            }
+        }
+    }
+
+    #[test]
+    fn ayuda_de_una_orden_y_desconocida() {
+        let s = orden(&["plan".to_owned()], false, Idioma::Es);
+        assert_eq!(s.codigo, 0);
+        assert!(s.stdout.starts_with("ayuda ok orden=plan "), "{}", s.stdout);
+        assert!(
+            s.stdout.contains("\ntc2 plan [--json] TASK-NNN"),
+            "{}",
+            s.stdout
+        );
+        let s = orden(&["nada".to_owned()], false, Idioma::En);
+        assert_eq!(s.codigo, Resultado::Uso.codigo());
+        assert_eq!(s.stderr, format!("{}\n", txt::USO_AYUDA.en));
+        let s = orden(&[], true, Idioma::Es);
+        assert!(
+            s.stdout.contains("\"ordenes\":[\"actualizar\""),
+            "{}",
+            s.stdout
+        );
+        assert!(!s.stdout.contains("\n  "), "con --json no va el texto");
+    }
+}
````

## Excluido del diff (11 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-062a/planificacion/brainstorm/peticion-brainstorm-arquitectura-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-062a/planificacion/brainstorm/peticion-brainstorm-dominio-1.md      |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-062a/planificacion/brainstorm/peticion-brainstorm-riesgos-1.md      |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-062a/planificacion/brainstorm/peticion-brainstorm-testing-1.md      |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-062a/planificacion/brainstorm/peticion-unificador-1.md              |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-062a/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md   |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-062a/planificacion/brainstorm/salida-brainstorm-dominio-1.md        |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-062a/planificacion/brainstorm/salida-brainstorm-riesgos-1.md        |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-062a/planificacion/brainstorm/salida-brainstorm-testing-1.md        |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-062a/planificacion/plan-final.md                                    |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-062a/tarea.md                                                       | 12 +++++++++++-
 11 files changed, 11 insertions(+), 1 deletion(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/referencia.rs"
````

````
crates/tc2/tests/referencia.rs | 118 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 1 file changed, 118 insertions(+)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `Entrada` (crates/tc2/src/referencia.rs:22) ~ `Entrada` (crates/tc2/src/alta.rs:31), `Entrada` (crates/tc2/src/confianza/mod.rs:142), `Entrada` (crates/tc2/src/estimacion/forma.rs:86) y 8 mas
- `cuerpo` (crates/tc2/src/referencia.rs:38) ~ `cuerpo` (crates/tc2/src/plataforma/operaciones.rs:505), `Cuerpo` (crates/tc2/src/tarea/cuerpo.rs:61), `cuerpo` (crates/tc2/src/transcripcion.rs:263)
- `entradas` (crates/tc2/src/referencia.rs:45) ~ `Entrada` (crates/tc2/src/alta.rs:31), `Entrada` (crates/tc2/src/confianza/mod.rs:142), `Entrada` (crates/tc2/src/estimacion/forma.rs:86) y 8 mas
- `ordenadas` (crates/tc2/src/referencia.rs:59) ~ `ordenados` (crates/tc2/src/doctor/mod.rs:256)
- `markdown` (crates/tc2/src/referencia.rs:66) ~ `markdown` (crates/tc2/src/hallazgos/mod.rs:2001), `markdown` (crates/tc2/src/regla4d/duplicacion.rs:207)
- `lista` (crates/tc2/src/referencia.rs:88) ~ `listo` (crates/tc2/src/alta.rs:74), `lista` (crates/tc2/src/config/claves.rs:195), `Vista` (crates/tc2/src/estado/lectura.rs:38) y 11 mas
- `orden` (crates/tc2/src/referencia.rs:106) ~ `orden` (crates/tc2/src/actualizar_cli.rs:85), `orden` (crates/tc2/src/auto/mod.rs:73), `orden` (crates/tc2/src/confianza/mod.rs:294) y 23 mas

### Posible duplicacion dentro de la tarea

Definiciones nuevas parecidas entre si: la misma tarea puede estar escribiendo dos veces lo mismo.

- `Entrada` (crates/tc2/src/referencia.rs:22) ~ `entradas` (crates/tc2/src/referencia.rs:45)

