# Faz 2 ara rapor 3 — 2026-12-11

## Özet
Faz 2'de 12 adım bitti; son dördü 05, 06a, 06b, 07. Artık bir ajan `.gp`
ekranını kendisi yazıp `glidepane mcp` üzerinden yükleyebiliyor, hatalarını
ve lint'lerini düzeltebiliyor, tıklayıp yazabiliyor, sonucu JSON ve PNG
olarak alabiliyor. Aynı işlevler `glidepane check|lint|dump|render`
komutlarında da var. Açık pencere `.gp` dosyası düzenlenince değerleri
koruyarak yeniden yükleniyor.

## Adımlar
| Adım | Sonuç | Commit |
| --- | --- | --- |
| 05-hot-reload | Dosya izleme (yalnızca std), değer, ekran ve tema korunarak yeniden kurma | e057d1b |
| 06a-scene-dump | Eleman ağacı JSON: kutu, metin, çözülmüş değer, bağlama, giriş durumu | a67fbc9 |
| 06b-lints | text-fit, contrast (WCAG AA), target-size, off-screen, unused | 02feea8 |
| 07-mcp-server | `glidepane` ikilisi: CLI ve MCP aynı araçları çağırıyor | 946f679 |

## Ölçümler (Xeon 2,1 GHz, 4 çekirdek)
- Yeniden yükleme medyan / p99: pano 2,2 / 3,7 ms; kit galerisi 3,9 / 7,7 ms.
- Pencerede yeniden yükleme testi (Xvfb): 7/7; CI'da da çalışıyor.
- `glidepane` release ikilisi 4,9 MB. `check` (galeri) 8,1 ms, `render`
  27 ms, tam bir MCP oturumu (başlat, yükle, lint, tıkla, ekran görüntüsü,
  döküm) süreç başından sonuna 28 ms.
- Testler: 98 geçti. Bağımlılıklar: 389, hepsi izin verici lisanslı
  (serde_json eklendi).
- Ölçülmedi: döküm ve lint süreleri tek başına, gerçek bir MCP istemcisi
  (Claude Code) ile deneme.

## Riskler
- Lint'ler gerçek sorunlar buldu: light temada AA altı renkler, contrast
  temada görünmeyen basılı düğme metni, 20 px Checkbox/Radio satırları,
  taşan liste. Hepsi düzeltildi; snapshot'lar yenilendi (piksel farkıyla
  doğrulandı, resimlere bakmadım).
- Kontrast hesabı opaklık, gölge ve görselleri hesaba katmıyor.
- MCP sunucusu yalnızca başsız; pencere açmıyor.

## Sonraki
08 belgeler (README yalnızca var olanı ve ölçüleni söyleyecek), 09 Faz 2
kapısı: senin kararın gerekecek.
