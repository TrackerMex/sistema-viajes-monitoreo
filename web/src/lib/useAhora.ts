import { useEffect, useState } from "react";

export function useAhora() {
  const [ahora, actualizar] = useState(() => new Date());
  useEffect(() => {
    const reloj = setTimeout(() => actualizar(new Date()), 60000 - (Date.now() % 60000));
    return () => clearTimeout(reloj);
  }, [ahora]);
  return ahora;
}
