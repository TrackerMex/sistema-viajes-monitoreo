// Adaptado a tracker (pantalla-despacho, Tabla de DISENO): encabezado en
// tarjeta, texto cuerpo-chico, separadores `separador`, horas a la derecha
// con cifras tabulares (las pone quien usa la celda) y desplazamiento
// horizontal interno en pantallas angostas; sin opacidades sobre colores.
import * as React from "react";

import { cn } from "@/lib/utils";

function Table({ className, ...props }: React.ComponentProps<"table">) {
  // La tabla puede desbordar en pantallas estrechas. El teclado necesita
  // foco en el área desplazable para moverla con las flechas (WCAG 2.1.1).
  return (
    <section
      data-slot="table-container"
      aria-label={props["aria-label"] ?? "Tabla desplazable"}
      // oxlint-disable-next-line jsx-a11y/no-noninteractive-tabindex
      tabIndex={0}
      className="relative w-full overflow-x-auto focus-visible:foco focus-visible:-outline-offset-2"
    >
      <table
        data-slot="table"
        className={cn("w-full caption-bottom text-cuerpo-chico", className)}
        {...props}
      />
    </section>
  );
}

function TableHeader({ className, ...props }: React.ComponentProps<"thead">) {
  return (
    <thead
      data-slot="table-header"
      className={cn("bg-tarjeta [&_tr]:border-b [&_tr]:border-separador", className)}
      {...props}
    />
  );
}

function TableBody({ className, ...props }: React.ComponentProps<"tbody">) {
  return (
    <tbody
      data-slot="table-body"
      className={cn("[&_tr:last-child]:border-0", className)}
      {...props}
    />
  );
}

function TableFooter({ className, ...props }: React.ComponentProps<"tfoot">) {
  return (
    <tfoot
      data-slot="table-footer"
      className={cn(
        "border-t border-separador bg-tarjeta font-medium [&>tr]:last:border-b-0",
        className,
      )}
      {...props}
    />
  );
}

function TableRow({ className, ...props }: React.ComponentProps<"tr">) {
  return (
    <tr
      data-slot="table-row"
      className={cn(
        "border-b border-separador transition-colors motion-reduce:transition-none hover:bg-control has-aria-expanded:bg-control data-[state=selected]:bg-control",
        className,
      )}
      {...props}
    />
  );
}

function TableHead({ className, ...props }: React.ComponentProps<"th">) {
  return (
    <th
      data-slot="table-head"
      className={cn(
        "h-11 px-4 text-left align-middle font-medium text-texto-2 [&:has([role=checkbox])]:pr-0",
        className,
      )}
      {...props}
    />
  );
}

function TableCell({ className, ...props }: React.ComponentProps<"td">) {
  return (
    <td
      data-slot="table-cell"
      className={cn("px-4 py-3 align-middle [&:has([role=checkbox])]:pr-0", className)}
      {...props}
    />
  );
}

function TableCaption({ className, ...props }: React.ComponentProps<"caption">) {
  return (
    <caption
      data-slot="table-caption"
      className={cn("mt-4 text-cuerpo-chico text-texto-tenue", className)}
      {...props}
    />
  );
}

export { Table, TableHeader, TableBody, TableFooter, TableHead, TableRow, TableCell, TableCaption };
