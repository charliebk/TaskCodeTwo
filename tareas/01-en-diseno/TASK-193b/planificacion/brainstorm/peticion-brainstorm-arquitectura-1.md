# Peticion de brainstorm — TASK-193b, rol arquitectura (ronda 1)

- Tarea: TASK-193b — release, cli.lock por PR e instalacion real (parte b de TASK-193)
- Tipo: feature · Complejidad declarada: media
- Ronda: 1
- Fecha: 2026-12-15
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
