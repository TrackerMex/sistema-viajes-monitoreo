// Lo que las rutas saben de la sesión (migracion-auth-roles): llega en el
// contexto del router desde `Aplicacion`.

export interface EstadoDeAuth {
  /** Hay sesión de Clerk. No dice nada del rol: ese sale de la API. */
  readonly conSesion: boolean;
}

/** El contexto antes de montar `Aplicacion`: sin sesión. */
export const SIN_SESION: EstadoDeAuth = { conSesion: false };
