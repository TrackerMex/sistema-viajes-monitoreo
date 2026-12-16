// Captura de seguimiento y validación GPS de tracker
// (migracion-escritura-monitoreo, R10–R12, R30 y R34–R42): formulario del
// detalle para registrar los reales, el operador de monitoreo y la validación
// GPS manual de seis conceptos. Envía solo los campos modificados (`null`
// para limpiar) o el `gps_estado` completo si cambió alguna clave. La fase,
// la API y los errores del servidor los conecta quien monta la pantalla.
import { useState } from "react";

import type { components } from "../api/tipos";
import { antiguedad, formatearFechaHora } from "../dominio/fechas";
import { Aviso } from "./Aviso";
import { Boton } from "./Boton";
import { Campo } from "./Campo";
import { Tarjeta } from "./Tarjeta";

export type Tramo = components["schemas"]["Tramo"];

type Accion = "seguimiento" | "gps";
type EstadoGps = "ok" | "pending" | "na";

const CLAVES_GPS = [
  { clave: "desactivar_puerta", etiqueta: "Desactivar puertas" },
  { clave: "paro_motor", etiqueta: "Paro de motor" },
  { clave: "boton_panico", etiqueta: "Botón de pánico" },
  { clave: "motor_puerta", etiqueta: "Paro de motor de puerta" },
  { clave: "camara", etiqueta: "Cámaras" },
  { clave: "ubicacion_correcta", etiqueta: "Ubicación correcta" },
] as const;

const ALIAS_GPS: Record<string, string> = {
  desactivar_puertas: "desactivar_puerta",
  paro_motor_puerta: "motor_puerta",
};

const GEOS = ["", "GEO-01", "GEO-02", "GEO-03", "GEO-04", "GEO-05", "GEO-06"];

interface CampoReal {
  clave: string;
  nombre: string;
}

const CAMPOS_REALES: CampoReal[] = [
  { clave: "salida_patio_real", nombre: "Salida de patio" },
  { clave: "cita_carga_real", nombre: "Cita de carga" },
  { clave: "salida_carga_real", nombre: "Salida de carga" },
  { clave: "descarga_real", nombre: "Descarga" },
  { clave: "vacio_real", nombre: "Vacío" },
];

interface FechaYHora {
  fecha: string;
  hora: string;
}

function partir(valor: string | null | undefined): FechaYHora {
  return { fecha: valor?.slice(0, 10) ?? "", hora: valor?.slice(11, 16) ?? "" };
}

function combinar({ fecha, hora }: FechaYHora): string | null {
  if (!fecha && !hora) return null;
  return `${fecha}T${hora.length === 5 ? `${hora}:00` : hora}-06:00`;
}

type Reales = Record<string, FechaYHora>;

function realesDe(tramo: Tramo): Reales {
  const registro = tramo as unknown as Record<string, unknown>;
  const reales: Reales = {};
  for (const campo of CAMPOS_REALES) {
    const valor = registro[campo.clave];
    reales[campo.clave] = partir(typeof valor === "string" ? valor : null);
  }
  reales.regreso_origen_real = partir(
    typeof registro.regreso_origen_real === "string" ? registro.regreso_origen_real : null,
  );
  return reales;
}

function estadoDe(valor: unknown): EstadoGps {
  if (valor === "ok" || valor === "pending" || valor === "na") return valor;
  if (valor === true) return "ok";
  if (valor === false) return "pending";
  if (valor !== null && typeof valor === "object") {
    const objeto = valor as Record<string, unknown>;
    if (typeof objeto.status === "string") return estadoDe(objeto.status);
    if (typeof objeto.estado === "string") return estadoDe(objeto.estado);
    if (typeof objeto.ok === "boolean") return objeto.ok ? "ok" : "pending";
  }
  return "pending";
}

function gpsDe(tramo: Tramo): Record<string, EstadoGps> {
  const gps: Record<string, EstadoGps> = {};
  for (const { clave } of CLAVES_GPS) gps[clave] = "pending";
  const crudo = tramo.gps_estado;
  if (!crudo) return gps;
  try {
    const leido: unknown = JSON.parse(crudo);
    const leerClave = (clave: string, valor: unknown) => {
      const canonica = ALIAS_GPS[clave] ?? clave;
      if (canonica in gps) gps[canonica] = estadoDe(valor);
    };
    if (Array.isArray(leido)) {
      for (const item of leido) {
        if (typeof item === "string") leerClave(item, "ok");
        else if (item !== null && typeof item === "object") {
          const objeto = item as Record<string, unknown>;
          const clave = objeto.clave ?? objeto.key;
          if (typeof clave === "string") leerClave(clave, objeto);
        }
      }
    } else if (leido !== null && typeof leido === "object") {
      for (const [clave, valor] of Object.entries(leido)) leerClave(clave, valor);
    }
  } catch {
    return gps;
  }
  return gps;
}

