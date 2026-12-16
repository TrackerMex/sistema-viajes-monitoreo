// La muestra del sistema visual (sistema-de-diseno, R35): cada componente de
// lib/ui en cada variante y estado, dentro de MarcoApp con siete destinos.
// Textos del dominio y ningún dato de operación inventado (folios, horas,
// KPIs): el único número es el del contador de ejemplo.
import {
  Ban,
  CalendarDays,
  Check,
  ChevronLeft,
  CircleCheck,
  Clock3,
  Search,
  Send,
  TriangleAlert,
  Warehouse,
  WifiOff,
} from "lucide-react";
import { useId, type ReactNode } from "react";

import { Aviso } from "../lib/ui/Aviso";
import { Avatar } from "../lib/ui/Avatar";
import { Boton, type VarianteBoton } from "../lib/ui/Boton";
import { Campo } from "../lib/ui/Campo";
import { ChipEstado } from "../lib/ui/ChipEstado";
import { EncabezadoPagina } from "../lib/ui/EncabezadoPagina";
import { EnlaceBoton } from "../lib/ui/EnlaceBoton";
import { Logo } from "../lib/ui/Logo";
import { MarcoApp } from "../lib/ui/MarcoApp";
import { Tarjeta } from "../lib/ui/Tarjeta";
import { DESTINOS_DE_MUESTRA } from "./destinos";

export const CLIENTE_LARGO = "Transportes y Logística del Bajío Norte, S.A. de C.V.";
export const USUARIO_DE_MUESTRA = "María Guadalupe de los Ángeles Hernández Villaseñor";

/** Cada variante con una acción de su tipo (docs/DISENO.md, «Botón»). */
const BOTONES: [VarianteBoton, string][] = [
  ["principal", "Compartir seguimiento"],
  ["negro", "Revisar"],
  ["borde", "Registrar incidencia"],
  ["texto", "Cancelar"],
  ["enlace", "Ver bitácora"],
  ["destructivo", "Descartar"],
];

function Seccion({ titulo, children }: { titulo: string; children: ReactNode }) {
  const id = useId();
  return (
    <Tarjeta tono="hoja" aria-labelledby={id}>
      <h2 id={id} className="text-seccion font-semibold text-texto">
        {titulo}
      </h2>
      {children}
    </Tarjeta>
  );
}

function Fila({ children }: { children: ReactNode }) {
  return <div className="flex flex-wrap items-center gap-3">{children}</div>;
}

const nada = () => {};

/** Un destino de la muestra que la app todavía no tiene: `string` para el tipo de `to`. */
const VIAJES: string = "/viajes";

