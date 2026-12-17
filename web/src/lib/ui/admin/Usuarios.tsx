// Catálogo de usuarios de Administración (migracion-administracion, R3, R7,
// R9, R11, R12, R20-R24): tabla con filas apiladas en móvil, alta, edición de
// nombre y rol, asignación de clientes, baja y reactivación. Recibe datos y
// callbacks por props; las mutaciones las resuelve la ruta con
// useOperacionAdmin. El correo solo se captura en el alta y
// nunca hay campos de contraseña. Las cuentas admin y la propia solo editan
// el nombre; el resto lo hace el operador.
import { Ban, Check, CircleAlert, Hourglass, TriangleAlert, type LucideIcon } from "lucide-react";
import { useId, useRef, useState, type FormEvent, type MouseEvent, type ReactNode } from "react";

import {
  estadoDeAcceso,
  esDeOperador,
  esRolCliente,
  ROLES_ASIGNABLES,
  textoRol,
  validarCorreo,
  validarNombre,
  type ActorAdmin,
  type ClaveEstadoDeAcceso,
  type ClienteParaAsignar,
  type CuentaAdmin,
  type RolAsignable,
} from "../../dominio/administracion";
import { formatearFechaHora } from "../../dominio/fechas";
import { Aviso } from "../Aviso";
import { Avatar } from "../Avatar";
import { Boton } from "../Boton";
import { Campo } from "../Campo";
import { Casilla } from "../Casilla";
import { ChipEstado, type TonoChip } from "../ChipEstado";
import { Dialogo } from "../Dialogo";
import { Esqueleto } from "../Esqueleto";
import { FieldError } from "../shadcn/field";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "../shadcn/table";
import { Vacio } from "../Vacio";

export interface DatosAltaUsuario {
  nombre: string;
  correo: string;
  rol: RolAsignable;
  cliente_ids: number[];
}

export interface CambiosDeUsuario {
  nombre?: string;
  rol?: RolAsignable;
}

export interface OperacionesDeUsuarios {
  alCrear: (datos: DatosAltaUsuario) => Promise<boolean>;
  alEditar: (cuenta: CuentaAdmin, cambios: CambiosDeUsuario) => Promise<boolean>;
  alReemplazarClientes: (cuenta: CuentaAdmin, clienteIds: number[]) => Promise<boolean>;
  alCambiarActivo: (cuenta: CuentaAdmin, activo: boolean) => Promise<boolean>;
}

export interface PropsDeUsuarios {
  usuarios: CuentaAdmin[];
  clientes: ClienteParaAsignar[];
  operaciones: OperacionesDeUsuarios;
  actor?: ActorAdmin | undefined;
  guardando?: boolean;
  deshabilitado?: boolean;
  soloLectura?: boolean;
  cargando?: boolean;
  errorDeConsulta?: string | null;
  alReintentar?: () => void;
  clientesCargando?: boolean;
  errorCatalogoClientes?: string | null;
  alReintentarClientes?: () => void;
  aviso?: ReactNode;
}

const ACCESO: Record<ClaveEstadoDeAcceso, { tono: TonoChip; icono: LucideIcon }> = {
  activo: { tono: "ok", icono: Check },
  inactivo: { tono: "neutro", icono: Ban },
  pendiente_vinculacion: { tono: "riesgo", icono: Hourglass },
  pendiente_rol: { tono: "riesgo", icono: TriangleAlert },
};

type DialogoAbierto =
  | { tipo: "alta" }
  | { tipo: "editar" | "clientes" | "activo"; cuentaId: number };

