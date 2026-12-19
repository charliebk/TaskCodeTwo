# Peticion al unificador — TASK-193b (ronda 1)

- Tarea: TASK-193b — release, cli.lock por PR e instalacion real (parte b de TASK-193)
- Tipo: feature · Complejidad declarada: media
- Ronda: 1
- Fecha: 2026-12-15
- Rol: `brainstorm-unificador` — lanzalo con el agente de ese mismo nombre
- Vuelca el resultado en: `../plan-final.md`

## Salidas que tienes que consolidar

- `salida-brainstorm-arquitectura-1.md` — rol arquitectura
- `salida-brainstorm-riesgos-1.md` — rol riesgos

## Complejidad: declarada frente a heuristica

- Declarada en la tarea: **media**
- Heuristica (3 puntos): **simple**
- Senales encontradas:
  - etiquetas_adicionales: 2 etiquetas (1 mas alla de la primera) (+1)
  - dependencias: 1 dependencias (TASK-193a) (+1)
  - criterios_aceptacion: 5 criterios (umbral: 5) (+1)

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
Parte b del troceo de TASK-193 (Plugin instalable desde el marketplace (N6)), partes TASK-193a, TASK-193b en la rama feature/task-193-plugin-instalable-desde-el-marketplace-n.

La prerelease `v0.1.0-rc.1` publicada, `plugin/cli.lock` entrado por PR y la instalacion con `/plugin` probada de punta a punta.
````

### Criterios de aceptacion

````
Release (pre) publicada segun la decision humana, con `verificar-release` en verde (o, si se elige no publicar, constancia escrita de que la prueba va contra 127.0.0.1)
El workspace, `plugin/.claude-plugin/plugin.json` y `.claude-plugin/marketplace.json` (version y `ref`) en `0.1.0-rc.1` antes del tag `v0.1.0-rc.1`, con `cargo test -p tc2 --test plugin` en verde
`plugin/cli.lock` generado con `cargo xtask cli-lock` desde el `SHA256SUMS` publicado, entrado por PR, y `crates/tc2/tests/plugin.rs` exigiendolo con la version del workspace (leido con el `leer_lock` de los lanzadores, sin otro parser)
Tag `plugin-v0.1.0-rc.1` creado y subido sobre el commit que ya lleva `plugin/cli.lock`, con `git ls-remote --tags origin plugin-v0.1.0-rc.1` como evidencia; el orden (version a `0.1.0-rc.1`, `v*`, lock por PR, `plugin-v*` y solo despues la siguiente version de desarrollo en `develop`) escrito en `docs/distribucion/releases.md`
Evidencia de `claude plugin marketplace add`, `claude plugin install taskcodetwo` y `tc2 --version` en `docs/distribucion/instalar.md`, con el sistema probado y lo que no se verifico
````
