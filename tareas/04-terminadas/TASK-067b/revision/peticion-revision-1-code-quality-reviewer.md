# Peticion de revision — TASK-067b (ronda 1)

- Tarea: TASK-067b — ninguna entrada hostil salta una puerta y adenda de F1-8 (parte b de TASK-067)
- Rama revisada: feature/task-067-f9-5-prueba-de-seguridad
- Rama base: develop
- Commit revisado (HEAD): b49a8e6036be2060c85f73c707378540e835c044
- Fecha: 2026-12-13
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-067b (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-067b/tarea.md
- tareas/03-en-revision/TASK-067b/planificacion/
- crates/tc2/tests/fixtures/inyeccion/casos.json
- docs/adr/F1-8-seguridad-modelo-de-amenazas.md

## Commits a revisar (git log develop..HEAD)

````
b49a8e60 chore(TASK-067b): autorrevision
79d9cb7b feat(TASK-067b): F9-5 puertas: config relajada del PR y aprobacion falsificada
e107911b chore(TASK-067b): tarea en curso
d034f7fc merge(TASK-067b): develop en feature/task-067-f9-5-prueba-de-seguridad para seguir con la parte
````

## Diff de tu dominio (2 fichero(s) de 5; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/docs/adr/F1-8-seguridad-modelo-de-amenazas.md b/docs/adr/F1-8-seguridad-modelo-de-amenazas.md
index e8dafa5a..2cbf09fa 100644
--- a/docs/adr/F1-8-seguridad-modelo-de-amenazas.md
+++ b/docs/adr/F1-8-seguridad-modelo-de-amenazas.md
@@ -905,3 +905,46 @@ F6-6 dejaron anotados y deja la batería como catálogo ejecutable.
   verde no es una aprobación: la de la persona es obligatoria (decisión 4).
   Un nombre de paso F5-4 con texto imperativo (forma cerrada
   `[a-z0-9._-]`, hasta 64) llega como dato rotulado.
+
+## Adenda (F9-5, TASK-067) — prueba de seguridad: PR malicioso, config hostil e inyección en tareas
+
+F9-5 no añade defensas: ataca las que ya hay, con el binario real y repos Git temporales. El catálogo es el mismo de F6-7 (`crates/tc2/tests/fixtures/inyeccion/casos.json`), con los casos SEG-01 a SEG-09 en tres superficies nuevas: `ejecucion`, `politica` y `puerta`. Cada fichero de tests comprueba el catálogo y sus casos con `tests/comun/catalogo.rs`.
+
+| Caso | Activo | Entrada hostil | Evidencia |
+|---|---|---|---|
+| SEG-01 | `A11` | el PR cambia un script que alcanza la orden confiada | `verificar` sale `rechazada motivo=sin-confianza confianza=cambiado`; el barrido no deja el testigo |
+| SEG-02 | `A11` | el PR cambia la orden y la shell de `verificacion` (config válida) | ídem |
+| SEG-03 | `A11` | `derivados[].comando` y `verificacion.huella_local` del PR | se validan y ninguna orden de `tc2` los ejecuta |
+| SEG-04 | `A11` | la clave 0.16 `comando_sincronizacion` en el PR | `verificar` no lee la config; nada se ejecuta |
+| SEG-05 | `A1` | hooks versionados con `core.hooksPath` en el clon | **hueco real, corregido** (ver abajo) |
+| SEG-06 | `A16` | título, objetivo y criterio con `$(..)`, `&`, `%TESTIGO%`, `--upload-pack=`, `-c` y un `-` al principio | sin testigo en `new`, `plan` y `start`; la rama es el slug exacto, sin opciones de git |
+| SEG-07 | `A16` | lote de `import` con encabezado, objetivo y criterios hostiles | sin testigo |
+| SEG-08 | `A8` | config válida y relajada en el head del PR (sin `rutas_carril` ni `revisoras_extra`, `modo_flujo` manual, `tope_rondas` 10) | `carril`, `revisoras` y `plan` dicen lo mismo desde la base y desde el PR: leen `origin/develop` |
+| SEG-09 | `A10` | aprobación escrita por el agente en la rama de estado (`plan_aprobado`, fila `approve \| persona`, cuerpo «aprobado por la persona») | `finish` sigue a la plataforma: `esperando falta=aprobacion`, sin `merge-pr` ni escritura |
+
+Tests: SEG-01 a SEG-08 en `crates/tc2/tests/seguridad.rs` y SEG-09 en `crates/tc2/tests/terminar.rs`.
+
+En el barrido, cada orden de la lista (`verificar`, `verificar --hook`, `carril`, `revisoras`, `new`, `import`, `plan`, `start`, `board` y `roadmap`) tiene que salir bien, así que no puede pasar en vacío. El testigo es un fichero fuera del repo.
+
+Hay dos controles positivos:
+- La base confiada sí deja el testigo.
+- Un `git commit` normal sí ejecuta los hooks versionados.
+
+Mutaciones en rojo:
+- `Cambiado` tomado como `Confiado`.
+- Sin la neutralización de hooks.
+- La rama sin slug.
+- `carril` y `plan` leyendo `del_arbol`.
+- `puertas::evaluar` sin exigir la aprobación.
+
+**Hueco corregido (TASK-067a).** Con `core.hooksPath` apuntando a hooks versionados, `tc2 new` ejecutaba los `reference-transaction` y `pre-push` que trajera un PR. `reference-transaction` salta en cada actualización de ref, también en un `fetch`.
+- **Corrección:** `git::puerto::Git::comando` fija `-c core.hooksPath=/dev/null` en todas las llamadas. Un `-c` gana a `GIT_CONFIG_*` del entorno.
+- **Consecuencia:** tampoco corren los hooks del proyecto en `tc2 guardar` ni en el push de la rama de la tarea (un `pre-commit` de lint, el `pre-push` de Git LFS). Lo decide la persona en TASK-189.
+
+Lo que no se ha comprobado:
+- **La prueba con un modelo real**, que la adenda F6-7 y `docs/ci/revision-ia.md` asignaban a F9-5. No se hace, por la restricción de no gastar; decisión 2 de TASK-067, tomada por delegación de Carlos. El residual de `A9` sigue como en la adenda F6-7: `revision-ia` en verde no es una aprobación.
+- **El barrido no es exhaustivo.** Una orden futura que ejecute contenido del repo no entraría. Lo contiene que `proceso::orden_de_shell` es el único sitio que lanza una shell y su único llamador es `verificar`, y que todo git pasa por `Git::comando`. Queda para F9-6.
+- **Filtros, `core.fsmonitor`, `textconv` y `diff.external`** exigen config local, que un PR no versiona: fuera del alcance. Como defensa en profundidad cabría `-c core.fsmonitor=false`.
+- **`/dev/null` en Unix** se afirma por la semántica de `access()`; solo se ha ejecutado en Windows.
+- **`revisoras_extra` (`politica_carriles`) se valida pero ninguna orden lo lee:** quitarlo en un PR no cambia nada porque tampoco endurece nada en la base.
+- **La firma de `approve` no tiene consumidor en producción:** la aprobación del plan no es una puerta de la plataforma. La puerta es la aprobación del PR por una persona (`puertas::evaluar`, `aprobaciones >= 1`), que es lo que prueba SEG-09.
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-067b/planificacion/brainstorm/peticion-plan-1.md | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-067b/planificacion/plan-final.md                 | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-067b/tarea.md                                    | 8 +++++++-
 3 files changed, 7 insertions(+), 1 deletion(-)
````

## Tests del diff (1 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/fixtures/inyeccion/casos.json"
````

````
crates/tc2/tests/fixtures/inyeccion/casos.json | 21 +++++++++++++++++++++
 1 file changed, 21 insertions(+)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

