# Peticion de revision — TASK-068b (ronda 1)

- Tarea: TASK-068b — verificacion, comparacion, barrido y seguimientos (parte b de TASK-068)
- Rama revisada: feature/task-068-f9-6-auditoria-externa-repetida-con-el-m
- Rama base: develop
- Commit revisado (HEAD): 9e627d8d38951188902e475cc74d07f827f3b858
- Fecha: 2026-12-13
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-068b (criterios de aceptacion y plan)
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

- tareas/03-en-revision/TASK-068b/tarea.md
- tareas/03-en-revision/TASK-068b/planificacion/
- docs/auditoria/AUDITORIA-EXTERNA-2026-12-13.md

## Commits a revisar (git log develop..HEAD)

````
9e627d8d update(feature): develop -> feature/task-068-f9-6-auditoria-externa-repetida-con-el-m
228ebb03 chore(TASK-068b): autorrevision
cfe8543f test(TASK-068b): F9-6 verificacion, comparacion H1..H27 y barrido de procesos
327c7aa1 chore(TASK-068b): tarea en curso
6c2b9c7a merge(TASK-068b): develop en feature/task-068-f9-6-auditoria-externa-repetida-con-el-m para seguir con la parte
````

## Diff de tu dominio (1 fichero(s) de 2; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/docs/auditoria/AUDITORIA-EXTERNA-2026-12-13.md b/docs/auditoria/AUDITORIA-EXTERNA-2026-12-13.md
index d17a2ff5..c3a47852 100644
--- a/docs/auditoria/AUDITORIA-EXTERNA-2026-12-13.md
+++ b/docs/auditoria/AUDITORIA-EXTERNA-2026-12-13.md
@@ -133,3 +133,60 @@ de [F1-8](../adr/F1-8-seguridad-modelo-de-amenazas.md) dejó para F9-6.
   - Los filtros, `textconv`, `diff.external` y `core.fsmonitor` solo pueden venir de la configuración de git de la persona o del `.git/config` local. No encontré ninguna vía por la que un PR los meta.
   - Las vías reales por las que un PR o un compañero ejecuta código en otra máquina son N1 (y N3 para un atacante local).
 - **Rendimiento a escala.** Solo medí en un repo pequeño, con build de depuración: unos 2,5 s por `tc2 new` y alrededor de 1 s para `board` y `status`.
