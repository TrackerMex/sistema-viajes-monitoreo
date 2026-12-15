/// <reference types="vite/client" />

// Lo único del entorno que llega al navegador (migracion-auth-roles, R35):
// vite.config.ts fija envPrefix a este nombre.
interface ImportMetaEnv {
  /** Clave publicable de Clerk (pk_test_… o pk_live_…). No es secreta. */
  readonly VITE_CLERK_PUBLISHABLE_KEY?: string;
}
