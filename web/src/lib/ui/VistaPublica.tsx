// Vista pública del enlace de seguimiento (19, R7–R10, R15–R18): sin sesión,
// sin Clerk y sin consultar la fase. Vive fuera de la ruta para que el
// code-splitting deje su grafo en el chunk de la ruta y no en el principal.
import { Check } from "lucide-react";
import { lazy, Suspense, useEffect, useRef, useState } from "react";

import type { components } from "../api/tipos";
import {
  obtenerSeguimiento,
  type ResultadoPublico,
  type SeguimientoPublico,
  type TramoPublico,
} from "../api/publico";
import { estadoViaje } from "../dominio/estados";
import { hora, textoEta } from "../dominio/fechas";
import { tramoEnCurso } from "../dominio/viajes";
import { Avatar } from "./Avatar";
import { Aviso } from "./Aviso";
import { Boton } from "./Boton";
import { ChipEstado } from "./ChipEstado";
import { Esqueleto } from "./Esqueleto";
import { Empty } from "./shadcn/empty";
import { PantallaDePaso } from "./PantallaDePaso";
import { TablaProgramadoVsReal, type TramoDeTabla } from "./TablaProgramadoVsReal";
import { Vacio } from "./Vacio";
import { kilometros } from "../dominio/kilometros";

const MapaTracker = lazy(() => import("./MapaTracker"));

/**
 * Lo mínimo del mapa público (contrato-previo §4): sin velocidad, rumbo,
 * detenido ni trayecto. Llega como `mapa` en la respuesta de la 19 cuando
 * la parte 2 lo publique; hasta entonces este tipo local lo describe.
 */
interface MapaPublico {
  geocodificado: boolean;
  aviso_ruta: string | null;
  gps: { lat: number; lng: number; ts: string } | null;
  eta: string | null;
  km_restantes: number | null;
  avance_pct: number | null;
  paradas: { tipo: "origen" | "destino" | "parada"; etiqueta: string; lat: number; lng: number }[];
}

type ViajeConMapa = SeguimientoPublico & { mapa?: MapaPublico | null };

type EstadoDeViaje = components["schemas"]["EstadoDeViaje"];
type EstadoDeTramo = components["schemas"]["EstadoDeTramo"];

/**
 * El DTO público no trae el estado de cada tramo; se infiere de los hitos
 * reales para aplicar la misma regla de tramo en curso que Mis viajes
 * (`tramoEnCurso`: en curso, luego pendiente, al final el último).
 */
function estadoInferido(tramo: TramoPublico): EstadoDeTramo {
  if (tramo.horarios?.descarga_real) return "completado";
  if (tramo.horarios?.salida_patio_real) return "en_curso";
  return "pendiente";
}

function tramoPublicoEnCurso(tramos: readonly TramoPublico[]): TramoPublico | undefined {
  const elegido = tramoEnCurso(
    tramos.map((t) => ({ tramo_numero: t.tramo_numero, estado: estadoInferido(t) })),
  );
  return tramos.find((t) => t.tramo_numero === elegido?.tramo_numero) ?? tramos[0];
}

/** El tramo público aplanado a lo que lee `TablaProgramadoVsReal`. */
function aTramoDeTabla(tramo: TramoPublico): TramoDeTabla {
  return {
    tramo_numero: tramo.tramo_numero,
    estado: estadoInferido(tramo),
    ruta: tramo.ruta ?? undefined,
    origen: tramo.origen ?? undefined,
    lugar_carga: tramo.lugar_carga ?? undefined,
    destino: tramo.destino ?? undefined,
    requiere_regreso_origen: tramo.horarios?.requiere_regreso_origen ?? false,
    salida_patio: tramo.horarios?.salida_patio ?? undefined,
    cita_carga: tramo.horarios?.cita_carga ?? undefined,
    salida_carga: tramo.horarios?.salida_carga ?? undefined,
    descarga_programada: tramo.horarios?.descarga_programada ?? undefined,
    salida_patio_real: tramo.horarios?.salida_patio_real ?? undefined,
    cita_carga_real: tramo.horarios?.cita_carga_real ?? undefined,
    salida_carga_real: tramo.horarios?.salida_carga_real ?? undefined,
    descarga_real: tramo.horarios?.descarga_real ?? undefined,
    regreso_origen_programado: tramo.horarios?.regreso_origen_programado ?? undefined,
    regreso_origen_real: tramo.horarios?.regreso_origen_real ?? undefined,
  };
}

function rutaDe(tramo: TramoPublico): string {
  if (tramo.origen && tramo.destino) return `${tramo.origen} → ${tramo.destino}`;
  return tramo.ruta || tramo.origen || tramo.destino || "Sin ruta registrada";
}

/** Sin horarios, la ruta por tramo lleva también el lugar de carga (R7). */
function rutaPorTramo(tramo: TramoPublico): string {
  const partes = [tramo.origen, tramo.lugar_carga, tramo.destino].filter((parte): parte is string =>
    Boolean(parte?.trim()),
  );
  return partes.length > 0 ? partes.join(" → ") : rutaDe(tramo);
}

