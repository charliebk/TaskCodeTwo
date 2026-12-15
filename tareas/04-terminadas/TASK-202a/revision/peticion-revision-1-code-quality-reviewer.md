# Peticion de revision — TASK-202a (ronda 1)

- Tarea: TASK-202a — skills en el plugin y prefijo taskcodetwo (parte a de TASK-202)
- Rama revisada: fix/task-202-skills-revisoras-en-el-plugin-de-taskcod
- Rama base: develop
- Commit revisado (HEAD): ad8bcf96147a2b97c78be30e3c20d034fd7826ce
- Fecha: 2026-12-15
- Agente a lanzar: general-purpose (modelo sugerido: sonnet)
- Skill revisora a cargar: code-quality-reviewer
- Carpeta de la tarea: tareas/03-en-revision/TASK-202a (criterios de aceptacion y plan)
- Alcance: completa (motivo: primera ronda de revision)

## Instrucciones para el agente revisor

Eres un revisor INDEPENDIENTE del agente que implemento. Tu trabajo es
reproducir empiricamente, no leer el diff y opinar: clona el repo a un
directorio temporal, corre la suite tu mismo (salvo que esta
peticion ya traiga la verificacion de la ronda en verde para el commit revisado;
entonces vale ese resultado) y construye el caso que
rompe el codigo antes de reportarlo. Clasifica cada hallazgo como
CRITICO (perdida de datos, corrupcion de estado, el comando hace lo
contrario de lo que dice), IMPORTANTE (comportamiento incorrecto en un
caso real, no de borde) o MENOR (todo lo demas). Un "sin hallazgos"
explicito tambien vale; inventar hallazgos, no. Vuelca tu salida en el
informe de esta ronda (informe-revision-1-code-quality-reviewer.md), sin borrar la
peticion.

## Contexto permitido

Lee solo esto: el enunciado y el plan de la tarea, y los ficheros de tu parte del diff.
Si necesitas algo mas, leelo y anotalo con su motivo en `## Lecturas fuera del
contexto permitido` de tu informe.

- tareas/03-en-revision/TASK-202a/tarea.md
- tareas/03-en-revision/TASK-202a/planificacion/
- crates/tc2/tests/fixtures/revisoras/skills/angular-vue-reviewer/SKILL.md
- crates/tc2/tests/fixtures/revisoras/skills/code-quality-reviewer/SKILL.md
- crates/tc2/tests/fixtures/revisoras/skills/csharp-autocad-ifc-reviewer/SKILL.md
- crates/tc2/tests/fixtures/revisoras/skills/java-spring-reviewer/SKILL.md
- crates/tc2/tests/fixtures/revisoras/skills/rust-wasm-reviewer/SKILL.md
- docs/adr/F1-15-seleccion-de-skills-agentes-y-modelo.md
- docs/ci/revision-ia.md
- plugin/skills/angular-vue-reviewer/LICENSE
- plugin/skills/angular-vue-reviewer/SKILL.md
- plugin/skills/code-quality-reviewer/LICENSE
- plugin/skills/code-quality-reviewer/SKILL.md
- plugin/skills/csharp-autocad-ifc-reviewer/LICENSE
- plugin/skills/csharp-autocad-ifc-reviewer/SKILL.md
- plugin/skills/java-spring-reviewer/LICENSE
- plugin/skills/java-spring-reviewer/SKILL.md
- plugin/skills/rust-wasm-reviewer/LICENSE
- plugin/skills/rust-wasm-reviewer/SKILL.md

## Commits a revisar (git log develop..HEAD)

````
ad8bcf96 chore(TASK-202a): criterios y autorrevision
a864ee01 fix(TASK-202a): revisoras en el plugin de TaskCodeTwo con prefijo taskcodetwo
b421ca0f chore(TASK-202a): tarea en curso
````

## Diff de tu dominio (17 fichero(s) de 25; git diff develop..HEAD -- <tus ficheros>)

````diff
diff --git a/docs/adr/F1-15-seleccion-de-skills-agentes-y-modelo.md b/docs/adr/F1-15-seleccion-de-skills-agentes-y-modelo.md
index 3c3a323d..153a8722 100644
--- a/docs/adr/F1-15-seleccion-de-skills-agentes-y-modelo.md
+++ b/docs/adr/F1-15-seleccion-de-skills-agentes-y-modelo.md
@@ -522,8 +522,8 @@ selección de cada tarea en curso necesita y no está instalado.
    | S05 | `diseno` | `roles>=2` | `mas-rol=unificador` | `taskcode-plugin:brainstorm-unificador` | con dos o más roles, más el unificador |
    | S06 | `diseno` | `hay-skill-diseno-del-dominio` | `skills-diseno-del-dominio` | — | las skills declaradas con `rol: diseno` y un dominio detectado |
    | S07 | `implementacion` | `hay-skill-ejecucion-con-solape` | `skill-ejecucion=solape,prioridad,id` | `taskcode-plugin:task-workflow` | una skill de `rol: ejecucion`: mayor solape de etiquetas o dominios, después mayor prioridad, después menor id, con aviso si hubo empate |
-   | S08 | `revision` | `rutas-casan-entre-1-y-umbral` | `revisoras-de-rutas+generica-si-sueltas` | `taskcode-plugin:angular-vue-reviewer`, `taskcode-plugin:csharp-autocad-ifc-reviewer`, `taskcode-plugin:java-spring-reviewer`, `taskcode-plugin:rust-wasm-reviewer` | las revisoras cuyos patrones casan con las rutas del diff (los dos nombres de cada renombrado), más la genérica si queda algún fichero sin dominio |
-   | S09 | `revision` | `rutas-no-casan-o-pasan-umbral` | `generica-del-plugin` | `taskcode-plugin:code-quality-reviewer` | ninguna casa, o casan más de `umbral_dominios`: la genérica, que solo puede ser la del plugin |
+   | S08 | `revision` | `rutas-casan-entre-1-y-umbral` | `revisoras-de-rutas+generica-si-sueltas` | `taskcodetwo:angular-vue-reviewer`, `taskcodetwo:csharp-autocad-ifc-reviewer`, `taskcodetwo:java-spring-reviewer`, `taskcodetwo:rust-wasm-reviewer` | las revisoras cuyos patrones casan con las rutas del diff (los dos nombres de cada renombrado), más la genérica si queda algún fichero sin dominio |
+   | S09 | `revision` | `rutas-no-casan-o-pasan-umbral` | `generica-del-plugin` | `taskcodetwo:code-quality-reviewer` | ninguna casa, o casan más de `umbral_dominios`: la genérica, que solo puede ser la del plugin |
    | S10 | `revision` | `dominio-con-revisora` | `revisora-del-dominio` | — | por cada dominio detectado con revisora declarada e instalada, esa revisora, aunque las rutas no la pidan |
    | S11 | `revision` | `dominio-sin-revisora` | `aviso=dominio-sin-revisora` | — | por cada dominio detectado sin revisora declarada, el aviso, anotado y medido |
    | S12 | `revision` | `siempre` | `lanzador` | `general-purpose` | el agente que lanza cada revisora |
@@ -992,3 +992,36 @@ contención están en la adenda TASK-196a de
 negativa (el `--fallback-model` del CLI cubre la sobrecarga, no la negativa):
 una negativa sale con estado `negativa` y la respuesta vacía, y la revisora
 queda `incompleta` en `validar`.
+
+## Adenda (TASK-202) — las revisoras viven en el plugin de TaskCodeTwo
+
+`charliebk/TaskCode` pasó a `taskcode-labs/TaskCode` y es privado: el job
+`preparar` de `revision-ia.yml` dejó de poder sacar las revisoras
+(`repository not found`, run 49556387219 del repo E2E, TASK-196b).
+Decisión de Carlos (2026-12-15):
+
+- Las cinco revisoras de S08/S09 están en `plugin/skills/<n>-reviewer/` de
+  TaskCodeTwo, con el id `taskcodetwo:<n>-reviewer` (el `name` de
+  `plugin/.claude-plugin/plugin.json`). S08 y S09 cambian de prefijo; S02-S07
+  (`brainstorm-*`, `task-workflow`) siguen en `taskcode-plugin:`, porque esas
+  skills no se mueven.
+- Su texto sale de la 0.23 de TaskCode (la única copia legible). El bloque
+  yaml de las cinco es idéntico al de la 0.16.2 (comparado), así que la
+  selección no cambia. Solo se adaptan las referencias a
+  `task-workflow/revision.md` y a `taskctl`, que no existen en la CI ni en
+  TaskCodeTwo, y la `description`; los criterios de revisión no cambian.
+  Cada carpeta lleva el `LICENSE` propio de TaskCode («Proprietary — Source
+  Available»), no la MIT del resto del repo.
+- **Decisión 4, sustituida**: el plugin en CI ya no se fija con
+  `plugin-sha`, sino con el mismo SHA de TaskCodeTwo del que se compila
+  `tc2` (`tc2-src`). Lo hace TASK-202b.
+- Un PR abierto durante el cambio de prefijo: su ronda siguiente se hace
+  completa, porque los abiertos de `taskcode-plugin:X` no los cierra
+  `taskcodetwo:X` (regla en `docs/ci/revision-ia.md`, TASK-202b).
+- Con los dos plugins instalados a la vez en local, las revisoras ya no se
+  duplican porque solo están en `taskcodetwo`. La deduplicación por nombre
+  frente a la 0.23 instalada es otra tarea (decisión de Carlos).
+
+**Evidencia**: unitarios de `seleccion::` y `tests/revisoras.rs` leen
+`plugin/skills` (se borró la fixture `tests/fixtures/revisoras`, que
+duplicaba el bloque yaml); `claude plugin validate plugin` pasa.
diff --git a/docs/ci/revision-ia.md b/docs/ci/revision-ia.md
index 3ffb464b..3edf8cc8 100644
--- a/docs/ci/revision-ia.md
+++ b/docs/ci/revision-ia.md
@@ -210,7 +210,7 @@ hace en el repo E2E (rama por defecto `main`), no en TaskCodeTwo.
    - el check-run `revision-ia` del head lo publica la App del revisor
      (`app.id` = su id), conclusión `success` o `failure` (con la cuota de la
      suscripción agotada, `failure` con título `revision-ia: incompleta ...`);
-   - el resumen dice `revisoras=taskcode-plugin:angular-vue-reviewer,taskcode-plugin:rust-wasm-reviewer`,
+   - el resumen dice `revisoras=taskcodetwo:angular-vue-reviewer,taskcodetwo:rust-wasm-reviewer`,
      `reglas=` con `S08` y `S12`, el modelo y `informe=verde` (o `rojo`);
    - el artefacto `revision-ia-prompts` tiene un prompt por revisora con la
      sección `## Informe de verificacion (F5-4)` y las instrucciones de
