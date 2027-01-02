<p align="center">
  <img src="https://raw.githubusercontent.com/emretascii/gta6-tr-yama/main/.github/assets/ust-gorsel.png" width="100%" alt="GTA VI PC Türkçe Yama. Türkiye'nin ilk GTA VI PC Türkçe yaması, 28 Kasım 2026. 572.462 satır.">
</p>

<p align="center">
  <a href="https://github.com/emretascii/gta6-tr-yama/releases/latest"><img src="https://img.shields.io/github/v/release/emretascii/gta6-tr-yama?label=S%C3%BCr%C3%BCm&amp;color=16a34a&amp;style=for-the-badge" alt="Son sürüm"></a>
  <a href="#kapsam"><img src="https://img.shields.io/badge/MET%C4%B0N-572.462%20Sat%C4%B1r%20(%25100)-2563eb?style=for-the-badge" alt="572.462 satır, metnin %100’ü"></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/emretascii/gta6-tr-yama?label=L%C4%B0SANS&amp;style=for-the-badge" alt="MIT lisansı"></a><br>
  <a href="#larpcity-cnf-larp"><img src="https://img.shields.io/badge/LarpCity-Kurulum-7c3aed?style=for-the-badge" alt="LarpCity kurulumu"></a>
  <a href="#vodka-launcher"><img src="https://img.shields.io/badge/VODKA-Kurulum-4f46e5?style=for-the-badge" alt="VODKA kurulumu"></a>
  <a href="#diğer-portwatch-portları"><img src="https://img.shields.io/badge/PortWatch-Portlar-0369a1?style=for-the-badge" alt="PortWatch portları"></a><br>
  <a href="#kaynaktan-derleme"><img src="https://img.shields.io/badge/EXE%20DE%C4%9E%C4%B0%C5%9E%C4%B0KL%C4%B0%C4%9E%C4%B0-Yok-0f766e?style=for-the-badge" alt="EXE değişikliği yok"></a>
  <a href="https://www.virustotal.com/gui/file/2dab3f36a8a9dc46826a65d79deac7674af991b580da28d1cbde6ba30784fd26"><img src="https://img.shields.io/badge/VirusTotal%20v1.0.5-1%2F69-ca8a04?style=for-the-badge&amp;logo=virustotal&amp;logoColor=white" alt="VirusTotal v1.0.5 · 1/69"></a>
</p>

<p align="center">
  <a href="https://github.com/emretascii/gta6-tr-yama/releases/latest/download/GTA6-TR-Yama.zip"><img width="444" src="https://raw.githubusercontent.com/emretascii/gta6-tr-yama/main/.github/assets/indir.png" alt="Yamayı indirin (GTA6-TR-Yama.zip)"></a>
  <a href="https://github.com/emretascii/gta6-tr-yama/releases"><img width="444" src="https://img.shields.io/endpoint?url=https%3A%2F%2Fraw.githubusercontent.com%2Femretascii%2Fgta6-tr-yama%2Frozet%2Fdownloads.json&amp;style=for-the-badge&amp;labelColor=192948&amp;color=086e70" alt="Tüm sürümlerin toplam indirme sayısı"></a>
</p>

<p align="center">
  <b>GTA 6 PC’de menüler, görevler, altyazılar, telefon ve oyun içi internet Türkçe.</b><br>
  Yama ücretsiz ve açık kaynaklıdır. İnternetsiz çalışır, oyun dosyalarını değiştirmez. <a href="#çeviri-hakkında">Makine çevirisidir.</a>
</p>

<p align="center">
  <b><a href="#hızlı-kurulum">Kurulum</a> · <a href="#portunuzu-seçin">Portlar</a> · <a href="#videolu-anlatımlar">Videolar</a> · <a href="#sorun-giderme">Sorun giderme</a></b>
</p>

# Hızlı kurulum