function serializarGps(gps: Record<string, EstadoGps>): string {
  const ordenado: Record<string, EstadoGps> = {};
  for (const { clave } of CLAVES_GPS) ordenado[clave] = gps[clave] ?? "pending";
  return JSON.stringify(ordenado);
}

export function CapturaSeguimiento({
  tramo,
  folio,
  deshabilitado,
  guardando,
  enviar,
}: {
  tramo: Tramo;
  folio: string;
  deshabilitado: boolean;
  guardando: boolean;
  enviar: (accion: Accion, cuerpo: Record<string, unknown>) => void;
}) {
  const campos = tramo.requiere_regreso_origen
    ? [...CAMPOS_REALES, { clave: "regreso_origen_real", nombre: "Regreso a origen" }]
    : CAMPOS_REALES;

  const [reales, setReales] = useState<Reales>(() => realesDe(tramo));
  const [operador, setOperador] = useState(() => tramo.operador_monitoreo ?? "");
  const [gps, setGps] = useState<Record<string, EstadoGps>>(() => gpsDe(tramo));
  const [errores, setErrores] = useState<Record<string, string>>({});
  const [ultimaAccion, setUltimaAccion] = useState<Accion | null>(null);

  const iniciales = realesDe(tramo);
  const gpsInicial = gpsDe(tramo);
  // Al actualizar después de un conflicto conservamos solo las ediciones
  // locales. Un campo intacto siempre toma el valor de la nueva versión.
  const [previo, recordar] = useState(tramo);
  if (previo !== tramo) {
    recordar(tramo);
    const siguientes = { ...iniciales };
    const conceptos = { ...gpsInicial };
    let geo = tramo.operador_monitoreo ?? "";
    if (previo.id === tramo.id) {
      const anteriores = realesDe(previo);
      for (const { clave } of campos) {
        const actual = reales[clave];
        const anterior = anteriores[clave];
        if (actual && (actual.fecha !== anterior?.fecha || actual.hora !== anterior?.hora)) {
          siguientes[clave] = actual;
        }
      }
      const anterioresGps = gpsDe(previo);
      for (const { clave } of CLAVES_GPS) {
        const actual = gps[clave];
        if (actual && actual !== anterioresGps[clave]) conceptos[clave] = actual;
      }
      if (operador !== (previo.operador_monitoreo ?? "")) geo = operador;
    }
    setReales(siguientes);
    setOperador(geo);
    setGps(conceptos);
    setErrores({});
    if (!guardando || previo.id !== tramo.id) setUltimaAccion(null);
  }

  const hayCambiosSeguimiento =
    campos.some(
      (campo) =>
        combinar(reales[campo.clave] ?? partir(null)) !==
        combinar(iniciales[campo.clave] ?? partir(null)),
    ) || operador !== (tramo.operador_monitoreo ?? "");
  const hayCambiosGps = serializarGps(gps) !== serializarGps(gpsInicial);
  const bloqueado = deshabilitado || guardando;

  function guardarSeguimiento() {
    if (bloqueado) return;
    const nuevosErrores: Record<string, string> = {};
    const cuerpo: Record<string, unknown> = {};
    for (const campo of campos) {
      const actual = reales[campo.clave] ?? { fecha: "", hora: "" };
      if (Boolean(actual.fecha) !== Boolean(actual.hora)) {
        nuevosErrores[campo.clave] = "Completa la fecha y la hora o deja ambos vacíos.";
        continue;
      }
      const combinado = combinar(actual);
      if (combinado !== combinar(iniciales[campo.clave] ?? partir(null))) {
        cuerpo[campo.clave] = combinado;
      }
    }
    if (operador !== (tramo.operador_monitoreo ?? "")) {
      cuerpo.operador_monitoreo = operador === "" ? null : operador;
    }
    setErrores(nuevosErrores);
    if (Object.keys(nuevosErrores).length > 0 || Object.keys(cuerpo).length === 0) return;
    setUltimaAccion("seguimiento");
    enviar("seguimiento", cuerpo);
  }

  function guardarGps() {
    if (bloqueado || !hayCambiosGps) return;
    setUltimaAccion("gps");
    enviar("gps", { gps_estado: gps });
  }

  const ultimaValidacion = tramo.gps_timestamp
    ? `Última validación ${formatearFechaHora(tramo.gps_timestamp)}${
        antiguedad(tramo.gps_timestamp, new Date())
          ? ` (${antiguedad(tramo.gps_timestamp, new Date())})`
          : ""
      }`
    : tramo.gps_estado
      ? "Validación GPS sin hora registrada."
      : "Sin validación GPS.";

  return (
    <Tarjeta
      tono="hoja"
      como="section"
      aria-label="Captura de seguimiento"
      className="wrap-break-word"
    >
      <div className="flex flex-col gap-4">
        <div>
          <h2 className="text-seccion text-texto">Seguimiento</h2>
          <p className="text-cuerpo-chico text-texto-2">
            {folio} · Tramo {tramo.tramo_numero}
          </p>
        </div>

        {deshabilitado ? (
          <Aviso tono="info">
            Solo lectura. Los cambios se registran en la aplicación anterior.
          </Aviso>
        ) : null}

        <div className="flex flex-col gap-3">
          {campos.map((campo) => {
            const valor = reales[campo.clave] ?? { fecha: "", hora: "" };
            const errorDelCampo = errores[campo.clave];
            return (
              <fieldset key={campo.clave} className="flex min-w-0 flex-wrap items-end gap-2">
                <legend className="mb-1 w-full text-cuerpo-chico font-medium text-texto">
                  {campo.nombre}
                </legend>
                <Campo
                  tipo="fecha"
                  etiqueta={`${campo.nombre} · fecha`}
                  value={valor.fecha}
                  disabled={bloqueado}
                  onChange={(evento) =>
                    setReales((previo) => ({
                      ...previo,
                      [campo.clave]: { ...valor, fecha: evento.target.value },
                    }))
                  }
                />
                <Campo
                  tipo="hora"
                  etiqueta={`${campo.nombre} · hora`}
                  value={valor.hora}
                  {...(errorDelCampo ? { error: errorDelCampo } : {})}
                  disabled={bloqueado}
                  onChange={(evento) =>
                    setReales((previo) => ({
                      ...previo,
                      [campo.clave]: { ...valor, hora: evento.target.value },
                    }))
                  }
                />
              </fieldset>
            );
          })}

          <Campo
            tipo="seleccion"
            etiqueta="Operador de monitoreo"
            value={operador}
            disabled={bloqueado}
            onChange={(evento) => setOperador(evento.target.value)}
          >
            {GEOS.map((geo) => (
              <option key={geo || "sin-asignar"} value={geo}>
                {geo || "Sin asignar"}
              </option>
            ))}
          </Campo>
        </div>

        <div>
          <Boton
            type="button"
            variante="principal"
            cargando={guardando && ultimaAccion === "seguimiento"}
            disabled={
              !(guardando && ultimaAccion === "seguimiento") &&
              (bloqueado || !hayCambiosSeguimiento)
            }
            onClick={guardarSeguimiento}
          >
            Guardar seguimiento
          </Boton>
        </div>

        <div className="flex flex-col gap-3 border-t border-separador pt-4">
          <h3 className="text-seccion text-texto">Validación GPS</h3>
          <p className="text-cuerpo-chico text-texto-tenue">{ultimaValidacion}</p>
          {CLAVES_GPS.map(({ clave, etiqueta }) => (
            <Campo
              key={clave}
              tipo="seleccion"
              etiqueta={etiqueta}
              value={gps[clave] ?? "pending"}
              disabled={bloqueado}
              onChange={(evento) =>
                setGps((previo) => ({ ...previo, [clave]: evento.target.value as EstadoGps }))
              }
            >
              <option value="pending">Pendiente</option>
              <option value="ok">Validado</option>
              <option value="na">No aplica</option>
            </Campo>
          ))}
          <div>
            <Boton
              type="button"
              variante="borde"
              cargando={guardando && ultimaAccion === "gps"}
              disabled={!(guardando && ultimaAccion === "gps") && (bloqueado || !hayCambiosGps)}
              onClick={guardarGps}
            >
              Guardar GPS
            </Boton>
          </div>
        </div>
      </div>
    </Tarjeta>
  );
}
