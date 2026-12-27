<div align="center">

# GTA VI PC - Türkçe Yama

**`.exe` değiştirmeden çalışan, tamamen çevrimdışı (offline) açık kaynak GTA 6 Türkçe yaması.**

GTA VI’nın PC portlarında menüleri, görev metinlerini ve altyazıları Türkçeye çevirir.

[![Son Sürüm](https://img.shields.io/github/v/release/emretascii/gta6-tr-yama?label=S%C3%BCr%C3%BCm&color=16a34a&style=for-the-badge)](https://github.com/emretascii/gta6-tr-yama/releases/latest)
[![Kapsam](https://img.shields.io/badge/Metin-572.462%20Sat%C4%B1r%20(%25100)-2563eb?style=for-the-badge)](#kapsam)
[![Lisans](https://img.shields.io/github/license/emretascii/gta6-tr-yama?label=Lisans&style=for-the-badge)](LICENSE)<br>
[![LarpCity kurulumu](https://img.shields.io/badge/LarpCity-Kurulum-7c3aed?style=for-the-badge)](#larpcity-cnf-larp)
[![VODKA kurulumu](https://img.shields.io/badge/VODKA-Kurulum-4f46e5?style=for-the-badge)](#vodka-launcher)
[![PortWatch portları](https://img.shields.io/badge/PortWatch-Portlar-0369a1?style=for-the-badge)](#diğer-portwatch-portları)<br>
[![EXE Değişikliği](https://img.shields.io/badge/EXE%20De%C4%9Fi%C5%9Fikli%C4%9Fi-Yok-0f766e?style=for-the-badge)](#öne-çıkanlar)
[![VirusTotal v1.0.3 · 0/69 (DeepInstinct hariç)](https://img.shields.io/badge/VirusTotal%20v1.0.3-0%2F69%20%28DeepInstinct%20HAR%C4%B0%C3%87%29-16a34a?style=for-the-badge&logo=virustotal&logoColor=white)](https://www.virustotal.com/gui/file/b048f83160ef21a77c0f07d59ceb8c2de8da61d69d874c2613fef40bc3cda9b9)

<a href="https://github.com/emretascii/gta6-tr-yama/releases"><img alt="Toplam indirme sayısı" width="402" src="https://img.shields.io/endpoint?url=https%3A%2F%2Fraw.githubusercontent.com%2Femretascii%2Fgta6-tr-yama%2Frozet%2Fdownloads.json&style=for-the-badge"></a>

[**En Son Sürümü İndir (`GTA6-TR-Yama.zip`)**](https://github.com/emretascii/gta6-tr-yama/releases/latest/download/GTA6-TR-Yama.zip)

[Hızlı Kurulum](#hızlı-kurulum) · [Videolu Anlatımlar](#videolu-anlatımlar) · [Sorun Giderme](#sorun-giderme) · [Yıldız Geçmişi](#yıldız-geçmişi)

</div>

---

## Neden Var?

Türk oyuncular aylarca Rockstar'ı etiketledi, sosyal medyada ve forumlarda kampanyalar açtı, "GTA VI'ya Türkçe" diye seslerini yükseltti. Rockstar'ın cevabı: dil listesinde Türkçe yok, tek satır açıklama da yok.

Milyar dolarlık bütçeye Türkçe sığmadı; biz **572.462 satırı** sığdırdık. 28 Kasım 2026'da yayınlanan bu yama, **Türkiye'nin ilk PC GTA VI Türkçe yaması** ve aynı zamanda tamamen açık kaynak.

> Rockstar, eklemeyi unuttuysanız dert etmeyin: lisansımız MIT, dosyalar burada, sizin için de ücretsiz. 😉

---

## Öne Çıkanlar

- **Tek paket, farklı portlar.** [LarpCity](#larpcity-cnf-larp), [VODKA Launcher](#vodka-launcher) ve [diğer portlar](#diğer-portwatch-portları) için aynı ZIP’i indirin. Kullandığınız porta göre hedef klasörü seçin. [PengVIn (Linux)](#pengvin-linux) için ayrı bir ZIP var.
- **`.exe` dosyaları değişmez.** Oyun ve başlatıcı dosyalarınız olduğu gibi kalır.
- **572.462 Türkçe metin.** Yama, çevirileri bilgisayarınızdaki `.tsv` dosyalarından okur.
- **Sokak dili ve Rockstar mizahı korunur.** Argo ve diyaloglar bağlama göre çevrilir. Tuş, simge ve renk etiketleri olduğu gibi kalır.
- **Kolayca kaldırılır.** Yalnızca yamayla eklediğiniz [iki öğeyi kaldırmanız](#güncelleme-ve-kaldırma) yeterli.

---

# Hızlı Kurulum

1. Oyunu kapatın ve [GTA6-TR-Yama.zip](https://github.com/emretascii/gta6-tr-yama/releases/latest/download/GTA6-TR-Yama.zip) dosyasını indirin. ZIP’i açın.
2. **`winmm.dll` dosyasını ve `tr_yama` klasörünü birlikte** aşağıdaki tabloda gösterilen yere kopyalayın. LarpCity’yi Linux’ta kullanıyorsanız [dosya adını da değiştirin](#linux-ve-proton). PengVIn kullanıyorsanız bu ZIP yerine [PengVIn paketini](#pengvin-linux) indirin.
3. Oyunu her zamanki gibi açın. Duraklatma menüsünü açıp metinlerin Türkçe olduğunu kontrol edin.
4. **Türkçe harfler (UTF-8, isteğe bağlı).** `ğ, ş, ı, İ` harflerini görmek için `tr_yama\tr_yama.ini` dosyasında **`safe_font = 0`** yapıp oyunu yeniden başlatın. Bazı kelimelerde, özellikle büyük başlıklarda, harfler eksik veya hatalı görünebilir. Böyle bir durumda varsayılan **`safe_font = 1`** ayarına dönün. [Ayrıntılar](#türkçe-harfler-ş-ı-ğ-i̇-görünmüyorsa)

| Hangi portu kullanıyorsunuz? | Dosyaları nereye kopyalayacaksınız? |
| --- | --- |
| [LarpCity / CNF-Larp (Windows)](#larpcity-cnf-larp) | `Larp\bin` içinde `larp.exe` dosyasının yanına. |
| [Larp More Better (LMB)](#larp-more-better-lmb) | `winmm.dll` dosyasının adını `tr_yama.asi` yapıp `tr_yama` klasörüyle birlikte `larp-more-better\mods` içine. |
| [VODKA Launcher](#vodka-launcher) | **Modlar → Klasörü aç** ile açılan `mods` klasörüne. |
| [Americas Launcher](#americas-launcher) | **Modlar → Klasörler** altında kullandığınız portun mod klasörüne. |
| [VIctory, Darner, Leonida ve diğer PortWatch portları](#diğer-portwatch-portları) | [Port listesinde](#diğer-portwatch-portları) kendi sürümünüzün satırına bakın. |
| [LarpCity (Linux / Proton)](#linux-ve-proton) | `winmm.dll` dosyasının adını `tr_yama.asi` yapıp `tr_yama` klasörüyle birlikte `Larp/mods/` içine. |
| [PengVIn (Linux)](#pengvin-linux) | [Ayrı ZIP’teki](#pengvin-linux) `tr_yama` klasörünü `~/.local/share/PengVIn/mods/` içine. Sonra modu **Mods** sekmesinden açın. |

> **Doğru yerleşim** · `tr_yama` klasörünü açtığınızda doğrudan `tr_yama.ini` ve `.tsv` dosyalarını görmelisiniz. Aynı port için yamayı tek bir klasöre kurun.

<a name="kurulum-larp"></a>

### LarpCity (CNF-Larp)

Windows’ta [LarpCity](https://github.com/larpcity/larp/blob/main/docs/setup-and-quickstart.md) veya CNF-Larp kullanıyorsanız `series-x.cmd` ve `series-s.cmd` dosyalarının olduğu klasörü açın. İçindeki **`bin`** klasöründe **`larp.exe`** dosyasını bulun. ZIP’ten çıkardığınız iki öğeyi buraya kopyalayın.

```text
Larp/
├── series-s.cmd
├── series-x.cmd
└── bin/
    ├── larp.exe
    ├── winmm.dll
    └── tr_yama/
        ├── tr_yama.ini
        └── *.tsv
```

![Larp klasörünün bin dizininde tr_yama, larp.exe ve winmm.dll yan yana](https://raw.githubusercontent.com/emretascii/gta6-tr-yama/main/.github/assets/larp-bin.png)

*Yeşil satırlar yamayla eklenen iki öğeyi gösteriyor. [Klasör görselini tam boy açın](https://github.com/emretascii/gta6-tr-yama/blob/main/.github/assets/larp-bin.png).*

Her zamanki gibi `series-x.cmd` veya `series-s.cmd` ile başlatın. larp penceresinde `winmm.dll` satırında `proxy beside larp` yazıyorsa yama dosyası yüklenmiştir.

> larp’ın kendi arayüzünü de Türkçe yapmak için **F10** menüsünden Türkçeyi seçin veya `LARP_LANGUAGE=tr` ayarını kullanın. Bu ayar yalnızca larp’ın dilini değiştirir.

[▶ İBRAHİM ÖZDEMİR ile LarpCity’de yama kurulumu · 03:55](https://www.youtube.com/watch?v=8-BKHUG9byo&t=235s)

### Larp More Better (LMB)

LMB, `bin` içindeki harici `winmm.dll` dosyasını kullanmaz. Yamayı `mods` klasöründen yükleyin. Bu kurulum için yamanın **v1.0.3** veya daha yeni sürümü gerekir.

✅ **LMB 0.9.1’de kullanıcı tarafından doğrulandı.** [@Aka86-prog, #14’te](https://github.com/emretascii/gta6-tr-yama/issues/14#issuecomment-8106873087) yamanın `mods` klasöründen çalıştığını bildirdi. Dosya adı `tr_yama.dll` olarak da çalışıyor.

1. LMB klasöründe, `bin` ile aynı düzeyde `mods` klasörünü açın. Yoksa oluşturun.
2. `winmm.dll` dosyasının adını **`tr_yama.asi`** yapın ve `tr_yama` klasörüyle birlikte `mods` içine taşıyın.
3. Daha önce `bin` içine kopyaladığınız yama `winmm.dll` dosyası varsa kaldırın.

```text
larp-more-better/
├── larp-launcher.exe
├── bin/
└── mods/
    ├── tr_yama.asi
    └── tr_yama/
        ├── tr_yama.ini
        └── *.tsv
```

### VODKA Launcher

1. VODKA’da **Modlar → Yerel modlar → Klasörü aç** yolunu izleyin.
2. Açılan `mods` klasörüne `winmm.dll` dosyasını ve `tr_yama` klasörünü kopyalayın.
3. VODKA’ya dönüp **Yenile** düğmesine tıklayın. **Yerel modlar** ve **winmm.dll** seçenekleri açıkken **Oyna**’ya basın.

```text
VODKA/
├── vodka-launcher.exe
├── vodka.exe
└── mods/
    ├── winmm.dll
    └── tr_yama/
        ├── tr_yama.ini
        └── *.tsv
```

**Modlar sekmesi yoksa** [VODKA](https://github.com/skuza-oss/vodka#mods) ve [vodka-rdna](https://github.com/VGLALALA/vodka-rdna#mods) için `vodka.exe` ile aynı dizindeki `mods` klasörünü kullanın.

<table>
<tr>
<td width="50%" align="center" valign="top">
<a href="https://github.com/user-attachments/assets/df6c8d69-a768-48ce-abfb-623ff2fbb283"><img src="https://github.com/user-attachments/assets/df6c8d69-a768-48ce-abfb-623ff2fbb283" alt="VODKA’da Modlar sekmesinden Klasörü aç düğmesine gidin" width="480"></a><br>
<b>1. Modlar → Klasörü aç</b>
</td>
<td width="50%" align="center" valign="top">
<a href="https://github.com/user-attachments/assets/b9ede995-0429-4a35-a7f9-a4a43f6ac18e"><img src="https://github.com/user-attachments/assets/b9ede995-0429-4a35-a7f9-a4a43f6ac18e" alt="VODKA mods klasöründe tr_yama ve winmm.dll yan yana" width="480"></a><br>
<b>2. İki öğeyi birlikte kopyalayın</b>
</td>
</tr>
</table>

Ekran görüntülerini [#6’da](https://github.com/emretascii/gta6-tr-yama/issues/6#issuecomment-7697451100) paylaşan [@codmobiletr](https://github.com/codmobiletr)’ye teşekkürler.

[▶ BY Emirel ile VODKA’da yama kurulumu · 02:30](https://www.youtube.com/watch?v=mMItITWY0PU&t=150s)

### Americas Launcher

[Americas Launcher](https://github.com/isaac-btw/AmericasLauncher) içinde **Modlar → Klasörler** bölümünü açın. Oyunu hangi portla başlatıyorsanız o satırdaki **Mod klasörünü aç** simgesine tıklayın. Port `.dll` modlarını destekliyorsa `winmm.dll` ve `tr_yama` klasörünü buraya kopyalayın. Örneğin VODKA kullanıyorsanız VODKA satırını seçin. Port değiştirirseniz yeni portun klasörünü kontrol edin.

## Videolu Anlatımlar

Açıklamalarında bu depoya veya sürüm sayfamıza bağlantı veren içerik üreticilerine teşekkürler. 🙏

> Videolardaki port sürümleri farklı olabilir. Güncel dosyalar için [son sürümü indirin](https://github.com/emretascii/gta6-tr-yama/releases/latest). Menü veya klasör adları değiştiyse [yazılı kurulumu](#hızlı-kurulum) izleyin.

<table>
<tr>
<td align="center" width="50%" valign="top">
<a href="https://www.youtube.com/watch?v=RjWD7mM8mHk"><img src="https://img.youtube.com/vi/RjWD7mM8mHk/mqdefault.jpg" alt="KatanaXS · CNF-Larp ve Türkçe yama kurulumu" width="320"></a><br>
<a href="https://www.youtube.com/watch?v=RjWD7mM8mHk"><b>KatanaXS</b></a> · 15:11<br>
CNF-Larp ve Türkçe yama kurulumu
</td>
<td align="center" width="50%" valign="top">
<a href="https://www.youtube.com/watch?v=mMItITWY0PU"><img src="https://img.youtube.com/vi/mMItITWY0PU/mqdefault.jpg" alt="BY Emirel · VODKA v0.7.0" width="320"></a><br>
<a href="https://www.youtube.com/watch?v=mMItITWY0PU"><b>BY Emirel</b></a> · 7:06<br>
VODKA v0.7.0 · <a href="https://www.youtube.com/watch?v=mMItITWY0PU&amp;t=150s">Yama 02:30</a>
</td>
</tr>
<tr>
<td align="center" width="50%" valign="top">
<a href="https://www.youtube.com/watch?v=8-BKHUG9byo"><img src="https://img.youtube.com/vi/8-BKHUG9byo/mqdefault.jpg" alt="İBRAHİM ÖZDEMİR · LarpCity" width="320"></a><br>
<a href="https://www.youtube.com/watch?v=8-BKHUG9byo"><b>İBRAHİM ÖZDEMİR</b></a> · 8:42<br>
LarpCity · <a href="https://www.youtube.com/watch?v=8-BKHUG9byo&amp;t=235s">Yama 03:55</a>
</td>
<td align="center" width="50%" valign="top">
<a href="https://www.youtube.com/watch?v=2BpDXcpak6U"><img src="https://img.youtube.com/vi/2BpDXcpak6U/mqdefault.jpg" alt="maxyFPS · Americas Launcher ile kurulum" width="320"></a><br>
<a href="https://www.youtube.com/watch?v=2BpDXcpak6U"><b>maxyFPS</b></a> · 5:26<br>
Americas Launcher ile kurulum
</td>
</tr>
<tr>
<td align="center" width="50%" valign="top">
<a href="https://www.youtube.com/watch?v=gOOnLdFSw_Y"><img src="https://img.youtube.com/vi/gOOnLdFSw_Y/mqdefault.jpg" alt="Sercan DURDU · larp ve diğer portlar" width="320"></a><br>
<a href="https://www.youtube.com/watch?v=gOOnLdFSw_Y"><b>Sercan DURDU</b></a> · 1:41<br>
larp ve diğer portlar
</td>
<td align="center" width="50%" valign="top">
<a href="https://www.youtube.com/watch?v=ai0q8aCQVDY"><img src="https://img.youtube.com/vi/ai0q8aCQVDY/mqdefault.jpg" alt="LumexTr · VODKA ve grafik ayarları" width="320"></a><br>
<a href="https://www.youtube.com/watch?v=ai0q8aCQVDY"><b>LumexTr</b></a> · 10:01<br>
VODKA ve grafik ayarları
</td>
</tr>
<tr>
<td align="center" width="50%" valign="top">
<a href="https://www.youtube.com/watch?v=rzJdPVgTvug"><img src="https://img.youtube.com/vi/rzJdPVgTvug/mqdefault.jpg" alt="twyzz · İki dakikada Türkçe yama" width="320"></a><br>
<a href="https://www.youtube.com/watch?v=rzJdPVgTvug"><b>twyzz</b></a> · 1:54<br>
İki dakikada Türkçe yama
</td>
<td align="center" width="50%" valign="top">
<a href="https://www.youtube.com/watch?v=P10xb8ziLGk"><img src="https://img.youtube.com/vi/P10xb8ziLGk/mqdefault.jpg" alt="LOCES · Bir dakikada kurulum" width="320"></a><br>
<a href="https://www.youtube.com/watch?v=P10xb8ziLGk"><b>LOCES</b></a> · 0:59<br>
Bir dakikada kurulum
</td>
</tr>
</table>

---

### Diğer PortWatch portları

[PortWatch VI](https://portwatch-vi.xyz/) üzerinden farklı bir port seçtiyseniz yine aynı ZIP’i kullanın. Bazı portlar modları özel bir klasörden, bazıları da oyunu çalıştıran `.exe` dosyasının yanından yükler.

> Bu liste portların mod yükleme yollarını gösterir. Her sürümde oyun içi uyumluluk doğrulanmadı. Windows’ta `%LOCALAPPDATA%` ile başlayan yolları Dosya Gezgini’nin adres çubuğuna yapıştırabilirsiniz.

| Port | `winmm.dll` ve `tr_yama` için hedef |
| --- | --- |
| [vodka-rdna](https://github.com/VGLALALA/vodka-rdna#mods), [RadeonVI](https://github.com/Andbal23/RadeonVI) | `vodka.exe` yanındaki `mods` klasörü. |
| [Darner](https://git.gtahub.st/TrustNo1/Darner/src/branch/main/docs/controls-and-input.md) | `%LOCALAPPDATA%\darner\mods` |
| VIctory, [kilo-nvidia](https://github.com/Kiloutre/kilo-nvidia) | `victory.exe` ile aynı klasör. |
| [VIctory-xmem](https://github.com/lobomfz/VIctory-xmem) | `run.sh` ile başlatıyorsanız `local/mods/`. `VICTORY_MODS_DIR` ayarlıysa orada belirtilen klasör. |
| [Leonida / Mandy](https://github.com/emretascii/gta6-tr-yama/issues/1#issuecomment-7469242919) | `leonida.exe` ile aynı klasör. Bu portta sonuç henüz doğrulanmadı. |
| [Project ReVIve / VictoryX](https://github.com/VictoryX-dev/Revive) | **Mods → Open mods folder**. Kopyaladıktan sonra `winmm.dll` etkin olmalı. |
| [MiniXS / MiniVI](https://github.com/Androtim/MiniXS) | `MiniXS.exe` yanındaki `mods` klasörü. |
| [DarlingLucia](https://github.com/Praisser/DarlingLucia) | Başlatıcının veri klasöründeki `Mods` klasörü. Yerel modları etkinleştirin. |
| [Ravana](https://github.com/iamsandakelum/ravana#mods) | `ravana.exe` yanındaki `mods` klasörü. |
| [miamiVice](https://github.com/arshiatxd/miamiVice) | `%LOCALAPPDATA%\miamivice\mods` |
| [nocx](https://github.com/wtalal7025/nocx) | `%LOCALAPPDATA%\nocx\mods` |
| [Palmline](https://github.com/DismalWraps/Palmline), [Hyperport](https://github.com/mr-zetra/hyperport) | `palmline.exe` veya `Hyperport.exe` yanındaki `mods` klasörü. |
| [ctavi](https://github.com/hacktymusprime/ctavi) | `%LOCALAPPDATA%\ctavi\mods` |
| [Omega-VI](https://github.com/NitricAcidDev/Omega-VI) | `%LOCALAPPDATA%\Omega\darner\mods` |
| [VI-AIO](https://github.com/elaaabozak/VI-AIO) | `Content\mods`. Tek oyunculu modda **Settings → Mods** seçeneğini açın. |
| [Smoothlarp](https://github.com/a76374915-coder/smoothlarp), [larp-amd](https://github.com/iceboerg00/larp-amd), [larp-amd-rdna1](https://github.com/my-git-mirrors/larp-amd-rdna1), [larp-amd-rx6000-21x9-custom](https://github.com/Jarvis-69/larp-amd-rx6000-21x9-custom), [ProjectMattia](https://github.com/wehatemattia/ProjectMattia), [K0rruptt](https://github.com/Korruptt-cd/K0rruptt) | `bin\larp.exe` bulunan paketlerde [larp adımlarını](#larpcity-cnf-larp) izleyin. |
| [AMER](https://github.com/MorizBrasco/amer) | Ana klasörde, `bin` ile aynı düzeydeki `mods` klasörü. `winmm.dll` dosyasının adını **`tr_yama.dll`** yapın: RTX 30/20 kartlarda AMER’in kurduğu MFG Unlocker da `winmm.dll` adını kullanıyor. Bu çözüm henüz denenmedi. |
| [Tequila](https://github.com/recompdev/tequila) | `tequila.exe` yanındaki `mods` klasörü (`native` klasörü değil). `winmm.dll` dosyasının adını **`tr_yama.dll`** yapın. Yamanın **v1.0.3** veya daha yeni sürümü gerekir. ✅ Tequila 0.7.1’de [kullanıcı tarafından doğrulandı](https://github.com/emretascii/gta6-tr-yama/issues/14#issuecomment-8107271755). |
| [clancy-larp](https://github.com/ka1qux/clancy-larp), [Flint-VI](https://github.com/VexFlint/Flint-VI), [vcrr](https://github.com/sh4rron/vcrr) | Sırasıyla `clancy.exe`, `flint-vi.exe` veya `vcrr.exe` ile aynı klasör. |
| [Kestrel](https://github.com/AGVibecoder/Kestrel), [kestrel-next](https://github.com/niansi12580/kestrel-next), [thanos-larp](https://github.com/LovelyCrybaby/thanos-larp), [DelusionFix](https://github.com/DelusionalWizard/DelusionFix), [LimberDev](https://github.com/rxmanocontact-del/LimberDev-main), [VIvid-8GB](https://github.com/Awakelol/VIvid-8GB), [vigilante](https://github.com/vi-gilante/vigilante), [Port.live](https://github.com/t11248729-crypto/Port.live) | Portun ana klasöründe, `bin` ile aynı düzeydeki `mods` klasörü. |

<details>
<summary><b>Portunuzu tabloda bulamadınız mı?</b> · JustCity, Gimmzy, larp-xmem ve diğerleri</summary>

15 Aralık 2026 itibarıyla [PortWatch listesindeki](https://portwatch-vi.xyz/data/community.json) şu portlar için yama klasörünü doğrulayamadık.

- victory-bogdy, victory-sauque1, victory-rx580, VIctory-SandBar
- JustCity, Gimmzy, larp-xmem, sixmoon2, fatality
- GTA-VI-PORT-LATOR, port-gellhorn, bandaid, Boxon, yotikz

Kullandığınız sürümün kurulum rehberinde `.dll` modlarının nasıl yüklendiğine bakın. Bir mod klasörü belirtilmişse `winmm.dll` ve `tr_yama` klasörünü birlikte oraya kopyalayın. Oyunu yeniden başlatıp `tr_yama` içinde `tr_yama.log` dosyasını arayın. Portun kendi mod menüsünün olması, harici DLL dosyalarını yükleyebildiği anlamına gelmez.

Emin olamazsanız [port adını, sürümünü ve depo bağlantısını paylaşın](https://github.com/emretascii/gta6-tr-yama/issues/new). Kurulum sizde çalıştıysa kullandığınız klasörü de yazabilirsiniz.

</details>

### Linux ve Proton

✅ **Kullanıcı tarafından doğrulandı.** [@freek1e, #5’te](https://github.com/emretascii/gta6-tr-yama/issues/5#issuecomment-7558958170) yamayı `mods` klasörüne `.asi` olarak kurduğunda çalıştığını bildirdi.

LarpCity’yi Linux’ta Proton veya Wine ile çalıştırıyorsanız aynı ZIP’i kullanın.

1. `Larp` ana klasöründe, `bin` ile aynı düzeyde `mods` klasörünü açın. Yoksa oluşturun.
2. ZIP’ten çıkardığınız `winmm.dll` dosyasının adını uzantısıyla birlikte **`tr_yama.asi`** olarak değiştirin.
3. `tr_yama.asi` dosyasını ve `tr_yama` klasörünü `mods/` içine taşıyın. Daha önce Windows yöntemini denediyseniz yamanın `bin/winmm.dll` kopyasını kaldırın.
4. Oyunu yeniden başlatın. `Larp/mods/tr_yama/tr_yama.log` dosyasını kontrol edin.

```text
Larp/
├── bin/
└── mods/
    ├── tr_yama.asi
    └── tr_yama/
        ├── tr_yama.ini
        └── *.tsv
```

### PengVIn (Linux)

[**PengVIn paketini indir (`GTA6-TR-Yama-PengVIn-Linux.zip`)**](https://github.com/emretascii/gta6-tr-yama/releases/latest/download/GTA6-TR-Yama-PengVIn-Linux.zip)

🙏 **Teşekkürler [@58zara](https://github.com/58zara)!** Çevirilerimizi PengVIn’e ilk o uyarladı, bu paket de onun bulduğu yöntemi kullanıyor.

[PengVIn](https://radicle.network/nodes/iris.radicle.network/rad:z2K8fticzSEZb5PF9YDFk2GHY3V3b) yerel bir Linux portudur ve yalnızca Linux için derlenmiş `.so` modlarını yükler. Diğer portların kullandığı `winmm.dll` burada çalışmaz, adını `.asi` yapmak da bunu değiştirmez. Çeviriler iki pakette de aynıdır.

1. Oyunu kapatın. Daha önce denediyseniz `mods` klasöründeki yama `winmm.dll` veya `tr_yama.asi` dosyasını ve eski `tr_yama` klasörünü silin.
2. ZIP’i açıp içindeki `tr_yama` klasörünü `~/.local/share/PengVIn/mods/` içine kopyalayın. PengVIn’de başka bir mod klasörü seçtiyseniz oraya kopyalayın.
3. PengVIn Launcher’da **Mods** sekmesini açıp **GTA VI Türkçe Yama** modunu etkinleştirin. PengVIn yeni eklenen modları kapalı tutar.
4. Oyunu **Play with mods** ile başlatın.

```text
~/.local/share/PengVIn/mods/
└── tr_yama/
    ├── mod.toml
    ├── libtr_yama.so
    ├── tr_yama.ini
    └── *.tsv
```

> Bu paketi PengVIn’de henüz oyun içinde denemedik. Çalışırsa veya sorun çıkarsa [#13’e](https://github.com/emretascii/gta6-tr-yama/issues/13) yazın. Yama yüklenmezse nedeni **Mods** sekmesinde ve `mods/.pengvin/logs/tr_yama.log` dosyasında görünür.

Bizim paket sizde çalışmazsa [58zara’nın paketini](https://github.com/58zara/pengvin-turkce-yama/releases/latest) deneyebilirsiniz. [#9’daki bir kullanıcı](https://github.com/emretascii/gta6-tr-yama/issues/9#issuecomment-7892460600) onun çalıştığını bildirdi.

---

## Sorun giderme

### Yama çalışmıyorsa (oyun İngilizce açılıyorsa)

Önce duraklatma menüsüne veya görev metinlerine bakın. Açılıştaki **Player** yazısı profil adıdır ve İngilizce kalır.

- **Menüler de İngilizceyse** `tr_yama\tr_yama.ini` dosyasında `enabled = 1` ve `log = 1` ayarlarını kontrol edip oyunu yeniden başlatın. `tr_yama\tr_yama.log` dosyasının son satırlarında `hook installed`, `enabled=true` ve `entries=572462` ifadelerini arayın.
- **Log oluşmadıysa** klasörün içinde ikinci bir `tr_yama` klasörü kalmadığını kontrol edin. VODKA’da **Konsol** bölümüne, larp’ta `winmm.dll` satırına bakın. larp’ta `Windows' own` veya `NOT in use` yazıyorsa yamanın DLL dosyası yüklenmemiş olabilir.
- **Başka modlar da kullanıyorsanız** aynı adlı bir `winmm.dll` dosyasının üzerine yazmayın. [#2’deki kullanıcı](https://github.com/emretascii/gta6-tr-yama/issues/2#issuecomment-7459675995) ayrı bir larp kurulumunda yalnızca yamayı kullanarak sorunu çözdü.
- **Sorun sürüyorsa** [issue açarken](https://github.com/emretascii/gta6-tr-yama/issues/new) işletim sisteminizi, portun adını ve sürümünü, yamayı koyduğunuz klasörü ve varsa logun son satırlarını paylaşın. Kişisel bilgileri ve kullanıcı adınızı gizleyin.

### MFG Unlocker ile çakışma

larp’ın **MFG Unlocker** seçeneği açıkken `bin\winmm.dll` dosyası harici MFG Unlocker olarak algılanabilir. Bu durumda F10 menüsünden MFG Unlocker’ı kapatıp yeniden deneyin. Harici MFG Unlocker da `winmm.dll` kullanıyorsa iki dosyayı aynı klasörde tutamazsınız. Çözüm olarak yamanın `winmm.dll` dosyasının adını `tr_yama.dll` yapıp `tr_yama` klasörüyle birlikte ana klasördeki, `bin` ile aynı düzeydeki `mods` klasörüne koyabilirsiniz. larp bu klasördeki `.dll` modlarını da yükler. Bu çözüm henüz denenmedi.

### Türkçe harfler (ş, ı, ğ, İ) görünmüyorsa

Varsayılan `safe_font = 1` ayarı `ğ, ş, ı, İ` harflerini `g, s, i, I` olarak gösterir. Türkçe harfleri kullanmak için `tr_yama\tr_yama.ini` dosyasında **`safe_font = 0`** yapıp oyunu yeniden başlatın. Bazı büyük başlıklarda harfler eksik görünürse ayarı tekrar `1` yapabilirsiniz. [Ayrıntılar (#3)](https://github.com/emretascii/gta6-tr-yama/issues/3#issuecomment-7469244232)

### Windows Defender uyarı verirse

Windows Güvenliği’nde [Koruma geçmişini](https://support.microsoft.com/tr-tr/windows/security/windows-security/protection-history-in-the-windows-security-app) açıp hangi dosyanın işaretlendiğini kontrol edin. Kaynağından emin değilseniz dosyayı karantinada bırakın.

[v1.0.3 paketindeki](https://github.com/emretascii/gta6-tr-yama/releases/tag/v1.0.3) `winmm.dll` dosyasının SHA-256 değerini PowerShell’de `Get-FileHash .\winmm.dll -Algorithm SHA256` ile karşılaştırabilirsiniz.

```text
B048F83160EF21A77C0F07D59CEB8C2DE8DA61D69D874C2613FEF40BC3CDA9B9
```

Rozetteki **0/69**, bu dosyanın 22 Aralık 2026 tarihli VirusTotal taramasında DeepInstinct dışındaki 69 motorun sonucudur. Dosyayı yalnızca DeepInstinct’in yapay zekâ tabanlı taraması işaretliyor (toplam sonuç 1/70); aynı motor v1.0.1’in DLL’ini de işaretliyor. Microsoft dahil diğer motorlar temiz. [Güncel VirusTotal raporunu açın](https://www.virustotal.com/gui/file/b048f83160ef21a77c0f07d59ceb8c2de8da61d69d874c2613fef40bc3cda9b9).

[Kaynaktan derleme](#kaynaktan-derleme)

### Güncelleme ve kaldırma

- **Portu güncellerken** aynı klasörü kullanıyorsanız yama dosyalarının yerinde olup olmadığını kontrol edin. Örneğin larp’ın **UPDATE** paketiyle dosyalar genellikle yerinde kalır. **FULL** paketi yeni bir klasöre açtıysanız yamayı yeni klasöre kurun.
- **Yamayı güncellerken** özel ayarlarınız varsa `tr_yama.ini` dosyanızı yedekleyin ve yeni paketin [sürüm notlarını](https://github.com/emretascii/gta6-tr-yama/releases/latest) izleyin.
- **Kaldırmak için** oyunu kapatıp yalnızca yamayla eklediğiniz `winmm.dll` dosyasını (LarpCity Linux’ta `tr_yama.asi`) ve `tr_yama` klasörünü kaldırın. Diğer modları ve `mods` klasörünü koruyun.

---

## Kapsam

Oyundaki **2.347 İngilizce metin tablosundan** çevrilebilir **572.462 kayıt** Türkçeye aktarıldı. Geriye kalan 6.996 kayıt boş satırlardan, yalnızca sayı veya sembol içeren ifadelerden ve 44 sosyal medya kullanıcı adından oluşuyor.

| Dosya | Satır (Hash) | İçerik | Durum |
| :--- | :---: | :--- | :---: |
| `01_ui_prompts.tsv` | **23.955** | Ana menü, duraklatma menüsü, ayarlar, HUD, tuş ipuçları, harita ve arayüz | %100 |
| `02_gameplay_messages.tsv` | **10.709** | Oynanış yönlendirmeleri, bildirimler, telefon mesajları, silah/araç açıklamaları | %100 |
| `03_world_articles.tsv` | **1.368** | Oyun içi haberler, internet siteleri, broşürler ve uzun makaleler | %100 |
| `04_missions_gameplay.tsv` | **8.245** | 242 görev hedefi, başarısızlık mesajları, görev içi HUD ve mini oyun altyazıları | %100 |
| `05_world_items_social.tsv` | **34.562** | Kıyafet, saç, eşya, dükkân, araç, diyalog seçimleri ve sosyal medya metinleri | %100 |
| `06_story_subtitles.tsv` | **249.731** | Ana hikâye ara sahne ve görev içi konuşma altyazıları (`story000.rpf` tamamı) | %100 |
| `07_ped_dialogue.tsv` | **243.892** | Polis telsizleri, çeteler ve tüm sokak/NPC çevre konuşma altyazıları (`data.rpf` tamamı) | %100 |

> Yama `game_scarlett_master.exe` **v1.0.2.1** sürümünü hedefler. Başka bir sürümde beklenen kod eşleşmezse yama etkinleşmez.

---

## Ayarlar (`tr_yama/tr_yama.ini`)

| Ayar | Varsayılan | Açıklama |
| :--- | :---: | :--- |
| `enabled` | `1` | Yamayı açar (`1`) veya kapatır (`0`). |
| `safe_font` | `1` | `1` ile `ğ, ş, ı, İ` yerine `g, s, i, I` görünür. `0` ile [Türkçe harfleri](#türkçe-harfler-ş-ı-ğ-i̇-görünmüyorsa) kullanırsınız. |
| `log` | `1` | Çalışma durumunu `tr_yama/tr_yama.log` dosyasına yazar. PengVIn’de kayıt `mods/.pengvin/logs/tr_yama.log` dosyasındadır. |
| `dump_banks` | `0` | *Geliştiriciler için:* `1` yapıldığında belleğe yüklenen yeni metin bankalarını `tr_yama/dump_en.tsv` dosyasına döker. PengVIn’de çalışmaz. |

---

<a name="yıldız-geçmişi"></a>

[![GitHub yıldızlarının tarihe göre artışı](https://api.star-history.com/svg?repos=emretascii/gta6-tr-yama&type=Date&legend=top-left)](https://star-history.com/#emretascii/gta6-tr-yama&Date)

---

<details>
<summary><b>Geliştiriciler ve Çevirmenler İçin (Derleme & Katkı)</b></summary>

### Nasıl Çalışır?
- `winmm.dll`, standart Windows `winmm.dll` kütüphanesinin 180 export'unu `%SystemRoot%\System32\winmm.dll` dosyasına yönlendiren hafif bir proxy DLL'dir (harici Rust crate bağımlılığı yoktur).
- larp, `larp.exe` yanındaki `winmm.dll` dosyasını açılışta tam yoluyla kendisi yükler (VIctory'de ise Windows, `victory.exe` başlarken yükler). `tr_yama` klasörü her zaman DLL'nin bulunduğu klasörde aranır.
- Yama, `ntdll!LdrRegisterDllNotification` ile `game_scarlett_master.exe` belleğe eşlendiği an merkezi metin veritabanı aramasını (`fwTextDatabase::FindInBank`, `+0x3758453`) yakalar ve `tr_yama/*.tsv` içindeki statik Türkçe karşılığı döndürür.
- PengVIn sürümü (`pengvin/`) aynı çeviri dosyalarını ve aynı çağrı noktasını kullanır. Kancayı PengVIn’in kendi mod arayüzü kurar.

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
# PengVIn (Linux) ZIP'i için (WSL Ubuntu ve gcc gerekir):
.\scripts\paketle-linux.ps1
```

</details>

---

## Çeviri Hakkında
Bu yama bir makine çevirisidir. Metinler Google’ın **Gemini Neon (XHigh)** modeliyle çevrildi, ardından **Claude** ile gözden geçirilip düzeltildi. Yine de hatalı veya tuhaf çeviriler olabilir. Gördüğünüz hataları Türkçe metinle ve oyunda nerede çıktığıyla birlikte [issue açarak](https://github.com/emretascii/gta6-tr-yama/issues/new) bildirebilirsiniz.

---

## Yasal Uyarı
Bu depo yalnızca açık kaynak bir proxy yükleyici ve topluluk Türkçe çeviri metinlerini içerir; hiçbir Rockstar Games ikili dosyası, `.rpf` arşivi veya telifli oyun verisi barındırmaz. Lisans: [MIT](LICENSE).
