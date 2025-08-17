// 存放核心数据结构，比如 SensorData
// 使用 derive(Debug, Clone) 可以让这个结构体易于打印调试和复制
#[derive(Debug, Clone)]
pub struct SensorData {
    pub timestamp: String,
    pub node_id: String,
    pub temperature: Option<f32>,
    pub humidity: Option<f32>,
}