// Adaptado a tracker (sistema-de-diseno, R10, R28): oculto al lector de
// pantalla (el botón ya dice aria-busy), sin role="status" ni aria-label;
// LoaderCircle (Loader2 es su alias); se detiene con prefers-reduced-motion.
import { cn } from "@/lib/utils";
import { LoaderCircle } from "lucide-react";

function Spinner({ className, ...props }: React.ComponentProps<"svg">) {
  return (
    <LoaderCircle
      data-slot="spinner"
      aria-hidden="true"
      className={cn("size-4 animate-spin motion-reduce:animate-none", className)}
      {...props}
    />
  );
}

export { Spinner };
