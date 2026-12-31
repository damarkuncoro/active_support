# Dokumentasi active_support_rs (Rust)

Halaman ini mendokumentasikan fungsi publik pada crate `active_support_rs`.
Format setiap entri: **Apa**, **Mengapa**, **Siapa**, **Kapan**, **Di mana**, **Bagaimana** (5W1H).

Penggunaan umum:

```rust
use active_support_rs::prelude::*;
```

---

## 1. blank (Blank / Present)

| Fungsi | Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|---|
| `is_blank` | Cek apakah nilai kosong/blank | Meniru `blank?` ActiveSupport | Developer | Saat validasi input | Tipe yang impl Blank | Trim string / cek empty koleksi / None |
| `is_present` | Kebalikan `is_blank` | Meniru `present?` | Developer | Saat cek ada nilai | Tipe yang impl Blank | `!is_blank()` |
| `presence` | Kembalikan `Some(self)` jika present | Meniru `presence` | Developer | Saat fallback nilai | Tipe yang impl Blank | Cek present lalu Some |
| `present` | Alias boolean present | Ergonomi | Developer | Saat cek boolean | Tipe yang impl Present | `is_present()` |

---

## 2. str_ext & inflections (StrExt / Inflector)

| Fungsi | Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|---|
| `pluralize` | Bentuk jamak kata | Infleksi ActiveSupport | Developer | Saat buat nama tabel | `str`/`String` | Aturan jamak + irregular/uncountable |
| `singularize` | Bentuk tunggal kata | Infleksi ActiveSupport | Developer | Saat parse nama | `str`/`String` | Hapus akhiran jamak |
| `camelize` | snake_case ke CamelCase | Konvensi Rails | Developer | Saat nama tipe | `str`/`String` | Kapitalisasi tiap segmen |
| `camelize_lower` | CamelCase awal huruf kecil | Konvensi Rails | Developer | Saat nama method | `str`/`String` | Segmen pertama lowercase |
| `camelize_with_first` | Camelize dengan pilihan huruf pertama | Fleksibilitas | Developer | Saat camelize custom | `str`/`String` | Flag first_upper |
| `underscore` | CamelCase ke snake_case | Konvensi Rails | Developer | Saat nama kolom | `str`/`String` | Sisip `_` sebelum kapital |
| `dasherize` | Ganti `_` dengan `-` | URL/slug | Developer | Saat slug | `str`/`String` | `underscore().replace` |
| `titleize` | Judul setiap kata | Tampilan | Developer | Saat tampil judul | `str`/`String` | Split `_`, title case |
| `demodulize` | Ambil nama terakhir setelah `::` | Nama kelas | Developer | Saat nama modul | `str`/`String` | `rsplit("::")` |
| `deconstantize` | Hapus segmen terakhir `::` | Namespace induk | Developer | Saat namespace | `str`/`String` | `rfind("::")` |
| `parameterize` | Slug aman URL | URL | Developer | Saat slug | `str`/`String` | Lowercase + separator |
| `parameterize_default` | Parameterize dengan `-` | Default slug | Developer | Saat slug default | `str`/`String` | `parameterize("-")` |
| `tableize` | Nama tabel dari nama kelas | Konvensi Rails | Developer | Saat nama tabel | `str`/`String` | underscore + pluralize |
| `classify` | Nama kelas dari nama tabel | Konvensi Rails | Developer | Saat nama kelas | `str`/`String` | singularize + camelize |
| `humanize` | Ubah `_` jadi spasi + kapital | Tampilan | Developer | Saat label | `str`/`String` | Replace `_` dengan spasi |
| `foreign_key` | Nama foreign key | Konvensi Rails | Developer | Saat relasi | `str`/`String` | underscore + `_id`/`id` |
| `ordinalize` | Tambah sufiks ordinal | Tampilan angka | Developer | Saat label angka | `str`/`String` | Aturan st/nd/rd/th |
| `squish` | Rapikan spasi | Bersihkan teks | Developer | Saat input teks | `str`/`String` | `split_whitespace().join(" ")` |
| `truncate` | Potong dengan `...` | Batasi panjang | Developer | Saat tampil ringkas | `str`/`String` | Potong char + omission |
| `truncate_with_omission` | Potong dengan omission custom | Batasi panjang | Developer | Saat tampil ringkas | `str`/`String` | Potong char + omission |
| `truncate_words` | Potong berdasar kata | Batasi kata | Developer | Saat ringkasan | `str`/`String` | Split whitespace |
| `truncate_words_with_omission` | Potong kata + omission custom | Batasi kata | Developer | Saat ringkasan | `str`/`String` | Split whitespace |
| `remove` | Hapus pola | Bersihkan teks | Developer | Saat filter teks | `str`/`String` | `replace(pattern, "")` |
| `indent` | Indentasi 2 spasi | Format teks | Developer | Saat format | `str`/`String` | Tambah pad per baris |
| `indent_with` | Indentasi custom | Format teks | Developer | Saat format | `str`/`String` | Tambah pad custom |
| `at` | Karakter pada indeks | Akses karakter | Developer | Saat akses | `str`/`String` | Indeks char, negatif dari akhir |
| `from` | Substring dari indeks | Akses substring | Developer | Saat akses | `str`/`String` | Slice char dari indeks |
| `to` | Substring sampai indeks | Akses substring | Developer | Saat akses | `str`/`String` | Slice char sampai indeks |
| `first` | N karakter pertama | Akses prefix | Developer | Saat akses | `str`/`String` | Take n char |
| `last` | N karakter terakhir | Akses suffix | Developer | Saat akses | `str`/`String` | Take last n char |
| `strip_heredoc` | Hapus indentasi umum | Format heredoc | Developer | Saat format | `str`/`String` | Hitung min indent |

