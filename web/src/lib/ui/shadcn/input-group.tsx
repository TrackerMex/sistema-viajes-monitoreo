// Adaptado a tracker (sistema-de-diseno, R13, R15, R17, R18): solo InputGroup,
// InputGroupAddon (inline-start e inline-end) e InputGroupInput, para la
// búsqueda (sin InputGroupButton, InputGroupText ni InputGroupTextarea);
// píldora de 44 px en control con borde borde-control; el foco visible lo pone
// el grupo (focus-visible:foco del control pasa al grupo); error con borde
// retraso y deshabilitado en texto-tenue, sin opacidades, anillos ni modo
// oscuro.
import * as React from "react";
import { cva, type VariantProps } from "class-variance-authority";
import { cn } from "@/lib/utils";

import { Input } from "@/lib/ui/shadcn/input";

function InputGroup({ className, ...props }: React.ComponentProps<"div">) {
  return (
    <div
      data-slot="input-group"
      role="group"
      className={cn(
        "group/input-group relative flex min-h-11 w-full min-w-0 items-center rounded-pildora border border-borde-control bg-control transition-colors motion-reduce:transition-none [&_[data-slot=input-group-control]]:focus-visible:outline-none has-[[data-slot=input-group-control]:focus-visible]:foco has-[[aria-invalid=true]]:border-retraso has-[:disabled]:text-texto-tenue",
        className,
      )}
      {...props}
    />
  );
}

const inputGroupAddonVariants = cva(
  "flex h-auto cursor-text items-center justify-center gap-2 py-2 text-cuerpo-chico font-medium text-texto-tenue select-none [&>svg:not([class*='size-'])]:size-4",
  {
    variants: {
      align: {
        "inline-start": "order-first pl-4",
        "inline-end": "order-last pr-4",
      },
    },
    defaultVariants: {
      align: "inline-start",
    },
  },
);

function InputGroupAddon({
  className,
  align = "inline-start",
  ...props
}: React.ComponentProps<"div"> & VariantProps<typeof inputGroupAddonVariants>) {
  return (
    <div
      role="group"
      data-slot="input-group-addon"
      data-align={align}
      className={cn(inputGroupAddonVariants({ align }), className)}
      onClick={(e) => {
        if ((e.target as HTMLElement).closest("button")) {
          return;
        }
        e.currentTarget.parentElement?.querySelector("input")?.focus();
      }}
      {...props}
    />
  );
}

function InputGroupInput({ className, ...props }: React.ComponentProps<"input">) {
  return (
    <Input
      data-slot="input-group-control"
      className={cn(
        "flex-1 rounded-none border-0 bg-control pr-4 pl-2 disabled:bg-control",
        className,
      )}
      {...props}
    />
  );
}

export { InputGroup, InputGroupAddon, InputGroupInput };
