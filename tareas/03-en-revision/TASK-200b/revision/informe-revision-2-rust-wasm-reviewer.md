# Informe de revision — TASK-200b (ronda 2)

- Commit revisado: 4181107af720c77424a5b63ed63b0d32e93c3b85
- Revisor: rust-wasm-reviewer
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/migrar/deshacer.rs | implementacion |
| IMP-3 | IMPORTANTE | corregido | crates/tc2/src/migrar/aplicar.rs | implementacion |

- IMP-1 verificado (sin la remota -> rojo en los dos tests; aceptar la divergencia -> rojo). El commit de dos padres es correcto: arbol de la remota, sin perder ni reintroducir nada; `adelantar` y el push siguen siendo solo fast-forward.
- IMP-3 (abierto por la correccion): la regla «SHA contenido en `origin/<rama>` = al dia» se fia del tracking, y `tc2` no hace `fetch`. Si otro clon reescribe la rama remota, el push sale `non-fast-forward`, la regla lo da por publicado y la salida dice «las dos publicadas» sin que el remoto tenga la congelada. Reproducido (reescritura con `update-ref` en el bare y segundo `--deshacer` sin fetch). Antes salia `no-fast-forward` con el aviso de `git fetch`.
- Nota (MENOR): `if congelada(x)? { Ok(x) } else { nueva(&[x]) }` repetido tres veces en `congelar`; `ancestro("{local}^")` fallaria con un commit raiz (no alcanzable).

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple

## Reproduccion

Clon propio en 839bc861 (codigo de 4181107a): `--lib migrar` 46, `--lib git` 63, `--test actualizar_proyecto` 34, clippy y fmt limpios. Mutaciones de IMP-1 en rojo; desactivar la regla de «contenido» -> rojo en `deshacer_revierte_y_congela_sin_borrar`.

## Lecturas fuera del contexto permitido

- `migrar/historia.rs`, `estado/transaccion.rs`, `git/mod.rs`, `git/remoto.rs`.
