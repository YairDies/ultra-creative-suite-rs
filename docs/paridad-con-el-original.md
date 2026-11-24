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

### 1. El diálogo «Acerca de» en la interfaz de Windows

Ya está hecho en GTK (commit `f468c91`): botón, ventana, guía en un `TextView` de solo
lectura, Escape para cerrar y el foco al empezar en la guía. En Windows falta lo mismo.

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
  como se tabula con éxito en la interfaz de GTK. En WinUI el tabulador pasa por el
  gestor de foco y funciona, pero **Intro puede no recorrer el mismo camino**. Antes de
  dar el diálogo por roto, hay que probar una pulsación de verdad (o `SendInput`, que
  inyecta la tecla en la cola de entrada como si la hubiera pulsado alguien).
- Lo otro que puede estar mal es el montaje: el diálogo se cuelga de la vista raíz con
  `content_dialog()` y se abre con `is_open(true)`. Si el Intro sí llegó, entonces el
  problema está ahí.
- Y conviene saber que `TextBox::is_read_only` **sí existe** en nuestra revisión, y que
  `accepts_return` y `text_wrapping` tienen que ir **antes** de `text`: al revés, una caja
  de varias líneas se queda con la primera y pierde el resto (windows-rs #5358).

### 2. El botón de copiar el número de cuenta

En GTK se copia con el portapapeles de GTK, sin dependencias. En Windows hace falta la
API del sistema. **No hace falta añadir ninguna crate nueva**: `windows-sys` 0.61.2 ya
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

Las cadenas `theme-light`, `theme-dark` y `theme-high-contrast` están en los tres idiomas
y **no las usa nadie**. `ultra-a11y` ya detecta el tema del sistema y el alto contraste
(`preferred_theme()`, `high_contrast()`), y la orden `ultra-captions a11y` los imprime,
pero ninguna interfaz los aplica.

En GTK el tema de alto contraste llega solo del sistema; en Windows hay que aplicarlo. El
original lo comparte con el resto de la suite (claro, oscuro y alto contraste) y detecta
el lector de pantalla para arrancar en el modo adecuado.

---

## La prueba que sigue necesitando una persona

Que NVDA, JAWS u Orca lean bien lo que ya está: `docs/prueba-manual-accesibilidad.md`.
Todo lo demás se comprueba sin oídos: el orden del tabulador y los nombres accesibles con
`scripts/probar-gtk-en-windows.ps1 -AuditarFoco`, y la parte estructural de Windows con
`scripts/verificar-accesibilidad.ps1`.