export function Usuarios({
  usuarios,
  clientes,
  operaciones,
  actor,
  guardando = false,
  deshabilitado = false,
  soloLectura = false,
  cargando = false,
  errorDeConsulta = null,
  alReintentar,
  clientesCargando = false,
  errorCatalogoClientes = null,
  alReintentarClientes,
  aviso,
}: PropsDeUsuarios) {
  const disparador = useRef<HTMLElement | null>(null);
  // Como en `Campo`: el error del grupo se anuncia asociándolo al control
  // (aquí, el `fieldset`) con `aria-describedby`, no con un `role="alert"`.
  const idBase = useId();
  const idErrorClientesAlta = `${idBase}error-clientes-alta`;
  const idErrorClientesAsignar = `${idBase}error-clientes-asignar`;
  const [dialogo, setDialogo] = useState<DialogoAbierto | null>(null);
  // El hook de la operación impide el envío doble y expone `guardando`; aquí
  // no se replica ese bloqueo porque, con la red caída, su promesa queda
  // pendiente de «Reintentar» y el diálogo debe seguir pudiendo cancelarse.
  const ocupado = guardando;
  const bloqueado = deshabilitado || guardando;

  const cuentaDe = (id: number) => usuarios.find((u) => u.id === id);
  const cuentaDelDialogo =
    dialogo && dialogo.tipo !== "alta" ? cuentaDe(dialogo.cuentaId) : undefined;

  // Alta
  const [nombreAlta, setNombreAlta] = useState("");
  const [correoAlta, setCorreoAlta] = useState("");
  const [rolAlta, setRolAlta] = useState("");
  const [seleccionAlta, setSeleccionAlta] = useState<number[]>([]);
  const [erroresAlta, setErroresAlta] = useState<{
    nombre?: string | undefined;
    correo?: string | undefined;
    rol?: string | undefined;
    clientes?: string | undefined;
  }>({});

  // Edición
  const [nombreEditar, setNombreEditar] = useState("");
  const [rolEditar, setRolEditar] = useState("");
  const [errorNombreEditar, setErrorNombreEditar] = useState<string | undefined>(undefined);
  const [errorRolEditar, setErrorRolEditar] = useState<string | undefined>(undefined);

  // Asignación de clientes
  const [seleccionClientes, setSeleccionClientes] = useState<number[]>([]);
  const [pasoClientes, setPasoClientes] = useState<"formulario" | "confirmar">("formulario");
  const [errorClientes, setErrorClientes] = useState<string | undefined>(undefined);

  async function ejecutar(operacion: () => Promise<boolean>): Promise<boolean> {
    try {
      return await operacion();
    } catch {
      return false;
    }
  }

  const cerrar = () => {
    if (ocupado) return;
    setDialogo(null);
  };

  const alCambiarDialogo = (abierto: boolean) => {
    if (!abierto) cerrar();
  };

  function abrirAlta(evento: MouseEvent<HTMLButtonElement>) {
    disparador.current = evento.currentTarget;
    setNombreAlta("");
    setCorreoAlta("");
    setRolAlta("");
    setSeleccionAlta([]);
    setErroresAlta({});
    setDialogo({ tipo: "alta" });
  }

  function abrirEditar(evento: MouseEvent<HTMLButtonElement>, cuenta: CuentaAdmin) {
    disparador.current = evento.currentTarget;
    setNombreEditar(cuenta.nombre);
    setRolEditar(cuenta.rol ?? "");
    setErrorNombreEditar(undefined);
    setErrorRolEditar(undefined);
    setDialogo({ tipo: "editar", cuentaId: cuenta.id });
  }

  function abrirClientes(evento: MouseEvent<HTMLButtonElement>, cuenta: CuentaAdmin) {
    disparador.current = evento.currentTarget;
    const ids = cuenta.clientes.map((c) => c.id);
    setSeleccionClientes(ids);
    setPasoClientes("formulario");
    setErrorClientes(undefined);
    setDialogo({ tipo: "clientes", cuentaId: cuenta.id });
  }

  function abrirActivo(evento: MouseEvent<HTMLButtonElement>, cuenta: CuentaAdmin) {
    disparador.current = evento.currentTarget;
    setDialogo({ tipo: "activo", cuentaId: cuenta.id });
  }

  const alternar = (ids: number[], id: number, marcada: boolean) =>
    marcada ? [...ids, id] : ids.filter((actual) => actual !== id);

  async function alEnviarAlta(evento: FormEvent) {
    evento.preventDefault();
    const rol = ROLES_ASIGNABLES.some((r) => r.valor === rolAlta)
      ? (rolAlta as RolAsignable)
      : undefined;
    const errores = {
      nombre: validarNombre(nombreAlta),
      correo: validarCorreo(correoAlta),
      rol: rol ? undefined : "Selecciona un rol.",
      clientes:
        rol && esRolCliente(rol) && seleccionAlta.length === 0
          ? "Selecciona al menos un cliente activo para una cuenta de cliente."
          : undefined,
    };
    setErroresAlta(errores);
    if (errores.nombre || errores.correo || errores.rol || errores.clientes || !rol) return;
    const ok = await ejecutar(() =>
      operaciones.alCrear({
        nombre: nombreAlta.trim(),
        correo: correoAlta.trim(),
        rol,
        cliente_ids: rol === "monitorista" ? [] : [...seleccionAlta].sort((a, b) => a - b),
      }),
    );
    if (ok) setDialogo(null);
  }

  async function alEnviarEditar(evento: FormEvent) {
    evento.preventDefault();
    if (!cuentaDelDialogo) return;
    const soloNombre = !cuentaDelDialogo.activo || esDeOperador(cuentaDelDialogo, actor);
    const errorNombre = validarNombre(nombreEditar);
    setErrorNombreEditar(errorNombre);
    const rol = ROLES_ASIGNABLES.some((r) => r.valor === rolEditar)
      ? (rolEditar as RolAsignable)
      : undefined;
    const errorRol = !soloNombre && !rol ? "Selecciona el rol de esta cuenta." : undefined;
    setErrorRolEditar(errorRol);
    if (errorNombre || errorRol) return;
    // Solo se manda lo que cambió: un nombre intacto no pisa lo que otra
    // persona haya corregido mientras tanto (R9).
    const cambios: CambiosDeUsuario = {};
    if (nombreEditar.trim() !== cuentaDelDialogo.nombre) cambios.nombre = nombreEditar.trim();
    if (!soloNombre && rol && rol !== cuentaDelDialogo.rol) cambios.rol = rol;
    if (Object.keys(cambios).length === 0) {
      setDialogo(null);
      return;
    }
    const ok = await ejecutar(() => operaciones.alEditar(cuentaDelDialogo, cambios));
    if (ok) setDialogo(null);
  }

  const catalogoDe = (cuenta: CuentaAdmin): ClienteParaAsignar[] => {
    const vistos = new Map(clientes.map((c) => [c.id, c]));
    for (const asignado of cuenta.clientes) {
      if (!vistos.has(asignado.id)) vistos.set(asignado.id, asignado);
    }
    return [...vistos.values()];
  };

  async function guardarClientes(cuenta: CuentaAdmin) {
    const ok = await ejecutar(() =>
      operaciones.alReemplazarClientes(
        cuenta,
        [...seleccionClientes].sort((a, b) => a - b),
      ),
    );
    if (ok) setDialogo(null);
  }

  async function alEnviarClientes(evento: FormEvent) {
    evento.preventDefault();
    if (!cuentaDelDialogo) return;
    const cuenta = cuentaDelDialogo;
    const catalogo = catalogoDe(cuenta);
    const activosSeleccionados = seleccionClientes.filter(
      (id) => catalogo.find((c) => c.id === id)?.activo,
    ).length;
    if (cuenta.activo && esRolCliente(cuenta.rol) && activosSeleccionados === 0) {
      setErrorClientes("Una cuenta activa de cliente necesita al menos un cliente activo.");
      return;
    }
    setErrorClientes(undefined);
    // Los retirados se calculan contra la ficha vigente, que puede haber
    // cambiado mientras el diálogo estaba abierto (R11, R23).
    const retirados = cuenta.clientes
      .map((c) => c.id)
      .filter((id) => !seleccionClientes.includes(id));
    if (retirados.length > 0 && pasoClientes === "formulario") {
      setPasoClientes("confirmar");
      return;
    }
    await guardarClientes(cuenta);
  }

  async function confirmarActivo(cuenta: CuentaAdmin) {
    const ok = await ejecutar(() => operaciones.alCambiarActivo(cuenta, !cuenta.activo));
    if (ok) setDialogo(null);
  }

  const soloNombreEditar = cuentaDelDialogo
    ? !cuentaDelDialogo.activo || esDeOperador(cuentaDelDialogo, actor)
    : false;
  const retiradosAhora =
    cuentaDelDialogo && pasoClientes === "confirmar"
      ? cuentaDelDialogo.clientes.map((c) => c.id).filter((id) => !seleccionClientes.includes(id))
      : [];

  const avisoCatalogoClientes = clientesCargando ? (
    <p aria-busy="true" className="text-cuerpo-chico text-texto-tenue wrap-break-word">
      Cargando clientes…
    </p>
  ) : errorCatalogoClientes ? (
    <Aviso
      tono="error"
      {...(alReintentarClientes
        ? {
            acciones: (
              <Boton variante="borde" onClick={alReintentarClientes}>
                Reintentar
              </Boton>
            ),
          }
        : {})}
    >
      {errorCatalogoClientes}
    </Aviso>
  ) : null;

  const avisoErrorConsulta = errorDeConsulta ? (
    <Aviso
      tono="error"
      {...(alReintentar
        ? {
            acciones: (
              <Boton variante="borde" onClick={alReintentar}>
                Reintentar
              </Boton>
            ),
          }
        : {})}
    >
      {errorDeConsulta}
    </Aviso>
  ) : null;

  const botonesFormulario = (varianteConfirmar: "principal" | "destructivo" = "principal") => (
    <div className="flex flex-wrap justify-end gap-2">
      <Boton variante="texto" disabled={ocupado} onClick={cerrar}>
        Cancelar
      </Boton>
      <Boton
        type="submit"
        variante={varianteConfirmar}
        cargando={ocupado}
        disabled={deshabilitado && !ocupado}
      >
        Confirmar
      </Boton>
    </div>
  );

  return (
    <section aria-label="Usuarios" className="flex min-w-0 flex-col gap-4">
      {!soloLectura && !cargando && usuarios.length > 0 ? (
        <div className="flex flex-wrap items-center justify-end gap-2">
          <Boton variante="principal" disabled={bloqueado} onClick={abrirAlta}>
            Agregar usuario
          </Boton>
        </div>
      ) : null}

      {dialogo === null ? aviso : null}

      {cargando ? (
        <div aria-busy="true" className="flex flex-col gap-4">
          <p className="text-cuerpo text-texto-2">Cargando administración…</p>
          <Esqueleto etiqueta="Cargando administración…" className="h-28" />
          <Esqueleto etiqueta="Cargando administración…" className="h-28" />
        </div>
      ) : errorDeConsulta && usuarios.length === 0 ? (
        avisoErrorConsulta
      ) : usuarios.length === 0 ? (
        <Vacio
          accion={
            soloLectura ? undefined : (
              <Boton variante="principal" disabled={bloqueado} onClick={abrirAlta}>
                Agregar usuario
              </Boton>
            )
          }
        >
          Aún no hay usuarios.
        </Vacio>
      ) : (
        <>
          {avisoErrorConsulta}
          <div className="w-full min-w-0 overflow-hidden rounded-tarjeta border border-borde bg-fondo">
            <Table aria-label="Tabla de usuarios">
              <TableHeader className="max-md:hidden">
                <TableRow className="hover:bg-tarjeta">
                  <TableHead scope="col">Nombre</TableHead>
                  <TableHead scope="col">Correo</TableHead>
                  <TableHead scope="col">Rol</TableHead>
                  <TableHead scope="col">Estado de acceso</TableHead>
                  <TableHead scope="col">Clientes asignados</TableHead>
                  <TableHead scope="col">Alta</TableHead>
                  <TableHead scope="col">Acciones</TableHead>
                </TableRow>
              </TableHeader>
              <TableBody>
                {usuarios.map((cuenta) => {
                  const estado = estadoDeAcceso(cuenta);
                  const acceso = ACCESO[estado.clave];
                  const reservada = esDeOperador(cuenta, actor);
                  // También un monitorista puede preparar sus clientes, por si
                  // cambia a un rol de cliente (R11).
                  const puedeAsignar = !reservada;
                  return (
                    <TableRow key={cuenta.id} className="block md:table-row">
                      <TableCell className="block md:table-cell">
                        <span className="flex min-w-0 items-center gap-2">
                          <Avatar nombre={cuenta.nombre} decorativo />
                          <span className="min-w-0 font-medium text-texto wrap-break-word">
                            <span className="md:hidden">Nombre: </span>
                            {cuenta.nombre}
                          </span>
                        </span>
                      </TableCell>
                      <TableCell className="block md:table-cell">
                        <span className="md:hidden">Correo: </span>
                        <span className="wrap-break-word">{cuenta.correo}</span>
                      </TableCell>
                      <TableCell className="block md:table-cell">
                        <span className="md:hidden">Rol: </span>
                        <span>{textoRol(cuenta.rol)}</span>
                      </TableCell>
                      <TableCell className="block md:table-cell">
                        <span className="md:hidden">Estado de acceso: </span>
                        <ChipEstado tono={acceso.tono} icono={acceso.icono}>
                          {estado.texto}
                        </ChipEstado>
                        {estado.detalle ? (
                          <span className="mt-1 block text-cuerpo-chico text-texto-tenue wrap-break-word">
                            {estado.detalle}
                          </span>
                        ) : null}
                      </TableCell>
                      <TableCell className="block whitespace-normal md:table-cell">
                        <span className="md:hidden">Clientes asignados: </span>
                        {cuenta.rol && !esRolCliente(cuenta.rol) ? (
                          <span>Alcance global por su rol</span>
                        ) : cuenta.clientes.length === 0 ? (
                          <span>Sin clientes asignados</span>
                        ) : (
                          <span className="wrap-break-word">
                            {cuenta.clientes.map((cliente, indice) => (
                              <span key={cliente.id}>
                                {indice > 0 ? ", " : ""}
                                {cliente.nombre}
                                {cliente.activo ? "" : " (inactivo)"}
                              </span>
                            ))}
                          </span>
                        )}
                      </TableCell>
                      <TableCell className="block md:table-cell">
                        <span className="md:hidden">Alta: </span>
                        <time dateTime={cuenta.created_at} className="tabular-nums">
                          {formatearFechaHora(cuenta.created_at)}
                        </time>
                      </TableCell>
                      <TableCell className="block md:table-cell">
                        {!soloLectura ? (
                          <span className="flex min-w-0 flex-wrap gap-2">
                            <Boton
                              variante="borde"
                              disabled={bloqueado}
                              onClick={(evento) => abrirEditar(evento, cuenta)}
                            >
                              Editar
                            </Boton>
                            {puedeAsignar ? (
                              <Boton
                                variante="borde"
                                disabled={bloqueado}
                                onClick={(evento) => abrirClientes(evento, cuenta)}
                              >
                                Asignar clientes
                              </Boton>
                            ) : null}
                            {!reservada && cuenta.activo ? (
                              <Boton
                                variante="destructivo"
                                disabled={bloqueado}
                                onClick={(evento) => abrirActivo(evento, cuenta)}
                              >
                                Dar de baja
                              </Boton>
                            ) : null}
                            {!reservada && !cuenta.activo ? (
                              <Boton
                                variante="borde"
                                disabled={bloqueado}
                                onClick={(evento) => abrirActivo(evento, cuenta)}
                              >
                                Reactivar
                              </Boton>
                            ) : null}
                            {reservada ? (
                              <span className="text-cuerpo-chico text-texto-tenue wrap-break-word">
                                El rol, los clientes y la activación los cambia el operador.
                              </span>
                            ) : null}
                          </span>
                        ) : null}
                      </TableCell>
                    </TableRow>
                  );
                })}
              </TableBody>
            </Table>
          </div>
        </>
      )}

      <Dialogo
        titulo="Agregar usuario"
        abierto={dialogo?.tipo === "alta"}
        alCambiar={alCambiarDialogo}
        devolverFoco={disparador}
      >
        <form onSubmit={alEnviarAlta} noValidate className="flex min-w-0 flex-col gap-4">
          <p className="text-cuerpo-chico text-texto-2 wrap-break-word">
            La ficha quedará pendiente de vinculación: el operador la invita desde Clerk y la
            vincula con este correo. Sin el vínculo, la cuenta no tiene acceso.
          </p>
          {aviso}
          <Campo
            tipo="texto"
            etiqueta="Nombre"
            obligatorio
            maxLength={150}
            value={nombreAlta}
            disabled={bloqueado}
            {...(erroresAlta.nombre ? { error: erroresAlta.nombre } : {})}
            onChange={(evento) => {
              setNombreAlta(evento.target.value);
              if (erroresAlta.nombre) setErroresAlta((e) => ({ ...e, nombre: undefined }));
            }}
          />
          <Campo
            tipo="texto"
            etiqueta="Correo"
            obligatorio
            inputMode="email"
            autoComplete="off"
            maxLength={190}
            value={correoAlta}
            disabled={bloqueado}
            {...(erroresAlta.correo ? { error: erroresAlta.correo } : {})}
            onChange={(evento) => {
              setCorreoAlta(evento.target.value);
              if (erroresAlta.correo) setErroresAlta((e) => ({ ...e, correo: undefined }));
            }}
          />
          <Campo
            tipo="seleccion"
            etiqueta="Rol"
            obligatorio
            value={rolAlta}
            disabled={bloqueado}
            {...(erroresAlta.rol ? { error: erroresAlta.rol } : {})}
            onChange={(evento) => {
              setRolAlta(evento.target.value);
              setSeleccionAlta([]);
              if (erroresAlta.rol) setErroresAlta((e) => ({ ...e, rol: undefined }));
            }}
          >
            <option value="">Selecciona un rol</option>
            {ROLES_ASIGNABLES.map((rol) => (
              <option key={rol.valor} value={rol.valor}>
                {rol.etiqueta}
              </option>
            ))}
          </Campo>
          {rolAlta === "cliente_editor" || rolAlta === "cliente_lector" ? (
            <fieldset
              className="flex min-w-0 flex-col gap-1"
              aria-describedby={erroresAlta.clientes ? idErrorClientesAlta : undefined}
              aria-invalid={erroresAlta.clientes ? true : undefined}
            >
              <legend className="font-medium text-texto">Clientes asignados</legend>
              {avisoCatalogoClientes}
              {!clientesCargando && !errorCatalogoClientes && clientes.length === 0 ? (
                <p className="text-cuerpo-chico text-texto-tenue wrap-break-word">
                  Aún no hay clientes para asignar.
                </p>
              ) : null}
              {clientesCargando
                ? null
                : clientes.map((cliente) => (
                    <Casilla
                      key={cliente.id}
                      etiqueta={cliente.activo ? cliente.nombre : `${cliente.nombre} (inactivo)`}
                      marcada={seleccionAlta.includes(cliente.id)}
                      deshabilitado={!cliente.activo || bloqueado}
                      alCambiar={(marcada) =>
                        setSeleccionAlta((ids) => alternar(ids, cliente.id, marcada))
                      }
                    />
                  ))}
              {erroresAlta.clientes ? (
                <FieldError id={idErrorClientesAlta}>
                  <CircleAlert aria-hidden="true" className="size-4 shrink-0" />
                  {erroresAlta.clientes}
                </FieldError>
              ) : null}
            </fieldset>
          ) : null}
          {rolAlta === "monitorista" ? (
            <Aviso tono="info">
              Como monitorista, su alcance es global: no necesita clientes asignados.
            </Aviso>
          ) : null}
          {botonesFormulario()}
        </form>
      </Dialogo>

      <Dialogo
        titulo="Editar usuario"
        abierto={dialogo?.tipo === "editar"}
        alCambiar={alCambiarDialogo}
        devolverFoco={disparador}
      >
        {cuentaDelDialogo ? (
          <form onSubmit={alEnviarEditar} noValidate className="flex min-w-0 flex-col gap-4">
            <p className="text-cuerpo-chico text-texto-2 wrap-break-word">
              {cuentaDelDialogo.nombre} · {cuentaDelDialogo.correo}
            </p>
            {aviso}
            <Campo
              tipo="texto"
              etiqueta="Nombre"
              obligatorio
              maxLength={150}
              value={nombreEditar}
              disabled={bloqueado}
              {...(errorNombreEditar ? { error: errorNombreEditar } : {})}
              onChange={(evento) => {
                setNombreEditar(evento.target.value);
                if (errorNombreEditar) setErrorNombreEditar(undefined);
              }}
            />
            {soloNombreEditar ? (
              <Aviso tono="info">
                {cuentaDelDialogo.activo
                  ? "Esta cuenta se administra con el operador: aquí solo puedes cambiar el nombre. El rol, los clientes y la activación los cambia el operador."
                  : "Esta cuenta está inactiva: aquí solo puedes cambiar el nombre. Reactívala para poder cambiar su rol."}
              </Aviso>
            ) : (
              <Campo
                tipo="seleccion"
                etiqueta="Rol"
                obligatorio
                value={rolEditar}
                disabled={bloqueado}
                {...(errorRolEditar ? { error: errorRolEditar } : {})}
                onChange={(evento) => {
                  setRolEditar(evento.target.value);
                  if (errorRolEditar) setErrorRolEditar(undefined);
                }}
              >
                <option value="">Selecciona un rol</option>
                {ROLES_ASIGNABLES.map((rol) => (
                  <option key={rol.valor} value={rol.valor}>
                    {rol.etiqueta}
                  </option>
                ))}
              </Campo>
            )}
            {botonesFormulario()}
          </form>
        ) : null}
      </Dialogo>

      <Dialogo
        titulo="Asignar clientes"
        abierto={dialogo?.tipo === "clientes"}
        alCambiar={alCambiarDialogo}
        devolverFoco={disparador}
      >
        {cuentaDelDialogo && pasoClientes === "formulario" ? (
          <form onSubmit={alEnviarClientes} noValidate className="flex min-w-0 flex-col gap-4">
            <p className="text-cuerpo-chico text-texto-2 wrap-break-word">
              {cuentaDelDialogo.nombre} · {cuentaDelDialogo.correo}
            </p>
            {aviso}
            {cuentaDelDialogo.rol === "monitorista" ? (
              <Aviso tono="info">
                Su alcance es global mientras sea monitorista. Estos clientes se usarán si cambia a
                un rol de cliente.
              </Aviso>
            ) : null}
            <fieldset
              className="flex min-w-0 flex-col gap-1"
              aria-describedby={errorClientes ? idErrorClientesAsignar : undefined}
              aria-invalid={errorClientes ? true : undefined}
            >
              <legend className="font-medium text-texto">Clientes asignados</legend>
              <p className="text-cuerpo-chico text-texto-tenue wrap-break-word">
                Se guardará el conjunto completo de clientes marcados.
              </p>
              {avisoCatalogoClientes}
              {catalogoDe(cuentaDelDialogo).map((cliente) => (
                <Casilla
                  key={cliente.id}
                  etiqueta={cliente.activo ? cliente.nombre : `${cliente.nombre} (inactivo)`}
                  marcada={seleccionClientes.includes(cliente.id)}
                  deshabilitado={
                    bloqueado || (!cliente.activo && !seleccionClientes.includes(cliente.id))
                  }
                  alCambiar={(marcada) =>
                    setSeleccionClientes((ids) => alternar(ids, cliente.id, marcada))
                  }
                />
              ))}
              {errorClientes ? (
                <FieldError id={idErrorClientesAsignar}>
                  <CircleAlert aria-hidden="true" className="size-4 shrink-0" />
                  {errorClientes}
                </FieldError>
              ) : null}
            </fieldset>
            {botonesFormulario()}
          </form>
        ) : null}
        {cuentaDelDialogo && pasoClientes === "confirmar" ? (
          <div className="flex min-w-0 flex-col gap-4">
            <p className="text-cuerpo-chico text-texto-2 wrap-break-word">
              Vas a quitar asignaciones de {cuentaDelDialogo.nombre} ({cuentaDelDialogo.correo}):
            </p>
            <ul className="flex min-w-0 flex-col gap-1">
              {retiradosAhora.map((id) => {
                const cliente = catalogoDe(cuentaDelDialogo).find((c) => c.id === id);
                return (
                  <li key={id} className="text-cuerpo-chico text-texto wrap-break-word">
                    {cliente?.nombre ?? `Cliente ${id}`}
                  </li>
                );
              })}
            </ul>
            <Aviso tono="info">
              {cuentaDelDialogo.nombre} dejará de ver los datos de estos clientes en sus próximas
              consultas, aunque conserve una sesión ya iniciada.
            </Aviso>
            {aviso}
            <div className="flex flex-wrap justify-end gap-2">
              <Boton
                variante="texto"
                disabled={ocupado}
                onClick={() => setPasoClientes("formulario")}
              >
                Cancelar
              </Boton>
              <Boton
                variante="principal"
                cargando={ocupado}
                disabled={deshabilitado && !ocupado}
                onClick={() => void guardarClientes(cuentaDelDialogo)}
              >
                Confirmar
              </Boton>
            </div>
          </div>
        ) : null}
      </Dialogo>

      <Dialogo
        titulo={
          cuentaDelDialogo && !cuentaDelDialogo.activo ? "Reactivar usuario" : "Dar de baja usuario"
        }
        abierto={dialogo?.tipo === "activo"}
        alCambiar={alCambiarDialogo}
        devolverFoco={disparador}
      >
        {cuentaDelDialogo ? (
          <div className="flex min-w-0 flex-col gap-4">
            {cuentaDelDialogo.activo ? (
              <p className="text-cuerpo-chico text-texto-2 wrap-break-word">
                Se dará de baja a {cuentaDelDialogo.nombre} ({cuentaDelDialogo.correo}). Perderá el
                acceso a Tracker de inmediato, incluso con una sesión ya iniciada. Su ficha, su
                historial, sus clientes asignados y su vínculo se conservan: podrás reactivarla.
              </p>
            ) : (
              <p className="text-cuerpo-chico text-texto-2 wrap-break-word">
                Se reactivará a {cuentaDelDialogo.nombre} ({cuentaDelDialogo.correo}). Volverá a
                tener acceso si la cuenta está vinculada y tiene rol efectivo.
                {esRolCliente(cuentaDelDialogo.rol)
                  ? " Una cuenta de cliente activa necesita al menos un cliente activo asignado."
                  : ""}
              </p>
            )}
            {aviso}
            <div className="flex flex-wrap justify-end gap-2">
              <Boton variante="texto" disabled={ocupado} onClick={cerrar}>
                Cancelar
              </Boton>
              <Boton
                variante={cuentaDelDialogo.activo ? "destructivo" : "principal"}
                cargando={ocupado}
                disabled={deshabilitado && !ocupado}
                onClick={() => void confirmarActivo(cuentaDelDialogo)}
              >
                Confirmar
              </Boton>
            </div>
          </div>
        ) : null}
      </Dialogo>
    </section>
  );
}
