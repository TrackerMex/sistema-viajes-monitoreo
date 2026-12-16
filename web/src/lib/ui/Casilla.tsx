// Casilla de tracker (migracion-escritura-monitoreo, DISENO §8, R42) sobre
// Base UI Checkbox: apagado con borde `borde-control`, encendido en `acento`,
// foco visible de 2 px y objetivo mínimo de 44 x 44 px junto a su etiqueta.
import { Checkbox } from "@base-ui/react/checkbox";
import { Check } from "lucide-react";
import { useId, type ReactNode } from "react";

import { cn } from "../utils";

export interface PropsDeCasilla {
  etiqueta: ReactNode;
  marcada: boolean;
  alCambiar: (marcada: boolean) => void;
  deshabilitado?: boolean;
  id?: string;
  className?: string;
}

export function Casilla({
  etiqueta,
  marcada,
  alCambiar,
  deshabilitado = false,
  id,
  className,
}: PropsDeCasilla) {
  const generado = useId();
  const idControl = id ?? `${generado}casilla`;

  return (
    <label
      htmlFor={idControl}
      className={cn(
        "inline-flex min-h-11 min-w-11 cursor-pointer items-center gap-3 rounded-campo px-2 py-1 text-cuerpo text-texto select-none hover:bg-control has-data-disabled:cursor-not-allowed has-data-disabled:text-texto-tenue has-data-disabled:hover:bg-transparent",
        className,
      )}
    >
      <Checkbox.Root
        id={idControl}
        checked={marcada}
        disabled={deshabilitado}
        onCheckedChange={(valor) => alCambiar(valor)}
        className="flex size-5 shrink-0 items-center justify-center rounded-campo border border-borde-control bg-fondo transition-colors outline-none focus-visible:foco data-checked:border-borde data-checked:bg-acento data-checked:text-blanco data-disabled:border-borde-control data-disabled:bg-control data-disabled:text-texto-tenue motion-reduce:transition-none"
      >
        <Checkbox.Indicator className="flex items-center justify-center">
          <Check aria-hidden="true" strokeWidth={2.5} className="size-3.5" />
        </Checkbox.Indicator>
      </Checkbox.Root>
      <span className="min-w-0 wrap-break-word">{etiqueta}</span>
    </label>
  );
}
