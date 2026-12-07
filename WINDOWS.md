# Windows kurulumu

## Hazır sürüm
GitHub **Releases** sayfasından `windows-x86_64` sürümünü indirin. Arşivi çıkarıp `universal-controller.exe` dosyasını PowerShell veya Windows Terminal'den çalıştırın.

## Kaynak koddan derleme
1. Git'i https://git-scm.com/downloads/win adresinden kurun.
2. Rust'ı https://rustup.rs/ üzerinden kurun.
3. Rust MSVC derlemesi için Visual Studio Build Tools ve **Desktop development with C++** iş yükünü kurun.
4. Yeni PowerShell açıp kontrol edin:

```powershell
git --version
rustc --version
cargo --version
```

5. GitHub deposunun Code menüsündeki HTTPS adresini kullanın:

```powershell
git clone <REPOSITORY-URL>
cd <REPOSITORY-DIRECTORY>
cargo fetch --locked
cargo run --release
```

Derleme çıktısı `target\release\universal-controller.exe` konumundadır.

## Seri port
USB-seri dönüştürücünüzün üretici sürücüsünü kurun. Portun Windows Aygıt Yöneticisi'nde COM portu olarak göründüğünü doğrulayın.
