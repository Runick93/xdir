# Novedades de xdir

## Sin publicar

### Arreglos
- **Windows: «Carpeta nueva» o «Archivo nuevo» donde Windows no deja escribir** (por ejemplo, en Documentos con el acceso controlado a carpetas de Seguridad de Windows) ya no muestra el cartel engañoso de Windows («No se encontró el elemento… ya no está ubicado en C:\Documentos»). Ahora sale el aviso de xdir, que dice qué pasó y cómo permitir xdir en el acceso controlado a carpetas.

## 0.2.6 — 2026-11-23

### Nuevo
- **Color de cada grupo**: clic derecho sobre la pestaña de un grupo abre un panel con los 12 colores de acento (con su nombre al pasar el mouse) o «Acento de la aplicación» para volver al de la app. La pestaña lleva un subrayado de ese color y la activa un tinte suave al 25% (con el acento de la app si no tiene color propio). Se guarda en `grupos.toml` (`color = "#RRGGBB"`, también se puede editar a mano) y los grupos existentes siguen sin color.
- En Linux, «Copiar como ruta» y demás copias de texto ahora funcionan: usan `wl-copy`, `xclip` o `xsel`, el que haya instalado.
- Los círculos del **color de acento** también muestran su nombre al pasar el mouse (Azul, Celeste, Turquesa… Gris azulado).
- **Selector de color propio de xdir**: «Otro…» en el color de acento ya no abre el cuadro de colores de Windows. Se elige en un panel con el estilo de la app: un cuadrado de saturación y brillo, una franja de tono, el valor hexadecimal (se edita como una caja de texto: clic para poner el cursor, arrastre o Mayús + flechas para seleccionar, Inicio, Fin, Supr, Ctrl+A, y Ctrl+C, Ctrl+X y Ctrl+V con el portapapeles del sistema; acepta `#F80` o `#FF8800`), la vista previa «Actual» contra «Nuevo» y una fila de colores sugeridos. También se maneja con el teclado (flechas, Mayús + izquierda o derecha para el tono, Enter acepta, Esc cancela sin cambiar nada) y respeta el modo claro y oscuro.
- **Color de fondo**: en «Más opciones» ▸ Apariencia ▸ «Color de fondo» se elige el fondo de la app entre 12 predefinidos oscuros, uno por cada énfasis y con el tinte de su color (cada uno trae el color de su panel), en círculos como los del acento y con su nombre al pasar el mouse (Azul abisal, Verde bosque, Bordó, Pizarra…), «Del tema» o «Otro…», que abre el mismo selector de color. Los paneles, los bordes y los textos se derivan del fondo para que siempre se lea, y el modo claro u oscuro pasa a ser el que corresponde a ese fondo. «Restablecer» vuelve al del tema. Se guarda y se restaura con la sesión.
- **Íconos con glow** en la barra lateral: el trazo de cada ícono, engrosado y difuminado (blur gaussiano), queda como un halo del color del ícono detrás del ícono nítido, y solo se ve en el ícono que tiene el mouse encima. Se prende en «Más opciones» ▸ Apariencia ▸ «Íconos con glow» (viene apagado, así que todo queda como antes). El blur real es de Windows; en macOS y Linux queda una copia tenue sin desenfoque.
- **La rueda dentada es más liviana**: ya no tiene «Color de Windows», «Personalizado…» ni «Novedades» (se cambian en «Más opciones» ▸ Apariencia, y las Novedades están en «Acerca de xdir»); conserva los 12 círculos de «Color de acento». Una instalación nueva arranca con todo prendido (archivos ocultos, colores por tipo, barra de grupos, árbol de carpetas, extensiones) salvo «Casillas de selección» y «El árbol sigue al panel»; quien ya tiene configuración guardada no ve cambiadas sus opciones.
- **xtree**: el botón «← xdir» tiene un contorno con el color de énfasis elegido, para que se note que es la forma de volver.
- **xtree**: al analizar un disco entero, el espacio libre aparece como un bloque más del mapa («Espacio libre», con su tamaño y su porcentaje del disco, como en SquirrelDisk). No se puede abrir y no aparece dentro de una carpeta. Se oculta con el botón nuevo de la barra superior o en Configuración ▸ xtree ▸ «Mostrar el espacio libre en el mapa» (`xtree_espacio_libre` en `config.toml`).
- **xtree**: la lista de carpetas puede ir a la izquierda o a la derecha del mapa. Se elige con el botón nuevo de la barra superior (a la izquierda de la lupa) o en Configuración ▸ xtree ▸ «Lista de carpetas de xtree» (`xtree_barra_lateral` en `config.toml`); se aplica al instante y se recuerda. La barra de datos del disco queda siempre debajo del mapa.
- **xtree**: la lista de carpetas ocupa todo el alto de la ventana y la barra de datos del disco (espacio total, utilizado y libre) pasó a la columna derecha, debajo del mapa, con un largo mucho menor.
- El botón de **xtree** del árbol (la barra lateral) tiene su propio color violeta, que ya no cambia con el énfasis elegido.

