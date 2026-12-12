# ultra-ai-daemon

El servicio central de la suite: mantiene la configuración, enruta cada capacidad por su
cadena y atiende las inferencias. Habla por el canal local del sistema (named pipes en
Windows, sockets de dominio en Linux) con sobres que tienen forma de petición HTTP: método,
ruta y cuerpo.

## Rutas

Las rutas viven en `ultra_ai_proto::rutas`, que es el contrato que comparten el daemon y las
aplicaciones.

| Ruta | Método | Qué hace |
|---|---|---|
| `/v1/health` | GET | Estado del servicio, revisión y salud de cada proveedor. |
| `/v1/route` | POST | La cadena resuelta de una capacidad, sin llamar a nadie. |
| `/v1/infer` | POST | Atiende una inferencia por la cadena. |
| `/v1/apps` | POST | Da de alta una aplicación en el catálogo. |
| `/v1/settings/open` | POST | Abre la interfaz de configuración. |
| `/v1/reload` | POST | **Relee la configuración y la aplica sin reiniciar.** |

## Recargar la configuración en caliente

Antes de esta ruta, la configuración se leía una vez al arrancar: cambiar una cadena en la
ventana de ajustes no servía de nada hasta reiniciar el servicio. `POST /v1/reload` relee
el fichero que se le pasó con `--config`, lo valida y lo aplica **de golpe**.

### Cómo se aplica, y por qué así

La configuración y el repartidor que la ejecuta se guardan **juntos** en un mismo paquete
inmutable, detrás de un `ArcSwap`. Cada petición se lleva una instantánea de ese paquete y
trabaja con ella hasta el final. De ahí salen tres garantías:

* **No hay estados intermedios.** Si la configuración y el repartidor fueran dos campos sueltos,
  habría un instante con la configuración nueva y el repartidor viejo, y una petición que cayera
  justo ahí elegiría un proveedor con las reglas de antes.
* **Las peticiones en vuelo terminan con lo que empezaron.** Quien ya cogió su instantánea la
  sostiene hasta el final, aunque la recarga ocurra a mitad. Las siguientes ven lo nuevo.
* **La recarga no espera a las inferencias, ni al revés.** Las lecturas no toman ningún
  cerrojo, así que una transcripción de dos minutos no retrasa una recarga.

Si la validación falla, **no se aplica nada**: la configuración anterior sigue sirviendo. La
revisión solo sube cuando el cambio se aplica de verdad.

### Respuesta 200

```json
{
  "revision": 7,
  "proveedores": 3,
  "cadenas": 4,
  "avisos": ["la cadena de «speech-to-text» usa «x» con un modelo que no consta en el descubrimiento"]
}
```

El campo `avisos` se omite cuando está vacío. Viene de la validación: no impide aplicar la
configuración, pero conviene saberlo.

### Respuesta 422: no se aplicó

Dos motivos, los dos con el mismo estado porque los dos se arreglan editando el fichero:

```json
{ "error": "no se pudo leer la configuración: …/ultra-ai.toml: No such file or directory",
  "revision": 6 }
```

```json
{ "error": "configuración inválida",
  "revision": 6,
  "errors": ["la cadena de «speech-to-text+word» usa «groq» con el modelo «x», que no satisface esa capacidad"],
  "warnings": [] }
```

En los dos, `revision` es la que el servicio **sigue** usando, no la que se intentó aplicar.

### Lo que no hay: un 500

El contrato de esta ruta contemplaba un 500 para cuando no se pudiera reconstruir el
repartidor. Hoy ese camino no existe: `Repartidor::con_sistema` no puede fallar (devuelve el
repartidor, no un `Result`), así que inventar un 500 sería un estado que nadie puede provocar. Si
algún día la construcción pasa a poder fallar, el sitio es `ServiceState::aplicar`, antes del
cambio, para que la configuración anterior siga sirviendo.

### Deudas conocidas

* **No hay vigilante del fichero.** La recarga es explícita. Un `notify` que llame a la misma
  función es una comodidad posterior, no una pieza que falte.
* **La ventana de ajustes sí llama a esta ruta**: al guardar pide la recarga y cuenta lo que
  pasó —recargada, servicio sin arrancar, o rechazada con el motivo—. Se dejó de hacer a mano
* El canal de la ventana de configuración (`ultra-ai.ultra-ai-settings`) se abre **siempre**,
  aunque la ventana no esté en el catálogo de aplicaciones: no consume capacidades, así que no
  tiene ficha de aplicación, pero es la que pide la recarga. Sin ese canal no habría por dónde
  pedirla en una instalación normal.
* **Si el fichero se escribe sin ser atómico**, la recarga puede leerlo a medias y contestar
  422. Eso es correcto —no se aplica nada y el servicio sigue—, pero la escritura atómica le
  toca a quien escribe, y esa parte ya está resuelta en `ultra-ai-settings`.
