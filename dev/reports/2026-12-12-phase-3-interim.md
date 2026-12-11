# Faz 3 ara rapor — 2026-12-12

## Özet
Faz 3'ün ilk dört adımı bitti. Glidepane artık kompozitör olmadan doğrudan
ekrana (DRM/KMS) çiziyor, dokunmatik ve klavye girdisini okuyor; x86_64 ve
aarch64 için kopyala-çalıştır arşivler CI'da üretiliyor. Gerçek kartta henüz
hiçbir şey ölçülmedi.

## Adımlar
| Adım | Sonuç | Commit |
| --- | --- | --- |
| 01 | Kapsam: Pi 4/5, i.MX 8M, RK3566/3568, x86_64 PC; önce DRM/KMS; yalnız Yocto katmanı | eca6b6c |
| 02 | `glidepane run`: çift tampon, vblank'te çevirme, döndürme, ekran geri okuma | df84f74 |
| 03 | Dokunmatik (çok dokunuş) ve tuşlar evdev'den; sanal aygıtlarla test | 6f5545c |
| 04 | Debian 11'de derlenen ikililer + fontlar; boyut ve açılış ölçümü | e250046 |

## Ölçümler (CI, kernel sanal ekranı vkms 1024x768 60 Hz; x86_64 / aarch64)
- Kare aralığı p99 16,70 / 16,75 ms; çizim p99 0,12 / 0,13 ms (hareketli kit ekranı).
- Süreç başlangıcından ilk kareye 15,9 / 15,9 ms.
- İkili 5,0 / 3,9 MB (arşiv 3,3 / 3,0 MB); hedef 10 MB altı tuttu.
- Ekran tamponundan geri okunan görüntü, başsız çizimle 4 döndürmede piksel piksel aynı.

## Kararlar (benim verdiğim)
- D-043/044: DRM için saf Rust `drm` paketi; girdi libinput olmadan doğrudan evdev.
- D-045: opt-level 3 kaldı (s/z 1,1–1,3 MB kazandırıyor ama çizim ~2 kat yavaş);
  musl yerine glibc 2.31 (musl'de çizim p99 %28 yavaş).

## Riskler
- CI makinelerinde vkms dışında başka ekran kartları da var; ilk ölçümüm yanlış
  karttan alınmıştı, fark edip düzelttim ve yeniden ölçtüm.
- KMS'te fare, sonradan takılan girdi aygıtı ve çok parmak hareketi yok.
- Gerçek GPU, gerçek dokunmatik gecikmesi ve kart sayıları yok (adım 06).

## Senin için
- Adım 06 [DEVICE]: elindeki kartlarda tek komutluk ölçümü çalıştırman gerekecek.
- Sıradaki: 05 Yocto katmanı.
