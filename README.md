# pm750-poller

Daemon ringan berbasis **Rust** untuk membaca data kelistrikan 3-fasa dari **Schneider PowerLogic PM750** melalui gateway **Modbus TCP** (seperti USR-DR302) dan meneruskannya ke endpoint HTTP secara berkala.

## Fitur Utama

- **Modbus TCP Block Read**: Membaca seluruh register Float32 (IEEE-754 Big-Endian) secara efisien menggunakan 2 *block read* per siklus.
- **Parameter Lengkap**:
  - **Energi**: `kWh`, `kVAh`, `kVARh`
  - **Daya Total & Per-Fasa**: `kW`, `kVA`, `kVAR`, `PF`, `Frequency (Hz)`
  - **Tegangan & Arus**: `V L-L`, `V L-N`, `I1`, `I2`, `I3`, `In`
  - **Demand**: `Present Demand` & `Peak Demand` (`kW`, `kVA`)
  - **Kualitas Daya**: `THDv`, `THDi`, serta kalkulasi otomatis `Voltage Unbalance (%)` dan `Current Unbalance (%)` (NEMA/IEEE)
- **Auto-Reconnect**: Otomatis menyambung ulang jika koneksi Modbus TCP terputus.
- **Interval Terpisah**: Kirim data real-time setiap `POLL_INTERVAL_MS` (default `1000 ms`) dengan flag `save_log` setiap `SAVE_LOG_INTERVAL_SEC` (default `60 detik`).

## Konfigurasi (`.env`)

Salin `.env.example` menjadi `.env` atau gunakan sebagai `EnvironmentFile` pada `systemd`:

```env
PM750_ADDR=192.168.30.207:1
PM750_SLAVE_ID=1
LARAVEL_INGEST_URL=http://127.0.0.1:8000/api/v1/teknik/power-meter/ingest
TEKNIK_INGEST_TOKEN=
POLL_INTERVAL_MS=1000
SAVE_LOG_INTERVAL_SEC=60
```

## Build & Menjalankan

```bash
cargo build --release
./target/release/pm750-poller
```
