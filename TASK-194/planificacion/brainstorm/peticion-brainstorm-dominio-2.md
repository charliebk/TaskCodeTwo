# Peticion de brainstorm — TASK-194, rol dominio (ronda 2)

- Tarea: TASK-194 — primera-tarea.sh: MENORES de la revision de TASK-071a
- Tipo: fix · Complejidad declarada: simple
- Carril: riesgo-alto
- Ronda: 2
- Fecha: 2026-12-23
- Rol: `brainstorm-dominio` — lanzalo con el agente `taskcodetwo:brainstorm-dominio` y el modelo `opus`
- Vuelca tu respuesta en: `salida-brainstorm-dominio-2.md` (se publica con `tc2 plan guardar TASK-194 brainstorm/salida-brainstorm-dominio-2.md <fichero>`)

## Tu pregunta

> ¿Que sabe quien va a usar esto que no se deduce leyendo el codigo?

## Que miras

- El vocabulario real: que nombra cada cosa quien trabaja en este dominio.
- Los invariantes del negocio que ningun tipo del lenguaje impone y que aun asi no se pueden violar.
- Los casos que en el codigo son simetricos y en el negocio no lo son.
- Cuando una solucion correcta en codigo es incorrecta para quien la va a usar.

## Que NO miras

No es una lista de cortesia. Si la ignoras y lo cubres todo "por si acaso", el acotado de contexto se deshace sin que se note y esta tarea deja de tener varios puntos de vista:

- Donde encaja el cambio (es del rol de arquitectura).
- Por donde se rompe (es del rol de riesgos).
- Como se prueba (es del rol de testing).

## Enunciado de la tarea

### Objetivo

````
Cerrar MEN-1, MEN-2, MEN-4 y MEN-5 de la revision de TASK-071a sobre .github/scripts/primera-tarea.sh y el job primera-tarea de release.yml
````

### Criterios de aceptacion

````
Con tope=plan, primera-tarea.sh exige motivo=origin; un plan que falla por otra causa sale en rojo (MEN-1)
El binario se elige por el sufijo del sistema en SHA256SUMS, con trap de limpieza y aviso del LOCALAPPDATA real en la cabecera (MEN-4)
La prueba negativa del canal ejecutable falla si la descarga falla, e instalar.md dice que comprueba el script (MEN-2)
instalar.md anota los sistemas fuera de la matriz: win-arm64, darwin-x64, linux-arm64 (MEN-5)
````

## Como entregas

Escribe en `salida-brainstorm-dominio-2.md`, con estas secciones y en este orden:

- Vocabulario e invariantes que el enfoque tiene que respetar
- Donde una solucion tecnicamente correcta seria incorrecta aqui
- Lo que hace falta preguntarle a una persona antes de implementar

## Reglas

- **Propones enfoque; no implementas.** No escribas codigo de produccion ni modifiques ficheros del repo: tu salida es un documento.
- Evidencia, no suposicion: si afirmas que algo se comporta de cierta manera, es porque lo has mirado. Di de donde lo sacas.
- Prefiere lo concreto: rutas, nombres y casos reales por encima de recomendaciones genericas.
- Trabajan en paralelo contigo, sin verte: **arquitectura**, **riesgos**, **testing**. No cubras lo suyo — si lo haces, el unificador recibira el mismo punto de vista repetido y lo leera como confirmacion.
