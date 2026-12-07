# Auditoría TaskCodeTwo — 2026-12-04

¿Seguir? **Sí, si se recorta el alcance y se cierra lo que ya está construido.
No, si se sigue el backlog tal cual (panel, memoria, más auditorías largas,
plugin solo de Claude).**

El núcleo (fases 1 a 7) ya está programado y es la parte que justifica el
proyecto. Tirarlo ahora desperdicia ese trabajo. Seguir ampliándolo antes de
demostrar dos hosts, tokens y dos personas convierte un CLI casi terminado en
un producto que no se acaba.

- Commit auditado: `7618c6f5a1dd8c3e37038897e2a0ce1d7328b1a3` (`develop`, árbol limpio).
- Qué se hizo: lectura del plan, del tablero, del plugin, del medidor de coste
  y comprobaciones puntuales del código. No se compiló ni se corrió la suite.
  No se repitió la lectura línea a línea de las auditorías del 22 y del 25 de
  noviembre. No se modificó código de producto.
- Documentos previos: [auditoría 4D del 2026-11-22](../auditoria-4d.md),
  [auditoría 4D del 2026-11-25](../auditoria-4d-2026-11-25.md),
  [plan](../plan/PLAN-TASKCODE-2.md),
  [requisitos](../plan/REQUISITOS-FUNCIONALES.md).

## 1. Decisión

| Camino | Qué implica | Veredicto |
|---|---|---|
| Parar y archivar | Se pierde un CLI de Git, estado, revisión y release que ya existe | No compensa |
| Seguir el plan entero (fases 8, 9 y 11, y el texto de salida que aún pide la fase 10) | Meses más, sin prueba de equipo ni de ahorro de tokens, y un panel encima | No |
| Cerrar una 2.0 pequeña | Corregir el plan, dos skins (Claude y Grok Build), medir tokens de verdad, probar dos personas, un piloto, y parar | **Sí** |

La 2.0 pequeña es un plugin fino sobre el CLI que ya existe. La API es
`tc2 <orden> --json`. Claude Code y Grok Build solo instalan skills, lanzan
el subagente y dicen de dónde salen los tokens. Si un host no da el uso, el
CLI responde `tokens=sin-fuente` y no inventa la cifra.

## 2. Qué está hecho y qué no

Tablero `docs/BOARD.md`, generado el 2026-12-02: 145 tareas terminadas, 29
planificadas, ninguna en curso. Todo lo terminado figura a nombre de una sola
persona. El repo se construye con TaskCode 0.16: las carpetas
`tareas/00-planificadas` y `tareas/04-terminadas` son el modelo que la 2.0
declara inservible para un equipo. El tablero lo escribe `taskctl finish`, no
`tc2`.

| Bloque | Estado |
|---|---|
| Fase 1, ADR | Cerrada |
| Fases 2 a 7: Git, rama de estado, IDs, GitHub y GitLab, init, plan, approve, modo automático, lote, CI, revisión, finish, release | Programadas y dadas por terminadas. Son el grueso del código: unas 74 000 líneas de Rust de producción y unas 32 000 de tests |
| Fase 8: presupuesto de tokens por carril, iteración del método, espejo en issues, guía, acierto de skills, métricas al cerrar | Planificada (TASK-059, 060, 061, 062, 089, 090). `tc2 metricas` lee cifras si alguien las escribió; el presupuesto no existe |
| Fase 9: migrar un proyecto 0.16, tres personas a la vez, seguridad, piloto, publicar 2.0.0 | Planificada (TASK-063 a 072, 091, 092, 093). Sin esto no hay relevo (TASK-040) |
| Fase 10, memoria e índice | Descartada el 2026-11-16. Bien descartada. La sección 9 del plan sigue exigiéndola |
| Fase 11, panel web | Ocho tareas planificadas (TASK-129 a 136). Producto nuevo encima de uno que no cierra |

## 3. Plugin en Claude y en Grok Build

Hoy no es un plugin de dos hosts. Es un ejecutable con un lanzador y una sola
skill.

