# Faz 2 ara rapor 2 — 2026-12-10

## Özet
Faz 2'de 8 adım bitti (01, 02a–c, 03a–c, 04). Kitin 20 bileşeni `.gp` ile
yazıldı: giriş, görüntü, katman (diyalog, bildirim, açılır menü), kaydırma ve
sayfa yığını. 04 ile kit tamamen tema token'larından besleniyor; üç tema var
(dark, light, contrast) ve çalışma anında renkler animasyonla geçiyor.

## Adımlar
| Adım | Sonuç | Commit |
| --- | --- | --- |
| 03a-display | `repeat item, i`, `list[i]`, `delay`, `loop`; 8 görüntü bileşeni | 0a723e7 |
| 03b-overlays | `layer: overlay`, `on outside`; Dialog, Toast, Dropdown, Tooltip | 8f77223 |
| 03c-scroll-bench | `scroll` öğesi (tekerlek, sürükleme, ivme), Push/Pop geçişi, kit ölçümü | 9c40916 |
| 04-themes | Token'lar reaktif, `Ui::set_theme`, 3 tema, galeri ekranı | baa9002 |

## Ölçümler
- Kit ekranı ve gösterge paneli (CI x86_64): ui_frame p99 0,27 / 0,18 ms;
  CPU çizim p99 4,2 / 0,6 ms. aarch64 CPU çizim p99 5,25 / 0,50 ms.
- GPU: CI'da yalnızca yazılım Vulkan'ı var (medyan 18,0 / 15,7 ms); gerçek
  GPU ölçülmedi.
- Tema geçişi: testle doğrulandı (300 ms'de doğrusal, 150 ms'de tam ortada);
  geçişin kare maliyeti ölçülmedi.
- Testler: 87 geçti; yeni snapshot'lar display_*, overlays_*, scrolling_*,
  themes_gallery_{dark,light,contrast}.

## Riskler
- Kit ekranında CPU çizim p99 panelden ~7 kat yavaş (geniş alanda hareket eden
  bant); 60 Hz bütçesinin içinde ama Pi'de ölçülmedi.
- Resimlere bakmadım (görsel bütçe bitti); snapshot'lar piksel sayımıyla
  doğrulandı. Galeri resimlerine (snapshots/themes_gallery_*.png) senin bir
  bakman iyi olur: renk uyumu ve yerleşim gözle kontrol edilmedi.
- Tema seçimi yalnızca uygulamadan (Rust API); `.gp` içinden tema değiştirmek
  yok. Bazı yarıçaplar (daire şekilleri, odak halkaları) bilerek sabit.

## Sonraki
05 canlı yeniden yükleme (tema korunarak), 06 sahne dökümü ve uyarılar
(kendine dayanan boyut, repeat taşması), 07 MCP sunucusu, 08 belgeler, 09 kapı.
