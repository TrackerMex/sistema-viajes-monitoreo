// Ficha de unidad seleccionada en Seguimiento en vivo (mapa-en-vivo, R10).
import { X } from "lucide-react";
import { useEffect, useRef, type RefObject } from "react";

import type { ClienteApi } from "../auth/api";
import { cn } from "../utils";
import { Avatar } from "./Avatar";
import { Boton } from "./Boton";
import { ChipEstado } from "./ChipEstado";
import { DialogoCompartir } from "./DialogoCompartir";
import { EnlaceBoton } from "./EnlaceBoton";
import { ICONO_ESTADO_MAPA, type EstadoTonoMapa } from "./MapaTracker";
import { Tarjeta } from "./Tarjeta";

export interface UnidadFicha {
  unidadId: number;
  economico: string;
  viajeId: number | null;
  folio: string | null;
  operador: string | null;
  ruta?: string | undefined;
  estadoTexto: string;
  tono: EstadoTonoMapa;
  velocidad: number | null;
  detenido: boolean;
  ultimoGpsTexto: string;
  avancePct: number | null;
  etaTexto: string;
}

export interface PropsDeFichaUnidad {
  unidad: UnidadFicha;
  api: ClienteApi;
  variante?: "flotante" | "fija" | undefined;
  devolverFoco?: RefObject<HTMLElement | null> | undefined;
  alCerrar: () => void;
}

const TONO_CHIP: Record<EstadoTonoMapa, "ok" | "riesgo" | "retraso" | "neutro"> = {
  ok: "ok",
  riesgo: "riesgo",
  retraso: "retraso",
  detenido: "neutro",
  neutro: "neutro",
};

export function FichaUnidad({
  unidad,
  api,
  variante = "flotante",
  devolverFoco,
  alCerrar,
}: PropsDeFichaUnidad) {
  const tituloRef = useRef<HTMLSpanElement | null>(null);
  // Al abrir, el foco va al título (4d/2); solo al montar, para que un sondeo
  // posterior no lo robe.
  useEffect(() => {
    tituloRef.current?.focus();
  }, []);
  const volverFoco = () => {
    // Si el disparador ya no existe (salió del filtro), no se enfoca nada
    // desprendido: la pantalla manda el foco a un lugar vivo (4d/1).
    const destino = devolverFoco?.current;
    if (destino?.isConnected) destino.focus();
  };
  const cerrar = () => {
    alCerrar();
    volverFoco();
  };

  useEffect(() => {
    const alPulsar = (evento: KeyboardEvent) => {
      if (evento.key === "Escape") {
        if (document.querySelector('[role="dialog"]')) return;
        alCerrar();
        volverFoco();
      }
    };
    document.addEventListener("keydown", alPulsar);
    return () => document.removeEventListener("keydown", alPulsar);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [alCerrar, devolverFoco]);

  const avance = unidad.avancePct !== null ? Math.max(0, Math.min(100, unidad.avancePct)) : null;

  return (
    <Tarjeta
      como="section"
      aria-label={`Ficha de unidad ${unidad.economico}`}
      className={cn(
        "flex min-w-0 flex-col gap-4 border border-borde bg-fondo",
        variante === "flotante" && "shadow-flotante",
      )}
    >
      <div className="flex items-start justify-between gap-3">
        <div className="flex min-w-0 flex-col gap-2">
          <p className="text-etiqueta text-texto-2 tabular-nums wrap-anywhere">
            {unidad.folio
              ? `${unidad.folio} · GPS ${unidad.ultimoGpsTexto}`
              : `GPS ${unidad.ultimoGpsTexto}`}
          </p>
          <div className="flex min-w-0 items-center gap-2">
            <span
              ref={tituloRef}
              tabIndex={-1}
              className="text-titulo-tarjeta text-texto wrap-anywhere focus-visible:foco"
            >
              {unidad.economico}
            </span>
            <ChipEstado
              tono={TONO_CHIP[unidad.tono]}
              icono={ICONO_ESTADO_MAPA[unidad.tono]}
              className="shrink-0"
            >
              {unidad.estadoTexto}
            </ChipEstado>
          </div>
        </div>
        <Boton
          variante="texto"
          icono={X}
          etiqueta="Cerrar ficha"
          className="size-11 shrink-0"
          onClick={cerrar}
        />
      </div>

      <div className="flex flex-col gap-3">
        <div className="flex items-center justify-center rounded-chip bg-control p-2">
          <img src="/tracto.webp" alt="" className="h-24 w-full object-contain" />
        </div>
        <div className="flex min-w-0 items-center gap-2">
          <Avatar nombre={unidad.operador ?? ""} decorativo />
          <span className="min-w-0 text-cuerpo-chico font-medium text-texto wrap-anywhere">
            {unidad.operador ?? "Sin operador asignado"}
          </span>
        </div>
      </div>

      <dl className="grid min-w-0 grid-cols-2 gap-2 text-cuerpo-chico">
        <div className="rounded-chip bg-control px-3 py-2">
          <dt className="text-etiqueta text-texto-tenue">Velocidad</dt>
          <dd className="font-medium text-texto tabular-nums">
            {unidad.velocidad !== null
              ? unidad.detenido
                ? `Detenido (${unidad.velocidad} km/h)`
                : `${unidad.velocidad} km/h`
              : "—"}
          </dd>
        </div>
        <div className="rounded-chip bg-control px-3 py-2">
          <dt className="text-etiqueta text-texto-tenue">Último GPS</dt>
          <dd className="font-medium text-texto wrap-anywhere">{unidad.ultimoGpsTexto}</dd>
        </div>
        <div className="rounded-chip bg-control px-3 py-2">
          <dt className="text-etiqueta text-texto-tenue">Avance</dt>
          <dd className="font-medium text-texto tabular-nums">
            {avance !== null ? `${avance} %` : "—"}
          </dd>
        </div>
        <div className="rounded-chip bg-control px-3 py-2">
          <dt className="text-etiqueta text-texto-tenue">ETA</dt>
          <dd className="font-medium text-texto tabular-nums">{unidad.etaTexto}</dd>
        </div>
      </dl>

      {avance !== null || unidad.ruta ? (
        <div className="flex flex-col gap-2">
          <div className="flex items-center justify-between gap-2 text-cuerpo-chico">
            <span className="min-w-0 flex-1 font-medium text-texto wrap-anywhere">
              {unidad.ruta ?? "Avance"}
            </span>
            {avance !== null ? (
              <span className="shrink-0 font-medium text-texto-2 tabular-nums">
                {`${avance} %`}
              </span>
            ) : null}
          </div>
          {avance !== null ? (
            <div className="h-2 w-full overflow-hidden rounded-pildora bg-control">
              <div className="h-full bg-acento" style={{ width: `${avance}%` }} />
            </div>
          ) : null}
        </div>
      ) : null}

      {unidad.viajeId ? (
        <div className="flex min-w-0 flex-wrap items-center gap-2 [&>*]:shrink-0">
          <EnlaceBoton
            variante="negro"
            to="/viajes/$viajeId"
            params={{ viajeId: String(unidad.viajeId) }}
          >
            Ver viaje
          </EnlaceBoton>
          <DialogoCompartir
            api={api}
            viajeId={unidad.viajeId}
            folio={unidad.folio ?? unidad.economico}
            subtitulo={
              unidad.ruta
                ? `${unidad.folio ?? unidad.economico} · ${unidad.ruta}`
                : (unidad.folio ?? unidad.economico)
            }
            puedeCompartir
          />
        </div>
      ) : null}
    </Tarjeta>
  );
}
