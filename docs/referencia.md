# Referencia de tc2

<!-- Generado desde el catalogo de tc2 (tc2::referencia): no lo edites a mano. Regeneralo con TC2_ESCRIBIR_REFERENCIA=1 cargo test -p tc2 --test referencia. -->

Todas las ordenes de tc2. En el terminal, `tc2 ayuda <orden>` da lo mismo. Para empezar, la [guia de una pagina](guia.md).

| Orden | Que hace |
|---|---|
| [`actualizar`](#actualizar) | Con --simular, dice que cambiaria al pasar el proyecto de la 0.16 a la 2.0; con --plan, aplica ese plan y publica sus ramas para abrir el PR; con --cli, actualiza el propio tc2 a la ultima version o a la indicada. |
| [`actualizar-rama`](#actualizar-rama) | Trae a la rama de la tarea lo nuevo de su base. |
| [`approve`](#approve) | Aprueba el plan de una tarea o pide cambios; tambien aprueba un hito. |
| [`auto`](#auto) | Lleva una tarea por su ciclo entero en modo automatico y para en las puertas humanas. |
| [`autorrevision`](#autorrevision) | Anota una linea de la autorrevision 4D en ## Autorrevision de una tarea en curso o en revision. |
| [`ayuda`](#ayuda) | Lista las ordenes de tc2 o explica una; es lo mismo que docs/referencia.md. |
| [`board`](#board) | Muestra el tablero de tareas por estado. |
| [`carril`](#carril) | Da el carril efectivo de un cambio (rutas y tarea) con la politica de la base; es lo que publica el check carril. |
| [`compatible`](#compatible) | Dice si este tc2 admite un rango de versiones del protocolo. |
| [`confiar`](#confiar) | Confia en una orden de la configuracion del repo para que tc2 pueda ejecutarla. |
| [`descartar`](#descartar) | Descarta una tarea con su motivo, sin borrarla. |
| [`desinstalar`](#desinstalar) | Quita tc2 de la maquina o del proyecto; con --simular solo muestra el plan. |
| [`doctor`](#doctor) | Comprueba que la maquina y el proyecto estan listos para trabajar. |
| [`espejo`](#espejo) | Copia el tablero en un issue de la plataforma para quien no usa tc2. |
| [`estimar`](#estimar) | Estima la duracion de una tarea o mide el error de su estimacion. |
| [`finish`](#finish) | Mergea el PR de la tarea si sus puertas estan en verde y la da por terminada. |
| [`guardar`](#guardar) | Commitea las rutas indicadas con su mensaje. |
| [`hallazgos`](#hallazgos) | Herramientas de la revision por pares: valida, agrupa y resume hallazgos. |
| [`identidad`](#identidad) | Dice con que cuenta de GitHub o GitLab trabajas. |
| [`import`](#import) | Da de alta varias tareas a partir de un fichero. |
| [`init`](#init) | Prepara el proyecto para trabajar con tc2; con --simular solo muestra el plan. |
| [`liberar`](#liberar) | Suelta una tarea asignada para que otra persona pueda tomarla. |
| [`lote`](#lote) | Encadena varias tareas en modo automatico con un presupuesto de tokens o de tiempo. |
| [`metricas`](#metricas) | Mide tiempo por fase, rondas, hallazgos y tokens por tarea y por version. |
| [`modelos`](#modelos) | Anota en ## Modelos el modelo que uso cada agente y sesion de ## Coste, leido de su transcripcion. |
| [`new`](#new) | Da de alta una tarea con su titulo, objetivo y criterios. |
| [`next`](#next) | Dice que tarea esta lista para empezar, por dependencias y prioridad. |
| [`pausa`](#pausa) | Pausa una tarea en curso y guarda una nota para retomarla. |
| [`plan`](#plan) | Abre la fase de diseno de una tarea y guarda su plan. |
| [`reanudar`](#reanudar) | Retoma una tarea pausada. |
| [`reasignar`](#reasignar) | Pasa una tarea a otra persona. |
| [`release`](#release) | Publica una version: abre y mergea el PR de develop a main con sus notas. |
| [`resultado`](#resultado) | Escribe el ## Resultado de una tarea en revision con el texto de un fichero. |
| [`review`](#review) | Empuja la rama de la tarea y abre su PR para la revision. |
| [`revisoras`](#revisoras) | Elige las revisoras que tocan segun las rutas cambiadas. |
| [`roadmap`](#roadmap) | Muestra el orden de las tareas por dependencias, para todo el equipo. |
| [`seleccion`](#seleccion) | Muestra los roles que corresponden a una tarea, sin escribir nada. |
| [`start`](#start) | Toma una tarea y abre su rama. |
| [`status`](#status) | Resume el estado del proyecto en pocas lineas. |
| [`verificar`](#verificar) | Lanza la verificacion del proyecto con el perfil indicado. |
| [`version`](#version) | Muestra la version instalada de tc2 y los datos de su ejecutable. |

## actualizar

Con --simular, dice que cambiaria al pasar el proyecto de la 0.16 a la 2.0; con --plan, aplica ese plan y publica sus ramas para abrir el PR; con --cli, actualiza el propio tc2 a la ultima version o a la indicada.

```text
tc2 actualizar --simular [--inventario <fichero>] [--config <fichero>] [--json] (plan de migracion del proyecto de la 0.16 a la 2.0, sin tocar nada; --config da los valores de la config de la 2.0 que la 0.16 no tiene) | actualizar --plan <hash> [--inventario <fichero>] [--config <fichero>] [--json] (aplica el plan si sigue siendo el de --simular y nada lo bloquea, y publica sus ramas para abrir el PR) | actualizar --deshacer [--json] (tras el merge del PR de la migracion, deja su revert en actualizar/deshacer y la rama de estado congelada, las publica sin forzar ni borrar nada y pide el PR del revert) | actualizar --informe --desde <sha> [--json] (sin escribir nada, compara por tarea, campo y fichero el commit <sha> de la 0.16 con lo que su migracion escribio en la rama de estado, mas las claves de legado: que anadieron despues las recuperaciones de <sha> (recuperaciones=N); sale con perdidos=0 o con cada perdido) | actualizar --simular --desde <sha> [--json] y actualizar --plan <hash> --desde <sha> [--json] (en un proyecto ya migrado desde <sha>, anade bajo legado: de cada tarea de la rama de estado las claves de la 0.16 que le faltan, sin tocar nada mas, en un commit sin forzar; si la rama de estado ya no es la simulada, para) | actualizar --cli [--comprobar] [--version <X.Y.Z>] [--json]
```

## actualizar-rama

Trae a la rama de la tarea lo nuevo de su base.

```text
tc2 actualizar-rama [--json]
```

## approve

Aprueba el plan de una tarea o pide cambios; tambien aprueba un hito.

```text
tc2 approve [--json] TASK-NNN [--pedir-cambios <fichero>] | approve [--json] --hito <n>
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

Da el carril efectivo de un cambio (rutas y tarea) con la politica de la base; es lo que publica el check carril.

```text
tc2 carril [--json] --rutas <fichero|-> [--nul] [--tarea TASK-NNN]
```

## compatible

Dice si este tc2 admite un rango de versiones del protocolo.

```text
tc2 compatible [--json] --protocolo <A-B> (A y B enteros, A <= B)
```

## confiar

Confia en una orden de la configuracion del repo para que tc2 pueda ejecutarla.

```text
tc2 confiar [--json] <clave>
```

## descartar

Descarta una tarea con su motivo, sin borrarla.

```text
tc2 descartar [--json] TASK-NNN "<motivo>"
```

## desinstalar

Quita tc2 de la maquina o del proyecto; con --simular solo muestra el plan.

```text
tc2 desinstalar (--maquina | --proyecto) [--simular] [--config] [--borrar-tareas <rama>] [--json]; --config y --borrar-tareas solo con --proyecto. Lo de TaskCode (0.16 a 0.2x): desinstalar --taskcode --proyecto --desde <sha> [--simular] [--json]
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

Mergea el PR de la tarea si sus puertas estan en verde y la da por terminada.

```text
tc2 finish [--json] TASK-NNN
```

## guardar

Commitea las rutas indicadas con su mensaje.

```text
tc2 guardar "<mensaje>" <rutas...> [--json]
```

## hallazgos

Herramientas de la revision por pares: valida, agrupa y resume hallazgos.

```text
tc2 hallazgos [--json] validar --respuesta <fichero> --diff <fichero> --revisora <id> [--informe <informe.json>] [--abiertos <abiertos.json>] [--salida <salida.json>] [--resumen <salida.md>] [--prosa <salida.md>] | hallazgos [--json] veredicto --salida <carpeta> [--hallazgos <salida-de-validar.json>]... [--extra <lineas.txt>] [--ronda <ronda.json>] | hallazgos [--json] anterior --check-runs <json>... [--origen <app-id>] | hallazgos [--json] ronda --check-runs <json>... [--anotaciones <json>]... --rutas <fichero-nul> [--tarea TASK-NNN] [--origen <app-id>] --salida <carpeta> | hallazgos [--json] abiertos --ronda <ronda.json> --detalle <detalle.json> --salida <carpeta> | hallazgos [--json] desde --anterior <sha> --head <sha> --base <ref> | hallazgos [--json] prompt --revisora <id> --contexto <fichero> [--skill <SKILL.md>] [--seccion <seccion.md>] [--abiertos <abiertos.md>] [--candidatos <candidatos.md>] --diff <fichero> --bytes <n> --tope <n> --salida <prompt.md> | hallazgos [--json] candidatos --base <ref> [--head <ref>] | hallazgos [--json] auditorias --anterior <auditoria.md> --nueva <auditoria.md> | hallazgos [--json] instrucciones
```

## identidad

Dice con que cuenta de GitHub o GitLab trabajas.

```text
tc2 identidad [--json]
```

## import

Da de alta varias tareas a partir de un fichero.

```text
tc2 import [--json] [--simular] [--sprint <N>] <fichero>
```

## init

Prepara el proyecto para trabajar con tc2; con --simular solo muestra el plan.

```text
tc2 init [--simular] [--aplicar-puertas] [--json]
```

## liberar

Suelta una tarea asignada para que otra persona pueda tomarla.

```text
tc2 liberar [--json] TASK-NNN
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

Dice que tarea esta lista para empezar, por dependencias y prioridad.

```text
tc2 next [--json]
```

## pausa

Pausa una tarea en curso y guarda una nota para retomarla.

```text
tc2 pausa [--json] TASK-NNN [--nota "<texto>"] [--sesion <id>]
```

## plan

Abre la fase de diseno de una tarea y guarda su plan.

```text
tc2 plan [--json] TASK-NNN [--carril fix|funcionalidad|riesgo-alto] | plan guardar [--json] TASK-NNN <destino> <fichero>
```

## reanudar

Retoma una tarea pausada.

```text
tc2 reanudar [--json] TASK-NNN
```

## reasignar

Pasa una tarea a otra persona.

```text
tc2 reasignar [--json] TASK-NNN <login>
```

## release

Publica una version: abre y mergea el PR de develop a main con sus notas.

```text
tc2 release [--json] vX.Y.Z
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
