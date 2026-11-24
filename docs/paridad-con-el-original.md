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
| **Acerca de** con la guía de apoyo | interfaz de GTK (falta la de Windows) |

## Lo que falta

### 1. El diálogo «Acerca de» en la interfaz de Windows — **hecho**

Ya está en las dos interfaces: GTK en `f468c91` y Windows después. La guía se abre con un
`ContentDialog` controlado, la caja de solo lectura recorre las tres vías y los dos
enlaces, y «Cerrar» cierra. Lo que queda de este apartado es solo el botón de copiar, que
es el punto 2.

#### Lo que costó, para no repetirlo

- Los controles de WinUI 3 no son ventanas: **ignoran los `WM_KEYDOWN` en cola**. Por eso
  el tabulador funciona y el Intro mandado con `PostMessage` no llega nunca. Este diálogo
  se dio por roto una vuelta entera por eso, y no lo estaba. Para comprobarlo se invoca el
  botón con el patrón `Invoke` de UI Automation
  (`GetCurrentPattern(InvokePattern.Pattern)`), que no necesita foco ni teclas.
- En un `TextBox` de varias líneas, `accepts_return` y `text_wrapping` van **antes** de
  `text`; al revés se queda con la primera línea (windows-rs #5358).
- La caja de la guía necesita **altura acotada**: sin ella se come el alto del diálogo y
  los dos botones de enlace quedan por debajo, fuera de la vista. Se vio al abrirlo.

Lo que se averiguó y no hay que volver a mirar:

- Reactor **sí** tiene `ContentDialog`, y es controlado: el diálogo vive en el árbol y se
  abre con estado, no llamándolo. La superficie exacta de la revisión que usamos
  (`c614bab`) es:

  ```rust
  ContentDialog::new()
      .title(textos.about_window_title)
      .content(vista)
      .is_open(self.about_open)              // la visibilidad es estado
      .primary_button_text(textos.support_copy_account)
      .close_button_text(textos.close)
      .default_button(ContentDialogButton::Close)
      .on_closed(context.callback(Message::CloseAbout))
  ```

  y se cuelga de una vista con la extensión `content_dialog()`, que la convierte en la
  raíz que se le pasa a `window_frame`.

- La guía va en un `TextBox` de solo lectura, que es lo que hace el original: así se
  recorre línea a línea con las flechas y se puede copiar con `Ctrl+C`.
- Abrir una dirección: el original usa `explorer.exe <url>` a propósito, porque funciona
  a nivel de usuario aunque la aplicación corra como administrador. En Rust es
  `std::process::Command::new("explorer").arg(url)`, sin dependencias.

#### Ya se intentó una vez, y esto es lo que pasó

Se escribió entero —estado, mensajes, botón, diálogo con la guía en una caja de solo
lectura y los dos botones de enlace— y **compila** (`cargo check -p ultra-ui-win` limpio).
No se quedó, porque no se pudo comprobar que el diálogo se abra: al pulsar Intro sobre el
botón desde fuera, la ventana se quedó igual.

Lo que sí se comprobó, y sirve para la próxima:

- El botón **está y recibe el foco**: se ve en la captura y lo dice UI Automation
  (`Button : Acerca de Ultra Captions`). El tabulador llega; lo que no llegó fue el Intro.
- Ese Intro se mandó con `PostMessage(WM_KEYDOWN, VK_RETURN)` al HWND principal, que es
  como se tabula con éxito en la interfaz de GTK. **Y ahí está el error, ya explicado**:
  los controles de WinUI 3 no son ventanas, así que **ignoran `WM_KEYDOWN` en cola**; el
  tabulador funcionó porque lo atiende el gestor de foco, no el control. No es que el
  Intro llegara y el diálogo no se abriera: el Intro no llegó nunca. Ver
  [la respuesta de Microsoft sobre WinUI 3 y `PostMessage`](https://learn.microsoft.com/en-us/answers/questions/5559327/in-winui3-desktop-application-postmessage-of-wm-ke)
  y [«You can't simulate keyboard input with PostMessage»](https://devblogs.microsoft.com/oldnewthing/20250319-00/?p=110979%2F).
- Así que lo primero **no** es dudar del montaje. Para comprobarlo hay dos caminos, y el
  bueno es el primero:
  1. **UI Automation**, que es el método preferido: buscar el botón por su nombre y
     invocarlo con el patrón `Invoke`. Sin foco, sin teclas y sin depender de qué ventana
     esté delante. `scripts/verificar-accesibilidad.ps1` ya recorre el árbol así, y de
     hecho encuentra el botón (`Button : Acerca de Ultra Captions`), o sea que solo falta
     invocarlo.
  2. `SendInput`, que inyecta la tecla a nivel del sistema pero va a la ventana que esté
     delante, así que exige traerla al frente (y quitársela a quien la tenga).
- Y conviene saber que `TextBox::is_read_only` **sí existe** en nuestra revisión, y que
  `accepts_return` y `text_wrapping` tienen que ir **antes** de `text`: al revés, una caja
  de varias líneas se queda con la primera y pierde el resto (windows-rs #5358).

### 2. El botón de copiar el número de cuenta — **hecho**

En GTK lo hace el portapapeles de GTK, sin dependencias. En Windows está en
`crates/ultra-ui-win/src/clipboard.rs`, sobre `windows-sys`. Lo que sigue es lo que hizo
falta saber; se deja escrito porque la parte delicada no es el código, es la regla. **No hace falta añadir ninguna crate nueva**: `windows-sys` 0.61.2 ya
está en `Cargo.lock` (lo usa `ultra-a11y`), así que basta con pedir las características
en `ultra-ui-win` y no cambia el `cargo-sources.json` del Flatpak:

```toml
windows-sys = { version = "0.61.2", features = [
    "Win32_Foundation", "Win32_System_DataExchange", "Win32_System_Memory"] }
```

Las firmas, ya comprobadas en la crate instalada:

```
OpenClipboard(hwndnewowner: HWND) -> BOOL
EmptyClipboard() -> BOOL
SetClipboardData(uformat: u32, hmem: HANDLE) -> HANDLE
CloseClipboard() -> BOOL
GlobalAlloc(uflags: GLOBAL_ALLOC_FLAGS, dwbytes: usize) -> HGLOBAL
GlobalLock(hmem: HGLOBAL) -> *mut c_void
GlobalUnlock(hmem: HGLOBAL) -> BOOL
GMEM_MOVEABLE: GLOBAL_ALLOC_FLAGS = 2
```

`CF_UNICODETEXT` vale **13**; conviene declararlo en el código en vez de depender de que
la crate lo exponga. Dos trampas: hay que pasar el texto en UTF-16 **con terminador
nulo**, y una vez que `SetClipboardData` acepta el bloque la memoria es del sistema — si
se libera, el portapapeles queda apuntando a memoria liberada.

### 3. El tema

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

## La prueba con lector de pantalla: primera pasada hecha

Se hizo con NVDA, siguiendo `docs/prueba-manual-accesibilidad.md`. Resultado:

- **Pasan** los pasos 1 a 4 y 9 a 14, incluido el diálogo «Acerca de» entero: la guía se
  recorre con las flechas, cada botón dice lo que hace y copiar la cuenta se anuncia.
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