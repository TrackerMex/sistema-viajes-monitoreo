// Lo que las rutas saben de la sesión (migracion-auth-roles): llega en el
// contexto del router desde `Aplicacion`.
import { ErrorDeApi, type ClienteApi } from "./api";

export interface EstadoDeAuth {
  /** Hay sesión de Clerk. No dice nada del rol: ese sale de la API. */
  readonly conSesion: boolean;
  /** Cliente de /api/v2 con el token de esta sesión (R27). */
  readonly api: ClienteApi;
  /** Cierra la sesión de Clerk, vacía la caché y lleva a /entrar. */
  readonly cerrarSesion: () => Promise<void>;
  /** Abre la cuenta de Clerk: contraseña y doble factor (R34). */
  readonly abrirMiCuenta: () => void;
  /** Abre la cuenta de Clerk en su sección de seguridad (doble factor). */
  readonly abrirSeguridad: () => void;
}

/** El contexto antes de montar `Aplicacion`: sin sesión. */
export const SIN_SESION: EstadoDeAuth = {
  conSesion: false,
  api: () => Promise.reject(new ErrorDeApi(401, "sin_sesion", "Sin sesión.")),
  cerrarSesion: () => Promise.resolve(),
  abrirMiCuenta: () => {},
  abrirSeguridad: () => {},
};
