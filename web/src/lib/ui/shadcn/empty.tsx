import { cn } from "@/lib/utils";

export function Empty({ className, ...props }: React.ComponentProps<"div">) {
  return (
    <div
      data-slot="empty"
      className={cn(
        "flex w-full min-w-0 flex-1 flex-col items-center justify-center gap-4 rounded-tarjeta p-6 text-center text-balance wrap-break-word",
        className,
      )}
      {...props}
    />
  );
}
