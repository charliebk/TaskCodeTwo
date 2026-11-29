# Informe de revision — TASK-169 (ronda 1)

- Commit revisado: 955ebde651e78447a4a68cc398ed9e95d4271273 (HEAD actual; sobre 1a65fcc solo anade la peticion)
- Revisor: code-quality-reviewer (dominio generico: workflow YAML, CHANGELOG, titulos, textos, fixtures Markdown/JSON; sin Rust compilado)
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | abierto | crates/tc2/src/i18n/catalogo/plataforma.rs:208 | implementacion |
| MEN-2 | MENOR | aceptado | tareas/04-terminadas/TASK-027/tarea.md:27 | implementacion |

Origen, uno por hallazgo: `implementacion` si el codigo no hace lo que el plan pedia; `plan` si el
plan era ambiguo o equivocado y el codigo lo siguio; `especificacion` si el fallo esta en el
enunciado o en los criterios de aceptacion de la tarea.

**MEN-1.** El texto nuevo de `ARREGLO_RAMA_PROTEGIDA_GITLAB` («protegela (tc2 init --aplicar-puertas la protege)») solo es cierto cuando la rama destino NO esta protegida (404). La puerta G01 (`plataforma/gitlab.rs:673-676`) se rechaza con este mismo mensaje tambien cuando la rama YA esta protegida pero con force-push permitido o con un nivel de merge distinto de Maintainers. En ese caso `tc2 init --aplicar-puertas` no la arregla: `leer_para_aplicar` (`gitlab.rs:1126-1135`) la marca `Difiere` y `aplicar_en_lote` (`plataforma/mod.rs:364-371`, doc «Nunca reescribe ni borra») solo escribe las puertas en estado `Falta`; la deja en `difieren=`. La persona que siga el mensaje con una rama mal protegida repite el comando y sigue igual. Es mucho mejor que «taskctl setup lo propone» (orden inexistente) y cubre el caso comun (rama sin proteger), por eso MENOR. Arreglo posible: «protegela (si no lo esta, tc2 init --aplicar-puertas la protege; si lo esta con otros niveles, corrigela a mano en GitLab)», es y en. No lo verifique ejecutando contra GitLab (sin entorno); la lectura del codigo es directa.

**MEN-2.** El titulo de TASK-027 y su linea del CHANGELOG ya dicen `tc2 actualizar --cli` (casan entre si y con lo entregado: existe `crates/tc2/src/actualizar_cli.rs`, `crates/tc2/tests/actualizar_cli.rs` y `main.rs:14` habla de `actualizar --cli`), pero el `## Objetivo` de la MISMA tarea sigue diciendo `taskctl actualizar --cli` (`tareas/04-terminadas/TASK-027/tarea.md:27`). El fichero queda incoherente consigo mismo. Fuera de la tarea, `docs/plan/PLAN-TASKCODE-2.md:191` («Actualizar es un comando (`taskctl actualizar --cli`)») es un texto vivo con el mismo nombre desactualizado. Los demas `taskctl actualizar` que quedan (RR-13, F9-1/F9-2/F9-8b, `docs/adr/F1-11` y `F1-12`) se refieren a la orden de proyecto de la 2.0 (F9), distinta de `--cli`, y los de `peticion-*.md` de TASK-027 son historicos. `docs/BOARD.md:98`, `docs/INDEX.md:88` y `tareas/ROADMAP.md:93` llevan el titulo viejo, pero son generados por taskctl («No editar a mano») y se refrescaran al regenerarse; no se reportan como hallazgo, solo se anotan. El alcance de 4D-106 (CHANGELOG + titulo) esta cumplido; esto es el remanente en el cuerpo.

## Regla 4D

- Duplicacion: cumple (el titulo se corrige en su fuente y el CHANGELOG lo refleja; no se copian bloques nuevos)
- Desviacion: MEN-2 (el cuerpo de TASK-027 y el plan conservan el nombre antiguo; el resto del diff se ciñe a 4D-105..114)
- Diluvio: cumple (la cabecera de ci.yml gana 3 lineas utiles; los fixtures bajan 571 lineas)
- Disfraz: MEN-1 (el mensaje promete una correccion que el comando no hace en un caso de la misma puerta)

## Lecturas fuera del contexto permitido

- `.github/workflows/verificacion.yml` (cabecera, `workflow_call`, `name`): para contrastar la cabecera nueva de `ci.yml` con F5-1/F5-2.
- `tareas/04-terminadas/TASK-041/tarea.md` y `TASK-042/tarea.md` (solo el `titulo`): para confirmar que F5-1 es el reutilizable y F5-2 la cache por arbol.
- `crates/tc2/src/plataforma/gitlab.rs` (G01, `aplicar_puertas`, `leer_para_aplicar`) y `crates/tc2/src/plataforma/mod.rs` (`aplicar_en_lote`): para verificar el texto de ARREGLO_RAMA_PROTEGIDA_GITLAB contra `tc2 init --aplicar-puertas`.
- `crates/tc2/src/actualizar_cli.rs`, `main.rs`: para confirmar que `tc2 actualizar --cli` es lo que entrego TASK-027.
- `docs/BOARD.md`, `docs/INDEX.md`, `tareas/ROADMAP.md`, `docs/plan/PLAN-TASKCODE-2.md`, `tareas/04-terminadas/TASK-0{25,27}/...`: busqueda de menciones vivas de `taskctl actualizar`.
- `tareas/04-terminadas/TASK-0{46,52,53,77,78,95,118,125,128,137}/tarea.md`: originales para la comparacion de bytes.

