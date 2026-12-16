// Campo de tracker (sistema-de-diseno, R13–R18) sobre el Field de shadcn:
// etiqueta, ayuda, control y error, en ese orden. Los atributos nativos
// (name, value, onChange, onBlur…) pasan al control: es lo que da un campo de
// TanStack Form.
import { CircleAlert, Search } from "lucide-react";
import { useId, type ComponentProps, type ReactNode } from "react";

import { Field, FieldDescription, FieldError, FieldLabel } from "./shadcn/field";
import { Input } from "./shadcn/input";
import { InputGroup, InputGroupAddon, InputGroupInput } from "./shadcn/input-group";
import { NativeSelect } from "./shadcn/native-select";

export type TipoCampo = "texto" | "fecha" | "hora" | "seleccion" | "busqueda";

/** Lo que pone Campo en el control: no se pasa desde fuera. */
type Propias = "type" | "className" | "required" | "disabled" | "aria-invalid" | "aria-describedby";

interface Comunes {
  etiqueta: string;
  /** Bajo la etiqueta, en texto-tenue (R14). */
  ayuda?: string;
  /** Debajo del control; sin texto no hay estado de error (R15). */
  error?: string;
  obligatorio?: boolean;
  disabled?: boolean;
  className?: string;
}

interface DeTexto extends Comunes, Omit<ComponentProps<"input">, Propias> {
  tipo: "texto" | "fecha" | "hora";
  etiquetaOculta?: undefined;
}

interface DeBusqueda extends Comunes, Omit<ComponentProps<"input">, Propias> {
  tipo: "busqueda";
  /** Solo en búsqueda: la etiqueta queda para el lector de pantalla (R17). */
  etiquetaOculta?: boolean;
}

interface DeSeleccion extends Comunes, Omit<ComponentProps<"select">, Propias> {
  tipo: "seleccion";
  children: ReactNode;
  etiquetaOculta?: undefined;
}

export type PropsDeCampo = DeTexto | DeBusqueda | DeSeleccion;

const TIPO_DE_INPUT = { texto: "text", fecha: "date", hora: "time", busqueda: "search" } as const;

export function Campo(props: PropsDeCampo) {
  const generado = useId();
  const { etiqueta, ayuda, error, obligatorio = false, disabled = false, className } = props;
  const idControl = props.id ?? `${generado}control`;
  const idAyuda = `${generado}ayuda`;
  const idError = `${generado}error`;
  const hayAyuda = Boolean(ayuda?.trim());
  const hayError = Boolean(error?.trim());
  const descrito = [hayAyuda ? idAyuda : "", hayError ? idError : ""].filter(Boolean).join(" ");
  const delControl = {
    id: idControl,
    required: obligatorio || undefined,
    disabled: disabled || undefined,
    "aria-invalid": hayError || undefined,
    "aria-describedby": descrito || undefined,
  };

  let control: ReactNode;
  if (props.tipo === "seleccion") {
    const { tipo: _t, etiqueta: _e, ayuda: _a, error: _r, obligatorio: _o, ...nativas } = props;
    control = <NativeSelect {...nativas} {...delControl} className={undefined} />;
  } else {
    const {
      tipo,
      etiqueta: _e,
      ayuda: _a,
      error: _r,
      obligatorio: _o,
      etiquetaOculta: _x,
      ...nativas
    } = props;
    control =
      tipo === "busqueda" ? (
        <InputGroup>
          <InputGroupAddon htmlFor={idControl} aria-hidden="true">
            <Search aria-hidden="true" className="size-4" />
          </InputGroupAddon>
          <InputGroupInput {...nativas} {...delControl} type="search" className={undefined} />
        </InputGroup>
      ) : (
        <Input {...nativas} {...delControl} type={TIPO_DE_INPUT[tipo]} className={undefined} />
      );
  }

  return (
    <Field
      className={className}
      data-invalid={hayError || undefined}
      data-disabled={disabled || undefined}
    >
      <FieldLabel htmlFor={idControl} className={props.etiquetaOculta ? "sr-only" : undefined}>
        {etiqueta}
        {obligatorio ? (
          <>
            {" "}
            <span className="font-normal text-texto-tenue">(obligatorio)</span>
          </>
        ) : null}
      </FieldLabel>
      {hayAyuda ? <FieldDescription id={idAyuda}>{ayuda}</FieldDescription> : null}
      {control}
      {hayError ? (
        <FieldError id={idError}>
          <CircleAlert aria-hidden="true" className="size-4 shrink-0" />
          {error}
        </FieldError>
      ) : null}
    </Field>
  );
}
