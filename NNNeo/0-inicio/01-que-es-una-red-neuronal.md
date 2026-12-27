
# Qué es una red neuronal

> [!abstract] Idea central
> Una red neuronal es una máquina de hacer cuentas con muchas perillas. Entrenarla es ir girando las perillas hasta que sus respuestas sean buenas.

![[Excalidraw/mapa-01-red-completa.excalidraw|700]]

> [!video]- Video 1: ¿qué es una red neuronal? (3Blue1Brown, 19 min)
> [Ver en YouTube](https://www.youtube.com/watch?v=aircAruvnKk)
>
> **Cuándo:** después de leer esta nota. No hace falta entender todavía las matrices del final: volverás al video en [Propagación hacia adelante](../2-red/23-propagacion-hacia-adelante.md).

## Una función con perillas

En matemática, una **función** es algo que recibe un dato y devuelve un resultado. Por ejemplo, recibe los píxeles de una imagen y devuelve qué dígito aparece.

Escribir a mano las reglas para reconocer un 7 es muy difícil, porque cada persona lo dibuja distinto. La alternativa es armar una función llena de "perillas" y ajustarlas mostrándole ejemplos ya resueltos. Esas perillas se llaman **parámetros** y son de dos tipos:

- **Pesos:** cuánto influye cada entrada.
- **Sesgos:** un valor fijo que se suma, independiente de la entrada.

## Las capas

La función se arma con piezas simples, las **neuronas**, agrupadas en **capas**. Cada capa recibe los números de la anterior y calcula otros nuevos.

```mermaid
flowchart LR
    E[Entrada: los datos] --> O[Capa oculta: valores intermedios]
    O --> S[Salida: la respuesta]
    class E azul
    class O amarillo
    class S verde
```

"Oculta" solo significa que sus valores no son ni la entrada ni la respuesta final. Nadie decide qué debe representar cada neurona oculta: eso surge del entrenamiento.

## Cómo aprende

Se repite este ciclo muchas veces:

1. **Predecir.** La red recibe un ejemplo y responde. Al principio, casi al azar.
2. **Medir el error.** Se compara la respuesta con la correcta y se obtiene un solo número, la **pérdida**.
3. **Repartir la responsabilidad.** Se averigua cuánta culpa tuvo cada perilla: si la giro un poco, ¿el error sube o baja?
4. **Corregir.** Cada parámetro se mueve un poco en la dirección que reduce la pérdida.

```mermaid
flowchart LR
    P[1. Predecir] --> M[2. Medir el error]
    M --> R[3. Repartir la responsabilidad]
    R --> C[4. Corregir]
    C -->|repetir| P
    class P azul
    class M rojo
    class R morado
    class C verde
```

Cada paso tiene su nota:

| Paso | Matemática que usa | Nota |
|---|---|---|
| Predecir | Matrices | [Propagación hacia adelante](../2-red/23-propagacion-hacia-adelante.md) |
| Medir el error | Logaritmos | [Función de pérdida](../2-red/24-funcion-de-perdida.md) |
| Repartir la responsabilidad | Regla de la cadena | [Retropropagación](../2-red/26-retropropagacion.md) |
| Corregir | Gradiente | [Descenso de gradiente](../2-red/25-descenso-de-gradiente.md) |

## Lo que no es

- **No es un cerebro.** El nombre es una inspiración histórica. En la práctica son multiplicaciones, sumas y una función simple.
- **No entiende.** Encuentra regularidades en los ejemplos, incluidas las que no querías que aprendiera.
- **No es magia.** Todo lo que hace una red pequeña se puede calcular a mano, y lo harás en el [ejemplo completo](../2-red/27-ejemplo-completo-a-mano.md).

## Comprueba que lo entendiste

> [!question]- ¿Qué cambia durante el entrenamiento y qué se mantiene fijo?
> Cambian los pesos y los sesgos. Se mantienen fijos los datos y la estructura: cuántas capas hay, cuántas neuronas y qué funciones se usan.

> [!question]- ¿Por qué hay que resumir el error en un solo número?
> Para poder decidir si un cambio mejora o empeora. Con varios números a la vez, uno podría subir y otro bajar, y no habría una respuesta clara.

Related: [Notación](02-notacion.md) · [La neurona](../2-red/21-la-neurona.md)
