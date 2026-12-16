import { ArrowUpRight, Clock3, Route, TriangleAlert } from "lucide-react";
import { conteo, type KpisDeHoy } from "../dominio/viajes";
import { hora } from "../dominio/fechas";
import { Aviso } from "./Aviso";
import { EnlaceBoton } from "./EnlaceBoton";
import { Tarjeta } from "./Tarjeta";

export function PanelOperativo({ datos, recibido }: { datos: KpisDeHoy; recibido: Date }) {
  return (
    <Tarjeta tono="acento" aria-label="Resumen de hoy" className="justify-between">
      <header className="flex flex-wrap items-center justify-between gap-2">
        <h2 className="text-titulo-tarjeta">Resumen de hoy</h2>
        <time dateTime={recibido.toISOString()} className="text-cuerpo-chico text-texto-2">
          {hora(recibido)} h
        </time>
      </header>
      <ul className="divide-y divide-acento-borde">
        {(
          [
            [Clock3, conteo(datos.viajes.en_curso_con_retraso, "viaje") + " con retraso en curso"],
            [
              TriangleAlert,
              conteo(datos.incidencias.total, "incidencia") +
                " (" +
                conteo(datos.incidencias.alta, "alta") +
                ")",
            ],
            [Route, conteo(datos.tramos_en_curso, "tramo") + " en curso"],
          ] as const
        ).map(([Icono, texto]) => (
          <li key={texto} className="flex items-center gap-3 py-4 font-medium">
            <Icono aria-hidden="true" className="size-5 shrink-0" />
            {texto}
          </li>
        ))}
      </ul>
      <Aviso tono="info">Las acciones propuestas llegan con el motor de reglas.</Aviso>
      <EnlaceBoton to={"/despacho" as string} icono={ArrowUpRight}>
        Abrir despacho
      </EnlaceBoton>
    </Tarjeta>
  );
}
