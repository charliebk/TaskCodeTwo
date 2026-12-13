# Plan — TASK-071: F9-9a Prueba de instalacion en maquinas limpias

(Respuesta del unico rol de brainstorm, arquitectura, volcada por quien orquesta. Sin unificador; lo que el rol no cubrio, en su seccion.)

## Enfoque propuesto

Duracion estimada: 50 min (parte a del troceo; la tarea entera estimaba 100 min)

Senales: 1 workflow nuevo, 1 script nuevo, 1 ampliacion de docs, 2 ensayos con red, 2 dependencias. Pasa de 60 min: se trocea en a (50) y b (50).

**Hechos comprobados por el rol (lectura de ficheros):**
- `release.yml` ya prueba los 6 binarios y `install.sh` / `install.ps1` en runners nativos y alpine, contra `127.0.0.1` (`instaladores-ensayo`) y contra la release publica (`verificar-instaladores`).
- `docs/distribucion/instalar.md` dice que los runners no son maquinas limpias (traen curl, gh, Node) y que la prueba en limpio es de F9-9a.
- Ninguna prueba mide la «primera tarea»: hoy se llega a `tc2 --version`.
- `docs/guia.md` (F8-5): `doctor`, `identidad`, `new`, `plan`, `approve`, `start`, `guardar`, `review`, `resultado`, `finish`, desde un repo ya preparado.
- Marketplace: N6 de la auditoria del 2026-12-13 sigue vigente (`plugin/` sin `plugin.json` ni `cli.lock`).

**Recomendacion:**
1. **Cada sistema por runners hospedados gratis**, con un workflow nuevo `instalacion-limpia.yml` (`workflow_dispatch`): `windows-latest`, `macos-latest`, `ubuntu-latest`, un contenedor `ubuntu:24.04` pelado y alpine (imagen de `humo.sh`). Primer paso: quitar `gh`, `node` y perfiles del PATH; `curl` o `Invoke-RestMethod` se quedan. Un runner es lo mas limpio posible, no una maquina limpia: se dice asi. Windows real en esta maquina, opcional: Windows Sandbox solo si ya esta activado, o un perfil nuevo que se borra; no se instala nada. Sin macOS ni Linux fisicos: limite anotado.
2. **«Primera tarea hecha» medible en CI**: `.github/scripts/primera-tarea.sh` mide en UTC desde la linea de instalacion hasta `review` (PR abierto) contra el repo E2E publico `charliebk/taskcodetwo-e2e-github`, con la App del agente como secreto. Sin remoto bare (N8 lo impide). `finish` exige aprobacion de una persona: en CI se llega a `review`; de punta a punta, en el ensayo de la guia. N4 (`init` sin workflow) se anota, no se arregla aqui.
3. **Marketplace: hallazgo, no se finge.** Celda «no verificado — N6» con evidencia y tarea de seguimiento «plugin instalable».
4. **Ensayo cronometrado de la guia** (parte b): un subagente sin contexto lee solo `docs/guia.md` y trabaja en un clon preparado del repo E2E en `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-071-guia` (se borra al terminar). Inicio y fin en UTC los toma quien orquesta (`date -u`); ordenes de la transcripcion; esperas de CI y de persona restadas; tiempo neto = fin − inicio − esperas.

## Reutilizacion (Regla 4D)

- `.github/scripts/probar-instalador.sh` (modo `publico`) y `release-ensayo.sh` (`ensayo_montar`, `ensayo_servir`): se llaman, no se copian.
- `humo.sh`: su linea `imagen=`, como en `release.yml`.
- El repo E2E y la App del agente de los E2E.
- `tc2 doctor --recursos` para comprobar el estado limpio.
- Nuevo: `instalacion-limpia.yml` (`release.yml` solo corre en tags o rutas y ya tiene ~10 jobs) y `primera-tarea.sh` (nada mide el ciclo). La matriz de sistemas se declara una vez y el informe cita los otros 4 sitios de `release.yml`.

## Lo que el rol no cubrio

- Casos limite de las pruebas (testing), por donde se rompe (permisos del token, limites de tasa, SmartScreen, Gatekeeper, antivirus) y reglas de dominio.
- Sin macOS ni Linux fisicos: en esos sistemas la prueba no es de maquina limpia real.

## Riesgos aceptados y que los contiene

