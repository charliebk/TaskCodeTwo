---
formato: 2
id: "TASK-194"
titulo: "primera-tarea.sh: MENORES de la revision de TASK-071a"
tipo: "fix"
sprint: 0
etiquetas: ["distribucion", "ci"]
complejidad: "simple"
carril: "riesgo-alto"
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "fix/task-194-primera-tarea-sh-menores-de-la-revision"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "opus", skills: [], regla: null, agentes: ["taskcodetwo:brainstorm-arquitectura", "taskcodetwo:brainstorm-riesgos", "taskcodetwo:brainstorm-testing", "taskcodetwo:brainstorm-dominio", "taskcodetwo:brainstorm-unificador"], reglas: ["M07", "S02", "S05", "S14"], avisos: ["no-instalado:taskcodetwo:brainstorm-arquitectura", "no-instalado:taskcodetwo:brainstorm-riesgos", "no-instalado:taskcodetwo:brainstorm-testing", "no-instalado:taskcodetwo:brainstorm-dominio", "no-instalado:taskcodetwo:brainstorm-unificador"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "opus", skills: [], regla: null, reglas: ["M07"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "opus", skills: ["taskcodetwo:code-quality-reviewer"], regla: null, reglas: ["M07", "S09", "S11", "S12", "S14", "S16"], senales: ["puertas-seguridad:ruta:.github/**"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer"]}
estimacion:
  calculada: "2026-12-23T20:19:02Z"
  nivel: "repo"
  n: 266
  por_fase: {implementacion: [45, 70], rondas: [0, 41], cierre: [37, 64]}
  total: [98, 152]
  agente: null
tokens_diseno: 9856937
tokens_implementacion: 9501473
tokens_revision: 2713864
creado: "2026-12-13"
actualizado: "2026-12-23"
dependencias: []
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Cerrar MEN-1, MEN-2, MEN-4 y MEN-5 de la revision de TASK-071a sobre .github/scripts/primera-tarea.sh y el job primera-tarea de release.yml

## Criterios de aceptacion
- [ ] Con tope=plan, primera-tarea.sh exige motivo=origin; un plan que falla por otra causa sale en rojo (MEN-1)
- [ ] El binario se elige por el sufijo del sistema en SHA256SUMS, con trap de limpieza y aviso del LOCALAPPDATA real en la cabecera (MEN-4)
- [ ] La prueba negativa del canal ejecutable falla si la descarga falla, e instalar.md dice que comprueba el script (MEN-2)
- [ ] instalar.md anota los sistemas fuera de la matriz: win-arm64, darwin-x64, linux-arm64 (MEN-5)

## Autorrevision

- 4D — cea949b1: helper buscado (rojo, paso, bajar, hash_de, ejecutable reutilizados; patrones trap y una-sola-linea de install.sh; tabla de alias copiada de install.sh/install.ps1 con comentario de origen), usos buscados (2 usos de ejecutable), criterios citados (MEN-1, MEN-2, MEN-4, MEN-5 y Decision 10), 26 tests mutados

## Resultado

Se cierran MEN-1, MEN-2, MEN-4 y MEN-5 de la revision de TASK-071a sobre `.github/scripts/primera-tarea.sh` y `docs/distribucion/instalar.md`. `release.yml` no cambia.

### Implementado (cea949b1)

- **MEN-1.** Con `tope=plan`, el script exige `motivo=origin`. Cualquier otro motivo, o ninguno, da rojo y vuelca la salida de `plan`.
- **Decision 10, tras P0.** Con una ruta Windows normal (`C:/...`), `partir_url` lee el remoto bare como scp con host `c` y da `motivo=plataforma`. El script fija ahora `origin` con `file://` (`cygpath -m` en Windows), asi que da `origin` en todos los sistemas.
- **MEN-4.**
  - El binario se elige por el sufijo literal `-<alias>[.exe]`, con exactamente una linea o rojo antes de descargar.
  - El alias usa la misma regla que `install.sh` e `install.ps1`: Rosetta y registro nativo en Windows. Un sistema sin alias da rojo.
  - `trap` de EXIT, INT y TERM con `cd /`.
  - La cabecera avisa del `LOCALAPPDATA` y el HOME reales, y de que la instalacion sobrescribe `tc2.exe`.
- **MEN-2.**
  - `ejecutable` devuelve 0, 1 o 2: descarga fallida, que ademas borra el fichero a medias, frente a hash que no casa.
  - La prueba negativa exige 1.
  - `instalar.md` dice que el canal ejecutable comprueba el script, y remite a `instaladores-ensayo` para la garantia del producto.
- **MEN-5.** `instalar.md` anota `win-arm64`, `darwin-x64`, `linux-arm64` y alpine como fuera de la matriz de `primera-tarea`, aunque otros jobs los prueban. Tambien pone el alias en la tabla y la nota de los runners `-latest`.

### Evidencia

- `tc2 verificar --perfil rapida` en verde sobre cea949b1 (2864 s).
- Pruebas locales aisladas: LOCALAPPDATA, HOME, USERPROFILE, APPDATA, TMPDIR, TEMP y TMP propios, `TC2_NO_MODIFY_PATH=1` y puerto propio.
  - Unos 26 casos, cada uno con su mutacion. Todas las mutaciones mueren salvo la de P9c (`cd /`), que sigue viva porque el sh de Git borra igual el directorio de trabajo. Se mantiene para otros sistemas.
  - P0b, con el `tc2` de develop: `motivo=origin` con ruta normal.
  - P16, contra la release publicada `v0.1.0-rc.1` (aislada): elige `tc2-0.1.0-rc.1-win-x64.exe` entre seis lineas.
- Testigo del `tc2.exe` real y del PATH de usuario: identico antes y despues de cada tanda.
- No verificado: dash, macOS y Linux reales, hasta el primer run del job `primera-tarea` en CI.

### Revision (revisor opus independiente, ronda 1)

Veredicto verde: 0 CRITICO, 0 IMPORTANTE y 1 MENOR, aceptado (ciclo corto).

- **H1 MENOR** (`primera-tarea.sh:56`): ninguna prueba envia INT o TERM. Si se quita el `exit 1` de ese `trap`, la bateria sigue en verde, y tras la senal el script continuaria con `$tmp` ya borrado.

### Seguimientos

- H1.
- `partir_url` lee `C:/...` como scp con host `c`; deberia tratar una letra de unidad como ruta local.
- Comparar los hashes entre los canales `linea` y `ejecutable`.
- Prueba `xtask` de la vineta MEN-5 frente a la matriz.
- MEN-3, y el cuarto punto de MEN-4 (`init`, `new` y `plan` con el HOME real), que solo se avisa en la cabecera.

## Duracion

| fase | estimado_min | real_min | error_min | relativo | razon |
|---|---|---|---|---|---|
| implementacion | 45 | 65 | 20 | 0.31 | 0.69 |
| rondas | 0 | 0 | 0 | 0.00 | 0.00 |
| cierre | 37 | 7 | 30 | 4.34 | 5.34 |
| total | 98 | 72 | 26 | 0.35 | 1.35 |

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-22T07:12:05Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-23T19:53:56Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-23T20:09:39Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-23T20:09:52Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-23T20:17:54Z | replanificar | automatico | agente | 0.1.0-rc.1 |
| 2026-12-23T20:18:47Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-23T20:19:02Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-23T21:19:06Z | review | automatico | agente | 0.1.0-rc.1 |
| 2026-12-23T21:26:02Z | finish | automatico | persona | 0.1.0-rc.1 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-23T21:26:02Z | diseno | agente:a002d54965b4fc979 | 12 | 36746 | 129138 | 6325 | - | 172221 | - | - |
| 2026-12-23T21:26:02Z | diseno | agente:aaa4282536da5ed49 | 36 | 102193 | 1473661 | 14033 | - | 1589923 | - | - |
| 2026-12-23T21:26:02Z | diseno | agente:a546aef1ed0c60ec8 | 30 | 119465 | 1329571 | 20599 | - | 1469665 | - | - |
| 2026-12-23T21:26:02Z | diseno | agente:a78223650be71916e | 52 | 133070 | 2481244 | 29926 | - | 2644292 | - | - |
| 2026-12-23T21:26:02Z | diseno | agente:a3a4ad8bbca4e8cb9 | 50 | 134162 | 2481714 | 21454 | - | 2637380 | - | - |
| 2026-12-23T21:26:02Z | diseno | agente:a4414716429dc1f47 | 26 | 112864 | 1202969 | 27597 | - | 1343456 | - | - |
| 2026-12-23T21:26:02Z | implementacion | agente:a2380d091cb55ac9a | 140 | 164209 | 9272651 | 64473 | - | 9501473 | - | - |
| 2026-12-23T21:26:02Z | revision | agente:ada345ebb7fc0c57c | 44 | 147858 | 2541377 | 24585 | - | 2713864 | - | - |

## Modelos

| fuente | modelo |
|---|---|
| agente:a002d54965b4fc979 | claude-sonnet-5-5 |
| agente:a2380d091cb55ac9a | claude-opus-5-5 |
| agente:a3a4ad8bbca4e8cb9 | claude-opus-5-5 |
| agente:a4414716429dc1f47 | claude-opus-5-5 |
| agente:a546aef1ed0c60ec8 | claude-opus-5-5 |
| agente:a78223650be71916e | claude-opus-5-5 |
| agente:aaa4282536da5ed49 | claude-opus-5-5 |
| agente:ada345ebb7fc0c57c | claude-opus-5-5 |
