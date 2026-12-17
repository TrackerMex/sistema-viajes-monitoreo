// Lo que las rutas saben de la sesión (migracion-auth-roles): llega en el
// contexto del router desde `Aplicacion`.
import { createContext } from "react";
import { crearClienteApi, type ClienteApi } from "./api";

// Identidad que Clerk tiene activa mientras el router vuelve a evaluar las guardas.
export const SesionActiva = createContext<string | null>(null);

export interface EstadoDeAuth {
  readonly idSesion: string | null;
  /** Hay sesión de Clerk. No dice nada del rol: ese sale de la API. */
  readonly conSesion: boolean;
  /** Cliente de /api/v2 con el token de esta sesión (R27). */
  readonly api: ClienteApi;
  /** El mismo token, para abrir flujos que el cliente tipado no cubre (SSE, R17 de la 18). */
  readonly obtenerToken?: (() => Promise<string | null>) | undefined;
  /** Cierra la sesión de Clerk, vacía la caché y lleva a /entrar. */
  readonly cerrarSesion: () => Promise<void>;
  /** Abre la cuenta de Clerk: contraseña y doble factor (R34). */
  readonly abrirMiCuenta: () => void;
  /** Abre la cuenta de Clerk en su sección de seguridad (doble factor). */
  readonly abrirSeguridad: () => void;
}

/** El contexto antes de montar `Aplicacion`: sin sesión. */
export const SIN_SESION: EstadoDeAuth = {
  idSesion: null,
  conSesion: false,
  api: crearClienteApi({ obtenerToken: async () => null, alPerderLaSesion: () => {} }),
  cerrarSesion: () => Promise.resolve(),
  abrirMiCuenta: () => {},
  abrirSeguridad: () => {},
};
