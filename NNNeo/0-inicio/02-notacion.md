
# Notación

No la memorices. Vuelve aquí cuando un símbolo te frene.

![[Excalidraw/mapa-02-notacion.excalidraw|700]]

## Tipos de objetos

| Escritura | Qué es | Ejemplo |
|---|---|---|
| $x$, $w$, $b$ | Un número | $3$ |
| $\mathbf{x}$, $\mathbf{b}$ | Un vector (lista de números, en columna) | las entradas de la red |
| $W$, $A$ | Una matriz (tabla de números) | los pesos de una capa |
| $x_i$ | El elemento $i$ de un vector | $x_2$ es el segundo |
| $W_{ij}$ | El elemento de la fila $i$, columna $j$ | $W_{12}$: fila 1, columna 2 |

## Símbolos de la red

| Símbolo | Nombre | Significado |
|---|---|---|
| $\mathbf{x}$ | entrada | los datos de un ejemplo |
| $y$ | etiqueta | la respuesta correcta |
| $\hat{y}$ | predicción | la respuesta de la red (se lee "y sombrero") |
| $W^{(l)}$, $\mathbf{b}^{(l)}$ | pesos y sesgos | los parámetros de la capa $l$ |
| $\mathbf{z}^{(l)}$ | suma ponderada | el valor antes de la activación |
| $\mathbf{a}^{(l)}$ | activación | la salida de la capa $l$ |
| $n_l$ | tamaño | cantidad de neuronas de la capa $l$ |
| $L$ | última capa | el número de la capa de salida |
| $g$ | activación genérica | una función como sigmoide o ReLU |
| $\sigma$ | sigmoide | una activación concreta |
| $\ell$ | pérdida | el error en **un** ejemplo |
| $J$ | costo | el promedio de la pérdida en varios ejemplos |
| $\delta^{(l)}$ | delta | cuánto cambia la pérdida al mover $\mathbf{z}^{(l)}$ |
| $\eta$ | tasa de aprendizaje | el tamaño del paso (se lee "eta") |
| $m$ | tamaño del lote | cuántos ejemplos se procesan juntos |

## Operaciones

| Símbolo | Significado |
|---|---|
| $\sum_i$ | sumar para todos los valores de $i$ |
| $W\mathbf{x}$ | producto de matriz por vector |
| $\mathbf{u} \odot \mathbf{v}$ | multiplicar elemento a elemento |
| $W^\top$ | matriz traspuesta: se intercambian filas y columnas |
| $\frac{df}{dx}$ | derivada de $f$ respecto de $x$ |
| $\frac{\partial f}{\partial x}$ | lo mismo, cuando $f$ depende de más variables |
| $\nabla f$ | gradiente: el vector con todas las derivadas parciales |
| $\leftarrow$ | reemplazar el valor de la izquierda por el de la derecha |

> [!warning] Dos confusiones frecuentes
> - El número entre paréntesis, como en $W^{(2)}$, indica la **capa**. No es una potencia.
> - La fila de $W$ indica la neurona de **destino** y la columna, la de **origen**. Así, $W_{12}$ va desde la entrada 2 hacia la neurona 1.

> [!info] Convención de estas notas
> Los vectores son columnas y, en un lote, cada **columna** es un ejemplo. Muchos libros y librerías ponen cada ejemplo en una **fila**, y entonces las fórmulas aparecen traspuestas. Ambas son válidas; el problema es mezclarlas.

Related: [Qué es una red neuronal](01-que-es-una-red-neuronal.md) · [Vectores y matrices](../1-matematica/11-vectores-y-matrices.md)
