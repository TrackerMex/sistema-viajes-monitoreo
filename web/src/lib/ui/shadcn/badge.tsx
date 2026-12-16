// Adaptado a tracker (sistema-de-diseno, R19, R39): variantes con los tonos de
// estado de visual-direction §6 (ok, riesgo, retraso, neutro y programado) y
// el contador del marco; píldora, etiqueta en semibold sin mayúsculas ni
// tracking, ícono de 14 px; el texto se parte (sin h-5, overflow-hidden ni
// whitespace-nowrap); foco con focus-visible:foco si se dibuja como enlace;
// sin opacidades, anillos ni modo oscuro.
import { mergeProps } from "@base-ui/react/merge-props";
import { useRender } from "@base-ui/react/use-render";
import { cva, type VariantProps } from "class-variance-authority";
import { cn } from "@/lib/utils";

const badgeVariants = cva(
  "group/badge inline-flex w-fit min-w-0 max-w-full shrink-0 items-center justify-center gap-1 rounded-pildora border border-transparent px-2 py-1 text-etiqueta font-semibold normal-case tracking-normal wrap-break-word focus-visible:foco [&>svg]:pointer-events-none [&>svg]:size-3.5 [&>svg]:shrink-0",
  {
    variants: {
      variant: {
        ok: "bg-ok-bg text-ok",
        riesgo: "bg-riesgo-bg text-riesgo",
        retraso: "bg-retraso-bg text-retraso",
        neutro: "bg-neutro-bg text-neutro",
        programado: "bg-acento-suave text-acento",
        contador: "bg-retraso text-blanco",
      },
    },
    defaultVariants: {
      variant: "neutro",
    },
  },
);

function Badge({
  className,
  variant = "neutro",
  render,
  ...props
}: useRender.ComponentProps<"span"> & VariantProps<typeof badgeVariants>) {
  return useRender({
    defaultTagName: "span",
    props: mergeProps<"span">(
      {
        className: cn(badgeVariants({ variant }), className),
      },
      props,
    ),
    render,
    state: {
      slot: "badge",
      variant,
    },
  });
}

export { Badge, badgeVariants };