diff --git a/plugin/skills/angular-vue-reviewer/LICENSE b/plugin/skills/angular-vue-reviewer/LICENSE
new file mode 100644
index 00000000..aeb4023b
--- /dev/null
+++ b/plugin/skills/angular-vue-reviewer/LICENSE
@@ -0,0 +1,56 @@
+Proprietary License — Source Available
+
+Copyright (c) 2026 Carlos Gallardo Rodriguez. All rights reserved.
+
+This software and associated documentation files (the "Software") are the
+exclusive property of the copyright holder.
+
+## Grant of rights
+
+Subject to the terms below, you may use the Software only if you obtained it
+through an authorized channel of the copyright holder (including a paid
+purchase on Agensi or another marketplace designated by the copyright holder,
+or a direct private grant).
+
+Authorized end users may:
+
+1. Use the Software with their own AI agents and development environments.
+2. Make copies solely for personal or internal business use on machines they
+   control.
+3. Modify the Software for their own use.
+
+## Restrictions
+
+You may NOT, without prior written permission from the copyright holder:
+
+1. Redistribute, publish, sublicense, sell, lease, or otherwise transfer the
+   Software (or any modified version) to any third party.
+2. Upload the Software to a public repository, marketplace, or file-sharing
+   service.
+3. Offer the Software as a competing product or include it in a paid or free
+   skill pack you sell or give away.
+4. Remove or alter copyright, license, or attribution notices.
+
+Purchases fulfilled by Agensi are also subject to Agensi's buyer terms, which
+restrict redistribution of the copy Agensi delivers.
+
+## No trademark license
+
+This license does not grant rights to use the names "TaskCode", "taskctl", or
+related marks except as needed to describe an authorized use of the Software.
+
+## Disclaimer
+
+THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
+IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
+FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
+AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
+LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
+OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
+SOFTWARE.
+
+## Prior MIT releases
+
+Copies obtained under the MIT License while this repository was public remain
+governed by that MIT grant for those specific copies. This Proprietary License
+applies to all subsequent versions and distributions of the Software.
diff --git a/plugin/skills/angular-vue-reviewer/SKILL.md b/plugin/skills/angular-vue-reviewer/SKILL.md
new file mode 100644
index 00000000..854cfe65
--- /dev/null
+++ b/plugin/skills/angular-vue-reviewer/SKILL.md
@@ -0,0 +1,277 @@
+---
+name: angular-vue-reviewer
+description: Revisora de la revision IA de TaskCode 2 (la elige tc2 revisoras). Revisor por pares de Angular y Vue. Se usa si el diff toca .vue, .component.ts o .directive.ts (Angular 19 o anterior), composables, o plantillas, rutas o app.config bajo src/app (Angular 20+). Revisa reactividad, fugas, limites entre componentes, accesibilidad, renderizado, tipado y tests.
+---
+
+# Revision por pares de Angular y Vue
+
+Revisa el diff de una tarea que toca la capa de interfaz en Angular o Vue.
+**Lo revisa un agente que no implemento la tarea**: la independencia es el
+punto, no un formalismo.
+
+Lo comun a toda revision (la plantilla de cada hallazgo, las severidades,
+las rondas, el veredicto y lo que un revisor no hace) llega en
+las instrucciones de la peticion (en la CI de TaskCode 2, `tc2 hallazgos instrucciones`). Aqui queda lo propio de
+Angular y Vue.
+
+## Que recibe este revisor y que no
+
+Recibe el **`git diff` de la rama contra su base**, no el repositorio
+entero. Y si el diff toca varios dominios a la vez, recibe **solo la parte
+que casa con los patrones de mas abajo**: el backend, la infraestructura o
+la base de datos van a su propio revisor, en paralelo. Este revisor no
+opina sobre el endpoint, solo sobre como el frontend lo consume.
+
+Si para juzgar un cambio hace falta mas contexto (el componente padre, el store que se lee, el tipo de la respuesta), leelo y
+anotalo como dicen las instrucciones de la peticion sobre lo que se lee, en vez de dar por hecho lo que
+no se ve. Leer el proyecto entero "por si acaso" no es revisar mejor.
+
+Si el diff toca tantos dominios distintos que fragmentarlo deja de tener
+sentido, el enrutado puede caer a un unico pase generico. Eso lo decide
+quien orquesta, no esta skill.
+
+## Patrones de fichero
+
+Con estos patrones se decide si este revisor entra en un diff. Estan en
+estilo flow para que un catalogo los recoja **tal cual**, sin reescribirlos:
+
+```yaml
+rol: revisor
+patrones_archivo: ["**/*.vue", "**/*.component.ts", "**/*.component.html", "**/*.component.scss", "**/*.component.css", "**/*.component.spec.ts", "**/*.directive.ts", "**/composables/**/*.ts", "**/composables/**/*.js", "**/src/app/**/*.html", "**/src/app/**/*.routes.ts", "**/src/app/app.config.ts", "**/angular.json", "**/nuxt.config.ts", "**/vue.config.js"]
+```
+
+La lista es estrecha a proposito: un patron de mas no anade un revisor,
+**sustituye** al generico. Lo que conviene saber al recibir un diff:
+
+- **Lo que no llega aqui** y cae al revisor generico: en Angular 20 o
+  posterior (sin sufijo de tipo en el nombre del fichero), un diff que solo
+  toca TypeScript bajo `src/app/` sin plantilla, rutas ni `app.config.ts`;
+  las librerias de un monorepo fuera de `src/app/` sin sufijo
+  `*.component.*`; guards, stores de Pinia y tests que no son de componente;
+  y los componentes de React o Svelte. El generico no revisa reactividad,
+  fugas de suscripcion, deteccion de cambios ni accesibilidad: si el cambio lo
+  necesita, esta revision se pide a mano.
+- **Lo que llega de mas**: plantillas de backend servidas desde `src/app/`
+  (`src/app/templates/*.html` de Flask o FastAPI, vistas de Express,
+  `src/app/index.html` de Electron) y el `app.config.ts` de un NestJS en Nx.
+  Si el diff no es de Angular ni de Vue, dilo en el informe en vez de forzar
+  hallazgos de frontend.
+
+## Reproducir antes de reportar
+
+Esto no es leer el diff y opinar. Un hallazgo se reporta **cuando existe el
+caso que lo demuestra**, no cuando parece que podria pasar. En frontend esto
+importa el doble: casi todos los defectos de verdad (fugas, renders de mas,
+foco perdido) son **invisibles en el diff** y evidentes en cuanto se
+ejercita la vista.
+
+1. **Clonar el repo a un directorio temporal** y hacer checkout de la rama.
+   No revisar sobre el arbol de quien implemento: hereda su estado, su cache
+   de build y sus ficheros sin commitear.
+2. **Instalar con el lockfile**: `npm ci` (o el equivalente del gestor del
+   proyecto), no `npm install`. Un clon no hereda `node_modules`, y `ci`
+   evita revisar contra un arbol de dependencias distinto del real.
+3. **Compilar y pasar el linter y los tipos**: la build de produccion, no
+   solo el servidor de desarrollo. Muchos errores de tipado solo salen ahi.
+   Si no compila, ahi acaba la revision.
+4. **Correr la suite entera antes de tocar nada**, para tener la linea base.
+   Una sola vez por ronda, sin repetir la que ya trae la peticion
+   (las instrucciones de la peticion).
+5. **Levantar la aplicacion y ejercitar la vista de verdad**, con el
+   navegador, entrando y saliendo de la ruta y con datos que se parezcan a
+   los reales en volumen.
+6. **Mutacion**: quitar a proposito la proteccion que el diff anade (el
+   `trackBy`, la baja de la suscripcion, la validacion) y comprobar que
+   algun test se pone rojo. Si sigue verde, no hay red.
+
+Tecnicas que dan mas hallazgos que la lectura, por area:
+
+- **Fugas**: montar y desmontar el componente 20 veces navegando de ida y
+  vuelta, y contar lo que queda vivo (un contador en el `subscribe`, los
+  listeners del elemento, o una comparativa de instantaneas de memoria). Si
+  el numero crece con las vueltas, es una fuga **medida**; si se mantiene,
+  no lo es.
+- **Rendimiento**: contar renders o ciclos de deteccion (un contador en el
+  render, o el profiler de las herramientas del framework) con 10 elementos
+  y con 1000. El dato es la diferencia, no la intuicion.
+- **Accesibilidad**: recorrer la vista **solo con teclado** (Tab, Shift+Tab,
+  Enter, Espacio, Escape) y pasar un analizador automatico sobre la vista ya
+  montada. Reportar la regla concreta que falla y el elemento, no "no es
+  accesible".
+- **Reactividad**: cambiar el dato en su origen y comprobar en la vista real
+  que se refleja, sin forzar la deteccion de cambios a mano.
+
+## Que se revisa
+
+**Gestion de estado y reactividad.** Que el estado tenga un unico dueno y no
+este duplicado entre el store y el componente, donde acaba
+desincronizandose. Que la reactividad no se pierda por el camino:
+destructurar un objeto reactivo de Vue devuelve valores sueltos que ya no
+reaccionan; mutar un array en el sitio bajo `OnPush` no cambia la referencia
+y la vista no se entera. Que los valores derivados sean derivados
+(`computed`) y no copias que alguien tiene que acordarse de actualizar, y
+que no escondan efectos secundarios. Que los observadores tengan motivo:
+un `watch` profundo sobre una estructura grande se paga en cada cambio.
+
+**Ciclo de vida y fugas de suscripciones.** Toda suscripcion, temporizador,
+listener de `window`, `ResizeObserver` o `IntersectionObserver` abierto en
+el montaje tiene que cerrarse en el desmontaje. Los sitios donde mas se
+cuela: suscripciones creadas en el gancho de cambios de entrada, que se
+acumulan **una por cambio**; observadores registrados fuera del contexto de
+`setup`, que no se limpian solos; y flujos infinitos (eventos, intervalos,
+websockets) que no se cierran por si mismos. En una vista de ruta, cada fuga
+se multiplica por cada navegacion.
+
+**Limites entre componentes.** Que el hijo no mute lo que recibe por
+propiedad (Vue avisa con primitivos y calla con objetos; Angular no avisa en
+absoluto). Que un componente de presentacion no lea el store global por su
+cuenta, porque deja de poder reutilizarse y de poder probarse aislado. Que
+la logica de negocio no viva en la plantilla. Que el contrato sea entrada
+mas evento cuando el padre es el dueno del dato, en vez de un enlace
+bidireccional que difumina quien manda. Y que no se manipule el DOM interno
+de un hijo desde el padre.
+
+**Accesibilidad (WCAG 2.2).** Cada hallazgo cita el criterio de exito que
+incumple, con su numero, y el elemento concreto; "no es accesible" no es un
+hallazgo. Lo que se mira en el diff:
+
+- **Contraste** (1.4.3 texto, nivel AA; 1.4.11 contraste de componentes y
+  del indicador de foco). Texto normal por debajo de 4.5:1, texto grande o
+  bordes de controles por debajo de 3:1. Si los colores salen de variables
+  CSS o de un tema que el diff no muestra, el contraste no se puede verificar
+  desde aqui: se anota como comprobacion pendiente, nunca como CRITICO.
+- **Orden y visibilidad del foco** (2.4.3 orden del foco; 2.4.7 foco
+  visible; 2.4.11 foco no oculto, nuevo en 2.2). El orden de tabulacion
+  sigue al orden visual, sin `tabindex` positivos; `outline: none` sin un
+  sustituto visible; un control enfocado tapado por una cabecera fija, un
+  banner o un panel.
+- **Trampas de teclado** (2.1.1 teclado; 2.1.2 sin trampas de teclado).
+  Todo lo que se hace con el raton se hace con el teclado: un `div` con
+  manejador de clic sin rol, sin `tabindex="0"` y sin responder a Enter y
+  Espacio. Y del foco siempre se sale: un componente que lo retiene sin una
+  salida con Escape o Tab es una trampa.
+- **Etiquetas y ARIA en controles** (1.3.1 informacion y relaciones; 3.3.2
+  etiquetas o instrucciones; 4.1.2 nombre, rol y valor). Campos sin `label`
+  asociado o con un placeholder como unica etiqueta; atributos `aria-*` que
+  contradicen el rol nativo o apuntan a un `id` que no existe; estados
+  (`aria-expanded`, `aria-checked`, `aria-invalid`) que no cambian cuando
+  cambia el estado real; cambios de estado que no se anuncian (4.1.3
+  mensajes de estado).
+- **Nombre accesible de iconos y botones** (1.1.1 contenido no textual;
+  2.5.3 etiqueta en el nombre; 4.1.2). Boton que solo contiene un icono sin
+  `aria-label` ni texto oculto; icono decorativo sin `aria-hidden="true"`;
+  imagenes sin texto alternativo o con uno redundante; un nombre accesible
+  que no contiene el texto visible del boton.
+- **Dialogos modales** (2.1.2; 2.4.3; 4.1.2). El dialogo tiene
+  `role="dialog"` o el `<dialog>` nativo, `aria-modal` y un nombre
+  (`aria-labelledby`); al abrir mueve el foco dentro, lo mantiene dentro
+  mientras esta abierto, se cierra con Escape y al cerrar devuelve el foco
+  al elemento que lo abrio. El contenido de detras no es alcanzable con
+  Tab.
+
+Ademas: el orden del DOM no discrepa del orden visual, y los objetivos
+tactiles no bajan de 24 por 24 pixeles (2.5.8, nuevo en 2.2).
+
+**Rendimiento de renderizado.** Listas sin identidad estable (`trackBy`
+ausente, o la clave puesta al indice en una lista que se reordena o se
+edita): los nodos se recrean, se pierde el foco y el estado local de cada
+fila. Funciones o getters invocados desde la plantilla, que se reevaluan en
+cada ciclo. Componentes caros sin estrategia de deteccion acotada.
+Transformaciones impuras en la plantilla. Listas largas sin virtualizacion.
+Y lo que engorda el paquete: importar la libreria entera para usar una
+funcion, o cargar de golpe una ruta que podria ir aparte.
+
+**Tipado de propiedades y entradas.** `any` en una entrada es un contrato
+sin contrato. Propiedades declaradas sin tipo, sin obligatoriedad y sin
+valor por defecto, con la plantilla asumiendo despues que el dato viene.
+Aserciones de no-nulo sobre una entrada que perfectamente puede llegar sin
+valor, que convierten un caso previsto en una pantalla en blanco. Eventos
+emitidos con carga sin tipar. Y contratos que solo se sostienen porque el
+proyecto tiene el modo estricto apagado.
+
+**Tests de componente.** Que la prueba haga algo mas que montar y comprobar
+que no explota. Que consulte por rol y por texto accesible y no por clases
+CSS ni por la forma del arbol, porque lo segundo se rompe al maquetar y no
+detecta ninguna regresion real. Que cubra los estados de carga, de vacio y
+de error, no solo el camino feliz. Que no doble justo la pieza que la tarea
+cambio. Que espere al ciclo de renderizado antes de aseverar, en vez de
+depender de que llegue a tiempo. Y que exista al menos un test que falle si
+se revierte el cambio.
+
+### Regla 4D en Angular y Vue
+
+La definicion y la severidad, en la Regla 4D de las instrucciones de la peticion; los patrones de
+duplicacion, en duplicacion.md. Aqui:
+
+- Duplicacion: un composable `useFetchUsuarios` copiado de `useFetchPedidos`
+  cambiando la URL, en vez de un `useFetch(url)`.
+- Desviacion: migrar el componente a `signals` en una tarea de estilos.
+- Diluvio: servicio, store e interfaz para un estado que vive en un `ref`.
+- Disfraz: un test que monta el componente con `shallowMount` y solo
+  comprueba que existe; sigue en verde con la plantilla vacia.
+
+## Clasificacion de los hallazgos
+
+**CRITICO** — perdida de datos, corrupcion de estado, o la interfaz hace lo
+contrario de lo que dice:
+
+- Suscripcion no cerrada en un componente de ruta que ademas dispara una
+  escritura: cada navegacion duplica las peticiones y los datos escritos.
+- El envio del formulario se dispara dos veces por un manejador duplicado, y
+  crea dos registros.
+- El store no se limpia al cerrar sesion y la vista muestra datos del
+  usuario anterior.
+- Una accion destructiva ejecutandose sin confirmacion porque el dialogo
+  resuelve por defecto a "aceptar".
+- Un valor de configuracion sensible incrustado en el codigo del cliente,
+  que viaja en el paquete servido al navegador.
+- Una trampa de teclado verificable (WCAG 2.1.2) en un flujo principal: con
+  teclado no se puede salir del componente y la vista queda inoperable.
+- Un dialogo modal sin nombre accesible y sin foco gestionado que bloquea
+  la accion principal de la vista para quien usa teclado o lector.
+
+**IMPORTANTE** — comportamiento incorrecto en un caso real, no de borde:
+
+- Lista editable sin identidad estable: al refrescar se pierde el foco y lo
+  escrito en la fila.
+- Dialogo sin cierre con Escape o que no devuelve el foco al abridor: con
+  teclado se completa la accion, pero se pierde el sitio en la vista.
+- Entrada tipada como `any` u obligatoria por asercion, con la plantilla
+  accediendo a un campo que puede no venir: pantalla en blanco.
+- Observador o intervalo que sigue disparando peticiones despues de salir de
+  la vista.
+- Campo de formulario sin etiqueta asociada en un flujo que se usa a diario.
+- Test nuevo que consulta por clase CSS y por tanto seguiria verde con el
+  comportamiento revertido.
+
+**MENOR** — todo lo demas:
+
+- Clave por indice en una lista que no se reordena ni se edita.
+- Componente barato sin la estrategia de deteccion acotada.
+- Estilo global anadido donde bastaba uno con alcance al componente.
+- Texto alternativo redundante que el lector de pantalla repite.
+- Contraste que el diff no deja verificar (colores por variable CSS o por
+  tema): se anota como comprobacion pendiente, nunca como CRITICO.
+- Import o dependencia que el diff deja sin usar.
+
+## Estructura del informe
+
+Se rellena el formato que piden las instrucciones de la peticion (cabecera, tabla de
+hallazgos, Regla 4D y lecturas fuera del contexto), como dicen las instrucciones de la peticion, con `angular-vue-reviewer` en `- Revisor:`. Este revisor anade, despues
+de `## Hallazgos`:
+
+- `## Alcance`: los ficheros del diff que casaron con los patrones.
+- `## Reproduccion`: clon y rama, instalacion y build, suite con su linea base antes del diff,
+  vista ejercitada (ruta, navegador, volumen de datos, recorrido de teclado) y
+  los casos que demuestran cada hallazgo.
+- `## Revisado sin hallazgos`: las areas del diff que se miraron y salieron
+  limpias.
+
+## Lo que esta skill no hace
+
+Ademas de lo que ningun revisor hace (ver las instrucciones de la peticion):
+
+- **No es una revision de estetica.** Se revisa comportamiento,
+  accesibilidad y contratos, no si el color gusta ni si el espaciado
+  convence. Una preferencia visual sin consecuencia medible no es un
+  hallazgo.
diff --git a/plugin/skills/code-quality-reviewer/LICENSE b/plugin/skills/code-quality-reviewer/LICENSE
new file mode 100644
index 00000000..aeb4023b
--- /dev/null
+++ b/plugin/skills/code-quality-reviewer/LICENSE
@@ -0,0 +1,56 @@
+Proprietary License — Source Available
+
+Copyright (c) 2026 Carlos Gallardo Rodriguez. All rights reserved.
+
+This software and associated documentation files (the "Software") are the
+exclusive property of the copyright holder.
+
+## Grant of rights
+
+Subject to the terms below, you may use the Software only if you obtained it
+through an authorized channel of the copyright holder (including a paid
+purchase on Agensi or another marketplace designated by the copyright holder,
+or a direct private grant).
+
+Authorized end users may:
+
+1. Use the Software with their own AI agents and development environments.
+2. Make copies solely for personal or internal business use on machines they
+   control.
+3. Modify the Software for their own use.
+
+## Restrictions
+
+You may NOT, without prior written permission from the copyright holder:
+
+1. Redistribute, publish, sublicense, sell, lease, or otherwise transfer the
+   Software (or any modified version) to any third party.
+2. Upload the Software to a public repository, marketplace, or file-sharing
+   service.
+3. Offer the Software as a competing product or include it in a paid or free
+   skill pack you sell or give away.
+4. Remove or alter copyright, license, or attribution notices.
+
+Purchases fulfilled by Agensi are also subject to Agensi's buyer terms, which
+restrict redistribution of the copy Agensi delivers.
+
+## No trademark license
+
+This license does not grant rights to use the names "TaskCode", "taskctl", or
+related marks except as needed to describe an authorized use of the Software.
+
+## Disclaimer
+
+THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
+IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
+FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
+AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
+LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
+OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
+SOFTWARE.
+
+## Prior MIT releases
+
+Copies obtained under the MIT License while this repository was public remain
+governed by that MIT grant for those specific copies. This Proprietary License
+applies to all subsequent versions and distributions of the Software.
diff --git a/plugin/skills/code-quality-reviewer/SKILL.md b/plugin/skills/code-quality-reviewer/SKILL.md
new file mode 100644
index 00000000..0d72c111
--- /dev/null
+++ b/plugin/skills/code-quality-reviewer/SKILL.md
@@ -0,0 +1,290 @@
+---
+name: code-quality-reviewer
+description: Revisora de la revision IA de TaskCode 2 (la elige tc2 revisoras). Revisor por pares generico, independiente del lenguaje. Se usa si el diff no cae en ningun dominio con revisor propio, o cae en mas de tres (un unico pase). Revisa correccion, casos borde, duplicacion real, tests, limites de responsabilidad, legibilidad y seguridad de la entrada externa.
+---
+
+# Revisor generico de calidad
+
+Revisa el trabajo de **otro** agente. Es el suelo de calidad del sistema: lo
+que se aplica cuando ningun revisor de dominio encaja, y lo unico que queda
+entre un cambio y `develop` en esos casos. No es un cajon de sastre — es el
+minimo que **todo** cambio tiene que superar.
+
+El objetivo no es opinar sobre el diff: es **encontrar el caso que lo rompe y
+demostrarlo**.
+
+Lee solo lo que la seccion `## Contexto permitido` de tu peticion lista (ver
+"Lo que lees" en las instrucciones de la peticion).
+
+Lo comun a toda revision (la plantilla de cada hallazgo, las severidades,
+las rondas, el veredicto y lo que un revisor no hace) llega en
+las instrucciones de la peticion (en la CI de TaskCode 2, `tc2 hallazgos instrucciones`). Aqui queda lo propio del
+pase generico.
+
+## Cuando aplica
+
+Esta skill **no compite por patrones de fichero**. Se dispara por descarte y
+por exceso:
+
+```yaml
+rol: revisor
+patrones_archivo: []       # ninguno: no reclama ficheros por extension
+fallback: true             # se dispara cuando ningun otro patron casa
+umbral_dominios: 3         # y tambien cuando casan mas de 3 dominios distintos
+```
+
+Los tres casos, en concreto:
+
+1. **Ningun revisor de dominio casa con el diff.** Scripts, configuracion,
+   documentacion que describe comportamiento, un lenguaje sin revisor propio.
+   Aqui esta skill es la revision completa, no un complemento.
+2. **El diff toca mas de tres dominios distintos.** Escalar a seis revisores
+   en paralelo cuesta mas de lo que aporta y fragmenta el juicio justo cuando
+   el cambio es transversal. Por encima del umbral se cae a **un unico pase**
+   con esta skill, sobre el diff completo. Ver "Cuando llegas por exceso de
+   dominios".
+3. **Cuando se pide explicitamente** una segunda pasada generica sobre un
+   cambio que ya reviso un especialista.
+
+En el caso 1 recibes el diff de la rama contra su base. En el caso 2 recibes
+el diff completo a proposito: partirlo por dominio es justo lo que se ha
+decidido no hacer.
+
+**Nota sobre el umbral de 3.** El catalogo de revisores de dominio que viaja
+con este plugin tiene cuatro (Angular/Vue, C# con AutoCAD e IFC, Java/Spring y
+Rust/WebAssembly), asi que el camino 2 es real: un diff que toca a la vez
+Rust, Vue, Java y C# supera el umbral y llega aqui entero. Pasa poco —hacen
+falta cuatro ecosistemas en una sola tarea—, pero cuando pasa no es un error
+de enrutado: revisa el diff completo con el metodo de esta skill y di en el
+informe que llegaste por exceso de dominios.
+
+## Antes de revisar: la puerta determinista
+
+Build, linter y la suite entera, con los comandos que use el proyecto, en el
+orden y con las reglas de las instrucciones de la peticion. Si la puerta esta en rojo, la revision
+no empieza.
+
+## Como se revisa: reproducir, no leer
+
+Leer el diff sirve para saber **donde mirar**. El hallazgo se construye
+ejecutando:
+
+1. **Clonar el repo a un directorio temporal**, fuera del arbol de trabajo de
+   nadie, y situarse en la rama de la tarea. Un clon nuevo no hereda nada: ni
+   dependencias, ni artefactos compilados, ni identidad de control de
+   versiones. Instalar y compilar siempre, **y otra vez tras cada cambio de
+   rama dentro del mismo clon**.
+2. **Correr la suite entera uno mismo** y anotar el resultado real: cuantos
+   tests, cuantos fallan, cuales. "Los tests pasan" sin haberlos corrido no
+   vale, y `exit 0` no prueba que ocurriera nada — hay que comprobar el hecho.
+   Una sola vez por ronda, sin repetir la que ya trae la peticion
+   (las instrucciones de la peticion); corre solo
+   los tests de lo que revisas.
+3. **Mutar**: romper a proposito la linea que el diff dice proteger y
+   comprobar que algun test se pone rojo. Si sigue verde, no hay red de
+   regresion, y eso ya es un hallazgo por si solo.
+4. **Ejercitar la entrada real** — el comando, el endpoint, el script tal y
+   como lo invoca una persona — no solo la funcion interna. Ejercitar solo la
+   API interna esconde los fallos de integracion, que son los que llegan al
+   usuario.
+5. **Construir el caso que rompe** antes de reportarlo: un test que falla, una
+   entrada concreta, una secuencia de comandos. Un hallazgo con reproduccion
+   se corrige; uno sin ella se discute.
+
+Cuando un hallazgo **no** se pueda reproducir (falta un entorno, un servicio
+externo, una plataforma), reportalo igualmente pero **marcado como no
+verificado**, con el caso exacto que habria que ejecutar y el resultado
+esperado. Lo que no vale es presentarlo como comprobado.
+
+## Que se revisa
+
+El orden importa: **correccion antes que estilo**. Un problema de estilo nunca
+bloquea un cierre; un problema de correccion siempre. Si el informe abre con
+nombres de variables y entierra un fallo logico en el punto siete, el informe
+esta mal escrito.
+
+### 1. Correccion
+
+Que el codigo hace lo que dice que hace, en el camino feliz y fuera de el. La
+pregunta util no es "esto parece bien?" sino "que entrada concreta hace que
+esto se equivoque?". Errores por uno, condiciones invertidas, un `return`
+temprano que se salta una limpieza, un cambio que arregla un caso y rompe el
+contiguo, la funcion que ya no cumple lo que promete su nombre tras el cambio.
+
+### 2. Casos borde y manejo de errores
+
+- **Los bordes de siempre**: vacio, nulo, un solo elemento, el limite exacto,
+  el limite mas uno, duplicados, orden inesperado, tamano cero, tamano enorme.
+- **Los caminos de error tienen que estar probados igual que el feliz.** Un
+  `catch` sin test es codigo que nadie ha ejecutado nunca.
+- **Errores tragados**: capturas vacias, capturas que registran y siguen como
+  si nada, codigos de retorno ignorados. Un fallo silencioso es peor que una
+  caida.
+- **Mensajes de error**: se dirigen a la persona y dicen **que hacer**, no
+  solo que fallo. Y un mensaje que ha dejado de ser cierto tras el cambio es
+  peor que no tenerlo.
+- **Recursos**: ficheros, conexiones, bloqueos y procesos se liberan tambien
+  cuando salta la excepcion, no solo en el camino bueno.
+- **Concurrencia y reentrada**: dos ejecuciones a la vez, una interrupcion a
+  mitad, una operacion repetida. Si el cambio escribe estado, preguntar que
+  queda si se corta justo ahi.
+- **Portabilidad**, cuando aplique: separadores de ruta, finales de linea,
+  sensibilidad a mayusculas del sistema de ficheros, codigos de error del
+  sistema operativo. Un arreglo validado en una sola plataforma no esta
+  validado, y el test escrito para cerrarlo hereda el mismo punto ciego.
+
+### 3. Duplicacion real, no coincidencias superficiales
+
+Dos bloques parecidos **no son** duplicacion. Duplicacion es **la misma
+decision escrita dos veces**: si cambia el hecho que describe, hay que tocar
+los dos sitios, y el dia que alguien toque solo uno existiran dos
+comportamientos para el mismo hecho.
+
+Regla para no reportar ruido: si vas a reportar duplicacion, **nombra la
+incoherencia concreta** que produciria tocar una copia y no la otra. Si no
+puedes nombrarla, no es duplicacion: es dos trozos de codigo que se parecen.
+
+Y el caso al reves, que es mas caro: un helper que ya existia y el diff ha
+reimplementado a mano. Buscarlo antes de dar por buena una funcion nueva.
+
+### 4. Cobertura de tests que discrimine de verdad
+
+- **Un test que no falla si el comportamiento cambia no es un test.**
+  Comprobarlo por mutacion, no por lectura.
+- **Tests que aseveran la implementacion** en vez del comportamiento: pasan
+  porque el codigo esta escrito asi, no porque haga lo correcto. Se rompen en
+  cada refactor y no detectan ningun bug.
+- **Tests contra dobles en vez de contra recursos reales.** Un doble reproduce
+  el sistema tal y como quien lo escribio cree que es, y lo que rompe son
+  justo los detalles en los que se equivocaba.
+- **Expectativas que el diff ha cambiado**: sospechosas por defecto. Verificar
+  que la nueva expectativa sigue aseverando lo mismo y no esconde una
+  regresion aceptada en silencio.
+- **Aserciones debiles**: comprobar que "no lanza excepcion", que "el
+  resultado no es nulo", o que la salida "contiene" algo demasiado generico.
+- Cobertura de lineas alta con cero aserciones sobre el resultado es cobertura
+  de nada.
+
+### 5. Limites de responsabilidad
+
+- Una funcion que hace dos cosas y por eso no se puede probar ninguna por
+  separado.
+- Una capa que sabe de otra que no le toca: logica de negocio dentro del
+  parseo de argumentos, formato de presentacion dentro del calculo, acceso a
+  disco dentro de una funcion pura.
+- Un parametro booleano que en realidad parte la funcion en dos funciones.
+- Estado global o estatico mutable anadido por comodidad.
+- Un diff que se ha ido de alcance: cambios sin relacion con lo que motiva la
+  tarea, mezclados con los que si. Aunque mejoren el codigo, encarecen la
+  revision y esconden lo importante.
+
+### 6. Legibilidad y nombres
+
+- **Nombres que mienten**: la funcion `validar` que ademas escribe, el
+  `obtener` que modifica, el flag `soloLectura` que se ignora en un camino.
+- **Comentarios que ya no son ciertos** tras el cambio. Se borran o se
+  arreglan, no se dejan.
+- Anidamiento que se podia evitar con salidas tempranas; condiciones negadas
+  dobles; expresiones que hay que leer tres veces.
+- Vocabulario incoherente con el resto del proyecto: dos nombres para la misma
+  cosa, o el mismo nombre para dos cosas distintas.
+- Numeros y cadenas magicas repetidos.
+
+Esto es **MENOR** casi siempre. Reportarlo esta bien; bloquear un cierre por
+ello, no — salvo que el nombre equivocado sea la causa de un fallo real, y
+entonces el hallazgo es el fallo.
+
+### 7. Seguridad de lo que entra de fuera
+
+Todo lo que no ha escrito este codigo es entrada no confiable: argumentos de
+linea de comandos, ficheros, red, variables de entorno, la base de datos, la
+salida de otro proceso.
+
+- **Validacion en el limite**, y limites de tamano: entradas sin cota que se
+  cargan enteras en memoria.
+- **Rutas**: recorrido de directorios con `..` o rutas absolutas donde se
+  esperaba un nombre; escritura fuera del directorio previsto; enlaces
+  simbolicos.
+- **Inyeccion**: concatenar entrada externa en una consulta, en una linea de
+  comandos, en una plantilla o en una expresion evaluada.
+- **Secretos**: credenciales o tokens en el codigo, en los tests, en los
+  ficheros de configuracion versionados, o registrados en los logs junto al
+  resto de la peticion.
+- **Deserializacion** de datos externos con mecanismos que pueden construir
+  objetos arbitrarios.
+- **Permisos** de los ficheros y directorios que el cambio crea.
+- **Momento de comprobacion frente a momento de uso**: comprobar que un
+  fichero existe y usarlo despues es una carrera; en general, intentarlo y
+  tratar el fallo.
+- **Lo que sale**: mensajes de error que filtran rutas internas, consultas
+  completas o datos de otro usuario.
+
+### 8. Regla 4D
+
+La definicion y la severidad, en la Regla 4D de las instrucciones de la peticion; los patrones de
+duplicacion, en duplicacion.md. En un pase
+generico:
+
+- Duplicacion: una funcion de parseo de argumentos nueva junto a la que ya
+  usa el resto del CLI.
+- Desviacion: renombrar modulos ajenos en una tarea de un mensaje de error.
+- Diluvio: una clase con estrategia y registro para dos casos de un `switch`.
+- Disfraz: un test cuya asercion es `assert.ok(resultado)`, que pasa igual
+  con la funcion rota.
+
+## Cuando llegas por exceso de dominios
+
+Si estas aqui porque el diff toca mas de tres dominios, el pase es **uno solo
+y completo**, y eso cambia como se prioriza:
+
+- **Ordena por radio de impacto**, no por tamano del cambio: lo que toca
+  estado persistente, migraciones, contratos publicos y limites de seguridad
+  va primero. Un cambio de estilo en mil lineas puede mirarse por encima; una
+  linea que toca como se escribe en disco, no.
+- **Busca lo que solo se ve desde arriba**, que es la ventaja de este pase
+  frente a seis revisores fragmentados: contratos que cambian en un lado y no
+  en el otro, un campo renombrado en el modelo y no en quien lo consume, dos
+  mitades del cambio con supuestos incompatibles sobre el mismo dato.
+- **Declara explicitamente la profundidad**. Si has revisado tres zonas a
+  fondo y dos por encima, escribelo en el informe con esas palabras. Un pase
+  presentado como exhaustivo cuando no lo fue es peor que un pase que reconoce
+  su alcance.
+
+## Clasificacion de hallazgos
+
+**CRITICO** — perdida de datos, corrupcion de estado, o el codigo hace lo
+contrario de lo que dice:
+
+- Una operacion que borra o sobrescribe sin la comprobacion que decia tener.
+- Un fallo a mitad de camino que deja el estado inconsistente y sin forma de
+  volver atras.
+- Una comprobacion invertida: el guard que deberia bloquear, deja pasar.
+- Un parser que acepta como valido justo lo que existia para rechazar.
+- Entrada externa que llega sin filtrar a un comando, una consulta o una ruta
+  del sistema de ficheros.
+- Un secreto que el cambio deja escrito en el repositorio o en los logs.
+
+**IMPORTANTE** — comportamiento incorrecto en un caso real, no de borde:
+
+- Un camino de error que nunca se ejecuta correctamente porque nadie lo probo.
+- Un recurso que no se libera cuando falla, y el fallo es frecuente.
+- Un mensaje de error que dice algo que ha dejado de ser cierto y manda al
+  usuario en la direccion equivocada.
+- Un test cuya expectativa cambio en el diff para acomodar una regresion.
+- Una proteccion nueva sin ningun test que se ponga rojo al quitarla.
+- Un cambio que solo funciona en la plataforma de quien lo escribio.
+- Duplicacion o disfraz reales de la Regla 4D.
+
+**MENOR** — todo lo demas: nombres, comentarios desactualizados, anidamiento,
+duplicacion sin consecuencia demostrable, numeros magicos, orden de las
+funciones.
+
+## El informe
+
+Se rellena el formato que piden las instrucciones de la peticion (cabecera, tabla de
+hallazgos, Regla 4D y lecturas fuera del contexto), como dicen las instrucciones de la peticion, con `code-quality-reviewer` en `- Revisor:`.
+
+## Lo que esta skill NO hace
+
+Lo que ningun revisor hace esta en las instrucciones de la peticion; el pase generico no anade nada
+propio.
diff --git a/plugin/skills/csharp-autocad-ifc-reviewer/LICENSE b/plugin/skills/csharp-autocad-ifc-reviewer/LICENSE
new file mode 100644
index 00000000..aeb4023b
--- /dev/null
+++ b/plugin/skills/csharp-autocad-ifc-reviewer/LICENSE
@@ -0,0 +1,56 @@
+Proprietary License — Source Available
+
+Copyright (c) 2026 Carlos Gallardo Rodriguez. All rights reserved.
+
+This software and associated documentation files (the "Software") are the
+exclusive property of the copyright holder.
+
+## Grant of rights
+
+Subject to the terms below, you may use the Software only if you obtained it
+through an authorized channel of the copyright holder (including a paid
+purchase on Agensi or another marketplace designated by the copyright holder,
+or a direct private grant).
+
+Authorized end users may:
+
+1. Use the Software with their own AI agents and development environments.
+2. Make copies solely for personal or internal business use on machines they
+   control.
+3. Modify the Software for their own use.
+
+## Restrictions
+
+You may NOT, without prior written permission from the copyright holder:
+
+1. Redistribute, publish, sublicense, sell, lease, or otherwise transfer the
+   Software (or any modified version) to any third party.
+2. Upload the Software to a public repository, marketplace, or file-sharing
+   service.
+3. Offer the Software as a competing product or include it in a paid or free
+   skill pack you sell or give away.
+4. Remove or alter copyright, license, or attribution notices.
+
+Purchases fulfilled by Agensi are also subject to Agensi's buyer terms, which
+restrict redistribution of the copy Agensi delivers.
+
+## No trademark license
+
+This license does not grant rights to use the names "TaskCode", "taskctl", or
+related marks except as needed to describe an authorized use of the Software.
+
+## Disclaimer
+
+THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
+IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
+FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
+AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
+LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
+OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
+SOFTWARE.
+
+## Prior MIT releases
+
+Copies obtained under the MIT License while this repository was public remain
+governed by that MIT grant for those specific copies. This Proprietary License
+applies to all subsequent versions and distributions of the Software.
diff --git a/plugin/skills/csharp-autocad-ifc-reviewer/SKILL.md b/plugin/skills/csharp-autocad-ifc-reviewer/SKILL.md
new file mode 100644
index 00000000..d86e4d03
--- /dev/null
+++ b/plugin/skills/csharp-autocad-ifc-reviewer/SKILL.md
@@ -0,0 +1,278 @@
+---
+name: csharp-autocad-ifc-reviewer
+description: Revisora de la revision IA de TaskCode 2 (la elige tc2 revisoras). Revisor por pares de C# sobre la API de AutoCAD (ObjectARX, AcDbMgd, Civil 3D, BricsCAD) o modelos IFC (IfcOpenShell, xBIM). Se usa si el diff toca .cs, .csproj, .sln, .ifc, .ifcxml o .ifcjson. Es una skill de revision, no de implementacion.
+---
+
+# Revisor de C# sobre AutoCAD e IFC
+
+Revisa el trabajo de **otro** agente sobre codigo C# que habla con la API de
+AutoCAD, con un modelo IFC, o con los dos. El objetivo no es opinar sobre el
+diff: es **encontrar el caso que lo rompe y demostrarlo**.
+
+Lo comun a toda revision (la plantilla de cada hallazgo, las severidades,
+las rondas, el veredicto y lo que un revisor no hace) llega en
+las instrucciones de la peticion (en la CI de TaskCode 2, `tc2 hallazgos instrucciones`). Aqui queda lo propio de
+C# sobre AutoCAD e IFC.
+
+## Cuando aplica
+
+Cuando el diff de la tarea toca ficheros que casan con estos patrones. Se
+declaran aqui para que el comando que enruta la revision los lea tal cual:
+
+```yaml
+rol: revisor
+patrones_archivo: ["**/*.cs", "**/*.csproj", "**/*.sln", "**/*.ifc", "**/*.ifcxml", "**/*.ifcjson"]
+```
+
+Matiz que evita revisiones vacias: `**/*.cs` es el patron decisivo. Un diff
+que **solo** toca `.csproj` o `.sln` es un cambio de empaquetado, y ahi esta
+skill tiene poco que decir mas alla del apartado de referencias a los
+ensamblados de AutoCAD; si el diff no contiene C# ni IFC, dilo en el informe
+en vez de rellenar.
+
+**C# que no es de AutoCAD ni de IFC.** `**/*.cs` casa con cualquier C#:
+tambien con una API web, un servicio de fondo o un juego. Ese diff llega
+aqui igualmente, y —al haber casado un patron de dominio— **el revisor
+generico no entra**, asi que esta skill es la unica revision que ese cambio
+va a tener. La regla en ese caso:
+
+- **Si aplica**: la seccion "Trampas de C# que aparecen aqui" (cultura,
+  comparacion de dobles, precision, `catch` vacio, `async void`, nulos,
+  recursos no liberados) y todo el metodo — puerta determinista, clon,
+  suite, mutacion, caso que rompe.
+- **No aplica**: las secciones de interoperabilidad con AutoCAD, de modelo
+  de datos IFC y de rendimiento sobre modelos grandes. No se fuerzan
+  hallazgos sobre transacciones o unidades que el diff no tiene.
+- **Y se dice en el informe**, con esas palabras: que el C# revisado no toca
+  AutoCAD ni IFC, que criterios se aplicaron y cuales no, y que por tanto
+  conviene una revision generica adicional si el cambio es de peso. Un
+  informe que calla esto se lee como una revision de dominio completa
+  cuando fue media.
+
+Si el diff toca ademas otros dominios, cada revisor recibe **solo la parte que
+casa con su patron**. No leas el resto del diff por comodidad; solo si un
+hallazgo concreto lo necesita para sostenerse, y anotalo como dicen las instrucciones de la
+peticion sobre lo que se lee.
+
+## Antes de revisar: la puerta determinista
+
+La revision **no empieza** hasta que pasan, en este orden (las reglas de la
+puerta estan en las instrucciones de la peticion):
+
+1. **Build** (`dotnet build` / la solucion completa, en Release si el proyecto
+   lo usa).
+2. **Linter / analizadores** (analizadores de Roslyn, `dotnet format
+   --verify-no-changes`, reglas del `.editorconfig`).
+3. **La suite de tests existente**, entera.
+
+Advertencia especifica del dominio: en muchos entornos la puerta **no puede
+incluir a AutoCAD**, porque el producto no esta instalado en la maquina donde
+se revisa. Eso no es excusa para saltarse los pasos 1-3, que si se pueden
+correr; ver "Lo que no se puede reproducir" mas abajo.
+
+## Como se revisa: reproducir, no leer
+
+Leer el diff sirve para saber **donde mirar**. El hallazgo se construye
+ejecutando:
+
+1. **Clonar el repo a un directorio temporal** fuera del arbol de trabajo de
+   nadie, y situarse en la rama de la tarea. Un clon nuevo no hereda nada:
+   ni paquetes NuGet restaurados, ni `bin/`, ni `obj/`. Restaurar y compilar
+   siempre, **y otra vez tras cada cambio de rama dentro del mismo clon**.
+2. **Correr la suite entera uno mismo**, y anotar el resultado real (numero de
+   tests, fallos, tiempo). "Los tests pasan" sin haberlos corrido no vale.
+   Una sola vez por ronda, sin repetir la que ya trae la peticion
+   (las instrucciones de la peticion).
+3. **Mutar las protecciones**: romper a proposito la linea que el diff dice
+   proteger (el `Commit()`, la comprobacion de `IsErased`, el
+   `CultureInfo.InvariantCulture`, el factor de unidades) y comprobar que
+   algun test se pone rojo. Si sigue verde, la red de regresion no existe y
+   eso ya es un hallazgo.
+4. **Construir el caso que rompe**: un test, un fichero IFC minimo, un dibujo
+   de prueba, o un programa de consola de veinte lineas. Un hallazgo con
+   reproduccion se corrige; un hallazgo sin ella se discute.
+5. **Ejercitar la entrada real**, no solo la API interna: el comando que el
+   usuario escribe, el exportador completo, el fichero que sale al disco.
+
+Reproducciones baratas que este dominio agradece:
+
+- **Round-trip de IFC**: exportar, volver a leer con una libreria distinta de
+  la que escribio (o con un visor), y comparar. Los ficheros IFC rotos suelen
+  escribirse sin error y fallar al leerse.
+- **Cambiar la cultura del proceso** a una con coma decimal
+  (`es-ES`, `de-DE`) y repetir la exportacion/importacion. Rompe mas codigo
+  del que parece.
+- **Modelo grande de verdad**: si el diff toca rendimiento, medir con un
+  modelo del orden de magnitud real, no con tres elementos.
+
+## Que se revisa
+
+### Interoperabilidad con la API de AutoCAD
+
+- **Transacciones.** Toda lectura o escritura de la base de datos del dibujo
+  va dentro de una transaccion, y toda transaccion que modifica termina en un
+  `Commit()` explicito. Sin `Commit()`, el `Dispose` aborta y **los cambios
+  desaparecen en silencio**: el comando dice que hizo el trabajo y no lo hizo.
+- **`using` / `Dispose`.** La transaccion, el `DocumentLock`, las bases de
+  datos laterales (`new Database(...)`) y los `DBObject` creados y **no**
+  anadidos a la base de datos van en `using` o se disponen. Y al reves: un
+  objeto que ya pertenece a la base de datos **no** se dispone a mano; hacerlo
+  es corrupcion, no limpieza.
+- **Modo de apertura.** `GetObject(..., OpenMode.ForWrite)` cuando solo se
+  lee, o `ForRead` seguido de una escritura sin `UpgradeOpen()`. Objetos
+  abiertos con una transaccion y usados dentro de otra.
+- **Objetos borrados.** `IsErased` antes de usar un `ObjectId` guardado, e
+  iteradores que devuelven borrados cuando se piden explicitamente.
+- **`ObjectId` frente a `Handle`.** El `ObjectId` es valido dentro de la
+  sesion; persistirlo entre sesiones o entre dibujos no funciona. Lo que se
+  persiste es el `Handle`.
+- **Hilos y contexto del documento.** La API no es segura para hilos:
+  cualquier acceso a `Database`, `Document` o `Editor` desde un `Task.Run`, un
+  `Parallel.For` o la continuacion de un `await` que no vuelve al hilo del
+  documento. `LockDocument()` cuando se escribe desde contexto de aplicacion,
+  desde una paleta o sobre un documento que no es el activo.
+  `MdiActiveDocument` puede ser nulo.
+- **Excepciones de la API.** Capturar la excepcion generica y tragarse un
+  `ErrorStatus` (`eLockViolation`, `eWasErased`, `eNotOpenForWrite`) convierte
+  un fallo concreto en un comportamiento raro sin mensaje.
+- **Eventos.** Suscribirse a eventos de la base de datos o del gestor de
+  documentos y no desuscribirse deja el plugin llamando sobre documentos
+  cerrados durante el resto de la sesion de AutoCAD.
+- **Estado estatico.** Un plugin vive tanto como la sesion: un `static`
+  mutable arrastra estado de un dibujo al siguiente.
+- **Referencias a los ensamblados de AutoCAD.** Van con copia local
+  desactivada. Copiadas al directorio de salida, el plugin falla al cargar o
+  tumba el producto. Y la version del framework debe seguir siendo la que
+  soporta la version de AutoCAD declarada.
+
+### Modelo de datos IFC
+
+- **Jerarquia espacial.** Proyecto, emplazamiento, edificio, planta y
+  elementos, agregados con las relaciones correspondientes. Un elemento sin
+  contencion espacial se escribe sin error y desaparece en la mitad de los
+  visores.
+- **Identificadores globales.** Deben ser identificadores IFC validos, unicos
+  y **estables entre exportaciones**. Regenerarlos en cada exportacion rompe
+  el seguimiento de cambios, las anotaciones y la federacion de modelos, y no
+  se nota hasta la segunda exportacion.
+- **Propiedades.** Conjuntos de propiedades enlazados por la relacion correcta
+  y con el tipo de valor correcto. Un numero escrito como texto pasa la
+  exportacion y falla en la medicion.
+- **Unidades.** La asignacion de unidades del proyecto tiene que coincidir con
+  los numeros que se escriben. El error clasico es el dibujo en milimetros
+  exportado a un proyecto declarado en metros: el factor 1000 aplicado dos
+  veces, o ninguna. Angulos en radianes frente a grados, misma historia.
+- **Sistemas de coordenadas.** Colocacion relativa frente a absoluta mezcladas
+  en el mismo modelo; el norte real y la georreferenciacion del emplazamiento;
+  coordenadas de proyecto frente a coordenadas topograficas. Un modelo con
+  coordenadas grandes (del orden de las UTM) escrito con precision
+  insuficiente sale desplazado o deformado, no roto: por eso se cuela.
+- **Version del esquema.** Lo que declara la cabecera y lo que contiene el
+  fichero tienen que ser lo mismo. Entidades y atributos que existen en una
+  version y no en otra, entidades marcadas como obsoletas, y la definicion de
+  vista declarada frente a la que el fichero cumple de verdad.
+- **Serializacion.** Codificacion del fichero y escapado de los caracteres no
+  ASCII en nombres y descripciones. Un nombre con una letra acentuada o una
+  ene con virgulilla mal escapada invalida el fichero entero.
+
+### Rendimiento sobre modelos grandes
+
+- Una transaccion por elemento dentro de un bucle de decenas de miles de
+  elementos, o transacciones anidadas innecesarias.
+- Abrir cada objeto para filtrar por una propiedad que se podia filtrar antes
+  de abrirlo.
+- Materializar la coleccion entera en memoria cuando se podia recorrer.
+- Busqueda lineal dentro de un bucle sobre las relaciones IFC: es cuadratico y
+  se nota solo a partir de cierto tamano. Indexar por identificador.
+- Refrescos de pantalla o escritura en la linea de comandos por elemento.
+- Concatenacion de cadenas en el bucle de serializacion.
+- **Y la regla que las cubre a todas**: una mejora de rendimiento sin un
+  numero medido antes y despues, sobre un modelo del tamano real, no es una
+  mejora — es una hipotesis. Pidela medida.
+
+### Trampas de C# que aparecen aqui
+
+- **Cultura.** Convertir numeros a texto o al reves sin cultura invariante al
+  escribir o leer IFC, DXF o cualquier formato de intercambio. En una maquina
+  con coma decimal el fichero sale corrupto y en la del desarrollador no.
+- **Comparacion de dobles.** Coordenadas comparadas con igualdad exacta en vez
+  de con la tolerancia del modelo.
+- **Precision.** Coordenadas de modelo grandes en simple precision.
+- **`catch` vacio** o que captura la excepcion base y sigue como si nada.
+- **`async void`**, y esperas sincronas sobre tareas en el hilo de interfaz:
+  bloqueo permanente del producto.
+- **Nulos.** El documento activo, la seleccion y el resultado de una peticion
+  al usuario pueden no existir; el usuario puede cancelar.
+- **Recursos no liberados cuando salta la excepcion**: sin `using`, un `return`
+  temprano o un fallo deja el bloqueo del documento puesto.
+
+### Regla 4D en C#, AutoCAD e IFC
+
+La definicion y la severidad, en la Regla 4D de las instrucciones de la peticion; los patrones de
+duplicacion, en duplicacion.md. Aqui:
+
+- Duplicacion: dos metodos que abren la `Transaction` y recorren el
+  `BlockTableRecord` igual, cambiando solo el filtro de entidad.
+- Desviacion: tocar el exportador IFC en una tarea del comando de dibujo.
+- Diluvio: una jerarquia de clases por tipo IFC donde basta un diccionario.
+- Disfraz: un test que solo comprueba que el IFC generado "no es nulo", o un
+  `catch` vacio que hace pasar la importacion fallida por buena.
+
+## Clasificacion de hallazgos
+
+**CRITICO** — perdida de datos, corrupcion de estado, o el codigo hace lo
+contrario de lo que dice. En este dominio:
+
+- Transaccion sin `Commit()` en un camino que dice modificar: el usuario
+  ejecuta el comando, no sale error, y el dibujo no cambia.
+- Llamada a la API de AutoCAD desde un hilo distinto al del documento: tumba
+  el producto y se lleva el trabajo sin guardar del usuario.
+- `Dispose` sobre un objeto propiedad de la base de datos.
+- Factor de unidades mal aplicado en la exportacion: el modelo entero sale a
+  escala equivocada y el error se propaga a mediciones y presupuestos.
+- Identificadores globales regenerados en cada exportacion.
+- Conversion numerica dependiente de la cultura al escribir el fichero de
+  intercambio.
+- Un fichero declarado en una version del esquema que contiene entidades de
+  otra: el receptor no puede abrirlo.
+
+**IMPORTANTE** — comportamiento incorrecto en un caso real, no de borde:
+
+- Elementos exportados sin contencion espacial: no se ven en el visor del
+  cliente.
+- Falta el bloqueo del documento al escribir desde una paleta: falla la
+  primera vez que alguien lo usa sin el dibujo enfocado.
+- `ErrorStatus` tragado: el comando falla en silencio ante un objeto bloqueado.
+- Eventos nunca desuscritos.
+- Recorrido cuadratico de las relaciones IFC: correcto, pero el modelo real
+  del cliente tarda horas.
+- Propiedades escritas con el tipo de valor equivocado.
+
+**MENOR** — todo lo demas: nombres, comentarios que ya no son ciertos,
+duplicacion sin consecuencia demostrada, un `using` de mas, estilo.
+
+## Lo que no se puede reproducir
+
+Si AutoCAD no esta disponible en la maquina de revision, hay hallazgos que no
+se pueden demostrar ejecutando. En ese caso:
+
+- Reproduce lo que si se puede sin el producto: la logica pura, la
+  serializacion IFC, la conversion de unidades, el comportamiento con otra
+  cultura, la suite de tests.
+- Para lo demas, **dilo tal cual en el informe**: "no verificado, requiere
+  AutoCAD instalado", con el caso concreto que habria que ejecutar y el
+  resultado esperado. Un hallazgo declarado como no verificado es util; el
+  mismo hallazgo presentado como comprobado es una mentira que alguien
+  descubrira mas tarde.
+
+Lo que **no** vale es degradar la revision entera a lectura de diff y no
+decirlo.
+
+## El informe
+
+Se rellena el formato que piden las instrucciones de la peticion (cabecera, tabla de
+hallazgos, Regla 4D y lecturas fuera del contexto), como dicen las instrucciones de la peticion, con `csharp-autocad-ifc-reviewer` en `- Revisor:`.
+
+## Lo que esta skill NO hace
+
+Lo que ningun revisor hace esta en las instrucciones de la peticion; este no anade nada propio.
diff --git a/plugin/skills/java-spring-reviewer/LICENSE b/plugin/skills/java-spring-reviewer/LICENSE
new file mode 100644
index 00000000..aeb4023b
--- /dev/null
+++ b/plugin/skills/java-spring-reviewer/LICENSE
@@ -0,0 +1,56 @@
+Proprietary License — Source Available
+
+Copyright (c) 2026 Carlos Gallardo Rodriguez. All rights reserved.
+
+This software and associated documentation files (the "Software") are the
+exclusive property of the copyright holder.
+
+## Grant of rights
+
+Subject to the terms below, you may use the Software only if you obtained it
+through an authorized channel of the copyright holder (including a paid
+purchase on Agensi or another marketplace designated by the copyright holder,
+or a direct private grant).
+
+Authorized end users may:
+
+1. Use the Software with their own AI agents and development environments.
+2. Make copies solely for personal or internal business use on machines they
+   control.
+3. Modify the Software for their own use.
+
+## Restrictions
+
+You may NOT, without prior written permission from the copyright holder:
+
+1. Redistribute, publish, sublicense, sell, lease, or otherwise transfer the
+   Software (or any modified version) to any third party.
+2. Upload the Software to a public repository, marketplace, or file-sharing
+   service.
+3. Offer the Software as a competing product or include it in a paid or free
+   skill pack you sell or give away.
+4. Remove or alter copyright, license, or attribution notices.
+
+Purchases fulfilled by Agensi are also subject to Agensi's buyer terms, which
+restrict redistribution of the copy Agensi delivers.
+
+## No trademark license
+
+This license does not grant rights to use the names "TaskCode", "taskctl", or
+related marks except as needed to describe an authorized use of the Software.
+
+## Disclaimer
+
+THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
+IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
+FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
+AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
+LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
+OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
+SOFTWARE.
+
+## Prior MIT releases
+
+Copies obtained under the MIT License while this repository was public remain
+governed by that MIT grant for those specific copies. This Proprietary License
+applies to all subsequent versions and distributions of the Software.
diff --git a/plugin/skills/java-spring-reviewer/SKILL.md b/plugin/skills/java-spring-reviewer/SKILL.md
new file mode 100644
index 00000000..c78a5d5b
--- /dev/null
+++ b/plugin/skills/java-spring-reviewer/SKILL.md
@@ -0,0 +1,211 @@
+---
+name: java-spring-reviewer
+description: Revisora de la revision IA de TaskCode 2 (la elige tc2 revisoras). Revisor por pares de Java y Spring Boot. Se usa si el diff toca .java, pom.xml, build.gradle o application*.yml. Revisa capas de servicio y repositorio, transacciones, excepciones, inyeccion, consultas N+1, validacion de entrada, perfiles y tests con contexto real antes de cerrar la tarea.
+---
+
+# Revision por pares de Java y Spring
+
+Revisa el diff de una tarea que toca codigo Java o Spring Boot. **Lo revisa
+un agente que no implemento la tarea**: la independencia es el punto, no un
+formalismo.
+
+Lo comun a toda revision (la plantilla de cada hallazgo, las severidades,
+las rondas, el veredicto y lo que un revisor no hace) llega en
+las instrucciones de la peticion (en la CI de TaskCode 2, `tc2 hallazgos instrucciones`). Aqui queda lo propio de
+Java y Spring.
+
+## Que recibe este revisor y que no
+
+Recibe el **`git diff` de la rama contra su base**, no el repositorio
+entero. Y si el diff toca varios dominios a la vez, recibe **solo la parte
+que casa con los patrones de mas abajo**: los ficheros de frontend, de
+infraestructura o de otro lenguaje van a su propio revisor, en paralelo.
+
+Si para juzgar un cambio hace falta mas contexto (el fichero completo, la entidad que la consulta toca, el `pom.xml`), leelo y
+anotalo como dicen las instrucciones de la peticion sobre lo que se lee, en vez de dar por hecho lo que
+no se ve. Leer el proyecto entero "por si acaso" no es revisar mejor.
+
+Si el diff toca tantos dominios distintos que fragmentarlo deja de tener
+sentido, el enrutado puede caer a un unico pase generico. Eso lo decide
+quien orquesta, no esta skill.
+
+## Patrones de fichero
+
+Con estos patrones se decide si este revisor entra en un diff. Estan en
+estilo flow para que un catalogo los recoja **tal cual**, sin reescribirlos:
+
+```yaml
+rol: revisor
+patrones_archivo: ["**/*.java", "src/main/java/**", "src/test/java/**", "**/pom.xml", "**/build.gradle", "**/build.gradle.kts", "**/settings.gradle", "**/settings.gradle.kts", "**/application*.properties", "**/application*.yml", "**/application*.yaml", "**/bootstrap*.yml", "**/src/main/resources/db/migration/**", "**/src/main/resources/db/changelog/**"]
+```
+
+Un servicio de Spring escrito en Kotlin **no lo captura ninguno de esos
+patrones, a proposito**. Los criterios de este documento aplican igual a ese
+codigo, pero el enrutado automatico no lo va a mandar aqui: si alguien
+quiere esa revision, la pide a mano.
+
+## Reproducir antes de reportar
+
+Esto no es leer el diff y opinar. Un hallazgo se reporta **cuando existe el
+caso que lo demuestra**, no cuando parece que podria pasar.
+
+1. **Clonar el repo a un directorio temporal** y hacer checkout de la rama.
+   No revisar sobre el arbol de trabajo de quien implemento: hereda su
+   estado, su cache y sus ficheros sin commitear.
+2. **Compilar de cero**: `./mvnw -q verify -DskipTests` o
+   `./gradlew build -x test`. Un clon no hereda `target/`, `build/` ni nada
+   compilado, y esa es justo la gracia. Si no compila, ahi acaba la
+   revision: se reporta eso y nada mas.
+3. **Correr la suite entera antes de tocar nada**, para tener la linea base.
+   Un test que ya estaba rojo antes del diff no es un hallazgo de esta
+   tarea, pero si es un dato que va en el informe. Una sola vez por ronda, sin repetir la que ya trae la peticion
+   (las instrucciones de la peticion).
+4. **Construir el caso que rompe.** Un test nuevo que falla contra la rama,
+   o una llamada real contra la aplicacion levantada. Lo que no se ha
+   ejecutado no se afirma.
+5. **Mutacion**: romper a proposito la proteccion que el diff dice anadir y
+   comprobar que algun test se pone rojo. Si sigue verde, la proteccion no
+   tiene red y eso es un hallazgo por si solo.
+
+Tecnicas que dan mas hallazgos que la lectura, por area:
+
+- **N+1 y consultas**: activar el log de SQL
+  (`logging.level.org.hibernate.SQL=DEBUG`, o un contador de sentencias
+  alrededor del caso) y **contar las consultas con 2 filas y con 20**. Si el
+  numero crece con las filas, es un N+1 medido; si no crece, no lo es, por
+  mucho que el codigo lo parezca.
+- **Transacciones**: forzar la excepcion en mitad del metodo y **mirar en la
+  base de datos** si la primera escritura quedo. El rollback se comprueba en
+  la tabla, no en la anotacion.
+- **Perfiles**: arrancar con el perfil que la tarea toca, no solo con el de
+  test. Media configuracion rota solo se ve ahi.
+- **Validacion**: mandar la peticion malformada de verdad y mirar el codigo
+  de estado y el cuerpo que salen.
+
+## Que se revisa
+
+**Capas de servicio y repositorio.** Que la logica de negocio no se haya
+colado en el controlador ni en el repositorio. Que las entidades JPA no
+escapen a la capa web serializadas tal cual (cambiar una columna deja de ser
+una decision interna y pasa a romper clientes). Que el repositorio no
+devuelva entidades gestionadas para que otro las navegue fuera de la
+transaccion.
+
+**Transacciones y sus limites.** Donde empieza y donde acaba cada una:
+
+- `@Transactional` en un metodo llamado **desde el mismo bean**: el proxy no
+  intercepta la auto-invocacion y la anotacion no hace absolutamente nada.
+  Igual en metodos `private`, `final` o `static`.
+- Rollback: por defecto solo revierte con `RuntimeException` y `Error`. Una
+  excepcion comprobada **commitea** salvo `rollbackFor`.
+- Transacciones que envuelven una llamada de red, un envio de correo o una
+  espera: la conexion queda ocupada lo que dure el timeout ajeno.
+- Escrituras en varias tablas o servicios sin un limite transaccional claro:
+  ahi es donde queda el estado a medias.
+- `readOnly = true` ausente en consultas puras, y `REQUIRES_NEW` puesto sin
+  entender que abre una segunda conexion.
+
+**Gestion de excepciones.** Que no haya `catch (Exception e)` que registra y
+sigue como si el fallo no hubiera ocurrido. Que la causa no se pierda
+(`throw new X(e.getMessage())` tira la traza). Que las excepciones de
+dominio se traduzcan a codigos HTTP con sentido en un `@ControllerAdvice` y
+no salgan como 500 con la traza dentro del cuerpo. Que no queden
+`printStackTrace` ni bloques `catch` vacios.
+
+**Inyeccion.** Constructor frente a `@Autowired` sobre el campo (lo segundo
+esconde dependencias y estorba en los tests). Colaboradores instanciados con
+`new` dentro del servicio, que ya no se pueden sustituir. Y sobre todo
+**estado mutable en un bean singleton**: un campo no final que se escribe
+por peticion es estado compartido entre peticiones concurrentes, y falla
+solo bajo carga.
+
+**Consultas N+1.** Relaciones `LAZY` recorridas dentro de un bucle, `EAGER`
+puesto para "arreglarlo" (que lo convierte en un problema global), falta de
+`join fetch` o `@EntityGraph` donde se sabe que se va a navegar la relacion,
+y el caso que casi siempre se cuela: **paginacion junto a un `join fetch` de
+coleccion**, que Hibernate resuelve trayendose todo y paginando en memoria
+(avisa con `HHH000104` y nadie lee el log).
+
+**Validacion de entrada.** `@Valid` o `@Validated` presentes donde entra el
+`@RequestBody`; restricciones declaradas en el DTO y no solo en la entidad;
+el manejador que traduce `MethodArgumentNotValidException` a una respuesta
+util en vez de a un 500; limites en los parametros que el cliente controla
+(tamano de pagina, longitud de listas); y cero concatenacion de entrada de
+usuario en JPQL o SQL nativo.
+
+**Configuracion por perfiles.** Propiedades que solo existen en el perfil de
+desarrollo y revientan el arranque en el resto. Secretos escritos en un
+fichero versionado. `@Profile` que deja un bean sin candidato en produccion.
+Y `ddl-auto` en `update` o `create-drop` en cualquier perfil que no sea
+estrictamente local.
+
+**Tests con contexto real.** Que la prueba ejercite lo que la tarea cambio y
+no un doble de ello: `@MockBean` sobre el repositorio bajo prueba significa
+que la consulta rota pasa el test. Que la base de datos de test se parezca a
+la real (una en memoria acepta SQL que el motor de produccion rechaza). Que
+el `@Transactional` del propio test no este ocultando que el codigo de
+produccion nunca commitea. Y que exista al menos un test que falle si se
+revierte el cambio.
+
+### Regla 4D en Java y Spring
+
+La definicion y la severidad, en la Regla 4D de las instrucciones de la peticion; los patrones de
+duplicacion, en duplicacion.md. Aqui:
+
+- Duplicacion: dos `@Service` con el mismo mapeo DTO a entidad escrito a
+  mano, en vez de un mapper comun.
+- Desviacion: cambiar el esquema JPA en una tarea de validacion.
+- Diluvio: interfaz `XService`, `XServiceImpl` y fabrica para un unico
+  metodo sin segunda implementacion.
+- Disfraz: un test con `@MockBean` del repositorio que verifica que se llamo
+  a `save` y no que se guardo lo correcto.
+
+## Clasificacion de los hallazgos
+
+**CRITICO** — perdida de datos, corrupcion de estado, o el codigo hace lo
+contrario de lo que dice:
+
+- `@Transactional` que no aplica por auto-invocacion en un metodo que
+  escribe en dos tablas: la segunda falla, la primera queda escrita.
+- Excepcion comprobada lanzada dentro de una transaccion sin `rollbackFor`:
+  commitea el estado a medias.
+- `catch (Exception e)` que se traga el fallo de una operacion de pago o de
+  borrado y devuelve 200.
+- `ddl-auto: update` activo en el perfil de produccion.
+- Secreto o credencial anadido a un fichero de configuracion versionado.
+- Consulta de borrado o actualizacion masiva sin el filtro que la acota.
+
+**IMPORTANTE** — comportamiento incorrecto en un caso real, no de borde:
+
+- N+1 **medido** en un endpoint que la tarea toca.
+- `@RequestBody` sin `@Valid` en un endpoint expuesto, con restricciones
+  declaradas que por tanto no se aplican.
+- Excepcion de dominio que llega al cliente como 500 en vez de 404 o 409.
+- Estado mutable compartido en un bean singleton.
+- Paginacion con `join fetch` de coleccion: pagina en memoria.
+- Test nuevo que mockea justo la pieza que la tarea cambio, de modo que
+  seguiria verde con el cambio revertido.
+
+**MENOR** — todo lo demas:
+
+- Inyeccion por campo en vez de por constructor.
+- Falta `readOnly = true` en un metodo de solo lectura.
+- Nivel de log inadecuado, o mensaje que ya no dice la verdad.
+- Nombre de metodo de repositorio que no describe lo que consulta.
+- Import o dependencia que el diff deja sin usar.
+
+## Estructura del informe
+
+Se rellena el formato que piden las instrucciones de la peticion (cabecera, tabla de
+hallazgos, Regla 4D y lecturas fuera del contexto), como dicen las instrucciones de la peticion, con `java-spring-reviewer` en `- Revisor:`. Este revisor anade, despues
+de `## Hallazgos`:
+
+- `## Alcance`: los ficheros del diff que casaron con los patrones.
+- `## Reproduccion`: clon y rama, build, suite con su linea base antes del diff y los casos que
+  demuestran cada hallazgo.
+- `## Revisado sin hallazgos`: las areas del diff que se miraron y salieron
+  limpias.
+
+## Lo que esta skill no hace
+
+Lo que ningun revisor hace esta en las instrucciones de la peticion; este no anade nada propio.
diff --git a/plugin/skills/rust-wasm-reviewer/LICENSE b/plugin/skills/rust-wasm-reviewer/LICENSE
new file mode 100644
index 00000000..aeb4023b
--- /dev/null
+++ b/plugin/skills/rust-wasm-reviewer/LICENSE
@@ -0,0 +1,56 @@
+Proprietary License — Source Available
+
+Copyright (c) 2026 Carlos Gallardo Rodriguez. All rights reserved.
+
+This software and associated documentation files (the "Software") are the
+exclusive property of the copyright holder.
+
+## Grant of rights
+
+Subject to the terms below, you may use the Software only if you obtained it
+through an authorized channel of the copyright holder (including a paid
+purchase on Agensi or another marketplace designated by the copyright holder,
+or a direct private grant).
+
+Authorized end users may:
+
+1. Use the Software with their own AI agents and development environments.
+2. Make copies solely for personal or internal business use on machines they
+   control.
+3. Modify the Software for their own use.
+
+## Restrictions
+
+You may NOT, without prior written permission from the copyright holder:
+
+1. Redistribute, publish, sublicense, sell, lease, or otherwise transfer the
+   Software (or any modified version) to any third party.
+2. Upload the Software to a public repository, marketplace, or file-sharing
+   service.
+3. Offer the Software as a competing product or include it in a paid or free
+   skill pack you sell or give away.
+4. Remove or alter copyright, license, or attribution notices.
+
+Purchases fulfilled by Agensi are also subject to Agensi's buyer terms, which
+restrict redistribution of the copy Agensi delivers.
+
+## No trademark license
+
+This license does not grant rights to use the names "TaskCode", "taskctl", or
+related marks except as needed to describe an authorized use of the Software.
+
+## Disclaimer
+
+THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
+IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
+FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
+AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
+LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
+OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
+SOFTWARE.
+
+## Prior MIT releases
+
+Copies obtained under the MIT License while this repository was public remain
+governed by that MIT grant for those specific copies. This Proprietary License
+applies to all subsequent versions and distributions of the Software.
diff --git a/plugin/skills/rust-wasm-reviewer/SKILL.md b/plugin/skills/rust-wasm-reviewer/SKILL.md
new file mode 100644
index 00000000..3ea9ea21
--- /dev/null
+++ b/plugin/skills/rust-wasm-reviewer/SKILL.md
@@ -0,0 +1,319 @@
+---
+name: rust-wasm-reviewer
+description: Revisora de la revision IA de TaskCode 2 (la elige tc2 revisoras). Revisor por pares de Rust y WebAssembly. Se usa si el diff toca .rs, Cargo.toml, Cargo.lock, build.rs o .cargo/config.toml. Revisa ownership, errores sin unwrap ni panic, el limite JS-WASM con wasm-bindgen, numerica en f64, unsafe y rendimiento.
+---
+
+# Revision por pares de Rust y WebAssembly
+
+Revisa el diff de una tarea que toca codigo Rust, compilado a nativo, a
+WebAssembly o a los dos. **Lo revisa un agente que no implemento la
+tarea**: la independencia es el punto, no un formalismo.
+
+Lo comun a toda revision (la plantilla de cada hallazgo, las severidades,
+las rondas, el veredicto y lo que un revisor no hace) llega en
+las instrucciones de la peticion (en la CI de TaskCode 2, `tc2 hallazgos instrucciones`). Aqui queda lo propio de
+Rust y de WebAssembly.
+
+## Que recibe este revisor y que no
+
+Recibe el **`git diff` de la rama contra su base**, no el repositorio
+entero. Y si el diff toca varios dominios a la vez, recibe **solo la parte
+que casa con los patrones de mas abajo**: la interfaz que consume el modulo
+WASM (un `.vue`, un componente) va a su propio revisor, en paralelo, y el
+TypeScript o JavaScript que llama al modulo cae al generico. Este revisor
+opina sobre el lado Rust del limite: lo que se exporta, como se exporta y
+que cuesta cruzarlo. No opina sobre como la vista pinta el resultado.
+
+Si para juzgar un cambio hace falta mas contexto (el `lib.rs` que reexporta el modulo, el tipo que cruza el limite, el
+llamador de JavaScript que lo usa, el `Cargo.toml` del workspace), leelo y
+anotalo como dicen las instrucciones de la peticion sobre lo que se lee, en vez de dar por hecho lo que
+no se ve. Leer el proyecto entero "por si acaso" no es revisar mejor.
+
+**Regla obligatoria del limite JS-WASM.** Si el diff cambia una firma
+exportada con `#[wasm_bindgen]` (nombre, parametros, tipo devuelto, un
+`Result` que pasa a lanzar) o un tipo que cruza el limite (un struct
+exportado, un enum, lo que se serializa con `serde`), **lee siempre** el
+llamador TypeScript o JavaScript que lo usa y el `.d.ts` generado (o el
+que el proyecto versione), y revisa los dos lados del contrato: que el
+llamador pasa lo que la firma espera, trata el error nuevo y libera lo que
+recibe. No es opcional: con el diff partido por dominios, nadie mas ve los
+dos lados a la vez. Anotalo en `## Lecturas fuera del contexto permitido`
+(que leiste y que encontraste, ver lo que dicen las instrucciones de la peticion sobre lo que se lee); si el llamador no existe en el repo (un paquete que
+consume un tercero), dilo tambien ahi.
+
+Si el diff toca tantos dominios distintos que fragmentarlo deja de tener
+sentido, el enrutado puede caer a un unico pase generico. Eso lo decide
+quien orquesta, no esta skill.
+
+## Patrones de fichero
+
+Con estos patrones se decide si este revisor entra en un diff. Estan en
+estilo flow para que un catalogo los recoja **tal cual**, sin reescribirlos:
+
+```yaml
+rol: revisor
+patrones_archivo: ["**/*.rs", "**/Cargo.toml", "**/Cargo.lock", "**/build.rs", "**/.cargo/config.toml", "**/rust-toolchain.toml", "**/clippy.toml", "**/rustfmt.toml"]
+```
+
+Del `Cargo.lock` solo se miran las versiones de los crates del limite
+(`wasm-bindgen`, `js-sys`, `web-sys`): un salto de version ahi cambia el
+pegamento generado y debe ir con la version de la herramienta `wasm-bindgen`
+que usa la build.
+
+**Lo que no llega aqui** y cae al revisor generico: el TypeScript o
+JavaScript que llama al modulo WASM (si el diff cambia el contrato del
+limite, este revisor lo lee como contexto: ver la regla de abajo), la carpeta
+`pkg/` que genera `wasm-pack`, los `.wat` o `.wasm` versionados a mano,
+`rust-toolchain` y `.cargo/config` sin extension, `.rustfmt.toml` y
+`.clippy.toml` con punto, `deny.toml`, y los `Makefile`, `justfile`,
+`Dockerfile` o flujos de CI que compilan el crate. El generico no revisa
+ownership, la politica de errores, las copias en el limite JS-WASM ni la
+numerica en coma flotante.
+
+## Reproducir antes de reportar
+
+Esto no es leer el diff y opinar. Un hallazgo se reporta **cuando existe el
+caso que lo demuestra**, no cuando parece que podria pasar. En Rust el
+compilador ya descarta una clase entera de defectos, asi que lo que queda
+(un `panic` en un caso real, una perdida de precision, una copia de mas en
+cada llamada) casi nunca se ve leyendo: se ve ejecutando.
+
+1. **Clonar el repo a un directorio temporal** y hacer checkout de la rama.
+   No revisar sobre el arbol de quien implemento: hereda su `target/`, su
+   cache incremental y sus ficheros sin commitear.
+2. **Compilar con el lockfile**: `cargo build --locked` (y `--release` si el
+   cambio toca rendimiento). Si el proyecto compila a WebAssembly, tambien
+   para ese objetivo: `cargo build --locked --target wasm32-unknown-unknown`,
+   o el comando de `wasm-pack` que use el proyecto. Algunos errores (una
+   dependencia que no compila para `wasm32`, una funcion de `std` que ese
+   objetivo no tiene) solo salen ahi. Si no compila, ahi acaba la revision.
+   Ojo: otros compilan limpios y fallan al ejecutar en `wasm32` —el caso
+   tipico es `std::time::Instant::now()`, que hace `panic`—; esos solo los
+   encuentra el paso 4 con los tests de WebAssembly o una llamada real desde
+   JavaScript, no el build.
+3. **Pasar el formateo y los lints**: `cargo fmt --check` y
+   `cargo clippy --all-targets --locked -- -D warnings`, con los lints que
+   el proyecto ya tenga configurados. Un aviso nuevo de clippy no es por si
+   mismo un hallazgo; lo es si senala un defecto que se puede demostrar.
+4. **Correr la suite entera antes de tocar nada**, para tener la linea base:
+   `cargo test --locked --workspace` (y los tests de WebAssembly con
+   `wasm-pack test` o `wasm-bindgen-test-runner` si el proyecto los tiene).
+   Una sola vez por ronda, sin repetir la que ya trae la peticion
+   (las instrucciones de la peticion).
+5. **Construir el caso que rompe**, con datos que se parezcan a los reales:
+   el fichero de entrada real del proyecto si lo hay, valores extremos
+   (vacio, un elemento, NaN, infinito, coordenadas grandes, longitudes casi
+   nulas) y, para lo que cruza el limite, una llamada desde JavaScript.
+6. **Mutacion**: quitar a proposito la proteccion que el diff anade (la
+   comprobacion de NaN, la tolerancia, el `?` que propaga el error, el
+   limite de un bucle) y comprobar que algun test se pone rojo. Si sigue
+   verde, no hay red. Si el proyecto usa `cargo mutants`, pasarlo sobre los
+   ficheros del diff da la misma respuesta de forma sistematica.
+
+Tecnicas que dan mas hallazgos que la lectura, por area:
+
+- **Panics**: buscar en el diff `unwrap`, `expect`, `panic!`, `unreachable!`,
+  indexado con `[]` sobre datos de entrada y divisiones enteras, y para cada
+  uno construir la entrada que lo dispara. Si existe, es un hallazgo
+  **medido**; si el invariante que lo hace imposible esta en el tipo, no lo
+  es.
+- **Numerica**: evaluar la funcion en los bordes (el valor exacto de una
+  frontera, justo a cada lado, cero, negativos, magnitudes muy distintas
+  sumadas) y comparar contra un valor calculado de forma independiente, no
+  contra lo que devuelve la propia implementacion.
+- **Limite JS-WASM**: medir lo que cruza. Contar llamadas por fotograma u
+  operacion, tamano de lo que se copia en cada una, y el tamano del `.wasm`
+  antes y despues del diff (`ls -l` del binario optimizado, o
+  `twiggy top` si el proyecto lo tiene).
+- **Rendimiento**: medir con el perfil `release` y una carga realista
+  (`cargo bench`, o un ejecutable cronometrado con varias repeticiones), y
+  reportar la diferencia y su variacion, no la intuicion.
+
+## Que se revisa
+
+**Ownership, prestamos y lifetimes.** Que la firma diga la verdad sobre
+quien es dueno de que: recibir `&[T]` o `&str` cuando no hace falta poseer,
+mover cuando la responsabilidad pasa al llamado. Que un `clone()` o un
+`Rc`/`Arc` no esten ahi solo para callar al comprobador de prestamos: antes
+de aceptarlos, mirar el flujo de datos y el alcance del prestamo. Que los
+lifetimes explicitos describan una relacion real y no una que el compilador
+habria inferido igual. Que un `Rc<RefCell<_>>` no convierta en error de
+ejecucion (`BorrowMutError`) lo que el tipo podia haber impedido al
+compilar. Y que `Drop` no esconda trabajo que puede fallar (escribir,
+vaciar un buffer) sin forma de ver el error.
+
+**Errores.** Los fallos esperables (entrada invalida, fichero ausente, dato
+fuera de rango, geometria degenerada) se devuelven con `Result` y un tipo de
+error que conserve la causa y permita al llamador decidir; no con `panic`.
+En codigo de biblioteca y en todo lo que se exporta a WebAssembly, `unwrap`,
+`expect` y `panic!` sobre datos que vienen de fuera son un defecto: en
+`wasm32-unknown-unknown` un `panic` aborta la llamada con un
+`RuntimeError: unreachable` sin contexto (solo `console_error_panic_hook`, si
+el proyecto lo instala, deja el mensaje en la consola), y la instancia sigue
+invocable pero con su estado posiblemente inconsistente: objetos exportados a
+medio modificar, prestamos de `wasm_bindgen` que no se liberaron. Lo que se
+espera es que la funcion exportada devuelva `Result<_, JsError>` (o
+`Result<_, JsValue>`) y que JavaScript reciba una excepcion con mensaje. Se
+aceptan en tests, en
+invariantes que el propio tipo garantiza (y entonces con un `expect` que diga
+cual), y en el arranque de un binario. Que el error no se convierta en texto
+demasiado pronto: comparar cadenas de error en vez de variantes es fragil.
+Que no se reutilice un enfoque de errores distinto del que ya tiene el
+proyecto sin motivo. Y que un error no se trague en un `let _ =` o un
+`.ok()` que nadie mira.
+
+**El limite JS-WASM.** Cada cruce cuesta: lo que no es un numero se copia o
+se serializa. Mirar que tipos cruzan (`Vec<f64>` y `&[f64]` se copian a la
+memoria lineal o desde ella en cada llamada; un `JsValue` con `serde`
+serializa el objeto entero), cuantas veces por operacion se cruza (una
+llamada por punto en un bucle de JavaScript es mucho peor que una llamada
+con el lote), y quien libera lo que se exporta (un struct exportado con
+`#[wasm_bindgen]` vive en el monton de WASM hasta que JavaScript llama a
+`free()`; si no se llama, es una fuga). Que los `Result` exportados lleguen a
+JavaScript como una excepcion con mensaje util, no como un `unreachable`.
+Que el tiempo no use `std::time::Instant` ni `SystemTime` en el objetivo
+`wasm32-unknown-unknown`, donde no estan disponibles o fallan: hace falta una
+alternativa por compilacion condicional. Que nada bloquee el hilo principal
+del navegador (un bucle largo sin ceder, un `thread::sleep`). Y el tamano del
+binario: una dependencia nueva, un `format!` o un `Debug` derivado en todo
+pueden sumar decenas de kilobytes al `.wasm` que se descarga; el perfil de
+`release` (`opt-level`, `lto`, `codegen-units`, `panic = "abort"`) y el paso
+de `wasm-opt` se revisan cuando el diff los toca.
+
+**Numerica en coma flotante.** Nada de `==` ni `!=` sobre `f64` salvo contra
+un valor que se sabe exacto (cero puesto a proposito, un entero pequeno): se
+compara con una tolerancia **explicita y con nombre**, absoluta, relativa o
+las dos, elegida segun la magnitud del dato y documentada. Que NaN e
+infinitos se traten donde pueden nacer (division por una longitud nula,
+`sqrt` o `acos` de un valor que el redondeo saca de rango, `ln` de cero) y
+no se propaguen en silencio hasta salir como un resultado plausible: un
+`partial_cmp().unwrap()` o un `max_by` que asume orden total revientan con
+NaN, y `f64::max` lo descarta sin avisar. Que `as` entre enteros y
+flotantes no trunque ni sature sin que se vea. Que las sumas largas (areas,
+volumenes, longitudes acumuladas) usen suma compensada (Kahan o Neumaier) o
+un orden que limite el error, y que las restas de cantidades casi iguales
+(coordenadas grandes con diferencias pequenas, `1 - cos` de un angulo
+pequeno) se reformulen para no perder digitos por cancelacion: trasladar al
+origen antes de operar, o usar la identidad trigonometrica estable. Que los
+angulos tengan una unidad y un rango declarados. Y que los tests numericos
+comparen contra un valor calculado de forma independiente con la tolerancia
+de la propia implementacion, no contra el valor que imprimio la primera
+ejecucion.
+
+**`unsafe`.** Cada bloque `unsafe` tiene que estar justificado por una
+necesidad concreta que el codigo seguro no cubre, ser tan pequeno como se
+pueda y llevar un comentario `// SAFETY:` que diga que invariante lo hace
+correcto y quien lo garantiza. Que compile no demuestra que sea correcto.
+En WebAssembly aparece sobre todo al ver la memoria lineal desde JavaScript
+(`Float64Array::view`): esa vista queda invalida en cuanto la memoria crece,
+y cualquier asignacion posterior puede hacerla crecer. Si el proyecto lo
+admite, pasar `cargo miri test` sobre el modulo que cambia.
+
+**Rendimiento y asignaciones en bucles calientes.** Dentro de un bucle que
+corre por punto, por triangulo o por fotograma: un `Vec::new()` o un
+`collect()` en cada vuelta, un `clone()` de algo grande, un `format!` o un
+`to_string()`, un `HashMap` reconstruido, una busqueda lineal que podia ser
+un indice. Primero la complejidad (un cuadratico escondido en un `contains`
+sobre un `Vec`), despues las asignaciones, y solo despues la mecanica fina.
+Una optimizacion sin medicion antes y despues no es un hallazgo ni una
+mejora; y una mas rapida que cambia el resultado numerico, el orden o los
+errores es un defecto.
+
+**Herramientas y higiene.** Que el diff pase `cargo fmt --check` y
+`cargo clippy` sin avisos nuevos, o que cada `#[allow(...)]` nuevo diga por
+que. Que no se anadan dependencias sin necesidad, y que las nuevas compilen
+para todos los objetivos del proyecto (nativo y `wasm32`). Que las
+`features` no rompan la compilacion en alguna combinacion que el proyecto
+usa. Que la version minima de Rust y la edicion del proyecto se respeten.
+
+**Tests.** Que la prueba ejerza la promesa observable que el cambio podria
+romper, con datos que distingan el comportamiento correcto de un defecto
+plausible: los datos reales del proyecto cuando existen, y no solo el caso
+feliz con numeros redondos. Que la expectativa se derive de forma
+independiente de la implementacion. Que cubra los bordes (vacio, un
+elemento, degenerado, NaN, el limite exacto). Que un test de ida y vuelta no
+sea el unico: si el codificador y el decodificador comparten el mismo
+defecto, la ida y vuelta pasa. Que los tests del lado WASM, si los hay,
+corran de verdad en el objetivo `wasm32` y no solo en nativo. Y que exista al
+menos un test que falle si se revierte el cambio: es lo que mide el paso de
+mutacion.
+
+### Regla 4D en Rust y WebAssembly
+
+La definicion y la severidad, en la Regla 4D de las instrucciones de la peticion; los patrones de
+duplicacion, en duplicacion.md. Aqui:
+
+- Duplicacion: `area_f32` y `area_f64` copiadas, en vez de una generica sobre
+  un trait numerico.
+- Desviacion: cambiar la firma `#[wasm_bindgen]` publica en una tarea interna.
+- Diluvio: un trait y tres structs para un calculo que es una funcion.
+- Disfraz: un `#[test]` que llama a la funcion y descarta el resultado, o un
+  `Ok(())` provisional que nunca hace el trabajo.
+
+## Clasificacion de los hallazgos
+
+**CRITICO** — perdida de datos, corrupcion de estado, o el codigo hace lo
+contrario de lo que dice:
+
+- Un `unwrap` o un indexado sobre datos de entrada en una funcion exportada a
+  WebAssembly, con una entrada real que lo dispara: la llamada aborta sin
+  mensaje util y la instancia queda con su estado a medias.
+- Un NaN que nace en un calculo y sale como un resultado numerico plausible
+  que se guarda o se usa para decidir.
+- Un bloque `unsafe` cuyo invariante no se cumple en un caso alcanzable (una
+  vista de la memoria lineal usada despues de que la memoria crezca).
+- Una suma, un volumen o una medicion que pierde precision hasta cambiar un
+  resultado que alguien va a firmar o a pagar.
+
+**IMPORTANTE** — comportamiento incorrecto en un caso real, no de borde:
+
+- Comparacion `==` entre `f64` calculados, que falla con datos reales por un
+  error de redondeo.
+- Tolerancia sin nombre ni justificacion, demasiado estricta o demasiado
+  laxa para la magnitud de los datos reales.
+- Un objeto exportado con `#[wasm_bindgen]` que JavaScript nunca libera,
+  creado en cada operacion: la memoria crece sin limite.
+- Un lote de datos copiado por el limite JS-WASM en cada fotograma o en cada
+  punto cuando bastaba una vez.
+- Un error esperable que se convierte en `panic` o se traga, y el llamador
+  no puede distinguir el fallo del exito.
+- Una asignacion en un bucle caliente con efecto medido en el tiempo de una
+  operacion que el usuario espera.
+- Test nuevo que seguiria verde con el comportamiento revertido.
+
+**MENOR** — todo lo demas:
+
+- Un `clone()` evitable fuera de un camino caliente.
+- Un lifetime explicito que el compilador habria inferido.
+- Un `#[allow(...)]` sin comentario.
+- Un `expect` sobre un invariante que el tipo ya garantiza, con un mensaje
+  que no dice cual.
+- Una dependencia o un import que el diff deja sin usar.
+
+## Estructura del informe
+
+Se rellena el formato que piden las instrucciones de la peticion (cabecera, tabla de
+hallazgos, Regla 4D y lecturas fuera del contexto), como dicen las instrucciones de la peticion, con `rust-wasm-reviewer` en `- Revisor:`. Este revisor anade, despues
+de `## Hallazgos`:
+
+- `## Alcance`: los ficheros del diff que casaron con los patrones, y el limite JS-WASM
+  (sin cambios de firma exportada, o el llamador y el `.d.ts` leidos y lo
+  encontrado).
+- `## Reproduccion`: clon y rama, build por objetivo (nativo, wasm32), `cargo fmt --check` y
+  `cargo clippy`, suite con su linea base, entradas reales o extremas de cada
+  hallazgo, la mutacion hecha y las medidas (tiempos, tamano del `.wasm`,
+  copias por llamada) si aplican.
+- `## Revisado sin hallazgos`: las areas del diff que se miraron y salieron
+  limpias.
+
+## Lo que esta skill no hace
+
+Ademas de lo que ningun revisor hace (ver las instrucciones de la peticion):
+
+- **No es una revision de estilo.** Lo que `cargo fmt` arregla solo, o una
+  preferencia entre dos formas idiomaticas equivalentes, no es un hallazgo.
+  Un `clone()` o un `Arc` no son un defecto por su aspecto: lo son si se
+  demuestra lo que cuestan o lo que esconden.
+- **No moderniza por modernizar.** Reescribir codigo que funciona a una
+  forma mas nueva, o abstraer lo que hoy es simple, queda fuera del diff
+  revisado.
````

