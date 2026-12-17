// Fila de acción propuesta en Despacho (motor-reglas, R20): folio, título,
// explicación, dato y las decisiones revisar/ubicar/descartar.
import { TriangleAlert } from "lucide-react";
import { useRef, useState } from "react";

import { type Accion, useDescartarAccion } from "../api/reglas";
import type { ClienteApi } from "../auth/api";
import { ErrorDeApi } from "../api/cliente";
import { Aviso } from "./Aviso";
import { Boton } from "./Boton";
import { ChipEstado } from "./ChipEstado";
import { DialogoPropuesta, datoDeAccion, tituloDeAccion } from "./DialogoPropuesta";
import { EnlaceBoton } from "./EnlaceBoton";
import { Tarjeta } from "./Tarjeta";
import { useConfirmacion } from "./Toast";

export function AccionPropuesta({ api, accion }: { api: ClienteApi; accion: Accion }) {
  const confirmar = useConfirmacion();
  const descartar = useDescartarAccion(api);
  const [abierto, setAbierto] = useState(false);
  const [errorAccion, setErrorAccion] = useState<string | null>(null);
  const disparadorRef = useRef<HTMLElement | null>(null);

  async function alDescartar() {
    setErrorAccion(null);
    try {
      await descartar.mutateAsync({ id: accion.id, version: accion.version });
      confirmar?.("Propuesta descartada · registrada en la bitácora.");
    } catch (error) {
      setErrorAccion(
        error instanceof ErrorDeApi
          ? error.message
          : "No se pudo descartar la propuesta. Revisa tu conexión e inténtalo de nuevo.",
      );
    }
  }

  const parametros = accion.parametros as Record<string, unknown>;

  return (
    <Tarjeta aria-label="Acción propuesta" className="wrap-break-word">
      <div className="flex flex-wrap items-center gap-2">
        <h3 className="min-w-0 flex-1 text-titulo-tarjeta">
          {accion.folio ?? "Sin folio"} · {tituloDeAccion(accion)}
        </h3>
        <ChipEstado tono="neutro" icono={TriangleAlert}>
          {datoDeAccion(accion)}
        </ChipEstado>
      </div>
      <p className="text-cuerpo-chico text-texto-2">
        {accion.tipo === "abrir_incidencia" &&
          `Incidencia ${String(parametros.severidad ?? "media")} en este viaje.`}
        {accion.tipo === "avisar_cliente" &&
          "Aviso listo para publicar en la conversación del viaje."}
        {accion.tipo === "reasignar_monitorista" &&
          `De ${String(parametros.de ?? "")} a ${String(parametros.a ?? "")}.`}
        {accion.tipo === "tarea" && "Tarea para el centro de monitoreo."}
      </p>
      {errorAccion ? (
        <Aviso
          tono="error"
          acciones={
            <Boton variante="borde" onClick={() => void alDescartar()}>
              Reintentar
            </Boton>
          }
        >
          {errorAccion}
        </Aviso>
      ) : null}
      <div className="flex flex-wrap gap-2">
        <Boton
          variante="negro"
          ref={(elemento) => {
            disparadorRef.current = elemento;
          }}
          onClick={() => setAbierto(true)}
        >
          Revisar
        </Boton>
        {accion.viaje_id ? (
          <EnlaceBoton variante="borde" to={"/viajes/" + accion.viaje_id}>
            Ubicar
          </EnlaceBoton>
        ) : null}
        <Boton
          variante="destructivo"
          disabled={descartar.isPending}
          cargando={descartar.isPending}
          onClick={() => void alDescartar()}
        >
          Descartar
        </Boton>
      </div>
      <DialogoPropuesta
        api={api}
        accion={accion}
        abierto={abierto}
        alCambiar={setAbierto}
        devolverFoco={disparadorRef}
      />
    </Tarjeta>
  );
}
