# ADR 001 · Pertahankan Axum untuk produksi

**Status** — dipakai untuk rilis Studio dan penerjemah EN/ID.

## Pertanyaan

Apakah familiaritas dengan Laravel cukup untuk mengganti Axum saat masalah utama adalah beban mengedit konten dua bahasa?

## Keputusan

Pertahankan Axum dan pisahkan penerjemahan sebagai fitur editor. Satu proyek memuat teks dua bahasa serta media, slug dan urutan yang sama. Rust merender kedua versi dari rekaman tersebut. Biaya penerjemahan dan risiko layanan eksternal hanya muncul saat editor memintanya. Pengunjung tetap bisa membaca halaman saat layanan terjemahan tidak tersedia.

## Pertimbangan

| Area | Axum saat ini | Jika pindah ke Laravel Rust |
| --- | --- | --- |
| Produktivitas | Tim merawat sendiri handler, validasi dan sesi yang relatif kecil. | Konvensi Laravel, pola middleware, validasi, perintah CLI dan organisasi modul dapat membantu saat CMS tumbuh. Familiaritas PHP membantu memahami konsep, tetapi API Rust tetap perlu dipelajari. |
| Stabilitas | Alur HTTP, deployment dan kontrak Studio sudah digunakan dan diuji. | [Laravel Rust](https://laravel.com/rust/docs) masih beta 0.x saat evaluasi. Perubahan sebelum 1.0 bisa membutuhkan adaptasi. |
| Bahasa | Dua rute memakai satu renderer. Studio mengelola teks dinamis dan meninjau saran. | [Lokalisasi Laravel Rust](https://laravel.com/rust/docs/localization) membantu mengatur label antarmuka. Konten baru di database tetap memerlukan terjemahan dan pemeriksaan editor. |
| Hosting | Fungsi Rust memakai VercelLayer dan router yang sama dengan server lokal. | Perlu membuktikan bootstrap framework, routing, cookie, unggahan dan cache sesuai dengan [runtime Vercel](https://vercel.com/docs/functions/runtimes/rust). |
| Data dan akses | Supabase Auth memeriksa identitas dan PostgREST meneruskan token pengguna ke RLS. | Dapat mempertahankan klien sekarang. Jika mengganti ke ORM dan sesi framework, kebijakan per pengguna harus diuji ulang agar hak akses tetap setara. |
| Performa | Waktu respons meliputi jaringan Supabase, render dan cache CDN. | Laravel Rust juga memakai Axum dan Tokio. Belum ada pengukuran perbandingan untuk proyek ini. Biaya kompilasi, waktu mulai dan konsumsi memori perlu diukur. |

## Kapan dievaluasi ulang

Evaluasi saat kebutuhan banyak editor, izin bertingkat, tugas antrean atau validasi yang makin berulang membuat konvensi framework cukup berharga. Alternatif pertama adalah memindahkan label UI ke kamus per bahasa dan membagi renderer menjadi komponen kecil bila mulai sulit dirawat.

Untuk eksperimen, gunakan branch terpisah dan data uji yang sama. Port satu halaman detail EN/ID dan satu alur login sampai menyimpan draf. Pertahankan kontrak URL, RLS, metadata dan cookie. Bandingkan ukuran artefak, waktu build bersih, waktu permintaan pertama, p50/p95 respons hangat tanpa cache CDN, pemakaian memori dan waktu yang dibutuhkan untuk menambah satu kolom CMS. Ulangi uji editor dan verifikasi rollback di preview. Pertimbangkan migrasi bertahap hanya bila hasil menunjukkan manfaat pemeliharaan yang sepadan dengan biaya transisi.
