# Referencia de tc2

<!-- Generado desde el catalogo de tc2 (tc2::referencia): no lo edites a mano. Regeneralo con TC2_ESCRIBIR_REFERENCIA=1 cargo test -p tc2 --test referencia. -->

Todas las ordenes de tc2. En el terminal, `tc2 ayuda <orden>` da lo mismo. Para empezar, la [guia de una pagina](guia.md).

| Orden | Que hace |
|---|---|
| [`actualizar`](#actualizar) | Con --cli, actualiza el propio tc2 a la ultima version o a la indicada. Con --simular y --plan <hash> migra el proyecto: de la 0.16 a la 2.0, o la config 2.x a un formato nuevo en un commit de la rama local actualizar/cadena (sin publicar: el PR lo abres tu), y --deshacer la descarta antes del merge. Rechazos propios de la cadena: migracion-pendiente (migracion de la 0.16 sin terminar), rama-cadena-previa, tabla-mal-formada, salto-no-soportado y paso-fallido; de --deshacer: arbol-sucio, cadena-con-cambios, cadena-mergeada, rama-en-uso y rama-previa-ausente. Si el cambio de rama falla sale vuelta-atras=hecha o vuelta-atras=parada con lo que hacer a mano. Con --plan <hash> --confirmar so la persona confirma con su gesto (sin fetch); antes del gesto sale todo rechazo previsible (plan-distinto, precondicion, sin-remoto...) y sin-cambios, y sin personas.yml en la base no se confirma (rechazada motivo=identidad rol=persona); tras el gesto el plan se recalcula y, si ya no es el confirmado, plan-distinto sin escribir. |
| [`actualizar-rama`](#actualizar-rama) | Trae a la rama de la tarea lo nuevo de su base. |
| [`approve`](#approve) | Aprueba el plan de una tarea o pide cambios; tambien aprueba un hito. Con --confirmar so (Windows), sin terminal: la persona confirma con Windows Hello al firmar con su clave ecdsa-sk; sin confirmacion, rechazada motivo=confirmacion, confirmacion-no-disponible o clave-sin-proteger. Antes del gesto se trae origin: si lo publicado cambio desde lo que tenia el clon (o desde --vistas), rechazada motivo=version-cambiada sin pedirlo. Con --pedir-cambios y --confirmar so, la persona confirma los cambios pedidos (verbo pedir-cambios). Con varios IDs y --vistas (la version vista de cada plan), un lote de hasta 5 con un solo desafio y un commit por tarea: se rechaza entero antes del gesto si un plan cambio (motivo=version-cambiada) y se para en el primer fallo (una linea por tarea y la de cierre lote=N hechas=k). |
| [`auto`](#auto) | Lleva una tarea por su ciclo entero en modo automatico y para en las puertas humanas. |
| [`autorrevision`](#autorrevision) | Anota una linea de la autorrevision 4D en ## Autorrevision de una tarea en curso o en revision. |
| [`ayuda`](#ayuda) | Lista las ordenes de tc2 o explica una; es lo mismo que docs/referencia.md. |
| [`board`](#board) | Muestra el tablero de tareas por estado. |
| [`carril`](#carril) | Da el carril efectivo de un cambio (rutas y tarea) con la politica de la base y, con --base, impone las puertas del carril; es lo que publica el check carril, desde un llamador en workflow_run de verificacion (docs/ci/carril.md). |
| [`compatible`](#compatible) | Dice si este tc2 admite un rango de versiones del protocolo. |
| [`confiar`](#confiar) | Confia en una orden de la configuracion del repo para que tc2 pueda ejecutarla; exige a la persona, por terminal (TC2_TOKEN_PERSONA) o con --confirmar so (firma de la huella completa del cierre con objeto=<clave> y, tras el gesto, la huella otra vez: si cambio, rechazada motivo=version-cambiada sin guardar); sin personas.yml en la base no se confirma. Un agente sale rechazada motivo=identidad rol=persona, codigo 3. |
| [`criterios`](#criterios) | Reescribe los criterios de aceptacion de una tarea no empezada (planificada, o en diseno sin plan aprobado ni ronda abierta) en un commit firmado; exige a la persona por su terminal o con --confirmar so (antes del gesto se trae origin y, si la tarea cambio, rechazada motivo=version-cambiada sin pedirlo): un agente sale rechazada motivo=identidad rol=persona, codigo 3. |
| [`dependencias`](#dependencias) | Cambia las dependencias de una tarea sin aprobar (--quitar y --poner, repetibles); exige a la persona, en su terminal (TC2_TOKEN_PERSONA) o con --confirmar so (antes del gesto se trae origin y, si la tarea cambio, rechazada motivo=version-cambiada sin pedirlo): un agente sale rechazada motivo=identidad rol=persona, codigo 3. |
| [`descartar`](#descartar) | Descarta una tarea con su motivo, sin borrarla. |
| [`desinstalar`](#desinstalar) | Quita tc2 de la maquina o del proyecto; con --simular solo muestra el plan. |
| [`doctor`](#doctor) | Comprueba que la maquina y el proyecto estan listos para trabajar. |
| [`espejo`](#espejo) | Copia el tablero en un issue de la plataforma para quien no usa tc2. |
| [`estimar`](#estimar) | Estima la duracion de una tarea o mide el error de su estimacion. |
| [`finish`](#finish) | Mergea el PR de la tarea si sus puertas estan en verde y la da por terminada. Solo la cierra la persona, en su terminal o con --confirmar so; el agente se rechaza con motivo=identidad rol=persona. Con --confirmar so (Windows, solo con modo_revision: local), sin terminal: antes del gesto se trae origin y, si la punta de la rama cambio desde lo que tenia el clon (tambien si el clon aun no la tenia), rechazada motivo=version-cambiada sin pedirlo; sin punta de la rama tras traer, rechazada motivo=sin-punta, y un hotfix (o una rama que finish no integra), rechazada motivo=carril-no-soportado, los dos sin pedir el gesto; si tras el gesto la rama mergeada no es la punta confirmada, rechazada motivo=version-cambiada rama=<r> sin escribir; la persona confirma con Windows Hello y el agente se rechaza (motivo=identidad); con puertas, rechazada motivo=modo-revision. Al cerrar lee las transcripciones de Claude Code de la maquina (CLAUDE_CONFIG_DIR o ~/.claude) y anota los tokens de los subagentes de la tarea (los que llevan su ID, y ningun otro, en la descripcion) en ## Coste, tokens_<fase> y ## Modelos, con la fase del instante en que arrancaron: agentes=<n>, o agentes=omitido:<motivo> (con-tokens si se paso --tokens, que gana). |
| [`guardar`](#guardar) | Commitea las rutas indicadas con su mensaje. |
| [`hallazgos`](#hallazgos) | Herramientas de la revision por pares: valida, agrupa y resume hallazgos. |
| [`identidad`](#identidad) | Dice con que cuenta de GitHub o GitLab trabajas; la lanzas tu, en tu terminal, fuera del agente, con TC2_TOKEN_PERSONA. |
| [`import`](#import) | Da de alta varias tareas a partir de un fichero. |
| [`init`](#init) | Prepara el proyecto para trabajar con tc2; con --simular solo muestra el plan y su hash (plan=, sin --aplicar-puertas); con --aplicar-puertas acepta los checks del PR que integro un merge commit (su segundo padre). Con --plan <hash> --confirmar so la persona confirma con su gesto ese plan (objeto=repo version=<hash>): si el plan de ahora no es el de --simular, plan-distinto sin gesto; sin nada que crear, sin-cambios sin gesto; sin personas.yml en la base no se confirma; tras el gesto el plan se recalcula y, si cambio, plan-distinto sin escribir. |
| [`liberar`](#liberar) | Suelta una tarea asignada para que otra persona pueda tomarla. Con --confirmar so (Windows), sin terminal: la persona confirma con Windows Hello; antes del gesto se trae origin y, si la tarea cambio, rechazada motivo=version-cambiada sin pedirlo. |
| [`lote`](#lote) | Encadena varias tareas en modo automatico con un presupuesto de tokens o de tiempo. |
| [`metricas`](#metricas) | Mide tiempo por fase, rondas, hallazgos y tokens por tarea y por version. |
| [`modelos`](#modelos) | Anota en ## Modelos el modelo que uso cada agente y sesion de ## Coste, leido de su transcripcion. |
| [`new`](#new) | Da de alta una tarea con su titulo, objetivo y criterios. |
| [`next`](#next) | Dice que tarea esta lista para empezar, por dependencias y prioridad; con --personas N (1 a 20) propone el reparto en N cadenas, con las esperas entre personas y los solapes por las zonas del plan. |
| [`panel`](#panel) | Sin --json arranca el panel local en 127.0.0.1 (pagina con tres familias de pestanas: Informacion y Trabajo, de solo lectura, y Accion, que solo existe con --trabajo; --puerto fija el puerto y --sin-navegador no lo abre; --trabajo admite ademas el lote de approve por POST con Origin propio, sin escribir panel.json); con --json da en JSON los datos del panel (tareas con estado, hito, persona, dependencias, tokens por fase y fechas). Sin --trabajo, de solo lectura. |
| [`pausa`](#pausa) | Pausa una tarea en curso y guarda una nota para retomarla. |
| [`plan`](#plan) | Abre la fase de diseno de una tarea y guarda su plan; antes, tc2 identidad con TC2_TOKEN_PERSONA, en tu terminal, fuera del agente. |
| [`reanudar`](#reanudar) | Retoma una tarea pausada. |
| [`reasignar`](#reasignar) | Pasa una tarea a otra persona. Solo la lanza una persona, en su terminal o con --confirmar so (antes del gesto se trae origin: un login fuera de la lista o la tarea cambiada salen rechazada sin pedirlo); el agente se rechaza con requiere-persona. |
| [`release`](#release) | Publica una version: abre y mergea el PR de develop a main con sus notas. |
| [`rellenar-coste`](#rellenar-coste) | Rellena el coste de las tareas terminadas sin tokens de diseno, implementacion ni revision con sus subagentes de Claude Code (filas agente: hasta su finish), en un solo commit; las que no tienen subagentes legibles quedan sin cifra y salen en sin-agentes=. Con --simular, solo cuenta. |
| [`replanificar`](#replanificar) | Devuelve una tarea en curso al plan (sin aprobar) para rehacerlo, conservando su rama y su worktree. |
| [`resultado`](#resultado) | Escribe el ## Resultado de una tarea en revision con el texto de un fichero. |
| [`review`](#review) | Empuja la rama de la tarea y abre su PR para la revision. |
| [`revisoras`](#revisoras) | Elige las revisoras que tocan segun las rutas cambiadas. |
| [`roadmap`](#roadmap) | Muestra el orden de las tareas por dependencias, para todo el equipo. |
| [`ronda-extra`](#ronda-extra) | Anota en ## Rondas extra una ronda de revision mas para una tarea en curso o en revision, con quien la autoriza; exige a la persona por su terminal o con --confirmar so (antes del gesto se trae origin y, si la tarea cambio, rechazada motivo=version-cambiada sin pedirlo): un agente sale rechazada motivo=identidad rol=persona, codigo 3. |
| [`seleccion`](#seleccion) | Muestra los roles que corresponden a una tarea, sin escribir nada. |
| [`start`](#start) | Toma una tarea y abre su rama. |
| [`status`](#status) | Resume el estado del proyecto en pocas lineas. |
| [`verificar`](#verificar) | Lanza la verificacion del proyecto con el perfil indicado. |
| [`version`](#version) | Muestra la version instalada de tc2 y los datos de su ejecutable. |

## actualizar

Con --cli, actualiza el propio tc2 a la ultima version o a la indicada. Con --simular y --plan <hash> migra el proyecto: de la 0.16 a la 2.0, o la config 2.x a un formato nuevo en un commit de la rama local actualizar/cadena (sin publicar: el PR lo abres tu), y --deshacer la descarta antes del merge. Rechazos propios de la cadena: migracion-pendiente (migracion de la 0.16 sin terminar), rama-cadena-previa, tabla-mal-formada, salto-no-soportado y paso-fallido; de --deshacer: arbol-sucio, cadena-con-cambios, cadena-mergeada, rama-en-uso y rama-previa-ausente. Si el cambio de rama falla sale vuelta-atras=hecha o vuelta-atras=parada con lo que hacer a mano. Con --plan <hash> --confirmar so la persona confirma con su gesto (sin fetch); antes del gesto sale todo rechazo previsible (plan-distinto, precondicion, sin-remoto...) y sin-cambios, y sin personas.yml en la base no se confirma (rechazada motivo=identidad rol=persona); tras el gesto el plan se recalcula y, si ya no es el confirmado, plan-distinto sin escribir.

```text
tc2 actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]
```

## actualizar-rama

Trae a la rama de la tarea lo nuevo de su base.

```text
tc2 actualizar-rama [--json]
```

## approve

Aprueba el plan de una tarea o pide cambios; tambien aprueba un hito. Con --confirmar so (Windows), sin terminal: la persona confirma con Windows Hello al firmar con su clave ecdsa-sk; sin confirmacion, rechazada motivo=confirmacion, confirmacion-no-disponible o clave-sin-proteger. Antes del gesto se trae origin: si lo publicado cambio desde lo que tenia el clon (o desde --vistas), rechazada motivo=version-cambiada sin pedirlo. Con --pedir-cambios y --confirmar so, la persona confirma los cambios pedidos (verbo pedir-cambios). Con varios IDs y --vistas (la version vista de cada plan), un lote de hasta 5 con un solo desafio y un commit por tarea: se rechaza entero antes del gesto si un plan cambio (motivo=version-cambiada) y se para en el primer fallo (una linea por tarea y la de cierre lote=N hechas=k).

```text
tc2 approve [--json] TASK-NNN [--pedir-cambios <fichero>] [--confirmar so] | approve [--json] TASK-NNN... --confirmar so --vistas TASK-NNN=<version>,... | approve [--json] --hito <n>
```

## auto

Lleva una tarea por su ciclo entero en modo automatico y para en las puertas humanas.

```text
tc2 auto [--json] TASK-NNN
```

## autorrevision

Anota una linea de la autorrevision 4D en ## Autorrevision de una tarea en curso o en revision.

```text
tc2 autorrevision [--json] TASK-NNN <linea 4D>
```

## ayuda

Lista las ordenes de tc2 o explica una; es lo mismo que docs/referencia.md.

```text
tc2 ayuda [--json] [<orden>]
```

## board

Muestra el tablero de tareas por estado.

```text
tc2 board [--sin-plataforma] [--json]
```

## carril

Da el carril efectivo de un cambio (rutas y tarea) con la politica de la base y, con --base, impone las puertas del carril; es lo que publica el check carril, desde un llamador en workflow_run de verificacion (docs/ci/carril.md).

```text
tc2 carril [--json] --rutas <fichero|-> [--nul] [--tarea TASK-NNN] [--base <rama> --rama <rama> [--firma <fichero>] [--revision <fichero>] [--reviews <fichero> --head <sha>]]
```

## compatible

Dice si este tc2 admite un rango de versiones del protocolo.

```text
tc2 compatible [--json] --protocolo <A-B> (A y B enteros, A <= B)
```

## confiar

Confia en una orden de la configuracion del repo para que tc2 pueda ejecutarla; exige a la persona, por terminal (TC2_TOKEN_PERSONA) o con --confirmar so (firma de la huella completa del cierre con objeto=<clave> y, tras el gesto, la huella otra vez: si cambio, rechazada motivo=version-cambiada sin guardar); sin personas.yml en la base no se confirma. Un agente sale rechazada motivo=identidad rol=persona, codigo 3.

```text
tc2 confiar [--json] <clave> [--confirmar so]
```

## criterios

Reescribe los criterios de aceptacion de una tarea no empezada (planificada, o en diseno sin plan aprobado ni ronda abierta) en un commit firmado; exige a la persona por su terminal o con --confirmar so (antes del gesto se trae origin y, si la tarea cambio, rechazada motivo=version-cambiada sin pedirlo): un agente sale rechazada motivo=identidad rol=persona, codigo 3.

```text
tc2 criterios [--json] TASK-NNN --criterio "<texto>"... [--confirmar so]
```

## dependencias

Cambia las dependencias de una tarea sin aprobar (--quitar y --poner, repetibles); exige a la persona, en su terminal (TC2_TOKEN_PERSONA) o con --confirmar so (antes del gesto se trae origin y, si la tarea cambio, rechazada motivo=version-cambiada sin pedirlo): un agente sale rechazada motivo=identidad rol=persona, codigo 3.

```text
tc2 dependencias [--json] TASK-NNN [--quitar TASK-AAA]... [--poner TASK-BBB]... [--confirmar so]
```

## descartar

Descarta una tarea con su motivo, sin borrarla.

```text
tc2 descartar [--json] TASK-NNN "<motivo>"
```

## desinstalar

Quita tc2 de la maquina o del proyecto; con --simular solo muestra el plan.

```text
tc2 desinstalar (--maquina | --proyecto) [--simular] [--config] [--borrar-tareas <rama>] [--json]; --config y --borrar-tareas solo con --proyecto.
```

## doctor

Comprueba que la maquina y el proyecto estan listos para trabajar.

```text
tc2 doctor [--recursos] [--json]
```

## espejo

Copia el tablero en un issue de la plataforma para quien no usa tc2.

```text
tc2 espejo [--json]
```

## estimar

Estima la duracion de una tarea o mide el error de su estimacion.

```text
tc2 estimar [--json] [TASK-NNN | --error TASK-NNN]
```

## finish

Mergea el PR de la tarea si sus puertas estan en verde y la da por terminada. Solo la cierra la persona, en su terminal o con --confirmar so; el agente se rechaza con motivo=identidad rol=persona. Con --confirmar so (Windows, solo con modo_revision: local), sin terminal: antes del gesto se trae origin y, si la punta de la rama cambio desde lo que tenia el clon (tambien si el clon aun no la tenia), rechazada motivo=version-cambiada sin pedirlo; sin punta de la rama tras traer, rechazada motivo=sin-punta, y un hotfix (o una rama que finish no integra), rechazada motivo=carril-no-soportado, los dos sin pedir el gesto; si tras el gesto la rama mergeada no es la punta confirmada, rechazada motivo=version-cambiada rama=<r> sin escribir; la persona confirma con Windows Hello y el agente se rechaza (motivo=identidad); con puertas, rechazada motivo=modo-revision. Al cerrar lee las transcripciones de Claude Code de la maquina (CLAUDE_CONFIG_DIR o ~/.claude) y anota los tokens de los subagentes de la tarea (los que llevan su ID, y ningun otro, en la descripcion) en ## Coste, tokens_<fase> y ## Modelos, con la fase del instante en que arrancaron: agentes=<n>, o agentes=omitido:<motivo> (con-tokens si se paso --tokens, que gana).

```text
tc2 finish [--json] TASK-NNN [--tokens diseno=N,implementacion=N,revision=N] [--confirmar so] (tokens de los subagentes de cada fase)
```

## guardar

Commitea las rutas indicadas con su mensaje.

```text
tc2 guardar "<mensaje>" <rutas...> [--json]
```

## hallazgos

Herramientas de la revision por pares: valida, agrupa y resume hallazgos.

```text
tc2 hallazgos [--json] validar --respuesta <fichero> --diff <fichero> --revisora <id> [--informe <informe.json>] [--abiertos <abiertos.json>] [--salida <salida.json>] [--resumen <salida.md>] [--prosa <salida.md>] | hallazgos [--json] veredicto --salida <carpeta> [--hallazgos <salida-de-validar.json>]... [--extra <lineas.txt>] [--ronda <ronda.json>] | hallazgos [--json] anterior --check-runs <json>... [--origen <app-id>] | hallazgos [--json] ronda (--check-runs <json>... [--anotaciones <json>]... --rutas <fichero-nul> [--tarea TASK-NNN] [--origen <app-id>] | --tarea TASK-NNN --local [--rutas <fichero-nul>]) --salida <carpeta> | hallazgos [--json] abiertos --ronda <ronda.json> --detalle <detalle.json> --salida <carpeta> | hallazgos [--json] desde --anterior <sha> --head <sha> --base <ref> | hallazgos [--json] prompt --revisora <id> --contexto <fichero> [--skill <SKILL.md>] [--seccion <seccion.md>] [--abiertos <abiertos.md>] [--candidatos <candidatos.md>] --diff <fichero> --bytes <n> --tope <n> --salida <prompt.md> | hallazgos [--json] candidatos --base <ref> [--head <ref>] | hallazgos [--json] auditorias --anterior <auditoria.md> --nueva <auditoria.md> | hallazgos [--json] instrucciones
```

## identidad

Dice con que cuenta de GitHub o GitLab trabajas; la lanzas tu, en tu terminal, fuera del agente, con TC2_TOKEN_PERSONA.

```text
tc2 identidad [--json]
```

## import

Da de alta varias tareas a partir de un fichero.

```text
tc2 import [--json] [--simular] [--sprint <N>] <fichero>
```

## init

Prepara el proyecto para trabajar con tc2; con --simular solo muestra el plan y su hash (plan=, sin --aplicar-puertas); con --aplicar-puertas acepta los checks del PR que integro un merge commit (su segundo padre). Con --plan <hash> --confirmar so la persona confirma con su gesto ese plan (objeto=repo version=<hash>): si el plan de ahora no es el de --simular, plan-distinto sin gesto; sin nada que crear, sin-cambios sin gesto; sin personas.yml en la base no se confirma; tras el gesto el plan se recalcula y, si cambio, plan-distinto sin escribir.

```text
tc2 init [--simular] [--aplicar-puertas] [--json] | init --plan <hash> --confirmar so [--json]
```

## liberar

Suelta una tarea asignada para que otra persona pueda tomarla. Con --confirmar so (Windows), sin terminal: la persona confirma con Windows Hello; antes del gesto se trae origin y, si la tarea cambio, rechazada motivo=version-cambiada sin pedirlo.

```text
tc2 liberar [--json] TASK-NNN [--confirmar so]
```

## lote

Encadena varias tareas en modo automatico con un presupuesto de tokens o de tiempo.

```text
tc2 lote [--json] <TASK-a..TASK-b | TASK-a TASK-b ...> --nombre <nombre> [--reanudar] [--presupuesto-tokens <N>] [--presupuesto-tiempo <minutos>] [--informe] (enteros mayores que 0)
```

## metricas

Mide tiempo por fase, rondas, hallazgos y tokens por tarea y por version.

```text
tc2 metricas [--json] [--por-version | --informe X.Y.Z | --acierto] [--hasta AAAA-MM-DD] [--repo DIR]...
```

## modelos

Anota en ## Modelos el modelo que uso cada agente y sesion de ## Coste, leido de su transcripcion.

```text
tc2 modelos [--json] TASK-NNN
```

## new

Da de alta una tarea con su titulo, objetivo y criterios.

```text
tc2 new [--json] "<titulo>" [--tipo <tipo>] [--objetivo "<texto>"] [--criterio "<texto>"]... [--etiqueta <e>]... [--complejidad <c>] [--sprint <N>] [--dependencia TASK-NNN]...
```

## next

Dice que tarea esta lista para empezar, por dependencias y prioridad; con --personas N (1 a 20) propone el reparto en N cadenas, con las esperas entre personas y los solapes por las zonas del plan.

```text
tc2 next [--json] [--personas N]
```

## panel

Sin --json arranca el panel local en 127.0.0.1 (pagina con tres familias de pestanas: Informacion y Trabajo, de solo lectura, y Accion, que solo existe con --trabajo; --puerto fija el puerto y --sin-navegador no lo abre; --trabajo admite ademas el lote de approve por POST con Origin propio, sin escribir panel.json); con --json da en JSON los datos del panel (tareas con estado, hito, persona, dependencias, tokens por fase y fechas). Sin --trabajo, de solo lectura.

```text
tc2 panel [--json] [--puerto N] [--sin-navegador] [--trabajo]
```

## pausa

Pausa una tarea en curso y guarda una nota para retomarla.

```text
tc2 pausa [--json] TASK-NNN [--nota "<texto>"] [--sesion <id>]
```

## plan

Abre la fase de diseno de una tarea y guarda su plan; antes, tc2 identidad con TC2_TOKEN_PERSONA, en tu terminal, fuera del agente.

```text
tc2 plan [--json] TASK-NNN [--carril fix|funcionalidad|riesgo-alto] | plan guardar [--json] TASK-NNN <destino> <fichero>
```

## reanudar

Retoma una tarea pausada.

```text
tc2 reanudar [--json] TASK-NNN
```

## reasignar

Pasa una tarea a otra persona. Solo la lanza una persona, en su terminal o con --confirmar so (antes del gesto se trae origin: un login fuera de la lista o la tarea cambiada salen rechazada sin pedirlo); el agente se rechaza con requiere-persona.

```text
tc2 reasignar [--json] TASK-NNN <login> [--confirmar so]
```

## release

Publica una version: abre y mergea el PR de develop a main con sus notas.

```text
tc2 release [--json] vX.Y.Z
```

## rellenar-coste

Rellena el coste de las tareas terminadas sin tokens de diseno, implementacion ni revision con sus subagentes de Claude Code (filas agente: hasta su finish), en un solo commit; las que no tienen subagentes legibles quedan sin cifra y salen en sin-agentes=. Con --simular, solo cuenta.

```text
tc2 rellenar-coste [--json] [--simular]
```

## replanificar

Devuelve una tarea en curso al plan (sin aprobar) para rehacerlo, conservando su rama y su worktree.

```text
tc2 replanificar [--json] TASK-NNN
```

## resultado

Escribe el ## Resultado de una tarea en revision con el texto de un fichero.

```text
tc2 resultado [--json] TASK-NNN <fichero>
```

## review

Empuja la rama de la tarea y abre su PR para la revision.

```text
tc2 review [--json] TASK-NNN [--informe <dir>]; --informe, solo con modo_revision: local, guarda la salida de tc2 hallazgos veredicto --salida <dir>
```

## revisoras

Elige las revisoras que tocan segun las rutas cambiadas.

```text
tc2 revisoras [--json] --rutas <fichero|-> [--nul] [--tarea TASK-NNN] [--carril <carril>] [--complejidad <nivel>] [--plugin <nombre>=<carpeta>]... [--informe <fichero> --seccion <salida> [--artefacto <nombre>]] [--ronda <n>] [--detalle <salida.json>]
```

## roadmap

Muestra el orden de las tareas por dependencias, para todo el equipo.

```text
tc2 roadmap [--comparar | --escribir | --grafo] [--json]
```

## ronda-extra

Anota en ## Rondas extra una ronda de revision mas para una tarea en curso o en revision, con quien la autoriza; exige a la persona por su terminal o con --confirmar so (antes del gesto se trae origin y, si la tarea cambio, rechazada motivo=version-cambiada sin pedirlo): un agente sale rechazada motivo=identidad rol=persona, codigo 3.

```text
tc2 ronda-extra [--json] TASK-NNN "<motivo>" [--confirmar so]
```

## seleccion

Muestra los roles que corresponden a una tarea, sin escribir nada.

```text
tc2 seleccion [--json] TASK-NNN | --tarea-fichero <tarea.md> [--rutas <fichero>]; da la tarea por su ID (rama de estado) o por fichero
```

## start

Toma una tarea y abre su rama.

```text
tc2 start [--json] TASK-NNN
```

## status

Resume el estado del proyecto en pocas lineas.

```text
tc2 status [--json] | status --seguir
```

## verificar

Lanza la verificacion del proyecto con el perfil indicado.

```text
tc2 verificar [--json] --perfil <rapida|impacto|completa|pesada> [--hook]
```

## version

Muestra la version instalada de tc2 y los datos de su ejecutable.

```text
tc2 version [--json]
```
