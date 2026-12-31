# Peticion al unificador — TASK-296 (ronda 1)

- Tarea: TASK-296 — T-A confirmacion remota: detector de credenciales de persona y fallo cerrado de --confirmar github
- Tipo: feature · Complejidad declarada: no declarada (decide la heuristica)
- Carril: funcionalidad
- Ronda: 1
- Fecha: 2026-12-31
- Rol: `brainstorm-unificador` — lanzalo con el agente `taskcodetwo:brainstorm-unificador` y el modelo `sonnet`
- Vuelca el resultado con: `tc2 plan guardar TASK-296 plan-final.md <fichero>`

## Salidas que tienes que consolidar

- `TASK-296/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md` — arquitectura
- `TASK-296/planificacion/brainstorm/salida-brainstorm-riesgos-1.md` — riesgos

## Complejidad: declarada frente a heuristica

- Declarada en la tarea: **no declarada (decide la heuristica)**
- Heuristica (0 puntos): **trivial**
- Senales encontradas:
  (ninguna senal encontrada — el texto de la tarea no aporta ninguna)

Los dos niveles coinciden. Por complejidad se lanzan ningun rol.

Numero final con el carril `funcionalidad`: 2 roles (el carril y `politica_carriles` solo suben el numero).

## Como consolidas

1. Lee las salidas de arriba. **Si alguna falta o esta sin rellenar, sigue adelante con las que haya y escribe en el plan cual falto**: un plan con un punto de vista menos, dicho, vale mas que un plan que finge estar completo.
2. **No promedies.** Donde dos roles discrepen, el plan dice quien propone que, cual gana y por que. Un desacuerdo resuelto con una frase intermedia que no defiende nadie es la peor salida posible de este paso.
3. **Si no discrepan en nada, eso es la alarma, no la nota de calidad**: significa que los roles recibieron el mismo contexto o que alguno no hizo su trabajo. Dilo en el plan.
4. Cada afirmacion del plan que venga de un rol se atribuye a ese rol.

## Que tiene que traer el plan final

- Enfoque propuesto, concreto: que se crea, que se extiende, en que orden.
- `## Reutilizacion (Regla 4D)`: lo que ya existe y se reutiliza (fichero:linea y sus usos) y, si algo se crea nuevo, por que no sirve lo que hay. Busca todos los usos antes de proponer algo nuevo y no copies con pequenas diferencias. Sin esta seccion rellena, `tc2 approve` rechaza el plan.
- Los desacuerdos entre roles y como se resuelve cada uno.
- Riesgos aceptados y que los contiene.
- Plan de pruebas.
- Lo que necesita decision de una persona antes de implementar. **El checkpoint humano es obligatorio**: este plan no vale hasta que alguien lo apruebe con `tc2 approve`.

## Enunciado de la tarea

### Objetivo

````
ADR F11-3 (TASK-295), D7 y T-A: tc2 doctor avisa (entorno credenciales-persona) y --confirmar github falla cerrado con credencial-de-persona-en-maquina si hay credenciales de charliebk con escritura en PR (gh con scope clasico de escritura, TC2_TOKEN_PERSONA en HKCU\Environment o perfiles, GH_TOKEN/GITHUB_TOKEN persistentes; nombres del administrador de credenciales sin leer secretos). Incluye R295-N1: declarar y medir el limite con PAT fine-grained (sin scopes en gh auth status). Comprobar que --confirmar so sigue funcionando con un PAT fine-grained de lectura y que un commit por API con ese PAT no sale como committer persona verificado.
````

### Criterios de aceptacion

````
doctor avisa y --confirmar github rechaza sin crear PR con cada credencial nombrada en D7 (tests)
Limite del PAT fine-grained declarado en el ADR F11-3 y medida de --confirmar so con PAT de lectura
````
