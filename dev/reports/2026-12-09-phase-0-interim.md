# Faz 0 ara rapor — 2026-12-09

## Özet
Faz 0'ın 6 adımından 4'ü bitti (01–04). Rakip analizi, iskelet ve CI, renderer
seçimi ve motor çekirdeği (sahne, reaktif değerler, animasyon saati, kirli
bölge çizimi) hazır. Hâlâ ekran dili (UI dosyası) ve GPU yolu sahneye bağlı değil.

## Adımlar
| Adım | Sonuç | Commit |
| --- | --- | --- |
| 01-landscape | 16 rakip kaynaklı tablo; 5 hedefi birlikte karşılayan yok | b0db2c3 |
| 02-skeleton | Workspace, check.sh, lisans kontrolü, CI x86_64+arm64, Slint/Flutter ölçümü CI'de | 0de9651 |
| 03-render-spike | vello_cpu + vello_gpu seçildi (D-008); femtovg yedek | e8117dd |
| 04-scene | Sahne ağacı, bağlamalar, tween/yay, kirli bölge çizimi | f0416f8 |

## Ölçümler (GitHub sunucuları, GPU yok)
- Tam kare, panel ekranı: vello_cpu 0,61 ms (x86_64) / 0,78 ms (arm64);
  Slint yazılım renderer'ı 0,96 / 0,85 ms.
- Hareketli gösterge: ekranın %10,6'sı yeniden çiziliyor; kare 0,16 ms
  (tam çizim 0,78 ms).
- vello_gpu çıktısı vello_cpu ile en fazla 2/255 fark (aynı görüntü hedefi tuttu).
- Program boyutu: vello_cpu 3,0–3,8 MB; Slint 12–14 MB (birebir değil).
- Ölçülmedi: gerçek GPU hızı, Raspberry Pi üzerinde her şey.

## Riskler
- vello_gpu genç; Pi 4/5'te çalışması doğrulanmadı ([DEVICE] adımı gerekecek).
- GLES 2.0 kartlar (Pi 0–3) yalnızca CPU renderer ile çalışacak.
- Metin her değiştiğinde yeniden şekillendiriliyor; uzun metinlerde maliyeti ölçülmedi.

## Sonraki
05-dashboard: referans paneli tam olarak Glidepane sahnesiyle kurmak ve
Slint/Flutter ile aynı makinede karşılaştırmak. Sonra 06 faz kapısı (senin kararın).
