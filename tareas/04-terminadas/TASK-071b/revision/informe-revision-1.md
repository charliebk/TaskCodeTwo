# Informe de revision — TASK-071b (ronda 1)

- Commit revisado: 0d0daca50913dadaf81490eebf06fafaa8fd9f38
- Revisor: code-quality-reviewer
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | tareas/03-en-revision/TASK-071b/tarea.md (## Resultado, tabla, fila Windows x64) | implementacion |
| MEN-1 | MENOR | corregido | tareas/03-en-revision/TASK-071b/tarea.md (## Resultado, tabla, filas arm64/x64 y nota) | implementacion |
| MEN-2 | MENOR | corregido | tareas/03-en-revision/TASK-071b/tarea.md (criterio 1 y ## Resultado) | especificacion |
| MEN-3 | MENOR | corregido | tareas/03-en-revision/TASK-071b/tarea.md (## Resultado, «Fin» y registro) | implementacion |
| MEN-4 | MENOR | aceptado | TASK-195 (develop:tareas/00-planificadas/TASK-195/tarea.md) | plan |

Alcance: pase generico completo (la tarea no tiene codigo). No se corrio la
suite: no hay codigo en el diff (solo `tareas/`), y la peticion no trae
verificacion. La reproduccion fue contra el registro del ensayo, `docs/guia.md`,
el codigo de `tc2`, el repo publico (run) y el repo E2E.

## Comprobado y correcto (sin hallazgo)

- **Aritmetica**: 13:17:46 → 13:28:28 = 642 s. Esperas 13:18:33→13:21:58 = 205 s,
  13:22:20→13:24:26 = 126 s, 13:24:50→13:28:08 = 198 s; suma 529 s; 642 − 529 = 113 s.
  Cada espera cuadra con el registro (ultima orden antes y primera despues:
  `ayuda plan` 13:18:33 / `plan` 13:21:58; `approve` rechazada 13:22:20 /
  `start` 13:24:26; `review` fin 13:24:50 / `resultado` 13:28:08). `inicio.txt`
  trae 13:17:46Z y el commit de preparacion 7c7f8b3 es de 13:17:34Z (antes del
  cronometro, como dice el Resultado). `esperas.txt` (13:21:50, 13:22:36,
  13:24:24, 13:25:05, 13:28:04) es coherente con las tres esperas (la persona
  actuo dentro de cada una; en la 3 hay ~3 min entre su aprobacion, 13:25:05, y
  la reanudacion del agente, 13:28:04, que se restan como espera, lo cual es
  honesto con el neto del agente).
- **Lista de ordenes**: coincide, en orden y resultado, con el registro.
- **Hallazgos de la guia**: G1 (identidad exige terminal y `TC2_TOKEN_PERSONA`;
  `docs/guia.md` §1 la presenta como comprobacion; `crates/tc2/src/identidad.rs`),
  G2 (`approve` exige persona, token y clave de firma:
  `i18n/catalogo/plan.rs:94`, `git.rs:66`; la guia no la menciona), G3
  (`REGLA_4D_SIN_INFORME`, `ciclo/operacion.rs:70/331`, y `terminar/mod.rs`
  añade `arreglo=tc2 review`, que sin workflow no lo arregla; `init` deja
  `motivo=sin-plantilla`, `init/inventario.rs:221`, N4), G4, G5
  (`## Reutilizacion (Regla 4D)` exigida por `approve`, `catalogo/plan.rs:114`;
  la guia dice `tareas/TASK-001/planificacion/` y el registro muestra
  `planificacion/brainstorm/`) y G6 (ejecutado `tc2 ayuda identidad` y
  `tc2 ayuda plan` con el binario del ensayo: ninguna menciona el token ni la
  cache) son ciertos. La parte de G1 «la linea `!` de Claude Code no cuenta como
  terminal (probado)» no aparece en el registro: no verificado.
- **N6**: `git ls-files plugin` da exactamente los 4 ficheros citados;
  `plugin/bin/tc2:238` es `[ -f "$lock" ] || fallo "no hay cli.lock junto al
  lanzador ..."`. La auditoria cita la 243 y el propio doc de auditoria ya
  anota que es la 238.
- **Run 49107490333** (repo publico, conclusion success, evento push, sha
  5dceb284, sin cambios en `.github` ni `crates/tc2/src/plan` desde entonces):
  `primera-tarea` corrio en win-x64 (`windows-latest`), darwin-arm64
  (`macos-latest`), linux-x64 (`ubuntu-latest`) y linux-x64 en contenedor
  `ubuntu:24.04`; `publicar` y `verificar-*` salieron `skipped` (coherente con
  «no hay release publicada»). Las celdas verificadas de esos tres sistemas
  cuadran con `docs/distribucion/instalar.md` (tabla de la 071a).
- **Repo E2E**: PR #31 `CLOSED`, `mergedAt=null`, cerrado 13:29:00Z; `develop`
  tiene d7165f2 (Revert de 7c7f8b3) a 13:29:06Z. Coincide con el Resultado.
- **TASK-193/194/195** existen en develop (00-planificadas) y cubren lo que el
  Resultado dice. TASK-194 cita MEN-1, 2, 4 y 5 de la 071a: no se ha leido el
  informe de la 071a (fuera de contexto), asi que no se comprueba que sean los
  MENORES que ella dejo abiertos.

## IMP-1 — La fila «Windows x64» afirma «verificado … en esta maquina» para los canales ejecutable y linea sin que se ejercitaran

El criterio 3 pide que cada celda sea «verificado en <runner>» o «no verificado
— <motivo>», con fuente. Las celdas Ejecutable y Linea de Windows x64 dicen
«verificado en windows-latest (run …) **y en esta maquina**» (la de Linea añade
«ensayo de la guia hasta PR»).

Reproduccion: el ensayo no uso ninguno de los dos canales. El lanzador de la
carpeta del ensayo (`task-071-guia\bin\tc2`) hace
`exec "$(dirname "$0")/tc2-real.exe"`: un `tc2-real.exe` copiado a mano
(`tc2` de develop), con `TC2_APP_AGENTE_*` en el entorno. Nadie bajo el
binario con `SHA256SUMS` (canal ejecutable) ni lanzo `install.ps1`/`install.sh`
(canal linea) en esta maquina; el Resultado mismo dice «con `tc2` de develop».
Lo que el ensayo prueba es el ciclo `tc2` hasta PR, no los canales de
distribucion. Esa parte de la celda es una verificacion que no se hizo.

Impacto: la tabla es el entregable de la tarea y la regla de la casa es «si no
se ha ejecutado, no se afirma». Es un caso real, no de borde.

Arreglo: dejar solo el runner con su run en esas dos celdas, y mover «ensayo de
la guia hasta PR en esta maquina» a una frase aparte (es evidencia del ciclo,
no del canal), o poner «no verificado en esta maquina — se uso un binario
copiado, no el instalador».

## MEN-1 — Las filas arm64/macOS x64 dicen «no verificado» aunque el mismo run las ejercito en parte, y la nota lo contradice

Las filas Windows arm64, macOS x64 y Linux arm64 dicen «no verificado — fuera
de la matriz de primera-tarea (TASK-194)» en Ejecutable y Linea. La nota bajo
la tabla dice «Los instaladores en los 6 sistemas si pasan
`instaladores-ensayo`», y el run 49107490333 confirma `build`, `humo`,
`instaladores-ensayo`, `actualizar-ensayo` en `windows-11-arm`,
`macos-15-intel` y `ubuntu-24.04-arm`, todos en success. Es sub-afirmar, no
sobre-afirmar, pero deja la tabla incoherente consigo misma: o las celdas dicen
«verificado en windows-11-arm (instaladores-ensayo y humo, run …); no
verificado la primera tarea completa», o la nota se mueve a las celdas. Reproduce:
`gh run view 49107490333 -R charliebk/TaskCodeTwo --json jobs`.

## MEN-2 — El criterio 1 queda marcado [x] con el objetivo sin cumplir (aceptado con anotacion)

El `## Objetivo` pide seguir la guia «hasta tarea terminada»; el ensayo se paro
en `finish` (`motivo=regla-4d-sin-informe`, rc=3, tres intentos). El
`## Resultado` lo dice con claridad y en negrita («no completado»), el «Fin» es
el ultimo intento de `finish` y el neto (113 s) es el de un recorrido
incompleto. Eso es honesto. Pero el criterio 1 se marca [x] y su texto («inicio
y fin en UTC, ordenes, esperas restadas y tiempo neto») se cumple al pie de la
letra mientras el Objetivo, no. Puede marcarse **solo con una anotacion en el
propio criterio** («parcial: llega a PR aprobado, no a terminada; el recorrido
completo queda para TASK-195»). Sin ella, quien lea solo la lista de criterios
leera que hay un tiempo hasta tarea terminada. El cuello (un workflow de CI que
`init` no instala, N4) es un hallazgo real, no un fallo del ensayo, y esta
recogido en G3 y TASK-195. Origen `especificacion`: el criterio no repite el
«hasta tarea terminada» del objetivo.

## MEN-3 — El «Fin 13:28:28» y las horas por orden no quedan en el repo

- El registro termina en «(tras 3 intentos) | | tc2 finish (repetido) | ver
  abajo» y no hay nada debajo: el instante 13:28:28 no se puede comprobar con
  el registro conservado (el ultimo dato firme es 13:28:20).
- El Resultado dice «Registro con horas UTC de cada orden … (borrado al cerrar;
  extracto abajo)», pero el extracto lista las ordenes sin hora. Borrada la
  carpeta de pruebas (regla de la casa), solo quedan en el repo las horas de
  inicio, fin y esperas; las horas por orden se pierden.

Arreglo barato: copiar `registro.md` y `esperas.txt` (4 KB) a
`tareas/.../TASK-071b/aceptacion/` antes de borrar la carpeta, y anotar el
instante exacto del ultimo `finish`.

## MEN-4 — TASK-195 no cubre G5 y G6 con un criterio propio

El Objetivo y los tres primeros criterios de TASK-195 recogen G1, G2, G3 y G4
(«que hacer si doctor falla» en el objetivo, sin criterio). G5 (peticion en
`planificacion/brainstorm/`, plantilla con `Reutilizacion (Regla 4D)`) y G6
(ejemplo de `guardar`, carpeta de `review`, URL del PR, `ayuda`) solo quedan
amparados por el cuarto criterio («un nuevo ensayo … sin tropiezos de G1-G6»).
Es valido pero indirecto: añadir G4 a un criterio explicito. Ademas la
`tc2 ayuda identidad|plan` sale de `docs/guia.md` (la ayuda es codigo): si se
quiere arreglar, hace falta tarea de codigo, no solo de guia.

## Regla 4D

- Duplicacion: cumple (sin codigo nuevo; las tres tareas de seguimiento no
  repiten otra existente, comprobado: TASK-193 es N6, TASK-194 los MENORES de la
  071a, TASK-195 la guia).
- Desviacion: cumple (solo `tareas/`; el alcance es el pedido).
- Diluvio: cumple.
- Disfraz: IMP-1 (dos celdas de la tabla aseveran una verificacion que no se
  ejecuto); el resto de las comprobaciones de la autorrevision (neto + esperas =
  total; linea 238) son reales y las reproduje.

## Lecturas fuera del contexto permitido

- `tareas/03-en-revision/TASK-071b/revision/peticion-revision-1.md`: lo pidio el
  encargo.
- `C:\Users\nullcad2025\AppData\Local\pruebas-claude\taskcodetwo\task-071-guia\`
  (`registro.md`, `esperas.txt`, `inicio.txt`, `resultado.md`, `bin/tc2`):
  solo lectura, para contrastar tiempos; se ejecuto `tc2-real.exe ayuda
  identidad|plan` (solo lectura).
- `docs/guia.md`, `plugin/bin/tc2`, `crates/tc2/src/{identidad.rs,
  ciclo/operacion.rs, terminar/mod.rs, init/inventario.rs,
  i18n/catalogo/{plan,ciclo,git}.rs}`, `.github/workflows/release.yml`,
  `docs/distribucion/instalar.md`, `docs/auditoria/AUDITORIA-EXTERNA-2026-12-13.md`:
  para comprobar G1-G6, N6 y la tabla.
- `develop:tareas/00-planificadas/TASK-193|194|195/tarea.md`: pedido en el
  encargo.
- `gh run view` del run 49107490333, `gh pr view 31` y `gh api` de los commits
  de develop de `charliebk/taskcodetwo-e2e-github`: solo lectura.
