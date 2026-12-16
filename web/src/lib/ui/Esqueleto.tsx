import { Skeleton } from "./shadcn/skeleton";

export function Esqueleto({ etiqueta, className }: { etiqueta: string; className: string }) {
  return (
    <Skeleton className={className}>
      <output className="sr-only">{etiqueta}</output>
    </Skeleton>
  );
}
