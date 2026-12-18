// Panel del motor de reglas (motor-reglas, R8 y R20): en convivencia solo
// muestra el aviso de que las acciones llegan con el motor; con la
// capacidad encendida, las acciones pendientes en una tarjeta de acento que
// reemplaza al «Resumen de hoy» provisional.
import { ArrowUpRight, TriangleAlert } from "lucide-react";
import { useRef, useState } from "react";

import { useFase } from "../api/fase";
import { type Accion, useAcciones } from "../api/reglas";
import type { ClienteApi } from "../auth/api";
import { Aviso } from "./Aviso";
import { Boton } from "./Boton";
import { ChipEstado } from "./ChipEstado";
import { DialogoPropuesta, datoDeAccion, tituloDeAccion } from "./DialogoPropuesta";
import { EnlaceBoton } from "./EnlaceBoton";
import { Esqueleto } from "./Esqueleto";
import { Tarjeta } from "./Tarjeta";
import { Vacio } from "./Vacio";

export function PanelReglas({ api }: { api: ClienteApi }) {
  const fase = useFase(api);
  // R8: en convivencia el panel no consulta acciones; muestra solo el aviso.
  const { acciones, total, cargando, error, reintentar } = useAcciones(
    api,
    { estado: "pendiente" },
    !fase.soloLectura,
  );
  const [seleccionada, setSeleccionada] = useState<Accion | null>(null);
  const disparadorRef = useRef<HTMLElement | null>(null);

  if (fase.soloLectura) {
    return (
      <Tarjeta tono="acento" aria-label="Acciones propuestas del motor" className="justify-between">
        <h2 className="text-titulo-tarjeta">Motor de reglas</h2>
        <Aviso tono="info">Las acciones propuestas llegan con el motor de reglas.</Aviso>
      </Tarjeta>
    );
  }

  if (cargando) {
    return <Esqueleto etiqueta="Cargando acciones propuestas" className="min-h-96 w-full" />;
  }

  if (error) {
    return (
      <Tarjeta tono="acento" aria-label="Acciones propuestas del motor" className="justify-between">
        <h2 className="text-titulo-tarjeta">Motor de reglas</h2>
        <Aviso
          tono="error"
          acciones={
            <Boton variante="borde" onClick={() => void reintentar()}>
              Reintentar
            </Boton>
          }
        >
          No se pudieron cargar las acciones propuestas.
        </Aviso>
      </Tarjeta>
    );
  }

  if (acciones.length === 0) {
    return (
      <Tarjeta tono="acento" aria-label="Acciones propuestas del motor" className="justify-between">
        <h2 className="text-titulo-tarjeta">Motor de reglas</h2>
        <Vacio>No hay acciones propuestas.</Vacio>
      </Tarjeta>
    );
  }

  const titular = acciones.length === 1 ? tituloDeAccion(acciones[0]!) : "Riesgo de entrega";

  return (
    <Tarjeta tono="acento" aria-label="Acciones propuestas del motor" className="justify-between">
      <header className="flex flex-wrap items-center justify-between gap-2">
        <h2 className="text-titulo-tarjeta">{titular}</h2>
        <output
          aria-label="Acciones por aprobar"
          className="text-cuerpo-chico font-medium tabular-nums"
        >
          Por aprobar · {total}
        </output>
      </header>
      <ul className="divide-y divide-acento-borde">
        {acciones.map((accion) => (
          <li key={accion.id}>
            <button
              type="button"
              className="flex min-h-11 w-full flex-wrap items-center gap-2 px-1 py-3 text-left transition-colors outline-none hover:bg-control focus-visible:foco motion-reduce:transition-none"
              onClick={(evento) => {
                disparadorRef.current = evento.currentTarget;
                setSeleccionada(accion);
              }}
            >
              <span className="min-w-0 flex-1 text-cuerpo font-medium wrap-break-word">
                {accion.folio ?? "Sin folio"} · {tituloDeAccion(accion)}
              </span>
              <ChipEstado tono="neutro" icono={TriangleAlert}>
                {datoDeAccion(accion)}
              </ChipEstado>
            </button>
          </li>
        ))}
      </ul>
      <EnlaceBoton to={"/despacho" as string} variante="principal" icono={ArrowUpRight}>
        Revisar propuestas
      </EnlaceBoton>
      <DialogoPropuesta
        api={api}
        accion={seleccionada}
        abierto={seleccionada !== null}
        alCambiar={(abierto) => {
          if (!abierto) setSeleccionada(null);
        }}
        devolverFoco={disparadorRef}
      />
    </Tarjeta>
  );
}
