import { estadoViaje } from "../dominio/estados";
import { hora, hoyEnCdmx } from "../dominio/fechas";
import { minutosDelDia, tramoEnCurso, type Viaje } from "../dominio/viajes";
import type { UnidadSeguimientoVivo } from "../api/mapa";
import { estadoEnVivo } from "../dominio/estadoEnVivo";
import { textoEta } from "../dominio/fechas";
import { kilometros } from "../dominio/kilometros";
import { cn } from "../utils";
import { Avatar } from "./Avatar";
import { ChipEstado } from "./ChipEstado";
import { EnlaceBoton } from "./EnlaceBoton";
import { Tarjeta } from "./Tarjeta";

const colores = {
  ok: "bg-ok text-blanco",
  neutro: "bg-neutro text-blanco",
  programado: "bg-acento text-blanco",
  retraso: "bg-retraso text-blanco",
  riesgo: "bg-riesgo text-blanco",
};
const posicion = (minutos: number) => Math.max(0, Math.min(100, ((minutos - 360) / 720) * 100));
function Barra({
  viaje,
  ahora,
  unidad,
  alertasActivas,
}: {
  viaje: Viaje;
  ahora: Date;
  unidad?: UnidadSeguimientoVivo | undefined;
  alertasActivas?: number | undefined;
}) {
  const tramo = tramoEnCurso(viaje.tramos);
  const estado = estadoViaje(viaje, tramo, ahora, undefined, 30, alertasActivas ?? 0);
  const hoy = hoyEnCdmx(ahora);
  function porcentaje(valor: string) {
    const dia = hoyEnCdmx(new Date(valor));
    if (dia < hoy) return 0;
    if (dia > hoy) return 100;
    return posicion(minutosDelDia(valor));
  }
  const salida = tramo?.salida_patio_real;
  const fin = tramo?.descarga_real ?? tramo?.salida_carga_real ?? tramo?.cita_carga_real;
  const inicioPlan = tramo?.salida_patio ?? viaje.primera_salida;
  const finPlan = tramo?.descarga_programada ?? viaje.ultima_descarga;
  const inicio = inicioPlan && finPlan ? porcentaje(inicioPlan) : 0;
  const ancho = finPlan && inicioPlan ? porcentaje(finPlan) - inicio : 0;
  const estilo = colores[estado.tono];
  return (
    <div className="grid min-w-0 items-center gap-2 @lg:grid-cols-5 @3xl:grid-cols-4">
      <div className="flex min-w-0 items-start gap-2 @lg:col-span-2 @3xl:col-span-1">
        <Avatar nombre={viaje.operador ?? ""} decorativo />
        <div className="min-w-0 text-cuerpo-chico">
          <p className="font-medium">{viaje.operador || "Sin operador asignado"}</p>
          <p className="text-texto-2">{viaje.economico}</p>
          {unidad?.gps &&
          estadoEnVivo(unidad.gps, unidad.con_retraso, ahora).texto === "Sin GPS" ? (
            <p className="text-texto-2 tabular-nums">
              Sin GPS · Último reporte {hora(unidad.gps.ts)}
            </p>
          ) : unidad?.eta || unidad?.km_restantes != null ? (
            <p className="text-texto-2 tabular-nums">
              {unidad.eta ? `ETA ${textoEta(unidad.eta, ahora)}` : null}
              {unidad.eta && unidad.km_restantes != null ? " · " : null}
              {unidad.km_restantes != null
                ? `${kilometros(unidad.km_restantes)} km restantes`
                : null}
            </p>
          ) : null}
          <ChipEstado tono={estado.tono} icono={estado.icono}>
            {estado.texto}
          </ChipEstado>
        </div>
      </div>
      <div className="flex min-w-0 flex-col gap-1 @lg:col-span-3">
        {salida && fin && porcentaje(fin) > porcentaje(salida) && (
          <div
            className="h-3 rounded-pildora border border-borde-control bg-control"
            style={{
              marginLeft: porcentaje(salida) + "%",
              width: porcentaje(fin) - porcentaje(salida) + "%",
            }}
          >
            <span className="sr-only">
              Real de {hora(salida)} a {hora(fin)}
            </span>
          </div>
        )}
        {ancho > 0 && inicioPlan && finPlan ? (
          <div
            className={cn("rounded-chip text-cuerpo-chico font-medium", estilo)}
            style={{ marginLeft: inicio + "%", width: ancho + "%" }}
          >
            <span className="sr-only">
              Programado de {hora(inicioPlan)} a {hora(finPlan)}
            </span>
            {ancho >= 15 ? (
              <p className="px-1 py-1 text-center">{viaje.folio}</p>
            ) : (
              <div className="h-3" />
            )}
          </div>
        ) : null}
        {/* Si el intervalo apenas toca el eje el folio sale debajo, sin falsear su duración. */}
        {ancho < 15 && (
          <span
            className={cn(
              "w-fit max-w-full rounded-chip px-2 py-1 text-cuerpo-chico font-medium",
              estilo,
            )}
          >
            {viaje.folio}
          </span>
        )}
      </div>
    </div>
  );
}

interface PropsDeCronograma {
  viajes: Viaje[];
  ahora: Date;
  titulo: string;
  enlace: { a: string; texto: string };
  /** Unidades en vivo para pintar ETA/km por viaje (R12); opcional. */
  unidades?: readonly UnidadSeguimientoVivo[] | undefined;
  /** Alertas activas por viaje (motor-reglas, R16); sin resumen, 0. */
  resumen?: Record<string, { activas: number }> | undefined;
}
export function CronogramaOperadores({
  viajes,
  ahora,
  titulo,
  enlace,
  unidades,
  resumen,
}: PropsDeCronograma) {
  const minuto = minutosDelDia(ahora);
  return (
    <Tarjeta aria-label={titulo} className="@container wrap-break-word">
      <header className="flex flex-wrap items-center justify-between gap-2">
        <h2 className="text-titulo-tarjeta">{titulo}</h2>
        <EnlaceBoton variante="borde" to={enlace.a}>
          {enlace.texto}
        </EnlaceBoton>
      </header>
      <div className="grid grid-cols-1 @lg:grid-cols-5 @3xl:grid-cols-4 @lg:gap-2">
        <div className="relative flex justify-between pt-8 text-etiqueta text-texto-2 tabular-nums @lg:col-span-3 @lg:col-start-3 @3xl:col-start-2">
          {["06:00", "09:00", "12:00", "15:00", "18:00"].map((t) => (
            <span key={t}>{t}</span>
          ))}
          <span
            className="absolute top-0 rounded-pildora bg-acento px-2 py-1 text-blanco"
            style={{
              left: posicion(minuto) + "%",
              transform: "translateX(-" + posicion(minuto) + "%)",
            }}
          >
            ahora
          </span>
        </div>
      </div>
      {viajes.map((v) => (
        <Barra
          key={v.id}
          viaje={v}
          ahora={ahora}
          unidad={unidades?.find((u) => u.viaje_id === v.id)}
          alertasActivas={resumen?.[String(v.id)]?.activas}
        />
      ))}
    </Tarjeta>
  );
}
