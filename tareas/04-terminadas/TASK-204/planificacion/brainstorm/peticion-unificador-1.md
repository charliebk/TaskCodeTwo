# Peticion al unificador — TASK-204 (ronda 1)

- Tarea: TASK-204 — revision-ia con TaskCodeTwo privado: credencial de solo lectura para tc2-src
- Tipo: fix · Complejidad declarada: media
- Ronda: 1
- Fecha: 2026-12-15
- Rol: `brainstorm-unificador` — lanzalo con el agente de ese mismo nombre
- Vuelca el resultado en: `../plan-final.md`

## Salidas que tienes que consolidar

- `salida-brainstorm-arquitectura-1.md` — rol arquitectura
- `salida-brainstorm-riesgos-1.md` — rol riesgos

## Complejidad: declarada frente a heuristica

- Declarada en la tarea: **media**
- Heuristica (2 puntos): **simple**
- Senales encontradas:
  - etiquetas_adicionales: 2 etiquetas (1 mas alla de la primera) (+1)
  - dependencias: 1 dependencias (TASK-202b) (+1)

Los dos niveles NO coinciden. Se lanzan 2 roles, que es el mayor de los dos numeros: infraestimar sale caro y sobreestimar es barato. La discrepancia se te senala aqui a proposito — puede significar que el enunciado de la tarea no refleja lo que de verdad cuesta.

## Como consolidas

1. Lee las salidas de arriba. **Si alguna falta o esta sin rellenar, sigue adelante con las que haya y escribe en el plan cual falto**: un plan con un punto de vista menos, dicho, vale mas que un plan que finge estar completo.
2. **No promedies.** Donde dos roles discrepen, el plan dice quien propone que, cual gana y por que. Un desacuerdo resuelto con una frase intermedia que no defiende nadie es la peor salida posible de este paso.
3. **Si no discrepan en nada, eso es la alarma, no la nota de calidad**: significa que los roles recibieron el mismo contexto o que alguno no hizo su trabajo. Dilo en el plan.
4. Cada afirmacion del plan que venga de un rol se atribuye a ese rol.

## Que tiene que traer el plan final

Una seccion `## <nombre>` por viñeta, con el nombre literal que abre la viñeta y en este orden (approve busca la linea de la duracion y la seccion de reutilizacion):

- Enfoque propuesto: empieza por la linea `Duracion estimada: N min` (de la rama abierta al cierre con merge, con sus senales) y sigue con lo concreto: que se crea, que se extiende, en que orden.
- Reutilizacion (Regla 4D): lo que ya existe en el repo y se va a usar (helpers, funciones, fixtures, tests), buscado ANTES de proponer nada nuevo; y lo que se crea nuevo, con el motivo de no reutilizar lo que hay. Duplicar un helper que ya existe es un hallazgo IMPORTANTE.
- Desacuerdos entre roles, y como se resuelven: quien propone que, cual gana y por que.
- Riesgos aceptados y que los contiene: cada riesgo, el rol que lo trajo y que lo contiene.
- Plan de pruebas: tests nuevos por criterio, de 1 a 3 por criterio (si se pasa, el motivo), cada uno con la mutacion que lo pondria rojo.
- Lo que necesita decision de una persona: lo que hay que decidir antes de implementar. **El checkpoint humano es obligatorio**: este plan no vale hasta que alguien lo apruebe con `taskctl approve`.

## Enunciado de la tarea

### Objetivo

````
Decision de Carlos (2026-12-15): TaskCodeTwo y el repo E2E pasan a privados, por ahora, para que solo el pueda descargar las skills revisoras con licencia propietaria. Un llamador privado puede usar el reutilizable si TaskCodeTwo lo permite en Settings > Actions > Access, pero el checkout de tc2-src en preparar necesita una credencial de solo lectura (hoy preparar no tiene secretos). Disenar la credencial minima (p. ej. token de instalacion de la App del revisor con contents:read sobre TaskCodeTwo), con su adenda a F1-8 y su lint, y probarlo en el E2E privado.
````

### Criterios de aceptacion

````
preparar saca tc2-src de TaskCodeTwo privado con una credencial de solo lectura que no llega a ningun otro paso; adenda F1-8 y lint actualizados (cargo test -p xtask)
Run real del E2E privado con preparar en verde y la asercion del artefacto de TASK-202b citada en el Resultado
````
