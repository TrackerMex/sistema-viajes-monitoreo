---
name: harness-product-design
description: Define what makes this project distinct before building it, so features and UI don't come out generic. Interviews the human in rounds to write docs/product.md (users, problem, differentiators, key tasks, domain vocabulary, business rules, voice, surfaces, non-goals); then, if the project has a UI, proposes 2–3 distinct visual directions grounded in the product (or documents the existing one) and records the chosen one as tokens and rules in docs/visual-direction.md. Stops for human approval. Use at project start, when init.sh says the product or the visual direction is undefined, before the first UI feature, for a redesign, or when asked why the output looks generic.
---

# harness-product-design

Ejecuta el `leader`. Escribe `docs/product.md` y `docs/visual-direction.md` y
se detiene para que el humano apruebe. **No escribe código de la aplicación:**
los tokens llegan al código como una feature normal (spec → gate → TDD).

Lo genérico aparece cuando el agente rellena con valores por defecto lo que
nadie decidió: para quién es, cómo se llaman las cosas, qué tono tiene, qué
aspecto tiene. Esta skill obliga a decidirlo una vez, con el humano, y lo deja
escrito para todas las sesiones y agentes.

Archivo de apoyo: `generic-tells.md`, los patrones que delatan un producto
genérico (visuales, de textos, de UX y de backend).

## Cuándo se ejecuta

| Disparador | Qué hacer |
|---|---|
| Proyecto nuevo, o `./init.sh` avisa "Producto sin definir" | Fase 1 |
| `docs/product.md` `approved` o `skipped`, el proyecto tiene interfaz y `docs/visual-direction.md` está `pending` | Fase 2, antes de la primera feature con interfaz |
| `docs/visual-direction.md` recién aprobado | Fase 2, paso 6 (crear la feature) |
| El humano pide un rediseño o dice que "se ve genérico" | Fase 2 con la dirección actual como antirreferencia |
| Cambia algo de fondo (otro público, otro problema) | Fase 1 de nuevo para las secciones afectadas, y nueva aprobación |

Orden al arrancar un proyecto: **producto** (esta skill, Fase 1) → **stack**
(`harness-stack-advisor`, que parte de `docs/product.md`) → **skills**
(`harness-stack-skills`, que el advisor lanza al aprobarse el stack) →
**dirección visual** (Fase 2, que ya puede usar las skills de diseño
instaladas) → primera feature.

## Reglas

1. **Los hechos los buscas tú o los da el humano; las decisiones se
   recomiendan.** Lo que puedas saber leyendo el código, el README o `docs/`
   no se pregunta.
2. **Nunca inventes datos del producto.** Los hechos (qué problema hay hoy y
   cómo se resuelve, qué lo hace distinto, reglas del negocio, regulación) solo
   los aporta el humano. Si no los sabe, se anotan como **supuesto** y siguen
   marcados en el documento hasta que alguien los confirme.
3. **Propón, no impongas.** Cada decisión lleva tu recomendación; cada
   dirección visual, el porqué. El humano puede aceptar, cambiar o mezclar.
4. **Si ya existe marca, design system o producto en marcha, documéntalo**
   en vez de reinventarlo. Para un rediseño, lo actual es la antirreferencia.
5. **No sobrescribas documentos del humano.** Si `docs/product.md` o
   `docs/visual-direction.md` existen sin la marca `harness:` en el
   frontmatter, son suyos: úsalos como fuente y pídele que los renombre antes
   de escribir los del harness.

---

## Fase 1 — Producto (`docs/product.md`)

### 1. Reunir lo que ya se sabe

