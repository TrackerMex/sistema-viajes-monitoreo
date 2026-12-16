// Adaptado a tracker (sistema-de-diseno, R39): color borde; el tamaño sale de
// la orientación con cn (sin las variantes data-horizontal y data-vertical de
// shadcn/tailwind.css, que no se importa), para que quien lo usa pueda
// cambiarlo por tamaño de pantalla.
import { Separator as SeparatorPrimitive } from "@base-ui/react/separator";
import { cn } from "@/lib/utils";

function Separator({ className, orientation = "horizontal", ...props }: SeparatorPrimitive.Props) {
  return (
    <SeparatorPrimitive
      data-slot="separator"
      orientation={orientation}
      className={cn(
        "shrink-0 bg-borde",
        orientation === "horizontal" ? "h-px w-full" : "w-px self-stretch",
        className,
      )}
      {...props}
    />
  );
}

export { Separator };