export function VistaPublica({ token }: { token: string }) {
  const [resultado, setResultado] = useState<ResultadoPublico>({ estado: "cargando" });
  const [intentos, setIntentos] = useState(0);
  const [tramoElegido, setTramoElegido] = useState<number | undefined>(undefined);
  // Lo que falta de la espera del 429, en segundos; «Reintentar» espera a 0.
  const [restante, setRestante] = useState(0);
  // Dos pulsaciones seguidas son una sola petición (correccion-4/H3).
  const enVuelo = useRef(false);
  // Tras un «Reintentar» con éxito el foco va al encabezado, no a body (R15).
  const encabezadoRef = useRef<HTMLHeadingElement | null>(null);
  const enfocarAlCargar = useRef(false);

  useEffect(() => {
    const controlador = new AbortController();
    let vigente = true;
    void obtenerSeguimiento(token, controlador.signal).then((res) => {
      enVuelo.current = false;
      if (!controlador.signal.aborted && vigente) {
        // La cuenta del 429 nace de esta misma respuesta, en el mismo lote
        // que el aviso: el botón no se ve habilitado ni un instante entre
        // la respuesta y el inicio de la cuenta (detalles-4/2).
        if (res.estado === "limite") setRestante(res.espera);
        setResultado(res);
      }
    });
    return () => {
      vigente = false;
      controlador.abort();
    };
  }, [token, intentos]);

  const esperaDelLimite = resultado.estado === "limite" ? resultado.espera : 0;
  useEffect(() => {
    if (esperaDelLimite <= 0) return;
    const temporizador = setInterval(() => setRestante((actual) => Math.max(0, actual - 1)), 1000);
    return () => clearInterval(temporizador);
  }, [esperaDelLimite, intentos]);

  useEffect(() => {
    if (resultado.estado === "listo" && enfocarAlCargar.current) {
      enfocarAlCargar.current = false;
      encabezadoRef.current?.focus();
    }
  }, [resultado.estado]);

  const reintentar = () => {
    if (enVuelo.current) return;
    enVuelo.current = true;
    enfocarAlCargar.current = true;
    // Al reintentar se ve la carga, no el aviso anterior (correccion-4/H3).
    setResultado({ estado: "cargando" });
    setIntentos((n) => n + 1);
  };

  const viaje: SeguimientoPublico | undefined =
    resultado.estado === "listo" ? resultado.viaje : undefined;
  // Ruta, Cita y estado salen del tramo en curso del contrato (R7 enmendado);
  // lo inferido de los horarios queda solo como respaldo si el contrato no
  // trae ninguno (correccion-4/H2).
  const tramoEnCursoPublico = viaje
    ? (viaje.tramos.find((t) => t.tramo_numero === viaje.tramo_en_curso) ??
      tramoPublicoEnCurso(viaje.tramos))
    : undefined;
  const estadoChip = viaje
    ? viaje.estado === "en_curso" && !viaje.con_retraso
      ? // R10 enmendado: quien recibe el enlace no puede hacer nada con el dato
        // de GPS; un viaje en curso sin retraso dice lo mismo que su
        // marcador en el mapa («En tiempo», 4c/3), nunca «Sin GPS».
        { tono: "ok" as const, icono: Check, texto: "En tiempo" }
      : estadoViaje(
          {
            estado: (["planificado", "en_curso", "completado", "cancelado"].includes(viaje.estado)
              ? viaje.estado
              : "planificado") as EstadoDeViaje,
            con_retraso: viaje.con_retraso,
          },
          { salida_patio_real: tramoEnCursoPublico?.horarios?.salida_patio_real ?? null },
          new Date(),
        )
    : null;
  const conHorarios = Boolean(viaje?.tramos[0]?.horarios);
  const citaCarga = tramoEnCursoPublico?.horarios?.cita_carga ?? null;

  return (
    <>
      <title>Seguimiento del viaje</title>
      <meta name="robots" content="noindex, nofollow" />
      <meta name="referrer" content="no-referrer" />
      <PantallaDePaso>
        {resultado.estado === "cargando" ? (
          <Esqueleto etiqueta="Cargando el seguimiento" className="min-h-64" />
        ) : resultado.estado === "no_encontrado" ? (
          <Empty>
            <h1 className="text-titulo-pagina font-medium text-texto">
              Este enlace venció o no está disponible.
            </h1>
          </Empty>
        ) : resultado.estado === "limite" ? (
          <div className="flex min-w-0 flex-col gap-4">
            <h1 className="text-titulo-pagina font-medium text-texto wrap-anywhere">
              Demasiadas solicitudes
            </h1>
            <Aviso
              tono="error"
              acciones={
                <Boton variante="borde" disabled={restante > 0} onClick={reintentar}>
                  {restante > 0 ? `Reintentar en ${restante} s` : "Reintentar"}
                </Boton>
              }
            >
              Espera un minuto y vuelve a intentarlo.
            </Aviso>
          </div>
        ) : resultado.estado === "error" ? (
          <div className="flex min-w-0 flex-col gap-4">
            <h1 className="text-titulo-pagina font-medium text-texto wrap-anywhere">
              No se pudo cargar el seguimiento
            </h1>
            <Aviso
              tono="error"
              acciones={
                <Boton variante="borde" onClick={reintentar}>
                  Reintentar
                </Boton>
              }
            >
              Revisa tu conexión y vuelve a intentarlo.
            </Aviso>
          </div>
        ) : viaje && estadoChip ? (
          <div className="flex min-w-0 flex-col gap-5">
            <div className="flex min-w-0 flex-col gap-2">
              <div className="flex flex-wrap items-start justify-between gap-2">
                <h1
                  ref={encabezadoRef}
                  tabIndex={-1}
                  className="min-w-0 text-titulo-pagina font-medium text-texto wrap-anywhere focus-visible:foco"
                >
                  {rutaDe(tramoEnCursoPublico ?? { tramo_numero: 1 })}
                </h1>
                <ChipEstado tono={estadoChip.tono} icono={estadoChip.icono}>
                  {estadoChip.texto}
                </ChipEstado>
              </div>
              <div className="flex flex-wrap items-start justify-between gap-2">
                <p className="text-cuerpo-chico text-texto-2 wrap-anywhere">
                  {viaje.folio} · {viaje.economico}
                </p>
                {citaCarga ? (
                  <p className="flex items-center gap-2">
                    <span className="text-cuerpo-chico text-texto-2">Cita</span>{" "}
                    <span className="text-hora tabular-nums">{hora(citaCarga)}</span>
                  </p>
                ) : null}
              </div>
              {viaje.operador?.trim() ? (
                <p className="flex min-w-0 items-center gap-2 text-cuerpo-chico text-texto-2">
                  <Avatar nombre={viaje.operador} decorativo />
                  <span className="min-w-0 wrap-anywhere">{viaje.operador}</span>
                </p>
              ) : null}
            </div>

            {(() => {
              const mapa = (viaje as ViajeConMapa).mapa ?? null;
              // Privacidad (R12): el mapa solo existe con permiso y el viaje
              // en curso; sin el dato del contrato queda el estado vacío.
              if (!viaje.mostrar_mapa || viaje.estado !== "en_curso") return null;
              if (!mapa) return <Vacio>El mapa en vivo todavía no está disponible.</Vacio>;
              const etaTexto = mapa.eta ? `ETA ${textoEta(mapa.eta, new Date())}` : null;
              const kmTexto =
                mapa.km_restantes != null ? `${kilometros(mapa.km_restantes)} km restantes` : null;
              return (
                <div>
                  <section aria-label="Mapa del viaje" className="flex min-w-0 flex-col gap-3">
                    <Suspense
                      fallback={
                        <Esqueleto etiqueta="Cargando el mapa del viaje" className="min-h-72" />
                      }
                    >
                      <MapaTracker
                        etiqueta="Mapa interactivo"
                        altura="320px"
                        marcadores={
                          mapa.gps
                            ? [
                                {
                                  id: viaje.folio,
                                  economico: viaje.economico,
                                  estadoTexto: viaje.con_retraso ? "Con retraso" : "En tiempo",
                                  tono: viaje.con_retraso ? "retraso" : "ok",
                                  lat: mapa.gps.lat,
                                  lng: mapa.gps.lng,
                                },
                              ]
                            : []
                        }
                        paradas={mapa.paradas}
                        geocodificado={mapa.geocodificado}
                        conRetraso={viaje.con_retraso}
                        sinEstadoSinGps
                      />
                    </Suspense>
                    {etaTexto || kmTexto ? (
                      <p className="text-cuerpo-chico text-texto-2 tabular-nums">
                        {[etaTexto, kmTexto].filter(Boolean).join(" · ")}
                      </p>
                    ) : null}
                  </section>
                </div>
              );
            })()}

            {conHorarios ? (
              <TablaProgramadoVsReal
                tramos={viaje.tramos.map(aTramoDeTabla)}
                tramo={tramoElegido ?? viaje.tramo_en_curso ?? undefined}
                alCambiar={setTramoElegido}
                ocultarMonitorista
                apiladaEnMovil
              />
            ) : (
              <ul className="flex min-w-0 flex-col gap-2" aria-label="Ruta por tramo">
                {viaje.tramos.map((tramo) => (
                  <li key={tramo.tramo_numero} className="text-cuerpo text-texto wrap-anywhere">
                    Tramo {tramo.tramo_numero}: {rutaPorTramo(tramo)}
                  </li>
                ))}
              </ul>
            )}
          </div>
        ) : null}
      </PantallaDePaso>
    </>
  );
}
