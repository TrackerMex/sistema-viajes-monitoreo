// Adaptado a tracker (sistema-de-diseno, R13–R18): 44 px mínimo, radio
// campo, borde borde-control, fondo fondo, texto cuerpo; foco con
// focus-visible:foco; error con borde retraso; deshabilitado con control y
// texto-tenue, sin opacidad; sin anillos ni modo oscuro.
import * as React from "react";

import { cn } from "@/lib/utils";

function Textarea({ className, ...props }: React.ComponentProps<"textarea">) {
  return (
    <textarea
      data-slot="textarea"
      className={cn(
        "min-h-11 w-full min-w-0 rounded-campo border border-borde-control bg-fondo px-3 py-2 text-cuerpo text-texto transition-colors outline-none placeholder:text-texto-tenue focus-visible:foco disabled:pointer-events-none disabled:cursor-not-allowed disabled:bg-control disabled:text-texto-tenue aria-invalid:border-retraso motion-reduce:transition-none",
        className,
      )}
      {...props}
    />
  );
}

export { Textarea };
