// migracion-administracion, R2, R5, R6, R10, R13, R21, R22 y R23: catálogo
// de clientes con alta, renombrado, baja y reactivación confirmadas y alta
// combinada de cliente y usuario. Solo presenta datos y callbacks: las
// consultas y el envío viven en la ruta y en useOperacionAdmin. Ante un
// guardado no confirmado el diálogo queda abierto con la captura intacta.
import { Ban, Check } from "lucide-react";
import { useRef, useState, type ReactNode } from "react";

import type {
  AltaClienteUsuarioEntrada,
  ClienteAdmin,
  RolClienteAdmin,
} from "../../api/administracion";
import { ROLES_ASIGNABLES, esRolCliente } from "../../dominio/administracion";
import { formatearFechaHora } from "../../dominio/fechas";
import { Boton } from "../Boton";
import { Campo } from "../Campo";
import { ChipEstado } from "../ChipEstado";
import { Dialogo } from "../Dialogo";
import { Tarjeta } from "../Tarjeta";
import { Vacio } from "../Vacio";

export interface PropsDeClientes {
  clientes: readonly ClienteAdmin[];
  soloLectura: boolean;
  aviso: ReactNode;
  guardando: boolean;
  deshabilitado: boolean;
  alCrearCliente: (nombre: string) => Promise<boolean>;
  alRenombrarCliente: (cliente: ClienteAdmin, nombre: string) => Promise<boolean>;
  alCambiarEstadoCliente: (cliente: ClienteAdmin, activo: boolean) => Promise<boolean>;
  alCrearClienteUsuario: (entrada: AltaClienteUsuarioEntrada) => Promise<boolean>;
}

type DialogoAbierto =
  | { tipo: "alta" }
  | { tipo: "combinada" }
  | { tipo: "renombrar"; clienteId: number }
  | { tipo: "estado"; clienteId: number }
  | null;

const ERROR_NOMBRE = "El nombre debe tener entre 1 y 150 caracteres.";
const ERROR_CORREO = "Escribe un correo válido.";

function errorDeNombre(valor: string): string | undefined {
  const limpio = valor.trim();
  return limpio.length >= 1 && limpio.length <= 150 ? undefined : ERROR_NOMBRE;
}

function errorDeCorreo(valor: string): string | undefined {
  const limpio = valor.trim();
  return limpio.length <= 190 && /^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(limpio)
    ? undefined
    : ERROR_CORREO;
}

function textoUnidades(cantidad: number): string {
  return cantidad === 1 ? "1 unidad activa" : `${cantidad} unidades activas`;
}

function textoUsuarios(cantidad: number): string {
  return cantidad === 1 ? "1 usuario asignado" : `${cantidad} usuarios asignados`;
}

