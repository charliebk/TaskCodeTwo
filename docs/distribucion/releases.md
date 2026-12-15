# Releases de `tc2`: cómo se publican y cómo se verifican

Lo construyó TASK-025 (F2-10). Aplica lo decidido en
[ADR F1-14](../adr/F1-14-distribucion-e-instalacion.md) (D4a) y en
[ADR F1-3](../adr/F1-3-flujo-de-ramas-worktrees-release.md) (D3a).

Para instalar `tc2` con una línea, ver [instalar.md](instalar.md) (TASK-026).

## Qué trae cada release

- Un binario por cada uno de los 6 targets de P12, con el nombre
  `tc2-<version>-<alias>[.exe]`:

  | alias | triple de Rust | runner |
  |---|---|---|
  | win-x64 | x86_64-pc-windows-msvc | windows-latest |
  | win-arm64 | aarch64-pc-windows-msvc | windows-11-arm |
  | darwin-x64 | x86_64-apple-darwin | macos-15-intel |
  | darwin-arm64 | aarch64-apple-darwin | macos-latest |
  | linux-x64 | x86_64-unknown-linux-musl | ubuntu-latest |
  | linux-arm64 | aarch64-unknown-linux-musl | ubuntu-24.04-arm |

  En Linux el binario es musl estático: no depende de la glibc del sistema.
- `SHA256SUMS`, con el formato de `sha256sum`.
- Una attestation de procedencia de GitHub (Sigstore) por binario.
- En macOS, firma ad hoc (`codesign --sign -`).
- Los instaladores de una línea, `install.sh` e `install.ps1`
  ([instalar.md](instalar.md)). Tienen attestation, pero no van en
  `SHA256SUMS`, que es el contrato de los 6 binarios del que se rellena
  `cli.lock` (F2-12). En total, 9 assets.

"Firmado" significa eso (D4a). Authenticode y Developer ID con notarización
llegan con winget y Homebrew, así que en esta versión Windows puede mostrar
SmartScreen y macOS pone en cuarentena lo que se descarga con el navegador.

## Cómo se publica

El workflow `.github/workflows/release.yml` se lanza de dos formas:

- **Tag `v<version>`** (o `v<version>-<sufijo>`, que se publica como
  prerelease). `<version>` tiene que ser la de `Cargo.toml`. Si esa versión
  ya lleva sufijo (`0.1.0-rc.1`), el tag `v<version>` también es prerelease
  (TASK-193b). Solo un tag estable tiene que estar sobre un commit de `main`;
  una prerelease puede ir en la rama de su tarea. Si no se cumple, el job
  `preparar` falla y no se publica nada.
- **`workflow_dispatch`, o un push a una rama que toque lo que entra en la
  release** (el workflow, el humo, los instaladores, `xtask`, Cargo): ensayo.
  Compila y prueba los 6 binarios y los instaladores, pero no publica.

Jobs, en orden:

1. `build`: compila cada target en un runner nativo con
   `cargo xtask empaquetar`.
2. `humo`: comprueba que cada binario arranca sin Node, con
   `.github/scripts/humo.sh`.
3. `instaladores-ensayo`: prueba los instaladores de una línea contra los
   binarios del build servidos en `127.0.0.1` ([instalar.md](instalar.md)).
4. `publicar`: genera `SHA256SUMS`, crea la attestation y la release, primero
   como borrador y después la publica.
5. `verificar-release`: vuelve a descargar los binarios desde la URL pública,
   sin credenciales, y comprueba todo otra vez.
6. `verificar-instaladores`: ejecuta la línea de instalación real contra la
   release en cada sistema y mide que tarda menos de 60 s.

Si un solo target o un instalador falla, no se publica la release.

Si `publicar` se corta a medias, queda como mucho un borrador, que no ven los
demás. Para reintentar, borra el borrador (`gh release delete <tag>`, sin
`--cleanup-tag`, para conservar el tag) y relanza el run. Si la release ya
está publicada, relanzar `publicar` falla con «already exists» y no cambia
nada.

Los mismos pasos se pueden ejecutar en local:

```bash
cargo xtask empaquetar --target x86_64-pc-windows-msvc --salida dist
cargo xtask sumas dist
cargo xtask comprobar-tag v0.1.0-rc.1   # dice prerelease
```

## El hash de referencia es el de la CI

Un build local no da el mismo sha256 que el del runner (TASK-016: rutas del
checkout distintas). El hash que vale es **siempre** el del `SHA256SUMS` de la
release, y `cli.lock` (F2-12) se rellena desde ese fichero, nunca desde un
build local:

```bash
gh release download v2.0.0 --pattern SHA256SUMS --dir rel
cargo xtask cli-lock rel/SHA256SUMS --tag v2.0.0 > cli.lock
```

`cli-lock` exige los 6 targets y que el tag case con la versión del workspace
(como `comprobar-tag`), y escribe el rango de protocolo del CLI
(`[PROTOCOLO, PROTOCOLO]`, de la caja `crates/distribucion`).

## El plugin: `cli.lock` y el tag `plugin-v<version>` (TASK-193)

El plugin vive en `plugin/` y se instala desde el marketplace del repo
(`.claude-plugin/marketplace.json`), que lo pide con `git-subdir` en el tag
`plugin-v<version>`, nunca en la punta de una rama: la rama por defecto es
`develop`. El lanzador lee `plugin/cli.lock`, que fija el binario de la
release `v<version>`; por eso ese tag no puede llevar su propio lock, y el
plugin tiene un tag aparte. Una release se hace en este orden, todo en la
rama de su tarea:

1. Subir la versión en `Cargo.toml` (y `Cargo.lock`),
   `plugin/.claude-plugin/plugin.json` y `.claude-plugin/marketplace.json`
   (`version` y `ref: plugin-v<version>`). `cargo test -p tc2 --test plugin`
   lo comprueba.
2. Tag anotado `v<version>` y push: publica la release y la verifica.
   Hasta el paso 3, `cargo test -p xtask` falla a propósito: el
   `cli.lock` aún es el de la versión anterior.
3. `plugin/cli.lock` desde el `SHA256SUMS` publicado (arriba) y commit;
   `cargo test -p xtask` exige que sea el de la versión del workspace.
4. Tag anotado `plugin-v<version>` sobre ese commit y push; comprobar con
   `git ls-remote --tags origin plugin-v<version>`.
5. Solo entonces se integra la rama en `develop`: el marketplace de la rama
   por defecto nunca apunta a un tag que no existe. La siguiente versión de
   desarrollo se sube en la tarea de la siguiente release, no antes.

Ningún tag se mueve ni se borra después de empujarlo: lo que instala el
marketplace y los hashes de `cli.lock` dependen de ellos.

## Cómo se verifica un binario descargado

El hash solo prueba que el fichero llegó entero. Que lo construyó este
repositorio con `release.yml` lo prueba la attestation.

Hash, en Linux:

```bash
sha256sum -c --ignore-missing SHA256SUMS
```

En macOS:

```bash
grep " tc2-<version>-<alias>$" SHA256SUMS | shasum -a 256 -c
```

En Windows (PowerShell), compara el resultado con la línea de `SHA256SUMS`:

```powershell
(Get-FileHash tc2-<version>-<alias>.exe -Algorithm SHA256).Hash.ToLower()
```

Procedencia, en cualquier sistema:

```bash
gh attestation verify tc2-<version>-<alias> --repo charliebk/TaskCodeTwo --signer-workflow charliebk/TaskCodeTwo/.github/workflows/release.yml
```
