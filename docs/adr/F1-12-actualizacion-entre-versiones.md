# ADR F1-12 — Actualización de proyectos entre versiones: plan de migración como dato, rama de estado con su historia, criterio de salida con vuelta atrás, convivencia 0.16/2.0 y nombres definitivos

- Estado: **aceptada** (2026-11-14)
- Tarea: TASK-013 · Plan: [F1-12 en PLAN-TASKCODE-2](../plan/PLAN-TASKCODE-2.md) (tabla de la Fase 1)
- Requisitos: la fila F1-12 cita RR-13; este ADR responde también a RR-14 y RR-16 de [REQUISITOS-FUNCIONALES](../plan/REQUISITOS-FUNCIONALES.md), a RF-07 y RF-71 (archivadas a `descartada`) y a las filas F9-1, F9-2, F9-10, F2-14 y F4-5 del plan
- Depende de: [ADR F1-1](F1-1-carpeta-fija-y-rama-de-estado.md) (carpeta fija y rama de estado huérfana), [ADR F1-9](F1-9-formato-de-tarea-plan-y-especificacion.md) (formato 2 y tabla de campos) y [ADR F1-11](F1-11-extensiones-declaradas.md) (inventario, clasificación parche/propio, bloques de la configuración); usa [ADR F1-5](F1-5-puertas-en-github.md) (protección de `develop` y de la rama de estado)
- Decide: Carlos, con sus decisiones del 2026-11-14 (fidelidad a los datos, ventajas medibles y comandos deterministas; nombres propios y definitivos; estudio de adopción antes de migrar; retirada de los parches que la 2.0 cubre; orden y condiciones de la desinstalación; OpenDockTrading como primera migración; no trocear) y la consigna «la opción recomendada» (D1a, D2a, D3a y D4a del plan de TASK-013). D2 queda resuelta por la PoC dentro de la opción (a) (ver «Decisión», punto 6)

## Contexto

RR-13 pide «actualizar los proyectos existentes a la versión actual»: un
comando que migra la estructura, la config y las tareas, con simulación
previa, idempotente y reversible, primero ToolsaWeb y OpenDockTrading de la
0.16 a la 2.0. Tres ADR ya fijan el destino:

- **F1-1**: cada tarea es la carpeta fija `TASK-NNN/` en una rama huérfana
  montada como worktree en `tareas/`, con el estado como campo.
- **F1-9**: `tarea.md` en formato 2 (YAML estándar, `formato: 2`); sin
  `formato` es una tarea de la 0.16, que la 2.0 lee para migrarla. Dejó a
  este ADR la migración campo a campo y las archivadas a `descartada` con
  `motivo`.
- **F1-11**: el inventario de lo que los pilotos hacen a mano, con su
  clasificación **parche** (se retira al migrar) o **propio** (se queda), las
  líneas de cada clase, y los tres bloques de la configuración.

Lo que falta decidir: cómo se migra sin perder datos, cómo se sabe que la
migración salió bien y cómo se deshace; qué pasa mientras las dos versiones
están instaladas a la vez en la misma máquina (la 0.16 no se puede cambiar
desde este repo); y con qué nombres convive la 2.0 con la 0.16 y se queda
cuando la 0.16 se desinstala. La persona fijó el criterio: fidelidad a los
datos por encima del coste, ventajas que se puedan medir y **comandos
deterministas** (ningún paso de la actualización depende de un hook).

## Alternativas

| | Descripción | Veredicto |
|---|---|---|
| **PL1** | **El plan de migración es un dato**: `planificar(proyecto)` es una función de lectura que devuelve el plan (JSON) y su hash; `--simular` la muestra; `actualizar` la vuelve a calcular, compara el hash y aplica exactamente ese plan | **Elegida**: la simulación no cambia ningún byte, el plan sale igual en dos llamadas y tras una vuelta atrás, y con `formato: 2` sale vacío (PoC M) |
| PL2 | Guion imperativo que migra y escribe un informe al final | Descartada: la simulación sería otro camino de código que puede divergir del real; no hay idempotencia por construcción |
| **HI1** | **Historia fiel**: `git subtree split -P tareas` (commits reescritos, sin antepasado común con `develop`) y encima dos commits, el aplanado (solo renombres) y el formato 2, con el trailer `Migrado-desde: <sha>` | **Elegida**: 96 de 96 tareas con todos sus commits y `git log --follow` igual o mejor que en `develop` (PoC M) |
| HI2 | Instantánea: un commit con el árbol de `tareas/` ya migrado y el trailer | Descartada: más barata, pero `git log` de una tarea empieza en la migración (pierde su historia) |
| HI3 | `git filter-repo` | Descartada: dependencia externa; RR-16 deja `git` como única dependencia |
| **TR1** | **Transacción local**: ref de la rama de estado, rama `actualizar/...` y worktree en local; criterio de salida; solo con el criterio en verde, push | **Elegida**: con el criterio roto la vuelta atrás deja la copia como estaba y el remoto sin tocar (PoC M2) |
| TR2 | Push y, si algo falla, revertir en el remoto | Descartada: F1-5 prohíbe borrar o forzar la rama de estado y `develop` solo cambia por PR |
| **CR1** | **Criterio estructural**: instantánea `{id → título, estado, dependencias, sprint, etiquetas}` antes y después, roadmap por estructura, `merge-base` vacío e historia por tarea | **Elegida**: detecta una sola dependencia borrada (PoC M2) |
| CR2 | Comparar el `ROADMAP.md` byte a byte | Descartada: la 2.0 lo regenera con otro contenido (F1-1, decisión 3) |
| **D1a** | Nombres `tc2` (CLI) y `taskcodetwo` (plugin, prefijo de skills, `.git/taskcodetwo/`, rama `taskcodetwo/tareas`, paquete npm) | **Elegida** (consigna «la opción recomendada»; aprobados por Carlos el 2026-11-14): `tc2` no está en el PATH; el paquete npm `tc2` está ocupado, `taskcodetwo` libre (PoC N) |
| D1b | `tctwo` | Descartada: libre en todo, pero no se lee como «TaskCode» y no gana nada frente a `tc2` |
| D1c | `taskcodetwo` como CLI | Descartada: largo para escribirlo a diario |
| D1d | `tc` | Descartada: `tc` es la orden de control de tráfico de iproute2 en Linux (no verificado en una distro con iproute2, ver «No verificado») y el paquete npm `tc` instala un binario `tc` (PoC N) |
| **D2a** | Bloquear a la 0.16 con un fallo cerrado que ya tiene, medido | **Elegida**: su lector de config aborta con una línea sin `:`; la config de la 2.0 empieza por `---` y toda orden de escritura de la 0.16 sale con 1 sin escribir (PoC C) |
| D2b | Publicar una 0.16.2 que respete `formato` | Descartada por innecesaria: la PoC encontró el fallo cerrado |
| D2c | Solo avisar con `doctor` de la 2.0 | Descartada: la 0.16 sin frenar crea `TASK-001` duplicada en un proyecto migrado (PoC C, control A) |
| **D4a** | La misma `.taskcode/config.yml` con `formato: 2` | **Elegida**: una sola config por proyecto, y el bloqueo se ata a ella |
| D4b | `.taskcodetwo/config.yml` aparte | Descartada: dos configs que pueden decir cosas distintas y la 0.16 seguiría leyendo la suya sin frenar |

## Pruebas de concepto

Guion `poc-f1-12.py` y su salida `poc-f1-12.log`, en la carpeta `poc/` de
TASK-013 (sin enlace: la carpeta de la tarea cambia de estado al cerrarse).
Python 3.12.10 (`python -I -B`), PyYAML 6.0.3, Git 2.56.0 y Node 22.23.4,
con la carpeta de trabajo en
`%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-013\poc\` (borrada al
terminar). OpenDockTrading **solo se lee**: se clona con
`git clone --no-hardlinks` en la carpeta de trabajo, se fija en `develop`
`8141a08` (2026-11-14) y todo se ejecuta sobre esas copias; el remoto es un
repo vacío local. El `taskctl` 0.16.1 y sus hooks solo se lanzan con el cwd
en la copia; nada se instala ni se toca en `~/.claude`. GitHub no se usa;
npm, Homebrew y winget se consultan en solo lectura.

```bash
python -I -B tareas/<estado>/TASK-013/poc/poc-f1-12.py \
  "$LOCALAPPDATA/pruebas-claude/taskcodetwo/task-013/poc/trabajo" . .. \
  ~/.claude/plugins/cache/taskcode-marketplace/taskcode-plugin/0.16.1 > poc-f1-12.log
```

El guion lee la tabla `cifras` de este ADR y sale con 1 si una cifra no es
la medida, si falta una medida o si sobra una fila; también comprueba el
`resumen`, las secciones, los IDs citados, los enlaces y la fila del índice.
Ocho copias mutadas del ADR (una cifra cambiada, una fila borrada, una fila
sin medida, el tiempo de reloj metido en la tabla, un número inventado en
el resumen, un enlace a `tareas/`, un ID que no existe y una sección
borrada) tienen que fallar, cada una por su motivo. El tiempo de reloj no es
una cifra comprobada: va a stderr. Salida observada, recortada (la completa
está en el log):

### N — Nombres

```text
PATH Windows (where tc): ninguna
PATH Windows (where tc2): ninguna
PATH Windows (where taskctl): 2 (bin/ del plugin 0.16.1)
PATH Linux, WSL docker-desktop (command -v tc): ninguna
tc: npm=ocupado (bin tc) ; Homebrew=libre ; winget=libre
tc2: npm=ocupado (sin bin) ; Homebrew=libre ; winget=libre
tctwo: npm=libre ; Homebrew=libre ; winget=libre
taskcodetwo: npm=libre ; Homebrew=libre ; winget=libre
```

La única distro de WSL de esta máquina es `docker-desktop`, mínima, sin
iproute2: no sirve para confirmar el choque de `tc` en una distro de uso
normal. En ella `taskctl` «existe» porque WSL añade el PATH de Windows.

### M — Migración de la copia de OpenDockTrading

```text
commit fijo 8141a08a7: 96 tareas ; por carpeta 00..05: 50 / 0 / 0 / 0 / 44 / 2
--simular: segunda llamada igual ; ficheros cambiados en la copia (con .git): 0
plan: tareas a mover=96 ; a descartada=2 (TASK-015, TASK-068) ; con motivo de ## Descartada=2 ; claves retiradas=192
actualizar sin capacidad tareas-json: codigo 5 ; huecos bloqueantes: scripts/lector-tareas.py (1-44) ...
   ficheros cambiados por la negativa (con .git): 0
subtree split: 1151 commits ; rama de estado tras aplanar y formato 2: 1153 commits
criterio: tareas 96 de 96 ; frontmatter no YAML 0 ; con formato 2 96 ; diferencias 0 ; roadmap iguales (94 filas) ; merge-base ninguna
historia por tarea: commits por ruta >= develop 96/96 ; git log --follow >= el de develop 96/96 ;
   --follow ya roto en develop (la 0.16 mueve y reescribe en el mismo commit): 3 ['TASK-019 1 de 11', 'TASK-020 1 de 11', 'TASK-080 5 de 6']
remoto: refs antes del push 1 ; tras el push 3
ficheros de codigo cambiados por la migracion (fuera de tareas/): ['.gitignore', '.taskcode/config.yml']
lector-tareas.py de OpenDockTrading tras migrar: ve 0 de 94
segunda pasada: formato de origen 2 ; pasos 0 ; codigo 0 ; ficheros cambiados 0
```

Lectura: el plan es puro (0 ficheros cambiados, mismo hash) y la segunda
pasada no hace nada. La migración conserva las 96 tareas, sus dependencias y
su historia; el roadmap de la 0.16 sigue casando fila a fila con las tareas
migradas. `git log --follow` ya estaba roto **en `develop`** para 3 tareas,
porque la 0.16 mueve la carpeta y reescribe `tarea.md` en el mismo commit
(similitud bajo el 50 %); en la rama de estado no empeora y, por ruta, no
falta ningún commit. Por eso el aplanado va en un commit de solo renombres,
separado del formato 2. Sin la capacidad `tareas-json` la migración se niega
(código 5) sin tocar nada: el lector propio de OpenDockTrading vería 0 de 94
tareas tras migrar. La PoC fuerza la migración para medir el resto.

El `subtree split` recorre los 1350 commits de `develop` y deja 1151 en la
rama de estado. Es el paso caro de la migración y su tiempo de reloj varía
entre ejecuciones en la misma máquina, así que no entra en la tabla
comprobada. Medidas con respaldo: «menos de 600 s» en la entrega (el log del
commit 7f431ff, línea 29, solo guardó ese cubo), 614 s en la reejecución
de la revisión 1 y 647 s en la ejecución que deja el log de esta
corrección (su stderr va junto al log, en `poc-f1-12.tiempos.log`).

### M2 — Vuelta atrás con el criterio roto, sobre una migración a medias

```text
estado real recalculado: {"marcador": true, "rama_estado": true, "rama_estado_reutilizable": true}
actualizar con una dependencia borrada en TASK-002: codigo 6 ; diferencias ['TASK-002: dependencias']
tras la vuelta atras: rama develop ; HEAD = SHA previo ; refs nuevas [] ; worktrees 1 ; git status limpio ;
   arbol de trabajo identico ; .git/taskcodetwo no existe ; remoto sin cambios
