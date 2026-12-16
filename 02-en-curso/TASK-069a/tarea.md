---
id: TASK-069a
titulo: "Topoplanet migrado de verdad (parte a de TASK-069)"
tipo: feature
sprint: 9
etiquetas: []
complejidad: null
modelo_sugerido: sonnet
estado: en-curso
plan_aprobado: true
rama: feature/task-069-f9-7-piloto-topoplanet-actualizado
asignado_a: agente-claude
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 2562435
tokens_implementacion: null
tokens_revision: null
creado: 2026-11-14
actualizado: 2026-12-16
dependencias: [TASK-064c]
---
## Objetivo

Parte a del troceo de TASK-069 (F9-7 Piloto: Topoplanet actualizado y 10 tareas con la 2.0), partes TASK-069a, TASK-069b, TASK-069c en la rama feature/task-069-f9-7-piloto-topoplanet-actualizado.

Dejar Topoplanet en la 2.0 sin perder tareas, dependencias, hitos ni historial (C1): foto y binario; P1; tarea de Topoplanet de lectores en doble forma cerrada con la 0.16 (P2); `--simular` con inventario como guardian y con `--config`; `--plan` real autorizado (P3) y PR mergeado por Carlos con CI verde (P4); `tc2 doctor`, recuento independiente, panel y foto final con el stash igual; nota en el ADR F1-12; P5 deja puertas e identidades listas; `--deshacer` como salida.

Objetivo de la tarea entera:

> Piloto unico de la 2.0: Topoplanet (C:\Users\nullcad2025\Documents\sources\Personal\Topoplanet) actualizado con `taskctl actualizar` y 10 tareas suyas trabajadas con la 2.0. Decision de Carlos del 2026-11-28: Topoplanet sustituye a OpenDockTrading y a ToolsaWeb como pilotos (F9-8 ToolsaWeb descartada el 2026-12-01 en TASK-171, sin fusionar nada aqui).
>
> Tarea F9-7 del plan (docs/plan/PLAN-TASKCODE-2.md). Dependencias en el plan: F9-2, F9-6.

## Criterios de aceptacion

- [x] Topoplanet tiene una tarea 0.16 cerrada que hace que el panel y `comprobar fichas` lean las dos formas (`tareas/0N-x/TASK-NNN/` y `tareas/TASK-NNN/`) y que el CI monte `taskcodetwo/tareas`, con un test que cuenta lo mismo en las dos (mutacion: sin la rama de la carpeta fija, rojo)
- [x] `tc2 actualizar --plan <hash>` sobre el Topoplanet real (tras `--simular` con inventario: `huecos-bloqueantes=0`) da `tareas=N/N formato2=N/N diferencias=0 roadmap=iguales merge-base=ninguna historia=N/N follow=N/N`, y el PR de `actualizar/formato-2` lo mergea Carlos con merge commit y CI verde
- [x] Tras el merge: `tc2 doctor` da `formato: 2`, el recuento de `git ls-tree origin/taskcodetwo/tareas` casa con el de las carpetas 0.16 del primer padre, el panel cuenta las mismas tareas y el stash de Carlos sigue igual
- [x] Nota en el ADR F1-12 (RR-13 ejecutado sobre Topoplanet real en GitHub) y puertas e identidades de la 2.0 listas en Topoplanet (P5)

## Resultado

**Hecho** (Topoplanet real, charliebk/topoplanet):
- C1: tareas 0.16 de Topoplanet TASK-1175a-c, TASK-1176, TASK-1177a-b y TASK-1178, cada una con revision por pares y merge en su develop (panel y `comprobar fichas` en las dos formas con test de recuento y mutacion; CI que monta `taskcodetwo/tareas`, probada en GitHub; fechas de cierre desde la rama de estado; `comprobar puerta --perfil`; config de formato 2; tests de muestra con copias fijas). P1: push de develop autorizado por Carlos (88 commits).
- C2: guardian `--simular` con inventario (`huecos-bloqueantes=0 precondiciones=0`) y `--plan 3298123e...7572 --config .taskcode/config-2.yml` autorizado por Carlos (P3): `tareas=1200/1200 formato2=1200/1200 diferencias=0 roadmap=iguales merge-base=ninguna historia=1200/1200 follow=1200/1200`. PR #1 abierto y mergeado por Carlos con merge commit 80a9f67 (segundo padre 321692d), CI verde en ubuntu y windows con la rama de estado montada (P4). PR #2 borra `config-2.yml` (feff595), CI verde.
- C3: `tc2 doctor`: `entorno config ok` (formato 2; doctor no imprime una linea `formato: 2`, lo da la comprobacion `entorno config`); 1200 TASK-* en `origin/taskcodetwo/tareas` = 1200 carpetas 0.16 del primer padre, mismos nombres; panel antes/despues con los mismos recuentos, tokens y horas; stash de Carlos intacto (ed511adc).
- C4: adenda en el ADR F1-12. **P5 no es posible en Topoplanet**: repo privado con cuenta gratuita, GitHub responde `403 Upgrade to GitHub Pro or make this repository public` a los rulesets (D2a del ADR F1-5) y no ofrece entornos con secretos. Decision de Carlos (2026-12-16): aceptar sin puertas, sin gasto y repo privado; `doctor` queda en `aviso motivo=plan`. `tc2 init` sin opciones y `tc2 identidad` (terminal de Carlos) quedan para la 069b si los necesita.

**Hallazgos para la parada tras la 069** (decision de Carlos: anotar, no crear tareas aun):
- A: con el worktree `tareas/` montado, cambiar a un develop anterior a la migracion pisa sus ficheros (se borro `ROADMAP.md`; recuperado con `git -C tareas restore ROADMAP.md`, blob identico c55e46e1).
- B: el panel de Topoplanet pone el coste a 0 US$ con el formato 2 (`herramientas/panel/src/lectura.rs:405` solo lee `modelo_sugerido`; el formato 2 lo guarda en `roles.implementacion.modelo`).
- C y D: `tc2 doctor` dice «exclude falta», «gitignore falta» y «versionar sin-versionar» aunque `.git/info/exclude` tiene `/tareas/` y `.gitignore` y `.taskcode/config.yml` estan versionados.
- Un clon de revisor de la 1177b quedo dentro de TaskCodeTwo (`Topoplanet/`, sin nada propio): borrado.

**Pendiente movido a la 069b**: pegar el primer commit real de `tc2 finish` como comprobacion de TASK-1176 (aun no hay ninguno).

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-16T16:16:12Z | plan | automatico | persona | 0.22.0 |
| 2026-12-16T16:26:39Z | approve | automatico | persona | 0.22.0 |
| 2026-12-16T16:26:40Z | start | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-16T16:23:45Z | diseno | agente:a8f8dba9004e58ec1 | 80 | 106029 | 2426988 | 29338 | 60 | 2562435 | - | - |

## Autorrevision

- code-quality-reviewer — 8bbf63d0
- 4D — 8bbf63d0: sin codigo en TaskCodeTwo; helper buscado (no aplica), usos buscados (menciones a GitHub y PoC en «No verificado» de F1-12: se deja la adenda al final sin reescribir el historico), criterios citados (los 4), 0 tests mutados (las mutaciones estan en las tareas de Topoplanet)