export function Clientes({
  clientes,
  soloLectura,
  aviso,
  guardando,
  deshabilitado,
  alCrearCliente,
  alRenombrarCliente,
  alCambiarEstadoCliente,
  alCrearClienteUsuario,
}: PropsDeClientes) {
  const focoTrigger = useRef<HTMLElement | null>(null);
  const [dialogo, setDialogo] = useState<DialogoAbierto>(null);
  const [nombreAlta, setNombreAlta] = useState("");
  const [errorNombreAlta, setErrorNombreAlta] = useState<string | undefined>();
  const [nombreNuevo, setNombreNuevo] = useState("");
  const [errorNombreNuevo, setErrorNombreNuevo] = useState<string | undefined>();

  const [seleccionCliente, setSeleccionCliente] = useState("nuevo");
  const [nombreClienteNuevo, setNombreClienteNuevo] = useState("");
  const [nombreUsuario, setNombreUsuario] = useState("");
  const [correoUsuario, setCorreoUsuario] = useState("");
  const [rolCliente, setRolCliente] = useState<RolClienteAdmin>("cliente_editor");
  const [erroresCombinada, setErroresCombinada] = useState<{
    cliente?: string | undefined;
    nombre?: string | undefined;
    correo?: string | undefined;
  }>({});

  const clienteDeDialogo =
    dialogo?.tipo === "renombrar" || dialogo?.tipo === "estado"
      ? (clientes.find((cliente) => cliente.id === dialogo.clienteId) ?? null)
      : null;
  const dialogoVisible =
    dialogo !== null &&
    (dialogo.tipo === "alta" || dialogo.tipo === "combinada" || clienteDeDialogo !== null);

  const abrir = (evento: React.MouseEvent<HTMLButtonElement>, siguiente: DialogoAbierto) => {
    focoTrigger.current = evento.currentTarget;
    if (siguiente?.tipo === "renombrar") {
      const cliente = clientes.find((c) => c.id === siguiente.clienteId);
      setNombreNuevo(cliente?.nombre ?? "");
      setErrorNombreNuevo(undefined);
    }
    if (siguiente?.tipo === "alta") {
      setNombreAlta("");
      setErrorNombreAlta(undefined);
    }
    if (siguiente?.tipo === "combinada") {
      setSeleccionCliente("nuevo");
      setNombreClienteNuevo("");
      setNombreUsuario("");
      setCorreoUsuario("");
      setRolCliente("cliente_editor");
      setErroresCombinada({});
    }
    setDialogo(siguiente);
  };

  const cerrar = () => {
    if (!guardando) setDialogo(null);
  };

  const guardarAlta = async () => {
    const error = errorDeNombre(nombreAlta);
    setErrorNombreAlta(error);
    if (error) return;
    if (await alCrearCliente(nombreAlta.trim())) {
      setDialogo(null);
      setNombreAlta("");
    }
  };

  const guardarRenombre = async () => {
    if (!clienteDeDialogo || dialogo?.tipo !== "renombrar") return;
    const error = errorDeNombre(nombreNuevo);
    setErrorNombreNuevo(error);
    if (error) return;
    if (await alRenombrarCliente(clienteDeDialogo, nombreNuevo.trim())) setDialogo(null);
  };

  const confirmarEstado = async () => {
    if (!clienteDeDialogo || dialogo?.tipo !== "estado") return;
    if (await alCambiarEstadoCliente(clienteDeDialogo, !clienteDeDialogo.activo)) setDialogo(null);
  };

  const guardarCombinada = async () => {
    const errores = {
      cliente: seleccionCliente === "nuevo" ? errorDeNombre(nombreClienteNuevo) : undefined,
      nombre: errorDeNombre(nombreUsuario),
      correo: errorDeCorreo(correoUsuario),
    };
    setErroresCombinada(errores);
    if (errores.cliente || errores.nombre || errores.correo) return;
    const base = {
      nombre: nombreUsuario.trim(),
      correo: correoUsuario.trim(),
      rol: rolCliente,
    };
    const entrada: AltaClienteUsuarioEntrada =
      seleccionCliente === "nuevo"
        ? { cliente_nombre: nombreClienteNuevo.trim(), ...base }
        : { cliente_id: Number(seleccionCliente), ...base };
    if (await alCrearClienteUsuario(entrada)) setDialogo(null);
  };

  const botonesDeFormulario = (textoConfirmar: string) => (
    <div className="flex flex-wrap justify-end gap-3 pt-2">
      <Boton variante="borde" disabled={guardando} onClick={cerrar}>
        Cancelar
      </Boton>
      {/* type=submit dentro de <form>: Enter en un campo guarda, como en Usuarios. */}
      <Boton
        type="submit"
        variante="principal"
        disabled={deshabilitado && !guardando}
        cargando={guardando}
      >
        {textoConfirmar}
      </Boton>
    </div>
  );

  const botonesDeConfirmacion = (textoConfirmar: string, alConfirmar: () => void) => (
    <div className="flex flex-wrap justify-end gap-3 pt-2">
      <Boton variante="borde" disabled={guardando} onClick={cerrar}>
        Cancelar
      </Boton>
      <Boton
        variante="principal"
        disabled={deshabilitado && !guardando}
        cargando={guardando}
        onClick={alConfirmar}
      >
        {textoConfirmar}
      </Boton>
    </div>
  );

  return (
    <section aria-label="Clientes" className="flex min-w-0 flex-col gap-4">
      {clientes.length > 0 ? (
        <div className="flex min-w-0 flex-wrap items-center justify-between gap-3">
          <h2 className="text-titulo-tarjeta font-medium text-texto">Clientes</h2>
          {!soloLectura ? (
            <div className="flex flex-wrap gap-3">
              <Boton
                variante="borde"
                disabled={deshabilitado}
                onClick={(evento) => abrir(evento, { tipo: "combinada" })}
              >
                Agregar cliente y usuario
              </Boton>
              <Boton
                variante="principal"
                disabled={deshabilitado}
                onClick={(evento) => abrir(evento, { tipo: "alta" })}
              >
                Agregar cliente
              </Boton>
            </div>
          ) : null}
        </div>
      ) : null}

      {!dialogoVisible ? aviso : null}

      {clientes.length === 0 ? (
        <Vacio
          accion={
            soloLectura ? undefined : (
              <div className="flex flex-wrap justify-center gap-3">
                <Boton
                  variante="borde"
                  disabled={deshabilitado}
                  onClick={(evento) => abrir(evento, { tipo: "combinada" })}
                >
                  Agregar cliente y usuario
                </Boton>
                <Boton
                  variante="principal"
                  disabled={deshabilitado}
                  onClick={(evento) => abrir(evento, { tipo: "alta" })}
                >
                  Agregar cliente
                </Boton>
              </div>
            )
          }
        >
          Aún no hay clientes
        </Vacio>
      ) : (
        <div className="grid min-w-0 grid-cols-1 gap-4 md:grid-cols-2 xl:grid-cols-3">
          {clientes.map((cliente) => (
            <Tarjeta
              key={cliente.id}
              como="article"
              tono="hoja"
              className="flex min-w-0 flex-col gap-3"
            >
              <div className="flex min-w-0 flex-wrap items-start justify-between gap-2">
                <p className="min-w-0 text-titulo-tarjeta font-medium text-texto wrap-break-word">
                  {cliente.nombre}
                </p>
                {cliente.activo ? (
                  <ChipEstado tono="ok" icono={Check}>
                    Activo
                  </ChipEstado>
                ) : (
                  <ChipEstado tono="neutro" icono={Ban}>
                    Inactivo
                  </ChipEstado>
                )}
              </div>
              <p className="text-cuerpo-chico text-texto-tenue wrap-break-word">
                Slug: {cliente.slug}
              </p>
              <dl className="grid grid-cols-1 gap-1 text-cuerpo-chico text-texto-2">
                <div className="flex flex-wrap gap-1">
                  <dt className="font-medium text-texto">Alta:</dt>
                  <dd className="tabular-nums">{formatearFechaHora(cliente.created_at)}</dd>
                </div>
                <div>
                  <dd className="tabular-nums">{textoUnidades(cliente.unidades_activas)}</dd>
                </div>
                <div>
                  <dd className="tabular-nums">{textoUsuarios(cliente.usuarios_asignados)}</dd>
                </div>
              </dl>
              {!soloLectura ? (
                <div className="mt-auto flex flex-wrap justify-end gap-3 pt-2">
                  <Boton
                    variante="borde"
                    disabled={deshabilitado}
                    onClick={(evento) =>
                      abrir(evento, { tipo: "renombrar", clienteId: cliente.id })
                    }
                  >
                    Renombrar
                  </Boton>
                  {cliente.activo ? (
                    <Boton
                      variante="destructivo"
                      disabled={deshabilitado}
                      onClick={(evento) => abrir(evento, { tipo: "estado", clienteId: cliente.id })}
                    >
                      Desactivar
                    </Boton>
                  ) : (
                    <Boton
                      variante="borde"
                      disabled={deshabilitado}
                      onClick={(evento) => abrir(evento, { tipo: "estado", clienteId: cliente.id })}
                    >
                      Reactivar
                    </Boton>
                  )}
                </div>
              ) : null}
            </Tarjeta>
          ))}
        </div>
      )}

      <Dialogo
        titulo="Agregar cliente"
        abierto={dialogo?.tipo === "alta"}
        alCambiar={(abierto) => {
          if (!abierto) cerrar();
        }}
        devolverFoco={focoTrigger}
      >
        {dialogo?.tipo === "alta" ? (
          <form
            noValidate
            className="flex min-w-0 flex-col gap-4"
            onSubmit={(evento) => {
              evento.preventDefault();
              void guardarAlta();
            }}
          >
            <Campo
              tipo="texto"
              etiqueta="Nombre del cliente"
              obligatorio
              value={nombreAlta}
              disabled={deshabilitado}
              {...(errorNombreAlta ? { error: errorNombreAlta } : {})}
              ayuda="Entre 1 y 150 caracteres."
              onChange={(evento) => {
                setNombreAlta(evento.target.value);
                if (errorNombreAlta) setErrorNombreAlta(undefined);
              }}
            />
            {aviso}
            {botonesDeFormulario("Guardar cliente")}
          </form>
        ) : null}
      </Dialogo>

      <Dialogo
        titulo="Renombrar cliente"
        abierto={dialogo?.tipo === "renombrar" && clienteDeDialogo !== null}
        alCambiar={(abierto) => {
          if (!abierto) cerrar();
        }}
        devolverFoco={focoTrigger}
      >
        {dialogo?.tipo === "renombrar" && clienteDeDialogo ? (
          <form
            noValidate
            className="flex min-w-0 flex-col gap-4"
            onSubmit={(evento) => {
              evento.preventDefault();
              void guardarRenombre();
            }}
          >
            <Campo
              tipo="texto"
              etiqueta="Nuevo nombre del cliente"
              obligatorio
              value={nombreNuevo}
              disabled={deshabilitado}
              {...(errorNombreNuevo ? { error: errorNombreNuevo } : {})}
              ayuda="El slug y el estado del cliente no cambian."
              onChange={(evento) => {
                setNombreNuevo(evento.target.value);
                if (errorNombreNuevo) setErrorNombreNuevo(undefined);
              }}
            />
            {aviso}
            {botonesDeFormulario("Guardar cliente")}
          </form>
        ) : null}
      </Dialogo>

      <Dialogo
        titulo={
          clienteDeDialogo && !clienteDeDialogo.activo ? "Reactivar cliente" : "Desactivar cliente"
        }
        abierto={dialogo?.tipo === "estado" && clienteDeDialogo !== null}
        alCambiar={(abierto) => {
          if (!abierto) cerrar();
        }}
        devolverFoco={focoTrigger}
      >
        {dialogo?.tipo === "estado" && clienteDeDialogo ? (
          <div className="flex min-w-0 flex-col gap-4">
            <p className="text-cuerpo text-texto wrap-break-word">
              {clienteDeDialogo.activo
                ? `Se desactivará ${clienteDeDialogo.nombre}. Sus usuarios cliente perderán acceso a sus datos y monitoreo conserva el suyo. Se conservan viajes, unidades y asignaciones.`
                : `Se reactivará ${clienteDeDialogo.nombre}. Los usuarios cliente con vínculo conservado recuperarán el acceso a sus datos.`}
            </p>
            {aviso}
            {botonesDeConfirmacion("Confirmar", () => void confirmarEstado())}
          </div>
        ) : null}
      </Dialogo>

      <Dialogo
        titulo="Agregar cliente y usuario"
        abierto={dialogo?.tipo === "combinada"}
        alCambiar={(abierto) => {
          if (!abierto) cerrar();
        }}
        devolverFoco={focoTrigger}
      >
        {dialogo?.tipo === "combinada" ? (
          <form
            noValidate
            className="flex min-w-0 flex-col gap-4"
            onSubmit={(evento) => {
              evento.preventDefault();
              void guardarCombinada();
            }}
          >
            <Campo
              tipo="seleccion"
              etiqueta="Cliente"
              obligatorio
              value={seleccionCliente}
              disabled={deshabilitado}
              onChange={(evento) => setSeleccionCliente(evento.target.value)}
            >
              <option value="nuevo">Cliente nuevo</option>
              {clientes
                .filter((cliente) => cliente.activo)
                .map((cliente) => (
                  <option key={cliente.id} value={cliente.id}>
                    {cliente.nombre}
                  </option>
                ))}
            </Campo>
            {seleccionCliente === "nuevo" ? (
              <Campo
                tipo="texto"
                etiqueta="Nombre del cliente"
                obligatorio
                value={nombreClienteNuevo}
                disabled={deshabilitado}
                {...(erroresCombinada.cliente ? { error: erroresCombinada.cliente } : {})}
                ayuda="Entre 1 y 150 caracteres."
                onChange={(evento) => {
                  setNombreClienteNuevo(evento.target.value);
                  if (erroresCombinada.cliente)
                    setErroresCombinada((previos) => ({ ...previos, cliente: undefined }));
                }}
              />
            ) : null}
            <Campo
              tipo="texto"
              etiqueta="Nombre del usuario"
              obligatorio
              value={nombreUsuario}
              disabled={deshabilitado}
              {...(erroresCombinada.nombre ? { error: erroresCombinada.nombre } : {})}
              ayuda="Entre 1 y 150 caracteres. La cuenta queda pendiente de vinculación."
              onChange={(evento) => {
                setNombreUsuario(evento.target.value);
                if (erroresCombinada.nombre)
                  setErroresCombinada((previos) => ({ ...previos, nombre: undefined }));
              }}
            />
            <Campo
              tipo="texto"
              etiqueta="Correo del usuario"
              obligatorio
              value={correoUsuario}
              disabled={deshabilitado}
              inputMode="email"
              autoComplete="off"
              placeholder="nombre@empresa.com"
              {...(erroresCombinada.correo ? { error: erroresCombinada.correo } : {})}
              onChange={(evento) => {
                setCorreoUsuario(evento.target.value);
                if (erroresCombinada.correo)
                  setErroresCombinada((previos) => ({ ...previos, correo: undefined }));
              }}
            />
            <Campo
              tipo="seleccion"
              etiqueta="Rol"
              obligatorio
              value={rolCliente}
              disabled={deshabilitado}
              onChange={(evento) => setRolCliente(evento.target.value as RolClienteAdmin)}
            >
              {ROLES_ASIGNABLES.filter((rol) => esRolCliente(rol.valor)).map((rol) => (
                <option key={rol.valor} value={rol.valor}>
                  {rol.etiqueta}
                </option>
              ))}
            </Campo>
            {aviso}
            {botonesDeFormulario("Guardar cliente y usuario")}
          </form>
        ) : null}
      </Dialogo>
    </section>
  );
}
