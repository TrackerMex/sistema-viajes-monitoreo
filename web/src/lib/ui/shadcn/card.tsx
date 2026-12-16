// Adaptado a tracker (sistema-de-diseno, R21): solo Card (CardHeader,
// CardTitle y los demás no los usa tracker todavía), con los tonos normal
// (tarjeta), acento (tarjeta-acento) y hoja (fondo con borde borde); radio
// tarjeta, relleno de 16 px y de 24 px desde lg, sin sombra ni anillo; se
// dibuja como section, article o div con render (useRender de Base UI).
import { mergeProps } from "@base-ui/react/merge-props";
import { useRender } from "@base-ui/react/use-render";
import { cva, type VariantProps } from "class-variance-authority";
import { cn } from "@/lib/utils";

const cardVariants = cva(
  "group/card flex min-w-0 flex-col gap-4 rounded-tarjeta p-4 text-cuerpo text-texto lg:p-6",
  {
    variants: {
      variant: {
        normal: "bg-tarjeta",
        acento: "bg-tarjeta-acento",
        hoja: "border border-borde bg-fondo",
      },
    },
    defaultVariants: {
      variant: "normal",
    },
  },
);

function Card({
  className,
  variant = "normal",
  render,
  ...props
}: useRender.ComponentProps<"div"> & VariantProps<typeof cardVariants>) {
  return useRender({
    defaultTagName: "div",
    props: mergeProps<"div">(
      {
        className: cn(cardVariants({ variant }), className),
      },
      props,
    ),
    render,
    state: {
      slot: "card",
      variant,
    },
  });
}

export { Card, cardVariants };
