
# Proyecto 2: XOR

> [!abstract] Objetivo
> Programar una red con capa oculta y retropropagación, y resolver lo que una neurona sola no pudo.

**Antes:** toda la etapa 2 hasta [Inicialización](../2-red/28-inicializacion.md), y el [Proyecto 1](34-proyecto-una-neurona.md) terminado.

![[Excalidraw/mapa-35-proyecto-xor.excalidraw|700]]

## Lo que vas a construir

- 2 entradas, una capa oculta y 1 salida. Sigmoide en ambas capas y entropía cruzada binaria.
- Primero con 2 neuronas ocultas, para comparar con el ejemplo a mano. Después con 4, para entrenar con mayor facilidad.
- Los 4 ejemplos de XOR, procesados como un solo lote.

## Pasos

### A. Construir la matriz

- [ ] Escribir el [tipo Matriz](31-como-encarar-la-implementacion.md) con sus operaciones
- [ ] Probar cada operación con un caso resuelto a mano
- [ ] Comprobar que se detiene si las dimensiones no encajan

### B. Reproducir el ejemplo a mano

- [ ] Cargar los parámetros exactos del [ejemplo completo](../2-red/27-ejemplo-completo-a-mano.md)
- [ ] Hacia adelante: obtener $\hat{y} \approx 0.5269$ y $\ell \approx 0.6408$
- [ ] Hacia atrás: obtener los mismos gradientes
- [ ] Actualizar: la nueva pérdida es $\approx 0.4472$
- [ ] Dejar todo esto como prueba automática

### C. Generalizar

- [ ] Recibir la lista de tamaños como dato, por ejemplo `[2, 4, 1]`, sin números fijos en el código. Cada par de números vecinos define una matriz de pesos y una columna de sesgos
- [ ] Procesar un lote, con las fórmulas de [De fórmulas a arreglos](32-de-formulas-a-arreglos.md)
- [ ] Inicializar con pesos aleatorios y semilla fija
- [ ] Pasar la [verificación del gradiente](33-verificar-y-depurar.md)

### D. Entrenar

- [ ] Entrenar con los 4 ejemplos de XOR
- [ ] Graficar la pérdida
- [ ] Mostrar las 4 predicciones

## Listo cuando...

- Coincide con el ejemplo a mano hasta el cuarto decimal.
- La verificación del gradiente da una diferencia relativa menor que $10^{-6}$.
- Las cuatro predicciones de XOR quedan claramente del lado correcto de $0.5$.

> [!note] Puede tardar en arrancar
> Es habitual que la pérdida quede un buen rato cerca de $0.693$ y luego caiga. Con solo 2 neuronas ocultas, algunas inicializaciones se estancan aunque el código sea correcto. Prueba otra semilla, 4 neuronas, una tasa mayor o más épocas.

En este proyecto no hay conjunto de validación: los 4 ejemplos son todos los casos que existen.

## Experimentos

> [!question]- Inicializa todos los pesos con el mismo valor. ¿Qué ocurre?
> Las neuronas ocultas permanecen idénticas y la red se comporta como si tuviera una sola, así que no resuelve XOR. Compruébalo mirando las filas de $W^{(1)}$ tras entrenar.

> [!question]- Quita la activación de la capa oculta. ¿Aprende?
> No. Sin no linealidad, las dos capas equivalen a una.

> [!question]- Mira las salidas de la capa oculta para las 4 entradas. ¿Qué hizo la red?
> Transformó los puntos para que una recta pudiera separarlos. Con 2 neuronas ocultas puedes dibujarlo. No tiene por qué coincidir con la solución OR/AND: hay muchas válidas.

## Pistas

> [!hint]- El compilador no me deja actualizar los pesos
> Seguramente los estás modificando mientras otra parte los lee. Separa en dos etapas: la vuelta solo lee y devuelve los gradientes; la actualización los recibe y modifica los pesos.

> [!hint]- La capa 2 pasa la verificación del gradiente, pero la capa 1 no
> Revisa tres cosas: que uses $W^{(2)}$ traspuesta y sin actualizar, que esté la derivada de la activación oculta, y que el producto con ella sea elemento a elemento.

> [!hint]- Las formas no coinciden
> Escribe las dimensiones de cada factor junto a la fórmula. Con lotes, la entrada debe ser de $2 \times 4$ y las etiquetas de $1 \times 4$.

Related: [Retropropagación](../2-red/26-retropropagacion.md) · [Propagación hacia adelante](../2-red/23-propagacion-hacia-adelante.md) · [Proyecto 3: dígitos](36-proyecto-digitos.md)
