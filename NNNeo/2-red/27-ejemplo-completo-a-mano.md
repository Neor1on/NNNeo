
# Ejemplo completo a mano

> [!abstract] Idea central
> Un paso de entrenamiento entero, con números. Hazlo con lápiz y calculadora, y mira cada resultado solo después de obtener el tuyo.

Guarda tus resultados: serán el **caso de prueba** de tu código.

![[Excalidraw/mapa-27-ejemplo-completo-a-mano.excalidraw|700]]

## La red

2 entradas, 2 neuronas ocultas y 1 salida. Sigmoide en ambas capas y entropía cruzada binaria.

$$
\mathbf{x} = \begin{bmatrix} 1 \\ 2 \end{bmatrix} \qquad y = 1 \qquad \eta = 0.5
$$

$$
W^{(1)} = \begin{bmatrix} 0.5 & -0.25 \\ 0.2 & 0.4 \end{bmatrix}
\qquad
\mathbf{b}^{(1)} = \begin{bmatrix} 0 \\ 0 \end{bmatrix}
$$

$$
W^{(2)} = \begin{bmatrix} 0.6 & -0.4 \end{bmatrix}
\qquad
b^{(2)} = 0.1
$$

```mermaid
flowchart LR
    X1["x1 = 1"] -->|"0.5"| H1["oculta 1"]
    X2["x2 = 2"] -->|"−0.25"| H1
    X1 -->|"0.2"| H2["oculta 2"]
    X2 -->|"0.4"| H2
    H1 -->|"0.6"| S["salida (sesgo 0.1)"]
    H2 -->|"−0.4"| S
    class X1,X2 azul
    class H1,H2 amarillo
    class S verde
```

## El plan, en palabras

1. **Ida:** calcular qué responde la red.
2. **Vuelta:** averiguar cuánta culpa tuvo cada peso. Se usan solo dos ideas de [retropropagación](26-retropropagacion.md):
   - Gradiente de un peso = delta de la neurona a la que llega × valor que entró.
   - Delta oculto = suma de los avisos de adelante × derivada de su activación.
3. **Corregir** todos los parámetros.
4. **Volver a probar** y ver si mejoró.

## 1. Hacia adelante

> [!example]- Capa oculta
> $$z^{(1)}_1 = 0.5 \cdot 1 + (-0.25) \cdot 2 = 0$$
>
> $$z^{(1)}_2 = 0.2 \cdot 1 + 0.4 \cdot 2 = 1$$
>
> $$\mathbf{a}^{(1)} = (\sigma(0),\ \sigma(1)) = (0.5,\ 0.7311)$$

> [!example]- Salida
> $$z^{(2)} = 0.6 \cdot 0.5 + (-0.4) \cdot 0.7311 + 0.1 = 0.1076$$
>
> $$\hat{y} = \sigma(0.1076) = 0.5269$$

> [!example]- Pérdida
> $$\ell = -\ln(0.5269) = 0.6408$$
>
> Cerca de $0.693$, el valor de quien no sabe nada. Es lo esperable sin entrenar.

## 2. Hacia atrás

> [!example]- Delta de la salida
> $$\delta^{(2)} = \hat{y} - y = 0.5269 - 1 = -0.4731$$
>
> Es negativo: aumentar $z^{(2)}$ reduce la pérdida. Tiene sentido, porque la respuesta debía ser 1.

> [!example]- Gradientes de la capa 2
> El delta de la salida por lo que entró por cada peso, es decir, las salidas de las dos ocultas:
>
> $$\frac{\partial \ell}{\partial W^{(2)}} = \delta^{(2)} \, \mathbf{a}^{(1)\top} = (-0.4731 \cdot 0.5,\ -0.4731 \cdot 0.7311) = (-0.2366,\ -0.3459)$$
>
> $$\frac{\partial \ell}{\partial b^{(2)}} = -0.4731$$

> [!example]- Deltas de la capa oculta
> Cada oculta alimenta a una sola neurona, así que recibe un solo aviso: su peso por el delta de la salida. Después se multiplica por la derivada de su activación.
>
> Derivadas de la sigmoide, $a(1-a)$: $0.5 \cdot 0.5 = 0.25$ y $0.7311 \cdot 0.2689 = 0.1966$.
>
> $$\delta^{(1)}_1 = 0.6 \cdot (-0.4731) \cdot 0.25 = -0.0710$$
>
> $$\delta^{(1)}_2 = -0.4 \cdot (-0.4731) \cdot 0.1966 = 0.0372$$
>
> El signo es distinto porque la segunda neurona llega a la salida con un peso negativo: para subir la salida, esa neurona debe bajar.

> [!example]- Gradientes de la capa 1
> Cada delta se multiplica por las entradas $(1, 2)$:
>
> $$\frac{\partial \ell}{\partial W^{(1)}} = \begin{bmatrix} -0.0710 & -0.1419 \\ 0.0372 & 0.0744 \end{bmatrix} \qquad \frac{\partial \ell}{\partial \mathbf{b}^{(1)}} = \begin{bmatrix} -0.0710 \\ 0.0372 \end{bmatrix}$$

> [!example]- Todo junto en un dibujo (muestra los resultados)
> ![[Excalidraw/red-del-ejemplo.excalidraw|700]]

## 3. Actualizar

> [!example]- Nuevos parámetros
> A cada uno se le resta $0.5$ por su gradiente:
>
> $$W^{(1)} = \begin{bmatrix} 0.5355 & -0.1790 \\ 0.1814 & 0.3628 \end{bmatrix} \qquad \mathbf{b}^{(1)} = \begin{bmatrix} 0.0355 \\ -0.0186 \end{bmatrix}$$
>
> $$W^{(2)} = \begin{bmatrix} 0.7183 & -0.2271 \end{bmatrix} \qquad b^{(2)} = 0.3366$$

## 4. ¿Mejoró?

> [!success]- Segunda pasada hacia adelante
> | | Antes | Después |
> |---|---|---|
> | $\hat{y}$ | 0.5269 | 0.6394 |
> | $\ell$ | 0.6408 | 0.4472 |
>
> La predicción se acercó a 1 y la pérdida bajó. Eso es aprender: el entrenamiento repite este paso miles de veces, con muchos ejemplos.

Los valores están redondeados a 4 decimales. Una diferencia en el último dígito es normal.

## Para pensar

> [!question]- Si la primera entrada fuera 0, ¿qué gradientes de $W^{(1)}$ serían cero?
> Los de la primera **columna**, porque cada gradiente se multiplica por la entrada de la que sale ese peso.

> [!question]- ¿Por qué los gradientes de la capa 1 son menores que los de la capa 2?
> En este ejemplo, porque se multiplicaron además por un peso menor que 1 y por la derivada de la sigmoide, que nunca supera 0.25. Es el gradiente que se desvanece, en miniatura.

Related: [Retropropagación](26-retropropagacion.md) · [Verificar y depurar](../3-codigo/33-verificar-y-depurar.md) · [Proyecto 2: XOR](../3-codigo/35-proyecto-xor.md)
