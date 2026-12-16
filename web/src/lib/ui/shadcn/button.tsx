// Adaptado a tracker (sistema-de-diseno, R7–R11): variantes con los nombres y
// colores de visual-direction §5 (default → principal, outline → borde,
// ghost → texto, link → enlace, destructive → destructivo, más negro; sin
// secondary); solo los tamaños default (min-h-11) e icon (size-11); píldora,
// cuerpo-chico en semibold, el texto se parte; foco con focus-visible:foco;
// deshabilitado con control y texto-tenue, sin opacidad; sin modo oscuro, sin
// opacidades sobre colores ni translate al pulsar.
import { Button as ButtonPrimitive } from "@base-ui/react/button";
import { cva, type VariantProps } from "class-variance-authority";
import { cn } from "@/lib/utils";

const buttonVariants = cva(
  "group/button relative inline-flex shrink-0 items-center justify-center gap-2 rounded-pildora border bg-clip-padding text-center text-cuerpo-chico font-semibold wrap-break-word touch-manipulation transition-colors outline-none select-none motion-reduce:transition-none focus-visible:foco disabled:pointer-events-none disabled:border-transparent disabled:bg-control disabled:text-texto-tenue [&_svg]:pointer-events-none [&_svg]:shrink-0 [&_svg:not([class*='size-'])]:size-5",
  {
    variants: {
      variant: {
        principal: "border-transparent bg-acento text-blanco hover:bg-acento-hover",
        negro: "border-transparent bg-negro text-blanco hover:bg-texto-2",
        borde: "border-borde-control bg-fondo text-texto hover:bg-control",
        texto: "border-transparent text-texto-2 hover:bg-control",
        enlace: "border-transparent text-acento-hover underline-offset-4 hover:underline",
        destructivo: "border-retraso bg-fondo text-retraso hover:bg-retraso-bg",
      },
      size: {
        default: "min-h-11 max-w-full px-5 py-2",
        icon: "size-11",
      },
    },
    defaultVariants: {
      variant: "principal",
      size: "default",
    },
  },
);

function Button({
  className,
  variant = "principal",
  size = "default",
  ...props
}: ButtonPrimitive.Props & VariantProps<typeof buttonVariants>) {
  return (
    <ButtonPrimitive
      data-slot="button"
      className={cn(buttonVariants({ variant, size, className }))}
      {...props}
    />
  );
}

export { Button, buttonVariants };
