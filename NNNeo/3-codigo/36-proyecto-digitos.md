
# Proyecto 3: dígitos

> [!abstract] Objetivo
> Reconocer dígitos escritos a mano con tu propia red.

**Antes:** [Proyecto 2](35-proyecto-xor.md) terminado, con el gradiente verificado, y la nota de [Sobreajuste](../2-red/29-sobreajuste.md).

## Los datos: MNIST

- 60 000 imágenes de entrenamiento y 10 000 de prueba.
- Cada una tiene $28 \times 28$ píxeles en escala de grises, de 0 a 255.
- Cada etiqueta es un dígito del 0 al 9.

### Cómo leerlos en Rust

Son cuatro archivos comprimidos: imágenes y etiquetas, de entrenamiento y de prueba. Hay dos caminos:

- **Con una crate:** [mnist](https://docs.rs/mnist) lee los archivos y te entrega listas de números. La red sigue siendo tuya.
- **Por tu cuenta:** el formato es simple. Una vez descomprimidos, el archivo de imágenes tiene 16 bytes de encabezado y el de etiquetas, 8. Después viene un byte por píxel, o uno por etiqueta.

Los píxeles vienen como `u8` (enteros de 0 a 255) y **una imagen tras otra**. En tu matriz cada imagen es una columna, así que hay que reordenarlos al cargarlos.

## La red

| Capa | Neuronas | Activación |
|---|---|---|
| Entrada | 784 | ninguna |
| Oculta | 128 | ReLU |
| Salida | 10 | Softmax |

![[Excalidraw/red-de-digitos.excalidraw|750]]

Pérdida: entropía cruzada. Son [101 770 parámetros](../2-red/23-propagacion-hacia-adelante.md).

## Qué cambia respecto de XOR

| Antes | Ahora | Por qué |
|---|---|---|
| Sigmoide oculta | ReLU | Gradientes que se conservan mejor |
| Sigmoide de salida | Softmax | Hay 10 clases |
| Lote completo | Minilotes | Hay demasiados datos por paso |
| Sin validación | Entrenamiento, validación y prueba | Ahora importa generalizar |
| Inicialización simple | He | Es la adecuada para ReLU |

La retropropagación es la misma: el delta de la salida sigue siendo $\hat{Y} - Y$.

## Pasos

### A. Preparar los datos

- [ ] Cargar los datos y **mirar** varias imágenes con su etiqueta. Alcanza con imprimirlas en la terminal, con un carácter para los píxeles claros y otro para los oscuros
- [ ] Convertir los píxeles a `f64` y **después** dividirlos por 255, para que queden entre 0 y 1
- [ ] Convertir cada imagen en un vector de 784 valores
- [ ] Convertir las etiquetas a one-hot
- [ ] Separar 10 000 imágenes de entrenamiento para validación
- [ ] Confirmar que las formas siguen tu convención

```mermaid
flowchart LR
    A["Imagen de 28 × 28, de 0 a 255"] --> B["Dividir por 255"]
    B --> C["Vector de 784"]
    C --> D["Lote: 784 × m"]
    E["Etiqueta: 7"] --> F["One-hot: un 1 en la posición del 7"]
    F --> G["Lote: 10 × m"]
    class A,E azul
    class D,G verde
```

### B. Adaptar la red

- [ ] Agregar ReLU y su derivada
- [ ] Agregar softmax en su versión estable. Comprobar que $(2, 1, 0)$ da $(0.665, 0.245, 0.090)$
- [ ] Agregar la entropía cruzada para varias clases
- [ ] Repetir la verificación del gradiente en una red diminuta, con la nueva configuración

### C. Comprobar antes de entrenar

- [ ] La pérdida inicial está cerca de $2.3$
- [ ] La red puede memorizar 20 imágenes

### D. Entrenar

- [ ] Ejecutar con `--release`
- [ ] Mezclar los datos en cada época, moviendo **juntas** imágenes y etiquetas
- [ ] Recorrer los minilotes; 64 es un buen tamaño inicial
- [ ] Registrar pérdida y precisión de entrenamiento y validación por época
- [ ] Graficar ambas curvas
- [ ] Elegir los hiperparámetros con la validación; $\eta = 0.1$ es un punto de partida razonable
- [ ] Evaluar **una vez** con el conjunto de prueba

## Qué resultado esperar

| Precisión en validación | Interpretación |
|---|---|
| Cerca de 10 % | Responde al azar: hay un error |
| Cerca de 90 % | Funciona, pero equivale a una red sin capa oculta |
| Alrededor de 97 % o más | Muy buen resultado para esta red |

Son valores orientativos: dependen de los hiperparámetros y de la cantidad de épocas.

## Después de entrenar

- [ ] Mirar las imágenes en las que se equivoca. ¿Tú las reconocerías?
- [ ] Hacer una **matriz de confusión**: una tabla de 10 × 10 con dígito real frente a dígito predicho. ¿Qué pares confunde más?
- [ ] Dibujar como imágenes de $28 \times 28$ algunas filas de $W^{(1)}$
- [ ] Dibujar un dígito propio y probarlo

> [!question]- ¿Por qué podría fallar con un dígito dibujado por ti?
> Porque se parece menos a los datos de entrenamiento. En MNIST los dígitos son blancos sobre fondo negro, están centrados y tienen un tamaño similar. La red aprendió con esas condiciones.

## Pistas

> [!hint]- La precisión se queda en 10 %
> Comprueba que las etiquetas sigan correspondiendo a sus imágenes después de mezclar, y que softmax normalice sobre las clases.

> [!hint]- Tarda demasiado
> Comprueba que ejecutas con `--release`. Si ya lo haces, revisa el orden de los bucles del producto matricial y evita copiar matrices grandes dentro del bucle de entrenamiento.

> [!hint]- Las imágenes se ven bien, pero no aprende nada
> Si las imprimes desde los datos originales, no compruebas lo que recibe la red. Reconstruye una imagen a partir de una **columna** de tu matriz e imprímela.

> [!hint]- Aparece `NaN`
> Revisa la versión estable de softmax, el logaritmo de cero y que hayas dividido los píxeles por 255.

## Y después

Cuando lo termines, estos son caminos naturales. Conviene elegir uno solo:

1. **Mejores optimizadores:** momento y Adam, que mejoran la regla de actualización.
2. **Diferenciación automática:** construir un sistema que calcule los gradientes por sí mismo, como hacen las librerías.
3. **Redes convolucionales:** aprovechan que los píxeles cercanos están relacionados.
4. **Rehacerlo con una librería**, como `burn` en Rust o PyTorch en Python: ahora sabrás qué hace cada línea.

Related: [Sobreajuste](../2-red/29-sobreajuste.md) · [Función de pérdida](../2-red/24-funcion-de-perdida.md) · [De fórmulas a arreglos](32-de-formulas-a-arreglos.md) · [Recursos](../91-recursos.md)
