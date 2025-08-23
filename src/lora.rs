// src/lora.rs

//! 处理LoRa串口通信、数据解析与日志记录
use crate::{config, models::SensorData};
use anyhow::Result;
use chrono::Local;
use std::fs::{File, OpenOptions};
use std::io::Write; 
use tokio::io::{AsyncBufReadExt, BufReader, AsyncWriteExt};
use tokio_serial::SerialPortBuilderExt;

pub async fn read_from_lora(tx: tokio::sync::mpsc::Sender<SensorData>) -> Result<()> {
    let mut port = tokio_serial::new(config::LORA_SERIAL_PORT, config::BAUD_RATE).open_native_async()?;
    
    // 将 port 分割成独立的读写句柄，这是 Rust 中安全处理并发 IO 的推荐方式
    let (reader, mut writer) = tokio::io::split(port);
    let mut reader = BufReader::new(reader);
    let mut line_buf = String::new();

    println!("[LoRa任务] 已打开串口 {}，准备读写...", config::LORA_SERIAL_PORT);

    loop {
        line_buf.clear();
        match reader.read_line(&mut line_buf).await {
            Ok(0) => continue, // EOF, 可能是设备断开
            Ok(_) => {
                let raw_data = line_buf.trim();
                if raw_data.is_empty() { continue; }
                
                log_raw_data(raw_data);

                if let Some(sensor_data) = parse_lora_data(raw_data) {
                    // 自动水泵控制逻辑
                    if let Some(soil_wetness) = sensor_data.wetness {
                        // 假设土壤湿度低于 50 就需要浇水
                        if soil_wetness < 50.0 {
                            println!("[LoRa任务] 土壤湿度低 ({:.1})，发送开启水泵指令 '1'", soil_wetness);
                            if let Err(e) = writer.write_all(b"1").await {
                                eprintln!("[LoRa任务] 写入指令 '1' 失败: {}", e);
                            }
                        } else {
                             println!("[LoRa任务] 土壤湿度正常 ({:.1})，发送关闭水泵指令 '0'", soil_wetness);
                             if let Err(e) = writer.write_all(b"0").await {
                                eprintln!("[LoRa任务] 写入指令 '0' 失败: {}", e);
                            }
                        }
                    }

                    // 将数据发送给网络任务
                    if tx.send(sensor_data).await.is_err() {
                        eprintln!("[LoRa任务] 网络任务已关闭，LoRa 任务退出。");
                        break;
                    }
                }
            }
            Err(e) => {
                eprintln!("[LoRa任务] 读取串口时发生错误: {}", e);
                // 发生错误时稍作等待，避免CPU空转
                tokio::time::sleep(std::time::Duration::from_secs(5)).await;
            }
        }
    }
    Ok(())
}

/// **优化后的解析函数**
/// 解析 "Temp:28.9 Hum:36.0 Wet:63 TYPE: 0" 这类格式
fn parse_lora_data(raw_data: &str) -> Option<SensorData> {
    let mut temperature = None;
    let mut humidity = None;
    let mut wetness = None;

    // 按空格分割字符串: "Temp:28.9", "Hum:36.0", "Wet:63", "TYPE:", "0"
    for part in raw_data.split_whitespace() {
        // 按 ':' 分割键值对: ("Temp", "28.9")
        if let Some((key, value)) = part.split_once(':') {
            match key {
                "Temp" => temperature = value.parse().ok(),
                "Hum" => humidity = value.parse().ok(),
                "Wet" => wetness = value.parse().ok(),
                // 根据您的要求，我们直接忽略 "TYPE" 字段
                "TYPE" => { /* 明确忽略 */ },
                _ => { /* 忽略其他未知字段 */ }
            }
        }
    }

    // 只要有任意一个传感器数据被成功解析，就认为这是一条有效数据
    if temperature.is_some() || humidity.is_some() || wetness.is_some() {
        let data = SensorData {
            timestamp: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
            node_id: "Node_01".to_string(), // 既然 TYPE 忽略了，我们给一个固定的节点ID
            temperature,
            humidity,
            wetness,
        };
        println!("[LoRa任务] 解析数据成功: Temp={:?}, Hum={:?}, Wet={:?}", data.temperature, data.humidity, data.wetness);
        log_structured_data(&data);
        Some(data)
    } else {
        println!("[LoRa任务] 解析数据失败，原始信息: '{}'", raw_data);
        None
    }
}

// `log_raw_data` 函数保持不变

/// 记录原始数据到当天的 .log 文件
fn log_raw_data(raw_data: &str) {
    let timestamp = Local::now().format("%Y-%m-%d %H:%M:%S");
    let log_entry = format!("[{}] {}\n", timestamp, raw_data);
    
    let filename = format!("{}/lora_raw_{}.log", config::LOG_DIR, Local::now().format("%Y-%m-%d"));
    
    // 确保日志目录存在
    if std::fs::create_dir_all(config::LOG_DIR).is_err() {
        eprintln!("[LoRa任务] 创建日志目录 {} 失败", config::LOG_DIR);
        return;
    }

    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(filename) {
        let _ = file.write_all(log_entry.as_bytes());
    }
}


// `log_structured_data` 函数保持不变，但 CSV 头和内容需要对应 `SensorData`
fn log_structured_data(data: &SensorData) {
    let filename = format!("{}/sensor_data_{}.csv", config::LOG_DIR, Local::now().format("%Y-%m-%d"));
    
    let file_exists = File::open(&filename).is_ok();
    
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(filename) {
        // 如果文件是新创建的，则写入CSV表头
        if !file_exists {
            let _ = file.write_all(b"timestamp,node_id,air_temperature,air_humidity,soil_wetness\n");
        }
        
        let csv_line = format!("{},{},{:.2},{:.2},{:.2}\n", 
            data.timestamp,
            data.node_id,
            data.temperature.unwrap_or(f32::NAN),
            data.humidity.unwrap_or(f32::NAN),
            data.wetness.unwrap_or(f32::NAN)
        );
        let _ = file.write_all(csv_line.as_bytes());
    }
}