---

## 3. array_ext (ArrayExt)

| Fungsi | Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|---|
| `second` | Elemen indeks 1 | Ergonomi | Developer | Saat akses | slice `[T]` | `get(1)` |
| `third` | Elemen indeks 2 | Ergonomi | Developer | Saat akses | slice `[T]` | `get(2)` |
| `fourth` | Elemen indeks 3 | Ergonomi | Developer | Saat akses | slice `[T]` | `get(3)` |
| `fifth` | Elemen indeks 4 | Ergonomi | Developer | Saat akses | slice `[T]` | `get(4)` |
| `forty_two` | Elemen indeks 41 | Easter egg Rails | Developer | Saat akses | slice `[T]` | `get(41)` |
| `from` | Slice dari indeks | Akses rentang | Developer | Saat akses | slice `[T]` | Slice char-aware index |
| `to` | Slice sampai indeks | Akses rentang | Developer | Saat akses | slice `[T]` | Slice sampai indeks |
| `many` | `len > 1` | Cek banyak elemen | Developer | Saat validasi | slice `[T]` | `len() > 1` |
| `sole` | Satu-satunya elemen | Cek tunggal | Developer | Saat validasi | slice `[T]` | Some jika len==1 |
| `without` | Hapus nilai tertentu | Filter | Developer | Saat filter | slice `[T]` | Filter bukan values |
| `compact_blank` | Hapus elemen blank | Bersihkan array | Developer | Saat filter | slice `[T]` | Filter present |
| `split` | Bagi berdasar nilai | Partisi | Developer | Saat partisi | slice `[T]` | Kelompokkan antar separator |
| `in_groups` | Bagi ke N grup | Partisi | Developer | Saat partisi | slice `[T]` | Distribusi merata |
| `in_groups_of` | Bagi per ukuran | Partisi | Developer | Saat partisi | slice `[T]` | Chunk size |
| `to_sentence` | Gabung jadi kalimat | Tampilan | Developer | Saat tampil | slice `[T]` | Join dengan koma dan `and` |

---

## 4. hash_ext (HashExt / helpers)

