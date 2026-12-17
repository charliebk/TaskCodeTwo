# Peticion de revision — TASK-209a (ronda 1)

- Tarea: TASK-209a — modo de revision y review local (parte a de TASK-209)
- Rama revisada: feature/task-209-revision-local-y-cierre-sin-puertas
- Rama base: develop
- Commit revisado (HEAD): 1d8627340f3f98fa097b1d9f9a75ca41d81ca9e7
- Fecha: 2026-12-17
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-209a (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-209a/tarea.md
- tareas/03-en-revision/TASK-209a/planificacion/
- crates/tc2/esquemas/config.schema.json
- crates/tc2/esquemas/hallazgos.schema.json
- docs/adr/F1-11-extensiones-declaradas.md
- docs/referencia.en.md
- docs/referencia.md

## Commits a revisar (git log develop..HEAD)

````
1d862734 chore(TASK-209a): resultado y autorrevision
74c82bb7 test(TASK-209a): review local con git real y config hostil
5df3a6ca feat(TASK-209a): modo_revision y review --informe sin puertas
29af0cdb chore(TASK-209a): tarea en curso
````

## Diff de tu dominio (5 fichero(s) de 16; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/crates/tc2/esquemas/config.schema.json b/crates/tc2/esquemas/config.schema.json
index 3d0bf1a9..c370d4dd 100644
--- a/crates/tc2/esquemas/config.schema.json
+++ b/crates/tc2/esquemas/config.schema.json
@@ -135,6 +135,15 @@
       ],
       "type": "string"
     },
+    "modo_revision": {
+      "default": "ci",
+      "description": "como se revisa: ci, el check revision-ia de la App revisora (plataforma.revisor_id); local, sin puertas: tc2 review --informe guarda la revision local y la persona mergea el PR; local no admite plataforma.revisor_id [F1-11 adenda de TASK-209a; F1-10 paradas locales]",
+      "enum": [
+        "ci",
+        "local"
+      ],
+      "type": "string"
+    },
     "plataforma": {
       "additionalProperties": false,
       "description": "plataforma de un host que no es github.com ni gitlab.com [F1-13 decision 7]",
diff --git a/crates/tc2/esquemas/hallazgos.schema.json b/crates/tc2/esquemas/hallazgos.schema.json
index f4fc3bfb..79e8331d 100644
--- a/crates/tc2/esquemas/hallazgos.schema.json
+++ b/crates/tc2/esquemas/hallazgos.schema.json
@@ -230,7 +230,7 @@
       }
     },
     "informe-tarea": {
-      "description": "TASK-NNN/revision/revision-ia-<sha12>.json: lo leido del check publicado, sin la prosa del modelo; los recuentos por severidad son de los abiertos",
+      "description": "TASK-NNN/revision/revision-ia-<sha12>.json: lo leido del check publicado (o, con origen local, de la salida de tc2 hallazgos veredicto), sin la prosa del modelo; los recuentos por severidad son de los abiertos",
       "type": "object",
       "additionalProperties": false,
       "required": ["version", "tarea", "pr", "sha", "conclusion", "veredicto", "ronda", "criticos", "importantes", "menores", "nuevos", "persisten", "cerrados", "resumen", "aceptados"],
@@ -252,6 +252,10 @@
         "aceptados": {
           "type": "array",
           "items": { "$ref": "#/$defs/aceptado-de" }
+        },
+        "origen": {
+          "description": "TASK-209a: de donde sale el informe; solo se escribe local (la salida de tc2 hallazgos veredicto que guarda tc2 review --informe en modo_revision: local, sin el check de la App revisora); sin la clave, ci (el check revision-ia publicado). un tc2 sin TASK-209a no lee un informe local (falla cerrado por la clave desconocida)",
+          "enum": ["ci", "local"]
         }
       }
     },
