// MarcoApp de tracker (sistema-de-diseno, R24, R39–R41): el marco de las
// pantallas con sesión. Un solo nav que es barra inferior en celular y riel de
// 80 px desde md (con dos, cada enlace saldría dos veces en el DOM). Sin el
// Sidebar de shadcn: el riel son íconos fijos con tooltip.
import { Link } from "@tanstack/react-router";
import { Ellipsis, type LucideIcon } from "lucide-react";
import { Fragment, useEffect, type ReactNode } from "react";

import { cn } from "../utils";
import { precargarDialogo } from "./Dialogo";
import { Logo } from "./Logo";
import { MenuCuenta } from "./MenuCuenta";
import { Badge } from "./shadcn/badge";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuLinkItem,
  DropdownMenuTrigger,
} from "./shadcn/dropdown-menu";
import { Separator } from "./shadcn/separator";
import { Tooltip, TooltipContent, TooltipProvider, TooltipTrigger } from "./shadcn/tooltip";

export interface Destino {
  nombre: string;
  /** La ruta del destino. */
  a: string;
  icono: LucideIcon;
  /** Por ejemplo, incidencias sin cerrar: se suma al nombre accesible. */
  contador?: { valor: number; texto: string };
}

export interface PropsDeMarcoApp {
  usuario: { nombre: string };
  /** Grupos de destinos: un separador entre grupos. */
  destinos: Destino[][];
  alAbrirMiCuenta: () => void;
  alCerrarSesion: () => void;
  /** Aviso de toda la app (p. ej. el estado de los datos): al principio del main, antes de los hijos. */
  aviso?: ReactNode;
  /** Herramienta de barra superior (p. ej. la campana de notificaciones para monitoreo). */
  campana?: ReactNode;
  children: ReactNode;
}

/** En la barra inferior caben 5 destinos; con más, 4 y «Más» (R40). */
const EN_LA_BARRA = 5;

const CLASES_DESTINO =
  "relative inline-flex size-11 shrink-0 items-center justify-center rounded-icono text-texto-2 transition-colors outline-none hover:bg-control focus-visible:foco motion-reduce:transition-none aria-[current=page]:bg-fondo aria-[current=page]:text-acento aria-[current=page]:before:absolute aria-[current=page]:before:rounded-pildora aria-[current=page]:before:bg-acento max-md:aria-[current=page]:before:inset-x-2 max-md:aria-[current=page]:before:-top-2.5 max-md:aria-[current=page]:before:h-0.75 md:aria-[current=page]:before:inset-y-2 md:aria-[current=page]:before:-left-4.5 md:aria-[current=page]:before:w-0.75";

const nombreDe = (destino: Destino) =>
  destino.contador ? `${destino.nombre}, ${destino.contador.texto}` : destino.nombre;

const textoDelContador = (valor: number) => (valor >= 100 ? "99+" : String(valor));

function EnlaceDestino({
  destino,
  ocultoEnCelular,
}: {
  destino: Destino;
  ocultoEnCelular: boolean;
}) {
  const Icono = destino.icono;
  return (
    <li className={cn("flex", ocultoEnCelular && "max-md:hidden")}>
      <Tooltip>
        <TooltipTrigger
          render={<Link to={destino.a} aria-label={nombreDe(destino)} className={CLASES_DESTINO} />}
        >
          <Icono aria-hidden="true" className="size-5" />
          {destino.contador && destino.contador.valor > 0 ? (
            <Badge
              variant="contador"
              aria-hidden="true"
              className="absolute -top-1 -right-1 min-w-5 px-1 py-0"
            >
              {textoDelContador(destino.contador.valor)}
            </Badge>
          ) : null}
        </TooltipTrigger>
        <TooltipContent className="max-md:hidden">{destino.nombre}</TooltipContent>
      </Tooltip>
    </li>
  );
}

function MenuMas({ destinos }: { destinos: Destino[] }) {
  return (
    <DropdownMenu>
      <DropdownMenuTrigger
        aria-label="Más"
        className="inline-flex size-11 shrink-0 items-center justify-center rounded-icono text-texto-2 transition-colors outline-none hover:bg-control focus-visible:foco motion-reduce:transition-none md:hidden"
      >
        <Ellipsis aria-hidden="true" className="size-5" />
      </DropdownMenuTrigger>
      <DropdownMenuContent side="top" align="end">
        {destinos.map((destino) => {
          const Icono = destino.icono;
          return (
            <DropdownMenuLinkItem
              key={destino.a}
              closeOnClick
              aria-label={nombreDe(destino)}
              render={<Link to={destino.a} />}
            >
              <Icono aria-hidden="true" className="size-4" />
              <span className="min-w-0 flex-1">{destino.nombre}</span>
              {destino.contador && destino.contador.valor > 0 ? (
                <span className="text-texto-tenue">{destino.contador.texto}</span>
              ) : null}
            </DropdownMenuLinkItem>
          );
        })}
      </DropdownMenuContent>
    </DropdownMenu>
  );
}

