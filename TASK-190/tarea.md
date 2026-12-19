---
formato: 2
id: "TASK-190"
titulo: "Confianza de verificar con cierre vacio: fallar cerrado (F9-6 N1)"
tipo: "fix"
sprint: 9
etiquetas: ["seguridad"]
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "fix/task-190-confianza-de-verificar-con-cierre-vacio"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: null
tokens_implementacion: 11703795
tokens_revision: 17814016
creado: "2026-12-13"
actualizado: "2026-12-13"
dependencias: []
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

La auditoria externa F9-6 (docs/auditoria/AUDITORIA-EXTERNA-2026-12-13.md, N1, ALTO, reproducido) muestra que tc2 confiar acepta una orden cuyo cierre de ficheros sale vacio (python -m x, cargo xtask, npm test, un .exe versionado) y despues tc2 verificar ejecuta codigo cambiado por un PR con confianza=confiado. Hacer que la confianza falle cerrada.

## Criterios de aceptacion
- [x] tc2 confiar rechaza una orden con cierre vacio salvo que confianza_incluye declare los ficheros (test en tests/verificar.rs)
- [x] El caso N1 de la auditoria (python -m chequeo con chequeo.py cambiado) da confianza=cambiado y no ejecuta nada (caso SEG en fixtures/inyeccion/casos.json)
- [x] Un fichero versionado nombrado por la orden se hashea sea cual sea su extension (tests/verificar.rs)

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-13T13:54:16Z | plan | automatico | persona | 0.22.0 |
| 2026-12-13T13:55:23Z | approve | automatico | automatico | 0.22.0 |
| 2026-12-13T13:55:24Z | start | automatico | persona | 0.22.0 |
| 2026-12-13T17:24:02Z | review | automatico | persona | 0.22.0 |
| 2026-12-13T17:33:17Z | review | automatico | persona | 0.22.0 |
| 2026-12-13T17:46:37Z | review | automatico | persona | 0.22.0 |
| 2026-12-13T18:13:17Z | finish | automatico | persona | 0.22.0 |

## Resultado

**Implementado.** `tc2 confiar` falla cerrado cuando lo confiado no cubre lo
que ejecuta la orden (N1 de la auditoria externa):
- Sin `confianza_incluye`, la orden tiene que nombrar por ruta un script o un
  binario versionado; si no, `motivo=sin-ejecutable` y no se guarda nada
  (`cargo xtask`, `python -m x`, `npm test`, `sh chequeo README.md`).
- Con `confianza_incluye` que no casa con ningun fichero, `motivo=cierre-vacio`
  y `globs-sin-ficheros=`.
- `estado` aplica la misma regla: una confianza que guardo una version
  anterior en ese caso da `cambiado` y no ejecuta nada.
- La orden hashea todo fichero versionado que nombra, sea cual sea su
  extension (antes solo los scripts).
- Mensaje `CIERRE_VACIO` (es/en) que dice que declarar; documentado en
  `docs/ci/verificacion-reutilizable.md`.

**Evidencia.** `cargo test -p tc2 --test verificar --test seguridad` en verde
(19 + 6). Caso SEG-10 en `fixtures/inyeccion/casos.json`: el sustituto
estructural de `python -m chequeo` (`.\chequeo` en cmd, `sh chequeo` en sh),
con control positivo de la base confiada. Seis mutaciones en dos rondas, todas
en rojo (ver `## Autorrevision`).

**Revision.**
- Ronda 1, cambios-solicitados. rust-wasm IMP-1 (nombrar otro fichero
  versionado, `README.md`, esquivaba la regla): corregido con
  `sin-ejecutable`. calidad IMP-1 (el test de la confianza antigua copiaba la
  formula de la huella y no la probaba en sh): corregido con `cierre::huella`
  y `Fichero` reales. MEN de documentacion y de `globs-sin-ficheros`:
  corregidos.
- Ronda 2, cambios-solicitados (tope). rust IMP-3 (regresion: `ruby
  tasks/build.rb` y `java -jar x.jar` se rechazaban): corregido, vale todo
  fichero nombrado que no sea de datos (`DATOS` en `cierre.rs`). calidad
  IMP-1 (en sh el test pasaba sin la regla): corregido, la huella del cierre
  vacio vale en cmd y sh. calidad MEN-1 (doc y adenda en F1-8): corregido.
  **rust IMP-2 aceptado**: nombrar otro fichero ejecutable que no es el que
  corre (`python -m x tools/otro.bat`) sigue confiando sin el codigo de `x`;
  es una heuristica sobre el texto de la orden y no se cierra sin cambiar el
  valor por defecto de `confianza_incluye`. Documentado en la adenda TASK-190
  de F1-8 y en `docs/ci/verificacion-reutilizable.md`; va a una tarea nueva.