## 0.2.5 — 2026-11-22

### Nuevo
- **Esc cancela un arrastre** de una pestaña, una carpeta del árbol, un favorito o lo elegido dentro de un comprimido: todo queda como estaba (una pestaña ya movida a otro panel o a otra posición vuelve a su lugar).
- **Agregar a Lugares**, igual en las 3 plataformas: el clic derecho en una carpeta del árbol o de la lista, en el fondo de la carpeta o en el encabezado de columnas suma «Agregar a Lugares» (o «Quitar de Lugares»), que la deja en el árbol como carpeta propia. El encabezado de columnas también suma «Agregar a favoritos». En Windows, el Acceso rápido del Explorador sigue viéndose como un lugar más, sincronizado con el Explorador.
- «Acerca de xdir» dice que es para Windows, macOS y Linux y suma el ícono de GitHub abajo a la derecha, que abre el repositorio.
- Abrir una carpeta desde el árbol o desde los favoritos ya no desplaza el árbol hasta su ubicación real: la rama se despliega igual, pero la vista se queda donde estaba.
- Arrastrá una carpeta (de la lista, del mismo árbol o de otra aplicación) o una pestaña **entre dos lugares** del árbol para sumarla ahí, como en la barra lateral del Finder (una línea marca dónde queda). Soltar sobre una carpeta sigue moviendo o copiando adentro.
- **Rama de git en el pie del panel**: cuando la carpeta está dentro de un repositorio (hace falta tener git instalado), el pie de cada panel muestra la rama actual en un botón. Tocalo para ver las ramas locales y elegí una para cambiar. Si tenés cambios sin commitear que chocan con la otra rama, xdir pregunta si los guardás en el stash antes de cambiar; si decís que no, te pide confirmar de nuevo antes de descartarlos y te avisa cuántos archivos se pierden.

### Arreglos
- En la Mac y Linux, el clic derecho en el fondo de una carpeta ofrecía «Anclar a Acceso rápido» y fallaba (el Acceso rápido es de Windows): ahora ofrece «Agregar a Lugares».

## 0.2.4 — 2026-11-20

### Nuevo
- Cuando un archivo no se puede borrar, mover, renombrar o copiar porque otro programa lo tiene, xdir dice qué programa es y qué usuario lo ejecuta: en la lista de errores de la ventana de copia («En uso por PowerShell 7», con el PID y el usuario debajo) y, al renombrar y demás, en una ventana (en Windows).

## 0.2.3 — 2026-11-19