## Reproduccion

Todo en solo lectura sobre el repo original con `git show`/`git grep` sobre HEAD (sin clon: no hizo falta ejecutar nada del proyecto; no compile Rust).

1. **Cabecera de ci.yml.** `verificacion.yml` existe, es `name: verificacion`, con `workflow_call` (linea 39) y job `name: verificacion` (439); su cabecera cita TASK-041/F5-1 y TASK-042/F5-2 (cache por arbol). TASK-041 = «F5-1 Workflow reutilizable de GitHub Actions…»; TASK-042 = «F5-2 Cache por SHA del arbol». Ningun workflow del repo llama a `verificacion.yml` (solo comentarios en `revision-ia.yml`) y `ci.yml` ejecuta `cargo xtask verificar --perfil ${{ matrix.perfil }}` en la matriz de tres sistemas: la cabecera («este repo no lo usa para si mismo y sigue con `cargo xtask verificar` en la matriz») es cierta. YAML: `yaml.safe_load` de `ci.yml` OK; el diff de `.github` son solo lineas de comentario (6 lineas, 4 + / 2 -).
2. **Titulo de TASK-027 y CHANGELOG.** `titulo: "F2-12 tc2 actualizar --cli y aviso de version nueva"` y la linea del CHANGELOG, identicas salvo el prefijo `TASK-027 (feature) —` y la fecha; el diff de ambos es una sola linea. Coincide con lo entregado (ver MEN-2).
3. **ARREGLO_RAMA_PROTEGIDA_GITLAB.** es y en dicen lo mismo y nombran `tc2 init --aplicar-puertas`, flag que existe (`i18n/catalogo/init.rs:5`) y que crea ramas protegidas (`gitlab.rs:966-977`, POST protected_branches con `push_access_level`/`merge_access_level` y `allow_force_push:false`). Verdad solo para rama no protegida: ver MEN-1. El test nuevo `catalogo_sin_ordenes_de_taskctl` (`i18n/mod.rs`) solo comprueba la ausencia de «taskctl» y la presencia de la orden; no la verdad del caso Difiere.
4. **Fixtures de seleccion.** Para los 10 `tarea.md` recortados, `git show HEAD:<fixture> | cmp` contra `head -c <tamano del recortado>` del original en `tareas/04-terminadas/`: los 10 son prefijos exactos (046: 868/10279 bytes, 052: 899/8210, 053: 875/8021, 077: 3114/7293, 078: 3509/7858, 095: 2087/6678, 118: 1123/6450, 125: 1061/3327, 128: 1278/5298, 137: 1699/5728). Los originales en develop eran identicos a los de `tareas/04-terminadas/`. `git diff develop..HEAD --stat` sobre el directorio del fixture excluyendo `tarea.md` esta vacio: `tabla.md`, `rutas.txt` y `estratos.txt` no cambian. No ejecute la suite (la corre el otro revisor), asi que que el recorte siga alimentando a `seleccion.rs` con la tabla dorada queda en manos de esa ronda.
5. **paridad-poc-f1-17.json.** El diff es una unica linea borrada (`"fuente": "poc-f1-17.py (TASK-075) ejecutada con python -I -B por t083-paridad.py"`, linea 601); no hay ninguna otra linea tocada, ninguna cifra cambia, y el JSON resultante parsea (`json.load` OK). Nota: la clave se ELIMINA (la peticion decia «solo cambio `fuente`»); es coherente con el 4D-114 del propio criterio de la tarea y `estimacion.rs` no lee `fuente`.

## Revisado sin hallazgos

- Cabecera de `.github/workflows/ci.yml` y validez del YAML.
- Titulo de TASK-027 y linea de CHANGELOG (casan entre si y con lo entregado).
- Recorte de los 10 fixtures (prefijos exactos) y fixtures auxiliares intactos.
- `paridad-poc-f1-17.json` (solo la clave `fuente`, JSON valido).

## Respuesta del orquestador

- MEN-2 aceptado: el `## Objetivo` de TASK-027 es el enunciado historico y copia literal de `docs/plan/PLAN-TASKCODE-2.md:191`, que el plan de TASK-169 deja fuera de los 10 criterios; el titulo y el CHANGELOG (lo que se muestra) ya dicen `tc2 actualizar --cli`. Corregir el PLAN es otra decision.