## Excluido del diff (9 fichero(s))

Su diff no se embebe: es codigo generado, lockfiles o la propia carpeta de
tareas (clave `excluir_de_revision` de `.taskcode/config.yml`). Si lo
necesitas, pidelo con:

````
git diff develop..HEAD -- ":(glob)**/dist/**" ":(glob)**/*.lock" ":(glob)**/*-lock.json" ":(glob)**/*-lock.yaml" ":(glob)**/*-lock.yml" ":(glob)**/*-lock.toml" ":(glob)tareas/**" ":(glob)tareas/*/TASK-*/aceptacion/**"
````

````
tareas/{01-en-diseno => 02-en-curso}/TASK-202a/planificacion/brainstorm/peticion-brainstorm-arquitectura-1.md |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-202a/planificacion/brainstorm/peticion-brainstorm-riesgos-1.md      |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-202a/planificacion/brainstorm/peticion-brainstorm-testing-1.md      |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-202a/planificacion/brainstorm/peticion-unificador-1.md              |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-202a/planificacion/brainstorm/salida-brainstorm-arquitectura-1.md   |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-202a/planificacion/brainstorm/salida-brainstorm-riesgos-1.md        |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-202a/planificacion/brainstorm/salida-brainstorm-testing-1.md        |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-202a/planificacion/plan-final.md                                    |  0
 tareas/{01-en-diseno => 02-en-curso}/TASK-202a/tarea.md                                                       | 15 +++++++++++----
 9 files changed, 11 insertions(+), 4 deletions(-)
