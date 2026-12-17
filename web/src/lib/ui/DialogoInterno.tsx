import { X } from "lucide-react";

import { Boton } from "./Boton";
import type { PropsDeDialogo } from "./Dialogo";
import { Dialog, DialogClose, DialogContent, DialogTitle } from "./shadcn/dialog";

export default function DialogoInterno({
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
