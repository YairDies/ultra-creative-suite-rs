# Prueba manual de accesibilidad (Fase 7)

Esta es la prueba que **no puede hacer un agente**: comprobar que un lector de
pantalla dice lo que debe. El código está compilado, los nombres accesibles son
los correctos y la política de anuncios está probada, pero hasta que un lector no
lo lea en voz alta, la accesibilidad está *declarada*, no *verificada*.

Duración estimada: 15 minutos por plataforma.

---

## Antes de empezar

### Windows

```sh
cargo build --release -p ultra-captions
target\release\ultra-captions.exe
```

La ventana se abre **sin argumentos**. Para la comprobación de consola (no hace
falta lector) sirve cualquier orden con argumentos, por ejemplo
`target\release\ultra-captions.exe a11y`.

### Linux

```sh
sudo apt-get install -y libgtk-4-dev libasound2-dev ffmpeg
cargo build --release -p ultra-captions
./target/release/ultra-captions
```

### Comprobaciones que no necesitan lector

Estas se pueden hacer en cualquier momento y confirman que las piezas están:

```sh
ultra-captions a11y        # ¿detecta el lector de pantalla y el alto contraste?
ultra-captions providers   # ¿qué proveedores hay y qué les falta?
ultra-captions probe archivo.mp4   # duración, formato y si lleva vídeo
```

---

## Guion

Marca cada paso. En «Qué se oye» escribe lo que diga el lector, aunque sea
incorrecto: eso es precisamente el dato que hace falta.

| # | Paso | Qué debería oírse | ¿Correcto? | Qué se oyó |
|---|---|---|---|---|
| 1 | Abrir la aplicación | El título de la ventana, «Ultra Captions» | | |
| 2 | Recorrer con `Tab` | Cabecera, «Add new caption line», «Delete selected caption line», «Switch the interface to Srpski», la lista «Caption lines» y «Status», en ese orden | | |
| 3 | Pulsar el botón de idioma | Anuncia el cambio: «Language: Srpski» (o «Jezik: English» si estabas en serbio) | | |
| 4 | Volver a recorrer con `Tab` | Los nombres de los botones siguen siendo correctos tras el cambio de idioma | | |
| 5 | Pulsar «Nueva línea» | **Se anuncia solo**, sin mover el foco: algo como «Imported 1 line from —» | | |
| 6 | Pulsar otra vez «Nueva línea» | El anuncio cambia a dos líneas, y no repite el anterior si no ha cambiado | | |
| 7 | Bajar con la flecha a la lista | Cada fila se lee entera: «00:00.00 a 00:00.00: » con el texto | | |
| 8 | Pulsar «Borrar línea» | Se anuncia el recuento nuevo | | |
| 9 | Intentar usar todo **sin ratón** | Todo lo anterior se alcanza solo con teclado | | |

### Las tres preguntas que de verdad importan

1. **¿Se anuncia algo sin tocar el foco?** Es el paso 5. Es la diferencia entre
   una aplicación que avisa y una en la que hay que ir a buscar lo que ha pasado.
   *Si no se oye nada*, ese es el hallazgo más importante de la prueba.
2. **¿Se repite hasta resultar molesto?** Es el paso 6. La política está escrita
   para que un estado que no cambia no se repita.
3. **¿Los nombres están en el idioma elegido?** Pasos 3 y 4.

---

## Qué hacer con el resultado

* **Todo correcto** → la accesibilidad queda verificada y se cierra la deuda de
  las fases 5 y 6.
* **Algo no se anuncia** (lo más probable en Windows) → es el punto débil ya
  conocido y documentado en el README: la versión de Reactor que se usa declara
  la región viva, pero la comprobación con UI Automation no sirve para
  verificarla. Con lo que diga el lector se decide si hay que cambiar de
  mecanismo.
* **Un nombre suena mal** → casi siempre es una cadena de los ficheros `.ftl`
  (`crates/ultra-i18n/i18n/`), y se corrige ahí, en los tres idiomas.

Anota también la versión del lector: NVDA, JAWS y Orca se comportan distinto, y
saber cuál falla acota mucho el problema.
