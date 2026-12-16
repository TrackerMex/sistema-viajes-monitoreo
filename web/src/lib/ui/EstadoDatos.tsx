// migracion-convivencia-lectura, R22 y R23: línea neutra sobre el estado de
// los datos en convivencia. Presentacional, sin consultas.
import { CircleAlert, Hourglass, RefreshCw } from "lucide-react";

import type { EstadoFase } from "../api/fase";
import { antiguedadDeDatos, horaDeLosDatos } from "../dominio/fechas";
import { Boton } from "./Boton";

export interface PropsDeEstadoDatos {
  estado: EstadoFase;
  ultimoRefresco: string | null;
  ahora: Date;
  alReintentar?: () => void;
}

function textoVisible(
  estado: EstadoFase,
  ultimoRefresco: string | null,
  ahora: Date,
): string | null {
  switch (estado) {
    case "cargando":
      return null;
    case "error":
      return "No se pudo consultar el estado de los datos.";
    case "sin_copia":
      return "Solo lectura. Todavía no hay una copia de los datos.";
    case "atrasado":
      return ultimoRefresco
        ? `Solo lectura. Los datos tienen atraso: la última copia es ${horaDeLosDatos(ultimoRefresco, ahora)} (${antiguedadDeDatos(ultimoRefresco, ahora)}).`
        : "Solo lectura. Todavía no hay una copia de los datos.";
    case "al_dia":
      return ultimoRefresco
        ? `Solo lectura. Datos ${horaDeLosDatos(ultimoRefresco, ahora)} (${antiguedadDeDatos(ultimoRefresco, ahora)}).`
        : "Solo lectura. Todavía no hay una copia de los datos.";
  }
}

/**
 * Solo cambia cuando cambia `estado` (nunca con cada minuto de `ahora`), para
 * que los lectores de pantalla anuncien el cambio de estado una sola vez (R23).
 */
function textoAnunciado(estado: EstadoFase): string {
  switch (estado) {
    case "atrasado":
      return "Solo lectura. Los datos tienen atraso.";
    case "sin_copia":
      return "Solo lectura. Todavía no hay una copia de los datos.";
    case "error":
      return "No se pudo consultar el estado de los datos.";
    case "cargando":
    case "al_dia":
      return "";
  }
}

export function EstadoDatos({ estado, ultimoRefresco, ahora, alReintentar }: PropsDeEstadoDatos) {
  const texto = textoVisible(estado, ultimoRefresco, ahora);
  const anuncio = textoAnunciado(estado);

  const Icono = estado === "al_dia" ? RefreshCw : estado === "error" ? CircleAlert : Hourglass;

  // Reservar tres líneas en celular y dos en tableta. La fecha larga
  // puede llegar después del encabezado y no debe desplazarlo.
  return (
    <div
      data-slot="estado-datos"
      className="flex min-h-11 max-sm:min-h-22 sm:max-lg:min-h-16 w-full min-w-0 items-center justify-between gap-3 rounded-chip bg-control px-4 text-cuerpo text-texto"
    >
      <div className="flex min-w-0 flex-1 items-center gap-3 py-2">
        {estado !== "cargando" ? (
          <Icono aria-hidden="true" className="size-4 shrink-0 text-texto" />
        ) : null}
        {texto ? <p className="min-w-0 text-balance wrap-break-word">{texto}</p> : null}
      </div>
      {estado === "error" && alReintentar ? (
        <Boton variante="enlace" onClick={alReintentar}>
          Reintentar
        </Boton>
      ) : null}
      <span aria-live="polite" className="sr-only">
        {anuncio}
      </span>
    </div>
  );
}
