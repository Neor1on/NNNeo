# Retropropagación

> [!abstract] Idea central
> La red se equivocó. La retropropagación averigua **cuánta culpa tuvo cada peso**, empezando por la respuesta final y yendo hacia atrás.

No calcula nada misterioso: son multiplicaciones y sumas. Lo que cuesta es entender qué significa cada una, así que primero va la idea, después los números y recién al final las fórmulas.

![[Excalidraw/mapa-26-retropropagacion.excalidraw|700]]

> [!video]- Video 3: qué hace la retropropagación (3Blue1Brown, 13 min)
> [Ver en YouTube](https://www.youtube.com/watch?v=Ilg3gGewQ5U)
>
> **Cuándo:** antes de leer esta nota. Da la intuición, casi sin fórmulas.

## La idea, sin matemática

Imagina una cocina en cadena: unos preparan ingredientes, otros los combinan y el último sirve el plato. El cliente prueba y dice: "le falta sal".

1. El **último cocinero** recibe la queja directamente. Sabe qué estuvo mal y cuánto.
2. Mira **qué le pasaron** los anteriores y les avisa: "de lo tuyo necesitaba más", "de lo tuyo necesitaba menos". A quien más influyó en el plato le llega un aviso más fuerte.
3. Cada uno de ellos hace lo mismo con quienes trabajaron antes.

Al terminar, todos saben qué corregir, aunque el cliente solo habló con el último.

En la red es igual:

| En la cocina | En la red |
|---|---|
| Cocineros | Neuronas |
| Cuánto usa cada uno de lo que le pasan | Pesos |
| La queja del cliente | El error de la predicción |
| El aviso que recibe cada cocinero | El **delta** de cada neurona |

## Qué estamos buscando

Para cada peso queremos responder una pregunta: **si lo subo un poquito, ¿el error sube o baja, y cuánto?** Esa respuesta es su [derivada](../1-matematica/12-derivadas.md), también llamada gradiente del peso. Con ella, el [descenso de gradiente](25-descenso-de-gradiente.md) sabe hacia dónde moverlo.

Se podría probar peso por peso: moverlo, ejecutar la red y mirar el error. Pero la red de dígitos tiene 101 770 parámetros, y habría que ejecutarla más de cien mil veces para dar **un solo paso**. La retropropagación obtiene todas las respuestas con una ida y una vuelta.

## Paso 1: una sola neurona, con números

La neurona recibe $x = 2$. Tiene peso $w = 0.5$ y sesgo $b = 0$. La respuesta correcta es $y = 1$.

**Ida: calcular la respuesta**

- Suma: $z = 0.5 \cdot 2 + 0 = 1$
- Salida con sigmoide: $\hat{y} = \sigma(1) \approx 0.731$

Debía dar 1 y dio 0.731. Se quedó corta.

**Vuelta: repartir la culpa**

1. **¿Cuánto falló?** Respuesta dada menos respuesta correcta: $0.731 - 1 = -0.269$. Este número es el **delta** de la neurona, y se escribe $\delta$.
2. **¿Cuánta culpa tuvo el peso?** El delta por lo que entró por ese peso: $-0.269 \cdot 2 = -0.538$.
3. **¿Y el sesgo?** No multiplica a ninguna entrada, así que se lleva el delta tal cual: $-0.269$.

**Cómo leer el signo del delta:**

- **Negativo:** la suma $z$ quedó baja, hay que subirla.
- **Positivo:** la suma $z$ quedó alta, hay que bajarla.
- **Cerca de cero:** está bien, casi no hay que tocar nada.

**Corregir.** Se resta un poco de cada gradiente. Con tasa de aprendizaje $0.5$:

- $w = 0.5 - 0.5 \cdot (-0.538) = 0.769$
- $b = 0 - 0.5 \cdot (-0.269) \approx 0.134$

Al probar de nuevo, la neurona responde $0.842$. Está más cerca de 1: aprendió.

> [!important] Si te quedas con una sola cosa, que sea esta
> **Corrección de un peso = delta de la neurona a la que llega × valor que entró por ese peso**
>
> ¿Por qué por el valor que entró? Porque un peso solo influye a través de su entrada. Si entró un 0, el peso no hizo nada, no tiene culpa y no se corrige. Si entró un número grande, el peso influyó mucho.

El dibujo muestra la ida y la vuelta. La "pérdida" es el número que mide el error:

![[Excalidraw/ida-y-vuelta.excalidraw|700]]

## Paso 2: una neurona del medio

Con la neurona de salida fue fácil, porque sabíamos la respuesta correcta. Una neurona oculta no tiene respuesta correcta propia. ¿Cómo sabe si estuvo alta o baja? **Se lo dicen las neuronas a las que alimentó.**

Supongamos una neurona oculta $H$ que alimenta a dos neuronas, $A$ y $B$:

```mermaid
flowchart LR
    X["entrada = 2"] --> H["H (salida 0.5)"]
    H -->|"peso 0.5"| A["A: delta −0.4, quiere subir"]
    H -->|"peso −1"| B["B: delta 0.3, quiere bajar"]
    class X azul
    class H amarillo
    class A,B rojo
```

**1. Juntar los avisos.** Cada aviso es el delta de esa neurona por el peso que la une con $H$:

- De $A$: $-0.4 \cdot 0.5 = -0.2$. $A$ quiere subir y $H$ la empuja hacia arriba, así que le pide a $H$ que **suba**.
- De $B$: $0.3 \cdot (-1) = -0.3$. $B$ quiere bajar y $H$ la empuja hacia abajo (el peso es negativo), así que también le pide que **suba**.

Total: $-0.2 + (-0.3) = -0.5$. Se suman porque $H$ influyó en el error por los dos lados. Si los avisos fueran opuestos, se compensarían.

**2. Ver cuánto puede moverse.** El aviso habla de la salida de $H$, pero lo que se corrige es su suma $z$, que pasa antes por la activación. Si la sigmoide está en una zona empinada, mover $z$ cambia bastante la salida. Si está en una zona plana, casi no la cambia. Eso lo mide la derivada de la activación.

Para la sigmoide es salida × (1 − salida): $0.5 \cdot 0.5 = 0.25$.

**3. Multiplicar.** El delta de $H$ es $-0.5 \cdot 0.25 = -0.125$.

Ya tiene su delta, y desde aquí todo es igual que en el paso 1. Por el peso de $H$ entró un 2, entonces su gradiente es $-0.125 \cdot 2 = -0.25$.

> [!tip] En una frase
> **Delta oculto = (suma de los avisos de adelante) × (cuánto responde su propia activación)**

Si hay más capas, se repite lo mismo: los deltas de una capa sirven para calcular los de la capa anterior. Por eso se va hacia atrás, y por eso es rápido: cada delta se calcula una vez y se reutiliza.

## La receta completa

```mermaid
flowchart TD
    A["1. Ida: calcular la respuesta y guardar los valores"] --> B["2. Delta de la salida: respuesta − correcta"]
    B --> C["3. Deltas ocultos, de atrás hacia adelante"]
    C --> D["4. Gradientes: delta × lo que entró"]
    D --> E["5. Corregir todos los pesos juntos"]
    class A azul
    class B,C,D rojo
    class E verde
```

Hay que guardar los valores de la ida porque la vuelta los necesita: lo que entró por cada peso y la salida de cada neurona.

**Si solo querías entender cómo funciona, ya está.** Puedes pasar al [ejemplo completo a mano](27-ejemplo-completo-a-mano.md) y volver a lo que sigue cuando vayas a programarlo.

## Lo mismo, escrito en fórmulas

Son cuatro, y ya hiciste todas con números. La única novedad es que las matrices calculan una capa entera de una vez.

**1. Delta de la salida:** respuesta dada menos respuesta correcta.

$$
\delta^{(L)} = \hat{\mathbf{y}} - \mathbf{y}
$$

**2. Deltas ocultos:** suma de los avisos, por la derivada de la activación.

$$
\delta^{(l)} = \left( W^{(l+1)\top} \, \delta^{(l+1)} \right) \odot g'(\mathbf{z}^{(l)})
$$

El paréntesis junta los avisos de la capa de adelante. La $\top$ gira la tabla de pesos, porque ahora recorremos las conexiones al revés. El $\odot$ multiplica cada neurona por su propia derivada.

**3. Gradiente de los pesos:** delta por lo que entró.

$$
\frac{\partial \ell}{\partial W^{(l)}} = \delta^{(l)} \, \mathbf{a}^{(l-1)\top}
$$

Cada casillero de esa tabla es el delta de la neurona de llegada por el valor de la neurona de la que sale esa conexión. Tiene la misma forma que $W^{(l)}$.

**4. Gradiente de los sesgos:** el delta tal cual.

$$
\frac{\partial \ell}{\partial \mathbf{b}^{(l)}} = \delta^{(l)}
$$

Si un símbolo te frena, está en [Notación](../0-inicio/02-notacion.md).

> [!info]- ¿De dónde sale que el delta de la salida sea una simple resta?
> El delta es la respuesta a "si subo $z$ un poquito, ¿cuánto cambia el error?". Hay dos eslabones: $z$ cambia la salida y la salida cambia el error. Por la [regla de la cadena](../1-matematica/14-regla-de-la-cadena.md), se multiplican:
>
> $$\frac{\partial \ell}{\partial \hat{y}} \cdot \frac{\partial \hat{y}}{\partial z} = \frac{\hat{y} - y}{\hat{y}(1-\hat{y})} \cdot \hat{y}(1-\hat{y}) = \hat{y} - y$$
>
> Lo complicado se cancela. No es casualidad: la entropía cruzada se combina así de bien con la sigmoide, y también con softmax. Con otras combinaciones, el delta de la salida tiene otra fórmula.

> [!warning] Errores comunes al programarlo
> - Corregir los pesos de una capa antes de haberlos usado para calcular los deltas de la anterior.
> - Olvidar la derivada de la activación en las capas ocultas.
> - Agregar esa derivada en la salida: en $\hat{y} - y$ ya está incluida.
> - Multiplicar el delta por lo que **salió** de la capa, en vez de por lo que **entró**.

> [!video]- Video 4: el cálculo de la retropropagación (3Blue1Brown, 10 min)
> [Ver en YouTube](https://www.youtube.com/watch?v=tIeHLnjs5U8)
>
> **Cuándo:** después de esta nota y antes del [ejemplo a mano](27-ejemplo-completo-a-mano.md). Empieza con una neurona por capa, como el paso 1.
>
> **Cuidado: el delta de la salida es distinto.** El video mide el error de otra forma (diferencia al cuadrado), y entonces queda:
>
> $$\delta^{(L)} = 2(\hat{y} - y) \cdot \sigma'(z^{(L)})$$
>
> Aquí, con entropía cruzada, queda:
>
> $$\delta^{(L)} = \hat{y} - y$$
>
> Las dos son correctas para su propia forma de medir el error. Al programar, no las mezcles. El resto del recorrido hacia atrás no cambia.

## Ejercicios

> [!question]- 1. Una neurona de salida respondió 0.8 y la respuesta correcta era 0. Por uno de sus pesos entró un 3. ¿Cuál es el delta y cuál el gradiente del peso? ¿El peso sube o baja?
> Delta: $0.8 - 0 = 0.8$. Gradiente: $0.8 \cdot 3 = 2.4$.
>
> El gradiente es positivo y se resta, así que el peso **baja**. Tiene sentido: la respuesta quedó demasiado alta.

> [!question]- 2. En el ejemplo de $H$, ¿qué pasa si el peso que va a $B$ es $1$ en vez de $-1$?
> El aviso de $B$ pasa a ser $0.3 \cdot 1 = 0.3$ y el total, $-0.2 + 0.3 = 0.1$. El delta es $0.1 \cdot 0.25 = 0.025$.
>
> Los avisos se contradicen y casi se anulan. $H$ apenas se corrige, y hacia abajo.

> [!question]- 3. Softmax dio $(0.665, 0.245, 0.090)$ y la clase correcta es la segunda. Calcula los tres deltas
> $(0.665, 0.245, 0.090) - (0, 1, 0) = (0.665, -0.755, 0.090)$.
>
> La segunda debe subir y las otras dos, bajar.

> [!question]- 4. En una red 3-5-2, ¿qué dimensiones intervienen al calcular $\delta^{(1)}$?
> $W^{(2)\top}$ es $5 \times 2$ y $\delta^{(2)}$ es $2 \times 1$. El producto es $5 \times 1$: un delta por cada una de las 5 neuronas ocultas.

Related: [Regla de la cadena](../1-matematica/14-regla-de-la-cadena.md) · [Propagación hacia adelante](23-propagacion-hacia-adelante.md) · [Ejemplo completo a mano](27-ejemplo-completo-a-mano.md)