- `plugin/` tiene cuatro ficheros: `tc2`, `tc2.cmd`, `tc2.ps1` y
  `plugin/skills/auto/SKILL.md`.
- No hay `plugin.json` ni manifiesto de marketplace.
- El README y RR-16 fijan el marketplace de Claude Code como canal principal.
- Inventario, doctor, desinstalación y status line buscan `CLAUDE_CONFIG_DIR`
  o `~/.claude`.
- El coste de sesión se lee de `<config>/projects/*/<id>.jsonl` con el formato
  de Claude Code (`type: "assistant"`, `message.usage`), en
  `crates/tc2/src/transcripcion.rs`. Grok Build no escribe ese fichero. El
  contador sale vacío. El CLI lo trata como sin dato, y eso es correcto; el
  presupuesto de tokens en ese host no existe.
- La skill `auto` hace lo correcto para tokens: una línea JSON, no pegar
  diffs, no lanzar `approve` ni `finish`. El resto del flujo (plan, start,
  review, finish, revisoras, texto de la regla 4D) sigue en el plugin
  TaskCode 0.16, que es de Claude Code.

En Grok Build el agente puede obedecer `tc2` si se lo piden en el chat. Esa
obediencia es la garantía débil que este proyecto nació para sustituir. Las
puertas (rama protegida, identidad distinta, check `revision-ia`) no corren
dentro de una sesión local.

Lo portable es el contrato del CLI: JSON corto, códigos de salida, Git y la
plataforma hechos por el binario. Un segundo host necesita un adaptador
pequeño: dónde viven las skills, cómo se lanza un subagente, de dónde sale el
uso de tokens, cómo se pinta el estado.

## 4. Tokens

El ADR F1-4 fija tres cifras. La del medio está a medias en el código. La
comprobación es TASK-059 y no está hecha. Hasta entonces, «la 2.0 gasta
menos» es una hipótesis.

| Cifra | Base 0.16 (tres tareas) | Objetivo 2.0 | En el código |
|---|---|---|---|
| Llamadas `git`/`gh` de escritura que hace el agente | 12 / 4 / 6 | 0 | El diseño lo persigue. No está medido en tareas de la 2.0 |
| Salida visible de operaciones | decenas de KB | ≤ 2 KB | El contrato de una línea existe. F8-2 no |
| Tokens totales | 4,65 M / 9,91 M / 11,06 M | por debajo, en tareas comparables | Solo si hay transcripción de Claude |

`tc2 pausa` suma entrada, caché y salida de esa transcripción y las vuelca en
`## Coste` y en `tokens_implementacion` (`crates/tc2/src/tarea/coste.rs`). No
cuenta lecturas. El lote acepta `--presupuesto-tokens` como un entero que pasa
la persona, comparado con «una tarea típica», no con el consumo en vivo.

El gasto gordo no son los comandos de Git. En la base, tres tareas de ADR se
fueron a entre 5 y 11 millones de tokens por el brainstorm, las peticiones de
revisión y los informes. Este repo ya lo reproduce: `docs/auditoria-4d.md`
pasa de 7 600 líneas, y las peticiones de revisión arrastran diffs que el
siguiente agente vuelve a leer. La skill `auto` pide no copiar eso a la
conversación. El método, al obligar a leer el fichero entero en la fase
siguiente, lo vuelve a meter.

La regla 4D en cada diff, la revisión con mutación, varios roles y los lotes
suman contexto. Bajar el coste es hacer que el CLI sea la única voz y que
cada skill diga qué fichero leer, no construir un visor ni un panel. La fase
10 intentó un índice y la puerta de valor dijo que no.

## 5. Trabajo en grupo

El diseño es la mejor parte del plan y no está demostrado.

El código ya persigue, según el plan y las tareas cerradas: carpeta fija por
tarea, estado en la rama `taskcodetwo/tareas`, ID reservado con un push,
`start` que anota quién la lleva antes de crear la rama, aviso de solape,
liberar y reasignar, identidad tomada del usuario de GitHub o GitLab.

Falta para poder afirmar que funciona:

- TASK-066, la suite de tres personas a la vez (altas simultáneas, la misma
  tarea, solape, abandono). Sin esa prueba, RR-09 y RR-12 son un protocolo.
