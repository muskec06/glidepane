# Faz 4 ara rapor 4 — 2026-12-13

## Özet
Beş gerçekçi örnek uygulamanın hepsi hazır (D-060). Her biri bir ekran
(.gp) ve onu besleyen küçük bir Rust uygulamasından oluşuyor; aynı kod
pencerede, DRM/KMS ile ekranda, başsız ve testlerde çalışıyor. Lansman
öncesi eklemeler bitti; sıradaki adım 02-releases.

## Adımlar
| Adım | Sonuç | Commit |
| --- | --- | --- |
| 01l | Kahve kiosku (1024x600): resimli menü, boy/şeker/adet, demleme, su bitti hatası, zaman aşımları | 1718fbe |
| 01m | EV şarj istasyonu (480x800 dikey): şarj halkası, kW/kWh/süre/ücret, limit, basılı tutarak durdurma, arıza | 622f605 |
| 01n | Termostat (her ekrana uyar; 800x480 ve 1280x800): kadran, modlar, elle bekletme, haftalık program | 9b31144 |
| 01o | İnterkom ve ev paneli (1024x600): uygulamanın çizdiği kapı kamerası, cevapla/sessiz/kapıyı aç, sahneler, ışık, perde, kayıt | 231890b |

## Ölçümler
- Testler: 159 → 175, hepsi geçiyor. Her örnek 3 temada lint temiz,
  ana akışı süren 4'er test ve 6'şar snapshot.
- Her örnek pencerede Xvfb altında 4–6 sn hatasız çalıştı.
- İkili boyutu değişmedi (örnekler ikiliye girmiyor); yeniden ölçülmedi.
- CI: 01n'e kadar ci, kms, release ve render başarılı.
- Gerçek kartta ölçüm: yok (06 [DEVICE] bekliyor).

## Kararlar
- Yeni karar yok. Örnek çalıştırıcıya `--display WxH` eklendi.

## Riskler
- Yeni ekranlara görsel kota nedeniyle bakılmadı; doğrulama piksel
  örnekleri, sahne dökümü ve lint ile. Bir sonraki oturumda bakılmalı.
- Kitte eksikler: büyük halka/kadran göstergesi (iki örnek kendisi çizdi),
  sıfır dolgulu sayı biçimi ("07:05" koşullu ifadeyle kuruluyor).
- `Ui::on` geri çağrısı olay değeri almıyor; örnekler `out` değeri ile
  çözüyor. HoldButton klavyeyle basılı tutulamıyor.

## Senin için
- Örnekleri pencerede görmek için:
  `cargo run -p glidepane --example apps -- intercom` (pump, kiosk,
  charger, thermostat da olur).
- 06 [DEVICE] ölçümü; 06b herkese açık depo; 07 lisans e-postası.
