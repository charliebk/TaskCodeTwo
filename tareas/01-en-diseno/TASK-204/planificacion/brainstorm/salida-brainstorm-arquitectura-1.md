# Salida — brainstorm-arquitectura (ronda 1)

## Enfoque
La credencial vive solo en el `with.token` de los checkouts de `tc2-src`: secreto de repositorio del llamador (no de entorno), recibido por el `secrets: inherit` existente y declarado en `on.workflow_call.secrets.TC2_LECTURA` (required: false). Con `persist-credentials: false` no sale del paso de checkout. `preparar` y `validar` siguen en clase «ejecuta»: adenda a F1-8 con una unica excepcion de forma fija, que el lint comprueba por su posicion en el YAML.

## Piezas y limites
- Checkout de `tc2-src` en `preparar` y `validar` (revision-ia.yml l.157 y l.589): `token: ${{ secrets.TC2_LECTURA || github.token }}` (vale tambien con el repo publico; ningun token por `outputs`).
- `carril.yml`, job `calcular` (l.104): mismo checkout de `charliebk/TaskCodeTwo`, fuera de la peticion; se rompe igual. Entra aqui o en tarea hermana; su llamador no hereda secretos (`secrets: { TC2_LECTURA: ... }` explicito).
- Lint (xtask/src/workflows.rs): campo de `Perfil` `secreto_de_checkout: Option<&str>` (REVISION y CARRIL; VERIFICACION None). Fuera de privilegio, `secrets.TC2_LECTURA` solo como `with.token` de un `actions/checkout@` con `repository == REPO_TC2` y `persist-credentials: false`; en `env:`, `run:` u otro paso sigue «secreto en clase ejecuta». Decision por paso (como `revisoras_del_propio_tc2`), no filtro de texto.
- Tipo: PAT fine-grained, `contents: read`, solo TaskCodeTwo, con caducidad. No la App del revisor (5846307): su clave genera tokens `checks: write`.
- Adenda de F1-8: la excepcion, el porque (lectura de un repo de confianza, no del PR) y el lint.
- No cambia: verificacion.yml (no saca TaskCodeTwo; grep), `consultar`, `publicar`, entorno `revisor`.

## Orden
1. Lint y casos (admitido; rechazados: en `env:`, en `run:`, checkout de otro repo, `persist-credentials` true). 2. revision-ia.yml + adenda F1-8. 3. Fuera del repo: PAT, secreto `TC2_LECTURA` en el E2E, Access en TaskCodeTwo; run real. 4. carril.yml (aqui o hermana). 5. Topoplanet: secreto y Access.

## Alternativas descartadas
- Job nuevo con entorno que genere token o baje el codigo: el token no pasa por `outputs`; pasar codigo/binario choca con «privilegio no sube artefactos» y «sin binarios entre jobs» (TASK-050).
- `environment:` en `preparar`/`validar`: privilegio con datos del PR y checkout prohibido en privilegio.

## Desacuerdos previstos
- Riesgos: secreto en «ejecuta» contradice F1-8 — no se ejecuta codigo del PR, el token solo lee un repo de confianza y no sale del checkout; excepcion escrita y vigilada.
- PAT frente a App lectora dedicada: PAT (sin clave de firma en el job), salvo que la caducidad pese.

## Suposiciones no verificadas
- `persist-credentials: false` no deja el token a pasos siguientes (README de checkout v7.0.1).
- `secrets.X || github.token` admitido en `with.token` de un reutilizable; `usa_secretos` lo detecta tras `normalizar`.
- No hay perfil de lint para el llamador de carril.yml.
- Releases y instaladores anonimos dejan de funcionar con el repo privado (release.yml l.505, l.559; docs/distribucion/instalar.md): fuera de alcance, registrarlo.
- Access basta para llamar a `revision-ia.yml` fijado por SHA.
