# Brainstorm — TASK-209b, rol arquitectura (ronda 1)

- Rol: `brainstorm-arquitectura`
- Agente: a2109604ec6935fee

## Enfoque

`review` en modo `Local` sin `--informe` lee el informe guardado del head (`revision-ia-<sha12>.json`) y lo pone en la linea (`hallazgos=`, `informe=`, `ronda=`, `sha=`). `tras_review` trata `local` como `ok`/`fallo`. Si el head no tiene informe, delega en `Delegado::Revision` (`delegar=revision`) y el agente cierra la ronda con `tc2 review TASK-NNN --informe <dir>`.
Duracion estimada: 110 min

## Piezas y limites

- `revision/mod.rs::paso` (pasos 7-8) se amplia: hoy en `Local` sin `--informe` sale `ria=local` sin `hallazgos` (`previo` solo con origen `Ci`, l. 467-485, 515-536); sin esto, `auto` delegaria en bucle. La linea de `review` sigue siendo la unica fuente de `hallazgos=`.
- `revision/guardar.rs` se amplia con un lector del informe de un sha concreto que reutiliza `ruta()` (l. 79); lectura por ruta exacta sobre la `vista` ya cargada.
- `Guardado` (`revision/mod.rs:584`): constructor desde `InformeTarea` compartido por `guardar()` (l. 641-665) y el lector nuevo.
- `auto/fase.rs::Delegado`: variante `Revision`, nombre `"revision"`, `fase()` = `Fase::Review`; solo la produce `tras_review`.
- `auto/mod.rs`: `tras_review` gana `("local", None)` -> `Ok(Delegado::Revision)` y `local` en los brazos `"ok" | "fallo"` con hallazgos; `("sin-revisor", _) => Detener` intacto. `delegar` gana el brazo `Revision` (`con_rol(&self.t.roles.revision)`, `worktree`, `pr`).
- `plugin/skills/auto/SKILL.md`: vineta `delegar=revision` (lanzar las revisoras de `agente`/`modelo`, `tc2 hallazgos veredicto` a una carpeta fuera del repo, `tc2 review TASK-NNN --informe <dir>`, sin tocar codigo); sin mencionar `delegar=implementacion`/`correccion` en esa vineta (test de `auto/mod.rs:431`).

## Orden de construccion

1. Lector por sha y constructor de `Guardado` en `guardar.rs`; `guardar()` lo usa sin cambiar.
2. `review` `Local` sin `--informe` lee el informe del head.
3. `Delegado::Revision` y su brazo en `Ctx::delegar`.
4. Brazos nuevos de `tras_review`; `sin_revisor_para` (`tests/auto.rs:383`) se renombra a `sin_revisor_para_en_ci` sin tocar su asercion.
5. Skill `auto` y valores de `delegar=` en `docs/referencia{,.en}.md`.

## Alternativa descartada

- Que `auto` lea por su cuenta la rama de estado: dos lectores del mismo hecho (Duplicacion 4D), y `tc2 review` a mano seguiria sin decir el veredicto local.
- Reutilizar `Delegado::Correccion`: rompe el contrato de `delegar=` (la skill manda implementar y exige 4D y mutacion).

## Desacuerdos previstos

- Riesgos: autorrevision del mismo agente; seguir sin parar, el control en `Local` es el merge de la persona (puerta `merge-pr` igual), aceptado en el plan de 209a.
- Riesgos y testing: que `("local", None)` pare; se opone, incumple el criterio; el bucle se evita leyendo por sha del head.
- Testing: la costura es la linea de `review`; `tras_review` sigue pura con la tabla de `auto/mod.rs:532`.

## Suposiciones no verificadas

- Que `review` sin `--informe` tome el head con `git::commit_de(refs/heads/<rama>)` como `revision_local` (l. 355) y case con el `sha12` guardado (`guardar.rs:50`).
- Que `lote` (`lote/mod.rs:897`, `lote/paso.rs:211`) deje pasar un `delegar=` nuevo sin lista cerrada.
- Que `delegar=` no este enumerado en un esquema o test de contrato.
- Que `roles.revision` tenga `agentes` y `modelo` tras `review` (`tarea/modelo.rs:397`).
- Que la ronda de `ronda_de_titulo` case con la que espera `tras_review` (MENOR de 209a, en 209c).
