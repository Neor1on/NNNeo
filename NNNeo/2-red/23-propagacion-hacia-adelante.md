
# Propagación hacia adelante

> [!abstract] Idea central
> Es la red respondiendo. Funciona como una línea de montaje: cada capa recibe números, hace siempre la misma cuenta y le pasa el resultado a la siguiente.

![[Excalidraw/mapa-23-propagacion-hacia-adelante.excalidraw|700]]

> [!video]- Video 1, segunda vuelta (3Blue1Brown, 19 min)
> [Ver en YouTube](https://www.youtube.com/watch?v=aircAruvnKk)
>
> **Cuándo:** después de esta nota. Ahora presta atención a la parte de las matrices.
>
> **Diferencias con estas notas:**
> - Su red es 784-16-16-10 y tiene 13 002 parámetros. La de aquí es 784-128-10.
> - Usa sigmoide en todas las capas. El proyecto de dígitos usa ReLU y softmax.
>
> **Ejercicio:** comprueba a mano que su red tiene 13 002 parámetros.

## La fórmula de una capa

Cada capa hace dos cosas, las mismas que [una neurona](21-la-neurona.md), pero para todas sus neuronas a la vez:

1. Multiplica lo que recibe por sus pesos y suma sus sesgos.
2. Pasa cada resultado por la activación.

Con símbolos, donde $l$ es el número de capa y $\mathbf{a}^{(l-1)}$ es lo que le pasó la capa anterior:

$$
\mathbf{z}^{(l)} = W^{(l)}\mathbf{a}^{(l-1)} + \mathbf{b}^{(l)}
$$

$$
\mathbf{a}^{(l)} = g^{(l)}(\mathbf{z}^{(l)})
$$

La primera capa recibe los datos: $\mathbf{a}^{(0)} = \mathbf{x}$. Lo que sale de la última es la predicción: $\hat{\mathbf{y}} = \mathbf{a}^{(L)}$.

Con dos capas, el recorrido es este. Las flechas punteadas muestran lo que se guarda para después:

```mermaid
flowchart LR
    X["x"] -->|"W1, b1"| Z1["z1"]
    Z1 -->|"activación"| A1["a1"]
    A1 -->|"W2, b2"| Z2["z2"]
    Z2 -->|"activación"| A2["a2 = predicción"]
    Z1 -.-> G[("Valores guardados")]
    A1 -.-> G
    Z2 -.-> G
    A2 -.-> G
    class X azul
    class Z1,Z2 amarillo
    class A1 morado
    class A2 verde
```

## Dimensiones

| Objeto | Tamaño |
|---|---|
| $W^{(l)}$ | $n_l \times n_{l-1}$ (destino × origen) |
| $\mathbf{b}^{(l)}$, $\mathbf{z}^{(l)}$, $\mathbf{a}^{(l)}$ | $n_l \times 1$ |

## Ejemplo: red 784-128-10

Es la red del proyecto final: 784 píxeles, 128 neuronas ocultas y 10 dígitos posibles.

| Capa | $W$ | $\mathbf{b}$ | Parámetros |
|---|---|---|---|
| 1 | $128 \times 784$ | $128 \times 1$ | $100\,352 + 128 = 100\,480$ |
| 2 | $10 \times 128$ | $10 \times 1$ | $1\,280 + 10 = 1\,290$ |
| **Total** | | | **101 770** |

La entrada no cuenta como capa con parámetros: solo contiene los datos.

## Qué hay que guardar

Durante el recorrido se conservan todos los $\mathbf{z}^{(l)}$ y $\mathbf{a}^{(l)}$. No hacen falta para predecir, pero la [retropropagación](26-retropropagacion.md) los necesita.

## Cómo dos capas resuelven XOR

Una neurona sola [no puede](21-la-neurona.md). Con dos neuronas ocultas sí, usando por ahora un escalón (1 si $z > 0$, 0 si no):

- $h_1$ calcula **OR**: $x_1 + x_2 - 0.5$
- $h_2$ calcula **AND**: $x_1 + x_2 - 1.5$
- La salida calcula "OR pero no AND": $h_1 - h_2 - 0.5$

| Entrada | $h_1$ | $h_2$ | $z$ de salida | Respuesta |
|---|---|---|---|---|
| (0, 0) | 0 | 0 | −0.5 | 0 |
| (0, 1) | 1 | 0 | 0.5 | 1 |
| (1, 0) | 1 | 0 | 0.5 | 1 |
| (1, 1) | 1 | 1 | −0.5 | 0 |

![[Excalidraw/xor-en-la-capa-oculta.excalidraw|700]]

La capa oculta **cambió los puntos de lugar**, y en su nueva posición sí se pueden separar con una recta. Para eso sirven las capas ocultas: reacomodan los datos hasta que el problema se vuelve fácil.

Aquí elegimos los pesos a mano. El resto de la etapa explica cómo encontrarlos automáticamente.

> [!note] ¿Por qué no usar siempre el escalón?
> Porque su derivada es cero en casi todos los puntos. No indica hacia dónde corregir y la red no podría aprender con gradientes.

## Ejercicios

> [!question]- 1. En una red 3-5-2, ¿qué tamaño tiene cada matriz de pesos y cuántos parámetros hay en total?
> $W^{(1)}$: $5 \times 3$. $W^{(2)}$: $2 \times 5$. Total: $(15 + 5) + (10 + 2) = 32$.

> [!question]- 2. ¿Qué pasa si $W^{(1)}$ es de $3 \times 5$ por error?
> $(3 \times 5) \cdot (3 \times 1)$ no se puede multiplicar: los números del medio no coinciden.

Related: [Vectores y matrices](../1-matematica/11-vectores-y-matrices.md) · [Funciones de activación](22-funciones-de-activacion.md) · [Función de pérdida](24-funcion-de-perdida.md) · [Proyecto 2: XOR](../3-codigo/35-proyecto-xor.md)