[PengVIn (Linux)](#pengvin-linux) ve [WingVIn (Windows)](#wingvin-windows) için ayrı paketler var. Diğer portlar için şu adımları izleyin.

1. **Oyunu kapatın.** [GTA6-TR-Yama.zip](https://github.com/emretascii/gta6-tr-yama/releases/latest/download/GTA6-TR-Yama.zip) dosyasını indirip açın.
2. **İki öğeyi kopyalayın.** `winmm.dll` dosyasını ve `tr_yama` klasörünü birlikte [portunuzun klasörüne](#portunuzu-seçin) koyun.
3. **Oyunu açın.** Duraklatma menüsü Türkçeyse kurulum tamamdır.

<a name="portunu-seç"></a>

## Portunuzu seçin

**Port**, oyunu PC’de çalıştıran programdır. Ayrıntılar için programın adını seçin. Tablodaki ad farklıysa yalnızca `winmm.dll` dosyasını yeniden adlandırın.

Bu kurulumların oyunda çalıştığı kullanıcılar veya videolarla doğrulandı.

| Port ve hedef klasör | Dosya adı |
| :--- | :--- |
| [**LarpCity (CNF-Larp)**](#larpcity-cnf-larp)<br>`bin` içinde `larp.exe` yanı | `winmm.dll` |
| [**cnf**](#cnf-cnfexe)<br>`bin` içinde `cnf.exe` yanı | `winmm.dll` |
| [**Larp More Better (LMB)**](#larp-more-better-lmb)<br>`bin` yanındaki `mods` | `tr_yama.asi` |
| [**VODKA Launcher**](#vodka-launcher)<br>Modlar → Yerel modlar → Klasörü aç | `winmm.dll` |
| [**Tequila**](#tequila)<br>`tequila.exe` yanı → `mods` | `tr_yama.dll` |
| [**AURA**](#aura)<br>`Aura Launcher.exe` yanı → `mods` | `tr_yama.dll` |
| [**Suspect (eski adı VIctory Suspect)**](#victory-suspect)<br>`%LOCALAPPDATA%\Suspect\mods` | `tr_yama.dll` |
| [**WingVIn (Windows)**](#wingvin-windows)<br>[Ayrı paketi var](#wingvin-windows) | Değişmez |
| [**LarpCity (Linux / Proton)**](#linux-ve-proton)<br>`Larp/mods` | `tr_yama.asi` |
| [**PengVIn (Linux)**](#pengvin-linux)<br>[Ayrı paketi var](#pengvin-linux) | Değişmez |

[**Americas Launcher**](#americas-launcher) kullanıyorsanız klasör ve dosya adı, içinde seçtiğiniz porta göre değişir.

[Kelvaroq](#kelvaroq-ve-coroq), [Coroq](#kelvaroq-ve-coroq) ve [VIctory Bogdy](#victory-bogdy) için adımlar hazır ama **oyunda henüz denenmedi**.

**Listede yok mu?** [Diğer portlara bakın (40+).](#diğer-portwatch-portları)

> **Kopyalarken** başka bir modun `winmm.dll` dosyasının üzerine yazmayın. Yamayı tek bir yere kurun. `tr_yama` klasörünü açınca doğrudan `tr_yama.ini` ve `.tsv` dosyalarını görmelisiniz. İç içe iki `tr_yama` klasörü varsa yama çalışmaz.

[Türkçe harfler eksikse](#turkce-harfler) `tr_yama\tr_yama.ini` dosyasında `safe_font = 0` yapıp oyunu yeniden başlatın.

## Windows

<a name="kurulum-larp"></a>

### LarpCity (CNF-Larp)

1. `series-x.cmd` dosyasının bulunduğu klasörde **`bin`** klasörünü açın.
2. `winmm.dll` dosyasını ve `tr_yama` klasörünü **`larp.exe` dosyasının yanına** kopyalayın.
3. Oyunu her zamanki gibi `series-x.cmd` veya `series-s.cmd` ile başlatın.

larp penceresinde `winmm.dll` satırında `proxy beside larp` görüyorsanız yama yüklenmiştir. larp’ın kendi arayüzünü de Türkçe yapmak için <kbd>F10</kbd> menüsünden Türkçeyi seçin.

<details>
<summary>Örnek klasör ve ekran görüntüsü</summary>

![Larp’ın bin klasöründe tr_yama, larp.exe ve winmm.dll yan yana](https://raw.githubusercontent.com/emretascii/gta6-tr-yama/main/.github/assets/larp-bin.png)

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

</details>

### cnf (`cnf.exe`)

Yamanın **v1.0.5 veya daha yeni** bir sürümünü kullanın. Önceki sürümler cnf’de çalışmaz.

> `cnf-ee424ca0e9` sürümünde oyunda denendi: duraklatma menüsü Türkçe açıldı. Diğer cnf sürümleri denenmedi.

1. `launch.cmd` dosyasının bulunduğu klasörde **`bin`** klasörünü açın.
2. `winmm.dll` dosyasını ve `tr_yama` klasörünü **`cnf.exe` dosyasının yanına** kopyalayın.
3. Oyunu `launch.cmd` ile başlatın.

### Larp More Better (LMB)

Yamanın **v1.0.3 veya daha yeni** bir sürümünü kullanın.

1. LMB klasöründe `bin` ile aynı düzeydeki **`mods`** klasörünü açın. Yoksa oluşturun.
2. `winmm.dll` dosyasının adını **`tr_yama.asi`** yapın. Bu dosyayı ve `tr_yama` klasörünü `mods` içine kopyalayın.
3. Önceden `bin` içine koyduğunuz bir kopya varsa yalnızca yamaya ait `winmm.dll` dosyasını silin.

[@Aka86-prog](https://github.com/emretascii/gta6-tr-yama/issues/14#issuecomment-8106873087) kurulumu LMB 0.9.1’de doğruladı. Dosya adı `tr_yama.dll` olduğunda da çalışıyor.

<details>
<summary>LMB klasörünün görünümü</summary>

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

</details>

### VODKA Launcher

1. **Modlar → Yerel modlar → Klasörü aç** yolunu izleyin. Modlar sekmesi yoksa `vodka.exe` yanındaki `mods` klasörünü açın.
2. `winmm.dll` dosyasını ve `tr_yama` klasörünü buraya kopyalayın.
3. VODKA’ya dönüp **Yenile**’ye tıklayın. **Yerel modlar** ve **winmm.dll** seçeneklerini açıp **Oyna**’ya basın.

<details>
<summary>VODKA’da kurulum görselleri</summary>

**1. Modlar sekmesinde Klasörü aç düğmesine basın.**

[![VODKA’da Modlar sekmesindeki Klasörü aç düğmesinin yeri](https://github.com/user-attachments/assets/df6c8d69-a768-48ce-abfb-623ff2fbb283)](https://github.com/user-attachments/assets/df6c8d69-a768-48ce-abfb-623ff2fbb283)

**2. İki öğenin yan yana olduğunu kontrol edin.**

[![VODKA’nın mods klasöründe tr_yama ve winmm.dll yan yana](https://github.com/user-attachments/assets/b9ede995-0429-4a35-a7f9-a4a43f6ac18e)](https://github.com/user-attachments/assets/b9ede995-0429-4a35-a7f9-a4a43f6ac18e)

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

Görüntüleri [#6’da](https://github.com/emretascii/gta6-tr-yama/issues/6#issuecomment-7697451100) paylaşan [@codmobiletr](https://github.com/codmobiletr)’ye teşekkürler.

</details>

### Tequila

`winmm.dll` dosyasının adını **`tr_yama.dll`** yapın. Dosyayı ve `tr_yama` klasörünü [Tequila](https://github.com/recompdev/tequila) kurulumunda `tequila.exe` yanındaki **`mods`** klasörüne kopyalayın. `native` klasörünü kullanmayın. [Tequila 0.7.1’de doğrulandı.](https://github.com/emretascii/gta6-tr-yama/issues/14#issuecomment-8107271755)

### AURA

[AURA](https://github.com/nogueiraaaabb/aura) 2.0 ve sonrasında modlar `engine` klasöründen değil, `Aura Launcher.exe` yanındaki `mods` klasöründen yüklenir.

1. Oyunu kapatın. `engine` klasöründe yamanın eski dosyaları varsa silin.
2. `winmm.dll` dosyasının adını **`tr_yama.dll`** yapın.
3. Dosyayı ve `tr_yama` klasörünü `Aura Launcher.exe` yanındaki **`mods`** klasörüne kopyalayın. Klasör yoksa oluşturun.

[@potrikkatt-ship-it bu kurulumun sorunsuz çalıştığını bildirdi (#20).](https://github.com/emretascii/gta6-tr-yama/issues/20#issuecomment-8294079294)

### Americas Launcher

[Americas Launcher](https://github.com/isaac-btw/AmericasLauncher) içinde **Modlar → Klasörler** bölümünü açın. Oyunu başlattığınız portun satırında **Mod klasörünü aç** simgesine tıklayın. Dosya adını portunuza göre ayarlayıp iki öğeyi buraya kopyalayın. Port değiştirirseniz yeni portun klasörüne de kopyalayın.

### Kelvaroq ve Coroq

**Oyunda henüz denenmedi.** Adımlar portun kendi rehberine dayanıyor. [Kelvaroq](https://github.com/fablinoo/kelvaroq) oyun klasöründeki `winmm.dll` dosyasını kullanmaz. Modu kendi klasöründen yükler. Coroq, Kelvaroq’tan türetildiği için kurulum aynıdır.

1. `winmm.dll` dosyasının adını **`tr_yama.dll`** yapın.
2. Dosya Gezgini’nin adres çubuğuna aşağıdaki yollardan size uygun olanı yapıştırın. Açılan klasöre `tr_yama.dll` dosyasını ve `tr_yama` klasörünü kopyalayın.
   - **Kelvaroq** · `%LOCALAPPDATA%\Kelvaroq\mods`
   - **Coroq** · `%LOCALAPPDATA%\Coroq\mods`
3. Başlatıcıda **Mods → Refresh**’i seçip modu açın. Yeni modlar kapalı gelir.

<a name="victory-suspect"></a>

### Suspect (eski adı VIctory Suspect)

[Suspect](https://github.com/DKSus17/Suspect) için `winmm.dll` dosyasının adını **`tr_yama.dll`** yapın. Dosyayı ve `tr_yama` klasörünü sürümünüze uyan konuma kopyalayın. `mods` klasörü yoksa oluşturun.

- **3.0.0 ve sonrası** · `%LOCALAPPDATA%\Suspect\mods`
- **2.4.0 ve öncesi** · `%LOCALAPPDATA%\VIctorySuspect\mods`

Suspect’te farklı bir veri klasörü seçtiyseniz onun içindeki `mods` klasörünü kullanın. Oyunu kapattıktan sonra **Mods** sayfası yamanın yüklenip yüklenmediğini gösterir.

[@emlrhankaya yamanın Suspect’te çalıştığını bildirdi (#16).](https://github.com/emretascii/gta6-tr-yama/issues/16#issuecomment-8232838867)

### VIctory Bogdy

**Oyunda henüz denenmedi.** Adımlar [VIctory Bogdy](https://git.gtahub.st/gtahub/git.victorybogdy.com--victory-bogdy--victory-bogdy) Launcher 2.8.0’ın koduna dayanıyor. Başlatıcının üstünde hangi sürüm seçiliyse onun adımlarını izleyin. Önce oyunu kapatın.

**AMD**

1. `winmm.dll` dosyasının adını **`tr_yama.asi`** yapın. Başlatıcı `winmm.dll` adını kabul etmez.
2. `tr_yama.asi` dosyasını ve `tr_yama` klasörünü boş bir klasöre koyun.
3. Başlatıcıda **Mods → Import external mods → Add a folder** ile bu klasörü seçin. Modun açık olduğunu kontrol edin.

**NVIDIA**

1. `winmm.dll` dosyasının adını **`tr_yama.dll`** yapın.
2. Başlatıcıda **Mods → Open mods folder** ile `%LOCALAPPDATA%\Bogdy\mods` klasörünü açın. Buraya yalnızca `tr_yama` klasörünü kopyalayın.
3. **Mods → Add a mod (.dll, .asi)** ile `tr_yama.dll` dosyasını seçin. Listede **On** görünmeli.

### WingVIn (Windows)

[**WingVIn paketini indirin**](https://github.com/emretascii/gta6-tr-yama/releases/latest/download/GTA6-TR-Yama-WingVIn-Windows.zip)<br>
`GTA6-TR-Yama-WingVIn-Windows.zip`

[WingVIn](https://radicle.network/nodes/iris.radicle.network/rad:z3LpR11DDTA6XyYrPfBAXGt4DGCho), PengVIn’in Windows sürümüdür. Yalnızca PengVIn’in mod arayüzüyle hazırlanmış `.dll` dosyalarını yükler, burada `winmm.dll` çalışmaz. Çeviriler aynıdır.

1. Oyunu ve WingVIn’i kapatın. `mods` klasöründe yamanın eski dosyaları varsa silin.
2. ZIP’teki `tr_yama` klasörünü `WingVIn.exe` yanındaki `mods` klasörüne kopyalayın.
3. **Mods** sayfasında **GTA VI Türkçe Yama** modunu açın. Yeni modlar kapalı gelir.
4. Oyunu başlatın.

Yama yüklenmezse nedenini **Mods** sayfasında ve `mods\.pengvin\logs\tr_yama.log` dosyasında görebilirsiniz.

[@Cheryses paketin WingVIn’de çalıştığını bildirdi (#17).](https://github.com/emretascii/gta6-tr-yama/issues/17#issuecomment-8226954818)

Kelvaroq, Coroq ve VIctory Bogdy adımlarını portların kendi belgelerinden ve kodlarından aldık. Denerseniz [sonucu bize yazın](https://github.com/emretascii/gta6-tr-yama/issues/new).

[Port listesi](#portunuzu-seçin) · [Videolar](#videolu-anlatımlar) · [Sorun giderme](#sorun-giderme)

## Linux ve Proton

### LarpCity (Proton veya Wine)

Windows için verilen [GTA6-TR-Yama.zip](https://github.com/emretascii/gta6-tr-yama/releases/latest/download/GTA6-TR-Yama.zip) paketini kullanın. [@freek1e oyunda doğruladı (#5).](https://github.com/emretascii/gta6-tr-yama/issues/5#issuecomment-7558958170)

1. `Larp` klasöründe `bin` ile aynı düzeydeki **`mods`** klasörünü açın. Yoksa oluşturun.
2. `winmm.dll` dosyasının adını **`tr_yama.asi`** yapın. Dosyayı ve `tr_yama` klasörünü `Larp/mods` içine taşıyın.
3. Windows yöntemini denediyseniz yamanın `bin/winmm.dll` kopyasını silin. Oyunu yeniden başlatın.

### PengVIn (Linux)

[**PengVIn paketini indirin**](https://github.com/emretascii/gta6-tr-yama/releases/latest/download/GTA6-TR-Yama-PengVIn-Linux.zip)<br>
`GTA6-TR-Yama-PengVIn-Linux.zip`

[PengVIn](https://radicle.network/nodes/iris.radicle.network/rad:z2K8fticzSEZb5PF9YDFk2GHY3V3b) yalnızca Linux için derlenmiş `.so` modlarını yükler. Burada `winmm.dll` çalışmaz. İki pakette de çeviriler aynıdır.

> [@erengta6, paketin PengVIn’de hatasız çalıştığını bildirdi (#13).](https://github.com/emretascii/gta6-tr-yama/issues/13#issuecomment-8069402544) Paket, [@58zara](https://github.com/58zara)’nın bulduğu yöntemi kullanıyor. Onun paketinin çalıştığını da [bir kullanıcı 20 Aralık 2026’da doğruladı](https://github.com/emretascii/gta6-tr-yama/issues/9#issuecomment-7892460600).

1. Oyunu kapatın. `mods` klasöründe yamanın eski dosyaları varsa silin.
2. ZIP’ten yalnızca `tr_yama` klasörünü `~/.local/share/PengVIn/mods/` içine kopyalayın.
3. PengVIn Launcher’da **Mods** sekmesinden **GTA VI Türkçe Yama** modunu açın.
4. Oyunu **Play with mods** ile başlatın.

Sorun yaşarsanız [#13’e yazın](https://github.com/emretascii/gta6-tr-yama/issues/13) veya [58zara’nın paketini](https://github.com/58zara/pengvin-turkce-yama/releases/latest) deneyin.

<details>
<summary>PengVIn klasörü ve hata kaydı</summary>

```text
~/.local/share/PengVIn/mods/
└── tr_yama/
    ├── mod.toml
    ├── libtr_yama.so
    ├── tr_yama.ini
    └── *.tsv
```

Yama yüklenmezse nedenini **Mods** sekmesinde ve `mods/.pengvin/logs/tr_yama.log` dosyasında görebilirsiniz.

</details>

## Diğer PortWatch portları

[PortWatch VI](https://portwatch-vi.xyz/) listesinde etkin görünen portları **27 Aralık 2026**’da kontrol ettik. Klasörler portların belgelerine ve kodlarına dayanıyor. **Çoğu oyunda denenmedi.** Bağlantı vermediğimiz portların depoları kapandı veya kaldırıldı. Sizde kuruluysa klasörler aynı.

Portlar alfabetik sırada. Aksi belirtilmedikçe `winmm.dll` dosyasını ve `tr_yama` klasörünü birlikte kopyalayın. `%LOCALAPPDATA%` ile başlayan yolları Dosya Gezgini’nin adres çubuğuna yapıştırabilirsiniz.

<details open>
<summary><b>A ile D arası</b> · AMER, Darner, delphinium</summary>

- [**AMER**](https://github.com/MorizBrasco/amer) · `bin` ile aynı düzeydeki `mods` klasörünü kullanın. Dosyanın adını **`tr_yama.dll`** yapın. RTX 30/20 kartlarda AMER’in kurduğu MFG Unlocker da `winmm.dll` adını kullanıyor. **Bu çözüm henüz denenmedi.**
- [**clancy-larp**](https://github.com/ka1qux/clancy-larp) · `clancy.exe` yanına kopyalayın.
- [**ctavi**](https://github.com/hacktymusprime/ctavi) · `%LOCALAPPDATA%\ctavi\mods`
- [**DarlingLucia**](https://github.com/Praisser/DarlingLucia) · Başlatıcının veri klasöründeki `Mods` klasörüne kopyalayın. Yerel modları etkinleştirin.
- [**Darner**](https://git.gtahub.st/TrustNo1/Darner/src/branch/main/docs/controls-and-input.md) · `%LOCALAPPDATA%\darner\mods`
- [**delphinium**](https://github.com/ranunculoideae/delphinium) · Dosyanın adını **`tr_yama.dll`** yapın. `delphinium.exe` yanındaki `mods` klasörünü kullanın.
- **DelusionFix** · `bin` ile aynı düzeydeki `mods` klasörüne kopyalayın.
- [**dragon**](https://github.com/wtalal7025/dragon) (eski adı nocx) · `%LOCALAPPDATA%\nocx\mods` klasörünü kullanın.

**Klasörü doğrulanmadı** · bandaid, Boxon.

</details>

<details open>
<summary><b>E ile K arası</b> · Hyperport, JLVI, Kestrel</summary>

- [**Flint-VI**](https://github.com/VexFlint/Flint-VI) · `flint-vi.exe` yanına kopyalayın.
- [**Hyperport**](https://github.com/mr-zetra/hyperport) · `Hyperport.exe` yanındaki `mods` klasörünü açın.
- [**JLVI**](https://github.com/Alekesiii/JLVI) · Dosyanın adını **`tr_yama.dll`** yapın. Başlatıcının **Mods** sayfasındaki klasörde `tr_yama` için ayrı bir alt klasör açın. İki öğeyi oraya koyup modu açın.
- [**K0rruptt**](https://github.com/Korruptt-cd/K0rruptt) · `bin\larp.exe` yanına kopyalayın. [LarpCity adımlarını izleyin.](#larpcity-cnf-larp)
- [**Kestrel**](https://github.com/AGVibecoder/Kestrel), [**kestrel-next**](https://github.com/niansi12580/kestrel-next) · `bin` ile aynı düzeydeki `mods` klasörünü kullanın.
- [**kilo-nvidia**](https://github.com/Kiloutre/kilo-nvidia) · `victory.exe` yanına kopyalayın.

**Klasörü doğrulanmadı** · fatality, Gimmzy, GTA-VI-PORT-LATOR, JustCity.

</details>

<details open>
<summary><b>L ile O arası</b> · larp-amd, miamiVice, Omega-VI</summary>

- **larp-amd**, [**larp-amd-rdna1**](https://github.com/my-git-mirrors/larp-amd-rdna1), **larp-amd-rx6000-21x9-custom** · `bin\larp.exe` yanına kopyalayın. [LarpCity adımlarını izleyin.](#larpcity-cnf-larp)
- **larp-nomesh-patch** · Yeni adı [**vodka-legacy**](https://github.com/cgz12345/vodka-legacy). Dosyanın adını **`tr_yama.dll`** yapın. `vodka.exe` yanındaki `mods` klasörünü kullanın.
- [**Leonida / Mandy**](https://github.com/emretascii/gta6-tr-yama/issues/1#issuecomment-7469242919) · `leonida.exe` yanına kopyalayın. **Sonuç doğrulanmadı.**
- [**LimberDev**](https://github.com/rxmanocontact-del/LimberDev-main) · `bin` ile aynı düzeydeki `mods` klasörünü kullanın.
- [**miamiVice**](https://github.com/arshiatxd/miamiVice) · `%LOCALAPPDATA%\miamivice\mods`
- **MiniXS / MiniVI** · `MiniXS.exe` yanındaki `mods` klasörünü açın.
- [**nocx (yeni adı dragon)**](https://github.com/wtalal7025/dragon) · `%LOCALAPPDATA%\nocx\mods`
- [**Omega-VI**](https://github.com/NitricAcidDev/Omega-VI) · `%LOCALAPPDATA%\Omega\darner\mods`

**Klasörü doğrulanmadı** · larp-xmem, nacho-rdna1.

</details>

<details open>
<summary><b>P ile U arası</b> · Palmline, RadeonVI, SHADDER</summary>

- [**Palmline**](https://github.com/DismalWraps/Palmline) · `palmline.exe` yanındaki `mods` klasörünü açın.
- [**Port.live**](https://github.com/t11248729-crypto/Port.live) · `bin` ile aynı düzeydeki `mods` klasörünü kullanın.
- [**Project ReVIve / VictoryX**](https://github.com/VictoryX-dev/Revive) · **Mods → Open mods folder** yolunu izleyin. Kopyaladıktan sonra `winmm.dll` etkin olmalı.
- **ProjectMattia** · `bin\larp.exe` yanına kopyalayın. [LarpCity adımlarını izleyin.](#larpcity-cnf-larp)
- [**RadeonVI**](https://github.com/Andbal23/RadeonVI) · `vodka.exe` yanındaki `mods` klasörünü kullanın.
- [**Ravana**](https://github.com/iamsandakelum/ravana#mods) · `ravana.exe` yanındaki `mods` klasörünü kullanın.
- [**SHADDER**](https://github.com/shadder6/SHADDER) · Dosyanın adını **`tr_yama.dll`** yapın. `Shadder.exe` ile gelen motorun (`shadder-…-engine.exe`) yanındaki `mods` klasörüne kopyalayın.
- **Smoothlarp** · `bin\larp.exe` yanına kopyalayın. [LarpCity adımlarını izleyin.](#larpcity-cnf-larp)
- **thanos-larp** · `bin` ile aynı düzeydeki `mods` klasörünü kullanın.

**Klasörü doğrulanmadı** · port-gellhorn, sixmoon2.

</details>

<details open>
<summary><b>V ile Z arası</b> · VIctory, Vilocity, vodka-rdna</summary>

- [**vcrr**](https://github.com/sh4rron/vcrr) · `vcrr.exe` yanına kopyalayın.
- [**VDL-FSR**](https://github.com/HJY-hajiyang/VDL-FSR) · Dosyanın adını **`tr_yama.dll`** yapın. `vdl-fsr.exe` yanındaki `mods` klasörünü açın.
- **VI-AIO** · `Content\mods` klasörüne kopyalayın. Tek oyunculu modda **Settings → Mods** seçeneğini açın.
- **VIctory** · `victory.exe` yanına kopyalayın.
- [**VIctory Bogdy**](#victory-bogdy) · AMD ve NVIDIA sürümlerinin kurulumu farklı.
- **VIctory-xmem** · `run.sh` ile başlatıyorsanız `local/mods/` klasörünü kullanın. `VICTORY_MODS_DIR` ayarlıysa orada belirtilen klasörü kullanın.
- [**VictoryX / Project ReVIve**](https://github.com/VictoryX-dev/Revive) · **Mods → Open mods folder** yolunu izleyin. Kopyaladıktan sonra `winmm.dll` etkin olmalı.
- [**vigilante**](https://github.com/vi-gilante/vigilante) · `bin` ile aynı düzeydeki `mods` klasörüne kopyalayın.
- [**Vilocity**](https://gitlab.com/voidopcode0x/vilocity) · Dosyanın adını **`tr_yama.dll`** yapın. Başlatıcıda **Mods → Add a mod** ile `tr_yama.dll` dosyasını ekleyin. `tr_yama` klasörü yanında olsun.
- [**VIvid-8GB**](https://github.com/Awakelol/VIvid-8GB) · `bin` ile aynı düzeydeki `mods` klasörüne kopyalayın.
- [**VIvidia**](https://github.com/RedLightDOWN/VIvidia) · Dosyanın adını **`tr_yama.dll`** yapın. Portun `.exe` dosyasının yanındaki `mods` klasörünü kullanın.
- [**vodka-biscuit**](https://github.com/baddaybiscuit/vodka-biscuit), [**vodka-legacy**](https://github.com/cgz12345/vodka-legacy) (eski adı larp-nomesh-patch) · Dosyanın adını **`tr_yama.dll`** yapın. `vodka.exe` yanındaki `mods` klasörüne kopyalayın.
- **vodka-rdna** · `vodka.exe` yanındaki `mods` klasörünü kullanın.

**Klasörü doğrulanmadı** · victory-rx580, VIctory-SandBar, victory-sauque1, X2Win, yotikz.

</details>

<details>
<summary><b>Klasör doğrulanmadıysa ne yapmalısınız?</b></summary>

Portunuzun rehberinde `.dll` modlarının nasıl yüklendiğine bakın. Bir mod klasörü belirtilmişse `winmm.dll` dosyasını ve `tr_yama` klasörünü oraya kopyalayın. Oyunu açtığınızda `tr_yama` içinde `tr_yama.log` oluştuysa yama yüklenmiştir.

Emin olamazsanız [port adını ve sürümünü yazın](https://github.com/emretascii/gta6-tr-yama/issues/new).

</details>

## Videolu anlatımlar

Videolarda eski sürümler olabilir. Dosyaları her zaman [son sürüm sayfasından](https://github.com/emretascii/gta6-tr-yama/releases/latest) indirin.

Yama bölümünden başlamak için [VODKA 02:30](https://www.youtube.com/watch?v=mMItITWY0PU&t=150s) veya [LarpCity 03:55](https://www.youtube.com/watch?v=8-BKHUG9byo&t=235s) bağlantısını açın.

<details>
<summary><b>VODKA ve VODKA Continued · 7 video</b></summary>

<table>
<tr>
  <td><a href="https://www.youtube.com/watch?v=mMItITWY0PU"><img src="https://img.youtube.com/vi/mMItITWY0PU/mqdefault.jpg" alt="BY Emirel · VODKA · yama 02:30" width="160"></a></td>
  <td><a href="https://www.youtube.com/watch?v=mMItITWY0PU"><b>BY Emirel</b></a><br>VODKA · <a href="https://www.youtube.com/watch?v=mMItITWY0PU&amp;t=150s">yama 02:30</a></td>
</tr>
<tr>
  <td><a href="https://www.youtube.com/watch?v=vVQuP8j8ouo"><img src="https://img.youtube.com/vi/vVQuP8j8ouo/mqdefault.jpg" alt="Aziz Waldo · VODKA, güncel sürüm" width="160"></a></td>
  <td><a href="https://www.youtube.com/watch?v=vVQuP8j8ouo"><b>Aziz Waldo</b></a><br>VODKA, güncel sürüm</td>
</tr>
<tr>
  <td><a href="https://www.youtube.com/watch?v=WURK7NVk1Qg"><img src="https://img.youtube.com/vi/WURK7NVk1Qg/mqdefault.jpg" alt="Sercan DURDU · VODKA kurulumu ve ayarları" width="160"></a></td>
  <td><a href="https://www.youtube.com/watch?v=WURK7NVk1Qg"><b>Sercan DURDU</b></a><br>VODKA kurulumu ve ayarları</td>
</tr>
<tr>
  <td><a href="https://www.youtube.com/watch?v=ai0q8aCQVDY"><img src="https://img.youtube.com/vi/ai0q8aCQVDY/mqdefault.jpg" alt="LumexTr · VODKA ve grafik ayarları" width="160"></a></td>
  <td><a href="https://www.youtube.com/watch?v=ai0q8aCQVDY"><b>LumexTr</b></a><br>VODKA ve grafik ayarları</td>
</tr>
<tr>
  <td><a href="https://www.youtube.com/watch?v=vPrDlLA0TIk"><img src="https://img.youtube.com/vi/vPrDlLA0TIk/mqdefault.jpg" alt="LumexTr · VODKA Continued" width="160"></a></td>
  <td><a href="https://www.youtube.com/watch?v=vPrDlLA0TIk"><b>LumexTr</b></a><br>VODKA Continued</td>
</tr>
<tr>
  <td><a href="https://www.youtube.com/watch?v=2XO-2W29gNk"><img src="https://img.youtube.com/vi/2XO-2W29gNk/mqdefault.jpg" alt="İBRAHİM ÖZDEMİR · VODKA ve FPS testi" width="160"></a></td>
  <td><a href="https://www.youtube.com/watch?v=2XO-2W29gNk"><b>İBRAHİM ÖZDEMİR</b></a><br>VODKA ve FPS testi</td>
</tr>
<tr>
  <td><a href="https://www.youtube.com/watch?v=5trFtAZDsuU"><img src="https://img.youtube.com/vi/5trFtAZDsuU/mqdefault.jpg" alt="İBRAHİM ÖZDEMİR · VODKA performansı" width="160"></a></td>
  <td><a href="https://www.youtube.com/watch?v=5trFtAZDsuU"><b>İBRAHİM ÖZDEMİR</b></a><br>VODKA performansı</td>
</tr>
</table>

</details>

<details>
<summary><b>LarpCity, CNF-Larp ve LMB · 3 video</b></summary>

<table>
<tr>
  <td><a href="https://www.youtube.com/watch?v=8-BKHUG9byo"><img src="https://img.youtube.com/vi/8-BKHUG9byo/mqdefault.jpg" alt="İBRAHİM ÖZDEMİR · LarpCity · yama 03:55" width="160"></a></td>
  <td><a href="https://www.youtube.com/watch?v=8-BKHUG9byo"><b>İBRAHİM ÖZDEMİR</b></a><br>LarpCity · <a href="https://www.youtube.com/watch?v=8-BKHUG9byo&amp;t=235s">yama 03:55</a></td>
</tr>
<tr>
  <td><a href="https://www.youtube.com/watch?v=RjWD7mM8mHk"><img src="https://img.youtube.com/vi/RjWD7mM8mHk/mqdefault.jpg" alt="KatanaXS · CNF-Larp, baştan sona" width="160"></a></td>
  <td><a href="https://www.youtube.com/watch?v=RjWD7mM8mHk"><b>KatanaXS</b></a><br>CNF-Larp, baştan sona</td>
</tr>
<tr>
  <td><a href="https://www.youtube.com/watch?v=cNIUGcWPYa0"><img src="https://img.youtube.com/vi/cNIUGcWPYa0/mqdefault.jpg" alt="rusturk · Larp More Better" width="160"></a></td>
  <td><a href="https://www.youtube.com/watch?v=cNIUGcWPYa0"><b>rusturk</b></a><br>Larp More Better</td>
</tr>
</table>

</details>

<details>
<summary><b>Kısa kurulum ve diğer portlar · 2 video</b></summary>

<table>
<tr>
  <td><a href="https://www.youtube.com/watch?v=rzJdPVgTvug"><img src="https://img.youtube.com/vi/rzJdPVgTvug/mqdefault.jpg" alt="twyzz · İki dakikada kurulum" width="160"></a></td>
  <td><a href="https://www.youtube.com/watch?v=rzJdPVgTvug"><b>twyzz</b></a><br>İki dakikada kurulum</td>
</tr>
<tr>
  <td><a href="https://www.youtube.com/watch?v=gOOnLdFSw_Y"><img src="https://img.youtube.com/vi/gOOnLdFSw_Y/mqdefault.jpg" alt="Sercan DURDU · larp ve diğer portlar" width="160"></a></td>
  <td><a href="https://www.youtube.com/watch?v=gOOnLdFSw_Y"><b>Sercan DURDU</b></a><br>larp ve diğer portlar</td>
</tr>
</table>

</details>

Yamayı anlatan tüm içerik üreticilerine teşekkürler.

## Sorun giderme

Açılıştaki **Player** yazısı profil adıdır ve İngilizce kalır. Çeviriyi kontrol etmek için duraklatma menüsüne veya görev metinlerine bakın.

<details>
<summary><b>Menüler ve görevler hâlâ İngilizce</b></summary>

1. `tr_yama\tr_yama.ini` dosyasında `enabled = 1` ve `log = 1` ayarlarını kontrol edin. Oyunu yeniden başlatın.
2. `tr_yama\tr_yama.log` dosyasının son satırlarında `hook installed`, `enabled=true` ve `entries=572462` ifadelerini arayın.
3. Kayıt dosyası oluşmadıysa iç içe iki `tr_yama` klasörü olup olmadığına bakın. VODKA’da **Konsol** bölümünü, larp’ta `winmm.dll` satırını kontrol edin. `Windows' own` veya `NOT in use` yazıyorsa larp yamanın DLL dosyasını yüklememiş olabilir.
4. Başka modlar kullanıyorsanız aynı adlı `winmm.dll` dosyasının üzerine yazmayın. [#2’deki kullanıcı](https://github.com/emretascii/gta6-tr-yama/issues/2#issuecomment-7459675995) ayrı bir larp kurulumunda yalnızca yamayı kullanarak sorunu çözdü.

Sorun sürüyorsa [yeni bir bildirim açın](https://github.com/emretascii/gta6-tr-yama/issues/new). İşletim sisteminizi, portun adını ve sürümünü, yamayı koyduğunuz klasörü ve varsa kayıt dosyasının son satırlarını paylaşın. Kullanıcı adınızı ve kişisel bilgilerinizi gizleyin.

</details>

<a name="turkce-harfler"></a><a name="türkçe-harfler-ş-ı-ğ-i̇-görünmüyorsa"></a>

<details>
<summary><b>Türkçe harfler (ş, ı, ğ, İ) görünmüyor</b></summary>

Varsayılan `safe_font = 1` ayarında `ğ, ş, ı, İ` harfleri `g, s, i, I` olarak görünür. `tr_yama\tr_yama.ini` dosyasında **`safe_font = 0`** yapıp oyunu yeniden başlatın. Bazı büyük başlıklarda harfler eksik çıkarsa ayarı yeniden `1` yapabilirsiniz. [Ayrıntılar (#3)](https://github.com/emretascii/gta6-tr-yama/issues/3#issuecomment-7469244232)

</details>

<details>
<summary><b>Windows Defender uyarı verdi</b></summary>

Windows Güvenliği’nde [Koruma geçmişini](https://support.microsoft.com/tr-tr/windows/security/windows-security/protection-history-in-the-windows-security-app) açın. Hangi dosyanın işaretlendiğini kontrol edin. **Kaynağından emin değilseniz dosyayı karantinada bırakın.**

**Dosyayı karşılaştırın.** SHA-256, dosyanın içeriğinden hesaplanan bir özet değeridir. [v1.0.5 paketindeki](https://github.com/emretascii/gta6-tr-yama/releases/tag/v1.0.5) `winmm.dll` dosyasının bulunduğu klasörde PowerShell’i açın. Aşağıdaki komutu çalıştırın.

`Get-FileHash .\winmm.dll -Algorithm SHA256`

Sonucu bu değerle karşılaştırın.

`2DAB3F36A8A9DC46826A65D79DEAC7674AF991B580DA28D1CBDE6BA30784FD26`

**VirusTotal taraması** · 1 Ocak 2027’de bu dosya için sonuç **1/69** oldu. Dosyayı yalnızca DeepInstinct’in yapay zekâ tabanlı taraması işaretledi. Microsoft dahil diğer 68 motor tehdit bildirmedi. Aynı motor v1.0.1 ve v1.0.3’ün DLL dosyalarını da işaretlemişti, v1.0.4’ün sonucu 0/70 idi.

[![VirusTotal v1.0.5 · 1/69](https://img.shields.io/badge/VirusTotal%20v1.0.5-1%2F69-ca8a04?style=flat-square&logo=virustotal&logoColor=white)](https://www.virustotal.com/gui/file/2dab3f36a8a9dc46826a65d79deac7674af991b580da28d1cbde6ba30784fd26)

[Güncel VirusTotal raporu](https://www.virustotal.com/gui/file/2dab3f36a8a9dc46826a65d79deac7674af991b580da28d1cbde6ba30784fd26) · [Kaynaktan derleme](#kaynaktan-derleme)

</details>

<details>
<summary><b>MFG Unlocker ile çakışma</b></summary>

larp’ta **MFG Unlocker** açıkken `bin\winmm.dll` dosyası harici MFG Unlocker olarak algılanabilir. <kbd>F10</kbd> menüsünden MFG Unlocker’ı kapatıp yeniden deneyin.

Harici MFG Unlocker da `winmm.dll` adını kullanıyorsa iki dosyayı aynı klasörde tutamazsınız. larp, `bin` ile aynı düzeydeki `mods` klasöründen de `.dll` modlarını yükler.

**Henüz denenmemiş çözüm** · Yamanın `winmm.dll` dosyasının adını `tr_yama.dll` yapıp `tr_yama` klasörüyle birlikte bu `mods` klasörüne taşıyabilirsiniz.

</details>

<a name="güncelleme-ve-kaldırma"></a>

<details>
<summary><b>Güncelleme ve kaldırma</b></summary>

- **Port güncellemesi** · Aynı klasörü kullanıyorsanız yama dosyalarının yerinde olup olmadığını kontrol edin. larp’ın **UPDATE** paketi genellikle dosyaları korur. **FULL** paketini yeni klasöre açtıysanız yamayı oraya kurun.
- **Yama güncellemesi** · Özel ayarlarınız varsa `tr_yama.ini` dosyasını yedekleyin. Yeni paketin [sürüm notlarını](https://github.com/emretascii/gta6-tr-yama/releases/latest) izleyin.
- **Kaldırma** · Oyunu kapatın. Yalnızca yamayla eklediğiniz `winmm.dll` dosyasını ve `tr_yama` klasörünü kaldırın. Dosyayı yeniden adlandırdıysanız kurulumda verdiğiniz adı kullanın (örneğin LarpCity Linux’ta `tr_yama.asi`). Diğer modları ve `mods` klasörünü koruyun.

[![Son sürüm](https://img.shields.io/github/v/release/emretascii/gta6-tr-yama?label=S%C3%BCr%C3%BCm&color=d6286f&style=flat-square)](https://github.com/emretascii/gta6-tr-yama/releases/latest)

</details>

## Ayarlar

`tr_yama/tr_yama.ini` dosyasındaki varsayılan değerler aşağıdadır.

- **`enabled = 1`** · Yama açıktır. Kapatmak için `0` yapın.
- **`safe_font = 1`** · `ğ, ş, ı, İ` yerine `g, s, i, I` gösterir. [Türkçe harfleri](#turkce-harfler) kullanmak için `0` yapın.
- **`log = 1`** · Çalışma durumunu `tr_yama/tr_yama.log` dosyasına yazar. PengVIn ve WingVIn’de kayıt yeri `mods/.pengvin/logs/tr_yama.log` dosyasıdır.
- **`dump_banks = 0`** · Geliştiriciler `1` yaparak belleğe yüklenen yeni metin bankalarını `tr_yama/dump_en.tsv` dosyasına yazdırabilir. PengVIn ve WingVIn’de çalışmaz.

<a name="öne-çıkanlar"></a>

## Kapsam

GTA VI’nın **2.347 İngilizce metin tablosundaki** çevrilebilir **572.462 satırın** tamamı Türkçeye aktarıldı. Geriye kalan 6.996 kayıt boş satırlardan, yalnızca sayı veya sembol içeren ifadelerden ve 44 sosyal medya kullanıcı adından oluşuyor.

Yama `game_scarlett_master.exe` dosyasının **v1.0.2.1** sürümünü hedefler. Başka bir sürümde beklenen kod eşleşmezse yama etkinleşmez.

<details>
<summary><b>Yedi çeviri dosyasının içeriği ve satır sayıları</b></summary>

Her dosyadaki çevrilebilir kayıtların %100’ü çevrildi.

| Dosya ve içerik | Satır (hash) |
| :--- | ---: |
| `01_ui_prompts.tsv`<br>Ana menü, duraklatma menüsü, ayarlar, HUD, tuş ipuçları, harita ve arayüz | **23.955** |
| `02_gameplay_messages.tsv`<br>Oynanış yönlendirmeleri, bildirimler, telefon mesajları, silah/araç açıklamaları | **10.709** |
| `03_world_articles.tsv`<br>Oyun içi haberler, internet siteleri, broşürler ve uzun makaleler | **1.368** |
| `04_missions_gameplay.tsv`<br>242 görev hedefi, başarısızlık mesajları, görev içi HUD ve mini oyun altyazıları | **8.245** |
| `05_world_items_social.tsv`<br>Kıyafet, saç, eşya, dükkân, araç, diyalog seçimleri ve sosyal medya metinleri | **34.562** |
| `06_story_subtitles.tsv`<br>Ana hikâye ara sahne ve görev içi konuşma altyazıları (`story000.rpf` tamamı) | **249.731** |
| `07_ped_dialogue.tsv`<br>Polis telsizleri, çeteler ve tüm sokak/NPC çevre konuşma altyazıları (`data.rpf` tamamı) | **243.892** |

</details>

### Çeviri hakkında

Bu yama bir **makine çevirisidir**. Metinler Google’ın **Gemini Neon (XHigh)** modeliyle çevrildi. Ardından **Claude** ile gözden geçirilip düzeltildi. Hatalı veya tuhaf bir çeviri görürseniz Türkçe metni ve oyunda nerede çıktığını [bize bildirin](https://github.com/emretascii/gta6-tr-yama/issues/new).

## Yayın tarihleri

Türk oyuncuların sosyal medyada ve forumlarda yürüttüğü kampanyalara rağmen Rockstar’ın dil listesinde Türkçe yer almadı. **Türkiye'nin ilk GTA VI PC Türkçe yaması** bu depoda 28 Kasım 2026’da yayımlandı. Aşağıdaki saatler Türkiye saatidir.

| Tarih | PC sürümleri |
| :--- | :--- |
| **28 Kasım 2026** | **14:23** · Bu deponun ilk sürümü `v0.1.0` yayımlandı.<br>**16:25** · `v1.0.0` ile 572.462 satırın çevirisi tamamlandı.<br>**19:39** · Sirius Çeviri PC sürümünü duyurdu. |
| **29 Kasım 2026** | turkceyama.org |
| **9 Aralık 2026** | Calypso Çeviri |
| **15 Aralık 2026** | `vicdum/gta-6-turkce-yama` bu deponun ilk sürümünden **17 gün sonra** yayımlandı. |

**PengVIn’in ilk Türkçe yamaları bu deponun çevirileriyle yapıldı.**

- **20 Aralık 2026** · 01:41’de mustafaasafbaba1453-creator, 01:52’de [58zara](https://github.com/58zara/pengvin-turkce-yama/releases/latest) paketlerini yayımladı.
- **21 Aralık 2026** · 00:27’de vicdum ilk PengVIn sürümünü yayımladı.
- **23 Aralık 2026** · Bu deponun [resmî PengVIn paketi](#pengvin-linux) yayımlandı.

## Kaynaktan derleme

<details>
<summary><b>Komutlar ve teknik ayrıntılar</b></summary>

### Test ve paketleme

```powershell
cargo test
cargo build --release
# Dağıtım ZIP paketini oluşturun
.\scripts\paketle.ps1
# WingVIn (Windows)
.\scripts\paketle-wingvin.ps1
# PengVIn (WSL Ubuntu ve gcc)
.\scripts\paketle-linux.ps1
```

### Çeviri dosyalarının biçimi

Yama `tr_yama/` klasöründeki tüm `.tsv` dosyalarını UTF-8 olarak alfabetik sırayla yükler. `dump_en.tsv` dosyasını otomatik olarak atlar.

- İki sütun · `HASH_HEX <TAB> TÜRKÇE`
- Üç sütun · `HASH_HEX <TAB> İNGİLİZCE <TAB> TÜRKÇE`

Üç sütunlu dosyalarda üçüncü sütun boşsa o satır atlanır.

### Nasıl çalışır?

- `winmm.dll`, Windows’un standart `winmm.dll` kitaplığının dışa aktardığı 180 işlevi `%SystemRoot%\System32\winmm.dll` dosyasına yönlendiren hafif bir aracı DLL’dir. Harici Rust paketi gerektirmez.
- larp, `larp.exe` yanındaki `winmm.dll` dosyasını açılışta tam yoluyla kendisi yükler. VIctory’de aynı dosyayı `victory.exe` başlarken Windows yükler. Yama, `tr_yama` klasörünü her zaman DLL’nin bulunduğu klasörde arar.
- Yama, `ntdll!LdrRegisterDllNotification` ile `game_scarlett_master.exe` belleğe eşlendiği anda merkezi metin veritabanı aramasını (`fwTextDatabase::FindInBank`, `+0x3758453`) yakalar. `tr_yama/*.tsv` dosyalarındaki sabit Türkçe karşılığı döndürür.
- PengVIn sürümü (`pengvin/`) aynı çeviri dosyalarını ve aynı çağrı noktasını kullanır. Kancayı PengVIn’in kendi mod arayüzü kurar. WingVIn paketi aynı kodun Windows için derlenmiş hâlidir.

</details>

## Yıldız geçmişi

[![GitHub yıldızlarının tarihe göre artışı](https://api.star-history.com/svg?repos=emretascii/gta6-tr-yama&type=Date&legend=top-left)](https://star-history.com/#emretascii/gta6-tr-yama&Date)

## Yasal uyarı

Bu depo yalnızca açık kaynaklı bir aracı yükleyici (proxy) ve topluluğun Türkçe çeviri metinlerini içerir. Hiçbir Rockstar Games ikili dosyası, `.rpf` arşivi veya telifli oyun verisi barındırmaz. Proje [MIT lisansıyla](LICENSE) dağıtılır.

[![Lisans](https://img.shields.io/github/license/emretascii/gta6-tr-yama?label=Lisans&color=7a1f7d&style=flat-square)](LICENSE)

[Hızlı kuruluma dönün](#hızlı-kurulum)
