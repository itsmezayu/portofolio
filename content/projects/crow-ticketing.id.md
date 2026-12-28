+++
title = "Crow Ticketing"
weight = 2
description = "Sistem internal acara Nonton Bareng untuk menerbitkan tiket digital serta mencatat kehadiran dan klaim paket dalam satu konfirmasi."
[extra]
featured = true
category = "Sistem tiket acara"
status = "Sudah di-deploy untuk penggunaan internal"
stack = ["TypeScript", "React", "Vite", "Supabase"]
screens = [
 {file="pass", title="Digital Event Pass", alt="Pas digital Peserta Demo dengan jadwal, studio, kursi D09, dan QR contoh", caption="Peserta menunjukkan pas di ponsel. QR ini hanya contoh dan tidak dapat digunakan untuk masuk ke acara."},
 {file="checkin", title="Demo alur check-in", alt="Layar tablet berisi kursi D09, daftar isi paket, dan tombol Check-in & Claim Package", caption="Setelah satu pemindaian, petugas mencocokkan kursi dan isi paket. Satu konfirmasi mencatat kehadiran sekaligus klaim paket."}
]
+++
Sebelum acara, panitia mengimpor daftar peserta dari berkas CSV atau XLSX. Pratinjau membantu panitia menemukan data ganda dan benturan nomor kursi sebelum menerbitkan Digital Event Pass untuk setiap peserta.

## Saat koneksi terputus

Panitia dapat menyiapkan satu tablet dengan salinan data acara sebelum pintu dibuka. Jika koneksi terputus, tablet menyimpan klaim dalam antrean lokal. Saat tersambung kembali, sistem menyinkronkan antrean dan menandai konflik untuk diperiksa.