### Nuevo
- Esc después de cortar deja de cortar: lo cortado sale del portapapeles y vuelve a verse normal (si hay un filtro escrito, el siguiente Esc lo borra).
- Lo cortado (Ctrl+X / ⌘X) se ve con el ícono atenuado hasta que se pega, como en el Explorador; también lo que se corta en el Explorador.
- El árbol muestra en una sola lista las carpetas del usuario, la **Papelera** y las del Acceso rápido de Windows. En Configuración ▸ Lugares se elige cuáles se ven, en qué orden, y se suman carpetas propias. Soltar archivos sobre la Papelera del árbol los manda a la Papelera.

### Cambios
- Las copias, movimientos y extracciones corren a la vez aunque usen el mismo disco. Para que esperen en cola como antes, encendé Configuración ▸ Avanzado ▸ «Copias en cola por disco»; cada una en cola tiene el botón «Empezar ahora».
- Eliminar muestra su avance en la ventana de copia de xdir (con Pausa y Cancelar) en vez del diálogo de Windows, y en un disco sin Papelera avisa antes de eliminar definitivamente.
- La ventana de copia muestra los detalles y el gráfico de todas las copias en curso a la vez (cada una se pliega por separado) y, si no entran, se desplaza con la rueda o la barra de la derecha.
- Los mensajes de error dicen qué pasó, con qué elemento y qué hacer; en Windows avisan si el acceso controlado a carpetas (protección contra ransomware) bloqueó a xdir.

### Arreglos
- En la Mac, mover archivos a una carpeta de red (SMB) ya no falla con «No tenés permiso»: la copia se aseguraba en el disco de una forma que esos servidores rechazan.
- En Windows, minimizar la ventana de copia la deja en la barra de tareas, con el avance en verde sobre su ícono (amarillo en pausa, rojo con errores); antes se ocultaba y solo se recuperaba desde la barra de estado.

## 0.2.2 — 2026-11-16

### Nuevo
- El logo de Runick de «Acerca de xdir» ahora está animado.
- El instalador de Windows suma el logo de Runick en el panel de la bienvenida y el ícono de xdir junto al título y arriba a la derecha en las demás pantallas.
- **Terminal por defecto**: elegí qué terminal abre «Abrir la terminal en la carpeta» en Configuración ▸ Avanzado ▸ Terminal, o con clic derecho sobre una del menú `>_` → «Usar por defecto» (la elegida dice «Por defecto»). Se detectan más terminales: en la Mac Ghostty, Warp, WezTerm, Alacritty, kitty, Hyper y Tabby además de Terminal e iTerm; en Windows también Git Bash; en Linux todas las que estén instaladas. Otra cualquiera se agrega con `terminal_propia` en config.toml.

### Cambios
- El comando «Abrir PowerShell en la carpeta» (en la Mac, «Abrir Terminal en la carpeta») pasa a llamarse «Abrir la terminal en la carpeta» y abre la terminal por defecto; «Abrir CMD en la carpeta» sigue abriendo CMD.

## 0.2.1 — 2026-11-14