Lee `docs/product.md`, `docs/stack.md` §1, el README, `feature_list.json` y,
si hay código, sus pantallas, modelos y rutas (usa el grafo de graphify si
existe). Lo que saques de ahí va como **propuesta** con su fuente ("según el
README…"); lo demás se pregunta.

### 2. Entrevistar por rondas

Pregunta solo lo que falte, en rondas de **como máximo 6 preguntas**
numeradas. En cada ronda van solo las preguntas que ya se pueden responder:
si una depende de otra aún abierta, va en la ronda siguiente.

Hay dos tipos de pregunta y se escriben distinto:

**Decisiones** (a quién apuntar primero §1, tareas de la v1 §4, nombres §5,
voz §7, superficies §8, fuera de alcance §9): llevan tu recomendación,
redactada para que "sí" la acepte.

```
**P1 · Para quién** — ¿A quién apuntas primero y en qué momento lo usa?
➡️ Recomendación: <tu propuesta concreta, sacada de lo que ya dijo el humano>
```

**Hechos** (problema y alternativa actual §2, qué lo hace distinto §3, reglas
del negocio §6, restricciones y regulación §10): pregunta abierta con un
ejemplo de la *forma* de respuesta, **sin recomendación**. Así un "sí a todo"
no aprueba datos inventados.

```
**P3 · Alternativa actual** — ¿Cómo lo resuelven hoy y qué les falla?
(Forma de respuesta: "una libreta y WhatsApp; se olvidan turnos y nadie
avisa a los que faltan".) Si no lo sabes, lo anoto como supuesto.
```

Para §3 puedes ofrecer 2 o 3 opciones que salgan de las respuestas del humano,
sin elegir tú: el humano elige, mezcla o escribe la suya.

Orden típico de las rondas:

1. Para quién, problema, alternativa actual y superficies (§1, §2, §8).
2. Qué lo hace distinto y tareas clave (§3, §4).
3. Vocabulario, reglas del negocio y fuera de alcance (§5, §6, §9).
4. Voz y tono, con un ejemplo de error y otro de estado vacío (§7), y restricciones (§10).

Pide ejemplos concretos, no adjetivos: "rápido" o "moderno" no deciden nada;
"lo usan de pie con una mano" sí.

### 3. Escribir y parar

1. Escribe `docs/product.md` completo con `status: proposed` y la fecha en
   `updated`. Lo que quedó como supuesto lleva la marca **(supuesto)**.
2. Ejecuta `./init.sh --harness-only`.
3. **Para.** Informa: `"propuesta → docs/product.md"` y pide al humano que lo
   revise, marque "Aprobado por humano" con fecha y ponga `status: approved`.
   Si no quiere definirlo: `status: skipped`, la misma casilla con fecha y el
   motivo. Ningún agente marca esa casilla.

---

## Fase 2 — Dirección visual (`docs/visual-direction.md`)

Hay interfaz si `docs/product.md` §8 marca Web, Móvil o Escritorio, o si
`bash scripts/detect-stack --roles` muestra `frontend` o `mobile`. Los
frameworks que sirven HTML desde el servidor (Django, Rails, Laravel, Phoenix)
salen como `backend`: si §8 no lo aclara, pregunta si tienen pantallas. Sin
interfaz, propón `status: not-applicable` y que el humano marque la casilla.

Si el producto está `skipped`, antes de proponer pregunta lo mínimo en una
ronda (quién lo usa, dónde y en qué momento, y la tarea principal) y anótalo
en el §1 de `docs/visual-direction.md`: sin eso las direcciones salen de la
nada.

### 1. Partir de lo que existe

- **Ya hay marca, design system o una interfaz coherente que el humano quiere
  conservar:** modo documentar. Extrae sus colores, fuentes, espaciados,
  componentes y estados reales, documéntalos tal cual (`direction: actual`) y
  pregunta solo lo que falte. Sáltate los pasos 2 a 4.
- **Hay una interfaz sin sistema:** inventaria sus valores reales (colores y
  tamaños sueltos). Una de las direcciones del paso 2 puede ser "ordenar lo
  actual".
- **No hay nada:** sigue al paso 2.

### 2. Proponer 2 o 3 direcciones distintas

Que difieran en algo de fondo (tipografía, densidad, layout, carácter), no
solo en el color. Cada una con:

- **Nombre** y **concepto en una frase**, sacado del mundo del producto: sus
  materiales, su jerga, el lugar y el momento en que se usa (`docs/product.md`
  §1 y §4). Una app para un taller mecánico y otra para una librería infantil
  no pueden parecerse.
- **Paleta** de 4 a 6 colores con nombre y hex, con el contraste de los pares de texto.
- **Tipografía:** familias, para qué rol cada una, y la escala de tamaños.
- **Layout:** una frase y un boceto ASCII de la pantalla de la tarea clave T1.
- **Forma, profundidad y movimiento:** radios, bordes, sombras, qué se anima.
- **Iconos, imágenes y modo oscuro:** qué familia de iconos, qué tipo de
  imagen (o ninguna) y si hay modo oscuro.
- **Elemento memorable:** la única cosa audaz.
- **Qué evita** de `generic-tells.md`.

### 3. Autocrítica antes de enseñarlas

Para cada dirección pregúntate: "¿Habría propuesto esto para cualquier
proyecto parecido?". Si la respuesta es sí en algún eje (la paleta, la
fuente, el layout), cámbialo y di qué cambiaste y por qué. Revisa que ninguna
caiga en los patrones de `generic-tells.md` salvo que el producto lo pida
expresamente.

