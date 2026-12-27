# Pawfield

Ladang rumput 2D full layar berisi lima hewan kecil yang berkeliaran
bebas: jalan santai, duduk, tidur, ngelakuin trick sendiri-sendiri,
sesekali ada event sosial acak (piknik, parade, kejar-kejaran,
tidur bareng, lomba lari), dan waktu/cuaca/musim berganti sendiri
secara acak dan dipercepat. Ketuk hewannya buat minta trick langsung.
Tanpa toast, tanpa dekorasi permanen.

App Android native (Kotlin + Canvas, tanpa game engine, tanpa
WebView), arm64, full layar.

## Hewan & mesin render

Hewan-hewan di Pawfield dirender oleh mesin asli
[Pitterpat](https://github.com/RephlexZero/pitterpat) oleh
**RephlexZero** (`crates/core`: model SDF, rig, software
rasterizer, dan trick asli tiap spesies), dicompile native arm64
lewat wrapper tipis di `native/`. Satu tambahan dr kami: coat
"silver" buat serigala (tone silver fox di pola wolf). Dudul si
serigala silver ga pake aksesori. Outline-nya mode Ink bawaan
mesinnya.

- Dudul — Wolf, coat silver
- Steve — Fox, coat ember
- Alex — Bunny, coat oat
- Villager — Capybara, coat river
- Kucing — Cat, coat ginger

## Lisensi

Pawfield adalah turunan Pitterpat dan dirilis di bawah
**GNU General Public License v3** (lihat `LICENSE`), sama seperti
Pitterpat. Atribusi yang sama tampil di dalam app, dan teks
lisensi penuhnya ada di `app/src/main/assets/pitterpat-LICENSE.txt`.

## Build

APK release (R8 minified) dibangun lewat GitHub Actions:
workflow **Build APK** (manual dispatch). Lokal:

```sh
./native/build-native.sh   # mesin Rust -> libpawfield.so (perlu NDK + Rust)
./gradlew :app:assembleRelease
```

Signing build uji memakai debug key; tidak ada keystore pribadi
di repo ini.
