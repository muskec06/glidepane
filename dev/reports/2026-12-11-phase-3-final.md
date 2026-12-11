# Faz 3 final rapor — 2026-12-11

## Özet
Faz 3 (Cihazlar) kapısı CI'da geçti (x86_64 ve arm64, run 48805550550).
`glidepane run` ekrana kompozitörsüz (DRM/KMS) çiziyor, dokunmatik ve tuşları
evdev'den okuyor; x86_64, aarch64 ve armv7 için hazır arşivler ve bir Yocto
katmanı var. Gerçek kartta hiçbir şey ölçülmedi (06 senin isteğinle ertelendi).

## Adımlar (son rapordan beri)
| Adım | Sonuç | Commit |
| --- | --- | --- |
| 05 | Yocto katmanı meta-glidepane; scarthgap ve whinlatter'da ayrıştırma, whinlatter'da tüm kaynaklar indirildi | e22975b |
| 06 | Kart ölçüm betiği hazır; armv7 arşivi (BeagleBone Black); kart koşuları ertelendi | b2fb948, 17e7e7f |
| 07 | Kapı betiği (vkms + uinput, CI), Faz 4 adım taslakları | dc77f96 |

## Kapı (scripts/gate_phase3.py)
- Tüm testler, DRM/KMS (tarama arabelleği = çizim, 4 döndürme, kip kontrolü,
  vblank'e bağlı kareler), dokunmatik/tuş, sürüm derlemesi, Yocto crate
  listesi: hepsi geçti (x86_64 / arm64).
- İkili 5,0 / 3,9 MB (hedef < 10 MB). armv7: 4,1 MB, qemu altında 110 test geçti.
- Süreç başından ekrandaki ilk kareye: 16,0 / 15,8 ms (hedef < 150 ms).
- Kit ekranı 600 kare, kare aralığı p99 16,70 / 17,30 ms (60 Hz).
- Pano çizimi (yalnız değişen bölge) ortanca 0,19 / 0,24 ms.
- Bunların hepsi sanal ekran (vkms) ve sanal giriş aygıtıyla; kart yok.

## Kararlar (benim verdiğim)
- Yocto: kaynaktan derleme yalnız Rust ≥ 1.85 olan sürümlerde (whinlatter+),
  eskilerde hazır ikili tarifi (D-046). Tam imaj derlemesi CI'a sığmıyor.
- armv7 arşivi eklendi, emülatörde test ediliyor (D-047).
- Kart ölçümleri Faz 4 adım 06'ya taşındı (D-048).

## Riskler
- Gerçek kartlarda hız, bellek, dokunmatik gecikmesi bilinmiyor.
- BeagleBone'un ekran sürücüsü 32 bit pikseli desteklemeyebilir (denenmedi).
- Yocto ile tam imaj hiç derlenmedi.

## Senin kararların
1. Devam (Faz 4: yayın) / yön değiştir / dur?
2. Faz 4 taslağı: dev/steps/phase-4/ (sürüm, kanallar, duyuru yerleri,
   ticari lisans iletişimi, HMI kit adı adım 01'de sorulacak).
