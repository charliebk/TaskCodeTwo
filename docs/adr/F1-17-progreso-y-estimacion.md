# ADR F1-17 — Progreso en vivo y estimación de tiempo: lector único del histórico con el real recalculado desde `## Transiciones` (huecos de más de 45 min a 45), estimación por fase con mediana y p80 de tareas parecidas, `estado.json` derivado para la status line, `tc2 resumen`, `next --personas N` con zonas declaradas y precondiciones de `start`

- Estado: **aceptada** (2026-11-15)
- Tarea: TASK-075
- Plan: [F1-17](../plan/PLAN-TASKCODE-2.md) (dependencias F1-9 y F1-10) y detalle en [la ampliación del 2026-11-14](../plan/AMPLIACION-2026-11-14.md), §5 quater; en lo que toca, §5 ter (F3-11, F3-5b)
- Requisitos: RR-19 y RR-12 ([catálogo](../plan/REQUISITOS-FUNCIONALES.md)); en lo que toca, RR-01 (lo hace el CLI, sin tokens del agente)
- Depende de: [ADR F1-9](F1-9-formato-de-tarea-plan-y-especificacion.md) (campo `estimacion`, `## Duracion`, línea `Duracion estimada`), [ADR F1-10](F1-10-carriles-y-modo-automatico.md) (carril declarado y carril mínimo por ficheros), [ADR F1-2](F1-2-escrituras-atomicas-ids-y-toma.md) (punto único de escritura, `SinRed`, `Rechazada`), [ADR F1-3](F1-3-flujo-de-ramas-worktrees-release.md) (`start`, worktree por tarea, merge sin fast-forward), [ADR F1-14](F1-14-distribucion-e-instalacion.md) (la status line llama al binario de Rust), [ADR F1-15](F1-15-seleccion-de-skills-agentes-y-modelo.md) (texto de la tarea no confiable), [ADR F1-16](F1-16-lotes-desatendidos.md) (CAS de procedencia, mediana de una ronda) y [ADR F1-18](F1-18-hito-de-decisiones.md) (presupuesto con mediana y p75)
- Decide: Carlos, el 2026-11-14 y el 2026-11-15: RR-19 imprescindible; requisitos de la persona (1) `resumen` tipo dashboard, (2) tareas en paralelo en terminales distintas con `start` que se niega si una predecesora no está terminada y avisa del solape, y (3) reparto por camino crítico con `--personas N` y zonas declaradas; seguridad y trabajo en grupo imprescindibles; comandos deterministas sobre hooks; nombres `tc2` y `taskcodetwo`; sin trocear. Respuestas al plan de TASK-075: **D1a a D8a**; D3a y D4a se le preguntaron expresamente por cambiar su forma de trabajar y respondió «Apruebo las dos». El 2026-11-15, durante la implementación, redujo el alcance de la PoC: completa en el lector y en la estimación fuera de muestra, mínima en lo demás.
- Adenda (2026-11-18, TASK-083, F3-13; decisiones D1a a D5a de su plan, con la consigna del H3 «la opción recomendada»):
  - **Cuándo se recalcula (D2a, concreta el punto 6)**: en `new`, `import` y `start` (dentro de la operación, sobre el estado fresco de cada intento y con un solo `git log` de `develop` leído antes de la transacción) y en `tc2 estimar`; en `plan`, `approve`, `review` y `finish` cuando existan (F4-1, F4-2, F6-2, F8-7), por el mismo `estimacion::recalcular`. `pausa`, `reanudar`, `liberar`, `reasignar` y `descartar` **no** tocan `estimacion` (la conservan byte a byte). Un `import` calcula el histórico una vez para todo el lote.
  - **Sin semillas (D3a, concreta el punto 3)**: la cascada de la 2.0 tiene cuatro niveles (carril + complejidad + tamaño, carril + complejidad, carril, repo); sin ningún nivel con 5 muestras, `nivel: "sin-datos"`, `n` = muestras disponibles, `por_fase: null` y `total: null`, y la vista dice «sin tareas parecidas (n=k<5)»; nunca un número inventado. Las semillas de otros proyectos quedan fuera hasta que una tarea las pida con datos.
  - **Carril de las muestras (D5a)**: el declarado. Una tarea de la 0.16 (sin `carril`) solo cuenta en el nivel `repo`, y una tarea sin carril declarado se estima solo en `repo`. La complejidad `null` se compara igual a `null`, como la PoC.
  - **Error (D4a)**: `tc2 estimar --error TASK-NNN` (solo lectura) da, por fase y en total, el error absoluto (min), el relativo (|estimado − real| / real, real de al menos 1 min) y la razón estimado/real de la mediana guardada frente al real recalculado; guardarlo al cerrar es de F8-7.
  - **Forma del punto 7**: los pares son minutos enteros (redondeo al más cercano); `agente` queda `null` hasta que exista `plan`. La tarea estimada nunca es muestra de sí misma (ni dentro de un grupo de troceo).
  - **Commits de una tarea (punto 1)**: los de `git log <origin/develop | develop>` cuyo asunto la nombra (`TASK-N`, sin mayúsculas, normalizado a tres cifras) y los de `M^1..M^2` del merge `merge(feature|fix): feature|fix/task-nnn-…` de la 0.16; sin `develop`, ninguno. Verificado con los asuntos de los merges de este repo.
  - **Caso de C1 de TASK-083**: con `start` 10:00, commit 10:20, `pausa` 10:30, `reanudar` 11:30, commit 11:40, `review` 13:00 y 13:30 y `finish` 13:40, la regla de este ADR (y la PoC) da implementación **85** (20 + 10 + 10 + 45), rondas 30 y cierre 10; el 75 del enunciado es el de la misma tarea sin el commit de las 11:40. Se sigue la regla, con paridad exacta con `poc-f1-17.py` (fixture de `tests/estimacion.rs`).
  - **`doctor`**: el hallazgo `estado historico ok usables=N descartadas=M` (sin `git log`: los descartes no dependen de los commits).
