---
tags: [maps, mermaid, producto]
---

# Casos de uso por rol

> Quién usa tracker y para qué. Sale de `docs/product.md` (§1, §4 y §6) y del
> comportamiento actual del PHP (`docs/api-legacy.md`). Los casos con borde
> punteado son **nuevos**: hoy no existen en la Bitácora ni en el Planificador.
> Es un diagrama de casos de uso hecho con un diagrama de flujo, porque Mermaid
> no tiene el UML formal.

```mermaid
flowchart LR
    %% Actores con cuenta
    CL["Cliente lector"]
    CE["Cliente editor"]
    MO["Monitorista<br/>GEO-01 a GEO-06"]
    AD["Admin de monitoreo"]
    %% Actor sin cuenta
    PU["Persona con enlace público<br/>(sin cuenta)"]

    CE -.->|"hace todo lo del"| CL
    AD -.->|"hace todo lo del"| MO

    subgraph TR["tracker"]
        direction TB

        subgraph PROG["Lo programado (cliente)"]
            UC_PROG("Programar un viaje con sus tramos,<br/>unidad y operador (T3)")
            UC_CAT("Gestionar sus unidades,<br/>operadores y contactos")
            UC_SOL("Pedir la edición de un tramo<br/>que ya no puede editar")
        end

        subgraph CONS["Consulta (solo sus clientes)"]
            UC_VER("Consultar el avance<br/>de sus viajes (T4)")
            UC_INF("Ver y descargar informes")
        end

        subgraph REAL["Lo real (monitoreo)"]
            UC_RIESGO("Ver los viajes de hoy<br/>en riesgo o con retraso (T1)")
            UC_REAL("Registrar lo real de un tramo:<br/>salidas, carga, descarga, vacío (T2)")
            UC_INC("Registrar GPS e incidencias")
            UC_EST("Completar o cancelar<br/>un tramo o un viaje")
            UC_ACC("Aprobar, editar o descartar<br/>una acción propuesta")
            UC_LINK("Compartir el seguimiento<br/>de un viaje (T5)")
        end

        subgraph ADMIN["Administración (solo admin)"]
            UC_USR("Administrar usuarios, clientes<br/>y a qué clientes ve cada usuario")
            UC_SOLR("Revisar solicitudes de edición:<br/>aplicar o rechazar")
            UC_REAB("Reabrir un viaje completado<br/>o cancelado, con motivo")
            UC_PAP("Papelera: ver y restaurar<br/>viajes y tramos eliminados")
            UC_REG("Configurar las reglas")
        end

        UC_MAPA("Ver el mapa, el avance<br/>y la ETA de un viaje")
        UC_LOGIN("Iniciar sesión")
    end

    %% Sistemas externos o internos que participan
    CLERK[["Clerk<br/>(autenticación)"]]
    GPS[["Proveedor GPS"]]
    MOTOR[["Motor de reglas"]]

    CL --- UC_VER
    CL --- UC_INF
    CE --- UC_PROG
    CE --- UC_CAT
    CE --- UC_SOL
    MO --- UC_RIESGO
    MO --- UC_REAL
    MO --- UC_INC
    MO --- UC_EST
    MO --- UC_ACC
    MO --- UC_LINK
    AD --- UC_USR
    AD --- UC_SOLR
    AD --- UC_REAB
    AD --- UC_PAP
    AD --- UC_REG
    PU --- UC_MAPA

    CL --- UC_LOGIN
    MO --- UC_LOGIN
    UC_LOGIN --- CLERK

    UC_SOL -.->|"la atiende"| UC_SOLR
    UC_LINK -.->|"genera el enlace de"| UC_MAPA
    GPS --- UC_MAPA
    GPS --- UC_INC
    MOTOR --- UC_ACC
    MOTOR --- UC_RIESGO

    classDef actor fill:#eef2f7,stroke:#334155,stroke-width:2px,color:#0f172a
    classDef sistema fill:#f8fafc,stroke:#64748b,stroke-dasharray:2 2,color:#334155
    classDef nuevo stroke-dasharray:6 4,stroke-width:2px
    class CL,CE,MO,AD,PU actor
    class CLERK,GPS,MOTOR sistema
    class UC_ACC,UC_LINK,UC_MAPA,UC_REG nuevo
```

## Cómo leerlo

- **Herencia de roles:** el cliente editor puede todo lo del lector, y el admin
  todo lo del monitorista. Por eso «Iniciar sesión» solo se une al lector y al
  monitorista: lo heredan los otros dos.
- **Regla de oro:** el bloque «Lo programado» es del cliente y el bloque «Lo
  real» es de monitoreo. La API devuelve 403 si un rol intenta escribir lo del
  otro, aunque la pantalla no muestre el botón.
- **Filtro por cliente:** los dos roles de cliente solo ven y escriben los
  clientes que tienen asignados (`usuario_clientes`). En la base, RLS lo
  refuerza.
- **Lo nuevo:** acciones propuestas por reglas, enlace público, mapa con ETA y
  configuración de reglas (features `motor-reglas`,
  `enlace-publico-seguimiento` y `mapa-en-vivo`). El mapa depende de que el
  proveedor GPS dé acceso a las posiciones.
- **Reaperturas y papelera:** hoy en el PHP solo las hace `admin`. La spec de
  `migracion-escritura-monitoreo` confirma si siguen así.
- **T1 a T5** son las tareas clave de `docs/product.md` §4.
