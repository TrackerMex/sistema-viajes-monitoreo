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
  const indicador = <Spinner className={soloIcono || Icono ? "size-5" : "absolute size-5"} />;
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
      className={className}
    >
      {cargando
        ? Icono || soloIcono
          ? indicador
          : null
        : Icono && <Icono aria-hidden="true" className="size-5" />}
      {soloIcono ? null : (
        <>
          {cargando && !Icono ? indicador : null}
          <span className={cn("min-w-0", cargando && !Icono && "opacity-0")}>{children}</span>
        </>
      )}
    </Button>
  );
}
