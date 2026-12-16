// Pantallas de estado de la sesión (migracion-auth-roles, R32 y R33), con los
// componentes del sistema visual (sistema-de-diseno, R33).
import { Aviso } from "../ui/Aviso";
import { Boton } from "../ui/Boton";
import { PantallaDePaso } from "../ui/PantallaDePaso";

/**
 * Mientras Clerk carga o GET /api/v2/auth/yo no responde (R32): ocupa la
 * pantalla sobre `fondo`, sin contenido de la ruta, para que nada salte al
 * cargar. Sin logo, títulos, enlaces ni botones.
 */
export function CargandoSesion() {
  return (
    <div aria-busy="true" className="min-h-dvh bg-fondo">
      <span className="sr-only">Cargando tu sesión…</span>
    </div>
  );
}

function FallaConReintentar({ texto, alReintentar }: { texto: string; alReintentar: () => void }) {
  return (
    <PantallaDePaso>
      <Aviso tono="error" acciones={<Boton onClick={alReintentar}>Reintentar</Boton>}>
        {texto}
      </Aviso>
    </PantallaDePaso>
  );
}

/** Clerk no cargó: falta la clave publicable, su script o su chunk falló o tardó (R33). */
export function FallaDeClerk({ alReintentar }: { alReintentar: () => void }) {
  return (
    <FallaConReintentar
      texto="No se pudo conectar con el servicio de inicio de sesión. Vuelve a intentarlo en unos minutos."
      alReintentar={alReintentar}
    />
  );
}

/** GET /api/v2/auth/yo falló por la red o con 5xx (R33). */
export function FallaDeSesion({ alReintentar }: { alReintentar: () => void }) {
  return (
    <FallaConReintentar
      texto="No se pudo cargar tu sesión. Revisa tu conexión y vuelve a intentar."
      alReintentar={alReintentar}
    />
  );
}
