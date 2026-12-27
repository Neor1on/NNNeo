
# Función de pérdida

> [!abstract] Idea central
> La pérdida es una nota al revés: un número que dice qué tan mal respondió la red. Cero es perfecto. Entrenar es hacer que baje.

![[Excalidraw/mapa-24-funcion-de-perdida.excalidraw|700]]

## Pérdida y costo

- **Pérdida** $\ell$: el error en un ejemplo.
- **Costo** $J$: el promedio en $m$ ejemplos. Es lo que se minimiza.

$$
J = \frac{1}{m}\sum_{i=1}^{m} \ell_i
$$

## Tres pérdidas, tres tareas

### Predecir una cantidad: error cuadrático

$$
\ell = (\hat{y} - y)^2
$$

El cuadrado evita que errores positivos y negativos se cancelen, y castiga más los errores grandes.

### Responder sí o no: entropía cruzada binaria

El nombre asusta, pero la idea es simple: **mira cuánta confianza puso la red en la respuesta correcta y la castiga si fue poca.** Equivocarse dudando cuesta poco; equivocarse muy seguro cuesta mucho.

Aquí $y$ vale 0 o 1, y $\hat{y}$ es la probabilidad de que sea 1:

$$
\ell = -\left[\, y\ln(\hat{y}) + (1-y)\ln(1-\hat{y}) \,\right]
$$

Parece complicada, pero son dos casos escritos en un solo renglón. Siempre se anula uno:

- Si $y = 1$, queda $-\ln(\hat{y})$.
- Si $y = 0$, queda $-\ln(1-\hat{y})$.

En ambos casos es [menos el logaritmo](../1-matematica/15-probabilidad-y-logaritmos.md) de la probabilidad asignada a la respuesta correcta.

### Elegir una entre varias clases: entropía cruzada

Es la misma idea, con más opciones. La respuesta correcta se escribe como una lista con un 1 en la clase correcta y ceros en las demás (**codificación one-hot**). Con 4 clases, la tercera es $(0, 0, 1, 0)$.

$$
\ell = -\sum_k y_k \ln(\hat{y}_k)
$$

Los ceros anulan todos los términos menos uno: queda $-\ln$ de la probabilidad dada a la clase correcta.

## Qué combinación usar

| Tarea | Activación de salida | Pérdida |
|---|---|---|
| Cantidad | Ninguna | Error cuadrático |
| Sí o no | Sigmoide | Entropía cruzada binaria |
| Varias clases | Softmax | Entropía cruzada |

```mermaid
flowchart TD
    Q{"¿Qué debe responder la red?"}
    Q -->|"una cantidad"| A["Sin activación final + error cuadrático"]
    Q -->|"sí o no"| B["Sigmoide + entropía cruzada binaria"]
    Q -->|"una entre varias clases"| C["Softmax + entropía cruzada"]
    class A,B,C verde
```

Las dos últimas tienen además una gran ventaja: al derivar la pérdida respecto de $z$, todo se simplifica y queda $\hat{y} - y$. Lo verás en [retropropagación](26-retropropagacion.md).

> [!warning] Pérdida no es lo mismo que precisión
> La precisión (porcentaje de aciertos) es fácil de interpretar, pero cambia a saltos: mover un peso un poco casi nunca altera un acierto, así que su derivada no orienta. Se entrena con la pérdida y se informa la precisión.

## Ejercicios

> [!question]- 1. La etiqueta es $y = 0$ y la red responde $\hat{y} = 0.9$. ¿Cuál es la pérdida?
> $-\ln(1 - 0.9) = -\ln(0.1) \approx 2.303$. Alta, porque se equivocó con seguridad.

> [!question]- 2. ¿Cuál es la pérdida binaria de una red que siempre responde 0.5?
> $-\ln(0.5) \approx 0.693$ en todos los casos. Es el valor de referencia de "no sé nada".

> [!question]- 3. ¿Puede bajar la pérdida sin que cambie la precisión?
> Sí. Si la probabilidad de la clase correcta sube de 0.6 a 0.9, ya era un acierto, pero la pérdida baja.

Related: [Probabilidad y logaritmos](../1-matematica/15-probabilidad-y-logaritmos.md) · [Descenso de gradiente](25-descenso-de-gradiente.md)
