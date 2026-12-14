---
tags: [maps, mermaid, producto]
---

# Flujo de vida de un viaje

> Cómo recorre un viaje el sistema, desde que el cliente lo programa hasta que
> monitoreo lo cierra. Cada carril es quién actúa. Sale de `docs/product.md`
> (§4 y §6) y del comportamiento actual del PHP (`docs/api-legacy.md`), que la
> app nueva conserva salvo que una spec diga otra cosa. Los pasos punteados son
> **nuevos** (motor de reglas).

## 1. Programar y seguir un viaje

```mermaid
flowchart TD
    subgraph CLIENTE["Cliente editor"]
        A1["Captura el viaje: folio, unidad, operador<br/>y tramos con sus horarios programados"]
        A9["Corrige la captura"]
    end

    subgraph API["tracker (API)"]
        B1{"¿Es de uno de sus clientes,<br/>los horarios van en orden<br/>y la unidad está libre?"}
        B2["Viaje <b>planificado</b><br/>tramos <b>pendiente</b>"]
        B3["Bitácora de eventos:<br/>quién, cuándo, antes y después"]
        B4["Avisa a monitoreo:<br/>planificación registrada"]
        B5["Tramo <b>en_curso</b><br/>viaje <b>en_curso</b>"]
        B6{"¿Quedan tramos<br/>pendientes?"}
        B7["Activa el siguiente tramo"]
        B8["Viaje <b>completado</b>"]
        R1["Motor de reglas: salida tarde,<br/>cita en riesgo, GPS sin reporte"]
    end

    subgraph MONITOREO["Monitorista"]
        C1["Ve el viaje en Inicio y Despacho"]
        C2["Registra lo real del tramo:<br/>salida de patio, cita, carga, descarga"]
        C3["Registra GPS e incidencias"]
        C4["Completa el tramo"]
        C5{"Acción propuesta:<br/>¿aprobar, editar o descartar?"}
    end

    A1 --> B1
    B1 -->|"no: error que dice qué corregir"| A9
    A9 --> B1
    B1 -->|"sí"| B2
    B2 --> B3
    B2 --> B4
    B4 --> C1
    C1 --> C2
    C2 --> B5
    B5 --> C3
    C3 --> C4
    C4 --> B6
    B6 -->|"sí"| B7
    B7 --> C2
    B6 -->|"no"| B8
    B8 --> B3

    B2 -.-> R1
    B5 -.-> R1
    R1 -.->|"alerta"| C5
    C5 -.->|"la decide una persona"| B3

    classDef nuevo stroke-dasharray:6 4,stroke-width:2px
    class R1,C5 nuevo
```

Cada cambio de lo real también pasa por la bitácora de eventos; el diagrama solo
lo dibuja al crear y al cerrar para no llenarlo de flechas.

## 2. Cambios, cancelación y reapertura

```mermaid
flowchart TD
    X1["Cliente quiere cambiar<br/>lo programado de un tramo"]
    X2{"¿El tramo todavía<br/>se puede editar?"}
    X3["Lo edita directamente<br/>(solo columnas programadas)"]
    X4["Crea una solicitud de edición<br/>con motivo"]
    X5{"Admin la revisa"}
    X6["Aplicada: se copian<br/>los cambios al tramo"]
    X7["Rechazada, con comentario"]

    X1 --> X2
    X2 -->|"sí"| X3
    X2 -->|"no"| X4
    X4 --> X5
    X5 -->|"aplicar"| X6
    X5 -->|"rechazar"| X7

    Y1["Monitoreo cancela el viaje"]
    Y2["Los tramos no completados<br/>pasan a cancelado"]
    Y3["Admin reabre el viaje<br/>con motivo (10 a 500 caracteres)"]
    Y4["Los tramos elegidos vuelven<br/>a en_curso o pendiente"]

    Y1 --> Y2
    Y2 -.-> Y3
    Y3 --> Y4

    Z1["Cliente intenta escribir un real,<br/>GPS o una incidencia"]
    Z2["403: la API lo impide<br/>(regla de oro)"]
    Z1 --> Z2

    EV[("Bitácora de eventos")]
    X3 --> EV
    X6 --> EV
    X7 --> EV
    Y2 --> EV
    Y4 --> EV

    classDef bloqueo fill:#fdecec,stroke:#b42318,color:#7a271a
    class Z2 bloqueo
```

## Reglas que el flujo hace cumplir

- **Regla de oro:** el cliente escribe lo programado; lo real, el GPS y las
  incidencias solo los escribe monitoreo. La API lo impide, no solo la
  pantalla.
- **Orden de horarios:** salida de patio < cita de carga < salida de carga <
  descarga. Lo valida el servidor.
- **Unidad libre:** una unidad no puede tener dos viajes que se empalmen.
- **Las reglas proponen y una persona decide:** ninguna regla cambia un viaje
  sola.
- **Cuándo deja de poder editarse un tramo** y si la reapertura sigue siendo
  solo de `admin` se fija en las specs de `migracion-portal-cliente` y
  `migracion-escritura-monitoreo`.
- Los estados exactos y quién los mueve están en
  [estados-viaje.md](estados-viaje.md).
