import { useQuery } from "@tanstack/react-query";
import { Link } from "@tanstack/react-router";
import { Search } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import type { ClienteApi } from "../auth/api";
import { estadoViaje } from "../dominio/estados";
import { tramoEnCurso, rutaDeTramo } from "../dominio/viajes";
import { Campo } from "./Campo";
import { ChipEstado } from "./ChipEstado";
import { Dialogo } from "./Dialogo";
import { ErrorDeConsulta } from "./ErrorDeConsulta";
import { Esqueleto } from "./Esqueleto";
import { Vacio } from "./Vacio";

export function BuscadorViajes({ api, ahora }: { api: ClienteApi; ahora: Date }) {
  const [abierto, abrir] = useState(false);
  const [texto, escribir] = useState("");
  const boton = useRef<HTMLButtonElement>(null);
  const campo = useRef<HTMLInputElement>(null);
  const q = texto.trim();
  const valido = !!q && Array.from(q).length <= 100 && !/\p{Cc}/u.test(q);
  useEffect(() => {
    function atajo(evento: KeyboardEvent) {
      if (
        (evento.ctrlKey || evento.metaKey) &&
        evento.key.toLowerCase() === "k" &&
        !evento.defaultPrevented
      ) {
        evento.preventDefault();
        if (!document.querySelector('[role="dialog"]')) abrir(true);
        campo.current?.focus();
      }
    }
    document.addEventListener("keydown", atajo);
    return () => document.removeEventListener("keydown", atajo);
  }, []);
  const resultado = useQuery({
    queryKey: ["viajes", "busqueda", q],
    enabled: abierto && valido,
    retry: false,
    gcTime: 0,
    queryFn: async ({ signal }) => {
      const { data } = await api.GET("/api/v2/viajes", {
        params: { query: { q, limite: 10, con_tramos: true } },
        signal,
      });
      if (!data) throw new Error("Respuesta de viajes incompleta.");
      return data.viajes.slice(0, 10);
    },
  });
  return (
    <>
      <button
        ref={boton}
        type="button"
        aria-label="Buscar viaje, unidad…"
        aria-keyshortcuts="Control+k Meta+k"
        aria-haspopup="dialog"
        onClick={() => abrir(true)}
        className="flex min-h-11 w-full items-center gap-2 rounded-pildora border border-borde-control bg-control px-4 text-cuerpo-chico text-texto-2 hover:bg-tarjeta-acento focus-visible:foco lg:w-auto"
      >
        <Search className="size-4 shrink-0" aria-hidden="true" />
        Buscar viaje, unidad…{" "}
        <kbd
          aria-hidden="true"
          className="ml-auto rounded-campo bg-fondo px-2 py-1 font-sans text-etiqueta"
        >
          Ctrl K / ⌘K
        </kbd>
      </button>
      <Dialogo
        abierto={abierto}
        alCambiar={(valor) => {
          abrir(valor);
          if (!valor) escribir("");
        }}
        titulo="Buscar viaje"
        devolverFoco={boton}
        focoInicial={campo}
      >
        <Campo
          tipo="busqueda"
          name="q"
          autoComplete="off"
          spellCheck={false}
          {...(q && !valido
            ? { error: "Usa hasta 100 caracteres sin tabulaciones ni saltos de línea." }
            : {})}
          ref={campo}
          etiqueta="Buscar viaje, unidad…"
          etiquetaOculta
          placeholder="Buscar viaje, unidad…"
          value={texto}
          onChange={(e) => escribir(e.target.value)}
          maxLength={100}
        />
        {valido &&
          (resultado.isPending ? (
            <Esqueleto etiqueta="Buscando viajes" className="min-h-11" />
          ) : resultado.isError ? (
            <ErrorDeConsulta
              error={resultado.error}
              mensaje="No se pudieron buscar los viajes."
              reintentar={() => void resultado.refetch()}
            />
          ) : resultado.data.length ? (
            <ul className="divide-y divide-separador">
              {resultado.data.map((v) => {
                const tramo = tramoEnCurso(v.tramos);
                const estado = estadoViaje(v, tramo, ahora);
                return (
                  <li key={v.id}>
                    <Link
                      to={"/viajes/" + v.id}
                      className="flex min-h-11 flex-wrap items-center justify-between gap-2 rounded-campo p-2 hover:bg-control focus-visible:foco"
                    >
                      <div className="min-w-0">
                        <p className="font-medium">
                          {v.folio} · {v.economico}
                        </p>
                        <p className="text-cuerpo-chico text-texto-2">{rutaDeTramo(tramo)}</p>
                      </div>
                      <ChipEstado tono={estado.tono} icono={estado.icono}>
                        {estado.texto}
                      </ChipEstado>
                    </Link>
                  </li>
                );
              })}
            </ul>
          ) : (
            <Vacio>No se encontraron viajes.</Vacio>
          ))}
      </Dialogo>
    </>
  );
}