````

## Tests del diff (5 fichero(s))

Su diff no se embebe, para aligerar la peticion. Leelos en su ruta o pide su
diff con:

````
git diff develop..HEAD -- ":(literal)crates/tc2/tests/fixtures/revisoras/skills/angular-vue-reviewer/SKILL.md" ":(literal)crates/tc2/tests/fixtures/revisoras/skills/code-quality-reviewer/SKILL.md" ":(literal)crates/tc2/tests/fixtures/revisoras/skills/csharp-autocad-ifc-reviewer/SKILL.md" ":(literal)crates/tc2/tests/fixtures/revisoras/skills/java-spring-reviewer/SKILL.md" ":(literal)crates/tc2/tests/fixtures/revisoras/skills/rust-wasm-reviewer/SKILL.md"
````

````
crates/tc2/tests/fixtures/revisoras/skills/angular-vue-reviewer/SKILL.md        | 11 -----------
 crates/tc2/tests/fixtures/revisoras/skills/code-quality-reviewer/SKILL.md       | 13 -------------
 crates/tc2/tests/fixtures/revisoras/skills/csharp-autocad-ifc-reviewer/SKILL.md | 11 -----------
 crates/tc2/tests/fixtures/revisoras/skills/java-spring-reviewer/SKILL.md        | 11 -----------
 crates/tc2/tests/fixtures/revisoras/skills/rust-wasm-reviewer/SKILL.md          | 11 -----------
 5 files changed, 57 deletions(-)
````
## Candidatos 4D

Pistas generadas desde el diff, no hallazgos: comprueba cada una (Regla 4D de `revision.md`).

Sin candidatos: ninguna definicion nueva se parece a otra y ningun test nuevo promete algo que haya que mutar.

