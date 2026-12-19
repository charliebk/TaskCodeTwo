---
formato: 2
id: "TASK-191"
titulo: "plataforma.api solo hacia el host de origin o una lista local (F9-6 N2)"
tipo: "fix"
sprint: 9
etiquetas: ["seguridad"]
complejidad: null
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "fix/task-191-plataforma-api-solo-hacia-el-host-de-ori"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: null
tokens_implementacion: 9376977
tokens_revision: 8742331
creado: "2026-12-13"
actualizado: "2026-12-13"
dependencias: []
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

La auditoria externa F9-6 (docs/auditoria/AUDITORIA-EXTERNA-2026-12-13.md, N2, ALTO, reproducido) muestra que con un host propio plataforma.api se lee de la config de origin/develop sin exigir que coincida con el host de origin: quien escribe en develop desvia los tokens TC2_TOKEN_* del equipo a su servidor. Exigir que el host de la api sea el de origin o este en una lista local de la maquina, fuera del repo.

## Criterios de aceptacion
- [x] Con origin en un host propio y plataforma.api en otro host, tc2 board y el resto de ordenes con plataforma rechazan sin mandar ninguna peticion (test con mock en tests/plataforma.rs que cuenta peticiones)
- [x] Un host de api distinto declarado en la lista local de la maquina se acepta (test)
- [x] El caso N2 de la auditoria entra en el catalogo de fixtures/inyeccion/casos.json con su test

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-13T18:14:05Z | plan | automatico | persona | 0.22.0 |
| 2026-12-13T18:15:55Z | approve | automatico | automatico | 0.22.0 |
| 2026-12-13T18:15:56Z | start | automatico | persona | 0.22.0 |
| 2026-12-13T18:46:56Z | review | automatico | persona | 0.22.0 |
| 2026-12-13T18:56:14Z | review | automatico | persona | 0.22.0 |
| 2026-12-13T23:06:56Z | review | automatico | persona | 0.22.0 |
| 2026-12-13T23:36:21Z | finish | automatico | persona | 0.22.0 |

## Resultado

**Implementado.** Con `origin` en un host propio, la `api` de la clave
`plataforma` (leida de `origin/develop`) tiene que estar en el host de
`origin` (cualquier puerto) o en la lista local de la maquina `TC2_API_HOSTS`
(hosts o `host:puerto` separados por comas). Si no, `detectar` rechaza antes
de crear el adaptador: ninguna peticion, ningun token (N2 de la auditoria).
- La lista se lee con los tokens (`Credenciales::hosts_api`), no del repo.
- Mensaje `API_OTRO_HOST`; en `board`, `plataforma=api-otro-host` y un aviso
  que nombra `TC2_API_HOSTS` (ronda 1).
- Sin excepcion para 127.0.0.1: los tests con mock lo declaran.
- Adendas en F1-13 (decision 7) y F1-8.

**Evidencia.** Tests de `identidad`, `tablero`, `init`, `seguridad`,
`inyeccion` y los unitarios de `deteccion` en verde. Caso SEG-11 (superficie
nueva `credenciales`, activo A5) en `tests/identidad.rs` con control
positivo; tramo negativo en el test de `board` (0 peticiones al mock).
Mutaciones: sin la comprobacion de host, lista que acepta todo, SEG-11 sin
comprobacion y `consulta_de_deteccion` fija: todas en rojo.

**Revision.**
- Ronda 1: rust aprobada (MEN-1 aceptado: misma maquina que `origin` con
  otro puerto se admite sin lista; el host es la plataforma. MEN-2: el mismo
  aviso que IMP-1 de calidad, corregido). Calidad cambios-solicitados: IMP-1
  (`board` decia «configura la clave plataforma») corregido con
  `api-otro-host`; MEN-1 (los tests de `init` no cubren el rechazo; lo
  cubren `identidad` y `tablero`) y MEN-2 (`TC2_API_HOSTS` solo en ADR y
  mensajes, no en la guia) aceptados.
- Ronda 2 (tope): rust aprobada (MEN-3 comentario de `doctor` y MEN-4 comparar
  la clave exacta de `API_OTRO_HOST`: corregidos). Calidad
  cambios-solicitados: IMP-1 (`espejo` seguia mandando a configurar la clave)
  corregido con `causa=api-otro-host` y su propio mensaje.
