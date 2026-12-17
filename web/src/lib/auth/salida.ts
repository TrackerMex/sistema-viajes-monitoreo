// migracion-portal-cliente, R60: la pantalla que tiene cambios sin enviar deja
// aquí su pregunta y el marco la hace antes de que la persona cierre la sesión.
// Cuando es la aplicación la que retira a la persona (sesión vencida o sin
// acceso) no se pregunta: seguir capturando ya no serviría.
import { createContext, type RefObject } from "react";

/** Resuelve `true` si se puede salir. */
export type PreguntaAlSalir = () => Promise<boolean>;

/** Nulo fuera del marco con sesión. */
export const SalidaDeSesion = createContext<RefObject<PreguntaAlSalir | null> | null>(null);
