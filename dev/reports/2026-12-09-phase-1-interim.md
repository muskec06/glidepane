# Faz 1 ara rapor — 2026-12-09

## Özet
Faz 1'in 4 adımı bitti (01, 02, 03, 04a). Ekran dili (`.gp`) tasarlandı ve onaylandı,
ayrıştırıcı ve denetleyici, yerleşim (row/column/grid, metin ölçümü) ve artık
çalışan ekran var: `.gp` dosyası yükleniyor, değerler `ui.set` ile giriyor,
tıklamalar `ui.on` ile çıkıyor. Gerçek pencerede fare girişi 04b'de.

## Adımlar
| Adım | Sonuç | Commit |
| --- | --- | --- |
| 01-language-design | v0 sözdizimi, `.gp` uzantısı onaylandı; panel 89 satır (Slint 212) | ade5943 |
| 02-parser | Bağımlılıksız ayrıştırıcı, hata + öneri, JSON hata ve şema (ajanlar için) | d7d3943 |
| 03-layout-text | taffy üzerinde yerleşim, metin ölçme ve "…" ile kesme | ccb0b2b |
| 04a-bindings-events | İfade değerlendirici, çalışan ekran, başsız tıklama testi | 63b0cf7 |

## Ölçümler
- Panel yükleme (oku + ayrıştır + denetle): 0,22 ms x86_64 / 0,24 ms arm64 (CI).
- Yerleşim, kare başına: p99 0,039 / 0,033 ms (CI).
- `.gp` panel, 600 kare (bu konteyner, CI sonucu handoff notunda):
  kare güncelleme medyan 0,03 ms; kirli alan %16,5, Rust panelinde %18,6.
  Fark tek bir kutudan: RPM yazısı `.gp`'de 230 px, Rust'ta 290 px genişlikte.
  Son kare Rust panelinden piksellerin %1,4'ünde farklı (metin konumları).
- Ölçülmedi: gerçek pencerede tıklama gecikmesi, Pi üzerinde her şey.

## Riskler
- "±%1 kirli alan" ölçütü harfiyen tutmadı (−2 puan); `.gp` daha az çiziyor,
  sebep yukarıda. Kabul edilebilir saydım; itiraz edersen Rust paneli
  aynı kutuya çekilebilir.
- `if` şimdilik sadece gizliyor, yerleşimde yer tutuyor; renk animasyonu anlık (06'da).
- Değişen liste üzerinde `repeat` henüz yok.

## Sonraki
04b: winit ile pencerede fare, Xvfb altında xdotool ile tıklama testi.
Sonra 05 (paneli `.gp` ile tam kurmak), 06–07 animasyon, 08 faz kapısı.
