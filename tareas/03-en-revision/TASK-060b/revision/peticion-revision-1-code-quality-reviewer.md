# Peticion de revision — TASK-060b (ronda 1)

- Tarea: TASK-060b — ningún cambio del método sin dato (parte b de TASK-060)
- Rama revisada: feature/task-060-f8-3-ciclo-de-iteracion
- Rama base: develop
- Commit revisado (HEAD): 799fd6ae5279fcb38018ea9b5dc5562cfaea3207
- Fecha: 2026-12-08
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-060b (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-060b/tarea.md
- tareas/03-en-revision/TASK-060b/planificacion/
- crates/tc2/esquemas/config.schema.json
- docs/adr/F1-11-extensiones-declaradas.md

## Commits a revisar (git log develop..HEAD)

````
799fd6ae docs(TASK-060b): constancia de la autorrevision por revisora
97d244fd docs(TASK-060b): autorrevision 4D
caaeec3c feat(TASK-060b): ningun cambio del metodo sin dato (rutas_metodo)
d81f185b chore(TASK-060b): tarea en curso
5a6ef5f1 merge(TASK-060b): develop en feature/task-060-f8-3-ciclo-de-iteracion para seguir con la parte
````

## Diff de tu dominio (2 fichero(s) de 9; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/esquemas/config.schema.json b/crates/tc2/esquemas/config.schema.json
index e141d963..3d0bf1a9 100644
--- a/crates/tc2/esquemas/config.schema.json
+++ b/crates/tc2/esquemas/config.schema.json
@@ -492,6 +492,16 @@
       },
       "type": "object"
     },
+    "rutas_metodo": {
+      "default": [],
+      "description": "rutas del metodo: review exige en tarea.md la seccion ## Dato que lo motiva si el diff toca alguna [F1-11 adenda de TASK-060b; F8-3]",
+      "items": {
+        "description": "glob relativo: sin negacion (!), rutas absolutas ni ..",
+        "minLength": 1,
+        "type": "string"
+      },
+      "type": "array"
+    },
     "seleccion": {
       "additionalProperties": false,
       "default": {
diff --git a/docs/adr/F1-11-extensiones-declaradas.md b/docs/adr/F1-11-extensiones-declaradas.md
index 5a8a432e..de11d364 100644
--- a/docs/adr/F1-11-extensiones-declaradas.md
+++ b/docs/adr/F1-11-extensiones-declaradas.md
@@ -860,3 +860,34 @@ Evidencia: el unitario de `config/claves.rs`
 `crates/tc2/esquemas/config.schema.json` regenerado) y el umbral leído de la
 configuración en `crates/tc2/tests/liberar.rs`
 (`c5_c6_c10_tarea_de_otra_persona_por_actividad`, `umbral=3`).
+
+## Adenda (F8-3, TASK-060b) — tope de 14 claves y `rutas_metodo`
+
+Plan de TASK-060b (parte b de TASK-060), decisiones aceptadas por Carlos el
+2026-12-08:
+
+- **Clave nueva `rutas_metodo`** (lista de globs, por defecto `[]`): las
+  rutas que son «el método». Si el diff de la rama toca alguna y la tarea se
+  aprobó desde `METODO_CON_DATO_DESDE` (`2.0.0`, el mismo umbral y motivo que
+  la autorrevisión 4D), `tc2 review` exige en `tarea.md` la sección
+  `## Dato que lo motiva` con una línea que cite la versión (`vX.Y.Z`) y una
+  cifra; si falta, `rechazada motivo=metodo-sin-dato`. Vacía, no se
+  comprueba nada (los proyectos de usuario no cambian). Si el diff no se
+  puede leer con la clave declarada, `rechazada motivo=metodo-sin-diff`
+  (falla cerrado). Los globs se validan como `rutas_carril` y se comparan
+  con `confianza::cierre::compilar_glob`.
+- **El tope de claves de primer nivel sube de 13 a 14**
+  (`config::TOPE_CLAVES`): la alternativa (meter la lista en `rutas_carril`)
+  mezclaba dos efectos distintos, subir el carril y exigir un dato.
+- **Rutas del método en este repo**: `plugin/skills/**`,
+  `crates/tc2/src/plan/plantillas.rs` y `crates/tc2/src/plan/roles.rs`. No
+  se escriben aún en `.taskcode/config.yml`, que sigue en formato 0.16 y
+  `tc2` no lee: van en la configuración al migrar el repo a `formato: 2`.
+
+Evidencia: el unitario de `config/claves.rs`
+(`claves_de_primer_nivel_no_pasan_del_tope_y_cada_una_cita_su_adr`),
+`crates/tc2/tests/config.rs` (`esquema_publicado_es_el_generado` con el
+esquema regenerado, y `configs_hostiles_rechazadas_con_la_ruta` con
+`rutas_metodo`) y los de `revision/operacion.rs`
+(`metodo_sin_dato_se_rechaza`, `metodo_con_dato_pasa`,
+`metodo_no_se_exige_fuera_de_la_regla`).
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-060b/planificacion/brainstorm/peticion-plan-1.md | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-060b/planificacion/plan-final.md                 | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-060b/tarea.md                                    | 9 ++++++++-
 3 files changed, 8 insertions(+), 1 deletion(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `con_dato` (crates/tc2/src/revision/operacion.rs:407) ~ `con_datos` (crates/tc2/src/estimacion/forma.rs:148)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `aprobada_desde` (crates/tc2/src/revision/operacion.rs:197) ~ `exige_autorrevision_4d` (crates/tc2/src/revision/operacion.rs:190): 93 %

