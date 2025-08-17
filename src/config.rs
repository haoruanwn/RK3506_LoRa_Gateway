// 存放所有的静态配置，如服务器地址、串口号等

// src/config.rs

//! 存放所有静态配置项
pub const SERVER_ADDR: &str = "116.62.171.150:8080"; // 云服务器地址
pub const DEVICE_ID: &str = "DEVICE_001";            // 网关设备ID
pub const LORA_SERIAL_PORT: &str = "/dev/ttyS0";     // LoRa模块连接的串口
pub const BAUD_RATE: u32 = 115200;                     // 串口波特率
pub const LOG_DIR: &str = "/sdcard/lora_logs";       // SD卡日志存储目录

// 告警相关配置
pub const ALERT_EMAIL_RECIPIENT: &str = "your_email@example.com"; // 接收告警的邮箱
pub const ABNORMAL_TEMP_THRESHOLD: f32 = 35.0; // 异常温度阈值
pub const ABNORMAL_COUNT_TRIGGER: u32 = 5;     // 连续异常多少次后发送邮件