# Faz 4 ara rapor 3 — 2026-12-13

## Özet
Lansman öncesi eklemeler sürüyor. Ekranlar artık her çözünürlüğe uyuyor,
görüntü ve kamera akışı gösterebiliyor, butonlar gerçek cihazlardaki gibi
(ikonlu, basılı tutarak onaylı). İlk gerçekçi örnek uygulama (pompa HMI)
hazır. Sıradaki: kiosk örneği (01l), sonra şarj istasyonu, termostat,
interkom.

## Adımlar
| Adım | Sonuç | Commit |
| --- | --- | --- |
| 01h | `size: fill`, ekrana göre ölçek (`--scale auto/fit/K`), `--display WxH` | de660c1 |
| 01i | `image` öğesi (PNG, JPEG), uygulama görüntüsü `@ad` (`Ui::set_image`), MCP `image` | e4d967d |
| 01j | 89 Lucide ikonu, ikonlu/büyük/danger Button, HoldButton, Segmented, TileButton, `on hold` | 42fce72 |
| 01k | Pompa HMI örneği: trend, alarmlar, ayar değeri tuş takımı, açma/sıfırlama; `Ui::every` | 6372d83 |

## Ölçümler
- İkili boyutu (x86_64 sanal makine): 5.334.656 → 5.599.152 B (+258 KB;
  bunun 214 KB'ı JPEG çözücü).
- 640x480 görüntüyü her karede güncellemek: 0,005 ms; çizmek medyan 1,2 ms.
- Testler: 144 → 159, hepsi geçiyor. CI: kms, release, yocto başarılı.
- Gerçek kartta ölçüm: yok (06 [DEVICE] bekliyor).

## Kararlar
- D-058: ölçek ve görüntü yüzeyi lansmandan önce; video çözme Glidepane'de yok.
- D-059: `image "@ad"` biçimi, zune-jpeg, sınırlar (16 MP, 64 MB).
- D-060: ikon seti Lucide (ISC); beş örnek uygulama lansmandan önce.

## Riskler
- Yeni ekranlara görsel kota nedeniyle bakılmadı; doğrulama piksel ve sahne
  dökümüyle. Bir sonraki oturumda kontak sayfasıyla bakılmalı.
- `Ui::on` geri çağrıları olay değeri almıyor; örnekler `out` değeri ile
  çözüyor. Lansmandan önce API'ye eklenebilir.
- HoldButton klavyeyle basılı tutulamıyor.

## Senin için
- 06 [DEVICE] ölçümü; 06b herkese açık depo; 07 lisans e-postası.
- Pompa örneğini pencerede görmek için:
  `cargo run -p glidepane --example apps -- pump`
