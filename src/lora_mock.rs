// src/lora_mock.rs

//! 模拟 LoRa 模块，用于测试和开发。
use crate::models::SensorData;
use anyhow::Result;
use chrono::Local;
use std::time::Duration;
use tokio::time::sleep;

// 注意！这个函数的签名和 lora::read_from_lora 完全相同
pub async fn simulate_lora_data(tx: tokio::sync::mpsc::Sender<SensorData>) -> Result<()> {
    println!("[Mock任务] LoRa 模拟器已启动，每5秒发送一次数据。");

    // 用于生成一些变化的模拟数据
    let mut counter: f32 = 0.0;

    loop {
        // 每5秒模拟一次数据接收
        sleep(Duration::from_secs(5)).await;

        // 1. 生成模拟的传感器数据
        let temp = 25.0 + counter.sin() * 5.0; // 模拟温度在 20-30 度之间波动
        let humi = 60.0 + counter.cos() * 10.0; // 模拟湿度在 50-70% 之间波动

        let data = SensorData {
            timestamp: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
            node_id: "Node_Mock_01".to_string(),
            temperature: Some(temp),
            humidity: Some(humi),
            wetness: Some(40.0 + (counter * 2.0).sin() * 20.0), // 模拟土壤湿润度在20-60%之间波动
        };

        println!("[Mock任务] 生成模拟数据: Temp={:.1}C, Humi={:.1}%, Wetness={:.1}%", temp, humi, data.wetness.unwrap_or(0.0));

        // 2. 将模拟数据发送到通道
        if tx.send(data).await.is_err() {
            // 如果通道的接收端被关闭，说明主程序可能退出了，循环也应该结束
            eprintln!("[Mock任务] 接收端已关闭，模拟任务退出。");
            break;
        }

        counter += 0.5;
    }

    Ok(())
}