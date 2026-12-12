# Faz 4 ara rapor — 2026-12-12

## Özet
Faz 4'ün ilk dört adımı bitti: sürüm kapsamı belirlendi, sürüm öncesi
incelemede bulunan güvenlik, aygıt ve çalışma zamanı hatalarının hepsi
düzeltildi. Sürüm paketleme hataları (01d) ve yayın adımları sırada.

## Adımlar
| Adım | Sonuç | Commit |
| --- | --- | --- |
| 01 | Kapsam: 0.1.0; GitHub Releases, crates.io, .deb, ayrı depoda Yocto katmanı | — |
| 01a | Kötü niyetli .gp/MCP girdisi: bellek, süre ve derinlik sınırları; 7 saldırı testi | be27be0 |
| 01b | KMS/evdev: piksel biçimi seçimi, ekranı geri verme, sinyaller, dokunmatik taşması, Ctrl+C | 61931a6 |
| 01c | Çalışma zamanı: `wrap` metni, yeniden yükleme, ekran geçişi, kaydırma, yay, alan düzenleme | 4ea9a28 |

## Ölçümler
- 01a: incelemedeki her saldırı dosyası 0,1 s içinde reddedildi ya da çizildi (x86_64 sanal makine).
- 01b: CI vkms (x86_64/arm64) Ctrl+C sonrası duruş 0,05 / 0,07 s; kare aralığı p99 16,85 / 17,05 ms.
- İkili boyutu: 5.021.232 → 5.317.376 B (panic=unwind +252 KB, 01c +44 KB).
- Uzun alanda tıklama hızı: sürüm derlemesinde ölçülmedi (testte 3 tıklama < 1 s).

## Kararlar (benim verdiğim)
- D-051: yeni herkese açık depo, temiz geçmiş, yalnız senin adınla (senin isteğin).
- D-052: sürümde panic=unwind; MCP sunucusu çökme yerine hata yanıtı veriyor.

## Riskler
- Yocto kaynak tarifi Rust 1.96 istiyor (parley); whinlatter (1.90) ile
  derlenemez. 01d'de düzeltilecek, D-046 değişecek.
- RGB565/XBGR8888 ekran yolları yalnız ekransız testle doğrulandı.
- Boşta KMS döngüsü hâlâ 16 ms'de bir uyanıyor (güç tüketimi).

## Senin için
- 06 [DEVICE]: kartlarda tek komutluk ölçüm.
- 06b: yeni herkese açık depoyu senin açman gerekecek.
- 07: lisans iletişim e-postası ve crates.io anahtarı gerekecek.
- Sıradaki: 01d paketleme düzeltmeleri.
