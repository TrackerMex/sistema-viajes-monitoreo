// R31. El folio sirve para buscar. Solo el detalle del id elegido determina
// los tramos disponibles y la versión que usará RegistrarIncidencia.
import { useQuery } from "@tanstack/react-query";
import { Plus } from "lucide-react";
import { useLayoutEffect, useRef, useState } from "react";
import { useViajesPaginados } from "../api/viajes";
import type { ClienteApi } from "../auth/api";
import { fechaDeInicio } from "../dominio/fechas";
import { rutaDeTramo, tramoEnCurso, type Viaje } from "../dominio/viajes";
import { Boton } from "./Boton";
import { Campo } from "./Campo";
import { Dialogo } from "./Dialogo";
import { ErrorDeConsulta } from "./ErrorDeConsulta";
import { Esqueleto } from "./Esqueleto";
import { ListaViajesPaginada } from "./ListaViajesPaginada";
import { RegistrarIncidencia } from "./RegistrarIncidencia";
import { Vacio } from "./Vacio";

function referencia(viaje: Viaje) {
  const fin =
    viaje.fecha_fin && viaje.fecha_fin !== viaje.fecha_inicio
      ? " – " + fechaDeInicio(viaje.fecha_fin)
      : "";
  return [
    viaje.folio,
    viaje.cliente_nombre,
    viaje.economico,
    fechaDeInicio(viaje.fecha_inicio) + fin,
  ].join(" · ");
}

function Resultados({
  api,
  q,
  elegir,
  limpiar,
}: {
  api: ClienteApi;
  q: string;
  elegir: (id: number) => void;
  limpiar: () => void;
}) {
  const busqueda = { filtro: "activos", ...(q ? { q } : {}) } as const;
  const lista = useViajesPaginados(api, busqueda);
  if (!q && lista.consulta.isSuccess && !lista.viajes.length)
    return <Vacio>No hay viajes activos.</Vacio>;
  return (
    <ListaViajesPaginada lista={lista} busqueda={busqueda} limpiar={limpiar}>
      <ul aria-label="Viajes activos" className="min-w-0 divide-y divide-separador">
        {lista.viajes.map((viaje) => {
          const referenciaTramo = tramoEnCurso(viaje.tramos);
          return (
            <li key={viaje.id}>
              <Boton
                variante="texto"
                className="w-full flex-col items-start gap-1 text-left"
                onClick={() => elegir(viaje.id)}
              >
                <span className="max-w-full text-texto">{referencia(viaje)}</span>
                {referenciaTramo ? (
                  <span className="max-w-full font-normal">
                    Tramo {referenciaTramo.tramo_numero} · {rutaDeTramo(referenciaTramo)}
                  </span>
                ) : null}
              </Boton>
            </li>
          );
        })}
      </ul>
    </ListaViajesPaginada>
  );
}

function ElegirTramo({ api, id }: { api: ClienteApi; id: number }) {
  const [tramoId, seleccionar] = useState("");
  const detalle = useQuery({
    queryKey: ["viaje", id],
    retry: false,
    refetchOnMount: "always",
    refetchOnWindowFocus: false,
    queryFn: async ({ signal }) => {
      const { data } = await api.GET("/api/v2/viajes/{id}", {
        params: { path: { id: String(id) } },
        signal,
      });
      if (data?.viaje?.id !== id || !data.viaje.version)
        throw new Error("Respuesta de viaje incompleta.");
      return data.viaje;
    },
  });
  if (detalle.isError)
    return (
      <ErrorDeConsulta
        error={detalle.error}
        mensaje="No se pudo cargar el viaje."
        reintentar={() => void detalle.refetch()}
      />
    );
  if (detalle.isPending || !detalle.isFetchedAfterMount)
    return <Esqueleto etiqueta="Cargando el viaje" className="min-h-24" />;
  const viaje = detalle.data;
  const abiertos =
    viaje.estado === "planificado" || viaje.estado === "en_curso"
      ? (viaje.tramos ?? []).filter(
          (t) => t.viaje_id === id && (t.estado === "pendiente" || t.estado === "en_curso"),
        )
      : [];
  const tramo = abiertos.find((t) => String(t.id) === tramoId);
  return (
    <>
      <p className="text-cuerpo-chico text-texto-2 wrap-break-word">{referencia(viaje)}</p>
      {abiertos.length ? (
        <Campo
          tipo="seleccion"
          etiqueta="Tramo"
          value={tramoId}
          onChange={(e) => seleccionar(e.target.value)}
        >
          <option value="">Elige un tramo</option>
          {abiertos.map((t) => (
            <option key={t.id} value={t.id}>
              Tramo {t.tramo_numero} · {rutaDeTramo(t)}
            </option>
          ))}
        </Campo>
      ) : (
        <Vacio>No hay tramos abiertos en este viaje.</Vacio>
      )}
      {tramo && viaje.version ? (
        <>
          <p className="text-cuerpo-chico text-texto-2 wrap-break-word">{rutaDeTramo(tramo)}</p>
          <RegistrarIncidencia
            key={tramo.id}
            api={api}
            viaje={viaje}
            tramo={tramo}
            version={viaje.version}
          />
        </>
      ) : null}
    </>
  );
}

export function ElegirViajeIncidencia({
  api,
  deshabilitado,
}: {
  api: ClienteApi;
  deshabilitado: boolean;
}) {
  const [abierto, abrir] = useState(false);
  const [texto, escribir] = useState("");
  const [id, elegir] = useState<number | null>(null);
  const boton = useRef<HTMLButtonElement>(null);
  const campo = useRef<HTMLInputElement>(null);
  const cambiar = useRef<HTMLButtonElement>(null);
  // Mover el foco cuando React ya montó los controles del paso elegido.
  // Una petición de animación desde el clic puede preceder a ese montaje.
  useLayoutEffect(() => {
    if (abierto) (id === null ? campo.current : cambiar.current)?.focus();
  }, [id, abierto]);
  const q = texto.trim();
  const invalido = /\p{Cc}/u.test(texto);
  return (
    <>
      <Boton
        variante="negro"
        icono={Plus}
        aria-haspopup="dialog"
        ref={boton}
        disabled={deshabilitado}
        onClick={() => abrir(true)}
      >
        Nueva incidencia
      </Boton>
      <Dialogo
        titulo="Elegir viaje y tramo"
        abierto={abierto}
        alCambiar={(valor) => {
          abrir(valor);
          if (!valor) {
            escribir("");
            elegir(null);
          }
        }}
        devolverFoco={boton}
        focoInicial={campo}
      >
        {id === null ? (
          <>
            <Campo
              tipo="busqueda"
              ref={campo}
              etiqueta="Buscar por folio"
              autoComplete="off"
              maxLength={100}
              value={texto}
              {...(invalido
                ? { error: "Escribe el folio sin tabulaciones ni saltos de línea." }
                : {})}
              onChange={(e) => escribir(e.target.value)}
            />
            {!invalido && (
              <Resultados
                api={api}
                q={q}
                elegir={elegir}
                limpiar={() => {
                  escribir("");
                  campo.current?.focus();
                }}
              />
            )}
          </>
        ) : (
          <>
            <Boton
              ref={cambiar}
              variante="texto"
              className="self-start"
              onClick={() => elegir(null)}
            >
              Cambiar viaje
            </Boton>
            <ElegirTramo api={api} id={id} />
          </>
        )}
      </Dialogo>
    </>
  );
}