- Ronda 3 (extra, por la regla de la cadena): aprobada por los dos
  revisores; IMP-1 de calidad, MEN-3 y MEN-4 verificados. Notas aceptadas:
  textos casi iguales en los avisos de `board` y `espejo`; `doctor` no tiene
  texto propio para `api-otro-host` (solo el valor `plataforma=`).

## Autorrevision
- rust-wasm-reviewer — 1cd761e1
- code-quality-reviewer — 1cd761e1
- 4D — 1cd761e1: helper buscado (partir_url y Base para el host; el lector de entorno de credenciales.rs en vez de std::env nuevo; comun::catalogo y el mock que cuenta peticiones), usos buscados (los tres llamadores de detectar: identidad::destino_de/destino_de_url con board, review y resolver, e init/inventario), criterios citados (1: rechazo sin peticiones en identidad y board; 2: TC2_API_HOSTS acepta; 3: SEG-11), 3 tests mutados (sin la comprobacion de host, lista que acepta todo, SEG-11 sin la comprobacion: cada uno rojo)

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-13T18:46:56Z | implementacion | sesion:d579cd00-f56b-4aed-a2cb-784b334c6317 | 80 | 47050 | 9305533 | 24314 | 26 | 9376977 | - | - |
| 2026-12-13T18:56:03Z | revision | agente:ab6c898d7c1574089 | 28 | 105855 | 1200461 | 9139 | 2 | 1315483 | 1 | rust-wasm-reviewer |
| 2026-12-13T18:56:03Z | revision | agente:a82b24060fd94ba83 | 34 | 110536 | 1522451 | 11432 | 6 | 1644453 | 1 | code-quality-reviewer |
| 2026-12-13T23:06:54Z | revision | agente:a057adc5659ee42c5 | 38 | 139166 | 1930644 | 27230 | 15 | 2097078 | 2 | rust-wasm-reviewer |
| 2026-12-13T23:06:54Z | revision | agente:a6fe1a4298de48229 | 24 | 116830 | 1055334 | 16790 | 7 | 1188978 | 2 | code-quality-reviewer |
| 2026-12-13T23:11:43Z | revision | agente:a9974b87eb5fceb12 | 28 | 81794 | 1159055 | 12660 | 5 | 1253537 | 3 | code-quality-reviewer |
| 2026-12-13T23:11:43Z | revision | agente:a1a33e22506f63dcf | 26 | 93227 | 1135116 | 14433 | 12 | 1242802 | 3 | rust-wasm-reviewer |
- rust-wasm-reviewer — 2e009756
- code-quality-reviewer — 2e009756
- 4D ronda 1 — 2e009756: helper buscado (la clave del diagnostico como en init::motivo_de_deteccion; el patron de avisos de board por valor de plataforma), usos buscados (todos los match de Consulta: tablero, espejo y el nombre; conectar_produccion es el unico que convertia el rechazo), criterios citados (IMP-1 calidad y MEN-2 rust: el aviso nombra TC2_API_HOSTS), 1 test mutado (consulta_de_deteccion siempre NoConfigurada: rojo)
- rust-wasm-reviewer — 71279744
- code-quality-reviewer — 71279744
- 4D ronda 2 — 71279744: helper buscado (el patron de motivo y diagnostico de espejo; la clave del Texto del catalogo para comparar exacta), usos buscados (todos los match de Consulta: tablero, espejo y doctor), criterios citados (IMP-1 calidad r2: espejo nombra TC2_API_HOSTS; MEN-3 y MEN-4 rust), 1 test mutado (espejo con el mensaje antiguo: rojo)

## Rondas extra
- Ronda 3: la decide el agente por la regla de la cadena de Carlos (escoger lo recomendado sin preguntar): verificar con un revisor la correccion de espejo (IMP-1 de calidad, ronda 2), que nadie ha reproducido aun.

## Duracion

- Estimada: 55 min
- Real (de la rama abierta al cierre con merge, sin pausas): 320 min
- Paso de la hora: 320 min reales frente a 55 estimados
- Cierre (finish): 1472 s, de 2026-12-13T23:11:49Z a 2026-12-13T23:36:21Z