export function MarcoApp({
  usuario,
  destinos,
  alAbrirMiCuenta,
  alCerrarSesion,
  aviso,
  campana,
  children,
}: PropsDeMarcoApp) {
  const todos = destinos.flat();
  const conMas = todos.length > EN_LA_BARRA;
  const ocultoEnCelular = (destino: Destino) => conMas && todos.indexOf(destino) >= EN_LA_BARRA - 1;
  const primero = todos[0];

  useEffect(() => {
    const globalConIdle = globalThis as typeof globalThis & {
      requestIdleCallback?: (cb: () => void) => number;
      cancelIdleCallback?: (id: number) => void;
    };
    if (typeof globalConIdle.requestIdleCallback === "function") {
      const id = globalConIdle.requestIdleCallback(() => {
        void precargarDialogo();
      });
      return () => globalConIdle.cancelIdleCallback?.(id);
    }
    const temporizador = setTimeout(() => {
      void precargarDialogo();
    }, 150);
    return () => clearTimeout(temporizador);
  }, []);
  return (
    <TooltipProvider>
      <div className="min-h-dvh bg-fondo text-texto">
        <a
          href="#contenido"
          className="sr-only rounded-pildora bg-fondo px-4 text-cuerpo-chico font-semibold text-acento-hover focus:not-sr-only focus:fixed focus:top-2 focus:left-2 focus:z-50 focus:inline-flex focus:min-h-11 focus:items-center focus-visible:foco"
        >
          Ir al contenido
        </a>
        <nav
          aria-label="Navegación principal"
          className="fixed inset-x-0 bottom-0 z-40 flex barra-segura items-center justify-around gap-1 border-t border-borde bg-fondo px-2 md:inset-y-0 md:right-auto md:h-auto md:w-riel md:flex-col md:justify-start md:gap-2 md:border-t-0 md:border-r md:bg-tarjeta md:px-0 md:py-4"
        >
          {primero ? (
            <Link
              to={primero.a}
              aria-label="TrackerMex"
              className="inline-flex size-11 shrink-0 rounded-icono outline-none focus-visible:foco max-md:hidden md:mb-2"
            >
              <Logo decorativo />
            </Link>
          ) : null}
          {destinos.map((grupo, i) => {
            const separadorOculto = grupo[0] !== undefined && ocultoEnCelular(grupo[0]);
            return (
              <Fragment key={grupo.map((d) => d.a).join()}>
                {i > 0 ? (
                  <Separator
                    className={cn(
                      "max-md:h-6 max-md:w-px md:w-8",
                      separadorOculto && "max-md:hidden",
                    )}
                  />
                ) : null}
                <ul className="flex items-center gap-1 md:flex-col md:gap-2">
                  {grupo.map((destino) => (
                    <EnlaceDestino
                      key={destino.a}
                      destino={destino}
                      ocultoEnCelular={ocultoEnCelular(destino)}
                    />
                  ))}
                </ul>
              </Fragment>
            );
          })}
          {conMas ? <MenuMas destinos={todos.filter(ocultoEnCelular)} /> : null}
          <MenuCuenta
            nombre={usuario.nombre}
            alAbrirMiCuenta={alAbrirMiCuenta}
            alCerrarSesion={alCerrarSesion}
            className="md:mt-auto"
          />
        </nav>
        <main
          id="contenido"
          tabIndex={-1}
          className="relleno-barra-inferior max-md:**:margen-barra-inferior md:pb-0 md:pl-riel"
        >
          <div className="mx-auto max-w-pagina px-4 py-5 md:px-6 md:py-6 xl:px-8">
            {aviso || campana ? (
              <div className="mb-6 flex items-start justify-end gap-3">
                {aviso ? <div className="min-w-0 flex-1">{aviso}</div> : null}
                {campana ? <div className="shrink-0">{campana}</div> : null}
              </div>
            ) : null}
            {children}
          </div>
        </main>
      </div>
    </TooltipProvider>
  );
}