- TASK-061, el espejo opcional en issues. El uso medido de ToolsaWeb,
  OpenDockTrading y TaskCode es 0 pull requests y 0 issues
  (`REQUISITOS-FUNCIONALES.md`, sección 2). El plan lo dice y aun así hace del
  PR la puerta central. Para una persona con agentes y merge local, las
  identidades y los rulesets son ceremonia. Para un equipo que ya protege
  `develop`, son el producto. Hay que elegir un público.
- Este repositorio no ha tenido un segundo asignado. 145 tareas, una
  identidad.

TASK-127 (escrituras de estado con muchos ficheros que fallaban en Windows
por `git hash-object`) es la clase de fallo que bloquea el estado compartido,
y salió en el uso de una sola máquina. La prueba de dos clones va antes que
el panel.

## 6. Regla 4D

La regla está bien definida: duplicación, desviación, diluvio y disfraz, con
severidad y con cita de fichero y línea. En cada diff tiene sentido. Como
auditoría de todo el árbol se ha convertido en el diluvio que prohíbe.

| Fecha | Commit | Resultado |
|---|---|---|
| 2026-11-22 | `d82ea9d` | 108 casos: 82 importantes, 0 críticos. Informe de más de 7 600 líneas |
| 2026-11-25 | `7ce5590` | 114 hallazgos: 68 importantes, 46 menores. De la primera tanda, 79 fichas cerradas, 9 parciales, 26 abiertas. Las correcciones habían creado copias nuevas |
| Después | TASK-151 a TASK-170, terminadas | Olas de la segunda auditoría, marcadas hechas. No hay una tercera pasada que lo confirme |

Comprobaciones de esta lectura, no una recertificación:

- El ID de tarea quedó en un sitio: `tarea::id_valido`
  (`crates/tc2/src/tarea/modelo.rs`) y `es_tarea_md` lo reutiliza
  (`crates/tc2/src/estado/tareas.rs`). El hallazgo 4D-01 parece cerrado.
- El SHA de commit se remite a `distribucion::es_sha` (`crates/tc2/src/git/mod.rs`).
- Los adaptadores siguen en dos cuerpos: `github.rs` unas 1 084 líneas,
  `gitlab.rs` unas 1 268. Comparten la entrada de puertas y de merge
  (`crates/tc2/src/plataforma/operaciones.rs`). `abrir_pr` y `estado_puertas`
  siguen escritos en paralelo. RR-15 depende de que no diverjan. La auditoría
  de noviembre vio motivos de error distintos. Esta pasada no los mutó.
- Tamaños que impiden una revisión de verdad: `hallazgos/mod.rs` 2 931 líneas,
  `inventario.rs` 1 547, `lib.rs` 1 471, `seleccion/mod.rs` 1 449,
  `tablero.rs` 1 311, `lote/mod.rs` 1 281.
- El catálogo i18n son unas 3 000 líneas para un producto cuyo plan, tareas y
  usuarios están en español. Cada mensaje se escribe dos veces.

La segunda auditoría anotó duplicados creados por las propias correcciones
(4D-29, 4D-57, 4D-87). Unificar sin un test de todos los llamadores no se
sostuvo.

Esta pasada no publica una tabla nueva de cien filas. Sin lectura de cada
copia y sin mutación ejecutada, inventar identificadores incumpliría la regla.

## 7. Lo que está bien

- El diagnóstico de la 0.16 está medido (uso real, auditoría externa, efecto
  de la versión), no es una opinión.
- Separar el estado de las ramas de código, con push atómico del ID, es la
  pieza que el plan no encontró en los proyectos parecidos.
- Las puertas en la plataforma, con identidad distinta para el agente, atacan
  un fallo real: GitHub no deja aprobar el pull request propio, y en los tres
  repos medidos no había pull requests.
- Descartar la fase 10 cuando la puerta de valor dijo que no es el mejor
  ejemplo de disciplina del repo. Falta borrar esa exigencia del criterio de
  salida.
- El contrato de salida (códigos, una línea, sin color, sin `git add -A`) es
  el diseño correcto para bajar tokens de herramienta.
