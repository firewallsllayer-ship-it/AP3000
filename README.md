# Universal Monitor

Universal Monitor, USB/seri port cihazlarından gelen telemetriyi terminal arayüzünde **salt okunur** olarak görüntüleyen Rust uygulamasıdır.

> **Güvenlik sınırı:** Uygulama seri porta komut veya veri göndermez. Yalnızca gelen veriyi okur ve gösterir.

## Desteklenen platformlar

| Platform | Mimari | Durum |
|---|---|---|
| Windows 10/11 | x86_64 | CI derleme hedefi |
| macOS | Intel x86_64 | CI derleme hedefi |
| macOS | Apple Silicon arm64 | CI derleme hedefi |
| Linux | x86_64 | CI derleme hedefi |

Bu tablo, CI'da derleme hedeflerinin tanımlandığını belirtir. Her donanım/dağıtım kombinasyonunda test edilmiş olduğu anlamına gelmez. Linux'ta seri port erişimi dağıtımın udev/grup izinlerine bağlıdır.

## Son kullanıcı: hazır sürümü indir

1. GitHub deposunun **Releases** sayfasını açın.
2. İşletim sisteminize ve işlemci mimarinize uygun dosyayı indirin.
3. Arşiv olarak sunuluyorsa çıkarın; çalıştırılabilir dosyayı terminalden başlatın.
4. Linux AppImage kullanıyorsanız çalıştırma izni verin: `chmod +x Universal-Monitor*.AppImage`

Otomatik sürüm varlıkları:
- Windows: `universal-controller-x86_64-pc-windows-msvc.exe`
- macOS Intel: `universal-controller-x86_64-apple-darwin`
- macOS Apple Silicon: `universal-controller-aarch64-apple-darwin`
- Linux: `universal-controller-x86_64-unknown-linux-gnu` ve `universal-monitor-x86_64.AppImage`

Sürüm dosyaları henüz yayımlanmamışsa **Code → Download ZIP** kaynak kod arşividir; tek başına hazır uygulama değildir. Kaynak koddan derlemek için aşağıdaki adımları izleyin.

### Windows

PowerShell'de uygulamayı başlatın:

```powershell
.\universal-controller.exe
```

Windows'ta seri port sürücüsünün kurulu ve cihazın Aygıt Yöneticisi'nde görünür olması gerekir. Uygulama veri göndermediği için terminalden açıldığında gelen veriyi gösterir.

### macOS

İndirilen ikili dosyaya çalıştırma izni verip çalıştırın:

```bash
chmod +x ./universal-controller
./universal-controller
```

macOS güvenlik uyarısı oluşursa yalnızca projenin resmî GitHub Releases sayfasından indirdiğiniz dosyayı çalıştırdığınızdan emin olun. Bu proje şu anda imzalı/noter onaylı bir macOS uygulama paketi sunmaz.

### Linux

```bash
chmod +x ./universal-controller
./universal-controller
```

AppImage yayımlanmışsa:

```bash
chmod +x ./Universal-Monitor*.AppImage
./Universal-Monitor*.AppImage
```

Seri porta erişim reddedilirse dağıtımınızın udev/seri port izinlerini kontrol edin. Bazı dağıtımlarda kullanıcıyı `dialout` veya `uucp` grubuna eklemek gerekebilir; grup adı dağıtıma göre değişir. Grup üyeliği değişikliğinden sonra oturumu kapatıp açın. İzinleri aşmak için uygulamayı sürekli root olarak çalıştırmayın.

## İşletim sistemine özel kılavuzlar\n\n- [Windows](WINDOWS.md)\n- [macOS](MACOS.md)\n- [Linux](LINUX.md)\n\nOtomatik ön kontrol betikleri: `scripts/setup-windows.ps1` (PowerShell) ve `scripts/setup-unix.sh` (macOS/Linux). Betikler Git/Rust varlığını kontrol eder, bağımlılıkları indirir ve uygulamayı derleyip çalıştırır. Git/Rust kurulumunu otomatik yapmaz.\n\n## Geliştirici: kaynak koddan kurulum

### 1. Git ve Rust kontrolü

Terminal / PowerShell açın:

```bash
git --version
rustc --version
cargo --version
```

Üç komut da sürüm göstermelidir. Komut bulunamazsa ilgili aracı kurun:

- **Git:** https://git-scm.com/downloads
- **Rust:** https://rustup.rs/

Rust kurulumundan sonra yeni bir terminal açın. `rustc` ve `cargo` hâlâ bulunamıyorsa PATH ayarınızı kontrol edin.

### 2. Platform bağımlılıkları

**Windows**
- Visual Studio Build Tools içindeki **Desktop development with C++** bileşenleri ve Windows SDK gerekir (Rust MSVC toolchain için).
- Rust stable MSVC toolchain kullanın.

**macOS**
- Xcode Command Line Tools gerekir:

```bash
xcode-select --install
```

**Ubuntu / Debian**
```bash
sudo apt update
sudo apt install -y build-essential pkg-config libudev-dev
```

**Fedora**
```bash
sudo dnf install -y gcc pkgconf-pkg-config systemd-devel
```

**Arch Linux**
```bash
sudo pacman -S --needed base-devel pkgconf systemd
```

Diğer dağıtımlarda `pkg-config` ve `libudev` geliştirme başlıklarının kurulu olduğundan emin olun.

### 3. Depoyu klonlayın

GitHub deposunun sayfasındaki **Code → HTTPS** adresini kopyalayın:

```bash
git clone <REPOSITORY-URL>
cd <REPOSITORY-DIRECTORY>
```

`<REPOSITORY-URL>` ve `<REPOSITORY-DIRECTORY>` örnek yer tutuculardır; kendi depo adresinizle değiştirin.

### 4. Bağımlılıkları yükleyin ve çalıştırın

Cargo bağımlılıkları ilk derlemede otomatik indirir:

```bash
cargo fetch --locked
cargo run --release
```

### 5. Test ve kalite kontrolleri

```bash
cargo fmt --all -- --check
cargo test --locked --all-targets
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo build --locked --release
```

Derlenmiş dosya:
- Windows: `target/release/universal-controller.exe`
- macOS / Linux: `target/release/universal-controller`

## Klavye kontrolleri

| Tuş | İşlev |
|---|---|
| `Tab` | Panel odağını değiştir |
| `↑` / `↓` | Seri port seç veya logda gezin |
| `Enter` | Bağlan / bağlantıyı kes |
| `b` | Baud hızını değiştir (bağlantı kesikken) |
| `r` | Portları yeniden tara |
| `PageUp` / `PageDown` | Logda sayfa kaydır |
| `End` | En yeni log satırına git |
| `q` / `Esc` | Çık |

## Sorun giderme

- **`cargo` veya `rustc` bulunamadı:** Rustup kurulumunu tamamlayın, yeni terminal açın ve PATH'i kontrol edin.
- **Git bulunamadı:** Git'i kurun ve terminali yeniden başlatın.
- **Linux `libudev` derleme hatası:** Dağıtımınıza uygun `libudev` geliştirme paketini ve `pkg-config` paketini kurun.
- **Port listesi boş:** Cihaz bağlantısını, kabloyu, sürücüyü ve işletim sistemi seri port listesini kontrol edin.
- **Permission denied / erişim reddedildi:** Seri port kullanıcı izinlerini kontrol edin.
- **Bağlantı açılamadı:** Portun başka bir uygulama tarafından kullanılmadığını ve doğru baud hızını seçtiğinizi kontrol edin.
- **macOS çalıştırma engeli:** İndirme kaynağının resmî Releases sayfası olduğunu doğrulayın; bu proje şu anda imzalı/noter onaylı paket sağlamaz.

Hata raporunda işletim sistemi, mimari, uygulama sürümü ve hata mesajını paylaşın. Hassas verileri veya cihazınıza ait özel telemetriyi eklemeyin.

## Güvenlik ve gizlilik

Universal Monitor salt okunur seri port monitörüdür. Seri porta yazma/komut gönderme özelliği içermez. Gelen cihaz verisi güvenilir kabul edilmemeli; terminal kontrol karakterleri ekrana basılmadan önce temizlenir.

## Lisans

MIT — ayrıntılar için `LICENSE` dosyasına bakın.
