// cn() de shadcn/ui (alias `utils` de web/components.json): une clases con clsx
// y resuelve choques con tailwind-merge. Sin configurar, tailwind-merge no
// conoce los nombres de tracker y toma `text-cuerpo` (tamaño) y
// `text-texto-tenue` (color) como dos colores. Por eso se le dan los tamaños,
// colores, radios y sombras de styles/tokens.css (sistema-de-diseno, R38).
import { clsx, type ClassValue } from "clsx";
import { extendTailwindMerge } from "tailwind-merge";

import { COLORES, RADIOS, SOMBRAS, TAMANOS_DE_TEXTO } from "./ui/nombres-de-tokens";

const unir = extendTailwindMerge({
  override: {
    theme: {
      color: [...COLORES, "transparent"],
      text: [...TAMANOS_DE_TEXTO],
      radius: [...RADIOS],
      shadow: [...SOMBRAS],
    },
  },
});

export function cn(...entradas: ClassValue[]): string {
  return unir(clsx(entradas));
}