- Hay tests de integración contra repositorios Git de verdad.

## 8. Lo que impide terminar, en orden de daño

1. El criterio de «2.0 lista» no coincide con las decisiones. RR-20 está
   descartado y sigue en la sección 9 del plan. RR-13 sigue nombrando
   ToolsaWeb y OpenDockTrading; el piloto único pasó a Topoplanet el
   2026-12-01. Quien implemente la salida puede construir lo que ya se tiró.
2. No hay plugin de dos hosts. El medidor de tokens no ve Grok Build. La
   desinstalación habla el idioma de Claude.
3. El ahorro de tokens no está medido en la 2.0, y el método de revisión
   genera los artefactos más caros del repositorio.
4. El grupo no se ha ejecutado. Una persona, cero pull requests en el uso que
   motivó el plan, y la prueba de tres personas sigue planificada.
5. Dos adaptadores de plataforma grandes, con la misma interfaz y cuerpos
   paralelos. Es donde RR-15 se rompe si los motivos de error divergen.
6. El alcance crece antes de cerrar el núcleo. Panel, métricas, migración,
   seguridad, piloto y publicación siguen abiertos.

## 9. Qué hacer para terminarlo

Orden obligatorio. Cada fila es una entrega comprobable. No se abre la
siguiente si la anterior no tiene evidencia. No se abre la fase 11. No se
reabre la fase 10. No se escribe otra auditoría 4D de miles de líneas.

| Paso | Qué se hace | Qué problema cierra | Hecho cuando | Tareas que ya existen |
|---|---|---|---|---|
| 1 | Congelar el alcance por escrito. Quitar RR-20 de la sección 9 del plan. Dejar Topoplanet como único piloto. Marcar el relevo (F4-5) bloqueado hasta la migración. Declarar fuera de la 2.0 el panel (TASK-129 a 136) y cualquier visor. A partir de aquí la 4D de una tarea es una tabla corta sobre el diff, no un informe del árbol entero | El plan miente y el agente construye lo descartado. La 4D se come los tokens que pretende ahorrar | El plan, leído solo, coincide con las decisiones del 2026-11-16 y del 2026-12-01. El tablero no tiene la fase 11 como trabajo de la 2.0 | Texto del plan. TASK-171 ya rectificó el piloto y el párrafo de salida no |
| 2 | Elegir el público de la primera publicación y escribirlo en el plan. Recomendación: un equipo pequeño que ya protege `develop` en GitHub, más un agente en Claude y otro en Grok Build llamando al mismo `tc2`. El uso en solitario con merge local se documenta como modo reducido, sin rulesets | Se está construyendo a la vez la herramienta del usuario medido (0 pull requests) y la de un equipo que aún no existe | Una página del plan dice quién es el usuario de la 2.0.0 y qué garantías no tiene el modo reducido | Ninguna. Es una decisión, no código |
| 3 | Tratar `tc2 <orden> --json` como la API. Dos skins finas, Claude Code y Grok Build: instalar y quitar skills, lanzar el subagente, pintar el estado. Las skills de flujo (plan, start, review, finish, auto) viven en este repo y solo repiten el comando. Si el host no entrega uso de tokens, la salida es `tokens=sin-fuente` | El plugin no existe fuera de Claude. Grok Build solo «funciona» si el modelo obedece | La misma tarea de prueba, en los dos hosts, avanza con la línea JSON de `tc2` y no pega el diff en el chat. En Grok Build el coste no aparece como cero | No hay tarea de segundo host. Hay que crearla. TASK-062 (guía) va después, no antes |
| 4 | Medir tokens de verdad (F8-2). Fuente Claude: la transcripción que ya lee `transcripcion.rs`. Fuente Grok Build: la que exista, o `sin-fuente`. Presupuesto por carril con desglose. Comparar una tarea de tamaño parecido a TASK-002, 003 y 004 contra 4,65 M / 9,91 M / 11,06 M | El objetivo del ADR F1-4 no se puede afirmar ni negar | Un informe con las tres cifras del ADR, en una tarea real de cada host, y el presupuesto del lote usando esa fuente | TASK-059. TASK-090 después, no en paralelo |
| 5 | Prueba de dos clones antes que la de tres. Altas a la vez, toma de la misma tarea, solape, abandono y reasignación, en Windows (donde falló TASK-127) | RR-09 y RR-12 son un protocolo. El estado compartido ya se rompió en una sola máquina | La suite falla si dos procesos obtienen el mismo ID o la misma tarea, y pasa en Windows | TASK-066. Hacerla por partes: primero dos clones, luego tres |
| 6 | Un test de contrato único para GitHub y GitLab. La misma tabla de casos (abrir, puertas, error de validación, carrera) contra los dos adaptadores. Si el motivo difiere, el test falla | RR-15 se rompe en silencio mientras `github.rs` y `gitlab.rs` crecen en paralelo | Borrar la validación de un adaptador pone el test en rojo. Los dos devuelven el mismo `motivo` | No hay una tarea abierta con ese criterio. Sale de los hallazgos A1 de noviembre, ya marcados cerrados sin este test |
| 7 | Migrar un solo proyecto y trabajar diez tareas con la 2.0 (Topoplanet). Incluir al menos una tarea tomada por dos sesiones (Claude y Grok Build, o dos personas) | Sin piloto, la 2.0 no ha salido del repo que la construye con la 0.16 | `tc2 actualizar` sobre una copia: mismas tareas, dependencias e historial. Diez tareas cerradas con puertas. Métricas del paso 4 al lado de las de la 0.16 | TASK-063, 064, 069. TASK-040 (relevo de este repo) va después del piloto, no antes |
| 8 | Publicar solo si los pasos 3, 4, 5 y 7 están en verde. Guía de una página. Instalación en una máquina limpia. Desinstalación de la 0.16 que no borra tareas | Publicar antes es entregar un CLI de Claude sin la prueba que justifica el cambio de versión | Una persona nueva hace una tarea en 15 minutos desde la guía, en Claude y en Grok Build, en una máquina limpia | TASK-062, 071, 072, 093 |

