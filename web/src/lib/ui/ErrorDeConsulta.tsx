import { ErrorDeApi } from "../auth/api";
import { Aviso } from "./Aviso";
import { Boton } from "./Boton";
import { EnlaceBoton } from "./EnlaceBoton";

export function ErrorDeConsulta({
  error,
  mensaje,
  reintentar,
}: {
  error: Error;
  mensaje: string;
  reintentar: () => void;
}) {
  if (error instanceof ErrorDeApi && error.estado === 403)
    return (
      <Aviso
        tono="error"
        titulo="Sin permiso"
        acciones={<EnlaceBoton to="/inicio">Volver a Inicio</EnlaceBoton>}
      >
        Tu cuenta no tiene permiso para consultar estos datos.
      </Aviso>
    );
  if (error instanceof ErrorDeApi && error.estado === 401)
    return (
      <Aviso
        tono="error"
        titulo="Sin permiso"
        acciones={<EnlaceBoton to="/entrar">Volver a entrar</EnlaceBoton>}
      >
        Tu sesión venció.
      </Aviso>
    );
  return (
    <Aviso
      tono="error"
      acciones={
        <Boton variante="borde" onClick={reintentar}>
          Reintentar
        </Boton>
      }
    >
      {mensaje} Vuelve a intentarlo.
    </Aviso>
  );
}
