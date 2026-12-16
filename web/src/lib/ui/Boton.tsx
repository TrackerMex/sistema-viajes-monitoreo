// Boton de tracker (sistema-de-diseno, R7–R11) sobre el button de shadcn.
// Lleva texto (con un ícono opcional) o solo un ícono, y entonces `etiqueta`
// es obligatoria: es su nombre accesible.
import type { LucideIcon } from "lucide-react";
import type { ComponentProps, ReactNode } from "react";

import { cn } from "../utils";
import { Button, buttonVariants } from "./shadcn/button";
import { Spinner } from "./shadcn/spinner";

export type VarianteBoton = "principal" | "negro" | "borde" | "texto" | "enlace" | "destructivo";

/** Las clases de cada variante; de aquí sale la prueba de contraste (R26). */
export const VARIANTES_BOTON: Record<VarianteBoton, string> = {
  principal: buttonVariants({ variant: "principal" }),
  negro: buttonVariants({ variant: "negro" }),
  borde: buttonVariants({ variant: "borde" }),
  texto: buttonVariants({ variant: "texto" }),
  enlace: buttonVariants({ variant: "enlace" }),
  destructivo: buttonVariants({ variant: "destructivo" }),
};

type Nativas = Omit<
  ComponentProps<"button">,
  "children" | "aria-label" | "aria-busy" | "aria-disabled" | "className"
>;

interface Comunes extends Nativas {
  variante?: VarianteBoton;
  /** Espera una respuesta: conserva el foco y no repite la acción (R10). */
  cargando?: boolean;
  className?: string;
}

interface ConTexto extends Comunes {
  children: ReactNode;
  icono?: LucideIcon;
  etiqueta?: undefined;
}

interface SoloIcono extends Comunes {
  icono: LucideIcon;
  /** El nombre accesible del botón (R11). */
  etiqueta: string;
  children?: undefined;
}

export type PropsDeBoton = ConTexto | SoloIcono;

export function Boton({
  variante = "principal",
  cargando = false,
  disabled = false,
  icono: Icono,
  etiqueta,
  children,
  type = "button",
  className,
  ...resto
}: PropsDeBoton) {
  const soloIcono = children === undefined;
  // Junto al texto, el ícono y el indicador llevan data-icon (convención de shadcn).
  const dataIcon = soloIcono ? undefined : "inline-start";
  // Sin ícono, el indicador entra antes del texto y el relleno le cede su
  // ancho: 2 × px-1 + size-5 + gap-3 = 2 × px-5, así el botón no cambia de ancho.
  const cedeRelleno = cargando && !soloIcono && !Icono;
  return (
    <Button
      {...resto}
      type={type}
      variant={variante}
      size={soloIcono ? "icon" : "default"}
      // Cargando: Base UI deja el botón enfocable con aria-disabled y no
      // llama a la acción con clic, Enter ni Espacio.
      disabled={disabled || cargando}
      focusableWhenDisabled={cargando && !disabled}
      aria-busy={cargando || undefined}
      aria-label={etiqueta}
      className={cn(cedeRelleno && "gap-3 px-1", className)}
    >
      {cargando ? (
        <Spinner data-icon={dataIcon} className="size-5 shrink-0" />
      ) : (
        Icono && <Icono aria-hidden="true" data-icon={dataIcon} className="size-5" />
      )}
      {soloIcono ? null : <span className="min-w-0">{children}</span>}
    </Button>
  );
}