plan recalculado tras la vuelta atras: igual al inicial
```

*Nota de TASK-201b:* el «codigo 6» de la PoC es hoy código 3
(`rechazada motivo=criterio`); ver la nota de TASK-064c, TASK-199 y
TASK-200 en el punto 4.

Una segunda copia simula una migración interrumpida (rama de estado ya
creada y marcador). `planificar` lo detecta y reutiliza la rama porque su
árbol es el de `tareas/` en la base; se borra una dependencia antes de
evaluar; el criterio lo ve, la vuelta atrás es automática y local, y el plan
recalculado es el inicial.

### C — Convivencia: la 0.16 sobre la copia migrada

Con la copia ya migrada (`develop` con el PR dentro y `tareas/` montada), el
guion lanza `board`, `doctor`, `estado --stdin`, `roadmap --escribir` y
`new --tipo feature` de la 0.16.1 y sus hooks `pre-tool-merge` (con un
`git merge --no-ff` a `develop`), `pre-tool-lectura`, `stop-verificacion` y
`coste-turno` con su JSON por stdin, con cuatro variantes de la config
formato 2 (todas YAML estándar válido). Tras cada orden compara el hash de
cada fichero de la copia, `.git` incluido, y la restaura.

| Orden de la 0.16 | B: con `---` (la que escribe `actualizar`) | A: control, sin `---` | C: listas en bloque | D: `modo_flujo` entre comillas simples |
|---|---|---|---|---|
| `board` | 0, «No hay tareas» | 0, «No hay tareas» | 0 | 0 |
| `doctor` | 1: `config`, `rama-principal`, `tareas-carpetas` | 1: `rama-principal`, `tareas-carpetas` y 18 avisos de claves desconocidas | 1, como B | 1, como B |
| `estado --stdin` | 0, «Nada en marcha» | 0 | 0 | 0 |
| `roadmap --escribir` | **1, no escribe** (el ROADMAP sigue con 94 filas de tarea) | **0, reescribe `tareas/ROADMAP.md`: de 94 filas de tarea a 0** | 1, no escribe | 1, no escribe |
| `new` | **1, no escribe** (`Linea de config invalida (falta ":"): "---"`) | **1, pero escribe `tareas/00-planificadas/TASK-001/tarea.md`**: un `TASK-001` que ya existe en la carpeta fija | 1, no escribe | 1, no escribe |
| hook `pre-tool-merge` | **2, bloquea** (la config no se puede leer) | 0, deja pasar | 2 | 2 |
| hooks `pre-tool-lectura`, `stop-verificacion`, `coste-turno` | 0, sin escribir nada | 0 | 0 | 0 |

```text
.git/taskcode tras la convivencia: [] ; .git/taskcodetwo: ['actualizar'] ; compartidos: 0
D2, variante B: ordenes de escritura de la 0.16 cerradas=True ; hooks que dejan pasar: ['hook stop-verificacion']
D2, variante A: ordenes de escritura de la 0.16 cerradas=False ; hooks que dejan pasar: ['hook pre-tool-merge', 'hook stop-verificacion']
```

Lectura: el lector plano de la config de la 0.16 aborta ante una línea sin
`:` y ante un valor inválido de una clave suya (lo dice su `config.js`: un
valor inválido aborta, una clave desconocida solo avisa). Es un **fallo
cerrado que ya existe**: con `---` en la primera línea ninguna orden de
escritura de la 0.16 entra en el proyecto migrado y su guardián de merges
bloquea. Sin él, la 0.16 crea una tarea con un ID duplicado y reescribe el
roadmap de la rama de estado. Las órdenes de lectura no ven tareas y los
demás hooks son inertes. `doctor` de la 0.16 sale con 1 en todas las
variantes: no encuentra las carpetas de estado (`tareas-carpetas`) y la
copia no tiene `main` (`rama-principal`).

### A — Informe de adopción de OpenDockTrading

Lo que mostraría `tc2 actualizar --simular` en el bloque «hecho a mano»,
con los `fichero:líneas` de F1-11 recalculados en `8141a08` (los scripts no
cambian desde el commit que leyó F1-11), con la 2.0 de hoy (ninguna
capacidad: solo las que implementa el propio `actualizar`) y, tras la
barra, con la 2.0.0 prevista:

```text
parche  scripts/lector-tareas.py:1-44 (44 de 44) ; tareas-json ; queda: hueco bloqueante | retirar con sustitucion
parche  scripts/comprobar-modulos.py:_cargar_grafo 87-92, tareas_vivas 95-105 (17 de 458) ; tareas-json ; hueco bloqueante | retirar con sustitucion
parche  scripts/comprobar-fallos.py:_cargar_grafo 51-56, tareas_vivas 302-310 (15 de 470) ; tareas-json ; hueco bloqueante | retirar con sustitucion
parche  scripts/verificar.bat:3-5 (3 de 92) ; puertas-en-ci ; queda: hueco | retirar
parche  scripts/verificar.bat:16-18, 35-37, 44-47 (10 de 92) ; puertas-en-ci ; queda: hueco | retirar
parche  scripts/verificar.bat:25 (1 de 92) ; cli-2 ; queda: hueco | retirar
parche  scripts/verificar.bat:59 (1 de 92) ; roadmap-nativo ; queda: hueco | retirar
propio  scripts/comprobar-fallos.py (455), scripts/comprobar-modulos.py (441), scripts/verificar.bat (77)
sin 2.0:          lineas que se retiran=0 ; que se quedan=1064 (propias=973, huecos bloqueantes=76)
2.0.0 prevista:   lineas que se retiran=91 (solas=15, con sustitucion=76) ; que se quedan=973
-- ficheros fuera de tareas/ que nombran taskctl o TaskCode: 18 ; sin clasificar en F1-11: 15
   (CHANGELOG.md, CLAUDE.md, README.md, cinco de docs/, dos evidencias, scripts/comprobar-entorno.py:35-275,
    scripts/comprobar-secretos.py:35, scripts/resumen-verificacion.py:136, tools/odt-arquitectura/tests/verificar.rs)
```

Lectura: el **91 / 973** de F1-11 se reproduce en el commit de hoy, ahora
partido en lo que se retira solo (15 líneas de `verificar.bat`) y lo que
necesita sustituir código del proyecto (76). Sin `tareas-json` en la 2.0,
esas 76 son huecos bloqueantes. El informe encuentra además 15 ficheros que
nombran TaskCode y que F1-11 no clasificó: casi todos documentación; los
tres scripts (`comprobar-entorno.py` comprueba la versión de `taskctl`) son
material para el estudio de adopción. El uso de campos sale como en F1-9:
ocho campos de la 0.16 sin ningún valor propio en OpenDockTrading.

### Cifras de la PoC

Cada fila es una medida del guion, con la sección que la produce. El guion
falla si un valor no es el medido, si falta una medida o si sobra una fila.
Solo entran valores que no dependen del reloj. Las ejecuciones de prueba
reutilizaron el `subtree split` de una caché fuera de la copia; la del log,
no.

<!-- cifras:inicio -->
| Cifra | Valor | Fuente |
|---|---|---|
| Homebrew: taskcodetwo | `libre` | N |
| Homebrew: tc | `libre` | N |
| Homebrew: tc2 | `libre` | N |
| Homebrew: tctwo | `libre` | N |
| PATH Linux (WSL docker-desktop): taskcodetwo | `ninguna` | N |
| PATH Linux (WSL docker-desktop): taskctl | `existe (PATH de Windows por la interoperabilidad de WSL)` | N |
| PATH Linux (WSL docker-desktop): tc | `ninguna` | N |
| PATH Linux (WSL docker-desktop): tc2 | `ninguna` | N |
| PATH Linux (WSL docker-desktop): tctwo | `ninguna` | N |
| PATH Windows: taskcodetwo | `ninguna` | N |
| PATH Windows: taskctl | `2 (bin/ del plugin 0.16.1)` | N |
| PATH Windows: tc | `ninguna` | N |
| PATH Windows: tc2 | `ninguna` | N |
| PATH Windows: tctwo | `ninguna` | N |
| npm: taskcodetwo | `libre` | N |
| npm: tc | `ocupado (bin tc)` | N |
| npm: tc2 | `ocupado (sin bin)` | N |
| npm: tctwo | `libre` | N |
| winget: taskcodetwo | `libre` | N |
| winget: tc | `libre` | N |
| winget: tc2 | `libre` | N |
| winget: tctwo | `libre` | N |
| --simular: ficheros cambiados en la copia (con .git) | `0` | M |
| --simular: hash del plan en dos llamadas | `igual` | M |
| OpenDockTrading: tareas | `96` | M |
| OpenDockTrading: tareas por carpeta (00..05) | `50 / 0 / 0 / 0 / 44 / 2` | M |
| actualizar con huecos bloqueantes: codigo y ficheros cambiados | `5 y 0` | M |
| commits de develop que tocan tareas/ | `1151` | M |
| criterio: diferencias de la instantanea | `0` | M |
| criterio: frontmatter que carga PyYAML con formato 2 | `96/96` | M |
| criterio: merge-base de develop y la rama de estado | `ninguna` | M |
| criterio: roadmap por estructura | `iguales (94 filas)` | M |
| criterio: tareas con git log --follow igual o mayor que en develop | `96/96` | M |
| criterio: tareas con todos sus commits en la rama de estado | `96/96` | M |
| criterio: tareas en la rama de estado | `96 de 96` | M |
| ficheros de codigo que cambia la migracion | `.gitignore, .taskcode/config.yml` | M |
| git log --follow ya roto en develop por la 0.16 | `TASK-019 1 de 11, TASK-020 1 de 11, TASK-080 5 de 6` | M |
| lector-tareas.py con el glob de la carpeta fija | `96 de 94` | M |
| lector-tareas.py tras migrar: tareas que ve | `0 de 94` | M |
| lector-tareas.py: descartadas del formato 2 que no reconoce | `TASK-015, TASK-068` | M |
| plan: archivadas a descartada con motivo de ## Descartada | `2/2` | M |
| plan: claves retiradas (revision_codex, ultimo_commit_revisado) | `192` | M |
| plan: tareas cuyo estado del frontmatter no casaba con su carpeta | `2` | M |
| precondicion: tareas en diseno, en curso o en revision | `0` | M |
| remoto: refs antes del criterio y tras el push | `1 -> 3` | M |
| segunda pasada: pasos del plan y ficheros cambiados | `0 y 0` | M |
| subtree split: commits de la rama de estado | `1151` | M |
| reanudar: rama de estado a medias reutilizable | `si` | M2 |
| vuelta atras: codigo con el criterio roto | `6` | M2 |
| vuelta atras: diferencia detectada | `TASK-002: dependencias` | M2 |
| vuelta atras: estado final | `HEAD = previo, 0 refs, 1 worktree, status limpio, remoto sin cambios` | M2 |
| vuelta atras: plan recalculado igual al inicial | `si` | M2 |
| .git/taskcode y .git/taskcodetwo: ficheros compartidos | `0` | C |
| 0.16 board, config A: codigo | `0` | C |
| 0.16 board, config B: codigo | `0` | C |
| 0.16 board, config C: codigo | `0` | C |
| 0.16 board, config D: codigo | `0` | C |
| 0.16 doctor, config A: codigo | `1` | C |
| 0.16 doctor, config A: comprobaciones en error | `rama-principal, tareas-carpetas` | C |
| 0.16 doctor, config B: codigo | `1` | C |
| 0.16 doctor, config B: comprobaciones en error | `config, rama-principal, tareas-carpetas` | C |
| 0.16 doctor, config C: codigo | `1` | C |
| 0.16 doctor, config C: comprobaciones en error | `config, rama-principal, tareas-carpetas` | C |
| 0.16 doctor, config D: codigo | `1` | C |
| 0.16 doctor, config D: comprobaciones en error | `config, rama-principal, tareas-carpetas` | C |
| 0.16 hook pre-tool-merge, config A: codigo | `0` | C |
| 0.16 hook pre-tool-merge, config B: codigo | `2` | C |
| 0.16 hook pre-tool-merge, config C: codigo | `2` | C |
| 0.16 hook pre-tool-merge, config D: codigo | `2` | C |
| 0.16 hook stop-verificacion, config A: codigo | `0` | C |
| 0.16 hook stop-verificacion, config B: codigo | `0` | C |
| 0.16 hook stop-verificacion, config C: codigo | `0` | C |
| 0.16 hook stop-verificacion, config D: codigo | `0` | C |
| 0.16 new, config A: ID duplicado creado | `TASK-001` | C |
| 0.16 new, config A: codigo | `1` | C |
| 0.16 new, config B: ID duplicado creado | `ninguno` | C |
| 0.16 new, config B: codigo | `1` | C |
| 0.16 new, config C: ID duplicado creado | `ninguno` | C |
| 0.16 new, config C: codigo | `1` | C |
| 0.16 new, config D: ID duplicado creado | `ninguno` | C |
| 0.16 new, config D: codigo | `1` | C |
| 0.16 roadmap --escribir, config A: codigo | `0` | C |
| 0.16 roadmap --escribir, config B: codigo | `1` | C |
| 0.16 roadmap --escribir, config C: codigo | `1` | C |
| 0.16 roadmap --escribir, config D: codigo | `1` | C |
| 0.16 roadmap --escribir, config A: filas de tarea del ROADMAP | `94 -> 0` | C |
| 0.16 roadmap --escribir, config B: filas de tarea del ROADMAP | `94 -> 94` | C |
| 0.16 roadmap --escribir, config C: filas de tarea del ROADMAP | `94 -> 94` | C |
| 0.16 roadmap --escribir, config D: filas de tarea del ROADMAP | `94 -> 94` | C |
| D2: ordenes de escritura de la 0.16 cerradas con la config A | `no` | C |
| D2: ordenes de escritura de la 0.16 cerradas con la config B | `si` | C |
| D2: ordenes de escritura de la 0.16 cerradas con la config C | `si` | C |
| D2: ordenes de escritura de la 0.16 cerradas con la config D | `si` | C |
| OpenDockTrading, 2.0.0 prevista: lineas que se retiran / se quedan | `91 / 973` | A |
| OpenDockTrading, 2.0.0 prevista: retiradas solas / con sustitucion | `15 / 76` | A |
| OpenDockTrading, sin 2.0: lineas que se retiran / se quedan | `0 / 1064` | A |
| OpenDockTrading, sin 2.0: retiradas solas / con sustitucion | `0 / 0` | A |
| OpenDockTrading: lineas propias que se quedan | `973` | A |
| ficheros fuera de tareas/ que nombran taskctl o TaskCode: total / sin clasificar | `18 / 15` | A |
| uso: campos de la 0.16 sin ningun valor propio en OpenDockTrading | `agente_revisor, complejidad, modelo_sugerido, regla_seleccion_skill, revision_codex, skills_recomendados, tipo, ultimo_commit_revisado` | A |
| F1-10: lineas con taskctl / taskcode/tareas / .git/taskcode | `9 / 1 / 0` | G |
| F1-11: lineas con taskctl / taskcode/tareas / .git/taskcode | `35 / 9 / 0` | G |
| F1-1: lineas con taskctl / taskcode/tareas / .git/taskcode | `1 / 16 / 0` | G |
| F1-2: lineas con taskctl / taskcode/tareas / .git/taskcode | `0 / 9 / 2` | G |
| F1-3: lineas con taskctl / taskcode/tareas / .git/taskcode | `3 / 8 / 0` | G |
| F1-4: lineas con taskctl / taskcode/tareas / .git/taskcode | `28 / 7 / 0` | G |
| F1-5: lineas con taskctl / taskcode/tareas / .git/taskcode | `1 / 13 / 0` | G |
| F1-6: lineas con taskctl / taskcode/tareas / .git/taskcode | `2 / 9 / 0` | G |
| F1-7: lineas con taskctl / taskcode/tareas / .git/taskcode | `4 / 1 / 0` | G |
| F1-8: lineas con taskctl / taskcode/tareas / .git/taskcode | `5 / 4 / 0` | G |
| F1-9: lineas con taskctl / taskcode/tareas / .git/taskcode | `0 / 1 / 0` | G |
<!-- cifras:fin -->

<!-- resumen:inicio -->
Dónde gana la 2.0 al migrar OpenDockTrading: **96 de 96** tareas con sus
dependencias, **96/96** con todos sus commits y con `git log --follow`
igual o mejor que en `develop`, **2/2** archivadas a `descartada` con su
motivo, y en el código solo cambian `.gitignore` y `.taskcode/config.yml`;
`--simular` cambia **0** ficheros y la segunda pasada, **0 y 0**; con el
criterio roto, la vuelta atrás deja la copia como estaba. Con la 2.0.0
prevista se retiran y se quedan **91 / 973** líneas. Dónde no gana o falta
algo: sin `tareas-json` la migración se niega (código y ficheros cambiados:
**5 y 0**), porque el lector propio vería **0 de 94** tareas; y el
`--follow` que la 0.16 ya rompió en `develop` no se recupera.
<!-- resumen:fin -->

## Decisión

1. **El plan de migración es un dato** (PL1). `planificar(proyecto)` lee el
   repo sin escribir nada (`git cat-file`, `ls-tree`, `status
   --no-optional-locks`) y devuelve un JSON canónico con su hash:
   - `tc2 actualizar --simular [--json]` lo muestra; es el instrumento del
     estudio de adopción (el hito de decisiones en `init` y `actualizar` es de
     TASK-094). Bloques del informe: **uso** (la tabla de campos de F1-9 con
     las tareas de cada campo fuera del valor por defecto), **hecho a mano**
     (las prácticas de F1-11 con `fichero:líneas` recalculados, su
     `cubierto_por` y la acción), **movimientos** (cada tarea `de → a`, sus
     cambios de frontmatter y el hash del `tarea.md` resultante; la config
     antes y después), **precondiciones**, **estado real** (rama de estado,
     marcador, si es reutilizable) y **lo que nombra TaskCode fuera de
     `tareas/` sin clasificar**.
   - `tc2 actualizar` vuelve a calcular el plan y sale con **3** si el hash no
     es el simulado; aplica exactamente ese plan (cada `tarea.md` escrito
     tiene que dar el hash del plan).
   - **Idempotente**: con `formato: 2` el plan sale vacío y no hace nada; una
     migración a medias se recalcula desde el estado real (la rama de estado
     se reutiliza si su árbol es el de `tareas/` en la base).
   - Códigos: 0 hecho o nada que hacer; **3** plan cambiado; **4**
     precondición (tarea en diseño, en curso o en revisión, o árbol sucio);
     **5** hueco bloqueante (punto 8); **6** criterio de salida en rojo, con la
     vuelta atrás ya hecha. Encajan en el contrato de salida de F1-4 cuando
     F2 los fije.
   - *Nota de TASK-187b (2026-12-11, decisión de Carlos en TASK-064b):* al
     fijarlos, el contrato de F2-3 ya tenía el 4 y el 5 ocupados (`5` es
     `agotada`), así que plan cambiado, precondición y hueco bloqueante salen
     los tres **`rechazada` (3)** con su `motivo`: `plan-distinto`,
     `precondicion` y `hueco-bloqueante`. La orden es `tc2 actualizar --plan
     <hash>` (el hash que dio `--simular`, con el mismo `--inventario` y
     `--config`); el hash no cuenta las acciones de estado real (rama de
     estado y marcador), que cambian al aplicar. `--inventario` no es
     obligatorio: sin él no se detecta ningún hueco bloqueante.

2. **Qué migra** (con la tabla de campos de F1-9):

   | De la 0.16 | En la 2.0 |
   |---|---|
   | `tareas/NN-estado/TASK-NNN/` | `TASK-NNN/` en la raíz de la rama de estado; el estado sale de la carpeta |
   | `05-archivadas/` | `estado: "descartada"` y `motivo` sacado del primer párrafo de `## Descartada…`; si no lo hay, `motivo: null` y el plan lo marca «motivo a pedir» |
   | `tareas/NN-estado/.gitkeep` | se borran (las carpetas de estado desaparecen) |
   | frontmatter de la 0.16 | formato 2 de F1-9: `formato: 2`, cadenas y fechas entre comillas dobles, `modelo_sugerido` → `roles.implementacion.modelo`, `skills_recomendados` y `regla_seleccion_skill` → `roles.implementacion`, `agente_revisor` → `roles.revision.agente`; fuera `revision_codex` y `ultimo_commit_revisado`; `carril` y `estimacion` a `null`; las claves desconocidas se conservan (F1-9 D4a). El cuerpo, byte a byte |
   | `tareas/ROADMAP.md` | se lleva tal cual a la raíz de la rama de estado; la 2.0 lo regenera con el contenido de F1-1 en su primera transición (F3-4) |
   | `.taskcode/config.yml` plana | la misma ruta (D4a) con `---` en la primera línea, `formato: 2`, las claves base de F2-7 y los bloques de F1-11 (`verificacion`, `derivados`, `confianza_incluye`); los valores de la 0.16 pasan tal cual (`comando_verificacion` → `verificacion.comando`, `timeout_verificacion` → `perfiles.completa.timeout`) y lo que la 0.16 no tenía lo declara el proyecto (F1-11, «valores a rellenar»). **Comillas**: las claves que la 0.16 también lee (hoy solo `modo_flujo`) van entre **comillas dobles**, porque la 0.16 quita las dobles pero conserva las simples dentro del valor (variante D de la PoC C); es el mismo criterio que F1-9 fija para las cadenas del frontmatter de `tarea.md`, aplicado aquí por analogía a `config.yml`; las órdenes y rutas de los bloques nuevos, que la 0.16 no lee, van entre **simples** o con `/`, como fija F1-11 (decisión 1), para que el `\v` de una ruta de Windows no sea un escape |
   | `.gitignore` | añade `tareas/` |
   | `.git/taskcode/` (estado interno de la 0.16) | no migra: lo borra la desinstalación de la 0.16 (F9-10) |

