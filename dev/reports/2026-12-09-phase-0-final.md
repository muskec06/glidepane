# Faz 0 son rapor — 2026-12-09

## Özet
Faz 0'ın 7 adımı tamamlandı. Faz kapısı (scripts/gate_phase0.py) geçti: panel
snapshot'ı CPU ve GPU'da tutuyor, durdurma kriterlerinin hiçbiri tetiklenmedi.
Hedeflerden ikisi tutmadı: GPU yolu Flutter'dan "çok" iyi değil ve GPU ilk
karesi 150 ms'yi aştı. İkisi de yazılım GPU sürücüsünde ölçüldü.

## Üç yönlü tablo (aynı CI çalışması, 800x480, Xvfb, GPU yok)
| | Glidepane CPU | Slint GL | Flutter | Glidepane GPU* |
| --- | --- | --- | --- | --- |
| İlk kare | 17,6 ms | 97,7 ms | 181 ms | 162 ms |
| Kare süresi (medyan) | 0,42 ms | 1,71 ms | 9,7 ms | 6,4 ms |
| CPU kullanımı | %3,3 | %55 | %213 | %105 |
| Bellek | 18 MB | 135 MB | 246 MB | 164 MB |
| Boyut | 9,8 MB (CPU+GPU) | 13,9 MB | 24,4 MB paket | aynı dosya |
\* Yazılım Vulkan (lavapipe); gerçek GPU hızı ölçülmedi.
Tam ekran CPU çizimi Slint'in 1,08x (x86_64) / 1,17x (arm64) katı (hedef ≤2x).
Kod: 730 satır, Slint'te 408 (1,79x; Glidepane'in pencere kodu dahil, sınır 2x).

## Ekran görüntüleri
Slint: img/2026-12-09-phase-0/slint.png · Flutter: img/2026-12-09-phase-0/flutter.png ·
Glidepane: img/2026-12-09-phase-0/glidepane.png. Flutter'a ortalama fark
Slint için 3,6, Glidepane için 4,0 (255 üzerinden; animasyon anı farklı).

## Bu fazda düzeltilen hata
Flutter penceresi 1280x720 açılıyormuş; eski Flutter sayıları geçersiz (D-014).

## Riskler
- Ekran dili henüz yok; kod oranı (1,79x) Faz 1'de dil ile düşmeli.
- vello_gpu genç; Pi 4/5'te çalışması doğrulanmadı ([DEVICE]).
- Animasyon kalitesi henüz yan yana izlenmedi (Faz 1 adım 07).

## Karar senin (faz kapısı)
1. Devam: Faz 1 (ekran dili v0, yerleşim, bağlamalar, 10 referans animasyon).
   Adım dosyaları hazır: dev/steps/phase-1/ (01 dil tasarımı ile başlar).
2. Yön değiştir: HMI kitini Slint veya Flutter üzerine kur.
3. Dur.
