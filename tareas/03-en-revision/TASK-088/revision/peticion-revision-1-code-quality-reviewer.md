# Peticion de revision — TASK-088 (ronda 1)

- Tarea: TASK-088 — F4-9 Progreso del lote en el terminal
- Rama revisada: feature/task-088-f4-9-progreso-del-lote-en-el-terminal
- Rama base: develop
- Commit revisado (HEAD): 84e93d490ef3a6f0cf99f447ffbeb890ac9d22e0
- Fecha: 2026-12-01
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-088 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-088/tarea.md
- tareas/03-en-revision/TASK-088/planificacion/
- docs/adr/F1-17-progreso-y-estimacion.md

## Commits a revisar (git log develop..HEAD)

````
84e93d49 docs(TASK-088): autorrevision
f6e153ce feat(TASK-088): progreso del lote en la status line y en status --seguir
43ad1398 chore(TASK-088): tarea en curso
````

## Diff de tu dominio (1 fichero(s) de 9; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/docs/adr/F1-17-progreso-y-estimacion.md b/docs/adr/F1-17-progreso-y-estimacion.md
index 624580fd..00bcb3fa 100644
--- a/docs/adr/F1-17-progreso-y-estimacion.md
+++ b/docs/adr/F1-17-progreso-y-estimacion.md
@@ -34,6 +34,10 @@
   - **La rotación del anterior ya no se calla (F3-12)**: si el progreso que había no pasa a `.anterior.json` (no se pudo leer entero o no se pudo escribir; bajo carga en Windows, un lector o el antivirus con el fichero abierto), el progreso nuevo se escribe igual (R1-04 de TASK-084) y la línea de la transición lleva `progreso=sin-anterior`, sin stderr y sin cambiar el código ni el resultado.
   - **El anterior es el fichero que había, byte a byte (divergencia con el plan)**: la causa del `progreso::c3` intermitente no era un `rename` bloqueado, como suponía el plan, sino que la rotación escribía el progreso leído y vuelto a serializar. `serde_json` sin `float_roundtrip` no devuelve igual un `f64` en cerca del 13 % de los valores probados, así que `transcurrido` podía cambiar en la última cifra. Ahora se copian los bytes del fichero (si son un progreso válido). Con eso, `c3` pasó 10 de 10 bajo carga; antes, 9 de 10.
   - Los textos `AVISO_Y_MAS` y `NOTA_Y_MAS` del solape pasan al catálogo de `toma`.
+- Adenda (2026-11-30, TASK-088, F4-9; decisiones 1 a 5 de su plan, con la consigna de Carlos «la opción recomendada» para la cadena 088 → 058 → 087):
+  - **Fichero aparte para el lote (decisión 4, concreta el punto 8)**: el progreso del lote no va en `Progreso` (`TASK-NNN.json`, que es por tarea y escriben `refrescar` y `start`: con el lote dentro habría dos escritores, y entre dos tareas no hay fichero de tarea), sino en **`progreso/lote-<nombre>.json`** en la misma carpeta, con su propia `version`. Lo escribe `tc2 lote` solo cuando cambian los recuentos (tras `crear-rama-lote`, `reservar` e `integrar` correctos) y lo borra en `final`, `fin` y cualquier `parar`; si no puede, la línea del lote lleva `progreso=no-escrito` y el paso sigue. Tampoco va en el diario `lotes/<nombre>.yml`, que tiene `deny_unknown_fields`: un campo nuevo lo haría ilegible para binarios anteriores.
+  - **Qué guarda y qué pinta**: la tarea actual y su posición, el total, las que faltan (las no integradas, la actual incluida: decisión 5), las apartadas (hoy las de `plan.fuera`; TASK-087 añadirá las apartadas en rojo: decisión 2), el total estimado de la actual y la mediana y el p80 de la **suma remuestreada** de las siguientes (`estimacion::suma_remuestreada`, 4000 vueltas como la PoC, semilla fija). La línea añade ` · lote <nombre>: tarea P de T · faltan F · apartadas A · fin ≈HH:MM UTC (p80 HH:MM, p80 corto)` (decisión 1: UTC, sin zona horaria; si la hora cae otro día, `MM-DD HH:MM`); entre dos tareas sale solo ese tramo. La hora es ahora + lo que falta de la actual según su fichero, en vivo (o su total estimado si no lo hay) + la suma remuestreada del resto; con siguientes sin datos o la actual desbordada es una cota `fin ≥HH:MM UTC (k sin estimacion)`, y sin ningún dato `fin: sin estimacion`. Pasados 45 min desde el cálculo, `(dato de hace N min)`. Al parar se borra (decisión 3; el estado «parado» es de TASK-087).
+  - **Divergencia con «abre un fichero» (punto 8)**: la status line abre, además del de la tarea, el fichero del lote (en la práctica uno; con varios, todos los `lote-*.json` y gana el de cálculo más reciente: los lotes en paralelo son de F9-4), con el mismo tope de bytes y sin recorrer el histórico (L1). El histórico lo calcula `tc2 lote` (O(N), unas dos veces por tarea del lote), nunca la vista.
 
 Este ADR fija **qué estima la 2.0, con qué datos, cuándo lo recalcula y dónde
 lo enseña sin gastar tokens**. Hay un solo lector del histórico,
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-088/planificacion/brainstorm/peticion-plan-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-088/planificacion/plan-final.md                 |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-088/tarea.md                                    | 12 ++++++++++--
 3 files changed, 10 insertions(+), 2 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `con_progreso` (crates/tc2/src/lote/mod.rs:338) ~ `ConProgreso` (crates/tc2/src/lib.rs:470), `con_progreso` (crates/tc2/src/lib.rs:489)