| Fungsi | Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|---|
| `reverse_merge` | Merge dengan prioritas self | Default hash | Developer | Saat default | `HashMap<K,V>` | Self menimpa other |
| `slice` | Ambil key tertentu | Subset | Developer | Saat subset | `HashMap<K,V>` | Clone key yang ada |
| `except` | Hapus key tertentu | Subset | Developer | Saat subset | `HashMap<K,V>` | Remove keys |
| `assert_valid_keys` | Validasi key | Keamanan | Developer | Saat validasi | `HashMap<K,V>` | Cek semua key valid |
| `stringify_keys` | Key jadi String | Normalisasi | Developer | Saat normalisasi | `HashMap<K,V>` | ToString key |
| `merge` | Merge (other menimpa) | Gabung hash | Developer | Saat gabung | `HashMap<K,V>` | Insert other |
| `deep_merge` | Merge rekursif JSON | Gabung nested | Developer | Saat gabung | `serde_json::Value` | Rekursif object |
| `deep_transform_keys` | Transform key rekursif | Normalisasi | Developer | Saat transform | `serde_json::Value` | Rekursif + f |
| `deep_transform_values` | Transform value rekursif | Normalisasi | Developer | Saat transform | `serde_json::Value` | Rekursif + f leaf |
| `compact` (HashOptionExt) | Hapus None | Bersihkan hash | Developer | Saat filter | `HashMap<String,Option<V>>` | filter_map Some |

---

## 5. numeric_ext (NumericExt / DurationExt)

| Fungsi | Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|---|
| `bytes` | Ukuran byte | Utilitas | Developer | Saat ukuran | integer/float | Identitas |
| `kilobytes`..`exabytes` | Konversi ukuran | Utilitas | Developer | Saat ukuran | integer/float | Kali 1024^n |
| `seconds`..`years` | Durasi waktu | Utilitas waktu | Developer | Saat waktu | integer/float | chrono Duration |
| `ago` | Waktu lalu | Utilitas waktu | Developer | Saat waktu | number/Duration | now - durasi |
| `since` | Waktu setelah base | Utilitas waktu | Developer | Saat waktu | number/Duration | base + durasi |
| `until` | Waktu sebelum base | Utilitas waktu | Developer | Saat waktu | number/Duration | base - durasi |

---

## 6. time_ext (TimeExt / DateExt)