3. **Historia** (HI1): `git subtree split -P tareas <base>` crea la rama
   huérfana **`taskcodetwo/tareas`** con la historia de cada fichero; encima
   van **dos** commits con el trailer `Migrado-desde: <sha de la base>`: el
   aplanado (solo `git mv`, para que `--follow` los siga al 100 %) y el
   formato 2. `develop` conserva su historia intacta; los SHA de la rama de
   estado son nuevos, y el trailer dice de dónde salen.

4. **Transacción y vuelta atrás** (TR1).
   - Precondiciones: ninguna tarea en diseño, en curso ni en revisión; árbol
     limpio; plan igual al simulado; ningún hueco bloqueante.
   - *Nota de TASK-187b (2026-12-11, decisiones de Carlos en TASK-187):* la
     precondición se amplía con un ID repetido en dos carpetas
     (`id-repetido`), los ficheros ignorados o no versionados dentro de
     `tareas/`, nombrados uno a uno (`ignorado`, `no-versionado`: la
     migración solo mueve lo versionado), y HEAD desacoplado
     (`head-desacoplado`: sin rama no hay vuelta atrás). Desde un worktree
     enlazado sale `rechazada motivo=worktree-enlazado` antes de planificar.
     El marcador es **rico**: versión, rama y SHA previos, si añadió
     `/tareas/` a `.git/info/exclude`, y una segunda escritura con los SHA de
     las ramas creadas, tras fijarlas; se escribe de forma atómica (temporal
     y renombrado) con el cerrojo tomado. La vuelta atrás borra cada rama
     solo si su punta sigue en el SHA del marcador (si no, rechaza sin
     borrar), y para en el primer paso que falle conservando el marcador.
   - *Nota de TASK-187c (2026-12-12, decisiones de Carlos en TASK-187c):* la
     segunda escritura del marcador va **antes** de `fijar`, con los SHA que
     `fijar` va a poner: si `adelantar` falla con `actualizar/formato-2` ya
     creada, la vuelta atrás tiene el SHA para borrarla por CAS. El cerrojo
     del clon se toma antes de leer el marcador, y el marcador se lee antes
     de validar `--plan` (`cerrojo`, `migracion-a-medias` hasta TASK-187e,
     `marcador-invalido`); sin `--config` sale `config-a-declarar`. La caché
     de `git subtree` se borra tras `construir`, salga bien o mal. Una vuelta
     atrás por un fallo sale con el informe y el código del fallo y
     `vuelta-atras=hecha`, o `vuelta-atras=parada paso=<paso>` si no acabó;
     no hay código nuevo. Hasta que la parte d haga el switch y el montaje,
     un plan válido se ensaya: se escribe hasta `fijar`, se deshace entero y
     sale `rechazada motivo=sin-aplicar`.
   - *Nota de TASK-187d (2026-12-12, decisiones de Carlos en TASK-187d):*
     tras `fijar`, si HEAD ya no es el SHA del marcador sale `rechazada
     motivo=head-movido` (3) sin switch; si no, switch a
     `actualizar/formato-2` y montaje de `tareas/` con el cerrojo de aplicar
     ya tomado (`montar_bajo`); un montaje que no es éxito es un fallo. La
     vuelta atrás empieza por quitar el worktree de la rama de estado sin
     forzar y volver a la rama previa si HEAD está en
     `actualizar/formato-2`; los dos pasos se deducen del repo, no del
     marcador. El ensayo sigue: hasta que existan el criterio (punto 5) y la
     reanudación, un plan válido hace también el switch y el montaje, lo
     deshace todo y sale `rechazada motivo=sin-aplicar`.
   - *Nota de TASK-187e (2026-12-12, decisiones de Carlos en TASK-187e):*
     el marcador se clasifica con el cerrojo tomado y antes de planificar.
     Uno con `completa: true` es de una migración terminada: sale
     `sin-cambios motivo=terminada` y nunca se deshace (lo pondrá quien deje
     la migración puesta, TASK-064c; un marcador sin el campo es `false`).
     Uno con los dos SHA, las ramas propias ausentes o en ellos y una
     historia que cuadra es reanudable: la historia se relee del repo sin
     `git subtree` (el aplanado lleva el trailer `Migrado-desde: <base>`, el
     split es su padre y su árbol es el de `<base>:tareas`: se compara la
     raíz, no la punta; y el padre de `actualizar/formato-2` es la base), el
     plan se recalcula sobre el SHA del marcador y no sobre HEAD (sin las
     precondiciones del árbol de trabajo si HEAD ya está en
     `actualizar/formato-2`), el hash tiene que ser el del marcador (si no,
     `rechazada motivo=plan-distinto` con el del marcador), y se sigue desde `fijar` (que no rehace lo que
     ya está en su SHA; sin switch si HEAD ya está en `actualizar/formato-2`)
     con `reanudada=si`. Cualquier otro se deshace al entrar y la orden para:
     `rechazada motivo=no-reanudable vuelta-atras=hecha`. El ensayo sigue
     también al reanudar. Una base con un submódulo sin inicializar migra
     de punta a punta y `actualizar/formato-2` conserva el gitlink.
   - Todo en local: marcador `.git/taskcodetwo/actualizar/previo.json` con la
     rama y el SHA previos; ref de la rama de estado; rama
     `actualizar/formato-2` con un commit que quita `tareas/`, la ignora y
     migra la config; worktree de la rama de estado en `tareas/`.
   - Se evalúa el criterio (punto 5). En rojo, **vuelta atrás automática y
     local**: se quita el worktree, se vuelve a la rama y al SHA previos, se
     borran las dos ramas, la caché de `git subtree` y `.git/taskcodetwo/`;
     no se ha empujado nada. Código 6.
   - En verde, push de la rama de estado (directo, F1-5) y de
     `actualizar/formato-2`, que entra en `develop` por PR (F1-5 protege
     `develop`). Hasta que entra, el clon se queda en esa rama.
   - Después del push, `tc2 actualizar --deshacer` revierte el commit de
     `develop` por PR y deja la rama de estado **congelada** con un commit que
     lo dice: F1-5 prohíbe borrarla o forzarla.
   - *Nota de TASK-064c, TASK-199 y TASK-200 (2026-12-16, decisiones de
     Carlos del 2026-12-15):* sustituye a lo que dicen las notas de
     TASK-187c y TASK-187d sobre el ensayo (`rechazada motivo=sin-aplicar`)
     y al «Código 6» del criterio en rojo; la salida real es esta (rutas
     bajo `crates/tc2/src/`).
     **Criterio en rojo:** `rechazada motivo=criterio` con sus claves
     (`migrar/criterio.rs:239-240`), vuelta atrás automática y
     `vuelta-atras=hecha`, o la parada si no acaba
     (`migrar/aplicar.rs:247-248`); código 3, el de `rechazada`
     (`contrato.rs:64`), no el 6, que es `conflicto` (`contrato.rs:67`).
     **En verde:** el marcador pasa a `completa: true` antes del primer push
     (`migrar/aplicar.rs:234-240`); se publican las dos ramas, la de estado
     primero (`migrar/aplicar.rs:255-259`), cada una como
     `<sha>:refs/heads/<rama>` sin force (`migrar/aplicar.rs:297-298`), y
     sale `esperando motivo=pr` (7, `contrato.rs:68`;
     `migrar/aplicar.rs:244` y `412`) con `plan=`, `rama=actualizar/formato-2`
     y `base=` (`migrar/aplicar.rs:389-395`), las claves del criterio
     detrás (`tareas= formato2= diferencias= roadmap= merge-base= historia=
     follow=`, `migrar/aplicar.rs:396-399` con `migrar/criterio.rs:203`,
     TASK-201a) y, en el diagnóstico, las órdenes `gh pr create` y `glab mr
     create` (`migrar/aplicar.rs:424`, `i18n/catalogo/actualizar.rs:135-137`).
     Un push que falla deja el marcador `completa` y sin vuelta atrás; el
     reintento es el mismo `--plan`: el marcador terminado solo republica
     (`migrar.rs:884-885`) y sale `esperando motivo=pr ... reintento=si`
     sin las claves, porque no reevalúa el criterio
     (`migrar/aplicar.rs:184-186`), o `sin-cambios motivo=terminada` si no
     queda nada que publicar (`migrar/aplicar.rs:187-188`). `sin-aplicar`
     desaparece: no queda en el código (`grep -rn sin-aplicar crates/` sin
     resultados).
     **`--deshacer`** (`migrar/deshacer.rs`): exige un marcador con
     `completa: true` y la punta de `actualizar/formato-2` (si no,
     `rechazada motivo=sin-migracion`, `:92` y `:102`); busca el merge de
     `actualizar/formato-2` en `origin/<base>` y en la `<base>` local sin
     `fetch` (si no está, `rechazada motivo=sin-merge`, `:118` y `:155`);
     construye el revert con `merge-tree` y `commit-tree` sin tocar árbol ni
     índice (`:201` y `:217`; `git/mod.rs:191`; con conflictos, `rechazada
     motivo=conflicto`, `:204`) con el trailer `Deshace: <merge>` (`:166`)
     en `actualizar/deshacer` (`huella.rs:44`), que solo crea si no existía
     (`:61-68`); una `actualizar/deshacer` sin ese trailer es `rechazada
     motivo=deshacer-existente` (`:190`). Congela la rama de estado con un
     commit `Congelada-por: <revert>` (`:171`, `:239`), sobre la remota si
     va por delante (`:274-280`), y la adelanta solo por fast-forward
     (`:70`; `migrar/historia.rs:354`); si diverge de verdad, `rechazada
     motivo=estado-diverge` (`:285`). Publica las dos sin borrar ni forzar
     (`:72-77`, con `migrar/aplicar.rs:297`): un rechazo que la punta real
     de `origin` (por `ls-remote`, `migrar/aplicar.rs:371-372`,
     `git/remoto.rs:199-200`) ya contiene cuenta como al día
     (`migrar/aplicar.rs:316`); si no, `rechazada motivo=no-fast-forward`
     (`migrar/aplicar.rs:329`). Sale `esperando motivo=pr
     rama=actualizar/deshacer` (7, `:78-83`) sin `plan=` ni claves del
     criterio. Todos los rechazos salen con código 3 (`contrato.rs:64`).
   - *Nota de TASK-201b (2026-12-16, medida real sobre una copia de
     Topoplanet, decisiones de Carlos en TASK-201b):* completa la nota
     anterior (rutas bajo `crates/tc2/src/`).
     **Lo que la nota anterior no decía** (MENORES de la revisión de
     TASK-201a): (1) `--plan` con la rama de estado remota en otro commit
     sale `rechazada motivo=no-fast-forward` con el texto
     `ESTADO_PUBLICADO_DISTINTO` y repetir no converge
     (`migrar/aplicar.rs:325`, `i18n/catalogo/actualizar.rs:183`); (2) un
     rechazo por contención en el remoto es `rechazada motivo=ref-ocupada`
     y repetir sí lo arregla (`migrar/aplicar.rs:303-305`); (3) la nota
     anterior sustituye también lo que dice del ensayo la nota de
     TASK-187e («el ensayo sigue también al reanudar»); (4) los textos de la
     rama de estado nunca proponen borrarla (F1-5), y `RAMA_REMOTA_DIVERGE`,
     el de `actualizar/*`, sí propone borrar la rama remota a mano
     (`migrar/aplicar.rs:326`, `i18n/catalogo/actualizar.rs:143`); (5) la
     congelada puede tener dos padres: si la local es una congelada vieja
     y la remota va por delante, la remota de primer padre y la congelada de
     segundo (`migrar/deshacer.rs:231-233`, test
     `congelada_vieja_converge_sobre_la_remota`, `:514-522`); (6)
     `--deshacer` exige además la SHA de la rama de estado en el marcador
     (`migrar/deshacer.rs:98-106`).
     **Medida real** sobre una copia de Topoplanet (`git clone --bare
     --no-hardlinks` en un bare local y un clon de él, sin GitHub; el
     Topoplanet real solo se leyó y sus fotos de `status`, refs, worktrees y
     stash son idénticas antes y después), binario `tc2` release de
     `develop` con la TASK-201a: `develop` con 906 commits; `--simular`
     da `plan=9f3f592f…` (código 0, 3,3 s) y `--plan` con ese hash sale
     `actualizar esperando motivo=pr plan=9f3f592f… rama=actualizar/formato-2
     base=develop tareas=1193/1193 formato2=1193/1193 diferencias=0
     roadmap=iguales merge-base=ninguna historia=1193/1193 follow=1193/1193`
     (código 7) en 2095,6 s: `subtree split` 599,2 s (`t_abs` de su raíz en
     la traza `GIT_TRACE2_EVENT`), montaje 25,6 s, criterio 1455,5 s y los
     dos push 11,1 s. El criterio lanza 2389 procesos `git` raíz (1
     `merge-base`, 2 `log --name-only` y 2386 `log --follow`: 2N+3 exacta
     con N = 1193) y 5 lecturas (dos `Vista`, con `ls-tree` y `cat-file
     --batch` cada una, y el `show` del `ROADMAP.md`;
     `migrar/criterio.rs:255`, `:270` y `:282`). Tras un merge `--no-ff` de
     `origin/actualizar/formato-2` en `develop` hecho desde un segundo clon
     del bare, que simula el PR (autorizado por Carlos aunque el guardián de
     merges de la 0.16 lo bloquea), y `git fetch` en la copia, `--deshacer`
     sale `actualizar esperando motivo=pr rama=actualizar/deshacer
     base=develop` (código 7, 8,4 s): en el bare, `actualizar/deshacer` es
     un commit con `Deshace: <merge>` cuyo árbol es el de `develop` antes
     del merge, y `taskcodetwo/tareas` avanza por fast-forward a un commit
     `Congelada-por: <revert>` con el árbol de la rama de estado.

