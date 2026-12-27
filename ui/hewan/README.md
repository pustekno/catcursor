# Gambar hewan / Animal pictures

Taruh di `ui/hewan/hitam/`: satu WebP transparan per gerakan. Bingkainya berjajar ke kanan, tingginya 240 px, kucingnya menghadap kanan, dan garis lantainya sama di semua gerakan.

Put one transparent WebP per movement in `ui/hewan/hitam/`: frames side by side, 240 px high, facing right, with the floor line at the same height everywhere.

Gerakan / movements: `jalan` (walk), `lari` (run), `duduk` (sit), `terkam` (pounce), `ketik` (type), `tidur` (fall asleep), `tidur-lelap` (asleep).

`gerak.json`: `bingkai` = frames, `fps` = frames per second, `ulang` = loop, `lebar` and `tinggi` = size of one frame.

```json
{
  "jalan": { "bingkai": 18, "fps": 24, "ulang": true, "lebar": 358, "tinggi": 240 },
  "tidur": { "bingkai": 37, "fps": 12, "ulang": false, "lebar": 374, "tinggi": 240 }
}
```
