# PRD: Kawgo, Context Manager untuk AI Agent

29 Des 2026 · @Yusup Maulana

## Ringkasan

Aplikasi desktop ini membuat, membaca, dan menyimpan context dari banyak project di satu tempat, lalu memasangkan tiap project dengan folder context miliknya sendiri. Nama produknya Kawgo, singkatan dari Knowledge for Agents, Woven as a Graph and Organized. Dokumen ini menyebutnya “Aplikasi”.

**Masalah.** Context project tercecer di banyak folder dan percakapan. Setiap kali memakai AI agent, developer harus menjelaskan ulang arsitektur, keputusan, dan istilah project.

**Solusi.** Satu penyimpanan di sistem berisi folder context semua project, dan tiap folder context adalah repo git sendiri. Repo kode tetap berada di luar penyimpanan. Aplikasi mengenali project dari git remote, lalu membuka context miliknya.

**Janji utama.** Setiap project selalu membaca dan memelihara context miliknya sendiri, yang tersimpan rapi di Aplikasi.

## Tujuan dan ukuran keberhasilan

MVP berhasil kalau satu developer bisa memakainya setiap hari untuk minimal tiga project. Angka target di bawah adalah usulan awal.

| Tujuan | Ukuran | Target |
| --- | --- | --- |
| Mudah dimulai | Waktu dari buka aplikasi sampai project pertama punya context, di luar waktu proses Graphify | ≤ 5 menit |
| Context cepat ditemukan | Waktu dari memilih project sampai context terbaca | ≤ 2 detik |
| Agent memakai context yang benar | Agent membaca dan memperbarui context project-nya sendiri tanpa diingatkan | 10 dari 10 percobaan |
| Data aman | Catatan manual yang hilang setelah context dibuat ulang | 0 |

### Di luar cakupan MVP

- Agent atau chat AI buatan sendiri. Aplikasi memakai agent yang sudah ada, seperti Claude Code.
- Terminal di dalam aplikasi.
- Editor kode.
- Akun pengguna, server, dan kolaborasi tim.
- Tampilan graph interaktif. Untuk sementara, graph dibuka di Obsidian.

## Pengguna dan alur utama

Pengguna utamanya developer yang mengerjakan beberapa project sekaligus, memakai AI agent, dan kadang berpindah perangkat atau OS.

1. **Mulai.** Aplikasi menyiapkan penyimpanan di folder sistem.
2. **Tambah project.** Pengguna memilih folder repo kode. Aplikasi membuat folder context baru, atau meng-clone repo context yang sudah ada.
3. **Buat context.** Aplikasi menjalankan Graphify dan script kurasi, lalu menyimpan hasilnya di folder context.
4. **Tulis notes.** Agent menulis notes untuk node yang belum punya penjelasan. Pengguna bisa melengkapinya sendiri.
5. **Baca.** Pengguna membaca context di Aplikasi atau membukanya sebagai vault Obsidian.
6. **Hubungkan ke agent.** Aplikasi memasangkan repo kode dengan folder context-nya. Sejak itu, agent membaca context sebelum bekerja dan memperbaruinya setelah mengubah kode.
7. **Sinkronkan.** Pengguna mengirim context tiap project ke remote-nya masing-masing.

## Penyimpanan

Semua context berada di satu folder sistem, dengan satu repo git per project. Repo kode berada di luar folder itu dan tidak berisi hasil Graphify.

```markdown
DI LUAR PENYIMPANAN        PENYIMPANAN SISTEM            OPSIONAL
┌────────────────┐         ┌────────────────────┐        ┌───────────────┐
│   project-a    │ membaca │ contexts/project-a │  sync  │ remote private│
│  repo kode A   │◄───────►│ repo git context A │◄──────►│       A       │
│ + agent di A   │ merawat │notes, graph, vault │        │               │
└────────────────┘         └────────────────────┘        └───────────────┘

               project A dan project B tidak saling mengakses

┌────────────────┐         ┌────────────────────┐        ┌───────────────┐
│   project-b    │ membaca │ contexts/project-b │  sync  │ remote private│
│  repo kode B   │◄───────►│ repo git context B │◄──────►│       B       │
│ + agent di B   │ merawat │notes, graph, vault │        │               │
└────────────────┘         └────────────────────┘        └───────────────┘
```

Isi folder penyimpanan secara rinci:

```text
Penyimpanan sistem
contexts/
├── project-a/                 repo git context A
│   ├── context.json           identitas project
│   ├── GRAPHIFY_RULES.md      aturan untuk semua agent
│   ├── docs/graphify/         vault Obsidian, hasil render
│   └── graphify-out/
│       ├── node_notes.json    sumber semua notes
│       ├── curation_map.json
│       ├── community_names.json
│       ├── note_state.json    hash kode saat notes ditulis
│       ├── notes.lang
│       ├── graph.json         graph hasil kurasi
│       └── *.py               script kurasi dan render
└── project-b/                 repo git context B
    └── ...

Di luar penyimpanan
~/kerja/project-a/             repo kode A
~/freelance/project-b/         repo kode B
```

Satu repo per project membuat riwayat, hak akses, dan remote tiap context terpisah. Context project kantor bisa tetap lokal atau memakai remote kantor, tanpa memengaruhi project lain.

### Aturan satu project, satu context

Agent yang bekerja di project A selalu memakai `contexts/project-a/`, dan tidak pernah memakai context project lain.

1. **Sebelum bekerja:** agent mencari node terkait lewat `graphify query` dan membaca notes-nya.
2. **Saat bekerja:** kode tetap menjadi sumber kebenaran. Kalau notes berbeda dengan kode, agent mengikuti kode.
3. **Setelah mengubah kode:** agent memperbarui graph, menulis notes untuk node baru, dan memperbarui notes node yang ia ubah.
4. **Kalau agent melewatkan langkah 3:** Aplikasi menandai context sebagai lama dan memasukkan node yang berubah ke antrean.

Perawatan setelah tugas berjalan otomatis karena hanya menyangkut node yang disentuh. Penulisan notes dalam jumlah besar, seperti saat setup awal, tetap menunggu persetujuan pengguna.

Loader hanya memberi agent akses tambahan ke satu folder context. Ini pembatasan lewat konfigurasi, bukan sandbox.

### Alur pembuatan context

Alurnya mengikuti panduan `GRAPHIFY.md` yang sudah dipakai. Bedanya, variabel `GRAPHIFY_OUT` mengarahkan hasilnya ke folder context.

1. `graphify update .` dijalankan di repo kode, dengan `GRAPHIFY_OUT` berisi path `graphify-out/` milik context.
2. Graph mentah disalin menjadi `graph.pre-curation.json`.
3. `curate.py` melipat method ke class dan menggabungkan duplikat.
4. `install_curated.py` membuat community dan laporan.
5. `graphify_tools.py missing` mencari node yang belum punya notes, lalu agent menulisnya ke `node_notes.json`.
6. `graphify_tools.py where-lines` memperbarui nomor baris di notes.
7. `graphify export obsidian` dan `enrich_vault.py` merender vault.

```text
┌────────────────┐    ┌────────────────┐    ┌────────────────┐
│  Kode berubah  │───►│   Buat graph   │───►│  Kurasi graph  │
│  di repo kode  │    │graphify update │    │curate + install│
└────────────────┘    └────────────────┘    └────────────────┘
        ▲                                            │
        │                                            ▼
        │                                   ┌────────────────┐
        │                                   │ Ada node baru  │─ tidak ─┐
        │                                   │ atau berubah?  │         │
        │                                   └────────────────┘         │
        │ tugas berikutnya                           │ ya              │
        │                                            ▼                 │
        │                                   ┌────────────────┐         │
        │                                   │ Agent menulis  │         │
        │                                   │node_notes.json │         │
        │                                   └────────────────┘         │
        │                                            ▼                 │
┌────────────────┐    ┌────────────────┐    ┌────────────────┐         │
│ Agent membaca  │◄───│ Commit context │◄───│  Render vault  │◄────────┘
│    context     │    │ sync opsional  │    │export + enrich │
└────────────────┘    └────────────────┘    └────────────────┘
```

Pada pembaruan rutin, token AI terutama terpakai saat agent menulis notes. Pembuatan graph, kurasi, dan render dijalankan script di komputer pengguna. Peta duplikat dan nama community juga ditinjau agent saat setup awal atau ketika berubah.

Alur ini sudah diuji di satu project contoh kecil di Linux dengan Graphify 0.9.66. Repo kode tetap bersih, dan notes tetap ada setelah context dibuat ulang. Penulisan notes oleh agent dan deteksi notes usang belum termasuk dalam uji itu.

### Penghematan token notes

Panduan `GRAPHIFY.md` memperkirakan sekitar 7 ribu token per node, dan sebagian besar biasanya terpakai untuk membaca kode. Aplikasi menekannya dengan tiga cara:

1. **Node penting dulu.** Node tanpa notes diurutkan dari yang paling banyak relasinya. Pengguna memilih berapa node yang ditulis, dan sisanya ditulis saat node itu disentuh.
2. **Model sesuai kesulitan.** Batch dipisah menjadi ringan (DTO, config, migration) dan utama (service, controller, konsep). Pengguna bisa memakai model yang lebih murah untuk batch ringan.
3. **Simpan per bagian.** Agent menulis setiap sekitar 8 node ke file baru, misalnya `notes_01_1.json` dan `notes_01_2.json`, tanpa membaca ulang notes yang baru ditulis di batch yang sama. Setelah itu `graphify_tools.py merge-notes` menggabungkan semuanya.

Perkiraan biaya dihitung per node dari ukuran file sumbernya, bukan angka tetap. Rumus awalnya: jumlah karakter dibagi 4, ditambah sekitar 2.000 token untuk instruksi dan hasil. Rumus ini perlu dikalibrasi dengan pemakaian nyata.

### Pembaruan notes lama

Notes yang tidak lagi sesuai dengan kode harus terdeteksi tanpa memakai token. Saat notes disimpan, Aplikasi mencatat hash file sumber node itu di `note_state.json`, lalu membandingkannya setiap context diperbarui.

| Kondisi node | Tindakan |
| --- | --- |
| Belum punya notes | Masuk antrean node baru |
| Hash berbeda | Ditandai “notes perlu diperbarui” dan masuk antrean pembaruan |
| Hash sama | Dibiarkan, tidak dibaca agent |
| Sengaja tanpa notes (`baseline`) | Masuk antrean hanya kalau hash berbeda |
| Sudah tidak ada di graph | Notes disimpan dan ditampilkan untuk dipindahkan atau dihapus pengguna |

- Untuk pembaruan, agent membaca notes lama node itu dan kode terbarunya.
- Penggabungan hanya menimpa notes yang ada di antrean. Kalau pengguna mengedit notes itu selama proses berjalan, Aplikasi menampilkan perbedaannya dan meminta pilihan.
- Pengguna bisa memilih “notes masih sesuai” untuk memperbarui hash tanpa menulis ulang, misalnya setelah perubahan format kode.
- Vault menampilkan tanda pada notes yang perlu diperbarui, supaya agent memeriksa kode sebelum memercayainya.

Hash dihitung per file pada versi awal. Satu perubahan di file yang berisi beberapa node akan menandai semua node di file itu.

### Penyesuaian dari setup lama

| Bagian | Perubahan |
| --- | --- |
| `install_curated.py` | Pemindaian file untuk laporan harus diarahkan ke repo kode. Sekarang script memindai folder induknya, sehingga jumlah kata di laporan menjadi 0. |
| Perintah `query`, `explain`, `path` | Ditambah `--graph` dengan path `graph.json` milik context. |
| Loader agent | Menunjuk ke `GRAPHIFY_RULES.md` di folder context, bukan `docs/` di repo kode. |
| `.graphify.local` | Diganti pengaturan per project di Aplikasi. |
| `.graphifyignore` | Tetap di repo kode kalau `.gitignore` belum cukup. |

### Data project

`context.json` disimpan di setiap repo context:

```json
{
  "version": 1,
  "id": "project-a",
  "name": "Project A",
  "codeRemote": "github.com/user/project-a",
  "graphifyVersion": "0.9.66"
}
```

Daftar project dan lokasi repo kode berbeda di tiap perangkat, jadi disimpan di data lokal Aplikasi. Commit saat context dibuat diambil dari `built_at_commit` di graph mentah.

## Fitur MVP

MVP terdiri dari sembilan fitur, diurutkan sesuai urutan pengerjaan.

| Kode | Fitur | Selesai kalau |
| --- | --- | --- |
| F1 | Siapkan penyimpanan | Folder `contexts/` terbentuk di lokasi data sistem. Lokasinya bisa diganti. |
| F2 | Tambah project | Repo context baru terbentuk, atau repo context yang ada berhasil di-clone dan dipasangkan ke repo kode. Repo kode yang sama tidak terdaftar dua kali. |
| F3 | Buat dan perbarui context | Seluruh alur berjalan dengan status per langkah dan bisa dibatalkan. Repo kode tidak berubah, dan context lama tetap utuh kalau proses gagal. |
| F4 | Baca context | Vault tampil rapi, tautan `[[...]]` bisa diklik, dan node bisa dicari berdasarkan nama. Tersedia tombol buka di Obsidian. |
| F5 | Edit notes | Perubahan disimpan ke `node_notes.json`, lalu vault dirender ulang. Aplikasi menolak menimpa kalau file berubah setelah dibaca. |
| F6 | Tulis dan perbarui notes dengan agent | Node tanpa notes dan node yang kodenya berubah tampil berurutan dari yang terpenting, terbagi menjadi batch ringan dan utama, lengkap dengan perkiraan token dan prompt siap pakai. Batch yang terputus bisa dilanjutkan tanpa mengulang node yang selesai. Hasilnya bisa digabung ke `node_notes.json`. |
| F7 | Hubungkan ke Claude Code | Aplikasi menulis loader lokal di repo kode setelah pengguna menyetujui pratinjaunya. Instruksi yang sudah ada tidak hilang. Agent terbukti membaca dan memperbarui context project itu saja. |
| F8 | Sinkronisasi git per project | Pengguna bisa melihat perubahan, commit, pull, dan push untuk tiap repo context. Kalau ada konflik, proses berhenti tanpa menimpa data. |
| F9 | Tanda context lama | Project diberi tanda kalau commit repo kode berbeda dari `built_at_commit`. |

