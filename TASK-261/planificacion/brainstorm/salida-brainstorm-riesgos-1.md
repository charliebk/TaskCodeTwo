# Brainstorm — TASK-261, rol riesgos (ronda 1)

Pregunta: ¿por dónde se rompe esto? Foco pedido: RR-04 (el agente no reescribe
criterios ni autoriza rondas extra por su cuenta), tareas empezadas o con plan
aprobado, integridad de la rama de estado y firma. Tengo en cuenta el ADR F11-2
(worktree de la TASK-263, `docs/adr/F11-2-panel-puesto-de-trabajo.md`, §«Cómo
cambian las tareas existentes»): los dos criterios ganan «por TTY o
`--confirmar so`» y el 2 lo usa la bandeja (N4).

Todo lo que afirmo sale de leer el código en `develop` (rutas abajo); no he
ejecutado nada.

## Modos de fallo, ordenados por gravedad

### CRÍTICO 1 — La orden pone una puerta delantera, pero los lectores siguen creyéndose cualquier texto de `tarea.md`

- Evidencia: `hallazgos/ronda.rs:413` (`rondas_extra`) cuenta **todo**
  elemento de lista de primer nivel de `## Rondas extra` / `## Ronda extra`, sin
  mirar quién lo escribió; `tope_efectivo` (`ronda.rs:424`) lo suma al tope, y
  lo usan `hallazgos/orden.rs:714` (la ronda) y `auto/mod.rs:301` (el bucle de
  `tc2 auto`, que lleva el agente). La rama de estado la empuja el agente a
  diario (`plan guardar`, `resultado`…), así que nada impide un commit con git
  normal que añada `- Ronda 3` — exactamente lo que pasó en la TASK-245
  (hallazgo 43: «se escribió a mano»).
- Escenario: `tc2 auto` llega al tope con un IMPORTANTE abierto
  (`hallazgos/mod.rs:1926`: «Una ronda más la decide la persona en
  `## Rondas extra`»). El agente, en modo «seguir siempre en automático», hace
  `git commit` en `tareas/` con una línea más y sigue. La orden nueva existe,
  pero nadie la exige.
- Lo mismo con los criterios: la puerta del plan del carril
  (`seleccion/carril.rs:431`, `puerta_del_plan`) verifica la firma del commit de
  `approve`, y ese sello solo ata `plan-final.md` (`Plan-Blob`,
  `git/estado.rs:300` `aprobacion_vigente`). `tarea.md` no está sellado: los
  criterios que lee el revisor (`revision/mod.rs:779`) pueden cambiar después
  sin que la aprobación deje de estar «vigente».
- Consecuencia: «con commit firmado» (criterio 1) es decorativo si **ningún
  lector verifica** la firma ni la anotación de la orden. RR-04 queda igual que
  hoy, con una orden más.
- Qué pido al plan: que los lectores que deciden (tope de rondas, como mínimo)
  solo cuenten lo que trae un commit de la orden nueva con anotación propia y,
  en el carril, firma de persona verificada por la plataforma, igual que
  `approve`; o, si no cabe en esta tarea, decirlo como hallazgo abierto y no
  marcar el criterio 2 como cumplido por RR-04.

### CRÍTICO 2 — «o decisión anotada» abre la puerta al agente

- El criterio 1 dice «con commit firmado y rol persona **o decisión
  anotada**». Si «decisión anotada» quiere decir que el agente (sin TTY,
  `Quien::Agente`, `identidad.rs:336`) puede reescribir criterios dejando una
  nota «decisión por defecto (recomendada), revisable por Carlos», es la vía
  exacta que RR-04 prohíbe. La memoria del proyecto empuja a eso («seguir
  siempre en automático», «troceos y decisiones con lo recomendado»).
- Escenario A (criterios): el agente reescribe los criterios de la TASK-260
  como dice el ADR («decisión por defecto (recomendada), revisable por Carlos al
  aprobar»). Carlos aprueba después el plan: el commit de `approve` firma el
  `Plan-Blob` de `plan-final.md` (`plan/aprobar.rs:184`), no los criterios.
  Nada le enseña el diff de criterios en `approve`; la «revisión al aprobar» no
  existe en el código.
- Escenario B (rondas extra): para la ronda extra no hay «decisión anotada»
  aceptable: subir el tope **es** la decisión reservada a la persona. Si la
  orden admite la misma vía para los dos criterios, el agente se concede
  rondas.