| Fungsi | Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|---|
| `beginning_of_day` | Awal hari 00:00 | Rentang waktu | Developer | Saat rentang | `DateTime<Utc>` | Tanggal + 00:00 |
| `end_of_day` | Akhir hari 23:59:59.999 | Rentang waktu | Developer | Saat rentang | `DateTime<Utc>` | Tanggal + akhir |
| `middle_of_day` | Tengah hari 12:00 | Utilitas | Developer | Saat waktu | `DateTime<Utc>` | Tanggal + 12:00 |
| `beginning_of_week` | Awal minggu (Senin) | Rentang waktu | Developer | Saat rentang | `DateTime<Utc>`/`NaiveDate` | Mundur ke Senin |
| `end_of_week` | Akhir minggu (Minggu) | Rentang waktu | Developer | Saat rentang | `DateTime<Utc>`/`NaiveDate` | Maju ke Minggu |
| `beginning_of_month` | Awal bulan | Rentang waktu | Developer | Saat rentang | `DateTime<Utc>`/`NaiveDate` | Hari 1 |
| `end_of_month` | Akhir bulan | Rentang waktu | Developer | Saat rentang | `DateTime<Utc>`/`NaiveDate` | Hari terakhir |
| `beginning_of_quarter` | Awal kuartal | Rentang waktu | Developer | Saat rentang | `DateTime<Utc>`/`NaiveDate` | Bulan pertama kuartal |
| `end_of_quarter` | Akhir kuartal | Rentang waktu | Developer | Saat rentang | `DateTime<Utc>`/`NaiveDate` | Bulan terakhir kuartal |
| `beginning_of_year` | Awal tahun | Rentang waktu | Developer | Saat rentang | `DateTime<Utc>`/`NaiveDate` | 1 Jan |
| `end_of_year` | Akhir tahun | Rentang waktu | Developer | Saat rentang | `DateTime<Utc>`/`NaiveDate` | 31 Des |
| `monday` | Senin minggu ini | Utilitas | Developer | Saat akses | `DateTime<Utc>`/`NaiveDate` | beginning_of_week |
| `sunday` | Minggu minggu ini | Utilitas | Developer | Saat akses | `DateTime<Utc>`/`NaiveDate` | end_of_week date |
| `next_day` | Tambah hari | Navigasi | Developer | Saat navigasi | `DateTime<Utc>`/`NaiveDate` | + Duration days |
| `prev_day` | Kurang hari | Navigasi | Developer | Saat navigasi | `DateTime<Utc>`/`NaiveDate` | - Duration days |
| `next_week` | Tambah minggu | Navigasi | Developer | Saat navigasi | `DateTime<Utc>` | + Duration weeks |
| `prev_week` | Kurang minggu | Navigasi | Developer | Saat navigasi | `DateTime<Utc>` | - Duration weeks |
| `next_month` | Tambah bulan | Navigasi | Developer | Saat navigasi | `DateTime<Utc>`/`NaiveDate` | checked_add_months |
| `prev_month` | Kurang bulan | Navigasi | Developer | Saat navigasi | `DateTime<Utc>`/`NaiveDate` | checked_sub_months |
| `next_year` | Tambah tahun | Navigasi | Developer | Saat navigasi | `DateTime<Utc>`/`NaiveDate` | with_year |
| `prev_year` | Kurang tahun | Navigasi | Developer | Saat navigasi | `DateTime<Utc>`/`NaiveDate` | with_year |
| `next_quarter` | Tambah kuartal | Navigasi | Developer | Saat navigasi | `DateTime<Utc>` | +3 bulan |
| `prev_quarter` | Kurang kuartal | Navigasi | Developer | Saat navigasi | `DateTime<Utc>` | -3 bulan |
| `seconds_since_midnight` | Detik sejak tengah malam | Utilitas | Developer | Saat akses | `DateTime<Utc>` | num_seconds_from_midnight |
| `seconds_until_end_of_day` | Detik sampai akhir hari | Utilitas | Developer | Saat akses | `DateTime<Utc>` | 86400 - since_midnight |
| `all_day` | Rentang satu hari | Query rentang | Developer | Saat query | `DateTime<Utc>` | (begin, end) |
| `all_week` | Rentang satu minggu | Query rentang | Developer | Saat query | `DateTime<Utc>` | (begin, end) |
| `all_month` | Rentang satu bulan | Query rentang | Developer | Saat query | `DateTime<Utc>` | (begin, end) |
| `all_quarter` | Rentang satu kuartal | Query rentang | Developer | Saat query | `DateTime<Utc>` | (begin, end) |
| `all_year` | Rentang satu tahun | Query rentang | Developer | Saat query | `DateTime<Utc>` | (begin, end) |
| `advance` | Maju mundur komponen waktu | Manipulasi | Developer | Saat manipulasi | `DateTime<Utc>` | Tambah hari/bulan/tahun/jam/menit/detik |
| `to_fs` | Format string waktu | Tampilan | Developer | Saat tampil | `DateTime<Utc>` | Match format (db, rfc3339, dll) |

---

## 7. enumerable_ext (EnumerableExt)

| Fungsi | Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|---|
| `sum` | Jumlah elemen | Agregasi | Developer | Saat agregasi | slice `[T]` | `iter().sum()` |
| `index_by` | Map key ke elemen | Indexing | Developer | Saat index | slice `[T]` | HashMap dari f |
| `group_by` | Kelompokkan elemen | Pengelompokan | Developer | Saat grouping | slice `[T]` | HashMap<K, Vec<T>> |
| `pluck` | Ambil field dari tiap elemen | Proyeksi | Developer | Saat proyeksi | slice `[T]` | map f |
| `exclude` | Tidak mengandung nilai | Cek keanggotaan | Developer | Saat validasi | slice `[T]` | `!any(eq)` |
| `tally` | Hitung kemunculan | Statistik | Developer | Saat statistik | slice `[T]` | HashMap<T, count> |
| `minimum` | Nilai terkecil | Agregasi | Developer | Saat agregasi | slice `[T]` | `iter().min()` |
| `maximum` | Nilai terbesar | Agregasi | Developer | Saat agregasi | slice `[T]` | `iter().max()` |

