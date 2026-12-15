# Informe de revision — TASK-193b (ronda 1)

- Commit revisado: 775ce2a7
- Revisor: code-quality-reviewer (agente independiente)
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | corregido | instalar/install.sh:309-320 e instalar/install.ps1:212-231 | implementacion |
| MEN-2 | MENOR | aceptado | instalar/install.sh e instalar/install.ps1 (cobertura) | implementacion |
| MEN-3 | MENOR | corregido | docs/distribucion/releases.md (orden, pasos 1 a 3) | implementacion |
| MEN-4 | MENOR | corregido | .github/workflows/release.yml:3 | implementacion |
| MEN-5 | MENOR | corregido | docs/distribucion/instalar.md:395 | implementacion |

**MEN-1.** Con una version con sufijo y sin binario para ese alias, el error nombra `tc2-0.1.0-<alias>` y no `tc2-0.1.0-rc.1-<alias>`.

**MEN-2.** La rama antigua (`v0.0.0-prueba.1` -> `tc2-0.0.0-*`) ya no la recorre ningun ensayo de CI. Hoy es correcta: probada aislada en sh y en PowerShell.

**MEN-3.** Entre el paso 1 y el 3, `cargo test -p xtask` falla por diseño (el lock va desfasado), y el texto no lo avisa.

**MEN-4.** El comentario de cabecera de `release.yml` dice que el tag `v*` va «sobre el merge en main».

**MEN-5.** La tabla de `TC2_VERSION` no cuenta que se usa el binario con la version completa si `SHA256SUMS` lo trae.

No hay CRITICOS ni IMPORTANTES.

Comprobado:

- **Instaladores.** Seleccion aislada en sh y en PowerShell 5.1:
  - `0.0.0-prueba.1` da `tc2-0.0.0-*`;
  - `0.1.0-rc.1` da `tc2-0.1.0-rc.1-*`;
  - con las dos lineas, gana la completa;
  - una `0.1.0` estable con las dos lineas da `tc2-0.1.0-*`.
- **Runs.**
  - 49508691830, sin el arreglo: rojo en `instaladores-ensayo`, `primera-tarea` y `actualizar-ensayo`.
  - 49514587983, con el arreglo: verde.
  - 49520034386, el tag: verde, con `publicar`, 6 `verificar-release` y 8 `verificar-instaladores`.
- **Release y tags.** `gh release view`: prerelease, no borrador, 9 assets. `ls-remote`: `v0.1.0-rc.1` en 181c8654 y `plugin-v0.1.0-rc.1` en 9e0865a7. `git diff 9e0865a7 HEAD -- plugin` esta vacio.
- **El lock.** `plugin/cli.lock` coincide con el `SHA256SUMS` publicado: 6 de 6.
- **El marketplace.** Usa https, con el `ref` y la `version` coherentes.
- **El `develop` publicado.** No trae `.claude-plugin/` (404), como dice `instalar.md`.

## Regla 4D

- Duplicacion: cumple (sh y ps1 son el mismo instalador en dos lenguajes)
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple (ver MEN-2)

## Lecturas fuera del contexto permitido

- `release.yml`.
- `plugin/cli.lock`.
- `gh` y `git ls-remote`, en solo lectura.
