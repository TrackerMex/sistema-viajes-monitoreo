// Aviso de tracker (sistema-de-diseno, R23) sobre el alert de shadcn: error
// (role="alert"), informativo (sin región viva) y éxito (role="status"). El rol
// va en el texto, no en las acciones.
import { CircleAlert, CircleCheck, Info, type LucideIcon } from "lucide-react";
import type { ReactNode } from "react";

import { cn } from "../utils";
import { Alert, AlertDescription, AlertTitle, alertVariants } from "./shadcn/alert";

export type TonoAviso = "error" | "info" | "exito";

interface Tono {
  /** Clases del contenedor; de aquí sale la prueba de contraste (R26). */
  clases: string;
  /** Color del ícono. */
  icono: string;
  Icono: LucideIcon;
  rol: "alert" | "status" | undefined;
}

export const TONOS_AVISO: Record<TonoAviso, Tono> = {
  error: {
    clases: alertVariants({ variant: "error" }),
    icono: "text-retraso",
    Icono: CircleAlert,
    rol: "alert",
  },
  info: {
    clases: alertVariants({ variant: "info" }),
    icono: "text-texto-2",
    Icono: Info,
    rol: undefined,
  },
  exito: {
    clases: alertVariants({ variant: "exito" }),
    icono: "text-ok",
    Icono: CircleCheck,
    rol: "status",
  },
};

export interface PropsDeAviso {
  tono: TonoAviso;
  titulo?: string;
  children: ReactNode;
  /** Botones o enlaces: a la derecha desde lg, debajo en pantallas angostas. */
  acciones?: ReactNode;
  className?: string;
}

export function Aviso({ tono, titulo, children, acciones, className }: PropsDeAviso) {
  const { Icono, icono, rol } = TONOS_AVISO[tono];
  return (
    <Alert variant={tono} className={className}>
      <Icono aria-hidden="true" className={cn("size-5 shrink-0", icono)} />
      <div className="flex min-w-0 flex-1 flex-col gap-3 lg:flex-row lg:items-center lg:justify-between">
        <div role={rol} className="flex min-w-0 flex-col gap-1">
          {titulo ? <AlertTitle>{titulo}</AlertTitle> : null}
          <AlertDescription>{children}</AlertDescription>
        </div>
        {acciones ? <div className="flex flex-wrap gap-3">{acciones}</div> : null}
      </div>
    </Alert>
  );
}
