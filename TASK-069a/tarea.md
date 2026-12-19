---
formato: 2
id: "TASK-069a"
titulo: "Topoplanet migrado de verdad (parte a de TASK-069)"
tipo: "feature"
sprint: 9
etiquetas: []
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-069-f9-7-piloto-topoplanet-actualizado"
asignado_a: "agente-claude"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 2562435
tokens_implementacion: 152490300
tokens_revision: 3023388
creado: "2026-11-14"
actualizado: "2026-12-16"
dependencias: ["TASK-064c"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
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
- [x] Nota en el ADR F1-12 (RR-13 ejecutado sobre Topoplanet real en GitHub)
- [ ] Puertas e identidades de la 2.0 listas en Topoplanet (P5): no aplicable por decision de Carlos del 2026-12-16 (repo privado con cuenta gratuita: GitHub no deja rulesets, D2a de F1-5; sin gasto); `tc2 init` e identidad, a la 069b si hacen falta

## Resultado

**Hecho** (Topoplanet real, charliebk/topoplanet):
- C1: tareas 0.16 de Topoplanet TASK-1175a-c, TASK-1176, TASK-1177a-b y TASK-1178, cada una con revision por pares y merge en su develop (panel y `comprobar fichas` en las dos formas con test de recuento y mutacion; CI que monta `taskcodetwo/tareas`, probada en GitHub; fechas de cierre desde la rama de estado; `comprobar puerta --perfil`; config de formato 2; tests de muestra con copias fijas). P1: push de develop autorizado por Carlos (88 commits).
- C2: guardian `--simular` con inventario (`huecos-bloqueantes=0 precondiciones=0`) y `--plan 3298123e...7572 --config .taskcode/config-2.yml` autorizado por Carlos (P3): `tareas=1200/1200 formato2=1200/1200 diferencias=0 roadmap=iguales merge-base=ninguna historia=1200/1200 follow=1200/1200`. PR #1 abierto y mergeado por Carlos con merge commit 80a9f67 (segundo padre 321692d), CI verde en ubuntu y windows con la rama de estado montada (P4). PR #2 borra `config-2.yml` (feff595), CI verde.
- C3: `tc2 doctor`: `entorno config ok` (formato 2; doctor no imprime una linea `formato: 2`, lo da la comprobacion `entorno config`); 1200 TASK-* en `origin/taskcodetwo/tareas` = 1200 carpetas 0.16 del primer padre, mismos nombres; panel antes/despues con los mismos recuentos, tokens y horas, y tras recuperar `ROADMAP.md` (A) los mismos hitos M0 a H21 y la misma siguiente lista (TASK-022, 1121 listas), comprobado de nuevo; doctor con un fallo de maquina (plugin `taskcodetwo` sin instalar); stash de Carlos intacto (ed511adc).
- C4 (partido en revision, IMP-1): la nota en el ADR F1-12 esta hecha; la parte de P5 queda sin marcar. **P5 no es posible en Topoplanet**: repo privado con cuenta gratuita, GitHub responde `403 Upgrade to GitHub Pro or make this repository public` a los rulesets (D2a del ADR F1-5) y no ofrece entornos con secretos. Decision de Carlos (2026-12-16): aceptar sin puertas, sin gasto y repo privado; `doctor` queda en `aviso motivo=plan`. `tc2 init` sin opciones y `tc2 identidad` (terminal de Carlos) quedan para la 069b si los necesita.

**Hallazgos para la parada tras la 069** (decision de Carlos: anotar, no crear tareas aun):
- A: con el worktree `tareas/` montado, cambiar a un develop anterior a la migracion pisa sus ficheros (se borro `ROADMAP.md` y, mientras falto, el panel perdio los hitos y la siguiente lista; recuperado con `git -C tareas restore ROADMAP.md`, blob identico c55e46e1).
- B: el panel de Topoplanet pone el coste a 0 US$ con el formato 2 (`herramientas/panel/src/lectura.rs:405` solo lee `modelo_sugerido`; el formato 2 lo guarda en `roles.implementacion.modelo`).
- C y D: `tc2 doctor` dice «exclude falta», «gitignore falta» y «versionar sin-versionar» aunque `.git/info/exclude` tiene `/tareas/` y `.gitignore` y `.taskcode/config.yml` estan versionados.
- Un clon de revisor de la 1177b quedo dentro de TaskCodeTwo (`Topoplanet/`, sin nada propio): borrado.

**Revision** (ronda 1, code-quality-reviewer, aprobada con correcciones): IMP-1 (criterio 4 marcado entero sin P5) corregido partiendo el criterio; IMP-2 (la nota callaba que el panel perdio hitos y siguiente lista) corregido: era efecto de A y se comprobo que vuelven al recuperar `ROADMAP.md`; MEN-1 (fallo de maquina de doctor) anadido; MEN-2 (la mutacion de TASK-1175 no se repitio aqui) aceptado: consta en la revision de esa tarea en Topoplanet.

**Pendiente movido a la 069b**: pegar el primer commit real de `tc2 finish` como comprobacion de TASK-1176 (aun no hay ninguno).

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-16T16:16:12Z | plan | automatico | persona | 0.22.0 |
| 2026-12-16T16:26:39Z | approve | automatico | persona | 0.22.0 |
| 2026-12-16T16:26:40Z | start | automatico | persona | 0.22.0 |
| 2026-12-16T22:18:57Z | review | automatico | persona | 0.22.0 |
| 2026-12-16T22:22:16Z | review | automatico | persona | 0.22.0 |
| 2026-12-16T22:24:38Z | finish | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-16T16:23:45Z | diseno | agente:a8f8dba9004e58ec1 | 80 | 106029 | 2426988 | 29338 | 60 | 2562435 | - | - |
| 2026-12-16T22:18:57Z | implementacion | sesion:d579cd00-f56b-4aed-a2cb-784b334c6317 | 600 | 648211 | 60219928 | 188593 | 18 | 61057332 | - | - |
| 2026-12-16T22:18:57Z | implementacion | agente:a028fb26a6437dd9d | 30 | 53981 | 598492 | 8347 | 18 | 660850 | - | - |
| 2026-12-16T22:18:57Z | implementacion | agente:a0aaef38bcba32add | 26 | 92827 | 970694 | 6687 | 1 | 1070234 | - | - |
| 2026-12-16T22:18:57Z | implementacion | agente:a0e392fdf24e37e12 | 40 | 50233 | 704781 | 10362 | 33 | 765416 | - | - |
| 2026-12-16T22:18:57Z | implementacion | agente:a0f400687f53709b9 | 30 | 55254 | 561029 | 12648 | 22 | 628961 | - | - |
| 2026-12-16T22:18:57Z | implementacion | agente:a141ea2fd18e17bf1 | 42 | 127187 | 2158401 | 19870 | 1 | 2305500 | - | - |
| 2026-12-16T22:18:57Z | implementacion | agente:a2c8a263e601d85cf | 26 | 95814 | 1032078 | 9045 | 1 | 1136963 | - | - |
| 2026-12-16T22:18:57Z | implementacion | agente:a2d28c8c2d4ef1fb2 | 20 | 46385 | 259025 | 8380 | 15 | 313810 | - | - |
| 2026-12-16T22:18:57Z | implementacion | agente:a2d6b2a3613576578 | 102 | 145728 | 5650308 | 44244 | 1 | 5840382 | - | - |
| 2026-12-16T22:18:57Z | implementacion | agente:a3065edf95a68d813 | 28 | 73423 | 711601 | 13960 | 26 | 799012 | - | - |
| 2026-12-16T22:18:57Z | implementacion | agente:a312619a00915d7ec | 16 | 55393 | 233588 | 10347 | 13 | 299344 | - | - |
| 2026-12-16T22:18:57Z | implementacion | agente:a39c2cb284c6d4d04 | 16 | 48130 | 224261 | 14555 | 10 | 286962 | - | - |
| 2026-12-16T22:18:57Z | implementacion | agente:a3ea21a897358c401 | 124 | 338672 | 8026102 | 58617 | 19 | 8423515 | - | - |
| 2026-12-16T22:18:57Z | implementacion | agente:a4545c9f7335591f2 | 92 | 179312 | 5794861 | 27854 | 27 | 6002119 | - | - |
| 2026-12-16T22:18:57Z | implementacion | agente:a591ea827a444d851 | 64 | 126698 | 3153327 | 16430 | 7 | 3296519 | - | - |
| 2026-12-16T22:18:57Z | implementacion | agente:a5ab4833e2a57d122 | 42 | 111393 | 1895979 | 19613 | 4 | 2027027 | - | - |
| 2026-12-16T22:18:57Z | implementacion | agente:a5bc3c6d292bfc77f | 60 | 112702 | 2820830 | 16101 | 3 | 2949693 | - | - |
| 2026-12-16T22:18:57Z | implementacion | agente:a7197bee869a3712a | 98 | 136186 | 5316954 | 29430 | 1 | 5482668 | - | - |
| 2026-12-16T22:18:57Z | implementacion | agente:a71f47ecd061ef258 | 102 | 146517 | 6063466 | 29546 | 8 | 6239631 | - | - |
| 2026-12-16T22:18:57Z | implementacion | agente:a74d49eb01d20b6a9 | 42 | 111748 | 1878863 | 9655 | 2 | 2000308 | - | - |
| 2026-12-16T22:18:57Z | implementacion | agente:a7e317290529c3c35 | 24 | 62156 | 474166 | 10095 | 25 | 546441 | - | - |
| 2026-12-16T22:18:57Z | implementacion | agente:a8b1d29f8f907f612 | 76 | 131018 | 3983872 | 27721 | 5 | 4142687 | - | - |
| 2026-12-16T22:18:57Z | implementacion | agente:a8b2ae8adf9150b8e | 44 | 125070 | 2273610 | 12462 | 3 | 2411186 | - | - |
| 2026-12-16T22:18:57Z | implementacion | agente:a8ea3fe209a19c95a | 10 | 37675 | 94215 | 9338 | 7 | 141238 | - | - |
| 2026-12-16T22:18:57Z | implementacion | agente:a92b16ebd90fe4847 | 24 | 52334 | 420291 | 8480 | 20 | 481129 | - | - |
| 2026-12-16T22:18:57Z | implementacion | agente:a92ca87be0c7e2587 | 62 | 129181 | 2821683 | 24092 | 13 | 2975018 | - | - |
| 2026-12-16T22:18:57Z | implementacion | agente:a96ecef3f900c58e6 | 82 | 111869 | 3534103 | 17894 | 3 | 3663948 | - | - |
| 2026-12-16T22:18:57Z | implementacion | agente:a9b43241ac9bef04c | 44 | 57212 | 841448 | 10611 | 29 | 909315 | - | - |
| 2026-12-16T22:18:57Z | implementacion | agente:aacac75d104866dc9 | 36 | 107731 | 1582238 | 14140 | 1 | 1704145 | - | - |
| 2026-12-16T22:18:57Z | implementacion | agente:abbf8cf8bcfba645e | 70 | 142850 | 3969044 | 32922 | 1 | 4144886 | - | - |
| 2026-12-16T22:18:57Z | implementacion | agente:abd69fde897f377be | 98 | 137031 | 5462308 | 28445 | 18 | 5627882 | - | - |
| 2026-12-16T22:18:57Z | implementacion | agente:abf172f993c856419 | 40 | 126111 | 2069665 | 23555 | 4 | 2219371 | - | - |
| 2026-12-16T22:18:57Z | implementacion | agente:ac88acfcfa3cfc61b | 34 | 47851 | 567743 | 11123 | 25 | 626751 | - | - |
| 2026-12-16T22:18:57Z | implementacion | agente:adc0a7937a1f7d12d | 12 | 46182 | 161940 | 5891 | 12 | 214025 | - | - |
| 2026-12-16T22:18:57Z | implementacion | agente:ae7ad63ed6b49905c | 8 | 35106 | 65766 | 9346 | 6 | 110226 | - | - |
| 2026-12-16T22:18:57Z | implementacion | agente:aeabc160d0ddcdf70 | 38 | 70712 | 804767 | 18069 | 29 | 893586 | - | - |
| 2026-12-16T22:18:57Z | implementacion | agente:aedcbf1926bc6eef2 | 90 | 158922 | 5641464 | 46734 | 5 | 5847210 | - | - |
| 2026-12-16T22:18:57Z | implementacion | agente:af45993108c033b77 | 62 | 127462 | 3111540 | 17434 | 5 | 3256498 | - | - |
| 2026-12-16T22:18:57Z | implementacion | agente:af5650563c63caadc | 32 | 59456 | 626205 | 11119 | 22 | 696812 | - | - |
| 2026-12-16T22:18:57Z | implementacion | agente:afcfbf5abfb8dc064 | 18 | 41427 | 245074 | 5181 | 14 | 291700 | - | - |
| 2026-12-16T22:22:00Z | revision | agente:a9e1e380e250af72a | 36 | 118068 | 1570305 | 11527 | 3 | 1699936 | 1 | - |
| 2026-12-16T22:24:28Z | revision | agente:aed88199ca9682e85 | 22 | 145212 | 1161323 | 16895 | 11 | 1323452 | 2 | - |

## Autorrevision

- code-quality-reviewer — 8bbf63d0
- 4D — 8bbf63d0: sin codigo en TaskCodeTwo; helper buscado (no aplica), usos buscados (menciones a GitHub y PoC en «No verificado» de F1-12: se deja la adenda al final sin reescribir el historico), criterios citados (los 4), 0 tests mutados (las mutaciones estan en las tareas de Topoplanet)
- code-quality-reviewer — 6e42efa1
- 4D ronda 2 — 6e42efa1: usos buscados (todas las menciones al panel y a doctor en la adenda y el Resultado), criterio 4 partido, sin tests (documentacion)

## Verificacion de documentacion

- 2026-12-16T22:24:29Z: la tarea solo cambia documentacion (11 fichero(s) dentro de rutas_documentacion de "develop"); no se ejecuta `cargo xtask verificar --perfil rapida`, sin comprobacion de documentacion declarada

## Duracion

- Estimada: 160 min
- Real (de la rama abierta al cierre con merge, sin pausas): 358 min
- Paso de la hora: 358 min reales frente a 160 estimados
- Cierre (finish): 9 s, de 2026-12-16T22:24:29Z a 2026-12-16T22:24:38Z
