<div align="center">
  <img src="assets/icon/icon.png" width="96" alt="Icono de Aira mod con la insignia MOD">
  <h1>Aira mod</h1>
  <p>Cliente de escritorio de YouTube Music, hecho en Rust con egui y rodio.</p>
</div>

## Descargar e instalar

Descarga el archivo `aira-mod-setup-0.5.4.exe` de [Releases](https://github.com/13felixlopez/Aerimod/releases/latest) y ejecútalo en Windows 10 u 11 de 64 bits (x64). El asistente instala Aira mod para tu usuario, añade un acceso al menú Inicio y registra la desinstalación en Configuración de Windows. Puedes elegir el idioma y crear un acceso directo en el escritorio.

El archivo `aira-mod.exe` que sale directamente de Cargo es el ejecutable suelto. Si quieres el asistente de instalación, descarga el archivo que lleva `-setup-` en el nombre. Para una instalación realmente portátil, coloca el archivo `portable.txt` de `installer/` junto al ejecutable. Así los ajustes se guardan en una carpeta `data` al lado del programa.

## Actualizaciones

Aira mod busca versiones estables en [13felixlopez/Aerimod](https://github.com/13felixlopez/Aerimod/releases) al iniciar. Puedes consultar el estado y repetir la búsqueda en **Configuración › Acerca de**. Cuando hay un instalador nuevo, la app lo descarga al pulsar **Descargar instalador** y comprueba el tamaño y el SHA-256 publicados por GitHub. Después, **Abrir instalador** abre el asistente de Windows y cierra Aira mod para que pueda actualizarse. Desde el ejecutable suelto puedes abrir Releases e instalar la nueva versión.

## Reproducir en una pantalla

Abre **Reproducir en**, activa la búsqueda de dispositivos en tu red y selecciona una pantalla Chromecast. En **Mostrar en Chromecast** puedes elegir **Portada**, **Video**, **Letra** o **Modo fiesta**. El modo fiesta muestra la portada, letras grandes cuando están disponibles y la próxima canción. Si falta el video o la letra, el receptor muestra la portada. Las letras con tiempos siguen la posición de reproducción. El modo video envía la imagen del videoclip a un máximo de 10 fps.

La portada funciona con el receptor estándar de Chromecast. Para activar video y letra, registra [el receptor HTTPS de Aira mod](https://13felixlopez.github.io/Aerimod/cast/) como **Custom Receiver** en la [consola de Google Cast](https://cast.google.com/publish/). Si aún está sin publicar, registra el Chromecast como dispositivo de prueba en esa consola. Pega el ID de ocho caracteres en **Reproducir en › Configurar receptor Chromecast** y pulsa **Guardar**. Puedes abrir el mismo formulario desde **Configuración › Sonido**.

La [guía en español](https://13felixlopez.github.io/Aerimod/cast/setup.html) incluye los pasos de registro. Para distribuir compilaciones con un receptor incorporado, define la variable `AIRA_CAST_APP_ID` en GitHub Actions. Si guardas un ID en la aplicación, se usa antes que el ID incorporado.

## Control desde el móvil

En **Configuración › Conexiones**, activa **Control desde el móvil**. Abre en el móvil el enlace privado que aparece debajo, estando en la misma red Wi-Fi que el PC. Podrás pausar, saltar canciones, ajustar posición y volumen, y elegir una canción de la cola. El enlace cambia al desactivar y volver a activar la función; desactívala para cerrar el acceso. Puede ser necesario permitir Aira mod en el firewall de Windows para redes privadas. La conexión local usa HTTP, así que comparte el enlace solo con personas de confianza en tu red.

## Uso diario

- **Biblioteca y cuenta.** Inicia sesión en **Configuración › Cuenta** para acceder a tus listas, recomendaciones, historial y favoritos. Puedes buscar música sin iniciar sesión.
- **Reproducción.** Usa la cola, la radio de canciones, la reproducción sin pausas, el ecualizador y las salidas de audio locales, AirPlay o Chromecast.
- **Letras y apariencia.** Cambia el origen de las letras, su traducción o desfase en **Configuración › Letra**, y elige un tema, un color de acento y una variante del icono.
- **Descargas y listas.** Descarga canciones para escucharlas sin conexión. Desde **Configuración › Conexiones** puedes importar listas compatibles y configurar Last.fm o ListenBrainz.
- **Discord.** Para activar Rich Presence con tu propia aplicación de Discord, define `AIRA_DISCORD_APP_ID`. Para mostrar la insignia MOD en Discord, define también `AIRA_ASSET_BASE` con la URL HTTPS que sirve la carpeta `site/`.

## Compilar y publicar

En Windows, instala la cadena Rust para MSVC, los componentes de C++ de Visual Studio y [Inno Setup 6](https://jrsoftware.org/inno-setup/downloads). Ejecuta estos comandos en la carpeta del repositorio:

```powershell
cargo +stable-x86_64-pc-windows-msvc build --release --locked
iscc installer/aira-mod.iss
```

El ejecutable se genera en `target/release/aira-mod.exe` y el instalador en `installer/Output/`. El código conserva los scripts de empaquetado de Linux en `linux/` y de macOS en `macos/`. El flujo de Releases publica el instalador para Windows x64.

Para publicar una versión nueva, aumenta el mismo número en `Cargo.toml`, `Cargo.lock` y `installer/aira-mod.iss`, actualiza las notas, sube el commit y crea una etiqueta estable con ese número, por ejemplo `v0.5.1`. GitHub Actions compila la etiqueta y publica el instalador como un release. Las instalaciones anteriores lo verán en la siguiente búsqueda de actualizaciones.

## Ideas de mejora

- Mejorar la fluidez del video en Chromecast y añadir una prueba de sincronía entre imagen, sonido y letras en televisores reales.
- Mostrar una vista previa del modo elegido y permitir recordar la preferencia para cada pantalla.
- Añadir una página de diagnóstico que distinga problemas de descubrimiento, red y registro del receptor Cast.
- Publicar instaladores de ARM64 después de comprobar la instalación y la actualización en equipos con Windows ARM.
- Añadir un modo de ensayo con tamaño de letra ajustable y control del desfase desde la pantalla principal.

## Créditos y licencia

Gracias a [grapedjuice](https://github.com/grapedjuice) y a todas las personas que contribuyen al [repositorio original ytm-rs](https://github.com/grapedjuice/ytm-rs). Aira mod deriva de ese trabajo y conserva su historial, sus avisos de autoría y la licencia [GNU GPL-3.0](LICENSE).

Aira mod cambió el nombre y los iconos, añadió los modos de pantalla Chromecast y adaptó el instalador y el canal de actualizaciones para este repositorio. La versión 0.5.1 incorporó el instalador x64 en español y el canal estable de Aerimod. La 0.5.2, preparada el 22 de diciembre de 2026, actualiza el motor JavaScript integrado para corregir el aviso de RustSec. El código fuente correspondiente a cada instalador publicado está en la etiqueta del mismo número, accesible en [Releases](https://github.com/13felixlopez/Aerimod/releases). Las dependencias conservan sus propias licencias.
