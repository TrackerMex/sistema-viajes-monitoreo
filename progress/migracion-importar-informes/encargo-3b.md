# Encargo: ajustes de la web de la 16 (parte 3)

Mismas reglas y archivos que `encargo-3.md`. La entrega funciona; falta que sea cómoda de usar y que siga el diseño.

1. **Correspondencias como tabla** (design §9, «Tabla de correspondencias»). Hoy son 20 campos a todo el ancho, uno debajo de otro. Usa `TablaDeInforme` o las primitivas de `shadcn/table`: dato de Tracker, columna del archivo (el selector) y un ejemplo del primer renglón con valor, si la API lo da. Primero los obligatorios; los opcionales aparte y plegados, con su cuenta («11 opcionales, 2 asignados»). Un obligatorio sin asignar se señala en su fila. A 390 px cada fila se apila sin desplazar hacia los lados.
2. **Cliente, archivo y hoja** en una fila desde 1024 px. Lo mismo con «Plantilla» y «Nombre de la plantilla» más «Guardar plantilla».
3. **Filtro de fecha (R10).** Revisa que cumpla «Solo esta fecha», con hoy de Ciudad de México al inicio, y la opción de importar todas. La captura muestra «Desde» y «Hasta» vacíos, que no es lo que pide la spec.
4. **Archivo.** El nombre sale dos veces (en el control y debajo). Déjalo una vez.
5. **Vista previa.** Los totales como indicadores con número y texto, no en una frase corrida. Si todo está bien se dice; si hay errores, «Confirmar importación» explica por qué no se puede.
6. **Capturas nuevas** a 1440 y 390 de Importar (con correspondencias y con una vista previa con errores), KPIs, Informes y Mis informes. Mira cada una y corrige lo que no respete `docs/visual-direction.md`.
7. Cuando exista `contrato-listo.md`, cambia los tipos locales por los generados y quita el cast de las cuatro rutas.

TanStack Form no hace falta aquí: el flujo por pasos con estado propio y Zod queda aceptado.

Corre `typecheck`, `lint`, las unitarias de lo tuyo, `src/salida-del-build.test.ts` y tu e2e. Informe: `informe-3b.md`.