5. **Criterio de salida** (CR1), todo medible y sin juicio:
   - misma instantánea `{id → título, estado, dependencias, sprint,
     etiquetas}` desde las carpetas de la 0.16 en la base y desde la rama de
     estado (estado de la 0.16 = el de su carpeta; `05-archivadas` =
     `descartada`);
   - todos los `tarea.md` cargan con un parser YAML estándar y tienen
     `formato: 2`;
   - el `ROADMAP.md` casa **por estructura** con las tareas migradas (cada
     fila de tarea, sus dependencias y si está terminada; descartadas fuera);
   - `merge-base` de la rama de código y la rama de estado vacío (huérfana);
   - historia por tarea: en la rama de estado, al menos tantos commits por
     ruta como en `develop`, y `git log --follow` igual o mayor que en
     `develop`.

6. **Convivencia y bloqueo** (D2a, D4a).
   - **Por proyecto manda el `formato` de `.taskcode/config.yml`**: sin él,
     la 0.16; con `formato: 2`, la 2.0. La 2.0 se niega a escribir en un
     proyecto sin `formato: 2`, salvo `actualizar` y `doctor`.
   - **Fallo cerrado de la 0.16 medido** (D2a): su lector de config aborta
     con una línea sin `:` y con un valor inválido de una clave suya. La
     config que escribe `actualizar` **empieza por `---`** (marca de documento
     que un parser YAML estándar acepta): `new` y `roadmap --escribir` de la
     0.16 salen con 1 sin escribir nada y su guardián de merges bloquea
     (código 2). Sin esa línea (control A), la 0.16 solo avisa de las claves
     desconocidas y `roadmap --escribir` reescribe el `ROADMAP.md` de la rama
     de estado con 0 tareas. El validador de la 2.0 (F2-7) exige la primera
     línea `---` y `doctor` la repone si falta. D2 no necesita publicar una
     0.16.2 (b) ni se queda en un aviso (c).
   - **Lo que no frena**: `board` y `estado --stdin` de la 0.16 solo leen y
     no ven tareas («No hay tareas», «Nada en marcha»); sus hooks
     `stop-verificacion`, `coste-turno` y `pre-tool-lectura` salen con 0 sin
     escribir nada (sin `comando_verificacion` ni tarea en una carpeta de
     estado son inertes). No hace falta desactivar el plugin 0.16 en un
     proyecto migrado; la desinstalación es la de F9-10.
   - **`doctor` de la 2.0** detecta las dos instalaciones (caché
     `taskcode-plugin` y `taskctl` en el PATH) y dice cuál manda en el
     proyecto según `formato`; avisa de estructura mixta (carpetas
     `NN-estado/` dentro de la rama de estado) y de una config formato 2 sin
     `---`.
   - **Estado bajo `.git`**: la 0.16 usa `.git/taskcode/`, la 2.0
     `.git/taskcodetwo/`; no comparten ningún fichero (PoC C).
   - **Status line**: una sola ranura en el `settings.json` del usuario.
     Mientras la 0.16 esté instalada la 2.0 no la toma; `tc2 doctor` lo dice.
     La desinstalación de la 0.16 (F9-10) la pasa a `tc2 estado --stdin`.
   - **Orden**: migrar y verificar (criterio en verde y PR dentro) antes de
     desinstalar la 0.16 (F9-10); nunca con una tarea en curso; opcional y
     por proyecto.

7. **Nombres definitivos** (D1a), aprobados por Carlos el 2026-11-14 en la conversación de la tarea; queda registrado en la sección «Decisiones de la persona» del `tarea.md` de TASK-013.
   Distintos de los de la 0.16 y los mismos tras desinstalarla:

   | Pieza | 0.16 | 2.0 |
   |---|---|---|
   | CLI | `taskctl` | **`tc2`** |
   | Plugin del marketplace | `taskcode-plugin` | **`taskcodetwo`** |
   | Prefijo de skills | `taskcode-plugin:` | **`taskcodetwo:`** |
   | Estado bajo `.git` | `.git/taskcode/` | **`.git/taskcodetwo/`** |
   | Rama de estado | — (F1-1 la llamó `taskcode/tareas`) | **`taskcodetwo/tareas`** |
   | Status line | `taskctl estado --stdin` | **`tc2 estado --stdin`** |
   | Hooks | `hooks/hooks.json` del plugin 0.16 | los del plugin `taskcodetwo` (solo atajos opcionales, F1-11 dec. 10) |
   | Paquete npm | — | **`taskcodetwo`** con el binario `tc2` (el paquete `tc2` está ocupado) |
   | winget y Homebrew | — | `taskcodetwo` (libre en los dos el 2026-11-14) |
   | Config del proyecto | `.taskcode/config.yml` | la misma, con `formato: 2` (D4a) |

8. **Retirada de parches.** Cada parche de F1-11 declara `cubierto_por`, una
   capacidad que la 2.0 instalada anuncia (`estado-descartada`,
   `config-formato-2`, `tareas-json`, `puertas-en-ci`, `cli-2`,
   `roadmap-nativo`). Con la capacidad anunciada:
   - un bloque de líneas o un fichero que nadie carga se **retira solo** en
     el commit de `actualizar/formato-2`;
   - un fichero que otros cargan o una función se **retira con sustitución**:
     el plan da `fichero:líneas` y la sustitución es código del proyecto (la
     2.0 no reescribe código ajeno por heurística).
   Sin la capacidad, el parche **se queda como hueco**. Un hueco que lee la
   forma de carpetas de la 0.16 es **bloqueante**: `actualizar` se niega
   (código 5; *nota de TASK-187b:* `rechazada` (3) con
   `motivo=hueco-bloqueante`, punto 1) sin tocar nada, porque migrar dejaría ciego al proyecto
   (OpenDockTrading: su lector pasa de 94 a 0 tareas). Lo propio se queda y
   pasa a los bloques de F1-11 (comando único con perfiles, F1-7).

