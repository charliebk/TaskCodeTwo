# Peticion de revision — TASK-086 (ronda 1)

- Tarea: TASK-086 — F4-7 taskctl lote: secuencia de tareas sin preguntas
- Rama revisada: feature/task-086-f4-7-taskctl-lote-secuencia-de-tareas-si
- Rama base: develop
- Commit revisado (HEAD): c31ec7a2fcd1f00135adbbca9dbe8f78247e069d
- Fecha: 2026-11-30
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-086 (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-086/tarea.md
- tareas/03-en-revision/TASK-086/planificacion/
- docs/adr/F1-16-lotes-desatendidos.md
- plugin/skills/auto/SKILL.md

## Commits a revisar (git log develop..HEAD)

````
c31ec7a2 docs(TASK-086): criterios, resultado y autorrevision
71893bc4 feat(TASK-086): tc2 lote, secuencia de tareas sin preguntas
afe07082 chore(TASK-086): tarea en curso
````

## Diff de tu dominio (2 fichero(s) de 38; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/docs/adr/F1-16-lotes-desatendidos.md b/docs/adr/F1-16-lotes-desatendidos.md
index b2de225b..12089bd7 100644
--- a/docs/adr/F1-16-lotes-desatendidos.md
+++ b/docs/adr/F1-16-lotes-desatendidos.md
@@ -943,3 +943,71 @@ taskcodetwo/tareas: lotes/noche-173-210.yml (diario), tareas/TASK-NNN/tarea.md (
   ronda extra la decide la persona por la mañana. Si el agente la escribiera,
   solo ganaría rondas (tokens), no saltaría ninguna puerta: la aprobación de
   la persona sigue siendo obligatoria.
+
+## Adenda (F4-7, TASK-086) — `tc2 lote` como adaptador del paso de `auto`
+
+Lo que implementa TASK-086 de este ADR y lo que se aparta de él (decisiones
+D1a a D6a del plan de la tarea):
+
+- **Un paso por llamada (D1a; diverge de la decisión 3).** `tc2 lote
+  <TASK-a..TASK-b | lista> --nombre <n>` no lanza el agente: como `tc2 auto`
+  (D3 de TASK-039), cada llamada lee los hechos (rama de estado, diario y
+  primer padre de `lote/<n>`), hace un paso y, si toca trabajo de un agente,
+  sale `accion=continuar delegar=... tarea=TASK-NNN`. Quien llama (la skill
+  `auto`, o un doble en los tests) repite mientras diga `continuar`. Que el
+  agente corra **sin stdin** es de la skill, no del CLI; el commit con
+  trailers por el CLI y `escritura-no-declarada` van con el lanzador (D5a).
+- **La base vive en la tarea (D2a).** Clave nueva opcional `base:
+  "lote/<nombre>"` en `tarea.md` (la clave `lote:` ya es la del import,
+  F3-2). La escribe `tc2 lote` al reservar la tarea (evento `empezada`) y la
+  leen `start` (rama desde `origin/lote/<n>`), `review` (PR contra
+  `lote/<n>`), `auto` (fila de la política), el solape y `actualizar-rama`.
+  Es el sitio único de la base (`tarea::base_de`): sustituye a
+  `git::base_de_rama` y `revision::BASE`. `config::BASE` sigue siendo de
+  dónde se lee la configuración (`origin/develop`), no la base de una tarea.
+- **Fila de política de `lote/<n>`.** `carril::politica` con esa base da la
+  fila del carril si su columna «Lote» lo admite (y la tarea no es `release`
+  ni `hotfix`); si no, `carril-no-admitido`.
+- **`integrar-en-lote(pr, sha, tarea)`** en el puerto `Plataforma` (decisión
+  5), con el agente: lee el PR, exige base `lote/<n>` (si no, `rechazada
+  motivo=base-no-es-lote` sin escribir), CAS del `sha` (`head-cambiado`) y
+  merge con el trailer `Tarea: <tarea>` en el mensaje. **Desviación de la
+  firma del plan** (`pr, sha`): lleva la tarea porque el trailer lo escribe
+  el merge de la plataforma. El cuerpo del merge es uno por adaptador
+  (`merge_con`), compartido con `merge-pr`.
+- **Qué para (D3a).** `merge-pr` en verde con el `sha` revisado (nueva clave
+  `sha=` de `review`, que `auto` copia) se integra; cualquier otra parada de
+  `auto` (tope de rondas, subida de carril, vuelve a plan, entorno, guardas)
+  **para el lote** con `etapa=parar` y un evento `parada`. Apartar con el
+  cierre transitivo, presupuesto, `--reanudar` con reconciliación e informe
+  de la mañana son de TASK-087. `planificar` sí deja fuera lo que no entra
+  (riesgo alto, funcionalidad sin firmar, dependencia externa sin terminar,
+  ciclo, ya empezada fuera, de otro lote) con sus dependientes y sigue.
+- **Modo (D4a).** Dentro del lote el modo es `automatico` aunque la tarea
+  congelara `manual` o `semiautomatico` («aceptando las recomendaciones»).
+- **Procedencia acotada (D5a).** Antes de integrar: worktree limpio (lo
+  para `auto`), la rama de la tarea en `origin` en el `sha` revisado
+  (`interferida-rama`) y el CAS de la plataforma (`interferida-cas`). En cada
+  llamada y antes del PR final, el primer padre de `lote/<n>` desde el
+  `desde` del diario: merges con primer padre el anterior, trailer `Tarea:`
+  de una tarea del lote una sola vez, segundo padre el `sha` que el diario
+  anotó y el árbol de `git merge-tree`; lo demás para con
+  `lote-con-commits-ajenos` y no abre el PR final.
+- **Dependencias dentro del lote.** `start` da por cumplida una dependencia
+  que el diario del lote de la tarea anota como `integrada` (la rama sale de
+  `lote/<n>`, que ya la tiene); fuera del lote, la regla de siempre.
+- **Diario.** `lotes/<n>.yml` con `nombre`, `desde`, `tareas` (el manifiesto:
+  si el plan cambia, para con `manifiesto-cambiado`) y los eventos
+  `lanzado`, `empezada`, `integrada` (con `sha` y `pr`), `parada` y
+  `pr-final`, por la transacción de F1-2 (CAS del nombre:
+  `lote-ya-existe`).
+- **D2a de este ADR (A5).** Sin lectura reutilizable en
+  `doctor/capacidades.rs` (suposición del plan que no se cumple): `tc2 lote`
+  se rechaza con `credencial-de-persona` si el entorno trae
+  `TC2_TOKEN_PERSONA` o la App de la persona, con o sin terminal (lo más
+  simple que falla cerrado).
+- **No hecho aquí:** núcleo del manifiesto (hash), `develop-movido-por-agente`,
+  `asignado` al lote, presupuesto, informe y GitLab `.gitlab-ci.yml` en el
+  carril mínimo. Que `verificacion` y `revision-ia` se disparen con base
+  `lote/<n>` sigue siendo de F5-1: sin check, `auto` espera y el lote no
+  integra (falla cerrado).
diff --git a/plugin/skills/auto/SKILL.md b/plugin/skills/auto/SKILL.md
index 33958f99..39b557f9 100644
--- a/plugin/skills/auto/SKILL.md
+++ b/plugin/skills/auto/SKILL.md
@@ -1,6 +1,6 @@
 ---
 name: auto
-description: Modo automatico de TaskCodeTwo (F4-4). Lleva una tarea TASK-NNN por plan, start, implementacion, review y correcciones repitiendo `tc2 auto` y para en las puertas del carril. Se invoca como /auto TASK-NNN.
+description: Modo automatico de TaskCodeTwo (F4-4) y lotes (F4-7). Lleva una tarea TASK-NNN por plan, start, implementacion, review y correcciones repitiendo `tc2 auto`, o una secuencia de tareas sin preguntas repitiendo `tc2 lote`, y para en las puertas. Se invoca como /auto TASK-NNN o /auto lote TASK-a..TASK-b --nombre <n>.
 ---
 
 # Modo automatico: `tc2 auto` en bucle
@@ -32,3 +32,22 @@ dice la linea. No decide ninguna fase ni ninguna parada; las decide el CLI
      merge lo hace la persona (`finish`).
 3. Nunca lances `approve`, `finish`, `gh pr merge` ni nada que integre: son
    puertas de la persona en cualquier modo.
+
+## Lote: `tc2 lote` en bucle (F4-7)
+
+Para una secuencia de tareas sin preguntas (`/auto lote TASK-a..TASK-b
+--nombre <n>`, o una lista de IDs) el bucle es el mismo con
+`tc2 lote --json <TASK-a..TASK-b | lista> --nombre <n>`:
+
+- La linea trae `etapa=` y, cuando toca una tarea, `tarea=TASK-NNN`: lo que
+  delegues (`delegar=`) es sobre esa tarea, igual que arriba.
+- `accion=continuar` sin `delegar` (`crear-rama-lote`, `reservar`,
+  `integrar`, una orden ejecutada o `revision-ia-pendiente`): repite.
+- `etapa=final` o `etapa=fin` con `motivo=merge-pr`: el lote termino y su
+  unico PR (`pr`) contra `develop` espera a la persona.
+- `etapa=parar`: el lote para; dile a la persona `tarea`, `motivo` y `pr`.
+  Nunca lo arregles saltandote la parada.
+- El CLI rechaza el lote si el entorno trae la credencial de la persona
+  (`TC2_TOKEN_PERSONA`): lanzalo en una sesion sin ella. Lanza los agentes
+  sin entrada por teclado (sin stdin): nadie escribe en el lote mientras
+  trabaja.
\ No newline at end of file
````

## Excluido del diff (4 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-086/tarea.md                                                     | 48 ------------------------------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-086/planificacion/brainstorm/peticion-plan-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-086/planificacion/plan-final.md                 |  0
 tareas/02-en-curso/TASK-086/tarea.md                                                      | 83 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 4 files changed, 83 insertions(+), 48 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

### Posible duplicacion con lo que ya existia

Definiciones nuevas con nombre igual o parecido a otra de la rama base. Mira si hacen lo mismo con pequenas diferencias (duplicacion real = IMPORTANTE).

- `paso` (crates/tc2/src/auto/mod.rs:171) ~ `Paso` (crates/tc2/src/auto/fase.rs:44), `paso` (crates/tc2/src/estado/montaje.rs:161), `Paso` (crates/tc2/src/estimacion/real.rs:32) y 7 mas
- `actualizar` (crates/tc2/src/git/remoto.rs:449) ~ `actualizar` (crates/tc2/src/actualizar_cli.rs:215)
- `ruta` (crates/tc2/src/lote/diario.rs:24) ~ `ruta` (crates/tc2/src/estado/frescura.rs:205), `ruta` (crates/tc2/src/hallazgos/orden.rs:128), `ruta` (crates/tc2/src/identidad.rs:221) y 6 mas
- `Evento` (crates/tc2/src/lote/diario.rs:31) ~ `Eventos` (crates/tc2/src/estimacion/real.rs:41), `eventos` (crates/tc2/src/estimacion/real.rs:126), `eventos` (xtask/src/workflows.rs:385)
- `nuevo` (crates/tc2/src/lote/diario.rs:52) ~ `nueva` (crates/tc2/src/alta.rs:54), `nueva` (crates/tc2/src/alta.rs:323), `nueva` (crates/tc2/src/ciclo/liberar.rs:83) y 55 mas
- `clave` (crates/tc2/src/lote/diario.rs:70) ~ `Clase` (crates/distribucion/src/lib.rs:269), `Clase` (crates/tc2/src/hallazgos/mod.rs:180), `clave` (crates/tc2/src/i18n/mod.rs:142) y 7 mas
- `de_texto` (crates/tc2/src/lote/diario.rs:97) ~ `de_texto` (crates/tc2/src/recursos.rs:114)
- `texto` (crates/tc2/src/lote/diario.rs:102) ~ `texto` (crates/tc2/src/actualizar_cli.rs:444), `texto` (crates/tc2/src/config/claves.rs:99), `texto` (crates/tc2/src/config/claves.rs:180) y 37 mas
- `json` (crates/tc2/src/lote/diario.rs:139) ~ `json` (crates/tc2/src/contrato.rs:172), `json` (crates/tc2/src/contrato.rs:300), `json` (crates/tc2/src/desinstalar/mod.rs:219) y 10 mas
- `leer` (crates/tc2/src/lote/diario.rs:156) ~ `leer` (crates/tc2/src/config/mod.rs:470), `leer` (crates/tc2/src/estado/dueno.rs:100), `leer` (crates/tc2/src/estado/frescura.rs:211) y 26 mas
- `Lanzar` (crates/tc2/src/lote/diario.rs:193) ~ `lanzar` (.github/scripts/probar-lanzador.sh:52), `lanzar` (crates/tc2/src/git/puerto.rs:539), `lanzar` (crates/tc2/src/plan/plantillas.rs:62) y 6 mas
- `nombre` (crates/tc2/src/lote/diario.rs:213) ~ `nombre` (crates/tc2/src/alta.rs:402), `nombre` (crates/tc2/src/auto/fase.rs:24), `nombre` (crates/tc2/src/carril.rs:39) y 48 mas
- `anotacion` (crates/tc2/src/lote/diario.rs:217) ~ `anotacion` (crates/tc2/src/alta.rs:405), `anotacion` (crates/tc2/src/ciclo/liberar.rs:225), `anotacion` (crates/tc2/src/ciclo/liberar.rs:302) y 28 mas
- `exige_red` (crates/tc2/src/lote/diario.rs:221) ~ `exige_red` (crates/tc2/src/alta.rs:408), `exige_red` (crates/tc2/src/ciclo/liberar.rs:229), `exige_red` (crates/tc2/src/ciclo/liberar.rs:312) y 25 mas
- `aplicar` (crates/tc2/src/lote/diario.rs:226) ~ `aplica` (crates/tc2/src/inventario.rs:779), `aplicar` (crates/tc2/src/alta.rs:412), `aplicar` (crates/tc2/src/ciclo/liberar.rs:234) y 30 mas
- ... y 22 mas (tope 15)

### Posible duplicacion dentro de la tarea

Definiciones nuevas parecidas entre si: la misma tarea puede estar escribiendo dos veces lo mismo.

- `paso` (crates/tc2/src/auto/mod.rs:171) ~ `paso` (crates/tc2/src/lote/mod.rs:249)
- `paso` (crates/tc2/src/auto/mod.rs:171) ~ `Paso` (crates/tc2/src/lote/paso.rs:17)
- `nuevo` (crates/tc2/src/lote/diario.rs:52) ~ `nuevo` (crates/tc2/src/lote/mod.rs:181)
- `integradas` (crates/tc2/src/lote/diario.rs:119) ~ `integradas` (crates/tc2/src/lote/primer_padre.rs:21)
- `integradas` (crates/tc2/src/lote/diario.rs:119) ~ `integradas_en` (crates/tc2/src/lote/diario.rs:173)
- `integradas_en` (crates/tc2/src/lote/diario.rs:173) ~ `integradas` (crates/tc2/src/lote/primer_padre.rs:21)
- `Anotar` (crates/tc2/src/lote/diario.rs:243) ~ `anotar` (crates/tc2/src/lote/mod.rs:320)
- `paso` (crates/tc2/src/lote/mod.rs:249) ~ `Paso` (crates/tc2/src/lote/paso.rs:17)
- `tarea` (crates/tc2/src/lote/mod.rs:370) ~ `tarea` (crates/tc2/src/lote/planificar.rs:127)
- `TrasAuto` (crates/tc2/src/lote/paso.rs:62) ~ `tras_auto` (crates/tc2/src/lote/paso.rs:80)
- `merge_con` (crates/tc2/src/plataforma/github.rs:439) ~ `merge_con` (crates/tc2/src/plataforma/gitlab.rs:571)
- `integrar_en_lote` (crates/tc2/src/plataforma/github.rs:705) ~ `integrar_en_lote` (crates/tc2/src/plataforma/gitlab.rs:826)
- `integrar_en_lote` (crates/tc2/src/plataforma/github.rs:705) ~ `integrar_en_lote` (crates/tc2/src/plataforma/mod.rs:474)
- `integrar_en_lote` (crates/tc2/src/plataforma/gitlab.rs:826) ~ `integrar_en_lote` (crates/tc2/src/plataforma/mod.rs:474)
- `base_de` (crates/tc2/src/tarea/modelo.rs:95) ~ `base_de` (crates/tc2/src/toma/mod.rs:249)

### Posible duplicacion por cuerpo

Definiciones nuevas casi identicas a otra, aunque se llamen distinto (Regla 4D: busca todos los usos y unifica; duplicacion real = IMPORTANTE).

- `diff_tarea` (crates/tc2/src/git/diff.rs:16) ~ `actualizar_principal` (crates/tc2/src/git/remoto.rs:554): 100 %
- `diff_tarea` (crates/tc2/src/git/diff.rs:16) ~ `quitar_worktree` (crates/tc2/src/git/worktree.rs:78): 100 %
- `Diario` (crates/tc2/src/lote/diario.rs:84) ~ `Perfiles` (crates/tc2/src/config/mod.rs:116): 100 %
- `Diario` (crates/tc2/src/lote/diario.rs:84) ~ `Plugin` (crates/tc2/src/inventario.rs:136): 100 %
- `Diario` (crates/tc2/src/lote/diario.rs:84) ~ `Lectura` (crates/tc2/src/inventario.rs:254): 100 %
- `Diario` (crates/tc2/src/lote/diario.rs:84) ~ `Persona` (crates/tc2/src/plataforma/personas.rs:38): 100 %
- `Diario` (crates/tc2/src/lote/diario.rs:84) ~ `FilaSeleccion` (crates/tc2/src/seleccion/tabla.rs:58): 100 %
- `Diario` (crates/tc2/src/lote/diario.rs:84) ~ `EnCurso` (crates/tc2/src/solape.rs:39): 100 %
- `Diario` (crates/tc2/src/lote/diario.rs:84) ~ `Cruce` (crates/tc2/src/solape.rs:97): 100 %
- `args` (crates/tc2/src/lote/mod.rs:486) ~ `rutas` (crates/tc2/src/alta.rs:757): 100 %
- ... y 8 mas

