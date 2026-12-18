# Veyra

[English](README.en.md) · Windows 10/11 x64 · Deneysel sürüm

Veyra, Discord masaüstü istemcisini yalnızca bu oturum için açılan yerel bir HTTP CONNECT vekiliyle başlatır. Rust arayüzü, GPU üzerinde çizilen cam düğme, açık ve koyu tema ve azaltılmış hareket seçeneği içerir.

![Veyra Türkçe önizleme](docs/preview.png)

Görüntü gerçek arayüzün çevrimdışı önizlemesidir. Süre ve gecikme örnektir.

## İlk kullanım

1. Discord'u sistem tepsisi dahil tamamen kapat. Açık bir istemci yeni bağlantı ayarını yok sayabilir.
2. Veyra.exe dosyasını normal kullanıcı olarak aç. Standart Discord kurulumu gerekiyor. PTB ve Canary desteklenmiyor.
3. Otomatik profili seçili bırak ve **Bağlan** düğmesine bas. Veyra yerel vekil üzerinden Discord'un web yanıtını doğrular ve Discord'u başlatır.
4. Küçültme düğmesi Veyra'yı sistem tepsisine gizler. Simgeye tıklayarak geri açabilirsin.
5. Bağlantıyı kestikten veya profil değiştirdikten sonra Discord'u tamamen kapat. Normal kullanıma dönmek için Discord'u kendi kısayolundan yeniden aç.

Profil alanına tıklamak bağlantıyı sonlandırır ve bir sonraki profile geçer. Otomatik mod önce doğrudan iletimi, gerekirse ilk TLS kaydını ikiye bölmeyi dener. Otomatik bağlan seçeneği Veyra açıldığında çalışır. Windows oturumuyla başlatma kurulum paketinde ayrı bir seçenektir.

Enter veya boşluk bağlantıyı değiştirir. Virgül ayarları açar, Esc kapatır. Önizlemeyi ağ erişimi olmadan çalıştırmak için `veyra.exe --preview` kullan.

## Kapsam ve sınırlar

- Bağlandı durumu Discord web kontrolünün başarılı olduğunu ve istemciyi başlatma isteğinin kabul edildiğini gösterir. Oturum açmayı, mesaj iletimini veya sesli görüşmeyi doğrulamaz. Gecikme, HTTPS kontrol süresidir.
- Yalnızca izin listesindeki Discord alan adlarına IPv4 üzerinden TCP 443 bağlantısı desteklenir. Sistem DNS'i kullanılır. UDP, ses, harici bağlantılar ve DNS veya IP engelleri için çözüm garantisi yoktur.
- Her dakika erişim kontrol edilir. Bağlantı kaybında üç kez artan aralıklarla yeniden denenir. Veyra kapanınca vekil durur. Sistem vekil ayarları, DNS ve sertifika deposu değişmez.
- Yerel vekil yalnızca 127.0.0.1 üzerinde rastgele bir port açar. Aynı bilgisayardaki diğer işlemler de izin verilen hedefler için bu portu kullanabilir. TLS içeriği çözülmez. Tercihler `%LOCALAPPDATA%\Veyra\settings.json` dosyasında kalır.
- Windows üzerinde çalışma, Türkiye'deki sağlayıcılar ve fiziksel ekran yenileme hızları henüz doğrulanmadı. İkili dosyalar imzasızdır.

## Kaynaktan derleme

Rust stable, Windows SDK ve Visual Studio C++ araçlarını kur. Kurulum paketi için ayrıca Inno Setup 6 gerekir.

```powershell
cargo test --locked
cargo run --locked -- --preview
cargo build --release --locked
iscc installer/Veyra.iss
```

Arayüz bileşenleri ve etkileşimler Rust ile yazıldı. winit pencere olaylarını, wgpu ve WGSL çizimi, tiny-skia ve fontdue metin ve şekil katmanını sağlar. FIFO sunumu ve geçen zamana dayalı animasyonlar sabit 60 FPS sınırı koymaz. Gerçek kare hızı sürücüye ve Windows'a bağlıdır.
