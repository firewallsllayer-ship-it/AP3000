# macOS kurulumu

## Hazır sürüm
Releases sayfasından işlemcinize uygun dosyayı seçin:
- Intel Mac: `macos-x86_64`
- Apple Silicon: `macos-arm64`

Arşivi çıkardıktan sonra:

```bash
chmod +x ./universal-controller
./universal-controller
```

Bu proje şu anda imzalı/noter onaylı `.app` paketi sunmaz.

## Kaynak koddan derleme
1. Git'i kurun: https://git-scm.com/downloads
2. Rust stable kurun: https://rustup.rs/
3. Xcode Command Line Tools kurun:

```bash
xcode-select --install
```

4. Yeni terminal açıp doğrulayın ve depoyu klonlayın:

```bash
git --version
rustc --version
cargo --version
git clone <REPOSITORY-URL>
cd <REPOSITORY-DIRECTORY>
cargo fetch --locked
cargo run --release
```

Derleme çıktısı `target/release/universal-controller` konumundadır.
