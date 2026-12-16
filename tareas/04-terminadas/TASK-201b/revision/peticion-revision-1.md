# Peticion de revision — TASK-201b (ronda 1)

- Tarea: TASK-201b — medida real sobre la copia de Topoplanet (parte b de TASK-201)
- Rama revisada: feature/task-201-tc2-actualizar-medida-real-sobre-una-cop
- Rama base: develop
- Commit revisado (HEAD): 521d452ca08d807c4edfb59b386a88babaec394b
- Fecha: 2026-12-16
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-201b (criterios de aceptacion y plan)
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
informe de esta ronda (informe-revision-1.md), sin borrar la
peticion.

## Contexto permitido

Lee solo esto: el enunciado y el plan de la tarea, y los ficheros de tu parte del diff.
Si necesitas algo mas, leelo y anotalo con su motivo en `## Lecturas fuera del
contexto permitido` de tu informe.

- tareas/03-en-revision/TASK-201b/tarea.md
- tareas/03-en-revision/TASK-201b/planificacion/
- docs/adr/F1-12-actualizacion-entre-versiones.md

## Commits a revisar (git log develop..HEAD)

````
521d452c chore(TASK-201b): resultado de la medida y autorrevision
86daa918 docs(TASK-201b): notas del ADR F1-12 con la medida real sobre una copia de Topoplanet
d79af057 chore(TASK-201b): tarea en curso
e156ebf8 merge(TASK-201b): develop en feature/task-201-tc2-actualizar-medida-real-sobre-una-cop para seguir con la parte
````

## Diff completo (git diff develop..HEAD)

