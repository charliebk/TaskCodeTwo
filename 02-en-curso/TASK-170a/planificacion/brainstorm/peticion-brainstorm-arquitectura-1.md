# Peticion de brainstorm — TASK-170, rol arquitectura (ronda 1)

- Tarea: TASK-170 — F7-5 Regla 4D preventiva en todo el ciclo del plugin
- Tipo: feature · Complejidad declarada: no declarada (decide la heuristica)
- Ronda: 1
- Fecha: 2026-12-02
- Rol: `brainstorm-arquitectura` — lanzalo con el agente de ese mismo nombre
- Vuelca tu respuesta en: `salida-brainstorm-arquitectura-1.md`

## Tu pregunta

> Dado lo que ya existe, ¿donde encaja este cambio y que forma tiene?

## Que miras

- Los modulos y ficheros que ya resuelven algo parecido, para extenderlos en vez de duplicarlos.
- Que se crea nuevo, que se extiende y en que orden se construye.
- Los limites que el cambio cruza: contratos publicos, formatos de fichero, esquemas.
- El precedente interno mas cercano: como se resolvio la ultima vez un problema de esta forma.

## Que NO miras

No es una lista de cortesia. Si la ignoras y lo cubres todo "por si acaso", el acotado de contexto se deshace sin que se note y esta tarea deja de tener varios puntos de vista:

- Como se prueba (es del rol de testing).
- Por donde se rompe (es del rol de riesgos).
- Las reglas de negocio (son del rol de dominio).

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

## Como entregas

Escribe en `salida-brainstorm-arquitectura-1.md`, con estas secciones y en este orden:

- Enfoque
- Piezas y limites
- Orden de construccion
- Alternativa descartada
- Desacuerdos previstos
- Suposiciones no verificadas

## Reglas

- **Propones enfoque; no implementas.** No escribas codigo de produccion ni modifiques ficheros del repo: tu salida es un documento.
- Evidencia, no suposicion: si afirmas que algo se comporta de cierta manera, es porque lo has mirado. Di de donde lo sacas.
- Prefiere lo concreto: rutas, nombres y casos reales por encima de recomendaciones genericas.
- Trabajan en paralelo contigo, sin verte: **riesgos**. No cubras lo suyo — si lo haces, el unificador recibira el mismo punto de vista repetido y lo leera como confirmacion.
