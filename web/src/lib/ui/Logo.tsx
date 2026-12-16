// Logo de TrackerMex (sistema-de-diseno, R43). El archivo vive en
// web/public/marca/ y es una copia exacta del del prototipo: sus colores son
// parte de la marca, no tokens.
import { cn } from "../utils";

export interface PropsDeLogo {
  /** Dentro de un enlace que ya se llama «TrackerMex» (el del riel): `alt=""`. */
  decorativo?: boolean;
  className?: string;
}

export function Logo({ decorativo = false, className }: PropsDeLogo) {
  return (
    <img
      src="/marca/tracker.svg"
      alt={decorativo ? "" : "TrackerMex"}
      width={44}
      height={44}
      className={cn("size-11 shrink-0", className)}
    />
  );
}