````diff
diff --git a/docs/adr/F1-12-actualizacion-entre-versiones.md b/docs/adr/F1-12-actualizacion-entre-versiones.md
index afc57786..ed74f833 100644
--- a/docs/adr/F1-12-actualizacion-entre-versiones.md
+++ b/docs/adr/F1-12-actualizacion-entre-versiones.md
@@ -148,6 +148,10 @@ tras la vuelta atras: rama develop ; HEAD = SHA previo ; refs nuevas [] ; worktr
 plan recalculado tras la vuelta atras: igual al inicial
 ```
 
+*Nota de TASK-201b:* el «codigo 6» de la PoC es hoy código 3
+(`rechazada motivo=criterio`); ver la nota de TASK-064c, TASK-199 y
+TASK-200 en el punto 4.
+
 Una segunda copia simula una migración interrumpida (rama de estado ya
 creada y marcador). `planificar` lo detecta y reutiliza la rama porque su
 árbol es el de `tareas/` en la base; se borra una dependencia antes de
@@ -541,6 +545,51 @@ algo: sin `tareas-json` la migración se niega (código y ficheros cambiados:
      (`migrar/aplicar.rs:329`). Sale `esperando motivo=pr
      rama=actualizar/deshacer` (7, `:78-83`) sin `plan=` ni claves del
      criterio. Todos los rechazos salen con código 3 (`contrato.rs:64`).
+   - *Nota de TASK-201b (2026-12-16, medida real sobre una copia de
+     Topoplanet, decisiones de Carlos en TASK-201b):* completa la nota
+     anterior (rutas bajo `crates/tc2/src/`).
+     **Lo que la nota anterior no decía** (MENORES de la revisión de
+     TASK-201a): (1) `--plan` con la rama de estado remota en otro commit
+     sale `rechazada motivo=no-fast-forward` con el texto
+     `ESTADO_PUBLICADO_DISTINTO` y repetir no converge
+     (`migrar/aplicar.rs:325`, `i18n/catalogo/actualizar.rs:183`); (2) un
+     rechazo por contención en el remoto es `rechazada motivo=ref-ocupada`
+     y repetir sí lo arregla (`migrar/aplicar.rs:303-305`); (3) la nota
+     anterior sustituye también lo que dice del ensayo la nota de
+     TASK-187e («el ensayo sigue también al reanudar»); (4) los textos de la
+     rama de estado nunca proponen borrarla (F1-5), y `RAMA_REMOTA_DIVERGE`,
+     el de `actualizar/*`, sí propone borrar la rama remota a mano
+     (`migrar/aplicar.rs:326`, `i18n/catalogo/actualizar.rs:143`); (5) la
+     congelada puede tener dos padres: si la local es una congelada vieja
+     y la remota va por delante, la remota de primer padre y la congelada de
+     segundo (`migrar/deshacer.rs:231-233`, test
+     `congelada_vieja_converge_sobre_la_remota`, `:514-522`); (6)
+     `--deshacer` exige además la SHA de la rama de estado en el marcador
+     (`migrar/deshacer.rs:98-106`).
+     **Medida real** sobre una copia de Topoplanet (`git clone --bare
+     --no-hardlinks` en un bare local y un clon de él, sin GitHub; el
+     Topoplanet real solo se leyó y sus fotos de `status`, refs, worktrees y
+     stash son idénticas antes y después), binario `tc2` release de
+     `develop` con la TASK-201a: `develop` con 906 commits; `--simular`
+     da `plan=9f3f592f…` (código 0, 3,3 s) y `--plan` con ese hash sale
+     `actualizar esperando motivo=pr plan=9f3f592f… rama=actualizar/formato-2
+     base=develop tareas=1193/1193 formato2=1193/1193 diferencias=0
+     roadmap=iguales merge-base=ninguna historia=1193/1193 follow=1193/1193`
+     (código 7) en 2095,6 s: `subtree split` 599,2 s (`t_abs` de su raíz en
+     la traza `GIT_TRACE2_EVENT`), montaje 25,6 s, criterio 1455,5 s y los
+     dos push 11,1 s. El criterio lanza 2389 procesos `git` raíz (1
+     `merge-base`, 2 `log --name-only` y 2386 `log --follow`: 2N+3 exacta
+     con N = 1193) y 5 lecturas (dos `Vista`, con `ls-tree` y `cat-file
+     --batch` cada una, y el `show` del `ROADMAP.md`;
+     `migrar/criterio.rs:255`, `:270` y `:282`). Tras un merge `--no-ff` de
+     `origin/actualizar/formato-2` en `develop` hecho desde un segundo clon
+     del bare, que simula el PR (autorizado por Carlos aunque el guardián de
+     merges de la 0.16 lo bloquea), y `git fetch` en la copia, `--deshacer`
+     sale `actualizar esperando motivo=pr rama=actualizar/deshacer
+     base=develop` (código 7, 8,4 s): en el bare, `actualizar/deshacer` es
+     un commit con `Deshace: <merge>` cuyo árbol es el de `develop` antes
+     del merge, y `taskcodetwo/tareas` avanza por fast-forward a un commit
+     `Congelada-por: <revert>` con el árbol de la rama de estado.
 
 5. **Criterio de salida** (CR1), todo medible y sin juicio:
    - misma instantánea `{id → título, estado, dependencias, sprint,
@@ -634,6 +683,12 @@ algo: sin `tareas-json` la migración se niega (código y ficheros cambiados:
      único de la 2.0 es **Topoplanet** (F9-7), que sustituye a
      OpenDockTrading y a ToolsaWeb; F9-8 (ToolsaWeb) queda descartada (ver
      «Adenda TASK-171» al final). El texto original se conserva.
+   - *Nota de TASK-201b (2026-12-16):* la nota anterior alcanza a la
+     cabecera de este punto, a la fila «RR-13 primero ToolsaWeb y
+     OpenDockTrading» de «Requisitos y evidencia» y a la frase «Antes de
+     migrar OpenDockTrading…»; lo demás que el ADR dice de OpenDockTrading
+     y ToolsaWeb queda como evidencia de la PoC y lo revisa la adenda de
+     TASK-171.
 
 ## Divergencias
 
@@ -748,7 +803,7 @@ dejan intacta la huella de la 0.16.
 |---|---|---|
 | RR-13 simulación | `--simular` = `planificar` (punto 1) | PoC M: mismo hash en dos llamadas, 0 ficheros cambiados |
 | RR-13 idempotente | plan vacío con `formato: 2`; reanudar desde el estado real | PoC M: segunda pasada sin pasos ni cambios; PoC M2: rama a medias reutilizada |
-| RR-13 reversible | transacción local y vuelta atrás automática; `--deshacer` por PR | PoC M2: HEAD previo, 0 refs, 1 worktree, status limpio, remoto sin cambios; `--deshacer` no verificado |
+| RR-13 reversible | transacción local y vuelta atrás automática; `--deshacer` por PR | PoC M2: HEAD previo, 0 refs, 1 worktree, status limpio, remoto sin cambios; `--deshacer` no verificado; *nota de TASK-201b:* `--deshacer` ejecutado sobre una copia de Topoplanet (punto 4) |
 | RR-13 primero ToolsaWeb y OpenDockTrading | OpenDockTrading primero; ToolsaWeb tras el relevo (D3a) | PoC M sobre OpenDockTrading; ToolsaWeb no medido (F9-2) |
 | RR-14 se construye con la 0.16 | este repo no se migra hasta F4-5 | «Consecuencias» |
 | RR-16 desinstalación limpia y `git` como única dependencia | orden de F9-10 tras el criterio; `git subtree` y no `filter-repo`; nombres distintos que sobreviven a la 0.16 | PoC N; PoC C (`.git/taskcode` y `.git/taskcodetwo` sin ficheros comunes) |
@@ -800,6 +855,10 @@ Este ADR se planificó con un solo rol (arquitectura). Lo que no cubrió:
 - **Rendimiento**: el `subtree split` se recorre los 1350 commits de
   OpenDockTrading; ToolsaWeb es mayor. Si no cabe, la alternativa es un
   split propio con `git fast-export`, a decidir en F9-2 con la medida.
+  *Nota de TASK-201b:* en Topoplanet (906 commits en `develop`, 1193
+  tareas) el split tarda 599,2 s, pero domina el criterio: 1455,5 s, 2,4
+  veces el split, por sus 2389 procesos `git` (2N+3); `--plan` entero,
+  2095,6 s (punto 4).
 
 ## No verificado
 
@@ -811,7 +870,8 @@ Este ADR se planificó con un solo rol (arquitectura). Lo que no cubrió:
 - **El choque de `tc` con iproute2** en una distro Linux de uso normal: la
   única distro de WSL de esta máquina (`docker-desktop`) no trae iproute2.
 - **`tc2 actualizar --deshacer`** después del push (revert por PR y rama
-  congelada): no se ha ejecutado.
+  congelada): no se ha ejecutado (*nota de TASK-201b:* ejecutado sobre
+  una copia de Topoplanet con un bare local, sin GitHub; ver punto 4).
 - **Que `verificar.bat` de OpenDockTrading funcione** tras quitar sus 15
   líneas de parche: la PoC no ejecuta la verificación del proyecto.
 - **GitHub**: el push va a un repo vacío local; ni PR ni rulesets reales.
````

## Excluido del diff (4 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/01-en-diseno/TASK-201b/tarea.md                                                     | 47 -----------------------------------------------
 tareas/{01-en-diseno => 02-en-curso}/TASK-201b/planificacion/brainstorm/peticion-plan-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-201b/planificacion/plan-final.md                 |  0
 tareas/02-en-curso/TASK-201b/tarea.md                                                      | 81 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 4 files changed, 81 insertions(+), 47 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

