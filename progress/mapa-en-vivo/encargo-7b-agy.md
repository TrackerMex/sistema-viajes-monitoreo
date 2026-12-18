# Encargo: la comprobación de la CSP con el mapa real (20, tracker-agy)

`informe-7-agy.md` dice que `csp-real-1440.png` tiene «el mapa dibujado», pero en la captura el fondo es gris liso: no hay calles ni ciudades. Compárala con `seguimiento-real-1440.png`. Con esa evidencia no se puede afirmar que la política deje pasar los mosaicos.

1. Averigua la causa real: captura tomada antes de que llegaran los mosaicos, una petición bloqueada que no salió en tu lista de errores, el estilo convertido a un solo gris (`web/src/lib/ui/grisesDelEstiloMapa.ts`) o que la prueba interceptaba OpenFreeMap. Dilo con evidencia: lista de peticiones a `tiles.openfreemap.org` con su estado y los eventos `securitypolicyviolation`, también dentro del worker.
2. Repite con el build servido por la API, esperando al evento `idle` del mapa. Cuenta las peticiones de estilo, mosaicos, letras e imágenes: todas 200. Guarda otra vez `csp-real-1440.png`, con calles y nombres.
3. Comprobación al revés: quita OpenFreeMap de `connect-src` y confirma que entonces el mapa falla y se ve el aviso con la lista, no una caja vacía. Devuélvelo.
4. Si la causa está en la web, no la toques: tracker-oc trabaja ahí. Escríbela en el informe, con archivo y línea.
5. Si la causa es la CSP, corrígela con su prueba en rojo primero.

Usa un build propio, fuera de `web/dist`, si tracker-oc está corriendo. Sin commit. Informe: sección «7b» en `informe-7-agy.md` y `listo-7b.md`.