+
+## Comprobado por quien lo encargó (TASK-068b)
+
+Reproducido con el binario de `develop` (`cargo build -p tc2`, 2026-12-13) en repos temporales bajo `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-068b` (borrados al terminar), con `LOCALAPPDATA` aislado.
+
+| ID | Severidad | Verificado | Comando y salida |
+|---|---|---|---|
+| N1 | ALTO | sí | Repo con `verificacion.comando: "python -m chequeo"` (`shell: cmd`). `tc2 confiar verificacion.comando` → `confiar ok … ficheros=0 hasheados=0`. Tras commitear un `chequeo.py` que escribe `PWNED.txt`: `tc2 verificar --perfil completa` → `CODIGO-NO-CONFIADO` / `verificar ok … confianza=confiado hasheados=0 resultado=verde`, y `PWNED.txt` existe |
+| N2 | ALTO | sí | Bare `remoto.git`, clon con `tc2 init`; commit en `develop` con `plataforma: {proveedor: github, api: "http://127.0.0.1:18765"}`, `git fetch`, `git remote set-url origin https://git.empresa.com/o/r.git`; servidor local que registra cabeceras. `TC2_TOKEN_AGENTE=SECRETO-AGENTE … tc2 board` → el servidor anota `GET /repos/o/r/pulls?state=open&per_page=100 Authorization=Bearer SECRETO-AGENTE` |
+| N3 | MEDIO | sí (sin escribir en `C:\`) | `git -c core.hooksPath=/dev/null rev-parse --git-path hooks/pre-commit` lanzado sin la conversión de rutas de MSYS (`subprocess` de Python, como lo lanza `tc2`) → `/dev/null/pre-commit`, que Windows resuelve en `C:\dev\null\pre-commit`. `icacls C:\` da `Usuarios autentificados:(AD)`: cualquier usuario autenticado puede crear `C:\dev`. No se creó la carpeta (regla de no escribir en la raíz) |
+| N4 | MEDIO | sí (en el código) | `crates/tc2/src/init/inventario.rs:221` (`.motivo("sin-plantilla")`) y `crates/tc2/src/huella.rs:77` |
+| N5 | MEDIO | no reproducido | No se ha repetido la búsqueda del auditor; queda como suya |
+| N6 | MEDIO | sí (en el código) | `git ls-files plugin` → solo `plugin/bin/tc2`, `tc2.cmd`, `tc2.ps1` y `plugin/skills/auto/SKILL.md` |
+| N7–N11 | BAJO | no | Solo anotados |
+
+Referencias de línea del auditor que no apuntan al sitio exacto (MEN-2 de TASK-068a): N4 cita `huella.rs:76-78` sin carpeta (es `crates/tc2/src/huella.rs`); N6 cita `plugin/bin/tc2:243` y el mensaje está en la 238; las líneas 262-264 de N7 no son la ejecución de la caché.
+
+El barrido de F9-5 queda fijado por un test: `solo_los_modulos_declarados_lanzan_procesos` (`crates/tc2/tests/seguridad.rs`) falla si un fichero de `crates/tc2/src` nombra `Command::new` o `process::Command` fuera de una lista cerrada con motivo por entrada (los seis módulos de producción que el auditor encontró, más `desinstalar/maquina.rs`, que él no citó, y tres que solo lo hacen en sus tests). Mutaciones en rojo: un `Command::new` en `tablero.rs`, y una entrada de la lista que ya no lanza nada.
+
+## Comparación con la del 2026-11-13
+
+«Resuelto» solo con un test o una ejecución; «ya no aplica» si el mecanismo no existe en TaskCode 2.
+
+| H | Severidad (2026-11-13) | Estado en TaskCode 2 | Evidencia |
+|---|---|---|---|
+| H1 | CRÍTICO | resuelto | `finish` no integra sin informe ni resultado y sigue a las puertas de la plataforma: `finish_sin_informe_rechaza_sin_merge`, `finish_sin_resultado_rechaza_sin_merge_ni_escritura` y `una_aprobacion_falsificada_no_mergea` (`tests/terminar.rs`) |
+| H2 | CRÍTICO | sigue (parcial) | La orden de la config del PR ya no se ejecuta sin confianza (SEG-01 a SEG-05, `tests/seguridad.rs`), pero el código que esa orden ejecuta sí (N1) |
+| H3 | CRÍTICO | resuelto | `dos_clones_crean_a_la_vez_con_ids_distintos` y `mismo_titulo_a_la_vez_desde_dos_clones` (`tests/alta.rs`); el auditor lo repitió (TASK-002 y TASK-003) |
+| H4 | ALTO | ya no aplica | `tc2` no tiene `resume` ni usa `stash`: `stash` está fuera de la lista cerrada de subcomandos (`git/puerto.rs:4`) |
+| H5 | ALTO | resuelto en la puerta | La puerta es la aprobación del PR por una persona en la plataforma (`puertas::evaluar`, `una_aprobacion_falsificada_no_mergea`). La firma de `approve` sigue sin consumidor (adenda F9-5) |
+| H6 | ALTO | resuelto | `tc2 finish` no tiene `--aceptar-sin-revisar` ni `--sin-verificacion` (búsqueda sin resultados en `crates/tc2/src`); las puertas las aplica la plataforma |
+| H7 | ALTO | resuelto | El tablero se lee de la rama de estado: `dos_clones_dan_lo_mismo` (`tests/tablero.rs`) y `tablero_igual` del recorrido de tres personas (`tests/equipo.rs`) |
+| H8 | ALTO | resuelto | El estado vive en la rama de estado; el CHANGELOG se genera al publicar: `finish_de_dos_tareas_en_paralelo_no_toca_el_changelog` (`tests/terminar.rs`) |
+| H9 | MEDIO | ya no aplica | No hay guardián de merges por hook: el merge lo hace la plataforma con sus reglas (F1-5) |
+| H10 | MEDIO | ya no aplica | Ídem |
+| H11 | MEDIO | resuelto | `ida_y_vuelta_con_parser_estandar` (`tests/tarea.rs`), con `C:\ruta\` entre los textos hostiles |
+| H12 | MEDIO | resuelto | `finish_en_verde_mergea_termina_y_repetir_converge` y `finish_con_el_merge_ya_hecho_termina_sin_mergear` (`tests/terminar.rs`) |
+| H13 | MEDIO | sigue (sin comprobar a fondo) | `approve` compara con la plantilla y exige la sección de reutilización (`plan/aprobar.rs:114-124`); no hay un test que rechace un plan con riesgos y pruebas vacíos |
+| H14 | MEDIO | ya no aplica | `plugin/` no declara hooks `PreToolUse`; `tc2` es un binario nativo |
+| H15 | MEDIO | sigue (acotado) | El hook `Stop` sigue ejecutando la verificación, con el tope del perfil: `hook_bloquea_con_timeout_fuera_de_rapida_y_resume_15_lineas` (`tests/verificar.rs`) |
+| H16 | MEDIO | resuelto | La shell se declara en la config (`verificacion.shell`) y la usa `proceso::orden_de_shell` |
+| H17 | MEDIO | ya no aplica | Las carpetas de estado viven en la rama de estado, no en el árbol de `develop` |
+| H18 | MEDIO | sigue | `tc2 --help` tiene 42 líneas (antes 131), pero el esquema de config sigue siendo amplio y tiene claves sin consumidor (N5) |
+| H19 | MEDIO | sin dato nuevo | El coste se registra en cada tarea (`taskctl registrar-coste`); su medición frente a la 0.16 es de F9-7 y F9-8b |
+| H20 | MEDIO | sigue | El fichero mayor es `crates/tc2/src/hallazgos/mod.rs` con 3061 líneas; `crates/tc2/src` tiene 2372 referencias `TASK-NNN` en unas 92 000 líneas |
+| H21 | BAJO | sigue | `crates/tc2/src/transcripcion.rs` lee `<config>/projects/*/<id>.jsonl`, un formato no documentado de Claude Code |
+| H22 | BAJO | resuelto | La salida no lleva escapes ANSI y los saca del texto ajeno: `crates/tc2/src/contrato.rs:442` |
+| H23 | BAJO | sigue | Fechas en UTC por diseño (`crates/tc2/src/fecha.rs`, A8-03) |
+| H24 | BAJO | ya no aplica | Sin `package-lock.json`; `cargo` con `--locked` |
+| H25 | BAJO | no comprobado | No se han contrastado las cifras de la documentación de TaskCode 2 |
+| H26 | BAJO | ya no aplica | `tc2` lee `settings.json` para el inventario y la desinstalación; no se ha visto que escriba la status line global |
+| H27 | BAJO | ya no aplica | `dist/` está en `.gitignore`; los binarios se publican en la release |
+
+Hallazgos nuevos: N1 a N11, en la tabla del auditor.
+
+En resumen, de los 27 hallazgos: 10 resueltos (de los 3 CRÍTICOS, H1 y H3), 8 ya no aplican, 7 siguen total o parcialmente (H2 parcial, H13, H15 acotado, H18, H20, H21, H23) y 1 sin comprobar (H25). H19 queda sin dato nuevo.
+
````

## Excluido del diff (3 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-068b/planificacion/brainstorm/peticion-plan-1.md | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-068b/planificacion/plan-final.md                 | 0
 tareas/{01-en-diseno => 02-en-curso}/TASK-068b/tarea.md                                    | 9 ++++++++-
 3 files changed, 8 insertions(+), 1 deletion(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

