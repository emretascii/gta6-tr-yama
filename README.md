<div align="center">

# GTA VI — Türkçe Yama

### 🆕 [larp (CNF-Larp) desteği eklendi!](#kurulum-larp)

**`.exe` değiştirmeden çalışan, tamamen çevrimdışı (offline) açık kaynak GTA VI Türkçe yaması.**

[![Son Sürüm](https://img.shields.io/github/v/release/emretascii/gta6-tr-yama?label=S%C3%BCr%C3%BCm&color=16a34a&style=for-the-badge)](https://github.com/emretascii/gta6-tr-yama/releases/latest)
[![Kapsam](https://img.shields.io/badge/Metin-572.462%20Sat%C4%B1r%20(%25100)-2563eb?style=for-the-badge)](#kapsam)
[![larp](https://img.shields.io/badge/larp-v1.1%20%2F%20v1.2%20Uyumlu-7c3aed?style=for-the-badge)](#kurulum-larp)
[![EXE Değişikliği](https://img.shields.io/badge/EXE%20De%C4%9Fi%C5%9Fikli%C4%9Fi-Yok-0f766e?style=for-the-badge)](#kurulum-larp)
[![Lisans](https://img.shields.io/github/license/emretascii/gta6-tr-yama?label=Lisans&style=for-the-badge)](LICENSE)
[![VirusTotal](https://img.shields.io/badge/VirusTotal-0%2F56%20Temiz-16a34a?style=for-the-badge&logo=virustotal&logoColor=white)](https://www.virustotal.com/gui/file/2c89921ae7e274fd91e3fdef825eb602f83a7873de9d7a5ac4590eba2a8a870d)

[**En Son Sürümü İndir (`GTA6-TR-Yama.zip`)**](https://github.com/emretascii/gta6-tr-yama/releases/latest)

</div>

---

## Neden Var?

Türk oyuncular aylarca Rockstar'ı etiketledi, sosyal medyada ve forumlarda kampanyalar açtı, "GTA VI'ya Türkçe" diye seslerini yükseltti. Rockstar'ın cevabı: dil listesinde Türkçe yok, tek satır açıklama da yok.

Milyar dolarlık bütçeye Türkçe sığmadı; biz **572.462 satırı** sığdırdık. 28 Kasım 2026'da yayınlanan bu yama, **Türkiye'nin ilk PC GTA VI Türkçe yaması** ve aynı zamanda tamamen açık kaynak.

> Rockstar, eklemeyi unuttuysanız dert etmeyin: lisansımız MIT, dosyalar burada, sizin için de ücretsiz. 😉

---

## Öne Çıkanlar

- **larp ile hazır:** [larp](https://github.com/gamingwithhomie/larp/releases/latest) (CNF-Larp), `bin` klasöründeki `winmm.dll` dosyasını açılışta kendisi yükler. Yamayı bir kez kurarsınız, larp güncellemelerinde yerinde kalır.
- **Sıfır `.exe` değişikliği:** `larp.exe`, `game_scarlett_master.exe` veya `victory.exe` dosyalarına dokunmaz.
- **Tamamen çevrimdışı:** İnternet bağlantısı veya oto-çeviri kullanmaz; tüm çeviriler yereldeki `.tsv` dosyalarından anında yüklenir, FPS kaybı oluşturmaz.
- **Doğal ve sansürsüz yerelleştirme:** Sokak dili, argo ve Rockstar mizahı bağlama uygun, yumuşatılmadan çevrilmiştir; tüm oyun içi tuş/ikon/renk etiketleri (`~INPUT_...~`, `~BLIP_...~`) birebir korunur.
- **Kolayca kaldırılır:** Hiçbir orijinal dosyanın üzerine yazmaz.

---

## Kurulum (larp)

1. [**Releases**](https://github.com/emretascii/gta6-tr-yama/releases/latest) sayfasından `GTA6-TR-Yama.zip` dosyasını indirin.
2. ZIP içindeki **`winmm.dll`** dosyasını ve **`tr_yama`** klasörünü larp'ın **`bin`** klasörüne, **`larp.exe` dosyasının yanına** atın. Oyun klasörüne (`game_scarlett_master.exe` yanına) değil:

```text
Larp/
├── configure.cmd
├── series-s.cmd
├── series-x.cmd
└── bin/
    ├── larp.exe                 (değişmez)
    ├── dlss/  fsr/  shader-replace/ ...
    ├── winmm.dll                ◄── BURAYA ATIN
    └── tr_yama/                 ◄── BURAYA ATIN
        ├── tr_yama.ini
        ├── 01_ui_prompts.tsv
        ├── 02_gameplay_messages.tsv
        ├── 03_world_articles.tsv
        ├── 04_missions_gameplay.tsv
        ├── 05_world_items_social.tsv
        ├── 06_story_subtitles.tsv
        └── 07_ped_dialogue.tsv
```

3. Oyunu her zamanki gibi `series-x.cmd` veya `series-s.cmd` ile açın.

**Çalıştığını nasıl anlarım?**
- larp penceresinde şu satır görünür: `mods           winmm.dll: ...\Larp\bin\winmm.dll (proxy beside larp, loaded now)`
- `bin\tr_yama\tr_yama.log` dosyasında `hook installed` ve `active | ... entries=572462` satırları yazar.

> **İpucu:** larp'ın kendi menüsü de Türkçe. Oyunda **F10** menüsünden dili Türkçe yapabilir ya da `LARP_LANGUAGE=tr` ortam değişkenini kullanabilirsiniz.

### larp'ı güncellerken
- larp'ı **UPDATE** paketini mevcut `Larp` klasörünün üstüne açarak güncellerseniz `winmm.dll` ve `tr_yama` yerinde kalır, bir şey yapmanız gerekmez.
- larp'ı **FULL** paketle yeni bir klasöre kurarsanız bu iki öğeyi yeni klasörün `bin` klasörüne yeniden kopyalayın.

### MFG Unlocker ile çakışma
- larp'ın **MFG Unlocker** seçeneği (F10 menüsü veya `LARP_MFG_UNLOCKER=1`) açıksa larp, `bin` klasöründeki `winmm.dll` dosyasını harici MFG Unlocker sanar ve RTX 40/50 için yerleşik kilit açıcısını kullanmaz. Yama kuruluyken bu seçeneği kapalı tutun.
- Kendi `winmm.dll` dosyasıyla gelen harici MFG Unlocker (`mfg` klasörü) kullanıyorsanız larp yamanın `winmm.dll` dosyasını yüklemez, yani ikisi aynı anda çalışmaz.

### Yama çalışmıyorsa (oyun İngilizce açılıyorsa)
- larp penceresindeki `winmm.dll` satırına bakın. `proxy beside larp` yerine `Windows' own`, `NOT in use` veya `MFG Unlocker` yazıyorsa yamanın DLL'i yüklenmemiştir.
- Başka başlatıcılardan (VIctory, Darner vb.) kalan dosyaları, larp'ın `mfg` klasöründeki `winmm.dll`'yi ve başka mod yükleyicileri kaldırın; larp'ı temiz kurup yamayı yalnızca `Larp\bin` klasörüne atın.
- `bin\tr_yama\tr_yama.ini` içinde `enabled = 1` olduğundan emin olun.
- `bin\tr_yama\tr_yama.log` hiç oluşmuyorsa DLL hiç yüklenmemiştir: Windows Defender karantinasına bakın ([aşağıda](#windows-defender-trojan-diyorsa-yanlış-alarm)).
- Açılış ekranının sağ altındaki **"Player"** yazısı oyuncu profil adıdır, çevrilmez. Yamanın çalışıp çalışmadığını menülerden ve oyun içinden kontrol edin.

### Türkçe harfler (ş, ı, ğ, İ) görünmüyorsa
- `safe_font = 1` iken yama bu harfleri **bilerek** `s, i, g, I` olarak yazar. Gerçek Türkçe harfler için `bin\tr_yama\tr_yama.ini` içinde **`safe_font = 0`** yapın: menüler, altyazılar ve HUD Türkçe harfleri gösterir.
- Oyunun tam ekran büyük başlık fontunda (ör. "BAŞARISIZ", "YAKALANDIN") Türkçe harfler yoktur; bu yazılarda o harfler kaybolur. Font dosyalarını değiştirmek Rockstar verisi dağıtmak demek olduğu için yama fonta dokunmaz.

### Diğer başlatıcılar (VIctory, Leonida)
Dosyaları her zaman **oyunu çalıştıran programın** yanına koyun, ayrı bir başlatıcı (launcher) uygulamasının klasörüne değil:
- **VIctory:** `victory.exe` dosyasının yanına; oyunu `victory.exe` üzerinden açın.
- **Leonida (Mandy):** `leonida.exe` dosyasının yanına. `leonida.exe` de `winmm.dll` dosyasını kendisi yükler ve oyunu Windows'un yükleyicisiyle açar; yine de Leonida'da biz denemedik, `tr_yama.log` oluşmuyorsa issue açın.

### Kaldırma
Yamayı attığınız klasörden (larp'ta `Larp\bin`) **`winmm.dll`** dosyasını ve **`tr_yama`** klasörünü silmeniz yeterlidir.

### Windows Defender "Trojan" diyorsa (yanlış alarm)

Oyun açılırken Windows Defender `winmm.dll` dosyasını **`Trojan:Win32/Bearfoos.B!ml`** adıyla karantinaya alabilir. Bu bir **yanlış pozitiftir**:

- Sondaki **`!ml`**, tespitin bilinen bir virüs imzasından değil, makine öğrenmesi *tahmininden* geldiğini gösterir. Yama, kendini Windows'un `winmm.dll` dosyası gibi tanıtıp oyunun metin fonksiyonuna kanca attığı için bu tahmine takılıyor; hile ve mod yükleyicilerin çoğu aynı sebeple işaretlenir.
- **VirusTotal: 0/56**: Microsoft dahil hiçbir antivirüs motoru dosyayı zararlı bulmuyor: [tarama sonucu](https://www.virustotal.com/gui/file/2c89921ae7e274fd91e3fdef825eb602f83a7873de9d7a5ac4590eba2a8a870d).
- Kaynak kodun tamamı bu depoda; isterseniz [kendiniz derleyin](#kaynaktan-derleme). İndirdiğiniz dosyanın bizimkiyle aynı olduğunu PowerShell'de `Get-FileHash winmm.dll` ile kontrol edebilirsiniz:
  `2C89921AE7E274FD91E3FDEF825EB602F83A7873DE9D7A5AC4590EBA2A8A870D`

**Çözüm:** Windows Güvenliği → Virüs ve tehdit koruması → Koruma geçmişi → ilgili kayıt → **Cihazda izin ver**. Ya da yönetici olarak açtığınız PowerShell'de yalnızca bu dosyayı hariç tutun (yolu kendi larp klasörünüze göre değiştirin):

```powershell
Add-MpPreference -ExclusionPath "C:\Oyunlar\Larp\bin\winmm.dll"
```

> Tüm klasörü değil, yalnızca `winmm.dll` dosyasını hariç tutun.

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

> **Hedef Sürüm:** `game_scarlett_master.exe` **v1.0.2.1** (Xbox Series; larp ve VIctory). Farklı bir derlemede dosya imzası eşleşmezse yükleyici kendini sessizce devre dışı bırakır ve oyunun çökmesini önler.

---

## Ayarlar (`tr_yama/tr_yama.ini`)

| Ayar | Varsayılan | Açıklama |
| :--- | :---: | :--- |
| `enabled` | `1` | Yamayı açar (`1`) veya kapatır (`0`). |
| `safe_font` | `1` | `1`: `ğ, ş, ı, İ` harflerini `g, s, i, I` olarak yazar (`ç, ö, ü` korunur). `0`: Gerçek Türkçe harfler; menü, altyazı ve HUD'da sorunsuz görünür, **önerilen budur** ([ayrıntı](#türkçe-harfler-ş-ı-ğ-i̇-görünmüyorsa)). |
| `log` | `1` | Çalışma durumunu `tr_yama/tr_yama.log` dosyasına yazar. |
| `dump_banks` | `0` | *Geliştiriciler için:* `1` yapıldığında belleğe yüklenen yeni metin bankalarını `tr_yama/dump_en.tsv` dosyasına döker. |

---

<details>
<summary><b>Geliştiriciler ve Çevirmenler İçin (Derleme & Katkı)</b></summary>

### Nasıl Çalışır?
- `winmm.dll`, standart Windows `winmm.dll` kütüphanesinin 180 export'unu `%SystemRoot%\System32\winmm.dll` dosyasına yönlendiren hafif bir proxy DLL'dir (harici Rust crate bağımlılığı yoktur).
- larp, `larp.exe` yanındaki `winmm.dll` dosyasını açılışta tam yoluyla kendisi yükler (VIctory'de ise Windows, `victory.exe` başlarken yükler). `tr_yama` klasörü her zaman DLL'nin bulunduğu klasörde aranır.
- Yama, `ntdll!LdrRegisterDllNotification` ile `game_scarlett_master.exe` belleğe eşlendiği an merkezi metin veritabanı aramasını (`fwTextDatabase::FindInBank`, `+0x3758453`) yakalar ve `tr_yama/*.tsv` içindeki statik Türkçe karşılığı döndürür.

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
