use chrono::Utc;
use serde::Serialize;
use std::net::SocketAddr;
use std::time::{Duration, Instant};
use tokio_modbus::prelude::*;

#[derive(Serialize, Default)]
struct PowerMeterReading {
    device_name: String,
    kwh_total: Option<f32>,
    kvah_total: Option<f32>,
    kvarh_total: Option<f32>,
    kw_total: Option<f32>,
    kva_total: Option<f32>,
    kvar_total: Option<f32>,
    pf_total: Option<f32>,
    v_ll_avg: Option<f32>,
    v_ln_avg: Option<f32>,
    i_avg: Option<f32>,
    frequency: Option<f32>,
    v_unbalance: Option<f32>,
    i_unbalance: Option<f32>,
    demand_kw: Option<f32>,
    demand_kva: Option<f32>,
    peak_demand_kw: Option<f32>,
    peak_demand_kva: Option<f32>,
    i1: Option<f32>,
    i2: Option<f32>,
    i3: Option<f32>,
    i_n: Option<f32>,
    v1_2: Option<f32>,
    v2_3: Option<f32>,
    v3_1: Option<f32>,
    v1_n: Option<f32>,
    v2_n: Option<f32>,
    v3_n: Option<f32>,
    kw_a: Option<f32>,
    kw_b: Option<f32>,
    kw_c: Option<f32>,
    kva_a: Option<f32>,
    kva_b: Option<f32>,
    kva_c: Option<f32>,
    kvar_a: Option<f32>,
    kvar_b: Option<f32>,
    kvar_c: Option<f32>,
    thd_i1: Option<f32>,
    thd_i2: Option<f32>,
    thd_i3: Option<f32>,
    thd_v1: Option<f32>,
    thd_v2: Option<f32>,
    thd_v3: Option<f32>,
    recorded_at: String,
    save_log: bool,
}

fn f32_at(regs: &[u16], base: u16, addr: u16) -> Option<f32> {
    let idx = (addr.checked_sub(base)?) as usize;
    if idx + 1 >= regs.len() {
        return None;
    }
    let bits = ((regs[idx] as u32) << 16) | (regs[idx + 1] as u32);
    let val = f32::from_bits(bits);
    if val.is_finite() { Some(val) } else { None }
}

fn calc_unbalance(a: Option<f32>, b: Option<f32>, c: Option<f32>) -> Option<f32> {
    let (a, b, c) = (a?, b?, c?);
    let avg = (a + b + c) / 3.0;
    if avg <= 0.0001 {
        return Some(0.0);
    }
    let max_dev = (a - avg).abs().max((b - avg).abs()).max((c - avg).abs());
    Some((max_dev / avg) * 100.0)
}