- Marketplace no instalable (N6): hallazgo, seguimiento, celda «no verificado»; F9-9 no publica 2.0.0 sin cerrarlo.
- Runners no limpios: PATH limpiado y contenedores pelados; limite escrito.
- Secreto de la App en CI: `permissions` minimos y el repo E2E como unico destino.
- Arranque en frio de los runners: se mide desde la linea de instalacion.
- Subagente contaminado por memoria o CLAUDE.md: carpeta temporal fuera del repo, solo `guia.md`, comprobacion de la transcripcion.

## Plan de pruebas

- Criterio 1: T1 job `primera-tarea` en 3 SO + 2 contenedores, rojo si `segundos` > 900 o falta `tc2 --version` (mutacion: `sleep 960`); T2 rojo si el PATH conserva `gh` o `node` (mutacion: no limpiar); T3 con `SHA256SUMS` alterado no queda `tc2` (reutiliza `probar-instalador.sh`).
- Criterio 2: T4 tabla 3 sistemas × 3 canales sin celdas vacias en `## Resultado`; T5 celda de marketplace «no verificado — N6» mientras falten `plugin.json` y `cli.lock`.
- Criterio 3: T6 inicio y fin UTC, ordenes, esperas y tiempo neto en `## Resultado`; T7 la transcripcion del subagente no lee fuera de `docs/guia.md`.

## Lo que necesita decision de una persona

Decidido por Carlos el 2026-12-13 (respuesta directa):
1. **Subir el workflow `instalacion-limpia.yml` a `charliebk/TaskCodeTwo` y publicar una prerelease de prueba** (`v<version>-prueba.1`, sin tocar `latest`) para probar la linea real: si.
2. **El PR del ensayo de la guia lo aprueba Carlos**: se le avisa cuando este listo y la espera se resta como espera de persona.

Por delegacion de Carlos (la recomendada):
3. Windows limpio en esta maquina: no instalar nada; Windows Sandbox solo si ya esta activado, si no un perfil nuevo que se borra.
4. Marketplace: tarea de seguimiento «plugin instalable» (N6) al cerrar; F9-9 bloqueada hasta que exista.

## Troceo

### Parte a: workflow de instalacion limpia y primera tarea en CI

Objetivo: un workflow `instalacion-limpia.yml` que instala `tc2` por ejecutable y por la linea de internet en Windows, macOS, Linux y contenedores pelados con el PATH limpio, y un script `primera-tarea.sh` que mide en UTC desde la linea de instalacion hasta `review` contra el repo E2E; ejecutado en GitHub contra la prerelease de prueba, con `docs/distribucion/instalar.md` actualizado con lo verificado.

- [ ] `.github/workflows/instalacion-limpia.yml` instala por ejecutable (descarga y `SHA256SUMS`) y por la linea de internet en `windows-latest`, `macos-latest`, `ubuntu-latest` y contenedores pelados, con `gh` y `node` fuera del PATH
- [ ] `.github/scripts/primera-tarea.sh` mide desde la linea hasta `review` contra el repo E2E y escribe `primera-tarea ok segundos=N sistema=...`, en rojo si pasa de 900 s
- [ ] `docs/distribucion/instalar.md`, seccion «Como se prueba», dice lo verificado en cada runner y lo que no

Duracion estimada: 50 min

### Parte b: ensayo cronometrado de la guia y marketplace

Objetivo: un subagente sin contexto sigue solo `docs/guia.md` desde un repo E2E preparado hasta tarea terminada (con la aprobacion del PR de Carlos), con inicio y fin en UTC, ordenes, esperas restadas y tiempo neto; el marketplace queda como hallazgo N6 con su tarea de seguimiento, y el `## Resultado` lleva la tabla sistema × canal.

- [ ] Ensayo de `docs/guia.md` con un subagente sin contexto: inicio y fin en UTC, ordenes, esperas restadas y tiempo neto en `## Resultado`
- [ ] Hallazgo del marketplace (N6) con evidencia y tarea de seguimiento creada
- [ ] `## Resultado` con la tabla sistema × canal (ejecutable, linea, marketplace) y cada celda «verificado en <runner>» o «no verificado — <motivo>»

Duracion estimada: 50 min

## Troceo aceptado

Troceo aceptado por una persona el 2026-12-13: TASK-071a, TASK-071b, todas en la misma rama. Este plan es el de TASK-071a; las demas partes se planifican al empezarlas.
