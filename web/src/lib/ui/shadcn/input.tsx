// Adaptado a tracker (sistema-de-diseno, R13–R18): 44 px, radio campo, borde
// borde-control, fondo fondo, texto cuerpo; foco con focus-visible:foco; error
// con borde retraso; deshabilitado con control y texto-tenue, sin opacidad;
// sin anillos, sin modo oscuro ni el estilo de file:.
import * as React from "react";
import { Input as InputPrimitive } from "@base-ui/react/input";
import { cn } from "@/lib/utils";

function Input({ className, type, ...props }: React.ComponentProps<"input">) {
  return (
    <InputPrimitive
      type={type}
      data-slot="input"
      className={cn(
        "min-h-11 w-full min-w-0 rounded-campo border border-borde-control bg-fondo px-3 py-2 text-cuerpo text-texto transition-colors outline-none placeholder:text-texto-tenue focus-visible:foco disabled:pointer-events-none disabled:cursor-not-allowed disabled:bg-control disabled:text-texto-tenue aria-invalid:border-retraso motion-reduce:transition-none",
        className,
      )}
      {...props}
    />
  );
}

export { Input };
