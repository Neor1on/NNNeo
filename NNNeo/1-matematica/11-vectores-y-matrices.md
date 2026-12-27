
# Vectores y matrices

> [!abstract] Idea central
> Un vector es una lista de números y una matriz es una tabla de números. Sirven para escribir muchas cuentas iguales de una sola vez.

![[Excalidraw/mapa-11-vectores-y-matrices.excalidraw|700]]

## Vectores

Un vector es una lista ordenada de números. Una casa puede describirse como (metros, habitaciones, antigüedad):

$$
\mathbf{x} = \begin{bmatrix} 80 \\ 3 \\ 10 \end{bmatrix}
$$

Se suman posición a posición, así que ambos vectores deben tener el mismo tamaño.

## Producto punto

Se multiplica posición a posición y se suma todo. El resultado es **un solo número**:

$$
\mathbf{w} \cdot \mathbf{x} = w_1x_1 + w_2x_2 + \dots + w_nx_n
$$

Con $\mathbf{w} = (2, -1)$ y $\mathbf{x} = (1, 3)$: $2 \cdot 1 + (-1) \cdot 3 = -1$.

**Un ejemplo de todos los días:** la cuenta del supermercado. Multiplicas cada precio por su cantidad y sumas todo.

En una red se llama **suma ponderada**: una suma donde no todo cuenta igual. $\mathbf{w}$ dice cuánto importa cada entrada: un peso positivo empuja el resultado hacia arriba, uno negativo hacia abajo y uno cercano a cero casi no influye.

## Matriz por vector

Una matriz de $3 \times 2$ tiene 3 filas y 2 columnas. Al multiplicarla por un vector, se hace un producto punto **por cada fila**:

$$
\begin{bmatrix} 1 & 2 \\ 0 & -1 \\ 3 & 1 \end{bmatrix}
\begin{bmatrix} 2 \\ 1 \end{bmatrix}
=
\begin{bmatrix} 1\cdot2 + 2\cdot1 \\ 0\cdot2 + (-1)\cdot1 \\ 3\cdot2 + 1\cdot1 \end{bmatrix}
=
\begin{bmatrix} 4 \\ -1 \\ 7 \end{bmatrix}
$$

![[Excalidraw/matriz-por-vector.excalidraw|650]]

Así funciona una capa: **cada fila contiene los pesos de una neurona**. Esta matriz representa 3 neuronas que reciben 2 entradas.

## La regla de las dimensiones

$$
(p \times q) \cdot (q \times r) \rightarrow (p \times r)
$$

Los números del medio deben coincidir y desaparecen. Los de afuera dan el tamaño del resultado. En el ejemplo: $(3 \times 2) \cdot (2 \times 1) \rightarrow (3 \times 1)$.

> [!tip] La herramienta más útil de esta nota
> Anota las dimensiones junto a cada operación. Si no encajan, hay un error. Te servirá en papel y también en el código.

## Matriz por matriz

Es lo mismo, repetido por cada columna de la segunda matriz. Se usará para procesar varios ejemplos a la vez.

El orden importa: en general $AB \neq BA$.

## Traspuesta

$W^\top$ convierte las filas en columnas. Una matriz de $3 \times 2$ pasa a ser de $2 \times 3$:

$$
\begin{bmatrix} 1 & 2 \\ 0 & -1 \\ 3 & 1 \end{bmatrix}^\top
=
\begin{bmatrix} 1 & 0 & 3 \\ 2 & -1 & 1 \end{bmatrix}
$$

En una red, $W$ lleva información de la entrada hacia la salida y $W^\top$ servirá para llevar el error en sentido contrario.

## Producto elemento a elemento

$\mathbf{u} \odot \mathbf{v}$ multiplica posiciones iguales **sin sumar**, y el resultado es otro vector: $(1, 2) \odot (3, 4) = (3, 8)$.

No lo confundas con el producto punto, que aquí daría $3 + 8 = 11$.

## Ejercicios

> [!question]- 1. Calcula $(2, -1, 3) \cdot (1, 4, 0)$
> $2 - 4 + 0 = -2$

> [!question]- 2. Una capa recibe 4 entradas y tiene 5 neuronas. ¿Qué tamaño tienen $W$, $\mathbf{b}$ y la salida?
> $W$ es de $5 \times 4$ (una fila por neurona, una columna por entrada). $\mathbf{b}$ y la salida son de $5 \times 1$.

> [!question]- 3. Al resultado $(4, -1, 7)$ del ejemplo súmale $\mathbf{b} = (1, 0, -2)$
> $(5, -1, 5)$. Acabas de calcular $W\mathbf{x} + \mathbf{b}$, la operación principal de una capa.

Related: [Notación](../0-inicio/02-notacion.md) · [La neurona](../2-red/21-la-neurona.md) · [De fórmulas a arreglos](../3-codigo/32-de-formulas-a-arreglos.md)
