// Adaptado a tracker (sistema-de-diseno, R23): fondos de los tres tonos
// (error en retraso-bg, informativo en tarjeta, éxito en ok-bg) con el texto
// en texto; radio chip; en fila con flex (sin la rejilla de columnas
// arbitrarias); sin role="alert" fijo: lo pone Aviso según el tono; sin
// AlertAction (las acciones van en el flujo, a la derecha o debajo).
import * as React from "react";
import { cva, type VariantProps } from "class-variance-authority";
import { cn } from "@/lib/utils";

const alertVariants = cva(
  "group/alert flex w-full min-w-0 items-start gap-3 rounded-chip px-4 py-3 text-left text-cuerpo text-texto [&>svg]:size-4 [&>svg]:shrink-0",
  {
    variants: {
      variant: {
        error: "bg-retraso-bg",
        info: "bg-tarjeta",
        exito: "bg-ok-bg",
      },
    },
    defaultVariants: {
      variant: "info",
    },
  },
);

function Alert({
  className,
  variant,
  ...props
}: React.ComponentProps<"div"> & VariantProps<typeof alertVariants>) {
  return <div data-slot="alert" className={cn(alertVariants({ variant }), className)} {...props} />;
}

function AlertTitle({ className, ...props }: React.ComponentProps<"div">) {
  return (
    <div
      data-slot="alert-title"
      className={cn(
        "font-semibold wrap-break-word [&_a]:underline [&_a]:underline-offset-4",
        className,
      )}
      {...props}
    />
  );
}

function AlertDescription({ className, ...props }: React.ComponentProps<"div">) {
  return (
    <div
      data-slot="alert-description"
      className={cn(
        "wrap-break-word text-texto [&_a]:underline [&_a]:underline-offset-4 [&_p:not(:last-child)]:mb-4",
        className,
      )}
      {...props}
    />
  );
}

export { Alert, AlertTitle, AlertDescription, alertVariants };
