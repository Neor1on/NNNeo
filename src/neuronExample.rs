use std::env;

// Los datos que guarda una neurona.
// Va fuera de `main` para que también la vean `impl` y el resto del archivo.
#[derive(Debug)]
struct Neuron {
    weights: Vec<f64>, // un peso por cada entrada: cuánto importa esa entrada
    bias: f64,         // sesgo: se suma al total y corre el punto en que la neurona responde
}

// Lo que una neurona sabe hacer.
impl Neuron {
    // Función asociada: crea una neurona. No recibe `self` porque todavía no existe.
    // Los parámetros se llaman igual que los campos, por eso alcanza con `weights`
    // en lugar de escribir `weights: weights`.
    fn new(weights: Vec<f64>, bias: f64) -> Self {
        Self { weights, bias }
    }

    // Calcula la respuesta de la neurona.
    fn output(&self, entries: &[f64]) -> f64 {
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

    // Cambia un peso. Necesita `&mut self` porque modifica la neurona.
    // `index` dice qué peso cambiar, contando desde 0.
    // `delta` es cuánto sumarle y llega ya calculado: obtenerlo es parte del entrenamiento.
    #[allow(dead_code)] // evita el aviso de "sin usar"; quita esta línea cuando la uses
    fn adjust_weight(&mut self, index: usize, delta: f64) {
        self.weights[index] += delta;
    }
}

// Convierte cualquier número en uno entre 0 y 1.
fn sigmoid(x: f64) -> f64 {
    1.0 / (1.0 + (-x).exp())
}

fn main() {
    // Recolectamos todos los argumentos en un Vec<String>
    let args: Vec<String> = env::args().collect();

    // Son 4 porque args[0] es el nombre del programa
    if args.len() < 4 {
        eprintln!("Uso: {} <num1> <num2> <bias>", args[0]);
        return;
    }
    let num1: f64 = args[1]
        .parse()
        .expect("El primer parámetro no es un número");
    let num2: f64 = args[2]
        .parse()
        .expect("El segundo parámetro no es un número");
    let bias: f64 = args[3]
        .parse()
        .expect("El tercer parámetro no es un número");

    // Pesos fijos para probar: 2 para num1 y -1 para num2
    let n = Neuron::new(vec![2.0, -1.0], bias);
    let result = n.output(&[num1, num2]);

    println!("Resultado de la neurona {}", result);
}
