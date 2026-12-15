---
tags: [maps, mermaid, seguridad]
---

# Secuencia del login y de una petición con permisos

> Cómo entra un usuario y cómo decide la API qué puede ver. Clerk solo dice
> **quién es** el usuario; **qué puede hacer** (rol, clientes, regla de oro)
> vive en PostgreSQL. Sale de la decisión de `docs/stack.md` (2026-12-14) y de
> `docs/product.md` §6, con los detalles de la spec de `migracion-auth-roles`:
> el token viaja en la cabecera `Authorization` (la API ignora las cookies) y el
> id de Clerk de cada usuario está en `vinculos_clerk`.

```mermaid
sequenceDiagram
    autonumber
    actor U as Usuario
    participant W as Web (React)
    participant C as Clerk
    participant A as API (Axum)
    participant P as PostgreSQL

    U->>W: Abre tracker
    W->>C: ¿Hay una sesión activa?
    alt Sin sesión
        W->>U: Pantalla de inicio de sesión (de Clerk)
        U->>C: Correo y contraseña, y segundo factor si lo activó
        Note over U,C: Los usuarios importados del PHP<br/>entran con su contraseña de siempre
        C-->>W: Sesión iniciada
    end
    W->>C: Pide el token de sesión
    C-->>W: Token firmado de vida corta (se renueva solo)

    W->>A: GET /api/v2/auth/yo con Authorization: Bearer <token>
    A-->>W: Nombre, rol y clientes (el rol solo sale de aquí)
    W->>U: Lleva a Inicio (monitoreo) o a Mis viajes (cliente)

    U->>W: Abre Mis viajes
    W->>A: GET /api/v2/viajes con Authorization: Bearer <token>
    A->>A: Verifica firma, vencimiento y emisor<br/>con las llaves públicas de Clerk (en caché)
    alt Token ausente, vencido o inválido
        A-->>W: 401 sin_sesion
        W->>U: Cierra la sesión y vuelve al inicio de sesión
    else Token válido
        A->>P: ¿Quién es este usuario de Clerk? (vinculos_clerk)
        P-->>A: Rol efectivo y clientes asignados
        alt Sin vínculo, usuario inactivo o sin rol efectivo
            A-->>W: 403 sin_acceso
            W->>U: «Tu cuenta no tiene acceso»
        else Admin o monitorista sin segundo factor en la sesión
            A-->>W: 403 doble_factor_requerido
            W->>U: «Activa el doble factor»
        else Rol sin permiso para la ruta
            Note right of A: Por ejemplo, un cliente lector<br/>en una ruta de monitoreo
            A-->>W: 403 sin_permiso
        else Permitido
            A->>P: Consulta filtrada por sus clientes,<br/>con el usuario fijado para RLS
            Note over A,P: RLS es la segunda barrera: aunque la consulta<br/>olvidara el filtro, la base no devuelve<br/>filas de otro cliente
            P-->>A: Solo filas de sus clientes
            A-->>W: 200 con los viajes
            W->>U: Muestra sus viajes
        end
    end
```

## Escritura: dónde actúa la regla de oro

```mermaid
sequenceDiagram
    autonumber
    actor CE as Cliente editor
    participant A as API (Axum)
    participant P as PostgreSQL

    CE->>A: PATCH tramo con cita_carga (programado)
    A->>A: Token válido, rol cliente_editor,<br/>el tramo es de uno de sus clientes
    A->>P: Guarda y escribe en la bitácora de eventos
    A-->>CE: 200

    CE->>A: PATCH tramo con salida_carga_real (real)
    A->>A: Lo real solo lo escribe monitoreo
    A-->>CE: 403, no se guarda nada
```

## Mientras conviva el PHP

- El PHP sigue creando y editando usuarios en MariaDB. Hasta el corte se
  sincronizan a Clerk con `tracker-api clerk sincronizar` (alta, baja, cambio
  de correo y de contraseña) para que nadie tenga dos contraseñas. A Clerk solo
  viajan el `id` como `external_id`, el correo y el hash: el rol y los clientes
  no.
- Si Clerk se cae, nadie entra a la app nueva. Mientras conviva, el PHP es el
  respaldo; antes del corte se decide el plan de contingencia.
