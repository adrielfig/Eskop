<div align="center">

<img src="../assets/eskop.png" width="96" alt="">

# Eskop

Todo tu correo en una aplicación ligera: Gmail, Outlook, Hotmail y tu propio dominio.

[![Release](https://img.shields.io/github/v/release/adrielfig/Eskop?color=e0a83a)](https://github.com/adrielfig/Eskop/releases/latest)
![Windows](https://img.shields.io/badge/Windows-x64%20%7C%20x86%20%7C%20ARM64-3b6ea8)
[![License: MIT](https://img.shields.io/badge/license-MIT-4c9a6a)](../LICENSE)

<a href="../README.md">English</a> · <a href="README.de.md">Deutsch</a> · <b>Español</b> · <a href="README.fr.md">Français</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a>

<img src="../assets/preview/es.png" width="820" alt="La ventana de Eskop con la bandeja de entrada de dos cuentas">

**[Descargar](https://github.com/adrielfig/Eskop/releases/latest)**

</div>

## Funciones

- **Todas tus cuentas juntas.** Gmail, Outlook, Hotmail y cualquier dominio con IMAP y SMTP, en una sola bandeja o una por una. Escribe tu dirección y Eskop busca los servidores por sí solo.
- **Los mensajes llegan solos.** Los mensajes nuevos aparecen en unos instantes, con un aviso. Al cerrar la ventana, Eskop sigue en la bandeja del sistema.
- **Conversaciones completas.** Cada mensaje se muestra con sus respuestas, incluidas las tuyas. Archiva, destaca, mueve, elimina o marca como spam, de uno en uno o varios a la vez. Ponles etiquetas con tus propios nombres y colores, que se quedan en tu PC.
- **Todo para escribir.** Formato, archivos adjuntos, borradores, firma y sugerencias de personas que conoces. Responde, responde a todos o reenvía.
- **Busca como lo recuerdas.** Encuentra palabras en mayúsculas o minúsculas, con o sin acentos, también sin internet, en los mensajes que ya están en tu PC. Los filtros la acotan por persona, asunto, carpeta, fecha, archivos adjuntos, sin leer y destacados.
- **Todo a mano.** Apunta a un mensaje para archivarlo o eliminarlo, o haz clic derecho para lo demás. Abre los mensajes al lado de la lista, imprímelos, guárdalos como archivo o mira el original.
- **A tu manera.** Seis temas o tus propios colores, cualquier fuente de tu PC, el tamaño del texto, de la ventana y de los elementos, y una imagen detrás de todo con la opacidad que quieras.
- **Privado.** Las imágenes de internet quedan ocultas hasta que las pides, para que el remitente no sepa qué abriste. Los mensajes no pueden ejecutar scripts, Windows cifra las contraseñas y tu correo no pasa por ningún otro servidor.
- **Atajos de teclado.** Las mismas teclas que Gmail: C para redactar, R para responder, E para archivar, J y K para moverte, / para buscar.
- **Ligero.** Un solo programa pequeño, sin instalador. En la bandeja libera la ventana y conserva solo lo necesario para recibir mensajes.
- **8 idiomas.** Inglés, alemán, español, francés, portugués, chino, japonés y coreano. Sigue el idioma de Windows o el que elijas.

## Primeros pasos

1. Descarga el programa de la [última versión](https://github.com/adrielfig/Eskop/releases/latest) y ponlo en una carpeta propia: `Eskop-x64.exe` para la mayoría de los PC, `Eskop-x86.exe` para Windows de 32 bits o `Eskop-arm64.exe` para los PC con procesador ARM.
2. Ábrelo, haz clic en **Añadir cuenta** y escribe tu dirección.
3. Escribe tu contraseña. Gmail, Outlook y Hotmail tienen reglas propias: consulta la siguiente sección.

Hecho para Windows en x64, x86 y ARM64, y probado en Windows 10 de 64 bits. La ventana usa WebView2, que viene con Windows 11 y con Windows 10 actualizado. El programa no está firmado, así que Windows puede mostrar una advertencia la primera vez.

## Cuentas de Google y Microsoft

**Gmail** funciona con una contraseña de aplicación. Activa la verificación en dos pasos en tu cuenta de Google, crea la contraseña en [myaccount.google.com/apppasswords](https://myaccount.google.com/apppasswords) y úsala en Eskop.

**Outlook, Hotmail y Live** ya no aceptan contraseñas en las aplicaciones de correo: inicias sesión en la página de Microsoft, que pide un código a cada aplicación. El código es gratis y solo se obtiene una vez:

1. Abre [entra.microsoft.com](https://entra.microsoft.com) y ve a **App registrations → New registration**. Microsoft pide un directorio; si no tienes ninguno, una cuenta gratuita de Azure lo crea.
2. Elige cuentas en cualquier directorio organizativo **y cuentas personales de Microsoft**. Como URI de redirección, elige **Public client/native** y escribe `http://localhost`.
3. Copia el **Application (client) ID** en **Configuración → Inicio de sesión con Google y Microsoft** de Eskop y añade tu cuenta.

El **inicio de sesión con Google**, sin contraseña de aplicación, es opcional. En [console.cloud.google.com](https://console.cloud.google.com), crea un proyecto, configura la pantalla de consentimiento contigo como usuario de prueba, crea un cliente OAuth de tipo **Desktop app** y copia su ID y su secreto en el mismo lugar. Mientras el proyecto está en pruebas, Google pide iniciar sesión de nuevo cada 7 días.

## Configuración predeterminada

| Opción | Valor |
| --- | --- |
| Idioma | Igual que Windows |
| Avisar de los mensajes nuevos | Activado |
| Mostrar siempre las imágenes de internet | Desactivado |
| Iniciar con Windows | Desactivado |
| Aceleración por hardware | Desactivado |
| Firma | Ninguna |
| Tema | Igual que Windows |
| Fuente | La del tema |
| Tamaño del texto | 14 px |
| Tamaño de la interfaz | 100% |
| Tamaño de los elementos | Normal |
| Imagen de fondo | Ninguna |
| Orden | Más recientes primero |
| Agrupar los mensajes en conversaciones | Activado |
| Mostrar el principio del texto | Activado |
| Mostrar la inicial de cada persona | Desactivado |
| Abrir los mensajes al lado de la lista | Desactivado |

La configuración se guarda en `eskop.ini` y los mensajes en `eskop.db`, junto al programa. La ventana de configuración muestra tu versión y busca una más nueva cuando lo pides; para actualizar, sal de Eskop y reemplaza el programa. Para quitar Eskop, desactiva **Iniciar con Windows** y borra su carpeta. Tus mensajes siguen en los servidores.

## Rendimiento

| Estado | CPU (un núcleo) | CPU (todo el PC) | Memoria privada | Solo Eskop |
| --- | ---: | ---: | ---: | ---: |
| Ventana abierta | 0,19% | 0,05% | 107,4 MB | 4,5 MB |
| En la bandeja | 0,00% | 0,00% | 4,3 MB | 4,3 MB |

Versión 0.1.0, medida durante 12 segundos en cada estado en un Intel Core i5-2400 con Windows 10, con una cuenta y 237 mensajes. Con la ventana abierta, la mayor parte de la memoria es de WebView2, el motor de navegador de Windows. La aceleración por hardware, desactivada de forma predeterminada, añade unos 80 MB en este PC. Los resultados varían según el PC y los mensajes. Para medir el tuyo, usa PowerShell 7:

```powershell
.\scripts\benchmark.ps1 -Folder "C:\Apps\Eskop"
```

## Compilar desde el código

Necesitas [Rust](https://rustup.rs) 1.95 o posterior y las herramientas de compilación de C++ de Visual Studio.

```powershell
git clone https://github.com/adrielfig/Eskop.git
cd Eskop
cargo test
cargo build --release
```

Para los otros procesadores, añade el destino una vez y compila para él:

```powershell
rustup target add i686-pc-windows-msvc aarch64-pc-windows-msvc
cargo build --release --target i686-pc-windows-msvc
cargo build --release --target aarch64-pc-windows-msvc
```

El programa se crea en `target\release\eskop.exe`. Para añadir un idioma, edita [`src/i18n.rs`](../src/i18n.rs); el compilador indica lo que falta. Para incluir los códigos de Google y Microsoft en tu copia, define `ESKOP_GOOGLE_CLIENT_ID`, `ESKOP_GOOGLE_CLIENT_SECRET` y `ESKOP_MICROSOFT_CLIENT_ID` antes de compilar.

## Licencia

[MIT](../LICENSE): úsalo, modifícalo, compártelo y véndelo libremente, conservando el aviso de copyright.
