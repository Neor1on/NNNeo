
# Glosario

Para los símbolos, consulta [Notación](0-inicio/02-notacion.md). Entre paréntesis, el término en inglés, útil para buscar.

- **Activación** (*activation*): función que convierte la suma de una neurona en su respuesta; también, esa respuesta. [Nota](2-red/22-funciones-de-activacion.md)
- **Capa oculta** (*hidden layer*): capa situada entre la entrada y la salida. [Nota](2-red/23-propagacion-hacia-adelante.md)
- **Costo** (*cost*): promedio de la pérdida en varios ejemplos. [Nota](2-red/24-funcion-de-perdida.md)
- **Delta:** el aviso de error que recibe una neurona: si su suma $z$ quedó alta o baja, y cuánto afecta eso al error. [Nota](2-red/26-retropropagacion.md)
- **Descenso de gradiente** (*gradient descent*): corregir los parámetros de a pasos cortos, siempre hacia donde baja el error. [Nota](2-red/25-descenso-de-gradiente.md)
- **Entropía cruzada** (*cross-entropy*): pérdida habitual al clasificar. [Nota](2-red/24-funcion-de-perdida.md)
- **Época** (*epoch*): una pasada por todos los datos de entrenamiento. [Nota](2-red/25-descenso-de-gradiente.md)
- **Etiqueta** (*label*): la respuesta correcta de un ejemplo.
- **Gradiente** (*gradient*): lista que dice, para cada parámetro, si el error sube o baja al moverlo y cuánto. [Nota](1-matematica/13-gradiente.md)
- **Hiperparámetro** (*hyperparameter*): valor que eliges tú y la red no aprende. [Nota](2-red/29-sobreajuste.md)
- **Lote** (*batch*): grupo de ejemplos que se procesan juntos. [Nota](3-codigo/32-de-formulas-a-arreglos.md)
- **One-hot:** vector con un 1 en la clase correcta y ceros en las demás. [Nota](2-red/24-funcion-de-perdida.md)
- **Parámetro** (*parameter*): número que la red ajusta al entrenar; un peso o un sesgo. [Nota](0-inicio/01-que-es-una-red-neuronal.md)
- **Pérdida** (*loss*): medida del error en un ejemplo. [Nota](2-red/24-funcion-de-perdida.md)
- **Peso** (*weight*): cuánto influye una entrada en una neurona. [Nota](2-red/21-la-neurona.md)
- **Propagación hacia adelante** (*forward pass*): cálculo desde la entrada hasta la predicción. [Nota](2-red/23-propagacion-hacia-adelante.md)
- **Regularización** (*regularization*): técnicas para reducir el sobreajuste. [Nota](2-red/29-sobreajuste.md)
- **Retropropagación** (*backpropagation*): averiguar cuánta culpa tuvo cada peso en el error, desde la salida hacia la entrada. [Nota](2-red/26-retropropagacion.md)
- **Sesgo** (*bias*): valor que se suma sin depender de la entrada. [Nota](2-red/21-la-neurona.md)
- **Sobreajuste** (*overfitting*): memorizar el entrenamiento y fallar con datos nuevos. [Nota](2-red/29-sobreajuste.md)
- **Softmax:** convierte puntajes en probabilidades que suman 1. [Nota](1-matematica/15-probabilidad-y-logaritmos.md)
- **Tasa de aprendizaje** (*learning rate*): tamaño del paso al corregir. [Nota](2-red/25-descenso-de-gradiente.md)
- **Vectorizar** (*vectorize*): hacer la cuenta con la tabla entera en lugar de número por número. Es clave en Python; en Rust los bucles ya son rápidos. [Nota](3-codigo/32-de-formulas-a-arreglos.md)