- Ronda 3 (extra, por la regla de la cadena): aprobada por los dos
  revisores; IMP-1, IMP-3 y MEN-1 verificados. Nota sin fila (aceptada):
  `ant -f build.xml` se rechaza con `sin-ejecutable` (falla cerrado; se
  resuelve con `confianza_incluye`).

**Sin decidir.** El valor por defecto de `confianza_incluye` (por ejemplo,
todo el arbol versionado) queda fuera: hoy, si la orden nombra un script, lo
demas que ejecute sigue siendo responsabilidad de quien confia (limite de
F1-8, documentado).

## Autorrevision
- rust-wasm-reviewer — 7141d9d9
- code-quality-reviewer — 7141d9d9
- 4D — 7141d9d9: helper buscado (cierre::calcular, Indice::script/rutas, Calculo, error_de_cierre y Rechazada con motivo como glob-invalido; comun::verificacion::Caso y comun::catalogo para SEG-10), usos buscados (Indice::script en la orden y en los candidatos de scripts: solo cambia el de la orden; estado y confiar son los dos puntos de entrada de la huella), criterios citados (1: cierre-vacio; 2: SEG-10 y entrada antigua; 3: binario versionado), 3 tests mutados (sin el rechazo, sin la regla de estado, Indice::script en la orden: cada uno rojo)

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-13T17:24:02Z | implementacion | sesion:d579cd00-f56b-4aed-a2cb-784b334c6317 | 80 | 364421 | 11315901 | 23393 | 15 | 11703795 | - | - |
| 2026-12-13T17:29:03Z | revision | agente:a9b138ace5c3b5831 | 26 | 99781 | 1047693 | 7455 | 1 | 1154955 | 1 | rust-wasm-reviewer |
| 2026-12-13T17:29:03Z | revision | agente:a320f32061d8080f0 | 34 | 114227 | 1525233 | 13024 | 12 | 1652518 | 1 | code-quality-reviewer |
| 2026-12-13T17:46:24Z | revision | agente:a5b73156e7f8a31d5 | 48 | 137492 | 2640754 | 25740 | 9 | 2804034 | 2 | rust-wasm-reviewer |
| 2026-12-13T17:46:24Z | revision | agente:a19c7bbea1c4375d0 | 126 | 177606 | 8577674 | 38379 | 11 | 8793785 | 2 | code-quality-reviewer |
| 2026-12-13T17:51:24Z | revision | agente:a65020ee6ada62905 | 36 | 100548 | 1714951 | 22594 | 4 | 1838129 | 3 | rust-wasm-reviewer |
| 2026-12-13T17:51:24Z | revision | agente:adf2ec70232ba80d6 | 30 | 103038 | 1451197 | 16330 | 13 | 1570595 | 3 | code-quality-reviewer |
- rust-wasm-reviewer — 139a1dec
- code-quality-reviewer — 139a1dec
- 4D ronda 1 — 139a1dec: helper buscado (Indice::por_nombre, candidatos, es_script y Indice::versionado para nombra_ejecutable; con_lista de globs-sin-ficheros como en confiar; cierre::huella y Fichero reales en el test), usos buscados (insuficiente es el unico criterio de estado y confiar; CIERRE_VACIO solo en confiar), criterios citados (1: sin-ejecutable con README.md y cierre-vacio con glob vacio; 2: entrada antigua con la huella real en cmd y sh), 3 tests mutados (nombra_ejecutable siempre cierto, sin la regla de estado, sin globs-sin-ficheros: cada uno rojo)
- rust-wasm-reviewer — 4002153d
- code-quality-reviewer — 4002153d
- 4D ronda 2 — 4002153d: helper buscado (extension() comun a es_script y es_datos; candidatos real para decidir la huella del test), usos buscados (nombra_ejecutable solo en insuficiente; la frase de scripts en docs y mensaje), criterios citados (IMP-3 ruby/java confian; IMP-1 calidad la huella del cierre vacio vale en cmd y sh), 3 tests mutados (vuelta a es_script, .md fuera de DATOS, sin la regla de estado: cada uno rojo)

## Rondas extra
- Ronda 3: la decide el agente por la regla de la cadena de Carlos (escoger lo recomendado sin preguntar): verificar con un revisor las correcciones de IMP-3 (rust) e IMP-1 (calidad) de la ronda 2, que nadie ha reproducido aun. IMP-2 (rust) queda aceptado como limite documentado (adenda TASK-190 en F1-8) y pasa a una tarea nueva: valor por defecto de confianza_incluye.

## Duracion

- Estimada: 60 min
- Real (de la rama abierta al cierre con merge, sin pausas): 258 min
- Paso de la hora: 258 min reales frente a 60 estimados
- Cierre (finish): 1306 s, de 2026-12-13T17:51:31Z a 2026-12-13T18:13:17Z