---

## 8. object_ext (ObjectExt)

| Fungsi | Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|---|
| `is_in` | Cek keanggotaan di koleksi | Ergonomi | Developer | Saat validasi | Tipe yang impl ObjectExt | `collection.contains` |
| `presence_cloned` | Clone jika present | Ergonomi | Developer | Saat fallback | Tipe Clone + Blank | Clone jika present |
| `to_query` | Serialisasi JSON jadi query string URL | Meniru `Object#to_query` | Developer | Saat bangun URL | `serde_json::Value` | CGI-escape + sort key |
| `to_query_with_namespace` | Query string dengan namespace | Meniru `Hash#to_query(ns)` | Developer | Saat bangun URL | `serde_json::Value` | Prefix `ns[key]` |

---

## 9. range_ext (RangeExt)

| Fungsi | Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|---|
| `overlaps` / `overlap` | Cek dua rentang beririsan | Meniru `Range#overlap?` | Developer | Saat jadwal/rentang | `Range<T>`, `RangeInclusive<T>` | Bandingkan start/end |
| `covers_range` | Cek rentang melingkupi rentang lain | Meniru `Range#cover?` | Developer | Saat validasi | `Range<T>`, `RangeInclusive<T>` | `outer.start <= inner.start && ...` |
| `sole_item` | Ambil satu-satunya elemen rentang | Meniru `Range#sole` | Developer | Saat validasi | Rentang iterable | `Ok(x)` atau `SoleItemExpectedError` |
| `to_fs` | Format rentang (`"db"` → `BETWEEN`) | Meniru `Range#to_fs` | Developer | Saat SQL/format | `Range<T>`, `RangeInclusive<T>` | Match format string |

---

## 10. pathname_ext (PathnameExt)

| Fungsi | Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|---|
| `existence` | `Some(path)` jika file ada | Meniru `Pathname#existence` | Developer | Saat cek file | `Path`, `PathBuf` | `path.exists()` |

---

## 11. string_inquirer, environment_inquirer & array_inquirer

| Tipe / Fungsi | Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|---|
| `StringInquirer` | Wrapper `String` dengan `is("...")` | Meniru `StringInquirer` | Developer | Saat cek env/mode | `str_ext::inquiry` | Bandingkan string |
| `EnvironmentInquirer` | Wrapper env (`is_development`, `is_test`, `is_production`, `is_local`) | Meniru `EnvironmentInquirer` | Developer | Saat cek env | App config | Tolak `"local"` |
| `ArrayInquirer<T>` | Wrapper `Vec<T>` dengan `any`, `any_of`, `is` | Meniru `ArrayInquirer` | Developer | Saat cek daftar | `array_ext::inquiry` | Cari match string |

---

## 12. number_helper

| Fungsi | Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|---|
| `number_to_delimited` | Format angka dengan pemisah ribuan | Tampilan angka | Developer | Saat render UI | `f64` | Sisip delimiter tiap 3 digit |
| `number_to_rounded` | Pembulatan presisi desimal | Tampilan angka | Developer | Saat render UI | `f64` | `format!("{:.prec$}")` |
| `number_to_percentage` | Format persentase | Tampilan angka | Developer | Saat render UI | `f64` | Rounded + `%` |
| `number_to_currency` | Format mata uang | Tampilan harga | Developer | Saat render UI | `f64` | Unit + delimited + frac |
| `number_to_human_size` | Format byte (KB/MB/GB/...) | Tampilan ukuran | Developer | Saat ukuran file | `f64` | Basis 1024 |
| `number_to_human` | Format Thousand/Million/Billion/... | Tampilan ringkas | Developer | Saat statistik | `f64` | Skala 10^3 |
| `number_to_phone` | Format nomor telepon | Tampilan kontak | Developer | Saat render UI | `&str` | Country code + area + ext |

---

## 13. hash_with_indifferent_access & ordered_options

