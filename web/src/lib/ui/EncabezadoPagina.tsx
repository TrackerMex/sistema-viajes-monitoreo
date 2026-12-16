// EncabezadoPagina de tracker (sistema-de-diseno, R22): «Volver», miga,
// título, descripción y herramientas. Las herramientas van a la derecha desde
// lg y debajo del título en pantallas angostas, en filas si no caben.
import { ChevronLeft } from "lucide-react";
import type { ReactNode } from "react";

import { EnlaceBoton } from "./EnlaceBoton";

export interface PropsDeEncabezadoPagina {
  titulo: string;
  /** Encima del título, en mayúsculas por CSS. Opcional: no va por defecto. */
  miga?: string;
  descripcion?: string;
  /** «Volver» antes del título: a dónde y su nombre («Volver a Viajes»). */
  volver?: { a: string; etiqueta: string };
  herramientas?: ReactNode;
}

export function EncabezadoPagina({
  titulo,
  miga,
  descripcion,
  volver,
  herramientas,
}: PropsDeEncabezadoPagina) {
  return (
    <header className="flex flex-col gap-4 lg:flex-row lg:items-end lg:justify-between">
      <div className="flex min-w-0 items-start gap-3">
        {volver ? (
          <EnlaceBoton
            to={volver.a}
            icono={ChevronLeft}
            etiqueta={volver.etiqueta}
            variante="borde"
          />
        ) : null}
        <div className="flex min-w-0 flex-col gap-1">
          {miga ? (
            <p className="text-etiqueta text-texto-tenue uppercase wrap-break-word">{miga}</p>
          ) : null}
          <h1 className="text-titulo-pagina font-medium text-texto wrap-break-word">{titulo}</h1>
          {descripcion ? (
            <p className="text-cuerpo text-texto-tenue wrap-break-word">{descripcion}</p>
          ) : null}
        </div>
      </div>
      {herramientas ? <div className="flex flex-wrap gap-3">{herramientas}</div> : null}
    </header>
  );
}
