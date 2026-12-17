// Motor de reglas (motor-reglas). La parte 1 publica el job de evaluación;
// la parte 2 agrega los casos de sesión (listar, decidir, editar reglas).

pub mod evaluar_reglas;

pub use evaluar_reglas::{ResultadoPasada, evaluar_reglas, pasada_periodica};