Si la skill `frontend-design` u otra de criterio visual está instalada,
úsala en este paso. Esta skill no depende de ninguna.

### 4. Presentarlas y dejar elegir

Enséñalas en el chat, una tras otra, con su boceto. Si el humano quiere
verlas, puedes generar `docs/visual-direction-preview.html`: un único archivo
estático, sin build ni scripts, con las direcciones lado a lado usando
contenido real del producto (nada de lorem ipsum). Puede cargar las fuentes
propuestas desde su CDN (p. ej. Google Fonts) para que se vean de verdad, con
una de sistema como respaldo; nada más de red. El humano elige una, pide
mezclar o pide otra ronda.

### 5. Escribir y parar

1. Escribe `docs/visual-direction.md` con la dirección elegida: tokens y
   dónde viven en el código (§3), layout (§4), componentes base (§5), estados
   (§6), textos (§7), accesibilidad (§8) y la lista de prohibidos (§9), que
   incluye los patrones de `generic-tells.md` que esta dirección descarta.
   `status: proposed` y `direction: <nombre>`.
2. Ejecuta `./init.sh --harness-only`.
3. **Para.** Informa: `"propuesta → docs/visual-direction.md (dirección
   <nombre>)"` y pide la aprobación con fecha. Si el humano no quiere
   definirla: `status: skipped`, la casilla con fecha y el motivo.

### 6. Tras la aprobación: la feature que lleva los tokens al código

Cuando el humano aprueba (en esta sesión o en la siguiente):

1. Añade a `feature_list.json` una feature `pending` con el siguiente `id`
   libre: `sistema-de-diseno` la primera vez; en un rediseño,
   `rediseno-<direccion>` (nunca repitas un `name`). Colócala antes que las
   features pendientes con interfaz y con su misma prioridad o mayor. Su
   `description`: llevar los tokens al código (variables CSS o tema del
   framework), **desactivar los valores por defecto del framework** para que
   un color o tamaño fuera del sistema no exista (en Tailwind v4,
   `--color-*: initial` dentro de `@theme`; en otros, un tema propio
   completo o una regla de lint) y crear los componentes base de §5 con sus
   estados.
2. Actualiza `STATUS.md` (la línea "Features completadas: X/Y" y el estado
   actual) y ejecuta `./init.sh --harness-only`.

En modo documentar (interfaz existente) la feature es opcional: solo hace
falta si los tokens aún no viven en un único sitio del código.

---

## Cómo lo usan los demás agentes

- **spec_author:** escribe los requisitos con el vocabulario de §5 de
  `docs/product.md`, respeta §6 y §9, marca los que se apoyan en un supuesto
  y, en features con interfaz, añade un requisito por cada estado de
  `docs/visual-direction.md` §6 que aplique.
- **implementer:** nombra entidades, rutas y componentes con ese vocabulario;
  en la interfaz usa solo los tokens de `docs/visual-direction.md`, cubre los
  estados y escribe los textos con la voz del producto.
  `docs/visual-direction.md` es el brief visual: manda sobre cualquier skill
  de diseño instalada.
- **reviewer:** verifica CHECKPOINTS C11 sobre lo que la feature añade o
  cambia.

### Que el backend tampoco sea genérico

- Entidades, tablas y endpoints con los nombres de §5 (`Cita`, `Paciente`;
  no `Item` ni `/api/data`).
- Las reglas de §6 viven en el `domain`, con un test cada una.
- Errores con un código estable y un mensaje que dice qué pasó y cómo seguir.
  El mismo formato de error, paginación y fechas en todos los endpoints,
  documentado en `docs/conventions.md`.
- Nada de configurabilidad "por si acaso" (roles, multiempresa, flags) que
  `docs/product.md` no pida.

## Skills complementarias

`harness-stack-skills` busca, según lo que tenga el proyecto (front, back o
los dos), skills de criterio visual, revisión de interfaz, buenas prácticas
del framework, diseño de APIs y bases de datos. Si las hay instaladas, se
usan junto con esta: ellas aportan criterio general; `docs/product.md` y
`docs/visual-direction.md` dicen qué aplica a este proyecto, y mandan si
chocan (p. ej. `frontend-design` no elige otra paleta ni otras fuentes).
