// Tarjeta de tracker (sistema-de-diseno, R21) sobre el card de shadcn.
import type { ComponentProps } from "react";

import { Card, cardVariants } from "./shadcn/card";

export type TonoTarjeta = "normal" | "acento" | "hoja";

/** Las clases de cada tono; de aquí sale la prueba de contraste (R26). */
export const TONOS_TARJETA: Record<TonoTarjeta, string> = {
  normal: cardVariants({ variant: "normal" }),
  acento: cardVariants({ variant: "acento" }),
  hoja: cardVariants({ variant: "hoja" }),
};

const ELEMENTOS = {
  section: <section />,
  article: <article />,
  div: <div />,
};

export interface PropsDeTarjeta extends Omit<ComponentProps<"div">, "className" | "ref"> {
  tono?: TonoTarjeta;
  como?: keyof typeof ELEMENTOS;
  className?: string;
}

export function Tarjeta({
  tono = "normal",
  como = "section",
  className,
  ...resto
}: PropsDeTarjeta) {
  return <Card {...resto} variant={tono} render={ELEMENTOS[como]} className={className} />;
}
