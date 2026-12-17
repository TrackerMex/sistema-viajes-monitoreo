// La única ruta pública de la web (19, R18): `/s/<token>`, un solo segmento
// tras `/s/`, con la diagonal final opcional que agregan algunos mensajeros
// (detalles-4/3). La comparten la guarda raíz (`__root.tsx`), que la exime
// de la sesión, y el arranque (`Aplicacion`), que no pide ni monta Clerk en
// ella. Sin comodines: `/s/`, `/s/a/b` o `/s` no son la ruta pública.
export const RUTA_DEL_ENLACE_PUBLICO = /^\/s\/[^/]+\/?$/;

export function esRutaDelEnlacePublico(ruta: string): boolean {
  return RUTA_DEL_ENLACE_PUBLICO.test(ruta);
}
