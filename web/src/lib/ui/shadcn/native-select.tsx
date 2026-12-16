// Adaptado a tracker (sistema-de-diseno, R13–R18): el select con el aspecto de
// Input (44 px, radio campo, borde borde-control, foco con focus-visible:foco,
// error y deshabilitado); solo el tamaño default; sin NativeSelectOption ni
// NativeSelectOptGroup (sus colores eran valores arbitrarios: las opciones
// usan los del navegador); chevron de 20 px en texto-tenue.
import * as React from "react";
import { cn } from "@/lib/utils";
import { ChevronDownIcon } from "lucide-react";

type NativeSelectProps = Omit<React.ComponentProps<"select">, "size">;

function NativeSelect({ className, ...props }: NativeSelectProps) {
  return (
    <div className="group/native-select relative w-full min-w-0" data-slot="native-select-wrapper">
      <select
        data-slot="native-select"
        className={cn(
          "min-h-11 w-full min-w-0 appearance-none rounded-campo border border-borde-control bg-fondo py-2 pr-8 pl-3 text-cuerpo text-texto transition-colors outline-none select-none placeholder:text-texto-tenue focus-visible:foco disabled:pointer-events-none disabled:cursor-not-allowed disabled:bg-control disabled:text-texto-tenue aria-invalid:border-retraso motion-reduce:transition-none",
          className,
        )}
        {...props}
      />
      <ChevronDownIcon
        className="pointer-events-none absolute top-1/2 right-2 size-5 -translate-y-1/2 text-texto-tenue select-none"
        aria-hidden="true"
        data-slot="native-select-icon"
      />
    </div>
  );
}

export { NativeSelect };