9. **Orden de pilotos y dependencias** (D3a): **OpenDockTrading** primero
   (F9-7), después el **relevo de TaskCodeTwo** (F4-5) y por último
   **ToolsaWeb** (F9-8). Propuesta de cambio de dependencias en el plan, que
   se aplica con `taskctl` al cerrar esta tarea (no la cambia este ADR):
   F9-7 deja de depender de F9-6; F4-5 pasa a depender de F9-7; F9-8 pasa a
   depender de F4-5. Antes de migrar OpenDockTrading, sus lectores tienen que
   leer la carpeta fija o `tc2 tareas --json` (punto 8).
   - *Nota de TASK-201a (2026-12-16, adenda de TASK-171):* el párrafo
     anterior queda sustituido en lo que dice de los pilotos: el piloto
     único de la 2.0 es **Topoplanet** (F9-7), que sustituye a
     OpenDockTrading y a ToolsaWeb; F9-8 (ToolsaWeb) queda descartada (ver
     «Adenda TASK-171» al final). El texto original se conserva.
   - *Nota de TASK-201b (2026-12-16):* la nota anterior alcanza a la
     cabecera de este punto, a la fila «RR-13 primero ToolsaWeb y
     OpenDockTrading» de «Requisitos y evidencia» y a la frase «Antes de
     migrar OpenDockTrading…»; lo demás que el ADR dice de OpenDockTrading
     y ToolsaWeb queda como evidencia de la PoC y lo revisa la adenda de
     TASK-171.

## Divergencias

### Nota de nombres para F1-1..F1-11

Los ADR aceptados no se modifican. Donde dicen `taskctl` refiriéndose a la
2.0 se lee **`tc2`**; donde dicen `taskcode/tareas`, **`taskcodetwo/tareas`**
(la rama de F1-1 se renombra por coherencia con el plugin); donde dicen
`.git/taskcode` para la 2.0, **`.git/taskcodetwo`**. Cuando hablan de la
0.16 (el `taskctl` de hoy), el nombre no cambia. Líneas afectadas, medidas
por el guion (G):

| ADR | Líneas con `taskctl` | con `taskcode/tareas` | con `.git/taskcode` |
|---|---|---|---|
| F1-1 | 1 | 16 | 0 |
| F1-2 | 0 | 9 | 2 |
| F1-3 | 3 | 8 | 0 |
| F1-4 | 28 | 7 | 0 |
| F1-5 | 1 | 13 | 0 |
| F1-6 | 2 | 9 | 0 |
| F1-7 | 4 | 1 | 0 |
| F1-8 | 5 | 4 | 0 |
| F1-9 | 0 | 1 | 0 |
| F1-10 | 9 | 1 | 0 |
| F1-11 | 35 | 9 | 0 |

(Son las filas «F1-N: lineas con…» de la tabla `cifras`.) En F1-2, las dos
líneas de `.git/taskcode` hablan de la 2.0 y se leen `.git/taskcodetwo`.
Las órdenes que esos ADR nombran para la 2.0 (`taskctl actualizar`,
`taskctl doctor`, `taskctl tareas --json`, `taskctl confiar`,
`taskctl derivados`…) son `tc2 actualizar`, `tc2 doctor`, etc.

#### Adenda de TASK-116 (2026-11-16): todos los nombres de la huella

La nota anterior solo cubría la rama y `.git/taskcode`. Al implementar
F2-2..F2-13 quedaron en el código otros nombres que chocan con la 0.16 o no
se reconocen como de la 2.0; TASK-116 los alinea con D1a. Son la **única
lectura válida** de F1-1, F1-2, F1-3, F1-4, F1-5, F1-6, F1-7, F1-8, F1-9,
F1-10, F1-11 y F1-16 donde nombran estas piezas (cada uno lo dice en su
cabecera), y salen todos de un único módulo, `crates/tc2/src/huella.rs`:

| Pieza | Nombre en esos ADR y en el código anterior | Nombre de la 2.0 |
|---|---|---|
| Rama de estado | `taskcode/tareas` | **`taskcodetwo/tareas`** |
| Cerrojo local del clon | `.git/taskcode-estado.lock` | **`.git/taskcodetwo/estado.lock`** |
| Caché de identidad (F2-13) | `.git/tc2/identidad.yml` | **`.git/taskcodetwo/identidad.yml`** |
| Índices temporales de la transacción | `.git/taskcode-estado-tmp/` | **`.git/taskcodetwo/estado-tmp/`** |
| Refs de pendientes y rechazadas | `refs/taskcode/{pendientes,rechazadas}/` | **`refs/taskcodetwo/{pendientes,rechazadas}/`** |
| Worktrees de tarea | `.taskcode/worktrees/TASK-NNN` | **`.taskcodetwo/worktrees/TASK-NNN`** (sigue dentro del proyecto y excluida por `info/exclude`, F1-3 D2a) |
| Config del proyecto | `.taskcode/config.yml`, `personas.yml`, vocabulario | **sin cambio**: compartida con la 0.16 (D4a) |

Lo que deja la 0.16.1 en un repo (medido en su código y en OpenDockTrading
y ToolsaWeb el 2026-11-16): `.git/taskcode/` (`puertas.log`, `gitflow/`,
`cadena.lock`, `progreso.json`, `progreso-contador`,
`freno-ultimo-verde.json`), `.taskcode/config.yml`,
`.taskcode/doctor-deploy.yml` y `tareas/` en las ramas de código. No usa
`refs/taskcode/`, `.taskcode/worktrees` ni nada con `taskcodetwo`, así que
los nombres nuevos no comparten nada con ella. La 2.0 no estaba desplegada
en ningún repo real (ni rama `taskcode*`, ni `refs/taskcode`, ni
`.git/tc2`, ni `.git/taskcode-estado.lock`): el cambio no necesita migración.
`tests/convivencia_016.rs` comprueba que `alta` y `crear_rama_y_worktree`
dejan intacta la huella de la 0.16.

### Divergencia con el plan

1. **Recuento de OpenDockTrading**: el plan decía 33 planificadas, 61
   terminadas y 2 archivadas; en `develop` `8141a08` son **50 / 44 / 2**
   (96 igual) y ninguna en diseño, en curso ni en revisión.
2. **Historia**: el plan pedía «para cada tarea, `git log --follow` en la
   rama de estado con al menos tantos commits como su ruta en `develop`».
   La primera medida falló en TASK-019 y TASK-020 (3 frente a 11); la causa
   está en `develop`: allí `--follow` da 1 de 11, porque la 0.16 movió y
   reescribió el fichero en el mismo commit. El criterio queda en dos
   medidas: commits por ruta (96/96) y `--follow` igual o mayor que el de
   `develop` (96/96). El aplanado va en un commit de **solo renombres** y el
   formato 2 en otro (el plan decía un commit).
3. **Huecos bloqueantes**: el plan dejaba un parche sin capacidad «como
   hueco». La PoC mide que en OpenDockTrading ese hueco deja a su lector en
   0 de 94 tareas; se decide que un hueco que lee la forma de carpetas
   **bloquea** `actualizar` (código 5). La PoC fuerza la migración para
   medir el resto.
4. **Retirada sola o con sustitución**: el plan no lo distinguía; las 76
   líneas que otros ficheros cargan o llaman no se pueden quitar sin código
   nuevo del proyecto.
5. **`.gitkeep`**: las carpetas de estado de la 0.16 llevan un `.gitkeep`;
   el aplanado los borra (el plan no lo nombraba).
6. **D2**: el plan sugería como fallo cerrado «que su parser plano aborte
   con bloques anidados». Los bloques anidados **no** lo hacen abortar (cada
   línea tiene `:`; solo avisa de claves desconocidas): aborta una línea sin
   `:` (`---` o una lista en bloque) o un valor inválido de una clave suya.
   Se elige `---`.
7. **Nombres y comillas**: el paquete npm `tc2` está ocupado; el paquete
   es `taskcodetwo` y el binario `tc2`. La config de la migración pone entre
   comillas dobles los valores de las claves que la 0.16 también lee
   (`modo_flujo`): con simples, la 0.16 conserva las comillas dentro del
   valor y aborta (variante D). Las órdenes de los bloques nuevos siguen
   entre simples (F1-11); ver la fila de la config en el punto 2.
8. **El commit fijo** es `8141a08`, no el `f8a9b5f` de F1-11: los scripts
   del desglose no cambian entre los dos.
9. **ToolsaWeb tiene 404 tareas**, no las 403 del criterio de F9-2 en el
   plan: 404 en la PoC A de F1-9 y 404 en `develop` en el recuento de la
   revisión 1 de esta tarea (234 planificadas, 161 terminadas, 9
   archivadas). Se propone corregir el criterio de F9-2 a 404 junto con las
   dependencias de D3; este ADR no cambia el plan.
10. **El tiempo del `subtree split`** sale de la tabla comprobada
    (revisión 1): varía entre ejecuciones y la puerta fallaba con datos
    honestos al cruzar un tramo.

## Requisitos y evidencia

| Requisito | Decisión | Evidencia |
|---|---|---|
| RR-13 simulación | `--simular` = `planificar` (punto 1) | PoC M: mismo hash en dos llamadas, 0 ficheros cambiados |
| RR-13 idempotente | plan vacío con `formato: 2`; reanudar desde el estado real | PoC M: segunda pasada sin pasos ni cambios; PoC M2: rama a medias reutilizada |
| RR-13 reversible | transacción local y vuelta atrás automática; `--deshacer` por PR | PoC M2: HEAD previo, 0 refs, 1 worktree, status limpio, remoto sin cambios; `--deshacer` no verificado; *nota de TASK-201b:* `--deshacer` ejecutado sobre una copia de Topoplanet (punto 4) |
| RR-13 primero ToolsaWeb y OpenDockTrading | OpenDockTrading primero; ToolsaWeb tras el relevo (D3a) | PoC M sobre OpenDockTrading; ToolsaWeb no medido (F9-2) |
| RR-14 se construye con la 0.16 | este repo no se migra hasta F4-5 | «Consecuencias» |
| RR-16 desinstalación limpia y `git` como única dependencia | orden de F9-10 tras el criterio; `git subtree` y no `filter-repo`; nombres distintos que sobreviven a la 0.16 | PoC N; PoC C (`.git/taskcode` y `.git/taskcodetwo` sin ficheros comunes) |
| F1-1 rama huérfana con carpeta fija | `subtree split` y aplanado | PoC M: `merge-base` vacío; 96 carpetas `TASK-NNN` |
| F1-9 tabla de campos | punto 2 | PoC M: 96 de 96 con formato 2 y YAML estándar; 192 claves retiradas |
| RF-07 / RF-71 archivadas | `descartada` con `motivo` | PoC M: 2 de 2 con motivo de `## Descartada` |
| F1-11 parches con fichero y líneas | punto 8 e informe A | PoC A: 91 / 973 con la 2.0.0 prevista, recalculados en `8141a08` |
| D2 convivencia | punto 6 | PoC C: variantes B, C y D cerradas; control A abierto |

## Consecuencias

- **F9-1** implementa `planificar` y `--simular` con este informe; **F9-2**
  `actualizar` con la transacción, el criterio y la vuelta atrás, y mide el
  `subtree split` de ToolsaWeb (404 tareas).
- **F2-3** crea y monta la rama de estado con el nombre `taskcodetwo/tareas`;
  **F2-5** reutiliza la conversión a formato 2; **F2-7** exige `---` y
  `formato: 2` en la config; **F3-8** (`doctor`) detecta las dos versiones,
  la estructura mixta y la config sin `---`.
- **F9-10** desinstala la 0.16 solo con el criterio en verde y el PR dentro;
  **F2-14** desinstala la 2.0 con los nombres de este ADR.
- **F1-14** usa `taskcodetwo` como paquete en npm, winget y Homebrew, con el
  binario `tc2`.
- **OpenDockTrading**, antes de F9-7: sus `lector-tareas.py`,
  `comprobar-modulos.py` y `comprobar-fallos.py` tienen que leer la carpeta
  fija o `tc2 tareas --json`; su lector no quita las comillas de las listas
  del formato 2 (PoC M: no reconoce las 2 descartadas).
- **Este repo** sigue en la 0.16 hasta el relevo (RR-14, F4-5).

## Fuera de alcance

- Migraciones entre versiones de la 2.x: F9-3.
- Empaquetado, firma y canales de distribución: F1-14.
- Desinstalación de la 2.0: F2-14; de la 0.16: F9-10 (aquí solo el orden).
- Medida en ToolsaWeb (404 tareas, tiempo del `subtree split`): F9-2.
- Las preguntas del hito de decisiones al migrar: TASK-094.

## Preguntas abiertas

Este ADR se planificó con un solo rol (arquitectura). Lo que no cubrió:

- **Riesgos**: corte a medias entre el push de la rama de estado y el de
  `actualizar/formato-2`; clon que no trae la rama de estado; rutas largas
  en Windows; tareas de la 0.16 mal formadas; firmas de commits tras el
  `subtree split`. Y uno que sale de la PoC: mientras el PR de
  `actualizar/formato-2` no entra, cambiar a la `develop` vieja con el
  worktree montado en `tareas/` puede pisar ficheros ignorados.
- **Dominio**: si `motivo: null` con «a pedir» basta para archivadas sin
  `## Descartada`, y si «hito» es lo mismo que `sprint` (F1-9).
- **Rendimiento**: el `subtree split` se recorre los 1350 commits de
  OpenDockTrading; ToolsaWeb es mayor. Si no cabe, la alternativa es un
  split propio con `git fast-export`, a decidir en F9-2 con la medida.
  *Nota de TASK-201b:* en Topoplanet (906 commits en `develop`, 1193
  tareas) el split tarda 599,2 s, pero domina el criterio: 1455,5 s, 2,4
  veces el split, por sus 2389 procesos `git` (2N+3); `--plan` entero,
  2095,6 s (punto 4).

