
# Probabilidad y logaritmos

> [!abstract] Idea central
> Cuando la red elige entre opciones, dice cuánto confía en cada una. El logaritmo sirve para castigarla mucho si se equivoca estando muy segura.

![[Excalidraw/mapa-15-probabilidad-y-logaritmos.excalidraw|700]]

## Probabilidades como salida

Una probabilidad va de 0 a 1. Si solo una de las opciones puede ser la correcta, todas juntas suman 1. Para la imagen de un dígito, la red podría decir: 90 % es un 7, 8 % es un 1 y 2 % se reparte entre los demás.

## De puntajes a probabilidades: softmax

La red produce puntajes que pueden ser cualquier número, incluso negativos. Softmax los convierte en probabilidades en dos pasos:

1. Aplica $e^z$ a cada puntaje. Todos quedan positivos y se conserva el orden.
2. Divide cada uno por la suma. Ahora suman 1.

$$
\hat{y}_i = \frac{e^{z_i}}{\sum_j e^{z_j}}
$$

**Ejemplo** con $\mathbf{z} = (2, 1, 0)$:

- Exponenciales: $7.389,\ 2.718,\ 1$. Suman $11.107$.
- Probabilidades: $0.665,\ 0.245,\ 0.090$.

```mermaid
flowchart LR
    A["Puntajes: 2, 1, 0"] -->|"exponencial"| B["7.389, 2.718, 1"]
    B -->|"dividir por 11.107"| C["0.665, 0.245, 0.090"]
    class A azul
    class B amarillo
    class C verde
```

## El logaritmo

Aquí lo usamos como un **medidor de castigo**. Recibe la confianza $p$ que la red puso en la respuesta correcta y devuelve cuánto castigarla, con la fórmula $-\ln(p)$:

| Probabilidad dada a la respuesta correcta | $-\ln(p)$ |
|---|---|
| 1 | 0 |
| 0.9 | 0.105 |
| 0.5 | 0.693 |
| 0.1 | 2.303 |
| 0.01 | 4.605 |

![[Excalidraw/menos-logaritmo.excalidraw|600]]

Si confió del todo en la respuesta correcta, no hay castigo. Cuanto menos confió en ella, más crece, y sin tope.

Para usarlo alcanza con la tecla "ln" de la calculadora. Su definición exacta: $\ln(p)$ es la potencia a la que hay que elevar $e \approx 2.718$ para obtener $p$.

> [!info]- Otra ventaja, por si te da curiosidad
> El logaritmo convierte multiplicaciones en sumas: $\ln(ab) = \ln a + \ln b$. Multiplicar las probabilidades de miles de ejemplos daría un número tan diminuto que la computadora lo redondearía a cero. Sumar logaritmos evita ese problema.

## Media y varianza

- **Media:** el promedio de los valores.
- **Varianza:** mide qué tan desparramados están los valores. Es el promedio de las distancias a la media, elevadas al cuadrado.
- **Desviación estándar:** la raíz de la varianza, en las mismas unidades que los datos.

Las usarás para escalar datos y elegir los [pesos iniciales](../2-red/28-inicializacion.md).

## Ejercicios

> [!question]- 1. ¿Qué devuelve softmax con tres puntajes iguales?
> $1/3$ para cada uno. Si no hay preferencia, reparte por igual.

> [!question]- 2. Con las probabilidades $(0.665, 0.245, 0.090)$, ¿cuál es el error si la clase correcta es la primera? ¿Y si es la tercera?
> $-\ln(0.665) \approx 0.408$ y $-\ln(0.090) \approx 2.41$.

> [!question]- 3. Una red sin entrenar reparte la probabilidad por igual entre 10 clases. ¿Qué error se espera?
> $-\ln(0.1) \approx 2.303$. Recuérdalo: será la primera comprobación del [proyecto de dígitos](../3-codigo/36-proyecto-digitos.md).

Related: [Función de pérdida](../2-red/24-funcion-de-perdida.md) · [Funciones de activación](../2-red/22-funciones-de-activacion.md)
