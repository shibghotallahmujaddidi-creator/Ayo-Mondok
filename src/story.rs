//! NASKAH: semua percakapan, kuis, dan isi papan sejarah. Aman diedit tanpa paham kode.
//! Pilihan: (teks, benar?, tanggapan)
pub type Opt = (&'static str, bool, &'static str);
#[derive(Clone)]
pub struct Dlg { pub who: &'static str, pub text: &'static str, pub opts: &'static [Opt] }
const fn d(who: &'static str, text: &'static str) -> Dlg { Dlg { who, text, opts: &[] } }
const fn q(who: &'static str, text: &'static str, opts: &'static [Opt]) -> Dlg { Dlg { who, text, opts } }

const F: &str = "Kak Farhan";
pub const MISSIONS: [(&str, &str); 7] = [
    ("Masuk Gerbang", "Temui Kak Farhan di gerbang pesantren"),
    ("Kenalan di Asrama", "Bawa kopermu ke Kamar 3 di asrama"),
    ("Belajar di Kelas", "Masuk Kelas 7C dan duduk di bangkumu"),
    ("Jajan di Kantin", "Beli jajan di Kantin Santri"),
    ("Wudu dan Sholat Dzuhur", "Berwudu, lalu sholat berjamaah di masjid"),
    ("Olahraga Sore", "Main futsal, voli, dan badminton"),
    ("Malam Muhadharah", "Naik ke panggung dan berpidato"),
];
pub const HOURS: [f32; 8] = [6.9, 7.4, 8.3, 10.2, 12.0, 16.3, 19.6, 19.9];

pub const GATE: &[Dlg] = &[
    q(F, "Assalamu'alaikum! Selamat datang di Pondok Pesantren Attaqwa Putra. Kamu santri baru, ya?", &[
        ("Wa'alaikumussalam warahmatullahi wabarakatuh", true, "Masya Allah, jawaban salammu lengkap!"),
        ("Halo, Kak!", false, "Halo juga! Di sini kita biasakan menjawab salam: wa'alaikumussalam warahmatullahi wabarakatuh."),
        ("(Mengangguk saja)", false, "Jangan malu. Menjawab salam itu wajib, lho. Yuk biasakan!")]),
    d(F, "Aku Farhan, kakak pembimbingmu hari ini. Kita akan keliling pondok, dari pagi sampai malam."),
    d(F, "Sekarang antar kopermu dulu ke asrama. Kamar 3, di gedung sebelah kiri. Ikuti tanda kuning, ya!"),
];
pub const ROOM: &[Dlg] = &[
    d("Zaki", "Eh, teman sekamar baru! Aku Zaki. Kasur bawah itu untukmu."),
    q("Zaki", "Di pondok kita makan, belajar, dan tidur bareng. Kalau ada teman yang rindu rumah, kamu bagaimana?", &[
        ("Menemani dan mengajaknya ngobrol", true, "Betul! Di sini kita semua saudara."),
        ("Membiarkannya sendiri", false, "Kasihan dong. Biasanya kalau ditemani, rindunya cepat reda."),
        ("Menertawakannya", false, "Jangan, ya. Semua santri pernah rindu rumah, dan itu wajar.")]),
    d("Zaki", "Belnya sudah bunyi! Ayo ke Kelas 7C di gedung seberang."),
];
pub const LESSON: &[Dlg] = &[
    d("Ustadz Hasan", "Assalamu'alaikum, anak-anak. Hari ini kita punya teman baru. Mari kita mulai dengan basmalah."),
    q("Ustadz Hasan", "Lihat papan tulis. Kitaabun artinya buku, qalamun artinya pena. Kalau madrasatun?", &[
        ("Sekolah", true, "Mumtaz! Madrasatun artinya sekolah."),
        ("Masjid", false, "Hampir. Masjid itu masjidun. Madrasatun artinya sekolah."),
        ("Rumah", false, "Belum tepat. Rumah itu baitun. Madrasatun artinya sekolah.")]),
    q("Ustadz Hasan", "Siapa pahlawan nasional pendiri pesantren kita?", &[
        ("K.H. Noer Alie", true, "Benar! Beliau dijuluki Singa Karawang-Bekasi."),
        ("Pangeran Diponegoro", false, "Beliau pahlawan dari Yogyakarta. Pendiri pesantren kita K.H. Noer Alie."),
        ("Jenderal Sudirman", false, "Beliau panglima besar kita. Pendiri pesantren ini K.H. Noer Alie.")]),
    q("Ustadz Hasan", "Kalau ustadz sedang menjelaskan, adab santri yang baik adalah...", &[
        ("Menyimak, lalu bertanya dengan sopan", true, "Ahsantum! Adab itu didahulukan sebelum ilmu."),
        ("Ngobrol dengan teman", false, "Nanti ilmunya lewat begitu saja. Simak dulu, ya."),
        ("Tidur sebentar", false, "Kalau mengantuk, izin berwudu dulu biar segar.")]),
    q("Ustadz Hasan", "Terakhir, hitungan. Santri setor hafalan 3 ayat sehari. Dalam 1 minggu (7 hari) berapa ayat?", &[
        ("10 ayat", false, "Itu 3 + 7. Yang benar 3 x 7 = 21 ayat."),
        ("21 ayat", true, "Tepat! 3 x 7 = 21. Sedikit demi sedikit, lama-lama hafal."),
        ("37 ayat", false, "Coba lagi hitungnya: 3 x 7 = 21 ayat.")]),
    d("Ustadz Hasan", "Barakallahu fiikum. Waktunya istirahat. Silakan jajan di kantin!"),
];
pub const SHOP: &[Dlg] = &[
    d("Mang Udin", "Ayo, ayo, masih hangat! Uang jajanmu Rp10.000, kan?"),
    q("Mang Udin", "Mau beli apa? Ingat, jangan lebih dari uangmu, ya.", &[
        ("Nasi uduk Rp6.000 + es teh Rp2.000", true, "Siap! Semuanya Rp8.000."),
        ("Nasi uduk Rp6.000 + mi goreng Rp7.000", false, "Wah, itu Rp13.000, uangmu kurang. Nasi uduk dan es teh saja, ya. Rp8.000."),
        ("Lima es teh, Rp10.000", false, "Nanti kembung! Nasi uduk dan es teh saja, ya. Rp8.000.")]),
    q("Mang Udin", "Uangmu Rp10.000, belanjanya Rp8.000. Kembaliannya berapa?", &[
        ("Rp1.000", false, "Hayo, dihitung lagi. Rp10.000 dikurangi Rp8.000 itu Rp2.000."),
        ("Rp2.000", true, "Pintar! Ini kembaliannya Rp2.000. Boleh ditabung."),
        ("Rp3.000", false, "Kebanyakan! Yang benar Rp2.000. Jujur itu berkah.")]),
    q("Zaki", "Sini duduk bareng! Sebelum makan kita ngapain dulu?", &[
        ("Cuci tangan dan berdoa", true, "Bismillah. Makan bareng begini rasanya lebih enak!"),
        ("Langsung makan", false, "Eits, cuci tangan dan baca doa dulu. Bismillah!")]),
    d("Zaki", "Sebentar lagi Dzuhur. Kita ke tempat wudu di samping masjid, yuk."),
];
pub const WUDU: [&str; 8] = ["Niat dan cuci telapak tangan", "Berkumur", "Membersihkan hidung", "Membasuh wajah", "Membasuh tangan sampai siku", "Mengusap kepala", "Mengusap telinga", "Membasuh kaki sampai mata kaki"];
pub const AFTER_WUDU: &[Dlg] = &[
    d(F, "Alhamdulillah, wudumu selesai. Sekarang masuk masjid dengan kaki kanan dan baca doa: Allahummaftah lii abwaaba rahmatik."),
    d(F, "Cari tempat kosong di shaf kedua. Luruskan dan rapatkan shaf, ya."),
];
pub const BEFORE_SHOLAT: &[Dlg] = &[
    d(F, "Ini latihan menjadi makmum. Aturannya satu: jangan mendahului imam. Tunggu imam bergerak, baru tekan tombol aksi."),
];
pub const AFTER_SHOLAT: &[Dlg] = &[
    d(F, "Taqabbalallahu minna wa minkum. Di sini sholat lima waktu selalu berjamaah."),
    d(F, "Setelah istirahat siang dan Ashar, kita olahraga. Ada futsal, voli, dan badminton!"),
];
pub const FUTSAL: &[Dlg] = &[d("Rafi", "Tendangan penalti! Kamu dapat 5 kali. Arahkan pandanganmu ke gawang, tahan tombol aksi untuk mengisi tenaga, lalu lepaskan.")];
pub const VOLI: &[Dlg] = &[d("Ilham", "Bolanya jatuh di lingkaran kuning. Lari ke sana, lalu tekan aksi saat lingkarannya mengecil pas. Target kita 6 kali passing!")];
pub const BADMINTON: &[Dlg] = &[d("Dimas", "Siapa cepat dapat 5 poin, menang! Kejar lingkaran kuning dan pukul koknya di saat yang tepat.")];
pub const SPORT_DONE: &[Dlg] = &[
    d(F, "Hebat, semua lapangan sudah kamu coba! Mandi dulu, lalu Maghrib dan Isya berjamaah."),
    d(F, "Malam ini ada muhadharah, latihan pidato di panggung plaza. Sekarang giliranmu!"),
];
pub const STAGE: &[Dlg] = &[
    q("Kamu di panggung", "Semua mata tertuju padamu. Bagaimana kamu membuka pidato?", &[
        ("Salam, lalu memuji Allah dan bershalawat", true, "Hadirin menjawab salammu dengan semangat!"),
        ("Langsung cerita lucu", false, "Hadirin tersenyum, tapi pidato santri dibuka dengan salam dan pujian kepada Allah."),
        ("Minta maaf karena gugup", false, "Tidak apa-apa gugup! Buka dengan salam, hati jadi lebih tenang.")]),
    q("Kamu di panggung", "Apa pesan utama pidatomu malam ini?", &[
        ("Santri belajar, beribadah, dan bersaudara", true, "Tepuk tangan bergemuruh!"),
        ("Berani mandiri sejak kecil", true, "Para santri mengangguk setuju. Keren!"),
        ("Meneladani perjuangan K.H. Noer Alie", true, "Para ustadz tersenyum bangga.")]),
    q("Kamu di panggung", "Bagaimana kamu menutupnya?", &[
        ("Terima kasih, mohon maaf, dan salam", true, "Penutup yang santun. Semua bertepuk tangan!"),
        ("Langsung lari turun", false, "Hadirin tertawa hangat. Lain kali tutup dengan salam, ya.")]),
    d(F, "Masya Allah, luar biasa! Sehari jadi santri dan kamu sudah berani tampil. Kamu siap mondok!"),
];
pub const GUARD: &[Dlg] = &[d("Pak Satpam", "Selamat datang! Tamu dan orang tua silakan lapor dulu di sini. Pondok dijaga siang dan malam.")];
pub const GREET: [&str; 10] = [
    "Assalamu'alaikum! Santri baru, ya? Semoga betah!", "Aku dulu juga malu-malu. Sekarang temanku banyak sekali!",
    "Sudah lihat Taman Jejak Sejarah? Ada kisah K.H. Noer Alie di sana.", "Sore nanti ikut futsal, yuk!",
    "Aku sedang murajaah hafalan. Doakan lancar, ya!", "Di pondok aku jadi bisa mencuci baju sendiri.",
    "Masjid itu tempat favoritku. Adem dan tenang.", "Kalau bingung, tanya saja kakak pembimbing.",
    "Nasi uduk Mang Udin paling mantap!", "Muhadharah bikin aku berani bicara di depan orang."];
pub const HISTORY: [(&str, &str); 5] = [
    ("Anak Ujung Malang", "K.H. Noer Alie lahir pada tahun 1914 di Ujung Malang, Bekasi. Kampung itu kini kita kenal sebagai Ujungharapan. Sejak kecil beliau gemar belajar agama."),
    ("Menuntut Ilmu ke Makkah", "Pada usia muda beliau berangkat ke Makkah untuk memperdalam ilmu agama. Di sana beliau juga aktif dalam perkumpulan pelajar dan peduli pada nasib bangsanya."),
    ("Singa Karawang-Bekasi", "Pada masa revolusi 1945-1949 beliau memimpin laskar Hizbullah-Sabilillah di Bekasi melawan penjajah. Karena keberaniannya, beliau dijuluki Singa Karawang-Bekasi."),
    ("Membangun Pesantren", "Bagi beliau, berjuang juga berarti mendidik. Beliau merintis pesantren di kampungnya, yang tumbuh menjadi Attaqwa. Santri belajar di sini sampai sekarang."),
    ("Pahlawan Nasional", "K.H. Noer Alie wafat pada tahun 1992. Pada November 2006 negara menganugerahkan gelar Pahlawan Nasional kepada beliau. Kini giliran kita meneruskan perjuangannya dengan belajar."),
];
