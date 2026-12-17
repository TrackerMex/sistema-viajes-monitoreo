# Interfaz de MapaTracker (para Parte 4)

Componente: `web/src/lib/ui/MapaTracker.tsx`

## Export diferido (obligatorio para mantener el bundle principal <= 500 KB)

`maplibre-gl` y su CSS se cargan de forma dinámica dentro de `MapaTracker.tsx`. Además, `MapaTracker` tiene exportación por defecto (`export default MapaTracker`) y nombrada (`export { MapaTracker }`) para poder cargarlo con `React.lazy`:

```tsx
import { Suspense, lazy } from "react";

const MapaTracker = lazy(() => import("../lib/ui/MapaTracker"));
// o desde una ruta en web/src/routes/_monitoreo/:
// const MapaTracker = lazy(() => import("../../lib/ui/MapaTracker"));
```

Envuelve `<MapaTracker ... />` en `<Suspense fallback={<Esqueleto ... />}>`.

## Props (`PropsDeMapaTracker`)

```ts
export type EstadoTonoMapa = "ok" | "riesgo" | "retraso" | "detenido" | "neutro";

export interface MarcadorMapa {
  id: number | string;
  unidadId?: number;
  economico: string;
  estadoTexto: string;
  tono: EstadoTonoMapa;
  lat: number;
  lng: number;
  seleccionado?: boolean;
}

export interface ParadaMapa {
  tipo: "origen" | "destino" | "parada";
  etiqueta: string;
  lat: number;
  lng: number;
}

export interface PropsDeMapaTracker {
  marcadores?: readonly MarcadorMapa[] | undefined;
  paradas?: readonly ParadaMapa[] | undefined;
  trazaReal?: readonly [number, number][] | undefined;
  tramoProgramado?: readonly [number, number][] | undefined;
  geocodificado?: boolean | undefined; // si es false, muestra aviso "Falta georreferenciar esta ruta personalizada."
  conRetraso?: boolean | undefined;
  alSeleccionar?: ((marcador: MarcadorMapa) => void) | undefined;
  altura?: string | undefined; // default "460px" (se aplica directo como CSS height)
  etiqueta?: string | undefined; // aria-label del mapa
  controlesIzquierda?: boolean | undefined; // mueve +, -, centrar a la izquierda
  sinEstadoSinGps?: boolean | undefined; // oculta el renglón «Sin GPS» de la leyenda (enlace público)
}
```

También se exporta `LEYENDA_MAPA`, `ICONO_ESTADO_MAPA` y `FichaUnidad` (`web/src/lib/ui/FichaUnidad.tsx`).
