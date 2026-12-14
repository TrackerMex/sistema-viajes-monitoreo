---
tags: [maps, mermaid, migracion]
---

# Flujo de la migración: del PHP a tracker

> Cómo se pasa de las dos apps PHP sobre MariaDB a tracker sobre PostgreSQL sin
> dejar de operar. Sale de `docs/stack.md` §6 (estrategia, fases y rollback).
> Los nombres entre paréntesis son las features de `feature_list.json`.

## 1. Fases

```mermaid
flowchart TD
    H["<b>Hoy</b><br/>Bitácora y Planificador (PHP)<br/>escriben en MariaDB 12.3 de Hostinger"]

    subgraph F1["1. Preparación (nada en producción)"]
        direction TB
        P1["Base del monorepo, esquema en PostgreSQL<br/>e importador probado con producción<br/>(migracion-preparacion, migracion-importador)"]
        P2["Inventario del PHP y fotografías de paridad<br/>(migracion-inventario-legacy)"]
        P3["Esquema alineado con producción<br/>(migracion-esquema-produccion)"]
        P4["Login con Clerk, roles y RLS, lectura de viajes;<br/>sistema de diseño y primeras pantallas"]
        P1 --> P2 --> P3 --> P4
    end

    subgraph F2["2. Convivencia de lectura"]
        direction TB
        L1["tracker sale a producción en solo lectura<br/>(migracion-convivencia-lectura)"]
        L2["Monitoreo lo usa con datos reales<br/>y sigue escribiendo en el PHP"]
        L1 --> L2
    end

    subgraph F3["3. Escrituras en staging"]
        E1["Se porta todo lo que hoy escribe el PHP:<br/>notificaciones, reales e incidencias, administración,<br/>portal del cliente, importar Excel e informes"]
    end

    subgraph F4["4. Corte (ventana anunciada)"]
        direction TB
        C1["PHP en solo lectura"]
        C2["Importación final"]
        C3{"¿Conteos y huellas<br/>cuadran en las 29 tablas?"}
        C4["Se activan las escrituras en tracker"]
        C5{"¿Algo grave dentro de<br/>la ventana de vuelta?"}
        C1 --> C2 --> C3
        C3 -->|"sí"| C4 --> C5
    end

    RB["<b>Rollback</b><br/>el tráfico vuelve al PHP, MariaDB quedó congelada;<br/>lo escrito en tracker se exporta con el script de reversa"]

    subgraph F5["5. Lo nuevo"]
        N1["Motor de reglas, enlace público<br/>y mapa en vivo"]
    end

    subgraph F6["6. Limpieza"]
        Z1["Apagar el PHP, retirar la sincronización,<br/>archivar MariaDB y quitar legacy/"]
    end

    H --> F1 --> F2 --> F3 --> C1
    C3 -->|"no"| RB
    C5 -->|"sí"| RB
    C5 -->|"no"| F5 --> F6
    RB -.->|"se corrige y se ensaya otra vez"| C1

    classDef riesgo fill:#fdecec,stroke:#b42318,color:#7a271a
    class RB riesgo
```

## 2. Quién escribe dónde durante la convivencia

```mermaid
flowchart LR
    subgraph USUARIOS["Usuarios"]
        CL["Clientes"]
        MO["Monitoreo"]
    end

    subgraph HOST["Hostinger (sigue siendo el sistema principal)"]
        BIT["Bitácora PHP"]
        PLA["Planificador PHP"]
        MDB[("MariaDB<br/>producción")]
    end

    subgraph DOK["Dokploy"]
        IMP["Importador<br/>incremental cada pocos minutos"]
        PG[("PostgreSQL + PostGIS<br/>copia de lectura")]
        TR["tracker<br/>(solo lectura)"]
    end

    CLERK[["Clerk"]]

    CL -->|"capturan"| PLA
    MO -->|"registran lo real"| BIT
    BIT -->|"escribe"| MDB
    PLA -->|"escribe"| MDB
    MDB -->|"solo lectura"| IMP
    IMP -->|"copia con los mismos IDs,<br/>verifica conteos y huellas"| PG
    PG --> TR
    CL -.->|"consultan"| TR
    MO -.->|"consultan"| TR
    MDB -.->|"usuarios: alta, baja,<br/>cambio de correo"| CLERK
    TR -.->|"login"| CLERK
```

## Lo que hay que saber

- **Por qué no se migra pantalla por pantalla:** con dos bases distintas,
  escribir en las dos haría que se separen, y Hostinger compartido no da el
  binlog para replicar en vivo. Por eso las escrituras se cambian todas juntas
  en el corte.
- **Atraso durante la convivencia:** tracker muestra los datos con unos minutos
  de atraso y enseña la hora del último refresco.
- **Lo nuevo vive solo en PostgreSQL:** bitácora de eventos, reglas, enlaces y
  posiciones GPS no existen en MariaDB.
- **El importador ya se probó con producción:** 480 911 filas en unos 6 s, con
  el esquema alineado (`progress/explore_dump-bitacora-dev.md`).
- **El corte se ensaya completo en staging** antes de hacerlo en producción.
