# Peticion de revision — TASK-039 (ronda 1)

- Tarea: TASK-039 — F4-4 Orquestador del modo automatico
- Rama revisada: feature/task-039-f4-4-orquestador-del-modo-automatico
- Rama base: develop
- Commit revisado (HEAD): 40453e1d6cad54901001ab11c3ea60ae687dc4e7
- Fecha: 2026-11-30
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-039 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-039/tarea.md
- tareas/03-en-revision/TASK-039/planificacion/
- docs/adr/F1-10-carriles-y-modo-automatico.md
- plugin/skills/auto/SKILL.md

## Commits a revisar (git log develop..HEAD)

````
40453e1d docs(TASK-039): criterios, resultado y autorrevision
f67b0cc3 feat(TASK-039): orquestador del modo automatico tc2 auto
a14173c4 chore(TASK-039): tarea en curso
````

## Diff de tu dominio (2 fichero(s) de 16; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/docs/adr/F1-10-carriles-y-modo-automatico.md b/docs/adr/F1-10-carriles-y-modo-automatico.md
index d44e8bdf..f5708595 100644
--- a/docs/adr/F1-10-carriles-y-modo-automatico.md
+++ b/docs/adr/F1-10-carriles-y-modo-automatico.md
@@ -761,3 +761,52 @@ Evidencia: `crates/tc2/tests/aprobar.rs` y los unitarios de
   verde, la ronda no sube): los MENORES no gastan ronda. Una `ligera` no
   sirve de base del diff siguiente y no se encadena con otra: lo que entró
   en ella lo ve el modelo en la ronda siguiente.
+
+## Adenda (F4-4, TASK-039) — el orquestador `tc2 auto`
+
+`carril::{politica, minimo, efectivo, accion}` (`crates/tc2/src/carril.rs`)
+son el núcleo de la decisión 1, sin E/S; `tc2 auto [--json] TASK-NNN`
+(`crates/tc2/src/auto/`) los usa y no decide ninguna parada por su cuenta.
+Lo que el plan de TASK-039 dejó a la implementación, o fija de otra forma:
+
+- **Un paso por llamada, sin estado propio**: la fase se deduce cada vez
+  del estado real (`estado:`, `plan-final.md` frente al esqueleto, worktree
+  y ficheros de la rama). Ejecuta `plan`, `start` o `review` con las mismas
+  funciones que las órdenes sueltas, delega o para.
+- **Contrato** (D3 de TASK-039): no hay resultado nuevo. Delegar es
+  `esperando` con `delegar=diseno|implementacion|correccion agente= modelo=`
+  y lo que leer (`peticion=`, `plan=` + `worktree=`, `informe=`), con los
+  valores de `roles.*` que anotó `plan` (RR-17, sin recalcular; sin ellos,
+  `sin-roles`). Esperar el check es `esperando accion=continuar
+  motivo=revision-ia-pendiente`. Una parada de la decisión 6, el tope, la
+  subida de carril, `paradas_extra` o el modo es `esperando
+  accion=detener|preguntar` (espera a la persona); una guarda que falla
+  cerrado (`sin-carril`, `sin-modo-congelado`, `sin-roles`, `worktree-sucio`,
+  `sin-revisor`, `revision-ia-sin-leer`, `hallazgos-sin-leer`,
+  `hallazgos-incompleta`, `sin-fila`) es `rechazada`; una orden interna que
+  falla sale con su resultado y `paso=`, y un fallo del entorno (error, sin
+  red, reintentos agotados) con `motivo=entorno-no-responde`, sin gastar
+  ronda. Ninguna guarda devuelve `continuar`.
+- **Fin del trabajo delegado** (D2): implementación hecha = la rama cambia
+  ficheros frente a `develop`; un worktree con cambios sin guardar (también
+  sin seguimiento) para con `worktree-sucio`, nunca `git add` (RF-23).
+- **Modo congelado por tc2**: una fila `plan` solo congela si su versión es
+  de tc2 (la del binario o una 2.x o mayor); la de taskctl de la 0.16
+  (`0.16.1`, `0.20.0`) no, aunque diga `automatico`. Las filas de `start`,
+  `review`, `descartar`, `pausa`, `liberar`... llevan ese modo (antes,
+  `manual` fijo) y el `decidido_por` de quien lanza.
+- **Delegar no es una fase**: `accion` se consulta antes de cada orden
+  (`plan`, `start`, `review`), en `approve` y `merge-pr` y antes de delegar
+  una corrección (ronda siguiente frente al tope; un `tope` del revisor es
+  la misma parada). Con `paradas_extra` o en `manual`, `auto` para cada vez
+  que llega a esa fase: la persona la lanza con la orden suelta.
+- **`Politica` lleva las columnas que usa el orquestador** (base, roles
+  mínimos, plan, perfil, aprobaciones, paradas, lote); revisoras y checks
+  los añade F6 con el check `carril`.
+
+Evidencia: `crates/tc2/tests/auto.rs` (una tarea fix de `planificada` a
+`detener motivo=merge-pr` con una ronda rojo → verde, con agente y revisor
+dobles; `sin-revisor` y un fallo del entorno), los unitarios de
+`carril.rs` (`accion_nunca_continua_en_las_paradas_fijas`, tabla carril ×
+tipo × base × modo × configuración × ronda × fase) y de `auto/fase.rs`. No
+verificado con el modelo real.
\ No newline at end of file
diff --git a/plugin/skills/auto/SKILL.md b/plugin/skills/auto/SKILL.md
new file mode 100644
index 00000000..33958f99
--- /dev/null
+++ b/plugin/skills/auto/SKILL.md
@@ -0,0 +1,34 @@
+---
+name: auto
+description: Modo automatico de TaskCodeTwo (F4-4). Lleva una tarea TASK-NNN por plan, start, implementacion, review y correcciones repitiendo `tc2 auto` y para en las puertas del carril. Se invoca como /auto TASK-NNN.
+---
+
+# Modo automatico: `tc2 auto` en bucle
+
+Esta skill es un atajo: solo repite `tc2 auto --json TASK-NNN` y hace lo que
+dice la linea. No decide ninguna fase ni ninguna parada; las decide el CLI
+(`carril::accion`, F1-10). Las ordenes sueltas (`tc2 plan`, `tc2 start`,
+`tc2 review`) siguen siendo el camino de siempre.
+
+## Bucle
+
+1. Lanza `tc2 auto --json TASK-NNN` y lee solo esa linea JSON: no copies
+   diffs ni informes a la conversacion (los detalles estan en los ficheros
+   de la tarea).
+2. Segun `claves`:
+   - `accion=continuar` y `delegar=diseno`: lanza el agente `agente` con el
+     modelo `modelo` sobre las peticiones de `peticion` (en la rama de
+     estado) y publica su respuesta con
+     `tc2 plan guardar TASK-NNN plan-final.md <fichero fuera del repo>`.
+   - `accion=continuar` y `delegar=implementacion` o `delegar=correccion`:
+     implementa (o corrige lo de `informe`) en `worktree`, con el modelo
+     `modelo`, y haz commit de tus ficheros con `tc2 guardar`. Nunca
+     `git add -A`: un worktree con cambios sin guardar para el bucle.
+   - `accion=continuar` y `motivo=revision-ia-pendiente`: espera unos
+     minutos (el check corre en CI) y repite.
+   - `accion=continuar` sin `delegar`: repite.
+   - `accion=detener` o `accion=preguntar`: para y dile a la persona
+     `fase`, `motivo` y, si hay, `pr`. `motivo=merge-pr` es «PR listo»: el
+     merge lo hace la persona (`finish`).
+3. Nunca lances `approve`, `finish`, `gh pr merge` ni nada que integre: son
+   puertas de la persona en cualquier modo.
````

