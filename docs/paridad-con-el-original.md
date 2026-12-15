# Paridad con la aplicación original

Esta página es la lista de lo que falta para que las dos interfaces hagan lo que hace
UltraCaptions en C#, y lo que ya se comprobó de cómo hacerlo. Existe porque el trabajo se
hace por vueltas y conviene no volver a investigar lo mismo.

El original está en `C:\b\Ultra-Creative-suite\UltraCaptions` (solo lectura, para
consultar); lo que se porta se escribe de nuevo en Rust, no se traduce línea a línea.

---

## Lo que ya está

| Qué | Dónde |
|---|---|
| Transcribir con Whisper local o proveedor remoto | `ultra-ai`, ajustes en las dos interfaces |
| Tiempos a mano: `[`, `]`, `Ctrl+N`, `Supr`, espacio | atajos en las dos interfaces |
| Importar y exportar `.srt` | `ultra-core` |
| Abrir un `.srt` por la línea de órdenes | las dos interfaces, por extensión |
| Idioma: inglés, serbio y español, con detección del sistema | `ultra-i18n` |
| Anuncios sin mover el foco, y con su urgencia | `ultra-a11y`, `ultra-ui-model` |

## Lo que falta

### 1. El tema

Las cadenas `theme-light`, `theme-dark` y `theme-high-contrast` están en los tres idiomas y
**no las usa nadie**. `ultra-a11y` ya detecta el tema del sistema y el alto contraste
(`preferred_theme()`, `high_contrast()`), y la orden `ultra-captions a11y` los imprime, pero
ninguna interfaz los aplica.

**Antes de escribirlo, esto ahorra trabajo y decide el diseño.** Las dos plataformas ya
siguen el tema del sistema sin hacer nada:

- En GTK, Adwaita resuelve los colores con el tema del escritorio, incluido el alto
  contraste.
- En WinUI, si no se pone `RequestedTheme`, la aplicación usa los ajustes del usuario; y
  **`RequestedTheme` se ignora cuando el usuario tiene alto contraste**, porque el sistema
  manda ([Microsoft](https://learn.microsoft.com/en-us/uwp/api/windows.ui.xaml.application.requestedtheme)).
  Si algún día se pone un override, va en la **raíz de la región**, no en un control suelto
  ([guía de Reactor](https://microsoft.github.io/microsoft-ui-reactor/latest/styling/)).

O sea que lo que falta no es «aplicar el tema»: es decidir si hace falta un **selector**
claro/oscuro/alto contraste que pise al sistema.

**Decidido: no lo hay.** La aplicación sigue al sistema y punto, y las cadenas huérfanas se
borraron de los tres idiomas. La razón es de accesibilidad de primer orden: quien tiene
baja visión o es ciego ya configuró su sistema con el tema, el contraste y las opciones que
necesita, y una aplicación que los anula le quita el control de su propia experiencia
visual. Además, en WinUI el selector perdería igual en alto contraste, porque el sistema
manda: sería un control que a veces no hace nada.

---

## Lo que se quitó a propósito

| Qué | Por qué |
|---|---|
| **«Acerca de»** con la guía de apoyo, y el botón de copiar la cuenta | Se retiró de las dos interfaces: el botón, el diálogo, sus textos, la guía de apoyo y la copia al portapapeles ya no existen. El original en C# sí lo tiene, así que aquí la paridad se rompe a propósito. |

---

## La prueba con lector de pantalla: primera pasada hecha

Se hizo con NVDA, siguiendo `docs/prueba-manual-accesibilidad.md`. Resultado:

- **Pasan** los pasos 1 a 4 y 9 a 14, incluido el diálogo «Acerca de» entero: la guía se
  recorría con las flechas, cada botón decía lo que hacía y copiar la cuenta se anunciaba.
  Ese diálogo se retiró después —está arriba, en «Lo que se quitó a propósito»—, así que esa
  parte ya no se puede repetir.
- **Fallaban los anuncios** (pasos 5 y 8): la región viva decía «Estado» en vez del
  mensaje, porque el nombre accesible del control lo sustituía. Arreglado y comprobado
  leyendo el árbol con UI Automation.
- **Falla el nombre de las filas de la lista** (paso 7): NVDA dice «elemento de línea 3 de
  6» y no la línea. **Sin arreglar**: ponerle nombre al contenido no basta, se probó.
- Los campos de credenciales se anuncian bien: «URL base, edición, en blanco».

De la misma prueba salió un cuarto punto: **los atajos dependen del idioma**
([`atajos-de-teclado.md`](atajos-de-teclado.md)), porque Windows cambia los aceleradores con
el idioma del sistema.

Lo que sigue sin poder hacer una máquina: confirmar con NVDA, **JAWS** y **Orca**, que se
comportan distinto entre sí.