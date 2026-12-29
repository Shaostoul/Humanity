<!-- made_from 5a3748 top -->
# Apa yang terlindungi, dan apa yang tidak

*Dicocokkan dengan kode aplikasi, dan dengan pengaturan united-humanity.us, pada 9
Desember 2026; apa yang dikeluarkan dari foto dan video, sekali lagi pada 23
Desember 2026. Versi panjangnya adalah
[Bagaimana privasi Anda dibangun](/library#how-your-privacy-is-built).*

Halaman ini untuk siapa pun yang baru mengenal HumanityOS. Isinya, dengan kata-kata
sederhana: apa yang dirahasiakan aplikasi ini, apa yang tidak, dan apa yang tidak bisa
dilindungi siapa pun untuk Anda. Kalau kenyataannya tidak enak didengar, halaman ini
tetap mengatakannya.

<!-- made_from 6b642a What is kept private -->
## Apa yang dirahasiakan

- **Pesan langsung dan chat grup Anda dienkripsi.** Ponsel atau komputer Anda mengunci
  setiap pesan sebelum pesan itu keluar, dan hanya orang yang dituju yang bisa
  membukanya. Server yang membawanya tidak bisa membacanya.
- **Server tidak mencatat siapa yang mengirim pesan langsung.** Server menyimpan dua
  salinan terenkripsi: satu di kotak pesan orang yang dituju, dan satu di kotak pesan
  Anda, supaya perangkat Anda yang lain bisa menampilkan apa yang Anda kirim. Tidak satu
  pun dari kedua salinan itu menyebut siapa pengirimnya. Server menyimpannya selama 30
  hari kecuali server itu menetapkan waktu lain, sudah dibaca atau belum, lalu
  menghapusnya. Cadangan server menyimpan salinannya lebih lama: di united-humanity.us
  sampai sekitar 15 hari lagi, dan cadangan yang dibuat admin secara manual tetap ada
  sampai digantikan oleh sepuluh cadangan yang lebih baru. Anda bisa mengosongkan kotak
  pesan Anda sendiri di server lebih cepat (Hapus kotak pesan saya di server, di menu
  roda gigi di samping pesan langsung Anda, tombol yang Anda tahan selama 5 detik);
  salinan di kotak pesan orang lain itu tetap ada sampai waktunya habis.
- **Tidak ada pendaftaran.** Tidak ada alamat email, nomor telepon, atau kata sandi yang
  disimpan di server mana pun. Akun Anda adalah kunci yang ada di perangkat Anda sendiri.
- **Ponsel yang terkunci merahasiakan pesan Anda.** Notifikasi menyebut dari siapa
  pesannya, tidak pernah isinya (kecuali Anda memilih begitu). Kalau ponsel Anda diatur
  untuk menyembunyikan konten sensitif di layar terkunci, ponsel terkunci yang memakai
  PIN, pola, atau kata sandi hanya menunjukkan bahwa ada sesuatu yang baru. Itu pun bisa
  Anda matikan di Pengaturan, Notifikasi, dan sesudah itu tidak ada yang ditampilkan.
- **Orang tak dikenal meminta izin dulu.** Orang yang bukan teman Anda tidak bisa
  mengirimi Anda pesan. Dia hanya bisa meminta untuk terhubung, dan Anda yang memutuskan.
  Anda bisa mengubah siapa yang bisa menghubungi Anda di Pengaturan, Keselamatan di
  aplikasi, atau dengan tombol Keselamatan di bawah nama Anda di chat situs web.
- **Kebanyakan foto dan video kehilangan keterangan tempat pengambilannya.** Sebelum foto
  atau video keluar dari perangkat Anda, aplikasi mengeluarkan keterangan tersembunyinya,
  seperti tempat dan waktu pengambilan serta kameranya. Ini berlaku untuk jenis foto yang
  umum (JPEG, PNG, WebP, GIF, TIFF, dan DNG, dan di aplikasi juga HEIC dan AVIF) dan
  jenis video yang umum (MP4, MOV, 3GP, WebM, dan MKV). Kalau ada yang tidak bisa dibaca,
  aplikasi memberi tahu Anda sebelum apa pun dikirim. Tidak semuanya tercakup:
  - Foto mentah (raw) dari kamera (NEF, CR2, ARW, dan lainnya) tidak bisa dibersihkan
    seluruhnya: sebagian keterangan itu diperlukan untuk membukanya. Aplikasi memberi
    tahu Anda, dan bertanya sebelum foto itu dikirim.
  - Situs web tidak bisa membersihkan foto HEIC atau AVIF di perangkat Anda. Sebelum foto
    seperti itu masuk ke ruang atau ke halaman File, situs web bertanya: “Tetap kirim,
    atau jangan kirim?” Kalau Anda mengirimnya, server mengeluarkan keterangannya saat
    foto itu tiba.
  - Apa yang tampak di foto atau video itu sendiri tetap ada: papan nama jalan, nomor
    rumah, wajah.
  - Pengeluaran keterangan ini punya sakelar, yang awalnya menyala. Kalau Anda
    mematikannya, aplikasi mengingatnya, dan foto-foto berikutnya dikirim bersama
    keterangannya sampai Anda menyalakannya lagi.

<!-- made_from baeb3e What is not private -->
## Apa yang tidak dirahasiakan

- **Ruang tidak dienkripsi.** Orang yang menjalankan server bisa membaca semua pesan di
  ruang-ruangnya. Ruang yang terbuka untuk Siapa saja bisa dibaca di situs web oleh orang
  yang tidak pernah bergabung, dan pesan barunya disalin ke server-server yang tertaut
  dengannya. Setiap ruang menyebutkan, di atas kotak tempat Anda mengetik, siapa yang
  bisa membacanya. Server menghapus pesan ruang setelah satu tahun kecuali pemiliknya
  memilih waktu lain; pesan yang disematkan, dan semua yang ada di #announcements, tetap
  ada. Baris yang sama di atas kotak itu menyebutkan berapa lama. Katakan di sana hanya
  apa yang mau Anda katakan di tempat umum.
- **Server tahu siapa Anda dan ke kotak pesan siapa Anda menulis.** Server melihat siapa
  Anda setiap kali Anda masuk, tetapi sejak 8 Desember 2026 log-nya (catatan kejadian)
  tidak menuliskan kunci atau nama Anda (satu pengecualian: kalau aplikasi game Anda
  melakukan gerakan yang tidak mungkin dilakukan siapa pun, barisnya menyebut bagian awal
  kunci Anda). Di united-humanity.us log itu disimpan 14 hari. Untuk setiap pesan
  langsung yang dienkripsi, server menyimpan untuk kotak pesan siapa pesan itu dan hari
  tibanya. Server melihat siapa pengirimnya pada saat pesan dikirim, tetapi tidak
  menyimpannya. Server yang sudah diubah seseorang bisa menyimpan lebih banyak, jadi
  siapa yang menjalankan server Anda sama pentingnya dengan aplikasinya. Halaman privasi
  setiap server (di /privacy di situs webnya) menyebutkan siapa yang menjalankannya, atau
  mengatakan dengan jelas bahwa pemiliknya belum menyebutkannya.
- **Grup menunjukkan siapa yang berbicara, di lebih dari satu server.** Apa yang dikatakan
  di chat grup dienkripsi, tetapi server bisa melihat nama grup, siapa anggotanya, dan
  siapa yang menulis kapan, dan server menyalin semua itu, bersama pesan-pesan yang
  dienkripsi, ke setiap server yang tertaut dengannya. Pesan grup tidak punya batas
  waktu: server menghapusnya hanya kalau orang yang menulisnya, atau orang yang membuat
  grup itu, menghapus akunnya di sana.
- **Laporan bug (kesalahan program) dilihat orang.** Siapa pun bisa membaca isi laporan
  bug. Siapa pengirimnya, serta halaman dan browser asalnya, hanya bisa dilihat admin dan
  moderator server itu.

<!-- made_from f4d1b5 Your recovery phrase is your account -->
## Frasa pemulihan Anda adalah akun Anda

24 kata Anda adalah jalan untuk kembali ke akun Anda. Tulis di kertas dan simpan di tempat
yang aman. Tidak seorang pun bisa mengatur ulang kata-kata itu untuk Anda, termasuk orang
yang membuat HumanityOS.

- **Kalau ponsel dan kertasnya hilang, akun itu hilang selamanya**, kecuali Anda sudah
  memilih orang tepercaya untuk memegang bagian-bagian frasa pemulihan itu (Pengaturan,
  Akun, Pemulihan lewat orang tepercaya).
- **Ponsel yang hilang membawa hilang pesan lama.** 24 kata Anda di perangkat lain
  mengembalikan akun Anda dan pesan langsung yang masih disimpan server, yaitu 30 hari
  terakhir kecuali server menetapkan waktu lain. Pesan yang lebih lama hanya tersimpan di
  ponsel yang hilang itu.
- **Menghapus data aplikasi menghapus kunci Anda.** Mencopot aplikasi ponsel berakibat
  begitu, dan menghapus data browser untuk situs web ini juga. 24 kata Anda mengembalikan
  kunci itu, atau orang tepercaya yang sudah Anda pilih.
- **24 kata Anda juga membuka pesan terenkripsi Anda yang lama.** Siapa pun yang
  mendapatkannya, bahkan bertahun-tahun kemudian, bisa membuka setiap pesan terenkripsi
  untuk Anda yang masih disimpan server atau cadangan. Aplikasi ini belum mengganti
  kuncinya selama percakapan berjalan, padahal itu akan membuat pesan lama tetap
  tertutup; itu direncanakan, belum dipakai. Jaga kertas itu seaman Anda menjaga ponsel.

<!-- made_from c6ee46 A shared phone is a shared account -->
## Ponsel bersama berarti akun bersama

Siapa pun yang bisa membuka aplikasi ini di ponsel Anda bisa membaca pesan Anda dan menulis
sebagai Anda. Kunci akun Anda dengan frasa sandi atau PIN, supaya aplikasi memintanya saat
dibuka. Ponsel yang dikunci hanya dengan geseran, tanpa PIN, pola, atau kata sandi,
menampilkan setiap notifikasi secara utuh di layar terkuncinya: begitulah cara kerja Android.

<!-- made_from 12eaf6 What nobody can protect, and why -->
## Apa yang tidak bisa dilindungi siapa pun, dan mengapa

- **Orang yang Anda kirimi pesan.** Dia bisa memotret layar, menyalin pesan Anda, atau
  menunjukkannya kepada orang lain. Setiap pesan membawa tanda tangan Anda, jadi dia bisa
  membuktikan bahwa Anda yang menulisnya.
- **Perangkat Anda sendiri.** Siapa pun yang memegangnya dalam keadaan tidak terkunci, atau
  perangkat lunak berbahaya di dalamnya, bisa membaca apa yang bisa Anda baca.
- **Alamat jaringan Anda, dari server yang Anda pakai.** Setiap server melihat alamat
  perangkat yang terhubung dengannya: begitulah cara kerja internet. HumanityOS tidak
  memasukkannya ke basis datanya, tetapi log menyimpannya. Di united-humanity.us, log
  server web menyimpan alamat setiap pengunjung selama sekitar tiga hari; alamat yang
  terlalu sering meminta disimpan sekitar lima minggu oleh program penjaga yang
  memblokirnya; dan log server itu sendiri, yang disimpan 14 hari, tidak menuliskan alamat
  sama sekali: saat menolak percobaan masuk karena terlalu sering, log itu menuliskan kode
  pendek yang berubah setiap hari dan tidak bisa diubah kembali menjadi alamat.
- **Apa yang diperintahkan pengadilan untuk diserahkan server.** *Ini hukum.* Setiap server
  harus mematuhi hukum di tempat komputernya berada. Pengadilan bisa memerintahkannya
  menyerahkan apa yang disimpannya: pesan dan file di ruang-ruangnya, nama dan kunci
  anggotanya, laporan dan pencekalan, nama dan anggota grup serta siapa yang menulis
  kapan, log-nya, dan cadangannya. Itu termasuk setiap pesan terenkripsi yang masih ada di
  kotak pesan dan grupnya, sudah dibaca atau belum, dan salinan milik pengirimnya sendiri.
  Server tidak bisa membuka pesan yang dienkripsi, jadi server tidak bisa menyerahkan apa
  isinya.
- **Notifikasi di situs web.** *Ini aturan pemilik platform.* Saat situs web tidak terbuka,
  browser mengirimkan notifikasinya hanya lewat layanan perusahaannya sendiri (Google untuk
  Chrome, Mozilla untuk Firefox, Apple untuk Safari). Perusahaan itu melihat server mana
  yang mengirim notifikasi, kapan notifikasi itu tiba, dan seberapa besar ukurannya, tidak
  pernah kata-katanya. Kalau Anda tidak menginginkannya, biarkan notifikasi situs web mati,
  atau pakai aplikasinya.

<!-- made_from 6480dd Read more -->
## Baca lebih lanjut

- [Bagaimana privasi Anda dibangun](/library#how-your-privacy-is-built): versi panjangnya,
  dengan alasan di balik setiap pilihan.
- [Siapa yang bisa membaca pesan Anda](/library#who-can-read-your-messages): HumanityOS
  di samping 13 platform lain.
- [Perangkat lunak yang belum selesai](/library#unfinished-software): apa yang bisa salah
  selama aplikasi ini masih dibangun.
- [Privasi Anda dalam panggilan dan ruang suara](https://github.com/Shaostoul/Humanity/blob/main/docs/user/privacy.md): siapa yang bisa
  melihat alamat jaringan Anda dalam panggilan.
