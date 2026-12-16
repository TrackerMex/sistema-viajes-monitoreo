// Avatar de tracker (sistema-de-diseno, R42) sobre el avatar de shadcn: las
// iniciales del nombre, sin foto.
import { UserRound } from "lucide-react";

import { iniciales } from "./iniciales";
import { Avatar as AvatarBase, AvatarFallback } from "./shadcn/avatar";

export interface PropsDeAvatar {
  nombre: string;
  tamano?: 32 | 36;
  /** El nombre ya está escrito al lado (o el botón que lo lleva tiene nombre). */
  decorativo?: boolean;
  className?: string;
}

export function Avatar({ nombre, tamano = 32, decorativo = false, className }: PropsDeAvatar) {
  const letras = iniciales(nombre);
  const nombreAccesible = decorativo || !letras ? {} : { role: "img", "aria-label": nombre.trim() };
  return (
    <AvatarBase
      {...nombreAccesible}
      aria-hidden={decorativo || !letras || undefined}
      size={tamano === 36 ? "lg" : "default"}
      className={className}
    >
      <AvatarFallback>{letras || <UserRound aria-hidden="true" />}</AvatarFallback>
    </AvatarBase>
  );
}
