import { Truck } from "lucide-react";
import { estadoTramo } from "../dominio/estados";
import { hora } from "../dominio/fechas";
import { diferenciaMinutos, type Tramo } from "../dominio/viajes";
import { cn } from "../utils";

function Diferencia({ minutos }: { minutos: number }) {
  return (
    <span className={minutos > 0 ? "font-semibold text-retraso" : "font-semibold text-ok"}>
      {minutos === 0 ? "a tiempo" : (minutos > 0 ? "+" : "−") + Math.abs(minutos) + " min"}
    </span>
  );
}

export function LineaAvance({ tramo, economico }: { tramo: Tramo; economico: string }) {
  const estado = estadoTramo(tramo);
  const base = [
    { nombre: "Salida de patio", plan: tramo.salida_patio, real: tramo.salida_patio_real },
    { nombre: "Cita de carga", plan: tramo.cita_carga, real: tramo.cita_carga_real },
    { nombre: "Salida de carga", plan: tramo.salida_carga, real: tramo.salida_carga_real },
    { nombre: "Descarga", plan: tramo.descarga_programada, real: tramo.descarga_real },
  ].filter((h) => h.plan || h.real);
  // El regreso a origen solo es hito si el tramo lo requiere; si lo requiere
  // y aún no tiene hora, se muestra como Pendiente (nunca se omite).
  const hitos = tramo.requiere_regreso_origen
    ? [
        ...base,
        {
          nombre: "Regreso a origen",
          plan: tramo.regreso_origen_programado,
          real: tramo.regreso_origen_real,
        },
      ]
    : base;
  if (!hitos.length) return <p>Sin horarios registrados.</p>;
  const ultimo = Math.max(
    0,
    hitos.findLastIndex((h) => h.real),
  );
  return (
    <div className="mt-auto flex flex-col gap-2">
      <div className="flex items-center gap-2 text-cuerpo-chico font-medium">
        <span>{economico}</span>
        <span
          className={cn(
            "flex items-center gap-1",
            tramo.con_retraso ? "text-retraso" : "text-texto-2",
          )}
        >
          <estado.icono aria-hidden="true" className="size-4 shrink-0" />
          {estado.texto}
        </span>
      </div>
      <ol className="flex flex-col sm:flex-row sm:gap-0">
        {hitos.map(({ nombre, plan, real }, i) => {
          const fecha = real || plan;
          const meta = i === hitos.length - 1;
          return (
            <li
              key={nombre}
              className="flex min-w-0 flex-1 items-center gap-2 text-cuerpo-chico sm:flex-col sm:items-start"
            >
              <div className="relative flex min-h-11 w-11 shrink-0 items-center justify-center self-stretch sm:w-full sm:justify-start">
                {!meta && (
                  <span
                    className={cn(
                      "absolute top-1/2 left-1/2 h-full border-l-2 sm:left-5 sm:h-auto sm:w-full sm:border-t-2 sm:border-l-0",
                      i < ultimo
                        ? "border-texto"
                        : i === ultimo && tramo.con_retraso
                          ? "border-retraso"
                          : "border-dotted border-acento",
                    )}
                  />
                )}
                <div
                  className={cn(
                    "relative grid size-11 place-items-center",
                    meta && "rounded-pildora ring-2 ring-acento ring-inset",
                  )}
                >
                  {i === ultimo ? (
                    <span className="grid size-8 place-items-center rounded-pildora bg-negro text-blanco">
                      <Truck
                        className="size-5"
                        aria-label={"Unidad " + economico + ", " + estado.texto}
                      />
                    </span>
                  ) : (
                    <span
                      className={cn("size-3 rounded-pildora", real ? "bg-texto" : "bg-acento")}
                    />
                  )}
                </div>
              </div>
              <div className="flex min-w-0 flex-col pr-2">
                <span>
                  {nombre} ·{" "}
                  {fecha ? `${real ? "real" : "programada"} ${hora(fecha)}` : "Pendiente"}
                </span>
                {real && plan && <Diferencia minutos={diferenciaMinutos(plan, real)} />}
              </div>
            </li>
          );
        })}
      </ol>
    </div>
  );
}
