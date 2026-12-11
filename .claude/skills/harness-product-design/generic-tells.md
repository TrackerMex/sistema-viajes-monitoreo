# Patrones que delatan un producto genérico

Material de apoyo de `harness-product-design`. Ninguno está prohibido en
abstracto: lo genérico es usarlos **por defecto**, sin que el producto los
pida. Si `docs/product.md` o el humano piden uno expresamente, se usa.

`docs/visual-direction.md` §9 copia los que la dirección elegida descarta, y el
reviewer los busca en cada feature (CHECKPOINTS C11).

## Visual

- Degradados morados o azules, o manchas difusas de color, como fondo decorativo.
- La misma fuente sans de siempre (Inter, Roboto, la del sistema) en todo, sin
  que nadie la eligiera, o la misma pareja de fuentes en todos los proyectos.
- Portada con titular centrado, subtítulo, dos botones y debajo una rejilla de
  tres tarjetas con icono.
- Todo metido en tarjetas iguales: el mismo radio, la misma sombra gris suave,
  el mismo relleno, sea cual sea su importancia.
- Emojis como iconos, o iconos decorativos que no ayudan a entender nada.
- Cristal esmerilado (blur y transparencia) sin motivo.
- Una etiqueta pequeña en MAYÚSCULAS con letras espaciadas encima de cada título.
- Numeración 01 / 02 / 03 en contenido que no es una secuencia.
- Una sola palabra del titular en otro color, en cursiva o con subrayado de color.
- Una animación de entrada (aparecer y subir) en cada sección, y tarjetas que
  se elevan todas al pasar el ratón.
- Fondo crema con titulares serif y acento terracota, o fondo casi negro con un
  único acento verde ácido, cuando el producto no lo pide.
- Una flecha "→" pegada a cada enlace o botón; metadatos unidos con " · ".
- Colores en hexadecimal y tamaños en píxeles sueltos por los componentes, en
  vez de tokens.

## Textos

- Frases de folleto: "Desbloquea tu potencial", "Lleva tu negocio al siguiente
  nivel", "Potenciado por IA", "Sin complicaciones", "Todo en un solo lugar".
- Lorem ipsum, "Item 1", "Usuario de prueba", "John Doe".
- Métricas y testimonios inventados ("+10K usuarios", "99,9 % de uptime").
- Botones "Enviar", "Aceptar", "Haz clic aquí" que no dicen qué pasará.
- Errores "Algo salió mal" o "¡Ups!" sin decir qué pasó ni cómo seguir.
- Estados vacíos "No hay datos" que no invitan a ninguna acción.
- Nombres técnicos en la interfaz ("webhook", "payload", "ID") donde el usuario
  piensa en otra cosa.

## Experiencia de uso

- Pantallas sin estado de carga, vacío o error; spinners que hacen saltar el layout.
- Formularios con el placeholder como única etiqueta, o que solo validan al enviar.
- Un modal para todo; confirmaciones para acciones que se podrían deshacer.
- Una navegación de plantilla (Inicio, Dashboard, Ajustes) que no sale de las
  tareas clave de `docs/product.md` §4.
- Un "dashboard" con gráficos porque sí, sin una pregunta que respondan.

## Producto y backend

- Features CRUD genéricas ("gestionar elementos") sin el vocabulario ni las
  reglas del dominio.
- Entidades `Item`, `Data`, `Record`, `Manager`, `Helper`; endpoints `/api/data`.
- Respuestas de error distintas en cada endpoint, o un 500 con "Error" sin
  código ni causa.
- Roles, multiempresa, flags o ajustes "por si acaso" que nadie pidió.
- Datos de ejemplo irreales en seeds y tests ("test", "foo", "asdf"): esconden
  problemas con nombres largos, acentos o volúmenes reales.