### Nuevo
- En la Mac, «Carpeta nueva» y «Archivo de texto nuevo» en el menú del fondo de la carpeta, con su atajo a la derecha.
- Botón «← xdir» en la barra de xtree para volver a los paneles (lo mismo que Esc).
- La barra de estado suma también lo que pesan las carpetas elegidas: «calculando…» y después el total, sin trabar la ventana. En carpetas de red se calcula al tocar «calcular tamaño».
- **Comparar contenido** (paleta o menú del archivo): con dos archivos elegidos, uno en cada panel o dos en el mismo, dice si son iguales byte a byte o en qué posición empiezan a ser distintos, con avance y Cancelar, también dentro de un comprimido o en una carpeta de red. El panel de información suma la sección **Suma de verificación** (SHA-256 o MD5, con «Copiar» y «Comparar con…» para pegar la suma publicada).
- Arrastrá archivos a una carpeta del árbol (desde un panel, el Finder o el Explorador) para moverlos o copiarlos ahí, como en una carpeta de la lista. Si te quedás un momento sobre una carpeta plegada, se despliega.
- **Buscar en xtree**: `Ctrl+F` / `⌘F` o la lupa buscan por nombre en todo lo analizado (también mientras analiza), y escribir las primeras letras va a esa carpeta del nivel. El botón «Colores» cambia el color del mapa.
- Expulsar un disco o desconectar una conexión da señal mientras dura: la barra de estado dice «Expulsando "Pendrive"…» (o que espera a que terminen las copias o las lecturas en curso) y su ⏏ gira en el árbol, en «Este equipo», en el panel de información y en Configuración ▸ Red; un segundo clic no hace nada. Al terminar, «Se expulsó "Pendrive": ya lo podés quitar» (o «Se desconectó "srv"»).
- Indicador de actividad en la barra de estado: un círculo girando mientras haya algo en segundo plano (conexiones, expulsar, tamaño de lo elegido, comparar contenido, sumas de verificación, búsquedas, carpetas que tardan, xtree, extracciones). Al pasar el mouse dice qué está en curso; con copias, un clic abre su ventana. No aparece por lo que dura menos de 0,3 s.
- **Historial de crecimiento en xtree**: cada análisis guarda una foto de los tamaños, y la tarjeta de la carpeta muestra cuánto creció en 7, 30 o 90 días, un gráfico y las 5 subcarpetas que más crecieron (clic para entrar). En la tabla, una ▲ marca las carpetas que crecieron mucho. Se apaga o se borra en Configuración ▸ xtree; los discos de red no guardan historial.

### Cambios
- Cualquier carpeta que tarda más de medio segundo en leerse (local, de red o comprimida) muestra «Cargando…» con el indicador girando, encima de lo que ya llegó. En red sigue el aviso «Conectando…» / «no responde».
- xtree ya no analiza apenas se abre: elegís el disco y tocás «Analizar». «Analizar al abrir xtree» (Configuración ▸ xtree) lo deja como antes.
- Los botones del pie del panel (carpeta nueva y vista) son más grandes.
- En xtree, los colores del mapa pasan de la `T` a `Ctrl+T` / `⌘T` (se cambia en Atajos de teclado): la `T` ahora salta a la carpeta que empieza con T.
- En xtree, analizar de nuevo con permisos pasa de la `A` a `Ctrl+Shift+A` / `⇧⌘A`: ninguna letra sola hace otra cosa que ir a la carpeta que empieza así.

### Arreglos
- La vista previa de algo dentro de un comprimido ya no puede quedar vacía si se pasó a otro elemento y se volvió justo cuando terminaba de extraerse.
- Con «El árbol sigue al panel», ir a una carpeta desde los favoritos o el Acceso rápido también despliega su ubicación real en el árbol.
- El árbol de carpetas ya muestra u oculta las carpetas ocultas al cambiar «Mostrar archivos ocultos», sin tener que plegarlo y desplegarlo de nuevo; lo desplegado queda como estaba.

## 0.2.0 — 2026-11-11

### Nuevo
- **xdir para macOS**: la app ahora también anda en la Mac (Apple Silicon e Intel), con los atajos de ⌘ y las costumbres del Finder.
- **xtree dentro de xdir**: el mapa de uso de disco se abre en la misma ventana, también en macOS.
  - Muestra el porcentaje y el tiempo del escaneo («Escaneando… 37 % · 0:42», «Análisis completado en 1:23»).
  - Mientras escanea podés seguir trabajando: el botón «xtree» de la barra de estado y el árbol muestran cómo va.
- **Organizar la lista**
  - Cada carpeta recuerda su vista, orden, columnas y filtros; «Usar esta vista en todas las carpetas» y «Restablecer la vista de esta carpeta» en el menú «Ver».
  - Agrupar por nombre, fecha, tipo, tamaño, dimensiones o duración, con grupos que se pliegan.
  - Filtros por columna desde el encabezado.
  - Vistas **Lista**, **Contenido** y **Galería**.
  - Casillas de selección (switch en la rueda dentada).
  - Columnas Dimensiones, Duración, Autor, Etiquetas, Artista y Álbum.
  - Seleccionar y deseleccionar por patrón (`Ctrl+Más` / `⌘+`), y la barra de estado suma lo que pesa la selección.
