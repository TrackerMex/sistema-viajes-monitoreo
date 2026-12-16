// Pantallas de estado de la sesión (migracion-auth-roles, R32). Sin
// componentes del sistema visual: sistema-de-diseno las reviste.

/**
 * Mientras Clerk carga o GET /api/v2/auth/yo no responde (R32): ocupa la
 * pantalla, sin contenido de la ruta, para que nada salte al cargar.
 */
export function CargandoSesion() {
  return (
    <div aria-busy="true" className="min-h-dvh">
      <span className="sr-only">Cargando tu sesión…</span>
    </div>
  );
}

const BOTON = "mt-4 min-h-11 rounded-pildora border px-4";

/** Clerk no cargó: falta la clave publicable, su script falló o tardó (R33). */
export function FallaDeClerk({ alReintentar }: { alReintentar: () => void }) {
  return (
    <main className="mx-auto max-w-prose p-6">
      <p role="alert">
        No se pudo conectar con el servicio de inicio de sesión. Vuelve a intentarlo en unos
        minutos.
      </p>
      <button type="button" className={BOTON} onClick={alReintentar}>
        Reintentar
      </button>
    </main>
  );
}

/** GET /api/v2/auth/yo falló por la red o con 5xx (R33). */
export function FallaDeSesion({ alReintentar }: { alReintentar: () => void }) {
  return (
    <main className="mx-auto max-w-prose p-6">
      <p role="alert">No se pudo cargar tu sesión. Revisa tu conexión y vuelve a intentar.</p>
      <button type="button" className={BOTON} onClick={alReintentar}>
        Reintentar
      </button>
    </main>
  );
}
