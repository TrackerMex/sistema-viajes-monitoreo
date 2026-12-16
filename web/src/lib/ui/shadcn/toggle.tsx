// Adaptado a tracker (pantalla-despacho, Filtros): variantes con los tokens
// de visual-direction §5; solo el tamaño default (min-h-11/min-w-11, 44 px);
// píldora, cuerpo-chico en semibold, el texto se parte; foco con
// focus-visible:foco; presionado en negro; deshabilitado con control y
// texto-tenue, sin opacidad ni modo oscuro.
import { Toggle as TogglePrimitive } from "@base-ui/react/toggle";
import { cva, type VariantProps } from "class-variance-authority";

import { cn } from "@/lib/utils";

const toggleVariants = cva(
  "group/toggle inline-flex items-center justify-center gap-1 rounded-pildora border border-borde-control bg-fondo text-cuerpo-chico font-semibold text-texto wrap-break-word touch-manipulation transition-colors outline-none select-none hover:bg-control focus-visible:foco disabled:pointer-events-none disabled:border-transparent disabled:bg-control disabled:text-texto-tenue motion-reduce:transition-none aria-pressed:border-transparent aria-pressed:bg-negro aria-pressed:text-blanco aria-pressed:hover:bg-texto-2 aria-pressed:hover:text-blanco [&_svg]:pointer-events-none [&_svg]:shrink-0 [&_svg:not([class*='size-'])]:size-5",
  {
    variants: {
      variant: {
        default: "",
        outline: "",
      },
      size: {
        default: "min-h-11 min-w-11 px-2 py-2",
      },
    },
    defaultVariants: {
      variant: "default",
      size: "default",
    },
  },
);

function Toggle({
  className,
  variant = "default",
  size = "default",
  ...props
}: TogglePrimitive.Props & VariantProps<typeof toggleVariants>) {
  return (
    <TogglePrimitive
      data-slot="toggle"
      className={cn(toggleVariants({ variant, size, className }))}
      {...props}
    />
  );
}

export { Toggle, toggleVariants };
