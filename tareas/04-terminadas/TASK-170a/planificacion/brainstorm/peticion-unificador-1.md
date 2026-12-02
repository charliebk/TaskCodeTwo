# Peticion al unificador — TASK-170 (ronda 1)

- Tarea: TASK-170 — F7-5 Regla 4D preventiva en todo el ciclo del plugin
- Tipo: feature · Complejidad declarada: no declarada (decide la heuristica)
- Ronda: 1
- Fecha: 2026-12-02
- Rol: `brainstorm-unificador` — lanzalo con el agente de ese mismo nombre
- Vuelca el resultado en: `../plan-final.md`

## Salidas que tienes que consolidar

- `salida-brainstorm-arquitectura-1.md` — rol arquitectura
- `salida-brainstorm-riesgos-1.md` — rol riesgos

## Complejidad: declarada frente a heuristica

- Declarada en la tarea: **no declarada (decide la heuristica)**
- Heuristica (4 puntos): **media**
- Senales encontradas:
  - dependencias: 3 dependencias (TASK-055a, TASK-055b, TASK-055c) (+3)
  - criterios_aceptacion: 8 criterios (umbral: 5) (+1)

Los dos niveles coinciden. Se lanzan 2 roles.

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
Que todo el codigo y todos los procesos (scripts, workflows, config) que se generen o revisen con el plugin TaskCodeTwo cumplan la Regla 4D por construccion: sin Duplicacion, sin Desviacion del objetivo, sin Diluvio y sin Disfraz. La 4D deja de ser una auditoria a posteriori y entra en cada fase: plan, implementacion, autorrevision, revision por pares y cierre. Complementa TASK-055 (seccion Regla 4D del informe de revision exigida en finish) sin repetirla. Origen: segunda auditoria 4D (docs/auditoria-4d-2026-11-25.md, 114 hallazgos, varios introducidos por las propias correcciones).
````

### Criterios de aceptacion

````
Plan: el plan-final que genera tc2 lleva una seccion obligatoria de reutilizacion 4D (helpers y utilidades existentes buscados con git grep, cuales se reutilizan y por que no se crea uno nuevo) y tc2 approve rechaza un plan sin ella; con test en rojo si se quita la comprobacion
Implementacion: las instrucciones que tc2 da al implementador exigen buscar el helper antes de crear uno y prohiben copiar con pequenas diferencias; tc2 calcula de forma determinista los candidatos de duplicacion del diff (cuerpos normalizados iguales o casi iguales y nombres repetidos frente a todo el repo) y los entrega como Candidatos 4D; con test sobre un diff con una copia real
Desviacion: tc2 compara las rutas que toca el diff con el alcance del plan y avisa de lo que sale de el; la tarea solo avanza si el cambio se anota en el Resultado o se bifurca en otra tarea; con test
Diluvio: tc2 avisa de forma determinista cuando el diff supera el tamano esperado para la complejidad y el carril de la tarea, y pide justificar o reducir; con test
Disfraz: la autorrevision exige una linea 4D por ronda con usos buscados y N tests mutados (mutante en verde y control en rojo) y tc2 review la rechaza si falta; las reglas de Disfraz cubren tests que no comprueban, comentarios que prometen lo que el codigo no hace y stubs; con test
Revision: las revisoras locales y la de CI reciben la Regla 4D, los Candidatos 4D y la orden de buscar todos los usos fuera del diff; duplicacion y disfraz reales son IMPORTANTE como minimo; se reutiliza lo que deje hecho TASK-055 sin duplicarlo
Procesos: la misma regla se aplica a scripts, workflows, plantillas y config, no solo al codigo Rust; con un caso de prueba en un script
Medicion: tc2 deja por tarea el recuento 4D (candidatos, hallazgos por D, mutantes) y la tendencia entre auditorias docs/auditoria-4d-*.md, para comprobar que las auditorias a posteriori van a menos
````
