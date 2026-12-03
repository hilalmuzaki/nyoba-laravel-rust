# Nyoba Laravel Rust

## Langkah-langkah CRUD
1. Tentukan data yang dikelola

Tentukan field-nya, misalnya Post punya title dan body.

2. Buat migration dan model

Tambahkan tabel posts di database/migrations/, lalu definisikan model di src/models/post.rs dan daftarkan di src/models/mod.rs. Setelah itu jalankan: 
```bash
cargo run -- migrate
```

*Model yang sudah ada saat ini adalah User di user.rs.*

3. Buat handler untuk tiap aksi CRUD

Buat modul, misalnya src/http/handlers/posts.rs, dengan fungsi:

index — ambil dan tampilkan daftar post.
create — tampilkan form post baru.
store — terima input, validasi, lalu simpan.
show — tampilkan satu post.
edit — tampilkan form edit.
update — validasi dan perbarui post.
destroy — hapus post.
Untuk data dari form, gunakan struct input dengan #[laravel::input] dan Valid<T> agar input divalidasi sebelum fungsi store atau update dijalankan.

4. Daftarkan handler di modul

Tambahkan pub mod posts; ke src/http/handlers/mod.rs.

5. Daftarkan route

Tambahkan route di src/routes/web.rs, arahkan tiap URL ke handler terkait. Bentuk endpoint umumnya:

|Method|URL|Aksi|
|-|-|-|
|GET|/posts|index|
|GET|/posts/create|create|
|POST|/posts|store|
|GET|/posts/{post}|show|
|GET|/posts/{post}/edit|edit|
|PUT/PATCH|/posts/{post}|update|
|DELETE|/posts/{post}|destroy|

## Shortcut
- Buat tabel
```bash
cargo run -- make:migration create_[tableName]_table
```