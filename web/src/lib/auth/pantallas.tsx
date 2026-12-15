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
