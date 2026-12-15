// El `redirect` de /entrar (migracion-auth-roles, R26): solo rutas de esta
// web, para que un enlace de otro sitio no mande al usuario fuera al entrar.

const BASE = "https://tracker.invalid";

export function esRutaPropia(ruta: string): boolean {
  if (!ruta.startsWith("/")) return false;
  try {
    return new URL(ruta, BASE).origin === BASE;
  } catch {
    return false;
  }
}