### Setelah MVP

- MCP server, supaya berbagai agent bisa mencari context sendiri.
- Pencarian isi dengan SQLite FTS5.
- Tampilan graph interaktif dengan Sigma.js.
- Dukungan agent lain, misalnya lewat `AGENTS.md`.
- Pembaruan Aplikasi otomatis.

## Tech stack dan arsitektur

Aplikasi memakai Tauri 2: React menangani tampilan, Rust menangani semua akses ke komputer pengguna.

| Bagian | Pilihan | Alasan |
| --- | --- | --- |
| Aplikasi desktop | Tauri 2 | Ringan, jalan di Linux, macOS, dan Windows |
| Frontend | React + TypeScript + Vite | Next.js tidak perlu, karena tidak ada server atau SSR |
| UI | Tailwind CSS + shadcn/ui | Cepat jadi dan rapi |
| State | Zustand | Sederhana, cukup untuk Aplikasi ini |
| Backend | Rust | Urusan file, proses, dan deteksi project |
| Git | Program `git` di sistem | Memakai SSH key dan login yang sudah ada |
| Pembuat context | Graphify 0.9.66 + script Python | Memakai ulang alur kurasi yang sudah ada |
| Penyimpanan | Markdown + JSON | Terbaca manusia, agent, git, dan Obsidian |

```text
┌────────────────────────────────────────────────────────────────────┐
│                Antarmuka: React + TypeScript + Vite                │
│                  Tailwind CSS, shadcn/ui, Zustand                  │
└────────────────────────────────────────────────────────────────────┘
                                  ▲
                                  │ invoke() dan event Tauri
                                  ▼
┌────────────────────────────────────────────────────────────────────┐
│                   Inti aplikasi: Rust di Tauri 2                   │
│              deteksi project, file, proses, hash kode              │
└────────────────────────────────────────────────────────────────────┘
          │                       ▲                       │
          │ baca, tulis config    │ baca dan tulis        │ jalankan
          ▼                       ▼                       ▼
┌──────────────────┐   ┌──────────────────────┐   ┌──────────────────┐
│    Repo kode     │   │ Penyimpanan context  │   │  git, Graphify,  │
│di folder mana pun│   │satu repo per project │   │  script Python   │
└──────────────────┘   └──────────────────────┘   └──────────────────┘
                                  ▲
                                  │ membaca dan merawat context project-nya
                       ┌──────────────────────┐
                       │AI agent: Claude Code │
                       └──────────────────────┘
```

Agent membaca dan memperbarui folder context project-nya secara langsung, jadi context tetap bisa dipakai walaupun Aplikasi sedang ditutup.

### Perintah utama Rust

| Perintah | Fungsi |
| --- | --- |
| `init_store` | Menyiapkan folder penyimpanan |
| `add_project` | Membuat atau meng-clone repo context, lalu memasangkannya ke repo kode |
| `build_context` | Menjalankan alur Graphify dan mengirim progres |
| `cancel_build` | Menghentikan proses yang berjalan |
| `list_docs`, `read_doc` | Menampilkan isi vault |
| `save_note` | Menulis ke `node_notes.json` dan merender vault |
| `list_pending_notes`, `prepare_note_batches`, `merge_notes` | Mengelola notes yang ditulis agent |
| `preview_agent_config`, `write_agent_config` | Menampilkan lalu menulis loader agent |
| `sync_status`, `sync_commit`, `sync_pull`, `sync_push` | Menjalankan sinkronisasi git per project |

## Keamanan dan kebutuhan non-fungsional

Context memuat struktur dan penjelasan kode, jadi diperlakukan sama rahasianya dengan kode sumber.

