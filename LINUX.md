# Linux kurulumu

## Hazır sürüm
Releases sayfasında `linux-x86_64` ikili dosyasını veya varsa AppImage paketini indirin.

```bash
chmod +x ./universal-controller
./universal-controller
```

AppImage için:

```bash
chmod +x ./Universal-Monitor*.AppImage
./Universal-Monitor*.AppImage
```

## Kaynak koddan derleme
Git ve Rust stable gerekir:
- Git: https://git-scm.com/downloads
- Rust: https://rustup.rs/

Dağıtım bağımlılıkları:

**Ubuntu / Debian**
```bash
sudo apt update
sudo apt install -y git build-essential pkg-config libudev-dev
```

**Fedora**
```bash
sudo dnf install -y git gcc pkgconf-pkg-config systemd-devel
```

**Arch Linux**
```bash
sudo pacman -S --needed git base-devel pkgconf systemd
```

Sonra:

```bash
git --version
rustc --version
cargo --version
git clone <REPOSITORY-URL>
cd <REPOSITORY-DIRECTORY>
cargo fetch --locked
cargo run --release
```

## Seri port izinleri
Port görünmüyorsa cihazı ve kabloyu kontrol edin. Erişim reddedilirse dağıtımınızdaki seri port grup/udev izinlerini inceleyin. Grup adı dağıtıma göre `dialout` veya `uucp` olabilir. Grup değişikliğinden sonra oturumu kapatıp açın. Sürekli `sudo` ile çalıştırmak yerine kullanıcı izinlerini doğru yapılandırın.
