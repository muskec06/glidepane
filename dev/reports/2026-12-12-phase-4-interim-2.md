# Faz 4 ara rapor 2 — 2026-12-12

## Özet
Lansman, kitin dokunmatik cihaz ekranları için eksiklerini kapatmak üzere
ertelendi (D-057). Üç yeni adımla kit 20'den 32 bileşene çıktı: ekran
klavyesi, trend grafiği, tablo ve endüstriyel kontroller. Paketleme
düzeltmeleri (01d) de bitti. Sıradaki: sürüm yayını (02).

## Adımlar
| Adım | Sonuç | Commit |
| --- | --- | --- |
| 01d | crates.io paketleri, Rust 1.96, kit crate içinde, CLI çıkış kodları, CI msrv/paket işleri | 9c4ec4b |
| 01e | Ekran klavyesi (en, tr), sayısal tuş takımı; dilde `key` ve `keep_focus` | f18565c |
| 01f | TrendChart (4 seri, sınır çizgileri), Table (8 sütun, 100 satır, kaydırma) | ff4999a |
| 01g | Stepper, saat/tarih seçici, SideNav, durum lambası, spinner, alarm bandı/listesi | 3e3fde2 |

## Ölçümler
- İkili boyutu (x86_64 sanal makine): 5.317.376 → 5.334.656 B (+17 KB, 12 bileşen).
- Testler: 133 → 144, hepsi geçiyor; yeni ekranlar üç temada lint temiz.
- Gerçek kartta ölçüm: yok (06 [DEVICE] bekliyor).

## Kararlar
- D-057: lansman ertelendi, 01e-01g eklendi (senin kararın).
- Çeviri, çok satırlı metin, erişilebilirlik: HMI kiti fazına bırakıldı.

## Riskler
- 01f/01g ekranlarına görüntü kotası nedeniyle gözle bakılmadı; düzen sahne
  dökümü ve piksel ölçümleriyle doğrulandı. Bir sonraki oturumda tek bir
  kontak sayfasıyla bakılmalı.
- Tablo satırları klavyeyle gezilemiyor; tuşlar basılı tutulunca tekrarlamıyor.
- CI paket işi önbellekteki eski crate kopyası yüzünden bir kez kırıldı;
  929040c ile düzeltildi.

## Senin için
- 06 [DEVICE]: kartlarda tek komutluk ölçüm.
- 06b: yeni herkese açık depo; 07: lisans e-postası ve crates.io anahtarı.
- Tanıtım videoları (docs/media/promo) kit sayısını 20 olarak söylüyor;
  istersen 32 ile yeniden üretirim.