- Qué pido: el criterio 2 solo con persona (TTY o `--confirmar so`), sin
  alternativa. Para el 1, si la decisión anotada se mantiene, que deje la tarea
  marcada (frontmatter o sección) y que `approve` se niegue mientras haya una
  reescritura de criterios no ratificada, o que la enseñe y la meta en lo que se
  confirma. Si no, quitar la «o».

### CRÍTICO 3 — Reescribir criterios con el plan aprobado o con la tarea empezada

- «Tarea no empezada» es ambiguo: incluye `en-diseno` con
  `plan_aprobado: true`. `dependencias` ya resolvió este borde:
  `rechazada motivo=plan-aprobado` porque «la aprobación firma el plan y esta
  orden no la invalida por su cuenta» (`ciclo/dependencias.rs:8-10`). Hay que
  copiar esa decisión, no reinventarla.
- Por qué no basta con poner `plan_aprobado: false`: el carril no lee ese
  campo, busca en `git log` el último commit con `Plan-Blob` igual al blob
  actual de `plan-final.md` (`aprobacion_vigente`). Si el plan no cambia, la
  aprobación antigua **sigue valiendo** con los criterios nuevos.
- En `en-curso` / `en-revision` el riesgo es el peor: el agente que no consigue
  cumplir un criterio lo rebaja, y el revisor revisa contra lo rebajado
  (`revision/mod.rs:779`). La orden tiene que rechazar todo estado distinto de
  `planificada` y de `en-diseno` sin aprobar, también en el reintento del CAS
  (las comprobaciones en `aplicar`, como en `dependencias`).

### IMPORTANTE 4 — Reescribir en `en-diseno` deja la ronda de diseño con el enunciado viejo

- Las peticiones de brainstorm copian el enunciado (lo ve esta misma petición:
  sección «Enunciado de la tarea»), `roles.diseno` se congela con `senales`,
  `inventario` y `catalogo` (`tarea.md` de la TASK-261), y la heurística de
  complejidad cuenta las casillas de criterios (`plan/heuristica.rs:72-79`).
- Escenario: la propia TASK-261. El ADR cambia sus criterios («por TTY o
  `--confirmar so`»), pero la ronda 1 ya está abierta con los criterios viejos
  (los que tengo en la petición). Si se reescriben ahora, `plan-final.md` sale
  de una ronda que no los vio y Carlos aprueba un plan contra otros criterios.
- Qué pido: reescribir en `en-diseno` cierra la ronda abierta (como
  `approve --pedir-cambios`, `plan/aprobar.rs:11-14`) para que el siguiente
  `plan` abra la `n+1` con el enunciado nuevo; o solo se admite `planificada`.
- Caso de arranque: la TASK-261 no puede reescribir sus propios criterios con
  la orden que todavía no existe. Que el plan diga cómo se aplica a ella (p. ej.,
  se aplica primero a la 261 al cerrar, o el implementador trabaja ya con los
  criterios del ADR y lo deja en `## Resultado`).

### IMPORTANTE 5 — Quitar palabras del texto baja las puertas de seguridad

- `seleccion/dominios.rs:8-15`: los dominios se detectan por palabra en
  objetivo y criterios; «solo sube» porque se unen con las `senales`
  congeladas **con el plan aprobado**. En una tarea `planificada` no hay nada
  congelado: reescribir «firma» por «sello» quita
  `puertas-seguridad:palabra:firma` y los roles que trae.
- Además, las rutas citadas en criterios cuentan como «citadas» para el aviso
  de alcance de la Regla 4D (`revision/mod.rs:774-787`): meter rutas en los
  criterios silencia avisos de desvío.
- Qué pido: que la orden congele (o al menos avise de) la diferencia de
  dominios antes/después, y que la persona la vea en lo que confirma.

### IMPORTANTE 6 — La firma de presencia no ata el texto que se escribe (TOCTOU)

- `presencia.rs:125-134`: el desafío firma `verbo`, `tarea=<id> version=<v>` y
  `nonce`. Para `approve`, `version` es el blob del plan y `Aprobar` rechaza
  `version-cambiada` si el plan cambió (`plan/aprobar.rs:64-67`).
- Si para la orden nueva `version` es el blob de `tarea.md` (o `-`), lo
  confirmado no es el texto nuevo. Escenario: la bandeja (N4) enseña la ronda
  extra «Ronda 3: corregir IMP-2»; el agente cambia el fichero de entrada (que
  vive fuera del repo) entre lo que se enseñó y lo que `tc2` lee; Hello no
  enseña contenido; se escribe otra cosa con la firma de Carlos.
