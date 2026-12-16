// EnlaceBoton de tracker (sistema-de-diseno, R12): un enlace de TanStack
// Router con el aspecto de Boton, para lo que navega («Ir a Inicio», «Ver
// viaje»). Es un <a href>, no un button con render.
import { createLink } from "@tanstack/react-router";
import type { LucideIcon } from "lucide-react";
import type { ComponentProps, ReactNode } from "react";

import { cn } from "../utils";
import type { VarianteBoton } from "./Boton";
import { buttonVariants } from "./shadcn/button";

type Nativas = Omit<ComponentProps<"a">, "children" | "aria-label" | "className">;

interface Comunes extends Nativas {
  variante?: VarianteBoton;
  className?: string;
}

interface ConTexto extends Comunes {
  children: ReactNode;
  icono?: LucideIcon;
  etiqueta?: undefined;
}

interface SoloIcono extends Comunes {
  icono: LucideIcon;
  /** El nombre accesible del enlace. */
  etiqueta: string;
  children?: undefined;
}

function Ancla({
  variante = "principal",
  icono: Icono,
  etiqueta,
  children,
  className,
  ...resto
}: ConTexto | SoloIcono) {
  const soloIcono = children === undefined;
  return (
    <a
      {...resto}
      aria-label={etiqueta}
      className={cn(
        buttonVariants({ variant: variante, size: soloIcono ? "icon" : "default" }),
        className,
      )}
    >
      {Icono && (
        <Icono
          aria-hidden="true"
          data-icon={soloIcono ? undefined : "inline-start"}
          className="size-5"
        />
      )}
      {soloIcono ? null : <span className="min-w-0">{children}</span>}
    </a>
  );
}

export const EnlaceBoton = createLink(Ancla);
