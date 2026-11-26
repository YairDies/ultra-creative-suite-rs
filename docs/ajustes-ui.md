# La ventana de configuración del servicio de IA

## Por qué es un programa aparte

El daemon tiene que poder correr en un servidor sin pantalla. Si la configuración viviera
dentro de él, su binario arrastraría GTK en Linux y WinUI en Windows, y en un servidor eso
es un enlazador que falla o una biblioteca que no está. Por eso son dos procesos:

```
bandeja del daemon ─┐
                    ├─► ultra-ai-settings ──► ultra-ai.toml
botón de cada app ──┘        (edita)              (lee)
                                    ▲                │
                                    └── el daemon sirve la configurada
```

Quien abre la ventana es el daemon: la bandeja tiene su opción, y el botón de configuración
de cualquier aplicación manda `POST /v1/settings/open` por su canal. Así hay **una sola**
configuración para las ocho aplicaciones, y ninguna de ellas guarda claves ni direcciones.

## Qué está hecho y qué no

Hecho y probado, sin interfaz:

* `ultra_ai_settings::model` — todo lo que la ventana edita: dar de alta un proveedor,
  ordenar la cadena de respaldo, añadir y quitar escalones, dar de alta una aplicación,
  validar y guardar.
* `ultra_ai_settings::i18n` — los textos, con el idioma del sistema por defecto y el
  desplegable de idiomas.
* El binario con `--modelo`, que enseña lo que la ventana editaría. Sirve para comprobar
  la configuración sin abrir nada y sin escritorio.

Pendiente: la **capa de widgets**. El modelo está separado precisamente para que montarla
no obligue a tocar la lógica que ya está probada.

## La capa de widgets, en las dos plataformas

Se sigue el mismo criterio que la ventana de subtítulos, que ya está resuelta en este
repositorio: una interfaz por plataforma, elegida en el manifiesto, para que en Linux no se
compile nada de WinUI ni al revés.

### Windows: WinUI con automatización de interfaz

* Cada control lleva su `automation_name` con el texto del catálogo, que es lo que lee
  NVDA. No basta con la etiqueta visible: un campo con un rótulo al lado se anuncia como
  «editar, en blanco» si el nombre accesible no se pone a mano.
* El orden del recorrido con el tabulador es el del árbol, y por eso se construye en el
  orden en que se lee: primero el proveedor, luego su dirección, luego su credencial.
* Los mensajes de estado (guardado, error de validación) se anuncian con una región
  activa, no solo con texto en pantalla: quien no ve la pantalla no ve el texto.

### Linux: GTK4

* `update_property(&[accessible::Property::Label(..), Property::Description(..)])` sobre
  cada control. El repositorio ya usa este patrón en `ultra-ui-gtk`, así que no hay dos
  maneras de hacer lo mismo.
* La etiqueta de un campo se asocia con `label_widget`, para que el lector anuncie el
  rótulo al entrar en el campo y no haya que adivinarlo.

La comprobación de accesibilidad sigue el mismo camino que la de subtítulos:
`scripts/verificar-accesibilidad.ps1` sobre el árbol de accesibilidad, más una pasada con
lector de pantalla real, que es lo que de verdad decide.

## Cómo se edita cada cosa

### Proveedores

Tres clases, y la ventana tiene que distinguirlas porque se comportan distinto:

* **API remota** — dirección, dialecto (OpenAI compatible, Anthropic, Google, Groq,
  Mistral) y **referencia** a la credencial.
* **Local** — motor (Whisper o servidor local) y el estado de los pesos, que se declara:
  un local sin pesos se ve en la lista y no se elige, en vez de desaparecer sin
  explicación.
* **GPU remota o serverless** — el extremo y, si lo tiene, el arranque en frío en segundos,
  para no contarlo como caída.

**Las claves no se escriben en el fichero, y esto no es una convención de estilo.** La
configuración se comparte, se versiona, se adjunta a un informe de fallo y acaba en una
captura de pantalla. Por eso la ventana solo guarda **dónde está** la clave: el nombre de
una variable de entorno o una entrada del almacén del sistema. Hay una prueba que escribe
la configuración y comprueba que no aparece ninguna clave.

### Capacidades y cadena de respaldo

Se elige, por capacidad, qué proveedores la atienden y **en qué orden**. El orden es la
política: es lo que decide a quién se llama primero y a quién se recurre. Por eso se puede
reordenar con botones y no solo añadir y quitar, y por eso mover un escalón está probado
por índices: un proveedor puede repetirse en la cadena y entonces el nombre no basta para
identificar cuál se mueve.

Las capacidades son las del contrato, con sus matices: voz a texto **con marcas por palabra**
o por línea (un modelo sin marcas de tiempo no sirve para subtitular), texto a voz con
clonación o sin ella, visión de imagen y de vídeo, texto y vectores.

### Idioma

Se reutiliza el mismo mecanismo que la aplicación de subtítulos: los mismos ficheros
`.ftl`, el mismo catálogo y la misma negociación con el idioma del sistema. El idioma por
defecto es el del sistema, vía `system_locale_tag()`, y el desplegable ofrece **solo los
idiomas traducidos**: uno sin traducción aparecería en la lista y hablaría en otro idioma,
que es peor que no ofrecerlo.

Que sea el mismo catálogo importa más de lo que parece: un traductor que arregle una cadena
la arregla para las dos aplicaciones de una vez, en vez de descubrir a mitad de camino que
la misma frase estaba mal escrita en dos sitios.