diff --git a/docs/adr/F1-11-extensiones-declaradas.md b/docs/adr/F1-11-extensiones-declaradas.md
index e73b1e75..891dd294 100644
--- a/docs/adr/F1-11-extensiones-declaradas.md
+++ b/docs/adr/F1-11-extensiones-declaradas.md
@@ -7,6 +7,7 @@
 - Decide: Carlos, con la consigna «la opción recomendada» (D1a, D2a, D3a, D4a, D5a y D6a del plan de TASK-012, y las correcciones de la revisión 1), «no trocear», la restricción de que el plugin sea **eficiente y con ventajas medibles** y prefiera **comandos deterministas** a hooks, y la decisión del 2026-11-14: «todo lo que hace funcionar al plugin 2 debe estar en su repo y debe ser generalista; al actualizar a la 2 hay que quitar los parches que se aplicaron para mejorar la 0.16 dentro del repo»
 - Adenda (2026-11-16, TASK-116): la rama de estado, el cerrojo, las refs propias y la carpeta de worktrees que nombra este ADR se leen con los nombres de la [adenda de TASK-116 en F1-12](F1-12-actualizacion-entre-versiones.md#adenda-de-task-116-2026-11-16-todos-los-nombres-de-la-huella)
 - Adenda (2026-11-17, TASK-081, F3-10): el tope de claves de primer nivel sube a 13 con `dias_sin_actividad`; ver [la adenda del final](#adenda-f3-10-task-081--tope-de-13-claves-y-dias_sin_actividad)
+- Adenda (2026-12-16, TASK-209a, F1-10 paradas locales): el tope sube a 15 con `modo_revision` (`ci` o `local`, sin puertas); ver [su adenda](#adenda-f1-10-paradas-locales-task-209a--tope-de-15-claves-y-modo_revision)
 - Adenda (2026-12-02, TASK-057, F7-4): `tareas/CHANGELOG.md` pasa a ser una ruta reservada de `derivados[].escribe`, como `tareas/ROADMAP.md`: lo escriben solo `tc2 release` y el `finish` de un hotfix (adenda de TASK-057 en [F1-1](F1-1-carpeta-fija-y-rama-de-estado.md)) y un derivado no puede declararlo
 
 ## Contexto
@@ -891,3 +892,47 @@ esquema regenerado, y `configs_hostiles_rechazadas_con_la_ruta` con
 `rutas_metodo`) y los de `revision/operacion.rs`
 (`metodo_sin_dato_se_rechaza`, `metodo_con_dato_pasa`,
 `metodo_no_se_exige_fuera_de_la_regla`).
+
+## Adenda (F1-10 paradas locales, TASK-209a) — tope de 15 claves y `modo_revision`
+
+Decisión de Carlos del 2026-12-16 en el plan de TASK-209 (revisión local y
+cierre sin puertas): el modo sin puertas se declara con una clave explícita,
+se amplía el esquema cerrado de F2-7 y, si falta, no se lee o es
+incoherente, se rechaza; nunca se está «sin puertas» por accidente.
+
+- **Clave nueva `modo_revision`** (`ci` o `local`, por defecto `ci`). `ci`:
+  la revisión es el check `revision-ia` que publica la App revisora
+  (`plataforma.revisor_id`), como hasta ahora. `local`: sin puertas (el caso
+  de un repo privado de cuenta gratuita, D2a de F1-5): `tc2 review --informe
+  <dir>` guarda la salida de `tc2 hallazgos veredicto --salida <dir>` en
+  `TASK-NNN/revision/revision-ia-<sha12>.json` por el mismo
+  `GuardarRevision`, con `origen: local` (`$defs/informe-tarea` de
+  `hallazgos.schema.json`; un informe de la CI no escribe la clave y sale
+  igual que antes; un `tc2` sin esta adenda no lee uno local).
+- **Coherencia**: `local` con `plataforma.revisor_id` distinto de 0 es
+  `config-invalida` con la clave `modo_revision` (validación cruzada de la
+  lectura). Toda orden lee el modo por `revision::modo`, la fuente única.
+- **Fallar cerrado**: `review --informe` sin `modo_revision: local`,
+  `rechazada motivo=revision-no-local`; con la configuración de la base que
+  no vale o no se lee, el rechazo de la configuración; sin configuración en
+  la base, el suelo (`ci`). La salida local se lee con la misma función que
+  el check publicado (`hallazgos::aceptados_de_check`: cada aceptado con su
+  evidencia completa y el título que casa); si no, `rechazada
+  motivo=informe-invalido causa=<c>`. Todo antes de empujar nada. Sin
+  `--informe`, `review` sigue como hasta ahora (configuración ilegible: el
+  suelo con el aviso `config-de-base-no-leida`, y en `local` no lee ningún
+  check: `revision-ia=local`).
+- **El tope de claves de primer nivel sube de 14 a 15**
+  (`config::TOPE_CLAVES`): la alternativa (meter el modo en `plataforma`)
+  obligaba a declarar `proveedor` y `api` en un repo de github.com solo para
+  decir que no hay puertas.
+
+Evidencia: el unitario de `config/claves.rs`
+(`claves_de_primer_nivel_no_pasan_del_tope_y_cada_una_cita_su_adr`),
+`crates/tc2/tests/config.rs` (`esquema_publicado_es_el_generado`,
+`config_minima_da_los_valores_por_defecto` y
+`configs_hostiles_rechazadas_con_la_ruta` con `modo_revision`), el unitario
+`revision::tests::modo_de_la_configuracion_de_la_base` y
+`crates/tc2/tests/revision.rs`
+(`review_local_guarda_el_informe_validado_y_rechaza_el_que_no_lo_es`,
+`review_local_sin_modo_local_o_con_la_config_rota_se_rechaza_sin_escribir`).
diff --git a/docs/referencia.en.md b/docs/referencia.en.md
index 231f0673..fe1b45e9 100644
--- a/docs/referencia.en.md
+++ b/docs/referencia.en.md
@@ -317,7 +317,7 @@ tc2 resultado [--json] TASK-NNN <file>
 Pushes the task branch and opens its PR for review.
 
 ```text
-tc2 review [--json] TASK-NNN
+tc2 review [--json] TASK-NNN [--informe <dir>]; --informe, only with modo_revision: local, saves the output of tc2 hallazgos veredicto --salida <dir>
 ```
 
 ## revisoras
diff --git a/docs/referencia.md b/docs/referencia.md
index 2ff216a0..2131cc08 100644
--- a/docs/referencia.md
+++ b/docs/referencia.md
@@ -317,7 +317,7 @@ tc2 resultado [--json] TASK-NNN <fichero>
 Empuja la rama de la tarea y abre su PR para la revision.
 
 ```text
-tc2 review [--json] TASK-NNN
+tc2 review [--json] TASK-NNN [--informe <dir>]; --informe, solo con modo_revision: local, guarda la salida de tc2 hallazgos veredicto --salida <dir>
 ```
 
 ## revisoras
````

## Excluido del diff (10 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-209a/tarea.md                                                                        | 51 ---------------------------------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-209a/planificacion/brainstorm/peticion-brainstorm-arquitectura-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-209a/planificacion/brainstorm/peticion-brainstorm-riesgos-1.md      |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-209a/planificacion/brainstorm/peticion-brainstorm-testing-1.md      |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-209a/planificacion/brainstorm/peticion-unificador-1.md              |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-209a/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md   |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-209a/planificacion/brainstorm/salida-brainstorm-riesgos-1.md        |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-209a/planificacion/brainstorm/salida-brainstorm-testing-1.md        |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-209a/planificacion/plan-final.md                                    |  0
 tareas/02-en-curso/TASK-209a/tarea.md                                                                         | 71 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 10 files changed, 71 insertions(+), 51 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `falta` (crates/tc2/src/config/mod.rs:600) ~ `Falsa` (crates/tc2/src/identidad.rs:630), `Falsa` (crates/tc2/src/tablero.rs:1076), `Falsa` (crates/tc2/tests/tablero.rs:94) y 2 mas
- `texto` (crates/tc2/src/hallazgos/mod.rs:1609) ~ `texto` (crates/tc2/src/actualizar_cli.rs:391), `texto` (crates/tc2/src/config/claves.rs:100), `texto` (crates/tc2/src/config/claves.rs:181) y 37 mas
- `Origen` (crates/tc2/src/hallazgos/mod.rs:1979) ~ `Origen` (crates/tc2/src/descarga.rs:54), `Origen` (crates/tc2/src/inventario.rs:75), `origin` (crates/tc2/tests/identidad.rs:69)
- `local` (crates/tc2/src/hallazgos/mod.rs:2068) ~ `Local` (crates/tc2/src/estado/lectura.rs:239)
- `SalidaCheck` (crates/tc2/src/hallazgos/orden.rs:426) ~ `SalidaCheck` (crates/tc2/src/hallazgos/ronda.rs:89)
- `leer` (crates/tc2/src/hallazgos/orden.rs:454) ~ `leer` (crates/tc2/src/config/mod.rs:476), `leer` (crates/tc2/src/estado/dueno.rs:100), `leer` (crates/tc2/src/estado/frescura.rs:211) y 33 mas
- `Modo` (crates/tc2/src/revision/mod.rs:105) ~ `Modo` (crates/tc2/src/hallazgos/ronda.rs:17), `Modo` (crates/tc2/src/instalacion.rs:13), `modo` (crates/tc2/src/instalacion.rs:289) y 3 mas
- `modo` (crates/tc2/src/revision/mod.rs:122) ~ `Modo` (crates/tc2/src/hallazgos/ronda.rs:17), `Modo` (crates/tc2/src/instalacion.rs:13), `modo` (crates/tc2/src/instalacion.rs:289) y 3 mas
- `revision_en` (crates/tc2/src/revision/mod.rs:162) ~ `revision_de` (crates/tc2/src/metricas/fuente.rs:189), `revision_ia` (crates/tc2/src/revision/mod.rs:174), `revision_con` (crates/tc2/src/seleccion/mod.rs:519)
- `paso` (crates/tc2/src/revision/mod.rs:369) ~ `paso` (.github/scripts/primera-tarea.sh:147), `Paso` (crates/tc2/src/auto/fase.rs:44), `paso` (crates/tc2/src/auto/mod.rs:169) y 13 mas
- `informe_de` (crates/tc2/src/revision/mod.rs:629) ~ `informe_de` (crates/tc2/src/siguiente.rs:116), `informes_de` (crates/tc2/src/metricas/mod.rs:278)
- `guardar` (crates/tc2/src/revision/mod.rs:643) ~ `guardar` (crates/tc2/src/confianza/mod.rs:313), `guardar` (crates/tc2/src/estado/dueno.rs:28), `guardar` (crates/tc2/src/estado/pendientes.rs:99) y 4 mas

### Posible duplicacion dentro de la tarea

Definiciones nuevas parecidas entre si: la misma tarea puede estar escribiendo dos veces lo mismo.

- `Modo` (crates/tc2/src/revision/mod.rs:105) ~ `modo` (crates/tc2/src/revision/mod.rs:122)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `texto` (crates/tc2/src/hallazgos/mod.rs:1609) ~ `motivo` (crates/tc2/src/desinstalar/texto.rs:40): 100 %
- `texto` (crates/tc2/src/hallazgos/mod.rs:1609) ~ `texto` (crates/tc2/src/inventario.rs:65): 100 %
- `texto` (crates/tc2/src/hallazgos/mod.rs:1609) ~ `nombre` (crates/tc2/src/plan/operacion.rs:76): 100 %
- `texto` (crates/tc2/src/hallazgos/mod.rs:1609) ~ `nombre` (crates/tc2/src/plataforma/mod.rs:60): 100 %
- `texto` (crates/tc2/src/hallazgos/mod.rs:1609) ~ `titulo` (crates/tc2/src/plataforma/mod.rs:68): 100 %
- `falta` (crates/tc2/src/config/mod.rs:600) ~ `es_rojo` (crates/tc2/src/verificacion/ejecutar.rs:336): 96 %
- `texto` (crates/tc2/src/hallazgos/mod.rs:1609) ~ `orden` (crates/tc2/src/migrar/aplicar.rs:359): 96 %
- `texto` (crates/tc2/src/hallazgos/mod.rs:1609) ~ `texto` (crates/tc2/src/verificacion/informe.rs:30): 96 %
- `texto` (crates/tc2/src/hallazgos/mod.rs:1609) ~ `nombre` (crates/tc2/tests/identidad.rs:40): 96 %
- `texto` (crates/tc2/src/hallazgos/mod.rs:1609) ~ `origin` (crates/tc2/tests/identidad.rs:69): 96 %
- ... y 3 mas

