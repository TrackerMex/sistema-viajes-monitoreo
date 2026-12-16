// migracion-escritura-monitoreo, R22, R30, R34, R36–R42: acciones para enviar
// un tramo o un viaje completo a la papelera con motivo obligatorio (1–255).
import { useRef, useState } from "react";

import { useOperacion } from "../api/operacion";
import type { components } from "../api/tipos";
import type { ClienteApi } from "../auth/api";
import { Aviso } from "./Aviso";
import { Boton } from "./Boton";
import { Campo } from "./Campo";
import { Dialogo } from "./Dialogo";

type Viaje = components["schemas"]["Viaje"];
type Tramo = components["schemas"]["Tramo"];

export interface PropsDeEnviarPapelera {
  api: ClienteApi;
  viaje: Viaje;
  tramo: Tramo;
  version: string;
  alEliminar: () => void;
}

type AlcancePapelera = "tramo" | "viaje" | null;

export function EnviarPapelera({ api, viaje, tramo, version, alEliminar }: PropsDeEnviarPapelera) {
  const focoTrigger = useRef<HTMLElement | null>(null);
  const { enviar, guardando, aviso, deshabilitado } = useOperacion(api);
  const [alcance, setAlcance] = useState<AlcancePapelera>(null);
  const [motivo, setMotivo] = useState("");
  const [errorMotivo, setErrorMotivo] = useState<string | undefined>();

  const otrosNoCancelados = (viaje.tramos ?? []).filter(
    (t) => t.id !== tramo.id && t.estado !== "cancelado",
  );
  const esUltimoActivo = tramo.estado !== "cancelado" && otrosNoCancelados.length === 0;

  const abrir = (
    evento: React.MouseEvent<HTMLButtonElement>,
    tipo: Exclude<AlcancePapelera, null>,
  ) => {
    focoTrigger.current = evento.currentTarget;
    setMotivo("");
    setErrorMotivo(undefined);
    setAlcance(tipo);
  };

  const confirmar = async () => {
    if (!alcance) return;
    const limpio = motivo.trim();
    if (limpio.length < 1 || limpio.length > 255) {
      setErrorMotivo("El motivo debe tener entre 1 y 255 caracteres.");
      return;
    }

    const ruta: `/api/v2/${string}` =
      alcance === "tramo"
        ? `/api/v2/viajes/${viaje.id}/tramos/${tramo.id}/papelera`
        : `/api/v2/viajes/${viaje.id}/papelera`;
    const exito =
      alcance === "tramo" ? "Tramo enviado a la papelera." : "Viaje enviado a la papelera.";

    const ok = await enviar("POST", ruta, version, { motivo: limpio }, exito);
    if (ok) {
      setAlcance(null);
      alEliminar();
    }
  };

  const advertencia =
    alcance === "viaje"
      ? "Se enviarán el viaje y sus tramos activos a la papelera. Se conservará el historial."
      : esUltimoActivo
        ? "Al enviar el último tramo activo, también se enviará el viaje a la papelera."
        : "El tramo dejará de aparecer en las vistas operativas y conservará su historial para restauración.";

  return (
    <div className="flex min-w-0 flex-wrap items-center gap-3">
      <Boton variante="destructivo" disabled={deshabilitado} onClick={(e) => abrir(e, "tramo")}>
        Enviar tramo a la papelera
      </Boton>
      <Boton variante="destructivo" disabled={deshabilitado} onClick={(e) => abrir(e, "viaje")}>
        Enviar viaje a la papelera
      </Boton>

      <Dialogo
        titulo={alcance === "tramo" ? "Enviar tramo a la papelera" : "Enviar viaje a la papelera"}
        abierto={alcance !== null}
        alCambiar={(abierto) => {
          if (!abierto && !guardando) setAlcance(null);
        }}
        devolverFoco={focoTrigger}
      >
        <div className="flex min-w-0 flex-col gap-4">
          <p className="text-cuerpo-chico text-texto-2 wrap-break-word">
            Viaje {viaje.folio} · Tramo {tramo.tramo_numero}
          </p>

          <Aviso tono="info" titulo="Antes de confirmar">
            <p className="wrap-break-word">{advertencia}</p>
          </Aviso>

          <Campo
            tipo="texto"
            etiqueta="Motivo de envío a la papelera"
            obligatorio
            value={motivo}
            disabled={deshabilitado}
            {...(errorMotivo ? { error: errorMotivo } : {})}
            ayuda="Entre 1 y 255 caracteres. Quedará registrado en la bitácora."
            onChange={(e) => {
              setMotivo(e.target.value);
              if (errorMotivo) setErrorMotivo(undefined);
            }}
          />

          {alcance !== null ? aviso : null}

          <div className="flex flex-wrap justify-end gap-3 pt-2">
            <Boton variante="borde" disabled={guardando} onClick={() => setAlcance(null)}>
              Cancelar
            </Boton>
            <Boton
              variante="destructivo"
              disabled={deshabilitado && !guardando}
              cargando={guardando}
              onClick={() => void confirmar()}
            >
              Confirmar
            </Boton>
          </div>
        </div>
      </Dialogo>
    </div>
  );
}
