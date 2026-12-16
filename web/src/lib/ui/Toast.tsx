// El proveedor vive dentro de cada sesión. Un cambio de pantalla conserva
// la confirmación y un cambio de cuenta la descarta.
import { Toast as Base } from "@base-ui/react/toast";
import { BellRing, CircleCheck, X } from "lucide-react";
import { createContext, useContext, useState, type ReactNode } from "react";

/** Segundo argumento `true`: aviso informativo (sin ícono de éxito). */
const Contexto = createContext<((texto: string, esAviso?: boolean) => void) | null>(null);
export const useConfirmacion = () => useContext(Contexto);

export function Confirmaciones({ children }: { children: ReactNode }) {
  const [gestor] = useState(() => Base.createToastManager());
  return (
    <Base.Provider toastManager={gestor} timeout={6000} limit={1}>
      <Contexto.Provider
        value={(texto, esAviso) =>
          gestor.add({ title: texto, data: { esAviso: esAviso ?? false } })
        }
      >
        {children}
      </Contexto.Provider>
      <Toast />
    </Base.Provider>
  );
}

function Toast() {
  const { toasts } = Base.useToastManager();
  return (
    <Base.Portal>
      <Base.Viewport
        aria-label="Confirmaciones"
        className="pointer-events-none fixed inset-x-4 bottom-24 z-50 mx-auto flex max-w-lg flex-col gap-2 md:bottom-6"
      >
        {toasts.map((t) => (
          <Base.Root
            key={t.id}
            toast={t}
            aria-modal={undefined}
            // Conservar el anuncio de estado en el contenedor de Base UI.
            // oxlint-disable-next-line jsx-a11y/prefer-tag-over-role
            role="status"
            className="pointer-events-auto flex min-w-0 items-center gap-3 rounded-chip bg-negro py-2 pr-2 pl-4 text-blanco shadow-toast transition motion-safe:data-starting-style:translate-y-2 data-starting-style:opacity-0 data-ending-style:opacity-0 motion-reduce:transition-none"
          >
            {(t as { data?: { esAviso?: boolean } }).data?.esAviso ? (
              <BellRing aria-hidden="true" className="size-5 shrink-0" />
            ) : (
              <CircleCheck aria-hidden="true" className="size-5 shrink-0" />
            )}
            <Base.Title className="min-w-0 flex-1 text-cuerpo-chico wrap-break-word" />
            <Base.Close
              aria-hidden={false}
              aria-label="Cerrar confirmación"
              className="grid size-11 shrink-0 place-items-center rounded-icono focus-visible:foco"
            >
              <X aria-hidden="true" className="size-5" />
            </Base.Close>
          </Base.Root>
        ))}
      </Base.Viewport>
    </Base.Portal>
  );
}