| Tipe | Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|---|
| `HashWithIndifferentAccess<V>` | Map key `&str`/`String` seragam | Meniru HWIA Rails | Developer | Saat params/config | `HashMap<String, V>` | Terima `AsRef<str>` / `Into<String>` |
| `OrderedOptions<V>` | Options terurut berdasar penyisipan | Meniru `OrderedOptions` | Developer | Saat konfigurasi | `Vec<String>` + `HashMap` | Simpan urutan kunci |

---

## 14. security_utils, parameter_filter, backtrace_cleaner & file_atomic

| Tipe / Fungsi | Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|---|
| `fixed_length_secure_compare` | Banding constant-time panjang tetap | Cegah timing attack | Developer | Saat cek token | `security_utils` | Akumulasi XOR byte |
| `secure_compare` | Banding constant-time panjang variabel | Cegah timing attack | Developer | Saat cek secret | `security_utils` | Cek len + fixed compare |
| `ParameterFilter` | Sensor nilai kunci sensitif (`[FILTERED]`) | Keamanan log | Developer | Saat log params | `serde_json::Value` | Match substring / dot path |
| `BacktraceCleaner` | Filter & silence baris backtrace | Rapikan error log | Developer | Saat debug | `backtrace_cleaner` | Jalankan filter lalu silencer |
| `atomic_write` | Tulis file atomik via temp + rename | Cegah file korup | Developer | Saat simpan file | `file_atomic` | Create temp + `sync_all` + `rename` |

---

## 15. duration, cache, notifications, event_reporter, error_reporter, callbacks, tagged_logging, benchmark, lazy_load_hooks, file_update_checker, execution_context & deprecation

| Tipe / Fungsi | Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|---|
| `ActiveDuration` | Durasi kalender + `iso8601` / `parse` | Meniru `ActiveSupport::Duration` | Developer | Saat olah durasi | `duration` | Simpan Y/M/W/D/H/M/S |
| `CacheStore` / `MemoryStore` | Cache in-memory thread-safe + TTL | Meniru `Cache::MemoryStore` | Developer | Saat caching | `cache` | `Arc<Mutex<HashMap>>` + `Instant` |
| `Notifications` | Pub/sub instrumentasi | Meniru `Notifications` | Developer | Saat tracing | `notifications` | Measure + kirim `Event` |
| `EventReporter` | Pelapor event terstruktur | Meniru `EventReporter` | Developer | Saat observability | `event_reporter` | Context + `EventRecord` |
| `ErrorReporter` | Pelapor error (`handle` / `record`) | Meniru `ErrorReporter` | Developer | Saat error handling | `error_reporter` | Severity + subscriber |
| `CallbackChain<T>` | Hook `before` (haltable) & `after` | Meniru `Callbacks` | Developer | Saat lifecycle | `callbacks` | `before` forward, `after` reverse |
| `TagStack` | Formatter prefix tag log | Meniru `TaggedLogging::TagStack` | Developer | Saat logging | `tagged_logging` | `[tag1] [tag2] msg` |
| `benchmark` | `measure`, `realtime`, `realtime_ms` | Meniru `Benchmark` | Developer | Saat profiling | `benchmark` | `Instant::now()` |
| `LazyLoadHooks<T>` | Registry hook `on_load` / `run_load_hooks` | Meniru `LazyLoadHooks` | Developer | Saat init modular | `lazy_load_hooks` | Simpan hook + base loaded |
| `FileUpdateChecker` | Deteksi perubahan file/mtime | Meniru `FileUpdateChecker` | Developer | Saat reload config | `file_update_checker` | Banding count & max `mtime` |
| `ExecutionContext` | Konteks scoped dengan `with_values` | Meniru `ExecutionContext` | Developer | Saat request context | `execution_context` | Pulihkan nilai lama |
| `Deprecation` | Pelapor peringatan deprecation | Meniru `Deprecation` | Developer | Saat transisi API | `deprecation` | Handler + mode `silence` |

---

### Perilaku batas dan ISO 8601

| Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|
| Integer, tanggal, waktu, durasi, dan TTL memiliki fallback untuk nilai di luar rentang. | Menjaga input ekstrem agar tidak overflow atau panic. | Pengguna crate dan kontributor. | Saat nilai numerik atau pergeseran waktu sangat besar. | `numeric_ext`, `time_ext`, `duration`, dan `cache`. | Integer dijepit ke batas `i64`; operasi tanggal mengembalikan nilai asal; operasi `ActiveDuration` menjepit nilai; TTL di luar rentang `Instant` tidak kedaluwarsa. |
| Serializer mengeluarkan representasi ISO 8601 untuk durasi bertanda. | Membuat serialisasi negatif dapat dibaca parser ISO 8601. | Pengguna `ActiveDuration`. | Saat menyimpan atau mengirim durasi. | `ActiveDuration::iso8601()` dan `duration::to_iso8601`. | Komponen yang semuanya negatif memakai tanda global seperti `-P2D`. Komponen campuran tanda diratakan menjadi detik total karena ISO 8601 tidak mendukung tanda berbeda per komponen; bulan/tahun mengikuti pendekatan `in_seconds()`. |

## 16. Tambahan inflections & core_ext

- **`inflections`**: `ordinal`, `upcase_first`, `transliterate` (tersedia sebagai fungsi modul dan method trait `Inflector`).
- **`str_ext`**: `exclude`, `truncate_bytes`, `inquiry`.
- **`array_ext`**: `second_to_last`, `third_to_last`, `including`, `excluding`, `inquiry`, `wrap`, `extract`.
- **`hash_ext`**: `with_defaults`, `compact_blank`, `transform_keys`, `transform_values`, `deep_merge_with`.
- **`enumerable_ext`**: `index_with`, `pick`, `many_with`, `in_order_of`.
- **`numeric_ext::IntegerExt`**: `is_multiple_of`, `ordinal`, `ordinalize`.
- **`blank`**: implementasi `Blank` untuk `Path` dan `PathBuf`.

---

Catatan: Trait `StrExt` mensyaratkan `Inflector + Blank`; `ObjectExt` mensyaratkan `Blank`.  
Gunakan prelude untuk mengimpor semua trait sekaligus.

---

# Cara Penggunaan (How to Use)

## 1. Tambahkan dependensi

Di `Cargo.toml` proyek Anda:

```toml
[dependencies]
active_support_rs = { path = "../active_support" }
# atau dari crates.io jika sudah dipublikasikan:
# active_support_rs = "0.1"
```

## 2. Impor trait

Gunakan prelude untuk mengimpor semua trait sekaligus:

```rust
use active_support_rs::prelude::*;
```

Atau impor trait tertentu:

```rust
use active_support_rs::{StrExt, Blank, NumericExt};
```

## 3. Panggil method pada nilai

Karena Rust tidak mendukung monkey-patching, method dipanggil melalui trait. Pastikan trait berada dalam scope.

```rust
let s = "hello_world";
println!("{}", s.camelize()); // HelloWorld
```

---

# Contoh Penggunaan (Usage Examples)

## Blank / Present

```rust
use active_support_rs::prelude::*;

fn main() {
    let text = "   ";
    println!("blank? {}", text.is_blank());        // true
    println!("present? {}", "hi".is_present());    // true
    println!("{:?}", "".presence());              // None
    println!("{:?}", "ok".presence());            // Some("ok")
}
```

## String Inflections

```rust
use active_support_rs::prelude::*;

fn main() {
    println!("{}", "post".pluralize());            // posts
    println!("{}", "posts".singularize());         // post
    println!("{}", "foo_bar".camelize());          // FooBar
    println!("{}", "FooBar".underscore());        // foo_bar
    println!("{}", "foo_bar".dasherize());        // foo-bar
    println!("{}", "foo_bar".titleize());         // Foo Bar
    println!("{}", "Admin::Post".demodulize());   // Post
    println!("{}", "Admin::Post".deconstantize());// Admin
    println!("{}", "Foo Bar".parameterize("-"));  // foo-bar
    println!("{}", "egg_and_ham".classify());     // EggAndHam
    println!("{}", "employee_salary".humanize());// Employee salary
    println!("{}", "Message".foreign_key(true));  // message_id
    println!("{}", "1".ordinalize());             // 1st
    println!("{}", "foo  bar".squish());          // foo bar
    println!("{}", "hello world".truncate(8));    // hello...
    println!("{}", "a\n  b".strip_heredoc());    // a\n  b
}
```