- Qué pido: `version` = hash del texto **nuevo** (criterios o línea de la
  ronda) leído una sola vez en memoria, el mismo que se enseña y se escribe; y
  rechazar si el `tarea.md` base cambió entre la vista y el commit, como
  `version-cambiada`.

### IMPORTANTE 7 — La vía TTY es tan débil como la de `approve`

- `identidad.rs:296-311`: con TTY, persona = token `TC2_TOKEN_PERSONA`
  verificado por la API; sin TTY, agente. Si el token de la persona está en el
  entorno del usuario y el agente puede abrir una consola nueva (p. ej.
  `Start-Process` en Windows da una consola con `stdin` terminal), se hace
  pasar por persona. No es nuevo (vale igual para `approve` y `dependencias`),
  pero esta orden concede justo lo que el agente más quiere (rondas). Para el
  criterio 2 me inclinaría por exigir solo `--confirmar so` cuando la llame la
  bandeja, y dejar claro en el ADR que la vía TTY hereda esa debilidad.

### MENOR 8 — Inyección de secciones por el texto de criterios

- `Cuerpo::con_enunciado` (`tarea/cuerpo.rs:160-167`) hace `c.trim()` por
  criterio, que no quita saltos de línea interiores: un criterio con
  `"\n## Rondas extra\n- Ronda 3"` crearía una sección. `resultado` sí lo
  rechaza (`ciclo/resultado.rs:92`, `seccion-dentro`) y el objetivo se escapa
  (`escapar_linea`). La orden nueva no debe reutilizar el formato de
  `con_enunciado` tal cual: rechazar saltos de línea por criterio, líneas que
  empiecen por `#`, cercas `` ``` ``/`~~~` y caracteres de control. Lo mismo
  para el texto de la ronda extra (una línea, sin `|`, sin `##`).

## Estados intermedios y fallos parciales

- **Pendiente sin red**: la orden tiene que ser `exige_red() = true`, como
  `dependencias` y `resultado`. Si quedara en la cola de pendientes, la
  reaplicaría más tarde quien sincronice, y `desde_anotacion` reconstruye con
  `decidido_por = "agente"` (`ciclo/dependencias.rs:254`): una decisión de
  persona aplicada por el agente. El texto de criterios no cabe en la anotación
  (como `resultado`), así que lo natural es sin catálogo y sin pendiente.
- **Gesto concedido, push fallido**: con `--confirmar so` la firma de Hello se
  gasta y el commit no llega (CAS perdido, red). El reintento del CAS vuelve a
  `aplicar` sobre el estado fresco: ahí debe volver a comprobar estado,
  `plan_aprobado` y la versión base; si otro cambió `tarea.md` entre medias,
  rechazar y pedir otro gesto, no escribir sobre lo nuevo con la firma vieja.
- **Commit firmado que pide gesto**: `Sello::Firmado` firma con
  `user.signingkey` de quien lanza (`git/estado.rs:637-644`). Con clave `-sk`
  son dos gestos (el desafío y el commit). Si el segundo se cancela, el desafío
  ya se concedió y no se escribe nada: bien, pero el mensaje tiene que decir
  qué falló para que no se reintente con la vía TTY «porque Hello falla».
- **Dos ejecuciones**: la persona reescribe criterios mientras el agente hace
  `plan guardar` o `tc2 plan` en la misma tarea. El CAS evita el commit
  perdido, pero no el semántico: el plan se guarda contra criterios viejos. Con
  el cierre de ronda del IMPORTANTE 4 se nota; sin él, no.
- **Cerrojo de confirmación**: la orden debe tomar `confirmacion.lock`
  (`presencia.rs:151`) como `approve`/`finish`, para que la bandeja no lance dos
  diálogos a la vez (riesgo C1.3 de la TASK-246).
- **Proceso muerto a mitad**: la operación es un solo commit (todo o nada), así
  que no hay `tarea.md` a medias; lo que puede quedar es la carpeta temporal de
  la firma (se borra en `Drop`, `presencia.rs:457`) y el cerrojo (que es de
  fichero y debería soltarse al morir el proceso; conviene comprobarlo en la
  PoC, no lo he ejecutado).

## Compatibilidad hacia atrás

