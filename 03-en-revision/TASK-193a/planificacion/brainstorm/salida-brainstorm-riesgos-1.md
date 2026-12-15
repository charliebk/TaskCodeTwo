# Brainstorm — TASK-193, rol riesgos (ronda 1)

- Rol: `brainstorm-riesgos`
- Agente: a00d58dcddf8df949

## Riesgos, de mayor a menor dano

- **`/plugin` instala, pero el primer `tc2` da 404.** `cli-lock` escribe `base_url: https://github.com/charliebk/TaskCodeTwo/releases/download/<tag>/` (`crates/distribucion/src/lib.rs:382`). El workspace esta en `version = "0.0.0"` (`Cargo.toml:8`) y `instalar.md:479` dice que «todavia no hay ninguna» release publicada. Cualquier `cli.lock` subido hoy apunta a un tag que no existe, y el lanzador sale con codigo 4. El criterio 3 no se cumple sin publicar una release real. Mitigacion: decidir si la tarea publica la primera release o si la prueba va contra `TC2_BASE_URL` en 127.0.0.1, y escribirlo en la evidencia.
- **El `cli.lock` no puede estar en el commit del tag que lo genera.** Su hash sale del `SHA256SUMS` de la CI y nunca de un build local (`releases.md:81-89`). Ademas, la D4 de TASK-114 dice que el lock «no se publica ni entra en el plugin» (`release.yml:350`). Como el plugin se instala desde git, el lock tiene que llegar en un commit posterior al tag. Si lo sube un bot a `main` o `develop`, choca con la proteccion de ramas; si se hace a mano, el lock y el binario pueden desalinearse sin que nadie lo vea. Mitigacion: un unico camino documentado para el lock tras la release, y un test que compare su `version:` con la del marketplace.
- **Lock desalineado con un plugin instalado desde `develop`.** El lanzador solo compara el protocolo con un `tc2` aparte (`usar_aparte`, `plugin/bin/tc2:190`), no con el binario de su propia cache. Mitigacion: un marketplace con `ref` o tag fijo, nunca la punta de `develop`, y una comprobacion en CI del protocolo del lock.
- **Camino caliente sin volver a mirar el hash.** `plugin/bin/tc2:249-250` y `:257-258` ejecutan el binario de la cache sin comprobar el sha256 (N7 de la auditoria). Con el plugin instalable, el riesgo pasa a ser real. Queda como riesgo heredado, fuera de esta tarea.
- **Integridad, pero no autenticidad.** Si el lock se genera desde un `SHA256SUMS` sin `gh attestation verify`, da por bueno un binario manipulado. Mitigacion: generar el lock solo despues de `verificar-release`.
- **El ensayo pasa en verde con piezas distintas de las que se instalan.** `lanzador-ensayo` cubre win-x64, darwin-arm64 y linux-x64 (`release.yml:401-404`) con el lock de ensayo y el arbol `plugin/` del checkout. Quedan fuera las otras tres plataformas, el bit +x tras la copia a la cache de plugins y Windows sin Git Bash. Mitigacion: que la evidencia diga el sistema probado y lo que no se verifico.
- **El nombre no casa con lo que lee `tc2`.** `tc2 recursos` y `desinstalar` buscan `taskcodetwo@<marketplace>` en `installed_plugins.json` (`desinstalar/maquina.rs:578-590`). Mitigacion: que el test del criterio 1 compare el `name` con la constante que usa `tc2`.

## Puntos sin retorno

- **Publicar la primera release `v*`.** Un `cli.lock` distribuido apunta a esa URL, y rehacer el tag rompe las instalaciones.
- **Anunciar el marketplace (nombre y source).** Si cambian despues, quedan instalaciones huerfanas.

## Descartado a proposito

- Dos lanzadores descargando a la vez: ya hay un temporal por pid, renombrado y hash comprobado de nuevo (`plugin/bin/tc2:205-230`).
- Una descarga cortada a medias: el `trap` borra el temporal.
- La convivencia con `taskcode-plugin` 0.16: `recursos` ya la marca como «estorba».

## Desacuerdos previstos

- **Con arquitectura, sobre meter `cli.lock` en `develop`:** en contra. Sin una release que lo respalde, vuelve el N6 con otro mensaje.
- **Sobre el criterio 3:** «de punta a punta» exige una release publica que no existe y que no se puede deshacer. Si no se publica, el criterio tiene que decir «contra 127.0.0.1».

## Suposiciones no verificadas

- Que `claude plugin marketplace add` y `claude plugin install` funcionan sin interaccion.
- Que Claude Code conserva el bit +x de `plugin/bin/tc2`.
- Que el source del marketplace puede fijar un `ref` o un tag.
- Como resuelve Claude Code el `bin/` del plugin en Windows.
- Que `tc2.ps1` se comporta igual que el lanzador sh.