## Excluido del diff (8 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-039/tarea.md                                                                        | 42 ------------------------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-039/planificacion/brainstorm/peticion-brainstorm-arquitectura-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-039/planificacion/brainstorm/peticion-brainstorm-riesgos-1.md      |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-039/planificacion/brainstorm/peticion-unificador-1.md              |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-039/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md   |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-039/planificacion/brainstorm/salida-brainstorm-riesgos-1.md        |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-039/planificacion/plan-final.md                                    |  0
 tareas/02-en-curso/TASK-039/tarea.md                                                                         | 76 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 8 files changed, 76 insertions(+), 42 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `nombre` (crates/tc2/src/auto/fase.rs:24) ~ `nombre` (crates/tc2/src/alta.rs:402), `nombre` (crates/tc2/src/carril.rs:36), `nombre` (crates/tc2/src/carril.rs:142) y 45 mas
- `fase` (crates/tc2/src/auto/fase.rs:33) ~ `fase` (crates/tc2/src/ciclo/operacion.rs:178), `fase` (crates/tc2/src/estimacion/estimar.rs:71), `Fase` (crates/tc2/src/estimacion/estimar.rs:221) y 2 mas
- `Paso` (crates/tc2/src/auto/fase.rs:44) ~ `paso` (crates/tc2/src/estado/montaje.rs:161), `Paso` (crates/tc2/src/estimacion/real.rs:32), `paso` (crates/tc2/src/estimacion/real.rs:243) y 6 mas
- `fase_de` (crates/tc2/src/auto/fase.rs:107) ~ `fase_de` (crates/tc2/src/progreso/calculo.rs:27), `base_de` (crates/tc2/src/toma/mod.rs:247)
- `fila` (crates/tc2/src/auto/fase.rs:247) ~ `fila` (crates/tc2/src/ciclo/operacion.rs:253), `Fila` (crates/tc2/src/doctor/capacidades.rs:49), `fila` (crates/tc2/src/estado/prueba.rs:68) y 6 mas
- `orden` (crates/tc2/src/auto/mod.rs:72) ~ `orden` (crates/tc2/src/actualizar_cli.rs:138), `orden` (crates/tc2/src/confianza/mod.rs:294), `orden` (crates/tc2/src/desinstalar/mod.rs:478) y 17 mas
- `linea` (crates/tc2/src/auto/mod.rs:102) ~ `linea` (crates/tc2/src/contrato.rs:153), `linea` (crates/tc2/src/desinstalar/mod.rs:214), `linea` (crates/tc2/src/doctor/mod.rs:116) y 16 mas
- `fallo` (crates/tc2/src/auto/mod.rs:136) ~ `fallo` (.github/scripts/comprobar-repo.sh:20), `Fallo` (crates/tc2/src/descarga.rs:97), `Fallo` (crates/tc2/src/estado/transaccion.rs:34) y 5 mas
- `paso` (crates/tc2/src/auto/mod.rs:163) ~ `paso` (crates/tc2/src/estado/montaje.rs:161), `Paso` (crates/tc2/src/estimacion/real.rs:32), `paso` (crates/tc2/src/estimacion/real.rs:243) y 6 mas
- `Ctx` (crates/tc2/src/auto/mod.rs:263) ~ `Ctx` (xtask/src/workflows.rs:2477)
- `fase` (crates/tc2/src/auto/mod.rs:300) ~ `fase` (crates/tc2/src/ciclo/operacion.rs:178), `fase` (crates/tc2/src/estimacion/estimar.rs:71), `Fase` (crates/tc2/src/estimacion/estimar.rs:221) y 2 mas
- `review` (crates/tc2/src/auto/mod.rs:324) ~ `review` (crates/tc2/tests/plataforma.rs:566), `review` (crates/tc2/tests/revision.rs:160)
- `Fase` (crates/tc2/src/carril.rs:163) ~ `fase` (crates/tc2/src/ciclo/operacion.rs:178), `fase` (crates/tc2/src/estimacion/estimar.rs:71), `Fase` (crates/tc2/src/estimacion/estimar.rs:221) y 2 mas
- `nombre` (crates/tc2/src/carril.rs:190) ~ `nombre` (crates/tc2/src/alta.rs:402), `nombre` (crates/tc2/src/ciclo/liberar.rs:221), `nombre` (crates/tc2/src/ciclo/liberar.rs:298) y 43 mas
- `desde` (crates/tc2/src/carril.rs:202) ~ `desde` (crates/tc2/src/hallazgos/orden.rs:681)
- ... y 11 mas (tope 15)