- Adenda (2026-11-18, TASK-084, F3-12; decisiones D1A a D4A de su plan, con la consigna del H3 «la opción recomendada»):
  - **Dónde vive el fichero (D1A, divergencia del punto 7)**: no es `estado.json` en el directorio git del worktree de la tarea, sino **`.git/taskcodetwo/progreso/TASK-NNN.json`** en la carpeta común (la huella de F1-12, `huella::CARPETA_PROGRESO`), con el anterior en `TASK-NNN.anterior.json`. Motivo: el del worktree no se ve desde el principal y queda fuera de lo que borra `tc2 desinstalar --proyecto` (que borra `.git/taskcodetwo/` entero). Cada paso es temporal + `rename` con reintento (`huella::escribir_local`, que usan también la marca de sincronización y la caché de identidad); el reintento entra con un lector abierto sin `FILE_SHARE_DELETE` (probado en Windows en `huella::tests`).
  - **Qué guarda**: versión, ID, fase (`en-curso` es implementación; `en-revision`, rondas), si está pausada, las fases que faltan, lo transcurrido en la fase hasta el último evento (regla del real, punto 1), el último evento, la hora del cálculo, nivel, `n`, avisos saneados y la **tabla de lo que falta** de 0 a 480 min cada 5 (de `restante`). Su tamaño no depende del número de tareas (L1). Sin semillas (adenda de TASK-083), sin parecidas la tabla va vacía y la línea dice `faltan: sin estimacion (n=N)` (el texto de C5 de TASK-084).
  - **Cuándo se escribe**: en cada transición de la 2.0 que sale bien (`start`, `pausa`, `reanudar`); `descartar`, `liberar` y `reasignar` lo borran en el clon que las lanza. `start` lo calcula dentro de la toma con el mismo histórico y el mismo `git log` que la estimación (un solo `git log`, R1-05 de TASK-083); las demás releen el estado conocido (sin `fetch`) y un `git log` (O(N), solo en transiciones). Un fallo al escribirlo no cambia la transición: `progreso=no-escrito` y un aviso por stderr con el mismo código. `review` y `finish` (F6-2, F7-1) lo llamarán por `progreso::refrescar` cuando existan; hasta entonces la fase de rondas solo se alcanza con datos de prueba.
  - **Lectura (`tc2 estado --stdin`, la `STATUS_LINE` de F1-12)**: su firma no recibe `Git`; busca el repo subiendo desde `workspace.current_dir` del JSON (o `cwd`, o la carpeta del proceso) hasta un `.git` (carpeta, o fichero `gitdir:` con `commondir`) y abre un fichero (en el principal, los de las tareas en curso: la de cálculo más reciente y `+N en curso`). Lo transcurrido es el del cálculo más el reloj desde el último evento o desde el `mtime` de `logs/HEAD` del worktree; **cada hueco con el tope de 45 min** (el plan de TASK-084 lo concreta así frente al «hueco abierto entero» del punto 5: con el tope, la vista no salta de golpe a «desbordada» tras una pausa no declarada), y con más de 45 min sin actividad añade `sin actividad registrada hace N min`. Pausada, el reloj no corre. Un fichero ilegible da el anterior con `(dato de hace N min)`; sin ninguno, `progreso ilegible`. Siempre una línea y código 0; sin tarea, `tc2 · sin tarea en curso`. Medido en Windows 11 (2026-11-18), de lanzar el proceso a leer su salida: binario release, mediana de 17 ms en caliente (15 ejecuciones, 16-19 ms; la primera en frío, 83 ms); binario de pruebas, 18-20 ms con 10 y con 1000 tareas (C1 de TASK-084, que falla por encima de 200 ms). No incluye el arranque del shell con el que Claude Code la lanza (Git Bash o PowerShell en Windows).
  - **`tc2 status --seguir`**: la misma lectura cada 2 s desde la carpeta actual; imprime una línea nueva solo si cambia el texto, sin ANSI, y termina al cerrarse stdout (código 0) o con Ctrl+C (lo corta el sistema). Revisión 1 de TASK-084 (R1-01): un proceso solo se entera del cierre de su stdout al escribir, así que, cuando stdout no es un terminal, repite la misma línea tras 2 vueltas sin cambios (4 s) y termina en unos 4 s tras el cierre; preguntar al sistema por la tubería (`poll` en Unix, `PeekNamedPipe` en Windows) exige `unsafe`, prohibido en el workspace, y una escritura vacía no llega al sistema. En un terminal no repite.
  - **Saturada (R1-05 de la revisión 1 de TASK-084)**: pasados los 480 min de la tabla, lo que falta es el del último punto y la línea añade `estimacion saturada: mas de 480 min en la fase`; la tabla no se alarga (más de 8 h activas en una fase ya no se parece a sus parecidas y el fichero crecería sin aportar).
  - **Instalación (D2A)**: `tc2 init` solo propone la `statusLine` (línea `clase=status-line decision=pendiente motivo=pegar-a-mano orden=tc2 estado --stdin`, con el bloque JSON en `--json`); nunca lee ni escribe un `settings.json`, así que no sabe si ya está pegada y la propone en cada ejecución como `pendiente` (no `persona`: la segunda ejecución de `init` no pide nada nuevo, C2 de TASK-028). Se recomienda pegarla en `.claude/settings.local.json` del proyecto para no sustituir la de la 0.16 en `~/.claude/settings.json`; `tc2 desinstalar` solo reconoce la de `~/.claude/settings.json`.
  - **Lote (D3A)**: queda en F4-9; el fichero lleva `version` para añadirlo. **Tarea real (D4A)**: se acepta con el E2E de las transiciones existentes; la comprobación durante una tarea real queda para F9-7.
- Adenda (2026-11-18, TASK-082, F3-11; decisiones D1a, D2a, D3b, D4a y D5a de su plan, con la consigna del H3 «la opción recomendada»). Divergencias con el punto 11 y con el plan:
  - **Sin zonas hasta F4-1**: Carlos decidió el 2026-11-18 hacer F3-11 **sin depender de F4-1** (`plan`, que aún no existe) y se quitó esa dependencia de la tarea. Sin zonas declaradas, el solape **solo cruza el diff real**: los ficheros que cambia la rama propia frente a los de cada otra tarea en curso o en revisión (D2a; una `terminada` con su rama conservada no cuenta) con la rama publicada en `origin`. Lo que F3-11 llama «según sus planes» queda fuera; el punto de extensión es `solape::Toca` (ganará las `zonas`) y `solape::cruzar` (ganará la regla de prefijo del punto 11).
  - **Módulo = carpeta padre (D1a)**: dos tareas solapan si tocan el mismo fichero o la misma carpeta padre de un fichero; los ficheros de la raíz no tienen módulo (`Cargo.toml` frente a `README.md` no avisa; el mismo `Cargo.toml` sí). Un módulo en el que ya hay un fichero común no se repite como cruce de módulo. Da falsos positivos en carpetas con muchos ficheros: es un aviso, nunca una garantía (D4a).
  - **Cálculo local tras el `fetch` de `start`**: sin red, con lo que sabe el clon (la misma frescura que la toma). Un `for-each-ref` de `refs/remotes/origin/`, el `git diff --name-only -z --no-renames <base>...<rama>` de la rama propia (`refs/heads/<rama>`, ya creada) y uno por cada otra tarea con `origin/<rama>`: **1 + k + 1 procesos de git**. Las tareas en curso salen de la misma lectura de todos los `tarea.md` que ya hace la toma para el histórico (sin otro `cat-file`); cuando `start` no escribe (reanudar), de un `cat-file --batch` sobre el estado leído. Sin ninguna otra tarea en curso no se lanza nada; sin ninguna ref de `origin` (repo sin remoto) no sale ninguna clave.
  - **Salida (D3b, D4a, D5a)**: solo en `start`, con código 0 y el resultado de siempre. Claves, listas planas `TASK-NNN:valor` (`:` no se escapa en un valor de lista, decisión 4 de F1-4, y el ID no lo lleva: el primer `:` separa): `solape`, `solape-ficheros`, `solape-modulos`, `solape-asignados`, `solape-sin-rama` (en curso sin `origin/<rama>`: no se sabe qué toca), `solape-incompleto` (un `diff` que falló; no está en D5a, se añade para no callar un fallo) y, en el primer `start` con la rama propia sin cambios, `en-curso-modulos` (como mucho 5 módulos por tarea). Cada lista, como mucho 20 elementos, y `solape-truncado=si` si se cortó alguna. Para la persona, en stderr y fuera del JSON (segunda excepción a «diagnóstico solo si falla» de F1-4, como el aviso de `new`): una línea `aviso:` por tarea que cruza, con su ID, quién la lleva y los ficheros o módulos; en el primer `start`, una línea `nota:` con las tareas en curso con rama publicada, su @ y sus módulos. Login, rutas e IDs pasan por `tablero::sanear` (punto 8). `review` y `status` podrán llamar a `solape::calcular`, que es pública; hoy no lo hacen (D4a).
- Adenda (2026-11-18, TASK-128; decisiones D1a a D5a de su plan, con la consigna de Carlos «la opción recomendada» para las cuatro tareas del H0 antes del H4):
  - **Nadie se avisa contra sí mismo (restringe el punto 11)**: el solape de `start` ya no cruza las tareas en curso o en revisión que lleva la misma persona que toma la tarea (por id de cuenta, `Asignado::misma_persona`, como decide la toma si una tarea es suya). No salen en el aviso, ni en la `nota:` del primer `start`, ni en `en-curso-modulos`, ni en `solape-sin-rama`. Las sin asignar y las heredadas de la 0.16 siguen contando. El trabajo en paralelo de una misma persona en varios clones o worktrees (F9-4) no se avisa.
  - **La rotación del anterior ya no se calla (F3-12)**: si el progreso que había no pasa a `.anterior.json` (no se pudo leer entero o no se pudo escribir; bajo carga en Windows, un lector o el antivirus con el fichero abierto), el progreso nuevo se escribe igual (R1-04 de TASK-084) y la línea de la transición lleva `progreso=sin-anterior`, sin stderr y sin cambiar el código ni el resultado.
  - **El anterior es el fichero que había, byte a byte (divergencia con el plan)**: la causa del `progreso::c3` intermitente no era un `rename` bloqueado, como suponía el plan, sino que la rotación escribía el progreso leído y vuelto a serializar. `serde_json` sin `float_roundtrip` no devuelve igual un `f64` en cerca del 13 % de los valores probados, así que `transcurrido` podía cambiar en la última cifra. Ahora se copian los bytes del fichero (si son un progreso válido). Con eso, `c3` pasó 10 de 10 bajo carga; antes, 9 de 10.
  - Los textos `AVISO_Y_MAS` y `NOTA_Y_MAS` del solape pasan al catálogo de `toma`.