export function Muestra() {
  // En /muestra.html?largo=1 se comprueba el mismo nombre en el riel y en Más.
  const largo = new URLSearchParams(window.location.search).get("largo") === "1";
  const miga = "Muestra del sistema visual / Clientes";
  const destinos = largo
    ? DESTINOS_DE_MUESTRA.map((grupo) =>
        grupo.map((destino) =>
          destino.a === "/bitacora"
            ? { ...destino, nombre: `${destino.nombre} de ${CLIENTE_LARGO}` }
            : destino,
        ),
      )
    : DESTINOS_DE_MUESTRA;

  return (
    <MarcoApp
      usuario={{ nombre: USUARIO_DE_MUESTRA }}
      destinos={destinos}
      alAbrirMiCuenta={nada}
      alCerrarSesion={nada}
    >
      <div className="flex flex-col gap-6">
        <EncabezadoPagina
          titulo={CLIENTE_LARGO}
          miga={largo ? `${miga} / ${CLIENTE_LARGO}` : miga}
          descripcion="Cada componente de lib/ui en sus variantes y estados. Solo en desarrollo."
          volver={{ a: "/inicio", etiqueta: "Volver a Inicio" }}
          herramientas={
            <Boton variante="borde" icono={TriangleAlert}>
              Registrar incidencia
            </Boton>
          }
        />

        <Seccion titulo="Botones">
          {BOTONES.map(([variante, texto]) => (
            <Fila key={variante}>
              <Boton variante={variante}>{texto}</Boton>
              <Boton variante={variante} disabled>
                {texto}
              </Boton>
              <Boton variante={variante} cargando>
                {texto}
              </Boton>
            </Fila>
          ))}
          <Fila>
            <Boton icono={Send}>Enviar a monitoreo</Boton>
            <Boton icono={Send} cargando>
              Enviar a monitoreo
            </Boton>
          </Fila>
          <Fila>
            <Boton icono={Search} etiqueta="Buscar" variante="borde" />
            <Boton icono={Search} etiqueta="Buscar" variante="borde" disabled />
            <Boton icono={Search} etiqueta="Buscar" variante="borde" cargando />
          </Fila>
          <Fila>
            <Boton variante="borde">{`Compartir seguimiento con ${CLIENTE_LARGO}`}</Boton>
          </Fila>
        </Seccion>

        <Seccion titulo="Enlaces con aspecto de botón">
          <Fila>
            {BOTONES.map(([variante]) => (
              <EnlaceBoton key={variante} to={VIAJES} variante={variante}>
                Ver viaje
              </EnlaceBoton>
            ))}
            <EnlaceBoton
              to={VIAJES}
              icono={ChevronLeft}
              etiqueta="Volver a Viajes"
              variante="borde"
            />
          </Fila>
        </Seccion>

        <Seccion titulo="Campos">
          <div className="grid gap-4 md:grid-cols-2">
            <Campo tipo="texto" etiqueta="Folio" ayuda="Como aparece en la carta porte." />
            <Campo tipo="seleccion" etiqueta="Unidad" obligatorio defaultValue="">
              <option value="">Elige una unidad</option>
            </Campo>
            <Campo tipo="fecha" etiqueta="Fecha de carga" error="Escribe la fecha de carga." />
            <Campo tipo="hora" etiqueta="Cita de carga" disabled />
            <Campo
              tipo="busqueda"
              etiqueta="Buscar viaje"
              etiquetaOculta
              placeholder="Folio, unidad u operador"
            />
            <Campo tipo="texto" etiqueta={`Contacto de ${CLIENTE_LARGO}`} />
          </div>
        </Seccion>

        <Seccion titulo="Chips de estado">
          <Fila>
            <ChipEstado tono="ok" icono={Check}>
              En tiempo
            </ChipEstado>
            <ChipEstado tono="riesgo" icono={TriangleAlert}>
              En riesgo
            </ChipEstado>
            <ChipEstado tono="retraso" icono={Clock3}>
              Con retraso
            </ChipEstado>
            <ChipEstado tono="neutro" icono={WifiOff}>
              Sin GPS
            </ChipEstado>
            <ChipEstado tono="neutro" icono={Warehouse}>
              En patio
            </ChipEstado>
            <ChipEstado tono="programado" icono={CalendarDays}>
              Programado
            </ChipEstado>
            <ChipEstado tono="ok" icono={CircleCheck}>
              Completado
            </ChipEstado>
            <ChipEstado tono="neutro" icono={Ban}>
              Cancelado
            </ChipEstado>
          </Fila>
          <Fila>
            <ChipEstado tono="neutro" icono={Warehouse}>
              {`En patio de ${CLIENTE_LARGO}`}
            </ChipEstado>
          </Fila>
        </Seccion>

        <Seccion titulo="Tarjetas">
          <div className="grid gap-4 lg:grid-cols-3">
            <Tarjeta como="div">Tarjeta normal, sobre la página.</Tarjeta>
            <Tarjeta como="div" tono="acento">
              Tarjeta acento, para el panel del motor de reglas.
            </Tarjeta>
            <Tarjeta como="div" tono="hoja">
              Hoja, para «Programado vs. real» y los formularios.
            </Tarjeta>
          </div>
        </Seccion>

        <Seccion titulo="Avisos">
          <Aviso tono="error" acciones={<Boton>Reintentar</Boton>}>
            No se pudo guardar el seguimiento. Vuelve a intentarlo.
          </Aviso>
          <Aviso tono="info" acciones={<EnlaceBoton to="/inicio">Ir a Inicio</EnlaceBoton>}>
            Esta sección es solo para clientes.
          </Aviso>
          <Aviso tono="exito" titulo="Seguimiento guardado">
            Quedó registrado en la bitácora del viaje.
          </Aviso>
        </Seccion>

        <Seccion titulo="Avatar">
          <Fila>
            <Avatar nombre="Ana Pérez" />
            <Avatar nombre="ángel óscar ruiz" tamano={36} />
            <Avatar nombre="" />
          </Fila>
        </Seccion>

        <Seccion titulo="Logo">
          <Logo />
        </Seccion>
      </div>
    </MarcoApp>
  );
}
