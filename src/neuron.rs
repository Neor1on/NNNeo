use crate::activation::sigmoid;
use crate::gradients::Gradients;
use crate::loss::aviso;

// Los datos que guarda una neurona.
#[derive(Debug)]
pub struct Neuron {
    weights: Vec<f64>,
    bias: f64,
}

impl Neuron {
    pub fn new(weights: Vec<f64>, bias: f64) -> Self {
        Self { weights, bias }
    }

    // Calcula la respuesta de la neurona.
    pub fn output(&self, entries: &[f64]) -> f64 {
        assert_eq!(
            entries.len(),
            self.weights.len(),
            "La cantidad de entradas (left) y de pesos (right) debe ser igual"
        );

        // z = entrada1 * peso1 + entrada2 * peso2 + ... + sesgo
        let mut z = self.bias;
        for (entry, weight) in entries.iter().zip(&self.weights) {
            z += entry * weight;
        }

        // a = g(z): la activación convierte el total en la respuesta
        sigmoid(z)
    }

    pub fn gradient_weight(&self, entries: &[f64], expected: f64) -> Gradients {
        // Aviso: cuánto se pasó (positivo) o le faltó (negativo) a la respuesta
        let error = aviso(self.output(entries), expected);

        // Gradiente de cada peso = aviso * la entrada de ese peso.
        let mut weights = Vec::new();
        for entry in entries {
            weights.push(error * entry);
        }

        // El sesgo no se multiplica por ninguna entrada: su gradiente es el aviso solo
        Gradients {
            weights,
            bias: error,
        }
    }

    // Da un paso de aprendizaje: valor nuevo = valor actual - tasa * su gradiente.
    // `rate` es la tasa de aprendizaje: el tamaño del paso.
    pub fn correct(&mut self, gradients: &Gradients, rate: f64) {
        assert_eq!(
            self.weights.len(),
            gradients.weights.len(),
            "La cantidad de pesos (left) y de gradientes (right) debe ser igual"
        );

        for (weight, gradient) in self.weights.iter_mut().zip(&gradients.weights) {
            *weight -= rate * gradient;
        }
        self.bias -= rate * gradients.bias;
    }

    // Cambia un peso. Necesita `&mut self` porque modifica la neurona.
    // `delta` es cuánto sumarle y llega ya calculado: obtenerlo es parte del entrenamiento.
    #[allow(dead_code)]
    pub fn adjust_weight(&mut self, index: usize, delta: f64) {
        self.weights[index] += delta;
    }
}