## No verificado

- **La retirada de parches no se ejecuta en la PoC**: no se editan
  `verificar.bat` ni los lectores de OpenDockTrading; solo se calcula su
  alcance (`fichero:líneas` y el 91 / 973). Los únicos ficheros de código que
  cambia la migración de la PoC son `.gitignore` y `.taskcode/config.yml`.

- **El choque de `tc` con iproute2** en una distro Linux de uso normal: la
  única distro de WSL de esta máquina (`docker-desktop`) no trae iproute2.
- **`tc2 actualizar --deshacer`** después del push (revert por PR y rama
  congelada): no se ha ejecutado (*nota de TASK-201b:* ejecutado sobre
  una copia de Topoplanet con un bare local, sin GitHub; ver punto 4).
- **Que `verificar.bat` de OpenDockTrading funcione** tras quitar sus 15
  líneas de parche: la PoC no ejecuta la verificación del proyecto.
- **GitHub**: el push va a un repo vacío local; ni PR ni rulesets reales.
- **macOS y Linux**: todo se ejecutó en Windows.
- **Las consultas de nombres** dependen del registro de npm, de la API de
  Homebrew y del índice de winget el 2026-11-14; pueden cambiar.
- **`taskctl doctor`** de este repo no se ejecutó en la implementación (la
  tarea pidió no lanzar `taskctl` aquí); queda para el cierre.

## Adenda TASK-171 (2026-12-01)

Revisa la decisión 9 (D3a, orden de pilotos): por decisión de Carlos del 2026-11-28 el piloto único de la 2.0 es Topoplanet (F9-7), que sustituye a OpenDockTrading y a ToolsaWeb; F9-8 (ToolsaWeb) queda descartada sin fusionar nada en F9-7. Se mantiene que el relevo de TaskCodeTwo (F4-5) depende de F9-7. Lo demás del ADR no cambia.

## Adenda TASK-069a (2026-12-16): RR-13 sobre Topoplanet real en GitHub

`tc2 actualizar` se ejecuto sobre el Topoplanet real (charliebk/topoplanet, privado, cuenta gratuita), con `tc2` 0.1.0-rc.1:

- Preparacion con la 0.16 en Topoplanet: TASK-1175a-c y TASK-1176 (panel, `comprobar fichas` y CI leen las dos formas y montan `taskcodetwo/tareas`), TASK-1177a-b (`comprobar puerta --perfil`; config de formato 2 en `.taskcode/config-2.yml`) y TASK-1178 (los tests de muestra no dependen de la config viva: el `--simular` destapo que el PR de migracion habria salido en rojo).
- `--simular --config .taskcode/config-2.yml --inventario <fuera del repo>` como guardian: `huecos-bloqueantes=0 precondiciones=0`; `--simular --config` repetido dos veces con el mismo `plan=`.
- `--plan 3298123e...7572 --config .taskcode/config-2.yml` (25 min): `actualizar esperando motivo=pr ... tareas=1200/1200 formato2=1200/1200 diferencias=0 roadmap=iguales merge-base=ninguna historia=1200/1200 follow=1200/1200`; publico `taskcodetwo/tareas` (19050dc) y `actualizar/formato-2` (321692d) sin force.
- PR #1 mergeado por Carlos con merge commit (80a9f67, segundo padre 321692d: lo que busca `--deshacer`), con CI verde en ubuntu y windows y la rama de estado montada (`Fichas: 1200 ... 0 fallo(s)`). PR #2 borro `config-2.yml` (feff595), CI verde.
- Despues: 1200 TASK-* en `origin/taskcodetwo/tareas` = 1200 carpetas 0.16 del primer padre (mismos nombres); el panel cuenta lo mismo (69 terminadas, 1131 pendientes, tokens y horas iguales); stash de Carlos intacto; `doctor`: `entorno config ok` (formato 2), con un fallo de la maquina, no del repo (plugin `taskcodetwo` sin instalar, `tc2 doctor --recursos`). Con el worktree de estado completo (ver A) el panel muestra tambien los mismos hitos (M0 a H21) y la misma siguiente lista (TASK-022, 1121 listas).

Lo que queda abierto:

- **Puertas (D2a)**: en un repo privado con cuenta gratuita GitHub no deja rulesets (`403 Upgrade to GitHub Pro or make this repository public`) ni, segun su documentacion, entornos con secretos; `init --aplicar-puertas` se negaria (`motivo=plan`) y `doctor` queda en `aviso motivo=plan`. Carlos decidio aceptarlo (sin gasto, repo privado): en Topoplanet no hay puertas impuestas ni revision IA en CI. Las puertas reales siguen probadas solo en el repo E2E publico.
- **Hallazgos**: (A) cambiar a un `develop` anterior a la migracion con el worktree `tareas/` montado pisa sus ficheros (borro `ROADMAP.md`, recuperado identico; mientras falto, el panel perdio los hitos y la lista de siguientes); (B) el panel propio de Topoplanet pone el coste a 0 con el formato 2 (lee `modelo_sugerido`, que pasa a `roles.implementacion.modelo`); (C, D) `doctor` avisa de `exclude`, `gitignore` y `versionar` aunque estan. Quedan para revisar en la parada tras TASK-069.
- `--deshacer` sobre GitHub real no se ha ejecutado (no hizo falta).

## Adenda TASK-211 (2026-12-17): inventario sin pérdida de la 0.16/0.2x

Decisión de Carlos del 2026-12-17: sustituir TaskCode 0.16/0.2x por la 2.0
**sin perder ningún dato**; lo que la 2.0 traduce se traduce y lo que no usa
queda legible en un **legado**. Esta adenda revisa la decisión 2 en ese punto:
antes de TASK-212a, `tc2 actualizar` retiraba `revision_codex` y `ultimo_commit_revisado`
(`migrar.rs:64`, `Tarea::desde_v1` en `tarea/modelo.rs:685`) y 28 claves de la
config (`formato2::Destino::Retirar`, `migrar/formato2.rs:41` y `:197`,
acción `retirar` en `migrar.rs:412`), no copia los comentarios de la config
(`plana_016`, `formato2.rs:67`) ni trata `docs/BOARD.md`, `docs/INDEX.md` ni
`.git/taskcode/`. Esas pérdidas siguen hasta que se cierren TASK-212
(actualizar) y TASK-093 (desinstalar); todo el código cabe en esas dos, sin
altas nuevas (Carlos).

Tipos de destino:

- **traducido**: la 2.0 tiene el mismo dato, en la misma clave o en otra;
- **legado**: la 2.0 no lo usa y se guarda legible y byte a byte: en el
  frontmatter, bajo un mapa `legado:` de la tarea; un fichero, bajo
  `legado/` en la raíz de la rama de estado `taskcodetwo/tareas` con su ruta
  de origen. Hoy un `legado:` ya se lee y se conserva crudo como clave
  desconocida (`tarea/yaml.rs:98-140`, `modelo.rs:1141`; `doctor` avisa); que
  deje de avisar y entre en el informe es de TASK-212 (leído del código, no
  ejecutado);
- **regenerado**: no lleva dato propio y la 2.0 pone el suyo;
- **del-proyecto**: no es de TaskCode o la persona decidió que se queda donde
  está; ni la migración ni la desinstalación lo tocan.

### Tabla de inventario

La segunda columna es el patrón que usa el contraste: rutas relativas a la
raíz del repo (`*` sin `/`, `**` con `/`, `{a,b}` alternativas), `fm:` clave
de primer nivel del frontmatter de `tarea.md` y `cfg:` clave de la config
plana `.taskcode/config.yml`. «R» en el destino: hoy `Destino::Retirar`;
pasa a `legado/.taskcode/config.yml` (fila 34) y el plan dice `legado` en vez
de `retirar` (`migrar.rs:412`, avisos de `config/validar.rs:188` y
`config/mod.rs:468`). Hecho en TASK-212a: `Destino::Legado` de
`migrar/legado.rs`; la copia del fichero en la rama de estado es de
TASK-212b. La tabla `campos-tarea` de F1-9 sigue mandando en la
forma del formato 2; aquí solo se dice a dónde va cada dato.