- **Ver sin abrir**
  - Columna de vista previa con la imagen o el texto y los detalles del archivo (`Alt+P` / `⌥⌘P`).
  - Vista rápida con la barra espaciadora: en Windows con los visores del Explorador, en la Mac con QuickLook.
  - Panel de información (`Alt+Enter` / `⌘I`): etiquetas, tamaño de carpetas, Abrir con, comentarios y permisos.
- **Operaciones con archivos**
  - Ventana de copia propia: cola, pausa, gráfico de velocidad, archivos que ya existen (Reemplazar, Conservar ambos, Omitir, Combinar) y errores con Reintentar.
  - **Duplicar** (`Ctrl+D` / `⌘D`) y **Carpeta nueva con la selección** (`Ctrl+Alt+Shift+N` / `⌃⌘N`).
  - **Renombrar varios** con vista previa en la lista (`F2` con varios seleccionados).
  - **Comprimir** en zip, **Extraer aquí** y **Extraer en una carpeta** (tar.gz también, en la Mac).
  - **Devolver** desde la Papelera, **Crear acceso directo**, **Mostrar el original** y **Expulsar** discos.
  - Archivo de texto nuevo (`Ctrl+Alt+N` / `⌥⌘N`) y «Copiar como ruta de acceso».
- **Archivos comprimidos**: un zip o tar.gz se abre como una carpeta de solo lectura; lo de adentro se abre, se previsualiza y se copia a otro panel.
- **Configuración**: pestaña propia (`Ctrl+,` / `⌘,` o «Más opciones…» de la rueda dentada) con buscador y editor de atajos. Lo que cambiás se guarda en `config.toml` sin tocar lo que escribiste a mano.
- **Red**
  - «Conectar a un servidor…» (`Ctrl+K` / `⌘K`) con favoritos y recientes.
  - «Red» en el árbol: favoritos, lo conectado y los equipos de la red local.
  - Desconectar con ⏏ y, en Windows, conectar y desconectar unidades de red.
- **Novedades**: esta pestaña, desde la rueda dentada, «Acerca de xdir» o la paleta. Después de actualizar, la barra de estado te avisa.
- Carteles de ayuda en los botones que son solo un ícono.
- Historial de Atrás y Adelante con clic derecho sobre el botón.
- Más consolas: Windows Terminal e iTerm, si están instalados.

### Cambios
- Favoritos pasa a `Ctrl+Shift+D` / `⇧⌘D`: `Ctrl+D` ahora duplica.
- En la Mac, las vistas van de `⌥⌘1` a `⌥⌘7` (`⇧⌘3`, `⇧⌘4` y `⇧⌘5` son las capturas del sistema).
- La rueda dentada suma «Mostrar extensiones», «Casillas de selección», «Mostrar archivos ocultos» y «El árbol sigue al panel»; abajo quedan Novedades, Más opciones… y Acerca de xdir.
- El árbol sigue a la carpeta del panel activo.
- Las carpetas de red lentas ya no traban la ventana: la lista muestra «Conectando…» o «no responde».
- El buscador también filtra en la Papelera y en otras carpetas virtuales.
- xtree ya no es un programa aparte.

### Arreglos
- Los atajos con Alt y Ctrl juntos (en la Mac, ⌥ y ⌘) no andaban.
- En la Mac, el tipo de archivo siempre empieza con mayúscula.
- **Seguridad**
  - Extraer un comprimido nunca escribe fuera de la carpeta elegida ni deja enlaces que apunten afuera, y lo extraído conserva la marca de «descargado de internet».
  - Devolver desde la Papelera nunca escribe fuera del disco ni sigue enlaces, y una Papelera con datos armados a propósito no traba xdir.
  - Copiar, mover y deshacer nunca pisan un archivo que ya existe, y un corte no deja archivos a medias que parezcan completos.
  - La carpeta temporal de los archivos comprimidos es privada de tu usuario y se borra al cerrar.
  - xdir no guarda contraseñas de red: las guarda el sistema.