- **35 secciones `## Rondas extra` ya escritas a mano** en `tareas/` (conté
  con `Select-String`; ninguna `## Ronda extra` en singular en el árbol de
  estado actual, aunque el lector admite las dos). Formatos libres: «Ronda 3:
  Carlos, …», «la decide Carlos (persona)…», «la persona (Carlos), en el chat…».
  Si el lector pasa a exigir un formato o una firma (CRÍTICO 1), **todas las
  terminadas quedarían con menos tope**. Hay que decidir: lo anterior a la
  orden cuenta como está (corte por fecha o commit) y solo lo nuevo se exige.
- **Datos ya inflados**: `TASK-011/tarea.md` tiene en `## Rondas extra` la
  línea `- code-quality-reviewer — 4f79940`, que el contador toma como una
  ronda más. Si la orden numera la ronda nueva contando elementos («Ronda
  N+tope+1»), en tareas así saldrá mal. Mejor que la orden reciba el número de
  ronda o que lo saque de los informes guardados, no del recuento.
- **Reemplazar en vez de añadir**: `Cuerpo::poner_seccion`
  (`tarea/cuerpo.rs:362`) **reemplaza** la primera sección con ese título. Si
  la orden la usa con solo la línea nueva, borra las rondas anteriores y el tope
  baja. Tiene que leer la sección existente y añadir al final de su lista.
- **Secciones duplicadas**: `Cuerpo::seccion` devuelve la primera
  (`cuerpo.rs:182`); una segunda `## Rondas extra` añadida al final no
  contaría. Si existe `## Ronda extra` (singular) y no la plural, añadir en
  esa, no crear otra.
- **Criterios ya marcados `- [x]`**: en tareas no empezadas no debería haber,
  pero si la reescritura llega a admitir más estados, perdería marcas.
- **Campos derivados**: `estimacion.n` y `complejidad` del frontmatter se
  calcularon con los criterios viejos; quedan desfasados (menor, pero se ve en
  `roadmap` y en la heurística de roles).
- **0.16 en otras máquinas / corpus-016**: los fixtures de
  `crates/tc2/tests/fixtures/corpus-016` tienen `## Rondas extra` en tareas
  terminadas; cualquier cambio en el lector tiene que mantener esas cuentas.

## Vuelta atrás

- **Criterios**: se deshacen con otra reescritura de la persona con el texto
  anterior (está en la historia de la rama de estado). Pido que la salida de la
  orden dé el blob/sha anterior para que sea copiar y pegar. Lo que **no** se
  deshace solo: una ronda de diseño hecha contra los criterios intermedios, ni
  una aprobación que haya quedado «vigente» con ellos (CRÍTICO 3).
- **Ronda extra**: no hay orden para quitar una. Si se autoriza por error (o
  la mete el agente por la puerta de atrás), el tope queda subido para siempre
  y `tc2 auto` lo gasta. Hace falta, al menos, «quitar la última ronda extra»
  con la misma exigencia de persona, o que el lector ignore las que no tienen
  commit válido.
- **Si la orden sale mal en producción** (p. ej., corrompe `tarea.md`): un
  `git revert` del commit en `taskcodetwo/tareas` lo arregla, pero lo tiene que
  hacer la persona; revertirlo el agente sería otra edición a mano de la rama
  de estado. Conviene que `tc2 doctor` avise de commits en la rama de estado
  sin anotación de `tc2` que toquen `## Criterios de aceptacion` o
  `## Rondas extra` (hoy no hay ninguna comprobación así: busqué
  `verify-commit`, `%G?` y similares y no aparecen).
- **Lo que queda inservible si se quita la orden**: nada de datos (todo es
  texto Markdown), pero si el lector se endurece (CRÍTICO 1) y luego se revierte
  la orden, las rondas pedidas por la bandeja dejan de tener cómo escribirse.
  El endurecimiento del lector y la orden deben ir juntos o con la orden
  primero.

## El riesgo que más me preocupa

**Que la orden se entregue y los lectores sigan contando cualquier línea de
`## Rondas extra` (y leyendo cualquier criterio) sin verificar quién la
escribió.** Hoy `tope_efectivo` (`hallazgos/ronda.rs:413-426`) suma todo
elemento de lista, lo usa `tc2 auto` (`auto/mod.rs:301`), y el agente empuja a
la rama de estado a diario; la TASK-245 ya demostró que la ronda extra se
escribe a mano sin que nada salte. Si el criterio 2 se marca cumplido con solo
la orden, RR-04 parecerá cerrado y no lo estará: el agente tendrá una puerta
con firma para la foto y otra sin firma que funciona igual. El plan tiene que
elegir entre verificar en el lector (anotación de la orden y, en el carril,
firma de persona como `approve`) o dejarlo escrito como hallazgo abierto en
`## Resultado`.
