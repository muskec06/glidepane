# Faz 1 ara rapor 2 — 2026-12-09

## Özet
Son rapordan beri 5 adım bitti (04b, 05, 06a, 06b, 06c). Örnek panel artık
`.gp` dosyasından açılıyor ve gerçek pencerede fareyle kullanılıyor. Dilde yazılan
tüm animasyonlar, gölge/blur ve ekranlar arası geçiş çalışıyor; her biri CPU ve
GPU'da sabit zamanlarda snapshot ile test ediliyor. Kalan: 07 (10 referans
animasyon, üç araç) ve 08 faz kapısı.

## Adımlar
| Adım | Sonuç | Commit |
| --- | --- | --- |
| 04b-window-input | Pencerede fare; Xvfb + xdotool ile 6 tıklama kontrolü | e152125 |
| 05-dashboard-gp | Panel `.gp`'den; Rust paneliyle görüntü %1,0 fark | 9c61643 |
| 06a-language-animation | Her özellikte `animate`, enter/leave, grup efektleri | 4508b27 |
| 06b-motion-effects | Keyframe, sıra, stagger; gölge ve blur (iki yolda) | 356eb21 |
| 06c-page-transition | `ui.show(ekran, Slide/Fade)` | ae9e0f9 |

## Ölçümler (CI, Xvfb, aynı çalışmada)
- Tıklama → olay: 2,5 ms x86 / 2,1 ms arm (xdotool dahil).
- `.gp` panel / Rust panel: ilk kare 20,7 / 19,2 ms; bellek 22,0 / 21,4 MB;
  kare 0,377 / 0,348 ms; CPU %3,3 / %3,0 (tam %10 sınırında).
- Kod: `.gp` 89 + Rust bağlayıcı 110 = 199 satır; Slint 408 (0,49x).
- `ui.frame` 0,029 ms (x86). Ölçülmedi: blur maliyeti, gizli ekranların maliyeti.

## Kararlar (senin bıraktığın)
- `group { blur: r }` dilde kaldı (D-025).
- Keyframe/sıra/stagger şimdilik yalnızca Rust API; `.gp` sözdizimi Faz 2'de.

## Riskler
- Gizlenen öğe yerleşimde yer tutuyor; enter/leave `repeat` öğelerinde yok.
- 07'de Slint ve Flutter'da 10 animasyon yazmak büyük iş; bölünebilir.

## Sonraki
07: 10 referans animasyon Glidepane, Slint ve Flutter'da; CI'de kare süreleri,
düşen kareler, CPU/bellek; yan yana videolar. Sonra 08 faz kapısı (senin kararın).