- `punto` (crates/tc2/src/progreso/linea.rs:68) ~ `Punto` (crates/tc2/src/progreso/fichero.rs:39), `junto` (crates/tc2/src/progreso/mod.rs:53), `punta` (crates/tc2/tests/comun/remoto.rs:152)
- `con_antiguedad_de` (crates/tc2/src/progreso/linea.rs:135) ~ `con_antiguedad` (crates/tc2/src/progreso/linea.rs:124)
- `nombre_valido` (crates/tc2/src/progreso/lote.rs:82) ~ `nombre_valido` (crates/tc2/src/importar/fichero.rs:138)
- `valido` (crates/tc2/src/progreso/lote.rs:88) ~ `valido` (crates/tc2/src/progreso/fichero.rs:82), `valido` (crates/tc2/src/progreso/fichero.rs:139)
- `json` (crates/tc2/src/progreso/lote.rs:107) ~ `json` (crates/tc2/src/contrato.rs:172), `json` (crates/tc2/src/contrato.rs:300), `json` (crates/tc2/src/desinstalar/mod.rs:219) y 11 mas
- `calcular` (crates/tc2/src/progreso/lote.rs:119) ~ `calcular` (crates/tc2/src/confianza/cierre.rs:273), `calcular` (crates/tc2/src/progreso/calculo.rs:42), `calcular` (crates/tc2/src/siguiente.rs:121) y 2 mas
- `fin` (crates/tc2/src/progreso/lote.rs:190) ~ `Fin` (crates/tc2/src/verificacion/ejecutar.rs:295)
- `tramo` (crates/tc2/src/progreso/lote.rs:221) ~ `tramo` (crates/tc2/src/estimacion/real.rs:181)
- `ruta` (crates/tc2/src/progreso/lote.rs:252) ~ `ruta` (crates/tc2/src/estado/frescura.rs:205), `ruta` (crates/tc2/src/hallazgos/orden.rs:128), `ruta` (crates/tc2/src/identidad.rs:221) y 7 mas
- `leer` (crates/tc2/src/progreso/lote.rs:258) ~ `leer` (crates/tc2/src/config/mod.rs:470), `leer` (crates/tc2/src/estado/dueno.rs:100), `leer` (crates/tc2/src/estado/frescura.rs:211) y 27 mas
- `escribir` (crates/tc2/src/progreso/lote.rs:269) ~ `escribir` (crates/tc2/src/ciclo/operacion.rs:91), `escribir` (crates/tc2/src/estado/dueno.rs:81), `escribir` (crates/tc2/src/inventario.rs:961) y 6 mas
- `borrar` (crates/tc2/src/progreso/lote.rs:277) ~ `Borrar` (crates/tc2/src/actualizar_cli.rs:656), `borrar` (crates/tc2/src/progreso/fichero.rs:213), `borrar` (crates/tc2/tests/fixtures/estimacion/generar-paridad.py:45)
- `ejemplo` (crates/tc2/src/progreso/lote.rs:308) ~ `ejemplo` (crates/tc2/src/progreso/fichero.rs:245), `ejemplo` (crates/tc2/tests/actualizar_cli.rs:46), `ejemplo` (crates/tc2/tests/progreso.rs:325)
- `ids` (crates/tc2/src/progreso/lote.rs:324) ~ `ids` (crates/tc2/src/estimacion/mod.rs:129), `ids` (crates/tc2/src/grafo.rs:378), `ids` (crates/tc2/src/hallazgos/ronda.rs:415) y 4 mas

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `json` (crates/tc2/src/progreso/lote.rs:107) ~ `json` (crates/tc2/src/progreso/fichero.rs:101): 100 %
- `ids` (crates/tc2/src/progreso/lote.rs:324) ~ `rutas` (crates/tc2/src/alta.rs:757): 100 %
- `ids` (crates/tc2/src/progreso/lote.rs:324) ~ `args` (crates/tc2/src/alta.rs:932): 100 %
- `ids` (crates/tc2/src/progreso/lote.rs:324) ~ `ids` (crates/tc2/src/grafo.rs:378): 100 %
- `ids` (crates/tc2/src/progreso/lote.rs:324) ~ `args` (crates/tc2/src/importar/mod.rs:501): 100 %
- `ids` (crates/tc2/src/progreso/lote.rs:324) ~ `args` (crates/tc2/src/lote/mod.rs:493): 100 %
- `ids` (crates/tc2/src/progreso/lote.rs:324) ~ `conjunto` (crates/tc2/src/solape.rs:446): 100 %
- `escribir_lote_en` (crates/tc2/src/progreso/mod.rs:337) ~ `quitar_lote` (crates/tc2/src/progreso/mod.rs:344): 90 %

