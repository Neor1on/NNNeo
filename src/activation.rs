// Funciones de activación: convierten el total z en la respuesta a.

// Convierte cualquier número en uno entre 0 y 1.
pub fn sigmoid(x: f64) -> f64 {
    1.0 / (1.0 + (-x).exp())
}