- Adenda (2026-11-30, TASK-088, F4-9; decisiones 1 a 5 de su plan, con la consigna de Carlos «la opción recomendada» para la cadena 088 → 058 → 087):
  - **Fichero aparte para el lote (decisión 4, concreta el punto 8)**: el progreso del lote no va en `Progreso` (`TASK-NNN.json`, que es por tarea y escriben `refrescar` y `start`: con el lote dentro habría dos escritores, y entre dos tareas no hay fichero de tarea), sino en **`progreso/lote-<nombre>.json`** en la misma carpeta, con su propia `version`. Lo escribe `tc2 lote` cuando cambian los recuentos (tras `crear-rama-lote`, `reservar` e `integrar` correctos) y, en cualquier otro paso `ok`, solo si falta (reanudar tras parar, o reintentar un `progreso=no-escrito`; ronda 1 de TASK-088) y lo borra en `final`, `fin` y cualquier `parar`; si no puede, la línea del lote lleva `progreso=no-escrito` y el paso sigue. Tampoco va en el diario `lotes/<nombre>.yml`, que tiene `deny_unknown_fields`: un campo nuevo lo haría ilegible para binarios anteriores.
  - **Qué guarda y qué pinta**: la tarea actual y su posición, el total, las que faltan (las no integradas, la actual incluida: decisión 5), las apartadas (hoy las de `plan.fuera`; TASK-087 añadirá las apartadas en rojo: decisión 2), el total estimado de la actual y la mediana y el p80 de la **suma remuestreada** de las siguientes (`estimacion::suma_remuestreada`, 4000 vueltas como la PoC, semilla fija). La línea añade ` · lote <nombre>: tarea P de T · faltan F · apartadas A · fin ≈HH:MM UTC (p80 HH:MM, p80 corto)` (decisión 1: UTC, sin zona horaria; si la hora cae otro día, `MM-DD HH:MM`); entre dos tareas sale solo ese tramo. La hora es ahora + lo que falta de la actual según su fichero, en vivo (o su total estimado si no lo hay) + la suma remuestreada del resto; con siguientes sin datos o la actual desbordada es una cota `fin ≥HH:MM UTC (k sin estimacion)`, y sin ningún dato `fin: sin estimacion`. Pasados 45 min desde el cálculo y sin restante en vivo de la tarea en curso, `(dato de hace N min)` (con la tarea viva los recuentos valen hasta el siguiente límite de tarea). Al parar se borra (decisión 3; el estado «parado» es de TASK-087).
  - **Divergencia con «abre un fichero» (punto 8)**: la status line abre, además del de la tarea, el fichero del lote (en la práctica uno; con varios, todos los `lote-*.json` y gana el de cálculo más reciente: los lotes en paralelo son de F9-4), con el mismo tope de bytes y sin recorrer el histórico (L1). El histórico lo calcula `tc2 lote` (O(N), unas dos veces por tarea del lote), nunca la vista.

Este ADR fija **qué estima la 2.0, con qué datos, cuándo lo recalcula y dónde
lo enseña sin gastar tokens**. Hay un solo lector del histórico,
`historico(tareas)`, que saca de cada `tarea.md` terminado las muestras con el
tiempo real **recalculado desde `## Transiciones`**. Encima va un núcleo
puro: `estimar` da la mediana y el p80 por fase de las tareas parecidas, y
`restante` da lo que falta a partir de la fase en curso. El CLI recalcula en
cada transición y deja el resultado en el campo `estimacion` de F1-9 y en un
`estado.json` derivado que la status line lee de una vez. De ese mismo núcleo
salen `tc2 resumen`, `next --personas N` (con `repartir`), la hora de fin de un
lote y las métricas finales.

La PoC se ejecutó sobre las 164 tareas terminadas de ToolsaWeb y las 48 de
OpenDockTrading, leídas en solo lectura en commits fijos. Su resultado
principal es incómodo y se dice tal cual: **la estimación por tareas
parecidas no gana con claridad a las líneas base**. Fuera de muestra, en
ToolsaWeb mejora a la mediana ingenua del repo (0,45 frente a 0,52 de mediana
del error relativo), pero pierde contra la «Estimada» del agente en las 21
tareas que la tienen. En OpenDockTrading empata con la mediana ingenua
(0,43 frente a 0,41) y gana con holgura a la «Estimada», que allí sobreestima
2,68 veces. Con la regla que aprobó Carlos en D8a, el modelo «vale solo si
gana a las dos líneas base»: no lo consigue en ningún repo. Por eso la
decisión no vende una estimación calibrada. Lo que se enseña es el **rango de
las tareas parecidas** (mediana y p80, con cuántas y de qué nivel), al lado de
la línea del agente (D1a), y la calibración se mide fuera de muestra en cada
versión (F8-7).

## Contexto

**RR-19** pide que, mientras se trabaja, se vea para la tarea en curso la
fase actual, las fases que faltan y el tiempo estimado restante, por fase y en
total, recalculado con lo real; en un lote, además, las tareas que faltan y la
hora estimada de fin. Se ve en la status line de Claude Code y en
`tc2 status --seguir`, lo escribe el CLI sin tokens del agente, y al cerrar
hay un resumen final con estimado frente a real por fase, tokens, rondas y
hallazgos. La tarea F1-17 añade que la estimación sea **por fase**, a partir
del carril, la complejidad, el tamaño y las tareas parecidas, y que se diga
cuándo se recalcula, dónde se muestra y cómo se hace sin tokens.

Carlos añadió tres requisitos el 2026-11-14: un comando de resumen tipo
dashboard que solo lee `tarea.md`; dos tareas en paralelo en terminales
distintas sin pisarse, con un `start` que se niega si una predecesora no está
terminada y que avisa si otra tarea en curso toca los mismos ficheros (RR-12);
y un reparto por camino crítico con `--personas N` y zonas de ficheros
declaradas. Hubo un prototipo de ese reparto en la sesión: camino crítico de
16,6 h y 77,1, 38,6, 25,8 y 19,3 h con 1 a 4 personas.

Lo que hay hoy en la 0.16: `taskctl estado [--seguir]`, la status line (fase,
paso, x/N, minutos), la línea `Duracion estimada: N min` del plan, que escribe
el agente, y la sección `## Duracion` que el CLI escribe al cerrar, con
«Estimada» y «Real (de la rama abierta al cierre con merge, sin pausas)».
`## Transiciones` solo guarda `plan`, `approve`, `start`, `review` (una por
ronda), `finish` y, a veces, `pausa`. No hay marca de inicio del diseño.

## Alternativas

| Alternativa | Descripción | Veredicto |
|---|---|---|
| **El CLI estima con las tareas parecidas ya terminadas** | Núcleo puro `estimar` sobre las muestras de `historico`, cascada de niveles, mediana y p80 | **Elegida**, como rango y no como estimación calibrada (D8a no se cumple; ver Decisión, punto 4) |
| Que estime el agente (la línea del plan de la 0.16) | Lo de hoy | Se conserva como «estimación del agente» y se mide (D1a). No es el modelo: gasta tokens, no se recalcula y en OpenDockTrading sobreestima 2,68 veces |
| Estimar con hooks | Un hook calcula y pinta | Descartada: «comandos deterministas sobre hooks» |
| Recalcular en la status line en cada refresco | O(N) sobre todo el histórico | Descartada: el valor solo cambia en las transiciones; la status line lee un valor derivado (L1) |
| **D1a** El CLI estima y la línea del plan queda como estimación del agente | Se miden las dos | **Elegida** |
| **D2a** Mediana y p80 | Colas a la derecha medidas | **Elegida** |
| **D3a** Reparto, zonas y precondiciones de `start` como contratos aquí | Código en F3-3, F3-6 y F3-11 | **Elegida** |
| **D4a** Zonas declaradas, cruce con el diff real, sin zona choca con todas, siempre «aviso» | | **Elegida** |
| **D5a** `estado.json` derivado con el último valor bueno | Para la status line | **Elegida** |
| **D6a** Real recalculado desde Transiciones con corte de huecos de más de 45 min | Frente a la línea «sin pausas» | **Elegida**, concretada como tope (divergencia 6) |
| **D7a** Diseño «sin calibrar» | No hay inicio del diseño en el histórico | **Elegida** |
| **D8a** Mediana, p80 y p90 fuera de muestra, y el error medio también | Frente a la «Estimada» y la mediana ingenua | **Elegida**; el modelo no gana a las dos |

## Pruebas de concepto

