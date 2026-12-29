// Mide cuánto se equivocó la neurona.

// Positivo: la neurona se pasó. Negativo: se quedó corta.
// El orden importa: resultado - esperado, para después restar el gradiente al corregir.
pub fn aviso(resultado: f64, resultado_esperado: f64) -> f64 {
    resultado - resultado_esperado
}
