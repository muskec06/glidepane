# Faz 1 final rapor — 2026-12-10

## Özet
Faz 1 (Motor) bitti, kapı betiği geçti. Dil, yerleşim, metin, animasyon ve efektler
çalışıyor. 10 animasyonda Glidepane hiç kare düşürmedi, en az CPU ve belleği kullandı.
Görünüşü sen yan yana videolardan değerlendireceksin; karar senin.

## Adımlar (son rapordan beri)
| Adım | Sonuç | Commit |
| --- | --- | --- |
| 07a | 10 animasyon Glidepane'de, ölçüm düzeneği, kare dökümleri | cf355f9 |
| 07b | Slint sürümü, üç araca ortak ölçüm kuralı | 40546d2 |
| 07c | Flutter sürümü, yan yana videolar, Slint yerleşim hatası düzeltildi | 96f045d |
| 08 | Kapı betiği (CI), GPU'da `.gp` panel testi, Faz 2 adımları | (bu push) |

## Ölçümler (CI x86_64, Xvfb, animasyon başına 3 × 9 sn; Glidepane / Slint / Flutter)
- Düşen kare (>25 ms, hareket sırasında): 0 / 0 / 11 (yaklaşık 5000 karede).
- Kareler arası süre p99: 16,7–17,4 / 16,1–16,4 / 17,9–31,6 ms → hedef
  (Slint'in 2 katı içinde, Flutter'dan az) 10/10 animasyonda tuttu.
- En yüksek bellek: 19–21 / 122–129 / 232–246 MB → hedef 10/10.
- CPU (tek çekirdek): %0,4–1,2 / %2,3–6,5 / %16–65.
- Kendi çizim süresi 0,03–0,78 / 0,02–0,23 / 1,8–4,9 ms; üçünde aynı şeyi
  ölçmüyor, bu yüzden kıyas kareler arası süreyle. Duruş kareleri aynı (≤ %0,32).
- Panel kodu: `.gp` + bağlayıcı 227 satır, Slint 408 (0,56x; hedef ≤ 1x).

## Kararlar (benim verdiğim)
- 07 üçe bölündü (D-026, D-027). Slint'te yay animasyonu yok, en yakın hazır
  eğrilerle taklit edildi; Flutter'da gerçek yay fiziği var.
- Bir hata yakalandı: Slint ekranları pencerenin ortasına kaymıştı, 07b'nin
  Slint sayıları geçersizdi; düzeltilip yeniden ölçüldü.

## Riskler
- Gizli öğe yerleşimde yer tutuyor; `repeat` öğelerinde enter/leave yok.
- Sayılar yazılımsal GL + Xvfb'de; gerçek GPU/cihaz ölçülmedi (Faz 3).

## Senin kararın
- Videoları izle: bench iş akışının son çalışmasındaki "animations" eki,
  soldan sağa Glidepane | Slint | Flutter.
- Faz 2 (bileşen kiti ve araçlar) adımları hazır: dev/steps/phase-2/.
- Devam / yön değiştir / dur?
