// 负责所有与 LoRa 模块通信、数据解析和日志记录的逻辑
// src/lora.rs

//! 处理LoRa串口通信、数据解析与日志记录
use crate::{config, models::SensorData};
use anyhow::Result;
use chrono::Local;
use std::fs::{File, OpenOptions};
use std::io::Write;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio_serial::{SerialPortBuilderExt, SerialStream};

// 这个函数是该模块暴露给外面的唯一接口
pub async fn read_from_lora(tx: tokio::sync::mpsc::Sender<SensorData>) -> Result<()> {
    let mut port = tokio_serial::new(config::LORA_SERIAL_PORT, config::BAUD_RATE).open_native_async()?;
    let mut reader = BufReader::new(&mut port);
    let mut line_buf = String::new();

    println!("[LoRa任务] 已打开串口 {}，波特率 {}", config::LORA_SERIAL_PORT, config::BAUD_RATE);

    loop {
        line_buf.clear();
        match reader.read_line(&mut line_buf).await {
            Ok(0) => continue,
            Ok(_) => {
                let raw_data = line_buf.trim();
                if raw_data.is_empty() { continue; }
                
                log_raw_data(raw_data);

                if let Some(sensor_data) = parse_lora_data(raw_data) {
                    if let Err(e) = tx.send(sensor_data).await {
                        eprintln!("[LoRa任务] 发送数据到网络任务失败: {}", e);
                    }
                }
            }
            Err(e) => {
                eprintln!("[LoRa任务] 读取串口失败: {}", e);
                tokio::time::sleep(std::time::Duration::from_secs(5)).await;
            }
        }
    }
}

// --- 以下为模块内部的私有辅助函数 ---

/// 解析来自LoRa子节点的原始数据, e.g., "Node01,Temp:25.5,Humi:60.2"
fn parse_lora_data(raw_data: &str) -> Option<SensorData> {
    // ... (代码和原来一样)
    let parts: Vec<&str> = raw_data.split(',').collect();
    if parts.len() < 2 { return None; }

    let node_id = parts[0].to_string();
    let mut temperature = None;
    let mut humidity = None;

    for part in &parts[1..] {
        if let Some((key, value)) = part.split_once(':') {
            match key {
                "Temp" => temperature = value.parse::<f32>().ok(),
                "Humi" => humidity = value.parse::<f32>().ok(),
                _ => {}
            }
        }
    }
    
    let data = SensorData {
        timestamp: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
        node_id,
        temperature,
        humidity,
    };

    log_structured_data(&data);
    Some(data)
}

/// 记录原始数据到当天的 .log 文件
fn log_raw_data(raw_data: &str) {
    // ... (代码和原来一样)
    let timestamp = Local::now().format("%Y-%m-%d %H:%M:%S");
    let log_entry = format!("[{}] {}\n", timestamp, raw_data);
    
    let filename = format!("{}/lora_raw_{}.log", config::LOG_DIR, Local::now().format("%Y-%m-%d"));
    
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(filename) {
        let _ = file.write_all(log_entry.as_bytes());
    }
}

/// 记录结构化数据到当天的 .csv 文件
fn log_structured_data(data: &SensorData) {
    // ... (代码和原来一样)
    let filename = format!("{}/sensor_data_{}.csv", config::LOG_DIR, Local::now().format("%Y-%m-%d"));
    
    if File::open(&filename).is_err() {
        if let Ok(mut file) = File::create(&filename) {
            let _ = file.write_all(b"timestamp,node_id,temperature,humidity\n");
        }
    }
    
    let csv_line = format!("{},{},{:.2},{:.2}\n", 
        data.timestamp,
        data.node_id,
        data.temperature.unwrap_or(f32::NAN),
        data.humidity.unwrap_or(f32::NAN)
    );

    if let Ok(mut file) = OpenOptions::new().append(true).open(filename) {
        let _ = file.write_all(csv_line.as_bytes());
    }
}