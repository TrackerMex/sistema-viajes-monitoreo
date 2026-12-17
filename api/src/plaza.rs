//! Cuántos archivos se procesan a la vez (migracion-importar-informes, R9 y
//! R26; design §§4 y 9): leer un libro de Excel y generar un PDF o un CSV
//! comparten la misma reserva, dos por instancia y uno por usuario.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use crate::error::AppError;

const TRABAJOS: usize = 2;
/// Lo que tarda como mucho un trabajo: 15 s un libro y 30 s un PDF.
const REINTENTAR_EN_SEGUNDOS: u32 = 30;

/// Una por router; sus copias comparten la cuenta.
#[derive(Debug, Clone, Default)]
pub struct Plaza {
    /// Quién tiene un trabajo en curso.
    usuarios: Arc<Mutex<Vec<i64>>>,
}

/// Se libera al soltarla, también si la petición se corta a la mitad.
#[derive(Debug)]
pub struct Reserva {
    plaza: Plaza,
    usuario: i64,
}

impl Plaza {
    /// Sin esperar: 429 `limite` con `Retry-After` si no hay lugar.
    pub fn reservar(&self, usuario: i64) -> Result<Reserva, AppError> {
        let mut usuarios = self.ocupadas();
        if usuarios.len() >= TRABAJOS || usuarios.contains(&usuario) {
            return Err(AppError::Limite {
                reintentar_en_segundos: REINTENTAR_EN_SEGUNDOS,
            });
        }
        usuarios.push(usuario);
        drop(usuarios);
        Ok(Reserva {
            plaza: self.clone(),
            usuario,
        })
    }

    fn ocupadas(&self) -> MutexGuard<'_, Vec<i64>> {
        self.usuarios.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Drop for Reserva {
    fn drop(&mut self) {
        self.plaza.ocupadas().retain(|id| *id != self.usuario);
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod pruebas {
    use super::*;

    #[test]
    fn r9_caben_dos_trabajos_uno_por_usuario_y_soltarlos_hace_lugar() {
        let plaza = Plaza::default();
        let primero = plaza.reservar(1).unwrap();
        assert_eq!(plaza.reservar(1).err().unwrap().codigo(), "limite");
        let segundo = plaza.clone().reservar(2).unwrap();
        assert_eq!(plaza.reservar(3).err().unwrap().codigo(), "limite");
        drop(primero);
        assert!(plaza.reservar(1).is_ok(), "quedó libre al soltarla");
        drop(segundo);
        assert!(plaza.ocupadas().is_empty());
    }
}
