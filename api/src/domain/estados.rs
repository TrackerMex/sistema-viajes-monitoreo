//! Reglas puras de seguimiento y cierre. La colección de entrada excluye la papelera.

use crate::domain::{fechas::Fecha, viajes::EstadoViaje};
use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EstadoTramo {
    Pendiente,
    EnCurso,
    Completado,
    Cancelado,
}

impl EstadoTramo {
    pub fn leer(valor: &str) -> Option<Self> {
        match valor {
            "pendiente" => Some(Self::Pendiente),
            "en_curso" => Some(Self::EnCurso),
            "completado" => Some(Self::Completado),
            "cancelado" => Some(Self::Cancelado),
            _ => None,
        }
    }

    pub fn texto(self) -> &'static str {
        match self {
            Self::Pendiente => "pendiente",
            Self::EnCurso => "en_curso",
            Self::Completado => "completado",
            Self::Cancelado => "cancelado",
        }
    }
    pub fn abierto(self) -> bool {
        matches!(self, Self::Pendiente | Self::EnCurso)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tramo {
    pub id: i64,
    pub numero: i32,
    pub estado: EstadoTramo,
    pub reales: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Fallo {
    Conflicto,
    Ausente,
    SeleccionVacia,
}

/// RFC 3339 a segundos completos, en el rango de desfases de PostgreSQL.
pub fn instante_valido(texto: &str) -> bool {
    let b = texto.as_bytes();
    if !matches!(b.len(), 20 | 25)
        || !texto.is_ascii()
        || Fecha::desde_texto(&texto[..10]).is_none()
    {
        return false;
    }
    let par = |i: usize, limite: u8| {
        b[i].is_ascii_digit()
            && b[i + 1].is_ascii_digit()
            && (b[i] - b'0') * 10 + (b[i + 1] - b'0') < limite
    };
    b[10] == b'T'
        && b[13] == b':'
        && b[16] == b':'
        && par(11, 24)
        && par(14, 60)
        && par(17, 60)
        && (&texto[19..] == "Z"
            || (b.len() == 25
                && matches!(b[19], b'+' | b'-')
                && b[22] == b':'
                && par(20, 16)
                && par(23, 60)))
}

pub fn por_captura(anterior: EstadoTramo, cambio_real: bool, quedan_reales: bool) -> EstadoTramo {
    if !cambio_real {
        anterior
    } else if quedan_reales {
        EstadoTramo::EnCurso
    } else {
        EstadoTramo::Pendiente
    }
}

pub fn agregado(tramos: &[Tramo]) -> EstadoViaje {
    use EstadoTramo::*;
    let mut pendientes = false;
    let mut completados = false;
    for tramo in tramos {
        match tramo.estado {
            EnCurso => return EstadoViaje::EnCurso,
            Pendiente => pendientes = true,
            Completado => completados = true,
            Cancelado => (),
        }
    }
    match (pendientes, completados) {
        (true, true) => EstadoViaje::EnCurso,
        (true, false) => EstadoViaje::Planificado,
        (false, true) => EstadoViaje::Completado,
        (false, false) => EstadoViaje::Cancelado,
    }
}

pub fn cambiar_tramo(
    tramos: &mut [Tramo],
    id: i64,
    destino: EstadoTramo,
) -> Result<Option<i64>, Fallo> {
    use EstadoTramo::*;
    let tramo = tramos
        .iter_mut()
        .find(|t| t.id == id)
        .ok_or(Fallo::Ausente)?;
    if !tramo.estado.abierto() || (destino == Pendiente && tramo.reales) {
        return Err(Fallo::Conflicto);
    }
    tramo.estado = destino;
    let numero = tramo.numero;
    if destino != Completado || tramos.iter().any(|t| t.estado == EnCurso) {
        return Ok(None);
    }
    let siguiente = tramos
        .iter_mut()
        .filter(|t| t.numero > numero && t.estado == Pendiente)
        .min_by_key(|t| t.numero);
    Ok(siguiente.map(|t| {
        t.estado = EnCurso;
        t.id
    }))
}

pub fn cambiar_viaje(
    tramos: &mut [Tramo],
    anterior: EstadoViaje,
    destino: EstadoViaje,
) -> Result<(), Fallo> {
    use EstadoViaje::*;
    if anterior == destino {
        return Ok(());
    }
    if matches!(anterior, Completado | Cancelado) {
        return Err(Fallo::Conflicto);
    }
    match destino {
        Planificado if matches!(agregado(tramos), EnCurso | Completado) => {
            return Err(Fallo::Conflicto);
        }
        Cancelado if agregado(tramos) == Completado => return Err(Fallo::Conflicto),
        Completado | Cancelado => {
            for t in tramos.iter_mut().filter(|t| t.estado.abierto()) {
                t.estado = if destino == Completado {
                    EstadoTramo::Completado
                } else {
                    EstadoTramo::Cancelado
                };
            }
        }
        _ => (),
    }
    Ok(())
}

pub fn reabrir(
    tramos: &mut [Tramo],
    anterior: EstadoViaje,
    seleccion: &[i64],
) -> Result<(), Fallo> {
    use EstadoTramo::*;
    let cancelado = anterior == EstadoViaje::Cancelado;
    if seleccion.is_empty() && !(cancelado && tramos.iter().any(|t| t.estado != Cancelado)) {
        return Err(Fallo::SeleccionVacia);
    }
    let ids: BTreeSet<_> = seleccion.iter().copied().collect();
    let validos = tramos
        .iter()
        .filter(|t| {
            ids.contains(&t.id) && (t.estado == Completado || (cancelado && t.estado == Cancelado))
        })
        .count();
    if validos != seleccion.len() {
        return Err(Fallo::Conflicto);
    }
    for t in tramos.iter_mut().filter(|t| ids.contains(&t.id)) {
        t.estado = if t.estado == Cancelado && !t.reales {
            Pendiente
        } else {
            EnCurso
        };
    }
    Ok(())
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use EstadoTramo::*;
    use EstadoViaje as V;

    fn tramo(id: i64, estado: EstadoTramo, reales: bool) -> Tramo {
        Tramo {
            id,
            numero: id as i32,
            estado,
            reales,
        }
    }

    #[test]
    fn r10_instantes_exigen_fecha_real_segundos_y_desfase() {
        for valido in [
            "2024-02-29T23:59:59-06:00",
            "2026-01-01T10:05:00Z",
            "2026-06-02T00:00:00+01:00",
        ] {
            assert!(instante_valido(valido));
        }
        for invalido in [
            "2025-02-29T07:00:00Z",
            "2026-01-01T24:00:00Z",
            "2026-01-01T07:30",
            "2026-01-01T07:00:00",
            "2026-01-01T07:00:00-06:60",
            "2026-01-01T07:00:00-06:0a",
            "💥",
        ] {
            assert!(!instante_valido(invalido));
        }
    }

    #[test]
    fn r11_solo_cambiar_reales_recalcula_el_tramo() {
        assert_eq!(por_captura(EnCurso, false, false), EnCurso);
        assert_eq!(por_captura(Pendiente, true, true), EnCurso);
        assert_eq!(por_captura(EnCurso, true, true), EnCurso);
        assert_eq!(por_captura(EnCurso, true, false), Pendiente);
    }

    #[test]
    fn r13_activa_solo_el_siguiente_pendiente_sin_otro_en_curso() {
        let mut tramos = [
            tramo(4, Pendiente, false),
            tramo(1, Pendiente, false),
            tramo(2, EnCurso, true),
            tramo(8, Pendiente, false),
        ];
        assert_eq!(
            cambiar_tramo(&mut tramos, 2, Pendiente),
            Err(Fallo::Conflicto)
        );
        assert_eq!(cambiar_tramo(&mut tramos, 2, Completado), Ok(Some(4)));
        assert_eq!(tramos[0].estado, EnCurso);
        assert_eq!(tramos[1].estado, Pendiente);
        assert_eq!(tramos[3].estado, Pendiente);
        assert_eq!(
            cambiar_tramo(&mut tramos, 2, EnCurso),
            Err(Fallo::Conflicto)
        );
        assert_eq!(cambiar_tramo(&mut tramos, 1, Completado), Ok(None));
        assert_eq!(tramos[3].estado, Pendiente);
    }

    #[test]
    fn r14_estado_agregado_omite_cancelados_y_distingue_avance() {
        for (estados, viaje) in [
            ([Pendiente, Cancelado], V::Planificado),
            ([Pendiente, Completado], V::EnCurso),
            ([Pendiente, EnCurso], V::EnCurso),
            ([Completado, Cancelado], V::Completado),
            ([Cancelado, Cancelado], V::Cancelado),
        ] {
            assert_eq!(
                agregado(&estados.map(|estado| tramo(1, estado, false))),
                viaje
            );
        }
    }

    #[test]
    fn r15_cierre_en_bloque_conserva_cerrados_y_repetir_es_inocuo() {
        let mut tramos = [
            tramo(1, Pendiente, false),
            tramo(2, Completado, true),
            tramo(3, Cancelado, false),
        ];
        assert_eq!(
            cambiar_viaje(&mut tramos, V::EnCurso, V::Planificado),
            Err(Fallo::Conflicto)
        );
        assert_eq!(
            cambiar_viaje(&mut tramos, V::EnCurso, V::Completado),
            Ok(())
        );
        assert_eq!(
            tramos.map(|t| t.estado),
            [Completado, Completado, Cancelado]
        );
        assert_eq!(
            cambiar_viaje(&mut tramos, V::Completado, V::Completado),
            Ok(())
        );
        assert_eq!(
            cambiar_viaje(&mut tramos, V::EnCurso, V::Cancelado),
            Err(Fallo::Conflicto)
        );
        assert_eq!(
            cambiar_viaje(&mut tramos, V::Completado, V::EnCurso),
            Err(Fallo::Conflicto)
        );
    }

    #[test]
    fn r16_reapertura_se_valida_en_conjunto_y_conserva_avance() {
        let mut tramos = [
            tramo(1, Completado, false),
            tramo(2, Cancelado, true),
            tramo(3, Cancelado, false),
        ];
        let inicial = tramos;
        assert_eq!(
            reabrir(&mut tramos, V::EnCurso, &[1, 2]),
            Err(Fallo::Conflicto)
        );
        assert_eq!(tramos, inicial);
        assert_eq!(reabrir(&mut tramos, V::Cancelado, &[1, 2, 3]), Ok(()));
        assert_eq!(tramos.map(|t| t.estado), [EnCurso, EnCurso, Pendiente]);
        assert_eq!(
            reabrir(&mut tramos, V::EnCurso, &[]),
            Err(Fallo::SeleccionVacia)
        );
        assert_eq!(reabrir(&mut tramos, V::Cancelado, &[]), Ok(()));
    }
}
