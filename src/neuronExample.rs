// `mod` incorpora cada archivo al programa.
mod activation;
mod gradients;
mod loss;
mod neuron;

// `use` trae los nombres que usa este archivo.
use loss::aviso;
use neuron::Neuron;
use std::env;

fn main() {
    // Recolectamos todos los argumentos en un Vec<String>
    let args: Vec<String> = env::args().collect();

    // Son 5 porque args[0] es el nombre del programa
    if args.len() < 5 {
        eprintln!("Uso: {} <num1> <num2> <bias> <result>", args[0]);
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
    let result_esperado: f64 = args[4]
        .parse()
        .expect("El cuarto parámetro no es un número");

    // Pesos fijos para probar: 2 para num1 y -1 para num2
    let mut n = Neuron::new(vec![2.0, -1.0], bias);
    let result = n.output(&[num1, num2]);
    let error: f64 = aviso(result, result_esperado);
    let gradients = n.gradient_weight(&[num1, num2], result_esperado);

    println!("Resultado de la neurona {}", result);
    println!("Aviso {}", error);
    println!("Gradientes de los pesos {:?}", gradients.weights);
    println!("Gradiente del sesgo {}", gradients.bias);

    // Un paso de aprendizaje con tasa 0.1
    n.correct(&gradients, 0.1);
    println!("Neurona corregida {:?}", n);
    println!("Resultado nuevo {}", n.output(&[num1, num2]));
}
