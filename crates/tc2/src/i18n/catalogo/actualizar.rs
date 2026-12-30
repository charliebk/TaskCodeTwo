//! Mensajes de `tc2 version`, `tc2 compatible` y `tc2 actualizar --cli`
//! (F2-12, ADR F1-14 puntos 4 y 5).

crate::i18n::textos! {
    USO_VERSION {
        es: "uso: version [--json]",
        en: "usage: version [--json]",
    }
    QUE_VERSION {
        es: "Muestra la version instalada de tc2 y los datos de su ejecutable.",
        en: "Shows the installed tc2 version and the data of its executable.",
    }
    NO_SE_LEE_EL_EJECUTABLE {
        es: "no se puede leer el ejecutable de tc2 ({ruta}): {error}",
        en: "cannot read the tc2 executable ({ruta}): {error}",
    }
    TARGET_FUERA_DE_P12 {
        es: "este sistema ({sistema}) no es uno de los 6 de las releases de tc2: no hay binario que bajar",
        en: "this system ({sistema}) is not one of the 6 in the tc2 releases: there is no binary to download",
    }
    USO_COMPATIBLE {
        es: "uso: compatible [--json] --protocolo <A-B> (A y B enteros, A <= B)",
        en: "usage: compatible [--json] --protocolo <A-B> (A and B integers, A <= B)",
    }
    QUE_COMPATIBLE {
        es: "Dice si este tc2 admite un rango de versiones del protocolo.",
        en: "Says whether this tc2 supports a range of protocol versions.",
    }
    PROTOCOLO_INCOMPATIBLE {
        es: "este tc2 habla el protocolo {protocolo} y se pide {rango}: motivo=protocolo-incompatible arreglo=\"tc2 actualizar --cli\"",
        en: "this tc2 speaks protocol {protocolo} and {rango} is required: motivo=protocolo-incompatible arreglo=\"tc2 actualizar --cli\"",
    }
    PROTOCOLO_INCOMPATIBLE_PLUGIN {
        es: "este tc2 habla el protocolo {protocolo} y el plugin pide {rango}: motivo=protocolo-incompatible arreglo=\"actualiza el plugin taskcodetwo con /plugin en Claude Code\"",
        en: "this tc2 speaks protocol {protocolo} and the plugin requires {rango}: motivo=protocolo-incompatible arreglo=\"update the taskcodetwo plugin with /plugin in Claude Code\"",
    }
    PROTOCOLO_INCOMPATIBLE_GESTOR {
        es: "este tc2 habla el protocolo {protocolo} y se pide {rango}; lo ha instalado {gestor}: motivo=protocolo-incompatible arreglo=\"actualiza tc2 con {gestor}\"",
        en: "this tc2 speaks protocol {protocolo} and {rango} is required; it was installed by {gestor}: motivo=protocolo-incompatible arreglo=\"update tc2 with {gestor}\"",
    }
    USO_ACTUALIZAR {
        es: "uso: actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]",
        en: "usage: actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]",
    }
    MIGRACION_USO_ACTUALIZAR {
        es: "uso: actualizar --simular [--inventario <fichero>] [--config <fichero>] [--json] (plan de migracion del proyecto de la 0.16 a la 2.0, sin tocar nada; --config da los valores de la config de la 2.0 que la 0.16 no tiene) | actualizar --plan <hash> [--inventario <fichero>] [--config <fichero>] [--confirmar so] [--json] (aplica el plan si sigue siendo el de --simular y nada lo bloquea, y publica sus ramas para abrir el PR; con --confirmar so, la persona firma objeto=repo version=<hash> con su gesto) | actualizar --deshacer [--json] (tras el merge del PR de la migracion, deja su revert en actualizar/deshacer y la rama de estado congelada, las publica sin forzar ni borrar nada y pide el PR del revert) | actualizar --informe --desde <sha> [--json] (sin escribir nada, compara por tarea, campo y fichero el commit <sha> de la 0.16 con lo que su migracion escribio en la rama de estado, mas las claves de legado: que anadieron despues las recuperaciones de <sha> (recuperaciones=N); sale con perdidos=0 o con cada perdido) | actualizar --simular --desde <sha> [--json] y actualizar --plan <hash> --desde <sha> [--json] (en un proyecto ya migrado desde <sha>, anade bajo legado: de cada tarea de la rama de estado las claves de la 0.16 que le faltan, sin tocar nada mas, en un commit sin forzar; si la rama de estado ya no es la simulada, para) | en un proyecto 2.x de un formato anterior, --plan <hash> deja la config en el formato actual en la rama local actualizar/cadena (sin publicar) y --deshacer la descarta antes del merge | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]",
        en: "usage: actualizar --simular [--inventario <file>] [--config <file>] [--json] (migration plan of the project from 0.16 to 2.0, without touching anything; --config gives the 2.0 config values that 0.16 lacks) | actualizar --plan <hash> [--inventario <file>] [--config <file>] [--confirmar so] [--json] (applies the plan if it is still the one from --simular and nothing blocks it, and publishes its branches to open the PR; with --confirmar so, the person signs objeto=repo version=<hash> with their gesture) | actualizar --deshacer [--json] (after the merge of the migration PR, leaves its revert on actualizar/deshacer and the state branch frozen, publishes both without forcing or deleting anything and asks for the revert PR) | actualizar --informe --desde <sha> [--json] (without writing anything, compares task by task, field by field and file by file the 0.16 commit <sha> with what its migration wrote on the state branch, plus the legado: keys that the recoveries of <sha> added later (recuperaciones=N); ends with perdidos=0 or with each lost item) | actualizar --simular --desde <sha> [--json] and actualizar --plan <hash> --desde <sha> [--json] (in a project already migrated from <sha>, adds under legado: of each task on the state branch the 0.16 keys it lacks, touching nothing else, in one commit without forcing; if the state branch is no longer the simulated one, it stops) | in a 2.x project of an earlier format, --plan <hash> leaves the config in the current format on the local branch actualizar/cadena (unpublished) and --deshacer discards it before the merge | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]",
    }
    DESDE_NO_ES_COMMIT {
        es: "--desde {desde} no es un commit de este repo: da el de la 0.16 del que salio la migracion",
        en: "--desde {desde} is not a commit of this repo: give the 0.16 one the migration came from",
    }
    INFORME_SIN_ORIGEN {
        es: "{desde} no tiene tareas de la 0.16 ni .taskcode/config.yml: no hay nada que comparar; da el commit de la 0.16 del que salio la migracion",
        en: "{desde} has neither 0.16 tasks nor .taskcode/config.yml: there is nothing to compare; give the 0.16 commit the migration came from",
    }
    INFORME_SIN_MIGRACION {
        es: "{rama} no tiene la migracion de {desde} (ningun commit con su trailer Migrado-desde): migra con actualizar --plan o da el commit del que salio",
        en: "{rama} does not have the migration of {desde} (no commit with its Migrado-desde trailer): migrate with actualizar --plan or give the commit it came from",
    }
    RECUPERAR_SIN_TAREAS {
        es: "{desde} no tiene tareas de la 0.16: no hay legado que recuperar; da el commit de la 0.16 del que salio la migracion",
        en: "{desde} has no 0.16 tasks: there is no legacy to recover; give the 0.16 commit the migration came from",
    }
    RECUPERAR_NO_UTF8 {
        es: "{tarea} de la rama de estado no es UTF-8: no se recupera nada; corrigela antes",
        en: "{tarea} on the state branch is not UTF-8: nothing is recovered; fix it first",
    }
    RECUPERAR_ILEGIBLE {
        es: "{tarea} de la rama de estado no se lee como tarea de formato 2: no se recupera nada; corrigela antes",
        en: "{tarea} on the state branch cannot be read as a format 2 task: nothing is recovered; fix it first",
    }
    RECUPERAR_REESCRITURA {
        es: "anadir el legado a {tarea} cambiaria algo fuera de legado: (o no se volveria a leer igual): no se recupera nada",
        en: "adding the legacy to {tarea} would change something outside legado: (or it would not read back the same): nothing is recovered",
    }
    INFORME_PERDIDOS {
        es: "la migracion no conserva {perdidos} datos del origen: los nombra perdido=",
        en: "the migration does not keep {perdidos} items of the source: perdido= names them",
    }
    INVENTARIO_INVALIDO {
        es: "el inventario de lo hecho a mano no vale: {error}",
        en: "the inventory of hand-made practices is not valid: {error}",
    }
    FICHERO_ILEGIBLE {
        es: "no se puede leer {ruta}: {error}",
        en: "cannot read {ruta}: {error}",
    }
    INVENTARIO_YAML {
        es: "no es una lista YAML de practicas (fichero, alcance, cubierto_por, motivo): {error}",
        en: "it is not a YAML list of practices (fichero, alcance, cubierto_por, motivo): {error}",
    }
    INVENTARIO_CAPACIDAD {
        es: "{fichero}: capacidad desconocida \"{capacidad}\"",
        en: "{fichero}: unknown capability \"{capacidad}\"",
    }
    INVENTARIO_ALCANCE {
        es: "{fichero}: alcance \"{alcance}\"; tiene que ser entero o una lista de bloques con desde, hasta y texto",
        en: "{fichero}: scope \"{alcance}\"; it must be entero or a list of blocks with desde, hasta and texto",
    }
    INVENTARIO_VACIO {
        es: "esta vacio: tiene que listar al menos una practica (fichero, alcance, cubierto_por, motivo)",
        en: "it is empty: it must list at least one practice (fichero, alcance, cubierto_por, motivo)",
    }
    INVENTARIO_BLOQUE {
        es: "{fichero}: un bloque sin lineas validas (desde empieza en 1 y hasta no puede ser menor)",
        en: "{fichero}: a block without valid lines (desde starts at 1 and hasta cannot be smaller)",
    }
    INVENTARIO_SIN_FICHERO {
        es: "{fichero}: no esta en el commit",
        en: "{fichero}: it is not in the commit",
    }
    CONFIG_INVALIDA {
        es: "la config declarada no vale: {error}",
        en: "the declared config is not valid: {error}",
    }
    CONFIG_YAML {
        es: "no es un mapa YAML con las claves de la config de la 2.0: {error}",
        en: "it is not a YAML map with the keys of the 2.0 config: {error}",
    }
    CONFIG_NO_MAPA {
        es: "tiene que ser un mapa YAML con las claves de la config de la 2.0 (verificacion, derivados...)",
        en: "it has to be a YAML map with the keys of the 2.0 config (verificacion, derivados...)",
    }
    CONFIG_016 {
        es: "la config de la 0.16 no vale, y la 0.16 tampoco arranca con ella: {error}",
        en: "the 0.16 config is not valid, and 0.16 does not start with it either: {error}",
    }
    CONFIG_016_SIN_DOS_PUNTOS {
        es: "linea {linea}: falta \":\" en \"{texto}\"",
        en: "line {linea}: missing \":\" in \"{texto}\"",
    }
    CONFIG_016_CLAVE_VACIA {
        es: "linea {linea}: la clave esta vacia",
        en: "line {linea}: the key is empty",
    }
    CONFIG_016_REPETIDA {
        es: "linea {linea}: la clave \"{clave}\" esta repetida",
        en: "line {linea}: the key \"{clave}\" is repeated",
    }
    SIN_SUBTREE {
        es: "git subtree no esta instalado (en algunas distribuciones es un paquete aparte, git-subtree); sin el no se puede llevar la historia de tareas/ a la rama de estado",
        en: "git subtree is not installed (in some distributions it is a separate package, git-subtree); without it the history of tareas/ cannot be moved to the state branch",
    }
    RAMA_PREVIA {
        es: "la rama {rama} ya existe; borrala o renombrala antes de migrar (la migracion no la toca)",
        en: "the branch {rama} already exists; delete or rename it before migrating (the migration does not touch it)",
    }
    TAREA_SIN_HASH {
        es: "{tarea} no tiene un tarea.md que la 2.0 lea; corrigelo en la 0.16 antes de migrar",
        en: "{tarea} has no tarea.md that 2.0 can read; fix it in 0.16 before migrating",
    }
    PLAN_DISTINTO {
        es: "el plan ya no es el de --simular ({esperado}); vuelve a simular y revisalo",
        en: "the plan is no longer the one from --simular ({esperado}); simulate again and review it",
    }
    PRECONDICIONES {
        es: "{n} precondiciones bloquean la migracion (las lineas de arriba); resuelvelas y vuelve a simular",
        en: "{n} preconditions block the migration (the lines above); resolve them and simulate again",
    }
    HUECOS_BLOQUEANTES {
        es: "{n} practicas hechas a mano no tienen sitio en la 2.0 (las lineas de arriba); resuelvelas y vuelve a simular",
        en: "{n} hand-made practices have no place in 2.0 (the lines above); resolve them and simulate again",
    }
    ESPERANDO_PR {
        es: "la migracion esta puesta y publicada en {estado} y {rama}; falta abrir el PR de {rama} a {base} y mergearlo: {abrir}",
        en: "the migration is in place and published on {estado} and {rama}; the PR from {rama} to {base} still has to be opened and merged: {abrir}",
    }
    /// Las ordenes para abrir el PR de `{rama}` a `{base}`, en el hueco
    /// `{abrir}` de `ESPERANDO_PR` y `DESHACER_PR`.
    ABRIR_PR {
        es: "gh pr create --base {base} --head {rama} (GitHub) o glab mr create --target-branch {base} --source-branch {rama} (GitLab)",
        en: "gh pr create --base {base} --head {rama} (GitHub) or glab mr create --target-branch {base} --source-branch {rama} (GitLab)",
    }
    PUBLICACION_A_MEDIAS {
        es: "push: {ultimo}; {que_hacer}. Lo local ya esta hecho: repite {orden} para reintentar el push",
        en: "push failed: {ultimo}; {que_hacer}. The local part is already done: run {orden} again to retry the push",
    }
    RAMA_REMOTA_DIVERGE {
        es: "origin/{rama} ya apunta a otro commit, no a {sha}, el que se publica (otro clon o una ejecucion anterior la publico): no se fuerza y repetir {orden} no lo arregla. Compara origin/{rama} con {sha} (git fetch origin y git log origin/{rama}); si lo de origin sobra, borra esa rama remota a mano y repite {orden}; si no, resuelvelo con quien la publico",
        en: "origin/{rama} already points to another commit, not to {sha}, the one being published (another clone or an earlier run published it): it is not forced and running {orden} again does not fix it. Compare origin/{rama} with {sha} (git fetch origin and git log origin/{rama}); if what is on origin is not needed, delete that remote branch by hand and run {orden} again; if not, sort it out with whoever published it",
    }
    REF_OCUPADA {
        es: "el remoto tenia origin/{rama} bloqueada por otro push en curso y no la actualizo; no es una divergencia. Lo local ya esta hecho: repite {orden} para reintentar el push",
        en: "the remote had origin/{rama} locked by another push in progress and did not update it; it is not a divergence. The local part is already done: run {orden} again to retry the push",
    }
    SIN_REMOTO {
        es: "el repo no tiene remoto origin: la migracion publica sus ramas para abrir el PR; anade origin y repite --plan (no se ha cambiado nada)",
        en: "the repo has no origin remote: the migration publishes its branches to open the PR; add origin and run --plan again (nothing was changed)",
    }
    CRITERIO_ROJO {
        es: "la migracion no pasa el criterio de salida (ADR F1-12 punto 4): {problemas}. Se ha deshecho entera y no se ha publicado nada",
        en: "the migration does not pass the exit criterion (ADR F1-12 point 4): {problemas}. It has been fully undone and nothing was published",
    }
    SIN_MIGRACION {
        es: "no hay una migracion terminada en este clon (el marcador {ruta} no existe, no dice completa o no tiene la punta de actualizar/formato-2): no hay nada que deshacer y no se ha tocado nada. --deshacer se lanza en el clon donde --plan publico la migracion, despues del merge de su PR",
        en: "there is no finished migration in this clone (the marker {ruta} does not exist, does not say complete or lacks the tip of actualizar/formato-2): there is nothing to undo and nothing was touched. --deshacer is run in the clone where --plan published the migration, after its PR was merged",
    }
    SIN_MERGE {
        es: "ni origin/{rama} ni {rama} tienen un merge cuyo segundo padre sea {formato2}, la punta de actualizar/formato-2 que publico la migracion: no se ha tocado nada. Si el PR ya se mergeo, haz git fetch y repite --deshacer (tc2 no hace fetch); si se mergeo con squash o rebase no hay merge que deshacer por PR: revierte a mano esos commits con git revert en una rama nueva y abre su PR",
        en: "neither origin/{rama} nor {rama} has a merge whose second parent is {formato2}, the tip of actualizar/formato-2 that the migration published: nothing was touched. If the PR was already merged, run git fetch and repeat --deshacer (tc2 does not fetch); if it was merged with squash or rebase there is no merge to undo through a PR: revert those commits by hand with git revert on a new branch and open its PR",
    }
    DESHACER_PR {
        es: "el revert de la migracion esta en {rama} y la rama {estado} queda congelada, las dos publicadas; falta abrir el PR de {rama} a {base} y mergearlo: {abrir}",
        en: "the revert of the migration is on {rama} and the branch {estado} is frozen, both published; the PR from {rama} to {base} still has to be opened and merged: {abrir}",
    }
    CONFLICTO_DESHACER {
        es: "revertir el merge {merge} sobre {punta} da conflictos (algo posterior toca lo mismo): no se ha tocado nada. Haz el revert a mano (git revert -m 1 {merge}) en una rama nueva y abre su PR",
        en: "reverting the merge {merge} on top of {punta} conflicts (something later touches the same): nothing was touched. Revert it by hand (git revert -m 1 {merge}) on a new branch and open its PR",
    }
    ESTADO_DIVERGE {
        es: "la rama {rama} local y origin/{rama} han divergido (otro clon publico estado que la local no tiene, y la local tiene commits que origin no tiene): no se ha tocado nada y la rama de estado no se fuerza ni se borra. Integra origin/{rama} en la local (o hablalo con quien la publico) y repite --deshacer",
        en: "the local branch {rama} and origin/{rama} have diverged (another clone published state the local one lacks, and the local one has commits origin lacks): nothing was touched and the state branch is neither forced nor deleted. Integrate origin/{rama} into the local one (or talk it over with whoever published it) and run --deshacer again",
    }
    ESTADO_REMOTO_DIVERGE {
        es: "origin/{rama} ya apunta a otro commit que no contiene {sha}, el que se publica (otro clon publico estado entre medias): no se fuerza y la rama de estado nunca se borra. Haz git fetch origin; integra origin/{rama} en la local (o hablalo con quien la publico) y repite {orden}",
        en: "origin/{rama} already points to another commit that does not contain {sha}, the one being published (another clone published state in the meantime): it is not forced and the state branch is never deleted. Run git fetch origin; integrate origin/{rama} into the local one (or talk it over with whoever published it) and run {orden} again",
    }
    ESTADO_PUBLICADO_DISTINTO {
        es: "origin/{rama} ya apunta a otro commit que no contiene {sha}, la rama de estado de esta migracion (otra migracion u otro clon publico una rama de estado distinta): no se fuerza ni se borra, y tc2 no puede resolverlo solo; repetir --plan no lo arregla. Compara origin/{rama} con {sha} (git fetch origin y git log origin/{rama}) y decidelo con quien la publico",
        en: "origin/{rama} already points to another commit that does not contain {sha}, the state branch of this migration (another migration or another clone published a different state branch): it is neither forced nor deleted, and tc2 cannot sort it out on its own; running --plan again does not fix it. Compare origin/{rama} with {sha} (git fetch origin and git log origin/{rama}) and decide it with whoever published it",
    }
    DESHACER_EXISTENTE {
        es: "ya hay una rama {rama} que no es el revert del merge {merge} (no lleva la linea Deshace: {merge}): no se ha tocado nada. Mirala; si sobra, borrala a mano y repite --deshacer",
        en: "there is already a branch {rama} that is not the revert of the merge {merge} (it lacks the line Deshace: {merge}): nothing was touched. Look at it; if it is not needed, delete it by hand and run --deshacer again",
    }
    SALTO_NO_SOPORTADO {
        es: "no hay paso del formato {falta} al siguiente: este tc2 no sabe llevar la config del formato {desde} al {actual} (no se ha cambiado nada)",
        en: "there is no step from format {falta} to the next: this tc2 cannot take the config from format {desde} to {actual} (nothing was changed)",
    }
    PASO_FALLIDO {
        es: "el paso del formato {desde} al siguiente de la config fallo: {error} (no se ha cambiado nada)",
        en: "the config step from format {desde} to the next failed: {error} (nothing was changed)",
    }
    PASO_FORMATO_FINAL {
        es: "tras los pasos la config no queda en el formato {actual}",
        en: "after the steps the config does not end in format {actual}",
    }
    TABLA_MAL_FORMADA {
        es: "la tabla de pasos de formato de este tc2 esta mal formada en el paso que sale del formato {falta} (un paso que no es N a N+1 o dos con el mismo origen): es un error del propio tc2, no del proyecto (no se ha cambiado nada)",
        en: "the format step table of this tc2 is malformed at the step leaving format {falta} (a step that is not N to N+1, or two with the same origin): it is a bug in tc2 itself, not in the project (nothing was changed)",
    }
    CADENA_APLICADA {
        es: "la config pasa del formato {desde} al {hasta} en la rama {rama}, que es local y no se ha publicado; revisala y abre el PR como cualquier cambio de codigo: {abrir}. Para descartarla antes del merge: tc2 actualizar --deshacer",
        en: "the config goes from format {desde} to {hasta} on branch {rama}, which is local and has not been published; review it and open the PR like any code change: {abrir}. To discard it before the merge: tc2 actualizar --deshacer",
    }
    CADENA_RAMA_PREVIA {
        es: "la rama {rama} ya existe (un corte anterior, o alguien la creo): no se adopta ni se toca. Descartala con tc2 actualizar --deshacer y repite --simular",
        en: "the branch {rama} already exists (an earlier cut, or someone created it): it is neither adopted nor touched. Discard it with tc2 actualizar --deshacer and run --simular again",
    }
    MIGRACION_PENDIENTE {
        es: "hay un marcador de la migracion de la 0.16 ({ruta}): la cadena de formatos no se aplica con una migracion pendiente y el marcador no se toca. Termina o deshaz esa migracion primero",
        en: "there is a 0.16 migration marker ({ruta}): the format chain is not applied while a migration is pending and the marker is not touched. Finish or undo that migration first",
    }
    CADENA_VUELTA_PARADA {
        es: "tras el fallo, la rama {rama} no se pudo borrar ({error}): queda en {sha} y HEAD sigue donde estaba; borrala con tc2 actualizar --deshacer o, si no, git update-ref -d refs/heads/{rama} {sha}",
        en: "after the failure, the branch {rama} could not be deleted ({error}): it stays at {sha} and HEAD is where it was; delete it with tc2 actualizar --deshacer or else git update-ref -d refs/heads/{rama} {sha}",
    }
    CADENA_ARBOL_TOCADO {
        es: "el cambio a {rama} fallo a mitad y dejo el arbol de trabajo tocado: la rama se borro y HEAD sigue donde estaba, pero hay cambios que no son tuyos; restauralos con git restore {ruta} (o git status para ver cuales)",
        en: "the switch to {rama} failed halfway and left the working tree touched: the branch was deleted and HEAD is where it was, but there are changes that are not yours; restore them with git restore {ruta} (or git status to see which)",
    }
    CADENA_ARBOL_SUCIO {
        es: "el arbol de trabajo tiene {n} cambio(s) sin guardar: no se deshace la cadena y no se ha tocado nada. Guardalos o descartalos y repite --deshacer",
        en: "the working tree has {n} unsaved change(s): the chain is not undone and nothing was touched. Save or discard them and run --deshacer again",
    }
    CADENA_CON_CAMBIOS {
        es: "la rama {rama} ya no es la que dejo tc2 (le faltan los trailers de la cadena, lleva commits encima o su commit toca algo mas que la config): no se borra y no se ha tocado nada. Si sobra, borrala a mano",
        en: "the branch {rama} is no longer the one tc2 left (it lacks the chain trailers, has commits on top or its commit touches more than the config): it is not deleted and nothing was touched. If it is not needed, delete it by hand",
    }
    CADENA_MERGEADA {
        es: "la cadena de {rama} ya esta en {en} (mergeada): --deshacer solo actua antes del merge y no se ha tocado nada. Para volver atras, abre un PR que revierta el merge",
        en: "the chain on {rama} is already in {en} (merged): --deshacer only acts before the merge and nothing was touched. To go back, open a PR that reverts the merge",
    }
    CADENA_RAMA_EN_USO {
        es: "la rama {rama} esta sacada en otro worktree ({ruta}): no se borra y no se ha tocado nada. Cambia ese worktree de rama y repite --deshacer",
        en: "the branch {rama} is checked out in another worktree ({ruta}): it is not deleted and nothing was touched. Switch that worktree to another branch and run --deshacer again",
    }
    CADENA_SIN_PREVIA {
        es: "la rama previa {previa} ya no existe y HEAD esta en {rama}: no hay a donde volver y no se ha tocado nada. Cambia de rama a mano y repite --deshacer",
        en: "the previous branch {previa} no longer exists and HEAD is on {rama}: there is nowhere to go back to and nothing was touched. Switch branch by hand and run --deshacer again",
    }
    WORKTREE_ENLAZADO {
        es: "la migracion se aplica desde la carpeta principal del repo, no desde un worktree enlazado",
        en: "the migration is applied from the main folder of the repo, not from a linked worktree",
    }
    NO_REANUDABLE {
        es: "hay una migracion a medias que no se puede reanudar (sus ramas o su historia ya no cuadran con el marcador): se deshace y la orden para aqui. Cuando la vuelta atras acabe, repite --simular",
        en: "there is a half-done migration that cannot be resumed (its branches or its history no longer match the marker): it is undone and the command stops here. Once the rollback finishes, run --simular again",
    }
    TERMINADA {
        es: "la migracion de este clon ya termino (marcador {ruta}): no se aplica ni se deshace nada",
        en: "this clone's migration already finished (marker {ruta}): nothing is applied or undone",
    }
    MARCADOR_INVALIDO {
        es: "el marcador {ruta} no se entiende ({error}): no se ha tocado nada. Abrelo a mano: si aun se leen sus SHA, borra las ramas {formato2} y {estado} solo si siguen en ellos; si no, compara esas ramas con git log antes de borrarlas. Despues quita /tareas/ y /.taskcodetwo/worktrees/ de .git/info/exclude si no las pusiste tu, borra .git/subtree-cache y la carpeta del marcador, y repite --simular",
        en: "the marker {ruta} cannot be understood ({error}): nothing was touched. Open it by hand: if its SHAs can still be read, delete the branches {formato2} and {estado} only if they are still at them; if not, compare those branches with git log before deleting them. Then remove /tareas/ and /.taskcodetwo/worktrees/ from .git/info/exclude if you did not add them, delete .git/subtree-cache and the marker folder, and run --simular again",
    }
    DESHACER_A_MANO {
        es: "Para deshacerla a mano: si tareas/ es un worktree de {estado}, quitalo sin forzar (git worktree remove tareas); si HEAD esta en {formato2}, vuelve a la rama \"rama\" del marcador (git switch <rama>); borra las ramas {formato2} y {estado} si siguen en los SHA de \"formato2\" y \"estado\" del marcador {ruta} (git update-ref -d refs/heads/<rama> <sha>), quita de .git/info/exclude la linea /tareas/ si \"exclude_tareas\" es true y la linea /.taskcodetwo/worktrees/ si \"exclude_worktrees\" es true, y borra .git/subtree-cache y la carpeta del marcador; despues repite --simular",
        en: "To undo it by hand: if tareas/ is a worktree of {estado}, remove it without forcing (git worktree remove tareas); if HEAD is on {formato2}, go back to the \"rama\" branch of the marker (git switch <branch>); delete the branches {formato2} and {estado} if they are still at the \"formato2\" and \"estado\" SHAs of the marker {ruta} (git update-ref -d refs/heads/<branch> <sha>), remove from .git/info/exclude the /tareas/ line if \"exclude_tareas\" is true and the /.taskcodetwo/worktrees/ line if \"exclude_worktrees\" is true, and delete .git/subtree-cache and the marker folder; then run --simular again",
    }
    HEAD_MOVIDO {
        es: "HEAD ya no esta en {sha}, el commit de {rama} con el que empezo la migracion: no se cambia de rama; repite --simular",
        en: "HEAD is no longer at {sha}, the {rama} commit the migration started from: the branch is not switched; run --simular again",
    }
    VUELTA_PARADA {
        es: "la vuelta atras se paro en el paso {paso}: {parada}. {deshacer}",
        en: "the rollback stopped at the step {paso}: {parada}. {deshacer}",
    }
    TRAS_EL_FALLO {
        es: "{fallo}; despues, {resto}",
        en: "{fallo}; then {resto}",
    }
    CONFIG_A_DECLARAR {
        es: "falta la config de la 2.0: simula y aplica con --config <ruta>",
        en: "the 2.0 config is missing: simulate and apply with --config <path>",
    }
    RAMA_MOVIDA {
        es: "la rama {rama} ya no esta en {sha}, el commit del marcador: no se borra, la vuelta atras se para y el marcador se conserva",
        en: "the branch {rama} is no longer at {sha}, the marker's commit: it is not deleted, the rollback stops and the marker is kept",
    }
    HASH_DISTINTO {
        es: "{tarea} ya no es como en el plan; vuelve a simular",
        en: "{tarea} is no longer as in the plan; simulate again",
    }
    DESTINO_REPETIDO {
        es: "dos ficheros de tareas/ irian a {ruta}",
        en: "two files of tareas/ would go to {ruta}",
    }
    LEGADO_OCUPADO {
        es: "tareas/ ya trae {ruta}, donde iria el legado de ficheros de la 0.16",
        en: "tareas/ already has {ruta}, where the 0.16 file legacy would go",
    }
    NO_SE_ADELANTO {
        es: "la rama {rama} no se pudo adelantar ({estado})",
        en: "the branch {rama} could not be advanced ({estado})",
    }
    CONFIG_CLAVE {
        es: "con la traduccion de la 0.16, {clave}: {error}",
        en: "with the 0.16 translation, {clave}: {error}",
    }
    INVENTARIO_NO_CONTIENE {
        es: "{fichero}:{desde}-{hasta} no contiene \"{texto}\"",
        en: "{fichero}:{desde}-{hasta} does not contain \"{texto}\"",
    }
    QUE_ACTUALIZAR {
        es: "Con --cli, actualiza el propio tc2 a la ultima version o a la indicada. Con --simular y --plan <hash> migra el proyecto: de la 0.16 a la 2.0, o la config 2.x a un formato nuevo en un commit de la rama local actualizar/cadena (sin publicar: el PR lo abres tu), y --deshacer la descarta antes del merge. Rechazos propios de la cadena: migracion-pendiente (migracion de la 0.16 sin terminar), rama-cadena-previa, tabla-mal-formada, salto-no-soportado y paso-fallido; de --deshacer: arbol-sucio, cadena-con-cambios, cadena-mergeada, rama-en-uso y rama-previa-ausente. Si el cambio de rama falla sale vuelta-atras=hecha o vuelta-atras=parada con lo que hacer a mano. Con --plan <hash> --confirmar so la persona confirma con su gesto (sin fetch); antes del gesto sale todo rechazo previsible (plan-distinto, precondicion, sin-remoto...) y sin-cambios, y sin personas.yml en la base no se confirma (rechazada motivo=identidad rol=persona); tras el gesto el plan se recalcula y, si ya no es el confirmado, plan-distinto sin escribir.",
        en: "With --cli, updates tc2 itself to the latest or to the given version. With --simular and --plan <hash> it migrates the project: from 0.16 to 2.0, or the 2.x config to a new format in a commit on the local branch actualizar/cadena (unpublished: you open the PR), and --deshacer discards it before the merge. Chain rejections: migracion-pendiente (an unfinished 0.16 migration), rama-cadena-previa, tabla-mal-formada, salto-no-soportado and paso-fallido; for --deshacer: arbol-sucio, cadena-con-cambios, cadena-mergeada, rama-en-uso and rama-previa-ausente. If the branch switch fails it ends with vuelta-atras=hecha or vuelta-atras=parada with what to do by hand. With --plan <hash> --confirmar so the person confirms with their gesture (no fetch); before the gesture every foreseeable rejection (plan-distinto, precondicion, sin-remoto...) and sin-cambios come out, and without personas.yml in the base nothing is confirmed (rechazada motivo=identidad rol=persona); after the gesture the plan is computed again and, if it is no longer the confirmed one, plan-distinto without writing.",
    }
    ACTUALIZAR_SIN_PERSONA {
        es: "actualizar --plan --confirmar so solo lo confirma una persona de personas.yml en la base: sin esa lista (proyecto 0.16 sin ella) la migracion sigue por terminal; el agente no migra por el camino confirmado (RR-04)",
        en: "actualizar --plan --confirmar so is only confirmed by a person in personas.yml in the base: without that list (a 0.16 project without it) the migration goes by terminal; the agent does not migrate by the confirmed path (RR-04)",
    }
    GESTIONADO_POR_PLUGIN {
        es: "este tc2 es el del plugin ({ruta}) y lo actualiza el plugin: motivo=gestionado-por-plugin arreglo=\"actualiza el plugin taskcodetwo con /plugin en Claude Code\"",
        en: "this tc2 belongs to the plugin ({ruta}) and the plugin updates it: motivo=gestionado-por-plugin arreglo=\"update the taskcodetwo plugin with /plugin in Claude Code\"",
    }
    GESTIONADO_POR_GESTOR {
        es: "este tc2 lo ha instalado {gestor} ({ruta}): actualizalo con {gestor}, no con tc2 actualizar --cli",
        en: "this tc2 was installed by {gestor} ({ruta}): update it with {gestor}, not with tc2 actualizar --cli",
    }
    BASE_URL_INVALIDA {
        es: "TC2_BASE_URL no vale ({url}): tiene que ser https, o http a 127.0.0.1:<puerto>, sin usuario. Quitala; solo sirve para ensayos",
        en: "TC2_BASE_URL is not valid ({url}): it must be https, or http to 127.0.0.1:<port>, without a user. Remove it; it is only for rehearsals",
    }
    SIN_RED {
        es: "no se pudo bajar {url}: {error}. Comprueba la conexion o el proxy y repite",
        en: "could not download {url}: {error}. Check the connection or the proxy and retry",
    }
    NO_PUBLICADA {
        es: "{url} no existe (HTTP {estado}): comprueba la version en https://github.com/charliebk/TaskCodeTwo/releases",
        en: "{url} does not exist (HTTP {estado}): check the version at https://github.com/charliebk/TaskCodeTwo/releases",
    }
    HTTP_ESTADO {
        es: "{url} respondio HTTP {estado}; repite mas tarde",
        en: "{url} answered HTTP {estado}; retry later",
    }
    REDIRECCION_NO_PERMITIDA {
        es: "{url} redirige a un destino que no es de las releases de GitHub ({destino}): no se sigue",
        en: "{url} redirects to a destination outside the GitHub releases ({destino}): not followed",
    }
    DESCARGA_GRANDE {
        es: "{url} pasa de {limite} bytes: no es un binario de tc2",
        en: "{url} is larger than {limite} bytes: it is not a tc2 binary",
    }
    SUMAS_INVALIDAS {
        es: "{url} no es un SHA256SUMS valido: {error}",
        en: "{url} is not a valid SHA256SUMS: {error}",
    }
    SIN_BINARIO {
        es: "el SHA256SUMS de {url} no trae el binario de {target}{version}",
        en: "the SHA256SUMS at {url} has no binary for {target}{version}",
    }
    VERSION_INVALIDA {
        es: "la version tiene que ser X.Y.Z o X.Y.Z-sufijo: «{version}»",
        en: "the version must be X.Y.Z or X.Y.Z-suffix: «{version}»",
    }
    SIN_PERMISO {
        es: "no se puede escribir en {ruta}: {error}. Da permiso de escritura o reinstala con la linea de instalacion",
        en: "cannot write to {ruta}: {error}. Grant write permission or reinstall with the install line",
    }
    SHA256_NO_CASA {
        es: "el sha256 de {fichero} ({obtenido}) no casa con SHA256SUMS ({esperado}): no se ha cambiado nada. Repite; si sigue, avisa en el repositorio",
        en: "the sha256 of {fichero} ({obtenido}) does not match SHA256SUMS ({esperado}): nothing was changed. Retry; if it persists, report it in the repository",
    }
    NO_ARRANCA {
        es: "el binario descargado no responde como tc2 {version} de {target}: {detalle}. No se ha cambiado nada",
        en: "the downloaded binary does not answer as tc2 {version} for {target}: {detalle}. Nothing was changed",
    }
    NO_SE_SUSTITUYE {
        es: "no se pudo sustituir {ruta}: {error}. Queda el binario anterior; cierra los tc2 abiertos y repite",
        en: "could not replace {ruta}: {error}. The previous binary is kept; close any running tc2 and retry",
    }
    ESCRITURA {
        es: "no se pudo escribir {ruta}: {error}. Comprueba el espacio libre en disco y repite; no se ha cambiado nada",
        en: "could not write {ruta}: {error}. Check the free disk space and retry; nothing was changed",
    }
    ESCRITURA_DESCARGA {
        es: "no se pudo escribir la descarga: {error}. Comprueba el espacio libre en disco y repite",
        en: "could not write the download: {error}. Check the free disk space and retry",
    }
    ATTESTATION_NO_VALIDA {
        es: "la attestation de procedencia de {fichero} no es valida ({detalle}): no se ha cambiado nada. Avisa en https://github.com/charliebk/TaskCodeTwo/issues",
        en: "the provenance attestation of {fichero} is not valid ({detalle}): nothing was changed. Report it at https://github.com/charliebk/TaskCodeTwo/issues",
    }
}