## 0.1.23 — 2026-11-08
- xtree, el mapa de uso de disco (con lectura rápida de la MFT), viene con xdir y se abre desde la barra de estado.
- El grupo Acceso rápido del árbol se puede plegar y recuerda cómo quedó.

## 0.1.22 — 2026-11-04
- El árbol ya no muestra el encabezado de Acceso rápido.
- El título de la ventana muestra el usuario.

## 0.1.21 — 2026-11-03
- Barra lateral con el Acceso rápido del Explorador; suelta, queda una franja de íconos que se abre al pasar el mouse.

## 0.1.20 — 2026-11-02
- Los discos que se enchufan o se quitan aparecen y desaparecen solos.
- Se quitó la actualización automática.
- Vigilar una carpeta ya no impide borrarla.

## 0.1.19 — 2026-10-29
- Barra lateral como la del Explorador: Inicio, Galería, OneDrive, Acceso rápido y el nombre de cada unidad.

## 0.1.18 — 2026-10-29
- Botón de carpeta nueva en el pie del panel y lugar libre al final de la lista.
- Los zip se abren como carpetas del Explorador.

## 0.1.17 — 2026-10-29
- Al prender la barra de grupos aparece un grupo temporal con los paneles de ahora.
- Abrir una carpeta de red desde Favoritos pide las credenciales.

## 0.1.16 — 2026-10-29
- De fábrica: árbol fijo y a la vista, sin barra de grupos ni colores por tipo.

## 0.1.15 — 2026-10-29
- Barra de pestañas de grupos, chincheta para fijar el árbol y botón de vista en cada panel.
- Red en el árbol.

## 0.1.14 — 2026-10-28
- «Nuevo › Carpeta» del menú contextual deja el nombre listo para escribir.

## 0.1.13 — 2026-10-28
- Botón para actualizar en «Acerca de xdir», también en la versión portable.

## 0.1.12 — 2026-10-28
- Ícono propio para el Escritorio en el árbol.

## 0.1.11 — 2026-10-28
- Aviso de versión nueva y actualización automática.

## 0.1.10 — 2026-10-28
- Pestañas flotantes, árbol de carpetas nuevo y menú de subcarpetas en la barra de dirección.
- Pegar archivos copiados en un Escritorio remoto.

## 0.1.9 — 2026-10-28
- Barra de pestañas, barra de dirección por tramos, columnas e ícono nuevos.

## 0.1.8 — 2026-10-28
- La barra de dirección recuerda las rutas escritas.

## 0.1.7 — 2026-10-28
- «Acerca de xdir» en la rueda dentada, con la versión y para reportar un problema.
- El título de la ventana muestra el grupo cargado.

## 0.1.6 — 2026-10-27
- Menú de consolas: clic derecho para abrir como administrador o como otro usuario.
- Menú del fondo de la lista con Ver, Ordenar por, Actualizar, Pegar y Deshacer.

## 0.1.5 — 2026-10-26
- El rectángulo de selección arranca desde cualquier lugar de la fila, y un clic en un hueco limpia la selección.

## 0.1.4 — 2026-10-26
- Selección con un rectángulo del mouse.

## 0.1.3 — 2026-10-26
- Las rutas de red escritas en la barra piden credenciales y muestran el error en vez de solo pitar.

## 0.1.2 — 2026-10-26
- Árbol de carpetas incluido (oculto hasta prenderlo) y colores por tipo de fábrica.

## 0.1.1 — 2026-10-26
- Primera versión: hasta cuatro paneles con pestañas, favoritos, grupos, salto rápido y paleta de comandos, vistas de íconos y miniaturas, colores por tipo, atajos en `config.toml` e instalador.