### Posible duplicacion dentro de la tarea

Definiciones nuevas parecidas entre si: la misma tarea puede estar escribiendo dos veces lo mismo.

- `nombre` (crates/tc2/src/auto/fase.rs:24) ~ `nombre` (crates/tc2/src/carril.rs:190)
- `fase` (crates/tc2/src/auto/fase.rs:33) ~ `fase` (crates/tc2/src/auto/mod.rs:300)
- `fase` (crates/tc2/src/auto/fase.rs:33) ~ `Fase` (crates/tc2/src/carril.rs:163)
- `Paso` (crates/tc2/src/auto/fase.rs:44) ~ `paso` (crates/tc2/src/auto/mod.rs:163)
- `fase` (crates/tc2/src/auto/mod.rs:300) ~ `Fase` (crates/tc2/src/carril.rs:163)
- `desde` (crates/tc2/src/carril.rs:202) ~ `desde` (crates/tc2/src/config/mod.rs:307)
- `Accion` (crates/tc2/src/carril.rs:209) ~ `accion` (crates/tc2/src/carril.rs:447)
- `Politica` (crates/tc2/src/carril.rs:233) ~ `politica` (crates/tc2/src/carril.rs:319)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `nombre` (crates/tc2/src/auto/fase.rs:24) ~ `texto` (crates/tc2/src/actualizar_cli.rs:444): 100 %
- `nombre` (crates/tc2/src/auto/fase.rs:24) ~ `nombre` (crates/tc2/src/confianza/mod.rs:61): 100 %
- `nombre` (crates/tc2/src/auto/fase.rs:24) ~ `nombre` (crates/tc2/src/config/mod.rs:298): 100 %
- `nombre` (crates/tc2/src/auto/fase.rs:24) ~ `texto` (crates/tc2/src/hallazgos/mod.rs:167): 100 %
- `nombre` (crates/tc2/src/auto/fase.rs:24) ~ `texto` (crates/tc2/src/hallazgos/mod.rs:236): 100 %
- `nombre` (crates/tc2/src/auto/fase.rs:24) ~ `nombre` (crates/tc2/src/plataforma/credenciales.rs:32): 100 %
- `nombre` (crates/tc2/src/auto/fase.rs:24) ~ `variable` (crates/tc2/src/plataforma/credenciales.rs:41): 100 %
- `nombre` (crates/tc2/src/auto/fase.rs:24) ~ `nombre` (crates/tc2/src/plataforma/http.rs:54): 100 %
- `nombre` (crates/tc2/src/auto/fase.rs:24) ~ `nombre` (crates/tc2/src/plataforma/mod.rs:255): 100 %
- `nombre` (crates/tc2/src/auto/fase.rs:24) ~ `texto` (crates/tc2/src/recursos.rs:105): 100 %
- ... y 19 mas