Una PoC en Python (`poc-f1-17.py`, en la carpeta de la tarea, con su log
determinista) implementa las funciones puras del diseño y las ejecuta sobre
ToolsaWeb en `43ab5907e` (su `develop`), OpenDockTrading en `2b0064f2c` y
TaskCodeTwo en `d9a5b10fd` (con TASK-075 en curso) y en `8b0184792` (el
commit en que se hizo el prototipo). Lee los repos **solo con `git log`,
`git ls-tree` y `git cat-file`**, sin clonarlos y sin escribir nada en ellos.
Lo que necesita escribir (un remoto bare simulado y ficheros de estado) va a
`%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-075\`, que se borra al empezar
y al terminar. Se ejecuta con `python -I -B` en algo más de un minuto.

**Alcance reducido.** El 2026-11-15 Carlos pidió que la PoC tardara pocos
minutos. Quedan completos el lector del histórico y la estimación fuera de
muestra con su error frente a las líneas base, que son el criterio de
aceptación. El corte de huecos, `resumen` y `repartir`, `start` y el solape,
la status line y la hora de fin de lote se quedan en una comprobación mínima.
Lo que deja de probarse va en «No verificado».

### H — El histórico

El lector es tolerante: reconoce las secciones por su título, acepta las
versiones 0.12.0 a 0.16.1 y cuenta los descartes por motivo (fila ilegible,
sin `start`, sin `review`, sin `finish`, duración negativa). En los dos repos
no descarta ninguna tarea terminada. La «Estimada» se lee de `## Duracion` y,
si no se entiende, del plan, quedándose con el primer número que va antes de
«min»; así se recuperan 1 tarea en ToolsaWeb y 6 en OpenDockTrading que la
0.16 daba por ilegibles. Las tareas troceadas se agrupan en una sola muestra
con una regla textual sobre el `## Objetivo` («Segunda parte de TASK-NNN»,
«Troceo de TASK-NNN», «Troceada en el diseño…», «continuación de»,
«Sigue a», «TASK-NNN dejó resuelto»).

<!-- tabla-historico:inicio -->
| Repo | Commit | Terminadas | Descartadas | Usables | Grupos de troceo | Muestras tras agrupar | Con «Estimada» de la 0.16 | De ellas, leída con tolerancia | Con «Real» de la 0.16 |
|---|---|---|---|---|---|---|---|---|---|
| ToolsaWeb | `43ab5907e` | 164 | 0 | 164 | 8 (18 tareas) | 154 | 26 | 1 | 27 |
| OpenDockTrading | `2b0064f2c` | 48 | 0 | 48 | 4 (11 tareas) | 41 | 37 | 6 | 38 |
<!-- tabla-historico:fin -->

Los carriles salen del diff real de cada tarea con la función de F1-10 (solo
`docs/` es errata). Es un sustituto del carril declarado, que el histórico no
tiene. En ToolsaWeb hay 22 erratas, 5 fix y 137 funcionalidades; en
OpenDockTrading, 47 de 48 son funcionalidad. La complejidad está declarada en
las 164 tareas de ToolsaWeb y en ninguna de OpenDockTrading.

### R — El real, recalculado (D6a)

Los eventos de una tarea son sus transiciones, las filas de `## Coste` y los
commits que la nombran en el asunto o que están en su rama (M^1..M^2 del
merge). El real de cada fase es la suma de los huecos entre eventos
consecutivos, sin las ventanas de `pausa` (desde la `pausa` hasta la
transición siguiente, como hace la 0.16). **Un hueco de más de 45 min cuenta
45 min.**

- **TASK-096 de OpenDockTrading**: la 0.16 dice 414 min. Entre el `start` de
  las 01:51 y el primer commit de las 08:13 (UTC) pasa una noche sin un solo
  evento. Recalculado da 76 min (implementación 47, rondas 21, cierre 8). Si
  el hueco se cortara a 0, la implementación se quedaría en 2 min: es el
  motivo de leer «cortar» como tope (divergencia 6).
- **TASK-296 de ToolsaWeb**: tiene una `pausa` sin `reanudar` seguida de
  `finish`. El reloj de `start` a `finish` da 137 min, y la 0.16 y el
  recálculo dan 90, porque los dos sacan la pausa. Lo que la ensucia como
  muestra es otra cosa: es la primera de tres partes (con TASK-299 y TASK-300)
  y se agrupa.
- En los dos repos, el «Real» de la 0.16 coincide (±2 min) con el reloj de
  `start` a `finish` menos las pausas en 27 de 27 tareas de ToolsaWeb y 38 de
  38 de OpenDockTrading: la 0.16 no corta las noches. Hay 81 huecos de más de
  45 min en ToolsaWeb y 8 en OpenDockTrading; el corte cambia 56 de 164 tareas
  de ToolsaWeb y 7 de 48 de OpenDockTrading.

<!-- tabla-corte:inicio -->
| Regla | Mediana del real, ToolsaWeb (min) | Media, ToolsaWeb | Mediana, OpenDockTrading | Media, OpenDockTrading | TASK-096 de OpenDockTrading | TASK-296 de ToolsaWeb |
|---|---|---|---|---|---|---|
| huecos > 45 min a 45 min (D6a) | 111 | 127 | 56 | 64 | 76 | 90 |
| huecos > 45 min a 0 min | 90 | 105 | 51 | 57 | 31 | 90 |
| sin corte (reloj menos pausas, como la 0.16) | 116 | 170 | 56 | 90 | 414 | 90 |
<!-- tabla-corte:fin -->

### E — Estimación fuera de muestra (D7a, D8a)

**Método.** Cada muestra (cada grupo de troceo) se estima solo con las que
terminaron antes de que se aprobara su plan (rolling origin). Se hace por
repo, con el otro repo como semilla, y cruzado, solo con el otro repo. Las
fases medibles son la **implementación** (de `start` a la primera `review`),
las **rondas** (de la primera a la última `review`) y el **cierre** (de la
última `review` a `finish`). El diseño queda sin calibrar (D7a).

La cascada usa el primer nivel con al menos 5 muestras, un mínimo fijado antes
de medir. Los niveles son carril + complejidad + tamaño, carril +
complejidad, carril, repo, semilla del carril y semilla. El tamaño es el
número de criterios de aceptación (1-3, 4-6, 7 o más), que se conoce al
planificar.

El error relativo es |estimado − real| / real. Se da la mediana, el p80 y el
p90, el porcentaje dentro de ±50 %, el error medio en minutos y en porcentaje
(el «error medio» del criterio) y el sesgo como mediana de estimado/real.
Las líneas base son la «Estimada» de la 0.16, la mediana ingenua del repo y
la mediana por complejidad. En OpenDockTrading no hay complejidad, así que la
mediana por complejidad es la ingenua.

<!-- tabla-error:inicio -->
| Ámbito | Estimador | n | Mediana del error relativo | p80 | p90 | Dentro de ±50 % | Error medio (min) | Error medio relativo | Sesgo (estimado/real) |
|---|---|---|---|---|---|---|---|---|---|
| ToolsaWeb, por repo | cascada (modelo) | 149 | 0,45 | 0,71 | 1,07 | 55,0 % | 69 | 61,6 % | 0,74 |
| ToolsaWeb, por repo | mediana ingenua del repo | 149 | 0,52 | 0,72 | 1,37 | 47,7 % | 76 | 66,7 % | 0,70 |
| ToolsaWeb, por repo | mediana por complejidad | 149 | 0,46 | 0,71 | 1,20 | 53,0 % | 72 | 62,0 % | 0,71 |
| ToolsaWeb, con «Estimada» | cascada (modelo) | 21 | 0,56 | 0,78 | 1,40 | 42,9 % | 93 | 69,9 % | 0,94 |
| ToolsaWeb, con «Estimada» | «Estimada» de la 0.16 | 21 | 0,32 | 0,75 | 1,08 | 66,7 % | 94 | 76,4 % | 1,32 |
| ToolsaWeb, con «Estimada» | mediana ingenua del repo | 21 | 0,55 | 0,90 | 1,44 | 38,1 % | 101 | 65,1 % | 0,64 |
| ToolsaWeb, con «Estimada» y 3 anteriores | 0.16 calibrada | 18 | 0,29 | 0,61 | 1,90 | 72,2 % | 71 | 61,0 % | 1,14 |
| ToolsaWeb, cruzado | cascada solo con OpenDockTrading | 22 | 0,67 | 0,76 | 0,79 | 27,3 % | 124 | 59,4 % | 0,38 |
| ToolsaWeb, cruzado, con «Estimada» | «Estimada» de la 0.16 | 21 | 0,32 | 0,75 | 1,08 | 66,7 % | 94 | 76,4 % | 1,32 |
| OpenDockTrading, por repo | cascada (modelo) | 40 | 0,43 | 0,77 | 1,57 | 55,0 % | 38 | 66,5 % | 1,21 |
| OpenDockTrading, por repo | mediana ingenua del repo | 40 | 0,41 | 0,74 | 1,51 | 60,0 % | 37 | 62,7 % | 1,15 |
| OpenDockTrading, por repo | mediana por complejidad (= ingenua: sin complejidad) | 40 | 0,41 | 0,74 | 1,51 | 60,0 % | 37 | 62,7 % | 1,15 |
| OpenDockTrading, con «Estimada» | cascada (modelo) | 30 | 0,37 | 0,77 | 1,51 | 53,3 % | 34 | 60,8 % | 1,00 |
| OpenDockTrading, con «Estimada» | «Estimada» de la 0.16 | 30 | 1,68 | 3,23 | 3,98 | 20,0 % | 111 | 208,0 % | 2,68 |
| OpenDockTrading, con «Estimada» | mediana ingenua del repo | 30 | 0,40 | 0,73 | 1,51 | 56,7 % | 36 | 62,8 % | 0,95 |
| OpenDockTrading, con «Estimada» y 3 anteriores | 0.16 calibrada | 26 | 0,61 | 1,00 | 1,91 | 46,2 % | 38 | 73,3 % | 1,48 |
| OpenDockTrading, cruzado | cascada solo con ToolsaWeb | 41 | 0,72 | 2,04 | 2,77 | 26,8 % | 59 | 124,5 % | 1,72 |
| OpenDockTrading, cruzado, con «Estimada» | «Estimada» de la 0.16 | 30 | 1,68 | 3,23 | 3,98 | 20,0 % | 111 | 208,0 % | 2,68 |
<!-- tabla-error:fin -->

