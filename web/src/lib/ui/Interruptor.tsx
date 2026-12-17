// Interruptor de tracker (enlace-publico-seguimiento, R13) sobre el `switch`
// de Base UI, como `Casilla` sobre `checkbox`: apagado con borde
// `borde-control`, encendido en `acento`, foco visible de 2 px en `acento` y
// objetivo mínimo de 44 × 44 px junto a su etiqueta.
import { Switch } from "@base-ui/react/switch";
import type { ReactNode } from "react";

import { cn } from "../utils";

export interface PropsDeInterruptor {
  etiqueta: ReactNode;
  marcada: boolean;
  alCambiar: (marcada: boolean) => void;
  deshabilitado?: boolean;
  className?: string;
}

export function Interruptor({
  etiqueta,
  marcada,
  alCambiar,
  deshabilitado = false,
  className,
}: PropsDeInterruptor) {
  return (
    <label
      className={cn(
        "inline-flex min-h-11 min-w-11 cursor-pointer items-center gap-3 rounded-campo px-2 py-1 text-cuerpo text-texto select-none hover:bg-control has-data-disabled:cursor-not-allowed has-data-disabled:text-texto-tenue has-data-disabled:hover:bg-transparent",
        className,
      )}
    >
      <span className="min-w-0 flex-1 wrap-break-word">{etiqueta}</span>
      <Switch.Root
        checked={marcada}
        disabled={deshabilitado}
        onCheckedChange={(valor) => alCambiar(valor)}
        className="relative h-6 w-11 shrink-0 rounded-pildora border border-borde-control bg-fondo transition-colors outline-none focus-visible:foco data-checked:border-borde data-checked:bg-acento data-disabled:border-borde-control data-disabled:bg-control data-disabled:text-texto-tenue motion-reduce:transition-none"
      >
        <Switch.Thumb className="block size-5 translate-x-0.5 rounded-pildora bg-borde-control transition-transform data-checked:translate-x-5 data-checked:bg-blanco data-disabled:bg-borde-control motion-reduce:transition-none" />
      </Switch.Root>
    </label>
  );
}
