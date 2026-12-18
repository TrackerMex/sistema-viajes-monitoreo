import { useNavigate } from "@tanstack/react-router";
import { conteo, type KpisDeHoy } from "../dominio/viajes";

export function FilaKpis({
  datos,
  clientes,
  enRiesgo,
}: {
  datos: KpisDeHoy;
  clientes?: string | undefined;
  /** Total del filtro `en_riesgo` de la lista (motor-reglas, R16): el mismo
   * número que abre la lista, nunca uno calculado aquí. */
  enRiesgo?: number | undefined;
}) {
  const navegar = useNavigate();
  const { viajes, incidencias, fecha } = datos;
  const indicadores = [
    [
      "Viajes activos",
      viajes.activos,
      "en seguimiento hoy",
      { solo_activos: true },
      "Ver viajes activos",
    ],
    [
      "En ruta",
      viajes.en_curso,
      conteo(datos.tramos_en_curso, "tramo") + " en curso",
      { estado: "en_curso" },
      "Ver viajes en curso",
    ],
    [
      "Completados",
      viajes.completados,
      "entregas de hoy",
      { estado: "completado" },
      "Ver viajes completados",
    ],
    [
      "Con retraso",
      viajes.en_curso_con_retraso,
      "en curso hoy",
      { estado: "en_curso", con_retraso: true },
      "Ver viajes en curso con retraso",
    ],
    ["En riesgo", enRiesgo ?? 0, "con alerta activa", { en_riesgo: true }, "Ver viajes en riesgo"],
    [
      "Incidencias",
      incidencias.total,
      incidencias.alta ? conteo(incidencias.alta, "alta") : "de hoy",
      { con_incidencias: true },
      "Ver viajes con incidencias",
    ],
  ] as const;
  return (
    <section aria-label="Indicadores de hoy" className="grid grid-cols-3 gap-y-4 lg:grid-cols-6">
      {indicadores.map(([nombre, valor, contexto, filtro, accion]) => (
        <button
          key={nombre}
          type="button"
          aria-label={nombre + ": " + valor + " · " + accion + " de hoy"}
          onClick={() =>
            void navegar({
              href:
                "/despacho?" +
                new URLSearchParams({
                  ...(clientes ? { clientes } : {}),
                  desde: fecha,
                  hasta: fecha,
                  ...Object.fromEntries(Object.entries(filtro).map(([k, v]) => [k, String(v)])),
                }),
            })
          }
          className="flex min-h-11 min-w-0 flex-col gap-1 border-l border-separador px-2 text-left wrap-break-word first:border-l-0 hover:bg-control focus-visible:foco max-lg:nth-4:border-l-0 md:px-4 xl:px-6"
        >
          <span className="text-cuerpo-chico font-medium text-texto-2">{nombre}</span>
          <span className="text-kpi tabular-nums">{valor}</span>
          <span className="text-cuerpo-chico text-texto-tenue">{contexto}</span>
        </button>
      ))}
    </section>
  );
}
