# Panduan portofolio Shahzada Hartanto

[Beranda](https://shahzada-hartanto.vercel.app/) · [Studio](https://shahzada-hartanto.vercel.app/admin/) · [Alur editor](#alur-editor) · [Pengujian](#pengujian) · [Rilis](#rilis-dan-pemulihan)

## Arsitektur dan tanggung jawab

| Bagian | Implementasi | Lokasi |
| --- | --- | --- |
| HTTP | Rust edisi 2024, Axum 0.8, Tokio, Tower, vercel_runtime | [api/app.rs](../api/app.rs), [Cargo.toml](../Cargo.toml), Cargo.lock |
| Akses data | reqwest dengan rustls, serde, Supabase PostgREST, Auth dan Storage | [db.rs](../src/db.rs), [models.rs](../src/models.rs) |
| API dan sesi | Handler Axum, validasi input, pemeriksaan asal, kuki admin | [api.rs](../src/api.rs), [session.rs](../src/session.rs) |
| HTML publik | Render di server, metadata, sitemap, halaman detail dan 404 | [render.rs](../src/render.rs) |
| Tampilan publik | CSS, JavaScript biasa, efek partikel, navigasi, galeri, formulir kontak | [static](../static) |
| CMS | Halaman statis, API satu origin, dialog terjemahan | [static/admin](../static/admin) |
| Hosting | Vercel Functions untuk Rust, aset statis, rewrite dan header | [vercel.json](../vercel.json) |

Browser meminta halaman ke Vercel. Axum mengambil pengaturan dan proyek secara paralel, memilih bahasa dari URL lalu menghasilkan HTML. Halaman publik dapat dibaca tanpa JavaScript. Interaksi seperti galeri, pengiriman formulir, dan Studio membutuhkan JavaScript. Tidak ada tahap build frontend. Node hanya dibutuhkan untuk uji browser.

Studio memuat halaman login dari berkas statis, lalu meminta data melalui API. Rust memverifikasi identitas ke Supabase sebelum membaca atau mengubah data admin. Penyimpanan konten berlangsung langsung di Supabase. Perubahan kode dan aset bawaan melewati GitHub dan Vercel.

## Menjalankan situs lokal

1. Pasang Git dan [Rust stable](https://rustup.rs/) dengan dukungan edisi 2024. Di Windows gunakan toolchain MSVC dengan C++ Build Tools. Jalankan semua perintah dari akar repositori.
2. Untuk pengembangan dengan data nyata, gunakan salinan Supabase khusus pengembangan yang sudah memiliki skema di bawah. Jika hanya ingin menguji Studio, langsung ke [pengujian](#pengujian).
3. Salin [.env.example](../.env.example) ke `.env.local` jika belum ada. Atur variabel berikut. Proses lokal mengutamakan variabel shell, lalu `.env.local`, lalu `.env`. Mulai ulang setelah mengubah nilai.

| Variabel | Fungsi |
| --- | --- |
| `SITE_URL` | Gunakan `http://127.0.0.1:8090` lokal dan `https://shahzada-hartanto.vercel.app` di produksi. Hanya origin, tanpa path. Ini menentukan canonical dan asal permintaan tulis Studio. |
| `SUPABASE_URL` | URL proyek yang memiliki tabel, Auth dan bucket media. |
| `SUPABASE_PUBLISHABLE_KEY` | Kunci publishable untuk proyek yang sama. Jangan gunakan service role. |
| `ADMIN_EMAIL` | Alamat akun editor yang sudah dibuat di Supabase Auth dan sesuai dengan kebijakan akses database. Tanpanya Studio mengembalikan 503. |
| `VERCEL_ENV` | Ditetapkan oleh Vercel. Analitik publik aktif hanya pada nilai `production`. Biarkan kosong saat bekerja lokal. |

```powershell
cargo test --locked
cargo run --locked --bin app -- --local
```

Buka [EN](http://127.0.0.1:8090/), [ID](http://127.0.0.1:8090/id/) dan [Studio](http://127.0.0.1:8090/admin/). Jangan mencampur localhost dan 127.0.0.1. Tanpa koneksi data, beranda dapat menampilkan profil cadangan dan daftar kosong. Periksa daftar proyek untuk memastikan database benar-benar tersambung.

## Data dan pemulihan lingkungan

Repositori menyertakan [migrasi urutan](../supabase/migrations/20261228182155_maintain_project_order.sql) untuk database yang sudah ada. Migrasi tersebut tidak membuat skema awal. Untuk lingkungan baru, pulihkan skema, fungsi, kebijakan RLS dan data contoh yang sudah disamarkan dari cadangan pemilik. Buat akun uji dan salin hanya media yang boleh dibagikan. Jangan menyalin pesan masuk atau sesi pengguna ke fixture.

| Sumber | Isi dan aturan |
| --- | --- |
| `site_settings` | Satu baris dengan `id = 'main'`. Nama, lokasi, kontak, tautan, URL potret dan CV, daftar skill, teks profil dan CTA dengan akhiran `_en` dan `_id`. |
| `projects` | UUID, slug unik, `sort_order`, `featured`, `published`, teks dua bahasa, stack, tautan, warna, daftar `screens` dan waktu perubahan. |
| `screens` di setiap proyek | ID, URL, URL kecil opsional, perangkat, judul, teks alternatif dan keterangan EN/ID. Jika alt kosong, renderer memakai judul layar. |
| `contact_messages` | ID, nama, email, topik, isi, status `read` dan waktu masuk. Hanya untuk admin. |
| Storage `portfolio-media` | Bucket publik. Folder `profile`, `screens` dan `cv`. API membatasi setiap file hingga 4 MiB, tipe JPEG, PNG, WebP, AVIF atau PDF. |

Gunakan [model Rust](../src/models.rs) sebagai acuan nama kolom dan tipe JSON. Aktifkan Row Level Security. Akses anonim hanya perlu membaca pengaturan publik dan proyek terbit, serta memasukkan pesan. Batasi baca pesan, akses draf, perubahan konten dan unggahan kepada identitas editor di kebijakan Supabase. Menyetel `ADMIN_EMAIL` di Rust saja tidak mengatur RLS.

Periksa riwayat migrasi sebelum menerapkan SQL. Untuk salinan lama tanpa migrasi urutan, buat cadangan dan jalankan seluruh migrasi sekali dalam satu transaksi di database pengembangan terlebih dahulu. Skrip mengunci tabel, merapikan nomor, menambahkan constraint unik tertunda dan trigger penggeser. Jangan menjalankannya ulang jika constraint sudah ada. Uji pemindahan, penambahan dan penghapusan pada data uji.

## Alur editor

1. Buka [Studio](https://shahzada-hartanto.vercel.app/admin/) dan masuk. Tunggu pemberitahuan login serta daftar proyek. Gunakan pemilih proyek pada layar sempit.
2. Pilih **Projects → New**. **Published aktif secara bawaan**. Matikan sebelum menyimpan jika masih menyiapkan draf. Gunakan slug unik hingga 64 karakter berupa huruf kecil ASCII, angka dan tanda hubung tanpa tanda hubung di kedua ujung. Mengganti slug mengubah URL di kedua bahasa tanpa redirect otomatis.
3. Isi judul, kategori, ringkasan dan rincian EN. Judul proyek dan periode mengikuti EN selama nilai ID masih sama atau kosong. Begitu disunting berbeda, nilai ID dipertahankan. Lengkapi stack, tautan, warna dan tangkapan layar. Periksa teks alternatif setiap layar.
4. Gunakan [tinjauan terjemahan](#tinjauan-terjemahan) atau tulis langsung dalam bahasa Indonesia. Judul, kategori dan ringkasan wajib dalam kedua bahasa, termasuk saat menyimpan draf. Teks opsional yang kosong tidak otomatis diwarisi dari bahasa lain.
5. Pilih posisi. Perpindahan 4 ke 3 menggeser posisi lama 3 ke 4. Draf ikut dihitung. Beranda memisahkan proyek **Featured** dan proyek lainnya, lalu mengikuti urutan di dalam setiap kelompok.
6. Tekan **Save Project**. Untuk menerbitkan draf, aktifkan **Published** dan simpan lagi. Periksa kartu, halaman detail, navigasi EN/ID serta galeri pada ponsel dan desktop setelah cache diperbarui.
7. **Site & Profile** mengelola profil, CTA, kontak, skill, potret dan CV. Misalnya, gunakan `#work` sebagai tujuan CTA internal. Tinjau teks kedua bahasa lalu tekan **Save Settings**.
8. Gunakan **Inbox** untuk meninjau pesan, menandai sudah dibaca atau menghapusnya. Hindari mengirim isi pesan ke layanan penerjemah. Keluar setelah selesai.

Unggahan langsung membuat objek publik, bahkan sebelum perubahan formulir disimpan. Jangan mengunggah dokumen privat. Sebelum membersihkan objek lama, pastikan tidak ada proyek, profil atau CV yang masih merujuknya. Jangan mengandalkan autosave. Hindari mengedit proyek yang sama di dua tab.

### Tinjauan terjemahan

- Buka **Translate & Review** pada proyek atau profil. Studio menandai kolom kosong dan teks ID lama ketika EN diubah sejak formulir dibuka. Tinjau centang untuk nama, istilah teknis, judul, alt dan caption. Membuka dialog belum mengirim apa pun.
- **Translate selected** mengirim segmen EN yang dicentang langsung dari browser ke [MyMemory](https://mymemory.translated.net/terms-and-conditions). Permintaan GET berisi teks dalam URL. Penyedia dapat melihat alamat IP dan teks. Tidak ada cookie Studio, referrer, kata sandi atau seluruh data proyek yang dilampirkan. Gunakan hanya teks yang boleh dibagikan.
- Bawaan `mt=0` meminta memori terjemahan. Studio hanya menerima pasangan dengan sumber yang identik. Jika satu bagian tidak cocok, kolom tersebut dilewati. Kalimat baru sering tidak tersedia. Isi manual atau centang **Allow machine translation for this request** untuk mengizinkan mesin pada permintaan itu. Opsi direset saat dialog dibuka kembali. Tidak diperlukan API key, kartu, atau akun AI Gateway.
- Tinjau dan edit hasil. Hapus centang untuk melewati saran. **Apply selected** hanya mengisi formulir. **Cancel** atau Esc membatalkan tinjauan. Gunakan tombol simpan utama untuk menyimpan ke Supabase. Jika hanya sebagian berhasil, terapkan hasil yang diinginkan sebelum membuka tinjauan berikutnya.
- [Batas anonim](https://mymemory.translated.net/doc/usagelimits.php) 5.000 karakter per hari dapat dibagi dengan pengguna jaringan yang sama. Angka di dialog menunjukkan jumlah pilihan, bukan sisa kuota. [API](https://mymemory.translated.net/doc/spec.php) membatasi segmen hingga 500 byte UTF-8. Studio memecah baris panjang pada batas kata dan menggunakan ulang segmen identik dalam satu permintaan tinjauan. Batas waktu 90 detik. Saat kuota habis, isi manual atau coba lagi nanti.

Contoh alur untuk proyek baru dengan nama produk berbahasa Inggris. Isi judul sekali, isi ringkasan EN, buka tinjauan dan pilih ringkasan saja. Periksa bahwa nama produk tidak berubah, sesuaikan istilah teknis pada ID, terapkan, lalu simpan. Pengunjung langsung menerima hasil terbit tanpa memanggil MyMemory.

## Rute dan API

| Metode dan rute | Kontrak |
| --- | --- |
| GET `/` dan `/id/` | Beranda bahasa Inggris dan Indonesia. |
| GET `/projects/{slug}/` dan `/id/projects/{slug}/` | Detail proyek terbit, 404 jika tidak ditemukan. |
| GET `/robots.txt` dan `/sitemap.xml` | Instruksi perayap dan daftar URL publik kedua bahasa. |
| GET `/api/portfolio` | JSON `settings` dan `projects` terbit. |
| POST `/api/contact` | JSON `name` 1–120 karakter, `email` 5–160 byte, `message` 4–4000 karakter, `topic` opsional. Biarkan `website` kosong. Isian perangkap bot tidak disimpan. Sukses mengembalikan `{"ok":true}`. |

Seluruh rute di bawah menggunakan awalan `/api/admin` dan header `X-Studio: 1`. Operasi tulis memerlukan `Origin` yang cocok dengan `SITE_URL`. Batas badan permintaan biasa 256 KiB. Gunakan JSON kecuali saat mengunggah berkas.

| Metode dan rute | Masukan dan hasil |
| --- | --- |
| POST `/login` | `email` dan `password`. Balasan sukses `{"ok":true}` beserta Set-Cookie. |
| POST `/refresh` | Memperbarui sesi dari cookie dan mengganti pasangan token. |
| POST `/logout` | Menghapus cookie. `revoked` menunjukkan apakah pencabutan sesi jarak jauh terkonfirmasi atau tidak ada sesi. |
| GET `/bootstrap` | `user`, `settings`, semua `projects`, `messages` dan `builtin_images`. |
| PUT `/settings` | Objek `SiteSettings` lengkap. Mengembalikan pengaturan tersimpan. |
| POST `/projects` atau PUT `/projects/{id}` | Objek `ProjectInput` lengkap. Mengembalikan proyek tersimpan. |
| DELETE `/projects/{id}` | Menghapus proyek dan merapatkan urutan. |
| PATCH `/messages/{id}` atau DELETE `/messages/{id}` | PATCH menerima `{"read":true}` atau `false` untuk nilai read. DELETE menghapus pesan. |
| POST `/upload?filename=demo.webp&folder=screens` | Byte mentah dengan Content-Type berkas. Mengembalikan `url` publik dan `path`. |

### Sesi Studio

Setelah pembaruan pertama, masuk kembali satu kali. Studio menghapus data sesi versi lama di sessionStorage. Server mengirim pasangan token Supabase dalam satu cookie `studio_session_v2`, tanpa Domain, dengan `HttpOnly`, `SameSite=Strict`, `Path=/api/admin` dan `Secure` kecuali untuk kedua origin HTTP lokal port 8090. Cookie berlaku hingga delapan jam sejak diterbitkan atau diperbarui. Supabase dapat mengakhiri sesi lebih awal. Perlakukan cookie sebagai kredensial dan jangan mencatatnya di log.

Saat halaman dimuat, Studio meminta bootstrap. Tanpa cookie, respons 401 dengan `X-Studio-Session: missing` menampilkan login. Jika token tidak berlaku, klien mencoba refresh sekali dan mengulang permintaan. Beberapa permintaan dalam satu tab memakai proses refresh yang sama. Gangguan jaringan dan pembatasan laju menyediakan jalur coba lagi. Keluar menghapus cookie dan mencoba mencabut sesi Supabase perangkat ini. Bila pencabutan gagal, ikuti peringatan dan periksa sesi di Supabase Auth.

Middleware juga memeriksa `Sec-Fetch-Site` bila tersedia dan menyetel `Cache-Control: private, no-store`. Rujukan perawatan tersedia di OWASP untuk [sesi](https://cheatsheetseries.owasp.org/cheatsheets/Session_Management_Cheat_Sheet.html) dan [CSRF](https://cheatsheetseries.owasp.org/cheatsheets/Cross-Site_Request_Forgery_Prevention_Cheat_Sheet.html).

## SEO, tampilan dan analitik

- Satu renderer menangani dua URL. Bahasa ditentukan oleh tautan EN dan ID sehingga URL dapat dibagikan langsung. Pertahankan canonical, hreflang, lang dan sitemap selaras dengan [panduan Google](https://developers.google.com/search/docs/specialty/international/managing-multi-regional-sites). Teks antarmuka publik ada di renderer. Konten proyek berasal dari CMS.
- Logo utama menggunakan `/images/z-logo.png` dan pratinjau sosial menggunakan `/images/z-social.png`. Mengganti potret di Studio tidak mengubah kartu berbagi. Palet acuan ialah `#f8e602`, `#4bff21`, `#00f0ff`, `#f4d5fd` dan `#772289`. Jaga animasi warna progres navbar dan dukungan pengurangan gerakan ketika menyunting CSS atau JavaScript.
- HTML sukses menggunakan `s-maxage=30, stale-while-revalidate=300`. CDN dapat menampilkan versi lama saat memperbarui konten. Sitemap di-cache 300 detik, robots 3.600 detik. Gambar dan font statis memakai cache immutable satu tahun. Gunakan nama baru saat menggantinya dan naikkan versi URL CSS/JS yang berubah.
- [Vercel Web Analytics](https://vercel.com/docs/analytics/privacy-policy) menghitung kunjungan tanpa cookie analitik. Lihat [dashboard](https://vercel.com/the-holy-trinity/shahzada-hartanto/analytics) lalu pilih rentang tanggal dan halaman. Bandingkan `/` dan `/id/`. Untuk proyek, gabungkan dua URL slug yang sama secara manual. Jumlah kunjungan halaman tidak sama dengan jumlah orang unik.
- Skrip hanya dimuat pada halaman publik produksi yang dapat diindeks. [Filter beforeSend](https://vercel.com/docs/analytics/redacting-sensitive-data) membatasi URL ke beranda dan proyek, membuang query dan fragmen. Studio, API dan 404 tidak memuat pelacak. Tidak ada event khusus untuk isi kontak. Pemblokir skrip bisa mengurangi hitungan. Evaluasi ulang pemberitahuan privasi jika kelak menambahkan pelacak lain.

## Pengujian

Pasang Node.js, npm dan Google Chrome. Hentikan server lokal terlebih dahulu. Tes menjalankan biner debug pada port 8090 dan menghubungkannya ke Supabase simulasi. Perintah berikut untuk PowerShell.

```powershell
cargo test --locked
cargo build --locked --bin app
npm install --prefix .work --no-save playwright-core@1.66.1
$env:NODE_PATH = (Resolve-Path .work/node_modules).Path
node tests/studio.cjs
```

Uji Rust mencakup atribut cookie, pemeriksaan asal, kegagalan autentikasi sementara, escaping HTML, kartu berbagi dan tampilan publik. [Uji Chrome](../tests/studio.cjs) mencakup login, refresh, gangguan 503/429, sesi kedaluwarsa, logout, tinjauan dan kuota terjemahan, lebar 320–1440 px, keterangan layar serta perpindahan posisi 4 ke 3. Database tiruan meniru pergeseran posisi. Uji trigger sesungguhnya secara terpisah pada salinan database.

Secara bawaan MyMemory juga disimulasikan. Uji integrasi opsional berikut hanya mengirim frasa contoh “Search by project name” dalam kedua mode. Hasil memori terjemahan dapat berubah seiring waktu.

```powershell
$env:LIVE_TRANSLATION = 'yes'
try { node tests/studio.cjs } finally { Remove-Item Env:LIVE_TRANSLATION }
```

Sebelum merilis, uji kedua bahasa dan tautan proyek di desktop dan ponsel, navigasi keyboard, preferensi pengurangan gerakan, status formulir dan tampilan tanpa JavaScript. Di staging uji login dengan akun uji nyata, pemulihan setelah reload, upload kecil, simpan draf, penerbitan, penghapusan dan inbox. Hindari menghasilkan pesan atau proyek palsu pada produksi.

## Rilis dan pemulihan

1. Tinjau `git status` dan `git diff --check`. Jangan commit `.env.local`, kredensial, cadangan, inbox atau berkas asli yang tidak digunakan. Commit perubahan terpilih dan jalankan pengujian.
2. Untuk preview, gunakan database khusus pengujian dan tetapkan `SITE_URL` ke origin preview yang stabil. Jika origin berbeda dari produksi, operasi tulis dengan konfigurasi produksi akan ditolak.
3. Integrasi GitHub [itsmezayu/portofolio](https://github.com/itsmezayu/portofolio) memicu rilis produksi dari `main`. Di Vercel pastikan project `shahzada-hartanto`, variabel produksi, Web Analytics dan [runtime Rust](https://vercel.com/docs/functions/runtimes/rust) benar. Perubahan variabel memerlukan deployment baru.
4. Cocokkan SHA commit dengan deployment Ready dan periksa domain produksi. Periksa HTML EN/ID, satu proyek, sitemap, logo sosial, login Studio dan status analitik di Network. Jangan membagikan isi cookie atau tangkapan layar berisi data admin.
5. Jika rilis bermasalah, kembalikan deployment terakhir yang baik dari Vercel, lalu revert commit terkait di GitHub agar rilis berikutnya konsisten. Jika format sesi berubah, masuk kembali. Rollback kode tidak memulihkan isi database atau objek Storage. Gunakan cadangan terpisah untuk data, skema, fungsi, kebijakan dan file. Uji pemulihan di lingkungan terisolasi sebelum mengganti data produksi.

### Diagnosis cepat

| Gejala | Langkah |
| --- | --- |
| Login kembali muncul | Setelah upgrade, login sekali. Jika berulang, periksa domain, HTTPS, izin cookie situs, akun editor serta waktu kedaluwarsa. |
| 403 saat menyimpan | Buka origin resmi. Periksa `SITE_URL`, email admin dan RLS. |
| 429, 502 atau 503 | Tunggu dan coba lagi. Periksa konfigurasi, layanan Auth, PostgREST dan log Vercel tanpa mencatat kredensial. |
| 413, 415 atau 422 | Kurangi ukuran, periksa MIME, slug, URL dan kelengkapan teks wajib EN/ID. |
| Tidak ada saran ID | Periksa centang, kuota, koneksi, dan kecocokan persis. Isi manual atau izinkan mesin untuk satu permintaan. |
| Urutan di publik berbeda | Periksa Published, Featured, draf, status migrasi dan waktu cache. |
| Statistik kosong | Periksa domain produksi, aktivasi Analytics, pemblokir, filter tanggal dan permintaan jaringan. |

Baca juga [pertimbangan Laravel Rust](ADR-001-axum.md).