#[tokio::main]
async fn main() {
    let modbus_addr: SocketAddr = std::env::var("PM750_ADDR")
        .unwrap_or_else(|_| "192.168.30.207:1".to_string())
        .parse()
        .expect("Invalid PM750_ADDR");
    let slave_id: u8 = std::env::var("PM750_SLAVE_ID")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(1);
    let api_url = std::env::var("LARAVEL_INGEST_URL")
        .unwrap_or_else(|_| "http://127.0.0.1:8000/api/v1/teknik/power-meter/ingest".to_string());
    let token = std::env::var("TEKNIK_INGEST_TOKEN").unwrap_or_default();
    let poll_ms: u64 = std::env::var("POLL_INTERVAL_MS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(1000);
    let save_sec: u64 = std::env::var("SAVE_LOG_INTERVAL_SEC")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(60);

    let http = reqwest::Client::builder()
        .timeout(Duration::from_secs(3))
        .build()
        .unwrap();

    let mut last_db_save = Instant::now() - Duration::from_secs(save_sec);

    loop {
        match tcp::connect_slave(modbus_addr, Slave(slave_id)).await {
            Ok(mut ctx) => {
                println!("Connected to Schneider PM750 at {modbus_addr} (slave {slave_id})");
                loop {
                    let tick_start = Instant::now();
                    let b1 = match ctx.read_holding_registers(999, 54).await {
                        Ok(Ok(r)) => r,
                        _ => break,
                    };
                    let b2 = match ctx.read_holding_registers(1053, 50).await {
                        Ok(Ok(r)) => r,
                        _ => break,
                    };

                    let save_log = last_db_save.elapsed() >= Duration::from_secs(save_sec);
                    let v1_n = f32_at(&b2, 1053, 1059);
                    let v2_n = f32_at(&b2, 1053, 1061);
                    let v3_n = f32_at(&b2, 1053, 1063);
                    let i1 = f32_at(&b1, 999, 1033);
                    let i2 = f32_at(&b1, 999, 1035);
                    let i3 = f32_at(&b1, 999, 1037);

                    let reading = PowerMeterReading {
                        device_name: "PM750-Utama".to_string(),
                        kwh_total: f32_at(&b1, 999, 999),
                        kvah_total: f32_at(&b1, 999, 1001),
                        kvarh_total: f32_at(&b1, 999, 1003),
                        kw_total: f32_at(&b1, 999, 1005),
                        kva_total: f32_at(&b1, 999, 1007),
                        kvar_total: f32_at(&b1, 999, 1009),
                        pf_total: f32_at(&b1, 999, 1011),
                        v_ll_avg: f32_at(&b1, 999, 1013),
                        v_ln_avg: f32_at(&b1, 999, 1015),
                        i_avg: f32_at(&b1, 999, 1017),
                        frequency: f32_at(&b1, 999, 1019),
                        demand_kw: f32_at(&b1, 999, 1021),
                        demand_kva: f32_at(&b1, 999, 1023),
                        peak_demand_kw: f32_at(&b1, 999, 1027),
                        peak_demand_kva: f32_at(&b1, 999, 1029),
                        i1,
                        i2,
                        i3,
                        i_n: f32_at(&b1, 999, 1039),
                        v1_2: f32_at(&b2, 1053, 1053),
                        v2_3: f32_at(&b2, 1053, 1055),
                        v3_1: f32_at(&b2, 1053, 1057),
                        v1_n,
                        v2_n,
                        v3_n,
                        kw_a: f32_at(&b2, 1053, 1065),
                        kw_b: f32_at(&b2, 1053, 1067),
                        kw_c: f32_at(&b2, 1053, 1069),
                        kva_a: f32_at(&b2, 1053, 1071),
                        kva_b: f32_at(&b2, 1053, 1073),
                        kva_c: f32_at(&b2, 1053, 1075),
                        kvar_a: f32_at(&b2, 1053, 1077),
                        kvar_b: f32_at(&b2, 1053, 1079),
                        kvar_c: f32_at(&b2, 1053, 1081),
                        thd_i1: f32_at(&b2, 1053, 1083),
                        thd_i2: f32_at(&b2, 1053, 1085),
                        thd_i3: f32_at(&b2, 1053, 1087),
                        thd_v1: f32_at(&b2, 1053, 1097),
                        thd_v2: f32_at(&b2, 1053, 1099),
                        thd_v3: f32_at(&b2, 1053, 1101),
                        v_unbalance: calc_unbalance(v1_n, v2_n, v3_n),
                        i_unbalance: calc_unbalance(i1, i2, i3),
                        recorded_at: Utc::now().to_rfc3339(),
                        save_log,
                    };

                    let mut req = http.post(&api_url).json(&reading);
                    if !token.is_empty() {
                        req = req.header("X-Teknik-Token", &token);
                    }
                    if let Err(e) = req.send().await {
                        eprintln!("Ingest error: {e}");
                    } else if save_log {
                        last_db_save = Instant::now();
                    }

                    let elapsed = tick_start.elapsed();
                    let target = Duration::from_millis(poll_ms);
                    if elapsed < target {
                        tokio::time::sleep(target - elapsed).await;
                    }
                }
                eprintln!("Modbus connection lost, reconnecting...");
            }
            Err(e) => {
                eprintln!("Modbus connect error: {e}. Retrying in 3s...");
                tokio::time::sleep(Duration::from_secs(3)).await;
            }
        }
    }
}
