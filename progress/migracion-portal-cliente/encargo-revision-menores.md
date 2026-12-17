# Encargo: correcciones menores de la web de la 15

Reglas: `encargo-comun.md` de esta carpeta. Fuente: hallazgos 14 y 17 de `progress/review_migracion-portal-cliente.md`.
Otra persona trabaja a la vez en `FormularioViaje.tsx`, `planificar.tsx`, `DatosGenerales.tsx` y `ResumenViaje.tsx`: **no los toques**.

1. **R63, C11.** `BuscadorRutaFrecuente.tsx`: la lista de rutas no pasa axe (`<ul>` con `<p>` dentro) y los resultados no se anuncian. Corrígelo y agrega una prueba de axe con la lista **abierta**, con resultados y sin resultados.
2. Mis viajes (`mis-viajes.tsx`) no ofrece «Agregar tramo» ni «Corregir programación» en viajes donde la API los rechaza por su estado. Lee la regla en `api/src/casos/viajes/` y no la inventes; prueba por cada estado.
3. Diálogos de Unidades y Contactos: «Recargar datos» tras un 409 conserva lo que la persona escribió y refresca solo lo que no tocó. Prueba.
4. El envío de Planificar (`web/src/lib/api/`, no el formulario) tiene el mismo tope de 20 s que los catálogos, y al vencerse se trata como error de red con la misma `Idempotency-Key`. Prueba con reloj simulado.

Prueba roja primero, con su R-id. Corre `typecheck`, `lint`, las unitarias de lo que toques y los e2e tocados con `E2E_PUERTO=4183`. Informe: `informe-revision-menores.md` en esta carpeta.
