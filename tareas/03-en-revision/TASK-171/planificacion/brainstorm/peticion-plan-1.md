# Peticion de redaccion del plan — TASK-171 (ronda 1)

- Tarea: TASK-171 — F9-0 Rectificar el H9: piloto unico en Topoplanet
- Tipo: feature · Complejidad declarada: simple
- Ronda: 1
- Fecha: 2026-12-01
- Rol: `brainstorm-arquitectura` — lanzalo con el agente de ese mismo nombre
- Quien orquesta vuelca tu respuesta en: `../plan-final.md`

**Esta tarea se planifica con un solo rol y no hay unificador**: tu respuesta ES el plan final. Redactala con las secciones de abajo; quien orquesta la vuelca tal cual en `plan-final.md` (tu no escribes ficheros), sin salida intermedia que consolidar.

## Tu pregunta

> Dado lo que ya existe, ¿donde encaja este cambio y que forma tiene?

## Que miras

- Los modulos y ficheros que ya resuelven algo parecido, para extenderlos en vez de duplicarlos.
- Que se crea nuevo, que se extiende y en que orden se construye.
- Los limites que el cambio cruza: contratos publicos, formatos de fichero, esquemas.
- El precedente interno mas cercano: como se resolvio la ultima vez un problema de esta forma.

## Que NO miras

Que lo mires solo tu no te autoriza a cubrirlo todo: lo que queda fuera de tu pregunta no se mira, pero se DICE. Anota en el plan lo que no cubres, para que quien lo apruebe sepa que ese lado no se ha revisado:

- Como se prueba (es del rol de testing).
- Por donde se rompe (es del rol de riesgos).
- Las reglas de negocio (son del rol de dominio).

## Complejidad: declarada frente a heuristica

- Declarada en la tarea: **simple**
- Heuristica (0 puntos): **trivial**
- Senales encontradas:
  (ninguna senal encontrada — el texto de la tarea no aporta ninguna)

Los dos niveles NO coinciden. Se lanzan 1 rol, que es el mayor de los dos numeros: infraestimar sale caro y sobreestimar es barato. La discrepancia se te senala aqui a proposito — puede significar que el enunciado de la tarea no refleja lo que de verdad cuesta.

## Que tiene que traer el plan final

Una seccion `## <nombre>` por viñeta, con el nombre literal que abre la viñeta y en este orden (approve busca la linea de la duracion y la seccion de reutilizacion):

- Enfoque propuesto: empieza por la linea `Duracion estimada: N min` (de la rama abierta al cierre con merge, con sus senales) y sigue con lo concreto: que se crea, que se extiende, en que orden.
- Reutilizacion (Regla 4D): lo que ya existe en el repo y se va a usar (helpers, funciones, fixtures, tests), buscado ANTES de proponer nada nuevo; y lo que se crea nuevo, con el motivo de no reutilizar lo que hay. Duplicar un helper que ya existe es un hallazgo IMPORTANTE.
- Lo que el rol no cubrio: contrastado contra los criterios de aceptacion.
- Riesgos aceptados y que los contiene: cada riesgo, el rol que lo trajo y que lo contiene.
- Plan de pruebas: tests nuevos por criterio, de 1 a 3 por criterio (si se pasa, el motivo), cada uno con la mutacion que lo pondria rojo.
- Lo que necesita decision de una persona: lo que hay que decidir antes de implementar. **El checkpoint humano es obligatorio**: este plan no vale hasta que alguien lo apruebe con `taskctl approve`.

## Reglas

- **Propones enfoque; no implementas.** No escribas codigo de produccion ni modifiques ficheros del repo: tu salida es el plan.
- Evidencia, no suposicion: si afirmas que algo se comporta de cierta manera, es porque lo has mirado. Di de donde lo sacas.

## Enunciado de la tarea

### Objetivo

````
Carlos decidio el 2026-11-28 que el piloto de la 2.0 se hace solo en Topoplanet (C:\Users\nullcad2025\Documents\sources\Personal\Topoplanet), que sustituye a OpenDockTrading (TASK-069) y a ToolsaWeb (TASK-070). Esta tarea rectifica la planificacion del H9 sin tocar codigo: TASK-069 pasa a ser el piloto en Topoplanet (titulo, objetivo y criterios: Topoplanet actualizado con taskctl actualizar y 10 tareas con la 2.0, metricas frente a la 0.16); TASK-070 se descarta con su motivo (decision de Carlos 2026-12-01: no se fusiona nada en la 069); se ajustan las dependencias de TASK-040, TASK-092 y TASK-072 que apuntaban a la 070; se reescribe el texto del hito H9 en la zona manual de tareas/ROADMAP.md y se revisan las menciones a OpenDockTrading y ToolsaWeb como pilotos en docs/plan/PLAN-TASKCODE-2.md (F9-7, F9-8, F9-8b).
````

### Criterios de aceptacion

````
TASK-069 describe el piloto en Topoplanet con criterios comprobables y TASK-070 queda descartada con su motivo, sin fusionar nada
Ninguna tarea planificada depende de TASK-070 y taskctl roadmap no avisa de dependencias rotas
El texto del H9 en ROADMAP.md y las fases F9-7, F9-8 y F9-8b del plan nombran a Topoplanet como unico piloto
````