Lectura:

- **Contra la mediana ingenua**: en ToolsaWeb el modelo gana (0,45 frente a
  0,52; dentro de ±50 %, 55,0 % frente a 47,7 %). En un remuestreo pareado, el
  modelo tiene menor mediana en el 94,2 % de las remuestras. En
  OpenDockTrading no gana (0,43 frente a 0,41; el modelo es mejor solo en el
  43,9 % de las remuestras). Allí la cascada no tiene con qué distinguir: no
  hay complejidad y 47 de 48 tareas son funcionalidad. Por complejidad, en
  ToolsaWeb, queda casi igual que el modelo (0,46).
- **Contra la «Estimada» del agente**: en ToolsaWeb, en las 21 tareas que la
  tienen, gana el agente (0,32 frente a 0,56). En OpenDockTrading, en sus 30,
  gana el modelo con holgura (0,37 frente a 1,68): allí el agente sobreestima
  2,68 veces de mediana. La «Estimada» calibrada con la razón real/estimada
  de las tareas anteriores es lo mejor en ToolsaWeb (0,29) y peor que el
  modelo en OpenDockTrading (0,61 frente a 0,37 en las mismas 26 tareas).
- **Cobertura del p80**: el real queda por debajo del p80 estimado en 98 de
  149 tareas de ToolsaWeb (65,8 %) y en 33 de 41 de OpenDockTrading (80,5 %).
  En ToolsaWeb el p80 se queda corto: el sesgo de 0,74 dice que las tareas se
  han ido alargando con el tiempo.
- **Cruzado**: estimar un repo solo con el otro es peor que con el propio
  (0,67 en ToolsaWeb y 0,72 en OpenDockTrading), y en OpenDockTrading el p80
  del error sube a 2,04. Una semilla de otro proyecto da poco: se enseña como
  «sin calibrar».
- **Control de fuga**: `disponibles` solo deja entrar las muestras que
  terminaron antes de aprobarse el plan de la tarea estimada, y nunca la
  propia. El control lo comprueba sobre lo que usó cada estimación: fuera de
  muestra, 0 muestras posteriores en los dos repos. Con una fuga metida a
  propósito (todo el pool menos la propia tarea) salen 2515 en ToolsaWeb y 734
  en OpenDockTrading, y el control falla. La estimación dentro de muestra se
  imprime solo como referencia y no prueba nada: en ToolsaWeb baja la mediana
  (0,40 frente a 0,45) y sube el p80 (1,16 frente a 0,71), el p90 (2,04 frente
  a 1,07) y el error medio (78,8 % frente a 61,6 %); además su n es otra (154
  frente a 149).
- **Tokens**: con las tareas que tienen `## Coste`, la cascada no gana a la
  mediana ingenua (ToolsaWeb 0,63 frente a 0,53; OpenDockTrading 0,37 frente
  a 0,37).

Por fase:

<!-- tabla-fases:inicio -->
| Repo | Fase | n | Real mediano (min) | Error absoluto mediano (min) | p80 del error absoluto (min) | Error relativo mediano |
|---|---|---|---|---|---|---|
| ToolsaWeb | implementacion | 149 | 51 | 23 | 47 | 0,46 |
| ToolsaWeb | rondas | 149 | 37 | 20 | 66 | 0,64 |
| ToolsaWeb | cierre | 149 | 9 | 4 | 15 | 0,49 |
| OpenDockTrading | implementacion | 41 | 18 | 9 | 24 | 0,46 |
| OpenDockTrading | rondas | 41 | 26 | 13 | 26 | 0,49 |
| OpenDockTrading | cierre | 41 | 10 | 4 | 11 | 0,43 |
<!-- tabla-fases:fin -->

El recálculo en la primera `review` (lo que falta, rondas + cierre) no mejora
si el tamaño se mide por el diff en vez de por los criterios: 0,58 frente a
0,59 en ToolsaWeb y 0,39 frente a 0,39 en OpenDockTrading. Las variantes de la
cascada y del corte, medidas igual:

<!-- tabla-variantes:inicio -->
| Variante | ToolsaWeb: mediana | ToolsaWeb: ±50 % | OpenDockTrading: mediana | OpenDockTrading: ±50 % |
|---|---|---|---|---|
| cascada entera | 0,45 | 55,0 % | 0,43 | 55,0 % |
| sin tamano | 0,46 | 55,0 % | 0,43 | 55,0 % |
| solo carril | 0,48 | 52,3 % | 0,43 | 55,0 % |
| solo repo (con semilla) | 0,52 | 47,7 % | 0,45 | 57,5 % |
| semilla del carril antes que el repo | 0,45 | 55,0 % | 0,43 | 55,0 % |
| sin agrupar las troceadas (cambia las muestras) | 0,43 | 57,2 % | 0,37 | 59,6 % |
| umbral 30 min (cambia también el real) | 0,43 | 55,7 % | 0,37 | 57,5 % |
| umbral 60 min (cambia también el real) | 0,44 | 54,4 % | 0,47 | 52,5 % |
| umbral 90 min (cambia también el real) | 0,45 | 55,0 % | 0,50 | 50,0 % |
| sin corte (cambia también el real) | 0,51 | 49,0 % | 0,50 | 50,0 % |
<!-- tabla-variantes:fin -->

Quitar niveles empeora poco a poco en ToolsaWeb; en OpenDockTrading da igual.
Las filas de umbral y de agrupado **no son comparables** con las demás: cambian
también el real que se estima (o las muestras), así que un umbral más bajo
acorta y homogeneiza el objetivo y baja el error relativo por construcción. No
dicen qué umbral es mejor, y D6a no se toca.

### D — `resumen` y `repartir` sobre TaskCodeTwo

**El prototipo se reproduce exacto.** En `8b0184792` hay 93 tareas y 82
pendientes. Con la duración del plan donde la hay (solo TASK-012, 170 min) y
55 min por defecto, el camino crítico es de 16,6 h y el reparto da 77,1, 38,6,
25,8 y 19,3 h con 1 a 4 personas, sin mirar zonas.

**Hoy** (`d9a5b10fd`), con la estimación de este ADR, hay 94 tareas, 18
terminadas y 76 pendientes. De las 18 terminadas, 17 son ADR (erratas por el
diff) y una, F1-0, es la creación del repo (funcionalidad por el diff). Para
las 75 funcionalidades pendientes la cascada cae al nivel «repo», que son esas
18. Para tareas de código es una estimación floja, y se dice
(«No verificado»). El `resumen` por sprint:

<!-- tabla-resumen:inicio -->
| Sprint | Terminadas | Pendientes | Tiempo real (h) | Tokens (M) | Falta, mediana (h) | Falta, p80 (h) | Tokens que faltan, mediana (M) |
|---|---|---|---|---|---|---|---|
| 1 | 18 | 1 | 22,3 | 550,3 | 0,5 | 1,1 | 19,1 |
| 2 | 0 | 15 | 0,0 | 0,0 | 18,0 | 22,5 | 446,6 |
| 3 | 0 | 14 | 0,0 | 0,0 | 16,8 | 21,0 | 417,6 |
| 4 | 0 | 9 | 0,0 | 0,0 | 10,0 | 14,1 | 263,7 |
| 5 | 0 | 6 | 0,0 | 0,0 | 6,4 | 10,4 | 174,6 |
| 6 | 0 | 7 | 0,0 | 0,0 | 7,5 | 11,6 | 204,6 |
| 7 | 0 | 4 | 0,0 | 0,0 | 4,1 | 7,2 | 111,4 |
| 8 | 0 | 7 | 0,0 | 0,0 | 7,5 | 11,6 | 204,6 |
| 9 | 0 | 13 | 0,0 | 0,0 | 15,5 | 19,7 | 388,1 |
| Total | 18 | 76 | 22,3 | 550,3 | 93,3 | 102,9 | 2320,6 |
<!-- tabla-resumen:fin -->

