// Adaptado a tracker (sistema-de-diseno, R13, R25): cuerpo-chico en 500 y
// texto que se parte (sin leading-none); deshabilitado en texto-tenue, sin
// opacidad.
import * as React from "react";
import { cn } from "@/lib/utils";

function Label({ className, htmlFor, ...props }: React.ComponentProps<"label">) {
  return (
    <label
      htmlFor={htmlFor}
      data-slot="label"
      className={cn(
        "flex flex-wrap items-baseline gap-x-1 text-cuerpo-chico font-medium text-texto wrap-break-word select-none group-data-[disabled=true]:pointer-events-none peer-disabled:cursor-not-allowed",
        className,
      )}
      {...props}
    />
  );
}

export { Label };
