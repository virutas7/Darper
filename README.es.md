# Darper

**Capa de compatibilidad que ejecuta de forma nativa en Windows un título de Xbox Series, creada
fusionando [Darner](https://git.gtahub.st/TrustNo1/Darner) y [LarpCity (`larp`)](https://github.com/larpcity/larp)
en un único código.**

> 🇬🇧 **[Read in English](README.md)** (la versión en inglés es la más completa).

---

> [!WARNING]
> **Estado del proyecto: publicado tal cual; probablemente no se vuelva a actualizar.**
>
> Darper fue un experimento puntual: coger los dos forks más avanzados de la misma base y fusionar
> lo mejor de cada uno. Compila y pasan sus más de 2.200 tests, y se publica para que el trabajo no
> se pierda, **pero lo más probable es que no reciba más actualizaciones, arreglos ni soporte.**
>
> **Te animo a hacer fork, experimentar con total libertad, romperlo, arreglarlo y hacerlo tuyo.**
> Todo es GPL-3.0-or-later: llévate la parte que quieras a tu proyecto (manteniendo la licencia y
> los créditos). Puede que las issues y pull requests no se respondan nunca: el camino es un fork.

---

## Qué es

Darper ejecuta un título de Xbox Series (GDK, "Scarlett") en PC a partir de **archivos que aportas
tú**. No hay emulación de CPU: los ejecutables de Xbox Series son imágenes x86-64 PE32+ normales, así
que el código del propio juego se carga y se ejecuta de forma nativa. Darper pone todo lo que pondría
la consola:

- **La API del sistema** (`darper-hle`): hilos, memoria, archivos, DirectStorage, audio (XMA2/Opus),
  entrada (mandos, ratón y teclado, DualSense), almacenamiento y partidas.
- **Los gráficos** (`darper-gpu`): los comandos D3D12.X del juego traducidos a Direct3D 12 del PC,
  con DLSS, FSR y generación de frames enganchados al reescalador del propio juego.
- **Los shaders** (`darper-shader`): el código máquina GFX10 (RDNA 2) precompilado se decodifica,
  pasa a IR SSA, se estructura y se traduce a **DXIL** para el driver: un recompilador de shaders
  completo con su propio escritor y optimizador de bitcode.

**Este repositorio no contiene archivos, código ni recursos de ningún juego.**

## Cómo se hizo el merge

Darner y LarpCity vienen del mismo linaje (VIctory, luego el `larp` de CNF, luego LarpCity). La
línea actual de Darner (`base-next`) se reconstruyó sobre el commit `0fb659f67` de LarpCity, así
que los dos proyectos comparten un **ancestro común real**. Eso es lo que permitió un merge a tres
bandas de verdad en lugar de copiar archivos de uno a otro. El resultado queda en el historial:

```
*   897b0a5  Darper: merge LarpCity (larp main d0508671) into Darner (main 2d530f88)
|\
| * 63396f2  LarpCity main d0508671      (532 commits sobre la base)
* | bab4708  Darner main 2d530f88        (105 commits sobre la base)
|/
* 476373c  common base (larp 0fb659f6)
```

### Paso 1: elegir los tres árboles

Un merge a tres bandas necesita tres versiones, no dos:

| Papel | Origen | Commit |
|---|---|---|
| Base (ancestro común) | LarpCity | `0fb659f67` |
| "Ours" | Darner `main` | `2d530f88` |
| "Theirs" | LarpCity `main` | `d0508671` |

Con la base, git sabe *quién* cambió cada línea. Si solo la cambió Darner, se queda la de Darner; si
solo LarpCity, la de LarpCity; y solo las líneas que cambiaron **los dos** son conflicto. Sin la
base, cualquier diferencia sería un conflicto.

### Paso 2: renombrar los tres árboles a un solo nombre antes de juntar

Cada proyecto usa su nombre en todas partes: crates (`darner-gpu` frente a `larp-gpu`), rutas,
variables `DARNER_*` / `LARP_*`, textos de log. Tal cual, casi todos los archivos habrían chocado
solo por el nombre. Así que primero un script reescribió los tres árboles:

- `darner` → `darper`, `Darner` → `Darper`, `DARNER` → `DARPER` en Darner;
- `larp` → `darper`, `Larp` → `Darper`, `LARP` → `DARPER` en LarpCity **y también en la base**;
- tanto en las **rutas** como en el **contenido** de cada archivo UTF-8; los binarios se copiaron sin tocar.

Renombrar la base igual es el detalle clave: así, para git el cambio de nombre "no es un cambio" y
solo quedan las diferencias reales de código.

### Paso 3: reconstruir el historial y hacer el merge

```powershell
git init Darper; cd Darper
# 1. la base renombrada
git add -A; git commit -m "common base (larp 0fb659f6)"
# 2. Darner en una rama y LarpCity en otra, las dos saliendo de la base
git switch -c darner;          <copiar Darner renombrado>;   git add -A; git commit -m "Darner main 2d530f88"
git switch -c larpcity <base>; <copiar LarpCity renombrado>; git add -A; git commit -m "LarpCity main d0508671"
# 3. el merge, enseñando la base en cada conflicto
git switch darner
git -c merge.conflictStyle=diff3 merge larpcity
```

Con `diff3`, cada conflicto muestra tres versiones (ours `<<<<<<<`, base `|||||||`, theirs
`>>>>>>>`), así que cada decisión se toma sabiendo qué cambió realmente cada lado. Git juntó todo lo
demás solo; quedaron **45 archivos** con conflictos reales.

### Paso 4: resolver los 45 conflictos

La regla para cada bloque: **quedarse con el comportamiento de los dos siempre que puedan
convivir**, y elegir un lado solo cuando se excluyen (normalmente el cambio de más bajo nivel o
mejor medido). Se hizo de forma reproducible, sin editar marcadores a mano:

1. Un script sacaba cada bloque en conflicto de un archivo con su contexto.
2. Cada bloque recibía una decisión en una pequeña especificación: `ours`, `theirs`, `both`,
   `theirs+ours`, `base` o un texto escrito a mano.
3. Otro script aplicaba la especificación y comprobaba que había tantas decisiones como bloques,
   para que ningún conflicto se colara sin resolver.

Algunos ejemplos (los 45 están en **[MERGE.md](MERGE.md)**):

- **Traducción de shaders** (`darper-shader/src/emit/lower.rs`): el DXIL más rápido de LarpCity
  (atajos de FMax/FMin y de la multiplicación legacy, handles de heap acotados) con el early depth
  test y la eliminación de efectos de pantalla de Darner alrededor.
- **Reloj de frames** (`darper-gpu/src/frame.rs`): el reloj de LarpCity que respeta cualquier límite
  de FPS más la espera "dormir y luego girar" de Darner. `set_rate_cap` de Darner llama ahora a
  `set_cap` de LarpCity.
- **Present** (`darper-gpu/src/host.rs`): el ritmo alineado al refresco de Darner, presentado a través
  del bloqueo de la cola gráfica de LarpCity.
- **Overlay**: los huecos de subida reutilizables de LarpCity con el plan B de Darner ("volver a
  dibujar la última imagen") cuando no hay memoria de subida.
- **Controles** (`gameinput/mouse.rs`): la distribución de teclas de Darner, con los clics que ya no se
  pierden, las muescas de rueda separadas y la conducción con teclado de LarpCity. Las teclas
  `right_stick_*` de LarpCity pasan a ser alias de `look_*` de Darner, así que los `controls.ini` de
  ambos siguen valiendo.
- **Traducciones** (`locales/*.json`, 11 idiomas, 1.137 mensajes): no se juntaron como texto, sino
  leyendo el JSON y juntando **clave por clave** contra la base. Si solo un lado cambió una clave,
  gana ese lado; si los dos la cambiaron distinto, se queda el texto de Darner.

### Paso 5: que compile y pasen los tests

El commit del merge compilaba, pero algunos tests seguían comprobando nombres o ajustes de uno de
los padres. Un commit posterior (`88e36cc`) los puso de acuerdo: alias `look_*` = `right_stick_*`,
el cambio de lado del HUD y rutas renombradas. Tres tests de LarpCity comprueban sus propios ajustes
de teclas, que Darper sustituye a propósito por los de Darner; se marcaron `#[ignore]` con el motivo
en vez de borrarlos.

```powershell
cargo test --workspace     # 2.232 pasan, 0 fallan
```

### Paso 6: la compilación de Darper

- Un perfil de Cargo `darper` sobre `release`: `lto = "fat"` (optimización de todo el programa entre
  todos los crates) y `codegen-units = 1` (el optimizador ve cada crate como una sola unidad).
- Tres compilaciones del mismo código en cada release: `x86-64` genérico, `x86-64-v3` (AVX2/FMA/BMI2)
  y `x86-64-v4` (AVX-512). Así el compilador puede usar las instrucciones anchas en todo el código, no
  solo en las partes que ya las detectaban en tiempo de ejecución.
- Una comprobación al arrancar (`missing_cpu_level()` en `apps/darper/src/main.rs`): un exe compilado
  para un nivel de CPU pregunta primero al procesador (`is_x86_feature_detected!`) por cada juego de
  instrucciones de ese nivel y, si falta alguno, dice cuál y se para, en vez de cerrarse de golpe en
  la primera instrucción no soportada.

### Compruébalo tú mismo

```powershell
git log --graph --oneline            # la estructura de arriba
git diff 476373c bab4708 --stat      # lo que cambió Darner sobre la base
git diff 476373c 63396f2 --stat      # lo que cambió LarpCity sobre la base
git show 897b0a5 --cc                # cómo se resolvió cada conflicto, bloque a bloque
```

## Qué aporta cada uno

**LarpCity (bajo nivel, compilador de shaders, rendimiento):** optimizador de bitcode DXIL;
traducción GFX10 a DXIL ampliada (sin clamps cuando el rango está demostrado, `FMax/FMin` y
multiplicación rápidos que dejan al driver usar FFMA); arreglos de shaders por hash; un reloj de
frames que respeta cualquier límite de FPS; `Present` bajo el lock de la cola gráfica; buffers de
subida reutilizables; HDR10, FOV, viñeta, grano, destellos, arreglo del clima y ajustes recomendados
para tu PC; mejoras de ratón y teclado.

**Darner (renderizado, memoria, experiencia):** el menú F1 completo; nitidez **CAS**; efectos de
pantalla quitados al traducir el shader; modo sin RT; **Resizable BAR**; protecciones de memoria
para gráficas pequeñas; RAM trim; **precarga de shaders**; panel F3 por fases; 1440p nativo;
ritmo de frames; shaders de reemplazo **dentro del exe**; descarga verificada de DLSS y FSR.

## Compilar

Requisitos: Windows 10/11 x64, Rust (rustup instala la versión de `rust-toolchain.toml`),
Visual Studio Build Tools (C++) y Windows SDK (`dxc.exe`).

```powershell
git clone https://github.com/virutas7/Darper.git
cd Darper
cargo build --release -p darper                    # portable: target\release\darper.exe

# Build optimizada: LTO completo y una sola unidad de código, para la CPU donde se compila
$env:RUSTFLAGS = '-C target-cpu=native'            # quita esta línea para un exe portable
$env:DARPER_BUILD = 'v1.0.0'
cargo build --profile darper -p darper             # target\darper\darper.exe
```

### Binarios compilados

Cada [release](https://github.com/virutas7/Darper/releases) trae tres builds del mismo código (perfil
`darper`: LTO completo, una unidad de código). Elige la más nueva que soporte tu CPU; si arrancas una
en una CPU sin esas instrucciones, lo avisa y se cierra en vez de fallar sin más.

| Archivo | `target-cpu` | Funciona en |
|---|---|---|
| `Darper-<versión>-windows-x64.zip` | `x86-64` (genérica) | cualquier CPU de 64 bits |
| `Darper-<versión>-windows-x64-avx2.zip` | `x86-64-v3` (AVX2, FMA, BMI2) | Intel Haswell (4.ª gen) o posterior, AMD Zen 1 o posterior |
| `Darper-<versión>-windows-x64-avx512.zip` | `x86-64-v4` (AVX-512 F/BW/DQ/VL) | Intel Skylake-X, Ice/Tiger/Rocket Lake (p. ej. i5-11400F), Sapphire Rapids; AMD Zen 4 y Zen 5 |

## Usar

1. Pon `darper.exe` **junto a `game_scarlett_master.exe`** en tu propia copia del juego.
2. Recomendado: una carpeta `D3D12\` al lado con `D3D12Core.dll` y `d3d12SDKLayers.dll` del paquete
   NuGet [`Microsoft.Direct3D.D3D12` 1.620.2](https://www.nuget.org/packages/Microsoft.Direct3D.D3D12/1.620.2).
3. Solo NVIDIA, una vez, en PowerShell **como administrador** en esa carpeta:
   `.\darper.exe nv-profile --mb 2048` (`--mb 1024` con 8-10 GB de VRAM).
4. Doble clic en `darper.exe`, o:
   `.\darper.exe run .\game_scarlett_master.exe --execute --console series-s`
   (`series-s` hasta 12 GB de VRAM, `series-x` con 16 GB o más; `darper recommend` te lo dice).
5. El primer arranque ofrece descargar DLSS y FSR. Espera a que el contador de shaders llegue al 100 %.

Teclas: `F1`/`F10` menú, `F3` estadísticas, `F7` primera persona.
Partidas: `%LOCALAPPDATA%\darper\data`. Logs para reportar un fallo: `darper zip-logs`.

## Tests

```powershell
cargo test --workspace     # ~2.230 tests; no hacen falta archivos del juego
```

## Hacer fork y experimentar

Es lo más útil que puedes hacer con Darper. Buenos puntos de partida: el compilador de shaders
(`crates/darper-shader/src/emit/lower.rs`, `emit/bitcode/opt.rs`; `darper translate --jobs 8` sirve
de benchmark), el ritmo de frames (`crates/darper-gpu/src/host.rs`, `frame.rs`; perfil `tracy`),
la memoria (`cardmem.rs`, `rebar_pool.rs`, `ramtrim.rs`) y el menú y la entrada
(`crates/darper-hle/src/settings/`). Lo que quedó pendiente de Darner está en
[docs/history/](docs/history/). Más en [CONTRIBUTING.md](CONTRIBUTING.md).

## Legal

Darper no contiene código, datos ni recursos de ningún juego y no está afiliado ni respaldado por
ningún desarrollador o editor ni por Microsoft. Úsalo solo con una copia del juego que te pertenezca
y según la ley de tu país. No se da soporte a copias piratas.

## Licencia y créditos

**GPL-3.0-or-later** ([LICENSE](LICENSE)). Todo el mérito técnico es de los colaboradores de Darner,
LarpCity, VIctory y del resto de proyectos listados en **[NOTICE.md](NOTICE.md)**; Darper solo juntó
su trabajo.
