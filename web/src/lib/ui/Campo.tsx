// Campo de tracker (sistema-de-diseno, R13–R18) sobre el Field de shadcn:
// etiqueta, ayuda, control y error, en ese orden. Los atributos nativos
// (name, value, onChange, onBlur…) pasan al control: es lo que da un campo de
// TanStack Form.
import { CircleAlert, Search } from "lucide-react";
import { useId, useState, type ComponentProps, type ReactNode } from "react";

import { Field, FieldDescription, FieldError, FieldLabel } from "./shadcn/field";
import { Input } from "./shadcn/input";
import { InputGroup, InputGroupAddon, InputGroupInput } from "./shadcn/input-group";
import { NativeSelect } from "./shadcn/native-select";

export type TipoCampo =
  | "texto"
  | "fecha"
  | "hora"
  | "seleccion"
  | "busqueda"
  | "multilinea"
  | "archivo";

/** Lo que pone Campo en el control: no se pasa desde fuera. */
type Propias = "type" | "className" | "required" | "disabled" | "aria-invalid" | "aria-describedby";

interface Comunes {
  etiqueta: string;
  /** Bajo la etiqueta, en texto-tenue (R14). */
  ayuda?: string | undefined;
  /** Debajo del control; sin texto no hay estado de error (R15). */
  error?: string | undefined;
  obligatorio?: boolean;
  disabled?: boolean;
  className?: string;
}

interface DeTexto extends Comunes, Omit<ComponentProps<"input">, Propias> {
  tipo: "texto" | "fecha" | "hora";
  etiquetaOculta?: boolean | undefined;
}

interface DeBusqueda extends Comunes, Omit<ComponentProps<"input">, Propias> {
  tipo: "busqueda";
  /** Solo en búsqueda: la etiqueta queda para el lector de pantalla (R17). */
  etiquetaOculta?: boolean;
}

interface DeSeleccion extends Comunes, Omit<ComponentProps<"select">, Propias> {
  tipo: "seleccion";
  children: ReactNode;
  etiquetaOculta?: boolean | undefined;
}

interface DeMultilinea extends Comunes, Omit<ComponentProps<"textarea">, Propias> {
  tipo: "multilinea";
  etiquetaOculta?: undefined;
}

interface DeArchivo extends Comunes, Omit<ComponentProps<"input">, Propias> {
  tipo: "archivo";
  etiquetaOculta?: undefined;
}

export type PropsDeCampo = DeTexto | DeBusqueda | DeSeleccion | DeMultilinea | DeArchivo;

const TIPO_DE_INPUT = { texto: "text", fecha: "date", hora: "time", busqueda: "search" } as const;

export function Campo(props: PropsDeCampo) {
  const generado = useId();
  const [nombreArchivo, setNombreArchivo] = useState("");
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
    const {
      tipo: _t,
      etiqueta: _e,
      ayuda: _a,
      error: _r,
      obligatorio: _o,
      etiquetaOculta: _x,
      ...nativas
    } = props;
    control = <NativeSelect {...nativas} {...delControl} className={undefined} />;
  } else if (props.tipo === "archivo") {
    const { tipo: _t, etiqueta: _e, ayuda: _a, error: _r, obligatorio: _o, ...nativas } = props;
    // Control propio en español (el nativo dice «Choose File»): una etiqueta-botón
    // abre el selector, el nombre elegido se ve una vez junto a él y el valor se
    // limpia al elegir para que volver a elegir el mismo archivo dispare de
    // nuevo (3c/H6). La ayuda va debajo (3c/8) para alinear las etiquetas en fila.
    control = (
      <span className="flex min-w-0 flex-wrap items-center gap-3">
        <label
          htmlFor={idControl}
          className="inline-flex min-h-11 cursor-pointer items-center rounded-campo border border-borde-control bg-fondo px-4 text-cuerpo font-medium text-texto transition-colors hover:bg-control focus-within:foco motion-reduce:transition-none"
        >
          Elegir archivo XLSX
        </label>
        <Input
          {...nativas}
          {...delControl}
          type="file"
          className="sr-only"
          onChange={(evento) => {
            setNombreArchivo(evento.currentTarget.files?.[0]?.name ?? "");
            nativas.onChange?.(evento);
            evento.currentTarget.value = "";
          }}
        />
        <span className="min-w-0 text-cuerpo-chico text-texto-2 wrap-anywhere">
          {nombreArchivo || "Ningún archivo elegido"}
        </span>
      </span>
    );
  } else if (props.tipo === "multilinea") {
    const { tipo: _t, etiqueta: _e, ayuda: _a, error: _r, obligatorio: _o, ...nativas } = props;
    control = (
      <textarea
        {...nativas}
        {...delControl}
        rows={props.rows ?? 3}
        className="min-h-11 w-full min-w-0 rounded-campo border border-borde-control bg-fondo px-3 py-2 text-cuerpo text-texto transition-colors outline-none placeholder:text-texto-tenue focus-visible:foco disabled:pointer-events-none disabled:cursor-not-allowed disabled:bg-control disabled:text-texto-tenue aria-invalid:border-retraso motion-reduce:transition-none"
      />
    );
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
      {hayAyuda && props.tipo !== "archivo" ? (
        <FieldDescription id={idAyuda}>{ayuda}</FieldDescription>
      ) : null}
      {control}
      {hayAyuda && props.tipo === "archivo" ? (
        <FieldDescription id={idAyuda}>{ayuda}</FieldDescription>
      ) : null}
      {hayError ? (
        <FieldError id={idError}>
          <CircleAlert aria-hidden="true" className="size-4 shrink-0" />
          {error}
        </FieldError>
      ) : null}
    </Field>
  );
}
