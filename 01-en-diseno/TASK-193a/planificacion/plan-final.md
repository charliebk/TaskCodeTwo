# Plan — TASK-193: Plugin instalable desde el marketplace (N6)

(Consolidado por el unificador a partir de 2 roles lanzados en paralelo: arquitectura y riesgos. Son 2 porque la complejidad declarada es media y la heuristica, simple; se toma la mayor. Los desacuerdos se senalan, no se promedian. Este plan no vale hasta que una persona lo apruebe con `taskctl approve`.)

## Enfoque propuesto
Duracion estimada: 55 min (parte a del troceo; la tarea entera estimaba 125 min)
Senales: 5 ficheros de codigo o configuracion (2 JSON, `xtask/src/plugin.rs`, `xtask/Cargo.toml`, `release.yml`), mas `plugin/cli.lock` e `instalar.md`; 3 capas (manifiestos, test xtask, CI de release); 3 criterios, y el 3 depende de una release publicada. Supera los 60 min, asi que se trocea.
- Se crean `.claude-plugin/marketplace.json` en la raiz (`"source": "./plugin"`) y `plugin/.claude-plugin/plugin.json`, los dos con nombre `taskcodetwo` y la version del workspace (arquitectura).
- Se crea `xtask/src/plugin.rs` (`#[cfg(test)]`), que comprueba nombre, version y source. Tolera que falte `cli.lock` hasta la primera release y despues lo exige (arquitectura).
- Se extiende `lanzador-ensayo` de `release.yml` para montar el plugin con su forma real: `.claude-plugin` y el lock de ensayo en `plugin/cli.lock` (arquitectura).
- Orden: manifiestos y test, despues el ensayo, despues la release (pre), despues un PR con `plugin/cli.lock` desde `SHA256SUMS` y por ultimo la instalacion real con evidencia (arquitectura, pasos 1 a 5).

## Reutilizacion (Regla 4D)
- `distribucion::cli_lock`, en `crates/distribucion/src/lib.rs:373`, mediante `cargo xtask cli-lock`: es el unico que escribe `plugin/cli.lock` (arquitectura).
- `leer_lock_con_los_dos`, en `xtask/src/lanzadores.rs:254`, e `instaladores::leer_del_repo`, en `xtask/src/instaladores.rs:16`: leen el lock y los ficheros sin un tercer parser (arquitectura).
- `huella::NOMBRE`, en `crates/tc2/src/huella.rs:32`: ningun rol lo nombra. El test tiene que comparar el `name` con esta constante y no con otro literal `"taskcodetwo"`. Hay literales sueltos en `desinstalar/`, `init/`, `instalacion.rs:36`, `inventario.rs` y `recursos.rs`. Unificarlos queda fuera; el hueco se deja anotado.
- Nuevo: `xtask/src/plugin.rs`, porque ningun test actual valida los manifiestos del plugin. `serde_json` entra como dev-dependency; ya esta en el lockfile (arquitectura).

## Desacuerdos entre roles, y como se resuelven
- **Criterio 3 sin release publica.** Arquitectura publica una prerelease `vX-rc.N` (gratis) y sube despues un PR con `plugin/cli.lock`. Riesgos sostiene que, sin release, la prueba va contra `TC2_BASE_URL` en 127.0.0.1 y la evidencia tiene que decirlo. Riesgos senala ademas que publicar cualquier `v*` no tiene vuelta atras. No se resuelve aqui: sube a la decision humana.
- **`cli.lock` en `develop`.** Arquitectura lo versiona en `plugin/`. Riesgos se opone a subirlo sin una release que lo respalde, porque volveria el N6 con otro mensaje. Gana el orden de arquitectura (el lock solo entra en el paso 4, despues de la release), porque ya cumple la condicion de riesgos. Si la persona elige no publicar, el lock no entra en esta tarea.
- **Source del marketplace.** Arquitectura usa un `./plugin` relativo y descarta `git-subdir` con `ref`, porque obliga a un commit por tag. Riesgos pide un `ref` o un tag fijo y nunca la punta de `develop`, porque el lock puede quedar desalineado con el binario. No se decide aqui: cada posicion se apoya en suposiciones sin verificar (que la rama por defecto sea `main`, que el source admita `ref`). Sube a la decision humana.
- **Ventana en la que el lock va una release por detras del tag.** Arquitectura la acepta. Riesgos la considera dano real si se instala desde la punta. Queda como riesgo aceptado mientras dependa del desacuerdo sobre el source.

## Riesgos aceptados y que los contiene
- **`/plugin` instala, pero el primer `tc2` da 404**, porque el lock apunta a un tag que no existe (workspace `0.0.0`, `lib.rs:382`) (riesgos). Lo contiene que el lock solo entre despues de publicar la release.
- **Lock y binario desalineados si el lock se escribe a mano** (riesgos). Lo contiene un unico camino documentado: `cargo xtask cli-lock` desde el `SHA256SUMS` publicado, mas el test de version del criterio 1.
- **Integridad sin autenticidad** (riesgos). Lo contiene generar el lock solo despues de `verificar-release` y de `gh attestation verify`.
- **El ensayo pasa en verde con piezas distintas de las instaladas**: cubre 3 de 6 plataformas, y quedan fuera el bit +x y Windows sin Git Bash (riesgos). Lo contiene que la evidencia de `instalar.md` diga el sistema probado y lo que no se verifico.
- **Camino caliente sin volver a comprobar el hash** (N7, `plugin/bin/tc2:249-258`) (riesgos). Es un riesgo heredado y queda fuera de esta tarea.
- **Suposicion no verificada:** que Claude Code instala desde la rama por defecto, anade `bin/` al PATH y no reinstala si `version` no cambia (arquitectura). Se mira con `claude plugin validate` y con la instalacion real.
- **Suposicion no verificada:** que la rama por defecto en GitHub es `main` (arquitectura). Se mira en la configuracion del repo antes de elegir el source.
- **Suposicion no verificada:** que `marketplace add` e `install` funcionan sin interaccion, que se conserva el bit +x, como se resuelve `bin/` en Windows y que `tc2.ps1` se comporta igual que el lanzador sh (riesgos). Se mira en la instalacion real.
- **Suposicion no verificada:** que `plugin/skills/auto/SKILL.md` es compatible con el descubrimiento de skills (arquitectura). Se mira tras instalar.

