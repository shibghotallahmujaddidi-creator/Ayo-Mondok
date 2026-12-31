# Ayo Mondok!

Game simulator 3D sudut pandang orang pertama: sehari menjadi santri baru di Pondok Pesantren Attaqwa Putra, Bekasi. Dibuat sebagai room tour virtual untuk calon santri kelas 6 SD/MI. Berjalan di browser HP dan laptop.

![Gerbang pesantren](media/layar-1.jpg)

| Asrama | Masjid | Panggung |
|---|---|---|
| ![Asrama](media/layar-2.jpg) | ![Masjid](media/layar-3.jpg) | ![Panggung muhadharah](media/layar-4.jpg) |

Video pratinjau: [media/preview.mp4](media/preview.mp4)

> Versi awal. Bentuk gedung, tokoh, dan harga jajan masih contoh, belum menggambarkan pondok yang sebenarnya.

## Misi
1. Masuk gerbang dan menjawab salam
2. Kenalan di asrama
3. Belajar di kelas
4. Jajan di kantin dan menghitung kembalian
5. Berwudu dan sholat Dzuhur berjamaah
6. Futsal, voli, dan badminton
7. Muhadharah malam

Ada juga mode jelajah bebas dan lima papan kisah K.H. Noer Alie.

## Cara main
Unduh `docs/index.html`, lalu buka di Chrome.

| Laptop | HP |
|---|---|
| W A S D berjalan, mouse melihat, E atau klik beraksi | Geser sisi kiri untuk berjalan, sisi kanan untuk melihat, tombol kuning beraksi |

## Teknologi
- **Rust** tanpa pustaka luar, dikompilasi ke **WebAssembly**: denah 3D, animasi tokoh, fisika bola, dan alur misi
- **WebGL2** dan GLSL: bayangan, siang dan malam, air, awan, serta tekstur prosedural
- **Web Audio**: semua efek suara dibuat langsung oleh kode; musik latar karya asli dari `alat/musik.py`; suara Kak Farhan dibuat dengan ElevenLabs (suara AI)

## Merakit
Perlu Rust dan Python 3.

    rustup target add wasm32-unknown-unknown
    ./build.sh

Hasilnya `dist/index.html`, yang juga disalin ke `docs/index.html`.

| Berkas | Isi |
|---|---|
| `src/story.rs` | Percakapan, kuis, harga jajan, teks papan sejarah |
| `src/world.rs` | Denah, ukuran gedung, warna, papan nama |
| `src/people.rs` | Pakaian dan gerakan tokoh |
| `src/game.rs` | Misi, sholat berjamaah, dan permainan olahraga |
| `src/mesh.rs`, `src/math.rs` | Pembuat bentuk 3D dan matematika |
| `web/index.html` | Tampilan, suara, dan shader |
| `web/suara/` | Rekaman suara tokoh. `daftar.json` memasangkan tiap berkas dengan teks di `src/story.rs`; teksnya harus sama persis |
| `web/musik/`, `alat/musik.py` | Musik latar dan skrip pembuatnya |

## Kontributor
- [Shibghotallah Mujaddidi](https://github.com/shibghotallahmujaddidi-creator): penggagas, pemilik proyek, dan pengarah isi game
- Claude (Anthropic): penulisan kode, model 3D, dan video pratinjau

Suara tokoh dibuat dengan ElevenLabs.
