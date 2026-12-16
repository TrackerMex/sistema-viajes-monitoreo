// PantallaDePaso de tracker (sistema-de-diseno, R24): para /entrar,
// /sin-acceso, /doble-factor y los avisos de falla. Página en fondo, el logo
// arriba (imagen, no enlace) y el contenido en ancho de lectura.
import type { ReactNode } from "react";

import { Logo } from "./Logo";

export function PantallaDePaso({ children }: { children: ReactNode }) {
  return (
    <div className="min-h-dvh bg-fondo text-texto">
      <main className="mx-auto flex max-w-prose min-w-0 flex-col gap-6 px-4 py-8">
        <Logo />
        {children}
      </main>
    </div>
  );
}
