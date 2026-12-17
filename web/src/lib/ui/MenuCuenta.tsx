// Menú de la cuenta del marco (sistema-de-diseno, R41), sobre el
// dropdown-menu de shadcn: el avatar abre el nombre del usuario, «Mi cuenta» y
// «Cerrar sesión». Base UI se encarga de las flechas, Esc y devolver el foco.
import { LogOut, UserRound } from "lucide-react";

import { cn } from "../utils";
import { Avatar } from "./Avatar";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuGroup,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuTrigger,
} from "./shadcn/dropdown-menu";

export interface PropsDeMenuCuenta {
  nombre: string;
  alAbrirMiCuenta: () => void;
  alCerrarSesion: () => void;
  className?: string;
}

export function MenuCuenta({
  nombre,
  alAbrirMiCuenta,
  alCerrarSesion,
  className,
}: PropsDeMenuCuenta) {
  return (
    <DropdownMenu>
      <DropdownMenuTrigger
        className={cn(
          "inline-flex size-11 shrink-0 items-center justify-center rounded-pildora transition-colors outline-none hover:bg-control focus-visible:foco motion-reduce:transition-none",
          className,
        )}
      >
        <span className="sr-only">Menú de la cuenta</span>
        <Avatar nombre={nombre} decorativo />
      </DropdownMenuTrigger>
      <DropdownMenuContent side="top" align="end">
        <DropdownMenuGroup>
          <DropdownMenuLabel>{nombre}</DropdownMenuLabel>
          <DropdownMenuItem onClick={alAbrirMiCuenta}>
            <UserRound aria-hidden="true" className="size-4" />
            Mi cuenta
          </DropdownMenuItem>
          <DropdownMenuItem onClick={alCerrarSesion}>
            <LogOut aria-hidden="true" className="size-4" />
            Cerrar sesión
          </DropdownMenuItem>
        </DropdownMenuGroup>
      </DropdownMenuContent>
    </DropdownMenu>
  );
}
