// R54: buscador de ruta frecuente con espera de 300 ms entre teclas, lista
// de hasta 10 resultados y «Ocultar ruta» por resultado. La consulta va por
// clave de TanStack Query: gana la última captura, no la última respuesta.
import { useQuery } from "@tanstack/react-query";
import { EyeOff } from "lucide-react";
import { useEffect, useState } from "react";

import { Boton } from "../../../lib/ui/Boton";
import { Campo } from "../../../lib/ui/Campo";
import type { RutaFrecuente } from "./apiPlanificar";

export function etiquetaDeRuta(ruta: RutaFrecuente): string {
  const etiqueta = ruta.etiqueta?.trim();
  if (etiqueta) return etiqueta;
  const origen = ruta.origen?.trim() ?? "";
  const destino = ruta.destino?.trim() ?? "";
  return origen && destino ? `${origen} → ${destino}` : (ruta.ruta?.trim() ?? "Ruta guardada");
}

interface Props {
  etiqueta: string;
  clienteId: number;
  deshabilitado?: boolean;
  /** Solo lectura (R59/REV-I): «Ocultar la ruta» es escritura y se deshabilita. */
  soloLectura?: boolean | undefined;
  alBuscar: (q: string, signal?: AbortSignal) => Promise<RutaFrecuente[]>;
  alElegir: (ruta: RutaFrecuente) => void;
  alOcultar: (ruta: RutaFrecuente) => Promise<void> | void;
}

const TEXTO_SOLO_LECTURA =
  "No se pueden guardar cambios: la aplicación está en modo de solo lectura.";

export function BuscadorRutaFrecuente({
  etiqueta,
  clienteId,
  deshabilitado = false,
  soloLectura = false,
  alBuscar,
  alElegir,
  alOcultar,
}: Props) {
  const [texto, setTexto] = useState("");
  const [confirmada, setConfirmada] = useState("");
  const [abierto, setAbierto] = useState(false);
  const [ocultas, setOcultas] = useState<ReadonlySet<string>>(new Set());
  const [errorOcultar, setErrorOcultar] = useState<string | null>(null);

  // REV-H/8: al cambiar de cliente el buscador empieza de cero (texto y
  // rutas ocultas eran del cliente anterior).
  useEffect(() => {
    setTexto("");
    setConfirmada("");
    setAbierto(false);
    setOcultas(new Set());
    setErrorOcultar(null);
  }, [clienteId]);

  useEffect(() => {
    if (deshabilitado) return;
    const temporizador = setTimeout(() => setConfirmada(texto.trim()), 300);
    return () => clearTimeout(temporizador);
  }, [texto, deshabilitado]);

  const consulta = useQuery({
    queryKey: ["planificar", "rutas-frecuentes", clienteId, confirmada],
    enabled: !deshabilitado && clienteId > 0 && (abierto || confirmada !== ""),
    queryFn: async ({ signal }) => alBuscar(confirmada, signal),
  });

  const elegir = (ruta: RutaFrecuente) => {
    alElegir(ruta);
    setAbierto(false);
  };

  const cargandoRutas = texto.trim() !== confirmada || consulta.isPending;
  const rutasVisibles =
    !cargandoRutas && !consulta.isError && consulta.data
      ? consulta.data.filter((ruta) => !ocultas.has(firma(ruta))).slice(0, 10)
      : [];

  return (
    <div className="flex min-w-0 flex-col gap-2">
      <Campo
        tipo="busqueda"
        etiqueta={etiqueta}
        name="ruta-frecuente"
        placeholder="Escribe para buscar una ruta guardada"
        autoComplete="off"
        spellCheck={false}
        disabled={deshabilitado}
        value={texto}
        onChange={(evento) => {
          setTexto(evento.target.value);
          setAbierto(true);
        }}
        onFocus={() => setAbierto(true)}
      />
      {soloLectura ? (
        <p className="px-2 text-cuerpo-chico text-texto-tenue">{TEXTO_SOLO_LECTURA}</p>
      ) : null}
      {errorOcultar ? <p className="px-2 text-cuerpo-chico text-retraso">{errorOcultar}</p> : null}
      <output className="sr-only">
        {abierto && !deshabilitado
          ? cargandoRutas
            ? "Cargando rutas…"
            : consulta.isError
              ? "Error al cargar las rutas guardadas."
              : rutasVisibles.length > 0
                ? `${rutasVisibles.length} ${
                    rutasVisibles.length === 1 ? "ruta guardada" : "rutas guardadas"
                  }`
                : "Sin coincidencias."
          : ""}
      </output>
      {abierto && !deshabilitado ? (
        cargandoRutas ? (
          <p className="px-2 text-cuerpo-chico text-texto-tenue">Buscando rutas…</p>
        ) : consulta.isError ? (
          <p className="px-2 text-cuerpo-chico text-retraso">
            No se pudieron cargar las rutas guardadas.
          </p>
        ) : rutasVisibles.length > 0 ? (
          <ul className="flex min-w-0 flex-col gap-1" aria-label="Rutas guardadas">
            {rutasVisibles.map((ruta) => {
              const titulo = etiquetaDeRuta(ruta);
              return (
                <li
                  key={firma(ruta)}
                  className="flex min-w-0 items-stretch gap-1 rounded-campo hover:bg-control"
                >
                  <button
                    type="button"
                    className="flex min-h-11 min-w-0 flex-1 flex-col justify-center rounded-campo px-3 py-2 text-left focus-visible:foco"
                    onClick={() => elegir(ruta)}
                  >
                    <span className="text-cuerpo text-texto break-words">{titulo}</span>
                    <span className="text-cuerpo-chico text-texto-tenue break-words">
                      {[ruta.lugar_carga?.trim(), `Usada ${ruta.veces_usada} veces`]
                        .filter(Boolean)
                        .join(" · ")}
                    </span>
                  </button>
                  <Boton
                    variante="texto"
                    icono={EyeOff}
                    etiqueta={`Ocultar la ruta ${titulo}`}
                    disabled={deshabilitado || soloLectura}
                    onClick={() => {
                      void (async () => {
                        try {
                          await alOcultar(ruta);
                          setOcultas((previas) => new Set(previas).add(firma(ruta)));
                        } catch {
                          setErrorOcultar("No se pudo ocultar la ruta. Vuelve a intentarlo.");
                        }
                      })();
                    }}
                  />
                </li>
              );
            })}
          </ul>
        ) : (
          <p className="px-2 text-cuerpo-chico text-texto-tenue">
            No hay rutas guardadas que coincidan. Escribe la ruta a mano.
          </p>
        )
      ) : null}
    </div>
  );
}

function firma(ruta: RutaFrecuente): string {
  return [ruta.origen, ruta.lugar_carga, ruta.destino]
    .map((parte) => (parte ?? "").trim().toLowerCase())
    .join("|");
}
