// Adaptado a tracker (sistema-de-diseno, R42): solo Avatar y AvatarFallback
// (sin AvatarImage: no hay fotos; sin AvatarBadge ni grupos); círculo
// (rounded-pildora) en control con las iniciales en texto-2 semibold; tamaños
// de 32 (default) y 36 px (lg); sin el borde con mezcla ni modo oscuro.
import { Avatar as AvatarPrimitive } from "@base-ui/react/avatar";
import { cn } from "@/lib/utils";

function Avatar({
  className,
  size = "default",
  ...props
}: AvatarPrimitive.Root.Props & {
  size?: "default" | "lg";
}) {
  return (
    <AvatarPrimitive.Root
      data-slot="avatar"
      data-size={size}
      className={cn(
        "group/avatar relative flex shrink-0 items-center justify-center rounded-pildora bg-control text-etiqueta font-semibold tracking-normal text-texto-2 select-none",
        size === "lg" ? "size-9" : "size-8",
        className,
      )}
      {...props}
    />
  );
}

function AvatarFallback({ className, ...props }: AvatarPrimitive.Fallback.Props) {
  return (
    <AvatarPrimitive.Fallback
      data-slot="avatar-fallback"
      className={cn(
        "flex size-full items-center justify-center rounded-pildora [&>svg]:size-4",
        className,
      )}
      {...props}
    />
  );
}

export { Avatar, AvatarFallback };
