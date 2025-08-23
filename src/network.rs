// 负责 TCP 网络连接、数据上传和重连逻辑
//! 负责与云服务器的TCP通信、数据上传和异常处理
use crate::{alerts, config, models::SensorData};
use anyhow::Result;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

pub async fn connection_loop(mut rx: tokio::sync::mpsc::Receiver<SensorData>) {
    let mut abnormal_temp_counter = 0;

    loop {
        println!("[网络任务] 准备连接到云服务器 {}...", config::SERVER_ADDR);

        match TcpStream::connect(config::SERVER_ADDR).await {
            Ok(mut stream) => {
                println!("[网络任务] 成功连接到云服务器！");
                if let Err(e) = register_gateway(&mut stream).await {
                    eprintln!("[网络任务] 注册失败: {}", e);
                    continue;
                }

                // 进入数据发送循环
                while let Some(sensor_data) = rx.recv().await {
                    let message_to_send = format!(
                        "Node:{}, AirTemp:{:.1}, AirHumi:{:.1}, SoilWet:{:.1}",
                        sensor_data.node_id,
                        sensor_data.temperature.unwrap_or(0.0),
                        sensor_data.humidity.unwrap_or(0.0),
                        sensor_data.wetness.unwrap_or(0.0)
                    );

                    println!("[网络任务] >> 准备上传: {}", message_to_send);

                    if let Err(e) = stream.write_all(message_to_send.as_bytes()).await {
                        eprintln!("[网络任务] 发送数据失败: {}。准备重连。", e);
                        break; // 跳出内层while循环以触发重连
                    }

                    // 检查数据是否异常并处理告警
                    handle_abnormal_alert(&sensor_data, &mut abnormal_temp_counter);
                }
            }
            Err(e) => {
                eprintln!("[网络任务] 连接云服务器失败: {}", e);
                let subject = format!("严重告警：网关 {} 无法连接到云服务器", config::DEVICE_ID);
                let body = format!(
                    "物联网网关 {} 无法连接到云服务器 ({}).\n错误详情: {}\n请检查服务器状态或网关网络连接。",
                    config::DEVICE_ID, config::SERVER_ADDR, e
                );
                alerts::send_email_alert(config::ALERT_EMAIL_RECIPIENT, &subject, &body);
                tokio::time::sleep(Duration::from_secs(30)).await;
            }
        }
    }
}

async fn register_gateway(stream: &mut TcpStream) -> Result<()> {
    let registration_message = format!("REGISTER:GATEWAY:{}", config::DEVICE_ID);
    println!("[网络任务] 发送注册信息: {}", registration_message);
    stream.write_all(registration_message.as_bytes()).await?;

    let mut buf = [0; 1024];
    let n = stream.read(&mut buf).await?;
    let response = String::from_utf8_lossy(&buf[..n]);
    println!("[网络任务] 收到服务端响应: {}", response.trim());
    Ok(())
}

fn handle_abnormal_alert(sensor_data: &SensorData, counter: &mut u32) {
    if let Some(temp) = sensor_data.temperature {
        if temp > config::ABNORMAL_TEMP_THRESHOLD {
            *counter += 1;
            println!("[告警] 检测到异常温度: {}°C, 连续次数: {}", temp, *counter);
            if *counter >= config::ABNORMAL_COUNT_TRIGGER {
                let subject = format!("紧急告警：设备 {} 温度持续异常", config::DEVICE_ID);
                let body = format!(
                    "设备 {} 的子节点 {} 检测到温度持续高于阈值(>{:.1}°C)。\n最后一次读数: {:.1}°C。\n请立即检查！",
                    config::DEVICE_ID, sensor_data.node_id, config::ABNORMAL_TEMP_THRESHOLD, temp
                );
                alerts::send_email_alert(config::ALERT_EMAIL_RECIPIENT, &subject, &body);
                *counter = 0; // 重置计数器
            }
        } else {
            *counter = 0; // 温度正常，重置计数器
        }
    }
}