| # | Ruta o clave | Origen | Dueño | Destino 2.0 | Tipo | Cómo se comprueba | Seguimiento |
|---|---|---|---|---|---|---|---|
| 1 | `tareas/*/TASK-*/tarea.md` | fichero de la tarea, versionado | TaskCode | `TASK-NNN/tarea.md` en `taskcodetwo/tareas`, formato 2 (`formato2::tarea`) | traducido | `actualizar ... formato2=N/N diferencias=0`; campo a campo, filas `fm:` | TASK-212 (`--informe`) |
| 2 | `tarea.md#cuerpo` | texto tras el frontmatter: `## Objetivo`, `## Criterios de aceptacion`, `## Transiciones`, `## Coste`, `## Duracion`, `## Autorrevision`, `## Resultado`, `## Descartada` y cualquier otra sección | TaskCode y persona | el mismo cuerpo, byte a byte (`formato2.rs:46-51`) | traducido | hash del cuerpo antes y después, por tarea | TASK-212 |
| 3 | `tareas/*/TASK-*/planificacion/**` | plan-final, peticiones y salidas del brainstorm | TaskCode | `TASK-NNN/planificacion/**`, byte a byte y con su modo (`historia.rs:109-138`) | traducido | `diferencias=0` (hash por fichero) | — |
| 4 | `tareas/*/TASK-*/revision/**` | peticiones, informes, `menores-pendientes.md`, anexos | TaskCode | `TASK-NNN/revision/**`, byte a byte | traducido | `diferencias=0` | — |
| 5 | `tareas/*/TASK-*/{evidencia,evidencias,medicion,poc,seguimiento}/**` | adjuntos de la tarea (`.md`, `.png`, `.sh`, `.py`, `.json`, `.log`, `Cargo.toml`...) | persona | la misma ruta bajo `TASK-NNN/`, byte a byte | traducido | `diferencias=0` | — |
| 6 | `tareas/*/TASK-*/evidencia-efecto.md` | fichero suelto en la carpeta de una tarea | persona | `TASK-NNN/evidencia-efecto.md` | traducido | `diferencias=0` | — |
| 7 | `tareas/05-archivadas/TASK-*/**` | tareas archivadas (0 en las dos muestras) | TaskCode | `TASK-NNN/` con `estado: descartada` y `motivo` del primer párrafo de `## Descartada` (`migrar.rs:57`, `:173`); sin esa sección, la migración se para | traducido | precondición del plan y `formato2=N/N` | — |
| 8 | `tareas/*/.gitkeep` | marcadores de las carpetas de estado, 0 bytes | TaskCode | nada que guardar; la carpeta de estado pasa a `estado:` de cada tarea (`historia.rs:124`) | traducido | tamaño 0; `estado:` = carpeta en 1200/1200 de Topoplanet | — |
| 9 | `tareas/ROADMAP.md` | generado por taskctl, con zona manual | TaskCode y persona | `ROADMAP.md` en la raíz de `taskcodetwo/tareas`, byte a byte | traducido | `roadmap=iguales` (`migrar/criterio.rs`) | — |
| 10 | `git log -- tareas` | historia Git de cada carpeta de tarea | Git | historia de la rama de estado (split con `--follow`) | traducido | `historia=N/N follow=N/N` | — |
| 11 | `fm:id` | frontmatter | TaskCode | `id` | traducido | igual antes y después | TASK-212 |
| 12 | `fm:titulo` | frontmatter | persona | `titulo` | traducido | igual | TASK-212 |
| 13 | `fm:tipo` | frontmatter | persona | `tipo` | traducido | igual | TASK-212 |
| 14 | `fm:sprint` | frontmatter | persona | `sprint` | traducido | igual | TASK-212 |
| 15 | `fm:etiquetas` | frontmatter | persona | `etiquetas` | traducido | igual | TASK-212 |
| 16 | `fm:complejidad` | frontmatter | persona | `complejidad` | traducido | igual | TASK-212 |
| 17 | `fm:modelo_sugerido` | frontmatter | TaskCode | `roles.implementacion.modelo` (`modelo.rs:702`) | traducido | mismo valor en la nueva ruta | TASK-212 |
| 18 | `fm:estado` | frontmatter (duplica la carpeta) | TaskCode | `estado` de la carpeta (`migrar.rs:51-58`); si no casara con la carpeta, el del frontmatter va a `legado.estado` | traducido | `estado:` = carpeta: 1200/1200 en Topoplanet | TASK-212 |
| 19 | `fm:plan_aprobado` | frontmatter | TaskCode | `plan_aprobado` | traducido | igual | TASK-212 |
| 20 | `fm:rama` | frontmatter | TaskCode | `rama` | traducido | igual | TASK-212 |
| 21 | `fm:asignado_a` | frontmatter | persona | `asignado_a` | traducido | igual | TASK-212 |
| 22 | `fm:agente_revisor` | frontmatter | TaskCode | `roles.revision.agente` (`modelo.rs:708`) | traducido | mismo valor en la nueva ruta | TASK-212 |
| 23 | `fm:skills_recomendados` | frontmatter | TaskCode | `roles.implementacion.skills` | traducido | mismo valor en la nueva ruta | TASK-212 |
| 24 | `fm:regla_seleccion_skill` | frontmatter | TaskCode | `roles.implementacion.regla` | traducido | mismo valor en la nueva ruta | TASK-212 |
| 25 | `fm:ultimo_commit_revisado` | frontmatter | TaskCode | se retiraba hasta TASK-212a (`RETIRADAS`, ya borrada); pasa a `legado.ultimo_commit_revisado` (`migrar/legado.rs::de_v1`) | legado | `--informe` campo a campo; hoy `null` en 1200/1200 de Topoplanet y 250/250 de TaskCodeTwo | TASK-212 |
| 26 | `fm:revision_codex` | frontmatter | TaskCode | se retiraba hasta TASK-212a (`RETIRADAS`, ya borrada); pasa a `legado.revision_codex` (`migrar/legado.rs::de_v1`) | legado | `--informe`; hoy `false` en 1200/1200 y 250/250 | TASK-212 |
| 27 | `fm:tokens_diseno` | frontmatter | TaskCode | `tokens_diseno` | traducido | igual | TASK-212 |
| 28 | `fm:tokens_implementacion` | frontmatter | TaskCode | `tokens_implementacion` | traducido | igual | TASK-212 |
| 29 | `fm:tokens_revision` | frontmatter | TaskCode | `tokens_revision` | traducido | igual | TASK-212 |
| 30 | `fm:creado` | frontmatter | TaskCode | `creado` | traducido | igual | TASK-212 |
| 31 | `fm:actualizado` | frontmatter | TaskCode | `actualizado` | traducido | igual | TASK-212 |
| 32 | `fm:dependencias` | frontmatter | persona | `dependencias` | traducido | igual | TASK-212 |
| 33 | `fm:<otra>` | cualquier otra clave de primer nivel (`zonas`, `hito`, las de versiones fuera de la muestra) | persona o TaskCode | se conservaba cruda como desconocida hasta TASK-212a; pasa a `legado` (`migrar/legado.rs::de_v1`) | legado | `claves_desconocidas()` vacío tras migrar; si no, `doctor` avisa | TASK-212 |
| 34 | `.taskcode/config.yml` | config plana de la 0.16, entera, con sus comentarios `#` (20 líneas de comentario en Topoplanet, que `plana_016` salta) | persona | valores: filas `cfg:`; texto entero: `legado/.taskcode/config.yml`, byte a byte | legado | hash en legado = `git show <previo>:.taskcode/config.yml` | TASK-212 |
| 35 | `.taskcode/config-2.yml` | config de formato 2 que el proyecto declara para `--config` (solo Topoplanet, TASK-1177b; borrada en feff595), 17 líneas de comentario | persona | valores en `.taskcode/config.yml` de formato 2; texto entero en `legado/.taskcode/config-2.yml` | traducido | hash `formato=` del plan; `git show <previo>:.taskcode/config-2.yml` | TASK-212 |
| 36 | `.taskcode/doctor-deploy.yml` | capa del proyecto de `taskctl doctor-deploy` (0.2x); no está en las muestras | persona | sin equivalente: `legado/.taskcode/doctor-deploy.yml`; en `develop` no se toca | legado | mismo hash en legado | TASK-212, TASK-093 |
| 37 | `cfg:comando_verificacion` | config plana | persona | `verificacion.comando` (`migrar/legado.rs`, `FILAS`) | traducido | acción `renombrar a=verificacion.comando` | — |
| 38 | `cfg:timeout_verificacion` | config plana | persona | `verificacion.perfiles.completa.timeout` | traducido | acción `renombrar` | — |
| 39 | `cfg:modo_flujo` | config plana | persona | `modo_flujo` (`Destino::Conservar`) | traducido | acción `conservar` | — |
| 40 | `cfg:tope_rondas` | config plana | persona | `tope_rondas` (`Destino::Conservar`) | traducido | acción `conservar` | — |
| 41 | `cfg:rama_base` | config plana | persona | R | legado | `--informe`: clave en legado | TASK-212 |
| 42 | `cfg:agente_revisor_por_defecto` | config plana | persona | R | legado | `--informe` | TASK-212 |
| 43 | `cfg:limite_wip` | config plana | persona | R | legado | `--informe` | TASK-212 |
| 44 | `cfg:comando_sincronizacion` | config plana | persona | R | legado | `--informe` | TASK-212 |
| 45 | `cfg:rutas_sincronizacion` | config plana | persona | R | legado | `--informe` | TASK-212 |
| 46 | `cfg:timeout_sincronizacion` | config plana | persona | R | legado | `--informe` | TASK-212 |
| 47 | `cfg:fases_sincronizacion` | config plana | persona | R | legado | `--informe` | TASK-212 |
| 48 | `cfg:excluir_de_revision` | config plana | persona | R | legado | `--informe` | TASK-212 |
| 49 | `cfg:contexto_revision` | config plana | persona | R | legado | `--informe` | TASK-212 |
| 50 | `cfg:cierre_por_defecto` | config plana | persona | R | legado | `--informe` | TASK-212 |
| 51 | `cfg:plataforma_remota` | config plana | persona | R | legado | `--informe` | TASK-212 |
| 52 | `cfg:url_base_remoto` | config plana | persona | R | legado | `--informe` | TASK-212 |
| 53 | `cfg:comando_verificacion_selectiva` | config plana | persona | R; en Topoplanet la persona lo declaró a mano como la misma orden con `--perfil rapida` (`config-2.yml`) | legado | `--informe` | TASK-212 |
| 54 | `cfg:timeout_verificacion_selectiva` | config plana | persona | R; sin equivalente (la rápida de la 2.0 es un presupuesto que no bloquea) | legado | `--informe` | TASK-212 |
| 55 | `cfg:comando_heldout` | config plana | persona | R | legado | `--informe` | TASK-212 |
| 56 | `cfg:informe_cobertura` | config plana | persona | R | legado | `--informe` | TASK-212 |
| 57 | `cfg:umbral_cobertura` | config plana | persona | R | legado | `--informe` | TASK-212 |
| 58 | `cfg:rutas_documentacion` | config plana | persona | R | legado | `--informe` | TASK-212 |
| 59 | `cfg:comando_verificacion_documentacion` | config plana | persona | R | legado | `--informe` | TASK-212 |
| 60 | `cfg:rutas_verificacion_parcial` | config plana | persona | R | legado | `--informe` | TASK-212 |
| 61 | `cfg:documento_estado` | config plana | persona | R | legado | `--informe` | TASK-212 |
| 62 | `cfg:comando_verificacion_freno` | config plana | persona | R; en Topoplanet, a mano, `--perfil rapida` | legado | `--informe` | TASK-212 |
| 63 | `cfg:presupuesto_freno_s` | config plana | persona | R; en Topoplanet, a mano, `verificacion.perfiles.rapida.timeout` | legado | `--informe` | TASK-212 |
| 64 | `cfg:verificacion_por_lote` | config plana | persona | R | legado | `--informe` | TASK-212 |
| 65 | `cfg:comando_verificacion_pesada` | config plana | persona | R; en Topoplanet, a mano, `--perfil pesada` | legado | `--informe` | TASK-212 |
| 66 | `cfg:verificacion_pesada_en` | config plana | persona | R; sin equivalente en la 2.0 | legado | `--informe` | TASK-212 |
| 67 | `cfg:umbral_crecimiento_suite` | config plana | persona | R | legado | `--informe` | TASK-212 |
| 68 | `cfg:tareas_entre_podas` | config plana | persona | R | legado | `--informe` | TASK-212 |
| 69 | `docs/BOARD.md` | generado por `taskctl finish` («No editar a mano») | TaskCode | `legado/docs/BOARD.md` antes de que la 2.0 genere el suyo; en `develop` sigue igual | legado | hash en legado = `git show <previo>:docs/BOARD.md` | TASK-212, TASK-093 |
| 70 | `docs/INDEX.md` | generado por `taskctl finish` | TaskCode | `legado/docs/INDEX.md`; en `develop` sigue igual | legado | hash en legado | TASK-212, TASK-093 |
| 71 | `CHANGELOG.md` | raíz del proyecto; lo actualiza `taskctl finish` | proyecto (Carlos) | se queda donde está y no se toca; el de la 2.0 vive solo en la raíz de la rama de estado (`estado/mod.rs:63-65`) | del-proyecto | mismo hash en `develop` antes y después de migrar y de desinstalar | TASK-093 |
| 72 | `.git/taskcode/gitflow/gitflow-*.log` | local, sin versionar, distinto en cada clon | TaskCode | `legado/git-taskcode/gitflow/`, del clon donde se migra y antes de desinstalar | legado | mismo número de ficheros y mismos hashes | TASK-212 (copia), TASK-093 (se niega sin ella) |
| 73 | `.git/taskcode/puertas.log` | local | TaskCode | `legado/git-taskcode/puertas.log` | legado | mismo hash | TASK-212, TASK-093 |
| 74 | `.git/taskcode/freno-ultimo-verde.json` | local | TaskCode | `legado/git-taskcode/freno-ultimo-verde.json` | legado | mismo hash | TASK-212, TASK-093 |
| 75 | `.git/taskcode/progreso.json` | local | TaskCode | `legado/git-taskcode/progreso.json` | legado | mismo hash | TASK-212, TASK-093 |
| 76 | `.git/taskcode/progreso-contador` | local (0 bytes en Topoplanet) | TaskCode | `legado/git-taskcode/progreso-contador` | legado | mismo tamaño | TASK-212, TASK-093 |
| 77 | `.git/taskcode/cadena.lock` | cerrojo de `taskctl cadena` (0.2x), solo mientras corre | TaskCode | ninguno: si existe hay una cadena en marcha y la migración se para (precondición) | regenerado | ausente al migrar | TASK-212 |
| 78 | `logs/*` | `servidor.log`, `maqueta.log`, `panel.log` de Topoplanet (ignorados; «logs del arnés» en su `.gitignore`) | proyecto | se quedan | del-proyecto | `.gitignore` los atribuye a `start-all` | TASK-093 (no los borra) |
| 79 | `.claude/**` | settings de Claude Code del proyecto | proyecto | se queda; no existe versionado en `80a9f67^1` ni en TaskCodeTwo | del-proyecto | `git ls-tree` vacío | TASK-093 |
| 80 | `<plugin>/hooks/hooks.json` | hooks `Stop`, `SubagentStop`, `PreToolUse` del plugin 0.2x (en la caché del plugin, no en el proyecto) | TaskCode (máquina) | sin dato propio: lo que escriben ya tiene fila (`## Coste` en el cuerpo, `.git/taskcode/`); la 2.0 trae los suyos | regenerado | ningún hook de `settings.json` de usuario ni de proyecto nombra `taskctl` (comprobado) | TASK-093 |
| 81 | `~/.claude/settings.json#statusLine` | la instala `taskctl doctor` con su flag, con copia de `settings.json` | TaskCode (máquina) | no se toca; la 2.0 propone la suya en `.claude/settings.local.json` del proyecto para pegarla a mano (`init/inventario.rs:428`, `motivo=pegar-a-mano`) y su desinstalacion solo quita la propia (`desinstalar/maquina.rs:490-497`) | regenerado | `statusLine.command` antes y después | TASK-093 |
| 82 | `feature/task-*` | ramas de tarea, merges `--no-ff` y tags del Git-Flow de la 0.16 | proyecto | se quedan en el repo | del-proyecto | `git for-each-ref` igual antes y después | — |
| 83 | `docs/METRICAS.md` | lo escribe el plugin 0.2x (`metricas.ts:129` de la 0.23); no está en las muestras | TaskCode | `legado/docs/METRICAS.md`; en `develop` sigue igual | legado | hash en legado | TASK-212b, TASK-093 |
| 84 | `docs/registro-puertas.md` | lo escribe el plugin 0.2x (`fs/registro-puertas.ts:23`, llamado desde `finish-verificacion.ts`, de la 0.23); no está en las muestras | TaskCode | `legado/docs/registro-puertas.md`; en `develop` sigue igual | legado | hash en legado | TASK-212b, TASK-093 |
| 85 | `docs/doctor-deploy/**` | lo escribe `taskctl doctor-deploy` (0.2x; `doctor-deploy.ts:13`, `:228` de la 0.23); no está en las muestras | TaskCode | `legado/docs/doctor-deploy/**`; en `develop` sigue igual | legado | hash en legado, por fichero | TASK-212b, TASK-093 |

Recuento: 85 filas, ninguna sin destino; 35 traducido, 43 legado, 3
regenerado, 4 del-proyecto. Las filas 83-85 (MEN-2 de la revisión de
TASK-211) las añadió TASK-212a por decisión de Carlos del 2026-12-17. La
tabla es la de `crates/tc2/src/migrar/legado.rs`, el catálogo único de
destinos: su test `es_la_tabla_del_adr` compara número, patrón y tipo de
cada fila con esta tabla.

### Regla por defecto: lo que no está en la tabla

La muestra son Topoplanet y TaskCodeTwo; no cubre las 0.17-0.20 ni
OpenDockTrading ni ToolsaWeb. Lo que la migración encuentre y no case con
ninguna fila (fichero bajo `tareas/`, `.taskcode/` o `.git/taskcode/`, clave
de frontmatter o de config) **va al legado con su ruta o clave de origen y el
plan lo avisa** (`legado motivo=no-inventariado`); nunca se retira en
silencio. Un fichero bajo la carpeta de una tarea viaja con ella aunque no
tenga fila (`aplanar` mueve la carpeta entera). La desinstalación (TASK-093)
no borra nada que no esté traducido, en legado o marcado del-proyecto. Lo
implementa TASK-212 (lo que hoy es `Destino::Conservar` para una clave
desconocida de la config hace fallar `config::leer`: para, pero no guarda).

### Legado de ficheros en `tc2 actualizar` (TASK-212b)

Decisiones de Carlos del 2026-12-17, que amplían esta adenda:

- **Una acción por fichero**: el plan dice `clase=legado decision=legado
  a=<destino>` por cada fichero que va al legado (`legado::al_legado`): lo
  versionado con `blob=<objeto de la base>`, que se copia sin leerlo; lo de
  `.git/taskcode/` con `hash=<sha256> bytes=<n>` de los bytes leídos una vez
  desde la carpeta común (`git rev-parse --git-common-dir`), que son los que
  se copian. Sin `.git/taskcode/`, una línea `decision=ausente`.
