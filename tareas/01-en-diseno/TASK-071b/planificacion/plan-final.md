# Plan — TASK-071b: ensayo cronometrado de la guia y marketplace (parte b de TASK-071)

(Es la respuesta del unico rol de brainstorm, arquitectura, volcada aqui por
quien orquesta. Con un solo rol no hay unificador; el plan senala lo que ese
rol no cubrio.)

## Enfoque propuesto

Duracion estimada: 60 min (de la rama abierta al cierre con merge; senales: 0 ficheros de codigo previstos, 0 capas, 3 criterios; la 071a estimo 50 y tardo 118, el margen cubre la espera de CI y de Carlos)

La tarea no toca codigo de produccion: es una medicion y dos hallazgos.

1. **Preparar el ensayo (quien orquesta, ~10 min).** Clon de
   `charliebk/taskcodetwo-e2e-github` en
   `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-071-guia`, variables de la
   App del agente ya existentes en el entorno (sin leer ni mostrar claves),
   `tc2` de esta maquina (Windows) en el PATH del subagente. Inicio = `date -u`
   al entregar al subagente la unica instruccion «sigue `docs/guia.md`», sin
   contexto del proyecto.
2. **Ejecutar.** El subagente sigue solo `docs/guia.md` (secciones 1 a 5:
   doctor, alta, plan y approve, implementacion, review y finish). En `review`
   el PR queda abierto; se avisa a Carlos, que lo aprueba el. Cada espera
   (CI, aprobacion de Carlos) se anota con inicio y fin en UTC y se resta. Fin
   = `date -u` con la tarea terminada segun la guia.
3. **Evidencia.** Ordenes de la transcripcion del subagente, tal cual. Neto =
   fin − inicio − esperas. Todo a `## Resultado`: inicio, fin, ordenes,
   esperas, neto y tropiezos con la guia. Si la guia falla, hallazgo; no se
   corrige aqui salvo typo trivial.
4. **Marketplace (N6).** Re-comprobar con `git ls-files plugin` (hoy
   `plugin/bin/tc2`, `tc2.cmd`, `tc2.ps1`, `plugin/skills/auto/SKILL.md`) y
   `grep -n "cli.lock" plugin/bin/tc2` (se cita la linea que de el grep).
   Celda «no verificado — N6» con esa evidencia y tarea de seguimiento
   «plugin instalable» con `taskctl new` (`.claude-plugin/plugin.json`,
   `cli.lock`, alcance de skills).
5. **Tabla sistema × canal en `## Resultado`**: ejecutable, linea y
   marketplace por sistema, a partir del run 49107490333 de la 071a y del
   ensayo propio; celdas «verificado en <runner>» o «no verificado —
   <motivo>»; filas no cubiertas por la matriz (macOS x64, Linux arm64,
   Windows arm64) anotadas.
6. **Cierre.** Borrar `task-071-guia` tras comprobar que no hay nada sin
   subir; espera de Carlos registrada como espera de persona; ciclo corto.

MEN-1, MEN-2, MEN-4 y MEN-5 de la 071a no los necesita este plan (el ensayo
no usa `primera-tarea.sh` y no hay release real): pasan a una tarea de
seguimiento propia, tras comprobar que no existe ya.

## Reutilizacion (Regla 4D)

- `docs/guia.md`: objeto del ensayo; no se copia ni se resume.
- Repo E2E `charliebk/taskcodetwo-e2e-github` y la App del agente con sus
  variables: los de los E2E existentes.
- Tabla de «Como se prueba» de `docs/distribucion/instalar.md` y run
  49107490333: fuente de las celdas ya verificadas; se citan, no se repiten.
- Formato de `## Resultado` el de la 071a; carpetas temporales segun la regla
  de `pruebas-claude` y borrado al terminar.
- Nada de codigo ni scripts nuevos: `primera-tarea.sh` mide una instalacion en
  CI hasta `new`/`plan`; el ensayo mide a un agente siguiendo la guia hasta
  `finish`. Son mediciones distintas.

## Lo que el rol no cubrio

- Riesgos del ensayo (agente atascado, CI lenta, guia rota en Windows): solo
  lo de «Riesgos aceptados»; no se lanzo el rol de riesgos.
- Contenido de la tarea «plugin instalable» (manifiesto, skills): fuera.
- Plan de pruebas redactado por arquitectura, sin rol de testing.
- Reglas de producto (que la guia quepa en una pagina, tope razonable): no
  evaluadas.

## Riesgos aceptados y que los contiene

- Subagente atascado: tope de 25 min netos; pasado, «no completado en el
  tope» con la orden donde se paro. Resultado valido.
- Windows real: instala en el `LOCALAPPDATA` real (MEN-4); se usa el binario
  de esta maquina y un clon aparte; no se ejecuta `primera-tarea.sh`.
- Medicion contaminada: el orquestador no ayuda a mitad; si interviene, se
  anota como «ayuda» y se resta.
- Esperas mal restadas: inicio y fin en UTC de cada espera y comprobacion
  neto + esperas = fin − inicio.
- N8: el repo E2E declara GitHub; si `plan` rechaza igual, hallazgo.
- Secretos: nunca se leen ni se muestran; la transcripcion se revisa antes de
  pegarla en `tarea.md`.

## Plan de pruebas

Sin codigo: las pruebas son comprobaciones ejecutables sobre la evidencia.

- Criterio 1 (3): aritmetica `neto == fin − inicio − esperas` (mutacion: no
  restar la espera de Carlos, rojo); ordenes de `## Resultado` = las de la
  transcripcion (mutacion: borrar una, rojo); estado final terminada y PR
  aprobado por Carlos con `gh pr view` (mutacion: cortar en review, rojo).
- Criterio 2 (2): `git ls-files plugin` sin `plugin.json` ni `cli.lock` y la
  linea del grep citada (mutacion: citar la 243 de la auditoria, rojo); la
  tarea de seguimiento en `taskctl board` y nombrada en la celda (mutacion:
  no crearla, rojo).
- Criterio 3 (2): ninguna celda vacia, todas «verificado en » o «no verificado
  — » (mutacion: celda «n/a», rojo); cada «verificado» cita run o maquina y
  marketplace «no verificado — N6» en todos (mutacion: «verificado» sin
  evidencia, rojo).

Mas de uno por criterio: cada uno puede quedar falso por cifra, fuente o
llegada.

## Lo que necesita decision de una persona

Decisiones tomadas con la opcion recomendada (cadena automatica: «si necesita
respuestas escoge la recomendada»):

1. Tope del ensayo: 25 min netos; si se supera, se cuenta como resultado. Si.
2. MEN-1, MEN-2, MEN-4 y MEN-5 de la 071a a una tarea de seguimiento. Si.
3. Carlos aprueba el PR del ensayo cuando se le avise; su espera se resta
   como espera de persona (ya decidido por Carlos en la TASK-071).
4. Si el ensayo encuentra la guia rota, se corrige en una tarea aparte.
