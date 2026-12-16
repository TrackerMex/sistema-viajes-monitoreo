import { X } from "lucide-react";
import type { ReactNode, RefObject } from "react";
import { Boton } from "./Boton";
import { Dialog, DialogClose, DialogContent, DialogTitle } from "./shadcn/dialog";

interface PropsDeDialogo {
  titulo: string;
  abierto: boolean;
  alCambiar: (abierto: boolean) => void;
  focoInicial?: RefObject<HTMLElement | null>;
  devolverFoco: RefObject<HTMLElement | null>;
  children: ReactNode;
}

export function Dialogo({
  titulo,
  abierto,
  alCambiar,
  focoInicial,
  devolverFoco,
  children,
}: PropsDeDialogo) {
  return (
    <Dialog open={abierto} onOpenChange={alCambiar}>
      <DialogContent initialFocus={focoInicial ?? true} finalFocus={devolverFoco}>
        <header className="flex items-center justify-between gap-3">
          <DialogTitle>{titulo}</DialogTitle>
          <DialogClose render={<Boton variante="texto" icono={X} etiqueta="Cerrar" />} />
        </header>
        {children}
      </DialogContent>
    </Dialog>
  );
}
