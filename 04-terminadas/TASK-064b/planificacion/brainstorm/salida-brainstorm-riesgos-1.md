# Brainstorm — TASK-064b, rol riesgos (ronda 1)

- Rol: `brainstorm-riesgos`
- Agente: a72e5934c466e79a4

## Riesgos, de mayor a menor dano

- **La vuelta atras borra una rama de estado que ya existia.**
  - Cuando: `taskcodetwo/tareas` existia antes de migrar (`reutilizar`, `migrar.rs:312-322`) y falla un paso posterior.
  - Dano: se pierde el estado 2.0 de la persona, y su reflog con la rama.
  - Mitigacion: el marcador guarda el SHA previo de cada ref, o «ausente». Solo se borra lo que estaba ausente; lo que existia vuelve a su SHA viejo.
- **La vuelta atras deshace commits ajenos.**
  - Cuando: la 0.16 o la persona hace commit en la rama actual durante el split (647 s en OpenDockTrading, y la 0.16 no respeta el `Cerrojo` de tc2).
  - Dano: volver al SHA previo con un reset borra trabajo nuevo.
  - Mitigacion: la vuelta atras nunca mueve la rama de la persona, solo hace `Switch` a su nombre. Antes del `Switch` a formato 2, si HEAD ya no es el SHA del marcador, se aborta.
- **Una migracion a medias se queda sin salida.**
  - Cuando: el proceso muere tras el aplanado o tras el commit de formato 2 (el arbol ya no es el de `tareas/` de la base, asi que no se reanuda), o queda un marcador sin rama.
  - Dano: `estado_real` mete `marcador=presente` y `rama=reutilizar` en el hash (`migrar.rs:456`), el `--plan` original da 3 siempre, y en b no existe `--deshacer`.
  - Mitigacion: un marcador que no cumple la condicion de reanudar lanza la misma vuelta atras al entrar, no un 3.
- **Los criterios 1 y 4 se contradicen** (comprobado en el codigo).
  - Cuando: se reanuda con el mismo `--plan <hash>`.
  - Dano: el plan recalculado ya dice `presente`/`reutilizar`, el hash difiere, sale 3 y la reanudacion es inalcanzable.
  - Mitigacion: excluir `estado_real` del hash al reanudar, o compararlo aparte. Hay que decidirlo antes de implementar.
- **Un fallo de `montar` pasa por exito.**
  - Cuando: `montar` devuelve un `Informe`, no un `Result`. Con `tareas/` ocupada (ficheros sin seguimiento o ignorados que deja el `Switch`), el cerrojo agotado o sin red, sale `Ok` con `Rechazada` o `Agotada` (`montaje.rs:166-210`).
  - Dano: `aplicar` da la migracion por hecha sin `tareas/` montada.
  - Mitigacion: cualquier `Resultado` que no sea `es_exito()` es un fallo, con vuelta atras.
- **Autobloqueo o carrera con el cerrojo.**
  - Cuando: `montar` toma el `Cerrojo` el mismo (`montaje.rs:166`). Si `aplicar` ya lo tiene, `montar` espera y sale `Agotada`; si no lo tiene, dos `tc2 actualizar` corren a la vez.
  - Mitigacion: `aplicar` tiene el cerrojo de principio a fin, y `montar` recibe ese cerrojo en vez de tomarlo otra vez.
- **La vuelta atras deja `/tareas/` en `.git/info/exclude`.**
  - Cuando: `montar` la anade (`montaje.rs:269`, `rama.rs:239`) y la vuelta atras no la quita.
  - Dano: de vuelta en la 0.16, las tareas nuevas quedan ignoradas sin aviso.
  - Mitigacion: la vuelta atras quita la linea si la anadio la migracion; se anota en el marcador.

## Puntos sin retorno

- `update-ref -d` de una rama que existia antes: el reflog se va con ella, y solo la recupera el SHA del marcador.
- `worktree remove --force` de `tareas/` con cambios: se pierden las ediciones sin commit. Sin `--force`, la vuelta atras se atasca.
- Borrar `.git/taskcodetwo/actualizar/` antes de terminar la vuelta atras: tiene que ser el ultimo paso.

## Descartado a proposito

- Lo que tarda el split: se mide en la parte c, y aqui solo cuenta como ventana de interferencia.
- La firma GPG y las rutas largas en Windows: si fallan, fallan en un paso, y la vuelta atras lo cubre.
- Que el parser estricto de `plana_016` rompa configs reales: la 0.16 ya rechaza esas configs.

## Desacuerdos previstos

- Con quien redacto los criterios: la reanudacion es demasiado estrecha. Se propone que un marcador sin reanudacion posible signifique vuelta atras automatica.
- Con arquitectura, si `montar` se reutiliza tal cual: se autobloquea con el cerrojo y oculta su resultado.
- Con arquitectura, si el commit de formato 2 se hace sobre la rama actual: volver atras obligaria a hacer un reset de la rama de la persona.

## Suposiciones no verificadas

- Que `git subtree` exista en todas las plataformas: en Fedora/RHEL y Alpine es un paquete aparte.
- Una migracion previa de un companero no se detecta: `estado_real` no mira `refs/remotes/origin/taskcodetwo/tareas`.
- Que los ficheros sin seguimiento en `tareas/` den `Previsto::Ocupada`.
- Un `tarea.md` bloqueado en Windows durante el `Switch`.
- Que el worktree enlazado se rechace antes de `planificar`, que redirige al repo principal con `localizar_principal` (`migrar.rs:409`).
