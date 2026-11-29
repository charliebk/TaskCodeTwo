# Peticion de revision — TASK-117 (ronda 1)

- Tarea: TASK-117 — Seguimiento de F2-14: menores aceptados de tc2 desinstalar
- Rama revisada: fix/task-117-seguimiento-de-f2-14-menores-aceptados-d
- Rama base: develop
- Commit revisado (HEAD): f2096f0457de8f5abe273ddf56e0d748b7d2db62
- Fecha: 2026-11-29
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-117 (criterios de aceptacion y plan)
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
informe de esta ronda (informe-revision-1-code-quality-reviewer.md), sin borrar la
peticion.

## Contexto permitido

Lee solo esto: el enunciado y el plan de la tarea, y los ficheros de tu parte del diff.
Si necesitas algo mas, leelo y anotalo con su motivo en `## Lecturas fuera del
contexto permitido` de tu informe.

- tareas/03-en-revision/TASK-117/tarea.md
- tareas/03-en-revision/TASK-117/planificacion/
- docs/distribucion/instalar.md

## Commits a revisar (git log develop..HEAD)

````
f2096f0 fix(TASK-117): resultado y autorrevision
2da1200 fix(TASK-117): menores aceptados de tc2 desinstalar (F2-14)
b94a6c6 chore(TASK-117): tarea en curso
````

## Diff de tu dominio (1 fichero(s) de 11; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/docs/distribucion/instalar.md b/docs/distribucion/instalar.md
index 6363c94..8a2175b 100644
--- a/docs/distribucion/instalar.md
+++ b/docs/distribucion/instalar.md
@@ -160,7 +160,9 @@ tc2 desinstalar --maquina
 - **Qué quita `--maquina`** (solo lo que reconoce por su ruta, sus marcas o
   su `command` exactos): el binario de `TC2_INSTALL_DIR` y del directorio por
   defecto (si es este `tc2`, está en la carpeta propia de Windows o responde
-  a `tc2 version --json`; otro `tc2` queda `dueno=ajeno`), su `tc2.exe.old` y los temporales `.tc2-*.descarga` y
+  a `tc2 version --json`; otro `tc2` queda `dueno=ajeno`, con
+  `motivo=no-es-tc2` si arranca y no responde como `tc2` o
+  `motivo=no-arranca` si no se puede ejecutar), su `tc2.exe.old` y los temporales `.tc2-*.descarga` y
   `.tc2.nuevo.*`; el bloque entre marcas de `~/.profile`, `~/.bashrc`,
   `~/.zshrc` y `~/.bash_profile` (el resto del perfil queda igual byte a
   byte, salvo el salto de línea final que `install.sh` añadió a un perfil que
@@ -171,7 +173,15 @@ tc2 desinstalar --maquina
   (`taskcodetwo/cli/`), y la `statusLine` de `~/.claude/settings.json` solo si
   su `command` es exactamente `tc2 estado --stdin`, sin contar los espacios
   de los extremos (sin tocar ningún otro byte del fichero). Los ficheros se
-  reescriben de una vez (temporal y renombrado).
+  reescriben de una vez (temporal y renombrado; un enlace simbólico, en su
+  destino): hace falta poder escribir en
+  su carpeta, y un fichero con enlaces duros (*hard links*) queda separado de
+  los demás nombres, que conservan el contenido anterior.
+- **`version --json` también con `--simular`**: para saber si un `tc2` de
+  `TC2_INSTALL_DIR` o de `~/.local/bin` es nuestro, `desinstalar` lo ejecuta
+  (`<binario> version --json`, como mucho 10 s) aunque sea una simulación; si
+  no, el plan simulado no diría lo mismo que el real (plan como dato, F1-12).
+  No se ejecuta el de la carpeta propia de Windows ni el que está en marcha.
 - **En Windows, el `tc2.exe` en marcha** no se puede borrar: lo borra un
   proceso auxiliar en cuanto `tc2` sale (como mucho 10 s; `motivo=al-salir`).
   Si otro proceso está ejecutando ese binario, su grupo (binario, `.old`,
@@ -179,7 +189,8 @@ tc2 desinstalar --maquina
   resto se quita y la orden sale `rechazada` (3).
 - **Qué no toca**: los hooks de un `settings.json` (si uno nombra `tc2`, lo
   avisa); el plugin y el marketplace, que son de Claude Code (imprime
-  `claude plugin uninstall 'taskcodetwo@<marketplace>' --scope <scope>`); un
+  `claude plugin uninstall taskcodetwo@<marketplace> --scope <scope>`, sin
+  comillas: vale igual en `cmd.exe`, PowerShell y `sh`); un
   `tc2` de la caché del plugin o de un gestor de paquetes (imprime la orden
   del gestor: `npm uninstall -g taskcodetwo`, `brew uninstall taskcodetwo`,
   `winget uninstall taskcodetwo`, `scoop uninstall taskcodetwo` o `cargo
@@ -194,7 +205,10 @@ tc2 desinstalar --maquina
   `rechazada` sin tocar nada. Nunca usa la red ni toca el remoto.
 - **Con confirmación**: `.taskcode/config.yml` (solo la de formato 2, la que
   lee `tc2`) y `.taskcode/personas.yml` solo con `--config`; con la config de
-  la 0.16, las dos se quedan, porque son compartidas; la rama local
+  la 0.16, las dos se quedan, porque son compartidas; una de formato 2 que
+  no cumple el esquema (quizá a medio editar) no se borra ni con `--config`:
+  queda `decision=persona motivo=config-invalida` con la orden que la borra;
+  la rama local
   `taskcodetwo/tareas` y las refs `refs/taskcodetwo/*` solo con
   `--borrar-tareas taskcodetwo/tareas` (el nombre exacto). La rama remota
   nunca: imprime `git push origin --delete taskcodetwo/tareas` para que lo
````

## Excluido del diff (4 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-117/tarea.md                                                     |  48 -----------------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-117/planificacion/brainstorm/peticion-plan-1.md |   0
 tareas/{01-en-diseno => 02-en-curso}/TASK-117/planificacion/plan-final.md                 |   0
 tareas/02-en-curso/TASK-117/tarea.md                                                      | 139 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 4 files changed, 139 insertions(+), 48 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `Veredicto` (crates/tc2/src/desinstalar/maquina.rs:364) ~ `Veredicto` (crates/tc2/src/hallazgos/mod.rs:1385), `veredicto` (crates/tc2/src/hallazgos/mod.rs:1486), `veredicto` (crates/tc2/src/hallazgos/orden.rs:340) y 1 mas
- `ruta` (crates/tc2/src/instalacion.rs:137) ~ `ruta` (crates/tc2/src/estado/frescura.rs:205), `ruta` (crates/tc2/src/hallazgos/orden.rs:128), `ruta` (crates/tc2/src/identidad.rs:221) y 5 mas