### Keamanan

- **Lokal sebagai bawaan.** Repo context baru dibuat tanpa remote. Pengguna menambahkan remote sendiri kalau ingin sync, dan Aplikasi mengingatkan supaya memakai repo private. Context project kantor atau klien sebaiknya tetap lokal kecuali diizinkan.
- **Tidak ada pengiriman diam-diam.** Push hanya berjalan setelah pengguna menekan tombol dan melihat daftar file.
- **Pemeriksaan rahasia.** Sebelum commit, Aplikasi memperingatkan kalau menemukan pola API key, token, atau private key.
- **Kredensial.** Aplikasi memakai login git milik sistem dan tidak menyimpan password. Token yang menempel di URL remote dihapus sebelum disimpan.
- **Perintah luar.** Rust menjalankan `git` dan `graphify` dengan argumen terpisah, tanpa menyusun perintah shell dari input pengguna.
- **Akses file.** Antarmuka hanya bisa membaca dan menulis di penyimpanan dan folder project yang terdaftar. HTML di dalam Markdown dibersihkan sebelum ditampilkan.

### Kebutuhan non-fungsional

| Aspek | Kebutuhan |
| --- | --- |
| Platform | Linux, macOS, dan Windows. Pengembangan dan pengujian pertama di Linux. |
| Offline | Semua fitur jalan tanpa internet, kecuali sync dan pemrosesan dokumen lewat model AI. |
| Kinerja | Antarmuka tetap responsif selama Graphify berjalan. |
| Keandalan | File ditulis ke lokasi sementara dulu, lalu dipindahkan setelah berhasil. |
| Ketergantungan | Saat dibuka, Aplikasi mengecek `git` dan Graphify, lalu menampilkan panduan pemasangan kalau belum ada. |

## Tahapan

Tiap tahap menghasilkan sesuatu yang sudah bisa dipakai.

1. **Uji manual.** Jalankan alur di satu project asli dengan context di luar repo kode, termasuk penulisan notes dan pembacaan oleh Claude Code. Lanjut kalau agent terbukti terbantu.
2. **Fondasi (F1, F2).** Penyimpanan dan daftar project.
3. **Context (F3, F4, F5).** Membuat, membaca, dan melengkapi context.
4. **Agent (F6, F7).** Penulisan notes dan koneksi ke Claude Code.
5. **Sync (F8, F9).** Sinkronisasi git dan tanda context lama.
6. **Rilis.** Build dan uji di Linux, macOS, dan Windows.

## Risiko

| Risiko | Dampak | Penanganan |
| --- | --- | --- |
| Perintah atau format Graphify berubah | F3 gagal | Kunci di versi 0.9.66 dan uji ulang alur sebelum menaikkan versi |
| Graphify membutuhkan Python 3.10+ | Pengguna baru kesulitan memulai | Pengecekan otomatis dan panduan pemasangan |
| Penulisan notes memakai banyak token, perkiraan rata-rata 7 ribu per node | 100 node sekitar 700 ribu token | Tampilkan perkiraan sebelum mulai, dahulukan node penting, pisahkan batch ringan, dan simpan hasil per bagian |
| Context rahasia ikut ter-push | Kebocoran kode kantor atau klien | Project lokal saja, pratinjau, dan pemeriksaan rahasia |
| Rust masih baru bagi pengembang | Pengerjaan lebih lambat | Batasi Rust pada urusan file dan proses |
| Notes tidak lagi sesuai dengan kode | Agent memercayai informasi yang salah | Bandingkan hash kode, beri tanda di vault, dan masukkan ke antrean pembaruan |

## Keputusan terbuka

- [ ] Apakah `graph.json` hasil kurasi ikut di-commit? Usulan: ya, supaya perangkat lain bisa langsung memakai `graphify query` tanpa membuat ulang graph.
- [x] Apa nama produknya? Kawgo.
- [ ] Apakah `identifier` Tauri `dev.kawgo.desktop` sudah final? `identifier` harus final sebelum rilis pertama.
- [ ] Apakah produk ini untuk pribadi, open source, atau komersial?
- [ ] Bagaimana Graphify dijalankan untuk dokumen dan gambar yang membutuhkan model AI?

## Sumber

- [Graphify di GitHub](https://github.com/graphify-labs/graphify): pemasangan, versi Python, dan file keluaran
- [Pengaturan Claude Code](https://code.claude.com/docs/en/settings): file konfigurasi project

Dasar alur kurasi, notes, dan aturan agent: panduan `GRAPHIFY.md` milik pengguna.
