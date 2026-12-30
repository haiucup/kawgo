# Kawgo

![Kawgo: Knowledge for Agents, Woven as a Graph and Organized](branding/08-social/kawgo-readme-banner.png)

Aplikasi desktop untuk menyimpan context banyak project di satu tempat dan mengarahkan AI agent ke context yang sesuai. Kawgo adalah singkatan dari **K**nowledge for **A**gents, **W**oven as a **G**raph and **O**rganized. Rancangan lengkapnya ada di [PRD](<PRD Aplikasi Context Manager untuk AI Agent.md>).

## Status

Tahap Fondasi: penyimpanan (F1) dan tambah project (F2) sudah ada. F3 sampai F9 belum dikerjakan.

## Menjalankan

Kebutuhan: Node.js, pnpm, Rust, git, Graphify 0.9.66, dan [dependensi sistem Tauri 2](https://v2.tauri.app/start/prerequisites/).

```sh
pnpm install
pnpm tauri dev      # jalankan aplikasi
pnpm build          # cek tipe dan build frontend
pnpm tauri build    # build aplikasi untuk rilis

cd src-tauri
cargo test
```

## Struktur

| Lokasi | Isi |
| --- | --- |
| `src/` | Antarmuka React. Semua panggilan ke Rust lewat `src/lib/api.ts`. |
| `src-tauri/src/store.rs` | Penyimpanan, `context.json`, dan daftar project |
| `src-tauri/src/git.rs` | Pemanggilan program `git` dan identitas remote |
| `src-tauri/src/deps.rs` | Pengecekan `git` dan Graphify |
| `branding/` | Logo, ikon, dan warna Kawgo. Ikon aplikasi di `src-tauri/icons/` dibuat dari `01-icon/kawgo-icon-1024.png`. |

## Data

Di Linux, data ada di `~/.local/share/dev.kawgo.desktop/`:

- `contexts/`: satu repo git per project. Lokasinya bisa diganti dari Aplikasi.
- `local.json`: lokasi penyimpanan dan folder repo kode di perangkat ini. Tidak ikut disinkronkan.

Folder itu mengikuti `identifier` di `src-tauri/tauri.conf.json`. Kalau `identifier` diganti, Aplikasi memakai folder data baru dan tidak membaca yang lama.
# kawgo
