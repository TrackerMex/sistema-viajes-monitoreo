// Adaptado a tracker (sistema-de-diseno, R13–R18): solo Field, FieldLabel,
// FieldDescription y FieldError (los demás no los usa tracker todavía); el
// Field no pinta de rojo todo el campo, solo el error; ayuda en texto-tenue y
// error en retraso con texto cuerpo-chico; FieldError sin role="alert" (el
// error se lee con aria-describedby del control); sin opacidades ni modo
// oscuro.
import { useMemo } from "react";
import { cva, type VariantProps } from "class-variance-authority";
import { cn } from "@/lib/utils";

import { Label } from "@/lib/ui/shadcn/label";

const fieldVariants = cva("group/field flex w-full min-w-0 gap-2", {
  variants: {
    orientation: {
      vertical: "flex-col *:w-full [&>.sr-only]:w-auto",
      horizontal: "flex-row items-center",
    },
  },
  defaultVariants: {
    orientation: "vertical",
  },
});

function Field({
  className,
  orientation = "vertical",
  ...props
}: React.ComponentProps<"div"> & VariantProps<typeof fieldVariants>) {
  return (
    <div
      role="group"
      data-slot="field"
      data-orientation={orientation}
      className={cn(fieldVariants({ orientation }), className)}
      {...props}
    />
  );
}

function FieldLabel({ className, ...props }: React.ComponentProps<typeof Label>) {
  return (
    <Label
      data-slot="field-label"
      className={cn(
        "group/field-label peer/field-label group-data-[disabled=true]/field:text-texto-tenue",
        className,
      )}
      {...props}
    />
  );
}

function FieldDescription({ className, ...props }: React.ComponentProps<"p">) {
  return (
    <p
      data-slot="field-description"
      className={cn(
        "text-left text-cuerpo-chico font-normal text-texto-tenue wrap-break-word",
        "[&>a]:underline [&>a]:underline-offset-4 [&>a:hover]:text-acento-hover",
        className,
      )}
      {...props}
    />
  );
}

function FieldError({
  className,
  children,
  errors,
  ...props
}: React.ComponentProps<"div"> & {
  errors?: Array<{ message?: string } | undefined>;
}) {
  const content = useMemo(() => {
    if (children) {
      return children;
    }

    if (!errors?.length) {
      return null;
    }

    const uniqueErrors = [...new Map(errors.map((error) => [error?.message, error])).values()];

    if (uniqueErrors?.length == 1) {
      return uniqueErrors[0]?.message;
    }

    return (
      <ul className="ml-4 flex list-disc flex-col gap-1">
        {uniqueErrors.map((error, index) => error?.message && <li key={index}>{error.message}</li>)}
      </ul>
    );
  }, [children, errors]);

  if (!content) {
    return null;
  }

  return (
    <div
      data-slot="field-error"
      className={cn(
        "flex items-center gap-1 text-cuerpo-chico font-normal text-retraso wrap-break-word",
        className,
      )}
      {...props}
    >
      {content}
    </div>
  );
}

export { Field, FieldLabel, FieldDescription, FieldError };
