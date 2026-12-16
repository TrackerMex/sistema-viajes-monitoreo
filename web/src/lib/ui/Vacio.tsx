import type { ReactNode } from "react";
import { Empty } from "./shadcn/empty";

export function Vacio({ children, accion }: { children: string; accion?: ReactNode }) {
  return (
    <Empty>
      <output>{children}</output>
      {accion}
    </Empty>
  );
}
