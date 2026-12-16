// ChipEstado de tracker (sistema-de-diseno, R19, R20) sobre el badge de
// shadcn: texto e ícono de Lucide, nunca solo color. Qué ícono va con qué
// estado lo dice la tabla de visual-direction §6.
import type { LucideIcon } from "lucide-react";

import { Badge, badgeVariants } from "./shadcn/badge";

export type TonoChip = "ok" | "riesgo" | "retraso" | "neutro" | "programado";

/** Las clases de cada tono; de aquí sale la prueba de contraste (R26). */
export const TONOS_CHIP: Record<TonoChip, string> = {
  ok: badgeVariants({ variant: "ok" }),
  riesgo: badgeVariants({ variant: "riesgo" }),
  retraso: badgeVariants({ variant: "retraso" }),
  neutro: badgeVariants({ variant: "neutro" }),
  programado: badgeVariants({ variant: "programado" }),
};

export interface PropsDeChipEstado {
  tono: TonoChip;
  /** Obligatorio: un ícono distinto por estado (visual-direction §8). */
  icono: LucideIcon;
  children: string;
  className?: string;
}

export function ChipEstado({ tono, icono: Icono, children, className }: PropsDeChipEstado) {
  if (!children.trim()) return null;
  return (
    <Badge variant={tono} className={className}>
      <Icono aria-hidden="true" className="size-3.5" />
      {children}
    </Badge>
  );
}
