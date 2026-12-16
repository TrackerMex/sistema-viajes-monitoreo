// Los nombres de los tokens de styles/tokens.css que conoce cn() (lib/utils.ts).
// Escritos a mano: la app no lee tokens.css en tiempo de ejecución. La prueba
// de R38 (lib/utils.test.ts) los compara con el archivo, así que no se quedan
// viejos: un token nuevo se agrega en visual-direction, en tokens.css y aquí.

/** Roles de `--text-*` (tamaño de texto). */
export const TAMANOS_DE_TEXTO = [
  "titulo-pagina",
  "kpi",
  "hora",
  "titulo-tarjeta",
  "seccion",
  "cuerpo",
  "cuerpo-chico",
  "etiqueta",
] as const;

/** `--color-*`: los tokens de tracker y los alias de shadcn/ui. */
export const COLORES = [
  "fondo",
  "tarjeta",
  "tarjeta-acento",
  "control",
  "borde",
  "borde-control",
  "separador",
  "texto",
  "texto-2",
  "texto-tenue",
  "acento",
  "acento-hover",
  "acento-suave",
  "acento-borde",
  "negro",
  "blanco",
  "riesgo-bg",
  "riesgo",
  "retraso-bg",
  "retraso",
  "ok-bg",
  "ok",
  "delta-positiva-bg",
  "delta-positiva",
  "neutro-bg",
  "neutro",
  "velo",
  "background",
  "foreground",
  "card",
  "card-foreground",
  "popover",
  "popover-foreground",
  "primary",
  "primary-foreground",
  "secondary",
  "secondary-foreground",
  "muted",
  "muted-foreground",
  "accent",
  "accent-foreground",
  "destructive",
  "border",
  "input",
  "ring",
] as const;

/** `--radius-*`. */
export const RADIOS = ["tarjeta", "modal", "chip", "campo", "icono", "pildora"] as const;

/** `--shadow-*`. */
export const SOMBRAS = ["flotante", "modal", "toast"] as const;