Lo que falta en total, sumando medianas, son 61,8 h; la mediana de la suma
remuestreada da 93,3 h y su p80, 102,9 h. Sumar medianas sale optimista
porque las colas van a la derecha.

<!-- tabla-reparto:inicio -->
| Personas | Prototipo de la sesión (h) | Estimación de F1-17, sin mirar zonas (h) | D4a sin zonas declaradas (h) | D4a con zonas de ejemplo (h) |
|---|---|---|---|---|
| 1 | 77,1 | 61,8 | 61,8 | 61,8 |
| 2 | 38,6 | 31,1 | 61,8 | 36,5 |
| 3 | 25,8 | 21,0 | 61,8 | 29,9 |
| 4 | 19,3 | 15,5 | 61,8 | 26,2 |
| camino crítico | 16,6 | 10,3 | 10,3 | 10,3 |
<!-- tabla-reparto:fin -->

Con D4a y **ninguna zona declarada** (hoy ninguna tarea la tiene) todo va en
serie: 61,8 h con cualquier número de personas. Con zonas de ejemplo (una por
fase del plan; las 13 de la Fase 9 y sin F-id, sin zona), el reparto baja a
36,5, 29,9 y 26,2 h con 2 a 4 personas. Ninguna tarea sin zona corre a la vez
que otra. Las zonas de ejemplo son sintéticas; lo que se mide es la regla, no
el reparto real de TaskCodeTwo.

### S — `start` y solape (D3a, D4a), con un remoto bare local

<!-- tabla-start:inicio -->
| ID | Caso | Resultado |
|---|---|---|
| S1 | TASK-002 con su predecesora TASK-001 en curso | se niega (`predecesora-sin-terminar`) |
| S2 | TASK-001 dice `terminada` en la rama de estado y su merge no está en `develop` | se niega (`predecesora-sin-merge`) |
| S3 | un merge de otra tarea en `develop` copia el trailer `Tarea: TASK-001`; la rama de TASK-001 no está integrada | se niega (`predecesora-sin-merge`) |
| S4 | la rama de TASK-001 integrada en `develop` con un merge como los de la 0.16 (sin trailer) | arranca |
| S5 | sin red, con la caché local diciendo que TASK-001 está terminada e integrada | se niega (`sin-red`) |
| S6 | `start` de TASK-005 (zona `core/a/x/**`) con TASK-003 en curso en `core/a/**` | aviso: solapa con TASK-003 (companero) |
| S7 | `start` de TASK-006 (zona `web/**`) con TASK-004 en curso sin zona | aviso: TASK-004 sin zona choca con todas |
| S8 | `start` de TASK-007 (zona `core/b/**`); la rama de TASK-003 toca `core/b/dos.rs` fuera de su zona | aviso: cruce con el diff real |
| S9 | `review` de TASK-008 (zona `core/*.rs`), cuya rama toca `core/c.rs` y `core/a/uno.rs` | aviso: `core/a/uno.rs` fuera de su zona |
<!-- tabla-start:fin -->

La predecesora tiene que estar `terminada` en la rama de estado **y** estar
integrada en `origin/develop` **por ascendencia**: la cabeza de su rama remota
(`<tipo>/task-nnn-*`, que F1-3 conserva) es antecesora de `origin/develop`
(`git merge-base --is-ancestor`), después de un `fetch`. No se mira el mensaje
del merge: en los tres repos ningún merge del primer padre lleva un trailer
`Tarea:` (0 de 50 en ToolsaWeb, 0 de 48 en OpenDockTrading y 0 de 18 en
TaskCodeTwo, contado en la revisión 1), y un trailer copiado no prueba nada
(S3). S4 usa un merge con el mensaje de la 0.16. Sin red, `start` se niega
aunque la caché local diga que todo está integrado.

### L — Status line y escrituras concurrentes (D5a)

<!-- tabla-statusline:inicio -->
| ID | Caso | Resultado |
|---|---|---|
| L1 | lectura de la status line con 10 y con 1000 tareas | 1 fichero y los mismos bytes en los dos casos |
| L2 | `os.replace` con un lector de Python abierto (Windows; sin `FILE_SHARE_DELETE`) | sin reintento falla con PermissionError; con reintento entra |
| L3 | `estado.json` a medio escribir | la status line enseña el último valor bueno con su antigüedad |
| L4 | dos escritores añaden filas de `## Coste` a la vez | leer-añadir-reescribir pierde 1 de 2 filas; un fichero por fuente, ninguna de 400 |
| L5 | status line de TASK-075 a las 12:00 UTC | `TASK-075 · implementacion · fases que faltan: rondas, cierre · faltan ≥31 min (fase en curso por encima de sus parecidas) · n=17 carril+complejidad+tamano · sin actividad registrada hace 127 min` |
<!-- tabla-statusline:fin -->

En Windows, `os.replace` sobre un fichero que un lector de Python tiene
abierto falla con `PermissionError` (WinError 5): Python, como Node, abre sin
`FILE_SHARE_DELETE`. Con un lector de Rust (`std::fs::File::open`, que abre con
`FILE_SHARE_DELETE`) el rename entra; lo midió la revisión 1 con un fichero
suelto. El reintento se queda como defensa ante otros lectores (Python, Node,
un antivirus), y el lector tiene su salida al último valor bueno. La línea de L5
compara la estimación del CLI para esta misma tarea (mediana 50 min y p80 96
de 17 ADR parecidos) con los 300 min que puso el agente en el plan.

### F — Hora de fin de un lote

Para cada tramo de 5 tareas seguidas se estima con lo terminado antes de
lanzar y se compara el real con la suma de medianas y con el p50 y el p80 de
la suma remuestreada.

<!-- tabla-lote:inicio -->
| Repo | Lotes de 5 tareas seguidas | Real ≤ suma de medianas | Real ≤ p50 remuestreado | Real ≤ p80 remuestreado |
|---|---|---|---|---|
| ToolsaWeb | 145 | 22,1 % | 29,7 % | 46,2 % |
| OpenDockTrading | 37 | 40,5 % | 37,8 % | 70,3 % |
<!-- tabla-lote:fin -->

El intervalo remuestreado es más honesto que la suma de medianas, pero **su
p80 no cubre el 80 %**: el real queda por debajo en el 46,2 % de los tramos de
ToolsaWeb y en el 70,3 % de los de OpenDockTrading. Las tareas seguidas de un
mismo tramo no son independientes y el histórico deriva. Con la serie de F1-16
(17 muestras, lanzada el 2026-11-04 09:28 UTC), la suma de medianas da 30,4 h,
el p50 34,3 h y el p80 40,1 h, y el real fue de 25,5 h.

### G — Este ADR como dato

La PoC lee este fichero. Las diez tablas entre marcadores tienen que ser
iguales fila a fila a lo calculado; los IDs de plan y de requisitos tienen que
existir; los enlaces, resolver; y las secciones, estar. Cuatro copias mutadas
(una cifra del error cambiada, un ID inexistente, un enlace roto y una sección
borrada) fallan cada una por su motivo.

## Decisión

1. **Lector único `historico(tareas) -> (muestras, descartes)`** encima del
   parser de F1-9. Es el único sitio que interpreta `## Transiciones`,
   `## Duracion` y `## Coste`. Es tolerante (versiones de la 0.12 a la 2.0) y
   cuenta los descartes por motivo; `doctor` los enseña. **Nunca reescribe** el
   histórico de una tarea terminada: lo derivado va aparte.
   - **Real** de cada fase: la suma de los huecos entre eventos (transiciones,
     filas de `## Coste` y commits de la tarea), sin las ventanas de `pausa`, y
     con **cada hueco de más de 45 min contado como 45** (D6a). Una duración
     negativa es un dato inválido y se descarta.
   - **Troceo**: las partes de una tarea troceada (y los remates declarados en
     el objetivo) son una sola muestra. En la 2.0 lo declara el propio
     `trocear` (campo de origen) y no hace falta adivinarlo por el texto.