## Plan de pruebas
Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):
- **Criterio 1: el nombre coincide en el marketplace, en `plugin.json` y en `huella::NOMBRE`.** Contra los ficheros del repo. Se pone rojo si se cambia `name` a `taskcode2`. Lo piden arquitectura y riesgos.
- **Criterio 1: la version de `plugin.json` es la del workspace y la de `cli.lock`, y el source es `./plugin` (o el `ref` que se decida).** Contra `Cargo.toml` y `plugin/cli.lock`. Se pone rojo con `version` distinta o con source `./plugins`. Lo pide arquitectura.
- **Criterio 2: `lanzador-ensayo` arranca `tc2` con el plugin montado en su forma real.** Contra `release.yml` en la CI, en sus 3 plataformas. Se pone rojo si se borra la copia de `.claude-plugin` o del lock en el job. Lo piden arquitectura y riesgos.
- **Criterio 3: `claude plugin marketplace add` e `install`, y despues `tc2 --version`, en una maquina.** Contra la release elegida o contra 127.0.0.1, segun lo que se decida. Se pone rojo con un lock que apunte a un tag inexistente (salida 4). Lo piden arquitectura y riesgos.

## Lo que necesita decision de una persona
- **Release para el criterio 3.** Opcion recomendada: la de arquitectura, publicar una prerelease `vX-rc.N` y subir despues `plugin/cli.lock` por PR. Es la unica que cumple «de punta a punta» al pie de la letra. La alternativa de riesgos es probar contra `TC2_BASE_URL` en 127.0.0.1 y reescribir el criterio para que lo diga. Lo decide una persona porque publicar un `v*` no tiene vuelta atras (riesgos).
- **Source del marketplace: `./plugin` relativo (arquitectura) o con `ref`/tag fijo (riesgos).** Fijar el nombre y el source tampoco tiene vuelta atras una vez anunciados (riesgos), y la eleccion depende de suposiciones sin verificar.
- **Version de la primera release (sale del workspace `0.0.0`).** Ningun rol propone un numero.

### Decidido por la persona (2026-12-14)
- Trocear en a y b.
- Release: publicar la prerelease `v0.1.0-rc.1` (version `0.1.0-rc.1`) y subir despues `plugin/cli.lock` por PR.
- Source: fijado a un tag de release (el source apunta al repo con `ref` al tag). La rama por defecto en GitHub es `develop` (comprobado con `git ls-remote --symref origin HEAD`), asi que un `./plugin` relativo serviria codigo sin publicar. Antes de escribirlo se comprueba que Claude Code admite `ref` en el source; si no lo admite, se para y se pregunta.

## Troceo

### Parte a: manifiestos, test xtask y ensayo con la forma real
Duracion estimada: 55 min

Los manifiestos del plugin y del marketplace, el test que los ata a `huella::NOMBRE` y a la version del workspace, y el ensayo del lanzador con la forma real del plugin.

- [ ] `.claude-plugin/marketplace.json` y `plugin/.claude-plugin/plugin.json` creados y validos con `claude plugin validate .`
- [ ] `xtask/src/plugin.rs` en verde con `cargo test -p xtask plugin`: nombre igual a `huella::NOMBRE`, version del workspace, source con `ref` a un tag `v*` y `cli.lock` opcional
- [ ] El job `lanzador-ensayo` de `.github/workflows/release.yml` monta `.claude-plugin` y `plugin/cli.lock` de ensayo, y pasa en las 3 plataformas

### Parte b: release, cli.lock por PR e instalacion real
Duracion estimada: 70 min

La prerelease `v0.1.0-rc.1` publicada, `plugin/cli.lock` entrado por PR y la instalacion con `/plugin` probada de punta a punta.

- [ ] Release (pre) publicada segun la decision humana, con `verificar-release` en verde (o, si se elige no publicar, constancia escrita de que la prueba va contra 127.0.0.1)
- [ ] `plugin/cli.lock` generado con `cargo xtask cli-lock` desde el `SHA256SUMS` publicado, entrado por PR, y `cargo test -p xtask plugin` exigiendolo
- [ ] Evidencia de `claude plugin marketplace add`, `claude plugin install taskcodetwo` y `tc2 --version` en `docs/distribucion/instalar.md`, con el sistema probado y lo que no se verifico

## Troceo aceptado

Troceo aceptado por una persona el 2026-12-15: TASK-193a, TASK-193b, todas en la misma rama. Este plan es el de TASK-193a; las demas partes se planifican al empezarlas.