- **`.git/taskcode/**` entra en el hash del plan**: si cambia entre
  `--simular` y `--plan` (o la reanudación), `rechazada motivo=plan-distinto`
  y se vuelve a simular (fallo cerrado).
- **Fila 35**: `.taskcode/config-2.yml` sigue `traducido` y además se copia
  entera a `legado/.taskcode/config-2.yml` (`TAMBIEN_EN_LEGADO`).
- **Bloquean antes de escribir nada** (precondición con la ruta y el
  motivo): un fichero que va al legado con un patrón de token (`ghp_` o
  `glpat-` seguidos de 20 caracteres o más, o una URL `http(s)://` con
  usuario; `motivo=token`, sin mostrar el valor, porque el push de la rama de
  estado no tiene vuelta atrás) y un destino que la rama de estado no
  admite (`motivo=ruta-invalida`: `,`, `:`, nombres reservados, nombre que
  no es UTF-8...).
- `legado/**` va en el commit de formato 2 de `taskcodetwo/tareas`, junto a
  los `tarea.md`; si `tareas/legado/` ya existía, `rechazada
  motivo=destino-repetido`. Lo que va al legado no sale como «sin
  clasificar» en el bloque de adopción.

### Recuperación de lo que ya descartó la migración de Topoplanet (TASK-069a)

Base: **`80a9f67^1` = `267673e`**, primer padre del merge del PR #1
(`git -C <topoplanet> log --first-parent --oneline -3 80a9f67` da `80a9f67`,
`267673e`, `231e0c2`; ejecutado el 2026-12-17). `80a9f67^2` (`321692d`) es la
rama `actualizar/formato-2`, ya sin `tareas/`: no sirve. Prohibido
re-ejecutar `tc2 actualizar`: con `formato: 2` el plan sale vacío.

1. Antes de escribir, guardar la ref de `taskcodetwo/tareas`
   (`git rev-parse origin/taskcodetwo/tareas`, hoy `19050dc`); ensayo en un
   clon bajo `%LOCALAPPDATA%\pruebas-claude\topoplanet\task-212` y después el
   real (decisión de Carlos).
2. **Tarea a tarea, por `id`**: para cada `TASK-NNN` de
   `git ls-tree -r --name-only 80a9f67^1 -- tareas` que siga en
   `taskcodetwo/tareas`, leer su frontmatter en `80a9f67^1` y, de las claves
   de tipo legado (filas 25, 26 y 33), **añadir bajo `legado:` solo las que
   falten**, con su valor tal cual. No se reemplaza el fichero ni se toca otra
   clave ni el cuerpo: el trabajo posterior a la 069a (H9) se queda. Una
   tarea creada después de la migración no se toca; una que estaba en
   `80a9f67^1` y ya no está se lista, no se recrea.
3. **Ficheros**: `git show 80a9f67^1:<ruta>` a `legado/<ruta>` para
   `.taskcode/config.yml`, `.taskcode/config-2.yml`, `docs/BOARD.md` y
   `docs/INDEX.md` (filas 34, 35, 69 y 70).
4. **`.git/taskcode/` no está en ningún commit**: `git show` no lo devuelve.
   El del clon de Carlos sigue en disco (12 ficheros, lista abajo) y se copia
   a `legado/git-taskcode/` antes de cualquier desinstalación; el de otros
   clones se pierde salvo que se migre también desde ellos. Es el punto sin
   retorno: borrar, limpiar o reclonar antes de copiarlo lo pierde.
5. Un commit en `taskcodetwo/tareas`, sin `--force`.

Ensayo de solo lectura del paso 2 (2026-12-17, sin escribir en Topoplanet;
`git status` siguió limpio), con `git grep -E '^(revision_codex|ultimo_commit_revisado):' 80a9f67^1 -- 'tareas/*/tarea.md'`
contra `git ls-tree --name-only origin/taskcodetwo/tareas` y
`git grep -E '^(revision_codex|ultimo_commit_revisado|legado):' origin/taskcodetwo/tareas -- '*/tarea.md'`:

```text
recuperar pre=80a9f67^1 tareas-en-pre=1200 tareas-a-completar=1200 claves-a-anadir=2400 solo-en-pre=0 vivas-en-estado=1200
  revision_codex: false x1200
  ultimo_commit_revisado: null x1200
ensayo TASK-001 lineas-anadidas=3 lineas-quitadas-o-cambiadas=0
```

Mutación: con `80a9f67^2` sale `tareas-en-pre=0 ... claves-a-anadir=0`: la
base equivocada no recupera nada y se ve. En Topoplanet la migración perdió
claves con su valor por defecto en las 1200 tareas, no información distinta
por tarea; se recuperan igual, por fidelidad.

### Contraste (criterio 2)

Comandos, en PowerShell, con `$T` el clon de Topoplanet, `$R` el de
TaskCodeTwo y `$Adr` este fichero. Lee los patrones de la tabla y comprueba
que todo fichero y toda clave encontrados casan con alguna fila:

```powershell
$pre = '80a9f67^1'
$lin = Get-Content $Adr -Encoding UTF8
$i0 = [array]::IndexOf($lin, '### Tabla de inventario')
$pat = @()
for ($i = $i0 + 1; $i -lt $lin.Count -and $lin[$i] -notmatch '^#{2,3} '; $i++) {
  $c = $lin[$i] -split '\|'
  if ($c.Count -gt 3 -and $c[2] -match '`([^`]+)`') {
    $g = [regex]::Escape($Matches[1]) -replace '\\\*\\\*', '.*' -replace '\\\*', '[^/]*'
    $g = $g -replace '\\\{', '(' -replace '}', ')' -replace ',', '|'
    $pat += "^$g$"
  }
}
$f = @()
$f += git -C $T ls-tree -r --name-only $pre -- tareas .taskcode docs/BOARD.md docs/INDEX.md CHANGELOG.md .claude
$f += git -C $R ls-files tareas .taskcode docs/BOARD.md docs/INDEX.md CHANGELOG.md .claude
foreach ($raiz in $T, $R) {
  $f += Get-ChildItem -Recurse -File "$raiz\.git\taskcode" | ForEach-Object { '.git/taskcode/' + $_.FullName.Substring("$raiz\.git\taskcode\".Length).Replace('\', '/') }
  $f += Get-ChildItem -File "$raiz\logs" -ErrorAction SilentlyContinue | ForEach-Object { 'logs/' + $_.Name }
}
$k = @()
foreach ($rv in @($T, $pre), @($R, 'HEAD')) {
  $n = @{}
  $k += git -C $rv[0] grep -n -o -E '^(---|[a-z0-9_-]+:)' $rv[1] -- 'tareas/*/tarea.md' | ForEach-Object {
    $p = $_ -split ':'
    if ($p[3] -eq '---') { $n[$p[1]]++ } elseif ($n[$p[1]] -eq 1) { 'fm:' + $p[3] }
  }
}
$c16 = @()
$c16 += git -C $T show "${pre}:.taskcode/config.yml"
$c16 += git -C $R show HEAD:.taskcode/config.yml
$k += $c16 | Where-Object { $_ -match '^\s*([a-z0-9_-]+)\s*:' -and $_ -notmatch '^\s*#' } | ForEach-Object { 'cfg:' + $Matches[1] }
$src = Get-Content "$R\crates\tc2\src\tarea\modelo.rs", "$R\crates\tc2\src\config\claves.rs" -Raw
foreach ($b in 'CLAVES_V1', 'CLAVES_016') {
  $pref = if ($b -eq 'CLAVES_V1') { 'fm:' } else { 'cfg:' }
  $cuerpo = [regex]::Match($src, "const ${b}: \[&str; \d+\] = \[([^\]]*)\]").Groups[1].Value
  $k += [regex]::Matches($cuerpo, '"([a-z_0-9]+)"') | ForEach-Object { $pref + $_.Groups[1].Value }
}
$todo = @($f) + @($k) | Sort-Object -Unique
$sin = $todo | Where-Object { $x = $_; -not ($pat | Where-Object { $x -match $_ }) }
"filas=$($pat.Count) ficheros=$(@($f).Count) claves=$(@($k).Count) unicos=$($todo.Count) sin-fila=$(@($sin).Count)"
$sin | ForEach-Object { "SIN FILA: $_" }
```

Salida del 2026-12-17 (TaskCodeTwo en `e6b4b076`, Topoplanet en `80a9f67^1`):

```text
filas=82 ficheros=3992 claves=31964 unicos=3851 sin-fila=0
```

Las 31964 claves son 1200 × 22 de Topoplanet, 250 × 22 de TaskCodeTwo, 8 + 4
de las dos configs y las 22 + 30 de `CLAVES_V1` y `CLAVES_016`. La primera
versión del contraste leía claves de todo `tarea.md` y sacó tres falsas
(`bloqueante:`, `espera:`, `tablero:`, líneas del cuerpo de TASK-059, 169 y
152); por eso solo cuenta las que van entre los dos primeros `---`.

Mutación (copia de este fichero sin una fila, fuera del repo): sin la fila 76
sale `sin-fila=1` y `SIN FILA: .git/taskcode/progreso-contador`; sin la 26,
`SIN FILA: fm:revision_codex`; sin la 41, `SIN FILA: cfg:rama_base`. Además,
toda fila tiene destino y uno de los cuatro tipos (recorrer las columnas 5 y 6
de la tabla: 0 filas sin ellos).

### Lo encontrado

Ejecutado el 2026-12-17, solo lectura.

- **Topoplanet `80a9f67^1`** (`git ls-tree -r --name-only 80a9f67^1 -- tareas .taskcode docs/BOARD.md docs/INDEX.md CHANGELOG.md .claude`):
  1791 ficheros. 1200 `tarea.md` (1131 en `00-planificadas`, 69 en
  `04-terminadas`; ninguna en diseño, en curso, en revisión ni archivada);
  de las terminadas, 69 `planificacion/plan-final.md`, 178 ficheros de
  `planificacion/brainstorm/`, 331 de `revision/` (peticiones e informes
  de `code-quality`, `rust-wasm`, `angular-vue` y genéricos, 15
  `menores-pendientes.md`) y 2 `evidencias/*.png`; 5 `.gitkeep`;
  `tareas/ROADMAP.md`; `.taskcode/config.yml` (8 claves, 20 líneas de
  comentario) y `.taskcode/config-2.yml`; `docs/BOARD.md`, `docs/INDEX.md`,
  `CHANGELOG.md`. Sin `.claude/` ni `05-archivadas`.
- **Frontmatter de Topoplanet** (`git grep -h -o -E '^[a-z0-9_-]+:' 80a9f67^1 -- 'tareas/*/tarea.md'`):
  las 22 claves de `CLAVES_V1`, cada una 1200 veces; ninguna otra ni
  anidada.
- **Config de Topoplanet**: `comando_verificacion`,
  `comando_verificacion_selectiva`, `comando_verificacion_freno`,
  `comando_verificacion_pesada`, `verificacion_pesada_en`,
  `timeout_verificacion`, `timeout_verificacion_selectiva`,
  `presupuesto_freno_s`. Sin secretos.
- **`.git/taskcode/` de Topoplanet** (`Get-ChildItem -Recurse -File <topoplanet>\.git\taskcode`):
  12 ficheros: `freno-ultimo-verde.json`, `progreso-contador` (0 bytes),
  `progreso.json`, `puertas.log` y 8 `gitflow/gitflow-AAAA-MM-DD.log` (del
  2026-11-26 al 2026-12-16).
- **Fuera de git en Topoplanet**: `logs/` (`maqueta.log`, `panel.log`,
  `servidor.log`) y `.estado/*.pid` del arnés del proyecto; sin
  `.claude/settings.json` de proyecto ni hooks en `.git/hooks`.
- **TaskCodeTwo** (`git ls-files tareas .taskcode docs/BOARD.md docs/INDEX.md CHANGELOG.md .claude`):
  2149 ficheros; 250 `tarea.md` (22 planificadas, 1 en diseño, 1 en curso,
  226 terminadas) con las mismas 22 claves; adjuntos en `evidencia/`,
  `evidencias/`, `medicion/`, `poc/`, `seguimiento/` y un
  `evidencia-efecto.md` suelto; `.taskcode/config.yml` (`modo_flujo`,
  `comando_verificacion`, `timeout_verificacion`, `rutas_documentacion`; 9
  líneas de comentario); `.git/taskcode/` con 37 ficheros (los cuatro de
  arriba y 33 `gitflow-*.log`).
- **taskctl 0.22.0** (el plugin instalado): `CLAVES_CONFIG` son las 30 de
  `CLAVES_016` más `modo_flujo` y `tope_rondas`; `TASK_FIELD_ORDER`, las 22 de
  `CLAVES_V1`; escribe en `.git/taskcode/` además `cadena.lock`; lee
  `.taskcode/doctor-deploy.yml`; sus hooks viven en el plugin; la status line
  la pone `taskctl doctor` en `~/.claude/settings.json` (hoy esta máquina
  tiene otra, `echo TASK-110 ...`, de una prueba).
- **Verificado en tests (TASK-093a)**: `tc2 desinstalar --taskcode --proyecto
  --desde <sha>` (`desinstalar/taskcode.rs`) borra `.git/taskcode/` solo con
  el informe sin pérdida de `<sha>` en verde y fichero a fichero si sus bytes
  son los de su copia en `legado/git-taskcode/`; uno cambiado tras migrar se
  conserva y bloquea. Sigue sin ejecutarse sobre un proyecto real; el riesgo
  de reclonar o limpiar el clon antes de migrar no cambia. Tampoco se ha
  ejecutado `tc2`
  sobre una tarea con `legado:`: su lectura sale del código (fila de tipos).

