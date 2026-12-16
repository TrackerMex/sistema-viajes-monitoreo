// migracion-administracion, R4, R21 y R24: resumen de Administración con
// totales y listas de recientes. Solo presenta los datos que le entrega la ruta.
import { Ban, Check } from "lucide-react";

import type { ResumenAdmin } from "../../api/administracion";
import { textoRol } from "../../dominio/administracion";
import { formatearFechaHora } from "../../dominio/fechas";
import { ChipEstado } from "../ChipEstado";
import { Tarjeta } from "../Tarjeta";

function Estado({ activo }: { activo: boolean }) {
  return activo ? (
    <ChipEstado tono="ok" icono={Check}>
      Activo
    </ChipEstado>
  ) : (
    <ChipEstado tono="neutro" icono={Ban}>
      Inactivo
    </ChipEstado>
  );
}

export function Resumen({ datos }: { datos: ResumenAdmin }) {
  const totales: { etiqueta: string; valor: number }[] = [
    { etiqueta: "Clientes activos", valor: datos.clientes_activos },
    { etiqueta: "Usuarios activos", valor: datos.usuarios_activos },
    { etiqueta: "Unidades activas", valor: datos.unidades_activas },
    { etiqueta: "Despachos hoy", valor: datos.despachos_hoy },
  ];

  return (
    <div className="flex min-w-0 flex-col gap-6">
      <section aria-label="Totales de administración">
        <div className="grid min-w-0 grid-cols-2 gap-4 lg:grid-cols-4">
          {totales.map((total) => (
            <Tarjeta key={total.etiqueta} tono="hoja" className="flex flex-col gap-1">
              <p className="text-etiqueta text-texto-tenue uppercase wrap-break-word">
                {total.etiqueta}
              </p>
              <p className="text-kpi font-medium text-texto tabular-nums">{total.valor}</p>
            </Tarjeta>
          ))}
        </div>
      </section>

      <div className="grid min-w-0 grid-cols-1 gap-4 lg:grid-cols-2">
        <Tarjeta como="section" tono="hoja" className="flex min-w-0 flex-col gap-3">
          <h2 className="text-seccion font-semibold text-texto">Clientes recientes</h2>
          {datos.clientes_recientes.length === 0 ? (
            <p className="text-cuerpo-chico text-texto-2">Aún no hay clientes recientes.</p>
          ) : (
            <ul className="flex min-w-0 flex-col gap-3">
              {datos.clientes_recientes.map((clienteReciente) => (
                <li
                  key={clienteReciente.id}
                  className="flex min-w-0 flex-wrap items-start justify-between gap-2 border-b border-separador pb-3 last:border-b-0 last:pb-0"
                >
                  <div className="min-w-0">
                    <p className="text-cuerpo font-medium text-texto wrap-break-word">
                      {clienteReciente.nombre}
                    </p>
                    <p className="text-cuerpo-chico text-texto-tenue tabular-nums">
                      Alta: {formatearFechaHora(clienteReciente.created_at)}
                    </p>
                  </div>
                  <Estado activo={clienteReciente.activo} />
                </li>
              ))}
            </ul>
          )}
        </Tarjeta>

        <Tarjeta como="section" tono="hoja" className="flex min-w-0 flex-col gap-3">
          <h2 className="text-seccion font-semibold text-texto">Usuarios recientes</h2>
          {datos.usuarios_recientes.length === 0 ? (
            <p className="text-cuerpo-chico text-texto-2">Aún no hay usuarios recientes.</p>
          ) : (
            <ul className="flex min-w-0 flex-col gap-3">
              {datos.usuarios_recientes.map((usuarioReciente) => (
                <li
                  key={usuarioReciente.id}
                  className="flex min-w-0 flex-wrap items-start justify-between gap-2 border-b border-separador pb-3 last:border-b-0 last:pb-0"
                >
                  <div className="min-w-0">
                    <p className="text-cuerpo font-medium text-texto wrap-break-word">
                      {usuarioReciente.nombre}
                    </p>
                    <p className="text-cuerpo-chico text-texto-2 wrap-break-word">
                      {usuarioReciente.correo}
                    </p>
                    <p className="text-cuerpo-chico text-texto-2 wrap-break-word">
                      {textoRol(usuarioReciente.rol)}
                    </p>
                    <p className="text-cuerpo-chico text-texto-tenue tabular-nums">
                      Alta: {formatearFechaHora(usuarioReciente.created_at)}
                    </p>
                  </div>
                  <Estado activo={usuarioReciente.activo} />
                </li>
              ))}
            </ul>
          )}
        </Tarjeta>
      </div>
    </div>
  );
}