### Qué no hacer en esta recta

| No hacer | Por qué |
|---|---|
| Fase 11 (TASK-129 a 136), panel Vue | No demuestra host, tokens ni equipo. Añade otro producto |
| Reabrir la fase 10 | La puerta de valor ya dijo que no |
| Otra auditoría 4D de todo el árbol | La del 22 de noviembre ocupa más de 7 600 líneas y las correcciones crearon duplicados. La 4D queda en el diff de cada tarea |
| Partir `hallazgos/mod.rs` en una tarea de estética | Se parte cuando se toque. Una tarea solo de mover código gasta una revisión entera |
| Traducir mensajes nuevos al inglés «porque ya hay i18n» | El catálogo ya son unas 3 000 líneas. No crecerlo hasta que haya un usuario que lo pida |
| Empezar el relevo (TASK-040) antes del piloto | Este repo no puede desarrollarse con una 2.0 que aún no ha migrado a nadie |

### Definición de éxito

La 2.0 está terminada cuando se cumplen las seis frases siguientes, cada una
con una prueba guardada:

1. El plan escrito coincide con lo que se va a construir. No pide `tc2 buscar`
   ni el panel.
2. Claude Code y Grok Build ejecutan la misma orden `tc2 --json` mediante una
   skill de este repo.
3. Una tarea comparable a la línea base del ADR F1-4 tiene sus tres cifras
   publicadas, y donde el host no mide tokens se dice `sin-fuente`.
4. Dos clones en Windows no se pisan el ID ni la tarea.
5. GitHub y GitLab responden el mismo `motivo` en la tabla de contrato.
6. Topoplanet migrado, con diez tareas hechas con la 2.0 y las métricas al
   lado de las de la 0.16.

Si el paso 4 muestra que la 2.0 gasta más tokens que la 0.16 en una tarea
igual, se para y se recorta el método (menos roles, peticiones más cortas)
antes de publicar. Si el paso 5 falla, no hay anuncio de trabajo en grupo. Si
el paso 7 pierde tareas o historial, no hay 2.0.0.
