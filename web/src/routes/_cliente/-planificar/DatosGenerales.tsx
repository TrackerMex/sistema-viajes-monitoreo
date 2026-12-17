// R52: sección «Datos generales» del formulario de Planificar.
import { useRef, type ReactNode } from "react";

import { Aviso } from "../../../lib/ui/Aviso";
import { Boton } from "../../../lib/ui/Boton";
import { Campo } from "../../../lib/ui/Campo";
import { EnlaceBoton } from "../../../lib/ui/EnlaceBoton";
import type { OperadorDePlanificar, UnidadDePlanificar } from "./apiPlanificar";

interface Props {
  mostrarCliente: boolean;
  clienteId: number | string;
  folio: string;
  fechaInicio: string;
  hoy: string;
  unidadId: number | string;
  operadorId: number | string;
  unidades: UnidadDePlanificar[];
  operadores: OperadorDePlanificar[];
  cargandoCatalogos: boolean;
  /** La consulta falló: no se sabe si el cliente tiene unidades u operadores. */
  fallaronUnidades?: boolean;
  fallaronOperadores?: boolean;
  alReintentarCatalogos?: () => void;
  deshabilitado: boolean;
  errores: Partial<
    Record<
      "cliente_id" | "folio" | "fecha_inicio" | "unidad_id" | "operador_id",
      string | undefined
    >
  >;
  alCambiarCliente: (valor: string) => void;
  alCambiarFolio: (valor: string) => void;
  alCambiarFechaInicio: (valor: string) => void;
  alCambiarUnidad: (valor: string) => void;
  alCambiarOperador: (valor: string) => void;
  alSalir?: (clave: string) => void;
  clientes: Array<{ id: number; nombre: string }>;
  /** En agregar/corregir los datos generales se ven sin editar (R62). */
  soloLectura?: boolean;
  folioEditable?: boolean;
}

export function DatosGenerales(props: Props) {
  const {
    mostrarCliente,
    deshabilitado,
    errores,
    soloLectura = false,
    folioEditable = true,
    fallaronUnidades = false,
    fallaronOperadores = false,
  } = props;
  const unidadRef = useRef<HTMLSelectElement>(null);
  const operadorRef = useRef<HTMLSelectElement>(null);
  const unidad = props.unidades.find((u) => String(u.id) === String(props.unidadId));
  const operadorEsOtro =
    unidad?.operador_id != null &&
    String(props.operadorId) !== "" &&
    String(props.operadorId) !== String(unidad.operador_id);
  const conCatalogos = !props.cargandoCatalogos && !soloLectura;
  const sinUnidades = conCatalogos && !fallaronUnidades && props.unidades.length === 0;
  const sinOperadores = conCatalogos && !fallaronOperadores && props.operadores.length === 0;
  const faltantes = [
    ...(fallaronUnidades ? ["las unidades"] : []),
    ...(fallaronOperadores ? ["los operadores"] : []),
  ].join(" ni ");

  const campoVacio = (texto: ReactNode) => (
    <p className="text-cuerpo-chico text-texto-tenue">
      {texto}{" "}
      <EnlaceBoton variante="enlace" to="/unidades">
        Unidades
      </EnlaceBoton>
    </p>
  );

  return (
    <section
      aria-labelledby="datos-generales"
      aria-describedby="datos-generales-ayuda"
      className="flex min-w-0 flex-col gap-4"
    >
      <div className="flex min-w-0 flex-col gap-1">
        <h2 id="datos-generales" className="text-seccion text-texto">
          Datos generales
        </h2>
        <p id="datos-generales-ayuda" className="text-cuerpo-chico text-texto-tenue">
          Horarios en hora de Ciudad de México
        </p>
      </div>
      <div className="grid min-w-0 grid-cols-1 gap-4 sm:grid-cols-2">
        {mostrarCliente ? (
          <Campo
            tipo="seleccion"
            etiqueta="Cliente"
            name="cliente_id"
            obligatorio
            disabled={deshabilitado || soloLectura}
            error={errores.cliente_id}
            value={String(props.clienteId)}
            onChange={(evento) => props.alCambiarCliente(evento.target.value)}
            onBlur={() => props.alSalir?.("cliente_id")}
          >
            <option value="">Elige un cliente</option>
            {props.clientes.map((cliente) => (
              <option key={cliente.id} value={cliente.id}>
                {cliente.nombre}
              </option>
            ))}
          </Campo>
        ) : null}
        <Campo
          tipo="texto"
          etiqueta="Folio"
          name="folio"
          obligatorio
          disabled={deshabilitado || !folioEditable}
          error={errores.folio}
          placeholder="TM-0000"
          autoComplete="off"
          spellCheck={false}
          maxLength={100}
          value={props.folio}
          onChange={(evento) => props.alCambiarFolio(evento.target.value)}
          onBlur={() => props.alSalir?.("folio")}
        />
        <Campo
          tipo="fecha"
          etiqueta="Fecha de inicio"
          name="fecha_inicio"
          obligatorio
          min={props.hoy}
          disabled={deshabilitado || soloLectura}
          error={errores.fecha_inicio}
          value={props.fechaInicio}
          onChange={(evento) => props.alCambiarFechaInicio(evento.target.value)}
          onBlur={() => props.alSalir?.("fecha_inicio")}
        />
        <div className="flex min-w-0 flex-col gap-2">
          <Campo
            ref={unidadRef}
            tipo="seleccion"
            etiqueta="Unidad"
            name="unidad_id"
            obligatorio
            disabled={deshabilitado || soloLectura}
            error={errores.unidad_id}
            value={String(props.unidadId)}
            onChange={(evento) => props.alCambiarUnidad(evento.target.value)}
            onBlur={() => props.alSalir?.("unidad_id")}
          >
            <option value="">Elige una unidad</option>
            {props.unidades.map((u) => (
              <option key={u.id} value={u.id}>
                {u.placas?.trim() ? `${u.economico} · ${u.placas}` : u.economico}
              </option>
            ))}
          </Campo>
          {sinUnidades ? campoVacio("Este cliente no tiene unidades activas.") : null}
        </div>
        <div className="flex min-w-0 flex-col gap-2">
          <Campo
            ref={operadorRef}
            tipo="seleccion"
            etiqueta="Operador"
            name="operador_id"
            obligatorio
            disabled={deshabilitado || soloLectura}
            ayuda={
              operadorEsOtro && unidad
                ? `Se asignará a la unidad ${unidad.economico} y a sus viajes activos.`
                : undefined
            }
            error={errores.operador_id}
            value={String(props.operadorId)}
            onChange={(evento) => props.alCambiarOperador(evento.target.value)}
            onBlur={() => props.alSalir?.("operador_id")}
          >
            <option value="">Elige un operador</option>
            {props.operadores.map((operador) => (
              <option key={operador.id} value={operador.id}>
                {operador.nombre}
              </option>
            ))}
          </Campo>
          {sinOperadores ? campoVacio("Este cliente no tiene operadores en su catálogo.") : null}
        </div>
      </div>
      {faltantes ? (
        <Aviso
          tono="error"
          acciones={
            <Boton
              variante="borde"
              onClick={() => {
                // El aviso desaparece al reintentar: el foco va al campo que espera.
                (fallaronUnidades ? unidadRef : operadorRef).current?.focus();
                props.alReintentarCatalogos?.();
              }}
            >
              Reintentar
            </Boton>
          }
        >
          No se pudieron cargar {faltantes}.
        </Aviso>
      ) : null}
    </section>
  );
}
