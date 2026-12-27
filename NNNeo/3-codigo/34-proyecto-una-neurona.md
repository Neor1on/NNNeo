
# Proyecto 1: una neurona

> [!abstract] Objetivo
> Entrenar una sola neurona para que aprenda OR y AND, y comprobar que no puede aprender XOR.

**Antes:** [La neurona](../2-red/21-la-neurona.md), [Función de pérdida](../2-red/24-funcion-de-perdida.md), [Descenso de gradiente](../2-red/25-descenso-de-gradiente.md).

![[Excalidraw/mapa-34-proyecto-una-neurona.excalidraw|700]]

## Lo que vas a construir

- 2 entradas, 1 salida con sigmoide y entropía cruzada binaria.
- 3 parámetros en total: dos pesos y un sesgo.
- 4 ejemplos: las cuatro filas de la tabla de OR.

El gradiente de un ejemplo, que se deduce con la [regla de la cadena](../1-matematica/14-regla-de-la-cadena.md), es:

$$
\frac{\partial \ell}{\partial w_i} = (\hat{y} - y)\,x_i \qquad\qquad \frac{\partial \ell}{\partial b} = \hat{y} - y
$$

No necesitas el tipo Matriz: alcanzan dos números para las entradas, dos para los pesos y uno para el sesgo. Usa `f64` en todos.

## Pasos

- [ ] Crear el proyecto con Cargo y ejecutar el programa inicial
- [ ] Escribir los datos de OR: entradas y etiquetas
- [ ] Programar la sigmoide. Comprobar: $\sigma(0) = 0.5$ y $\sigma(-0.5) \approx 0.378$
- [ ] Programar la predicción de un ejemplo. Comprobar con el ejemplo de [La neurona](../2-red/21-la-neurona.md)
- [ ] Programar la pérdida. Comprobar: con $\hat{y} = 0.5$ da $0.693$
- [ ] Calcular los gradientes de un ejemplo y compararlos con el caso de abajo
- [ ] Promediar los gradientes de los 4 ejemplos y actualizar
- [ ] Repetir en un bucle y guardar la pérdida de cada época
- [ ] Graficar la pérdida. Lo más simple es escribir época y pérdida en un archivo CSV y abrirlo en una planilla
- [ ] Mostrar las 4 predicciones finales

## Caso de prueba

Neurona de **una** entrada, con $w = 0$, $b = 0$, $x = 2$, $y = 1$, $\eta = 0.1$. Resuélvelo a mano antes de mirar.

> [!example]- Resultado
> - $\hat{y} = \sigma(0) = 0.5$ y $\ell = 0.693$
> - Gradientes: $(0.5 - 1) \cdot 2 = -1$ para $w$ y $-0.5$ para $b$
> - Nuevos valores: $w = 0.1$, $b = 0.05$
> - Nueva predicción: $\sigma(0.25) \approx 0.562$, con pérdida $\approx 0.576$

Cuando lo tengas, conviértelo en una prueba automática: así sabrás enseguida si un cambio rompe algo.

## Listo cuando...

- La pérdida empieza en $0.693$ (con parámetros en cero) y baja de forma sostenida.
- Las predicciones de OR quedan del lado correcto de $0.5$.
- Cambiando solo las etiquetas, aprende AND.

Que las salidas no lleguen a ser exactamente 0 o 1 es normal: la sigmoide solo se acerca a esos valores.

## Experimentos

> [!question]- Entrénala con XOR. ¿Qué obtienes y por qué?
> La pérdida no baja de $0.693$ y las cuatro salidas tienden a $0.5$. Ninguna recta separa XOR y, como mejor opción, la neurona responde "no sé" a todo.

> [!question]- Prueba tasas de $0.01$, $0.1$, $1$ y $10$. ¿Qué cambia?
> Compara la velocidad a la que baja cada curva. Anota también si alguna oscila.

> [!question]- Quita el sesgo y entrena OR. ¿Qué pasa con la entrada $(0, 0)$?
> Su predicción queda fija en $0.5$, sin importar los pesos. Esto muestra para qué sirve el sesgo.

## Pistas

> [!hint]- Los resultados no coinciden con los esperados
> Comprueba que uses el logaritmo natural, que en Rust es `ln`. `log10` y `log2` son otros.

> [!hint]- La pérdida no cambia
> Comprueba que los parámetros actualizados sean los que usa la siguiente predicción.

> [!hint]- La pérdida sube
> Revisa el signo de la actualización y el orden de la resta $\hat{y} - y$.

Related: [Cómo encarar la implementación](31-como-encarar-la-implementacion.md) · [Verificar y depurar](33-verificar-y-depurar.md) · [Proyecto 2: XOR](35-proyecto-xor.md)
