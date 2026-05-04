# Ubuntu Dev Env Installer

Alat sederhana buat install otomatis environment development (PHP, Composer, MySQL, Node.js) di Ubuntu/Linux. Dibangun pake Tauri v2 + Rust biar ringan dan cepet.

## Fitur
- Auto detect tools yang udah keinstall di sistem
- Install PHP (bisa pilih versi 8.1, 8.2, atau 8.3)
- Install Composer
- Install MySQL (sekalian ada opsi setup database & user)
- Install Node.js LTS via NVM
- Real-time log dari terminal langsung tampil ke UI

## Cara Jalanin
Pastiin di laptop lu udah terinstall Rust dan dependencies tauri untuk linux (kayak `libwebkit2gtk-4.1-dev`, `build-essential`, dll).

1. Clone repo ini
2. Masuk ke folder `src-tauri`
3. Jalankan:
```bash
cargo run
```

Buat build jadi installer `.deb`:
```bash
cargo tauri build
```
