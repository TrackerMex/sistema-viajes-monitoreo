---
tags: [maps, mermaid, producto]
---

# Estados del viaje, del tramo y de la solicitud de edición

> Qué estados existen y qué los mueve. Es el comportamiento actual del PHP
> (`docs/api-legacy.md`: `completar_tramo`, `actualizar_tramo`,
> `cambiar_estado_viaje.php`, `reabrir_viaje.php` y las solicitudes de
> edición). La app nueva lo conserva por paridad salvo que una spec diga otra
> cosa. Los estados son los mismos tipos enumerados de
> `db/migrations/0001_base.sql`.

## Viaje

```mermaid
stateDiagram-v2
    [*] --> planificado: el cliente lo captura
    planificado --> en_curso: monitoreo registra<br/>el primer real de un tramo
    en_curso --> completado: se completa el último tramo,<br/>o monitoreo lo marca completado
    planificado --> cancelado: se cancela
    en_curso --> cancelado: se cancela
    completado --> en_curso: reapertura de tramos completados
    cancelado --> completado: reapertura, si todos los<br/>tramos activos quedan completados
    cancelado --> planificado: reapertura, si ningún tramo<br/>queda completado ni en curso
    cancelado --> en_curso: reapertura, en los demás casos
    completado --> [*]
    cancelado --> [*]
```

- El estado del viaje **se sincroniza con sus tramos** cada vez que cambia uno.
- **Cancelar** pasa a `cancelado` todo tramo que no esté `completado`.
  Marcar el viaje `completado` a mano pasa sus tramos `pendiente` y `en_curso`
  a `completado`.
- **Reabrir** pide motivo (10 a 500 caracteres) y queda en `viaje_reaperturas`.
  Hoy lo hace solo `admin`.
- **Cancelar desde el Planificador** (el cliente) hoy cancela también los
  tramos completados; desde la Bitácora, no. La app nueva tendrá una sola regla:
  la decide la spec de `migracion-escritura-monitoreo`.

## Tramo

```mermaid
stateDiagram-v2
    [*] --> pendiente: se captura con el viaje
    pendiente --> en_curso: monitoreo registra un real,<br/>o se completa el tramo anterior
    en_curso --> pendiente: se borran todos sus reales
    en_curso --> completado: monitoreo lo completa
    pendiente --> completado: monitoreo lo completa
    pendiente --> cancelado: se cancela el viaje
    en_curso --> cancelado: se cancela el viaje
    completado --> en_curso: reapertura
    cancelado --> en_curso: reapertura (tiene reales)
    cancelado --> pendiente: reapertura (sin reales)
```

- Al **completar** un tramo se activa el siguiente `pendiente`, si ningún otro
  está `en_curso`.
- Solo hay un tramo `en_curso` a la vez en el flujo normal.

## Solicitud de edición de tramo

```mermaid
stateDiagram-v2
    [*] --> pendiente: el cliente la crea con motivo<br/>y los campos que quiere cambiar
    pendiente --> en_revision: admin la toma
    pendiente --> aplicada: admin la aplica
    en_revision --> aplicada: admin la aplica
    pendiente --> rechazada: admin la rechaza con comentario
    en_revision --> rechazada: admin la rechaza con comentario
    aplicada --> [*]
    rechazada --> [*]
    cancelada --> [*]
```

- **`cancelada`** existe en la base, pero hoy ningún PHP pone una solicitud en
  ese estado. La spec que porte las solicitudes decide si se usa o se quita.
- Una solicitud **aplicada** copia los cambios al tramo (`despachos` y
  `viaje_tramos`) y queda en la bitácora de eventos.

## Papelera (aparte del estado)

Eliminar un viaje o un tramo no cambia su estado: lo marca con `eliminado_at`,
motivo y quién lo hizo, y lo saca de las listas. Desde la papelera, `admin` lo
restaura. Por eso la papelera no aparece en los diagramas de arriba.
