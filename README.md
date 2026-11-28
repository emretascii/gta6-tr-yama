<div align="center">

# GTA VI — Türkçe Yama

**`.exe` değiştirmeden çalışan, tamamen çevrimdışı (offline) açık kaynak GTA VI Türkçe yaması.**

[![Son Sürüm](https://img.shields.io/github/v/release/emretascii/gta6-tr-yama?label=S%C3%BCr%C3%BCm&color=16a34a&style=for-the-badge)](https://github.com/emretascii/gta6-tr-yama/releases/latest)
[![Kapsam](https://img.shields.io/badge/Metin-572.462%20Sat%C4%B1r%20(%25100)-2563eb?style=for-the-badge)](#kapsam)
[![EXE Değişikliği](https://img.shields.io/badge/EXE%20De%C4%9Fi%C5%9Fikli%C4%9Fi-Yok-0f766e?style=for-the-badge)](#kurulum)
[![Lisans](https://img.shields.io/github/license/emretascii/gta6-tr-yama?label=Lisans&style=for-the-badge)](LICENSE)

[**En Son Sürümü İndir (`GTA6-TR-Yama.zip`)**](https://github.com/emretascii/gta6-tr-yama/releases/latest)

</div>

---

## Öne Çıkanlar

- **Sıfır `.exe` değişikliği:** `victory.exe` veya `game_scarlett_master.exe` dosyalarına dokunmaz; tüm VIctory sürümleriyle (NVIDIA, AMD, Belobug ve gelecek güncellemeler) uyumludur.
- **Tamamen çevrimdışı:** İnternet bağlantısı veya oto-çeviri kullanmaz; tüm çeviriler yereldeki `.tsv` dosyalarından anında yüklenir, FPS kaybı oluşturmaz.
- **Doğal ve sansürsüz yerelleştirme:** Sokak dili, argo ve Rockstar mizahı bağlama uygun, yumuşatılmadan çevrilmiştir; tüm oyun içi tuş/ikon/renk etiketleri (`~INPUT_...~`, `~BLIP_...~`) birebir korunur.
- **Tek tıkla kaldırılır:** Hiçbir orijinal oyun dosyasının üzerine yazmaz.

---

## Kurulum

1. [**Releases**](https://github.com/emretascii/gta6-tr-yama/releases/latest) sayfasından `GTA6-TR-Yama.zip` dosyasını indirin.
2. ZIP içindeki **`winmm.dll`** dosyasını ve **`tr_yama`** klasörünü doğrudan **GTA VI oyun klasörüne** (`victory.exe` dosyasının yanına) atın:

```text
GTA6/
├── game_scarlett_master.exe     (değişmez)
├── victory.exe                  (değişmez)
├── winmm.dll                    ◄── BURAYA ATIN
└── tr_yama/                     ◄── BURAYA ATIN
    ├── tr_yama.ini
    ├── 01_ui_prompts.tsv
    ├── 02_gameplay_messages.tsv
    ├── 03_world_articles.tsv
    ├── 04_missions_gameplay.tsv
    ├── 05_world_items_social.tsv
    ├── 06_story_subtitles.tsv
    └── 07_ped_dialogue.tsv
```

3. Oyunu her zamanki gibi `victory.exe` üzerinden açın.

### Kaldırma
Oyun klasöründen **`winmm.dll`** dosyasını ve **`tr_yama`** klasörünü silmeniz yeterlidir.

---

## Kapsam

Oyundaki tüm `.rpf` arşivlerinden çıkarılan **2.347** İngilizce metin tablosunun tamamındaki **%100** çevrilebilir metinler — toplam **572.462** aktif Türkçe satır (hash) *(çevrilmeyen kalan 6.996 kayıt yalnızca boş satırlar, `10` / `???` / `+50%` gibi saf sayı-semboller ve 44 sosyal medya kullanıcı adıdır)*:

| Dosya | Satır (Hash) | İçerik | Durum |
| :--- | :---: | :--- | :---: |
| `01_ui_prompts.tsv` | **23.955** | Ana menü, duraklatma menüsü, ayarlar, HUD, tuş ipuçları, harita ve arayüz | %100 |
| `02_gameplay_messages.tsv` | **10.709** | Oynanış yönlendirmeleri, bildirimler, telefon mesajları, silah/araç açıklamaları | %100 |
| `03_world_articles.tsv` | **1.368** | Oyun içi haberler, internet siteleri, broşürler ve uzun makaleler | %100 |
| `04_missions_gameplay.tsv` | **8.245** | 242 görev hedefi, başarısızlık mesajları, görev içi HUD ve mini oyun altyazıları | %100 |
| `05_world_items_social.tsv` | **34.562** | Kıyafet, saç, eşya, dükkân, araç, diyalog seçimleri ve sosyal medya metinleri | %100 |
| `06_story_subtitles.tsv` | **249.731** | Ana hikâye ara sahne ve görev içi konuşma altyazıları (`story000.rpf` tamamı) | %100 |
| `07_ped_dialogue.tsv` | **243.892** | Polis telsizleri, çeteler ve tüm sokak/NPC çevre konuşma altyazıları (`data.rpf` tamamı) | %100 |

> **Hedef Sürüm:** `game_scarlett_master.exe` **v1.0.2.1** (Xbox Series / VIctory). Farklı bir derlemede dosya imzası eşleşmezse yükleyici kendini sessizce devre dışı bırakır ve oyunun çökmesini önler.

---

## Ayarlar (`tr_yama/tr_yama.ini`)

| Ayar | Varsayılan | Açıklama |
| :--- | :---: | :--- |
| `enabled` | `1` | Yamayı açar (`1`) veya kapatır (`0`). |
| `safe_font` | `1` | `1`: EFIGS fontunda kutu çıkabilen `ğ, ş, ı, İ` harflerini güvenli karşılığına çevirir (`ç, ö, ü` korunur). `0`: Ham UTF-8 kullanır. |
| `log` | `1` | Çalışma durumunu `tr_yama/tr_yama.log` dosyasına yazar. |
| `dump_banks` | `0` | *Geliştiriciler için:* `1` yapıldığında belleğe yüklenen yeni metin bankalarını `tr_yama/dump_en.tsv` dosyasına döker. |

---

<details>
<summary><b>Geliştiriciler ve Çevirmenler İçin (Derleme & Katkı)</b></summary>

### Nasıl Çalışır?
- `winmm.dll`, standart Windows `winmm.dll` kütüphanesinin 180 export'unu `%SystemRoot%\System32\winmm.dll` dosyasına yönlendiren hafif bir proxy DLL'dir (harici Rust crate bağımlılığı yoktur).
- `ntdll!LdrRegisterDllNotification` ile oyun görüntüsü belleğe eşlendiği an merkezi metin veritabanı aramasını (`fwTextDatabase::FindInBank`, `+0x3758453`) yakalar ve `tr_yama/*.tsv` içindeki statik Türkçe karşılığı döndürür.

### Çeviri Formatı
`tr_yama/` klasöründeki tüm `.tsv` dosyaları UTF-8 olarak alfabetik sırayla yüklenir (`dump_en.tsv` otomatik atlanır):
- 2 sütun: `HASH_HEX <TAB> TÜRKÇE`
- 3 sütun: `HASH_HEX <TAB> İNGİLİZCE <TAB> TÜRKÇE` *(3. sütun boşsa satır atlanır)*

### Kaynaktan Derleme
```powershell
cargo test
cargo build --release
# Dağıtım ZIP'i oluşturmak için:
.\scripts\paketle.ps1
```

</details>

---

## Yasal Uyarı
Bu depo yalnızca açık kaynak bir proxy yükleyici ve topluluk Türkçe çeviri metinlerini içerir; hiçbir Rockstar Games ikili dosyası, `.rpf` arşivi veya telifli oyun verisi barındırmaz. Lisans: [MIT](LICENSE).
