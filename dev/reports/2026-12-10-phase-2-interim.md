# Faz 2 ara rapor — 2026-12-10

## Özet
Faz 2'nin 4 adımı bitti (01, 02a, 02b, 02c). Kit tasarlandı (20 bileşen, dil
değişiklikleri L1–L8; onayı bana bıraktın, D-030). Giriş bileşenlerinin hepsi
`.gp` ile yazıldı: Button, IconButton, Toggle, Checkbox, Radio, Slider,
TextField. Dile bileşen olayları, klavye odağı ve tek satırlık metin alanı
(`field`) eklendi. Gerçek pencerede klavye, yazma ve sürükleme Xvfb altında
xdotool ile test ediliyor.

## Adımlar
| Adım | Sonuç | Commit |
| --- | --- | --- |
| 01-kit-design | docs/kit-v0.md, 20 bileşenin taslağı ve snapshot'ları | eae9c88 |
| 02a-input-components | `emit name(değer)`, `event.x/.y/.value`, `on drag`, `input`; 7 bileşen | 5729ca7 |
| 02b-focus-keys | `focusable`, `focused`, `on key/focus/blur`, Tab sırası, odak halkası | aa6185d |
| 02c-text-field | `field` öğesi (imleç, seçim, kes/kopyala/yapıştır), TextField, pencere testi | 35c72a5 |

## Ölçümler
- Pencere giriş testi (bu konteyner, Xvfb): 8/8 kontrol geçti — kaydırıcı
  basma ve kutu dışına sürükleme, ok tuşu, Tab + Space, tıklayıp yazma,
  Backspace, Shift, Return ile gönderme, Ctrl+A + Delete.
- Başsız testler: 67 geçti; yeni snapshot'lar: controls_focus_*, fields_*.
- Ölçülmedi: tuştan ekrana gecikme, metin alanının çizim süresi, Pi.

## Riskler
- 02a'daki Slider ray ve tutamacı çizmiyordu (alt öğede `w` kendi genişliği);
  testler değerleri doğruluyordu, resmi değil. 02b'de piksel ölçümüyle bulundu
  ve düzeltildi. Böyle kendine dayanan boyutlar için uyarı 06'da gelecek.
- Resimlere bakmadım (görsel bütçe bitti); snapshot'ları sayısal olarak
  doğruladım. Kit sayfasına (docs/kit/kit-sheet.png) senin bakman iyi olur.
- Metin alanında yanıp sönen imleç, sayı türü, sistem panosu ve IME yok;
  pano şimdilik uygulamanın kendi panosu (`Ui::clipboard`).

## Sonraki
03: görüntü ve yapı bileşenleri (kaydırma, katman, liste dizini, gecikmeli
animasyon: L4–L7). Sonra 04 temalar, 05 canlı yeniden yükleme.