2. **Fases medibles** (D7a): implementación (de `start` a la primera
   `review`), rondas (de la primera a la última `review`) y cierre (de la
   última `review` a `finish`). El **diseño queda «sin calibrar»**: la 2.0
   empieza a registrar su inicio (la transición `plan` como marca de inicio
   del diseño), y cuando haya datos lo calibra F8-7.
3. **`estimar(tarea, muestras) -> Estimacion`**, función pura. Usa una
   cascada con al menos 5 muestras por nivel: carril + complejidad + tamaño,
   carril + complejidad, carril, repo, semilla del carril y semilla. El carril
   es el declarado (F1-10); el tamaño, el número de criterios; las semillas,
   las muestras de otros proyectos. Devuelve por fase y en total la **mediana
   y el p80** (D2a), el **nivel** usado y **n**. Si el nivel es una semilla,
   se marca «sin calibrar». El tamaño del diff no se usa: medido, no mejora
   (0,58 frente a 0,59 y 0,39 frente a 0,39).
4. **Qué se promete (D8a).** Fuera de muestra, el modelo no gana a las dos
   líneas base en ningún repo. El CLI lo enseña como **rango de tareas
   parecidas** («≈50 min, p80 96, n=17 ADR») y **nunca como estimación
   calibrada**. Al lado va la **estimación del agente** del plan (D1a). F8-7
   publica en el informe por versión el error fuera de muestra de los dos
   (mediana, p80, p90, ±50 % y error medio), y F3-13 adopta otra regla
   (por ejemplo, la estimación del agente calibrada por proyecto, que gana en
   ToolsaWeb y pierde en OpenDockTrading) solo si gana fuera de muestra en
   los dos pilotos. Nunca se publica una calibración dentro de muestra.
5. **`restante(estimacion, transiciones, ahora)`**: la distribución de lo que
   falta entre las muestras del nivel. Si al menos 5 de ellas ya pasaron de lo
   transcurrido en la fase en curso, se condiciona a esas. Lo transcurrido
   sigue la regla del real hasta el último evento, más el hueco abierto
   entero: alguien puede estar trabajando sin commit todavía, y la siguiente
   transición lo recalcula. Si ese hueco pasa de 45 min, la vista dice «sin
   actividad registrada hace N min». **Si menos de 5 muestras pasaron de lo
   transcurrido**, la fase en curso está desbordada: lo que queda de ella no
   se sabe, y lo que se enseña es solo una cota inferior (la mediana de las
   fases siguientes), como «faltan ≥31 min (fase en curso por encima de sus
   parecidas)», nunca un número limpio con su p80 (L5).
6. **Cuándo se recalcula**: en `approve`, en cada transición y en `finish`.
   En `finish` se registra el error (estimado frente a real por fase), que es
   la entrada de F8-7. Recalcularlo todo cuesta O(N) con N tareas y solo pasa
   en las transiciones.
7. **Dónde queda**:
   - campo **`estimacion`** de F1-9, en el mismo commit de estado (F1-2), con
     esta forma:

     ```yaml
     estimacion:
       calculada: "2026-11-15T12:00:00Z"
       nivel: "carril+complejidad+tamano"
       n: 17
       por_fase: {implementacion: [21, 52], rondas: [16, 34], cierre: [6, 12]}
       total: [50, 96]
       agente: 300
     ```

     (pares [mediana, p80] en minutos; `diseno` no aparece mientras esté sin
     calibrar; las cifras de por fase son de ejemplo);
   - **`estado.json`** derivado (D5a), fuera de las ramas y sin versionar, en
     el directorio git del worktree de la tarea (`git rev-parse --git-dir`):
     tarea, fase, fases que faltan, restante [mediana, p80], nivel, n, hora
     del cálculo y avisos. Antes de cada escritura se guarda el anterior como
     `estado.anterior.json`. Cada paso es temporal + rename **con reintento**,
     porque en Windows el rename falla si un lector lo tiene abierto sin
     `FILE_SHARE_DELETE` (Python o Node, L2; el binario de Rust de F1-14 abre
     con él y no lo necesita).
8. **Vistas**, todas del CLI y sin tokens:
   - **status line** (F3-12): abre **un fichero** (`estado.json`), resta el
     reloj desde la hora del cálculo y pinta la tarea, la fase, las fases que
     faltan, el rango restante y los avisos. Si el fichero no se lee, enseña el
     último valor bueno con su antigüedad (L3). Nunca recorre el histórico (L1);
   - **`tc2 status --seguir`**: la misma lectura, repetida al cambiar el
     fichero;
   - **texto ajeno saneado**: lo que llega de `tarea.md`, de la rama de estado
     o de un nombre de persona o de rama es texto no confiable (F1-15) y se
     imprime sin caracteres de control ni secuencias de escape, y con longitud
     acotada, en la status line, `status --seguir`, `resumen` y los avisos de
     `start`. El caso de prueba es de F3-12;
   - **salida de cada transición**: una línea con lo mismo;
   - **`tc2 resumen`** (requisito 1; F3-5, F8-1): tabla por sprint con
     terminadas y pendientes, tiempo real y tokens (parcial y total) y lo que
     falta (mediana y p80 de la **suma remuestreada**, nunca la suma de
     medianas). O(N), solo cuando se pide; lee solo `tarea.md`;
   - **lote** (F4-9): tareas que faltan, apartadas y hora de fin como
     intervalo p50/p80 remuestreado, con el aviso de que ese p80 queda corto
     (cubre el 46,2 % en ToolsaWeb).
9. **`## Coste` con varios escritores**: nunca se lee, se añade y se reescribe
   fuera del punto único de escritura de F1-2. Añadir una fila es una
   operación de esa transacción, que se re-ejecuta sobre el estado fresco; lo
   que escribe cada proceso por su cuenta va a un fichero por fuente y se
   agrega al leer (L4).
10. **`repartir(dag, duraciones, zonas, n) -> Reparto`** para
    `next --personas N` (requisito 3; F3-3): listas con prioridad al trabajo
    restante por el camino más largo; nunca a la vez dos tareas cuyas zonas
    solapan. Devuelve la lista seguida de cada persona, el total y el camino
    crítico. Con 1 persona da la suma (comprobación). Las duraciones son las
    medianas de `estimar`; en la tarea en curso, su restante.
11. **Zonas** (D4a): campo `zonas` (lista de globs) que se declara en el plan.
    **Una tarea sin zona choca con todas** y va en serie. Dos zonas solapan si
    el prefijo literal de un glob es prefijo, por componentes, del de otro. La
    zona es siempre un **aviso, nunca una garantía**: en `start` y en `review`
    se cruza con el diff real de cada rama en curso (F3-11), y lo que una rama
    toca fuera de su zona también avisa (S8, S9). La pertenencia de un fichero
    a su zona es el emparejamiento real del glob (`**` cruza carpetas, `*` no),
    distinto de la comparación zona con zona: con el prefijo, `core/a/uno.rs`
    estaría dentro de `core/*.rs` (S9).
12. **Precondiciones de `start`** (D3a, requisito 2; código en F3-6). Primero,
    `fetch` de `develop`, de la rama de estado y de las ramas. Cada predecesora
    tiene que estar `terminada` en la rama de estado **y** integrada en
    `origin/develop` por ascendencia: `git merge-base --is-ancestor` de su
    `ultimo_commit_revisado` (2.0) o de la cabeza de su rama remota (historia
    de la 0.16, cuyas ramas se conservan, F1-3) contra `origin/develop`. Nunca
    por el mensaje del merge. Si no, `Rechazada` (código 3 de F1-2) con el
    motivo (`predecesora-sin-terminar`, `predecesora-sin-merge`). **Sin red se
    niega** (`SinRed`, código 4) y explica por qué; nunca arranca a ciegas con
    la caché. Después avisa del solape (punto 11), con nombres y personas.
13. **Aviso de cambios ajenos**: en cada transición, el CAS de F1-16 (la
    cabeza y el `status --porcelain` esperados). La status line solo enseña el
    aviso; la decisión no depende de ella.
14. **Métricas finales** (F8-7): `finish` termina con estimado frente a real
    por fase, tokens, rondas y hallazgos por severidad; el informe por versión
    da la calibración fuera de muestra del punto 4.

## Divergencias con el plan

1. **F1-9**: la forma del campo `estimacion` la fija este ADR (punto 7), y se
   añade el campo **`zonas`** (punto 11), que F1-9 no tenía. Además, el
   `estado.json` derivado es un fichero que no prevén F1-9 ni F1-2: no está
   versionado, no va en ninguna rama y lo escribe solo el CLI.
2. **F3-3**: `next` gana `--personas N` con el reparto del punto 10.
3. **F1-16**: la «mediana de una ronda» del presupuesto del lote sale de
   `estimar` (la fase de rondas entre el número de rondas de las parecidas),
   no de una mediana aparte.