## Array

```rust
use active_support_rs::prelude::*;

fn main() {
    let v = [1, 2, 3, 4];
    let s = &v[..];
    println!("{:?}", s.second());                 // Some(2)
    println!("{:?}", s.without(&[2]));           // [1, 3, 4]
    println!("{}", s.to_sentence());             // 1, 2, 3 and 4
    println!("{}", s.many());                    // true
    println!("{:?}", s.in_groups(2));            // [[1, 2], [3, 4]]
    println!("{:?}", s.split(&2));               // [[1], [3, 4]]
}
```

## Hash

```rust
use active_support_rs::prelude::*;
use std::collections::HashMap;

fn main() {
    let mut h: HashMap<String, i32> = HashMap::new();
    h.insert("a".into(), 1);
    let sl = h.slice(&["a".to_string()]);
    println!("{:?}", sl.get("a"));               // Some(1)
    println!("{:?}", h.except(&["a".to_string()]));// {}
    println!("{:?}", h.assert_valid_keys(&["a".to_string()])); // Ok(())

    // deep merge JSON
    use serde_json::json;
    use active_support_rs::hash_ext::deep_merge;
    let a = json!({"a": {"b": 1}, "c": 2});
    let b = json!({"a": {"d": 3}, "c": 4});
    let m = deep_merge(&a, &b);
    println!("{}", m);                            // {"a":{"b":1,"d":3},"c":4}
}
```

## Numeric

```rust
use active_support_rs::prelude::*;
use chrono::Utc;

fn main() {
    println!("{}", 5.kilobytes());                // 5120
    let d = 2.days();
    println!("{}", d.num_days());                // 2
    println!("{}", 3.days().ago());              // now - 3 days
    let base = Utc::now();
    println!("{}", 1.hours().since(base));       // base + 1 hour
}
```

## Time / Date

```rust
use active_support_rs::prelude::*;
use chrono::{Utc, NaiveDate, Timelike};

fn main() {
    let t = Utc::now();
    let b = t.beginning_of_day();
    println!("hour = {}", b.hour());             // 0
    println!("{}", t.to_fs("rfc3339"));          // RFC3339 string
    println!("{:?}", t.all_day());               // (begin, end)

    let d = NaiveDate::from_ymd_opt(2024, 2, 29).unwrap();
    println!("{}", d.end_of_month());            // 2024-02-29
    println!("{}", d.next_month(1));             // 2024-03-29
}
```

## Enumerable

```rust
use active_support_rs::prelude::*;

fn main() {
    let v = [1, 2, 2, 3];
    let s = &v[..];
    println!("{}", s.sum());                     // 8
    println!("{:?}", s.tally());                 // {1:1,2:2,3:1}
    println!("{:?}", s.minimum());               // Some(1)
    println!("{:?}", s.maximum());               // Some(3)
    let g = s.group_by(|x| *x % 2);
    println!("{:?}", g);                         // {0:[2,2],1:[1,3]}
    let idx = s.index_by(|x| *x);
    println!("{:?}", idx);                       // {1:1,2:2,3:3}
}
```

## Object

```rust
use active_support_rs::prelude::*;

fn main() {
    let v = [1, 2, 3];
    println!("{}", 2.is_in(&v));                 // true
    println!("{:?}", 0_i32.presence_cloned());  // None
    println!("{:?}", 5_i32.presence_cloned());  // Some(5)
}
```

---

## Tips

- Jika method ambigu (mis. `without`, `many`) karena beberapa trait mengimplementasikannya, panggil secara eksplisit: `active_support_rs::ArrayExt::without(&s, &[2])`.
- Pastikan trait (`StrExt`, `Blank`, dll.) berada dalam scope, jika tidak method tidak tersedia.
- Gunakan `prelude::*` untuk kemudahan.
