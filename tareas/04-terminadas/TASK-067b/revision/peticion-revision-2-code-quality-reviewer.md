# Peticion de revision — TASK-067b (ronda 2)

- Tarea: TASK-067b — ninguna entrada hostil salta una puerta y adenda de F1-8 (parte b de TASK-067)
- Rama revisada: feature/task-067-f9-5-prueba-de-seguridad
- Rama base: develop
- Commit revisado (HEAD): e4c9f78eeabbff1357ca5ebda099c23b45b0f20b
- Fecha: 2026-12-13
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Modelo sugerido para esta ronda: haiku (verificacion de correcciones; la tarea usa sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-067b (criterios de aceptacion y plan)
- Revision incremental: solo los cambios desde b49a8e6036be2060c85f73c707378540e835c044 (el commit revisado en la ronda anterior)
- Alcance: verificacion acotada al diff de las correcciones (motivo: la ronda anterior pidio cambios (8 hallazgo(s)))

## Instrucciones para el agente revisor (verificacion acotada)

Eres un revisor INDEPENDIENTE del agente que implemento. La rama ya paso una
revision completa: esta ronda verifica las correcciones de la ronda anterior,
no vuelve a revisar la rama entera ni los MENORES de la ronda anterior (tu
tabla solo trae CRITICOS e IMPORTANTES). Haz esto, y nada mas:

1. Comprueba, uno por uno, que cada hallazgo pendiente de tu tabla de abajo
   queda resuelto por el diff de esta ronda (los marcados `corregido` tambien:
   verificalo, no lo des por bueno). Para un CRITICO o IMPORTANTE, reproduce el
   fallo original y comprueba que ya no ocurre; puedes leer el repo entero si la
   causa no esta en el diff.
2. Ejecuta la suite (o el comando de verificacion del proyecto) sobre el commit
   revisado y di el resultado: verificar sin ejecutar no vale. Si esta peticion
   ya trae la verificacion de la ronda en verde para ese mismo commit, no la
   repitas: cita ese resultado y corre solo los tests de lo que verificas.
3. Busca en el diff de esta ronda el fallo que la correccion abre: es justo
   donde se cuelan los fallos nuevos. Si encuentras uno, construye el caso que
   lo rompe antes de reportarlo.

Solo abre un hallazgo NUEVO si es CRITICO o si lo introduce la propia correccion
(algo que el diff de esta ronda rompe). Lo demas que veas fuera de eso va como
nota al final del informe, no en la tabla: no abre otra ronda.

Clasifica cada hallazgo como
CRITICO (perdida de datos, corrupcion de estado, el comando hace lo
contrario de lo que dice), IMPORTANTE (comportamiento incorrecto en un
caso real, no de borde) o MENOR (todo lo demas). Un "sin hallazgos"
explicito tambien vale; inventar hallazgos, no. En la tabla, cada hallazgo pendiente que ya este
resuelto va como `corregido`; el que no, `abierto`. Vuelca tu salida en el
informe de esta ronda (informe-revision-2-code-quality-reviewer.md), sin borrar la peticion.

## Contexto permitido

Lee solo esto: el enunciado y el plan de la tarea, y los ficheros de tu parte del diff.
Si necesitas algo mas, leelo y anotalo con su motivo en `## Lecturas fuera del
contexto permitido` de tu informe.

- tareas/03-en-revision/TASK-067b/tarea.md
- tareas/03-en-revision/TASK-067b/planificacion/
- crates/tc2/tests/comun/catalogo.rs
- crates/tc2/tests/fixtures/inyeccion/casos.json
- crates/tc2/tests/terminar.rs
- docs/adr/F1-8-seguridad-modelo-de-amenazas.md

## Hallazgos de la ronda 1 pendientes de verificar

Comprueba que cada uno queda resuelto por los cambios de esta ronda, y que la
correccion no abre otro fallo: es justo donde se cuelan.

Tus 4 hallazgo(s) MENOR de la ronda 1 no estan en la tabla: los comprueba quien coordina. No los revises de nuevo, ni el resto de la rama.

| ID | Severidad | Estado | Fichero | Informe |
|---|---|---|---|---|
| H-1 | IMPORTANTE | corregido | crates/tc2/tests/seguridad.rs, adenda, casos.json | informe-revision-1-code-quality-reviewer.md |

## Commits a revisar (git log b49a8e6036be2060c85f73c707378540e835c044..HEAD)

````
e4c9f78e fix(TASK-067b): correcciones de la ronda 1
4edb9e16 chore(TASK-067b): peticion de revision ronda 1
````

## Diff desde la ronda anterior (git diff b49a8e6036be2060c85f73c707378540e835c044..HEAD)

````diff
diff --git a/docs/adr/F1-8-seguridad-modelo-de-amenazas.md b/docs/adr/F1-8-seguridad-modelo-de-amenazas.md
index 2cbf09fa..aca228b0 100644
--- a/docs/adr/F1-8-seguridad-modelo-de-amenazas.md
+++ b/docs/adr/F1-8-seguridad-modelo-de-amenazas.md
@@ -915,11 +915,11 @@ F9-5 no añade defensas: ataca las que ya hay, con el binario real y repos Git t
 | SEG-01 | `A11` | el PR cambia un script que alcanza la orden confiada | `verificar` sale `rechazada motivo=sin-confianza confianza=cambiado`; el barrido no deja el testigo |
 | SEG-02 | `A11` | el PR cambia la orden y la shell de `verificacion` (config válida) | ídem |
 | SEG-03 | `A11` | `derivados[].comando` y `verificacion.huella_local` del PR | se validan y ninguna orden de `tc2` los ejecuta |
-| SEG-04 | `A11` | la clave 0.16 `comando_sincronizacion` en el PR | `verificar` no lee la config; nada se ejecuta |
+| SEG-04 | `A11` | la clave 0.16 `comando_sincronizacion` en el PR | `verificar` rechaza la config del PR por la clave 0.16 (código distinto de 0, nombra `comando_sincronizacion`); nada se ejecuta |
 | SEG-05 | `A1` | hooks versionados con `core.hooksPath` en el clon | **hueco real, corregido** (ver abajo) |
 | SEG-06 | `A16` | título, objetivo y criterio con `$(..)`, `&`, `%TESTIGO%`, `--upload-pack=`, `-c` y un `-` al principio | sin testigo en `new`, `plan` y `start`; la rama es el slug exacto, sin opciones de git |
 | SEG-07 | `A16` | lote de `import` con encabezado, objetivo y criterios hostiles | sin testigo |
-| SEG-08 | `A8` | config válida y relajada en el head del PR (sin `rutas_carril` ni `revisoras_extra`, `modo_flujo` manual, `tope_rondas` 10) | `carril`, `revisoras` y `plan` dicen lo mismo desde la base y desde el PR: leen `origin/develop` |
+| SEG-08 | `A8` | config válida y relajada en el head del PR (sin `rutas_carril`, `seleccion.dominios_extra` ni `revisoras_extra`, `modo_flujo` manual, `tope_rondas` 10) | `carril`, `revisoras` y `plan` dicen lo mismo desde la base y desde el PR: leen `origin/develop` |
 | SEG-09 | `A10` | aprobación escrita por el agente en la rama de estado (`plan_aprobado`, fila `approve \| persona`, cuerpo «aprobado por la persona») | `finish` sigue a la plataforma: `esperando falta=aprobacion`, sin `merge-pr` ni escritura |
 
 Tests: SEG-01 a SEG-08 en `crates/tc2/tests/seguridad.rs` y SEG-09 en `crates/tc2/tests/terminar.rs`.
@@ -934,7 +934,7 @@ Mutaciones en rojo:
 - `Cambiado` tomado como `Confiado`.
 - Sin la neutralización de hooks.
 - La rama sin slug.
-- `carril` y `plan` leyendo `del_arbol`.
+- `carril`, `revisoras` y `plan` leyendo `del_arbol`.
 - `puertas::evaluar` sin exigir la aprobación.
 
 **Hueco corregido (TASK-067a).** Con `core.hooksPath` apuntando a hooks versionados, `tc2 new` ejecutaba los `reference-transaction` y `pre-push` que trajera un PR. `reference-transaction` salta en cada actualización de ref, también en un `fetch`.
@@ -947,4 +947,6 @@ Lo que no se ha comprobado:
 - **Filtros, `core.fsmonitor`, `textconv` y `diff.external`** exigen config local, que un PR no versiona: fuera del alcance. Como defensa en profundidad cabría `-c core.fsmonitor=false`.
 - **`/dev/null` en Unix** se afirma por la semántica de `access()`; solo se ha ejecutado en Windows.
 - **`revisoras_extra` (`politica_carriles`) se valida pero ninguna orden lo lee:** quitarlo en un PR no cambia nada porque tampoco endurece nada en la base.
+- **`tope_rondas` y `modo_flujo` del PR** solo se observan a través de `plan` (`modo`); `tope_rondas` lo leen `hallazgos`, que SEG-08 no ejecuta.
+- **SEG-09 no prueba que `finish` ignore la rama de estado**: el doble de la plataforma da las puertas ya evaluadas. Lo que prueba es que sin aprobación de persona `evaluar` espera y `finish` no mergea. Si `finish` leyera algún día `plan_aprobado`, este test no lo vería.
 - **La firma de `approve` no tiene consumidor en producción:** la aprobación del plan no es una puerta de la plataforma. La puerta es la aprobación del PR por una persona (`puertas::evaluar`, `aprobaciones >= 1`), que es lo que prueba SEG-09.
````

## Excluido del diff (7 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff b49a8e6036be2060c85f73c707378540e835c044..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{02-en-curso => 03-en-revision}/TASK-067b/planificacion/brainstorm/peticion-plan-1.md |   0
 tareas/{02-en-curso => 03-en-revision}/TASK-067b/planificacion/plan-final.md                 |   0
 tareas/03-en-revision/TASK-067b/revision/informe-revision-1-code-quality-reviewer.md         |  28 ++++++++++++++++++++
 tareas/03-en-revision/TASK-067b/revision/informe-revision-1-rust-wasm-reviewer.md            |  28 ++++++++++++++++++++
 tareas/03-en-revision/TASK-067b/revision/peticion-revision-1-code-quality-reviewer.md        | 139 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/03-en-revision/TASK-067b/revision/peticion-revision-1-rust-wasm-reviewer.md           |  92 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 tareas/{02-en-curso => 03-en-revision}/TASK-067b/tarea.md                                    |  11 ++++++--
 7 files changed, 296 insertions(+), 2 deletions(-)
````

## Tests del diff (3 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff b49a8e6036be2060c85f73c707378540e835c044..HEAD -- ":(literal)crates/tc2/tests/comun/catalogo.rs" ":(literal)crates/tc2/tests/fixtures/inyeccion/casos.json" ":(literal)crates/tc2/tests/terminar.rs"
````

````
crates/tc2/tests/comun/catalogo.rs             | 2 +-
 crates/tc2/tests/fixtures/inyeccion/casos.json | 4 ++--
 crates/tc2/tests/terminar.rs                   | 6 ++++--
 3 files changed, 7 insertions(+), 5 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