4. **F1-14**: el presupuesto de la status line queda en abrir un fichero y
   restar el reloj (O(1), L1). El tiempo en Rust dentro de Claude Code lo
   mide F3-12.
5. **F1-18**: su proporcionalidad usa mediana y p75; con D2a, cuando exista
   F3-13 pasa a la mediana y el p80 de `estimar`. F1-18 ya decía que lo
   recalibraría F1-17.
6. **D6a** dice «cortando huecos de más de 45 min». Se concreta como **tope**
   (el hueco cuenta 45), no como eliminación: con el hueco a 0, la
   implementación de TASK-096 de OpenDockTrading quedaría en 2 min. Además,
   las ventanas de `pausa` declaradas se descuentan, como hace la 0.16.
7. **F1-17 en el plan** pide estimar con el «tamaño»: el tamaño del diff
   medido no mejora la estimación, así que el tamaño es el de la
   especificación (número de criterios).
8. **Plan del unificador**: la línea base «mediana ingenua por complejidad»
   no existe en OpenDockTrading (sin complejidad). Allí la sustituye la
   mediana del repo.
9. **D8a**: el modelo no cumple la regla «vale si gana a las dos líneas base».
   En vez de no enseñar nada, que contradiría RR-19, se enseña como rango sin
   llamarlo calibrado (punto 4).
10. **RR-19** cita `taskctl status --seguir`; el comando es
    `tc2 status --seguir` (F1-12).
11. **Prototipo de la sesión**: se reproduce exacto (16,6 h; 77,1, 38,6, 25,8
    y 19,3 h), pero con duraciones de 55 min por defecto y sin zonas. Con la
    estimación de este ADR y D4a sin zonas declaradas, el reparto de hoy es de
    61,8 h con cualquier número de personas.
12. **Lo que se deja a otros**: F3-11 implementa el cruce con el diff y el
    aviso; F9-4 prueba con tres personas a la vez; F3-6, las precondiciones de
    `start`; F3-12 y F4-9, las vistas.

## Requisitos y evidencia

| Requisito | Decisión | Evidencia |
|---|---|---|
| RR-19 fase actual y fases que faltan | `restante`, `estado.json`, status line | PoC L5: la línea de TASK-075 |
| RR-19 tiempo restante por fase y total, recalculado con lo real | puntos 3, 5 y 6 | PoC E (fuera de muestra) y L5 |
| RR-19 sin tokens del agente | todo lo calcula el CLI en las transiciones | PoC L1: la status line abre 1 fichero |
| RR-19 en un lote, tareas que faltan y hora de fin | intervalo remuestreado (punto 8) | PoC F; su p80 queda corto, y se dice |
| RR-19 resumen final, estimado frente a real | punto 14 (F8-7) | PoC E: error por fase |
| Criterio de F1-17: probada contra ToolsaWeb y OpenDockTrading, con su error medio | puntos 3 y 4 | PoC E: `tabla-error` (error medio 69 y 38 min; mediana 0,45 y 0,43) |
| Requisito (1) de Carlos: `resumen` | punto 8 | PoC D: `tabla-resumen` |
| Requisito (2) de Carlos: paralelo sin pisarse | puntos 11 y 12 | PoC S1-S9 |
| Requisito (3) de Carlos: `--personas N` | puntos 10 y 11 | PoC D: el prototipo reproducido; serie sin zonas (D4a) |
| RR-12 `start` avisa del solape | punto 11 | PoC S6-S9 |
| RR-12 estado más reciente | `fetch` antes de decidir; sin red se niega | PoC S5 |
| RR-01 lo hace el CLI | núcleo puro, sin hooks | toda la PoC |

## Consecuencias

- **F3-13** implementa `historico`, `estimar` y `restante`, y escribe
  `estimacion`; **F3-12**, la status line y `status --seguir` sobre
  `estado.json`; **F4-9**, el progreso del lote; **F8-7**, las métricas
  finales y la calibración fuera de muestra por versión.
- **F3-3**: `next --personas N` con `repartir`; **F3-11**: zonas y aviso de
  solape con el cruce del diff; **F3-6**: precondiciones de `start`.
- **F3-5** y **F8-1**: `tc2 resumen`.
- **F2-5**: el campo `zonas` y la forma de `estimacion` en las plantillas de
  F1-9; **F4-1**: el plan pide las zonas.
- Los pilotos empiezan a declarar zonas; hasta entonces, `--personas N` da la
  serie.
- **Este repo no cambia** (RR-14): sigue con la 0.16.

## Fuera de alcance

- Lotes en paralelo y varias personas lanzando lotes: F9-4.
- Cómo se registran los tokens por ronda del agente: F1-16 y F8-1.
- El aspecto exacto de la status line (colores, anchura): F3-12.
- La elección de modelo por tarea: F1-15.

## No verificado

- **Alcance reducido por decisión de la persona; se prueba en la
  implementación (F3-x).** Quedan sin probar en esta PoC:
  - la sensibilidad del real a otros umbrales en cada tarea (solo se midió el
    de 45 min y los dos casos conocidos; el efecto de otros umbrales en el
    error del modelo sí está en `tabla-variantes`) (F3-13);
  - `start` con el merge de la predecesora hecho en otra máquina sin empujar,
    con la caché vieja sin `fetch`, y el aviso de cambios ajenos con el CAS de
    F1-16 (F3-6, F3-11);
  - la lectura de `estado.json` con escritores y lectores en procesos reales
    durante un rato (solo se probó el intercalado determinista y el rename con
    el lector abierto) (F3-12);
  - las mutaciones de control de `start`, del solape y de la status line, y
    la comprobación de las cifras de la prosa (G solo mira tablas, IDs,
    enlaces y secciones).
- **La status line real de Claude Code**: cómo la invoca, con qué shell y
  cuánto tarda el binario de Rust leyendo `estado.json`. La PoC es Python
  (F3-12, F1-14).
- **La status line y `taskctl estado --seguir` de la 0.16.1**: no se
  ejecutaron; la base se tomó de la documentación del plan.
- **El carril del histórico** es el del diff, como sustituto del declarado: un
  plan que declara errata coincide con un diff solo de `docs/`, pero no está
  comprobado.
- **Las tareas de código de TaskCodeTwo** se estiman con sus ADR (nivel
  «repo»): no hay ninguna terminada de código, así que el `resumen` de hoy
  probablemente se queda corto. Poner la semilla del carril antes que el repo
  no cambió nada en ToolsaWeb ni en OpenDockTrading, así que no se pudo
  decidir con datos.
- **Que los commits sean una señal de actividad suficiente**: un agente que
  trabaja más de 45 min sin commit ni coste pierde lo que pase del tope.
- **El rename en Linux y macOS**: allí no falla con el lector abierto (POSIX);
  no se ejecutó. Que el binario de Rust de F1-14 abra con `FILE_SHARE_DELETE`
  y el rename entre en Windows lo midió la revisión 1 con un fichero suelto,
  no con el binario.
- **La precondición por ascendencia en los pilotos reales**: se probó en el
  remoto simulado (S2-S4); en los pilotos depende de que las ramas de las
  tareas antiguas sigan en el remoto (F1-3 las conserva). Si una falta,
  `start` se niega con `predecesora-sin-merge` (F3-6).
- **La regla textual de troceo**: agrupa 8 grupos en ToolsaWeb y 4 en
  OpenDockTrading leyendo el objetivo; no se comprobó a mano que no falte
  ninguno.
- **La estimación de tokens**: la cascada no gana a la mediana ingenua; que
  sirva para el presupuesto de F1-16 no está comprobado.
- **Las zonas de ejemplo** de TaskCodeTwo son sintéticas; el reparto con
  zonas reales depende de las que se declaren.
- **F9-4**: tres personas a la vez no se han probado.

## Adenda (TASK-263, 2026-12-26) — el reparto se llama `reparto::proponer`

El [ADR F11-2](F11-2-panel-puesto-de-trabajo.md) (pieza 6) construye el reparto de `next --personas N` de este ADR (D3a, punto 10) como módulo puro `reparto` junto a `grafo` y `estimacion`, con la función `reparto::proponer` en vez de `repartir`, porque ya existe `Traida::repartir` en `estado/frescura.rs:75` (Regla 4D, Disfraz por homónimo). El contrato no cambia: cadenas por persona, esperas y solapes por `zonas`, con el aviso «choca con todas» sin zona; la misma salida va al contrato del panel (tarea N10, TASK-273). Donde este ADR dice `repartir` se lee `reparto::proponer`. La decisión vive en F11-2.
